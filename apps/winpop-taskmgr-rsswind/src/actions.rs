//! Typed UI actions dispatched from `rsswind` callbacks into `TaskMgrState`.

use std::sync::{Arc, Mutex};

use winpop_telemetry::{AppGroup, ProcessEntry};

use crate::format::UnitMode;
use crate::state::{DetailSort, GridDensity, NavTab, SelectedTarget, SortCol, TaskMgrState, ThemeMode};

/// Thread-safe action queue shared between `Send + Sync` UI node callbacks and the shell loop.
#[derive(Clone, Default)]
pub struct ActionQueue(Arc<Mutex<Vec<UiAction>>>);

impl ActionQueue {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&self, action: UiAction) {
        if let Ok(mut q) = self.0.lock() {
            q.push(action);
        }
    }

    #[must_use]
    pub fn drain(&self) -> Vec<UiAction> {
        self.0.lock().map_or_else(|_| Vec::new(), |mut q| std::mem::take(&mut *q))
    }
}

#[derive(Debug, Clone)]
pub enum UiAction {
    SetTab(NavTab),
    ToggleRail,
    SetSearch(String),
    FocusSearch,
    ClearSearch,
    ToggleSort(SortCol),
    ToggleDetailSort(DetailSort),
    ToggleGroup(String),
    ToggleAllGroups,
    ExpandAllGroups,
    CollapseAllGroups,
    SelectGroup(AppGroup),
    SelectProcess(ProcessEntry),
    RequestEndSelected { force: bool },
    CancelKill,
    ConfirmKill,
    ToggleEfficiency,
    OpenRunDialog,
    CloseRunDialog,
    SetRunCommand(String),
    SubmitRunTask,
    ToggleCoreStrip,
    ToggleViewMenu,
    CloseOverlays,
    SetGridDensity(GridDensity),
    SetTheme(ThemeMode),
    CycleTheme,
    SetUnitMode(UnitMode),
    SetRefreshMs(u64),
    TogglePaused,
    ToggleConfirmEndTask,
    SelectPerf(String),
    ToggleStartup { id: String, enabled: bool },
    ControlService { unit: String, scope: String, action: &'static str },
    OpenContextMenu(SelectedTarget),
    DismissBanner,
}

/// Applies one queued [`UiAction`] to `state`, returning `true` if `FocusSearch` was requested.
#[allow(clippy::too_many_lines)]
pub fn apply_action(state: &mut TaskMgrState, action: UiAction) -> bool {
    match action {
        UiAction::SetTab(tab) => state.set_tab(tab),
        UiAction::ToggleRail => state.toggle_rail(),
        UiAction::SetSearch(s) => state.set_search(s),
        UiAction::FocusSearch => return true,
        UiAction::ClearSearch => state.set_search(String::new()),
        UiAction::ToggleSort(col) => state.toggle_sort(col),
        UiAction::ToggleDetailSort(col) => state.toggle_detail_sort(col),
        UiAction::ToggleGroup(key) => state.toggle_group(&key),
        UiAction::ToggleAllGroups => state.toggle_all_groups(),
        UiAction::ExpandAllGroups => {
            state.expand_all_groups();
            state.view_menu_open = false;
        }
        UiAction::CollapseAllGroups => {
            state.collapse_all_groups();
            state.view_menu_open = false;
        }
        UiAction::SelectGroup(g) => state.select_group(&g),
        UiAction::SelectProcess(p) => state.select_process(&p),
        UiAction::RequestEndSelected { force } => state.request_end_selected(force),
        UiAction::CancelKill => {
            let _ = state.cancel_kill();
        }
        UiAction::ConfirmKill => {
            if let Err(err) = state.confirm_kill_now() {
                state.error = Some(err);
            }
        }
        UiAction::ToggleEfficiency => state.toggle_efficiency_selected(),
        UiAction::OpenRunDialog => {
            state.run_open = true;
            state.view_menu_open = false;
        }
        UiAction::CloseRunDialog => state.run_open = false,
        UiAction::SetRunCommand(cmd) => state.run_command = cmd,
        UiAction::SubmitRunTask => state.submit_run_task(),
        UiAction::ToggleCoreStrip => state.show_core_strip = !state.show_core_strip,
        UiAction::ToggleViewMenu => state.view_menu_open = !state.view_menu_open,
        UiAction::CloseOverlays => {
            state.view_menu_open = false;
            state.run_open = false;
            let _ = state.cancel_kill();
        }
        UiAction::SetGridDensity(d) => {
            state.grid_density = d;
            state.view_menu_open = false;
        }
        UiAction::SetTheme(t) => {
            state.theme = t;
            state.view_menu_open = false;
        }
        UiAction::CycleTheme => {
            state.theme = state.theme.toggle();
            state.view_menu_open = false;
        }
        UiAction::SetUnitMode(u) => state.unit_mode = u,
        UiAction::SetRefreshMs(ms) => {
            state.refresh_ms = ms;
            state.paused = false;
            state.view_menu_open = false;
        }
        UiAction::TogglePaused => {
            state.paused = !state.paused;
            state.view_menu_open = false;
        }
        UiAction::ToggleConfirmEndTask => state.confirm_end_task = !state.confirm_end_task,
        UiAction::SelectPerf(id) => state.perf_selected = id,
        UiAction::ToggleStartup { id, enabled } => match winpop_telemetry::set_startup_enabled(&id, enabled) {
            Ok(()) => {
                state.startup = winpop_telemetry::list_startup_apps();
                state.error = None;
            }
            Err(err) => state.error = Some(err),
        },
        UiAction::ControlService { unit, scope, action } => {
            match winpop_telemetry::control_service(&unit, &scope, action) {
                Ok(()) => {
                    state.services = winpop_telemetry::list_services();
                    state.error = None;
                }
                Err(err) => state.error = Some(err),
            }
        }
        UiAction::OpenContextMenu(target) => state.selected = Some(target),
        UiAction::DismissBanner => {
            state.error = None;
            state.notice = None;
        }
    }
    false
}
