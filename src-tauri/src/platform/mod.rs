//! Systemnahe Hilfen: versteckte Prozessaufrufe und UAC-Erhöhung.
//!
//! Es werden ausschließlich fest im Code definierte Windows-Programme mit
//! validierten Argumenten gestartet (powercfg, reg, netsh, ipconfig, explorer,
//! nvidia-smi). Das Frontend kann keine Befehle übergeben.

pub mod display;
pub mod powercfg;
pub mod registry;

use std::process::{Command, Output};

use crate::error::{AppError, AppResult};
use crate::logic::text::{decode_console, powershell_encoded};

/// Erstellt einen Befehl ohne sichtbares Konsolenfenster.
pub fn command(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

/// Führt ein Programm aus und liefert stdout (dekodiert). Fehlercode → Fehler mit stderr/stdout.
pub fn run(program: &str, args: &[&str]) -> AppResult<String> {
    let out: Output = command(program)
        .args(args)
        .output()
        .map_err(|e| AppError::System(format!("{program} konnte nicht gestartet werden: {e}")))?;
    let stdout = decode_console(&out.stdout);
    if out.status.success() {
        Ok(stdout)
    } else {
        let err = decode_console(&out.stderr);
        let msg = if err.trim().is_empty() { stdout } else { err };
        Err(AppError::System(format!("{program}: {}", msg.trim())))
    }
}

/// Startet `program` mit `args` über UAC als Administrator und wartet auf das Ende.
/// Nutzt `-EncodedCommand`, damit keine Quoting-Lücken entstehen.
pub fn run_elevated(program: &str, args: &str) -> AppResult<()> {
    let script = format!(
        "$ErrorActionPreference='Stop'; $p = Start-Process -FilePath {} -ArgumentList {} -Verb RunAs -WindowStyle Hidden -Wait -PassThru; exit $p.ExitCode",
        crate::logic::text::ps_quote(program),
        crate::logic::text::ps_quote(args)
    );
    let out = command("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &powershell_encoded(&script)])
        .output()
        .map_err(|e| AppError::System(format!("PowerShell konnte nicht gestartet werden: {e}")))?;
    if out.status.success() {
        Ok(())
    } else {
        let err = decode_console(&out.stderr);
        if err.contains("cancel") || err.contains("abgebrochen") || err.contains("1223") {
            Err(AppError::Cancelled("Administratorfreigabe wurde abgelehnt".into()))
        } else {
            Err(AppError::System(format!(
                "Ausführung mit Adminrechten fehlgeschlagen (Code {:?}). {}",
                out.status.code(),
                err.lines().next().unwrap_or("")
            )))
        }
    }
}

/// Öffnet den Explorer und markiert die Datei bzw. öffnet den Ordner.
pub fn reveal_in_explorer(path: &std::path::Path) -> AppResult<()> {
    if !path.exists() {
        return Err(AppError::InvalidInput("Pfad existiert nicht".into()));
    }
    let arg = if path.is_dir() { path.display().to_string() } else { format!("/select,{}", path.display()) };
    // explorer.exe liefert auch bei Erfolg oft Exit-Code 1 – daher nur Startfehler prüfen.
    command("explorer.exe")
        .arg(arg)
        .spawn()
        .map(|_| ())
        .map_err(|e| AppError::System(e.to_string()))
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Kurze, eindeutige ID (Zeit + Zähler), ohne zusätzliche Crates.
pub fn new_id(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    format!("{prefix}-{:x}-{:x}", now_ms(), COUNTER.fetch_add(1, Ordering::Relaxed))
}

pub fn env_path(var: &str) -> Option<std::path::PathBuf> {
    std::env::var_os(var).filter(|v| !v.is_empty()).map(std::path::PathBuf::from)
}
