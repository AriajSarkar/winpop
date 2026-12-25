#![deny(unsafe_code)]
//! Standalone interactive `Task Manager` ditto powered by `rsswind` + `winpop-telemetry`.
//!
//! Usage:
//! - Live GPU window (`vello_gpu` with `vello_cpu` fallback): `cargo run --release`
//! - Headless screenshot + full CSS/TW audit (`1920x1009`): `cargo run --release -- --headless-out out.png`
//! - Interactive self-test: `cargo run --release -- --self-test`

mod actions;
mod format;
mod gpu_check;
mod icons;
mod icons_png;
mod live;
mod live_frame;
mod live_helpers;
mod selftest;
mod state;
mod state_queries;
#[cfg(test)]
mod state_tests;
mod state_types;
mod styles;
mod view;
mod view_chrome;
mod view_footer_menu;
mod view_overlays;
mod view_perf;
mod view_process_rows;
mod view_processes;
mod view_tabs;

use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use rsswind::Color;
use rsswind::css::MediaEnv;
use rsswind::prelude::*;
use winpop_telemetry::TelemetryCollector;

use crate::actions::ActionQueue;
use crate::icons::{IconCache, load_remixicon_font_bytes, write_png_rgba8};
use crate::state::TaskMgrState;

const HEADLESS_W: u32 = 1920;
const HEADLESS_H: u32 = 1009;

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let args = parse_cli_args();
    let mut collector = TelemetryCollector::new();
    let apps = collector.apps();
    thread::sleep(Duration::from_millis(250));
    let snap = collector.sample();

    let mut icons = IconCache::new();
    let mut state = TaskMgrState::new(snap, HEADLESS_W);
    if let Some(first_multi) = state
        .snapshot
        .app_groups
        .iter()
        .find(|g| g.process_count > 1)
        .map(|g| g.key.clone())
        && args.expand_first
    {
        state.expanded_groups.insert(first_multi);
    }

    let sheet = styles::load_taskmgr_stylesheet()?;
    let actions = ActionQueue::new();
    let initial_root = view::build_task_manager_view(&state, &apps, &mut icons, &actions);
    let mut app = AppState::new(initial_root, sheet);
    if let Some(font_bytes) = load_remixicon_font_bytes() {
        app.register_font_bytes(font_bytes);
    } else {
        eprintln!("Warning: remixicon.ttf not found (set WINPOP_REMIXICON_TTF to enable icons)");
    }
    live::attach_global_shortcuts(&mut app, &actions);

    if args.self_test {
        return selftest::run_self_test(&apps, &mut icons, &mut state, &mut app, &actions);
    }

    if let Some(gpu_out) = args.gpu_check {
        return gpu_check::run_gpu_check(&gpu_out, &apps, &mut icons, &mut state, &mut app, &actions);
    }

    if let Some(out_path) = args.headless_out {
        #[allow(clippy::cast_precision_loss)]
        app.set_media_env(MediaEnv {
            viewport_width: HEADLESS_W as f32,
            viewport_height: HEADLESS_H as f32,
            prefers_dark: state.theme.is_dark(),
            ..MediaEnv::default()
        });
        let clear = Color::from_srgb_u8(24, 25, 28, 255);
        let frame = app.render_cpu(HEADLESS_W, HEADLESS_H, 1.0, clear)?;
        write_png_rgba8(&out_path, frame.width, frame.height, &frame.rgba)?;
        print_full_audit(&out_path, &state, &app, frame.width, frame.height, frame.rgba.len());
        return Ok(());
    }

    live::run_live(collector, apps, icons, state, app, actions)
}

fn print_full_audit(
    out_path: &std::path::Path,
    state: &TaskMgrState,
    app: &AppState,
    width: u32,
    height: u32,
    byte_len: usize,
) {
    let unexpanded = app.unexpanded_classes();
    let diags = app.diagnostics();
    println!("Rendered {width}x{height} ({byte_len} bytes) -> {}", out_path.display());
    println!(
        "Audit: {} live processes, {} app groups, {} unique unexpanded TW classes, {} unique CSS diagnostics",
        state.snapshot.cpu.processes_count,
        state.snapshot.app_groups.len(),
        unexpanded.len(),
        diags.len()
    );
    if !unexpanded.is_empty() {
        println!("Unexpanded TW classes ({}):", unexpanded.len());
        for cls in unexpanded {
            println!("  {cls}");
        }
    }
    if !diags.is_empty() {
        println!("CSS diagnostics ({}):", diags.len());
        for d in diags {
            println!("  [{:?}] {}: {} ({})", d.severity, d.property, d.value, d.message);
        }
    }
}

struct CliArgs {
    headless_out: Option<PathBuf>,
    gpu_check: Option<PathBuf>,
    self_test: bool,
    expand_first: bool,
}

fn parse_cli_args() -> CliArgs {
    let mut headless_out = None;
    let mut gpu_check = None;
    let mut self_test = false;
    let mut expand_first = false;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--headless-out" {
            headless_out = args.next().map(PathBuf::from);
        } else if arg == "--gpu-check" {
            gpu_check = args.next().map(PathBuf::from);
        } else if arg == "--self-test" {
            self_test = true;
        } else if arg == "--expand-first" {
            expand_first = true;
        }
    }
    CliArgs {
        headless_out,
        gpu_check,
        self_test,
        expand_first,
    }
}
