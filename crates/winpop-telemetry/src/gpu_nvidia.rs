use std::collections::HashMap;
use std::process::Command;

use crate::gpu::{DrmCardInfo, PidGpuUsage};
use crate::types::GpuMetrics;

#[derive(Debug, Default)]
pub struct NvidiaQueryRow {
    pub name: String,
    pub util_gpu: f32,
    pub util_mem: f32,
    pub util_vid: f32,
    pub mem_used_mb: u64,
    pub mem_total_mb: u64,
    pub temp_c: Option<i32>,
    pub power_w: Option<f32>,
    pub clock_mhz: Option<u32>,
}

pub fn query_nvidia_smi() -> Vec<NvidiaQueryRow> {
    let Ok(out) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,utilization.gpu,utilization.memory,utilization.encoder,utilization.decoder,memory.used,memory.total,temperature.gpu,power.draw,clocks.gr",
            "--format=csv,noheader,nounits",
        ])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_nvidia_csv(&String::from_utf8_lossy(&out.stdout))
}

pub fn parse_nvidia_csv(raw: &str) -> Vec<NvidiaQueryRow> {
    raw.lines()
        .filter_map(|line| {
            let cols: Vec<&str> = line.split(',').map(str::trim).collect();
            if cols.len() < 10 {
                return None;
            }
            let enc = cols[3].parse::<f32>().unwrap_or(0.0);
            let dec = cols[4].parse::<f32>().unwrap_or(0.0);
            Some(NvidiaQueryRow {
                name: cols[0].to_string(),
                util_gpu: cols[1].parse::<f32>().unwrap_or(0.0),
                util_mem: cols[2].parse::<f32>().unwrap_or(0.0),
                util_vid: enc.max(dec),
                mem_used_mb: cols[5].parse::<u64>().unwrap_or(0),
                mem_total_mb: cols[6].parse::<u64>().unwrap_or(0),
                temp_c: cols[7].parse::<i32>().ok(),
                power_w: cols[8].parse::<f32>().ok(),
                clock_mhz: cols[9].parse::<u32>().ok(),
            })
        })
        .collect()
}

pub fn query_nvidia_pids(gpu_tag: &str) -> HashMap<i32, PidGpuUsage> {
    let Ok(out) = Command::new("nvidia-smi")
        .args(["pmon", "-c", "1", "-s", "um"])
        .output()
    else {
        return HashMap::new();
    };
    if !out.status.success() {
        return HashMap::new();
    }
    parse_nvidia_pmon(gpu_tag, &String::from_utf8_lossy(&out.stdout))
}

pub fn parse_nvidia_pmon(gpu_tag: &str, raw: &str) -> HashMap<i32, PidGpuUsage> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = trimmed.split_whitespace().collect();
        if cols.len() < 10 {
            continue;
        }
        let Ok(pid) = cols[1].parse::<i32>() else {
            continue;
        };
        let sm = cols[3].parse::<f32>().unwrap_or(0.0);
        let enc = cols[5].parse::<f32>().unwrap_or(0.0);
        let dec = cols[6].parse::<f32>().unwrap_or(0.0);
        let fb_mb = cols[9].parse::<u64>().unwrap_or(0);
        let pct = sm.max(enc).max(dec);
        let engine = if enc > 0.0 || dec > 0.0 {
            "Video Encode/Decode"
        } else if cols[2].contains('C') {
            "Compute"
        } else if pct > 0.0 {
            "3D"
        } else if fb_mb > 0 {
            "VRAM"
        } else {
            continue;
        };
        map.insert(
            pid,
            PidGpuUsage {
                pct,
                engine: Some(format!("{gpu_tag} - {engine}")),
                vram_bytes: fb_mb.saturating_mul(1024 * 1024),
            },
        );
    }
    map
}

pub fn build_nvidia_metric<S: std::hash::BuildHasher>(
    idx: usize,
    card: &DrmCardInfo,
    runtime: &str,
    nv_cache: &mut Option<Vec<NvidiaQueryRow>>,
    nv_idx: &mut usize,
    pid_usage: &mut HashMap<i32, PidGpuUsage, S>,
) -> GpuMetrics {
    // CRITICAL: Never wake a suspended NVIDIA GPU on battery by polling NVML/nvidia-smi.
    if runtime != "active" {
        return GpuMetrics {
            id: format!("GPU {idx}"),
            card: card.card.clone(),
            name: format!("NVIDIA GPU ({})", card.device_id),
            vendor: "NVIDIA".to_string(),
            power_state: "Suspended (Power Saving)".to_string(),
            utilization_pct: 0.0,
            memory_util_pct: 0.0,
            video_util_pct: 0.0,
            vram_used_bytes: 0,
            vram_total_bytes: 0,
            temp_c: None,
            power_watts: None,
            clock_mhz: None,
        };
    }
    let gpu_tag = format!("GPU {idx} (NVIDIA)");
    let rows = nv_cache.get_or_insert_with(|| {
        for (pid, u) in query_nvidia_pids(&gpu_tag) {
            pid_usage.insert(pid, u);
        }
        query_nvidia_smi()
    });
    let row = rows.get(*nv_idx);
    *nv_idx += 1;
    row.map_or_else(
        || GpuMetrics {
            id: format!("GPU {idx}"),
            card: card.card.clone(),
            name: format!("NVIDIA GPU ({})", card.device_id),
            vendor: "NVIDIA".to_string(),
            power_state: "Active".to_string(),
            utilization_pct: 0.0,
            memory_util_pct: 0.0,
            video_util_pct: 0.0,
            vram_used_bytes: 0,
            vram_total_bytes: 0,
            temp_c: None,
            power_watts: None,
            clock_mhz: None,
        },
        |r| GpuMetrics {
            id: format!("GPU {idx}"),
            card: card.card.clone(),
            name: r.name.clone(),
            vendor: "NVIDIA".to_string(),
            power_state: "Active".to_string(),
            utilization_pct: r.util_gpu,
            memory_util_pct: r.util_mem,
            video_util_pct: r.util_vid,
            vram_used_bytes: r.mem_used_mb.saturating_mul(1024 * 1024),
            vram_total_bytes: r.mem_total_mb.saturating_mul(1024 * 1024),
            temp_c: r.temp_c,
            power_watts: r.power_w,
            clock_mhz: r.clock_mhz,
        },
    )
}
