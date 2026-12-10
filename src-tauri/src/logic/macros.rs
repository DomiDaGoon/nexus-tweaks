//! Key macros: pure engine (no Windows calls), fully testable.
//!
//! A macro has a trigger key and up to `MAX_ACTIONS` extra keys:
//! - `Hold`: the extra keys go down with the trigger and up when it is released.
//! - `Tap`:  each extra key is pressed and released once when the trigger goes down.
//! - `Repeat`: the keys are tapped again and again ("spam") while the trigger is held,
//!   `rate` times per second. The trigger itself may be one of the keys (E spams E).
//!
//! Simulated (injected) input is never fed into the engine, so macros cannot
//! trigger each other or loop.

use std::collections::HashSet;

pub const MAX_MACROS: usize = 32;
pub const MAX_ACTIONS: usize = 8;
pub const MAX_DELAY_MS: u32 = 2000;
/// Gap between down and up of a tapped key; many games poll input per frame.
pub const TAP_HOLD_MS: u32 = 15;
pub const MIN_RATE: u32 = 1;
pub const MAX_RATE: u32 = 50;
/// Per-key spam interval limits in ms.
pub const MIN_INTERVAL_MS: u32 = 1;
pub const MAX_INTERVAL_MS: u32 = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Hold,
    Tap,
    Repeat,
}

