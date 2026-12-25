//! Filtering and sorting query methods on `TaskMgrState`.

use std::collections::HashMap;

use winpop_telemetry::{
    AppGroup, ProcessCategory, ProcessEntry, ServiceEntry, StartupEntry, UserSessionSummary,
};

use crate::state::{AppHistoryRow, DetailSort, PendingKill, SortCol, TaskMgrState};

pub const PROCESS_SECTIONS: [(ProcessCategory, &str); 3] = [
    (ProcessCategory::App, "Apps"),
    (ProcessCategory::Background, "Background processes"),
    (ProcessCategory::System, "Linux system processes"),
];

impl TaskMgrState {
    #[must_use]
    pub fn procs_by_group(&self) -> HashMap<&str, Vec<&ProcessEntry>> {
        let mut map: HashMap<&str, Vec<&ProcessEntry>> = HashMap::new();
        for p in &self.snapshot.processes {
            map.entry(p.group_key.as_str()).or_default().push(p);
        }
        for list in map.values_mut() {
            list.sort_by_key(|a| std::cmp::Reverse(a.memory_bytes));
        }
        map
    }

    #[must_use]
    pub fn sorted_sections<'a>(
        &'a self,
        procs_by_group: &HashMap<&str, Vec<&ProcessEntry>>,
    ) -> Vec<(ProcessCategory, &'static str, Vec<&'a AppGroup>)> {
        let q = self.search.trim().to_lowercase();
        PROCESS_SECTIONS
            .into_iter()
            .filter_map(|(cat, title)| {
                let mut items: Vec<&AppGroup> = self
                    .snapshot
                    .app_groups
                    .iter()
                    .filter(|g| {
                        if g.category != cat {
                            return false;
                        }
                        if q.is_empty() || g.name.to_lowercase().contains(&q) {
                            return true;
                        }
                        procs_by_group.get(g.key.as_str()).is_some_and(|procs| {
                            procs.iter().any(|p| {
                                p.pid.to_string().contains(&q)
                                    || p.command.to_lowercase().contains(&q)
                            })
                        })
                    })
                    .collect();
                items.sort_by(|a, b| {
                    let cmp = match self.sort_col {
                        SortCol::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                        SortCol::Cpu => a.cpu_pct.total_cmp(&b.cpu_pct),
                        SortCol::Memory => a.memory_bytes.cmp(&b.memory_bytes),
                        SortCol::Disk => a.disk_bytes_per_sec.total_cmp(&b.disk_bytes_per_sec),
                        SortCol::Gpu => a.gpu_pct.total_cmp(&b.gpu_pct),
                    };
                    if self.sort_asc { cmp } else { cmp.reverse() }
                });
                (!items.is_empty()).then_some((cat, title, items))
            })
            .collect()
    }

    #[must_use]
    pub fn filtered_details(&self) -> Vec<&ProcessEntry> {
        let q = self.search.trim().to_lowercase();
        let mut items: Vec<&ProcessEntry> = self
            .snapshot
            .processes
            .iter()
            .filter(|p| {
                q.is_empty()
                    || p.name.to_lowercase().contains(&q)
                    || p.pid.to_string().contains(&q)
                    || p.user.to_lowercase().contains(&q)
                    || p.command.to_lowercase().contains(&q)
            })
            .collect();
        items.sort_by(|a, b| {
            let cmp = match self.detail_sort {
                DetailSort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                DetailSort::Pid => a.pid.cmp(&b.pid),
                DetailSort::Cpu => a.cpu_pct.total_cmp(&b.cpu_pct),
                DetailSort::Memory => a.memory_bytes.cmp(&b.memory_bytes),
                DetailSort::Threads => a.threads.cmp(&b.threads),
                DetailSort::Handles => a.handles.cmp(&b.handles),
            };
            if self.detail_asc { cmp } else { cmp.reverse() }
        });
        items
    }

    #[must_use]
    pub fn filtered_startup(&self) -> Vec<&StartupEntry> {
        let q = self.search.trim().to_lowercase();
        self.startup
            .iter()
            .filter(|e| {
                q.is_empty()
                    || e.name.to_lowercase().contains(&q)
                    || e.command.to_lowercase().contains(&q)
                    || e.scope.to_lowercase().contains(&q)
            })
            .collect()
    }

    #[must_use]
    pub fn filtered_services(&self) -> Vec<&ServiceEntry> {
        let q = self.search.trim().to_lowercase();
        self.services
            .iter()
            .filter(|s| {
                q.is_empty()
                    || s.unit.to_lowercase().contains(&q)
                    || s.description.to_lowercase().contains(&q)
                    || s.active_state.to_lowercase().contains(&q)
            })
            .collect()
    }

    #[must_use]
    pub fn filtered_users(&self) -> Vec<&UserSessionSummary> {
        let q = self.search.trim().to_lowercase();
        self.users
            .iter()
            .filter(|u| q.is_empty() || u.user.to_lowercase().contains(&q))
            .collect()
    }

    #[must_use]
    pub fn filtered_app_history(&self) -> Vec<&AppHistoryRow> {
        let q = self.search.trim().to_lowercase();
        let mut rows: Vec<&AppHistoryRow> = self
            .app_history
            .values()
            .filter(|r| q.is_empty() || r.name.to_lowercase().contains(&q))
            .collect();
        rows.sort_by_key(|a| std::cmp::Reverse(a.peak_memory_bytes));
        rows
    }

    pub fn request_end_selected(&mut self, force: bool) {
        if let Some(sel) = &self.selected
            && !sel.pids.is_empty()
        {
            if self.confirm_end_task {
                self.confirm_kill = Some(PendingKill {
                    pids: sel.pids.clone(),
                    name: sel.name.clone(),
                    force,
                });
            } else if let Err(err) = winpop_telemetry::end_processes(&sel.pids, force) {
                self.error = Some(err);
            } else {
                let msg = format!("Ended {}.", sel.name);
                self.selected = None;
                self.notice = Some(msg);
            }
        }
    }

    #[must_use]
    pub fn cancel_kill(&mut self) -> bool {
        self.confirm_kill.take().is_some()
    }

    /// Executes the pending kill confirmation if present.
    ///
    /// # Errors
    /// Returns a signal error from `winpop_telemetry::end_processes` if the kernel rejects it.
    pub fn confirm_kill_now(&mut self) -> Result<Option<String>, String> {
        let Some(job) = self.confirm_kill.take() else {
            return Ok(None);
        };
        winpop_telemetry::end_processes(&job.pids, job.force)?;
        if let Some(sel) = &self.selected
            && sel.pids.iter().any(|p| job.pids.contains(p))
        {
            self.selected = None;
        }
        let msg = if job.force {
            format!("Terminated {} (SIGKILL).", job.name)
        } else {
            format!("Ended {} cleanly (SIGTERM).", job.name)
        };
        self.notice = Some(msg.clone());
        Ok(Some(msg))
    }

    pub fn toggle_efficiency_selected(&mut self) {
        let Some(sel) = self.selected.clone() else {
            return;
        };
        let next = !sel.efficiency_mode;
        match winpop_telemetry::set_efficiency_modes(&sel.pids, next) {
            Ok(_) => {
                if let Some(cur) = &mut self.selected {
                    cur.efficiency_mode = next;
                }
                self.error = None;
                self.notice = Some(if next {
                    format!("Efficiency mode ON for {} (nice +19, Idle I/O).", sel.name)
                } else {
                    format!("Efficiency mode OFF for {} (nice 0 restored).", sel.name)
                });
            }
            Err(err) => self.error = Some(err),
        }
    }

    pub fn submit_run_task(&mut self) {
        let cmd = self.run_command.trim().to_owned();
        if cmd.is_empty() {
            return;
        }
        match winpop_telemetry::run_new_task(&cmd) {
            Ok(()) => {
                self.run_command.clear();
                self.run_open = false;
                self.error = None;
                self.notice = Some(format!("Started {cmd}."));
            }
            Err(err) => self.error = Some(err),
        }
    }
}
