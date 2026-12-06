//! License check. Keys are signed offline with the publisher's private key
//! (`tools/keygen`, kept in `keys/`, never uploaded). The app only holds the
//! public key, so it can verify keys but never create them.
//! The key is entered once and stored in the app data folder; it survives updates.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};
use crate::logic::license::{hex_decode, parse_key, signed_message};

/// Public key (hex) written by `tools/keygen init`.
const PUBLIC_KEY_HEX: &str = include_str!("../license.pub");
/// Key ids that were refunded or leaked. Add the id (shown in Settings) and ship an update.
const REVOKED: &[&str] = &[];

static ACTIVE: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseStatus {
    pub active: bool,
    /// Key id for support, e.g. "3F2A…" – never the whole key.
    pub key_id: Option<String>,
    pub configured: bool,
}

#[derive(Serialize, Deserialize)]
struct Stored {
    key: String,
}

fn file(dir: &Path) -> PathBuf {
    dir.join("license.json")
}

fn public_key() -> Option<VerifyingKey> {
    let bytes = hex_decode::<32>(PUBLIC_KEY_HEX)?;
    VerifyingKey::from_bytes(&bytes).ok()
}

/// Checks a key; returns its id on success.
pub fn verify(key: &str) -> AppResult<String> {
    let pk = public_key().ok_or_else(|| AppError::NotSupported("License check is not configured in this build".into()))?;
    let (payload, raw, sig) = parse_key(key).ok_or_else(|| AppError::InvalidInput("This is not a valid WRATH key".into()))?;
    let sig = Signature::from_bytes(&sig);
    pk.verify_strict(&signed_message(&raw), &sig).map_err(|_| AppError::InvalidInput("This is not a valid WRATH key".into()))?;
    let id = payload.id_hex();
    if REVOKED.contains(&id.as_str()) {
        return Err(AppError::InvalidInput("This key has been deactivated".into()));
    }
    Ok(id)
}

/// Called once at startup.
pub fn load(dir: &Path) -> LicenseStatus {
    let id = std::fs::read_to_string(file(dir))
        .ok()
        .and_then(|s| serde_json::from_str::<Stored>(&s).ok())
        .and_then(|s| verify(&s.key).ok());
    ACTIVE.store(id.is_some(), Ordering::SeqCst);
    LicenseStatus { active: id.is_some(), key_id: id, configured: public_key().is_some() }
}

pub fn activate(dir: &Path, key: &str) -> AppResult<LicenseStatus> {
    let id = verify(key)?;
    let tmp = dir.join("license.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&Stored { key: key.trim().to_string() }).map_err(|e| AppError::Internal(e.to_string()))?)?;
    std::fs::rename(&tmp, file(dir))?;
    ACTIVE.store(true, Ordering::SeqCst);
    Ok(LicenseStatus { active: true, key_id: Some(id), configured: true })
}

pub fn is_active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

/// Guard for everything that changes the system.
pub fn require() -> AppResult<()> {
    if is_active() {
        Ok(())
    } else {
        Err(AppError::InvalidInput("Please activate WRATH TWEAKS with your license key first".into()))
    }
}
