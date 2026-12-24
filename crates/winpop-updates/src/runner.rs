use std::collections::HashSet;
use std::process::Command;

use crate::history::append_history;
use crate::process::{push_log, run_streaming};
use crate::types::{
    HistoryEntry, UpdateApplyResult, UpdateItem, UpdateProgressEvent, UpdateSource,
};

fn now_iso_lite() -> String {
    Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| String::from("unknown"))
}

#[allow(clippy::cast_possible_truncation)]
fn pct(done: usize, total: usize) -> Option<u8> {
    done.saturating_mul(100)
        .checked_div(total)
        .map(|v| v.min(100) as u8)
}

#[allow(clippy::cast_possible_truncation)]
fn weighted_pct(completed: usize, batch_len: usize, batch_pct: u8, total: usize) -> u8 {
    if total == 0 {
        return 0;
    }
    let numerator = completed
        .saturating_mul(100)
        .saturating_add(batch_len.saturating_mul(usize::from(batch_pct.min(100))));
    (numerator / total).min(100) as u8
}

fn with_pkgs(base: &[&str], group: &[&UpdateItem]) -> Vec<String> {
    base.iter()
        .copied()
        .map(String::from)
        .chain(group.iter().map(|i| i.package_name.clone()))
        .collect()
}

fn execute_source_group(
    source: UpdateSource,
    group: &[&UpdateItem],
    tail: &mut Vec<String>,
    on_log: &mut dyn FnMut(&str),
    on_pct: &mut dyn FnMut(u8, &str),
) -> Result<(), String> {
    if group
        .iter()
        .any(|i| i.package_name.trim().is_empty() || i.package_name.starts_with('-'))
    {
        return Err(String::from("Invalid package identifier refused."));
    }
    match source {
        UpdateSource::FlatpakUser => {
            let args = with_pkgs(&["update", "--user", "-y"], group);
            run_streaming("flatpak", &args, None, false, tail, on_log, on_pct)
        }
        UpdateSource::FlatpakSystem => {
            let args = with_pkgs(&["update", "--system", "-y"], group);
            run_streaming("flatpak", &args, None, false, tail, on_log, on_pct)
        }
        UpdateSource::Apt => crate::refresh::run_apt_upgrade(group, tail, on_log, on_pct),
        UpdateSource::Snap => {
            let args = with_pkgs(&["env", "LC_ALL=C", "snap", "refresh"], group);
            run_streaming("pkexec", &args, None, false, tail, on_log, on_pct)
        }
        UpdateSource::Fwupd => {
            let power = crate::safety::read_power_status();
            if let Some(note) = crate::safety::firmware_power_check(group, power)? {
                push_log(tail, &format!("Note: {note}"), on_log);
            }
            let args = with_pkgs(&["update", "-y"], group);
            run_streaming("fwupdmgr", &args, None, false, tail, on_log, on_pct)
        }
        UpdateSource::Github => Err(String::from(
            "GitHub direct installs are not available yet.",
        )),
    }
}

fn record_group(
    group: &[&UpdateItem],
    ok: bool,
    note: Option<&str>,
    timestamp: &str,
    result: &mut UpdateApplyResult,
    history: &mut Vec<HistoryEntry>,
) {
    for item in group {
        if ok {
            result.succeeded.push(item.id.clone());
            if item.needs_reboot {
                result.needs_reboot = true;
            }
        } else {
            result.failed.push(item.id.clone());
        }
        history.push(HistoryEntry {
            timestamp: timestamp.to_string(),
            display_name: item.display_name.clone(),
            package_name: item.package_name.clone(),
            source: item.source,
            category: Some(item.category),
            old_version: item.current_version.clone(),
            new_version: item.new_version.clone(),
            success: ok,
            note: note.map(str::to_string),
        });
    }
}

fn completion_summary(succeeded: usize, failed: usize) -> String {
    if failed == 0 {
        format!("Finished: {succeeded} update(s) completed successfully.")
    } else {
        format!("Finished: {succeeded} succeeded, {failed} failed.")
    }
}

