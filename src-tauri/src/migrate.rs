//! Einmalige Migration von NEXUS TWEAKS (≤ 1.1) zu WRATH TWEAKS (≥ 1.2).
//!
//! Hintergrund: Der Windows-Installer legt die App unter `%LOCALAPPDATA%\<Produktname>`
//! ab. Durch die Umbenennung landet WRATH TWEAKS in einem neuen Ordner; die alte
//! NEXUS-Installation bliebe sonst als zweite App zurück.
//!
//! Benutzerdaten (Einstellungen, Änderungsprotokoll, Backups, Benchmarks) liegen
//! im Ordner der unveränderten App-ID `com.nexustweaks.app` und bleiben erhalten.
//!
//! Ablauf (nur in installierten Release-Builds, nur einmal):
//! 1. Autostart-Eintrag „NEXUS TWEAKS“ → „WRATH TWEAKS“ mit neuem Programmpfad.
//! 2. Alte Installation still deinstallieren (`uninstall.exe /S`). Der Tauri-
//!    Deinstaller löscht App-Daten nur, wenn im Dialog ausdrücklich angehakt –
//!    im stillen Modus gibt es keinen Dialog, die Daten bleiben also bestehen.

use std::path::PathBuf;

use serde::Serialize;

use crate::logic::tweaks::{Hive, Val};
use crate::logic::text::{powershell_encoded, ps_quote};
use crate::platform::{command, env_path, registry};
use crate::startup::{LEGACY_SELF_NAME, SELF_NAME};
use crate::state::AppState;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationReport {
    pub autostart_moved: bool,
    pub old_install_removed: bool,
    pub notes: Vec<String>,
}

fn legacy_dir() -> Option<PathBuf> {
    env_path("LOCALAPPDATA").map(|p| p.join("NEXUS TWEAKS"))
}

/// Legt die Startmenü-Verknüpfung an, falls sie fehlt.
///
/// Hintergrund: Wird WRATH per In-App-Update über eine Vorversion installiert, läuft der
/// Installer im Update-Modus und legt keine neuen Verknüpfungen an. Nach der Umbenennung
/// fehlte deshalb der Startmenü-Eintrag. Läuft bei jedem Start (nur Release, nur installiert).
pub fn ensure_start_menu_shortcut() -> Option<String> {
    if cfg!(debug_assertions) {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let install_dir = env_path("LOCALAPPDATA")?.join("WRATH TWEAKS");
    if !exe.starts_with(&install_dir) {
        return None;
    }
    let lnk = env_path("APPDATA")?.join(r"Microsoft\Windows\Start Menu\Programs\WRATH TWEAKS.lnk");
    if lnk.exists() {
        return None;
    }
    let script = format!(
        "$s = (New-Object -ComObject WScript.Shell).CreateShortcut({}); $s.TargetPath = {}; $s.WorkingDirectory = {}; $s.Save()",
        ps_quote(&lnk.display().to_string()),
        ps_quote(&exe.display().to_string()),
        ps_quote(&install_dir.display().to_string()),
    );
    let ok = command("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &powershell_encoded(&script)])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    ok.then(|| "Startmenü-Verknüpfung für WRATH TWEAKS wurde angelegt.".to_string())
}

/// Führt die Migration aus, falls nötig. Gibt `None` zurück, wenn nichts zu tun war.
pub fn run(state: &AppState) -> Option<MigrationReport> {
    if cfg!(debug_assertions) || state.settings().migrated_from_nexus {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let exe_dir = exe.parent()?.to_path_buf();
    let legacy = legacy_dir()?;
    // Nur die installierte WRATH-Version migriert – nie eine Kopie, die selbst im alten Ordner liegt.
    if exe_dir.starts_with(&legacy) {
        return None;
    }

    let mut rep = MigrationReport { autostart_moved: false, old_install_removed: false, notes: Vec::new() };

    // 1. Autostart übernehmen
    if registry::read_string(Hive::Hkcu, RUN, LEGACY_SELF_NAME).is_some() {
        let new_cmd = Val::Sz(format!("\"{}\" --minimized", exe.display()));
        match registry::write(Hive::Hkcu, RUN, SELF_NAME, &new_cmd).and_then(|_| registry::write(Hive::Hkcu, RUN, LEGACY_SELF_NAME, &Val::Absent)) {
            Ok(()) => rep.autostart_moved = true,
            Err(e) => rep.notes.push(format!("Autostart konnte nicht übernommen werden: {e}")),
        }
    }

    // 2. Alte Installation entfernen
    let uninstaller = legacy.join("uninstall.exe");
    if uninstaller.is_file() {
        match command(&uninstaller.display().to_string()).arg("/S").spawn() {
            Ok(_) => rep.old_install_removed = true,
            Err(e) => rep.notes.push(format!("Alte NEXUS-Installation konnte nicht entfernt werden: {e}. Du kannst sie über „Apps & Features“ deinstallieren.")),
        }
    }

    let _ = state.update_settings(|s| s.migrated_from_nexus = true);
    if rep.autostart_moved || rep.old_install_removed || !rep.notes.is_empty() {
        Some(rep)
    } else {
        None
    }
}
