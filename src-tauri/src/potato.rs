//! Fortnite Potato Graphics – Configuration Manager.
//!
//! Bearbeitet ausschließlich `%LOCALAPPDATA%\FortniteGame\Saved\Config\WindowsClient\GameUserSettings.ini`
//! und darin nur Schlüssel aus `logic::fortnite::SETTINGS`, die bereits existieren.
//! Vor jeder Profiländerung: Komplettsicherung der Datei. Jede einzelne Änderung läuft
//! zusätzlich über die Safety-Engine (Journal, Verifikation, Undo im Restore Center).
//! Keine Spieldateien, keine Anti-Cheat-Komponenten, kein Schreibschutz.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::error::{AppError, AppResult};
use crate::logic::fortnite::{self, Kind, SETTINGS};
use crate::logic::ini;
use crate::logic::tweaks::{Target, Val};
use crate::platform::{env_path, new_id, now_ms};
use crate::state::AppState;

const PROCESS: &str = "fortniteclient-win64-shipping.exe";

pub fn settings_path() -> Option<PathBuf> {
    env_path("LOCALAPPDATA").map(|p| p.join(r"FortniteGame\Saved\Config\WindowsClient\GameUserSettings.ini"))
}

/// Darf die Safety-Engine diesen Schlüssel in dieser Datei schreiben?
pub fn is_allowed(file: &str, key: &str) -> bool {
    settings_path().map(|p| p.display().to_string() == file).unwrap_or(false) && SETTINGS.iter().any(|s| s.key == key)
}

fn read_file(p: &Path) -> AppResult<String> {
    let bytes = std::fs::read(p)?;
    // Unreal speichert UTF-8 (teils mit BOM) – BOM bleibt beim Zurückschreiben erhalten.
    String::from_utf8(bytes).map_err(|_| AppError::System("GameUserSettings.ini ist nicht als UTF-8 lesbar".into()))
}

pub fn read_value(file: &str, section: Option<&str>, key: &str) -> AppResult<Val> {
    let text = read_file(Path::new(file))?;
    Ok(ini::get(&text, section, key).map(Val::Sz).unwrap_or(Val::Absent))
}

pub fn write_value(file: &str, section: Option<&str>, key: &str, value: &str) -> AppResult<()> {
    if !is_allowed(file, key) {
        return Err(AppError::InvalidInput("Diese Einstellung darf nicht geändert werden".into()));
    }
    let p = Path::new(file);
    preflight(p)?;
    let text = read_file(p)?;
    let new = ini::set(&text, section, key, value).map_err(AppError::InvalidInput)?;
    let tmp = p.with_extension("ini.wrath-tmp");
    std::fs::write(&tmp, new)?;
    std::fs::rename(&tmp, p)?;
    Ok(())
}

fn running(state: &AppState) -> bool {
    crate::monitoring::process_names(&state.monitor).iter().any(|n| n == PROCESS)
}

