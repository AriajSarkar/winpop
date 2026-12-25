//! Performance summary view with live history bars for CPU, Memory, Disk, Network, and GPU.

use rsswind::prelude::*;
use rsswind::tw::button_box;

use crate::actions::{ActionQueue, UiAction};
use crate::format::{
    UnitMode, format_bytes, format_cache_size, format_disk_rate, format_net_rate, format_pct,
    format_uptime,
};
use crate::state::TaskMgrState;

pub fn build_performance_view(state: &TaskMgrState, actions: &ActionQueue) -> Node {
    let s = &state.snapshot;
    let u = state.unit_mode;
    let mut rail = div("flex flex-col gap-1.5 w-64 shrink-0 overflow-y-scroll border-r border-(--wtm-border-subtle) p-2.5");
    rail = rail.child(perf_card("cpu", "CPU", &format!("{} · {:.2} GHz", format_pct(s.cpu.utilization_pct, 0), s.cpu.avg_speed_ghz), s.cpu.utilization_pct, "#38bdf8", state, actions));
    rail = rail.child(perf_card("memory", "Memory", &format!("{} / {} ({})", format_bytes(s.memory.in_use_bytes, u), format_bytes(s.memory.total_bytes, u), format_pct(s.memory.utilization_pct, 0)), s.memory.utilization_pct, "#a78bfa", state, actions));
    for (idx, d) in s.disks.iter().enumerate() {
        let id = format!("disk:{}", d.device);
        rail = rail.child(perf_card(&id, &format!("Disk {idx} ({})", d.device), &format!("{:.0}% active · {}", d.active_time_pct, d.kind), d.active_time_pct, "#34d399", state, actions));
    }
    for n in &s.networks {
        let id = format!("net:{}", n.interface);
        rail = rail.child(perf_card(&id, &n.kind, &format!("S: {} · R: {}", format_net_rate(n.tx_bps), format_net_rate(n.rx_bps)), 0.0, "#f472b6", state, actions));
    }
    for g in &s.gpus {
        let id = format!("gpu:{}", g.id);
        let sub = if g.power_state.starts_with("Suspended") {
            "Sleeping (0%)".to_owned()
        } else {
            format!("{:.0}%", g.utilization_pct)
        };
        rail = rail.child(perf_card(&id, &g.id, &sub, g.utilization_pct, "#818cf8", state, actions));
    }

    let detail = match state.perf_selected.as_str() {
        "memory" => perf_memory_detail(state),
        id if id.starts_with("disk:") => perf_disk_detail(state, id),
        id if id.starts_with("net:") => perf_net_detail(state, id),
        id if id.starts_with("gpu:") => perf_gpu_detail(state, id),
        _ => perf_cpu_detail(state),
    };

    div("flex flex-row flex-1 min-h-0 min-w-0").child(rail).child(
        scroll_view("wtm-scroll flex flex-col flex-1 min-h-0 min-w-0 overflow-y-scroll p-6")
            .child(detail),
    )
}

fn perf_card(id: &str, title: &str, sub: &str, pct: f32, color: &str, state: &TaskMgrState, actions: &ActionQueue) -> Node {
    let active = state.perf_selected == id;
    let chrome = if active {
        "border-(--wtm-border) bg-(--wtm-card)"
    } else {
        "border-transparent hover:bg-(--wtm-card-hover)"
    };
    let id_owned = id.to_owned();
    let q = actions.clone();
    button_box(&format!("flex flex-row items-center gap-3 rounded-xl border {chrome} px-2.5 py-2.5 text-left cursor-pointer"))
        .on_click(move |_| q.push(UiAction::SelectPerf(id_owned.clone())))
        .child(div("h-9 w-1 rounded-full shrink-0").style_inline(format!("background-color: {color}")))
        .child(
            div("flex flex-col flex-1 min-w-0 gap-1")
                .child(span(title, "truncate whitespace-nowrap text-[13.5px] font-semibold text-(--wtm-ink)"))
                .child(span(sub, "wtm-num truncate whitespace-nowrap text-[11.5px] text-(--wtm-muted)"))
                .child(
                    div("h-1 w-full overflow-hidden rounded-full bg-(--wtm-mica)").child(
                        div("h-full rounded-full").style_inline(format!("width: {:.1}%; background-color: {color}", pct.clamp(0.0, 100.0))),
                    ),
                ),
        )
}

