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
    let _ = app.emit_to(LABEL, "wrath://overlay-svg", c.svg.clone());
    Ok(())
}

pub fn set(app: &AppHandle, mut c: OverlayConfig) -> AppResult<OverlayConfig> {
    validate(&mut c)?;
    let old = get();
    if c.visible {
        crate::license::require()?;
    }
    store(&c)?;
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
