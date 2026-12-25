//! Process group/child rows, heat cells, and icon helper for the `Processes` view.

use rsswind::prelude::*;
use rsswind::tw::{button_box, icon, img};
use winpop_telemetry::desktop_apps::DesktopAppIndex;
use winpop_telemetry::{AppGroup, ProcessCategory, ProcessEntry};

use crate::actions::{ActionQueue, UiAction};
use crate::format::{UnitMode, format_bytes, format_disk_rate, format_win_pct, heat_bg_class};
use crate::icons::{IconCache, fallback_row_glyph, ri};
use crate::state::{SelectedKind, SelectedTarget};

#[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools)]
pub fn build_group_row(
    g: &AppGroup,
    has_multiple: bool,
    is_open: bool,
    is_selected: bool,
    show_core: bool,
    total_mem: u64,
    disk_denom: f64,
    unit_mode: UnitMode,
    apps: &DesktopAppIndex,
    icons: &mut IconCache,
    actions: &ActionQueue,
) -> Node {
    let bg = if is_selected {
        "bg-(--wtm-selected)"
    } else {
        "hover:bg-(--wtm-card-hover)"
    };
    let chevron = if has_multiple {
        let key = g.key.clone();
        let q = actions.clone();
        button_box("flex h-5 w-5 shrink-0 items-center justify-center rounded text-(--wtm-muted) hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink) cursor-pointer")
            .on_click(move |_| q.push(UiAction::ToggleGroup(key.clone())))
            .child(icon(
                if is_open { ri::ARROW_DOWN_S } else { ri::ARROW_RIGHT_S },
                "text-[13px] leading-none",
            ))
    } else {
        div("w-5 shrink-0")
    };

    let mut name_cell = div("flex flex-row flex-1 min-w-0 items-center gap-2 px-2.5")
        .child(chevron)
        .child(row_icon(&g.name, &g.name, g.category, apps, icons))
        .child(span(&g.name, "truncate whitespace-nowrap font-medium text-(--wtm-ink)"));
    if has_multiple {
        name_cell = name_cell.child(span(
            format!("({})", g.process_count),
            "shrink-0 whitespace-nowrap text-[11px] text-(--wtm-faint)",
        ));
    }

    let status_cell = div("flex flex-row w-18 shrink-0 items-center justify-center px-2").child(
        if g.efficiency_mode {
            div("flex flex-row items-center gap-1 rounded bg-(--wtm-selected) px-1.5 py-0.5 text-[10.5px] font-medium text-(--wtm-success)")
                .child(icon(ri::LEAF_FILL, "text-[11px] leading-none"))
                .child(span("ON", "whitespace-nowrap"))
        } else {
            div("")
        },
    );

    let grp_sel = g.clone();
    let grp_key = g.key.clone();
    let target = SelectedTarget {
        kind: SelectedKind::Group,
        key: g.key.clone(),
        name: g.name.clone(),
        pids: g.pids.clone(),
        efficiency_mode: g.efficiency_mode,
    };
    let q1 = actions.clone();
    let q2 = actions.clone();
    let q3 = actions.clone();
    let mut row = div(&format!("wtm-grid-row flex flex-row shrink-0 items-center {bg} cursor-pointer"))
        .id(format!("row-{}", g.key))
        .on_click(move |_| q1.push(UiAction::SelectGroup(grp_sel.clone())))
        .on_double_click(move |_| {
            if has_multiple {
                q2.push(UiAction::ToggleGroup(grp_key.clone()));
            }
        })
        .on_right_click(move |_| q3.push(UiAction::OpenContextMenu(target.clone())))
        .child(name_cell)
        .child(status_cell);
    if show_core {
        let lbl = g.cpu_core.map_or_else(|| "—".to_owned(), |c| format!("C{c}"));
        row = row.child(
            div("wtm-num flex flex-row w-12 h-full shrink-0 items-center justify-center border-l border-(--wtm-border-subtle) text-[11px] text-(--wtm-muted)")
                .child(span(lbl, "whitespace-nowrap")),
        );
    }
    #[allow(clippy::cast_precision_loss)]
    let mem_ratio = g.memory_bytes as f64 / total_mem as f64;
    row.child(heat_cell(f64::from(g.cpu_pct) / 100.0, format_win_pct(g.cpu_pct), "w-16"))
        .child(heat_cell(mem_ratio, format_bytes(g.memory_bytes, unit_mode), "w-20"))
        .child(heat_cell(
            g.disk_bytes_per_sec / disk_denom,
            format_disk_rate(g.disk_bytes_per_sec),
            "w-20",
        ))
        .child(heat_cell(0.0, "0 Mbps".to_owned(), "w-20"))
        .child(heat_cell(f64::from(g.gpu_pct) / 100.0, format_win_pct(g.gpu_pct), "w-16"))
        .child(
            div("flex flex-row w-44 shrink-0 items-center px-2.5 text-[11px] text-(--wtm-muted)")
                .child(span(g.gpu_engine.as_deref().unwrap_or(""), "truncate whitespace-nowrap")),
        )
}

