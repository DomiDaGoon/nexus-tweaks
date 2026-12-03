//! Energieschemata und -optionen über `powercfg` (keine Adminrechte nötig).

use crate::error::{AppError, AppResult};
use crate::logic::power::{first_guid, parse_list, parse_query_ac, PowerPlan};
use crate::logic::text::is_guid;

use super::run;

fn check_guid(g: &str) -> AppResult<()> {
    if is_guid(g) {
        Ok(())
    } else {
        Err(AppError::InvalidInput(format!("Ungültige GUID: {g}")))
    }
}

pub fn list() -> AppResult<Vec<PowerPlan>> {
    Ok(parse_list(&run("powercfg.exe", &["/list"])?))
}

pub fn active() -> AppResult<String> {
    first_guid(&run("powercfg.exe", &["/getactivescheme"])?)
        .ok_or_else(|| AppError::System("Aktives Energieschema nicht lesbar".into()))
}

pub fn set_active(guid: &str) -> AppResult<()> {
    check_guid(guid)?;
    run("powercfg.exe", &["/setactive", guid]).map(|_| ())
}

/// Legt eine Kopie eines (ggf. versteckten) Standardschemas an und liefert die neue GUID.
pub fn duplicate(template: &str) -> AppResult<String> {
    check_guid(template)?;
    let out = run("powercfg.exe", &["-duplicatescheme", template])?;
    first_guid(&out).ok_or_else(|| AppError::System("Neues Schema wurde nicht angelegt".into()))
}

pub fn read_ac(scheme: &str, sub: &str, setting: &str) -> AppResult<u32> {
    check_guid(scheme)?;
    check_guid(sub)?;
    check_guid(setting)?;
    let out = run("powercfg.exe", &["/q", scheme, sub, setting])?;
    parse_query_ac(&out).ok_or_else(|| AppError::System("Energieoption nicht lesbar (auf diesem System evtl. nicht vorhanden)".into()))
}

pub fn write_ac(scheme: &str, sub: &str, setting: &str, value: u32) -> AppResult<()> {
    check_guid(scheme)?;
    check_guid(sub)?;
    check_guid(setting)?;
    let v = value.to_string();
    run("powercfg.exe", &["/setacvalueindex", scheme, sub, setting, &v])?;
    // Änderungen am aktiven Schema werden erst nach erneutem Aktivieren wirksam.
    if active().map(|a| a == scheme).unwrap_or(false) {
        set_active(scheme)?;
    }
    Ok(())
}
