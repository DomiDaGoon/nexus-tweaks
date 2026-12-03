//! Parser für `nvidia-smi --format=csv,noheader,nounits`.

#[derive(Debug, Clone, PartialEq)]
pub struct GpuLive {
    pub usage: Option<f64>,
    pub vram_used_mb: Option<f64>,
    pub vram_total_mb: Option<f64>,
    pub temp_c: Option<f64>,
    pub clock_mhz: Option<f64>,
    pub mem_clock_mhz: Option<f64>,
    pub power_w: Option<f64>,
}

pub const NVIDIA_SMI_QUERY: &str =
    "--query-gpu=utilization.gpu,memory.used,memory.total,temperature.gpu,clocks.gr,clocks.mem,power.draw";

pub fn parse_nvidia_smi(out: &str) -> Option<GpuLive> {
    let line = out.lines().find(|l| !l.trim().is_empty())?;
    let f: Vec<Option<f64>> = line.split(',').map(|s| s.trim().parse::<f64>().ok()).collect();
    if f.len() < 7 {
        return None;
    }
    Some(GpuLive {
        usage: f[0],
        vram_used_mb: f[1],
        vram_total_mb: f[2],
        temp_c: f[3],
        clock_mhz: f[4],
        mem_clock_mhz: f[5],
        power_w: f[6],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse() {
        let g = parse_nvidia_smi("37, 2048, 12282, 54, 2520, 10501, 87.32\n").unwrap();
        assert_eq!(g.usage, Some(37.0));
        assert_eq!(g.vram_total_mb, Some(12282.0));
        assert_eq!(g.power_w, Some(87.32));
        let n = parse_nvidia_smi("5, 300, 4096, 40, 300, 405, [N/A]").unwrap();
        assert_eq!(n.power_w, None);
        assert!(parse_nvidia_smi("").is_none());
        assert!(parse_nvidia_smi("1, 2").is_none());
    }
}
