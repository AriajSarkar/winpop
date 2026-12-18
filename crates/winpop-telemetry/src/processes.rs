use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use nix::unistd::{Uid, User};

use crate::desktop_apps::DesktopAppIndex;
use crate::process_classify::{
    parse_proc_stat_full, parse_smaps_rollup_pss, read_proc_io_bytes, read_uid_from_status,
    reparent_app_workers,
};
use crate::types::{MemoryPrecision, ProcessCategory, ProcessEntry};

const MAX_CMDLINE_BYTES: usize = 240;

#[derive(Debug, Clone)]
pub struct ProcCpuIoSample {
    pub proc_jiffies: u64,
    pub io_bytes: u64,
}

#[derive(Debug, Clone)]
struct CachedProcMeta {
    start_time: u64,
    user: String,
    category: ProcessCategory,
    group_key: String,
    display_name: String,
    name: String,
    command: String,
    is_kthread: bool,
}

pub struct ProcessParserCache {
    users: HashMap<u32, String>,
    apps: Arc<DesktopAppIndex>,
    meta_by_pid: HashMap<i32, CachedProcMeta>,
    page_size: u64,
    clk_tck: f64,
}

impl Default for ProcessParserCache {
    fn default() -> Self {
        Self::new(Arc::new(DesktopAppIndex::load_system()))
    }
}

impl ProcessParserCache {
    #[must_use]
    pub fn new(apps: Arc<DesktopAppIndex>) -> Self {
        Self {
            users: HashMap::new(),
            apps,
            meta_by_pid: HashMap::new(),
            page_size: 4096,
            clk_tck: 100.0,
        }
    }

    #[must_use]
    pub fn apps(&self) -> &DesktopAppIndex {
        &self.apps
    }

    #[must_use]
    pub fn apps_shared(&self) -> Arc<DesktopAppIndex> {
        Arc::clone(&self.apps)
    }

    fn resolve_user(&mut self, uid: u32) -> String {
        if let Some(cached) = self.users.get(&uid) {
            return cached.clone();
        }
        let name = User::from_uid(Uid::from_raw(uid))
            .ok()
            .flatten()
            .map_or_else(|| uid.to_string(), |u| u.name);
        self.users.insert(uid, name.clone());
        name
    }
}

fn truncate_utf8(input: &str, max_bytes: usize) -> String {
    if input.len() <= max_bytes {
        return input.to_string();
    }
    let mut end = max_bytes;
    while end > 0 && !input.is_char_boundary(end) {
        end -= 1;
    }
    input[..end].to_string()
}

pub fn collect_processes<S1: std::hash::BuildHasher>(
    cache: &mut ProcessParserCache,
    prev_samples: &HashMap<i32, ProcCpuIoSample, S1>,
    total_cpu_jiffies_delta: u64,
    interval_ms: u64,
) -> (
    Vec<ProcessEntry>,
    HashMap<i32, ProcCpuIoSample>,
    usize,
    usize,
) {
    let Ok(entries) = fs::read_dir("/proc") else {
        return (Vec::new(), HashMap::new(), 0, 0);
    };

    let dt_secs = (interval_ms.max(1) as f64) / 1000.0;
    let mut processes = Vec::new();
    let mut next_samples = HashMap::new();
    let mut total_threads = 0usize;
    let mut total_handles = 0usize;

    for entry in entries.flatten() {
        let Ok(proc_id) = entry.file_name().to_string_lossy().parse::<i32>() else {
            continue;
        };
        if let Some((proc_entry, sample)) = read_single_process(
            proc_id,
            &entry.path(),
            cache,
            prev_samples.get(&proc_id),
            total_cpu_jiffies_delta,
            dt_secs,
        ) {
            total_threads = total_threads.saturating_add(proc_entry.threads as usize);
            total_handles = total_handles.saturating_add(proc_entry.handles as usize);
            next_samples.insert(proc_id, sample);
            processes.push(proc_entry);
        }
    }

    cache
        .meta_by_pid
        .retain(|pid, _| next_samples.contains_key(pid));
    reparent_app_workers(&mut processes);
    (processes, next_samples, total_threads, total_handles)
}

