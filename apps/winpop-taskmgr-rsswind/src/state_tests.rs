//! Unit tests for `TaskMgrState` interactive flows and queries.

use winpop_telemetry::{
    AppGroup, CpuMetrics, MemoryMetrics, MemoryPrecision, ProcessCategory, ProcessEntry,
    TelemetrySnapshot,
};

use crate::state::{NavTab, SortCol, TaskMgrState, ThemeMode};

#[allow(clippy::too_many_lines)]
pub(crate) fn sample_snapshot() -> TelemetrySnapshot {
    let procs = vec![
        ProcessEntry {
            pid: 100,
            ppid: 1,
            name: "alpha".to_owned(),
            display_name: "Alpha".to_owned(),
            command: "/usr/bin/alpha --flag".to_owned(),
            user: "user".to_owned(),
            state: "S".to_owned(),
            category: ProcessCategory::App,
            group_key: "app:Alpha".to_owned(),
            cpu_pct: 12.0,
            cpu_time_secs: 4.0,
            memory_bytes: 200 * 1024 * 1024,
            memory_precision: MemoryPrecision::Pss,
            disk_bytes_per_sec: 0.0,
            disk_total_bytes: 1024,
            gpu_pct: 2.0,
            gpu_engine: None,
            gpu_vram_bytes: 0,
            cpu_core: Some(0),
            threads: 4,
            handles: 12,
            nice: 0,
            efficiency_mode: false,
        },
        ProcessEntry {
            pid: 200,
            ppid: 1,
            name: "beta".to_owned(),
            display_name: "Beta".to_owned(),
            command: "/usr/bin/beta".to_owned(),
            user: "user".to_owned(),
            state: "R".to_owned(),
            category: ProcessCategory::Background,
            group_key: "bg:Beta".to_owned(),
            cpu_pct: 2.0,
            cpu_time_secs: 1.0,
            memory_bytes: 500 * 1024 * 1024,
            memory_precision: MemoryPrecision::Pss,
            disk_bytes_per_sec: 1024.0,
            disk_total_bytes: 2048,
            gpu_pct: 0.0,
            gpu_engine: None,
            gpu_vram_bytes: 0,
            cpu_core: Some(1),
            threads: 2,
            handles: 6,
            nice: 0,
            efficiency_mode: false,
        },
    ];
    let app_groups = vec![
        AppGroup {
            key: "app:Alpha".to_owned(),
            name: "Alpha".to_owned(),
            category: ProcessCategory::App,
            process_count: 2,
            pids: vec![100, 101],
            cpu_pct: 12.0,
            cpu_time_secs: 4.0,
            memory_bytes: 200 * 1024 * 1024,
            disk_bytes_per_sec: 0.0,
            disk_total_bytes: 1024,
            gpu_pct: 2.0,
            gpu_engine: None,
            cpu_core: Some(0),
            efficiency_mode: false,
        },
        AppGroup {
            key: "bg:Beta".to_owned(),
            name: "Beta".to_owned(),
            category: ProcessCategory::Background,
            process_count: 1,
            pids: vec![200],
            cpu_pct: 2.0,
            cpu_time_secs: 1.0,
            memory_bytes: 500 * 1024 * 1024,
            disk_bytes_per_sec: 1024.0,
            disk_total_bytes: 2048,
            gpu_pct: 0.0,
            gpu_engine: None,
            cpu_core: Some(1),
            efficiency_mode: false,
        },
    ];
    TelemetrySnapshot {
        timestamp_ms: 1,
        sample_interval_ms: 1000,
        cpu: CpuMetrics {
            model_name: "Test CPU".to_owned(),
            utilization_pct: 14.0,
            kernel_pct: 3.0,
            per_core_pct: vec![10.0, 18.0],
            per_core_freq_mhz: vec![2400, 2600],
            avg_speed_ghz: 2.5,
            base_speed_ghz: 2.0,
            physical_cores: 2,
            logical_processors: 2,
            p_cores: 2,
            e_cores: 0,
            sockets: 1,
            virtualization: true,
            l1_cache_bytes: 65_536,
            l2_cache_bytes: 524_288,
            l3_cache_bytes: 4_194_304,
            processes_count: 2,
            threads_count: 6,
            handles_count: 18,
            uptime_secs: 3600,
            load_avg: [0.5, 0.4, 0.3],
        },
        memory: MemoryMetrics {
            total_bytes: 16 * 1024 * 1024 * 1024,
            in_use_bytes: 700 * 1024 * 1024,
            available_bytes: 15 * 1024 * 1024 * 1024,
            cached_bytes: 0,
            buffers_bytes: 0,
            committed_bytes: 1024 * 1024 * 1024,
            commit_limit_bytes: 24 * 1024 * 1024 * 1024,
            swap_total_bytes: 0,
            swap_used_bytes: 0,
            zram_orig_bytes: 0,
            zram_compressed_bytes: 0,
            zram_mem_used_bytes: 0,
            utilization_pct: 4.3,
        },
        disks: Vec::new(),
        networks: Vec::new(),
        gpus: Vec::new(),
        app_groups,
        processes: procs,
    }
}

