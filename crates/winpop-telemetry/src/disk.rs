use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::types::DiskMetrics;

#[derive(Debug, Clone, Default)]
pub struct DiskStatRaw {
    pub sectors_read: u64,
    pub sectors_written: u64,
    pub ios_completed: u64,
    pub io_ms: u64,
    pub weighted_io_ms: u64,
}

pub fn discover_physical_disks() -> Vec<String> {
    let Ok(entries) = fs::read_dir("/sys/block") else {
        return Vec::new();
    };
    let mut disks: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            // Only physical hardware devices have /sys/block/<dev>/device (excludes loop, dm-*, zram, partitions).
            if e.path().join("device").exists() {
                Some(name)
            } else {
                None
            }
        })
        .collect();
    disks.sort();
    disks
}

pub fn read_diskstats() -> HashMap<String, DiskStatRaw> {
    let raw = fs::read_to_string("/proc/diskstats").unwrap_or_default();
    parse_diskstats_str(&raw)
}

pub fn parse_diskstats_str(raw: &str) -> HashMap<String, DiskStatRaw> {
    let mut map = HashMap::new();
    for line in raw.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 14 {
            continue;
        }
        let name = cols[2].to_string();
        let reads_done = cols[3].parse::<u64>().unwrap_or(0);
        let sectors_read = cols[5].parse::<u64>().unwrap_or(0);
        let writes_done = cols[7].parse::<u64>().unwrap_or(0);
        let sectors_written = cols[9].parse::<u64>().unwrap_or(0);
        let io_ms = cols[12].parse::<u64>().unwrap_or(0);
        let weighted_io_ms = cols[13].parse::<u64>().unwrap_or(0);

        map.insert(
            name,
            DiskStatRaw {
                sectors_read,
                sectors_written,
                ios_completed: reads_done.saturating_add(writes_done),
                io_ms,
                weighted_io_ms,
            },
        );
    }
    map
}

fn read_disk_meta(dev: &str) -> (String, String, u64) {
    let base = Path::new("/sys/block").join(dev);
    let model = fs::read_to_string(base.join("device/model"))
        .map_or_else(|_| dev.to_string(), |s| s.trim().to_string());
    let kind = if dev.starts_with("nvme") {
        "SSD (NVMe)".to_string()
    } else if fs::read_to_string(base.join("queue/rotational")).is_ok_and(|s| s.trim() == "0") {
        "SSD".to_string()
    } else {
        "HDD".to_string()
    };
    let sectors = fs::read_to_string(base.join("size"))
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    (model, kind, sectors.saturating_mul(512))
}

fn read_mount_points(dev: &str) -> Vec<String> {
    let prefix = format!("/dev/{dev}");
    let raw = fs::read_to_string("/proc/mounts").unwrap_or_default();
    let mut mounts = Vec::new();
    for line in raw.lines() {
        let mut cols = line.split_whitespace();
        let Some(src) = cols.next() else { continue };
        let Some(mp) = cols.next() else { continue };
        if src == prefix
            || src.starts_with(&format!("{prefix}p"))
            || (src.starts_with(&prefix) && src.len() > prefix.len())
        {
            mounts.push(mp.to_string());
        }
    }
    mounts.sort();
    mounts.dedup();
    mounts
}

pub fn compute_disk_metrics<S: std::hash::BuildHasher>(
    physical_disks: &[String],
    prev: &HashMap<String, DiskStatRaw, S>,
    curr: &HashMap<String, DiskStatRaw, S>,
    interval_ms: u64,
) -> Vec<DiskMetrics> {
    let dt_secs = (interval_ms.max(1) as f64) / 1000.0;
    let dt_ms = interval_ms.max(1) as f64;

    physical_disks
        .iter()
        .filter_map(|dev| {
            let c = curr.get(dev)?;
            let (model, kind, capacity_bytes) = read_disk_meta(dev);
            let mount_points = read_mount_points(dev);
            let (active_time_pct, read_bps, write_bps, avg_response_ms) =
                prev.get(dev).map_or((0.0, 0.0, 0.0, 0.0), |p| {
                    let dr = c
                        .sectors_read
                        .saturating_sub(p.sectors_read)
                        .saturating_mul(512);
                    let dw = c
                        .sectors_written
                        .saturating_sub(p.sectors_written)
                        .saturating_mul(512);
                    let d_io_ms = c.io_ms.saturating_sub(p.io_ms);
                    let d_weighted = c.weighted_io_ms.saturating_sub(p.weighted_io_ms);
                    let d_ios = c.ios_completed.saturating_sub(p.ios_completed);

                    let active = ((d_io_ms as f64 / dt_ms) * 100.0).clamp(0.0, 100.0) as f32;
                    let resp = if d_ios == 0 {
                        0.0
                    } else {
                        (d_weighted as f64 / d_ios as f64) as f32
                    };
                    (active, dr as f64 / dt_secs, dw as f64 / dt_secs, resp)
                });

            Some(DiskMetrics {
                device: dev.clone(),
                model,
                kind,
                capacity_bytes,
                active_time_pct,
                read_bytes_per_sec: read_bps,
                write_bytes_per_sec: write_bps,
                avg_response_ms,
                mount_points,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_active_time_clamped_and_throughput() {
        let s1 =
            parse_diskstats_str(" 259 0 nvme0n1 10 0 100 5 20 0 200 10 0 250 300 0 0 0 0 0 0\n");
        let s2 =
            parse_diskstats_str(" 259 0 nvme0n1 15 0 300 8 35 0 600 20 0 750 400 0 0 0 0 0 0\n");
        let disks = vec!["nvme0n1".to_string()];
        let out = compute_disk_metrics(&disks, &s1, &s2, 1000);
        assert_eq!(out.len(), 1);
        assert!((out[0].active_time_pct - 50.0).abs() < 0.01);
        assert!((out[0].read_bytes_per_sec - 200.0 * 512.0).abs() < 0.1);
        assert!((out[0].write_bytes_per_sec - 400.0 * 512.0).abs() < 0.1);
        assert!((out[0].avg_response_ms - 5.0).abs() < 0.01);
    }
}
