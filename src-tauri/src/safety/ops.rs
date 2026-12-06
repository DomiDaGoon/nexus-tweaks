//! Lesen/Schreiben aller Änderungsziele.

use crate::error::{AppError, AppResult};
use crate::logic::tweaks::{field_get, field_set, Target, Val};
use crate::network;
use crate::logic::display::{format_mode, parse_mode};
use crate::platform::{display, powercfg, registry};

/// Ersetzt „aktives Schema“ durch die konkrete GUID, damit ein späteres
/// Rückgängigmachen das richtige Schema trifft – auch nach einem Planwechsel.
pub fn resolve(t: Target) -> AppResult<Target> {
    Ok(match t {
        Target::Power { scheme: None, subgroup, setting } => Target::Power { scheme: Some(powercfg::active()?), subgroup, setting },
        other => other,
    })
}

pub fn read(t: &Target) -> AppResult<Val> {
    match t {
        Target::Reg { hive, path, name } => registry::read(*hive, path, name),
        Target::Power { scheme, subgroup, setting } => {
            let s = match scheme {
                Some(s) => s.clone(),
                None => powercfg::active()?,
            };
            powercfg::read_ac(&s, subgroup, setting).map(Val::Dword)
        }
        Target::ActiveScheme => powercfg::active().map(Val::Sz),
        Target::Dns { adapter } => network::dns_read(adapter).map(Val::Sz),
        Target::DisplayMode { device } => display::saved_mode(device).map(|m| Val::Sz(format_mode(m))),
        Target::IniValue { file, section, key } => crate::potato::read_value(file, section.as_deref(), key),
        Target::RegField { hive, path, name, field } => match registry::read(*hive, path, name)? {
            Val::Sz(s) => Ok(field_get(&s, field).map(Val::Sz).unwrap_or(Val::Absent)),
            Val::Absent => Ok(Val::Absent),
            other => Err(AppError::Internal(format!("Unexpected value {} for {}", other.display(), t.describe()))),
        },
    }
}

pub fn write(t: &Target, v: &Val) -> AppResult<()> {
    match (t, v) {
        (Target::Reg { hive, path, name }, v) => registry::write(*hive, path, name, v),
        (Target::Power { scheme: Some(s), subgroup, setting }, Val::Dword(d)) => powercfg::write_ac(s, subgroup, setting, *d),
        (Target::ActiveScheme, Val::Sz(g)) => powercfg::set_active(g),
        (Target::Dns { adapter }, Val::Sz(s)) => network::dns_write(adapter, s),
        (Target::DisplayMode { device }, Val::Sz(s)) => {
            display::check_device(device)?;
            let m = parse_mode(s).ok_or_else(|| AppError::InvalidInput(format!("Invalid mode {s}")))?;
            display::set(device, m, display::Scaling::Keep, true)
        }
        (Target::IniValue { file, section, key }, Val::Sz(s)) => crate::potato::write_value(file, section.as_deref(), key, s),
        (Target::RegField { hive, path, name, field }, v @ (Val::Sz(_) | Val::Absent)) => {
            let whole = match registry::read(*hive, path, name)? {
                Val::Sz(s) => s,
                _ => String::new(),
            };
            let value = match v {
                Val::Sz(s) => Some(s.as_str()),
                _ => None,
            };
            let new = field_set(&whole, field, value);
            registry::write(*hive, path, name, &if new.is_empty() { Val::Absent } else { Val::Sz(new) })
        }
        _ => Err(AppError::Internal(format!("Unexpected value {} for {}", v.display(), t.describe()))),
    }
}
