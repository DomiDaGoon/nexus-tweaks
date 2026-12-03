//! Benchmark & Performance-Tests (Spec §14).
//!
//! - `system`: misst über N Sekunden CPU-, RAM-, GPU-Last und Netzwerklatenz.
//! - `cpu`: feste Rechenlast auf allen Threads + einem Thread → Durchsatz.
//! - `memory`: Kopierdurchsatz eines 256-MB-Puffers.
//!
//! FPS werden NICHT gemessen – dafür ist ein Frame-Capture-Tool wie PresentMon
//! nötig. Ergebnisse unterschiedlicher Szenen sind nicht direkt vergleichbar.

use std::hint::black_box;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};
use crate::logic::math::stats;
use crate::monitoring::{self, MonitorState};
use crate::platform::{new_id, now_ms, powercfg};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metric {
    pub key: String,
    pub label: String,
    pub unit: String,
    pub higher_is_better: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub avg: Option<f64>,
    pub stddev: Option<f64>,
    pub samples: usize,
}

fn metric(key: &str, label: &str, unit: &str, higher: bool, values: &[f64]) -> Metric {
    let s = stats(values);
    Metric {
        key: key.into(),
        label: label.into(),
        unit: unit.into(),
        higher_is_better: higher,
        min: s.as_ref().map(|s| s.min),
        max: s.as_ref().map(|s| s.max),
        avg: s.as_ref().map(|s| s.avg),
        stddev: s.as_ref().map(|s| s.stddev),
        samples: s.map(|s| s.samples).unwrap_or(0),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchRun {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub created_ms: u64,
    pub duration_secs: u64,
    pub power_plan: Option<String>,
    pub metrics: Vec<Metric>,
    /// Top-Prozesse nach CPU zum Messzeitpunkt (Hintergrundlast-Dokumentation).
    pub background: Vec<(String, f32)>,
}

fn file(dir: &Path) -> std::path::PathBuf {
    dir.join("benchmarks.json")
}

pub fn list(dir: &Path) -> Vec<BenchRun> {
    std::fs::read_to_string(file(dir)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save_all(dir: &Path, runs: &[BenchRun]) -> AppResult<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(file(dir), serde_json::to_vec_pretty(runs)?)?;
    Ok(())
}

pub fn delete(dir: &Path, id: &str) -> AppResult<()> {
    let mut runs = list(dir);
    runs.retain(|r| r.id != id);
    save_all(dir, &runs)
}

fn active_plan_name() -> Option<String> {
    let active = powercfg::active().ok()?;
    powercfg::list().ok()?.into_iter().find(|p| p.guid == active).map(|p| p.name)
}

fn system_bench(mon: &MonitorState, secs: u64, host: &str, port: u16) -> Vec<Metric> {
    let addr = (host, port).to_socket_addrs().ok().and_then(|mut a| a.find(|x| x.is_ipv4()));
    let (mut cpu, mut ram, mut gpu, mut lat) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut lost = 0usize;
    let end = Instant::now() + Duration::from_secs(secs);
    let _ = monitoring::sample(mon); // Basis für CPU-Delta
    while Instant::now() < end {
        std::thread::sleep(Duration::from_millis(500));
        if let Ok(m) = monitoring::sample(mon) {
            if let Some(c) = m.cpu_usage {
                cpu.push(c as f64);
            }
            if let Some(r) = m.ram_usage {
                ram.push(r);
            }
            if let Some(g) = m.gpu.and_then(|g| g.usage) {
                gpu.push(g);
            }
        }
        if let Some(a) = addr {
            let t = Instant::now();
            match TcpStream::connect_timeout(&a, Duration::from_millis(1500)) {
                Ok(_) => lat.push(t.elapsed().as_secs_f64() * 1000.0),
                Err(_) => lost += 1,
            }
        }
    }
    let total = lat.len() + lost;
    let mut v = vec![
        metric("cpu", "CPU-Auslastung", "%", false, &cpu),
        metric("ram", "RAM-Auslastung", "%", false, &ram),
        metric("gpu", "GPU-Auslastung", "%", false, &gpu),
        metric("latency", &format!("Latenz zu {host}"), "ms", false, &lat),
    ];
    if total > 0 {
        v.push(metric("loss", "Verbindungsverlust", "%", false, &[lost as f64 / total as f64 * 100.0]));
    }
    v
}

fn cpu_work(iterations: u64) -> u64 {
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut acc: u64 = 0;
    for i in 0..iterations {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        acc = acc.wrapping_add(x.wrapping_mul(i | 1));
    }
    black_box(acc)
}

fn cpu_bench() -> Vec<Metric> {
    const ITER: u64 = 150_000_000;
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    // Single-Thread, 3 Durchläufe
    let st: Vec<f64> = (0..3)
        .map(|_| {
            let t = Instant::now();
            cpu_work(black_box(ITER / 3));
            (ITER / 3) as f64 / t.elapsed().as_secs_f64() / 1e6
        })
        .collect();
    // Multi-Thread, 3 Durchläufe
    let mt: Vec<f64> = (0..3)
        .map(|_| {
            let t = Instant::now();
            let hs: Vec<_> = (0..threads).map(|_| std::thread::spawn(|| cpu_work(black_box(ITER / 3)))).collect();
            for h in hs {
                let _ = h.join();
            }
            (ITER / 3 * threads as u64) as f64 / t.elapsed().as_secs_f64() / 1e6
        })
        .collect();
    vec![
        metric("cpu_st", "CPU Single-Thread", "Mio. Ops/s", true, &st),
        metric("cpu_mt", &format!("CPU Multi-Thread ({threads} Threads)"), "Mio. Ops/s", true, &mt),
    ]
}

fn memory_bench() -> Vec<Metric> {
    const SIZE: usize = 256 * 1024 * 1024;
    let src = vec![0xA5u8; SIZE];
    let mut dst = vec![0u8; SIZE];
    let runs: Vec<f64> = (0..5)
        .map(|_| {
            let t = Instant::now();
            dst.copy_from_slice(black_box(&src));
            black_box(&dst);
            SIZE as f64 / t.elapsed().as_secs_f64() / 1e9
        })
        .collect();
    vec![metric("mem_copy", "Speicher-Kopierdurchsatz", "GB/s", true, &runs)]
}

pub fn run(dir: &Path, mon: &MonitorState, kind: &str, secs: u64, label: &str, host: &str, port: u16) -> AppResult<BenchRun> {
    let label = label.trim();
    if label.is_empty() || label.len() > 60 {
        return Err(AppError::InvalidInput("Bezeichnung 1–60 Zeichen".into()));
    }
    let background: Vec<(String, f32)> = {
        let _ = monitoring::processes(mon);
        std::thread::sleep(Duration::from_millis(600));
        monitoring::processes(mon).into_iter().filter(|p| p.pid > 4).take(6).map(|p| (p.name, p.cpu)).collect()
    };
    let start = Instant::now();
    let metrics = match kind {
        "system" => {
            if !(10..=300).contains(&secs) {
                return Err(AppError::InvalidInput("Dauer 10–300 s".into()));
            }
            system_bench(mon, secs, host, port)
        }
        "cpu" => cpu_bench(),
        "memory" => memory_bench(),
        _ => return Err(AppError::InvalidInput("Unbekannter Benchmark".into())),
    };
    let run = BenchRun {
        id: new_id("bench"),
        label: label.into(),
        kind: kind.into(),
        created_ms: now_ms(),
        duration_secs: start.elapsed().as_secs(),
        power_plan: active_plan_name(),
        metrics,
        background,
    };
    let mut all = list(dir);
    all.insert(0, run.clone());
    all.truncate(100);
    save_all(dir, &all)?;
    Ok(run)
}
