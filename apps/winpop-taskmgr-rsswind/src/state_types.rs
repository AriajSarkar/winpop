//! Value types and history buffers for Task Manager UI state.

use std::collections::{HashMap, VecDeque};

use winpop_telemetry::TelemetrySnapshot;

pub const MAX_HISTORY_POINTS: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavTab {
    #[default]
    Processes,
    Performance,
    AppHistory,
    Startup,
    Users,
    Details,
    Services,
    Settings,
}

impl NavTab {
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Processes => "Processes",
            Self::Performance => "Performance",
            Self::AppHistory => "App history",
            Self::Startup => "Startup apps",
            Self::Users => "Users",
            Self::Details => "Details",
            Self::Services => "Services",
            Self::Settings => "Settings",
        }
    }

    #[must_use]
    pub const fn shows_process_actions(self) -> bool {
        matches!(self, Self::Processes | Self::Details | Self::Users)
    }

    #[must_use]
    pub const fn shows_core_toggle(self) -> bool {
        matches!(self, Self::Processes | Self::Details)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortCol {
    Name,
    Cpu,
    #[default]
    Memory,
    Disk,
    Gpu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DetailSort {
    Name,
    Pid,
    Cpu,
    #[default]
    Memory,
    Threads,
    Handles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GridDensity {
    Compact,
    #[default]
    Normal,
    Comfortable,
}

impl GridDensity {
    #[must_use]
    pub const fn data_attr(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Normal => "normal",
            Self::Comfortable => "comfortable",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Normal => "Normal",
            Self::Comfortable => "Large",
        }
    }

    /// Returns `(row_h, subrow_h)` logical pixel heights matching `index.css` `--wtm-row-h`/`--wtm-subrow-h`.
    #[must_use]
    pub const fn row_heights(self) -> (f32, f32) {
        match self {
            Self::Compact => (26.0, 24.0),
            Self::Normal => (32.0, 29.0),
            Self::Comfortable => (39.0, 34.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    #[must_use]
    pub const fn data_attr(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    #[must_use]
    pub const fn is_dark(self) -> bool {
        matches!(self, Self::Dark)
    }

    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectedKind {
    Group,
    Process,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectedTarget {
    pub kind: SelectedKind,
    pub key: String,
    pub name: String,
    pub pids: Vec<i32>,
    pub efficiency_mode: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingKill {
    pub pids: Vec<i32>,
    pub name: String,
    pub force: bool,
}

#[derive(Debug, Clone)]
pub struct AppHistoryRow {
    pub name: String,
    pub cpu_time_secs: f64,
    pub peak_memory_bytes: u64,
    pub disk_total_bytes: u64,
}

#[derive(Debug, Default)]
pub struct PerfHistory {
    pub cpu: VecDeque<f32>,
    pub memory: VecDeque<f32>,
    pub disks: HashMap<String, VecDeque<f32>>,
    pub networks: HashMap<String, VecDeque<f32>>,
    pub gpus: HashMap<String, VecDeque<f32>>,
}

impl PerfHistory {
    pub fn push_sample(&mut self, snap: &TelemetrySnapshot) {
        push_ring(&mut self.cpu, snap.cpu.utilization_pct);
        push_ring(&mut self.memory, snap.memory.utilization_pct);
        self.disks
            .retain(|dev, _| snap.disks.iter().any(|d| d.device == *dev));
        for d in &snap.disks {
            let ring = self.disks.entry(d.device.clone()).or_default();
            push_ring(ring, d.active_time_pct);
        }
        self.networks
            .retain(|iface, _| snap.networks.iter().any(|n| n.interface == *iface));
        for n in &snap.networks {
            #[allow(clippy::cast_possible_truncation)]
            let rx_mbps = (n.rx_bps / 1_000_000.0) as f32;
            let ring = self.networks.entry(n.interface.clone()).or_default();
            push_ring(ring, rx_mbps);
        }
        self.gpus
            .retain(|gid, _| snap.gpus.iter().any(|g| g.id == *gid));
        for g in &snap.gpus {
            let ring = self.gpus.entry(g.id.clone()).or_default();
            push_ring(ring, g.utilization_pct);
        }
    }
}

fn push_ring(ring: &mut VecDeque<f32>, value: f32) {
    if ring.len() >= MAX_HISTORY_POINTS {
        ring.pop_front();
    }
    ring.push_back(if value.is_finite() { value } else { 0.0 });
}
