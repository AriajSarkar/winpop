//! Interactive `winit` live window shell using `vello_gpu` (`ShellPresenter`) with CPU fallback.

use std::sync::Arc;
use std::time::{Duration, Instant};

use rsswind::prelude::*;
use rsswind::shell::{
    FramePresenter, ShellPresenter, WindowConfig, WindowState, convert_winit_key,
};
use winpop_telemetry::TelemetryCollector;
use winpop_telemetry::desktop_apps::DesktopAppIndex;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, Ime, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::ModifiersState;
use winit::window::{Window, WindowId};

use crate::actions::ActionQueue;
use crate::icons::IconCache;
pub use crate::live_helpers::{attach_global_shortcuts, find_node_by_element_id};
use crate::live_helpers::{CpuSurface, attach_presenter, theme_clear_color};
use crate::state::TaskMgrState;

const LIVE_W: f64 = 1280.0;
const LIVE_H: f64 = 760.0;

/// Launches the live interactive Task Manager window.
///
/// # Errors
/// Returns a shell or event-loop error if window creation fails.
pub fn run_live(
    collector: TelemetryCollector,
    apps: Arc<DesktopAppIndex>,
    icons: IconCache,
    state: TaskMgrState,
    app: AppState,
    actions: ActionQueue,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let config = WindowConfig {
        title: "Task Manager".to_owned(),
        logical_width: LIVE_W,
        logical_height: LIVE_H,
        scale_factor: 1.0,
        decorations: false,
    };
    let event_loop = EventLoop::new()?;
    let mut live = LiveApp {
        win_state: WindowState::from_config(&config),
        config,
        window: None,
        gpu: None,
        cpu_surface: None,
        collector,
        apps,
        icons,
        state,
        app,
        actions,
        modifiers: ModifiersState::empty(),
        pointer_logical: [0.0, 0.0],
        last_sample: Instant::now(),
        last_cursor: None,
        last_built_scroll_y: 0.0,
        perf_log: std::env::var_os("WINPOP_PERF").is_some_and(|v| v != "0"),
        frame_count: 0,
        pending_reason: "startup",
        last_build_ms: 0.0,
    };
    event_loop.run_app(&mut live)?;
    Ok(())
}

pub(super) struct LiveApp {
    pub(super) config: WindowConfig,
    pub(super) win_state: WindowState,
    pub(super) window: Option<Arc<Window>>,
    pub(super) gpu: Option<ShellPresenter>,
    pub(super) cpu_surface: Option<CpuSurface>,
    pub(super) collector: TelemetryCollector,
    pub(super) apps: Arc<DesktopAppIndex>,
    pub(super) icons: IconCache,
    pub(super) state: TaskMgrState,
    pub(super) app: AppState,
    pub(super) actions: ActionQueue,
    pub(super) modifiers: ModifiersState,
    pub(super) pointer_logical: [f32; 2],
    pub(super) last_sample: Instant,
    pub(super) last_cursor: Option<rsswind::ir::CursorKind>,
    pub(super) last_built_scroll_y: f32,
    pub(super) perf_log: bool,
    pub(super) frame_count: u64,
    pub(super) pending_reason: &'static str,
    pub(super) last_build_ms: f32,
}

impl ApplicationHandler for LiveApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title(&self.config.title)
            .with_decorations(self.config.decorations)
            .with_inner_size(LogicalSize::new(
                self.config.logical_width,
                self.config.logical_height,
            ));
        let Ok(win) = event_loop.create_window(attrs).map(Arc::new) else {
            event_loop.exit();
            return;
        };
        win.set_ime_allowed(true);
        let (gpu, cpu_surface) = attach_presenter(&win, theme_clear_color(self.state.theme));
        self.gpu = gpu;
        self.cpu_surface = cpu_surface;
        let size = win.inner_size();
        self.win_state.scale_factor_changed(win.scale_factor());
        self.win_state.resize(size.width.max(1), size.height.max(1));
        if let Some(gpu) = &mut self.gpu {
            let _ = gpu.resize(size.width.max(1), size.height.max(1), self.win_state.scale_factor);
        }
        self.window = Some(win);
        self.rebuild_ui("init");
        if let Some(win) = &self.window {
            win.request_redraw();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(sz)
                if self.win_state.resize(sz.width.max(1), sz.height.max(1)) =>
            {
                if let Some(gpu) = &mut self.gpu {
                    let _ =
                        gpu.resize(sz.width.max(1), sz.height.max(1), self.win_state.scale_factor);
                }
                self.sync_media_env();
                self.pending_reason = "resize";
                self.win_state.request_redraw();
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. }
                if self.win_state.scale_factor_changed(scale_factor) =>
            {
                let [w, h] = self.win_state.physical_size;
                if let Some(gpu) = &mut self.gpu {
                    let _ = gpu.resize(w, h, scale_factor);
                }
                self.sync_media_env();
                self.pending_reason = "dpi";
                self.win_state.request_redraw();
            }
            WindowEvent::ModifiersChanged(mods) => self.modifiers = mods.state(),
            WindowEvent::Ime(Ime::Preedit(text, cur)) => {
                let _ = self.app.set_preedit(text, cur);
                self.pending_reason = "ime";
                self.win_state.request_redraw();
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                let _ = self.app.insert_text(&text);
                self.flush_actions();
            }
            WindowEvent::CursorMoved { position, .. } => {
                let p = position.to_logical::<f32>(self.win_state.scale_factor);
                self.pointer_logical = [p.x, p.y];
                if self.app.pointer_move(p.x, p.y).needs_redraw {
                    self.pending_reason = "hover";
                    self.win_state.request_redraw();
                }
                self.sync_cursor();
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                let [x, y] = self.pointer_logical;
                let res = if state == ElementState::Pressed {
                    self.app.pointer_down(x, y)
                } else {
                    self.app.pointer_up(x, y)
                };
                if res.needs_redraw {
                    self.pending_reason = "click";
                    self.win_state.request_redraw();
                }
                self.flush_actions();
                self.drain_window_actions(event_loop);
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => {
                let [x, y] = self.pointer_logical;
                if self.app.pointer_right_click(x, y).needs_redraw {
                    self.pending_reason = "rclick";
                    self.win_state.request_redraw();
                }
                self.flush_actions();
            }
            WindowEvent::MouseWheel { delta, .. } => self.handle_wheel(delta),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let key_ev = convert_winit_key(&event, self.modifiers);
                if self.app.handle_key_event(&key_ev).needs_redraw {
                    self.pending_reason = "key";
                    self.win_state.request_redraw();
                }
                self.flush_actions();
                self.drain_window_actions(event_loop);
            }
            WindowEvent::RedrawRequested
                if self.win_state.should_redraw() || self.app.is_dirty() =>
            {
                self.present_frame();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.paused {
            event_loop.set_control_flow(ControlFlow::Wait);
        } else {
            let interval = Duration::from_millis(self.state.refresh_ms);
            if self.last_sample.elapsed() >= interval {
                let snap = self.collector.sample();
                self.state.ingest_snapshot(snap);
                self.last_sample = Instant::now();
                self.rebuild_ui("tick");
            }
            event_loop.set_control_flow(ControlFlow::WaitUntil(self.last_sample + interval));
        }
        if (self.win_state.should_redraw() || self.app.is_dirty())
            && let Some(win) = &self.window
        {
            win.request_redraw();
        }
    }
}
