use std::fs;
use std::path::Path;

use crate::types::MemoryMetrics;

pub fn read_memory_metrics() -> MemoryMetrics {
    let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let zram = fs::read_to_string(Path::new("/sys/block/zram0/mm_stat")).unwrap_or_default();
    parse_memory_metrics(&meminfo, &zram)
}

pub fn parse_memory_metrics(meminfo: &str, zram_mm_stat: &str) -> MemoryMetrics {
    let mut total_kb = 0u64;
    let mut avail_kb = 0u64;
    let mut buffers_kb = 0u64;
    let mut cached_kb = 0u64;
    let mut sreclaim_kb = 0u64;
    let mut committed_kb = 0u64;
    let mut commit_limit_kb = 0u64;
    let mut swap_total_kb = 0u64;
    let mut swap_free_kb = 0u64;

    for line in meminfo.lines() {
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };
        let val = rest
            .split_whitespace()
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0);
        match key.trim() {
            "MemTotal" => total_kb = val,
            "MemAvailable" => avail_kb = val,
            "Buffers" => buffers_kb = val,
            "Cached" => cached_kb = val,
            "SReclaimable" => sreclaim_kb = val,
            "Committed_AS" => committed_kb = val,
            "CommitLimit" => commit_limit_kb = val,
            "SwapTotal" => swap_total_kb = val,
            "SwapFree" => swap_free_kb = val,
            _ => {}
        }
    }

    let total_bytes = total_kb.saturating_mul(1024);
    let available_bytes = avail_kb.saturating_mul(1024).min(total_bytes);
    let in_use_bytes = total_bytes.saturating_sub(available_bytes);
    let buffers_bytes = buffers_kb.saturating_mul(1024);
    let cached_bytes = cached_kb.saturating_add(sreclaim_kb).saturating_mul(1024);
    let committed_bytes = committed_kb.saturating_mul(1024);
    let commit_limit_bytes = commit_limit_kb.saturating_mul(1024);
    let swap_total_bytes = swap_total_kb.saturating_mul(1024);
    let swap_used_bytes = swap_total_kb
        .saturating_sub(swap_free_kb)
        .saturating_mul(1024);

    let mut zram_parts = zram_mm_stat.split_whitespace();
    let zram_orig_bytes = zram_parts
        .next()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let zram_compressed_bytes = zram_parts
        .next()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let zram_mem_used_bytes = zram_parts
        .next()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);

    let utilization_pct = if total_bytes == 0 {
        0.0
    } else {
        ((in_use_bytes as f64 / total_bytes as f64) * 100.0).clamp(0.0, 100.0) as f32
    };

    MemoryMetrics {
        total_bytes,
        in_use_bytes,
        available_bytes,
        cached_bytes,
        buffers_bytes,
        committed_bytes,
        commit_limit_bytes,
        swap_total_bytes,
        swap_used_bytes,
        zram_orig_bytes,
        zram_compressed_bytes,
        zram_mem_used_bytes,
        utilization_pct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_in_use_from_mem_available_and_zram() {
        let meminfo = "\
MemTotal:       16045888 kB
MemFree:         6071000 kB
MemAvailable:    8217272 kB
Buffers:          156168 kB
Cached:          4195040 kB
SReclaimable:     389260 kB
SwapTotal:      22463480 kB
SwapFree:       20974860 kB
Committed_AS:   28008124 kB
CommitLimit:    30486424 kB
";
        let zram = "1418199040 429507858 482099200 0 502341632";
        let m = parse_memory_metrics(meminfo, zram);
        assert_eq!(m.total_bytes, 16_045_888 * 1024);
        assert_eq!(m.in_use_bytes, (16_045_888 - 8_217_272) * 1024);
        assert_eq!(m.zram_orig_bytes, 1_418_199_040);
        assert_eq!(m.zram_compressed_bytes, 429_507_858);
        assert!((m.utilization_pct - 48.79).abs() < 0.1);
    }
}
