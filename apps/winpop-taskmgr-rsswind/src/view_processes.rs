//! Processes view matching `ProcessesView.tsx` and `ProcessTableParts.tsx`.

use rsswind::prelude::*;
use rsswind::tw::{button_box, icon};
use winpop_telemetry::desktop_apps::DesktopAppIndex;

use crate::actions::{ActionQueue, UiAction};
use crate::format::format_pct;
use crate::icons::{IconCache, ri};
use crate::state::{SelectedKind, SortCol, TaskMgrState};
use crate::view_process_rows::{build_child_row, build_group_row};

const MIN_DISK_DENOM: f64 = 25.0 * 1024.0 * 1024.0;

pub fn build_processes_view(
    state: &TaskMgrState,
    apps: &DesktopAppIndex,
    icons: &mut IconCache,
    actions: &ActionQueue,
) -> Node {
    let procs_by_group = state.procs_by_group();
    let sections = state.sorted_sections(&procs_by_group);
    let any_expanded = !state.expanded_groups.is_empty();
    let total_disk_rate: f64 = state
        .snapshot
        .disks
        .iter()
        .map(|d| d.read_bytes_per_sec + d.write_bytes_per_sec)
        .sum();
    let disk_denom = total_disk_rate.max(MIN_DISK_DENOM);
    let total_mem = state.snapshot.memory.total_bytes.max(1);

    let mut root = div("flex flex-col flex-1 min-h-0 min-w-0");
    if state.show_core_strip {
        root = root.child(build_per_core_strip(state, actions));
    }

    let head = build_table_head(state, any_expanded, actions);
    let mut body = scroll_view("wtm-scroll flex flex-col flex-1 min-h-0 min-w-0 overflow-y-scroll")
        .id("wtm-processes-scroll");

    let (row_h, subrow_h) = state.grid_density.row_heights();
    let head_h = 34.0_f32;
    let mut flat: Vec<(f32, FlatRow<'_>)> = Vec::with_capacity(state.snapshot.app_groups.len() + 4);
    for (_cat, title, groups) in &sections {
        flat.push((head_h, FlatRow::Header(title, groups.len())));
        for group in groups {
            let children = procs_by_group.get(group.key.as_str()).map_or(&[][..], Vec::as_slice);
            let is_open = state.expanded_groups.contains(&group.key);
            flat.push((row_h, FlatRow::Group(group, children.len() > 1, is_open)));
            if is_open {
                for proc_entry in children {
                    flat.push((subrow_h, FlatRow::Child(proc_entry)));
                }
            }
        }
    }

    let (top_spacer, visible, bottom_spacer) =
        slice_virtual_rows(flat, state.processes_scroll_y, state.list_viewport_h);
    if top_spacer > 0.0 {
        body = body.child(div("shrink-0").style_inline(format!("height: {top_spacer:.1}px")));
    }
    for entry in visible {
        match entry {
            FlatRow::Header(title, count) => {
                body = body.child(
                    div("flex flex-row items-center shrink-0 px-3 pb-1 pt-3").child(span(
                        format!("{title} ({count})"),
                        "whitespace-nowrap text-[12.5px] font-semibold text-(--wtm-ink)",
                    )),
                );
            }
            FlatRow::Group(group, has_multiple, is_open) => {
                let is_selected = state
                    .selected
                    .as_ref()
                    .is_some_and(|s| s.kind == SelectedKind::Group && s.key == group.key);
                body = body.child(build_group_row(
                    group,
                    has_multiple,
                    is_open,
                    is_selected,
                    state.show_core_strip,
                    total_mem,
                    disk_denom,
                    state.unit_mode,
                    apps,
                    icons,
                    actions,
                ));
            }
            FlatRow::Child(proc_entry) => {
                let child_sel = state.selected.as_ref().is_some_and(|s| {
                    s.kind == SelectedKind::Process && s.pids.first() == Some(&proc_entry.pid)
                });
                body = body.child(build_child_row(
                    proc_entry,
                    child_sel,
                    state.show_core_strip,
                    total_mem,
                    disk_denom,
                    state.unit_mode,
                    apps,
                    icons,
                    actions,
                ));
            }
        }
    }
    if bottom_spacer > 0.0 {
        body = body.child(div("shrink-0").style_inline(format!("height: {bottom_spacer:.1}px")));
    }

    root.child(head).child(body)
}

fn slice_virtual_rows(
    flat: Vec<(f32, FlatRow<'_>)>,
    scroll_y: f32,
    viewport_h: f32,
) -> (f32, Vec<FlatRow<'_>>, f32) {
    let overscan = 320.0_f32;
    let win_start = (scroll_y.max(0.0) - overscan).max(0.0);
    let win_end = scroll_y.max(0.0) + viewport_h.max(400.0) + overscan;
    let (mut y, mut top, mut bottom, mut started) = (0.0_f32, 0.0_f32, 0.0_f32, false);
    let mut visible = Vec::new();
    for (h, entry) in flat {
        let next_y = y + h;
        if next_y <= win_start {
            top += h;
        } else if y >= win_end {
            bottom += h;
        } else {
            started = true;
            visible.push(entry);
        }
        y = next_y;
    }
    if !started {
        return (0.0, Vec::new(), 0.0);
    }
    (top, visible, bottom)
}

/// Computes `(top_spacer, start_idx, end_idx, bottom_spacer)` for uniform-height virtual lists.
#[must_use]
pub fn slice_uniform_window(
    count: usize,
    row_h: f32,
    scroll_y: f32,
    viewport_h: f32,
) -> (f32, usize, usize, f32) {
    if count == 0 || row_h <= 0.0 {
        return (0.0, 0, 0, 0.0);
    }
    let overscan = 320.0_f32;
    let start_px = (scroll_y.max(0.0) - overscan).max(0.0);
    let end_px = scroll_y.max(0.0) + viewport_h.max(400.0) + overscan;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let start = ((start_px / row_h).floor() as usize).min(count);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let end = ((end_px / row_h).ceil() as usize).min(count);
    #[allow(clippy::cast_precision_loss)]
    let top = (start as f32) * row_h;
    #[allow(clippy::cast_precision_loss)]
    let bottom = (count.saturating_sub(end) as f32) * row_h;
    (top, start, end, bottom)
}

enum FlatRow<'a> {
    Header(&'static str, usize),
    Group(&'a winpop_telemetry::AppGroup, bool, bool),
    Child(&'a winpop_telemetry::ProcessEntry),
}

fn build_per_core_strip(state: &TaskMgrState, actions: &ActionQueue) -> Node {
    let cpu = &state.snapshot.cpu;
    let header = div("flex flex-row items-center justify-between gap-2 pb-2 text-[11.5px]")
        .child(
            div("flex flex-row items-center gap-2 font-medium text-(--wtm-ink)")
                .child(icon(ri::CPU, "text-[13px] leading-none text-(--wtm-accent)"))
                .child(span(format!("Logical CPU Cores ({})", cpu.per_core_pct.len()), "whitespace-nowrap"))
                .child(span(format!("· {:.2} GHz avg", cpu.avg_speed_ghz), "wtm-num whitespace-nowrap text-(--wtm-muted)")),
        )
        .child(
            button("Hide cores", "rounded px-2 py-0.5 text-(--wtm-muted) hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink) cursor-pointer")
                .on_click({
                    let q = actions.clone();
                    move |_| q.push(UiAction::ToggleCoreStrip)
                }),
        );

    let cells = cpu.per_core_pct.iter().enumerate().map(|(idx, pct)| {
        let clamped = pct.clamp(0.0, 100.0);
        let mhz = cpu.per_core_freq_mhz.get(idx).copied().unwrap_or(0);
        #[allow(clippy::cast_precision_loss)]
        let freq = if mhz > 0 { format!("{:.1}G", mhz as f32 / 1000.0) } else { "—".to_owned() };
        div("flex flex-col flex-1 min-w-0 rounded-md border border-(--wtm-border-subtle) bg-(--wtm-surface) px-2 py-1")
            .child(
                div("flex flex-row items-center justify-between gap-1 text-[10.5px]")
                    .child(span(format!("C{idx}"), "text-(--wtm-muted)"))
                    .child(span(format!("{clamped:.0}%"), "wtm-num font-medium text-(--wtm-ink)")),
            )
            .child(
                div("mt-1 h-1 w-full overflow-hidden rounded-full bg-(--wtm-mica)")
                    .child(div("h-full rounded-full bg-(--wtm-accent)").style_inline(format!("width: {clamped:.1}%"))),
            )
            .child(span(freq, "wtm-num mt-0.5 text-[9.5px] text-(--wtm-faint)"))
    });

    div("flex flex-col shrink-0 border-b border-(--wtm-border-subtle) bg-(--wtm-card) px-4 py-2.5")
        .child(header)
        .child(div("flex flex-row gap-1.5").children(cells.take(16)))
}

fn build_table_head(state: &TaskMgrState, any_expanded: bool, actions: &ActionQueue) -> Node {
    let s = &state.snapshot;
    let max_disk = s.disks.iter().fold(0.0_f32, |m, d| m.max(d.active_time_pct));
    let max_gpu = s.gpus.iter().fold(0.0_f32, |m, g| m.max(g.utilization_pct));
    let total_net_bps: f64 = s.networks.iter().map(|n| n.rx_bps + n.tx_bps).sum();
    let cap_bps: f64 = s
        .networks
        .iter()
        .map(|n| n.link_speed_mbps.map_or(0.0, |m| f64::from(m) * 1_000_000.0))
        .sum();
    let net_pct = if cap_bps > 0.0 {
        ((total_net_bps / cap_bps) * 100.0).min(100.0)
    } else {
        0.0
    };

    let mut name_col = div("flex flex-col flex-1 min-w-0 px-2.5 pb-1.5 pt-1 justify-end").child(
        div("flex flex-row justify-center pb-0.5").child(
            button_box("flex items-center justify-center rounded px-2.5 py-0.5 text-(--wtm-muted) hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink) cursor-pointer")
                .label("Toggle all groups")
                .on_click({
                    let q = actions.clone();
                    move |_| q.push(UiAction::ToggleAllGroups)
                })
                .child(icon(if any_expanded { ri::ARROW_UP_S } else { ri::ARROW_DOWN_S }, "text-[13px] leading-none")),
        ),
    );
    let mut name_btn = button_box("flex flex-row items-center gap-1 text-left text-[12px] font-medium text-(--wtm-muted) hover:text-(--wtm-ink) cursor-pointer")
        .on_click({
            let q = actions.clone();
            move |_| q.push(UiAction::ToggleSort(SortCol::Name))
        })
        .child(span("Name", "whitespace-nowrap"));
    if state.sort_col == SortCol::Name {
        name_btn = name_btn.child(icon(
            if state.sort_asc { ri::ARROW_UP_S } else { ri::ARROW_DOWN_S },
            "text-[12px] leading-none text-(--wtm-accent)",
        ));
    }
    name_col = name_col.child(name_btn);

    let mut row = div("sticky top-0 z-10 flex flex-row h-13 shrink-0 items-end border-b border-(--wtm-border-subtle) bg-(--wtm-surface)")
        .child(name_col)
        .child(div("flex flex-row w-18 shrink-0 justify-center px-2 pb-2 text-[11.5px] font-medium text-(--wtm-muted)").child(span("Status", "whitespace-nowrap")));

    if state.show_core_strip {
        row = row.child(div("flex flex-row w-12 shrink-0 justify-center px-1.5 pb-2 text-[11.5px] font-medium text-(--wtm-muted)").child(span("Core", "whitespace-nowrap")));
    }

    row.child(metric_head(&format_pct(s.cpu.utilization_pct, 0), "CPU", "w-16", state, SortCol::Cpu, actions))
        .child(metric_head(&format_pct(s.memory.utilization_pct, 0), "Memory", "w-20", state, SortCol::Memory, actions))
        .child(metric_head(&format!("{max_disk:.0}%"), "Disk", "w-20", state, SortCol::Disk, actions))
        .child(
            div("flex flex-col w-20 shrink-0 items-end px-2 pb-1.5 text-right")
                .child(span(format!("{net_pct:.0}%"), "wtm-num whitespace-nowrap text-[14.5px] font-semibold text-(--wtm-ink)"))
                .child(span("Network", "whitespace-nowrap text-[11px] text-(--wtm-muted)")),
        )
        .child(metric_head(&format!("{max_gpu:.0}%"), "GPU", "w-16", state, SortCol::Gpu, actions))
        .child(div("flex flex-row w-44 shrink-0 items-end px-2.5 pb-2 text-[11.5px] font-medium text-(--wtm-muted)").child(span("GPU engine", "truncate whitespace-nowrap")))
}

fn metric_head(total: &str, label: &str, width_cls: &str, state: &TaskMgrState, col: SortCol, actions: &ActionQueue) -> Node {
    let mut lbl_row = div("flex flex-row items-center justify-end gap-0.5 text-[11px] text-(--wtm-muted)")
        .child(span(label, "whitespace-nowrap"));
    if state.sort_col == col {
        lbl_row = lbl_row.child(icon(
            if state.sort_asc { ri::ARROW_UP_S } else { ri::ARROW_DOWN_S },
            "text-[11px] leading-none text-(--wtm-accent)",
        ));
    }
    button_box(&format!(
        "flex flex-col {width_cls} shrink-0 items-end rounded-lg px-2 py-1 text-right hover:bg-(--wtm-card-hover) cursor-pointer"
    ))
    .on_click({
        let q = actions.clone();
        move |_| q.push(UiAction::ToggleSort(col))
    })
    .child(span(total, "wtm-num whitespace-nowrap text-[14.5px] font-semibold text-(--wtm-ink)"))
    .child(lbl_row)
}
