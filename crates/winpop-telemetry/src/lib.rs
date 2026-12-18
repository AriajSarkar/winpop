#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::module_name_repetitions,
    clippy::must_use_candidate
)]

pub mod cpu;
pub mod cpu_topo;
pub mod desktop_apps;
pub mod disk;
pub mod gpu;
pub mod gpu_intel;
pub mod gpu_nvidia;
pub mod icons;
pub mod memory;
pub mod network;
pub mod process_actions;
pub mod process_classify;
pub mod processes;
pub mod system_items;
pub mod types;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use cpu::{compute_cpu_metrics, read_cpu_topology, read_proc_stat, CpuSample, CpuTopology};
use desktop_apps::DesktopAppIndex;
use disk::{compute_disk_metrics, discover_physical_disks, read_diskstats, DiskStatRaw};
use gpu::{collect_gpu_metrics, discover_drm_cards, DrmCardInfo, GpuSampleState};
use memory::read_memory_metrics;
use network::{compute_network_metrics, discover_physical_nics, read_net_counters, NetBytesRaw};
use processes::{collect_processes, ProcCpuIoSample, ProcessParserCache};

pub use process_actions::{
    end_process, end_processes, open_file_location, set_efficiency_mode, set_efficiency_modes,
};
pub use system_items::{
    control_service, list_services, list_startup_apps, list_users, run_new_task,
    set_startup_enabled,
};
pub use types::*;

pub struct TelemetryCollector {
    topo: CpuTopology,
    physical_disks: Vec<String>,
    physical_nics: Vec<String>,
    drm_cards: Vec<DrmCardInfo>,
    prev_instant: Option<Instant>,
    prev_cpu: Option<CpuSample>,
    prev_disk: HashMap<String, DiskStatRaw>,
    prev_net: HashMap<String, NetBytesRaw>,
    prev_proc: HashMap<i32, ProcCpuIoSample>,
    gpu_state: GpuSampleState,
    proc_cache: ProcessParserCache,
}

impl Default for TelemetryCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryCollector {
    pub fn new() -> Self {
        Self::with_apps(Arc::new(DesktopAppIndex::load_system()))
    }

    pub fn with_apps(apps: Arc<DesktopAppIndex>) -> Self {
        let mut collector = Self {
            topo: read_cpu_topology(),
            physical_disks: discover_physical_disks(),
            physical_nics: discover_physical_nics(),
            drm_cards: discover_drm_cards(),
            prev_instant: None,
            prev_cpu: None,
            prev_disk: HashMap::new(),
            prev_net: HashMap::new(),
            prev_proc: HashMap::new(),
            gpu_state: GpuSampleState::default(),
            proc_cache: ProcessParserCache::new(apps),
        };
        // Prime initial baseline so the first UI sample already computes clean deltas shortly after.
        let _ = collector.sample();
        collector
    }

    pub fn sample(&mut self) -> TelemetrySnapshot {
        let now = Instant::now();
        let interval_ms = self.prev_instant.map_or(1000, |prev| {
            now.duration_since(prev).as_millis().max(1) as u64
        });

        let curr_cpu = read_proc_stat();
        let cpu_total_delta = self
            .prev_cpu
            .as_ref()
            .map_or(0, |p| curr_cpu.total.total.saturating_sub(p.total.total));

        let curr_disk = read_diskstats();
        let curr_net = read_net_counters(&self.physical_nics);

        let disks = compute_disk_metrics(
            &self.physical_disks,
            &self.prev_disk,
            &curr_disk,
            interval_ms,
        );
        let networks =
            compute_network_metrics(&self.physical_nics, &self.prev_net, &curr_net, interval_ms);

        let (mut processes, next_proc, threads_count, handles_count) = collect_processes(
            &mut self.proc_cache,
            &self.prev_proc,
            cpu_total_delta,
            interval_ms,
        );

        let user_pids: Vec<i32> = processes
            .iter()
            .filter(|p| !p.command.starts_with('['))
            .map(|p| p.pid)
            .collect();
        let (gpus, gpu_by_pid) = collect_gpu_metrics(
            &self.drm_cards,
            &user_pids,
            &mut self.gpu_state,
            interval_ms,
        );

        for p in &mut processes {
            if let Some(g) = gpu_by_pid.get(&p.pid) {
                p.gpu_pct = g.pct;
                p.gpu_engine.clone_from(&g.engine);
                p.gpu_vram_bytes = g.vram_bytes;
            }
        }
        let app_groups = crate::process_classify::build_app_groups(&processes);

        let cpu = compute_cpu_metrics(
            &self.topo,
            self.prev_cpu.as_ref(),
            &curr_cpu,
            processes.len(),
            threads_count,
            handles_count,
        );
        let memory = read_memory_metrics();

        self.prev_instant = Some(now);
        self.prev_cpu = Some(curr_cpu);
        self.prev_disk = curr_disk;
        self.prev_net = curr_net;
        self.prev_proc = next_proc;

        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);

        TelemetrySnapshot {
            timestamp_ms,
            sample_interval_ms: interval_ms,
            cpu,
            memory,
            disks,
            networks,
            gpus,
            app_groups,
            processes,
        }
    }

    #[must_use]
    pub fn apps(&self) -> Arc<DesktopAppIndex> {
        self.proc_cache.apps_shared()
    }
}
