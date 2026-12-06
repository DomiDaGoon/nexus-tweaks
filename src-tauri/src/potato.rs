//! Rest of the removed "Fortnite Potato" module (1.4.0).
//! Only kept so that changes made with 1.4.0 can still be undone in the Restore Center.
//! Writes nothing on its own; only the safety engine calls it for an undo.

use std::path::{Path, PathBuf};

use crate::error::{AppError, AppResult};
use crate::logic::ini;
use crate::logic::tweaks::Val;
use crate::platform::env_path;

/// Keys that 1.4.0 could change.
const KEYS: &[&str] = &[
    "sg.ResolutionQuality", "sg.ViewDistanceQuality", "sg.ShadowQuality", "sg.AntiAliasingQuality", "sg.TextureQuality",
    "sg.EffectsQuality", "sg.PostProcessQuality", "sg.FoliageQuality", "sg.GlobalIlluminationQuality", "sg.ReflectionQuality",
    "bUseVSync", "FrameRateLimit", "bMotionBlur",
];

pub fn settings_path() -> Option<PathBuf> {
    env_path("LOCALAPPDATA").map(|p| p.join(r"FortniteGame\Saved\Config\WindowsClient\GameUserSettings.ini"))
}

/// May the safety engine write this key in this file?
pub fn is_allowed(file: &str, key: &str) -> bool {
    settings_path().map(|p| p.display().to_string() == file).unwrap_or(false) && KEYS.contains(&key)
}

fn read_file(p: &Path) -> AppResult<String> {
    let bytes = std::fs::read(p)?;
    // Unreal stores UTF-8 (sometimes with BOM); the BOM is kept when writing back.
    String::from_utf8(bytes).map_err(|_| AppError::System("GameUserSettings.ini is not readable as UTF-8".into()))
}

pub fn read_value(file: &str, section: Option<&str>, key: &str) -> AppResult<Val> {
    let text = read_file(Path::new(file))?;
    Ok(ini::get(&text, section, key).map(Val::Sz).unwrap_or(Val::Absent))
}

pub fn write_value(file: &str, section: Option<&str>, key: &str, value: &str) -> AppResult<()> {
    if !is_allowed(file, key) {
        return Err(AppError::InvalidInput("This setting may not be changed".into()));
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

fn preflight(p: &Path) -> AppResult<()> {
    let meta = std::fs::metadata(p).map_err(|_| AppError::NotSupported("GameUserSettings.ini not found".into()))?;
    if meta.permissions().readonly() {
        return Err(AppError::InvalidInput("GameUserSettings.ini is read-only. Remove the read-only flag first.".into()));
    }
    Ok(())
}
