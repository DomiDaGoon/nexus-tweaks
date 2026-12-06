//! Live-Monitoring und Prozessliste.
//!
//! Kein eigener Hintergrund-Thread: Das Frontend fragt im eingestellten
//! Intervall an und pausiert, wenn das Fenster nicht sichtbar ist (Spec §19).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use sysinfo::{Networks, ProcessesToUpdate, System};

use crate::error::{lock, AppError, AppResult};
use crate::logic::gpu::{parse_nvidia_smi, GpuLive, NVIDIA_SMI_QUERY};
use crate::logic::math::{bytes_per_sec, percent};
use crate::logic::process::{classify, overlay_label};
use crate::platform::{now_ms, run};

pub struct MonitorState {
    inner: Mutex<Inner>,
    gpu: Mutex<Option<(Instant, Option<GpuLive>)>>,
    nvidia_smi_missing: AtomicBool,
}

struct Inner {
    sys: System,
    networks: Networks,
    last_sample: Instant,
}

impl Default for MonitorState {
    fn default() -> Self {
        Self::new()
    }
}

impl MonitorState {
    pub fn new() -> Self {
        let mut sys = System::new();
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        Self {
            inner: Mutex::new(Inner { sys, networks: Networks::new_with_refreshed_list(), last_sample: Instant::now() }),
            gpu: Mutex::new(None),
            nvidia_smi_missing: AtomicBool::new(false),
        }
    }

