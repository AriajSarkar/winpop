//! Status footer, notification banner, and `View` options dropdown menu.

use rsswind::prelude::*;
use rsswind::tw::{button_box, footer, icon};

use crate::actions::{ActionQueue, UiAction};
use crate::format::{format_bytes, format_pct};
use crate::icons::ri;
use crate::state::{GridDensity, NavTab, TaskMgrState, ThemeMode};

pub fn build_banner(state: &TaskMgrState, actions: &ActionQueue) -> Option<Node> {
    let (msg, border_cls, text_cls) = if let Some(err) = &state.error {
        (err.as_str(), "border-(--wtm-danger)", "text-(--wtm-danger)")
    } else if let Some(notice) = &state.notice {
        (notice.as_str(), "border-(--wtm-accent)", "text-(--wtm-ink)")
    } else {
        return None;
    };
    Some(
        div(&format!(
            "mx-4 mt-2 flex flex-row shrink-0 items-center justify-between gap-3 rounded-lg border {border_cls} bg-(--wtm-card) px-3 py-1.5 text-[12px] {text_cls}"
        ))
        .child(span(msg, "truncate"))
        .child(
            button(
                "Dismiss",
                "shrink-0 text-[11px] text-(--wtm-muted) hover:text-(--wtm-ink) cursor-pointer",
            )
            .on_click({
                let q = actions.clone();
                move |_| q.push(UiAction::DismissBanner)
            }),
        ),
    )
}

pub fn build_status_footer(state: &TaskMgrState) -> Node {
    let s = &state.snapshot;
    let u = state.unit_mode;
    let right_text = if state.paused {
        "Paused".to_owned()
    } else {
        #[allow(clippy::cast_precision_loss)]
        let secs = state.refresh_ms as f64 / 1000.0;
        format!(
            "Sampling: {secs:.1}s · {} · {}",
            u.footer_label(),
            state.theme.data_attr()
        )
    };

    footer("flex flex-row h-7 shrink-0 items-center justify-between gap-3 border-t border-(--wtm-border-subtle) bg-(--wtm-mica) px-3.5 py-1 text-[11px] text-(--wtm-muted)")
        .child(
            div("wtm-num flex flex-row min-w-0 items-center gap-3 overflow-hidden whitespace-nowrap")
                .child(span(format!("Processes: {}", s.cpu.processes_count), "shrink-0 whitespace-nowrap"))
                .child(span(format!("CPU: {}", format_pct(s.cpu.utilization_pct, 0)), "shrink-0 whitespace-nowrap"))
                .child(span(
                    format!("Memory: {} / {}", format_bytes(s.memory.in_use_bytes, u), format_bytes(s.memory.total_bytes, u)),
                    "shrink-0 whitespace-nowrap",
                ))
                .child(span(
                    format!("Commit: {} / {}", format_bytes(s.memory.committed_bytes, u), format_bytes(s.memory.commit_limit_bytes, u)),
                    "shrink-0 whitespace-nowrap",
                )),
        )
        .child(span(right_text, "shrink-0 whitespace-nowrap text-(--wtm-faint)"))
}

pub fn build_view_menu(state: &TaskMgrState, actions: &ActionQueue) -> Node {
    let mut panel = div("absolute right-4 top-12 z-50 flex flex-col w-56 rounded-xl border border-(--wtm-border) bg-(--wtm-card) p-1.5 shadow-xl");
    if state.tab == NavTab::Processes {
        panel = panel
            .child(menu_row(
                ri::NODE_TREE,
                "Expand all groups",
                false,
                actions,
                UiAction::ExpandAllGroups,
            ))
            .child(menu_row(
                ri::CONTRACT_UP_DOWN,
                "Collapse all groups",
                false,
                actions,
                UiAction::CollapseAllGroups,
            ))
            .child(div("my-1 border-t border-(--wtm-border-subtle)"));
    }
    panel = panel.child(span(
        "Grid scaling",
        "px-2.5 pb-1 pt-0.5 text-[10.5px] font-medium text-(--wtm-faint)",
    ));
    for d in [GridDensity::Compact, GridDensity::Normal, GridDensity::Comfortable] {
        panel = panel.child(menu_row(
            ri::LAYOUT_ROW,
            d.label(),
            state.grid_density == d,
            actions,
            UiAction::SetGridDensity(d),
        ));
    }
    panel = panel.child(div("my-1 border-t border-(--wtm-border-subtle)"));
    for (ms, label) in [
        (500_u64, "Update: High (0.5s)"),
        (1000_u64, "Update: Normal (1s)"),
        (2000_u64, "Update: Low (2s)"),
    ] {
        panel = panel.child(menu_row(
            ri::SPEED_MINI,
            label,
            !state.paused && state.refresh_ms == ms,
            actions,
            UiAction::SetRefreshMs(ms),
        ));
    }
    panel = panel
        .child(menu_row(
            ri::PAUSE,
            if state.paused {
                "Resume live updates"
            } else {
                "Pause updates"
            },
            state.paused,
            actions,
            UiAction::TogglePaused,
        ))
        .child(div("my-1 border-t border-(--wtm-border-subtle)"))
        .child(menu_row(
            ri::PALETTE,
            if state.theme == ThemeMode::Dark {
                "Theme: Light preset"
            } else {
                "Theme: Dark preset"
            },
            false,
            actions,
            UiAction::CycleTheme,
        ));
    panel
}

fn menu_row(glyph: &str, label: &str, checked: bool, actions: &ActionQueue, action: UiAction) -> Node {
    let icon_glyph = if checked { ri::CHECK } else { glyph };
    let icon_color = if checked {
        "text-(--wtm-accent)"
    } else {
        "text-(--wtm-muted)"
    };
    button_box("flex flex-row w-full items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-left text-[12px] text-(--wtm-ink) hover:bg-(--wtm-card-hover) cursor-pointer")
        .on_click({
            let q = actions.clone();
            move |_| q.push(action.clone())
        })
        .child(icon(icon_glyph, &format!("w-4 shrink-0 text-center text-[13px] leading-none {icon_color}")))
        .child(span(label, "truncate whitespace-nowrap"))
}
