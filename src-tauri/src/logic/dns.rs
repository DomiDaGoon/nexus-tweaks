//! Minimaler DNS-Client (RFC 1035) zum Messen der reinen Auflösungszeit
//! direkt beim jeweiligen Server – ohne Windows-DNS-Cache.

pub fn build_query(id: u16, name: &str) -> Option<Vec<u8>> {
    let mut p = Vec::with_capacity(32 + name.len());
    p.extend_from_slice(&id.to_be_bytes());
    p.extend_from_slice(&[0x01, 0x00]); // RD = 1
    p.extend_from_slice(&[0, 1, 0, 0, 0, 0, 0, 0]); // QD=1, AN/NS/AR=0
    for label in name.trim_end_matches('.').split('.') {
        if label.is_empty() || label.len() > 63 {
            return None;
        }
        p.push(label.len() as u8);
        p.extend_from_slice(label.as_bytes());
    }
    p.push(0);
    p.extend_from_slice(&[0, 1, 0, 1]); // QTYPE A, QCLASS IN
    Some(p)
}

#[derive(Debug, PartialEq, Eq)]
pub enum DnsOutcome {
    /// Antwort mit Anzahl Antwort-Records.
    Answer(u16),
    /// Server meldet Fehler (RCODE).
    ServerError(u8),
}

pub fn parse_response(buf: &[u8], expected_id: u16) -> Result<DnsOutcome, &'static str> {
    if buf.len() < 12 {
        return Err("Antwort zu kurz");
    }
    if u16::from_be_bytes([buf[0], buf[1]]) != expected_id {
        return Err("Falsche Transaktions-ID");
    }
    if buf[2] & 0x80 == 0 {
        return Err("Keine Antwort (QR=0)");
    }
    let rcode = buf[3] & 0x0F;
    if rcode != 0 {
        return Ok(DnsOutcome::ServerError(rcode));
    }
    Ok(DnsOutcome::Answer(u16::from_be_bytes([buf[6], buf[7]])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_bytes() {
        let q = build_query(0xBEEF, "a.bc").unwrap();
        assert_eq!(&q[..2], &[0xBE, 0xEF]);
        assert_eq!(&q[12..], &[1, b'a', 2, b'b', b'c', 0, 0, 1, 0, 1]);
        assert!(build_query(1, "a..b").is_none());
    }

    #[test]
    fn response() {
        let mut r = vec![0xBE, 0xEF, 0x81, 0x80, 0, 1, 0, 2, 0, 0, 0, 0];
        assert_eq!(parse_response(&r, 0xBEEF), Ok(DnsOutcome::Answer(2)));
        assert!(parse_response(&r, 0x1234).is_err());
        r[3] = 0x83; // NXDOMAIN
        assert_eq!(parse_response(&r, 0xBEEF), Ok(DnsOutcome::ServerError(3)));
        assert!(parse_response(&[0; 5], 0).is_err());
    }
}
