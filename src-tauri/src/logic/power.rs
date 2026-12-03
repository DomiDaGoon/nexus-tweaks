//! Parser für `powercfg`-Ausgaben (sprachunabhängig).

use super::text::is_guid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PowerPlan {
    pub guid: String,
    pub name: String,
    pub active: bool,
}

/// Parst `powercfg /list`. Zeilen sehen sprachabhängig etwa so aus:
/// `GUID des Energieschemas: 381b4222-f694-41f0-9685-ff5bb260df2e  (Ausbalanciert) *`
pub fn parse_list(text: &str) -> Vec<PowerPlan> {
    let mut plans = Vec::new();
    for line in text.lines() {
        let Some(guid) = find_guid(line) else { continue };
        let rest = &line[line.find(&guid).map(|i| i + guid.len()).unwrap_or(line.len())..];
        let name = match (rest.find('('), rest.rfind(')')) {
            (Some(a), Some(b)) if b > a => rest[a + 1..b].trim().to_string(),
            _ => guid.clone(),
        };
        let active = rest.trim_end().ends_with('*');
        plans.push(PowerPlan { guid, name, active });
    }
    plans
}

fn find_guid(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    if bytes.len() < 36 {
        return None;
    }
    (0..=bytes.len() - 36).find_map(|i| {
        let cand = line.get(i..i + 36)?;
        is_guid(cand).then(|| cand.to_ascii_lowercase())
    })
}

/// Liest den AC-Wert aus `powercfg /q SCHEME SUB SETTING`.
/// Die letzten beiden Hex-Werte (`0x…`) der Ausgabe sind immer AC und DC.
pub fn parse_query_ac(text: &str) -> Option<u32> {
    let hex: Vec<u32> = text
        .lines()
        .filter_map(|l| {
            let i = l.find("0x")?;
            let h: String = l[i + 2..].chars().take_while(|c| c.is_ascii_hexdigit()).collect();
            u32::from_str_radix(&h, 16).ok()
        })
        .collect();
    if hex.len() >= 2 {
        Some(hex[hex.len() - 2])
    } else {
        None
    }
}

/// Erste GUID in der Ausgabe von `powercfg -duplicatescheme` bzw. `/getactivescheme`.
pub fn first_guid(text: &str) -> Option<String> {
    text.lines().find_map(find_guid)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST_DE: &str = "\nBestehende Energieschemen (* Aktiv)\n-----------------------------------\nGUID des Energieschemas: 381b4222-f694-41f0-9685-ff5bb260df2e  (Ausbalanciert) *\nGUID des Energieschemas: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (Höchstleistung)\nGUID des Energieschemas: a1841308-3541-4fab-bc81-f71556f20b4a  (Energiesparmodus)\n";

    #[test]
    fn list() {
        let p = parse_list(LIST_DE);
        assert_eq!(p.len(), 3);
        assert_eq!(p[0].name, "Ausbalanciert");
        assert!(p[0].active);
        assert!(!p[1].active);
        assert_eq!(p[1].name, "Höchstleistung");
        assert_eq!(p[2].guid, "a1841308-3541-4fab-bc81-f71556f20b4a");
    }

    #[test]
    fn query_index_setting() {
        let q = "GUID des Energieschemas: 381b4222-f694-41f0-9685-ff5bb260df2e  (Ausbalanciert)\n  GUID der Untergruppe: 2a737441-1930-4402-8d77-b2bebba308a3  (USB-Einstellungen)\n    GUID der Energieeinstellung: 48e6b7a6-50f5-4782-a5d4-53bb8f07e226  (Einstellung für selektives USB-Energiesparen)\n      Index der möglichen Einstellung: 000\n      Anzeigename der möglichen Einstellungen: Deaktiviert\n      Index der möglichen Einstellung: 001\n      Anzeigename der möglichen Einstellungen: Aktiviert\n    Index der aktuellen Wechselstromeinstellung: 0x00000001\n    Index der aktuellen Gleichstromeinstellung: 0x00000000\n";
        assert_eq!(parse_query_ac(q), Some(1));
    }

    #[test]
    fn query_range_setting() {
        let q = "    Minimale mögliche Einstellung: 0x00000000\n    Maximale mögliche Einstellung: 0x00000064\n    Mögliche Einstellungsinkremente: 0x00000001\n    Einheiten für mögliche Einstellungen: %\n    Index der aktuellen Wechselstromeinstellung: 0x00000005\n    Index der aktuellen Gleichstromeinstellung: 0x00000005\n";
        assert_eq!(parse_query_ac(q), Some(5));
        assert_eq!(parse_query_ac("nichts"), None);
    }

    #[test]
    fn guid_extract() {
        assert_eq!(
            first_guid("GUID des Energieschemas: E9A42B02-D5DF-448D-AA00-03F14749EB61  (Ultimative Leistung)"),
            Some("e9a42b02-d5df-448d-aa00-03f14749eb61".into())
        );
    }
}
