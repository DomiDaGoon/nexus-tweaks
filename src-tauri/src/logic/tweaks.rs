//! Tweak-Katalog und Statuslogik.
//!
//! Jeder Tweak beschreibt exakt, welche Werte er setzt (`optimized`) und was der
//! Windows-Standard ist (`default`). Es werden keine wirkungslosen Varianten
//! derselben Einstellung als eigene Tweaks gezählt. Alle Schlüssel wurden gegen
//! die Windows-Dokumentation bzw. die Einstellungs-App geprüft.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hive {
    Hkcu,
    Hklm,
}

impl Hive {
    pub fn as_str(self) -> &'static str {
        match self {
            Hive::Hkcu => "HKCU",
            Hive::Hklm => "HKLM",
        }
    }
}

/// Ziel einer Änderung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Reg { hive: Hive, path: String, name: String },
    /// Energieoption (AC-Wert). `scheme == None` heißt „aktives Schema“;
    /// die Engine ersetzt das beim Anwenden durch die konkrete GUID.
    Power { scheme: Option<String>, subgroup: String, setting: String },
    /// Aktives Energieschema (Wert = GUID).
    ActiveScheme,
    /// IPv4-DNS eines Adapters (Wert = "dhcp" oder "a.b.c.d,e.f.g.h").
    Dns { adapter: String },
    /// Gespeicherte Bildschirmauflösung (Wert = "BxH@Hz").
    DisplayMode { device: String },
    /// One `name=value;` field inside a REG_SZ that holds several settings
    /// (e.g. `DirectXUserGlobalSettings`). Other fields are kept untouched.
    RegField { hive: Hive, path: String, name: String, field: String },
    /// Wert in einer INI-Datei (nur freigegebene Dateien/Schlüssel, siehe `potato::is_allowed`).
    IniValue { file: String, section: Option<String>, key: String },
}

