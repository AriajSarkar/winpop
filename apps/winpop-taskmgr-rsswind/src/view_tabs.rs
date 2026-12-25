//! Secondary Task Manager views: Details, App history, Users, Startup, Services, and Settings.

use rsswind::prelude::*;
use rsswind::tw::{button_box, icon};
use winpop_telemetry::ProcessCategory;
use winpop_telemetry::desktop_apps::DesktopAppIndex;

use crate::actions::{ActionQueue, UiAction};
use crate::format::{UnitMode, format_bytes, format_cpu_duration, format_disk_rate, format_win_pct};
use crate::icons::{IconCache, ri};
use crate::state::{DetailSort, GridDensity, SelectedKind, TaskMgrState, ThemeMode};
use crate::view_process_rows::{heat_cell, row_icon};

pub fn build_details_view(state: &TaskMgrState, apps: &DesktopAppIndex, icons: &mut IconCache, actions: &ActionQueue) -> Node {
    let items = state.filtered_details();
    let total_mem = state.snapshot.memory.total_bytes.max(1);
    let head = div("sticky top-0 z-10 flex flex-row h-9 shrink-0 items-center border-b border-(--wtm-border-subtle) bg-(--wtm-surface) text-[12px] font-medium text-(--wtm-muted)")
        .child(detail_th("Name", "flex-1 min-w-0", DetailSort::Name, state, actions))
        .child(detail_th("PID", "w-16 justify-end", DetailSort::Pid, state, actions))
        .child(div("flex flex-row w-22 shrink-0 px-2").child(span("Status", "whitespace-nowrap")))
        .child(div("flex flex-row w-20 shrink-0 px-2").child(span("User", "whitespace-nowrap")))
        .child(detail_th("CPU", "w-16 justify-end", DetailSort::Cpu, state, actions))
        .child(detail_th("Memory", "w-24 justify-end", DetailSort::Memory, state, actions))
        .child(detail_th("Threads", "w-16 justify-end", DetailSort::Threads, state, actions))
        .child(detail_th("Handles", "w-16 justify-end", DetailSort::Handles, state, actions))
        .child(div("flex flex-row w-20 shrink-0 px-2").child(span("CPU time", "whitespace-nowrap")));

    let mut body = scroll_view("wtm-scroll flex flex-col flex-1 min-h-0 overflow-y-scroll")
        .id("wtm-details-scroll");
    let (row_h, _) = state.grid_density.row_heights();
    let (top, start, end, bottom) = crate::view_processes::slice_uniform_window(
        items.len(),
        row_h,
        state.details_scroll_y,
        state.list_viewport_h,
    );
    if top > 0.0 {
        body = body.child(div("shrink-0").style_inline(format!("height: {top:.1}px")));
    }
    for p in items.into_iter().skip(start).take(end.saturating_sub(start)) {
        let sel = state.selected.as_ref().is_some_and(|s| s.kind == SelectedKind::Process && s.pids.first() == Some(&p.pid));
        let bg = if sel { "bg-(--wtm-selected)" } else { "hover:bg-(--wtm-card-hover)" };
        let st_lbl = if p.efficiency_mode { "Efficiency" } else if p.state == "R" { "Running" } else { "Sleeping" };
        let st_col = if p.efficiency_mode || p.state == "R" { "text-(--wtm-success)" } else { "text-(--wtm-faint)" };
        let psel = p.clone();
        let q = actions.clone();
        #[allow(clippy::cast_precision_loss)]
        let mem_ratio = p.memory_bytes as f64 / total_mem as f64;
        body = body.child(
            div(&format!("wtm-grid-row flex flex-row shrink-0 items-center {bg} cursor-pointer"))
                .id(format!("det-{}", p.pid))
                .on_click(move |_| q.push(UiAction::SelectProcess(psel.clone())))
                .child(div("flex flex-row flex-1 min-w-0 items-center gap-2 px-2.5").child(row_icon(&p.name, &p.name, p.category, apps, icons)).child(span(&p.name, "truncate whitespace-nowrap text-(--wtm-ink)")))
                .child(div("wtm-num flex flex-row w-16 shrink-0 justify-end px-2 text-(--wtm-muted)").child(span(p.pid.to_string(), "whitespace-nowrap")))
                .child(div(&format!("flex flex-row w-22 shrink-0 px-2 text-[11.5px] {st_col}")).child(span(st_lbl, "whitespace-nowrap")))
                .child(div("flex flex-row w-20 shrink-0 px-2 text-(--wtm-muted)").child(span(&p.user, "truncate whitespace-nowrap")))
                .child(heat_cell(f64::from(p.cpu_pct) / 100.0, format_win_pct(p.cpu_pct), "w-16"))
                .child(heat_cell(mem_ratio, format_bytes(p.memory_bytes, state.unit_mode), "w-24"))
                .child(div("wtm-num flex flex-row w-16 shrink-0 justify-end border-l border-(--wtm-border-subtle) px-2 text-(--wtm-muted)").child(span(p.threads.to_string(), "whitespace-nowrap")))
                .child(div("wtm-num flex flex-row w-16 shrink-0 justify-end border-l border-(--wtm-border-subtle) px-2 text-(--wtm-muted)").child(span(p.handles.to_string(), "whitespace-nowrap")))
                .child(div("wtm-num flex flex-row w-20 shrink-0 px-2 border-l border-(--wtm-border-subtle) text-(--wtm-muted)").child(span(format_cpu_duration(p.cpu_time_secs), "whitespace-nowrap"))),
        );
    }
    if bottom > 0.0 {
        body = body.child(div("shrink-0").style_inline(format!("height: {bottom:.1}px")));
    }
    div("flex flex-col flex-1 min-h-0 min-w-0").child(head).child(body)
}