impl Mode {
    pub fn parse(s: &str) -> Option<Mode> {
        match s {
            "hold" => Some(Mode::Hold),
            "tap" => Some(Mode::Tap),
            "repeat" => Some(Mode::Repeat),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Hold => "hold",
            Mode::Tap => "tap",
            Mode::Repeat => "repeat",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Macro {
    pub trigger: u16,
    pub actions: Vec<u16>,
    pub mode: Mode,
    /// Wait before the extra keys are sent.
    pub delay_ms: u32,
    /// Swallow the trigger key itself (remap instead of "additionally").
    pub block_trigger: bool,
    /// Lower-case process name (e.g. "fortniteclient-win64-shipping.exe"); None = everywhere.
    pub app: Option<String>,
    pub enabled: bool,
    /// Presses per second for `Repeat` (used when `intervals` is empty).
    pub rate: u32,
    /// `Repeat`: own interval in ms for each extra key (same order as `actions`).
    pub intervals: Vec<u32>,
}

impl Macro {
    /// Each spammed key with its interval in ms.
    pub fn repeat_keys(&self) -> Vec<(u16, u32)> {
        let fallback = repeat_timing(self.rate).0;
        self.actions.iter().enumerate().map(|(i, &k)| (k, self.intervals.get(i).copied().unwrap_or(fallback))).collect()
    }
}

/// One simulated key event; `delay_ms` is waited before sending it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Out {
    pub vk: u16,
    pub down: bool,
    pub delay_ms: u32,
}

/// Keys that can't be used: mouse buttons (1–6), and VKs outside the keyboard range.
pub fn valid_vk(vk: u16) -> bool {
    (8..=254).contains(&vk)
}

/// Keys that need KEYEVENTF_EXTENDEDKEY when sent by scan code.
pub fn is_extended(vk: u16) -> bool {
    matches!(
        vk,
        0x21..=0x28 // PageUp, PageDown, End, Home, arrows
            | 0x2D | 0x2E // Insert, Delete
            | 0x5B | 0x5C | 0x5D // Win keys, Apps
            | 0x6F // Numpad /
            | 0x90 // NumLock
            | 0xA3 | 0xA5 // RCtrl, RAlt
    )
}

pub fn validate(m: &Macro) -> Result<(), String> {
    if !valid_vk(m.trigger) {
        return Err("Invalid trigger key".into());
    }
    if m.actions.is_empty() {
        return Err("Add at least one key to press".into());
    }
    if m.actions.len() > MAX_ACTIONS {
        return Err(format!("At most {MAX_ACTIONS} keys per macro"));
    }
    if m.actions.iter().any(|&a| !valid_vk(a)) {
        return Err("Invalid key in macro".into());
    }
    if m.mode != Mode::Repeat && m.actions.contains(&m.trigger) {
        return Err("The trigger key can't also be an extra key".into());
    }
    if m.mode == Mode::Repeat {
        if m.intervals.is_empty() {
            if !(MIN_RATE..=MAX_RATE).contains(&m.rate) {
                return Err(format!("Speed must be between {MIN_RATE} and {MAX_RATE} per second"));
            }
        } else if m.intervals.len() != m.actions.len() || m.intervals.iter().any(|i| !(MIN_INTERVAL_MS..=MAX_INTERVAL_MS).contains(i)) {
            return Err(format!("Each interval must be between {MIN_INTERVAL_MS} and {MAX_INTERVAL_MS} ms"));
        }
    }
    if m.delay_ms > MAX_DELAY_MS {
        return Err(format!("Delay must be at most {MAX_DELAY_MS} ms"));
    }
    if let Some(app) = &m.app {
        let ok = !app.is_empty() && app.len() <= 260 && app.ends_with(".exe") && !app.contains(['\\', '/', ':']);
        if !ok {
            return Err("Invalid program name".into());
        }
    }
    Ok(())
}

pub fn validate_all(list: &[Macro]) -> Result<(), String> {
    if list.len() > MAX_MACROS {
        return Err(format!("At most {MAX_MACROS} macros"));
    }
    for m in list {
        validate(m)?;
    }
    // Two enabled macros on the same trigger for the same app would fire both – forbid it.
    let mut seen = HashSet::new();
    for m in list.iter().filter(|m| m.enabled) {
        if !seen.insert((m.trigger, m.app.clone())) {
            return Err("Two active macros use the same trigger key".into());
        }
    }
    Ok(())
}

#[derive(Debug, Default)]
pub struct Engine {
    macros: Vec<Macro>,
    /// Physically held trigger keys (to ignore auto-repeat).
    held: HashSet<u16>,
    /// Triggers with a running repeat ("spam").
    repeating: HashSet<u16>,
    /// Triggers whose key-down was swallowed – their key-up must be swallowed too.
    blocked: HashSet<u16>,
    /// Extra keys currently held down by Hold macros, per trigger.
    holding: Vec<(u16, Vec<u16>)>,
}

/// Start/stop of a repeating ("spam") macro; the timing runs on the Windows side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Repeat {
    /// Each key is spammed on its own schedule: (key, interval in ms).
    Start { trigger: u16, keys: Vec<(u16, u32)>, delay_ms: u32 },
    Stop { trigger: u16 },
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reaction {
    pub block: bool,
    pub out: Vec<Out>,
    pub repeat: Option<Repeat>,
}

/// Interval between presses, and how long each press is held (a short, game-friendly tap).
pub fn repeat_timing(rate: u32) -> (u32, u32) {
    let interval = 1000 / rate.clamp(MIN_RATE, MAX_RATE);
    (interval, tap_hold(interval))
}

/// How long one spammed press is held. Below 3 ms there's no room: down and up go out back to back.
pub fn tap_hold(interval_ms: u32) -> u32 {
    if interval_ms < 3 {
        0
    } else {
        (interval_ms / 3).clamp(1, TAP_HOLD_MS)
    }
}

impl Engine {
    pub fn new(macros: Vec<Macro>) -> Self {
        Self { macros, ..Default::default() }
    }

    /// Replaces the macros; returns key-ups for everything still held.
    pub fn set(&mut self, macros: Vec<Macro>) -> Vec<Out> {
        let ups = self.release_all();
        self.macros = macros;
        ups
    }

    /// True if any active macro is limited to one program (then the foreground app is looked up).
    pub fn uses_app(&self) -> bool {
        self.macros.iter().any(|m| m.enabled && m.app.is_some())
    }

    pub fn release_all(&mut self) -> Vec<Out> {
        self.held.clear();
        self.blocked.clear();
        self.repeating.clear();
        self.holding
            .drain(..)
            .flat_map(|(_, keys)| keys.into_iter().rev().map(|vk| Out { vk, down: false, delay_ms: 0 }))
            .collect()
    }

    fn find(&self, vk: u16, app: Option<&str>) -> Option<&Macro> {
        // App-specific macros win over global ones.
        let mut global = None;
        for m in self.macros.iter().filter(|m| m.enabled && m.trigger == vk) {
            match (&m.app, app) {
                (Some(a), Some(cur)) if a == cur => return Some(m),
                (None, _) => global = global.or(Some(m)),
                _ => {}
            }
        }
        global
    }

    /// A real (non-injected) key event. `app` = lower-case foreground process name.
    pub fn on_key(&mut self, vk: u16, down: bool, app: Option<&str>) -> Reaction {
        if down {
            let repeat = !self.held.insert(vk);
            let Some(m) = self.find(vk, app).cloned() else {
                return Reaction::default();
            };
            if repeat {
                return Reaction { block: self.blocked.contains(&vk), ..Default::default() };
            }
            // Spamming the trigger key itself: the game must only see the simulated taps.
            let block = m.block_trigger || (m.mode == Mode::Repeat && m.actions.contains(&vk));
            if block {
                self.blocked.insert(vk);
            }
            let mut out = Vec::new();
            match m.mode {
                Mode::Hold => {
                    for (i, &a) in m.actions.iter().enumerate() {
                        out.push(Out { vk: a, down: true, delay_ms: if i == 0 { m.delay_ms } else { 0 } });
                    }
                    self.holding.push((vk, m.actions.clone()));
                }
                Mode::Tap => {
                    for (i, &a) in m.actions.iter().enumerate() {
                        out.push(Out { vk: a, down: true, delay_ms: if i == 0 { m.delay_ms } else { 0 } });
                        out.push(Out { vk: a, down: false, delay_ms: TAP_HOLD_MS });
                    }
                }
                Mode::Repeat => {
                    self.repeating.insert(vk);
                    return Reaction {
                        block,
                        out,
                        repeat: Some(Repeat::Start { trigger: vk, keys: m.repeat_keys(), delay_ms: m.delay_ms }),
                    };
                }
            }
            Reaction { block, out, repeat: None }
        } else {
            self.held.remove(&vk);
            let mut out = Vec::new();
            if let Some(pos) = self.holding.iter().position(|(t, _)| *t == vk) {
                let (_, keys) = self.holding.remove(pos);
                out.extend(keys.into_iter().rev().map(|a| Out { vk: a, down: false, delay_ms: 0 }));
            }
            let _ = app;
            let repeat = self.repeating.remove(&vk).then_some(Repeat::Stop { trigger: vk });
            Reaction { block: self.blocked.remove(&vk), out, repeat }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const F: u16 = 0x46;
    const G: u16 = 0x47;
    const H: u16 = 0x48;

    fn mk(mode: Mode) -> Macro {
        Macro { trigger: F, actions: vec![G], mode, delay_ms: 0, block_trigger: false, app: None, enabled: true, rate: 10, intervals: vec![] }
    }

    #[test]
    fn hold_mirrors_trigger() {
        let mut e = Engine::new(vec![mk(Mode::Hold)]);
        let r = e.on_key(F, true, None);
        assert!(!r.block);
        assert_eq!(r.out, vec![Out { vk: G, down: true, delay_ms: 0 }]);
        // auto-repeat: nothing new
        assert!(e.on_key(F, true, None).out.is_empty());
        let r = e.on_key(F, false, None);
        assert_eq!(r.out, vec![Out { vk: G, down: false, delay_ms: 0 }]);
    }

    #[test]
    fn tap_presses_once_per_press() {
        let mut m = mk(Mode::Tap);
        m.actions = vec![G, H];
        m.delay_ms = 50;
        let mut e = Engine::new(vec![m]);
        let r = e.on_key(F, true, None);
        assert_eq!(r.out.len(), 4);
        assert_eq!(r.out[0], Out { vk: G, down: true, delay_ms: 50 });
        assert_eq!(r.out[1], Out { vk: G, down: false, delay_ms: TAP_HOLD_MS });
        assert_eq!(r.out[2].vk, H);
        assert!(e.on_key(F, true, None).out.is_empty());
        assert!(e.on_key(F, false, None).out.is_empty());
    }

    #[test]
    fn block_trigger_swallows_down_repeat_and_up() {
        let mut m = mk(Mode::Hold);
        m.block_trigger = true;
        let mut e = Engine::new(vec![m]);
        assert!(e.on_key(F, true, None).block);
        assert!(e.on_key(F, true, None).block);
        assert!(e.on_key(F, false, None).block);
        assert!(!e.on_key(G, true, None).block);
    }

    #[test]
    fn app_filter() {
        let mut m = mk(Mode::Tap);
        m.app = Some("game.exe".into());
        let mut e = Engine::new(vec![m]);
        assert!(e.on_key(F, true, Some("discord.exe")).out.is_empty());
        e.on_key(F, false, Some("discord.exe"));
        assert_eq!(e.on_key(F, true, Some("game.exe")).out.len(), 2);
        e.on_key(F, false, Some("game.exe"));
        assert!(e.on_key(F, true, None).out.is_empty());
    }

    #[test]
    fn up_is_only_blocked_if_down_was() {
        let mut m = mk(Mode::Tap);
        m.block_trigger = true;
        m.app = Some("game.exe".into());
        let mut e = Engine::new(vec![m]);
        // pressed outside the game, released inside: must not get stuck
        assert!(!e.on_key(F, true, Some("x.exe")).block);
        assert!(!e.on_key(F, false, Some("game.exe")).block);
    }

    #[test]
    fn app_specific_beats_global() {
        let global = mk(Mode::Tap);
        let mut special = mk(Mode::Tap);
        special.actions = vec![H];
        special.app = Some("game.exe".into());
        let mut e = Engine::new(vec![global, special]);
        assert_eq!(e.on_key(F, true, Some("game.exe")).out[0].vk, H);
        e.on_key(F, false, Some("game.exe"));
        assert_eq!(e.on_key(F, true, Some("other.exe")).out[0].vk, G);
    }

    #[test]
    fn disabled_macro_does_nothing() {
        let mut m = mk(Mode::Hold);
        m.enabled = false;
        let mut e = Engine::new(vec![m]);
        assert_eq!(e.on_key(F, true, None), Reaction::default());
    }

    #[test]
    fn release_all_lifts_held_keys() {
        let mut e = Engine::new(vec![mk(Mode::Hold)]);
        e.on_key(F, true, None);
        let ups = e.set(vec![]);
        assert_eq!(ups, vec![Out { vk: G, down: false, delay_ms: 0 }]);
        assert!(e.on_key(F, false, None).out.is_empty());
    }

    #[test]
    fn repeat_spams_while_held() {
        let mut m = mk(Mode::Repeat);
        m.actions = vec![F]; // E spams E
        m.rate = 20;
        let mut e = Engine::new(vec![m.clone()]);
        assert!(validate(&m).is_ok());
        let r = e.on_key(F, true, None);
        assert!(r.block, "own key must be blocked while spamming");
        assert_eq!(r.repeat, Some(Repeat::Start { trigger: F, keys: vec![(F, 50)], delay_ms: 0 }));
        // auto-repeat of the held key: no second start
        assert_eq!(e.on_key(F, true, None).repeat, None);
        let r = e.on_key(F, false, None);
        assert!(r.block);
        assert_eq!(r.repeat, Some(Repeat::Stop { trigger: F }));
        // spamming another key keeps the trigger itself unless blocked
        let mut e = Engine::new(vec![mk(Mode::Repeat)]);
        assert!(!e.on_key(F, true, None).block);
        assert_eq!(repeat_timing(50), (20, 6));
        assert_eq!(tap_hold(1), 0);
        assert_eq!(tap_hold(3), 1);
        // own interval per key: P held → F every 1 ms, G every 3 ms
        let mut pm = mk(Mode::Repeat);
        pm.trigger = 0x50;
        pm.actions = vec![F, G];
        pm.intervals = vec![1, 3];
        assert!(validate(&pm).is_ok());
        let mut e = Engine::new(vec![pm.clone()]);
        assert_eq!(e.on_key(0x50, true, None).repeat, Some(Repeat::Start { trigger: 0x50, keys: vec![(F, 1), (G, 3)], delay_ms: 0 }));
        pm.intervals = vec![1];
        assert!(validate(&pm).is_err(), "one interval per key");
        pm.intervals = vec![0, 3];
        assert!(validate(&pm).is_err());
        pm.intervals = vec![1, 1001];
        assert!(validate(&pm).is_err());
        assert_eq!(repeat_timing(1), (1000, 15));
        let mut bad = mk(Mode::Repeat);
        bad.rate = 0;
        assert!(validate(&bad).is_err());
        bad.rate = 51;
        assert!(validate(&bad).is_err());
    }

    #[test]
    fn validation() {
        assert!(validate(&mk(Mode::Hold)).is_ok());
        let mut m = mk(Mode::Hold);
        m.actions = vec![F];
        assert!(validate(&m).is_err());
        m.actions = vec![];
        assert!(validate(&m).is_err());
        let mut m = mk(Mode::Hold);
        m.trigger = 1; // left mouse button
        assert!(validate(&m).is_err());
        let mut m = mk(Mode::Hold);
        m.delay_ms = 5000;
        assert!(validate(&m).is_err());
        let mut m = mk(Mode::Hold);
        m.app = Some(r"C:\x.exe".into());
        assert!(validate(&m).is_err());
        assert!(validate_all(&[mk(Mode::Hold), mk(Mode::Tap)]).is_err());
        let mut b = mk(Mode::Tap);
        b.enabled = false;
        assert!(validate_all(&[mk(Mode::Hold), b]).is_ok());
        assert!(is_extended(0x25) && !is_extended(G));
    }
}
