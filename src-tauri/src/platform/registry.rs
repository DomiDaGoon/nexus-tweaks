//! Registry-Zugriff. HKCU wird direkt geschrieben, HKLM nur über
//! `reg.exe` mit UAC-Bestätigung (die App selbst läuft ohne Adminrechte).

use crate::error::{AppError, AppResult};
use crate::logic::text::is_safe_reg_part;
use crate::logic::tweaks::{Hive, Val};

fn check_parts(path: &str, name: &str) -> AppResult<()> {
    if !is_safe_reg_part(path) || (!name.is_empty() && !is_safe_reg_part(name)) {
        return Err(AppError::InvalidInput("Unzulässiger Registry-Pfad".into()));
    }
    Ok(())
}

#[cfg(windows)]
mod imp {
    use std::io::ErrorKind;

    use winreg::enums::*;
    use winreg::{RegKey, RegValue};

    use super::*;

    fn root(h: Hive) -> RegKey {
        match h {
            Hive::Hkcu => RegKey::predef(HKEY_CURRENT_USER),
            Hive::Hklm => RegKey::predef(HKEY_LOCAL_MACHINE),
        }
    }

    fn utf16(bytes: &[u8]) -> String {
        let u: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        String::from_utf16_lossy(&u).trim_end_matches('\0').to_string()
    }

    fn to_val(v: &RegValue) -> Val {
        match v.vtype {
            REG_DWORD if v.bytes.len() >= 4 => Val::Dword(u32::from_le_bytes([v.bytes[0], v.bytes[1], v.bytes[2], v.bytes[3]])),
            REG_SZ | REG_EXPAND_SZ => Val::Sz(utf16(&v.bytes)),
            REG_MULTI_SZ => Val::Sz(utf16(&v.bytes).split('\0').filter(|s| !s.is_empty()).collect::<Vec<_>>().join(",")),
            _ => Val::Bin(v.bytes.clone()),
        }
    }

    pub fn read(hive: Hive, path: &str, name: &str) -> AppResult<Val> {
        let key = match root(hive).open_subkey_with_flags(path, KEY_READ) {
            Ok(k) => k,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Val::Absent),
            Err(e) => return Err(AppError::System(format!("Registry lesen: {e}"))),
        };
        match key.get_raw_value(name) {
            Ok(v) => Ok(to_val(&v)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Val::Absent),
            Err(e) => Err(AppError::System(format!("Registry lesen: {e}"))),
        }
    }

    pub fn write_user(path: &str, name: &str, val: &Val) -> AppResult<()> {
        let hk = root(Hive::Hkcu);
        match val {
            Val::Absent => match hk.open_subkey_with_flags(path, KEY_SET_VALUE) {
                Ok(k) => match k.delete_value(name) {
                    Ok(()) => Ok(()),
                    Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
                    Err(e) => Err(AppError::System(format!("Registry löschen: {e}"))),
                },
                Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
                Err(e) => Err(AppError::System(format!("Registry öffnen: {e}"))),
            },
            _ => {
                let (key, _) = hk.create_subkey(path).map_err(|e| AppError::System(format!("Registry öffnen: {e}")))?;
                let r = match val {
                    Val::Dword(d) => key.set_value(name, d),
                    Val::Sz(s) => key.set_value(name, s),
                    Val::Bin(b) => key.set_raw_value(name, &RegValue { bytes: b.clone(), vtype: REG_BINARY }),
                    Val::Absent => unreachable!(),
                };
                r.map_err(|e| AppError::System(format!("Registry schreiben: {e}")))
            }
        }
    }

    pub fn values(hive: Hive, path: &str) -> AppResult<Vec<(String, Val)>> {
        let key = match root(hive).open_subkey_with_flags(path, KEY_READ) {
            Ok(k) => k,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(AppError::System(e.to_string())),
        };
        Ok(key.enum_values().filter_map(|r| r.ok()).map(|(n, v)| (n, to_val(&v))).collect())
    }

    pub fn subkeys(hive: Hive, path: &str) -> AppResult<Vec<String>> {
        let key = match root(hive).open_subkey_with_flags(path, KEY_READ) {
            Ok(k) => k,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(AppError::System(e.to_string())),
        };
        Ok(key.enum_keys().filter_map(|r| r.ok()).collect())
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    fn ns<T>() -> AppResult<T> {
        Err(AppError::NotSupported("Registry gibt es nur unter Windows".into()))
    }
    pub fn read(_: Hive, _: &str, _: &str) -> AppResult<Val> {
        ns()
    }
    pub fn write_user(_: &str, _: &str, _: &Val) -> AppResult<()> {
        ns()
    }
    pub fn values(_: Hive, _: &str) -> AppResult<Vec<(String, Val)>> {
        ns()
    }
    pub fn subkeys(_: Hive, _: &str) -> AppResult<Vec<String>> {
        ns()
    }
}

pub fn read(hive: Hive, path: &str, name: &str) -> AppResult<Val> {
    check_parts(path, name)?;
    imp::read(hive, path, name)
}

pub fn read_string(hive: Hive, path: &str, name: &str) -> Option<String> {
    match read(hive, path, name) {
        Ok(Val::Sz(s)) if !s.is_empty() => Some(s),
        _ => None,
    }
}

pub fn values(hive: Hive, path: &str) -> AppResult<Vec<(String, Val)>> {
    check_parts(path, "")?;
    imp::values(hive, path)
}

pub fn subkeys(hive: Hive, path: &str) -> AppResult<Vec<String>> {
    check_parts(path, "")?;
    imp::subkeys(hive, path)
}

/// Schreibt einen Wert. HKLM erfordert eine UAC-Bestätigung.
pub fn write(hive: Hive, path: &str, name: &str, val: &Val) -> AppResult<()> {
    check_parts(path, name)?;
    match hive {
        Hive::Hkcu => imp::write_user(path, name, val),
        Hive::Hklm => write_elevated(path, name, val),
    }
}

fn write_elevated(path: &str, name: &str, val: &Val) -> AppResult<()> {
    let key = format!("\"HKLM\\{path}\"");
    let args = match val {
        Val::Absent => {
            if imp::read(Hive::Hklm, path, name)? == Val::Absent {
                return Ok(());
            }
            format!("delete {key} /v \"{name}\" /f")
        }
        Val::Dword(d) => format!("add {key} /v \"{name}\" /t REG_DWORD /d {d} /f"),
        Val::Sz(s) => {
            if !is_safe_reg_part(s) && !s.is_empty() {
                return Err(AppError::InvalidInput("Unzulässiger Registry-Wert".into()));
            }
            format!("add {key} /v \"{name}\" /t REG_SZ /d \"{s}\" /f")
        }
        Val::Bin(b) => {
            let hex: String = b.iter().map(|x| format!("{x:02X}")).collect();
            format!("add {key} /v \"{name}\" /t REG_BINARY /d {hex} /f")
        }
    };
    super::run_elevated("reg.exe", &args)
}
