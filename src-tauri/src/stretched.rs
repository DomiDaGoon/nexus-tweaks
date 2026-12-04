//! True Stretched – sicheres Anwenden von Auflösungen.
//!
//! 1. Modus muss vom Treiber angeboten werden (Liste aus `EnumDisplaySettingsExW`).
//! 2. Der Treiber prüft ihn (`CDS_TEST`).
//! 3. Er wird nur **dynamisch** gesetzt; die gespeicherte Auflösung bleibt unangetastet.
//! 4. Ein Backend-Watchdog setzt nach 15 s ohne Bestätigung automatisch zurück –
//!    unabhängig davon, ob die Oberfläche noch reagiert.
//! 5. Stürzt die ganze App ab, liegt eine Merkdatei vor; beim nächsten Start wird
//!    zurückgesetzt. Ein Windows-Neustart stellt die gespeicherte Auflösung ohnehin her.
//! 6. „Dauerhaft speichern“ läuft über die Safety-Engine (Journal, Undo im Restore Center).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::error::{lock, AppError, AppResult};
use crate::logic::display::{format_mode, pick_hz, Mode};
use crate::logic::tweaks::{Target, Val};
use crate::platform::display::{self, check_device, Scaling};
use crate::platform::{new_id, now_ms};
use crate::state::AppState;

pub const CONFIRM_SECS: u64 = 15;

struct Pending {
    token: String,
    device: String,
    mode: Mode,
}

#[derive(Default)]
pub struct StretchState {
    pending: Mutex<Option<Pending>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingDto {
    pub token: String,
    pub device: String,
    pub width: u32,
    pub height: u32,
    pub hz: u32,
    pub deadline_ms: u64,
}

fn marker(dir: &Path) -> PathBuf {
    dir.join("display-pending.txt")
}

fn clear_marker(dir: &Path) {
    let _ = std::fs::remove_file(marker(dir));
}

/// Beim App-Start: unbestätigte Änderung aus einer abgestürzten Sitzung zurücksetzen.
pub fn recover(dir: &Path) -> Option<String> {
    let device = std::fs::read_to_string(marker(dir)).ok()?;
    let device = device.trim().to_string();
    clear_marker(dir);
    if check_device(&device).is_err() {
        return None;
    }
    match display::restore_saved(&device) {
        Ok(()) => Some(format!("Eine unbestätigte Auflösung auf {device} wurde nach dem letzten Beenden zurückgesetzt.")),
        Err(e) => Some(format!("Unbestätigte Auflösung auf {device} konnte nicht zurückgesetzt werden: {e}. Ein Neustart stellt sie wieder her.")),
    }
}

/// Zurücksetzen einer laufenden Vorschau (falls vorhanden).
fn revert_locked(slot: &mut Option<Pending>, dir: &Path) -> AppResult<()> {
    if let Some(p) = slot.take() {
        clear_marker(dir);
        display::restore_saved(&p.device)?;
    }
    Ok(())
}

pub fn apply(
    app: &AppHandle,
    state: &Arc<AppState>,
    device: &str,
    width: u32,
    height: u32,
    hz: Option<u32>,
    scaling: &str,
) -> AppResult<PendingDto> {
    check_device(device)?;
    let scaling = Scaling::parse(scaling)?;
    let info = display::list()?
        .into_iter()
        .find(|d| d.device == device)
        .ok_or_else(|| AppError::InvalidInput("Bildschirm nicht gefunden".into()))?;
    let modes: Vec<Mode> = info.modes.iter().map(|m| Mode { width: m.width, height: m.height, hz: m.hz }).collect();
    let hz = pick_hz(&modes, width, height, hz).ok_or_else(|| {
        AppError::NotSupported(format!(
            "{width}×{height}{} wird von diesem Bildschirm/Treiber nicht angeboten. Lege die Auflösung zuerst in der Software deines Grafiktreibers als benutzerdefinierte Auflösung an.",
            hz.map(|h| format!(" @ {h} Hz")).unwrap_or_default()
        ))
    })?;
    let mode = Mode { width, height, hz };

    let mut slot = lock(&state.stretch.pending);
    revert_locked(&mut slot, &state.data_dir)?;
    // Merkdatei VOR der Änderung schreiben – für den Absturzfall.
    std::fs::write(marker(&state.data_dir), device)?;
    if let Err(e) = display::set(device, mode, scaling, false) {
        clear_marker(&state.data_dir);
        return Err(e);
    }
    let token = new_id("disp");
    *slot = Some(Pending { token: token.clone(), device: device.into(), mode });
    drop(slot);

    // Watchdog
    let (st, tk, handle) = (state.clone(), token.clone(), app.clone());
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(CONFIRM_SECS));
        let mut slot = lock(&st.stretch.pending);
        if slot.as_ref().map(|p| p.token == tk).unwrap_or(false) {
            let msg = match revert_locked(&mut slot, &st.data_dir) {
                Ok(()) => "Keine Bestätigung – die vorherige Auflösung wurde automatisch wiederhergestellt.".to_string(),
                Err(e) => format!("Automatisches Zurücksetzen fehlgeschlagen: {e}. Ein Neustart stellt die gespeicherte Auflösung wieder her."),
            };
            let _ = handle.emit("wrath://display-reverted", msg);
        }
    });

    Ok(PendingDto { token, device: device.into(), width, height, hz, deadline_ms: now_ms() + CONFIRM_SECS * 1000 })
}

/// Bestätigt die Vorschau. `persist = true` speichert dauerhaft (übersteht Neustarts, im Restore Center rückgängig machbar).
pub fn confirm(state: &AppState, token: &str, persist: bool) -> AppResult<()> {
    let mut slot = lock(&state.stretch.pending);
    let p = match slot.as_ref() {
        Some(p) if p.token == token => slot.take().unwrap(),
        _ => return Err(AppError::InvalidInput("Die Vorschau ist abgelaufen und wurde bereits zurückgesetzt".into())),
    };
    clear_marker(&state.data_dir);
    drop(slot);
    if persist {
        let title = format!("Auflösung {}×{} @ {} Hz auf {}", p.mode.width, p.mode.height, p.mode.hz, p.device);
        state.safety.apply(
            &new_id("display"),
            &format!("display:{}", p.device),
            &title,
            Target::DisplayMode { device: p.device.clone() },
            Val::Sz(format_mode(p.mode)),
        )?;
    }
    Ok(())
}

pub fn revert(state: &AppState, token: &str) -> AppResult<()> {
    let mut slot = lock(&state.stretch.pending);
    if slot.as_ref().map(|p| p.token == token).unwrap_or(false) {
        revert_locked(&mut slot, &state.data_dir)?;
    }
    Ok(())
}
