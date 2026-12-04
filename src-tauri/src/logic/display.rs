//! True Stretched – reine Logik: Modus-Strings, Seitenverhältnisse, Presets, Validierung.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    pub width: u32,
    pub height: u32,
    pub hz: u32,
}

/// Format im Änderungsprotokoll: `1440x1080@240`.
pub fn format_mode(m: Mode) -> String {
    format!("{}x{}@{}", m.width, m.height, m.hz)
}

pub fn parse_mode(s: &str) -> Option<Mode> {
    let (res, hz) = s.trim().split_once('@')?;
    let (w, h) = res.split_once('x')?;
    Some(Mode { width: w.parse().ok()?, height: h.parse().ok()?, hz: hz.parse().ok()? })
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// Seitenverhältnis als gebräuchlicher Name (z. B. „16:9“, „4:3“) oder gekürzter Bruch.
pub fn aspect_label(w: u32, h: u32) -> String {
    if w == 0 || h == 0 {
        return "–".into();
    }
    let r = w as f64 / h as f64;
    const KNOWN: &[(&str, f64)] = &[
        ("32:9", 32.0 / 9.0), ("21:9", 64.0 / 27.0), ("16:9", 16.0 / 9.0), ("16:10", 1.6), ("3:2", 1.5),
        ("4:3", 4.0 / 3.0), ("5:4", 1.25), ("1:1", 1.0),
    ];
    if let Some((n, _)) = KNOWN.iter().find(|(_, v)| (r - v).abs() < 0.012) {
        return (*n).into();
    }
    let g = gcd(w, h);
    format!("{}:{}", w / g, h / g)
}

#[derive(Debug, Clone, PartialEq)]
pub struct StretchInfo {
    pub aspect: String,
    pub pixels: u64,
    /// Pixelanzahl relativ zur nativen Auflösung in Prozent.
    pub pixel_percent: f64,
    /// Horizontale Streckung, wenn das Bild auf die volle native Breite gezogen wird (1.0 = keine).
    pub horizontal_stretch: f64,
    /// true, wenn das Seitenverhältnis von der nativen Auflösung abweicht (→ Skalierung nötig).
    pub needs_scaling: bool,
}

pub fn stretch_info(w: u32, h: u32, native_w: u32, native_h: u32) -> StretchInfo {
    let pixels = w as u64 * h as u64;
    let native_px = (native_w as u64 * native_h as u64).max(1);
    let r = w as f64 / h.max(1) as f64;
    let nr = native_w as f64 / native_h.max(1) as f64;
    StretchInfo {
        aspect: aspect_label(w, h),
        pixels,
        pixel_percent: pixels as f64 / native_px as f64 * 100.0,
        horizontal_stretch: if r > 0.0 { nr / r } else { 1.0 },
        needs_scaling: (r - nr).abs() > 0.01,
    }
}

pub fn validate_custom(name: &str, w: u32, h: u32, hz: Option<u32>) -> Result<(), String> {
    let n = name.trim();
    if n.is_empty() || n.chars().count() > 40 {
        return Err("Name: 1–40 Zeichen".into());
    }
    if !(640..=7680).contains(&w) || !(480..=4320).contains(&h) {
        return Err("Auflösung muss zwischen 640×480 und 7680×4320 liegen".into());
    }
    if let Some(f) = hz {
        if !(24..=540).contains(&f) {
            return Err("Bildwiederholrate muss zwischen 24 und 540 Hz liegen".into());
        }
    }
    Ok(())
}

pub struct BuiltinPreset {
    pub id: &'static str,
    pub name: &'static str,
    pub width: u32,
    pub height: u32,
    pub category: &'static str,
}

pub const CATEGORIES: &[&str] = &["Popular Stretched", "4:3", "5:4", "16:10", "Low Resolution"];

pub const BUILTIN: &[BuiltinPreset] = &[
    BuiltinPreset { id: "b-1440x1080", name: "1440 × 1080", width: 1440, height: 1080, category: "Popular Stretched" },
    BuiltinPreset { id: "b-1600x1080", name: "1600 × 1080", width: 1600, height: 1080, category: "Popular Stretched" },
    BuiltinPreset { id: "b-1720x1080", name: "1720 × 1080", width: 1720, height: 1080, category: "Popular Stretched" },
    BuiltinPreset { id: "b-1280x960", name: "1280 × 960", width: 1280, height: 960, category: "4:3" },
    BuiltinPreset { id: "b-1024x768", name: "1024 × 768", width: 1024, height: 768, category: "4:3" },
    BuiltinPreset { id: "b-1152x864", name: "1152 × 864", width: 1152, height: 864, category: "4:3" },
    BuiltinPreset { id: "b-1280x1024", name: "1280 × 1024", width: 1280, height: 1024, category: "5:4" },
    BuiltinPreset { id: "b-1440x900", name: "1440 × 900", width: 1440, height: 900, category: "16:10" },
    BuiltinPreset { id: "b-1680x1050", name: "1680 × 1050", width: 1680, height: 1050, category: "16:10" },
    BuiltinPreset { id: "b-1920x1200", name: "1920 × 1200", width: 1920, height: 1200, category: "16:10" },
    BuiltinPreset { id: "b-1280x720", name: "1280 × 720", width: 1280, height: 720, category: "Low Resolution" },
    BuiltinPreset { id: "b-800x600", name: "800 × 600", width: 800, height: 600, category: "Low Resolution" },
];

/// Höchste verfügbare Bildwiederholrate für eine Auflösung (oder die gewünschte, falls vorhanden).
pub fn pick_hz(available: &[Mode], w: u32, h: u32, wanted: Option<u32>) -> Option<u32> {
    let mut hzs: Vec<u32> = available.iter().filter(|m| m.width == w && m.height == h).map(|m| m.hz).collect();
    hzs.sort_unstable();
    match wanted {
        Some(x) => hzs.contains(&x).then_some(x),
        None => hzs.last().copied(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_roundtrip() {
        let m = Mode { width: 1440, height: 1080, hz: 240 };
        assert_eq!(format_mode(m), "1440x1080@240");
        assert_eq!(parse_mode("1440x1080@240"), Some(m));
        assert_eq!(parse_mode(" 1920x1080@60 "), Some(Mode { width: 1920, height: 1080, hz: 60 }));
        assert_eq!(parse_mode("1440x1080"), None);
        assert_eq!(parse_mode("ax1@2"), None);
    }

    #[test]
    fn aspects() {
        assert_eq!(aspect_label(1920, 1080), "16:9");
        assert_eq!(aspect_label(1440, 1080), "4:3");
        assert_eq!(aspect_label(1280, 1024), "5:4");
        assert_eq!(aspect_label(1680, 1050), "16:10");
        assert_eq!(aspect_label(2560, 1080), "21:9");
        assert_eq!(aspect_label(1600, 1080), "40:27");
        assert_eq!(aspect_label(0, 1080), "–");
    }

    #[test]
    fn stretch() {
        let s = stretch_info(1440, 1080, 1920, 1080);
        assert!(s.needs_scaling);
        assert!((s.horizontal_stretch - 4.0 / 3.0).abs() < 1e-9);
        assert!((s.pixel_percent - 75.0).abs() < 1e-9);
        let n = stretch_info(1920, 1080, 1920, 1080);
        assert!(!n.needs_scaling);
        assert_eq!(n.horizontal_stretch, 1.0);
    }

    #[test]
    fn validation() {
        assert!(validate_custom("Mein Stretched", 1440, 1080, Some(240)).is_ok());
        assert!(validate_custom("", 1440, 1080, None).is_err());
        assert!(validate_custom("x", 320, 240, None).is_err());
        assert!(validate_custom("x", 1440, 1080, Some(1000)).is_err());
    }

    #[test]
    fn hz_pick() {
        let a = [
            Mode { width: 1440, height: 1080, hz: 60 },
            Mode { width: 1440, height: 1080, hz: 144 },
            Mode { width: 1920, height: 1080, hz: 240 },
        ];
        assert_eq!(pick_hz(&a, 1440, 1080, None), Some(144));
        assert_eq!(pick_hz(&a, 1440, 1080, Some(60)), Some(60));
        assert_eq!(pick_hz(&a, 1440, 1080, Some(240)), None);
        assert_eq!(pick_hz(&a, 1280, 960, None), None);
    }

    #[test]
    fn builtin_unique() {
        let mut ids: Vec<_> = BUILTIN.iter().map(|p| p.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), BUILTIN.len());
        assert!(BUILTIN.iter().all(|p| CATEGORIES.contains(&p.category)));
    }
}
