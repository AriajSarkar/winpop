use super::*;
use crate::desktop_apps::DesktopAppIndex;
use crate::process_classify::parse_proc_stat_full;
use crate::types::ProcessCategory;

#[test]
fn parses_comm_with_spaces_and_parens() {
    let line = "4242 (Web (Isolated) Content) S 100 100 100 0 -1 4194304 1 0 0 0 120 30 0 0 20 0 14 0 500 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 17 5 0 0";
    let st = parse_proc_stat_full(line).expect("parsed");
    assert_eq!(st.comm, "Web (Isolated) Content");
    assert_eq!(st.state, "S");
    assert_eq!(st.ppid, 100);
    assert_eq!(st.jiffies, 150);
    assert_eq!(st.nice, 0);
    assert_eq!(st.threads, 14);
    assert_eq!(st.start_time, 500);
    assert_eq!(st.cpu_core, Some(5));
}

#[test]
fn sums_pss_plus_swap_pss() {
    let smaps = "Rss: 24000 kB\nPss: 8500 kB\nSwapPss: 500 kB\n";
    assert_eq!(parse_smaps_rollup_pss(smaps), Some(9000 * 1024));
}

#[test]
fn classifies_apps_services_and_cosmic_shell_accurately() {
    let idx = DesktopAppIndex::default();

    let (cat, key, label, _) = idx.classify(
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-zed-4859.scope",
        "zed",
        "/usr/share/zed/zed",
        1000,
    );
    assert_eq!(cat, ProcessCategory::App);
    assert_eq!(key, "app:Zed");
    assert_eq!(label, "Zed");

    // User .service units inside app.slice must never merge into "Service" under Apps.
    let (sc, sk, sl, sb) = idx.classify(
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/xdg-desktop-portal.service",
        "xdg-desktop-por",
        "/usr/libexec/xdg-desktop-portal",
        1000,
    );
    assert_eq!(sc, ProcessCategory::Background);
    assert_ne!(sk, "app:Service");
    assert_ne!(sl, "Service");
    assert_eq!(sb, "xdg-desktop-portal");

    // COSMIC compositor/shell applets and pop-launcher stay cleanly in Background.
    let (cc, _, cl, cb) = idx.classify(
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/cosmic-launcher.scope",
        "pop-launcher",
        "pop-launcher",
        1000,
    );
    assert_eq!(cc, ProcessCategory::Background);
    assert_eq!(cb, "pop-launcher");
    assert_eq!(cl, "COSMIC Launcher");
}

fn stub_proc(
    pid: i32,
    parent_pid: i32,
    name: &str,
    category: ProcessCategory,
    group_key: &str,
    display_name: &str,
) -> ProcessEntry {
    ProcessEntry {
        pid,
        ppid: parent_pid,
        name: name.to_string(),
        display_name: display_name.to_string(),
        command: name.to_string(),
        user: String::from("user"),
        state: String::from("S"),
        category,
        group_key: group_key.to_string(),
        cpu_pct: 0.0,
        cpu_time_secs: 0.0,
        memory_bytes: 1024,
        memory_precision: MemoryPrecision::Pss,
        disk_bytes_per_sec: 0.0,
        disk_total_bytes: 0,
        gpu_pct: 0.0,
        gpu_engine: None,
        gpu_vram_bytes: 0,
        cpu_core: None,
        threads: 1,
        handles: 1,
        nice: 0,
        efficiency_mode: false,
    }
}

#[test]
fn reparents_workers_under_parent_app_and_preserves_shells() {
    let mut list = vec![
        stub_proc(100, 1, "zed", ProcessCategory::App, "app:Zed", "Zed"),
        stub_proc(
            201,
            100,
            "language_server",
            ProcessCategory::Background,
            "bg:Language Server",
            "Language Server",
        ),
        stub_proc(
            202,
            100,
            "WebKitWebProcess",
            ProcessCategory::Background,
            "bg:Webkitwebprocess",
            "Webkitwebprocess",
        ),
        stub_proc(
            203,
            100,
            "bash",
            ProcessCategory::Background,
            "bg:Bash",
            "Bash",
        ),
    ];

    reparent_app_workers(&mut list);

    assert_eq!(list[1].category, ProcessCategory::App);
    assert_eq!(list[1].group_key, "app:Zed");
    assert_eq!(list[1].display_name, "Zed");

    assert_eq!(list[2].category, ProcessCategory::App);
    assert_eq!(list[2].group_key, "app:Zed");

    assert_eq!(list[3].category, ProcessCategory::Background);
    assert_eq!(list[3].group_key, "bg:Bash");
}
