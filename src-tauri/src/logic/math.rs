//! Kleine Rechenhelfer für Messwerte. Liefern `None`, wenn ein Wert nicht
//! sinnvoll berechenbar ist – es werden keine Ersatzwerte erfunden.

/// Prozentwert `used / total`, auf 0..=100 begrenzt. `None` bei total == 0.
pub fn percent(used: u64, total: u64) -> Option<f64> {
    if total == 0 {
        return None;
    }
    Some(((used as f64 / total as f64) * 100.0).clamp(0.0, 100.0))
}

/// Bytes pro Sekunde aus einem Delta und der vergangenen Zeit.
/// `None`, wenn keine Zeit vergangen ist (erste Messung).
pub fn bytes_per_sec(delta_bytes: u64, elapsed_ms: u128) -> Option<f64> {
    if elapsed_ms == 0 {
        return None;
    }
    Some(delta_bytes as f64 * 1000.0 / elapsed_ms as f64)
}

/// Zusammenfassung einer Messreihe (für Benchmark & Diagramme).
#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    pub min: f64,
    pub max: f64,
    pub avg: f64,
    /// Standardabweichung (Population) als Maß für Schwankung.
    pub stddev: f64,
    pub samples: usize,
}

pub fn stats(values: &[f64]) -> Option<Stats> {
    let finite: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if finite.is_empty() {
        return None;
    }
    let n = finite.len() as f64;
    let min = finite.iter().copied().fold(f64::INFINITY, f64::min);
    let max = finite.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let avg = finite.iter().sum::<f64>() / n;
    let var = finite.iter().map(|v| (v - avg).powi(2)).sum::<f64>() / n;
    Some(Stats { min, max, avg, stddev: var.sqrt(), samples: finite.len() })
}

/// Veränderung in Prozent von `before` zu `after`. `None` bei before == 0.
pub fn percent_change(before: f64, after: f64) -> Option<f64> {
    if before == 0.0 || !before.is_finite() || !after.is_finite() {
        return None;
    }
    Some((after - before) / before.abs() * 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_works() {
        assert_eq!(percent(50, 200), Some(25.0));
        assert_eq!(percent(0, 0), None);
        assert_eq!(percent(300, 200), Some(100.0)); // begrenzt
    }

    #[test]
    fn rate_works() {
        assert_eq!(bytes_per_sec(1000, 500), Some(2000.0));
        assert_eq!(bytes_per_sec(1000, 0), None);
    }

    #[test]
    fn stats_works() {
        let s = stats(&[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]).unwrap();
        assert_eq!(s.min, 2.0);
        assert_eq!(s.max, 9.0);
        assert_eq!(s.avg, 5.0);
        assert!((s.stddev - 2.0).abs() < 1e-9);
        assert_eq!(s.samples, 8);
        assert!(stats(&[]).is_none());
        assert!(stats(&[f64::NAN]).is_none());
        assert_eq!(stats(&[1.0, f64::NAN, 3.0]).unwrap().samples, 2);
    }

    #[test]
    fn change_works() {
        assert_eq!(percent_change(100.0, 110.0), Some(10.0));
        assert_eq!(percent_change(100.0, 80.0), Some(-20.0));
        assert_eq!(percent_change(0.0, 5.0), None);
    }
}
