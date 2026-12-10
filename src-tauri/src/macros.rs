//! Key macros (Windows): a low-level keyboard hook feeds real key events into
//! `logic::macros::Engine`; the resulting extra keys are sent with SendInput
//! from a worker thread so the hook always returns immediately.
//!
//! - Only real key presses are processed (injected input is ignored → no loops).
//! - Nothing is changed in games or game files; it only simulates key presses.
//! - The hook only runs while macros are switched on.
//! - Config: `macros.json` in the app data folder.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};

use crate::error::{lock, AppError, AppResult};
use crate::logic::macros::{validate_all, Engine, Macro, Mode, Out, Repeat};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MacroDto {
    pub id: String,
    pub name: String,
    pub trigger: u16,
    pub actions: Vec<u16>,
    pub mode: String,
    pub delay_ms: u32,
    pub block_trigger: bool,
    pub app: Option<String>,
    pub enabled: bool,
    /// Presses per second (spam mode).
    #[serde(default = "default_rate")]
    pub rate: u32,
    /// Spam mode: own interval in ms per extra key.
    #[serde(default)]
    pub intervals: Vec<u32>,
}

fn default_rate() -> u32 {
    10
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MacroConfig {
    pub enabled: bool,
    pub macros: Vec<MacroDto>,
    /// Set by the backend: true while the keyboard hook is running.
    #[serde(skip_deserializing)]
    pub running: bool,
}

fn file(dir: &Path) -> PathBuf {
    dir.join("macros.json")
}

fn to_logic(list: &[MacroDto]) -> AppResult<Vec<Macro>> {
    list.iter()
        .map(|d| {
            Ok(Macro {
                trigger: d.trigger,
                actions: d.actions.clone(),
                mode: Mode::parse(&d.mode).ok_or_else(|| AppError::InvalidInput("Invalid macro mode".into()))?,
                delay_ms: d.delay_ms,
                block_trigger: d.block_trigger,
                app: d.app.as_ref().map(|a| a.trim().to_lowercase()).filter(|a| !a.is_empty()),
                enabled: d.enabled,
                rate: d.rate,
                intervals: d.intervals.clone(),
            })
        })
        .collect()
}

static NEED_MACROS: AtomicBool = AtomicBool::new(false);
static NEED_LISTEN: AtomicBool = AtomicBool::new(false);

/// The keyboard hook is shared: it runs while macros are on or the crosshair overlay
/// listens for weapon keys, and stops when neither needs it.
fn update_hook() {
    if NEED_MACROS.load(Ordering::SeqCst) || NEED_LISTEN.load(Ordering::SeqCst) {
        hook::start();
    } else {
        hook::stop();
    }
}

/// Called by the overlay when weapon-key crosshairs are switched on/off.
pub fn set_listen(on: bool) {
    NEED_LISTEN.store(on, Ordering::SeqCst);
    update_hook();
}

fn engine() -> &'static Mutex<Engine> {
    static E: OnceLock<Mutex<Engine>> = OnceLock::new();
    E.get_or_init(|| Mutex::new(Engine::default()))
}

