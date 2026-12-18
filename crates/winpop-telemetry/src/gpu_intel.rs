use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::gpu::{DrmCardInfo, GpuSampleState, PidGpuUsage};
use crate::types::GpuMetrics;

#[derive(Debug, Clone, Default)]
pub struct FdinfoAggregate {
    pub driver: String,
    pub client_id: Option<String>,
    pub engines: HashMap<String, u64>,
    pub cycles: HashMap<String, u64>,
    pub total_cycles: HashMap<String, u64>,
    pub resident_bytes: u64,
}

#[derive(Debug, Clone, Default)]
pub struct IntelFdTotals {
    pub render_pct: f32,
    pub video_pct: f32,
    pub resident_bytes: u64,
}

fn read_intel_rc6_ms(card: &str) -> Option<u64> {
    let p = format!("/sys/class/drm/{card}/gt/gt0/rc6_residency_ms");
    fs::read_to_string(p).ok()?.trim().parse::<u64>().ok()
}

fn read_intel_clock_mhz(card: &str) -> Option<u32> {
    let p = format!("/sys/class/drm/{card}/gt_act_freq_mhz");
    fs::read_to_string(p).ok()?.trim().parse::<u32>().ok()
}

pub fn parse_drm_fdinfo_sample(raw: &str) -> Option<FdinfoAggregate> {
    if !raw.contains("drm-driver:") {
        return None;
    }
    let mut agg = FdinfoAggregate::default();
    for line in raw.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        if key == "drm-driver" {
            agg.driver = val.to_string();
        } else if key == "drm-client-id" {
            agg.client_id = Some(val.to_string());
        } else if let Some(eng) = key.strip_prefix("drm-engine-") {
            if let Some(ns) = val
                .strip_suffix("ns")
                .and_then(|n| n.trim().parse::<u64>().ok())
            {
                *agg.engines.entry(eng.to_string()).or_insert(0) += ns;
            }
        } else if let Some(eng) = key.strip_prefix("drm-cycles-") {
            if let Ok(c) = val.parse::<u64>() {
                *agg.cycles.entry(eng.to_string()).or_insert(0) += c;
            }
        } else if let Some(eng) = key.strip_prefix("drm-total-cycles-") {
            if let Ok(tc) = val.parse::<u64>() {
                *agg.total_cycles.entry(eng.to_string()).or_insert(0) += tc;
            }
        } else if key == "drm-resident-memory"
            || key == "drm-active-memory"
            || key == "drm-memory-system"
        {
            let parts: Vec<&str> = val.split_whitespace().collect();
            if let Some(num) = parts.first().and_then(|n| n.parse::<u64>().ok()) {
                let bytes = match parts.get(1).copied().unwrap_or("") {
                    "KiB" | "kB" => num.saturating_mul(1024),
                    "MiB" | "MB" => num.saturating_mul(1024 * 1024),
                    "GiB" | "GB" => num.saturating_mul(1024 * 1024 * 1024),
                    _ => num,
                };
                agg.resident_bytes = agg.resident_bytes.saturating_add(bytes);
            }
        }
    }
    Some(agg)
}

struct PidFdinfoRaw {
    total_eng: HashMap<String, u64>,
    total_cyc: HashMap<String, (u64, u64)>,
    intel_keys: HashSet<String>,
    total_mem: u64,
    i915_mem: u64,
}

fn read_pid_fdinfo_raw(pid: i32) -> Option<PidFdinfoRaw> {
    let entries = fs::read_dir(Path::new("/proc").join(pid.to_string()).join("fdinfo")).ok()?;
    let mut seen_clients = HashSet::<String>::new();
    let mut raw = PidFdinfoRaw {
        total_eng: HashMap::new(),
        total_cyc: HashMap::new(),
        intel_keys: HashSet::new(),
        total_mem: 0,
        i915_mem: 0,
    };

    for entry in entries.flatten().take(64) {
        let Ok(text) = fs::read_to_string(entry.path()) else {
            continue;
        };
        let Some(sample) = parse_drm_fdinfo_sample(&text) else {
            continue;
        };
        if let Some(cid) = &sample.client_id {
            if !seen_clients.insert(format!("{}:{cid}", sample.driver)) {
                continue;
            }
        }
        let is_intel = sample.driver == "i915" || sample.driver == "xe";
        for (k, v) in sample.engines {
            *raw.total_eng.entry(k.clone()).or_insert(0) += v;
            if is_intel {
                raw.intel_keys.insert(k);
            }
        }
        for (k, cyc) in sample.cycles {
            let tot = sample.total_cycles.get(&k).copied().unwrap_or(0);
            if tot > 0 {
                let prev = raw.total_cyc.entry(k.clone()).or_insert((0, 0));
                prev.0 = prev.0.saturating_add(cyc);
                prev.1 = prev.1.max(tot);
                if is_intel {
                    raw.intel_keys.insert(k);
                }
            }
        }
        raw.total_mem = raw.total_mem.saturating_add(sample.resident_bytes);
        if is_intel {
            raw.i915_mem = raw.i915_mem.saturating_add(sample.resident_bytes);
        }
    }
    (!raw.total_eng.is_empty() || !raw.total_cyc.is_empty()).then_some(raw)
}