fn perf_cpu_detail(state: &TaskMgrState) -> Node {
    let c = &state.snapshot.cpu;
    let cores_lbl = if c.e_cores > 0 {
        format!("{} ({}P + {}E)", c.physical_cores, c.p_cores, c.e_cores)
    } else {
        c.physical_cores.to_string()
    };
    div("flex flex-col gap-4")
        .child(div("flex flex-row items-baseline gap-3").child(span("CPU", "text-[22px] font-semibold text-(--wtm-ink)")).child(span(&c.model_name, "text-[13.5px] text-(--wtm-muted)")))
        .child(history_bars(&state.history.cpu.iter().copied().collect::<Vec<_>>(), "#38bdf8"))
        .child(
            div("flex flex-row gap-4")
                .child(stat_card(vec![("Utilization", format_pct(c.utilization_pct, 0)), ("Speed", format!("{:.2} GHz", c.avg_speed_ghz)), ("Processes", c.processes_count.to_string()), ("Threads", c.threads_count.to_string()), ("Handles", c.handles_count.to_string()), ("Up time", format_uptime(c.uptime_secs))]))
                .child(spec_card(vec![("Base speed:", format!("{:.2} GHz", c.base_speed_ghz)), ("Sockets:", c.sockets.to_string()), ("Cores:", cores_lbl), ("Logical processors:", c.logical_processors.to_string()), ("Virtualization:", if c.virtualization { "Enabled" } else { "Disabled" }.to_owned()), ("L1 cache:", format_cache_size(c.l1_cache_bytes)), ("L2 cache:", format_cache_size(c.l2_cache_bytes)), ("L3 cache:", format_cache_size(c.l3_cache_bytes))])),
        )
}

fn perf_memory_detail(state: &TaskMgrState) -> Node {
    let m = &state.snapshot.memory;
    let u = state.unit_mode;
    let ratio = if m.zram_compressed_bytes > 0 {
        #[allow(clippy::cast_precision_loss)]
        { format!("{:.1}x", m.zram_orig_bytes as f64 / m.zram_compressed_bytes as f64) }
    } else {
        "—".to_owned()
    };
    div("flex flex-col gap-4")
        .child(div("flex flex-row items-baseline justify-between").child(span("Memory", "text-[22px] font-semibold text-(--wtm-ink)")).child(span(format_bytes(m.total_bytes, u), "wtm-num text-[15px] text-(--wtm-ink)")))
        .child(history_bars(&state.history.memory.iter().copied().collect::<Vec<_>>(), "#a78bfa"))
        .child(
            div("flex flex-row gap-4")
                .child(stat_card(vec![("In use (Compressed)", format!("{} ({})", format_bytes(m.in_use_bytes, u), format_bytes(m.zram_mem_used_bytes, u))), ("Available", format_bytes(m.available_bytes, u)), ("Committed", format!("{} / {}", format_bytes(m.committed_bytes, u), format_bytes(m.commit_limit_bytes, u))), ("Cached", format_bytes(m.cached_bytes, u)), ("Swap used", format!("{} / {}", format_bytes(m.swap_used_bytes, u), format_bytes(m.swap_total_bytes, u))), ("Buffers", format_bytes(m.buffers_bytes, u))]))
                .child(spec_card(vec![("Utilization:", format_pct(m.utilization_pct, 0)), ("Physical RAM:", format!("{} ({} SI)", format_bytes(m.total_bytes, UnitMode::Binary), format_bytes(m.total_bytes, UnitMode::Decimal))), ("zram uncompressed:", format_bytes(m.zram_orig_bytes, u)), ("zram compressed:", format_bytes(m.zram_compressed_bytes, u)), ("zram ratio:", ratio)])),
        )
}