fn detail_th(label: &str, cls: &str, col: DetailSort, state: &TaskMgrState, actions: &ActionQueue) -> Node {
    let q = actions.clone();
    let mut btn = button_box(&format!("flex flex-row shrink-0 items-center gap-1 px-2 hover:text-(--wtm-ink) cursor-pointer {cls}"))
        .on_click(move |_| q.push(UiAction::ToggleDetailSort(col)))
        .child(span(label, "whitespace-nowrap"));
    if state.detail_sort == col {
        btn = btn.child(icon(if state.detail_asc { ri::ARROW_UP_S } else { ri::ARROW_DOWN_S }, "text-[11px] leading-none text-(--wtm-accent)"));
    }
    btn
}

pub fn build_app_history_view(state: &TaskMgrState, apps: &DesktopAppIndex, icons: &mut IconCache) -> Node {
    let mut body = scroll_view("wtm-scroll flex flex-col flex-1 min-h-0 overflow-y-scroll")
        .child(div("border-b border-(--wtm-border-subtle) px-4 py-2 text-[12px] text-(--wtm-muted)").child(span("Cumulative resource usage observed for active desktop apps during this session.", "whitespace-nowrap")));
    for r in state.filtered_app_history() {
        body = body.child(
            div("wtm-grid-row flex flex-row shrink-0 items-center hover:bg-(--wtm-card-hover)")
                .child(div("flex flex-row flex-1 min-w-0 items-center gap-2 px-4").child(row_icon(&r.name, &r.name, ProcessCategory::App, apps, icons)).child(span(&r.name, "truncate font-medium text-(--wtm-ink)")))
                .child(heat_cell(0.0, format_cpu_duration(r.cpu_time_secs), "w-24"))
                .child(heat_cell(0.0, format_bytes(r.peak_memory_bytes, state.unit_mode), "w-28"))
                .child(heat_cell(0.0, format_bytes(r.disk_total_bytes, state.unit_mode), "w-28")),
        );
    }
    body
}

pub fn build_users_view(state: &TaskMgrState) -> Node {
    let mut body = scroll_view("wtm-scroll flex flex-col flex-1 min-h-0 overflow-y-scroll");
    for u in state.filtered_users() {
        body = body.child(
            div("wtm-grid-row flex flex-row shrink-0 items-center hover:bg-(--wtm-card-hover)")
                .child(div("flex flex-row flex-1 min-w-0 items-center gap-2 px-4").child(icon(ri::USER_3, "text-(--wtm-accent) leading-none")).child(span(&u.user, "font-medium text-(--wtm-ink)")))
                .child(div("flex flex-row w-24 shrink-0 px-4 text-(--wtm-success)").child(span(&u.state, "whitespace-nowrap")))
                .child(div("wtm-num flex flex-row w-24 shrink-0 justify-end px-4 text-(--wtm-muted)").child(span(u.process_count.to_string(), "whitespace-nowrap")))
                .child(heat_cell(f64::from(u.cpu_pct) / 100.0, format_win_pct(u.cpu_pct), "w-20"))
                .child(heat_cell(0.0, format_bytes(u.memory_bytes, state.unit_mode), "w-28"))
                .child(heat_cell(0.0, format_disk_rate(u.disk_bytes_per_sec), "w-24")),
        );
    }
    body
}

