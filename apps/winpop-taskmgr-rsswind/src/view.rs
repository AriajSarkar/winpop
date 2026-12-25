//! Root Task Manager view composer connecting real `index.css` tokens and all 8 tabs.

use rsswind::prelude::*;
use rsswind::tw::main as main_el;
use winpop_telemetry::desktop_apps::DesktopAppIndex;

use crate::actions::ActionQueue;
use crate::icons::IconCache;
use crate::state::{NavTab, TaskMgrState};
use crate::view_chrome::{
    build_banner, build_nav_rail, build_status_footer, build_title_bar, build_top_toolbar,
    build_view_menu,
};
use crate::view_overlays::{build_confirm_dialog, build_run_dialog};
use crate::view_perf::build_performance_view;
use crate::view_processes::build_processes_view;
use crate::view_tabs::{
    build_app_history_view, build_details_view, build_services_view, build_settings_view,
    build_startup_view, build_users_view,
};

/// Builds the full interactive Task Manager UI tree using real Tailwind v4 classes verbatim.
pub fn build_task_manager_view(
    state: &TaskMgrState,
    apps: &DesktopAppIndex,
    icons: &mut IconCache,
    actions: &ActionQueue,
) -> Node {
    let content = match state.tab {
        NavTab::Processes => build_processes_view(state, apps, icons, actions),
        NavTab::Performance => build_performance_view(state, actions),
        NavTab::AppHistory => build_app_history_view(state, apps, icons),
        NavTab::Startup => build_startup_view(state, actions),
        NavTab::Users => build_users_view(state),
        NavTab::Details => build_details_view(state, apps, icons, actions),
        NavTab::Services => build_services_view(state, actions),
        NavTab::Settings => build_settings_view(state, actions),
    };

    let mut card = main_el(
        "relative flex flex-col flex-1 min-w-0 min-h-0 overflow-hidden rounded-xl border border-(--wtm-border) bg-(--wtm-surface)",
    )
    .child(build_top_toolbar(state, actions));

    if let Some(banner) = build_banner(state, actions) {
        card = card.child(banner);
    }

    card = card.child(content).child(build_status_footer(state));

    if state.view_menu_open {
        card = card.child(build_view_menu(state, actions));
    }

    let mut root = div(
        "relative flex flex-col h-full w-full overflow-hidden bg-(--wtm-mica) text-(--wtm-ink)",
    )
    .id("wtm-root")
    .attr("data-theme", state.theme.data_attr())
    .attr("data-grid", state.grid_density.data_attr())
    .child(build_title_bar(state, icons, actions))
    .child(
        div("flex flex-row flex-1 min-h-0 pb-2 pr-2")
            .child(build_nav_rail(state, actions))
            .child(card),
    );

    if state.run_open {
        root = root.child(build_run_dialog(state, actions));
    }
    if let Some(job) = &state.confirm_kill {
        root = root.child(build_confirm_dialog(job, actions));
    }
    root
}
