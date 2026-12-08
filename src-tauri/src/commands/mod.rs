//! Alle für das Frontend freigegebenen Commands.
//! Nur was hier steht und in `lib.rs` registriert ist, ist über IPC erreichbar.
//! Es gibt bewusst keinen generischen „Befehl ausführen“- oder Shell-Endpunkt;
//! jede Eingabe wird im Backend validiert.

use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};

use crate::benchmark::{self, BenchRun};
use crate::cleaner::{self, CleanResult, LargeFiles, ScanResult};
use crate::error::{AppError, AppResult};
use crate::games::{self, BackupManifest, DetectedGame};
use crate::hardware::{self, SystemInfo};
use crate::logic::settings::validate_interval;
use crate::logic::text::{is_valid_host, parse_ipv4};
use crate::logic::tweaks::{Hive, Val};
use crate::monitoring::{self, LiveMetrics, ProcessInfo};
use crate::network::{self, Adapter, DnsBench, LatencyResult};
use crate::platform::{self, new_id, now_ms, registry};
use crate::safety::{BatchReport, ChangeRecord};
use crate::service::{self, Analysis, PlanDto, ProfileDto, ProfileReport, TweakDto};
use crate::startup::{self, StartupEntry};
use crate::state::AppState;
use crate::store::Settings;

type St<'a> = State<'a, Arc<AppState>>;

async fn blocking<T, F>(f: F) -> AppResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> AppResult<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| AppError::Internal(e.to_string()))?
}

/* ── System & Einstellungen ─────────────────────────────────────── */

#[tauri::command]
pub async fn get_system_info() -> AppResult<SystemInfo> {
    blocking(|| Ok(hardware::collect())).await
}

#[tauri::command]
pub async fn get_live_metrics(state: St<'_>) -> AppResult<LiveMetrics> {
    let s = state.inner().clone();
    blocking(move || monitoring::sample(&s.monitor)).await
}

