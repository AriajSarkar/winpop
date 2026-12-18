use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::desktop_apps::DesktopAppIndex;
use crate::types::{AppGroup, ProcessCategory, ProcessEntry};

pub fn parse_cgroup_classification(
    cgroup: &str,
    name: &str,
    uid: u32,
) -> (ProcessCategory, String, String) {
    let index = DesktopAppIndex::default();
    let (cat, key, display, _) = index.classify(cgroup, name, "", uid);
    (cat, key, display)
}

pub fn prettify_label(raw: &str) -> String {
    let cleaned = raw.replace(['-', '_'], " ");
    let mut out = String::with_capacity(cleaned.len());
    for (idx, word) in cleaned.split_whitespace().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        let mut chars = word.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    if out.is_empty() {
        raw.to_string()
    } else {
        out
    }
}

pub fn format_known_label(lower_bin: &str, raw_label: &str) -> String {
    if lower_bin == "code" || raw_label.eq_ignore_ascii_case("vscode") {
        return String::from("Visual Studio Code");
    }
    if lower_bin.starts_with("cosmic-") {
        return raw_label.replacen("Cosmic ", "COSMIC ", 1);
    }
    if lower_bin.starts_with("xdg-") {
        return raw_label.replacen("Xdg ", "XDG ", 1);
    }
    raw_label.to_string()
}

pub fn reparent_app_workers(processes: &mut [ProcessEntry]) {
    let idx_by_pid: HashMap<i32, usize> = processes
        .iter()
        .enumerate()
        .map(|(i, p)| (p.pid, i))
        .collect();
    let meta: Vec<(i32, Option<(String, String)>)> = processes
        .iter()
        .map(|p| {
            let app = (p.category == ProcessCategory::App)
                .then(|| (p.group_key.clone(), p.display_name.clone()));
            (p.ppid, app)
        })
        .collect();

    for proc in processes.iter_mut() {
        if proc.category != ProcessCategory::Background {
            continue;
        }
        let lower = proc.name.to_lowercase();
        if matches!(lower.as_str(), "bash" | "zsh" | "fish" | "sh" | "nu") {
            continue;
        }
        let mut cursor = proc.ppid;
        for _ in 0..6 {
            let Some(&parent_idx) = idx_by_pid.get(&cursor) else {
                break;
            };
            let Some(&(next_parent, ref app)) = meta.get(parent_idx) else {
                break;
            };
            if let Some((key, label)) = app {
                let p_name = label.to_lowercase();
                let is_runtime_worker = lower.contains("webkit")
                    || lower.contains("crashpad")
                    || lower == "language_server"
                    || p_name.contains(&lower)
                    || proc.display_name.eq_ignore_ascii_case(label);
                if is_runtime_worker {
                    proc.category = ProcessCategory::App;
                    proc.group_key.clone_from(key);
                    proc.display_name.clone_from(label);
                    break;
                }
            }
            cursor = next_parent;
        }
    }
}

pub fn build_app_groups(processes: &[ProcessEntry]) -> Vec<AppGroup> {
    let mut map: HashMap<String, AppGroup> = HashMap::new();
    let mut best_core_cpu: HashMap<String, f32> = HashMap::new();
    for p in processes {
        let entry = map.entry(p.group_key.clone()).or_insert_with(|| AppGroup {
            key: p.group_key.clone(),
            name: p.display_name.clone(),
            category: p.category,
            process_count: 0,
            pids: Vec::new(),
            cpu_pct: 0.0,
            cpu_time_secs: 0.0,
            memory_bytes: 0,
            disk_bytes_per_sec: 0.0,
            disk_total_bytes: 0,
            gpu_pct: 0.0,
            gpu_engine: None,
            cpu_core: p.cpu_core,
            efficiency_mode: true,
        });
        entry.process_count += 1;
        entry.pids.push(p.pid);
        entry.cpu_pct = (entry.cpu_pct + p.cpu_pct).min(100.0);
        entry.cpu_time_secs += p.cpu_time_secs;
        entry.memory_bytes = entry.memory_bytes.saturating_add(p.memory_bytes);
        entry.disk_bytes_per_sec += p.disk_bytes_per_sec;
        entry.disk_total_bytes = entry.disk_total_bytes.saturating_add(p.disk_total_bytes);
        if p.cpu_core.is_some() {
            let prev = best_core_cpu.get(&p.group_key).copied().unwrap_or(-1.0);
            if p.cpu_pct > prev {
                best_core_cpu.insert(p.group_key.clone(), p.cpu_pct);
                entry.cpu_core = p.cpu_core;
            }
        }
        if p.gpu_pct >= entry.gpu_pct {
            entry.gpu_pct = p.gpu_pct;
            if p.gpu_engine.is_some() {
                entry.gpu_engine.clone_from(&p.gpu_engine);
            }
        }
        if !p.efficiency_mode {
            entry.efficiency_mode = false;
        }
    }
    let mut groups: Vec<AppGroup> = map.into_values().collect();
    groups.sort_by_key(|a| std::cmp::Reverse(a.memory_bytes));
    groups
}

