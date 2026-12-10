//! Crosshair overlay: a transparent, frameless, click-through, always-on-top window
//! that shows the crosshair rendered by the frontend (same SVG renderer as the designer).
//!
//! No game process is touched: no injection, no memory access, no hooks into games.
//! Limitation: exclusive-fullscreen games draw over every window – use borderless/windowed fullscreen.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

use crate::error::{lock, AppError, AppResult};

pub const LABEL: &str = "overlay";
/// Logical edge length of the crosshair canvas (viewBox -128..128).
const BASE: f64 = 256.0;
const MAX_SVG: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Hotkey {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub vk: u16,
}

/// Weapon key → crosshair (e.g. E = pump crosshair, 1 = AR crosshair).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SlotBinding {
    pub vk: u16,
    pub design_id: String,
    pub svg: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OverlayConfig {
    pub visible: bool,
    pub monitor: usize,
    pub offset_x: i32,
    pub offset_y: i32,
    pub scale: f64,
    pub hotkey: Option<Hotkey>,
    pub design_id: Option<String>,
    pub svg: String,
    /// Switch the crosshair when a weapon key is pressed (key still goes to the game).
    pub slots_enabled: bool,
    /// Lower-case process name; None = in every program.
    pub slots_app: Option<String>,
    pub slots: Vec<SlotBinding>,
    /// Only show the crosshair while one of these programs is in the foreground (lower-case exe names).
    /// Empty = always.
    pub only_apps: Vec<String>,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            visible: false,
            monitor: 0,
            offset_x: 0,
            offset_y: 0,
            scale: 1.0,
            hotkey: Some(Hotkey { ctrl: true, shift: true, alt: false, vk: 0x58 }), // Ctrl+Shift+X
            design_id: None,
            svg: String::new(),
            slots_enabled: false,
            slots_app: None,
            slots: Vec::new(),
            only_apps: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub index: usize,
    pub name: String,
    pub width: u32,
    pub height: u32,
}

static DIR: OnceLock<PathBuf> = OnceLock::new();
static APP: OnceLock<AppHandle> = OnceLock::new();
/// SVG currently shown (default or a weapon crosshair); not persisted.
static SHOWN: Mutex<Option<String>> = Mutex::new(None);
/// True while the crosshair is blanked because no allowed game is in the foreground.
static OUT_OF_GAME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What the overlay window draws right now ("" = nothing).
fn effective_svg(c: &OverlayConfig) -> String {
    if OUT_OF_GAME.load(std::sync::atomic::Ordering::SeqCst) {
        return String::new();
    }
    lock(&SHOWN).clone().unwrap_or_else(|| c.svg.clone())
}

/// Watches the foreground window and blanks the crosshair outside the chosen games.
/// The overlay window itself stays open, so the game never loses focus.
fn spawn_game_watch(app: AppHandle) {
    let _ = std::thread::Builder::new().name("wrath-overlay-watch".into()).spawn(move || loop {
        let c = get();
        let active = c.visible && !c.only_apps.is_empty();
        let out = active && !crate::macros::foreground_exe().is_some_and(|exe| c.only_apps.contains(&exe));
        if out != OUT_OF_GAME.swap(out, std::sync::atomic::Ordering::SeqCst) {
            let _ = app.emit_to(LABEL, "wrath://overlay-svg", effective_svg(&c));
        }
        std::thread::sleep(std::time::Duration::from_millis(if active { 150 } else { 1000 }));
    });
}
static CONFIG: Mutex<Option<OverlayConfig>> = Mutex::new(None);

fn file(dir: &Path) -> PathBuf {
    dir.join("overlay.json")
}

pub fn get() -> OverlayConfig {
    lock(&CONFIG).clone().unwrap_or_default()
}