#[allow(clippy::too_many_arguments)]
fn run_batch(
    source: UpdateSource,
    batch: &[&UpdateItem],
    completed: usize,
    total: usize,
    timestamp: &str,
    result: &mut UpdateApplyResult,
    history_batch: &mut Vec<HistoryEntry>,
    on_log: &mut dyn FnMut(&str),
    on_progress: &mut dyn FnMut(&UpdateProgressEvent),
) {
    let base_pct = pct(completed, total);
    let mut last_overall_pct = base_pct;
    on_progress(&UpdateProgressEvent {
        phase: String::from("installing"),
        source: Some(source),
        label: format!("Updating {} item(s) via {}", batch.len(), source.label()),
        completed,
        total,
        percent: base_pct,
    });
    let mut on_pct = |batch_pct: u8, detail: &str| {
        let overall = weighted_pct(completed, batch.len(), batch_pct, total);
        if last_overall_pct == Some(overall) {
            return;
        }
        last_overall_pct = Some(overall);
        let label = if detail.is_empty() {
            format!("Updating {} item(s) via {}", batch.len(), source.label())
        } else {
            format!("{detail} ({})", source.label())
        };
        on_progress(&UpdateProgressEvent {
            phase: String::from("installing"),
            source: Some(source),
            label,
            completed,
            total,
            percent: Some(overall),
        });
    };
    match execute_source_group(source, batch, &mut result.log_tail, on_log, &mut on_pct) {
        Ok(()) => {
            push_log(
                &mut result.log_tail,
                &format!(
                    "Done: updated {} item(s) via {}.",
                    batch.len(),
                    source.label()
                ),
                on_log,
            );
            record_group(batch, true, None, timestamp, result, history_batch);
        }
        Err(err) => {
            push_log(&mut result.log_tail, &format!("ERROR: {err}"), on_log);
            record_group(batch, false, Some(&err), timestamp, result, history_batch);
        }
    }
}

pub fn apply_items(
    items: &[UpdateItem],
    on_log: &mut dyn FnMut(&str),
    on_progress: &mut dyn FnMut(&UpdateProgressEvent),
) -> UpdateApplyResult {
    let mut result = UpdateApplyResult {
        succeeded: Vec::new(),
        failed: Vec::new(),
        needs_reboot: false,
        log_tail: Vec::new(),
        restart_apps: Vec::new(),
    };
    if items.is_empty() {
        return result;
    }

    let _inhibit = crate::safety::SleepInhibitor::acquire();
    let timestamp = now_iso_lite();
    let mut history_batch = Vec::new();
    let total = items.len();
    let mut completed = 0usize;

    // Group updates by source so each source runs in one batch.
    let order = [
        UpdateSource::FlatpakUser,
        UpdateSource::Apt,
        UpdateSource::FlatpakSystem,
        UpdateSource::Snap,
        UpdateSource::Fwupd,
        UpdateSource::Github,
    ];

    for source in order {
        let group: Vec<&UpdateItem> = items.iter().filter(|i| i.source == source).collect();
        if group.is_empty() {
            continue;
        }
        let batches: Vec<&[&UpdateItem]> = if source == UpdateSource::Fwupd {
            group.chunks(1).collect()
        } else {
            vec![group.as_slice()]
        };
        for batch in batches {
            run_batch(
                source,
                batch,
                completed,
                total,
                &timestamp,
                &mut result,
                &mut history_batch,
                on_log,
                on_progress,
            );
            completed = completed.saturating_add(batch.len());
        }
    }

    let summary = completion_summary(result.succeeded.len(), result.failed.len());
    push_log(&mut result.log_tail, &summary, on_log);

    on_progress(&UpdateProgressEvent {
        phase: String::from("done"),
        source: None,
        label: summary,
        completed: total,
        total,
        percent: Some(100),
    });

    let succeeded_ids: HashSet<&str> = result.succeeded.iter().map(String::as_str).collect();
    let updated_pkgs: Vec<&str> = items
        .iter()
        .filter(|i| succeeded_ids.contains(i.id.as_str()))
        .map(|i| i.package_name.as_str())
        .collect();
    result.needs_reboot |= crate::restart::is_system_reboot_required();
    result.restart_apps = crate::restart::detect_restart_apps(&updated_pkgs);

    let _ = append_history(&history_batch);
    result
}

#[cfg(test)]
mod tests {
    use super::weighted_pct;

    #[test]
    fn weights_batch_progress_across_total_items() {
        assert_eq!(weighted_pct(0, 4, 0, 8), 0);
        assert_eq!(weighted_pct(0, 4, 50, 8), 25);
        assert_eq!(weighted_pct(4, 4, 50, 8), 75);
        assert_eq!(weighted_pct(4, 4, 100, 8), 100);
    }
}
