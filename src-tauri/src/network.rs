//! Netzwerk: Adapter, DNS, Latenz- und DNS-Messungen.
//!
//! Latenz wird als TCP-Verbindungsaufbau gemessen (kein ICMP nötig, keine
//! Adminrechte). Das ist ein realistischer Wert für den Netzweg, aber nicht
//! identisch mit dem Ping eines konkreten Spielservers.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

use serde::Serialize;

use crate::error::{AppError, AppResult};
use crate::logic::dns::{build_query, parse_response, DnsOutcome};
use crate::logic::net::{summarize, LatencySummary};
use crate::logic::text::{is_safe_adapter_name, is_valid_host, parse_ipv4};
use crate::logic::tweaks::{Hive, Val};
use crate::platform::{registry, run, run_elevated};

const NET_CLASS: &str = r"SYSTEM\CurrentControlSet\Control\Network\{4D36E972-E325-11CE-BFC1-08002BE10318}";
const TCPIP_IF: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Adapter {
    pub name: String,
    pub guid: String,
    pub kind: &'static str,
    pub ipv4: Vec<String>,
    pub dhcp: bool,
    pub dns_static: Vec<String>,
    pub dns_dhcp: Vec<String>,
}

fn split_ips(s: &str) -> Vec<String> {
    s.split([',', ' ', ';'])
        .map(str::trim)
        .filter(|x| parse_ipv4(x).is_some() && *x != "0.0.0.0")
        .map(String::from)
        .collect()
}

fn kind_of(name: &str) -> &'static str {
    let n = name.to_ascii_lowercase();
    if ["wlan", "wi-fi", "wifi", "wireless"].iter().any(|k| n.contains(k)) {
        "wlan"
    } else if ["vpn", "tailscale", "zerotier", "vethernet", "virtual", "hamachi", "radmin"].iter().any(|k| n.contains(k)) {
        "virtual"
    } else if n.contains("bluetooth") {
        "bluetooth"
    } else if n.contains("ethernet") || n.contains("lan") {
        "ethernet"
    } else {
        "unknown"
    }
}

fn sz(v: AppResult<Val>) -> String {
    match v {
        Ok(Val::Sz(s)) => s,
        _ => String::new(),
    }
}

/// Aktive IPv4-Adapter mit Adresse.
pub fn adapters() -> AppResult<Vec<Adapter>> {
    let mut out = Vec::new();
    for guid in registry::subkeys(Hive::Hklm, NET_CLASS)? {
        if !guid.starts_with('{') {
            continue;
        }
        let Some(name) = registry::read_string(Hive::Hklm, &format!(r"{NET_CLASS}\{guid}\Connection"), "Name") else { continue };
        let ifp = format!(r"{TCPIP_IF}\{guid}");
        let dhcp = matches!(registry::read(Hive::Hklm, &ifp, "EnableDHCP"), Ok(Val::Dword(1)));
        let mut ipv4 = split_ips(&sz(registry::read(Hive::Hklm, &ifp, "DhcpIPAddress")));
        if !dhcp || ipv4.is_empty() {
            ipv4.extend(split_ips(&sz(registry::read(Hive::Hklm, &ifp, "IPAddress"))));
        }
        if ipv4.is_empty() {
            continue;
        }
        out.push(Adapter {
            kind: kind_of(&name),
            dns_static: split_ips(&sz(registry::read(Hive::Hklm, &ifp, "NameServer"))),
            dns_dhcp: split_ips(&sz(registry::read(Hive::Hklm, &ifp, "DhcpNameServer"))),
            name,
            guid,
            ipv4,
            dhcp,
        });
    }
    out.sort_by_key(|a| match a.kind {
        "ethernet" => 0,
        "wlan" => 1,
        _ => 2,
    });
    Ok(out)
}

fn find_adapter(name: &str) -> AppResult<Adapter> {
    adapters()?
        .into_iter()
        .find(|a| a.name == name)
        .ok_or_else(|| AppError::InvalidInput(format!("Adapter “{name}” not found")))
}

/// Aktuelle DNS-Konfiguration: "dhcp" oder "a.b.c.d,e.f.g.h".
pub fn dns_read(adapter: &str) -> AppResult<String> {
    let a = find_adapter(adapter)?;
    Ok(if a.dns_static.is_empty() { "dhcp".into() } else { a.dns_static.join(",") })
}

