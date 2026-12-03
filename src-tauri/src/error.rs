use std::fmt;

use serde::{Serialize, Serializer};

/// Einheitlicher Fehlertyp für alle Commands.
/// Wird als lesbarer String an das Frontend serialisiert.
#[derive(Debug)]
pub enum AppError {
    InvalidInput(String),
    System(String),
    NotSupported(String),
    Cancelled(String),
    Internal(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::InvalidInput(m) => write!(f, "Ungültige Eingabe: {m}"),
            AppError::System(m) => write!(f, "Systemfehler: {m}"),
            AppError::NotSupported(m) => write!(f, "Nicht unterstützt: {m}"),
            AppError::Cancelled(m) => write!(f, "Abgebrochen: {m}"),
            AppError::Internal(m) => write!(f, "Interner Fehler: {m}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::System(e.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        AppError::Internal(format!("JSON: {e}"))
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;

/// Für Mutex-Locks: vergiftete Locks werden wiederhergestellt statt zu paniken.
pub fn lock<T>(m: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}