pub fn load(dir: &Path) -> MacroConfig {
    let mut c: MacroConfig = std::fs::read_to_string(file(dir)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    c.running = hook::running() && NEED_MACROS.load(Ordering::SeqCst);
    c
}

/// Called once at startup: resumes macros if they were on.
pub fn init(dir: &Path) {
    let c = load(dir);
    if c.enabled && crate::license::is_active() {
        if let Ok(list) = to_logic(&c.macros) {
            if validate_all(&list).is_ok() {
                hook::send(lock(engine()).set(list));
                NEED_MACROS.store(true, Ordering::SeqCst);
                update_hook();
            }
        }
    }
}

pub fn save(dir: &Path, mut c: MacroConfig) -> AppResult<MacroConfig> {
    for m in &mut c.macros {
        m.name = m.name.trim().chars().take(40).collect();
        m.app = m.app.as_ref().map(|a| a.trim().to_lowercase()).filter(|a| !a.is_empty());
    }
    let list = to_logic(&c.macros)?;
    validate_all(&list).map_err(AppError::InvalidInput)?;
    if c.enabled {
        crate::license::require()?;
    }
    let tmp = dir.join("macros.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&c).map_err(|e| AppError::Internal(e.to_string()))?)?;
    std::fs::rename(&tmp, file(dir))?;

    let ups = lock(engine()).set(if c.enabled { list } else { Vec::new() });
    hook::stop_repeats();
    hook::send(ups);
    NEED_MACROS.store(c.enabled, Ordering::SeqCst);
    update_hook();
    c.running = hook::running() && NEED_MACROS.load(Ordering::SeqCst);
    Ok(c)
}

/// Called from the hook thread for every real key event.
#[cfg_attr(not(windows), allow(dead_code))]
fn on_key(vk: u16, down: bool, app: Option<&str>) -> bool {
    // Passive listener (never blocks the key): crosshair per weapon key.
    if down {
        crate::overlay::on_key(vk, app);
    }
    let Ok(mut e) = engine().try_lock() else { return false };
    let r = e.on_key(vk, down, app);
    drop(e);
    if !r.out.is_empty() {
        hook::send(r.out);
    }
    if let Some(cmd) = r.repeat {
        hook::repeat(cmd);
    }
    r.block
}

#[cfg_attr(not(windows), allow(dead_code))]
fn needs_app() -> bool {
    engine().try_lock().map(|e| e.uses_app()).unwrap_or(false) || crate::overlay::needs_app()
}

#[cfg(windows)]
mod hook {
    use super::{needs_app, on_key, Out, Repeat};
    use std::collections::HashMap;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use crate::logic::macros::is_extended;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc::{channel, Sender};
    use std::sync::{Mutex, OnceLock};
    use std::time::Duration;

    type Hwnd = *mut c_void;

    #[repr(C)]
    struct KbdLl {
        vk: u32,
        scan: u32,
        flags: u32,
        time: u32,
        extra: usize,
    }
    #[repr(C)]
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: [i32; 2],
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct KeybdInput {
        vk: u16,
        scan: u16,
        flags: u32,
        time: u32,
        extra: usize,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MouseInputPad {
        _a: [i32; 2],
        _b: [u32; 3],
        _c: usize,
    }
    #[repr(C)]
    union InputU {
        ki: KeybdInput,
        _mi: MouseInputPad,
    }
    #[repr(C)]
    struct Input {
        kind: u32,
        u: InputU,
    }

    type HookProc = unsafe extern "system" fn(i32, usize, isize) -> isize;

    #[link(name = "user32")]
    extern "system" {
        fn SetWindowsHookExW(id: i32, f: HookProc, hmod: *mut c_void, thread: u32) -> *mut c_void;
        fn CallNextHookEx(h: *mut c_void, code: i32, w: usize, l: isize) -> isize;
        fn UnhookWindowsHookEx(h: *mut c_void) -> i32;
        fn GetMessageW(m: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn PostThreadMessageW(thread: u32, msg: u32, w: usize, l: isize) -> i32;
        fn SendInput(n: u32, inputs: *const Input, size: i32) -> u32;
        fn MapVirtualKeyW(code: u32, map: u32) -> u32;
        fn GetForegroundWindow() -> Hwnd;
        fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
        fn GetCurrentThreadId() -> u32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn QueryFullProcessImageNameW(h: *mut c_void, flags: u32, buf: *mut u16, size: *mut u32) -> i32;
        fn CloseHandle(h: *mut c_void) -> i32;
    }

    const WH_KEYBOARD_LL: i32 = 13;
    const WM_KEYDOWN: usize = 0x100;
    const WM_KEYUP: usize = 0x101;
    const WM_SYSKEYDOWN: usize = 0x104;
    const WM_SYSKEYUP: usize = 0x105;
    const WM_QUIT: u32 = 0x12;
    const LLKHF_INJECTED: u32 = 0x10;
    const KEYEVENTF_EXTENDEDKEY: u32 = 0x1;
    const KEYEVENTF_KEYUP: u32 = 0x2;
    const KEYEVENTF_SCANCODE: u32 = 0x8;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    /// Marks our own events ("WRAT").
    const MARKER: usize = 0x5752_4154;

    static THREAD: AtomicU32 = AtomicU32::new(0);

    pub fn running() -> bool {
        THREAD.load(Ordering::SeqCst) != 0
    }

    fn sender() -> &'static Mutex<Sender<Vec<Out>>> {
        static S: OnceLock<Mutex<Sender<Vec<Out>>>> = OnceLock::new();
        S.get_or_init(|| {
            let (tx, rx) = channel::<Vec<Out>>();
            std::thread::Builder::new()
                .name("wrath-macro-out".into())
                .spawn(move || {
                    for batch in rx {
                        for o in batch {
                            if o.delay_ms > 0 {
                                std::thread::sleep(Duration::from_millis(o.delay_ms as u64));
                            }
                            send_key(o.vk, o.down);
                        }
                    }
                })
                .ok();
            Mutex::new(tx)
        })
    }

    fn repeaters() -> &'static Mutex<HashMap<u16, Arc<AtomicBool>>> {
        static R: OnceLock<Mutex<HashMap<u16, Arc<AtomicBool>>>> = OnceLock::new();
        R.get_or_init(|| Mutex::new(HashMap::new()))
    }

    /// Spam mode: taps the keys `rate` times per second on its own thread until stopped.
    pub fn repeat(cmd: Repeat) {
        let Ok(mut map) = repeaters().lock() else { return };
        match cmd {
            Repeat::Start { trigger, keys, delay_ms } => {
                if map.contains_key(&trigger) {
                    return;
                }
                let run = Arc::new(AtomicBool::new(true));
                map.insert(trigger, run.clone());
                // One thread per key, so every key keeps its own tempo.
                for (key, interval_ms) in keys {
                    let run = run.clone();
                    let hold = crate::logic::macros::tap_hold(interval_ms);
                    let _ = std::thread::Builder::new().name("wrath-macro-repeat".into()).spawn(move || {
                        if delay_ms > 0 {
                            std::thread::sleep(Duration::from_millis(delay_ms as u64));
                        }
                        let step = Duration::from_millis(interval_ms as u64);
                        let mut next = std::time::Instant::now();
                        while run.load(Ordering::SeqCst) {
                            send_key(key, true);
                            if hold > 0 {
                                std::thread::sleep(Duration::from_millis(hold as u64));
                            }
                            send_key(key, false);
                            next += step;
                            let now = std::time::Instant::now();
                            if next > now {
                                std::thread::sleep(next - now);
                            } else {
                                next = now;
                            }
                        }
                    });
                }
            }
            Repeat::Stop { trigger } => {
                if let Some(run) = map.remove(&trigger) {
                    run.store(false, Ordering::SeqCst);
                }
            }
        }
    }

    pub fn stop_repeats() {
        if let Ok(mut map) = repeaters().lock() {
            for (_, run) in map.drain() {
                run.store(false, Ordering::SeqCst);
            }
        }
    }

    pub fn send(out: Vec<Out>) {
        if out.is_empty() {
            return;
        }
        if let Ok(s) = sender().lock() {
            let _ = s.send(out);
        }
    }

    fn send_key(vk: u16, down: bool) {
        // Scan codes work in games that read raw input; fall back to the VK if there is none.
        let scan = unsafe { MapVirtualKeyW(vk as u32, 0) } as u16;
        let mut flags = if down { 0 } else { KEYEVENTF_KEYUP };
        if scan != 0 {
            flags |= KEYEVENTF_SCANCODE;
            if is_extended(vk) {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
        }
        let input = Input { kind: 1, u: InputU { ki: KeybdInput { vk, scan, flags, time: 0, extra: MARKER } } };
        unsafe { SendInput(1, &input, std::mem::size_of::<Input>() as i32) };
    }

    pub fn foreground_exe() -> Option<String> {
        static LAST: Mutex<(usize, Option<String>)> = Mutex::new((0, None));
        let hwnd = unsafe { GetForegroundWindow() };
        let mut last = LAST.lock().ok()?;
        if hwnd as usize == last.0 {
            return last.1.clone();
        }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
        let name = (pid != 0).then(|| unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return None;
            }
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) != 0;
            CloseHandle(h);
            ok.then(|| {
                let path = String::from_utf16_lossy(&buf[..len as usize]);
                path.rsplit('\\').next().unwrap_or("").to_lowercase()
            })
        });
        *last = (hwnd as usize, name.flatten());
        last.1.clone()
    }

    unsafe extern "system" fn proc_(code: i32, w: usize, l: isize) -> isize {
        if code >= 0 && l != 0 {
            let k = &*(l as *const KbdLl);
            let down = matches!(w, WM_KEYDOWN | WM_SYSKEYDOWN);
            let up = matches!(w, WM_KEYUP | WM_SYSKEYUP);
            if (down || up) && k.flags & LLKHF_INJECTED == 0 && k.extra != MARKER && k.vk <= 0xFF {
                let app = if needs_app() { foreground_exe() } else { None };
                if on_key(k.vk as u16, down, app.as_deref()) {
                    return 1;
                }
            }
        }
        CallNextHookEx(std::ptr::null_mut(), code, w, l)
    }

    pub fn start() {
        if running() {
            return;
        }
        let _ = sender();
        let (tx, rx) = channel::<u32>();
        let spawned = std::thread::Builder::new().name("wrath-macro-hook".into()).spawn(move || unsafe {
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, proc_, GetModuleHandleW(std::ptr::null()), 0);
            if hook.is_null() {
                let _ = tx.send(0);
                return;
            }
            let id = GetCurrentThreadId();
            THREAD.store(id, Ordering::SeqCst);
            let _ = tx.send(id);
            let mut msg: Msg = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
            UnhookWindowsHookEx(hook);
            THREAD.store(0, Ordering::SeqCst);
        });
        if spawned.is_ok() {
            let _ = rx.recv_timeout(Duration::from_secs(2));
        }
    }

    pub fn stop() {
        stop_repeats();
        let id = THREAD.load(Ordering::SeqCst);
        if id != 0 {
            unsafe { PostThreadMessageW(id, WM_QUIT, 0, 0) };
            for _ in 0..40 {
                if !running() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
        }
    }
}

#[cfg(not(windows))]
mod hook {
    use super::{Out, Repeat};
    pub fn foreground_exe() -> Option<String> {
        None
    }
    pub fn repeat(_cmd: Repeat) {}
    pub fn stop_repeats() {}
    pub fn running() -> bool {
        false
    }
    pub fn send(_out: Vec<Out>) {}
    pub fn start() {}
    pub fn stop() {}
}

/// Lower-case process name of the window in the foreground (e.g. "fortniteclient-win64-shipping.exe").
pub fn foreground_exe() -> Option<String> {
    hook::foreground_exe()
}
