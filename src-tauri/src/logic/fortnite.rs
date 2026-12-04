//! Fortnite Potato Graphics – Einstellungskatalog und Profile.
//!
//! Grundlage: Epic stellt klar, dass nur `GameUserSettings.ini` zum Ändern gedacht ist
//! und alle Werte dort auch im Optionsmenü verfügbar sind. Es werden nur Schlüssel
//! geändert, die in der Datei des Nutzers bereits existieren.

pub const SCALABILITY: &str = "ScalabilityGroups";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Qualitätsstufe 0 (niedrig) … 4 (episch)
    Level,
    /// Prozent (3D-Auflösung)
    Percent,
    /// True/False
    Bool,
    /// Bildrate (0 = unbegrenzt)
    Fps,
}

pub struct Setting {
    pub id: &'static str,
    pub section: Option<&'static str>,
    pub key: &'static str,
    pub label: &'static str,
    pub kind: Kind,
    pub help: &'static str,
}

pub const SETTINGS: &[Setting] = &[
    Setting { id: "resolution", section: Some(SCALABILITY), key: "sg.ResolutionQuality", label: "3D-Auflösung", kind: Kind::Percent, help: "Renderauflösung in % der Bildschirmauflösung. Größter einzelner Hebel bei GPU-Limit; unter 100 % wird das Bild unschärfer." },
    Setting { id: "view_distance", section: Some(SCALABILITY), key: "sg.ViewDistanceQuality", label: "Sichtweite", kind: Kind::Level, help: "Wie weit Objekte detailliert dargestellt werden. Kostet vor allem CPU." },
    Setting { id: "shadows", section: Some(SCALABILITY), key: "sg.ShadowQuality", label: "Schatten", kind: Kind::Level, help: "Einer der teuersten Regler. „Aus“ (0) bringt meist am meisten." },
    Setting { id: "anti_aliasing", section: Some(SCALABILITY), key: "sg.AntiAliasingQuality", label: "Kantenglättung", kind: Kind::Level, help: "Glättet Kanten. Niedrig spart GPU-Leistung, Kanten flimmern stärker." },
    Setting { id: "textures", section: Some(SCALABILITY), key: "sg.TextureQuality", label: "Texturen", kind: Kind::Level, help: "Vor allem VRAM-relevant. Bei wenig Grafikspeicher (≤ 4 GB) reduzieren." },
    Setting { id: "effects", section: Some(SCALABILITY), key: "sg.EffectsQuality", label: "Effekte", kind: Kind::Level, help: "Explosionen, Partikel. Niedrig verbessert Frametimes in Kämpfen." },
    Setting { id: "post_processing", section: Some(SCALABILITY), key: "sg.PostProcessQuality", label: "Nachbearbeitung", kind: Kind::Level, help: "Bloom, Tiefenunschärfe usw." },
    Setting { id: "foliage", section: Some(SCALABILITY), key: "sg.FoliageQuality", label: "Vegetation", kind: Kind::Level, help: "Gras und Pflanzen." },
    Setting { id: "global_illumination", section: Some(SCALABILITY), key: "sg.GlobalIlluminationQuality", label: "Globale Beleuchtung", kind: Kind::Level, help: "Nur im DirectX-12-Modus relevant (Lumen). Sehr teuer." },
    Setting { id: "reflections", section: Some(SCALABILITY), key: "sg.ReflectionQuality", label: "Reflexionen", kind: Kind::Level, help: "Nur im DirectX-12-Modus relevant. Sehr teuer." },
    Setting { id: "vsync", section: None, key: "bUseVSync", label: "V-Sync", kind: Kind::Bool, help: "Aus = geringere Eingabelatenz, dafür mögliches Tearing." },
    Setting { id: "fps_limit", section: None, key: "FrameRateLimit", label: "FPS-Limit", kind: Kind::Fps, help: "0 = unbegrenzt. Ein Limit knapp unter der stabil erreichbaren Bildrate glättet Frametimes." },
    Setting { id: "motion_blur", section: None, key: "bMotionBlur", label: "Bewegungsunschärfe", kind: Kind::Bool, help: "Rein optisch; aus ist klarer." },
];

pub fn setting(id: &str) -> Option<&'static Setting> {
    SETTINGS.iter().find(|s| s.id == id)
}

pub struct Profile {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub hardware: &'static str,
    /// (Setting-ID, Zielwert)
    pub values: &'static [(&'static str, f64)],
}