fn load_proc_meta(
    proc_id: i32,
    dir: &Path,
    comm: &str,
    ppid: i32,
    start_time: u64,
    cache: &mut ProcessParserCache,
) -> CachedProcMeta {
    if let Some(hit) = cache.meta_by_pid.get(&proc_id) {
        if hit.start_time == start_time && (start_time != 0 || hit.name == comm) {
            return hit.clone();
        }
    }

    let cmdline = fs::read(dir.join("cmdline")).map_or_default(|bytes| {
        String::from_utf8_lossy(&bytes)
            .replace('\0', " ")
            .trim()
            .to_string()
    });
    let is_kthread = cmdline.is_empty() && (ppid == 2 || proc_id == 2);
    let command = if cmdline.is_empty() {
        format!("[{comm}]")
    } else {
        truncate_utf8(&cmdline, MAX_CMDLINE_BYTES)
    };

    let meta = if is_kthread {
        CachedProcMeta {
            start_time,
            user: String::from("root"),
            category: ProcessCategory::System,
            group_key: format!("sys:{comm}"),
            display_name: comm.to_string(),
            name: comm.to_string(),
            command,
            is_kthread: true,
        }
    } else {
        let status_raw = fs::read_to_string(dir.join("status")).unwrap_or_default();
        let uid = read_uid_from_status(&status_raw);
        let user = cache.resolve_user(uid);
        let cgroup = fs::read_to_string(dir.join("cgroup")).unwrap_or_default();
        let (category, group_key, display_name, name) =
            cache.apps.classify(&cgroup, comm, &cmdline, uid);
        CachedProcMeta {
            start_time,
            user,
            category,
            group_key,
            display_name,
            name,
            command,
            is_kthread: false,
        }
    };

    cache.meta_by_pid.insert(proc_id, meta.clone());
    meta
}

fn read_proc_runtime(dir: &Path, page_size: u64) -> (u64, MemoryPrecision, u32, u64) {
    let (memory_bytes, memory_precision) = fs::read_to_string(dir.join("smaps_rollup"))
        .ok()
        .and_then(|s| parse_smaps_rollup_pss(&s))
        .map_or_else(
            || {
                let rss_pages = fs::read_to_string(dir.join("statm"))
                    .ok()
                    .and_then(|m| m.split_whitespace().nth(1)?.parse::<u64>().ok())
                    .unwrap_or(0);
                (
                    rss_pages.saturating_mul(page_size),
                    MemoryPrecision::RssFallback,
                )
            },
            |pss| (pss, MemoryPrecision::Pss),
        );
    let handles = fs::read_dir(dir.join("fd")).map_or(0, |d| d.count() as u32);
    let io_total = read_proc_io_bytes(dir).unwrap_or(0);
    (memory_bytes, memory_precision, handles, io_total)
}

fn read_single_process(
    proc_id: i32,
    dir: &Path,
    cache: &mut ProcessParserCache,
    prev: Option<&ProcCpuIoSample>,
    total_cpu_jiffies_delta: u64,
    dt_secs: f64,
) -> Option<(ProcessEntry, ProcCpuIoSample)> {
    let stat_raw = fs::read_to_string(dir.join("stat")).ok()?;
    let st = parse_proc_stat_full(&stat_raw)?;
    let meta = load_proc_meta(proc_id, dir, &st.comm, st.ppid, st.start_time, cache);

    let (memory_bytes, memory_precision, handles, io_total) = if meta.is_kthread {
        (0, MemoryPrecision::Pss, 0, 0)
    } else {
        read_proc_runtime(dir, cache.page_size)
    };

    let (cpu_pct, disk_bps) = prev.map_or((0.0, 0.0), |p| {
        let cpu = if total_cpu_jiffies_delta == 0 {
            0.0
        } else {
            let dp = st.jiffies.saturating_sub(p.proc_jiffies);
            ((dp as f64 / total_cpu_jiffies_delta as f64) * 100.0).clamp(0.0, 100.0) as f32
        };
        let dio = io_total.saturating_sub(p.io_bytes);
        (cpu, dio as f64 / dt_secs)
    });

    let entry = ProcessEntry {
        pid: proc_id,
        ppid: st.ppid,
        name: meta.name,
        display_name: meta.display_name,
        command: meta.command,
        user: meta.user,
        state: st.state,
        category: meta.category,
        group_key: meta.group_key,
        cpu_pct,
        cpu_time_secs: st.jiffies as f64 / cache.clk_tck,
        memory_bytes,
        memory_precision,
        disk_bytes_per_sec: disk_bps,
        disk_total_bytes: io_total,
        gpu_pct: 0.0,
        gpu_engine: None,
        gpu_vram_bytes: 0,
        cpu_core: st.cpu_core,
        threads: st.threads,
        handles,
        nice: st.nice,
        efficiency_mode: st.nice >= 19,
    };
    Some((
        entry,
        ProcCpuIoSample {
            proc_jiffies: st.jiffies,
            io_bytes: io_total,
        },
    ))
}

#[cfg(test)]
#[path = "processes_tests.rs"]
mod tests;
