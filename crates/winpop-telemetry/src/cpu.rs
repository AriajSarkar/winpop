use std::fs;
use std::path::Path;

pub use crate::cpu_topo::{
    parse_cache_size_bytes, parse_cpu_list_str, read_cpu_topology, CpuTopology,
};
use crate::types::CpuMetrics;

#[derive(Debug, Clone, Default)]
pub struct CpuJiffies {
    pub active: u64,
    pub kernel: u64,
    pub total: u64,
}

#[derive(Debug, Clone)]
pub struct CpuSample {
    pub total: CpuJiffies,
    pub cores: Vec<CpuJiffies>,
}

pub fn read_proc_stat() -> CpuSample {
    let raw = fs::read_to_string("/proc/stat").unwrap_or_default();
    parse_proc_stat_str(&raw)
}

pub fn parse_proc_stat_str(raw: &str) -> CpuSample {
    let mut total = CpuJiffies::default();
    let mut cores = Vec::new();

    for line in raw.lines() {
        let mut parts = line.split_whitespace();
        let Some(label) = parts.next() else {
            continue;
        };
        if label == "cpu" {
            total = parse_jiffies(parts);
        } else if let Some(rest) = label.strip_prefix("cpu") {
            if !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()) {
                cores.push(parse_jiffies(parts));
            }
        }
    }

    CpuSample { total, cores }
}

fn parse_jiffies<'a>(parts: impl Iterator<Item = &'a str>) -> CpuJiffies {
    let nums: Vec<u64> = parts.filter_map(|p| p.parse::<u64>().ok()).collect();
    let user = *nums.first().unwrap_or(&0);
    let nice = *nums.get(1).unwrap_or(&0);
    let system = *nums.get(2).unwrap_or(&0);
    let idle = *nums.get(3).unwrap_or(&0);
    let iowait = *nums.get(4).unwrap_or(&0);
    let irq = *nums.get(5).unwrap_or(&0);
    let softirq = *nums.get(6).unwrap_or(&0);
    let steal = *nums.get(7).unwrap_or(&0);

    let active = user
        .saturating_add(nice)
        .saturating_add(system)
        .saturating_add(irq)
        .saturating_add(softirq)
        .saturating_add(steal);
    let kernel = system.saturating_add(irq).saturating_add(softirq);
    let total = active.saturating_add(idle).saturating_add(iowait);

    CpuJiffies {
        active,
        kernel,
        total,
    }
}

pub fn read_per_core_freq_mhz(logical: usize) -> Vec<u32> {
    (0..logical)
        .map(|idx| {
            let p = format!("/sys/devices/system/cpu/cpu{idx}/cpufreq/scaling_cur_freq");
            fs::read_to_string(Path::new(&p))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .map_or(0, |khz| (khz / 1000) as u32)
        })
        .collect()
}

pub fn read_uptime_secs() -> u64 {
    fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .map_or(0, |secs| secs as u64)
}

pub fn read_load_avg() -> [f32; 3] {
    let raw = fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let mut parts = raw.split_whitespace();
    let l1 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let l5 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let l15 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    [l1, l5, l15]
}

pub fn compute_cpu_metrics(
    topo: &CpuTopology,
    prev: Option<&CpuSample>,
    curr: &CpuSample,
    processes_count: usize,
    threads_count: usize,
    handles_count: usize,
) -> CpuMetrics {
    let (utilization_pct, kernel_pct) = prev.map_or((0.0, 0.0), |p| {
        let dt = curr.total.total.saturating_sub(p.total.total);
        if dt == 0 {
            (0.0, 0.0)
        } else {
            let da = curr.total.active.saturating_sub(p.total.active);
            let dk = curr.total.kernel.saturating_sub(p.total.kernel);
            let u = ((da as f64 / dt as f64) * 100.0).clamp(0.0, 100.0) as f32;
            let k = ((dk as f64 / dt as f64) * 100.0).clamp(0.0, 100.0) as f32;
            (u, k)
        }
    });

    let per_core_pct = curr
        .cores
        .iter()
        .enumerate()
        .map(|(i, c)| {
            prev.and_then(|p| p.cores.get(i)).map_or(0.0, |pc| {
                let dt = c.total.saturating_sub(pc.total);
                if dt == 0 {
                    0.0
                } else {
                    let da = c.active.saturating_sub(pc.active);
                    ((da as f64 / dt as f64) * 100.0).clamp(0.0, 100.0) as f32
                }
            })
        })
        .collect();

    let per_core_freq_mhz = read_per_core_freq_mhz(topo.logical_processors);
    let non_zero: Vec<u32> = per_core_freq_mhz
        .iter()
        .copied()
        .filter(|&f| f > 0)
        .collect();
    let avg_speed_ghz = if non_zero.is_empty() {
        topo.base_speed_ghz
    } else {
        let sum: u64 = non_zero.iter().map(|&f| u64::from(f)).sum();
        ((sum as f64 / non_zero.len() as f64) / 1000.0) as f32
    };

    CpuMetrics {
        model_name: topo.model_name.clone(),
        utilization_pct,
        kernel_pct,
        per_core_pct,
        per_core_freq_mhz,
        avg_speed_ghz,
        base_speed_ghz: topo.base_speed_ghz,
        physical_cores: topo.physical_cores,
        logical_processors: topo.logical_processors,
        p_cores: topo.p_cores,
        e_cores: topo.e_cores,
        sockets: topo.sockets,
        virtualization: topo.virtualization,
        l1_cache_bytes: topo.l1_cache_bytes,
        l2_cache_bytes: topo.l2_cache_bytes,
        l3_cache_bytes: topo.l3_cache_bytes,
        processes_count,
        threads_count,
        handles_count,
        uptime_secs: read_uptime_secs(),
        load_avg: read_load_avg(),
    }
}

#[cfg(test)]
#[path = "cpu_tests.rs"]
mod tests;
