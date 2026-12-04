use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::cleaner::CleanerState;
use crate::error::{lock, AppResult};
use crate::games::{self, DetectedGame};
use crate::monitoring::MonitorState;
use crate::safety::Safety;
use crate::store::{self, Settings};
use crate::stretched::StretchState;

pub struct AppState {
    pub data_dir: PathBuf,
    pub safety: Safety,
    pub monitor: MonitorState,
    pub cleaner: CleanerState,
    pub stretch: StretchState,
    pub settings: Mutex<Settings>,
    games_cache: Mutex<Option<(Instant, Vec<DetectedGame>)>>,
    /// Serialisiert systemverändernde Abläufe (Profile, Auto-Gaming).
    pub op_lock: Mutex<()>,
}

impl AppState {
    pub fn new(data_dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&data_dir);
        Self {
            safety: Safety::load(&data_dir),
            settings: Mutex::new(store::load(&data_dir)),
            monitor: MonitorState::new(),
            cleaner: CleanerState::default(),
            stretch: StretchState::default(),
            games_cache: Mutex::new(None),
            op_lock: Mutex::new(()),
            data_dir,
        }
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).clone()
    }

    pub fn update_settings(&self, f: impl FnOnce(&mut Settings)) -> AppResult<Settings> {
        let mut s = lock(&self.settings);
        f(&mut s);
        store::save(&self.data_dir, &s)?;
        Ok(s.clone())
    }

    pub fn games(&self, refresh: bool) -> Vec<DetectedGame> {
        let mut c = lock(&self.games_cache);
        if let Some((t, g)) = c.as_ref() {
            if !refresh && t.elapsed() < Duration::from_secs(300) {
                return g.clone();
            }
        }
        let custom = self.settings().custom_games;
        let g = games::detect(&custom);
        *c = Some((Instant::now(), g.clone()));
        g
    }

    pub fn game(&self, id: &str) -> Option<DetectedGame> {
        self.games(false).into_iter().find(|g| g.id == id)
    }

    pub fn backup_dir(&self) -> PathBuf {
        self.data_dir.join("game-backups")
    }
}