/// Setzt DNS per `netsh` mit UAC-Bestätigung.
pub fn dns_write(adapter: &str, value: &str) -> AppResult<()> {
    if !is_safe_adapter_name(adapter) {
        return Err(AppError::InvalidInput("Adapter name contains invalid characters".into()));
    }
    find_adapter(adapter)?;
    let cmd = if value == "dhcp" {
        format!("/c netsh interface ipv4 set dnsservers name=\"{adapter}\" source=dhcp")
    } else {
        let ips = split_ips(value);
        if ips.is_empty() || ips.len() > 2 || ips.len() != value.split(',').count() {
            return Err(AppError::InvalidInput("Invalid DNS address(es)".into()));
        }
        let mut c = format!("/c netsh interface ipv4 set dnsservers name=\"{adapter}\" static {} primary validate=no", ips[0]);
        if let Some(second) = ips.get(1) {
            c.push_str(&format!(" && netsh interface ipv4 add dnsservers name=\"{adapter}\" {second} index=2 validate=no"));
        }
        c
    };
    run_elevated("cmd.exe", &cmd)?;
    let _ = flush_dns();
    Ok(())
}

pub fn flush_dns() -> AppResult<()> {
    run("ipconfig.exe", &["/flushdns"]).map(|_| ())
}

/* ── Messungen ───────────────────────────────────────────────────── */

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LatencyResult {
    pub host: String,
    pub address: String,
    pub port: u16,
    pub samples: Vec<Option<f64>>,
    pub sent: usize,
    pub received: usize,
    pub loss_percent: f64,
    pub min_ms: Option<f64>,
    pub avg_ms: Option<f64>,
    pub max_ms: Option<f64>,
    pub jitter_ms: Option<f64>,
}

pub fn latency(host: &str, port: u16, count: usize) -> AppResult<LatencyResult> {
    if !is_valid_host(host) {
        return Err(AppError::InvalidInput("Invalid host".into()));
    }
    if !(1..=50).contains(&count) || port == 0 {
        return Err(AppError::InvalidInput("Count 1–50, port > 0".into()));
    }
    // Namensauflösung vorab – sie soll nicht in die Latenz einfließen.
    let addr: SocketAddr = (host, port)
        .to_socket_addrs()
        .map_err(|e| AppError::System(format!("Host can’t be resolved: {e}")))?
        .find(|a| a.is_ipv4())
        .ok_or_else(|| AppError::System("No IPv4 address found".into()))?;
    let mut samples = Vec::with_capacity(count);
    for i in 0..count {
        let t = Instant::now();
        let ok = TcpStream::connect_timeout(&addr, Duration::from_millis(2000)).is_ok();
        samples.push(ok.then(|| t.elapsed().as_secs_f64() * 1000.0));
        if i + 1 < count {
            std::thread::sleep(Duration::from_millis(150));
        }
    }
    let LatencySummary { sent, received, loss_percent, min_ms, avg_ms, max_ms, jitter_ms } = summarize(&samples);
    Ok(LatencyResult {
        host: host.into(),
        address: addr.ip().to_string(),
        port,
        samples,
        sent,
        received,
        loss_percent,
        min_ms,
        avg_ms,
        max_ms,
        jitter_ms,
    })
}

/// ICMP echo (like `ping.exe`) to a host – used for Epic's official Fortnite ping endpoints,
/// which answer ICMP but have no open TCP port.
pub fn icmp_latency(host: &str, count: usize) -> AppResult<LatencyResult> {
    if !is_valid_host(host) {
        return Err(AppError::InvalidInput("Invalid host".into()));
    }
    if !(1..=50).contains(&count) {
        return Err(AppError::InvalidInput("Count 1–50, port > 0".into()));
    }
    let ip = (host, 0)
        .to_socket_addrs()
        .map_err(|e| AppError::System(format!("Host can’t be resolved: {e}")))?
        .find_map(|a| match a.ip() {
            IpAddr::V4(v4) => Some(v4),
            _ => None,
        })
        .ok_or_else(|| AppError::System("No IPv4 address found".into()))?;
    let samples = icmp::echo(ip, count)?;
    let LatencySummary { sent, received, loss_percent, min_ms, avg_ms, max_ms, jitter_ms } = summarize(&samples);
    Ok(LatencyResult { host: host.into(), address: ip.to_string(), port: 0, samples, sent, received, loss_percent, min_ms, avg_ms, max_ms, jitter_ms })
}

