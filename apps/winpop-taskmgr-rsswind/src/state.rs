//! Interactive Task Manager state independent of the rendering backend.

use std::collections::{HashMap, HashSet};

use winpop_telemetry::{
    AppGroup, ProcessCategory, ProcessEntry, ServiceEntry, StartupEntry, TelemetrySnapshot,
    UserSessionSummary,
};

use crate::format::UnitMode;
pub use crate::state_types::{
    AppHistoryRow, DetailSort, GridDensity, NavTab, PendingKill, PerfHistory, SelectedKind,
    SelectedTarget, SortCol, ThemeMode,
};

pub const MAX_APP_HISTORY_ENTRIES: usize = 256;

/// Complete client-side UI and telemetry state for the Task Manager ditto.
#[allow(clippy::struct_excessive_bools)]
pub struct TaskMgrState {
    pub tab: NavTab,
    pub rail_expanded: bool,
    pub search: String,
    pub sort_col: SortCol,
    pub sort_asc: bool,
    pub detail_sort: DetailSort,
    pub detail_asc: bool,
    pub expanded_groups: HashSet<String>,
    pub selected: Option<SelectedTarget>,
    pub view_menu_open: bool,
    pub grid_density: GridDensity,
    pub theme: ThemeMode,
    pub unit_mode: UnitMode,
    pub refresh_ms: u64,
    pub paused: bool,
    pub show_core_strip: bool,
    pub confirm_end_task: bool,
    pub confirm_kill: Option<PendingKill>,
    pub run_open: bool,
    pub run_command: String,
    pub perf_selected: String,
    pub notice: Option<String>,
    pub error: Option<String>,
    pub history: PerfHistory,
    pub app_history: HashMap<String, AppHistoryRow>,
    pub startup: Vec<StartupEntry>,
    pub services: Vec<ServiceEntry>,
    pub users: Vec<UserSessionSummary>,
    pub snapshot: TelemetrySnapshot,
    pub side_lists_loaded: bool,
    pub processes_scroll_y: f32,
    pub details_scroll_y: f32,
    pub services_scroll_y: f32,
    pub list_viewport_h: f32,
}

impl TaskMgrState {
    #[must_use]
    pub fn new(snapshot: TelemetrySnapshot, width: u32) -> Self {
        let mut state = Self {
            tab: NavTab::Processes,
            rail_expanded: width >= 940,
            search: String::new(),
            sort_col: SortCol::Memory,
            sort_asc: false,
            detail_sort: DetailSort::Memory,
            detail_asc: false,
            expanded_groups: HashSet::new(),
            selected: None,
            view_menu_open: false,
            grid_density: GridDensity::Normal,
            theme: ThemeMode::Dark,
            unit_mode: UnitMode::Binary,
            refresh_ms: 1000,
            paused: false,
            show_core_strip: false,
            confirm_end_task: true,
            confirm_kill: None,
            run_open: false,
            run_command: String::new(),
            perf_selected: "cpu".to_owned(),
            notice: None,
            error: None,
            history: PerfHistory::default(),
            app_history: HashMap::new(),
            startup: Vec::new(),
            services: Vec::new(),
            users: Vec::new(),
            snapshot,
            side_lists_loaded: false,
            processes_scroll_y: 0.0,
            details_scroll_y: 0.0,
            services_scroll_y: 0.0,
            list_viewport_h: 900.0,
        };
        let initial = state.snapshot.clone();
        state.record_telemetry(&initial);
        state
    }

    pub fn ingest_snapshot(&mut self, snap: TelemetrySnapshot) {
        self.record_telemetry(&snap);
        self.snapshot = snap;
    }

