//! WRATH TWEAKS – license key generator. Runs ONLY on the publisher's PC.
//!
//!   wrath-keygen init        create the key pair (once)
//!   wrath-keygen gen <N>     create N license keys
//!   wrath-keygen check <KEY> verify a key
//!
//! The private key is stored in `keys/license-private.key` (keys/ is in .gitignore).
//! NEVER upload or share it: anyone who has it can create unlimited keys.

#[path = "../../../src-tauri/src/logic/license.rs"]
#[allow(dead_code)]
mod license;

use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use rand::rngs::OsRng;
use rand::RngCore;

const PRIVATE: &str = "keys/license-private.key";
const PUBLIC: &str = "src-tauri/license.pub";

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn load_signing() -> SigningKey {
    let s = fs::read_to_string(PRIVATE).unwrap_or_else(|_| fail("No private key found. Run LIZENZ-EINRICHTEN.bat first."));
    let seed = license::hex_decode::<32>(&s).unwrap_or_else(|| fail("keys/license-private.key is damaged."));
    SigningKey::from_bytes(&seed)
}

fn fail(msg: &str) -> ! {
    eprintln!("[FEHLER] {msg}");
    std::process::exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("init") => {
            if Path::new(PRIVATE).exists() {
                fail("A private key already exists (keys/license-private.key). It is NOT overwritten – otherwise all sold keys would stop working.");
            }
            let sk = SigningKey::generate(&mut OsRng);
            fs::create_dir_all("keys").unwrap_or_else(|_| fail("Cannot create folder keys/"));
            fs::write(PRIVATE, hex(&sk.to_bytes())).unwrap_or_else(|_| fail("Cannot write the private key"));
            let pk = hex(sk.verifying_key().as_bytes());
            fs::write(PUBLIC, format!("{pk}\n")).unwrap_or_else(|_| fail("Cannot write src-tauri/license.pub"));
            println!("Private key: {PRIVATE}  (SECRET – never upload, never share, back it up on a USB stick)");
            println!("Public key:  {PUBLIC}");
            println!("PUBLIC KEY = {pk}");
        }
        Some("gen") => {
            let n: usize = args.get(2).and_then(|s| s.parse().ok()).filter(|n| (1..=10_000).contains(n)).unwrap_or_else(|| fail("Usage: gen <1-10000>"));
            let sk = load_signing();
            let day = (now_secs() / 86_400) as u32;
            let out = format!("keys/license-keys-{}.txt", now_secs());
            let mut f = fs::File::create(&out).unwrap_or_else(|_| fail("Cannot create the key file"));
            let mut log = fs::OpenOptions::new().create(true).append(true).open("keys/issued-keys.csv").unwrap_or_else(|_| fail("Cannot open keys/issued-keys.csv"));
            for _ in 0..n {
                let mut id = [0u8; 8];
                OsRng.fill_bytes(&mut id);
                let payload = license::Payload { version: 1, id, issued_day: day }.to_bytes();
                let sig: Signature = sk.sign(&license::signed_message(&payload));
                let key = license::format_key(&payload, &sig.to_bytes());
                writeln!(f, "{key}").ok();
                writeln!(log, "{},{},{}", hex(&id).to_uppercase(), day, out).ok();
            }
            println!("{n} keys written to {out}");
        }
        Some("check") => {
            let key = args[2..].join("");
            let sk = load_signing();
            let vk: VerifyingKey = sk.verifying_key();
            match license::parse_key(&key) {
                Some((p, raw, sig)) if vk.verify_strict(&license::signed_message(&raw), &Signature::from_bytes(&sig)).is_ok() => {
                    println!("VALID – key id {}", p.id_hex())
                }
                _ => println!("INVALID"),
            }
        }
        _ => println!("Usage: wrath-keygen init | gen <N> | check <KEY>"),
    }
}
