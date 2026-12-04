//! WRATH TWEAKS – Backend
//!
//! Modulübersicht (siehe docs/ARCHITECTURE.md):
//! - `logic`      reine, getestete Logik (Katalog, Parser, Validierung, Statistik)
//! - `platform`   Prozessaufrufe, Registry, powercfg, UAC
//! - `safety`     Backup → Änderung → Verifikation → Undo (Restore Center)
//! - `service`    Tweaks, Profile/Gaming Mode, Analyse
//! - `hardware`, `monitoring`, `network`, `startup`, `cleaner`, `games`, `benchmark`
//! - `commands`   die einzige IPC-Oberfläche zum Frontend

mod benchmark;
mod cleaner;
mod commands;
mod error;
mod games;
mod hardware;
pub mod logic;
mod migrate;
mod monitoring;
mod network;
mod platform;
mod safety;
mod service;
mod startup;
mod state;
mod store;
mod stretched;
mod watcher;

use std::sync::Arc;

use tauri::{Emitter, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let state = Arc::new(state::AppState::new(dir));
            watcher::spawn(app.handle().clone(), state.clone());
            // Unbestätigte Auflösung aus einer abgestürzten Sitzung zurücksetzen.
            if let Some(msg) = stretched::recover(&state.data_dir) {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(4));
                    let _ = handle.emit("wrath://notice", msg);
                });
            }
            // Einmalige Migration von NEXUS TWEAKS – verzögert, damit der Start nicht gebremst wird.
            {
                let handle = app.handle().clone();
                let st = state.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(6));
                    if let Some(msg) = migrate::ensure_start_menu_shortcut() {
                        let _ = handle.emit("wrath://notice", msg);
                    }
                    if let Some(rep) = migrate::run(&st) {
                        let mut msg = String::from("Willkommen bei WRATH TWEAKS!");
                        if rep.old_install_removed {
                            msg.push_str(" Die alte NEXUS-Version wurde entfernt – deine Einstellungen und das Änderungsprotokoll sind erhalten.");
                        }
                        if rep.autostart_moved {
                            msg.push_str(" Der Autostart wurde übernommen.");
                        }
                        for n in &rep.notes {
                            msg.push(' ');
                            msg.push_str(n);
                        }
                        let _ = handle.emit("wrath://notice", msg);
                    }
                });
            }
            app.manage(state);
            if std::env::args().any(|a| a == "--minimized") {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.minimize();
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_system_info,
            commands::get_live_metrics,
            commands::get_app_version,
            commands::get_settings,
            commands::update_settings,
            commands::get_self_autostart,
            commands::set_self_autostart,
            commands::open_external,
            commands::reveal_path,
            commands::list_tweaks,
            commands::apply_tweak,
            commands::undo_tweak,
            commands::reset_tweak,
            commands::toggle_favorite,
            commands::list_profiles,
            commands::set_custom_profile,
            commands::apply_profile,
            commands::stop_gaming_mode,
            commands::restore_defaults,
            commands::analyze_system,
            commands::apply_recommendations,
            commands::list_power_plans,
            commands::set_power_plan,
            commands::add_power_plan,
            commands::list_startup,
            commands::set_startup,
            commands::list_changes,
            commands::undo_change,
            commands::undo_session,
            commands::clear_history,
            commands::export_data,
            commands::import_profile,
            commands::create_restore_point,
            commands::list_processes,
            commands::kill_process,
            commands::cleaner_scan,
            commands::cleaner_clean,
            commands::find_large_files,
            commands::list_adapters,
            commands::measure_latency,
            commands::dns_benchmark,
            commands::set_dns,
            commands::flush_dns,
            commands::list_games,
            commands::pick_exe,
            commands::add_custom_game,
            commands::remove_custom_game,
            commands::backup_game_config,
            commands::list_game_backups,
            commands::restore_game_config,
            commands::set_gpu_preference,
            commands::set_game_profile,
            commands::get_input_info,
            commands::run_benchmark,
            commands::list_benchmarks,
            commands::delete_benchmark,
            commands::check_update,
            commands::list_displays,
            commands::list_display_presets,
            commands::save_display_preset,
            commands::delete_display_preset,
            commands::toggle_display_favorite,
            commands::display_apply,
            commands::display_confirm,
            commands::display_revert,
            commands::display_restore_saved,
            commands::export_display_presets,
            commands::import_display_presets,
            commands::install_update,
        ])
        .run(tauri::generate_context!())
        .expect("WRATH TWEAKS konnte nicht gestartet werden");
}
