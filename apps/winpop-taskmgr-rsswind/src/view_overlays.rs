//! Modal overlays for Task Manager: Confirm end task and Run new task dialogs.

use rsswind::prelude::*;
use rsswind::tw::icon;
use rsswind::ui::KeyCode;

use crate::actions::{ActionQueue, UiAction};
use crate::icons::ri;
use crate::state::{PendingKill, TaskMgrState};

pub fn build_confirm_dialog(job: &PendingKill, actions: &ActionQueue) -> Node {
    let title = if job.force {
        format!("Force terminate {}?", job.name)
    } else {
        format!("Do you want to end {}?", job.name)
    };
    let desc = if job.pids.len() > 1 {
        format!(
            "This will stop {} processes in the group immediately. Unsaved data may be lost.",
            job.pids.len()
        )
    } else {
        "If an open program is associated with this process, it will close and unsaved data may be lost.".to_owned()
    };
    let action_cls = if job.force {
        "h-8 rounded-lg bg-rose-600 px-4 text-[12.5px] font-medium text-white cursor-pointer"
    } else {
        "h-8 rounded-lg bg-(--wtm-accent-strong) px-4 text-[12.5px] font-medium text-(--wtm-accent-fg) cursor-pointer"
    };

    div("absolute inset-0 z-50 flex flex-row items-center justify-center bg-black/50 p-4")
        .on_click({
            let q = actions.clone();
            move |_| q.push(UiAction::CancelKill)
        })
        .child(
            div("flex flex-col w-full max-w-105 gap-3 rounded-xl border border-(--wtm-border) bg-(--wtm-surface) p-5 shadow-2xl")
                .on_click(|_| {})
                .child(span(title, "text-[15.5px] font-semibold text-(--wtm-ink)"))
                .child(span(desc, "text-[12.5px] text-(--wtm-muted)"))
                .child(
                    div("flex flex-row justify-end gap-2 pt-2")
                        .child(
                            button(if job.force { "Force kill" } else { "End process" }, action_cls)
                                .on_click({
                                    let q = actions.clone();
                                    move |_| q.push(UiAction::ConfirmKill)
                                }),
                        )
                        .child(
                            button("Cancel", "h-8 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-4 text-[12.5px] text-(--wtm-ink) hover:bg-(--wtm-card-hover) cursor-pointer")
                                .on_click({
                                    let q = actions.clone();
                                    move |_| q.push(UiAction::CancelKill)
                                }),
                        ),
                ),
        )
}

pub fn build_run_dialog(state: &TaskMgrState, actions: &ActionQueue) -> Node {
    let q_in = actions.clone();
    let q_key = actions.clone();
    let cmd_input = input("h-8.5 w-full rounded-lg border border-(--wtm-border) bg-(--wtm-mica) px-3 text-[13px] text-(--wtm-ink) focus:outline-none")
        .id("wtm-run-input")
        .value(&state.run_command)
        .placeholder("e.g. cosmic-files, cosmic-term, btop")
        .on_input(move |val| q_in.push(UiAction::SetRunCommand(val.to_owned())))
        .on_key(move |ev| match ev.key {
            KeyCode::Enter => {
                q_key.push(UiAction::SubmitRunTask);
                true
            }
            KeyCode::Escape => {
                q_key.push(UiAction::CloseRunDialog);
                true
            }
            _ => false,
        });

    div("absolute inset-0 z-50 flex flex-row items-center justify-center bg-black/50 p-4").child(
        div("flex flex-col w-full max-w-110 gap-3 rounded-xl border border-(--wtm-border) bg-(--wtm-surface) p-5 shadow-2xl")
            .child(
                div("flex flex-row items-center justify-between")
                    .child(span("Create new task", "text-[15.5px] font-semibold text-(--wtm-ink)"))
                    .child(
                        icon(ri::CLOSE, "text-[15px] leading-none text-(--wtm-muted) cursor-pointer")
                            .on_click({
                                let q = actions.clone();
                                move |_| q.push(UiAction::CloseRunDialog)
                            }),
                    ),
            )
            .child(span("Type the name of a Linux program, command, or path to launch.", "text-[12.5px] text-(--wtm-muted)"))
            .child(
                div("flex flex-row items-center gap-2.5 text-[12.5px] text-(--wtm-ink)")
                    .child(span("Open:", "shrink-0 whitespace-nowrap"))
                    .child(cmd_input),
            )
            .child(
                div("flex flex-row justify-end gap-2 pt-2")
                    .child(
                        button("OK", "h-8 rounded-lg bg-(--wtm-accent-strong) px-4 text-[12.5px] font-medium text-(--wtm-accent-fg) disabled:opacity-40 cursor-pointer")
                            .disabled(state.run_command.trim().is_empty())
                            .on_click({
                                let q = actions.clone();
                                move |_| q.push(UiAction::SubmitRunTask)
                            }),
                    )
                    .child(
                        button("Cancel", "h-8 rounded-lg border border-(--wtm-border) bg-(--wtm-card) px-4 text-[12.5px] text-(--wtm-ink) hover:bg-(--wtm-card-hover) cursor-pointer")
                            .on_click({
                                let q = actions.clone();
                                move |_| q.push(UiAction::CloseRunDialog)
                            }),
                    ),
            ),
    )
}
