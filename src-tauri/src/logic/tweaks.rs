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
    /// Wert in einer INI-Datei (nur freigegebene Dateien/Schlüssel, siehe `potato::is_allowed`).
    IniValue { file: String, section: Option<String>, key: String },
}

impl Target {
    pub fn needs_admin(&self) -> bool {
        matches!(self, Target::Reg { hive: Hive::Hklm, .. } | Target::Dns { .. })
    }
    pub fn describe(&self) -> String {
        match self {
            Target::Reg { hive, path, name } => format!("{}\\{}\\{}", hive.as_str(), path, name),
            Target::Power { scheme, subgroup, setting } => format!(
                "powercfg {} {} {} (Netzbetrieb)",
                scheme.as_deref().unwrap_or("SCHEME_CURRENT"),
                subgroup,
                setting
            ),
            Target::ActiveScheme => "Aktives Energieschema".into(),
            Target::Dns { adapter } => format!("DNS-Server (IPv4) von „{adapter}“"),
            Target::DisplayMode { device } => format!("Gespeicherte Auflösung von {device}"),
            Target::IniValue { file, key, .. } => format!("{key} in {file}"),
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
            Val::Absent => "(nicht gesetzt)".into(),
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
            id: "game_mode", name: "Windows-Spielmodus aktivieren", category: Gaming, benefit: Performance,
            description: "Stellt sicher, dass der Spielmodus eingeschaltet ist.",
            technical: "HKCU\\Software\\Microsoft\\GameBar\\AutoGameModeEnabled = 1. Der Spielmodus priorisiert das Spiel bei der CPU-Zuteilung und verhindert Windows-Update-Neustarts sowie Treiberinstallationen während des Spielens.",
            effect: "Stabilere Frametimes bei Hintergrundaktivität. Ist bei Windows standardmäßig an – Wirkung nur, falls er deaktiviert wurde.",
            downsides: "Keine bekannten auf aktuellen Windows-Versionen.",
            activation: Immediate,
            assigns: vec![Assign { target: reg(Hkcu, GAMEBAR, "AutoGameModeEnabled"), optimized: Val::Dword(1), default: Val::Dword(1), default_equivalents: vec![Val::Absent] }],
        },
        Tweak {
            id: "game_dvr_off", name: "Hintergrundaufzeichnung (Game DVR) aus", category: Gaming, benefit: Performance,
            description: "Deaktiviert die ständige Aufzeichnung der letzten Spielminuten und Game Capture.",
            technical: "HKCU\\System\\GameConfigStore\\GameDVR_Enabled = 0 und HKCU\\…\\GameDVR\\AppCaptureEnabled = 0. Die Hintergrundaufzeichnung nutzt den Hardware-Encoder der GPU dauerhaft und belegt Speicher.",
            effect: "Spart GPU-Encoder-, VRAM- und Datenträgerlast. Messbar vor allem bei schwächeren GPUs.",
            downsides: "Win+Alt+G („Letzte 30 Sek. aufzeichnen“) und Xbox-Clips funktionieren nicht mehr.",
            activation: Immediate,
            assigns: vec![
                dw(reg(Hkcu, r"System\GameConfigStore", "GameDVR_Enabled"), 0, 1, true),
                dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled"), 0, 1, true),
            ],
        },
        Tweak {
            id: "gamebar_controller_off", name: "Game Bar nicht per Xbox-Taste öffnen", category: Gaming, benefit: Comfort,
            description: "Verhindert, dass die Xbox-Taste am Controller die Game Bar über das Spiel legt.",
            technical: "HKCU\\Software\\Microsoft\\GameBar\\UseNexusForGameBarEnabled = 0.",
            effect: "Kein versehentliches Overlay mitten im Spiel.",
            downsides: "Game Bar nur noch per Win+G erreichbar.",
            activation: Immediate,
            assigns: vec![dw(reg(Hkcu, GAMEBAR, "UseNexusForGameBarEnabled"), 0, 1, true)],
        },
        Tweak {
            id: "hags_on", name: "Hardwarebeschleunigte GPU-Planung", category: Gaming, benefit: Config,
            description: "Lässt die GPU ihren Videospeicher selbst planen (HAGS).",
            technical: "HKLM\\SYSTEM\\CurrentControlSet\\Control\\GraphicsDrivers\\HwSchMode = 2. Voraussetzung für DLSS Frame Generation. Erfordert WDDM 2.7+ und aktuellen Treiber.",
            effect: "Je nach System und Spiel neutral bis leicht positiv; Pflicht für DLSS 3 Frame Generation.",
            downsides: "Auf manchen älteren Systemen Ruckler oder Probleme mit Aufnahme-Software. Benötigt Adminrechte und Neustart.",
            activation: Restart,
            assigns: vec![dw_new(reg(Hklm, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode"), 2)],
        },
        Tweak {
            id: "power_throttling_off", name: "Power Throttling deaktivieren", category: Gaming, benefit: Performance,
            description: "Verhindert, dass Windows Hintergrundprozesse auf Effizienzkerne/niedrige Takte drosselt.",
            technical: "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Power\\PowerThrottling\\PowerThrottlingOff = 1.",
            effect: "Hilft, wenn Streaming-/Voice-Tools im Hintergrund gedrosselt werden und dadurch ruckeln.",
            downsides: "Höherer Stromverbrauch, vor allem auf Laptops. Adminrechte und Neustart nötig.",
            activation: Restart,
            assigns: vec![dw_new(reg(Hklm, r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling", "PowerThrottlingOff"), 1)],
        },
        // ── Eingabe ──
        Tweak {
            id: "mouse_accel_off", name: "Mausbeschleunigung aus", category: Input, benefit: Performance,
            description: "Deaktiviert „Zeigerbeschleunigung verbessern“ – gleiche Handbewegung = gleiche Zeigerstrecke.",
            technical: "HKCU\\Control Panel\\Mouse: MouseSpeed = 0, MouseThreshold1 = 0, MouseThreshold2 = 0.",
            effect: "Konsistentes Aiming. Spiele mit Raw Input sind davon ohnehin nicht betroffen.",
            downsides: "Desktop-Zeiger fühlt sich langsamer an; ggf. DPI/Zeigergeschwindigkeit anpassen.",
            activation: SignOut,
            assigns: vec![
                sz(reg(Hkcu, r"Control Panel\Mouse", "MouseSpeed"), "0", "1"),
                sz(reg(Hkcu, r"Control Panel\Mouse", "MouseThreshold1"), "0", "6"),
                sz(reg(Hkcu, r"Control Panel\Mouse", "MouseThreshold2"), "0", "10"),
            ],
        },
        Tweak {
            id: "keyboard_delay_min", name: "Kürzeste Tastatur-Wiederholverzögerung", category: Input, benefit: Comfort,
            description: "Setzt die Verzögerung bis zur Tastenwiederholung auf das Minimum.",
            technical: "HKCU\\Control Panel\\Keyboard\\KeyboardDelay = 0 (≈250 ms statt ≈500 ms).",
            effect: "Gehaltene Tasten wiederholen schneller (Text, Menüs). Kein Einfluss auf Spiel-Input.",
            downsides: "Versehentliche Doppelzeichen beim Tippen möglich.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Keyboard", "KeyboardDelay"), "0", "1")],
        },
        Tweak {
            id: "sticky_keys_hotkey_off", name: "Einrastfunktion-Shortcut aus (5× Shift)", category: Input, benefit: Comfort,
            description: "Verhindert das Popup nach fünfmal Shift – minimiert sonst das Spiel.",
            technical: "HKCU\\Control Panel\\Accessibility\\StickyKeys\\Flags = 506 (Standard 510).",
            effect: "Kein ungewolltes Alt-Tab durch das Dialogfenster.",
            downsides: "Einrastfunktion nur noch über die Einstellungen aktivierbar.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Accessibility\StickyKeys", "Flags"), "506", "510")],
        },
        Tweak {
            id: "filter_keys_hotkey_off", name: "Anschlagverzögerung-Shortcut aus (Shift 8 s)", category: Input, benefit: Comfort,
            description: "Verhindert das Popup beim langen Halten der rechten Shift-Taste.",
            technical: "HKCU\\Control Panel\\Accessibility\\Keyboard Response\\Flags = 122 (Standard 126).",
            effect: "Kein Spielabbruch durch das Dialogfenster.",
            downsides: "Funktion nur noch über die Einstellungen aktivierbar.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Accessibility\Keyboard Response", "Flags"), "122", "126")],
        },
        Tweak {
            id: "toggle_keys_hotkey_off", name: "Statustasten-Ton-Shortcut aus (NumLock 5 s)", category: Input, benefit: Comfort,
            description: "Verhindert das Popup beim langen Halten von NumLock.",
            technical: "HKCU\\Control Panel\\Accessibility\\ToggleKeys\\Flags = 58 (Standard 62).",
            effect: "Kein Spielabbruch durch das Dialogfenster.",
            downsides: "Funktion nur noch über die Einstellungen aktivierbar.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Accessibility\ToggleKeys", "Flags"), "58", "62")],
        },
        // ── Energie ──
        Tweak {
            id: "usb_suspend_off", name: "USB-Energiesparmodus aus", category: Power, benefit: Stability,
            description: "Verhindert, dass Windows USB-Geräte (Maus, Headset, Interface) schlafen legt.",
            technical: "Energieoption „Selektives USB-Energiesparen“ (2a737441… / 48e6b7a6…) im aktiven Schema = Deaktiviert (Netzbetrieb).",
            effect: "Behebt Aussetzer und Verbindungsabbrüche von USB-Peripherie. Keine pauschale Latenzverbesserung.",
            downsides: "Etwas höherer Verbrauch im Leerlauf. Gilt nur für das aktive Energieschema.",
            activation: Immediate,
            assigns: vec![dw(pwr(SUB_USB, SET_USB_SUSPEND), 0, 1, false)],
        },
        Tweak {
            id: "pcie_aspm_off", name: "PCIe-Verbindungszustand-Energiesparen aus", category: Power, benefit: Stability,
            description: "Hält die PCIe-Verbindung (GPU, NVMe) dauerhaft aktiv.",
            technical: "Energieoption „Verbindungszustand-Energieverwaltung“ (501a4d13… / ee12f906…) = Aus (Netzbetrieb).",
            effect: "Kann seltene Mikroruckler beim Aufwachen der Verbindung vermeiden.",
            downsides: "Höherer Stromverbrauch und Wärme im Leerlauf.",
            activation: Immediate,
            assigns: vec![dw(pwr(SUB_PCIE, SET_ASPM), 0, 1, false)],
        },
        Tweak {
            id: "proc_min_100", name: "Minimaler Prozessorzustand 100 %", category: Power, benefit: Performance,
            description: "Lässt die CPU nicht unter ihren Basistakt fallen.",
            technical: "Energieoption „Minimaler Leistungszustand des Prozessors“ (54533251… / 893dee8e…) = 100 % (Netzbetrieb). Standard im Profil „Ausbalanciert“: 5 %.",
            effect: "Kürzere Hochtaktzeiten bei Lastspitzen. Auf modernen CPUs meist kleiner Effekt.",
            downsides: "Deutlich höherer Leerlaufverbrauch und Wärme.",
            activation: Immediate,
            assigns: vec![dw(pwr(SUB_PROC, SET_PROC_MIN), 100, 5, false)],
        },
        Tweak {
            id: "disk_idle_off", name: "Festplatten nie abschalten", category: Power, benefit: Stability,
            description: "Verhindert das Herunterfahren von Festplatten nach Leerlauf.",
            technical: "Energieoption „Festplatte ausschalten nach“ (0012ee47… / 6738e2c4…) = 0 (nie). Standard: 1200 s.",
            effect: "Verhindert Ladehänger, wenn Spiele auf einer HDD liegen, die erst anlaufen muss.",
            downsides: "HDDs laufen dauerhaft (Strom, Geräusch). Für reine SSD-Systeme ohne Wirkung.",
            activation: Immediate,
            assigns: vec![dw(pwr(SUB_DISK, SET_DISK_IDLE), 0, 1200, false)],
        },
        // ── Darstellung ──
        Tweak {
            id: "transparency_off", name: "Transparenzeffekte aus", category: Visual, benefit: Performance,
            description: "Deaktiviert Acryl-/Glas-Effekte in Taskleiste, Start und Fenstern.",
            technical: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\\EnableTransparency = 0.",
            effect: "Weniger Last für den Desktop Window Manager – spürbar auf integrierter Grafik.",
            downsides: "Optisch schlichter.",
            activation: Immediate,
            assigns: vec![dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency"), 0, 1, true)],
        },
        Tweak {
            id: "window_anim_off", name: "Fensteranimationen beim Minimieren/Maximieren aus", category: Visual, benefit: Comfort,
            description: "Fenster springen sofort statt zu animieren.",
            technical: "HKCU\\Control Panel\\Desktop\\WindowMetrics\\MinAnimate = 0.",
            effect: "Alt-Tab und Fensterwechsel wirken direkter.",
            downsides: "Weniger flüssige Optik.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Desktop\WindowMetrics", "MinAnimate"), "0", "1")],
        },
        Tweak {
            id: "taskbar_anim_off", name: "Taskleistenanimationen aus", category: Visual, benefit: Comfort,
            description: "Deaktiviert Animationen der Taskleiste.",
            technical: "HKCU\\…\\Explorer\\Advanced\\TaskbarAnimations = 0.",
            effect: "Taskleiste reagiert ohne Animationsverzögerung.",
            downsides: "Wird nach Neustart des Explorers oder Abmelden wirksam.",
            activation: SignOut,
            assigns: vec![dw(reg(Hkcu, ADV, "TaskbarAnimations"), 0, 1, true)],
        },
        Tweak {
            id: "menu_delay_short", name: "Kürzere Menüverzögerung", category: Visual, benefit: Comfort,
            description: "Untermenüs öffnen nach 100 ms statt 400 ms.",
            technical: "HKCU\\Control Panel\\Desktop\\MenuShowDelay = 100.",
            effect: "Kontextmenüs fühlen sich schneller an.",
            downsides: "Untermenüs klappen beim Überfahren schneller auf.",
            activation: SignOut,
            assigns: vec![sz(reg(Hkcu, r"Control Panel\Desktop", "MenuShowDelay"), "100", "400")],
        },
        Tweak {
            id: "aero_peek_off", name: "Desktopvorschau (Aero Peek) aus", category: Visual, benefit: Comfort,
            description: "Verhindert die Desktop-Vorschau beim Zeigen auf die rechte Taskleistenecke.",
            technical: "HKCU\\Software\\Microsoft\\Windows\\DWM\\EnablePeek = 0.",
            effect: "Kein versehentliches Ausblenden aller Fenster.",
            downsides: "Funktion entfällt.",
            activation: SignOut,
            assigns: vec![dw(reg(Hkcu, r"Software\Microsoft\Windows\DWM", "EnablePeek"), 0, 1, true)],
        },
        // ── Hintergrund ──
        Tweak {
            id: "background_apps_off", name: "Hintergrund-Apps (Store-Apps) aus", category: Background, benefit: Performance,
            description: "Verbietet Store-Apps global, im Hintergrund zu laufen.",
            technical: "HKCU\\…\\BackgroundAccessApplications\\GlobalUserDisabled = 1 und HKCU\\…\\Search\\BackgroundAppGlobalToggle = 0. Wirkt vollständig unter Windows 10; unter Windows 11 respektieren viele Apps nur die Einstellung pro App.",
            effect: "Weniger Hintergrundaktivität und Netzwerkzugriffe durch Store-Apps.",
            downsides: "Live-Kacheln, Benachrichtigungen und Synchronisierung von Store-Apps (z. B. Mail, Kalender) können ausbleiben.",
            activation: Immediate,
            assigns: vec![
                dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled"), 1, 0, true),
                dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Search", "BackgroundAppGlobalToggle"), 0, 1, true),
            ],
        },
        Tweak {
            id: "startup_delay_off", name: "Autostart-Verzögerung entfernen", category: Background, benefit: Config,
            description: "Autostart-Programme starten sofort nach der Anmeldung statt verzögert.",
            technical: "HKCU\\…\\Explorer\\Serialize\\StartupDelayInMSec = 0.",
            effect: "Programme wie Discord sind nach dem Login schneller bereit.",
            downsides: "Die ersten Sekunden nach dem Login können sich träger anfühlen, wenn viele Autostarts aktiv sind.",
            activation: Restart,
            assigns: vec![dw_new(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec"), 0)],
        },
        Tweak {
            id: "toasts_off", name: "Popup-Benachrichtigungen aus", category: Background, benefit: Comfort,
            description: "Deaktiviert Toast-Benachrichtigungen aller Apps.",
            technical: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\PushNotifications\\ToastEnabled = 0.",
            effect: "Keine Popups über dem Spiel oder beim Streamen.",
            downsides: "Du verpasst Hinweise von Apps (die Mitteilungszentrale bleibt leer).",
            activation: SignOut,
            assigns: vec![dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\PushNotifications", "ToastEnabled"), 0, 1, true)],
        },
        Tweak {
            id: "tips_off", name: "Windows-Tipps & Vorschläge aus", category: Background, benefit: Comfort,
            description: "Deaktiviert Tipps, Willkommens-Erlebnisse und App-Vorschläge im Startmenü.",
            technical: "HKCU\\…\\ContentDeliveryManager: SubscribedContent-338389Enabled, SubscribedContent-310093Enabled, SystemPaneSuggestionsEnabled, SoftLandingEnabled = 0.",
            effect: "Weniger Unterbrechungen und Werbeeinblendungen.",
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
            id: "delivery_opt_p2p_off", name: "Update-Verteilung an andere PCs aus", category: Background, benefit: Performance,
            description: "Windows lädt Updates nicht mehr an andere PCs im Internet/LAN hoch.",
            technical: "Richtlinie HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DeliveryOptimization\\DODownloadMode = 0 (nur HTTP).",
            effect: "Kein Upload-Verbrauch durch Übermittlungsoptimierung während des Spielens.",
            downsides: "Updates im Heimnetz werden nicht zwischen PCs geteilt. Adminrechte nötig.",
            activation: Restart,
            assigns: vec![dw_new(reg(Hklm, r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode"), 0)],
        },
        // ── Datenschutz ──
        Tweak {
            id: "advertising_id_off", name: "Werbe-ID deaktivieren", category: Privacy, benefit: Config,
            description: "Apps können keine personalisierte Werbe-ID mehr abfragen.",
            technical: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo\\Enabled = 0.",
            effect: "Weniger Tracking. Kein Performance-Effekt.",
            downsides: "Keine.",
            activation: Immediate,
            assigns: vec![dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled"), 0, 1, true)],
        },
        Tweak {
            id: "tailored_experiences_off", name: "Maßgeschneiderte Erfahrungen aus", category: Privacy, benefit: Config,
            description: "Microsoft nutzt Diagnosedaten nicht für personalisierte Tipps und Angebote.",
            technical: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Privacy\\TailoredExperiencesWithDiagnosticDataEnabled = 0.",
            effect: "Weniger personalisierte Werbung in Windows. Kein Performance-Effekt.",
            downsides: "Keine.",
            activation: Immediate,
            assigns: vec![dw(reg(Hkcu, r"Software\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled"), 0, 1, true)],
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
        description: "Ausgewogene Gaming-Konfiguration ohne Komfortverlust: Spielmodus, keine Hintergrundaufzeichnung, keine störenden Popups, stabile USB-Peripherie, Höchstleistung.",
        tweaks: &["game_mode", "game_dvr_off", "gamebar_controller_off", "mouse_accel_off", "sticky_keys_hotkey_off", "filter_keys_hotkey_off", "toggle_keys_hotkey_off", "toasts_off", "usb_suspend_off"],
        power_scheme: Some(SCHEME_HIGH),
    },
    Profile {
        id: "max_performance", name: "Maximum Performance",
        description: "Alles für maximale Leistung – auf Kosten von Stromverbrauch, Wärme und Optik.",
        tweaks: &["game_mode", "game_dvr_off", "gamebar_controller_off", "mouse_accel_off", "sticky_keys_hotkey_off", "filter_keys_hotkey_off", "toggle_keys_hotkey_off", "toasts_off", "usb_suspend_off", "pcie_aspm_off", "proc_min_100", "disk_idle_off", "transparency_off", "window_anim_off", "taskbar_anim_off", "background_apps_off"],
        power_scheme: Some(SCHEME_HIGH),
    },
    Profile {
        id: "low_latency", name: "Low Latency",
        description: "Fokus auf Reaktionszeit und konstante Eingabe: keine Energiespar-Aufwachzeiten bei CPU, PCIe und USB.",
        tweaks: &["game_mode", "game_dvr_off", "mouse_accel_off", "usb_suspend_off", "pcie_aspm_off", "proc_min_100", "toasts_off", "sticky_keys_hotkey_off", "filter_keys_hotkey_off", "toggle_keys_hotkey_off"],
        power_scheme: Some(SCHEME_HIGH),
    },
    Profile {
        id: "balanced", name: "Balanced",
        description: "Nur Änderungen ohne Nachteile bei Verbrauch oder Komfort. Energieschema „Ausbalanciert“.",
        tweaks: &["game_mode", "game_dvr_off", "sticky_keys_hotkey_off", "filter_keys_hotkey_off", "toggle_keys_hotkey_off", "tips_off"],
        power_scheme: Some(SCHEME_BALANCED),
    },
];

pub fn profile(id: &str) -> Option<&'static Profile> {
    PROFILES.iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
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