#[cfg(windows)]
mod icmp {
    use std::net::Ipv4Addr;
    use std::time::Duration;

    use windows_sys::Win32::NetworkManagement::IpHelper::{IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho};

    use crate::error::{AppError, AppResult};

    pub fn echo(ip: Ipv4Addr, count: usize) -> AppResult<Vec<Option<f64>>> {
        // SAFETY: plain Win32 calls; the reply buffer outlives every call and is large
        // enough for one ICMP_ECHO_REPLY plus the 32-byte payload and an ICMP error message.
        unsafe {
            let h = IcmpCreateFile();
            if h.is_null() || h as isize == -1 {
                return Err(AppError::System("ICMP is not available".into()));
            }
            let data = [0x57u8; 32];
            let mut reply = [0u8; 512];
            let dest = u32::from_ne_bytes(ip.octets());
            let mut out = Vec::with_capacity(count);
            for i in 0..count {
                let n = IcmpSendEcho(h, dest, data.as_ptr().cast(), data.len() as u16, std::ptr::null(), reply.as_mut_ptr().cast(), reply.len() as u32, 2000);
                // Address, Status and RoundTripTime are the first three u32 fields on 32- and 64-bit.
                let status = u32::from_ne_bytes([reply[4], reply[5], reply[6], reply[7]]);
                let rtt = u32::from_ne_bytes([reply[8], reply[9], reply[10], reply[11]]);
                out.push((n > 0 && status == 0).then_some(rtt as f64));
                if i + 1 < count {
                    std::thread::sleep(Duration::from_millis(200));
                }
            }
            IcmpCloseHandle(h);
            Ok(out)
        }
    }
}

#[cfg(not(windows))]
mod icmp {
    use std::net::Ipv4Addr;

    use crate::error::{AppError, AppResult};

    pub fn echo(_ip: Ipv4Addr, _count: usize) -> AppResult<Vec<Option<f64>>> {
        Err(AppError::NotSupported("ICMP ping is only implemented on Windows".into()))
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsBench {
    pub server: String,
    pub label: String,
    pub queries: usize,
    pub answered: usize,
    pub avg_ms: Option<f64>,
    pub min_ms: Option<f64>,
    pub max_ms: Option<f64>,
}

const DOMAINS: &[&str] = &[
    "google.com", "wikipedia.org", "cloudflare.com", "microsoft.com", "steampowered.com", "riotgames.com",
    "epicgames.com", "discord.com", "youtube.com", "twitch.tv",
];

fn dns_query_ms(server: Ipv4Addr, name: &str, id: u16) -> Option<f64> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.set_read_timeout(Some(Duration::from_millis(1500))).ok()?;
    let q = build_query(id, name)?;
    let t = Instant::now();
    sock.send_to(&q, SocketAddr::new(IpAddr::V4(server), 53)).ok()?;
    let mut buf = [0u8; 1500];
    loop {
        let (n, from) = sock.recv_from(&mut buf).ok()?;
        if from.ip() != IpAddr::V4(server) {
            continue;
        }
        return match parse_response(&buf[..n], id) {
            Ok(DnsOutcome::Answer(_)) | Ok(DnsOutcome::ServerError(_)) => Some(t.elapsed().as_secs_f64() * 1000.0),
            Err(_) => None,
        };
    }
}

pub fn dns_benchmark(servers: &[(String, String)]) -> AppResult<Vec<DnsBench>> {
    let mut out = Vec::new();
    for (idx, (ip, label)) in servers.iter().enumerate() {
        let v4 = parse_ipv4(ip).ok_or_else(|| AppError::InvalidInput(format!("Invalid IP: {ip}")))?;
        let addr = Ipv4Addr::from(v4);
        let times: Vec<f64> = DOMAINS
            .iter()
            .enumerate()
            .filter_map(|(i, d)| dns_query_ms(addr, d, (idx as u16).wrapping_mul(100).wrapping_add(i as u16 + 1)))
            .collect();
        let n = times.len();
        out.push(DnsBench {
            server: ip.clone(),
            label: label.clone(),
            queries: DOMAINS.len(),
            answered: n,
            avg_ms: (n > 0).then(|| times.iter().sum::<f64>() / n as f64),
            min_ms: times.iter().copied().reduce(f64::min),
            max_ms: times.iter().copied().reduce(f64::max),
        });
    }
    Ok(out)
}
