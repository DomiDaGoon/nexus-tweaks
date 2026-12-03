//! Auswertung von Latenzmessungen.

#[derive(Debug, Clone, PartialEq)]
pub struct LatencySummary {
    pub sent: usize,
    pub received: usize,
    pub loss_percent: f64,
    pub min_ms: Option<f64>,
    pub avg_ms: Option<f64>,
    pub max_ms: Option<f64>,
    /// Mittlere absolute Differenz aufeinanderfolgender erfolgreicher Messungen (RFC 3550-ähnlich).
    pub jitter_ms: Option<f64>,
}

pub fn summarize(samples: &[Option<f64>]) -> LatencySummary {
    let ok: Vec<f64> = samples.iter().filter_map(|s| *s).filter(|v| v.is_finite()).collect();
    let sent = samples.len();
    let received = ok.len();
    let loss_percent = if sent == 0 { 0.0 } else { (sent - received) as f64 / sent as f64 * 100.0 };
    let (min_ms, avg_ms, max_ms) = if ok.is_empty() {
        (None, None, None)
    } else {
        (
            Some(ok.iter().copied().fold(f64::INFINITY, f64::min)),
            Some(ok.iter().sum::<f64>() / received as f64),
            Some(ok.iter().copied().fold(f64::NEG_INFINITY, f64::max)),
        )
    };
    let jitter_ms = (ok.len() >= 2)
        .then(|| ok.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f64>() / (ok.len() - 1) as f64);
    LatencySummary { sent, received, loss_percent, min_ms, avg_ms, max_ms, jitter_ms }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary() {
        let s = summarize(&[Some(10.0), Some(14.0), None, Some(12.0)]);
        assert_eq!(s.sent, 4);
        assert_eq!(s.received, 3);
        assert_eq!(s.loss_percent, 25.0);
        assert_eq!(s.min_ms, Some(10.0));
        assert_eq!(s.max_ms, Some(14.0));
        assert_eq!(s.avg_ms, Some(12.0));
        assert_eq!(s.jitter_ms, Some(3.0)); // |14-10|=4, |12-14|=2 → 3
        let e = summarize(&[None, None]);
        assert_eq!(e.loss_percent, 100.0);
        assert!(e.avg_ms.is_none() && e.jitter_ms.is_none());
        assert_eq!(summarize(&[]).loss_percent, 0.0);
    }
}
