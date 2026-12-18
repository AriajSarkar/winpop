use super::*;

#[test]
fn normalizes_cpu_pct_between_0_and_100() {
    let s1 = parse_proc_stat_str(
        "cpu 100 0 50 850 0 0 0 0\ncpu0 50 0 25 425 0 0 0 0\ncpu1 50 0 25 425 0 0 0 0\n",
    );
    let s2 = parse_proc_stat_str(
        "cpu 200 0 100 1200 0 0 0 0\ncpu0 100 0 50 600 0 0 0 0\ncpu1 100 0 50 600 0 0 0 0\n",
    );
    let topo = CpuTopology {
        model_name: "Test CPU".into(),
        base_speed_ghz: 2.5,
        physical_cores: 2,
        logical_processors: 2,
        p_cores: 2,
        e_cores: 0,
        sockets: 1,
        virtualization: true,
        l1_cache_bytes: 163_840,
        l2_cache_bytes: 2_621_440,
        l3_cache_bytes: 18_874_368,
    };
    let metrics = compute_cpu_metrics(&topo, Some(&s1), &s2, 10, 20, 30);
    assert!((metrics.utilization_pct - 30.0).abs() < 0.01);
    assert!((metrics.kernel_pct - 10.0).abs() < 0.01);
    assert_eq!(metrics.per_core_pct.len(), 2);
    assert!((metrics.per_core_pct[0] - 30.0).abs() < 0.01);
}

#[test]
fn parses_hybrid_cpu_lists_and_caches() {
    assert_eq!(parse_cpu_list_str("0-7"), 8);
    assert_eq!(parse_cpu_list_str("8-15"), 8);
    assert_eq!(parse_cpu_list_str("0,2,4-7"), 6);
    assert_eq!(parse_cache_size_bytes("48K"), 48 * 1024);
    assert_eq!(parse_cache_size_bytes("1280K"), 1280 * 1024);
    assert_eq!(parse_cache_size_bytes("18M"), 18 * 1024 * 1024);
}
