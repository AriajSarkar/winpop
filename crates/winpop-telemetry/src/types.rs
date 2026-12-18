use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetrySnapshot {
    pub timestamp_ms: u64,
    pub sample_interval_ms: u64,
    pub cpu: CpuMetrics,
    pub memory: MemoryMetrics,
    pub disks: Vec<DiskMetrics>,
    pub networks: Vec<NetworkMetrics>,
    pub gpus: Vec<GpuMetrics>,
    pub app_groups: Vec<AppGroup>,
    pub processes: Vec<ProcessEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuMetrics {
    pub model_name: String,
    pub utilization_pct: f32,
    pub kernel_pct: f32,
    pub per_core_pct: Vec<f32>,
    pub per_core_freq_mhz: Vec<u32>,
    pub avg_speed_ghz: f32,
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
    pub processes_count: usize,
    pub threads_count: usize,
    pub handles_count: usize,
    pub uptime_secs: u64,
    pub load_avg: [f32; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryMetrics {
    pub total_bytes: u64,
    pub in_use_bytes: u64,
    pub available_bytes: u64,
    pub cached_bytes: u64,
    pub buffers_bytes: u64,
    pub committed_bytes: u64,
    pub commit_limit_bytes: u64,
    pub swap_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub zram_orig_bytes: u64,
    pub zram_compressed_bytes: u64,
    pub zram_mem_used_bytes: u64,
    pub utilization_pct: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskMetrics {
    pub device: String,
    pub model: String,
    pub kind: String,
    pub capacity_bytes: u64,
    pub active_time_pct: f32,
    pub read_bytes_per_sec: f64,
    pub write_bytes_per_sec: f64,
    pub avg_response_ms: f32,
    pub mount_points: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkMetrics {
    pub interface: String,
    pub kind: String,
    pub operstate: String,
    pub ssid: Option<String>,
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
    pub link_speed_mbps: Option<u32>,
    pub signal_pct: Option<u8>,
    pub rx_bps: f64,
    pub tx_bps: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuMetrics {
    pub id: String,
    pub card: String,
    pub name: String,
    pub vendor: String,
    pub power_state: String,
    pub utilization_pct: f32,
    pub memory_util_pct: f32,
    pub video_util_pct: f32,
    pub vram_used_bytes: u64,
    pub vram_total_bytes: u64,
    pub temp_c: Option<i32>,
    pub power_watts: Option<f32>,
    pub clock_mhz: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProcessCategory {
    App,
    Background,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MemoryPrecision {
    Pss,
    RssFallback,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessEntry {
    pub pid: i32,
    pub ppid: i32,
    pub name: String,
    pub display_name: String,
    pub command: String,
    pub user: String,
    pub state: String,
    pub category: ProcessCategory,
    pub group_key: String,
    pub cpu_pct: f32,
    pub cpu_time_secs: f64,
    pub memory_bytes: u64,
    pub memory_precision: MemoryPrecision,
    pub disk_bytes_per_sec: f64,
    pub disk_total_bytes: u64,
    pub gpu_pct: f32,
    pub gpu_engine: Option<String>,
    pub gpu_vram_bytes: u64,
    pub cpu_core: Option<u16>,
    pub threads: u32,
    pub handles: u32,
    pub nice: i32,
    pub efficiency_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppGroup {
    pub key: String,
    pub name: String,
    pub category: ProcessCategory,
    pub process_count: usize,
    pub pids: Vec<i32>,
    pub cpu_pct: f32,
    pub cpu_time_secs: f64,
    pub memory_bytes: u64,
    pub disk_bytes_per_sec: f64,
    pub disk_total_bytes: u64,
    pub gpu_pct: f32,
    pub gpu_engine: Option<String>,
    pub cpu_core: Option<u16>,
    pub efficiency_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupEntry {
    pub id: String,
    pub name: String,
    pub command: String,
    pub scope: String,
    pub enabled: bool,
    pub source_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceEntry {
    pub unit: String,
    pub load_state: String,
    pub active_state: String,
    pub sub_state: String,
    pub description: String,
    pub scope: String,
    pub main_pid: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserSessionSummary {
    pub user: String,
    pub session_id: String,
    pub state: String,
    pub process_count: usize,
    pub cpu_pct: f32,
    pub memory_bytes: u64,
    pub disk_bytes_per_sec: f64,
}
