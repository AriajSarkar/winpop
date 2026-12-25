//! Shared helpers for the live shell: shortcuts, node lookup, and `softbuffer` CPU fallback.

use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Instant;

use rsswind::gpu::{GpuBackend, GpuBackendPreference, recommended_icd_hint};
use rsswind::prelude::*;
use rsswind::shell::{FramePresenter, ShellPresenter};
use rsswind::ui::{KeyCode, Node};
use rsswind::{Color, NodeId};
use winit::window::Window;

use crate::actions::{ActionQueue, UiAction};
use crate::state::{NavTab, ThemeMode};

/// Element ID of the active tab's virtualized scroll container, if any.
#[must_use]
pub const fn virt_scroll_id_for_tab(tab: NavTab) -> Option<&'static str> {
    match tab {
        NavTab::Processes => Some("wtm-processes-scroll"),
        NavTab::Details => Some("wtm-details-scroll"),
        NavTab::Services => Some("wtm-services-scroll"),
        _ => None,
    }
}

/// Logs per-frame timing metrics when `WINPOP_PERF` is enabled and non-zero.
pub fn log_frame_perf(
    enabled: bool,
    frame_count: u64,
    reason: &str,
    build_ms: f32,
    app: &AppState,
    t_gpu: Instant,
    t_total: Instant,
) {
    if !enabled {
        return;
    }
    let st = app.last_frame_stats();
    let gpu_ms = t_gpu.elapsed().as_secs_f32() * 1000.0;
    let total_ms = t_total.elapsed().as_secs_f32() * 1000.0;
    println!(
        "[perf] #{frame_count} reason={reason} build={build_ms:.1}ms css={:.1}ms layout={:.1}ms present={gpu_ms:.1}ms total={total_ms:.1}ms nodes={} sheet_rebuilt={}",
        st.css_ms, st.layout_ms, st.node_count, st.stylesheet_rebuilt
    );
}

/// Returns the background clear color matching `--wtm-mica` in `index.css`.
#[must_use]
pub fn theme_clear_color(theme: ThemeMode) -> Color {
    match theme {
        ThemeMode::Dark => Color::from_srgb_u8(24, 25, 28, 255),
        ThemeMode::Light => Color::from_srgb_u8(243, 244, 246, 255),
    }
}

pub type CpuSurface = softbuffer::Surface<Arc<Window>, Arc<Window>>;

/// Attempts hardware GPU (`vello_gpu`) attachment first using `RSSWIND_GPU` (default `LowPower`),
/// falling back to `softbuffer` + `vello_cpu` when requested or unavailable.
pub fn attach_presenter(win: &Arc<Window>, clear: Color) -> (Option<ShellPresenter>, Option<CpuSurface>) {
    let pref = GpuBackendPreference::from_env();
    if pref.primary == GpuBackend::CpuFallback {
        println!(
            "Presenter: CPU fallback (RSSWIND_GPU requested {:?})",
            pref.primary
        );
        return (None, create_cpu_surface(win));
    }
    if std::env::var_os("VK_LOADER_DRIVERS_SELECT").is_none()
        && std::env::var_os("VK_DRIVER_FILES").is_none()
        && let Some(hint) = recommended_icd_hint(pref.power_preference)
    {
        println!("Tip: set VK_LOADER_DRIVERS_SELECT={hint} to skip unused secondary Vulkan ICDs");
    }
    let mut presenter = ShellPresenter::new(pref, clear);
    if presenter.attach_window(Arc::clone(win)).is_ok() {
        if let Some(info) = presenter.adapter_info() {
            println!(
                "Presenter: {:?} | GPU: {} ({:?}, {:?}, power={:?})",
                presenter.render_path(),
                info.name,
                info.kind,
                info.backend,
                pref.power_preference
            );
        } else {
            println!("Presenter: {:?}", presenter.render_path());
        }
        (Some(presenter), None)
    } else {
        println!("Presenter: CPU fallback (softbuffer + vello_cpu)");
        (None, create_cpu_surface(win))
    }
}

/// Attaches the global keyboard shortcut handler (`Ctrl+F`, `Escape`).
pub fn attach_global_shortcuts(app: &mut AppState, actions: &ActionQueue) {
    let q = actions.clone();
    app.set_on_key(move |ev| {
        if ev.ctrl && matches!(ev.key, KeyCode::Char('f' | 'F')) {
            q.push(UiAction::FocusSearch);
            return true;
        }
        if ev.key == KeyCode::Escape {
            q.push(UiAction::CloseOverlays);
            return true;
        }
        false
    });
}

/// Recursively locates a node ID by its HTML-style `id(...)` attribute.
#[must_use]
pub fn find_node_by_element_id(node: &Node, target: &str) -> Option<NodeId> {
    if node.element_id.as_deref() == Some(target) {
        return Some(node.node_id);
    }
    for child in &node.children {
        if let Some(found) = find_node_by_element_id(child, target) {
            return Some(found);
        }
    }
    None
}

/// Creates a `softbuffer` surface used only if the hardware GPU presenter fails to attach.
#[must_use]
pub fn create_cpu_surface(win: &Arc<Window>) -> Option<softbuffer::Surface<Arc<Window>, Arc<Window>>> {
    let ctx = softbuffer::Context::new(Arc::clone(win)).ok()?;
    softbuffer::Surface::new(&ctx, Arc::clone(win)).ok()
}

/// Renders `app` via `vello_cpu` into a `softbuffer` window surface.
pub fn present_cpu_fallback(
    app: &mut AppState,
    surface: &mut softbuffer::Surface<Arc<Window>, Arc<Window>>,
    width: u32,
    height: u32,
    dpi_scale: f32,
    clear: Color,
) {
    let (Some(nw), Some(nh)) = (NonZeroU32::new(width), NonZeroU32::new(height)) else {
        return;
    };
    let Ok(frame) = app.render_cpu(width, height, dpi_scale, clear) else {
        return;
    };
    if surface.resize(nw, nh).is_err() {
        return;
    }
    let Ok(mut buf) = surface.buffer_mut() else {
        return;
    };
    for (dst, px) in buf.iter_mut().zip(frame.rgba.as_chunks::<4>().0) {
        *dst = (u32::from(px[0]) << 16) | (u32::from(px[1]) << 8) | u32::from(px[2]);
    }
    let _ = buf.present();
}
