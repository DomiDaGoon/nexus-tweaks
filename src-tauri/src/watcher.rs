//! Automatische Profilaktivierung beim Spielstart (optional, standardmäßig aus).
//! Prüft alle 5 s die Prozessliste – nur wenn die Funktion aktiviert ist.

use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::service;
use crate::state::AppState;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionEvent {
    active: bool,
    game: Option<String>,
    message: String,
}

pub fn spawn(app: AppHandle, state: Arc<AppState>) {
    std::thread::Builder::new()
        .name("wrath-auto-gaming".into())
        .spawn(move || loop {
            std::thread::sleep(Duration::from_secs(5));
            let s = state.settings();
            if !s.auto_gaming_enabled {
                continue;
            }
            let running = crate::monitoring::process_names(&state.monitor);
            let game = state.games(false).into_iter().filter(|g| g.installed).find(|g| {
                g.process_names.iter().any(|p| running.iter().any(|r| r.eq_ignore_ascii_case(p)))
            });
            match (&s.session, game) {
                (None, Some(g)) => {
                    let profile = s.game_profiles.get(&g.id).cloned().unwrap_or_else(|| s.auto_gaming_profile.clone());
                    let msg = match service::apply_profile(&state, &profile, Some(g.id.clone())) {
                        Ok(r) => format!("{} erkannt – Profil aktiviert ({} Änderungen).", g.name, r.applied.len()),
                        Err(e) => format!("{} erkannt – Profil konnte nicht aktiviert werden: {e}", g.name),
                    };
                    let _ = app.emit("wrath://session", SessionEvent { active: true, game: Some(g.name), message: msg });
                }
                (Some(sess), None) if sess.auto => {
                    let msg = match service::stop_session(&state) {
                        Ok(r) => format!("Spiel beendet – {} Änderungen zurückgesetzt.", r.ok.len()),
                        Err(e) => format!("Spiel beendet – Zurücksetzen fehlgeschlagen: {e}"),
                    };
                    let _ = app.emit("wrath://session", SessionEvent { active: false, game: None, message: msg });
                }
                _ => {}
            }
        })
        .expect("Watcher-Thread konnte nicht gestartet werden");
}
