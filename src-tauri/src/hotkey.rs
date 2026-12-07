//! Global hotkey for the crosshair overlay (Win32 RegisterHotKey on its own thread).
//! The key combination is reserved while WRATH runs, so pick one you don't use in games.

use tauri::AppHandle;

use crate::overlay::Hotkey;

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;

    #[repr(C)]
    struct Msg {
        hwnd: *mut c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: [i32; 2],
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterHotKey(hwnd: *mut c_void, id: i32, mods: u32, vk: u32) -> i32;
        fn UnregisterHotKey(hwnd: *mut c_void, id: i32) -> i32;
        fn GetMessageW(m: *mut Msg, hwnd: *mut c_void, min: u32, max: u32) -> i32;
        fn PostThreadMessageW(thread: u32, msg: u32, w: usize, l: isize) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThreadId() -> u32;
    }

    const WM_HOTKEY: u32 = 0x312;
    const WM_QUIT: u32 = 0x12;
    const MOD_ALT: u32 = 0x1;
    const MOD_CONTROL: u32 = 0x2;
    const MOD_SHIFT: u32 = 0x4;
    const MOD_NOREPEAT: u32 = 0x4000;

    static THREAD: AtomicU32 = AtomicU32::new(0);

    fn stop() {
        let id = THREAD.swap(0, Ordering::SeqCst);
        if id != 0 {
            unsafe { PostThreadMessageW(id, WM_QUIT, 0, 0) };
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    pub fn set(app: &AppHandle, hk: Option<Hotkey>) {
        stop();
        let Some(hk) = hk else { return };
        let app = app.clone();
        let _ = std::thread::Builder::new().name("wrath-hotkey".into()).spawn(move || unsafe {
            let mods = MOD_NOREPEAT
                | if hk.ctrl { MOD_CONTROL } else { 0 }
                | if hk.shift { MOD_SHIFT } else { 0 }
                | if hk.alt { MOD_ALT } else { 0 };
            if RegisterHotKey(std::ptr::null_mut(), 1, mods, hk.vk as u32) == 0 {
                return; // already taken by another program
            }
            THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
            let mut msg: Msg = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                if msg.message == WM_HOTKEY {
                    crate::overlay::toggle(&app);
                }
            }
            UnregisterHotKey(std::ptr::null_mut(), 1);
        });
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub fn set(_app: &AppHandle, _hk: Option<Hotkey>) {}
}

pub fn set(app: &AppHandle, hk: Option<Hotkey>) {
    imp::set(app, hk);
}
