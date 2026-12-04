//! Minimaler, formattreuer INI-Editor für Unreal-Konfigurationsdateien.
//!
//! - Ändert ausschließlich Werte von Schlüsseln, die bereits existieren.
//! - Erhält Reihenfolge, Kommentare, Leerzeilen und Zeilenenden (CRLF/LF).
//! - Neue Schlüssel werden nie angelegt – unbekannte Einstellungen gibt es nicht.

fn split_lines(text: &str) -> (Vec<&str>, &'static str) {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    (text.split(nl).collect(), nl)
}

fn section_of(line: &str) -> Option<&str> {
    let t = line.trim();
    (t.starts_with('[') && t.ends_with(']')).then(|| &t[1..t.len() - 1])
}

/// Findet `(Zeilenindex, Wert)` eines Schlüssels. `section = None` → erste Fundstelle in beliebiger Sektion.
fn find(lines: &[&str], section: Option<&str>, key: &str) -> Option<(usize, String)> {
    let mut current: Option<&str> = None;
    for (i, line) in lines.iter().enumerate() {
        if let Some(s) = section_of(line) {
            current = Some(s);
            continue;
        }
        if section.is_some() && current != section {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        if k.trim().eq_ignore_ascii_case(key) && !line.trim_start().starts_with(';') {
            return Some((i, v.trim().to_string()));
        }
    }
    None
}

pub fn get(text: &str, section: Option<&str>, key: &str) -> Option<String> {
    let (lines, _) = split_lines(text);
    find(&lines, section, key).map(|(_, v)| v)
}

/// Setzt einen vorhandenen Wert. Fehler, wenn der Schlüssel nicht existiert.
pub fn set(text: &str, section: Option<&str>, key: &str, value: &str) -> Result<String, String> {
    if value.contains(['\n', '\r']) {
        return Err("Ungültiger Wert".into());
    }
    let (lines, nl) = split_lines(text);
    let (idx, _) = find(&lines, section, key).ok_or_else(|| format!("Schlüssel {key} nicht vorhanden"))?;
    let old = lines[idx];
    let k = old.split_once('=').map(|(k, _)| k).unwrap_or(key);
    let new_line = format!("{k}={value}");
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    out[idx] = new_line;
    Ok(out.join(nl))
}

/// Formatiert einen Zahlenwert im Stil des vorhandenen Werts (`75` vs. `75.000000`).
pub fn format_like(original: &str, value: f64) -> String {
    if original.contains('.') {
        format!("{value:.6}")
    } else {
        format!("{}", value.round() as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[/Script/FortniteGame.FortGameUserSettings]\r\nbUseVSync=True\r\nFrameRateLimit=0.000000\r\n\r\n[ScalabilityGroups]\r\nsg.ResolutionQuality=100.000000\r\nsg.ShadowQuality=3\r\n; sg.TextureQuality=9\r\n";

    #[test]
    fn read_values() {
        assert_eq!(get(SAMPLE, Some("ScalabilityGroups"), "sg.ShadowQuality").as_deref(), Some("3"));
        assert_eq!(get(SAMPLE, None, "bUseVSync").as_deref(), Some("True"));
        assert_eq!(get(SAMPLE, Some("ScalabilityGroups"), "bUseVSync"), None);
        assert_eq!(get(SAMPLE, None, "sg.TextureQuality"), None); // auskommentiert
    }

    #[test]
    fn write_preserves_format() {
        let out = set(SAMPLE, Some("ScalabilityGroups"), "sg.ShadowQuality", "0").unwrap();
        assert!(out.contains("sg.ShadowQuality=0\r\n"));
        assert_eq!(out.len(), SAMPLE.len()); // gleich lang, nur der Wert ist anders
        assert!(out.contains("\r\n\r\n[ScalabilityGroups]"));
        assert!(set(SAMPLE, None, "Unbekannt", "1").is_err());
        assert!(set(SAMPLE, None, "bUseVSync", "a\nb").is_err());
    }

    #[test]
    fn number_format() {
        assert_eq!(format_like("100.000000", 75.0), "75.000000");
        assert_eq!(format_like("3", 0.0), "0");
    }
}