pub fn collect_drm_fdinfo_pids<S: std::hash::BuildHasher>(
    gpu_tag: &str,
    pids: &[i32],
    state: &mut GpuSampleState,
    interval_ms: u64,
    pid_usage: &mut HashMap<i32, PidGpuUsage, S>,
) -> IntelFdTotals {
    let window_ns = (interval_ms.max(1) as f64) * 1_000_000.0;
    let mut next_pid_ns = HashMap::new();
    let mut next_pid_cyc = HashMap::new();
    let mut totals = IntelFdTotals::default();

    for &pid in pids {
        let Some(raw) = read_pid_fdinfo_raw(pid) else {
            continue;
        };
        totals.resident_bytes = totals.resident_bytes.saturating_add(raw.i915_mem);
        let mut best_pct = 0.0f32;
        let mut best_name = None;

        let mut apply_pct = |eng: &str, pct: f32| {
            if raw.intel_keys.contains(eng) {
                if eng.contains("video") || eng.starts_with("vcs") || eng.starts_with("vecs") {
                    totals.video_pct = (totals.video_pct + pct).clamp(0.0, 100.0);
                } else if eng == "render"
                    || eng == "compute"
                    || eng == "copy"
                    || eng.starts_with("rcs")
                    || eng.starts_with("ccs")
                    || eng.starts_with("bcs")
                {
                    totals.render_pct = (totals.render_pct + pct).clamp(0.0, 100.0);
                }
            }
            if pct > best_pct {
                best_pct = pct;
                best_name = Some(format!("{gpu_tag} - {eng}"));
            }
        };

        if let Some(prev_eng) = state.pid_engine_ns.get(&pid) {
            for (eng, curr_ns) in &raw.total_eng {
                let prev_ns = prev_eng.get(eng).copied().unwrap_or(*curr_ns);
                let pct = ((curr_ns.saturating_sub(prev_ns) as f64 / window_ns) * 100.0)
                    .clamp(0.0, 100.0) as f32;
                apply_pct(eng, pct);
            }
        }
        if raw.total_eng.is_empty() {
            if let Some(prev_cyc) = state.pid_cycles.get(&pid) {
                for (eng, &(curr_c, curr_t)) in &raw.total_cyc {
                    if let Some(&(prev_c, prev_t)) = prev_cyc.get(eng) {
                        let dt = curr_t.saturating_sub(prev_t);
                        if dt > 0 {
                            let dc = curr_c.saturating_sub(prev_c);
                            apply_pct(
                                eng,
                                ((dc as f64 / dt as f64) * 100.0).clamp(0.0, 100.0) as f32,
                            );
                        }
                    }
                }
            }
        }
        if !raw.total_eng.is_empty() {
            next_pid_ns.insert(pid, raw.total_eng);
        }
        if !raw.total_cyc.is_empty() {
            next_pid_cyc.insert(pid, raw.total_cyc);
        }
        pid_usage.entry(pid).or_insert_with(|| PidGpuUsage {
            pct: best_pct,
            engine: best_name,
            vram_bytes: raw.total_mem,
        });
    }
    state.pid_engine_ns = next_pid_ns;
    state.pid_cycles = next_pid_cyc;
    totals
}

pub fn build_intel_metric(
    idx: usize,
    card: &DrmCardInfo,
    runtime: &str,
    state: &mut GpuSampleState,
    interval_ms: u64,
    fd_totals: &IntelFdTotals,
) -> GpuMetrics {
    let clock_mhz = read_intel_clock_mhz(&card.card);
    let curr_rc6 = read_intel_rc6_ms(&card.card);
    let rc6_util = match (curr_rc6, state.rc6_ms.get(&card.card).copied()) {
        (Some(c), Some(p)) if interval_ms > 0 => {
            let dr = c.saturating_sub(p);
            let active = (interval_ms as f64 - dr as f64).max(0.0);
            ((active / interval_ms as f64) * 100.0).clamp(0.0, 100.0) as f32
        }
        _ => 0.0,
    };
    if let Some(c) = curr_rc6 {
        state.rc6_ms.insert(card.card.clone(), c);
    }

    // Alder Lake+ i915 display/GuC can block RC6 even when GT frequency is 0 MHz (parked/idle).
    // Prefer exact fdinfo engine accounting; fall back to RC6 only when GT is actively clocked.
    let util = if fd_totals.render_pct > 0.0 || fd_totals.video_pct > 0.0 {
        fd_totals.render_pct.max(fd_totals.video_pct)
    } else if clock_mhz.unwrap_or(0) == 0 || runtime != "active" {
        0.0
    } else {
        rc6_util
    };

    GpuMetrics {
        id: format!("GPU {idx}"),
        card: card.card.clone(),
        name: card
            .product_name
            .clone()
            .unwrap_or_else(|| format!("Intel Integrated Graphics ({})", card.device_id)),
        vendor: "Intel".to_string(),
        power_state: if runtime == "active" {
            "Active".into()
        } else {
            runtime.to_string()
        },
        utilization_pct: util,
        memory_util_pct: 0.0,
        video_util_pct: fd_totals.video_pct,
        vram_used_bytes: fd_totals.resident_bytes,
        vram_total_bytes: 0,
        temp_c: None,
        power_watts: None,
        clock_mhz,
    }
}