pub const PROFILES: &[Profile] = &[
    Profile {
        id: "standard", name: "Standard Performance",
        description: "Gute Sicht, teure Effekte aus. Ausgewogen für Mittelklasse-PCs.",
        hardware: "Aktuelle Mittelklasse-GPU (z. B. GTX 1660 / RX 6600 und besser).",
        values: &[("resolution", 100.0), ("view_distance", 2.0), ("shadows", 0.0), ("anti_aliasing", 1.0), ("textures", 2.0), ("effects", 0.0), ("post_processing", 0.0), ("foliage", 0.0), ("global_illumination", 0.0), ("reflections", 0.0), ("vsync", 0.0), ("motion_blur", 0.0)],
    },
    Profile {
        id: "low", name: "Low Graphics",
        description: "Alle Qualitätsstufen niedrig bei voller 3D-Auflösung.",
        hardware: "Ältere dedizierte GPUs, Gaming-Laptops der Einstiegsklasse.",
        values: &[("resolution", 100.0), ("view_distance", 1.0), ("shadows", 0.0), ("anti_aliasing", 0.0), ("textures", 1.0), ("effects", 0.0), ("post_processing", 0.0), ("foliage", 0.0), ("global_illumination", 0.0), ("reflections", 0.0), ("vsync", 0.0), ("motion_blur", 0.0)],
    },
    Profile {
        id: "potato", name: "Potato Graphics",
        description: "Alles auf Minimum, 3D-Auflösung 75 %. Maximale Bildrate auf schwacher Hardware.",
        hardware: "Integrierte Grafik (Intel UHD/Iris, AMD Vega), GPUs mit ≤ 4 GB VRAM.",
        values: &[("resolution", 75.0), ("view_distance", 0.0), ("shadows", 0.0), ("anti_aliasing", 0.0), ("textures", 0.0), ("effects", 0.0), ("post_processing", 0.0), ("foliage", 0.0), ("global_illumination", 0.0), ("reflections", 0.0), ("vsync", 0.0), ("motion_blur", 0.0)],
    },
    Profile {
        id: "ultra_low", name: "Ultra Low",
        description: "Wie Potato, 3D-Auflösung 50 %. Deutlich unscharf – nur wenn sonst nichts reicht.",
        hardware: "Sehr schwache iGPUs, ältere Laptops unterhalb der Mindestanforderungen.",
        values: &[("resolution", 50.0), ("view_distance", 0.0), ("shadows", 0.0), ("anti_aliasing", 0.0), ("textures", 0.0), ("effects", 0.0), ("post_processing", 0.0), ("foliage", 0.0), ("global_illumination", 0.0), ("reflections", 0.0), ("vsync", 0.0), ("motion_blur", 0.0)],
    },
];

pub fn profile(id: &str) -> Option<&'static Profile> {
    PROFILES.iter().find(|p| p.id == id)
}

/// Prüft einen Wert für eine Einstellung.
pub fn validate(s: &Setting, v: f64) -> Result<(), String> {
    let ok = match s.kind {
        Kind::Level => (0.0..=4.0).contains(&v) && v.fract() == 0.0,
        Kind::Percent => (25.0..=100.0).contains(&v),
        Kind::Bool => v == 0.0 || v == 1.0,
        Kind::Fps => v == 0.0 || (30.0..=1000.0).contains(&v),
    };
    if ok {
        Ok(())
    } else {
        Err(format!("Ungültiger Wert {v} für {}", s.label))
    }
}

/// Wert im Dateiformat, angelehnt an den vorhandenen Wert.
pub fn render(s: &Setting, v: f64, original: &str) -> String {
    match s.kind {
        Kind::Bool => if v != 0.0 { "True".into() } else { "False".into() },
        _ => super::ini::format_like(original, v),
    }
}

/// Wert aus der Datei als Zahl (Bool → 0/1).
pub fn parse(s: &Setting, raw: &str) -> Option<f64> {
    match s.kind {
        Kind::Bool => match raw.to_ascii_lowercase().as_str() {
            "true" => Some(1.0),
            "false" => Some(0.0),
            _ => None,
        },
        _ => raw.parse::<f64>().ok(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_valid() {
        for p in PROFILES {
            for (id, v) in p.values {
                let s = setting(id).unwrap_or_else(|| panic!("{id} fehlt"));
                validate(s, *v).unwrap();
            }
        }
    }

    #[test]
    fn render_parse() {
        let res = setting("resolution").unwrap();
        assert_eq!(render(res, 75.0, "100.000000"), "75.000000");
        let vs = setting("vsync").unwrap();
        assert_eq!(render(vs, 0.0, "True"), "False");
        assert_eq!(parse(vs, "True"), Some(1.0));
        assert_eq!(parse(setting("shadows").unwrap(), "3"), Some(3.0));
        assert!(validate(setting("shadows").unwrap(), 5.0).is_err());
        assert!(validate(setting("fps_limit").unwrap(), 10.0).is_err());
        assert!(validate(setting("fps_limit").unwrap(), 0.0).is_ok());
    }
}
