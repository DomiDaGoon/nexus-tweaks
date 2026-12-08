//! Autostart-Verwaltung – identisch zum Mechanismus des Task-Managers
//! (StartupApproved-Flags). Einträge werden nie gelöscht, nur (de)aktiviert.

use serde::Serialize;

use crate::error::{AppError, AppResult};
use crate::logic::tweaks::{Hive, Target, Val};
use crate::platform::{env_path, registry};

const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";

struct Source {
    id: &'static str,
    label: &'static str,
    hive: Hive,
    run_path: Option<&'static str>,
    folder_env: Option<(&'static str, &'static str)>,
    approved_sub: &'static str,
}

const SOURCES: &[Source] = &[
    Source { id: "hkcu_run", label: "User (registry)", hive: Hive::Hkcu, run_path: Some(r"Software\Microsoft\Windows\CurrentVersion\Run"), folder_env: None, approved_sub: "Run" },
    Source { id: "hklm_run", label: "All users (registry)", hive: Hive::Hklm, run_path: Some(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"), folder_env: None, approved_sub: "Run" },
    Source { id: "hklm_run32", label: "All users (32-bit)", hive: Hive::Hklm, run_path: Some(r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run"), folder_env: None, approved_sub: "Run32" },
    Source { id: "user_folder", label: "Startup folder (user)", hive: Hive::Hkcu, run_path: None, folder_env: Some(("APPDATA", r"Microsoft\Windows\Start Menu\Programs\Startup")), approved_sub: "StartupFolder" },
    Source { id: "common_folder", label: "Startup folder (all)", hive: Hive::Hklm, run_path: None, folder_env: Some(("ProgramData", r"Microsoft\Windows\Start Menu\Programs\StartUp")), approved_sub: "StartupFolder" },
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupEntry {
    pub id: String,
    pub name: String,
    pub command: String,
    pub source: &'static str,
    pub source_label: &'static str,
    pub enabled: bool,
    pub needs_admin: bool,
}

fn approved_path(hive: Hive, sub: &str) -> String {
    match hive {
        Hive::Hkcu => format!(r"{APPROVED}\{sub}"),
        Hive::Hklm => format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\{sub}"),
    }
}

fn is_enabled(v: &Val) -> bool {
    match v {
        Val::Bin(b) if !b.is_empty() => b[0] & 1 == 0,
        _ => true,
    }
}

pub fn list() -> AppResult<Vec<StartupEntry>> {
    let mut out = Vec::new();
    for s in SOURCES {
        let names: Vec<(String, String)> = if let Some(p) = s.run_path {
            registry::values(s.hive, p)?
                .into_iter()
                .filter(|(n, _)| !n.is_empty())
                .map(|(n, v)| {
                    let cmd = match v {
                        Val::Sz(c) => c,
                        other => other.display(),
                    };
                    (n, cmd)
                })
                .collect()
        } else if let Some((env, rel)) = s.folder_env {
            let Some(dir) = env_path(env).map(|p| p.join(rel)) else { continue };
            std::fs::read_dir(&dir)
                .map(|rd| {
                    rd.filter_map(|e| e.ok())
                        .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .filter(|n| !n.eq_ignore_ascii_case("desktop.ini"))
                        .map(|n| (n.clone(), dir.join(&n).display().to_string()))
                        .collect()
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let ap = approved_path(s.hive, s.approved_sub);
        for (name, command) in names {
            let state = registry::read(s.hive, &ap, &name).unwrap_or(Val::Absent);
            out.push(StartupEntry {
                id: format!("{}|{}", s.id, name),
                name,
                command,
                source: s.id,
                source_label: s.label,
                enabled: is_enabled(&state),
                needs_admin: s.hive == Hive::Hklm,
            });
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(out)
}

/// Ziel und neuer Wert, um einen Eintrag zu (de)aktivieren.
pub fn toggle_target(id: &str, enable: bool) -> AppResult<(Target, Val, String)> {
    let (src, name) = id.split_once('|').ok_or_else(|| AppError::InvalidInput("Invalid ID".into()))?;
    let s = SOURCES.iter().find(|s| s.id == src).ok_or_else(|| AppError::InvalidInput("Unknown source".into()))?;
    if !list()?.iter().any(|e| e.id == id) {
        return Err(AppError::InvalidInput("Startup entry no longer exists".into()));
    }
    let mut flag = vec![0u8; 12];
    flag[0] = if enable { 2 } else { 3 };
    Ok((
        Target::Reg { hive: s.hive, path: approved_path(s.hive, s.approved_sub), name: name.to_string() },
        Val::Bin(flag),
        name.to_string(),
    ))
}

/* ── WRATH selbst mit Windows starten ───────────────────────────── */

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const SELF_NAME: &str = "WRATH TWEAKS";
/// Name des Autostart-Eintrags der Vorgängerversion (NEXUS TWEAKS ≤ 1.1).
pub const LEGACY_SELF_NAME: &str = "NEXUS TWEAKS";

#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelfAutostart {
    pub enabled: bool,
    pub minimized: bool,
}

/// WRATH's own entry under HKCU\…\Run (no admin rights needed).
pub fn self_autostart() -> SelfAutostart {
    match registry::read_string(Hive::Hkcu, RUN, SELF_NAME) {
        Some(cmd) => SelfAutostart { enabled: true, minimized: cmd.contains("--minimized") },
        None => SelfAutostart { enabled: false, minimized: false },
    }
}

pub fn set_self_autostart(enable: bool, minimized: bool) -> AppResult<()> {
    let val = if enable {
        let exe = std::env::current_exe()?;
        Val::Sz(format!("\"{}\"{}", exe.display(), if minimized { " --minimized" } else { "" }))
    } else {
        Val::Absent
    };
    registry::write(Hive::Hkcu, RUN, SELF_NAME, &val)
}
