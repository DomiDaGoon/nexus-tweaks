//! Lesen/Schreiben aller Änderungsziele.

use crate::error::{AppError, AppResult};
use crate::logic::tweaks::{Target, Val};
use crate::network;
use crate::platform::{powercfg, registry};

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
    }
}

pub fn write(t: &Target, v: &Val) -> AppResult<()> {
    match (t, v) {
        (Target::Reg { hive, path, name }, v) => registry::write(*hive, path, name, v),
        (Target::Power { scheme: Some(s), subgroup, setting }, Val::Dword(d)) => powercfg::write_ac(s, subgroup, setting, *d),
        (Target::ActiveScheme, Val::Sz(g)) => powercfg::set_active(g),
        (Target::Dns { adapter }, Val::Sz(s)) => network::dns_write(adapter, s),
        _ => Err(AppError::Internal(format!("Unpassender Wert {} für {}", v.display(), t.describe()))),
    }
}
