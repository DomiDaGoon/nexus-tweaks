//! Restore Center / Safety Engine (Spec §15).
//!
//! Ablauf jeder Änderung:
//! 1. aktuellen Zustand lesen  2. als `pending` ins Journal schreiben (auf Platte!)
//! 3. Änderung ausführen       4. Ergebnis zurücklesen und prüfen
//! 5. `applied` oder – bei Abweichung – automatisch zurückrollen und `failed`.
//!
//! Ohne erfolgreich gespeicherten Journaleintrag wird nichts verändert.
//! Einträge, die beim Start noch `pending` sind (Absturz mitten in einer
//! Änderung), werden als `interrupted` markiert und können rückgängig gemacht werden.

pub mod ops;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::error::{lock, AppError, AppResult};
use crate::logic::tweaks::{Hive, Target, Val};
use crate::platform::{new_id, now_ms};

/* ── DTOs ────────────────────────────────────────────────────────── */

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TargetDto {
    Registry { hive: String, path: String, name: String },
    Power { scheme: Option<String>, subgroup: String, setting: String },
    ActiveScheme,
    Dns { adapter: String },
    DisplayMode { device: String },
    IniValue { file: String, section: Option<String>, key: String },
    RegistryField { hive: String, path: String, name: String, field: String },
}

impl From<&Target> for TargetDto {
    fn from(t: &Target) -> Self {
        match t {
            Target::Reg { hive, path, name } => TargetDto::Registry { hive: hive.as_str().into(), path: path.clone(), name: name.clone() },
            Target::Power { scheme, subgroup, setting } => {
                TargetDto::Power { scheme: scheme.clone(), subgroup: subgroup.clone(), setting: setting.clone() }
            }
            Target::ActiveScheme => TargetDto::ActiveScheme,
            Target::Dns { adapter } => TargetDto::Dns { adapter: adapter.clone() },
            Target::DisplayMode { device } => TargetDto::DisplayMode { device: device.clone() },
            Target::IniValue { file, section, key } => TargetDto::IniValue { file: file.clone(), section: section.clone(), key: key.clone() },
            Target::RegField { hive, path, name, field } => TargetDto::RegistryField { hive: hive.as_str().into(), path: path.clone(), name: name.clone(), field: field.clone() },
        }
    }
}

