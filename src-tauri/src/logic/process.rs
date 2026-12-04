//! Einstufung von Prozessen für den Prozessmanager.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcClass {
    /// Beenden führt zu Bluescreen, Abmeldung oder Sicherheitsverlust → wird verweigert.
    Critical,
    /// Wichtig für Desktop/Audio/Treiber – Beenden möglich, aber mit Warnung.
    Caution,
    Normal,
}

impl ProcClass {
    pub fn as_str(self) -> &'static str {
        match self {
            ProcClass::Critical => "critical",
            ProcClass::Caution => "caution",
            ProcClass::Normal => "normal",
        }
    }
}

const CRITICAL: &[&str] = &[
    "system", "system idle process", "registry", "memory compression", "secure system", "smss.exe", "csrss.exe",
    "wininit.exe", "winlogon.exe", "services.exe", "lsass.exe", "lsaiso.exe", "svchost.exe", "fontdrvhost.exe",
    "msmpeng.exe", "nissrv.exe", "securityhealthservice.exe", "sgrmbroker.exe", "mpdefendercoreservice.exe",
    "wudfhost.exe", "dllhost.exe", "conhost.exe", "spoolsv.exe", "wrath tweaks.exe", "wrath-tweaks.exe", "nexus tweaks.exe", "nexus-tweaks.exe",
];

const CAUTION: &[&str] = &[
    "explorer.exe", "dwm.exe", "audiodg.exe", "ctfmon.exe", "sihost.exe", "taskhostw.exe", "runtimebroker.exe",
    "searchhost.exe", "startmenuexperiencehost.exe", "shellexperiencehost.exe", "textinputhost.exe",
    "nvcontainer.exe", "nvdisplay.container.exe", "atiesrxx.exe", "atieclxx.exe", "amdrsserv.exe",
    "igfxem.exe", "rtkauduservice64.exe", "securityhealthsystray.exe", "smartscreen.exe",
];

pub fn classify(name: &str, pid: u32) -> ProcClass {
    if pid <= 4 {
        return ProcClass::Critical;
    }
    let n = name.to_ascii_lowercase();
    if CRITICAL.contains(&n.as_str()) {
        ProcClass::Critical
    } else if CAUTION.contains(&n.as_str()) {
        ProcClass::Caution
    } else {
        ProcClass::Normal
    }
}

/// Bekannte Overlays/Hooks, die in Spielen Leistung kosten oder Konflikte verursachen können.
pub const OVERLAYS: &[(&str, &str)] = &[
    ("discord.exe", "Discord (In-Game-Overlay in den Discord-Einstellungen abschaltbar)"),
    ("gameoverlayui.exe", "Steam-Overlay"),
    ("gameoverlayui64.exe", "Steam-Overlay"),
    ("nvidia overlay.exe", "NVIDIA-App-Overlay"),
    ("nvidia share.exe", "GeForce-Experience-Overlay"),
    ("gamebar.exe", "Xbox Game Bar"),
    ("gamebarftserver.exe", "Xbox Game Bar"),
    ("rtss.exe", "RivaTuner Statistics Server"),
    ("msiafterburner.exe", "MSI Afterburner"),
    ("amdrsserv.exe", "AMD Software Overlay"),
    ("overwolf.exe", "Overwolf"),
    ("medal.exe", "Medal.tv (Clip-Aufnahme)"),
    ("obs64.exe", "OBS Studio (Aufnahme/Stream)"),
];

pub fn overlay_label(name: &str) -> Option<&'static str> {
    let n = name.to_ascii_lowercase();
    OVERLAYS.iter().find(|(p, _)| *p == n).map(|(_, l)| *l)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes() {
        assert_eq!(classify("lsass.exe", 700), ProcClass::Critical);
        assert_eq!(classify("LSASS.EXE", 700), ProcClass::Critical);
        assert_eq!(classify("anything", 4), ProcClass::Critical);
        assert_eq!(classify("explorer.exe", 5000), ProcClass::Caution);
        assert_eq!(classify("chrome.exe", 5000), ProcClass::Normal);
        assert_eq!(overlay_label("Discord.exe"), Some("Discord (In-Game-Overlay in den Discord-Einstellungen abschaltbar)"));
        assert_eq!(overlay_label("notepad.exe"), None);
    }
}