fn preflight(p: &Path) -> AppResult<()> {
    let meta = std::fs::metadata(p).map_err(|_| AppError::NotSupported("GameUserSettings.ini nicht gefunden – starte Fortnite einmal und schließe es wieder".into()))?;
    if meta.permissions().readonly() {
        return Err(AppError::InvalidInput("GameUserSettings.ini ist schreibgeschützt. Epic rät davon ab – entferne den Schreibschutz zuerst (Button in WRATH).".into()));
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingState {
    pub id: &'static str,
    pub label: &'static str,
    pub key: &'static str,
    pub kind: &'static str,
    pub help: &'static str,
    pub present: bool,
    pub raw: Option<String>,
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDto {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub hardware: &'static str,
    pub values: Vec<(&'static str, f64)>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub id: String,
    pub created_ms: u64,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub path: Option<String>,
    pub found: bool,
    pub read_only: bool,
    pub running: bool,
    pub settings: Vec<SettingState>,
    pub profiles: Vec<ProfileDto>,
    pub backups: Vec<BackupInfo>,
}

fn kind_str(k: Kind) -> &'static str {
    match k {
        Kind::Level => "level",
        Kind::Percent => "percent",
        Kind::Bool => "bool",
        Kind::Fps => "fps",
    }
}

fn backup_dir(state: &AppState) -> PathBuf {
    state.data_dir.join("fortnite-backups")
}

fn list_backups(state: &AppState) -> Vec<BackupInfo> {
    let Ok(rd) = std::fs::read_dir(backup_dir(state)) else { return Vec::new() };
    let mut v: Vec<BackupInfo> = rd
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let id = name.strip_suffix(".ini")?.to_string();
            let created_ms = id.parse().ok()?;
            Some(BackupInfo { bytes: e.metadata().map(|m| m.len()).unwrap_or(0), created_ms, id })
        })
        .collect();
    v.sort_by(|a, b| b.created_ms.cmp(&a.created_ms));
    v
}

pub fn status(state: &AppState) -> Status {
    let path = settings_path();
    let meta = path.as_ref().and_then(|p| std::fs::metadata(p).ok());
    let text = path.as_ref().and_then(|p| read_file(p).ok());
    let settings = SETTINGS
        .iter()
        .map(|s| {
            let raw = text.as_deref().and_then(|t| ini::get(t, s.section, s.key));
            SettingState {
                id: s.id,
                label: s.label,
                key: s.key,
                kind: kind_str(s.kind),
                help: s.help,
                present: raw.is_some(),
                value: raw.as_deref().and_then(|r| fortnite::parse(s, r)),
                raw,
            }
        })
        .collect();
    Status {
        found: meta.is_some(),
        read_only: meta.as_ref().map(|m| m.permissions().readonly()).unwrap_or(false),
        running: running(state),
        path: path.map(|p| p.display().to_string()),
        settings,
        profiles: fortnite::PROFILES
            .iter()
            .map(|p| ProfileDto { id: p.id, name: p.name, description: p.description, hardware: p.hardware, values: p.values.to_vec() })
            .collect(),
        backups: list_backups(state),
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyReport {
    pub backup_id: String,
    pub applied: Vec<String>,
    pub unchanged: Vec<String>,
    pub skipped: Vec<String>,
    pub failed: Vec<(String, String)>,
}

/// Wendet ausgewählte Werte an: `(Setting-ID, Wert)`.
pub fn apply(state: &AppState, values: &[(String, f64)]) -> AppResult<ApplyReport> {
    if running(state) {
        return Err(AppError::InvalidInput("Fortnite läuft – bitte zuerst schließen, sonst überschreibt das Spiel die Änderungen beim Beenden".into()));
    }
    let path = settings_path().ok_or_else(|| AppError::System("LOCALAPPDATA nicht gefunden".into()))?;
    preflight(&path)?;
    // Komplettsicherung der Datei
    std::fs::create_dir_all(backup_dir(state))?;
    let backup_id = now_ms().to_string();
    std::fs::copy(&path, backup_dir(state).join(format!("{backup_id}.ini")))?;

    let text = read_file(&path)?;
    let file = path.display().to_string();
    let session = new_id("fortnite");
    let mut rep = ApplyReport { backup_id, applied: vec![], unchanged: vec![], skipped: vec![], failed: vec![] };
    for (id, v) in values {
        let Some(s) = fortnite::setting(id) else {
            return Err(AppError::InvalidInput(format!("Unbekannte Einstellung {id}")));
        };
        fortnite::validate(s, *v).map_err(AppError::InvalidInput)?;
        let Some(orig) = ini::get(&text, s.section, s.key) else {
            rep.skipped.push(s.label.into());
            continue;
        };
        let new = fortnite::render(s, *v, &orig);
        let target = Target::IniValue { file: file.clone(), section: s.section.map(String::from), key: s.key.into() };
        match state.safety.apply(&session, &format!("fortnite:{}", s.id), &format!("Fortnite: {}", s.label), target, Val::Sz(new)) {
            Ok(r) if r.unchanged => rep.unchanged.push(s.label.into()),
            Ok(_) => rep.applied.push(s.label.into()),
            Err(e) => rep.failed.push((s.label.into(), e.to_string())),
        }
    }
    Ok(rep)
}

pub fn restore_backup(state: &AppState, id: &str) -> AppResult<()> {
    if !id.bytes().all(|b| b.is_ascii_digit()) || id.is_empty() {
        return Err(AppError::InvalidInput("Ungültige Sicherung".into()));
    }
    if running(state) {
        return Err(AppError::InvalidInput("Fortnite läuft – bitte zuerst schließen".into()));
    }
    let path = settings_path().ok_or_else(|| AppError::System("LOCALAPPDATA nicht gefunden".into()))?;
    preflight(&path)?;
    let src = backup_dir(state).join(format!("{id}.ini"));
    if !src.is_file() {
        return Err(AppError::InvalidInput("Sicherung nicht gefunden".into()));
    }
    // Aktuellen Stand vorher sichern
    std::fs::copy(&path, backup_dir(state).join(format!("{}.ini", now_ms())))?;
    std::fs::copy(src, &path)?;
    Ok(())
}

/// Entfernt den Schreibschutz (von Epic empfohlen, wenn sich Einstellungen nicht speichern lassen).
pub fn clear_read_only() -> AppResult<()> {
    let path = settings_path().ok_or_else(|| AppError::System("LOCALAPPDATA nicht gefunden".into()))?;
    let mut perm = std::fs::metadata(&path)?.permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perm.set_readonly(false);
    std::fs::set_permissions(&path, perm)?;
    Ok(())
}
