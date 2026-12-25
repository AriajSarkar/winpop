//! Multi-frame `vello_gpu` offscreen regression check: expand -> hover -> collapse -> hover.

use std::path::Path;

use rsswind::Color;
use rsswind::css::MediaEnv;
use rsswind::gpu::{GpuBackendPreference, GpuRenderer};
use rsswind::paint::DrawCommand;
use rsswind::prelude::*;
use winpop_telemetry::desktop_apps::DesktopAppIndex;

use crate::actions::{ActionQueue, UiAction, apply_action};
use crate::icons::{IconCache, load_remixicon_font_bytes, write_png_rgba8};
use crate::state::TaskMgrState;
use crate::view;

const GPU_W: u32 = 1280;
const GPU_H: u32 = 760;
const MAX_ICON_PX: f32 = 24.0;

/// Runs a multi-frame expand -> hover -> collapse -> hover cycle on the active GPU renderer,
/// asserts no stale oversized `DrawCommand::Image` commands appear, and saves the final frame.
///
/// # Errors
/// Returns an error if GPU initialization, rendering, PNG encoding, or image assertions fail.
pub fn run_gpu_check(
    out_path: &Path,
    apps: &DesktopAppIndex,
    icons: &mut IconCache,
    state: &mut TaskMgrState,
    app: &mut AppState,
    actions: &ActionQueue,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut gpu = GpuRenderer::new_headless(GpuBackendPreference::from_env(), GPU_W, GPU_H, None)?;
    if let Some(bytes) = load_remixicon_font_bytes() {
        let _ = gpu.register_font_bytes(bytes);
    }
    let info = gpu.adapter_info();
    println!(
        "GPU check adapter: {} ({:?}, {:?})",
        info.name, info.backend, gpu.render_path()
    );

    #[allow(clippy::cast_precision_loss)]
    app.set_media_env(MediaEnv {
        viewport_width: GPU_W as f32,
        viewport_height: GPU_H as f32,
        prefers_dark: state.theme.is_dark(),
        ..MediaEnv::default()
    });
    let clear = Color::from_srgb_u8(24, 25, 28, 255);
    let target_key = state
        .snapshot
        .app_groups
        .iter()
        .find(|g| g.name.to_lowercase().contains("visual studio code") && g.process_count > 1)
        .or_else(|| state.snapshot.app_groups.iter().find(|g| g.process_count > 1))
        .map(|g| g.key.clone())
        .ok_or("no multi-process group found for GPU check")?;
    println!("GPU check target group: {target_key}");

    let mut bad_imgs = Vec::new();
    let f1 = step_frame("f1-initial", &mut gpu, app, state, apps, icons, actions, clear, true, &mut bad_imgs)?;
    let _ = f1;

    let _ = apply_action(state, UiAction::ToggleGroup(target_key.clone()));
    let f2 = step_frame("f2-expanded", &mut gpu, app, state, apps, icons, actions, clear, true, &mut bad_imgs)?;
    let _ = f2;

    let _ = app.pointer_move(460.0, 240.0);
    let f3 = step_frame("f3-exp-hover", &mut gpu, app, state, apps, icons, actions, clear, false, &mut bad_imgs)?;
    let _ = f3;

    let _ = apply_action(state, UiAction::ToggleGroup(target_key));
    let f4 = step_frame("f4-collapsed", &mut gpu, app, state, apps, icons, actions, clear, true, &mut bad_imgs)?;
    let _ = f4;

    let _ = app.pointer_move(460.0, 310.0);
    let f5 = step_frame("f5-col-hover", &mut gpu, app, state, apps, icons, actions, clear, false, &mut bad_imgs)?;
    write_png_rgba8(out_path, f5.width, f5.height, &f5.rgba)?;

    let cpu = app.render_cpu(GPU_W, GPU_H, 1.0, clear)?;
    let major_diffs = f5
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(cpu.rgba.as_chunks::<4>().0)
        .filter(|(a, b)| {
            (0..3).any(|c| a[c].abs_diff(b[c]) > 48)
        })
        .count();
    println!(
        "GPU check saved {} ({}x{}); oversized_images={}; gpu_vs_cpu_diff(>48)={major_diffs}",
        out_path.display(),
        f5.width,
        f5.height,
        bad_imgs.len()
    );
    if !bad_imgs.is_empty() {
        return Err(format!("stale oversized DrawCommand::Image found: {bad_imgs:?}").into());
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn step_frame(
    label: &str,
    gpu: &mut GpuRenderer,
    app: &mut AppState,
    state: &TaskMgrState,
    apps: &DesktopAppIndex,
    icons: &mut IconCache,
    actions: &ActionQueue,
    clear: Color,
    rebuild_root: bool,
    bad_imgs: &mut Vec<String>,
) -> std::result::Result<rsswind::paint::RenderedFrame, Box<dyn std::error::Error>> {
    if rebuild_root {
        app.set_root(view::build_task_manager_view(state, apps, icons, actions));
    }
    let dl = app.ensure_display_list(GPU_W, GPU_H, 1.0, clear)?;
    let mut img_count = 0usize;
    for cmd in &dl.commands {
        if let DrawCommand::Image { rect, image, object_fit, .. } = cmd {
            img_count += 1;
            if rect.width > MAX_ICON_PX || rect.height > MAX_ICON_PX {
                bad_imgs.push(format!(
                    "{label}: rect=({:.1},{:.1},{:.1}x{:.1}) img={}x{} fit={object_fit:?}",
                    rect.x, rect.y, rect.width, rect.height, image.width, image.height
                ));
            }
        }
    }
    let frame = gpu.render_display_list_offscreen(dl, 1.0)?;
    let fstats = app.last_frame_stats();
    println!(
        "  [{label}] nodes={} imgs={img_count} sheet_rebuilt={} css={:.1}ms layout={:.1}ms dl={:.1}ms",
        fstats.node_count, fstats.stylesheet_rebuilt, fstats.css_ms, fstats.layout_ms, fstats.dl_ms
    );
    Ok(frame)
}
