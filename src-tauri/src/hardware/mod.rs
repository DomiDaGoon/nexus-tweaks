//! Statische Hardware- und Systeminformationen (Phase 2).
//!
//! Quellen:
//! - `sysinfo`: OS, Hostname, RAM, logische Kerne, Laufwerke (plattformübergreifend)
//! - WMI (nur Windows): CPU-Details, GPU(s), Treiber, Mainboard
//!
//! Jeder Wert, der nicht zuverlässig ermittelt werden kann, bleibt `None`
//! und wird im Frontend als „nicht verfügbar“ angezeigt.

#[cfg(windows)]
mod wmi_query;

use serde::Serialize;
use sysinfo::{Disks, System};

#[cfg(windows)]
use crate::logic::vendor::{adapter_ram_is_capped, detect_vendor};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub os: OsInfo,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub gpus: Vec<GpuInfo>,
    pub mainboard: Option<MainboardInfo>,
    pub disks: Vec<DiskInfo>,
    /// Hinweise zu Quellen/Einschränkungen, die das UI anzeigen soll.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OsInfo {
    pub name: Option<String>,
    pub version: Option<String>,
    pub long_version: Option<String>,
    pub kernel: Option<String>,
    pub hostname: Option<String>,
    pub uptime_secs: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuInfo {
    pub model: Option<String>,
    pub vendor: Option<String>,
    pub physical_cores: Option<u32>,
    pub logical_cores: usize,
    /// Maximaler Takt laut Firmware/WMI – nicht der Live-Takt.
    pub max_clock_mhz: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryInfo {
    pub total_bytes: u64,
    pub total_swap_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub name: Option<String>,
    /// "nvidia" | "amd" | "intel" | "other"
    pub vendor: &'static str,
    pub driver_version: Option<String>,
    pub driver_date: Option<String>,
    /// VRAM laut WMI. `None`, wenn der Wert bei ≥4 GiB gekappt ist.
    pub vram_bytes: Option<u64>,
    pub vram_capped: bool,
    pub current_resolution: Option<String>,
    pub refresh_rate_hz: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MainboardInfo {
    pub manufacturer: Option<String>,
    pub product: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    /// "SSD" | "HDD" | "Unbekannt"
    pub kind: String,
    pub removable: bool,
    pub total_bytes: u64,
    pub available_bytes: u64,
}

/// Sammelt alle statischen Informationen. Blockierend (WMI) – nur aus
/// `spawn_blocking` aufrufen.
pub fn collect() -> SystemInfo {
    let mut notes = Vec::new();
    let mut sys = System::new();
    sys.refresh_memory();
    sys.refresh_cpu_all();

    let first_cpu = sys.cpus().first();
    #[allow(unused_mut)]
    let mut cpu = CpuInfo {
        model: first_cpu.map(|c| c.brand().trim().to_string()).filter(|s| !s.is_empty()),
        vendor: first_cpu.map(|c| c.vendor_id().to_string()).filter(|s| !s.is_empty()),
        physical_cores: None,
        logical_cores: sys.cpus().len(),
        max_clock_mhz: None,
    };

    let disks = Disks::new_with_refreshed_list()
        .list()
        .iter()
        .map(|d| DiskInfo {
            name: d.name().to_string_lossy().into_owned(),
            mount_point: d.mount_point().to_string_lossy().into_owned(),
            file_system: d.file_system().to_string_lossy().into_owned(),
            kind: match d.kind() {
                sysinfo::DiskKind::SSD => "SSD".into(),
                sysinfo::DiskKind::HDD => "HDD".into(),
                _ => "Unbekannt".into(),
            },
            removable: d.is_removable(),
            total_bytes: d.total_space(),
            available_bytes: d.available_space(),
        })
        .collect();

    #[allow(unused_mut)]
    let mut gpus: Vec<GpuInfo> = Vec::new();
    #[allow(unused_mut)]
    let mut mainboard = None;

    #[cfg(windows)]
    match wmi_query::query() {
        Ok(w) => {
            if let Some(p) = w.processor {
                cpu.model = p.name.map(|s| s.trim().to_string()).or(cpu.model);
                cpu.physical_cores = p.number_of_cores;
                cpu.max_clock_mhz = p.max_clock_speed;
            }
            gpus = w
                .video
                .into_iter()
                .map(|v| {
                    let capped = v.adapter_ram.map(adapter_ram_is_capped).unwrap_or(false);
                    let res = match (v.current_horizontal_resolution, v.current_vertical_resolution) {
                        (Some(h), Some(vv)) if h > 0 && vv > 0 => Some(format!("{h} × {vv}")),
                        _ => None,
                    };
                    GpuInfo {
                        vendor: detect_vendor(v.pnp_device_id.as_deref(), v.name.as_deref()).as_str(),
                        name: v.name,
                        driver_version: v.driver_version,
                        driver_date: v.driver_date.map(|d| format_wmi_date(&d)),
                        vram_bytes: if capped { None } else { v.adapter_ram.map(u64::from) },
                        vram_capped: capped,
                        current_resolution: res,
                        refresh_rate_hz: v.current_refresh_rate.filter(|r| *r > 1),
                    }
                })
                .collect();
            if gpus.iter().any(|g| g.vram_capped) {
                notes.push(
                    "VRAM-Angabe über WMI ist auf 4 GiB begrenzt; exakter Wert folgt über DXGI/Registry in Phase 2b."
                        .into(),
                );
            }
            mainboard = w.board.map(|b| MainboardInfo { manufacturer: b.manufacturer, product: b.product });
        }
        Err(e) => notes.push(format!("WMI-Abfrage fehlgeschlagen: {e}")),
    }

    #[cfg(not(windows))]
    notes.push("Nicht-Windows-System: GPU- und Mainboard-Erkennung sind nur unter Windows implementiert.".into());

    SystemInfo {
        os: OsInfo {
            name: System::name(),
            version: System::os_version(),
            long_version: System::long_os_version(),
            kernel: System::kernel_version(),
            hostname: System::host_name(),
            uptime_secs: System::uptime(),
        },
        cpu,
        memory: MemoryInfo { total_bytes: sys.total_memory(), total_swap_bytes: sys.total_swap() },
        gpus,
        mainboard,
        disks,
        notes,
    }
}

/// WMI-Datum `20240115000000.000000-000` → `2024-01-15`.
#[cfg_attr(not(windows), allow(dead_code))]
fn format_wmi_date(raw: &str) -> String {
    if raw.len() >= 8 && raw[..8].bytes().all(|b| b.is_ascii_digit()) {
        format!("{}-{}-{}", &raw[0..4], &raw[4..6], &raw[6..8])
    } else {
        raw.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::format_wmi_date;

    #[test]
    fn wmi_date() {
        assert_eq!(format_wmi_date("20240115000000.000000-000"), "2024-01-15");
        assert_eq!(format_wmi_date("bogus"), "bogus");
    }
}
