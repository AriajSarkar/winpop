use std::collections::HashMap;
use std::fs;

use crate::gpu_intel::{build_intel_metric, collect_drm_fdinfo_pids};
use crate::gpu_nvidia::build_nvidia_metric;
use crate::types::GpuMetrics;

#[derive(Debug, Clone)]
pub struct DrmCardInfo {
    pub card: String,
    pub vendor: String,
    pub device_id: String,
    pub product_name: Option<String>,
    pub pci_slot: String,
}

#[derive(Debug, Clone, Default)]
pub struct GpuSampleState {
    pub rc6_ms: HashMap<String, u64>,
    pub pid_engine_ns: HashMap<i32, HashMap<String, u64>>,
    pub pid_cycles: HashMap<i32, HashMap<String, (u64, u64)>>,
}

#[derive(Debug, Clone, Default)]
pub struct PidGpuUsage {
    pub pct: f32,
    pub engine: Option<String>,
    pub vram_bytes: u64,
}

pub fn discover_drm_cards() -> Vec<DrmCardInfo> {
    let Ok(entries) = fs::read_dir("/sys/class/drm") else {
        return Vec::new();
    };
    let mut cards = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let dev_path = entry.path().join("device");
        let Ok(vendor) = fs::read_to_string(dev_path.join("vendor")) else {
            continue;
        };
        let device_id = fs::read_to_string(dev_path.join("device")).unwrap_or_default();
        let pci_slot = fs::read_link(&dev_path)
            .ok()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_default();
        let vendor_str = vendor.trim().to_string();
        let device_str = device_id.trim().to_string();
        let product_name = lookup_pci_gpu_name(&vendor_str, &device_str);
        cards.push(DrmCardInfo {
            card: name,
            vendor: vendor_str,
            device_id: device_str,
            product_name,
            pci_slot,
        });
    }
    cards.sort_by(|a, b| a.card.cmp(&b.card));
    cards
}

pub fn lookup_pci_gpu_name(vendor_hex: &str, device_hex: &str) -> Option<String> {
    let vid = vendor_hex.trim_start_matches("0x").to_lowercase();
    let did = device_hex.trim_start_matches("0x").to_lowercase();
    let raw = fs::read_to_string("/usr/share/misc/pci.ids")
        .or_else(|_| fs::read_to_string("/usr/share/hwdata/pci.ids"))
        .ok()?;
    let mut in_vendor = false;
    for line in raw.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if !line.starts_with('\t') {
            let line_vid = line.split_whitespace().next().unwrap_or("");
            if line_vid.eq_ignore_ascii_case(&vid) {
                in_vendor = true;
            } else if in_vendor {
                break;
            }
            continue;
        }
        if in_vendor && line.starts_with('\t') && !line.starts_with("\t\t") {
            let rest = line.trim_start_matches('\t');
            if let Some((code, name)) = rest.split_once("  ") {
                if code.trim().eq_ignore_ascii_case(&did) {
                    if let (Some(l), Some(r)) = (name.find('['), name.rfind(']')) {
                        if r > l + 1 {
                            let short = &name[l + 1..r];
                            return Some(if vid == "8086" {
                                format!("Intel(R) {short}")
                            } else {
                                short.to_string()
                            });
                        }
                    }
                    return Some(name.trim().to_string());
                }
            }
        }
    }
    None
}

fn read_runtime_status(card: &str) -> String {
    let p = format!("/sys/class/drm/{card}/device/power/runtime_status");
    fs::read_to_string(p).map_or_else(|_| "unknown".to_string(), |s| s.trim().to_string())
}

pub fn collect_gpu_metrics(
    cards: &[DrmCardInfo],
    pids: &[i32],
    state: &mut GpuSampleState,
    interval_ms: u64,
) -> (Vec<GpuMetrics>, HashMap<i32, PidGpuUsage>) {
    let mut gpus = Vec::new();
    let mut pid_usage = HashMap::<i32, PidGpuUsage>::new();
    let mut nv_cache = None;
    let mut nv_idx = 0usize;

    let mut ordered = cards.to_vec();
    ordered.sort_by_key(|c| match c.vendor.as_str() {
        "0x8086" => 0,
        "0x1002" => 1,
        "0x10de" => 2,
        _ => 3,
    });

    for (idx, card) in ordered.iter().enumerate() {
        if card.vendor == "0x10de" {
            let runtime = read_runtime_status(&card.card);
            gpus.push(build_nvidia_metric(
                idx,
                card,
                &runtime,
                &mut nv_cache,
                &mut nv_idx,
                &mut pid_usage,
            ));
        }
    }

    let intel_tag = ordered
        .iter()
        .position(|c| c.vendor == "0x8086")
        .map_or_else(
            || String::from("GPU 0 (Intel)"),
            |i| format!("GPU {i} (Intel)"),
        );
    let intel_totals =
        collect_drm_fdinfo_pids(&intel_tag, pids, state, interval_ms, &mut pid_usage);

    for (idx, card) in ordered.iter().enumerate() {
        if card.vendor == "0x8086" {
            let runtime = read_runtime_status(&card.card);
            gpus.push(build_intel_metric(
                idx,
                card,
                &runtime,
                state,
                interval_ms,
                &intel_totals,
            ));
        }
    }

    gpus.sort_by(|a, b| a.id.cmp(&b.id));
    (gpus, pid_usage)
}

#[cfg(test)]
mod tests {
    use crate::gpu_intel::parse_drm_fdinfo_sample;
    use crate::gpu_nvidia::{parse_nvidia_csv, parse_nvidia_pmon};

    #[test]
    fn parses_nvidia_csv_and_pmon() {
        let csv = "Example Discrete GPU 4GB, 24, 10, 5, 0, 512, 4096, 48, 22.5, 1200\n";
        let rows = parse_nvidia_csv(csv);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].mem_used_mb, 512);
        assert!((rows[0].util_gpu - 24.0).abs() < 0.01);

        let pmon =
            "# gpu pid type sm mem enc dec jpg ofa fb ccpm command\n 0 1234 G 18 4 0 0 - - 320 0 brave\n";
        let pids = parse_nvidia_pmon("GPU 1 (NVIDIA)", pmon);
        assert_eq!(
            pids.get(&1234).map(|u| u.vram_bytes),
            Some(320 * 1024 * 1024)
        );
        assert_eq!(
            pids.get(&1234).and_then(|u| u.engine.as_deref()),
            Some("GPU 1 (NVIDIA) - 3D")
        );
    }

    #[test]
    fn parses_drm_fdinfo_engine_and_memory() {
        let fd =
            "drm-driver:\ti915\ndrm-client-id:\t42\ndrm-engine-render:\t250000000 ns\ndrm-resident-memory:\t1024 KiB\n";
        let parsed = parse_drm_fdinfo_sample(fd).expect("parsed fdinfo");
        assert_eq!(parsed.driver, "i915");
        assert_eq!(parsed.client_id.as_deref(), Some("42"));
        assert_eq!(parsed.engines.get("render").copied(), Some(250_000_000));
        assert_eq!(parsed.resident_bytes, 1024 * 1024);
    }
}
