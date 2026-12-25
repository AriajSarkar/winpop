//! Task Manager chrome: title bar, collapsible nav rail, and top action toolbar.

use rsswind::prelude::*;
use rsswind::tw::{aside, button_box, h1, header, icon, img, nav};
use rsswind::ui::{KeyCode, WindowAction};

use crate::actions::{ActionQueue, UiAction};
use crate::icons::{IconCache, ri};
use crate::state::{NavTab, TaskMgrState};
pub use crate::view_footer_menu::{build_banner, build_status_footer, build_view_menu};

const NAV_ITEMS: [(NavTab, &str, &str); 7] = [
    (NavTab::Processes, "Processes", ri::LAYOUT_GRID),
    (NavTab::Performance, "Performance", ri::PULSE),
    (NavTab::AppHistory, "App history", ri::HISTORY),
    (NavTab::Startup, "Startup apps", ri::SPEED_UP),
    (NavTab::Users, "Users", ri::GROUP),
    (NavTab::Details, "Details", ri::LIST_UNORDERED),
    (NavTab::Services, "Services", ri::SETTINGS_4),
];

pub fn build_title_bar(state: &TaskMgrState, icons: &IconCache, actions: &ActionQueue) -> Node {
    let brand = icons.brand_icon().map_or_else(
        || div("h-5 w-5 shrink-0 rounded-md bg-(--wtm-accent)"),
        |i| img(i, "h-5 w-5 shrink-0 object-contain"),
    );

    let left = div("flex flex-row items-center gap-2 shrink-0")
        .child(
            button_box("flex h-8 w-8 items-center justify-center rounded-lg text-(--wtm-muted) hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink) cursor-pointer")
                .label("Toggle navigation")
                .on_click({
                    let q = actions.clone();
                    move |_| q.push(UiAction::ToggleRail)
                })
                .child(icon(ri::MENU, "text-[15px] leading-none")),
        )
        .child(
            div("flex flex-row items-center gap-2 pl-0.5 shrink-0")
                .window_action(WindowAction::DragWindow)
                .child(brand)
                .child(span(
                    "Task Manager",
                    "select-none whitespace-nowrap text-[13px] font-medium text-(--wtm-ink)",
                )),
        );

    let q_search = actions.clone();
    let q_key = actions.clone();
    let search_input = input("h-full min-w-0 flex-1 bg-transparent text-[13px] text-(--wtm-ink) focus:outline-none")
        .id("wtm-search-input")
        .value(&state.search)
        .placeholder("Search apps, processes, or PID")
        .on_input(move |val| q_search.push(UiAction::SetSearch(val.to_owned())))
        .on_key(move |ev| {
            if ev.key == KeyCode::Escape {
                q_key.push(UiAction::ClearSearch);
                true
            } else {
                false
            }
        });

    let right_hint = if state.search.is_empty() {
        span("Ctrl+F", "shrink-0 whitespace-nowrap text-[10.5px] text-(--wtm-faint)")
    } else {
        button_box("flex h-5 w-5 shrink-0 items-center justify-center rounded text-(--wtm-muted) hover:text-(--wtm-ink) cursor-pointer")
            .label("Clear search")
            .on_click({
                let q = actions.clone();
                move |_| q.push(UiAction::ClearSearch)
            })
            .child(icon(ri::CLOSE, "text-[13px] leading-none"))
    };

    let search_box = div("flex flex-row items-center gap-2 h-8 w-100 max-w-[44vw] rounded-lg border border-(--wtm-border) bg-(--wtm-surface) px-3")
        .child(icon(ri::SEARCH, "shrink-0 text-[13.5px] leading-none text-(--wtm-faint)"))
        .child(search_input)
        .child(right_hint);

    let win_btns = div("flex flex-row items-center gap-0.5 shrink-0")
        .child(win_btn(ri::SUBTRACT, "Minimize", "text-[14px]", WindowAction::Minimize, "hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink)"))
        .child(win_btn(ri::CHECKBOX_BLANK, "Maximize or restore", "text-[11px]", WindowAction::ToggleMaximize, "hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink)"))
        .child(win_btn(ri::CLOSE, "Close", "text-[15px]", WindowAction::Close, "hover:bg-rose-600 hover:text-white"));

    header("flex flex-row h-11 shrink-0 items-center justify-between gap-4 px-3")
        .window_action(WindowAction::DragWindow)
        .child(left)
        .child(search_box)
        .child(win_btns)
}

fn win_btn(glyph: &str, label: &str, size_cls: &str, action: WindowAction, hover_cls: &str) -> Node {
    button_box(&format!(
        "flex h-8 w-9.5 items-center justify-center rounded-md text-(--wtm-muted) cursor-pointer {hover_cls}"
    ))
    .label(label)
    .window_action(action)
    .child(icon(glyph, &format!("{size_cls} leading-none")))
}

pub fn build_nav_rail(state: &TaskMgrState, actions: &ActionQueue) -> Node {
    let width_cls = if state.rail_expanded { "w-48" } else { "w-13.5" };
    let nav_nodes = NAV_ITEMS.into_iter().map(|(tab, label, glyph)| {
        nav_item(tab, label, glyph, state.tab == tab, state.rail_expanded, actions)
    });

    aside(&format!(
        "flex flex-col shrink-0 justify-between overflow-hidden px-2 pb-2 pt-1 {width_cls}"
    ))
    .child(nav("flex flex-col gap-0.5").children(nav_nodes))
    .child(
        div("border-t border-(--wtm-border-subtle) pt-1.5").child(nav_item(
            NavTab::Settings,
            "Settings",
            ri::SETTINGS_3,
            state.tab == NavTab::Settings,
            state.rail_expanded,
            actions,
        )),
    )
}