#[allow(clippy::too_many_arguments)]
pub fn build_child_row(
    p: &ProcessEntry,
    is_selected: bool,
    show_core: bool,
    total_mem: u64,
    disk_denom: f64,
    unit_mode: UnitMode,
    apps: &DesktopAppIndex,
    icons: &mut IconCache,
    actions: &ActionQueue,
) -> Node {
    let bg = if is_selected {
        "bg-(--wtm-selected)"
    } else {
        "bg-(--wtm-row-alt) hover:bg-(--wtm-card-hover)"
    };
    let name_cell = div("flex flex-row flex-1 min-w-0 items-center pl-9 pr-2.5 h-full").child(
        div("flex flex-row flex-1 min-w-0 items-center gap-2 border-l border-(--wtm-border-subtle) pl-2 h-full")
            .child(row_icon(&p.display_name, &p.name, p.category, apps, icons))
            .child(span(&p.name, "truncate whitespace-nowrap text-(--wtm-ink)"))
            .child(span(format!("({})", p.pid), "wtm-num shrink-0 whitespace-nowrap text-(--wtm-faint)")),
    );
    let status_cell = div("flex flex-row w-18 shrink-0 items-center justify-center px-2").child(
        if p.efficiency_mode {
            icon(ri::LEAF_FILL, "text-[12px] leading-none text-(--wtm-success)")
        } else {
            div("")
        },
    );
    let psel = p.clone();
    let q = actions.clone();
    let mut row = div(&format!("wtm-grid-subrow flex flex-row shrink-0 items-center {bg} cursor-pointer"))
        .id(format!("proc-{}", p.pid))
        .on_click(move |_| q.push(UiAction::SelectProcess(psel.clone())))
        .child(name_cell)
        .child(status_cell);
    if show_core {
        let lbl = p.cpu_core.map_or_else(|| "—".to_owned(), |c| format!("C{c}"));
        row = row.child(
            div("wtm-num flex flex-row w-12 h-full shrink-0 items-center justify-center border-l border-(--wtm-border-subtle) text-[11px] text-(--wtm-muted)")
                .child(span(lbl, "whitespace-nowrap")),
        );
    }
    #[allow(clippy::cast_precision_loss)]
    let mem_ratio = p.memory_bytes as f64 / total_mem as f64;
    row.child(heat_cell(f64::from(p.cpu_pct) / 100.0, format_win_pct(p.cpu_pct), "w-16"))
        .child(heat_cell(mem_ratio, format_bytes(p.memory_bytes, unit_mode), "w-20"))
        .child(heat_cell(
            p.disk_bytes_per_sec / disk_denom,
            format_disk_rate(p.disk_bytes_per_sec),
            "w-20",
        ))
        .child(heat_cell(0.0, "0 Mbps".to_owned(), "w-20"))
        .child(heat_cell(f64::from(p.gpu_pct) / 100.0, format_win_pct(p.gpu_pct), "w-16"))
        .child(
            div("flex flex-row w-44 shrink-0 items-center px-2.5 text-[11px] text-(--wtm-muted)")
                .child(span(p.gpu_engine.as_deref().unwrap_or(""), "truncate whitespace-nowrap")),
        )
}

pub fn heat_cell(ratio: f64, value: String, width_cls: &str) -> Node {
    let heat = heat_bg_class(ratio);
    div(&format!(
        "wtm-num flex flex-row {width_cls} h-full shrink-0 items-center justify-end whitespace-nowrap border-l border-(--wtm-border-subtle) px-2.5 text-right font-medium text-(--wtm-ink) {heat}"
    ))
    .child(span(value, "whitespace-nowrap"))
}

pub fn row_icon(
    display_name: &str,
    bin_name: &str,
    category: ProcessCategory,
    apps: &DesktopAppIndex,
    icons: &mut IconCache,
) -> Node {
    if let Some(decoded) = icons.resolve_icon(apps, display_name, bin_name) {
        return img(decoded, "h-4 w-4 shrink-0 rounded-xs object-contain");
    }
    let (glyph, color_cls) = fallback_row_glyph(display_name, category);
    icon(glyph, &format!("shrink-0 text-[15px] leading-none {color_cls}"))
}