    fn record_telemetry(&mut self, snap: &TelemetrySnapshot) {
        self.history.push_sample(snap);
        if self.tab == NavTab::Users || self.users.is_empty() {
            self.users = winpop_telemetry::list_users(&snap.processes);
        }
        for g in &snap.app_groups {
            if g.category != ProcessCategory::App {
                continue;
            }
            if let Some(entry) = self.app_history.get_mut(&g.key) {
                entry.cpu_time_secs = entry.cpu_time_secs.max(g.cpu_time_secs);
                entry.peak_memory_bytes = entry.peak_memory_bytes.max(g.memory_bytes);
                entry.disk_total_bytes = entry.disk_total_bytes.max(g.disk_total_bytes);
                continue;
            }
            if self.app_history.len() >= MAX_APP_HISTORY_ENTRIES
                && let Some(drop_key) = self
                    .app_history
                    .iter()
                    .min_by_key(|(_, row)| row.peak_memory_bytes)
                    .map(|(k, _)| k.clone())
            {
                self.app_history.remove(&drop_key);
            }
            self.app_history.insert(
                g.key.clone(),
                AppHistoryRow {
                    name: g.name.clone(),
                    cpu_time_secs: g.cpu_time_secs,
                    peak_memory_bytes: g.memory_bytes,
                    disk_total_bytes: g.disk_total_bytes,
                },
            );
        }
    }

    pub fn ensure_side_lists(&mut self) {
        if !self.side_lists_loaded {
            self.startup = winpop_telemetry::list_startup_apps();
            self.services = winpop_telemetry::list_services();
            self.side_lists_loaded = true;
        }
    }

    pub fn set_tab(&mut self, tab: NavTab) {
        self.tab = tab;
        self.view_menu_open = false;
        if tab == NavTab::Users {
            self.users = winpop_telemetry::list_users(&self.snapshot.processes);
        }
        if matches!(tab, NavTab::Startup | NavTab::Services) {
            self.ensure_side_lists();
        }
    }

    #[must_use]
    pub const fn scroll_y_for_tab(&self, tab: NavTab) -> f32 {
        match tab {
            NavTab::Processes => self.processes_scroll_y,
            NavTab::Details => self.details_scroll_y,
            NavTab::Services => self.services_scroll_y,
            _ => 0.0,
        }
    }

    pub const fn set_scroll_y_for_tab(&mut self, tab: NavTab, y: f32) {
        let clamped = if y.is_finite() && y > 0.0 { y } else { 0.0 };
        match tab {
            NavTab::Processes => self.processes_scroll_y = clamped,
            NavTab::Details => self.details_scroll_y = clamped,
            NavTab::Services => self.services_scroll_y = clamped,
            _ => {}
        }
    }

    pub fn toggle_rail(&mut self) {
        self.rail_expanded = !self.rail_expanded;
    }

    pub fn set_search(&mut self, next: String) {
        self.search = next;
    }

    pub fn toggle_sort(&mut self, col: SortCol) {
        if self.sort_col == col {
            self.sort_asc = !self.sort_asc;
        } else {
            self.sort_col = col;
            self.sort_asc = col == SortCol::Name;
        }
    }

    pub fn toggle_detail_sort(&mut self, col: DetailSort) {
        if self.detail_sort == col {
            self.detail_asc = !self.detail_asc;
        } else {
            self.detail_sort = col;
            self.detail_asc = col == DetailSort::Name;
        }
    }

    pub fn toggle_group(&mut self, key: &str) {
        if !self.expanded_groups.remove(key) {
            self.expanded_groups.insert(key.to_owned());
        }
    }

    pub fn expand_all_groups(&mut self) {
        for g in &self.snapshot.app_groups {
            if g.process_count > 1 {
                self.expanded_groups.insert(g.key.clone());
            }
        }
    }

    pub fn collapse_all_groups(&mut self) {
        self.expanded_groups.clear();
    }

    pub fn toggle_all_groups(&mut self) {
        if self.expanded_groups.is_empty() {
            self.expand_all_groups();
        } else {
            self.collapse_all_groups();
        }
    }

    pub fn select_group(&mut self, g: &AppGroup) {
        self.selected = Some(SelectedTarget {
            kind: SelectedKind::Group,
            key: g.key.clone(),
            name: g.name.clone(),
            pids: g.pids.clone(),
            efficiency_mode: g.efficiency_mode,
        });
    }

    pub fn select_process(&mut self, p: &ProcessEntry) {
        self.selected = Some(SelectedTarget {
            kind: SelectedKind::Process,
            key: p.pid.to_string(),
            name: p.display_name.clone(),
            pids: vec![p.pid],
            efficiency_mode: p.efficiency_mode,
        });
    }
}
