#![allow(clippy::cast_precision_loss)]

use std::thread;
use std::time::Duration;
use winpop_telemetry::{
    list_services, list_startup_apps, list_users, TelemetryCollector, TelemetrySnapshot,
};

fn mb(b: u64) -> f64 {
    b as f64 / (1024.0 * 1024.0)
}

fn gb(b: u64) -> f64 {
    b as f64 / (1024.0 * 1024.0 * 1024.0)
}

fn print_summary(snap: &TelemetrySnapshot) {
    println!(
        "CPU: {} | {:.1}% (kernel {:.1}%) | {} sockets, {} cores ({}P/{}E), {} logical | virt={} | L1 {} KB L2 {:.1} MB L3 {:.1} MB | {:.2} GHz avg | procs {} threads {} handles {}",
        snap.cpu.model_name,
        snap.cpu.utilization_pct,
        snap.cpu.kernel_pct,
        snap.cpu.sockets,
        snap.cpu.physical_cores,
        snap.cpu.p_cores,
        snap.cpu.e_cores,
        snap.cpu.logical_processors,
        snap.cpu.virtualization,
        snap.cpu.l1_cache_bytes / 1024,
        mb(snap.cpu.l2_cache_bytes),
        mb(snap.cpu.l3_cache_bytes),
        snap.cpu.avg_speed_ghz,
        snap.cpu.processes_count,
        snap.cpu.threads_count,
        snap.cpu.handles_count
    );
    println!(
        "MEM: {:.2}/{:.2} GiB ({:.1}%) | avail {:.2} GiB | cached {:.2} GiB | zram {:.2} GiB orig -> {:.2} GiB mem",
        gb(snap.memory.in_use_bytes),
        gb(snap.memory.total_bytes),
        snap.memory.utilization_pct,
        gb(snap.memory.available_bytes),
        gb(snap.memory.cached_bytes),
        gb(snap.memory.zram_orig_bytes),
        gb(snap.memory.zram_mem_used_bytes)
    );
    for d in &snap.disks {
        println!(
            "DISK {}: {} ({}) | {:.1}% active | R {:.1} KB/s W {:.1} KB/s | {:.2} ms",
            d.device,
            d.model,
            d.kind,
            d.active_time_pct,
            d.read_bytes_per_sec / 1024.0,
            d.write_bytes_per_sec / 1024.0,
            d.avg_response_ms
        );
    }
    for n in &snap.networks {
        println!(
            "NET {}: {} ({}) | ip {:?} ssid {:?} | rx {:.1} KB/s tx {:.1} KB/s",
            n.interface,
            n.kind,
            n.operstate,
            n.ipv4,
            n.ssid,
            n.rx_bps / 1024.0,
            n.tx_bps / 1024.0
        );
    }
    for g in &snap.gpus {
        println!(
            "GPU {}: {} ({}) | power_state={} | util {:.1}% | vram {:.1}/{:.1} MiB | temp={:?}C",
            g.card,
            g.name,
            g.vendor,
            g.power_state,
            g.utilization_pct,
            mb(g.vram_used_bytes),
            mb(g.vram_total_bytes),
            g.temp_c
        );
    }
}

fn main() {
    let mut collector = TelemetryCollector::new();
    thread::sleep(Duration::from_millis(350));
    let snap = collector.sample();
    print_summary(&snap);

    let mut groups = snap.app_groups.clone();
    groups.sort_by_key(|g| std::cmp::Reverse(g.memory_bytes));
    println!("TOP 5 APP GROUPS (by PSS):");
    for g in groups.iter().take(5) {
        println!(
            "  - {} ({:?}, {} procs): CPU {:.1}%, Mem {:.1} MiB",
            g.name,
            g.category,
            g.process_count,
            g.cpu_pct,
            mb(g.memory_bytes)
        );
    }

    let users = list_users(&snap.processes);
    let startup = list_startup_apps();
    let services = list_services();
    println!(
        "ITEMS: {} users | {} startup entries | {} systemd units",
        users.len(),
        startup.len(),
        services.len()
    );

    assert!(snap.cpu.utilization_pct >= 0.0 && snap.cpu.utilization_pct <= 100.0);
    assert!(snap.memory.in_use_bytes > 0 && snap.memory.total_bytes >= snap.memory.in_use_bytes);
    assert!(
        !snap.disks.is_empty(),
        "Expected at least one physical disk"
    );
    assert!(
        snap.disks
            .iter()
            .all(|d| !d.device.starts_with("zram") && !d.device.starts_with("dm-")),
        "zram/dm devices leaked into physical disks"
    );
    assert!(
        snap.networks
            .iter()
            .all(|n| n.interface != "lo" && !n.interface.starts_with("docker")),
        "virtual NICs leaked into physical NICs"
    );
    assert!(!snap.app_groups.is_empty(), "Expected grouped processes");
    assert!(!snap.gpus.is_empty(), "Expected at least one GPU");
    println!("LIVE TELEMETRY INVARIANTS PASSED");
}