#[test]
fn exercises_tabs_search_sort_groups_selection_theme_and_confirm() {
    let mut st = TaskMgrState::new(sample_snapshot(), 1920);
    assert!(st.rail_expanded);
    st.toggle_rail();
    assert!(!st.rail_expanded);

    st.set_tab(NavTab::Performance);
    assert_eq!(st.tab, NavTab::Performance);
    st.set_tab(NavTab::Processes);

    st.toggle_all_groups();
    assert!(st.expanded_groups.contains("app:Alpha"));
    assert!(!st.expanded_groups.contains("bg:Beta"));
    st.toggle_group("app:Alpha");
    assert!(!st.expanded_groups.contains("app:Alpha"));

    st.set_search("200".to_owned());
    let procs = st.procs_by_group();
    let secs = st.sorted_sections(&procs);
    assert_eq!(secs.len(), 1);
    assert_eq!(secs[0].2[0].name, "Beta");
    st.set_search(String::new());

    st.toggle_sort(SortCol::Name);
    assert!(st.sort_asc);
    st.toggle_sort(SortCol::Name);
    assert!(!st.sort_asc);

    let alpha = st.snapshot.app_groups[0].clone();
    st.select_group(&alpha);
    st.request_end_selected(false);
    assert!(st.confirm_kill.is_some());
    assert!(st.cancel_kill());
    assert!(st.confirm_kill.is_none());

    assert_eq!(st.theme, ThemeMode::Dark);
    st.theme = st.theme.toggle();
    assert_eq!(st.theme, ThemeMode::Light);

    st.set_scroll_y_for_tab(NavTab::Processes, 240.0);
    st.set_tab(NavTab::Details);
    st.set_scroll_y_for_tab(NavTab::Details, 640.0);
    st.set_tab(NavTab::Services);
    st.set_scroll_y_for_tab(NavTab::Services, 96.0);
    assert!((st.scroll_y_for_tab(NavTab::Processes) - 240.0).abs() < f32::EPSILON);
    assert!((st.scroll_y_for_tab(NavTab::Details) - 640.0).abs() < f32::EPSILON);
    assert!((st.scroll_y_for_tab(NavTab::Services) - 96.0).abs() < f32::EPSILON);
}

#[test]
fn bounds_app_history_entries() {
    let mut snap = sample_snapshot();
    snap.app_groups = (0..(crate::state::MAX_APP_HISTORY_ENTRIES + 40))
        .map(|i| AppGroup {
            key: format!("app:{i}"),
            name: format!("App {i}"),
            category: ProcessCategory::App,
            process_count: 1,
            pids: vec![1000 + i32::try_from(i).unwrap_or(0)],
            cpu_pct: 0.0,
            cpu_time_secs: 1.0,
            memory_bytes: (i as u64) * 1024,
            disk_bytes_per_sec: 0.0,
            disk_total_bytes: 0,
            gpu_pct: 0.0,
            gpu_engine: None,
            cpu_core: None,
            efficiency_mode: false,
        })
        .collect();
    let st = TaskMgrState::new(snap, 1280);
    assert_eq!(st.app_history.len(), crate::state::MAX_APP_HISTORY_ENTRIES);
    assert!(!st.app_history.contains_key("app:0"));
}
