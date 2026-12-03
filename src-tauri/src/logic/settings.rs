//! Validierung von Benutzereinstellungen.
//! Ungültige Werte werden abgelehnt statt stillschweigend korrigiert,
//! damit das Frontend dem Nutzer eine klare Rückmeldung geben kann.

/// Kleinstes erlaubtes Monitoring-Intervall. Darunter wird die App selbst
/// zur messbaren Last (Spec §19).
pub const MIN_INTERVAL_MS: u64 = 500;
/// Größtes erlaubtes Monitoring-Intervall.
pub const MAX_INTERVAL_MS: u64 = 10_000;
/// Standardintervall.
pub const DEFAULT_INTERVAL_MS: u64 = 1_000;
/// Wie viele Sekunden Verlauf die Live-Diagramme zeigen.
pub const DEFAULT_HISTORY_SECS: u64 = 180;

pub fn validate_interval(ms: u64) -> Result<u64, String> {
    if (MIN_INTERVAL_MS..=MAX_INTERVAL_MS).contains(&ms) {
        Ok(ms)
    } else {
        Err(format!(
            "Monitoring-Intervall muss zwischen {MIN_INTERVAL_MS} und {MAX_INTERVAL_MS} ms liegen (erhalten: {ms} ms)"
        ))
    }
}

/// Anzahl Datenpunkte, die für `history_secs` Verlauf bei `interval_ms` nötig sind.
/// Mindestens 2, damit ein Diagramm überhaupt eine Linie zeichnen kann.
pub fn history_capacity(interval_ms: u64, history_secs: u64) -> usize {
    if interval_ms == 0 {
        return 2;
    }
    let points = (history_secs * 1000).div_ceil(interval_ms);
    points.max(2) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_bounds() {
        assert_eq!(validate_interval(MIN_INTERVAL_MS), Ok(MIN_INTERVAL_MS));
        assert_eq!(validate_interval(MAX_INTERVAL_MS), Ok(MAX_INTERVAL_MS));
        assert_eq!(validate_interval(DEFAULT_INTERVAL_MS), Ok(DEFAULT_INTERVAL_MS));
    }

    #[test]
    fn rejects_out_of_range() {
        assert!(validate_interval(0).is_err());
        assert!(validate_interval(MIN_INTERVAL_MS - 1).is_err());
        assert!(validate_interval(MAX_INTERVAL_MS + 1).is_err());
        assert!(validate_interval(u64::MAX).is_err());
    }

    #[test]
    fn capacity() {
        assert_eq!(history_capacity(1000, 180), 180);
        assert_eq!(history_capacity(700, 10), 15); // aufrunden
        assert_eq!(history_capacity(10_000, 1), 2); // Minimum
        assert_eq!(history_capacity(0, 60), 2);
    }
}