pub struct ProcStatFields {
    pub comm: String,
    pub state: String,
    pub ppid: i32,
    pub jiffies: u64,
    pub nice: i32,
    pub threads: u32,
    pub start_time: u64,
    pub cpu_core: Option<u16>,
}

pub fn parse_proc_stat_full(stat: &str) -> Option<ProcStatFields> {
    let open = stat.find('(')?;
    let close = stat.rfind(')')?;
    if close <= open {
        return None;
    }
    let comm = stat[open + 1..close].to_string();
    let tail = stat.get(close + 2..)?;
    let cols: Vec<&str> = tail.split_whitespace().collect();
    if cols.len() < 18 {
        return None;
    }
    let state = cols[0].to_string();
    let ppid = cols[1].parse::<i32>().unwrap_or(0);
    let utime = cols[11].parse::<u64>().unwrap_or(0);
    let stime = cols[12].parse::<u64>().unwrap_or(0);
    let nice = cols[16].parse::<i32>().unwrap_or(0);
    let threads = cols[17].parse::<u32>().unwrap_or(1);
    let start_time = cols
        .get(19)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let cpu_core = cols.get(36).and_then(|s| s.parse::<u16>().ok());
    Some(ProcStatFields {
        comm,
        state,
        ppid,
        jiffies: utime.saturating_add(stime),
        nice,
        threads,
        start_time,
        cpu_core,
    })
}

pub fn parse_proc_stat_line(stat: &str) -> Option<(String, String, i32, u64, i32, u32)> {
    let s = parse_proc_stat_full(stat)?;
    Some((s.comm, s.state, s.ppid, s.jiffies, s.nice, s.threads))
}

pub fn parse_smaps_rollup_pss(raw: &str) -> Option<u64> {
    let mut pss_kb = None;
    let mut swap_pss_kb = 0u64;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("Pss:") {
            pss_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok());
        } else if let Some(rest) = line.strip_prefix("SwapPss:") {
            swap_pss_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
        }
    }
    pss_kb.map(|p| p.saturating_add(swap_pss_kb).saturating_mul(1024))
}

pub fn read_uid_from_status(status: &str) -> u32 {
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            if let Some(v) = rest.split_whitespace().next() {
                return v.parse::<u32>().unwrap_or(0);
            }
        }
    }
    0
}

pub fn read_proc_io_bytes(pid_dir: &Path) -> Option<u64> {
    let raw = fs::read_to_string(pid_dir.join("io")).ok()?;
    let mut read_b = 0u64;
    let mut write_b = 0u64;
    let mut cancel_b = 0u64;
    for line in raw.lines() {
        if let Some(v) = line.strip_prefix("read_bytes:") {
            read_b = v.trim().parse().unwrap_or(0);
        } else if let Some(v) = line.strip_prefix("write_bytes:") {
            write_b = v.trim().parse().unwrap_or(0);
        } else if let Some(v) = line.strip_prefix("cancelled_write_bytes:") {
            cancel_b = v.trim().parse().unwrap_or(0);
        }
    }
    Some(read_b.saturating_add(write_b.saturating_sub(cancel_b)))
}

pub fn clean_unit_name(unit: &str, fallback_bin: &str) -> String {
    let base = unit
        .strip_suffix(".service")
        .or_else(|| unit.strip_suffix(".scope"))
        .unwrap_or(unit);
    if base.starts_with("app-dbus") || base.contains('@') || base.is_empty() {
        return prettify_label(fallback_bin);
    }
    prettify_label(base)
}

pub fn clean_scope_app_id(scope: &str) -> String {
    let s = scope
        .strip_prefix("app-gnome-")
        .or_else(|| scope.strip_prefix("app-flatpak-"))
        .or_else(|| scope.strip_prefix("app-"))
        .unwrap_or(scope);
    let s = s.strip_suffix(".scope").unwrap_or(s);
    if let Some((head, tail)) = s.rsplit_once('-') {
        if !tail.is_empty() && (tail.bytes().all(|b| b.is_ascii_hexdigit()) || tail.contains('.')) {
            return head.to_string();
        }
    }
    s.to_string()
}

pub fn prettify_app_id(app_id: &str, fallback_bin: &str) -> String {
    let short = app_id.rsplit('.').next().unwrap_or(app_id);
    if short.is_empty() || short.eq_ignore_ascii_case("service") {
        return prettify_label(fallback_bin);
    }
    prettify_label(short)
}

pub fn extract_binary_name(cmdline: &str, comm: &str) -> String {
    let first = cmdline.split_whitespace().next().unwrap_or("");
    let candidate = Path::new(first)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .trim();
    if candidate.is_empty()
        || candidate.len() < comm.len()
        || candidate.contains(':')
        || candidate.starts_with('[')
    {
        return comm.to_string();
    }
    candidate.to_string()
}