impl Target {
    pub fn needs_admin(&self) -> bool {
        matches!(self, Target::Reg { hive: Hive::Hklm, .. } | Target::RegField { hive: Hive::Hklm, .. } | Target::Dns { .. })
    }
    pub fn describe(&self) -> String {
        match self {
            Target::Reg { hive, path, name } => format!("{}\\{}\\{}", hive.as_str(), path, name),
            Target::Power { scheme, subgroup, setting } => format!(
                "powercfg {} {} {} (plugged in)",
                scheme.as_deref().unwrap_or("SCHEME_CURRENT"),
                subgroup,
                setting
            ),
            Target::ActiveScheme => "Active power plan".into(),
            Target::Dns { adapter } => format!("DNS servers (IPv4) of “{adapter}”"),
            Target::DisplayMode { device } => format!("Saved resolution of {device}"),
            Target::IniValue { file, key, .. } => format!("{key} in {file}"),
            Target::RegField { hive, path, name, field } => format!("{}\\{}\\{} → {}", hive.as_str(), path, name, field),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Val {
    Dword(u32),
    Sz(String),
    Bin(Vec<u8>),
    Absent,
}

impl Val {
    pub fn display(&self) -> String {
        match self {
            Val::Dword(v) => v.to_string(),
            Val::Sz(s) => format!("\"{s}\""),
            Val::Bin(b) => b.iter().map(|x| format!("{x:02X}")).collect::<Vec<_>>().join(" "),
            Val::Absent => "(not set)".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Gaming,
    Input,
    Power,
    Visual,
    Background,
    Privacy,
    Network,
}

impl Category {
    pub fn as_str(self) -> &'static str {
        match self {
            Category::Gaming => "gaming",
            Category::Input => "input",
            Category::Power => "power",
            Category::Visual => "visual",
            Category::Background => "background",
            Category::Privacy => "privacy",
            Category::Network => "network",
        }
    }
}

/// Art des Nutzens (Spec §16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Benefit {
    Performance,
    Stability,
    Comfort,
    Config,
}

impl Benefit {
    pub fn as_str(self) -> &'static str {
        match self {
            Benefit::Performance => "performance",
            Benefit::Stability => "stability",
            Benefit::Comfort => "comfort",
            Benefit::Config => "config",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    Immediate,
    SignOut,
    Restart,
}

impl Activation {
    pub fn as_str(self) -> &'static str {
        match self {
            Activation::Immediate => "immediate",
            Activation::SignOut => "signout",
            Activation::Restart => "restart",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Assign {
    pub target: Target,
    pub optimized: Val,
    /// Windows-Standard. `Absent` = Wert existiert standardmäßig nicht.
    pub default: Val,
    /// Werte, die für den Status als gleichwertig mit `default` gelten
    /// (z. B. „nicht gesetzt“ verhält sich wie 1).
    pub default_equivalents: Vec<Val>,
}

#[derive(Debug, Clone)]
pub struct Tweak {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub benefit: Benefit,
    pub description: &'static str,
    pub technical: &'static str,
    pub effect: &'static str,
    pub downsides: &'static str,
    pub activation: Activation,
    pub assigns: Vec<Assign>,
}

impl Tweak {
    pub fn needs_admin(&self) -> bool {
        self.assigns.iter().any(|a| a.target.needs_admin())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TweakStatus {
    Optimized,
    Default,
    Custom,
}

impl TweakStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            TweakStatus::Optimized => "optimized",
            TweakStatus::Default => "default",
            TweakStatus::Custom => "custom",
        }
    }
}

/// Status aus den aktuell gelesenen Werten (gleiche Reihenfolge wie `assigns`).
pub fn evaluate(tweak: &Tweak, current: &[Val]) -> TweakStatus {
    if current.len() != tweak.assigns.len() {
        return TweakStatus::Custom;
    }
    let all_opt = tweak.assigns.iter().zip(current).all(|(a, c)| *c == a.optimized);
    if all_opt {
        return TweakStatus::Optimized;
    }
    let all_def = tweak
        .assigns
        .iter()
        .zip(current)
        .all(|(a, c)| *c == a.default || a.default_equivalents.contains(c));
    if all_def {
        TweakStatus::Default
    } else {
        TweakStatus::Custom
    }
}

/// Reads one `name=value` field from a `a=1;b=2;` style string.
pub fn field_get(s: &str, field: &str) -> Option<String> {
    s.split(';').filter_map(|p| p.split_once('=')).find(|(k, _)| k.trim() == field).map(|(_, v)| v.trim().to_string())
}

/// Sets (`Some`) or removes (`None`) one field, keeping all others in their order.
pub fn field_set(s: &str, field: &str, value: Option<&str>) -> String {
    let mut out: Vec<(String, String)> = s
        .split(';')
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .filter(|(k, _)| !k.is_empty())
        .collect();
    match (out.iter().position(|(k, _)| k == field), value) {
        (Some(i), Some(v)) => out[i].1 = v.to_string(),
        (Some(i), None) => {
            out.remove(i);
        }
        (None, Some(v)) => out.push((field.to_string(), v.to_string())),
        (None, None) => {}
    }
    out.iter().map(|(k, v)| format!("{k}={v};")).collect()
}

/* ── Katalog ─────────────────────────────────────────────────────── */

fn reg(hive: Hive, path: &str, name: &str) -> Target {
    Target::Reg { hive, path: path.into(), name: name.into() }
}
fn pwr(subgroup: &str, setting: &str) -> Target {
    Target::Power { scheme: None, subgroup: subgroup.into(), setting: setting.into() }
}
fn dw(target: Target, opt: u32, def: u32, absent_is_default: bool) -> Assign {
    Assign {
        target,
        optimized: Val::Dword(opt),
        default: Val::Dword(def),
        default_equivalents: if absent_is_default { vec![Val::Absent] } else { vec![] },
    }
}
fn sz(target: Target, opt: &str, def: &str) -> Assign {
    Assign { target, optimized: Val::Sz(opt.into()), default: Val::Sz(def.into()), default_equivalents: vec![Val::Absent] }
}
/// DWORD, der standardmäßig nicht existiert. Undo entfernt ihn wieder.
fn dw_new(target: Target, opt: u32) -> Assign {
    Assign { target, optimized: Val::Dword(opt), default: Val::Absent, default_equivalents: vec![] }
}

const GAMEBAR: &str = r"Software\Microsoft\GameBar";
const ADV: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const CDM: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
pub const SUB_USB: &str = "2a737441-1930-4402-8d77-b2bebba308a3";
pub const SET_USB_SUSPEND: &str = "48e6b7a6-50f5-4782-a5d4-53bb8f07e226";
pub const SUB_PCIE: &str = "501a4d13-42af-4429-9fd1-a8218c268e20";
pub const SET_ASPM: &str = "ee12f906-d277-404b-b6da-e5fa1a576df5";
pub const SUB_PROC: &str = "54533251-82be-4824-96c1-47b60b740d00";
pub const SET_PROC_MIN: &str = "893dee8e-2bef-41e0-89c6-b55d0929964c";
const EDGE_POL: &str = r"SOFTWARE\Policies\Microsoft\Edge";
const CHROME_POL: &str = r"SOFTWARE\Policies\Google\Chrome";
pub const SUB_DISK: &str = "0012ee47-9041-4b5d-9b77-535fba8b1442";
pub const SET_DISK_IDLE: &str = "6738e2c4-e8a5-4a42-b16a-e040e769756e";

pub fn catalog() -> Vec<Tweak> {
    use Activation::*;
    use Benefit::*;
    use Category::*;
    use Hive::*;
    vec![
        // ── Gaming ──
        Tweak {
            id: "game_mode", name: "Turn on Windows Game Mode", category: Gaming, benefit: Performance,
            description: "Makes sure Game Mode is turned on.",
            technical: "HKCU\\Software\\Microsoft\\GameBar\\AutoGameModeEnabled = 1. Game Mode prioritises the game for CPU time and prevents Windows Update restarts and driver installs while playing.",
            effect: "More stable frame times with background activity. On by default in Windows – only has an effect if it was turned off.",
            downsides: "None known on current Windows versions.",
            activation: Immediate,
            assigns: vec![Assign { target: reg(Hkcu, GAMEBAR, "AutoGameModeEnabled"), optimized: Val::Dword(1), default: Val::Dword(1), default_equivalents: vec![Val::Absent] }],
        },
        Tweak {
            id: "game_dvr_off", name: "Background recording (Game DVR) off", category: Gaming, benefit: Performance,
            description: "Turns off the constant recording of the last minutes of gameplay and game capture.",
            technical: "HKCU\\System\\GameConfigStore\\GameDVR_Enabled = 0 and HKCU\\…\\GameDVR\\AppCaptureEnabled = 0. Background recording keeps the GPU’s hardware encoder busy and uses memory.",
            effect: "Saves GPU encoder, VRAM and disk load. Measurable mainly on weaker GPUs.",
            downsides: "Win+Alt+G (“Record last 30 sec.”) and Xbox clips no longer work.",
            activation: Immediate,
            assigns: vec![
                dw(reg(Hkcu, r"System\GameConfigStore", "GameDVR_Enabled"), 0, 1, true),
                dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled"), 0, 1, true),
            ],
        },
        Tweak {
            id: "gamebar_controller_off", name: "Don’t open Game Bar with the Xbox button", category: Gaming, benefit: Comfort,
            description: "Stops the controller’s Xbox button from putting Game Bar over the game.",
            technical: "HKCU\\Software\\Microsoft\\GameBar\\UseNexusForGameBarEnabled = 0.",
            effect: "No accidental overlay in the middle of a match.",
            downsides: "Game Bar only opens with Win+G.",
            activation: Immediate,
            assigns: vec![dw(reg(Hkcu, GAMEBAR, "UseNexusForGameBarEnabled"), 0, 1, true)],
        },
        Tweak {
            id: "hags_on", name: "Hardware-accelerated GPU scheduling", category: Gaming, benefit: Config,
            description: "Lets the GPU schedule its own video memory (HAGS).",
            technical: "HKLM\\SYSTEM\\CurrentControlSet\\Control\\GraphicsDrivers\\HwSchMode = 2. Required for DLSS Frame Generation. Needs WDDM 2.7+ and a current driver.",
            effect: "Neutral to slightly positive depending on system and game; required for DLSS 3 Frame Generation.",
            downsides: "Stutter or issues with capture software on some older systems. Needs admin rights and a restart.",
            activation: Restart,
            assigns: vec![dw_new(reg(Hklm, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode"), 2)],
        },
        Tweak {
            id: "power_throttling_off", name: "Turn off power throttling", category: Gaming, benefit: Performance,
            description: "Stops Windows from throttling background processes to efficiency cores/low clocks.",
            technical: "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Power\\PowerThrottling\\PowerThrottlingOff = 1.",
            effect: "Helps when streaming/voice tools are throttled in the background and stutter.",
            downsides: "Higher power draw, especially on laptops. Needs admin rights and a restart.",
            activation: Restart,
            assigns: vec![dw_new(reg(Hklm, r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling", "PowerThrottlingOff"), 1)],
        },
        // ── Eingabe ──
        Tweak {
            id: "mouse_accel_off", name: "Mouse acceleration off", category: Input, benefit: Performance,
            description: "Turns off “Enhance pointer precision” – the same hand movement always gives the same pointer distance.",
            technical: "HKCU\\Control Panel\\Mouse: MouseSpeed = 0, MouseThreshold1 = 0, MouseThreshold2 = 0.",
            effect: "Consistent aiming. Games using raw input are not affected anyway.",
            downsides: "The desktop pointer feels slower; adjust DPI/pointer speed if needed.",
            activation: SignOut,
            assigns: vec![
                sz(reg(Hkcu, r"Control Panel\Mouse", "MouseSpeed"), "0", "1"),
                sz(reg(Hkcu, r"Control Panel\Mouse", "MouseThreshold1"), "0", "6"),
                sz(reg(Hkcu, r"Control Panel\Mouse", "MouseThreshold2"), "0", "10"),
            ],
        },
        Tweak {
            id: "keyboard_delay_min", name: "Shortest keyboard repeat delay", category: Input, benefit: Comfort,
            description: "Sets the delay before a key repeats to the minimum.",
            technical: "HKCU\\Control Panel\\Keyboard\\KeyboardDelay = 0 (≈250 ms instead of ≈500 ms).",
            effect: "Held keys repeat sooner (text, menus). No effect on game input.",
            downsides: "Accidental double characters while typing are possible.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Keyboard", "KeyboardDelay"), "0", "1")],
        },
        Tweak {
            id: "sticky_keys_hotkey_off", name: "Sticky Keys shortcut off (5× Shift)", category: Input, benefit: Comfort,
            description: "Prevents the pop-up after pressing Shift five times – it would minimise the game.",
            technical: "HKCU\\Control Panel\\Accessibility\\StickyKeys\\Flags = 506 (default 510).",
            effect: "No unwanted Alt-Tab caused by the dialog.",
            downsides: "Sticky Keys can only be turned on in Settings.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Accessibility\StickyKeys", "Flags"), "506", "510")],
        },
        Tweak {
            id: "filter_keys_hotkey_off", name: "Filter Keys shortcut off (Shift 8 s)", category: Input, benefit: Comfort,
            description: "Prevents the pop-up when holding the right Shift key.",
            technical: "HKCU\\Control Panel\\Accessibility\\Keyboard Response\\Flags = 122 (default 126).",
            effect: "No interrupted match because of the dialog.",
            downsides: "The feature can only be turned on in Settings.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Accessibility\Keyboard Response", "Flags"), "122", "126")],
        },
        Tweak {
            id: "toggle_keys_hotkey_off", name: "Toggle Keys shortcut off (NumLock 5 s)", category: Input, benefit: Comfort,
            description: "Prevents the pop-up when holding NumLock.",
            technical: "HKCU\\Control Panel\\Accessibility\\ToggleKeys\\Flags = 58 (default 62).",
            effect: "No interrupted match because of the dialog.",
            downsides: "The feature can only be turned on in Settings.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Accessibility\ToggleKeys", "Flags"), "58", "62")],
        },
        // ── Energie ──
        Tweak {
            id: "usb_suspend_off", name: "USB power saving off", category: Power, benefit: Stability,
            description: "Stops Windows from putting USB devices (mouse, headset, audio interface) to sleep.",
            technical: "Power option “USB selective suspend” (2a737441… / 48e6b7a6…) in the active plan = Disabled (plugged in).",
            effect: "Fixes dropouts and disconnects of USB peripherals. No general latency improvement.",
            downsides: "Slightly higher idle power draw. Applies only to the active power plan.",
            activation: Immediate,
            assigns: vec![dw(pwr(SUB_USB, SET_USB_SUSPEND), 0, 1, false)],
        },
        Tweak {
            id: "pcie_aspm_off", name: "PCIe link state power saving off", category: Power, benefit: Stability,
            description: "Keeps the PCIe link (GPU, NVMe) always active.",
            technical: "Power option “Link State Power Management” (501a4d13… / ee12f906…) = Off (plugged in).",
            effect: "Can avoid rare micro-stutters when the link wakes up.",
            downsides: "Higher power draw and heat at idle.",
            activation: Immediate,
            assigns: vec![dw(pwr(SUB_PCIE, SET_ASPM), 0, 1, false)],
        },
        Tweak {
            id: "proc_min_100", name: "Minimum processor state 100 %", category: Power, benefit: Performance,
            description: "Keeps the CPU from dropping below its base clock.",
            technical: "Power option “Minimum processor state” (54533251… / 893dee8e…) = 100 % (plugged in). Default in the “Balanced” plan: 5 %.",
            effect: "Shorter ramp-up on load spikes. Usually a small effect on modern CPUs.",
            downsides: "Clearly higher idle power draw and heat.",
            activation: Immediate,
            assigns: vec![dw(pwr(SUB_PROC, SET_PROC_MIN), 100, 5, false)],
        },
        Tweak {
            id: "disk_idle_off", name: "Never turn off hard disks", category: Power, benefit: Stability,
            description: "Stops hard drives from spinning down when idle.",
            technical: "Power option “Turn off hard disk after” (0012ee47… / 6738e2c4…) = 0 (never). Default: 1200 s.",
            effect: "Prevents loading hangs when games are on an HDD that has to spin up first.",
            downsides: "HDDs keep spinning (power, noise). No effect on SSD-only systems.",
            activation: Immediate,
            assigns: vec![dw(pwr(SUB_DISK, SET_DISK_IDLE), 0, 1200, false)],
        },
        // ── Darstellung ──
        Tweak {
            id: "transparency_off", name: "Transparency effects off", category: Visual, benefit: Performance,
            description: "Turns off acrylic/glass effects in the taskbar, Start and windows.",
            technical: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\\EnableTransparency = 0.",
            effect: "Less load for the Desktop Window Manager – noticeable on integrated graphics.",
            downsides: "Plainer look.",
            activation: Immediate,
            assigns: vec![dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency"), 0, 1, true)],
        },
        Tweak {
            id: "window_anim_off", name: "Minimise/maximise window animations off", category: Visual, benefit: Comfort,
            description: "Windows snap instantly instead of animating.",
            technical: "HKCU\\Control Panel\\Desktop\\WindowMetrics\\MinAnimate = 0.",
            effect: "Alt-Tab and window switching feel more direct.",
            downsides: "Less smooth look.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Desktop\WindowMetrics", "MinAnimate"), "0", "1")],
        },
        Tweak {
            id: "taskbar_anim_off", name: "Taskbar animations off", category: Visual, benefit: Comfort,
            description: "Turns off taskbar animations.",
            technical: "HKCU\\…\\Explorer\\Advanced\\TaskbarAnimations = 0.",
            effect: "The taskbar reacts without animation delay.",
            downsides: "Takes effect after restarting Explorer or signing out.",
            activation: SignOut,
            assigns: vec![dw(reg(Hkcu, ADV, "TaskbarAnimations"), 0, 1, true)],
        },
        Tweak {
            id: "menu_delay_short", name: "Shorter menu delay", category: Visual, benefit: Comfort,
            description: "Submenus open after 100 ms instead of 400 ms.",
            technical: "HKCU\\Control Panel\\Desktop\\MenuShowDelay = 100.",
            effect: "Context menus feel faster.",
            downsides: "Submenus expand faster on hover.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Desktop", "MenuShowDelay"), "100", "400")],
        },
        Tweak {
            id: "aero_peek_off", name: "Desktop preview (Aero Peek) off", category: Visual, benefit: Comfort,
            description: "Prevents the desktop preview when pointing at the right corner of the taskbar.",
            technical: "HKCU\\Software\\Microsoft\\Windows\\DWM\\EnablePeek = 0.",
            effect: "No accidental hiding of all windows.",
            downsides: "The feature is gone.",
            activation: SignOut,
            assigns: vec![dw(reg(Hkcu, r"Software\Microsoft\Windows\DWM", "EnablePeek"), 0, 1, true)],
        },
        // ── Hintergrund ──
        Tweak {
            id: "background_apps_off", name: "Background apps (Store apps) off", category: Background, benefit: Performance,
            description: "Stops Store apps globally from running in the background.",
            technical: "HKCU\\…\\BackgroundAccessApplications\\GlobalUserDisabled = 1 and HKCU\\…\\Search\\BackgroundAppGlobalToggle = 0. Fully effective on Windows 10; on Windows 11 many apps only respect the per-app setting.",
            effect: "Less background activity and network access by Store apps.",
            downsides: "Live tiles, notifications and sync of Store apps (e.g. Mail, Calendar) may stop.",
            activation: Immediate,
            assigns: vec![
                dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled"), 1, 0, true),
                dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Search", "BackgroundAppGlobalToggle"), 0, 1, true),
            ],
        },
        Tweak {
            id: "startup_delay_off", name: "Remove startup delay", category: Background, benefit: Config,
            description: "Startup programs start right after sign-in instead of delayed.",
            technical: "HKCU\\…\\Explorer\\Serialize\\StartupDelayInMSec = 0.",
            effect: "Programs like Discord are ready sooner after login.",
            downsides: "The first seconds after login can feel slower when many startup apps are active.",
            activation: Restart,
            assigns: vec![dw_new(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec"), 0)],
        },
        Tweak {
            id: "toasts_off", name: "Pop-up notifications off", category: Background, benefit: Comfort,
            description: "Turns off toast notifications for all apps.",
            technical: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\PushNotifications\\ToastEnabled = 0.",
            effect: "No pop-ups over the game or while streaming.",
            downsides: "You miss notices from apps (the notification centre stays empty).",
            activation: SignOut,
            assigns: vec![dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\PushNotifications", "ToastEnabled"), 0, 1, true)],
        },
        Tweak {
            id: "tips_off", name: "Windows tips & suggestions off", category: Background, benefit: Comfort,
            description: "Turns off tips, welcome experiences and app suggestions in the Start menu.",
            technical: "HKCU\\…\\ContentDeliveryManager: SubscribedContent-338389Enabled, SubscribedContent-310093Enabled, SystemPaneSuggestionsEnabled, SoftLandingEnabled = 0.",
            effect: "Fewer interruptions and ads.",
            downsides: "Keine.",
            activation: SignOut,
            assigns: vec![
                dw(reg(Hkcu, CDM, "SubscribedContent-338389Enabled"), 0, 1, true),
                dw(reg(Hkcu, CDM, "SubscribedContent-310093Enabled"), 0, 1, true),
                dw(reg(Hkcu, CDM, "SystemPaneSuggestionsEnabled"), 0, 1, true),
                dw(reg(Hkcu, CDM, "SoftLandingEnabled"), 0, 1, true),
            ],
        },
        Tweak {
            id: "delivery_opt_p2p_off", name: "Update sharing with other PCs off", category: Background, benefit: Performance,
            description: "Windows no longer uploads updates to other PCs on the internet/LAN.",
            technical: "Policy HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DeliveryOptimization\\DODownloadMode = 0 (HTTP only).",
            effect: "No upload usage by Delivery Optimization while gaming.",
            downsides: "Updates are not shared between PCs on your home network. Needs admin rights.",
            activation: Restart,
            assigns: vec![dw_new(reg(Hklm, r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode"), 0)],
        },
        // ── Datenschutz ──
        Tweak {
            id: "advertising_id_off", name: "Turn off advertising ID", category: Privacy, benefit: Config,
            description: "Apps can no longer read a personalised advertising ID.",
            technical: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo\\Enabled = 0.",
            effect: "Less tracking. No performance effect.",
            downsides: "Keine.",
            activation: Immediate,
            assigns: vec![dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled"), 0, 1, true)],
        },
        Tweak {
            id: "tailored_experiences_off", name: "Tailored experiences off", category: Privacy, benefit: Config,
            description: "Microsoft doesn’t use diagnostic data for personalised tips and offers.",
            technical: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Privacy\\TailoredExperiencesWithDiagnosticDataEnabled = 0.",
            effect: "Less personalised advertising in Windows. No performance effect.",
            downsides: "Keine.",
            activation: Immediate,
            assigns: vec![dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled"), 0, 1, true)],
        },
        // ── 1.6.0: researched additions ──
        Tweak {
            id: "windowed_game_opt", name: "Optimizations for windowed games", category: Gaming, benefit: Performance,
            description: "Lets Windows 11 present DirectX 10/11 games in windowed and borderless mode with the modern flip model.",
            technical: "HKCU\\Software\\Microsoft\\DirectX\\UserGpuPreferences\\DirectXUserGlobalSettings, field SwapEffectUpgradeEnable=1 (other fields such as VRR/Auto HDR stay unchanged). Same switch as Settings → System → Display → Graphics → “Optimizations for windowed games”.",
            effect: "Microsoft states lower latency for DX10/DX11 games in windowed and borderless windowed mode. Games on DirectX 12 or Vulkan are not affected.",
            downsides: "Windows 11 only. In rare cases overlays or capture tools behave differently; can be turned off per game in Windows graphics settings. Restart the game after changing.",
            activation: Immediate,
            assigns: vec![Assign {
                target: Target::RegField { hive: Hkcu, path: r"Software\Microsoft\DirectX\UserGpuPreferences".into(), name: "DirectXUserGlobalSettings".into(), field: "SwapEffectUpgradeEnable".into() },
                optimized: Val::Sz("1".into()),
                default: Val::Absent,
                default_equivalents: vec![Val::Sz("0".into())],
            }],
        },
        Tweak {
            id: "drag_full_windows_off", name: "Show window contents while dragging off", category: Visual, benefit: Comfort,
            description: "Shows only an outline while moving windows instead of redrawing their contents.",
            technical: "HKCU\\Control Panel\\Desktop\\DragFullWindows = \"0\" (default \"1\"). Part of Windows “Adjust for best performance”.",
            effect: "Less redrawing while dragging windows – noticeable mainly on weak or integrated graphics.",
            downsides: "Window contents are not visible while dragging.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Desktop", "DragFullWindows"), "0", "1")],
        },
        Tweak {
            id: "edge_background_off", name: "Microsoft Edge: no background running", category: Background, benefit: Performance,
            description: "Stops Edge from preloading at sign-in (startup boost) and from keeping processes running after the last window is closed.",
            technical: "Official Edge policies HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge: StartupBoostEnabled = 0, BackgroundModeEnabled = 0.",
            effect: "Fewer msedge.exe processes and less RAM use while gaming when Edge is not open.",
            downsides: "Edge starts a little slower. Edge shows “Your browser is managed by your organization”. Needs admin rights.",
            activation: Immediate,
            assigns: vec![dw_new(reg(Hklm, EDGE_POL, "StartupBoostEnabled"), 0), dw_new(reg(Hklm, EDGE_POL, "BackgroundModeEnabled"), 0)],
        },
        Tweak {
            id: "chrome_background_off", name: "Google Chrome: no background running", category: Background, benefit: Performance,
            description: "Stops Chrome from keeping background apps running after the last window is closed.",
            technical: "Official Chrome policy HKLM\\SOFTWARE\\Policies\\Google\\Chrome\\BackgroundModeEnabled = 0.",
            effect: "No hidden chrome.exe processes after closing the browser.",
            downsides: "Chrome extensions/apps that rely on background mode stop when Chrome is closed. Chrome shows “Managed by your organization”. Needs admin rights.",
            activation: Immediate,
            assigns: vec![dw_new(reg(Hklm, CHROME_POL, "BackgroundModeEnabled"), 0)],
        },
        Tweak {
            id: "last_access_off", name: "NTFS last-access timestamps off", category: Background, benefit: Performance,
            description: "Windows no longer writes a “last accessed” time every time a file is read.",
            technical: "HKLM\\SYSTEM\\CurrentControlSet\\Control\\FileSystem\\NtfsDisableLastAccessUpdate = 0x80000001 (user-managed, disabled). Windows default since 1803: 0x80000002 (system-managed). Same as “fsutil behavior set disablelastaccess 1”.",
            effect: "Slightly fewer metadata writes on file access. The effect is small; mostly relevant for HDDs.",
            downsides: "Programs that rely on last-access times (some backup or cleanup tools) lose that information. Needs admin rights and a restart.",
            activation: Restart,
            assigns: vec![dw(reg(Hklm, r"SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisableLastAccessUpdate"), 0x8000_0001, 0x8000_0002, false)],
        },
        // ── Network / ping ──
        Tweak {
            id: "do_background_limit", name: "Limit background update downloads", category: Network, benefit: Stability,
            description: "Limits Windows Update/Store background downloads to 10 % of the available bandwidth.",
            technical: "Official Delivery Optimization policy HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DeliveryOptimization\\DOPercentageMaxBackgroundBandwidth = 10 (default not set = dynamic).",
            effect: "Background downloads take less of your line, so they are less likely to push up ping while you play.",
            downsides: "Background updates download more slowly. Manually started downloads are not limited. Needs admin rights.",
            activation: Immediate,
            assigns: vec![dw_new(reg(Hklm, r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DOPercentageMaxBackgroundBandwidth"), 10)],
        },
    ]
}

pub fn find(id: &str) -> Option<Tweak> {
    catalog().into_iter().find(|t| t.id == id)
}

/* ── Profile ─────────────────────────────────────────────────────── */

pub struct Profile {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub tweaks: &'static [&'static str],
    /// Bevorzugtes Energieschema (Standard-GUID). `None` = nicht ändern.
    pub power_scheme: Option<&'static str>,
}

pub const SCHEME_BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
pub const SCHEME_HIGH: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
pub const SCHEME_ULTIMATE_TEMPLATE: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";

/// Profile enthalten bewusst keine Admin-Tweaks, damit sie ohne UAC-Abfragen laufen.
pub const PROFILES: &[Profile] = &[
    Profile {
        id: "gaming", name: "Gaming Mode",
        description: "Balanced gaming setup without losing comfort: Game Mode, no background recording, no distracting pop-ups, stable USB peripherals, High performance.",
        tweaks: &["game_mode", "game_dvr_off", "gamebar_controller_off", "mouse_accel_off", "sticky_keys_hotkey_off", "filter_keys_hotkey_off", "toggle_keys_hotkey_off", "toasts_off", "usb_suspend_off"],
        power_scheme: Some(SCHEME_HIGH),
    },
    Profile {
        id: "max_performance", name: "Maximum Performance",
        description: "Everything for maximum performance – at the cost of power draw, heat and looks.",
        tweaks: &["game_mode", "game_dvr_off", "gamebar_controller_off", "mouse_accel_off", "sticky_keys_hotkey_off", "filter_keys_hotkey_off", "toggle_keys_hotkey_off", "toasts_off", "usb_suspend_off", "pcie_aspm_off", "proc_min_100", "disk_idle_off", "transparency_off", "window_anim_off", "taskbar_anim_off", "background_apps_off"],
        power_scheme: Some(SCHEME_HIGH),
    },
    Profile {
        id: "low_latency", name: "Low Latency",
        description: "Focus on response time and consistent input: no power-saving wake-up delays for CPU, PCIe and USB.",
        tweaks: &["game_mode", "game_dvr_off", "mouse_accel_off", "usb_suspend_off", "pcie_aspm_off", "proc_min_100", "toasts_off", "sticky_keys_hotkey_off", "filter_keys_hotkey_off", "toggle_keys_hotkey_off"],
        power_scheme: Some(SCHEME_HIGH),
    },
    Profile {
        id: "balanced", name: "Balanced",
        description: "Only changes without downsides for power draw or comfort. “Balanced” power plan.",
        tweaks: &["game_mode", "game_dvr_off", "sticky_keys_hotkey_off", "filter_keys_hotkey_off", "toggle_keys_hotkey_off", "tips_off"],
        power_scheme: Some(SCHEME_BALANCED),
    },
];

pub fn profile(id: &str) -> Option<&'static Profile> {
    PROFILES.iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    #[test]
    fn fields_get_and_set() {
        let s = "VRROptimizeEnable=0;SwapEffectUpgradeEnable=0;";
        assert_eq!(field_get(s, "SwapEffectUpgradeEnable").as_deref(), Some("0"));
        assert_eq!(field_get(s, "AutoHDREnable"), None);
        assert_eq!(field_set(s, "SwapEffectUpgradeEnable", Some("1")), "VRROptimizeEnable=0;SwapEffectUpgradeEnable=1;");
        assert_eq!(field_set("VRROptimizeEnable=0;", "SwapEffectUpgradeEnable", Some("1")), "VRROptimizeEnable=0;SwapEffectUpgradeEnable=1;");
        assert_eq!(field_set(s, "SwapEffectUpgradeEnable", None), "VRROptimizeEnable=0;");
        assert_eq!(field_set("", "SwapEffectUpgradeEnable", None), "");
        assert_eq!(field_set("", "A", Some("1")), "A=1;");
    }

    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_is_consistent() {
        let c = catalog();
        let ids: HashSet<_> = c.iter().map(|t| t.id).collect();
        assert_eq!(ids.len(), c.len(), "doppelte Tweak-IDs");
        for t in &c {
            assert!(!t.assigns.is_empty(), "{} ohne Zuweisung", t.id);
            for s in [t.name, t.description, t.technical, t.effect, t.downsides] {
                assert!(!s.trim().is_empty(), "{} hat leeren Text", t.id);
            }
            for a in &t.assigns {
                if t.id != "game_mode" {
                    assert_ne!(a.optimized, a.default, "{}: optimiert == Standard", t.id);
                }
                if let Target::Reg { path, name, .. } = &a.target {
                    assert!(!path.contains('"') && !path.contains('\'') && !name.contains('"'));
                    assert!(!path.starts_with('\\') && !path.ends_with('\\'));
                }
            }
        }
    }

    #[test]
    fn profiles_reference_existing_non_admin_tweaks() {
        let c = catalog();
        for p in PROFILES {
            for id in p.tweaks {
                let t = c.iter().find(|t| t.id == *id).unwrap_or_else(|| panic!("{} fehlt in {}", id, p.id));
                assert!(!t.needs_admin(), "{} im Profil {} braucht Admin", id, p.id);
            }
        }
    }

    #[test]
    fn status_evaluation() {
        let t = find("game_dvr_off").unwrap();
        assert_eq!(evaluate(&t, &[Val::Dword(0), Val::Dword(0)]), TweakStatus::Optimized);
        assert_eq!(evaluate(&t, &[Val::Dword(1), Val::Absent]), TweakStatus::Default);
        assert_eq!(evaluate(&t, &[Val::Dword(0), Val::Dword(1)]), TweakStatus::Custom);
        assert_eq!(evaluate(&t, &[Val::Dword(0)]), TweakStatus::Custom);
        let m = find("mouse_accel_off").unwrap();
        assert_eq!(evaluate(&m, &[Val::Sz("1".into()), Val::Sz("6".into()), Val::Sz("10".into())]), TweakStatus::Default);
    }

    #[test]
    fn admin_detection() {
        assert!(find("hags_on").unwrap().needs_admin());
        assert!(!find("transparency_off").unwrap().needs_admin());
    }
}
