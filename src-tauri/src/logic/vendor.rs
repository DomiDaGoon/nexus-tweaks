//! GPU-Hersteller-Erkennung über die PCI-Vendor-ID aus der PnP-Geräte-ID
//! (z. B. `PCI\VEN_10DE&DEV_2684&...`). Der Name dient nur als Rückfall.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Other,
}

impl GpuVendor {
    pub fn as_str(self) -> &'static str {
        match self {
            GpuVendor::Nvidia => "nvidia",
            GpuVendor::Amd => "amd",
            GpuVendor::Intel => "intel",
            GpuVendor::Other => "other",
        }
    }
}

pub fn detect_vendor(pnp_device_id: Option<&str>, name: Option<&str>) -> GpuVendor {
    if let Some(id) = pnp_device_id {
        let id = id.to_ascii_uppercase();
        if let Some(pos) = id.find("VEN_") {
            let ven = id.get(pos + 4..pos + 8).unwrap_or("");
            match ven {
                "10DE" => return GpuVendor::Nvidia,
                "1002" | "1022" => return GpuVendor::Amd,
                "8086" => return GpuVendor::Intel,
                _ => {}
            }
        }
    }
    if let Some(n) = name {
        let n = n.to_ascii_lowercase();
        if n.contains("nvidia") || n.contains("geforce") || n.contains("quadro") {
            return GpuVendor::Nvidia;
        }
        if n.contains("amd") || n.contains("radeon") {
            return GpuVendor::Amd;
        }
        if n.contains("intel") || n.contains("arc ") || n.ends_with(" arc") {
            return GpuVendor::Intel;
        }
    }
    GpuVendor::Other
}

/// `Win32_VideoController.AdapterRAM` ist ein 32-Bit-Wert und kappt bei ~4 GiB.
/// Liefert true, wenn der gemeldete Wert deshalb nicht vertrauenswürdig ist.
pub fn adapter_ram_is_capped(bytes: u32) -> bool {
    // Treiber melden typischerweise 0xFFF00000 oder u32::MAX bei >= 4 GiB.
    bytes >= 0xFFF0_0000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn by_pnp_id() {
        assert_eq!(detect_vendor(Some(r"PCI\VEN_10DE&DEV_2684"), None), GpuVendor::Nvidia);
        assert_eq!(detect_vendor(Some(r"pci\ven_1002&dev_744c"), None), GpuVendor::Amd);
        assert_eq!(detect_vendor(Some(r"PCI\VEN_8086&DEV_A780"), None), GpuVendor::Intel);
    }

    #[test]
    fn by_name_fallback() {
        assert_eq!(detect_vendor(None, Some("NVIDIA GeForce RTX 4070")), GpuVendor::Nvidia);
        assert_eq!(detect_vendor(Some("ROOT\\BASICDISPLAY"), Some("AMD Radeon RX 7800 XT")), GpuVendor::Amd);
        assert_eq!(detect_vendor(None, Some("Intel(R) UHD Graphics 770")), GpuVendor::Intel);
        assert_eq!(detect_vendor(None, Some("Microsoft Basic Display Adapter")), GpuVendor::Other);
        assert_eq!(detect_vendor(Some("PCI\\VEN_"), None), GpuVendor::Other); // kurze ID, kein Panic
    }

    #[test]
    fn vram_cap() {
        assert!(adapter_ram_is_capped(u32::MAX));
        assert!(adapter_ram_is_capped(0xFFF0_0000));
        assert!(!adapter_ram_is_capped(2 * 1024 * 1024 * 1024));
    }
}