fn perf_disk_detail(state: &TaskMgrState, id: &str) -> Node {
    let dev = id.trim_start_matches("disk:");
    let Some(d) = state.snapshot.disks.iter().find(|d| d.device == dev) else { return perf_cpu_detail(state); };
    let hist = state.history.disks.get(dev).map_or_default(|r| r.iter().copied().collect::<Vec<_>>());
    div("flex flex-col gap-4")
        .child(div("flex flex-row items-baseline justify-between").child(span(format!("Disk ({})", d.device), "text-[22px] font-semibold text-(--wtm-ink)")).child(span(&d.model, "text-[14px] text-(--wtm-muted)")))
        .child(history_bars(&hist, "#34d399"))
        .child(stat_card(vec![("Active time", format!("{:.0}%", d.active_time_pct)), ("Avg response", format!("{:.1} ms", d.avg_response_ms)), ("Read speed", format_disk_rate(d.read_bytes_per_sec)), ("Write speed", format_disk_rate(d.write_bytes_per_sec)), ("Capacity", format_bytes(d.capacity_bytes, state.unit_mode)), ("Type", d.kind.clone())]))
}

fn perf_net_detail(state: &TaskMgrState, id: &str) -> Node {
    let iface = id.trim_start_matches("net:");
    let Some(n) = state.snapshot.networks.iter().find(|n| n.interface == iface) else { return perf_cpu_detail(state); };
    div("flex flex-col gap-4")
        .child(div("flex flex-row items-baseline justify-between").child(span(&n.kind, "text-[22px] font-semibold text-(--wtm-ink)")).child(span(&n.interface, "text-[14px] text-(--wtm-muted)")))
        .child(spec_card(vec![("Send:", format_net_rate(n.tx_bps)), ("Receive:", format_net_rate(n.rx_bps)), ("Link state:", n.operstate.clone()), ("SSID:", n.ssid.clone().unwrap_or_else(|| "—".to_owned())), ("IPv4:", n.ipv4.clone().unwrap_or_else(|| "—".to_owned())), ("Link speed:", n.link_speed_mbps.map_or_else(|| "—".to_owned(), |m| format!("{m} Mbps")))]))
}

fn perf_gpu_detail(state: &TaskMgrState, id: &str) -> Node {
    let gid = id.trim_start_matches("gpu:");
    let Some(g) = state.snapshot.gpus.iter().find(|g| g.id == gid) else { return perf_cpu_detail(state); };
    let hist = state.history.gpus.get(gid).map_or_default(|r| r.iter().copied().collect::<Vec<_>>());
    div("flex flex-col gap-4")
        .child(div("flex flex-row items-baseline justify-between").child(span(&g.id, "text-[22px] font-semibold text-(--wtm-ink)")).child(span(&g.name, "text-[14px] text-(--wtm-muted)")))
        .child(history_bars(&hist, "#818cf8"))
        .child(spec_card(vec![("Power state:", g.power_state.clone()), ("Utilization:", format!("{:.0}%", g.utilization_pct)), ("Video Enc/Dec:", format!("{:.0}%", g.video_util_pct)), ("VRAM:", format!("{} / {}", format_bytes(g.vram_used_bytes, state.unit_mode), format_bytes(g.vram_total_bytes, state.unit_mode))), ("Temperature:", g.temp_c.map_or_else(|| "—".to_owned(), |t| format!("{t} °C"))), ("Clock:", g.clock_mhz.map_or_else(|| "—".to_owned(), |m| format!("{m} MHz")))]))
}

fn history_bars(values: &[f32], color: &str) -> Node {
    let mut chart = div("flex flex-row items-end gap-0.5 h-44 w-full rounded-lg border border-(--wtm-border) bg-(--wtm-chart-bg) p-2");
    for &v in values.iter().rev().take(60).collect::<Vec<_>>().into_iter().rev() {
        let h_pct = v.clamp(2.0, 100.0);
        chart = chart.child(div("flex-1 rounded-sm").style_inline(format!("height: {h_pct:.1}%; background-color: {color}")));
    }
    chart
}

fn stat_card(pairs: Vec<(&str, String)>) -> Node {
    let mut card = div("flex flex-col flex-1 gap-2 rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-4");
    for (label, value) in pairs {
        card = card.child(div("flex flex-col").child(span(label, "text-[11.5px] text-(--wtm-muted)")).child(span(value, "wtm-num text-[17px] text-(--wtm-ink)")));
    }
    card
}

fn spec_card(pairs: Vec<(&str, String)>) -> Node {
    let mut card = div("flex flex-col flex-1 gap-1.5 rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-4");
    for (label, value) in pairs {
        card = card.child(div("flex flex-row items-center justify-between gap-6 text-[12px]").child(span(label, "text-(--wtm-muted)")).child(span(value, "wtm-num text-right text-(--wtm-ink)")));
    }
    card
}