#[tauri::command]
pub fn get_app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
pub fn get_settings(state: St<'_>) -> Settings {
    state.settings()
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsPatch {
    monitoring_interval_ms: Option<u64>,
    latency_host: Option<String>,
    latency_port: Option<u16>,
    auto_gaming_enabled: Option<bool>,
    auto_gaming_profile: Option<String>,
    reduce_motion: Option<bool>,
}

fn valid_profile(id: &str) -> bool {
    id == "custom" || crate::logic::tweaks::profile(id).is_some()
}

#[tauri::command]
pub fn update_settings(state: St<'_>, patch: SettingsPatch) -> AppResult<Settings> {
    if let Some(ms) = patch.monitoring_interval_ms {
        validate_interval(ms).map_err(AppError::InvalidInput)?;
    }
    if let Some(h) = &patch.latency_host {
        if !is_valid_host(h) {
            return Err(AppError::InvalidInput("Invalid host for the latency test".into()));
        }
    }
    if patch.latency_port == Some(0) {
        return Err(AppError::InvalidInput("Port must be > 0".into()));
    }
    if let Some(p) = &patch.auto_gaming_profile {
        if !valid_profile(p) {
            return Err(AppError::InvalidInput("Unknown profile".into()));
        }
    }
    state.update_settings(|s| {
        if let Some(v) = patch.monitoring_interval_ms {
            s.monitoring_interval_ms = v;
        }
        if let Some(v) = patch.latency_host {
            s.latency_host = v.trim().into();
        }
        if let Some(v) = patch.latency_port {
            s.latency_port = v;
        }
        if let Some(v) = patch.auto_gaming_enabled {
            s.auto_gaming_enabled = v;
        }
        if let Some(v) = patch.auto_gaming_profile {
            s.auto_gaming_profile = v;
        }
        if let Some(v) = patch.reduce_motion {
            s.reduce_motion = v;
        }
    })
}

#[tauri::command]
pub fn get_self_autostart() -> startup::SelfAutostart {
    startup::self_autostart()
}

#[tauri::command]
pub fn set_self_autostart(enabled: bool, minimized: bool) -> AppResult<startup::SelfAutostart> {
    startup::set_self_autostart(enabled, minimized)?;
    Ok(startup::self_autostart())
}

/// Öffnet ausschließlich fest hinterlegte Ziele (Herstellerseiten, Windows-Einstellungen).
#[tauri::command]
pub fn open_external(target: String) -> AppResult<()> {
    let url = match target.as_str() {
        "driver:nvidia" => "https://www.nvidia.com/de-de/drivers/",
        "driver:amd" => "https://www.amd.com/de/support/download/drivers.html",
        "driver:intel" => "https://www.intel.de/content/www/de/de/download-center/home.html",
        "app:nvidia" => "https://www.nvidia.com/de-de/software/nvidia-app/",
        "app:amd" => "https://www.amd.com/de/products/software/adrenalin.html",
        "tool:latencymon" => "https://www.resplendence.com/latencymon",
        "tool:presentmon" => "https://github.com/GameTechDev/PresentMon/releases",
        "help:fortnite-ping" => "https://www.epicgames.com/help/en-US/c-202300000001636/a202300000010042",
        "settings:gamemode" => "ms-settings:gaming-gamemode",
        "settings:gamebar" => "ms-settings:gaming-gamebar",
        "settings:graphics" => "ms-settings:display-advancedgraphics",
        "settings:display" => "ms-settings:display",
        "settings:mouse" => "ms-settings:mousetouchpad",
        "settings:notifications" => "ms-settings:notifications",
        "settings:backgroundapps" => "ms-settings:privacy-backgroundapps",
        "settings:storage" => "ms-settings:storagesense",
        "settings:recovery" => "ms-settings:recovery",
        "settings:windowsupdate" => "ms-settings:windowsupdate",
        "control:sysprotect" => "SystemPropertiesProtection.exe",
        _ => return Err(AppError::InvalidInput("Unknown target".into())),
    };
    if url.ends_with(".exe") {
        platform::command(url).spawn().map(|_| ()).map_err(|e| AppError::System(e.to_string()))
    } else {
        platform::command("explorer.exe").arg(url).spawn().map(|_| ()).map_err(|e| AppError::System(e.to_string()))
    }
}

#[tauri::command]
pub fn reveal_path(path: String) -> AppResult<()> {
    platform::reveal_in_explorer(&PathBuf::from(path))
}

/* ── Tweaks & Profile ───────────────────────────────────────────── */

#[tauri::command]
pub async fn list_tweaks(state: St<'_>) -> AppResult<Vec<TweakDto>> {
    let s = state.inner().clone();
    blocking(move || Ok(service::list_tweaks(&s))).await
}

#[tauri::command]
pub async fn apply_tweak(state: St<'_>, id: String) -> AppResult<TweakDto> {
    let s = state.inner().clone();
    blocking(move || service::apply_tweak(&s, &id, &new_id("tweak"))).await
}

#[tauri::command]
pub async fn undo_tweak(state: St<'_>, id: String) -> AppResult<TweakDto> {
    let s = state.inner().clone();
    blocking(move || {
        let (t, rep) = service::undo_tweak(&s, &id)?;
        if let Some((_, e)) = rep.failed.first() {
            return Err(AppError::System(e.clone()));
        }
        Ok(t)
    })
    .await
}

#[tauri::command]
pub async fn reset_tweak(state: St<'_>, id: String) -> AppResult<TweakDto> {
    let s = state.inner().clone();
    blocking(move || service::reset_tweak(&s, &id)).await
}

#[tauri::command]
pub fn toggle_favorite(state: St<'_>, id: String) -> AppResult<Vec<String>> {
    if crate::logic::tweaks::find(&id).is_none() {
        return Err(AppError::InvalidInput("Unknown tweak".into()));
    }
    Ok(state
        .update_settings(|s| {
            if let Some(i) = s.favorites.iter().position(|f| *f == id) {
                s.favorites.remove(i);
            } else {
                s.favorites.push(id);
            }
        })?
        .favorites)
}

#[tauri::command]
pub fn list_profiles(state: St<'_>) -> Vec<ProfileDto> {
    service::profiles(&state)
}

#[tauri::command]
pub fn set_custom_profile(state: St<'_>, tweaks: Vec<String>) -> AppResult<Vec<ProfileDto>> {
    let cat = crate::logic::tweaks::catalog();
    if tweaks.iter().any(|t| !cat.iter().any(|c| c.id == t)) || tweaks.len() > 100 {
        return Err(AppError::InvalidInput("Unknown tweak ID".into()));
    }
    state.update_settings(|s| s.custom_profile = tweaks)?;
    Ok(service::profiles(&state))
}

#[tauri::command]
pub async fn apply_profile(state: St<'_>, id: String) -> AppResult<ProfileReport> {
    if !valid_profile(&id) {
        return Err(AppError::InvalidInput("Unknown profile".into()));
    }
    let s = state.inner().clone();
    blocking(move || service::apply_profile(&s, &id, None)).await
}

#[tauri::command]
pub async fn stop_gaming_mode(state: St<'_>) -> AppResult<BatchReport> {
    let s = state.inner().clone();
    blocking(move || service::stop_session(&s)).await
}

/// Setzt alle von WRATH vorgenommenen Änderungen zurück („Default Windows“).
#[tauri::command]
pub async fn restore_defaults(state: St<'_>) -> AppResult<BatchReport> {
    let s = state.inner().clone();
    blocking(move || {
        let rep = s.safety.undo_all();
        s.update_settings(|st| st.session = None)?;
        Ok(rep)
    })
    .await
}

#[tauri::command]
pub async fn analyze_system(state: St<'_>) -> AppResult<Analysis> {
    let s = state.inner().clone();
    blocking(move || Ok(service::analyze(&s))).await
}

#[tauri::command]
pub async fn apply_recommendations(state: St<'_>, actions: Vec<String>) -> AppResult<ProfileReport> {
    let s = state.inner().clone();
    blocking(move || service::apply_recommendations(&s, &actions)).await
}

/* ── Energie & Autostart ─────────────────────────────────────────── */

#[tauri::command]
pub async fn list_power_plans() -> AppResult<Vec<PlanDto>> {
    blocking(service::plans).await
}

#[tauri::command]
pub async fn set_power_plan(state: St<'_>, guid: String) -> AppResult<Vec<PlanDto>> {
    let s = state.inner().clone();
    blocking(move || {
        service::set_power_plan(&s, &guid, &new_id("plan"))?;
        service::plans()
    })
    .await
}

#[tauri::command]
pub async fn add_power_plan(kind: String) -> AppResult<Vec<PlanDto>> {
    crate::license::require()?;
    blocking(move || {
        match kind.as_str() {
            "ultimate" => {
                service::add_ultimate()?;
            }
            "high" => {
                service::ensure_plan(crate::logic::tweaks::SCHEME_HIGH)?;
            }
            _ => return Err(AppError::InvalidInput("Unknown type".into())),
        }
        service::plans()
    })
    .await
}

#[tauri::command]
pub async fn list_startup() -> AppResult<Vec<StartupEntry>> {
    blocking(startup::list).await
}

#[tauri::command]
pub async fn set_startup(state: St<'_>, id: String, enabled: bool) -> AppResult<Vec<StartupEntry>> {
    crate::license::require()?;
    let s = state.inner().clone();
    blocking(move || {
        let (target, val, name) = startup::toggle_target(&id, enabled)?;
        let title = format!("Autostart “{name}” {}", if enabled { "aktivieren" } else { "deaktivieren" });
        s.safety.apply(&new_id("startup"), &format!("startup:{id}"), &title, target, val)?;
        startup::list()
    })
    .await
}

/* ── Restore Center ─────────────────────────────────────────────── */

#[tauri::command]
pub fn list_changes(state: St<'_>) -> Vec<ChangeRecord> {
    state.safety.list()
}

#[tauri::command]
pub async fn undo_change(state: St<'_>, id: String) -> AppResult<Vec<ChangeRecord>> {
    let s = state.inner().clone();
    blocking(move || {
        s.safety.undo(&id)?;
        Ok(s.safety.list())
    })
    .await
}

#[tauri::command]
pub async fn undo_session(state: St<'_>, session_id: String) -> AppResult<BatchReport> {
    let s = state.inner().clone();
    blocking(move || {
        let rep = s.safety.undo_session(&session_id);
        if s.settings().session.map(|x| x.session_id == session_id).unwrap_or(false) {
            s.update_settings(|st| st.session = None)?;
        }
        Ok(rep)
    })
    .await
}

#[tauri::command]
pub fn clear_history(state: St<'_>) -> AppResult<usize> {
    state.safety.clear_history()
}

fn downloads_dir() -> AppResult<PathBuf> {
    let p = registry::read_string(Hive::Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders", "{374DE290-123F-4565-9164-39C4925E467B}")
        .map(PathBuf::from)
        .or_else(|| platform::env_path("USERPROFILE").map(|p| p.join("Downloads")))
        .ok_or_else(|| AppError::System("Downloads folder not found".into()))?;
    std::fs::create_dir_all(&p)?;
    Ok(p)
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileExport {
    format: String,
    version: u32,
    exported_ms: u64,
    custom_profile: Vec<String>,
    favorites: Vec<String>,
    game_profiles: std::collections::HashMap<String, String>,
}

#[tauri::command]
pub fn export_data(state: St<'_>, what: String) -> AppResult<String> {
    let dir = downloads_dir()?;
    let ts = now_ms();
    let path = match what.as_str() {
        "journal" => {
            let p = dir.join(format!("wrath-aenderungsprotokoll-{ts}.json"));
            std::fs::write(&p, serde_json::to_vec_pretty(&state.safety.list())?)?;
            p
        }
        "profile" => {
            let s = state.settings();
            let p = dir.join(format!("wrath-profil-{ts}.json"));
            let e = ProfileExport {
                format: "wrath-tweaks-profile".into(),
                version: 1,
                exported_ms: ts,
                custom_profile: s.custom_profile,
                favorites: s.favorites,
                game_profiles: s.game_profiles,
            };
            std::fs::write(&p, serde_json::to_vec_pretty(&e)?)?;
            p
        }
        _ => return Err(AppError::InvalidInput("Unknown export".into())),
    };
    let _ = platform::reveal_in_explorer(&path);
    Ok(path.display().to_string())
}

#[tauri::command]
pub async fn import_profile(app: AppHandle, state: St<'_>) -> AppResult<Option<Settings>> {
    use tauri_plugin_dialog::DialogExt;
    let s = state.inner().clone();
    blocking(move || {
        let Some(file) = app.dialog().file().add_filter("WRATH-Profil", &["json"]).blocking_pick_file() else {
            return Ok(None);
        };
        let path = file.into_path().map_err(|e| AppError::System(e.to_string()))?;
        let meta = std::fs::metadata(&path)?;
        if meta.len() > 1024 * 1024 {
            return Err(AppError::InvalidInput("File too large".into()));
        }
        let e: ProfileExport = serde_json::from_str(&std::fs::read_to_string(&path)?)
            .map_err(|_| AppError::InvalidInput("Not a valid WRATH profile file".into()))?;
        // Exporte der Vorgängerversion NEXUS TWEAKS bleiben importierbar.
        if e.format != "wrath-tweaks-profile" && e.format != "nexus-tweaks-profile" {
            return Err(AppError::InvalidInput("Not a valid WRATH profile file".into()));
        }
        let cat = crate::logic::tweaks::catalog();
        let known = |id: &String| cat.iter().any(|t| t.id == id);
        let s2 = s.update_settings(|st| {
            st.custom_profile = e.custom_profile.into_iter().filter(known).collect();
            st.favorites = e.favorites.into_iter().filter(known).collect();
            st.game_profiles = e.game_profiles.into_iter().filter(|(_, p)| valid_profile(p)).collect();
        })?;
        Ok(Some(s2))
    })
    .await
}

#[tauri::command]
pub async fn create_restore_point() -> AppResult<()> {
    blocking(|| {
        platform::run_elevated(
            "powershell.exe",
            "-NoProfile -ExecutionPolicy Bypass -Command \"Checkpoint-Computer -Description 'WRATH TWEAKS' -RestorePointType MODIFY_SETTINGS\"",
        )
    })
    .await
}

/* ── Prozesse ───────────────────────────────────────────────────── */

#[tauri::command]
pub async fn list_processes(state: St<'_>) -> AppResult<Vec<ProcessInfo>> {
    let s = state.inner().clone();
    blocking(move || Ok(monitoring::processes(&s.monitor))).await
}

#[tauri::command]
pub async fn kill_process(state: St<'_>, pid: u32, name: String) -> AppResult<()> {
    let s = state.inner().clone();
    blocking(move || monitoring::kill(&s.monitor, pid, &name)).await
}

/* ── Cleaner ────────────────────────────────────────────────────── */

#[tauri::command]
pub async fn cleaner_scan(state: St<'_>) -> AppResult<ScanResult> {
    let s = state.inner().clone();
    blocking(move || cleaner::scan(&s.cleaner)).await
}

#[tauri::command]
pub async fn cleaner_clean(state: St<'_>, scan_id: String, categories: Vec<String>) -> AppResult<CleanResult> {
    let s = state.inner().clone();
    blocking(move || cleaner::clean(&s.cleaner, &scan_id, &categories)).await
}

#[tauri::command]
pub async fn find_large_files(min_mb: u64) -> AppResult<LargeFiles> {
    blocking(move || cleaner::large_files(min_mb)).await
}

/* ── Netzwerk ───────────────────────────────────────────────────── */

#[tauri::command]
pub async fn list_adapters() -> AppResult<Vec<Adapter>> {
    blocking(network::adapters).await
}

#[tauri::command]
pub async fn measure_latency(host: String, port: u16, count: usize) -> AppResult<LatencyResult> {
    blocking(move || network::latency(host.trim(), port, count)).await
}

#[tauri::command]
pub async fn license_status(state: St<'_>) -> AppResult<crate::license::LicenseStatus> {
    let dir = state.data_dir.clone();
    blocking(move || Ok(crate::license::load(&dir))).await
}

#[tauri::command]
pub async fn license_activate(state: St<'_>, key: String) -> AppResult<crate::license::LicenseStatus> {
    let dir = state.data_dir.clone();
    blocking(move || {
        let st = crate::license::activate(&dir, &key)?;
        crate::macros::init(&dir);
        Ok(st)
    })
    .await
}

/* ── Crosshair Lab ──────────────────────────────────────────────── */

const MAX_LIBRARY: usize = 40 * 1024 * 1024;

/// The design library is stored as JSON; the frontend validates its structure.
#[tauri::command]
pub async fn crosshair_lib_get(state: St<'_>) -> AppResult<Option<String>> {
    let p = state.data_dir.join("crosshairs.json");
    blocking(move || Ok(std::fs::read_to_string(p).ok())).await
}

#[tauri::command]
pub async fn crosshair_lib_save(state: St<'_>, json: String) -> AppResult<()> {
    if json.len() > MAX_LIBRARY {
        return Err(AppError::InvalidInput("Your crosshair library is too large (images?)".into()));
    }
    serde_json::from_str::<serde_json::Value>(&json).map_err(|_| AppError::InvalidInput("Invalid crosshair data".into()))?;
    let dir = state.data_dir.clone();
    blocking(move || {
        let tmp = dir.join("crosshairs.json.tmp");
        std::fs::write(&tmp, json.as_bytes())?;
        std::fs::rename(&tmp, dir.join("crosshairs.json"))?;
        Ok(())
    })
    .await
}

/// Opens a save dialog and writes an exported design (PNG, SVG or JSON). Returns the path or None.
#[tauri::command]
pub async fn crosshair_export(app: AppHandle, name: String, ext: String, base64: String) -> AppResult<Option<String>> {
    use tauri_plugin_dialog::DialogExt;
    let ext = match ext.as_str() {
        "png" | "svg" | "json" => ext,
        _ => return Err(AppError::InvalidInput("Unsupported format".into())),
    };
    let bytes = crate::logic::text::base64_decode(&base64).ok_or_else(|| AppError::InvalidInput("Invalid file data".into()))?;
    if bytes.len() > MAX_LIBRARY {
        return Err(AppError::InvalidInput("File too large".into()));
    }
    let safe: String = name.chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_')).take(60).collect();
    let file = format!("{}.{ext}", if safe.trim().is_empty() { "crosshair" } else { safe.trim() });
    blocking(move || {
        let Some(path) = app.dialog().file().set_file_name(&file).add_filter(ext.to_uppercase(), &[ext.as_str()]).blocking_save_file().and_then(|f| f.into_path().ok()) else {
            return Ok(None);
        };
        std::fs::write(&path, bytes)?;
        Ok(Some(path.display().to_string()))
    })
    .await
}

#[tauri::command]
pub async fn overlay_get() -> AppResult<crate::overlay::OverlayConfig> {
    Ok(crate::overlay::get())
}

#[tauri::command]
pub async fn overlay_set(app: AppHandle, config: crate::overlay::OverlayConfig) -> AppResult<crate::overlay::OverlayConfig> {
    blocking(move || crate::overlay::set(&app, config)).await
}

#[tauri::command]
pub async fn overlay_monitors(app: AppHandle) -> AppResult<Vec<crate::overlay::MonitorInfo>> {
    Ok(crate::overlay::monitors(&app))
}

/// Used by the overlay window itself.
#[tauri::command]
pub async fn overlay_svg() -> AppResult<String> {
    Ok(crate::overlay::shown_svg())
}

/* ── Macros ─────────────────────────────────────────────────────── */

#[tauri::command]
pub async fn macros_get(state: St<'_>) -> AppResult<crate::macros::MacroConfig> {
    let dir = state.data_dir.clone();
    blocking(move || Ok(crate::macros::load(&dir))).await
}

#[tauri::command]
pub async fn macros_save(state: St<'_>, config: crate::macros::MacroConfig) -> AppResult<crate::macros::MacroConfig> {
    let dir = state.data_dir.clone();
    blocking(move || crate::macros::save(&dir, config)).await
}

#[tauri::command]
pub async fn measure_icmp(host: String, count: usize) -> AppResult<LatencyResult> {
    blocking(move || network::icmp_latency(host.trim(), count)).await
}

#[tauri::command]
pub async fn dns_benchmark(custom: Option<String>) -> AppResult<Vec<DnsBench>> {
    blocking(move || {
        let mut servers: Vec<(String, String)> = Vec::new();
        if let Some(a) = network::adapters()?.first() {
            if let Some(ip) = a.dns_static.first().or(a.dns_dhcp.first()) {
                servers.push((ip.clone(), format!("Current ({})", a.name)));
            }
        }
        for (ip, l) in [("1.1.1.1", "Cloudflare"), ("8.8.8.8", "Google"), ("9.9.9.9", "Quad9")] {
            if !servers.iter().any(|(s, _)| s == ip) {
                servers.push((ip.into(), l.into()));
            }
        }
        if let Some(c) = custom.filter(|c| !c.trim().is_empty()) {
            if parse_ipv4(&c).is_none() {
                return Err(AppError::InvalidInput("Custom DNS must be an IPv4 address".into()));
            }
            servers.push((c.trim().into(), "Custom DNS".into()));
        }
        network::dns_benchmark(&servers)
    })
    .await
}

#[tauri::command]
pub async fn set_dns(state: St<'_>, adapter: String, profile: String, primary: Option<String>, secondary: Option<String>) -> AppResult<Vec<Adapter>> {
    let s = state.inner().clone();
    blocking(move || {
        let value = match profile.as_str() {
            "automatic" => "dhcp".to_string(),
            "cloudflare" => "1.1.1.1,1.0.0.1".into(),
            "google" => "8.8.8.8,8.8.4.4".into(),
            "quad9" => "9.9.9.9,149.112.112.112".into(),
            "custom" => {
                let p = primary.unwrap_or_default();
                if parse_ipv4(&p).is_none() {
                    return Err(AppError::InvalidInput("Primary DNS invalid".into()));
                }
                match secondary.filter(|x| !x.trim().is_empty()) {
                    Some(sec) if parse_ipv4(&sec).is_some() => format!("{},{}", p.trim(), sec.trim()),
                    Some(_) => return Err(AppError::InvalidInput("Secondary DNS invalid".into())),
                    None => p.trim().into(),
                }
            }
            _ => return Err(AppError::InvalidInput("Unknown DNS profile".into())),
        };
        s.safety.apply(
            &new_id("dns"),
            "dns",
            &format!("DNS for “{adapter}”: {profile}"),
            crate::logic::tweaks::Target::Dns { adapter: adapter.clone() },
            Val::Sz(value),
        )?;
        network::adapters()
    })
    .await
}

#[tauri::command]
pub async fn flush_dns() -> AppResult<()> {
    blocking(network::flush_dns).await
}

/* ── Spiele ─────────────────────────────────────────────────────── */

#[tauri::command]
pub async fn list_games(state: St<'_>, refresh: bool) -> AppResult<Vec<DetectedGame>> {
    let s = state.inner().clone();
    blocking(move || Ok(s.games(refresh))).await
}

#[tauri::command]
pub async fn pick_exe(app: AppHandle) -> AppResult<Option<String>> {
    use tauri_plugin_dialog::DialogExt;
    blocking(move || {
        Ok(app
            .dialog()
            .file()
            .add_filter("Programme", &["exe"])
            .blocking_pick_file()
            .and_then(|f| f.into_path().ok())
            .map(|p| p.display().to_string()))
    })
    .await
}

#[tauri::command]
pub async fn add_custom_game(state: St<'_>, name: String, exe: String) -> AppResult<Vec<DetectedGame>> {
    let s = state.inner().clone();
    blocking(move || {
        let g = games::make_custom(&name, &exe)?;
        s.update_settings(|st| {
            st.custom_games.retain(|c| c.id != g.id);
            st.custom_games.push(g);
        })?;
        Ok(s.games(true))
    })
    .await
}

#[tauri::command]
pub async fn remove_custom_game(state: St<'_>, id: String) -> AppResult<Vec<DetectedGame>> {
    let s = state.inner().clone();
    blocking(move || {
        s.update_settings(|st| {
            st.custom_games.retain(|c| c.id != id);
            st.game_profiles.remove(&id);
        })?;
        Ok(s.games(true))
    })
    .await
}

fn game_or_err(s: &AppState, id: &str) -> AppResult<DetectedGame> {
    s.game(id).ok_or_else(|| AppError::InvalidInput("Game not found".into()))
}

#[tauri::command]
pub async fn backup_game_config(state: St<'_>, id: String) -> AppResult<BackupManifest> {
    let s = state.inner().clone();
    blocking(move || {
        let g = game_or_err(&s, &id)?;
        games::backup(&s.backup_dir(), &g, "Manual backup")
    })
    .await
}

#[tauri::command]
pub fn list_game_backups(state: St<'_>, id: String) -> Vec<BackupManifest> {
    games::list_backups(&state.backup_dir(), &id)
}

#[tauri::command]
pub async fn restore_game_config(state: St<'_>, id: String, backup_id: String) -> AppResult<BackupManifest> {
    crate::license::require()?;
    let s = state.inner().clone();
    blocking(move || {
        let g = game_or_err(&s, &id)?;
        games::restore(&s.backup_dir(), &g, &backup_id)
    })
    .await
}

#[tauri::command]
pub async fn set_gpu_preference(state: St<'_>, id: String, preference: u32) -> AppResult<Vec<DetectedGame>> {
    if preference > 2 {
        return Err(AppError::InvalidInput("Preference 0–2".into()));
    }
    let s = state.inner().clone();
    blocking(move || {
        let g = game_or_err(&s, &id)?;
        let exe = g.exe.clone().ok_or_else(|| AppError::InvalidInput("Game executable not found".into()))?;
        let val = if preference == 0 { Val::Absent } else { Val::Sz(format!("GpuPreference={preference};")) };
        let label = ["Let Windows decide", "Power saving", "High performance"][preference as usize];
        s.safety.apply(&new_id("gpupref"), &format!("gpu-pref:{id}"), &format!("{}: GPU preference “{label}”", g.name), games::gpu_pref_target(&exe), val)?;
        Ok(s.games(true))
    })
    .await
}

#[tauri::command]
pub fn set_game_profile(state: St<'_>, id: String, profile: Option<String>) -> AppResult<Settings> {
    if let Some(p) = &profile {
        if !valid_profile(p) {
            return Err(AppError::InvalidInput("Unknown profile".into()));
        }
    }
    state.update_settings(|s| match profile {
        Some(p) => {
            s.game_profiles.insert(id, p);
        }
        None => {
            s.game_profiles.remove(&id);
        }
    })
}

/* ── Eingabe & Latenz ───────────────────────────────────────────── */

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InputInfo {
    pub mouse_sensitivity: Option<String>,
    pub mouse_speed: Option<String>,
    pub mouse_thresholds: Option<(String, String)>,
    pub keyboard_delay: Option<String>,
    pub keyboard_speed: Option<String>,
    pub hags_mode: Option<u32>,
    pub directx_global: Option<String>,
    pub vrr_optimize: Option<bool>,
    pub windowed_optimizations: Option<bool>,
    pub game_mode: Option<bool>,
}

#[tauri::command]
pub async fn get_input_info() -> AppResult<InputInfo> {
    blocking(|| {
        let rs = |p: &str, n: &str| registry::read_string(Hive::Hkcu, p, n);
        let dx = rs(r"Software\Microsoft\DirectX\UserGpuPreferences", "DirectXUserGlobalSettings");
        let flag = |k: &str| dx.as_ref().and_then(|d| d.split(';').find_map(|kv| kv.strip_prefix(&format!("{k}=")).map(|v| v == "1")));
        let hags = match registry::read(Hive::Hklm, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode") {
            Ok(Val::Dword(d)) => Some(d),
            _ => None,
        };
        let gm = match registry::read(Hive::Hkcu, r"Software\Microsoft\GameBar", "AutoGameModeEnabled") {
            Ok(Val::Dword(d)) => Some(d == 1),
            Ok(Val::Absent) => Some(true),
            _ => None,
        };
        Ok(InputInfo {
            mouse_sensitivity: rs(r"Control Panel\Mouse", "MouseSensitivity"),
            mouse_speed: rs(r"Control Panel\Mouse", "MouseSpeed"),
            mouse_thresholds: rs(r"Control Panel\Mouse", "MouseThreshold1").zip(rs(r"Control Panel\Mouse", "MouseThreshold2")),
            keyboard_delay: rs(r"Control Panel\Keyboard", "KeyboardDelay"),
            keyboard_speed: rs(r"Control Panel\Keyboard", "KeyboardSpeed"),
            hags_mode: hags,
            vrr_optimize: flag("VRROptimizeEnable"),
            windowed_optimizations: flag("SwapEffectUpgradeEnable"),
            directx_global: dx,
            game_mode: gm,
        })
    })
    .await
}

/* ── Benchmark ──────────────────────────────────────────────────── */

#[tauri::command]
pub async fn run_benchmark(state: St<'_>, kind: String, seconds: u64, label: String) -> AppResult<BenchRun> {
    let s = state.inner().clone();
    blocking(move || {
        let st = s.settings();
        benchmark::run(&s.data_dir, &s.monitor, &kind, seconds, &label, &st.latency_host, st.latency_port)
    })
    .await
}

#[tauri::command]
pub fn list_benchmarks(state: St<'_>) -> Vec<BenchRun> {
    benchmark::list(&state.data_dir)
}

#[tauri::command]
pub fn delete_benchmark(state: St<'_>, id: String) -> AppResult<Vec<BenchRun>> {
    benchmark::delete(&state.data_dir, &id)?;
    Ok(benchmark::list(&state.data_dir))
}

/* ── Updates ────────────────────────────────────────────────────── */

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub available: bool,
    pub current: String,
    pub version: Option<String>,
    pub notes: Option<String>,
}

/// Prüft die signierte latest.json im GitHub-Release. Es wird nichts heruntergeladen.
#[tauri::command]
pub async fn check_update(app: AppHandle) -> AppResult<UpdateInfo> {
    use tauri::Manager;
    use tauri_plugin_updater::UpdaterExt;
    let current = app.package_info().version.to_string();
    let updater = app.updater().map_err(|e| AppError::System(format!("Updater not available: {e}")))?;
    let update = updater.check().await.map_err(|e| AppError::System(format!("Update check failed: {e}")))?;
    Ok(match update {
        Some(u) => UpdateInfo { available: true, current, version: Some(u.version.clone()), notes: u.body.clone() },
        None => UpdateInfo { available: false, current, version: None, notes: None },
    })
}

/// Lädt das Update, prüft die Signatur und installiert es. Die App startet danach neu.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> AppResult<()> {
    use tauri_plugin_updater::UpdaterExt;
    let updater = app.updater().map_err(|e| AppError::System(format!("Updater not available: {e}")))?;
    let update = updater
        .check()
        .await
        .map_err(|e| AppError::System(format!("Update check failed: {e}")))?
        .ok_or_else(|| AppError::InvalidInput("No update available".into()))?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|e| AppError::System(format!("Update installation failed: {e}")))?;
    app.restart();
}