fn store(c: &OverlayConfig) -> AppResult<()> {
    *lock(&CONFIG) = Some(c.clone());
    if let Some(dir) = DIR.get() {
        let tmp = dir.join("overlay.json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(c).map_err(|e| AppError::Internal(e.to_string()))?)?;
        std::fs::rename(&tmp, file(dir))?;
    }
    Ok(())
}

fn validate(c: &mut OverlayConfig) -> AppResult<()> {
    if !(0.25..=4.0).contains(&c.scale) || !c.scale.is_finite() {
        return Err(AppError::InvalidInput("Scale must be between 25 % and 400 %".into()));
    }
    c.offset_x = c.offset_x.clamp(-4000, 4000);
    c.offset_y = c.offset_y.clamp(-4000, 4000);
    if c.svg.len() > MAX_SVG {
        return Err(AppError::InvalidInput("This crosshair is too large".into()));
    }
    if !c.svg.is_empty() && !c.svg.trim_start().starts_with("<svg") {
        return Err(AppError::InvalidInput("Invalid crosshair".into()));
    }
    if c.slots.len() > 16 {
        return Err(AppError::InvalidInput("At most 16 weapon keys".into()));
    }
    let mut seen = std::collections::HashSet::new();
    for b in &c.slots {
        if !(8..=254).contains(&b.vk) || !seen.insert(b.vk) {
            return Err(AppError::InvalidInput("Each weapon key can only be used once".into()));
        }
        if b.svg.len() > MAX_SVG || !b.svg.trim_start().starts_with("<svg") {
            return Err(AppError::InvalidInput("Invalid crosshair".into()));
        }
    }
    c.slots_app = c.slots_app.as_ref().map(|a| a.trim().to_lowercase()).filter(|a| !a.is_empty());
    if let Some(a) = &c.slots_app {
        if a.len() > 260 || !a.ends_with(".exe") || a.contains(['\\', '/', ':']) {
            return Err(AppError::InvalidInput("Invalid program name".into()));
        }
    }
    c.only_apps = c.only_apps.iter().map(|a| a.trim().to_lowercase()).filter(|a| !a.is_empty()).collect();
    c.only_apps.dedup();
    if c.only_apps.len() > 64 || c.only_apps.iter().any(|a| a.len() > 260 || !a.ends_with(".exe") || a.contains(['\\', '/', ':'])) {
        return Err(AppError::InvalidInput("Invalid program name".into()));
    }
    if let Some(h) = &c.hotkey {
        if !(8..=254).contains(&h.vk) {
            return Err(AppError::InvalidInput("Invalid hotkey".into()));
        }
    }
    Ok(())
}

/// Called once at startup.
pub fn init(app: &AppHandle, dir: &Path) {
    let _ = DIR.set(dir.to_path_buf());
    let c: OverlayConfig = std::fs::read_to_string(file(dir)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    *lock(&CONFIG) = Some(c.clone());
    crate::hotkey::set(app, c.hotkey.clone());
    let _ = APP.set(app.clone());
    spawn_game_watch(app.clone());
    sync_listen(&c);
    if c.visible && !c.svg.is_empty() {
        let _ = apply(app, &c);
    }
}

pub fn monitors(app: &AppHandle) -> Vec<MonitorInfo> {
    app.available_monitors()
        .unwrap_or_default()
        .into_iter()
        .enumerate()
        .map(|(i, m)| MonitorInfo {
            index: i,
            name: m.name().cloned().unwrap_or_else(|| format!("Display {}", i + 1)),
            width: m.size().width,
            height: m.size().height,
        })
        .collect()
}

fn apply(app: &AppHandle, c: &OverlayConfig) -> AppResult<()> {
    let existing = app.get_webview_window(LABEL);
    if !c.visible || c.svg.is_empty() {
        if let Some(w) = existing {
            let _ = w.hide();
        }
        return Ok(());
    }
    let mons = app.available_monitors().unwrap_or_default();
    let mon = mons
        .get(c.monitor)
        .cloned()
        .or_else(|| app.primary_monitor().ok().flatten())
        .ok_or_else(|| AppError::NotSupported("No display found".into()))?;
    let side = (BASE * c.scale * mon.scale_factor()).round().max(16.0) as i32;
    let x = mon.position().x + mon.size().width as i32 / 2 - side / 2 + c.offset_x;
    let y = mon.position().y + mon.size().height as i32 / 2 - side / 2 + c.offset_y;

    let w = match existing {
        Some(w) => w,
        None => WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html".into()))
            .title("WRATH Crosshair")
            .transparent(true)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .focused(false)
            .shadow(false)
            .visible(false)
            .build()
            .map_err(|e| AppError::Internal(e.to_string()))?,
    };
    let _ = w.set_size(PhysicalSize::new(side as u32, side as u32));
    let _ = w.set_position(PhysicalPosition::new(x, y));
    let _ = w.set_ignore_cursor_events(true);
    let _ = w.set_always_on_top(true);
    let _ = w.show();
    let _ = app.emit_to(LABEL, "wrath://overlay-svg", effective_svg(c));
    Ok(())
}

fn sync_listen(c: &OverlayConfig) {
    crate::macros::set_listen(c.slots_enabled && !c.slots.is_empty());
}

/// What the overlay window should currently draw.
pub fn shown_svg() -> String {
    effective_svg(&get())
}

/// True if weapon keys are limited to one program (the hook then looks up the foreground app).
pub fn needs_app() -> bool {
    CONFIG.try_lock().ok().and_then(|c| c.as_ref().map(|c| c.slots_enabled && c.slots_app.is_some())).unwrap_or(false)
}

/// Called from the keyboard hook thread for every real key-down. Must return fast.
pub fn on_key(vk: u16, app: Option<&str>) {
    let Ok(guard) = CONFIG.try_lock() else { return };
    let Some(c) = guard.as_ref() else { return };
    if !c.visible || !c.slots_enabled {
        return;
    }
    if let Some(want) = &c.slots_app {
        if app != Some(want.as_str()) {
            return;
        }
    }
    let Some(b) = c.slots.iter().find(|b| b.vk == vk) else { return };
    let svg = b.svg.clone();
    drop(guard);
    {
        let mut shown = lock(&SHOWN);
        if shown.as_deref() == Some(svg.as_str()) {
            return;
        }
        *shown = Some(svg.clone());
    }
    if OUT_OF_GAME.load(std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    if let Some(app) = APP.get() {
        // Off the hook thread so the key is never delayed.
        let app = app.clone();
        std::thread::spawn(move || {
            let _ = app.emit_to(LABEL, "wrath://overlay-svg", svg);
        });
    }
}

pub fn set(app: &AppHandle, mut c: OverlayConfig) -> AppResult<OverlayConfig> {
    validate(&mut c)?;
    let old = get();
    if c.visible {
        crate::license::require()?;
    }
    store(&c)?;
    // A changed default or new bindings: start again from the default crosshair.
    if old.svg != c.svg || old.slots != c.slots {
        *lock(&SHOWN) = None;
    }
    sync_listen(&c);
    if old.hotkey != c.hotkey {
        crate::hotkey::set(app, c.hotkey.clone());
    }
    apply(app, &c)?;
    Ok(c)
}

/// Hotkey: show/hide.
pub fn toggle(app: &AppHandle) {
    let mut c = get();
    if c.svg.is_empty() || (!c.visible && !crate::license::is_active()) {
        return;
    }
    c.visible = !c.visible;
    if store(&c).is_ok() && apply(app, &c).is_ok() {
        let _ = app.emit("wrath://overlay-state", c.visible);
    }
}
