//! Display-Modi über die dokumentierte Win32-API (seit 1.3.2 nur noch für
//! Restore-Center-Undo und Absturz-Wiederherstellung genutzt).
//!
//! (`EnumDisplayDevicesW`, `EnumDisplaySettingsExW`, `ChangeDisplaySettingsExW`).
//!
//! Sicherheitsprinzip: Eine neue Auflösung wird zuerst **dynamisch** gesetzt
//! (ohne `CDS_UPDATEREGISTRY`). Die in der Registry gespeicherte Auflösung bleibt
//! unverändert – Zurücksetzen (`ChangeDisplaySettingsExW(gerät, NULL, …)`) und jeder
//! Neustart stellen sie wieder her. Erst nach Bestätigung wird dauerhaft gespeichert.

use serde::Serialize;

use crate::error::{AppError, AppResult};
use crate::logic::display::Mode;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayInfo {
    /// Gerätename, z. B. `\\.\DISPLAY1` – Schlüssel für alle Aktionen.
    pub device: String,
    pub adapter: String,
    pub monitor: Option<String>,
    pub primary: bool,
    pub current: Option<ModeDto>,
    pub saved: Option<ModeDto>,
    /// Größte angebotene Auflösung – in der Regel die native.
    pub native: Option<ModeDto>,
    pub modes: Vec<ModeDto>,
    /// 0 = Standard, 1 = Strecken, 2 = Zentriert, `None` = vom Treiber nicht gemeldet.
    pub fixed_output: Option<u32>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ModeDto {
    pub width: u32,
    pub height: u32,
    pub hz: u32,
}

impl From<Mode> for ModeDto {
    fn from(m: Mode) -> Self {
        Self { width: m.width, height: m.height, hz: m.hz }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scaling {
    /// Skalierungsfeld nicht setzen – Treiber/Windows entscheiden.
    Keep,
    Default,
    Stretch,
    Center,
}

impl Scaling {
    pub fn parse(s: &str) -> AppResult<Self> {
        Ok(match s {
            "keep" => Scaling::Keep,
            "default" => Scaling::Default,
            "stretch" => Scaling::Stretch,
            "center" => Scaling::Center,
            _ => return Err(AppError::InvalidInput("Unbekannter Skalierungsmodus".into())),
        })
    }
}

#[cfg(windows)]
mod imp {
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Graphics::Gdi::{
        ChangeDisplaySettingsExW, EnumDisplayDevicesW, EnumDisplaySettingsExW, DEVMODEW, DISPLAY_DEVICEW,
    };

    use super::*;

    // Werte aus wingdi.h – hier explizit, damit sie nicht von Crate-Versionen abhängen.
    const ENUM_CURRENT_SETTINGS: u32 = 0xFFFF_FFFF;
    const ENUM_REGISTRY_SETTINGS: u32 = 0xFFFF_FFFE;
    const DM_BITSPERPEL: u32 = 0x0004_0000;
    const DM_PELSWIDTH: u32 = 0x0008_0000;
    const DM_PELSHEIGHT: u32 = 0x0010_0000;
    const DM_DISPLAYFREQUENCY: u32 = 0x0040_0000;
    const DM_DISPLAYFIXEDOUTPUT: u32 = 0x2000_0000;
    const CDS_UPDATEREGISTRY: u32 = 0x0000_0001;
    const CDS_TEST: u32 = 0x0000_0002;
    const DISP_CHANGE_SUCCESSFUL: i32 = 0;
    const DISPLAY_DEVICE_ATTACHED_TO_DESKTOP: u32 = 0x0000_0001;
    const DISPLAY_DEVICE_PRIMARY_DEVICE: u32 = 0x0000_0004;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn from_wide(buf: &[u16]) -> String {
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end])
    }

    fn new_devmode() -> DEVMODEW {
        // SAFETY: DEVMODEW ist ein reines C-Struct ohne Referenzen; Nullinitialisierung ist gültig.
        let mut dm: DEVMODEW = unsafe { std::mem::zeroed() };
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        dm
    }

    fn mode_of(dm: &DEVMODEW) -> Mode {
        Mode { width: dm.dmPelsWidth, height: dm.dmPelsHeight, hz: dm.dmDisplayFrequency }
    }

    fn query(device: &[u16], index: u32) -> Option<DEVMODEW> {
        let mut dm = new_devmode();
        // SAFETY: gültiger, nullterminierter Gerätename und korrekt initialisiertes DEVMODEW.
        let ok = unsafe { EnumDisplaySettingsExW(device.as_ptr(), index, &mut dm, 0) };
        (ok != 0).then_some(dm)
    }

    pub fn list() -> AppResult<Vec<DisplayInfo>> {
        let mut out = Vec::new();
        for i in 0..32u32 {
            // SAFETY: Struct-Größe gesetzt; Aufruf schreibt nur in `dd`.
            let mut dd: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
            dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
            if unsafe { EnumDisplayDevicesW(null(), i, &mut dd, 0) } == 0 {
                break;
            }
            if dd.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP == 0 {
                continue;
            }
            let device = from_wide(&dd.DeviceName);
            let dev_w = wide(&device);
            let mut mon: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
            mon.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
            let monitor = (unsafe { EnumDisplayDevicesW(dev_w.as_ptr(), 0, &mut mon, 0) } != 0)
                .then(|| from_wide(&mon.DeviceString))
                .filter(|s| !s.is_empty());

            let current_dm = query(&dev_w, ENUM_CURRENT_SETTINGS);
            let fixed_output = current_dm.as_ref().and_then(|dm| {
                (dm.dmFields & DM_DISPLAYFIXEDOUTPUT != 0)
                    // SAFETY: Bei Anzeigegeräten ist der Display-Zweig der Union aktiv.
                    .then(|| unsafe { dm.Anonymous1.Anonymous2.dmDisplayFixedOutput })
            });
            let mut modes: Vec<Mode> = Vec::new();
            let mut idx = 0u32;
            while let Some(dm) = query(&dev_w, idx) {
                if dm.dmBitsPerPel >= 24 {
                    let m = mode_of(&dm);
                    if m.width >= 640 && m.height >= 480 && !modes.contains(&m) {
                        modes.push(m);
                    }
                }
                idx += 1;
                if idx > 4000 {
                    break;
                }
            }
            modes.sort_by(|a, b| (b.width * b.height, b.hz).cmp(&(a.width * a.height, a.hz)));
            out.push(DisplayInfo {
                adapter: from_wide(&dd.DeviceString),
                monitor,
                primary: dd.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE != 0,
                current: current_dm.as_ref().map(|d| mode_of(d).into()),
                saved: query(&dev_w, ENUM_REGISTRY_SETTINGS).map(|d| mode_of(&d).into()),
                native: modes.first().copied().map(Into::into),
                modes: modes.into_iter().map(Into::into).collect(),
                fixed_output,
                device,
            });
        }
        out.sort_by_key(|d| !d.primary);
        Ok(out)
    }

    fn check(code: i32, what: &str) -> AppResult<()> {
        if code == DISP_CHANGE_SUCCESSFUL {
            return Ok(());
        }
        let reason = match code {
            1 => "Neustart erforderlich",
            -1 => "Treiber hat den Modus abgelehnt",
            -2 => "Modus wird nicht unterstützt",
            -3 => "Einstellung konnte nicht in der Registry gespeichert werden",
            -4 => "Ungültige Parameter",
            -5 => "Ungültige Flags",
            -6 => "Bildschirm ist an einen anderen Modus gebunden",
            _ => "Unbekannter Fehler",
        };
        Err(AppError::System(format!("{what}: {reason} (Code {code})")))
    }

    pub fn set(device: &str, m: Mode, scaling: Scaling, persist: bool) -> AppResult<()> {
        let dev_w = wide(device);
        let mut dm = new_devmode();
        dm.dmPelsWidth = m.width;
        dm.dmPelsHeight = m.height;
        dm.dmDisplayFrequency = m.hz;
        dm.dmBitsPerPel = 32;
        dm.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY | DM_BITSPERPEL;
        if scaling != Scaling::Keep {
            dm.dmFields |= DM_DISPLAYFIXEDOUTPUT;
            // Schreiben in ein Union-Feld ist sicher (nur Lesen erfordert `unsafe`).
            dm.Anonymous1.Anonymous2.dmDisplayFixedOutput = match scaling {
                Scaling::Stretch => 1,
                Scaling::Center => 2,
                _ => 0,
            };
        }
        // Erst testen – der Treiber prüft, ob der Modus wirklich möglich ist.
        let test = unsafe { ChangeDisplaySettingsExW(dev_w.as_ptr(), &dm, null_mut(), CDS_TEST, null()) };
        check(test, "Prüfung")?;
        let flags = if persist { CDS_UPDATEREGISTRY } else { 0 };
        let code = unsafe { ChangeDisplaySettingsExW(dev_w.as_ptr(), &dm, null_mut(), flags, null()) };
        check(code, "Anwenden")
    }

    /// Stellt die in der Registry gespeicherte Auflösung wieder her.
    pub fn restore_saved(device: &str) -> AppResult<()> {
        let dev_w = wide(device);
        let code = unsafe { ChangeDisplaySettingsExW(dev_w.as_ptr(), null(), null_mut(), 0, null()) };
        check(code, "Zurücksetzen")
    }

    pub fn saved_mode(device: &str) -> AppResult<Mode> {
        query(&wide(device), ENUM_REGISTRY_SETTINGS)
            .map(|d| mode_of(&d))
            .ok_or_else(|| AppError::System(format!("Gespeicherter Modus von {device} nicht lesbar")))
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    fn ns<T>() -> AppResult<T> {
        Err(AppError::NotSupported("Display-Verwaltung gibt es nur unter Windows".into()))
    }
    pub fn list() -> AppResult<Vec<DisplayInfo>> {
        ns()
    }
    pub fn set(_: &str, _: Mode, _: Scaling, _: bool) -> AppResult<()> {
        ns()
    }
    pub fn restore_saved(_: &str) -> AppResult<()> {
        ns()
    }
    pub fn saved_mode(_: &str) -> AppResult<Mode> {
        ns()
    }
}

#[allow(unused_imports)]
pub use imp::{list, restore_saved, saved_mode, set};

/// Gerätename prüfen: nur `\\.\DISPLAYn`, wie von Windows geliefert.
pub fn check_device(device: &str) -> AppResult<()> {
    let ok = device
        .strip_prefix(r"\\.\DISPLAY")
        .map(|n| !n.is_empty() && n.len() <= 3 && n.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or(false);
    if ok {
        Ok(())
    } else {
        Err(AppError::InvalidInput("Unbekannter Bildschirm".into()))
    }
}
