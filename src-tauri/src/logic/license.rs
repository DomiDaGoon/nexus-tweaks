//! License key format (pure, shared with the key generator in `tools/keygen`).
//!
//! A key is `WRATH-` followed by the Base32 (RFC 4648, no padding) encoding of
//! `payload (14 bytes) || Ed25519 signature (64 bytes)`, grouped in blocks of 5.
//! Payload: version (1) · random key id (8) · issue day since 1970 (u32 LE) · reserved (1).
//! The signature covers `SIGN_CONTEXT || payload`.

pub const PREFIX: &str = "WRATH";
pub const SIGN_CONTEXT: &[u8] = b"WRATH-LICENSE-v1";
pub const PAYLOAD_LEN: usize = 14;
pub const SIG_LEN: usize = 64;
const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

pub fn base32_encode(data: &[u8]) -> String {
    let mut out = String::new();
    let (mut buf, mut bits) = (0u32, 0u32);
    for &b in data {
        buf = (buf << 8) | b as u32;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((buf >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((buf << (5 - bits)) & 31) as usize] as char);
    }
    out
}

pub fn base32_decode(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut buf, mut bits) = (0u32, 0u32);
    for c in s.bytes() {
        let v = ALPHABET.iter().position(|&a| a == c)? as u32;
        buf = (buf << 5) | v;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payload {
    pub version: u8,
    pub id: [u8; 8],
    pub issued_day: u32,
}

impl Payload {
    pub fn to_bytes(&self) -> [u8; PAYLOAD_LEN] {
        let mut b = [0u8; PAYLOAD_LEN];
        b[0] = self.version;
        b[1..9].copy_from_slice(&self.id);
        b[9..13].copy_from_slice(&self.issued_day.to_le_bytes());
        b
    }
    pub fn from_bytes(b: &[u8]) -> Option<Payload> {
        if b.len() != PAYLOAD_LEN || b[0] != 1 {
            return None;
        }
        Some(Payload { version: b[0], id: b[1..9].try_into().ok()?, issued_day: u32::from_le_bytes(b[9..13].try_into().ok()?) })
    }
    pub fn id_hex(&self) -> String {
        self.id.iter().map(|x| format!("{x:02X}")).collect()
    }
}

/// The exact bytes the signature covers.
pub fn signed_message(payload: &[u8; PAYLOAD_LEN]) -> Vec<u8> {
    let mut m = SIGN_CONTEXT.to_vec();
    m.extend_from_slice(payload);
    m
}

pub fn format_key(payload: &[u8; PAYLOAD_LEN], sig: &[u8; SIG_LEN]) -> String {
    let mut all = payload.to_vec();
    all.extend_from_slice(sig);
    let enc = base32_encode(&all);
    let groups: Vec<&str> = enc.as_bytes().chunks(5).map(|c| std::str::from_utf8(c).unwrap_or("")).collect();
    format!("{PREFIX}-{}", groups.join("-"))
}

/// Splits a typed/pasted key into payload and signature. Tolerates spaces,
/// line breaks, lower case and missing dashes.
pub fn parse_key(input: &str) -> Option<(Payload, [u8; PAYLOAD_LEN], [u8; SIG_LEN])> {
    let clean: String = input.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_uppercase();
    let body = clean.strip_prefix(PREFIX)?;
    let bytes = base32_decode(body)?;
    if bytes.len() != PAYLOAD_LEN + SIG_LEN {
        return None;
    }
    let payload: [u8; PAYLOAD_LEN] = bytes[..PAYLOAD_LEN].try_into().ok()?;
    let sig: [u8; SIG_LEN] = bytes[PAYLOAD_LEN..].try_into().ok()?;
    Some((Payload::from_bytes(&payload)?, payload, sig))
}

pub fn hex_decode<const N: usize>(s: &str) -> Option<[u8; N]> {
    let s = s.trim();
    if s.len() != N * 2 {
        return None;
    }
    let mut out = [0u8; N];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base32_roundtrip() {
        for n in 0..80u8 {
            let data: Vec<u8> = (0..n).map(|i| i.wrapping_mul(37).wrapping_add(n)).collect();
            assert_eq!(base32_decode(&base32_encode(&data)).unwrap()[..], data[..]);
        }
        assert_eq!(base32_encode(b"foobar"), "MZXW6YTBOI");
    }

    #[test]
    fn key_roundtrip_and_tolerance() {
        let p = Payload { version: 1, id: [1, 2, 3, 4, 5, 6, 7, 8], issued_day: 20_000 };
        let sig = [7u8; SIG_LEN];
        let key = format_key(&p.to_bytes(), &sig);
        assert!(key.starts_with("WRATH-"));
        let (pp, raw, s) = parse_key(&key).unwrap();
        assert_eq!(pp, p);
        assert_eq!(raw, p.to_bytes());
        assert_eq!(s, sig);
        let messy = format!("  {}\n", key.to_lowercase().replace('-', " "));
        assert!(parse_key(&messy).is_some());
        assert!(parse_key("WRATH-AAAAA").is_none());
        assert!(parse_key("hello").is_none());
        assert_eq!(p.id_hex(), "0102030405060708");
    }

    #[test]
    fn hex() {
        assert_eq!(hex_decode::<2>("0aFF"), Some([0x0a, 0xff]));
        assert_eq!(hex_decode::<2>("0a"), None);
    }
}