pub fn build_startup_view(state: &TaskMgrState, actions: &ActionQueue) -> Node {
    let mut body = scroll_view("wtm-scroll flex flex-col flex-1 min-h-0 overflow-y-scroll");
    for e in state.filtered_startup() {
        let id = e.id.clone();
        let next = !e.enabled;
        let q = actions.clone();
        body = body.child(
            div("wtm-grid-row flex flex-row shrink-0 items-center justify-between px-4 gap-3 hover:bg-(--wtm-card-hover)")
                .child(span(&e.name, "flex-1 min-w-0 truncate font-medium text-(--wtm-ink)"))
                .child(span(&e.scope, "w-20 shrink-0 text-[11px] text-(--wtm-muted)"))
                .child(span(if e.enabled { "Enabled" } else { "Disabled" }, if e.enabled { "w-20 shrink-0 text-(--wtm-success)" } else { "w-20 shrink-0 text-(--wtm-faint)" }))
                .child(
                    button(if e.enabled { "Disable" } else { "Enable" }, "h-7 shrink-0 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-2.5 text-[11.5px] text-(--wtm-ink) hover:bg-(--wtm-card-hover) cursor-pointer")
                        .on_click(move |_| q.push(UiAction::ToggleStartup { id: id.clone(), enabled: next })),
                ),
        );
    }
    body
}

pub fn build_services_view(state: &TaskMgrState, actions: &ActionQueue) -> Node {
    let items = state.filtered_services();
    let (row_h, _) = state.grid_density.row_heights();
    let (top, start, end, bottom) = crate::view_processes::slice_uniform_window(
        items.len(),
        row_h,
        state.services_scroll_y,
        state.list_viewport_h,
    );
    let mut body = scroll_view("wtm-scroll flex flex-col flex-1 min-h-0 overflow-y-scroll")
        .id("wtm-services-scroll");
    if top > 0.0 {
        body = body.child(div("shrink-0").style_inline(format!("height: {top:.1}px")));
    }
    for s in items.into_iter().skip(start).take(end.saturating_sub(start)) {
        let running = s.active_state == "active";
        let unit = s.unit.clone();
        let scope = s.scope.clone();
        let q = actions.clone();
        body = body.child(
            div("wtm-grid-row flex flex-row shrink-0 items-center px-4 gap-3 hover:bg-(--wtm-card-hover)")
                .id(format!("svc-{}-{}", s.scope, s.unit))
                .child(span(&s.unit, "flex-1 min-w-0 truncate font-medium text-(--wtm-ink)"))
                .child(span(&s.scope, "w-18 shrink-0 text-[11px] text-(--wtm-muted)"))
                .child(span(if running { "Running".to_owned() } else { format!("{} ({})", s.active_state, s.sub_state) }, if running { "w-32 shrink-0 truncate text-(--wtm-success)" } else { "w-32 shrink-0 truncate text-(--wtm-faint)" }))
                .child(
                    button(if running { "Restart" } else { "Start" }, "h-7 shrink-0 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-2.5 text-[11.5px] text-(--wtm-ink) hover:bg-(--wtm-card-hover) cursor-pointer")
                        .on_click(move |_| q.push(UiAction::ControlService { unit: unit.clone(), scope: scope.clone(), action: if running { "restart" } else { "start" } })),
                ),
        );
    }
    if bottom > 0.0 {
        body = body.child(div("shrink-0").style_inline(format!("height: {bottom:.1}px")));
    }
    body
}