    /// GPU-Werte über nvidia-smi (Teil des NVIDIA-Treibers). Max. alle 2 s abgefragt.
    fn gpu_live(&self) -> Option<GpuLive> {
        if self.nvidia_smi_missing.load(Ordering::Relaxed) {
            return None;
        }
        let mut g = lock(&self.gpu);
        if let Some((t, v)) = g.as_ref() {
            if t.elapsed() < Duration::from_millis(1900) {
                return v.clone();
            }
        }
        let v = match run("nvidia-smi.exe", &[NVIDIA_SMI_QUERY, "--format=csv,noheader,nounits"]) {
            Ok(out) => parse_nvidia_smi(&out),
            Err(_) => {
                self.nvidia_smi_missing.store(true, Ordering::Relaxed);
                None
            }
        };
        *g = Some((Instant::now(), v.clone()));
        v
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuLiveDto {
    pub source: &'static str,
    pub usage: Option<f64>,
    pub vram_used_bytes: Option<u64>,
    pub vram_total_bytes: Option<u64>,
    pub vram_usage: Option<f64>,
    pub temp_c: Option<f64>,
    pub clock_mhz: Option<f64>,
    pub mem_clock_mhz: Option<f64>,
    pub power_w: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveMetrics {
    pub timestamp_ms: u64,
    pub cpu_usage: Option<f32>,
    pub cpu_per_core: Vec<f32>,
    pub cpu_reported_mhz: Option<u64>,
    pub ram_used_bytes: u64,
    pub ram_total_bytes: u64,
    pub ram_usage: Option<f64>,
    pub swap_used_bytes: u64,
    pub net_rx_bytes_per_sec: Option<f64>,
    pub net_tx_bytes_per_sec: Option<f64>,
    pub gpu: Option<GpuLiveDto>,
    pub unavailable: Vec<Unavailable>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unavailable {
    pub metric: &'static str,
    pub reason: &'static str,
}

pub fn sample(state: &MonitorState) -> AppResult<LiveMetrics> {
    let gpu = state.gpu_live().map(|g| {
        let mb = |v: Option<f64>| v.map(|x| (x * 1024.0 * 1024.0) as u64);
        GpuLiveDto {
            source: "nvidia-smi",
            usage: g.usage,
            vram_used_bytes: mb(g.vram_used_mb),
            vram_total_bytes: mb(g.vram_total_mb),
            vram_usage: match (g.vram_used_mb, g.vram_total_mb) {
                (Some(u), Some(t)) if t > 0.0 => Some(u / t * 100.0),
                _ => None,
            },
            temp_c: g.temp_c,
            clock_mhz: g.clock_mhz,
            mem_clock_mhz: g.mem_clock_mhz,
            power_w: g.power_w,
        }
    });

    let mut g = lock(&state.inner);
    let elapsed = g.last_sample.elapsed();
    g.sys.refresh_cpu_usage();
    g.sys.refresh_memory();
    g.networks.refresh(true);
    g.last_sample = Instant::now();

    let cpu_valid = elapsed >= sysinfo::MINIMUM_CPU_UPDATE_INTERVAL;
    let (rx, tx) = g.networks.list().values().fold((0u64, 0u64), |(r, t), n| (r + n.received(), t + n.transmitted()));
    let ms = elapsed.as_millis();
    let total = g.sys.total_memory();
    let used = g.sys.used_memory();

    let mut unavailable = vec![Unavailable {
        metric: "cpuTemp",
        reason: "Windows doesn’t reliably expose the CPU temperature without a kernel driver – WRATH deliberately doesn’t install one.",
    }];
    if gpu.is_none() {
        unavailable.push(Unavailable {
            metric: "gpu",
            reason: "Live GPU values are currently only available for NVIDIA (via nvidia-smi from the driver).",
        });
    }

    Ok(LiveMetrics {
        timestamp_ms: now_ms(),
        cpu_usage: cpu_valid.then(|| g.sys.global_cpu_usage()),
        cpu_per_core: if cpu_valid { g.sys.cpus().iter().map(|c| c.cpu_usage()).collect() } else { Vec::new() },
        cpu_reported_mhz: g.sys.cpus().first().map(|c| c.frequency()).filter(|f| *f > 0),
        ram_used_bytes: used,
        ram_total_bytes: total,
        ram_usage: percent(used, total),
        swap_used_bytes: g.sys.used_swap(),
        net_rx_bytes_per_sec: bytes_per_sec(rx, ms),
        net_tx_bytes_per_sec: bytes_per_sec(tx, ms),
        gpu,
        unavailable,
    })
}

/* ── Prozesse ────────────────────────────────────────────────────── */

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfo {
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub name: String,
    pub exe: Option<String>,
    /// Anteil an der Gesamt-CPU (0–100), nicht pro Kern.
    pub cpu: f32,
    pub memory_bytes: u64,
    pub class: &'static str,
    pub overlay: Option<&'static str>,
    pub run_time_secs: u64,
}

pub fn processes(state: &MonitorState) -> Vec<ProcessInfo> {
    let mut g = lock(&state.inner);
    g.sys.refresh_processes(ProcessesToUpdate::All, true);
    let cores = g.sys.cpus().len().max(1) as f32;
    let mut v: Vec<ProcessInfo> = g
        .sys
        .processes()
        .values()
        .map(|p| {
            let name = p.name().to_string_lossy().into_owned();
            let pid = p.pid().as_u32();
            ProcessInfo {
                class: classify(&name, pid).as_str(),
                overlay: overlay_label(&name),
                pid,
                parent_pid: p.parent().map(|x| x.as_u32()),
                exe: p.exe().map(|e| e.display().to_string()),
                cpu: p.cpu_usage() / cores,
                memory_bytes: p.memory(),
                run_time_secs: p.run_time(),
                name,
            }
        })
        .collect();
    v.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal).then(b.memory_bytes.cmp(&a.memory_bytes)));
    v
}

/// Nur laufende Prozessnamen (klein geschrieben) – für die Spielerkennung.
pub fn process_names(state: &MonitorState) -> Vec<String> {
    let mut g = lock(&state.inner);
    g.sys.refresh_processes(ProcessesToUpdate::All, true);
    g.sys.processes().values().map(|p| p.name().to_string_lossy().to_ascii_lowercase()).collect()
}

pub fn kill(state: &MonitorState, pid: u32, expected_name: &str) -> AppResult<()> {
    crate::license::require()?;
    let mut g = lock(&state.inner);
    g.sys.refresh_processes(ProcessesToUpdate::All, true);
    let p = g
        .sys
        .process(sysinfo::Pid::from_u32(pid))
        .ok_or_else(|| AppError::InvalidInput("Process is no longer running".into()))?;
    let name = p.name().to_string_lossy().into_owned();
    // Schutz gegen PID-Wiederverwendung zwischen Anzeige und Bestätigung.
    if !name.eq_ignore_ascii_case(expected_name) {
        return Err(AppError::InvalidInput("The PID now belongs to a different process".into()));
    }
    if pid == std::process::id() {
        return Err(AppError::InvalidInput("WRATH can’t end itself".into()));
    }
    if classify(&name, pid) == crate::logic::process::ProcClass::Critical {
        return Err(AppError::InvalidInput(format!("{name} is critical to the system and is protected")));
    }
    if p.kill() {
        Ok(())
    } else {
        Err(AppError::System("Ending failed (missing rights?)".into()))
    }
}