fn nav_item(tab: NavTab, label: &str, glyph: &str, active: bool, expanded: bool, actions: &ActionQueue) -> Node {
    let cls = if active {
        "relative flex flex-row h-9.5 w-full items-center gap-3 rounded-lg bg-(--wtm-selected) px-2.5 text-left text-[13px] font-medium text-(--wtm-ink) cursor-pointer active:scale-[0.97]"
    } else {
        "relative flex flex-row h-9.5 w-full items-center gap-3 rounded-lg px-2.5 text-left text-[13px] text-(--wtm-muted) hover:bg-(--wtm-card-hover) hover:text-(--wtm-ink) cursor-pointer active:scale-[0.97]"
    };
    let pill = div(if active {
        "h-5.5 w-0.75 shrink-0 rounded-full bg-(--wtm-accent)"
    } else {
        "h-5.5 w-0.75 shrink-0 rounded-full bg-transparent"
    });
    let icon_cls = if active {
        "shrink-0 text-[16px] leading-none text-(--wtm-accent)"
    } else {
        "shrink-0 text-[16px] leading-none"
    };
    let mut btn = button_box(cls)
        .label(label)
        .on_click({
            let q = actions.clone();
            move |_| q.push(UiAction::SetTab(tab))
        })
        .child(pill)
        .child(icon(glyph, icon_cls));
    if expanded {
        btn = btn.child(span(label, "truncate whitespace-nowrap"));
    }
    btn
}

pub fn build_top_toolbar(state: &TaskMgrState, actions: &ActionQueue) -> Node {
    let can_act = state.selected.as_ref().is_some_and(|s| !s.pids.is_empty());
    let eff_on = state.selected.as_ref().is_some_and(|s| s.efficiency_mode);
    let eff_label = if !can_act {
        "Efficiency mode"
    } else if eff_on {
        "Efficiency: ON"
    } else {
        "Efficiency: Off"
    };

    let mut right = div("flex flex-row items-center gap-1.5 text-[12px] shrink-0").child(
        toolbar_btn(ri::ADD_BOX, "text-(--wtm-accent)", "Run new task", false, false, {
            let q = actions.clone();
            move || q.push(UiAction::OpenRunDialog)
        }),
    );

    if state.tab.shows_process_actions() {
        right = right
            .child(toolbar_btn(
                ri::PROHIBITED,
                "text-(--wtm-danger)",
                "End task",
                !can_act,
                false,
                {
                    let q = actions.clone();
                    move || q.push(UiAction::RequestEndSelected { force: false })
                },
            ))
            .child(toolbar_btn(
                ri::LEAF,
                "text-(--wtm-success)",
                eff_label,
                !can_act,
                eff_on,
                {
                    let q = actions.clone();
                    move || q.push(UiAction::ToggleEfficiency)
                },
            ));
    }

    if state.tab.shows_core_toggle() {
        right = right.child(toolbar_btn(
            ri::CPU,
            "text-(--wtm-accent)",
            "Cores",
            false,
            state.show_core_strip,
            {
                let q = actions.clone();
                move || q.push(UiAction::ToggleCoreStrip)
            },
        ));
    }

    let view_btn = button_box("flex flex-row h-7.5 shrink-0 items-center gap-1 whitespace-nowrap rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-2.5 text-[12px] text-(--wtm-ink) hover:bg-(--wtm-card-hover) cursor-pointer active:scale-[0.97]")
        .label("View options")
        .on_click({
            let q = actions.clone();
            move |_| q.push(UiAction::ToggleViewMenu)
        })
        .child(if state.tab.shows_process_actions() {
            span("View", "whitespace-nowrap")
        } else {
            icon(ri::MORE_FILL, "text-[14px] leading-none text-(--wtm-ink)")
        })
        .child(icon(ri::ARROW_DOWN_S, "text-[13px] leading-none text-(--wtm-muted)"));

    right = right.child(view_btn);

    div("flex flex-row h-12 shrink-0 items-center justify-between gap-2 border-b border-(--wtm-border-subtle) px-4 py-2")
        .child(h1(
            state.tab.title(),
            "whitespace-nowrap text-[17px] font-semibold tracking-tight text-(--wtm-ink)",
        ))
        .child(right)
}

fn toolbar_btn(
    glyph: &str,
    glyph_color: &str,
    label: &str,
    disabled: bool,
    active: bool,
    on_click: impl Fn() + Send + Sync + 'static,
) -> Node {
    let chrome = if active {
        "border-(--wtm-accent) bg-(--wtm-selected)"
    } else {
        "border-(--wtm-border) bg-(--wtm-card) hover:bg-(--wtm-card-hover)"
    };
    button_box(&format!(
        "flex flex-row h-7.5 shrink-0 items-center gap-1.5 whitespace-nowrap rounded-lg border {chrome} px-2.5 text-[12px] font-medium text-(--wtm-ink) cursor-pointer active:scale-[0.97] disabled:cursor-not-allowed disabled:opacity-40"
    ))
    .label(label)
    .disabled(disabled)
    .on_click(move |_| on_click())
    .child(icon(glyph, &format!("shrink-0 text-[14px] leading-none {glyph_color}")))
    .child(span(label, "whitespace-nowrap"))
}