pub fn build_settings_view(state: &TaskMgrState, actions: &ActionQueue) -> Node {
    let theme_seg = seg_row(&[("Dark", state.theme == ThemeMode::Dark, UiAction::SetTheme(ThemeMode::Dark)), ("Light", state.theme == ThemeMode::Light, UiAction::SetTheme(ThemeMode::Light))], actions);
    let density_seg = seg_row(&[("Compact", state.grid_density == GridDensity::Compact, UiAction::SetGridDensity(GridDensity::Compact)), ("Normal", state.grid_density == GridDensity::Normal, UiAction::SetGridDensity(GridDensity::Normal)), ("Large", state.grid_density == GridDensity::Comfortable, UiAction::SetGridDensity(GridDensity::Comfortable))], actions);
    let unit_seg = seg_row(&[("Win11 GiB", state.unit_mode == UnitMode::Binary, UiAction::SetUnitMode(UnitMode::Binary)), ("Linux SI GB", state.unit_mode == UnitMode::Decimal, UiAction::SetUnitMode(UnitMode::Decimal))], actions);
    let speed_seg = seg_row(&[("0.5s", !state.paused && state.refresh_ms == 500, UiAction::SetRefreshMs(500)), ("1s", !state.paused && state.refresh_ms == 1000, UiAction::SetRefreshMs(1000)), ("2s", !state.paused && state.refresh_ms == 2000, UiAction::SetRefreshMs(2000)), ("Paused", state.paused, UiAction::TogglePaused)], actions);
    let confirm_btn = button(if state.confirm_end_task { "ON" } else { "OFF" }, "h-8 shrink-0 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-4 text-[12px] font-medium text-(--wtm-ink) hover:bg-(--wtm-card-hover) cursor-pointer")
        .on_click({ let q = actions.clone(); move |_| q.push(UiAction::ToggleConfirmEndTask) });

    scroll_view("wtm-scroll flex flex-col flex-1 min-h-0 overflow-y-scroll px-6 py-5").child(
        div("flex flex-col gap-3 max-w-205")
            .child(setting_card(ri::PALETTE, "App theme", "Windows 11 Dark / Light palette from real index.css", theme_seg))
            .child(setting_card(ri::LAYOUT_ROW, "Grid table scaling", "Row height, padding, and text size via data-grid tokens", density_seg))
            .child(setting_card(ri::SCALES_3, "Memory & storage units", "Binary GiB labeled as GB vs SI decimal GB", unit_seg))
            .child(setting_card(ri::SPEED_UP, "Telemetry update speed", "Kernel /proc and GPU polling cadence", speed_seg))
            .child(setting_card(ri::SHIELD_CHECK, "Confirm before ending tasks", "Show dialog before sending SIGTERM / SIGKILL", confirm_btn)),
    )
}

fn setting_card(glyph: &str, title: &str, desc: &str, control: Node) -> Node {
    div("flex flex-row items-center justify-between gap-4 rounded-xl border border-(--wtm-border) bg-(--wtm-card) px-4 py-3.5")
        .child(
            div("flex flex-row items-center gap-3.5 min-w-0")
                .child(div("flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-(--wtm-border-subtle) bg-(--wtm-surface) text-(--wtm-accent)").child(icon(glyph, "text-[16px] leading-none")))
                .child(div("flex flex-col min-w-0").child(span(title, "text-[13.5px] font-medium text-(--wtm-ink)")).child(span(desc, "truncate text-[11.5px] text-(--wtm-muted)"))),
        )
        .child(control)
}

fn seg_row(opts: &[(&str, bool, UiAction)], actions: &ActionQueue) -> Node {
    let mut row = div("flex flex-row items-center gap-0.5 shrink-0 rounded-lg border border-(--wtm-border) bg-(--wtm-mica) p-0.5");
    for (label, active, action) in opts {
        let act = action.clone();
        let q = actions.clone();
        let cls = if *active {
            "rounded-md bg-(--wtm-accent) px-3 py-1 text-[12px] font-medium text-white cursor-pointer whitespace-nowrap"
        } else {
            "rounded-md px-3 py-1 text-[12px] font-medium text-(--wtm-muted) hover:text-(--wtm-ink) cursor-pointer whitespace-nowrap"
        };
        row = row.child(button(*label, cls).on_click(move |_| q.push(act.clone())));
    }
    row
}
