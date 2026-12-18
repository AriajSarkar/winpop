use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct CpuTopology {
    pub model_name: String,
    pub base_speed_ghz: f32,
    pub physical_cores: usize,
    pub logical_processors: usize,
    pub p_cores: usize,
    pub e_cores: usize,
    pub sockets: usize,
    pub virtualization: bool,
    pub l1_cache_bytes: u64,
    pub l2_cache_bytes: u64,
    pub l3_cache_bytes: u64,
}

pub fn read_cpu_topology() -> CpuTopology {
    let cpuinfo = fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let mut model_name = String::from("Unknown CPU");
    let mut logical = 0usize;
    let mut core_ids = HashSet::<(u32, u32)>::new();
    let mut socket_ids = HashSet::<u32>::new();
    let mut phys_id = 0u32;
    let mut virtualization = false;

    for line in cpuinfo.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "processor" => logical += 1,
            "model name" if model_name == "Unknown CPU" => {
                model_name = val.to_string();
            }
            "physical id" => {
                phys_id = val.parse().unwrap_or(0);
                socket_ids.insert(phys_id);
            }
            "core id" => {
                if let Ok(cid) = val.parse::<u32>() {
                    core_ids.insert((phys_id, cid));
                }
            }
            "flags" | "Features" if !virtualization => {
                virtualization = val.split_whitespace().any(|f| f == "vmx" || f == "svm");
            }
            _ => {}
        }
    }

    let logical_processors = logical.max(1);
    let physical_cores = if core_ids.is_empty() {
        logical_processors
    } else {
        core_ids.len()
    };
    let sockets = socket_ids.len().max(1);

    let p_threads = count_cpu_list("/sys/devices/cpu_core/cpus");
    let e_cores = count_cpu_list("/sys/devices/cpu_atom/cpus");
    let p_cores = if p_threads > 0 {
        physical_cores.saturating_sub(e_cores).max(p_threads / 2)
    } else {
        physical_cores
    };

    let base_speed_ghz = parse_base_speed_ghz(&model_name)
        .or_else(read_sysfs_base_ghz)
        .unwrap_or(0.0);
    let (l1_cache_bytes, l2_cache_bytes, l3_cache_bytes) = read_cache_totals(logical_processors);

    CpuTopology {
        model_name,
        base_speed_ghz,
        physical_cores,
        logical_processors,
        p_cores,
        e_cores,
        sockets,
        virtualization,
        l1_cache_bytes,
        l2_cache_bytes,
        l3_cache_bytes,
    }
}

pub fn parse_base_speed_ghz(model: &str) -> Option<f32> {
    let idx = model.find('@')?;
    let tail = model[idx + 1..].trim();
    let num = tail.strip_suffix("GHz")?.trim();
    num.parse::<f32>().ok()
}

fn read_sysfs_base_ghz() -> Option<f32> {
    for path in [
        "/sys/devices/system/cpu/cpu0/cpufreq/base_frequency",
        "/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq",
    ] {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(khz) = raw.trim().parse::<f64>() {
                return Some((khz / 1_000_000.0) as f32);
            }
        }
    }
    None
}

pub fn parse_cache_size_bytes(raw: &str) -> u64 {
    let trimmed = raw.trim();
    if let Some(kb) = trimmed
        .strip_suffix('K')
        .or_else(|| trimmed.strip_suffix("KB"))
    {
        return kb.trim().parse::<u64>().unwrap_or(0).saturating_mul(1024);
    }
    if let Some(mb) = trimmed
        .strip_suffix('M')
        .or_else(|| trimmed.strip_suffix("MB"))
    {
        return mb
            .trim()
            .parse::<u64>()
            .unwrap_or(0)
            .saturating_mul(1024 * 1024);
    }
    trimmed.parse::<u64>().unwrap_or(0)
}

pub fn read_cache_totals(logical_cpus: usize) -> (u64, u64, u64) {
    let mut seen = HashSet::<(u8, String, String)>::new();
    let (mut l1, mut l2, mut l3) = (0u64, 0u64, 0u64);

    for cpu in 0..logical_cpus {
        let base = format!("/sys/devices/system/cpu/cpu{cpu}/cache");
        let Ok(entries) = fs::read_dir(Path::new(&base)) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let Ok(level_s) = fs::read_to_string(p.join("level")) else {
                continue;
            };
            let Ok(level) = level_s.trim().parse::<u8>() else {
                continue;
            };
            let ctype = fs::read_to_string(p.join("type")).unwrap_or_default();
            let shared = fs::read_to_string(p.join("shared_cpu_list")).unwrap_or_default();
            let size_raw = fs::read_to_string(p.join("size")).unwrap_or_default();
            let key = (level, ctype.trim().to_string(), shared.trim().to_string());
            if !seen.insert(key) {
                continue;
            }
            let bytes = parse_cache_size_bytes(&size_raw);
            match level {
                1 => l1 = l1.saturating_add(bytes),
                2 => l2 = l2.saturating_add(bytes),
                3 => l3 = l3.saturating_add(bytes),
                _ => {}
            }
        }
    }
    (l1, l2, l3)
}

pub fn count_cpu_list(path: &str) -> usize {
    let Ok(raw) = fs::read_to_string(path) else {
        return 0;
    };
    parse_cpu_list_str(&raw)
}

pub fn parse_cpu_list_str(raw: &str) -> usize {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return 0;
    }
    let mut count = 0usize;
    for part in trimmed.split(',') {
        if let Some((a, b)) = part.trim().split_once('-') {
            if let (Ok(start), Ok(end)) = (a.parse::<usize>(), b.parse::<usize>()) {
                if end >= start {
                    count += end - start + 1;
                }
            }
        } else if part.trim().parse::<usize>().is_ok() {
            count += 1;
        }
    }
    count
}
