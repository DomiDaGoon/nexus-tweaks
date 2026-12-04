//! Persistente App-Einstellungen (settings.json im App-Datenordner).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::AppResult;
use crate::logic::settings::{DEFAULT_HISTORY_SECS, DEFAULT_INTERVAL_MS};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomGame {
    pub id: String,
    pub name: String,
    pub exe: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayPreset {
    pub id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub refresh: Option<u32>,
    pub category: String,
    #[serde(default)]
    pub comment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSession {
    pub session_id: String,
    pub profile_id: String,
    pub started_ms: u64,
    /// true = automatisch durch Spielstart aktiviert.
    pub auto: bool,
    pub game: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub monitoring_interval_ms: u64,
    pub history_secs: u64,
    pub latency_host: String,
    pub latency_port: u16,
    pub auto_gaming_enabled: bool,
    pub auto_gaming_profile: String,
    /// Spiel-ID → Profil-ID
    pub game_profiles: HashMap<String, String>,
    pub custom_profile: Vec<String>,
    pub favorites: Vec<String>,
    pub custom_games: Vec<CustomGame>,
    pub session: Option<ActiveSession>,
    pub reduce_motion: bool,
    /// Einmalige Migration von NEXUS TWEAKS erledigt.
    pub migrated_from_nexus: bool,
    /// True Stretched: eigene Presets, eigene Kategorien, Favoriten (IDs eingebauter und eigener Presets).
    pub display_presets: Vec<DisplayPreset>,
    pub display_categories: Vec<String>,
    pub display_favorites: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            monitoring_interval_ms: DEFAULT_INTERVAL_MS,
            history_secs: DEFAULT_HISTORY_SECS,
            latency_host: "1.1.1.1".into(),
            latency_port: 443,
            auto_gaming_enabled: false,
            auto_gaming_profile: "gaming".into(),
            game_profiles: HashMap::new(),
            custom_profile: Vec::new(),
            favorites: Vec::new(),
            custom_games: Vec::new(),
            session: None,
            reduce_motion: false,
            migrated_from_nexus: false,
            display_presets: Vec::new(),
            display_categories: Vec::new(),
            display_favorites: Vec::new(),
        }
    }
}

pub fn path(dir: &Path) -> PathBuf {
    dir.join("settings.json")
}

pub fn load(dir: &Path) -> Settings {
    std::fs::read_to_string(path(dir))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(dir: &Path, s: &Settings) -> AppResult<()> {
    std::fs::create_dir_all(dir)?;
    let p = path(dir);
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(s)?)?;
    std::fs::rename(tmp, p)?;
    Ok(())
}