impl TargetDto {
    pub fn to_target(&self) -> AppResult<Target> {
        Ok(match self {
            TargetDto::Registry { hive, path, name } => Target::Reg {
                hive: match hive.as_str() {
                    "HKCU" => Hive::Hkcu,
                    "HKLM" => Hive::Hklm,
                    _ => return Err(AppError::InvalidInput("Unknown registry hive".into())),
                },
                path: path.clone(),
                name: name.clone(),
            },
            TargetDto::Power { scheme, subgroup, setting } => {
                Target::Power { scheme: scheme.clone(), subgroup: subgroup.clone(), setting: setting.clone() }
            }
            TargetDto::ActiveScheme => Target::ActiveScheme,
            TargetDto::Dns { adapter } => Target::Dns { adapter: adapter.clone() },
            TargetDto::DisplayMode { device } => Target::DisplayMode { device: device.clone() },
            TargetDto::IniValue { file, section, key } => Target::IniValue { file: file.clone(), section: section.clone(), key: key.clone() },
            TargetDto::RegistryField { hive, path, name, field } => Target::RegField {
                hive: match hive.as_str() {
                    "HKCU" => Hive::Hkcu,
                    "HKLM" => Hive::Hklm,
                    _ => return Err(AppError::InvalidInput("Unknown registry hive".into())),
                },
                path: path.clone(),
                name: name.clone(),
                field: field.clone(),
            },
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum ValDto {
    Dword(u32),
    Sz(String),
    Bin(Vec<u8>),
    Absent,
}

impl From<&Val> for ValDto {
    fn from(v: &Val) -> Self {
        match v {
            Val::Dword(d) => ValDto::Dword(*d),
            Val::Sz(s) => ValDto::Sz(s.clone()),
            Val::Bin(b) => ValDto::Bin(b.clone()),
            Val::Absent => ValDto::Absent,
        }
    }
}

impl From<&ValDto> for Val {
    fn from(v: &ValDto) -> Self {
        match v {
            ValDto::Dword(d) => Val::Dword(*d),
            ValDto::Sz(s) => Val::Sz(s.clone()),
            ValDto::Bin(b) => Val::Bin(b.clone()),
            ValDto::Absent => Val::Absent,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ChangeState {
    Pending,
    Applied,
    Reverted,
    Failed,
    Interrupted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeRecord {
    pub id: String,
    pub session_id: String,
    /// Herkunft, z. B. Tweak-ID, "power-plan", "startup:Discord", "dns".
    pub source: String,
    pub title: String,
    pub target: TargetDto,
    pub target_label: String,
    pub before: ValDto,
    pub after: ValDto,
    pub before_label: String,
    pub after_label: String,
    pub state: ChangeState,
    pub created_ms: u64,
    pub updated_ms: u64,
    pub error: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct JournalFile {
    version: u32,
    changes: Vec<ChangeRecord>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyResult {
    pub change_id: Option<String>,
    pub unchanged: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchReport {
    pub ok: Vec<String>,
    pub unchanged: Vec<String>,
    pub failed: Vec<(String, String)>,
}

/* ── Engine ──────────────────────────────────────────────────────── */

pub struct Safety {
    path: PathBuf,
    data: Mutex<JournalFile>,
}

impl Safety {
    pub fn load(dir: &Path) -> Self {
        let path = dir.join("change-journal.json");
        let mut data: JournalFile = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or(JournalFile { version: 1, changes: Vec::new() });
        let mut dirty = false;
        for c in data.changes.iter_mut().filter(|c| c.state == ChangeState::Pending) {
            c.state = ChangeState::Interrupted;
            c.error = Some("Change was interrupted (app crash or restart). Undo restores the old value.".into());
            dirty = true;
        }
        let s = Self { path, data: Mutex::new(data) };
        if dirty {
            let _ = s.save(&lock(&s.data));
        }
        s
    }

    fn save(&self, data: &JournalFile) -> AppResult<()> {
        if let Some(p) = self.path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(data)?)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    pub fn list(&self) -> Vec<ChangeRecord> {
        let mut v = lock(&self.data).changes.clone();
        v.reverse();
        v
    }

    pub fn journal_path(&self) -> &Path {
        &self.path
    }

    fn update(&self, id: &str, f: impl FnOnce(&mut ChangeRecord)) -> AppResult<()> {
        let mut d = lock(&self.data);
        if let Some(c) = d.changes.iter_mut().find(|c| c.id == id) {
            f(c);
            c.updated_ms = now_ms();
        }
        self.save(&d)
    }

    /// Wendet eine einzelne Änderung gesichert an.
    pub fn apply(&self, session: &str, source: &str, title: &str, target: Target, new: Val) -> AppResult<ApplyResult> {
        crate::license::require()?;
        let target = ops::resolve(target)?;
        let before = ops::read(&target)?;
        if before == new {
            return Ok(ApplyResult { change_id: None, unchanged: true });
        }
        let id = new_id("chg");
        let rec = ChangeRecord {
            id: id.clone(),
            session_id: session.into(),
            source: source.into(),
            title: title.into(),
            target: (&target).into(),
            target_label: target.describe(),
            before: (&before).into(),
            after: (&new).into(),
            before_label: before.display(),
            after_label: new.display(),
            state: ChangeState::Pending,
            created_ms: now_ms(),
            updated_ms: now_ms(),
            error: None,
        };
        {
            let mut d = lock(&self.data);
            d.changes.push(rec);
            // Sicherung MUSS vor der Änderung auf der Platte liegen.
            if let Err(e) = self.save(&d) {
                d.changes.pop();
                return Err(AppError::System(format!("Backup could not be saved – nothing was changed: {e}")));
            }
        }

        if let Err(e) = ops::write(&target, &new) {
            let msg = e.to_string();
            self.update(&id, |c| {
                c.state = ChangeState::Failed;
                c.error = Some(msg);
            })?;
            return Err(e);
        }

        match ops::read(&target) {
            Ok(v) if v == new => {
                self.update(&id, |c| c.state = ChangeState::Applied)?;
                Ok(ApplyResult { change_id: Some(id), unchanged: false })
            }
            other => {
                let rollback = ops::write(&target, &before);
                let msg = format!(
                    "Verification failed (read: {}). {}",
                    other.map(|v| v.display()).unwrap_or_else(|e| e.to_string()),
                    if rollback.is_ok() { "The old value was restored." } else { "Automatic rollback failed – please undo manually." }
                );
                let state = if rollback.is_ok() { ChangeState::Failed } else { ChangeState::Interrupted };
                let m2 = msg.clone();
                self.update(&id, |c| {
                    c.state = state;
                    c.error = Some(m2);
                })?;
                Err(AppError::System(msg))
            }
        }
    }

    /// Macht eine Änderung rückgängig.
    pub fn undo(&self, id: &str) -> AppResult<()> {
        let rec = lock(&self.data)
            .changes
            .iter()
            .find(|c| c.id == id)
            .cloned()
            .ok_or_else(|| AppError::InvalidInput("Change not found".into()))?;
        if !matches!(rec.state, ChangeState::Applied | ChangeState::Interrupted) {
            return Err(AppError::InvalidInput("This change is not active".into()));
        }
        let target = rec.target.to_target()?;
        let before: Val = (&rec.before).into();
        ops::write(&target, &before)?;
        let now = ops::read(&target)?;
        if now != before {
            return Err(AppError::System(format!("Restore not confirmed (current: {})", now.display())));
        }
        self.update(id, |c| {
            c.state = ChangeState::Reverted;
            c.error = None;
        })
    }

    fn undo_where(&self, pred: impl Fn(&ChangeRecord) -> bool) -> BatchReport {
        let ids: Vec<(String, String)> = lock(&self.data)
            .changes
            .iter()
            .rev() // neueste zuerst, damit Ketten korrekt aufgelöst werden
            .filter(|c| matches!(c.state, ChangeState::Applied | ChangeState::Interrupted) && pred(c))
            .map(|c| (c.id.clone(), c.title.clone()))
            .collect();
        let mut rep = BatchReport::default();
        for (id, title) in ids {
            match self.undo(&id) {
                Ok(()) => rep.ok.push(title),
                Err(e) => rep.failed.push((title, e.to_string())),
            }
        }
        rep
    }

    pub fn undo_session(&self, session: &str) -> BatchReport {
        self.undo_where(|c| c.session_id == session)
    }

    pub fn undo_source(&self, source: &str) -> BatchReport {
        self.undo_where(|c| c.source == source)
    }

    pub fn undo_all(&self) -> BatchReport {
        self.undo_where(|_| true)
    }

    /// Aktive (nicht zurückgesetzte) Änderung für eine Quelle, falls vorhanden.
    pub fn active_for_source(&self, source: &str) -> bool {
        lock(&self.data).changes.iter().any(|c| c.source == source && c.state == ChangeState::Applied)
    }

    pub fn clear_history(&self) -> AppResult<usize> {
        let mut d = lock(&self.data);
        let before = d.changes.len();
        d.changes.retain(|c| matches!(c.state, ChangeState::Applied | ChangeState::Interrupted));
        self.save(&d)?;
        Ok(before - d.changes.len())
    }
}
