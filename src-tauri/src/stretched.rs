//! Rest des entfernten Moduls „True Stretched“ (1.3.x).
//!
//! Das Modul wurde in 1.3.2 auf Wunsch entfernt. Erhalten bleibt nur:
//! - die Wiederherstellung einer unbestätigten Auflösung nach einem Absturz,
//! - (in `safety/ops.rs`) das Rückgängigmachen dauerhaft gespeicherter Auflösungen
//!   über das Restore Center.

use std::path::Path;

use crate::platform::display::{self, check_device};

fn marker(dir: &Path) -> std::path::PathBuf {
    dir.join("display-pending.txt")
}

/// Beim App-Start: unbestätigte Änderung aus einer früheren Sitzung zurücksetzen.
pub fn recover(dir: &Path) -> Option<String> {
    let device = std::fs::read_to_string(marker(dir)).ok()?;
    let device = device.trim().to_string();
    let _ = std::fs::remove_file(marker(dir));
    check_device(&device).ok()?;
    match display::restore_saved(&device) {
        Ok(()) => Some(format!("Eine unbestätigte Auflösung auf {device} wurde zurückgesetzt.")),
        Err(e) => Some(format!("Unbestätigte Auflösung auf {device} konnte nicht zurückgesetzt werden: {e}. Ein Neustart stellt sie wieder her.")),
    }
}
