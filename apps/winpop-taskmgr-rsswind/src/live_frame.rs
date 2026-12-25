//! Frame presentation, action flushing, and wheel handling helpers for [`LiveApp`].

use std::time::Instant;

use rsswind::css::MediaEnv;
use rsswind::shell::{FramePresenter, execute_window_action, scroll_delta_to_offset};
use rsswind::ui::to_cursor_icon;
use winit::event::MouseScrollDelta;
use winit::event_loop::ActiveEventLoop;

use crate::actions::{UiAction, apply_action};
use crate::live::LiveApp;
use crate::live_helpers::{
    create_cpu_surface, find_node_by_element_id, log_frame_perf, present_cpu_fallback,
    theme_clear_color, virt_scroll_id_for_tab,
};
use crate::view;

const SCROLL_REBUILD_STEP_PX: f32 = 160.0;

impl LiveApp {
    pub(super) fn sync_media_env(&mut self) {
        let [lw, lh] = self.win_state.logical_size();
        self.state.list_viewport_h = (lh - 140.0).max(240.0);
        self.app.set_media_env(MediaEnv {
            viewport_width: lw,
            viewport_height: lh,
            prefers_dark: self.state.theme.is_dark(),
            ..MediaEnv::default()
        });
    }

    pub(super) fn rebuild_ui(&mut self, reason: &'static str) {
        let t0 = Instant::now();
        self.sync_media_env();
        let next =
            view::build_task_manager_view(&self.state, &self.apps, &mut self.icons, &self.actions);
        self.app.set_root(next);
        self.last_built_scroll_y = self.state.scroll_y_for_tab(self.state.tab);
        self.last_build_ms = t0.elapsed().as_secs_f32() * 1000.0;
        self.pending_reason = reason;
        if let Some(gpu) = &mut self.gpu {
            gpu.set_clear_color(theme_clear_color(self.state.theme));
        }
        self.win_state.request_redraw();
    }

    pub(super) fn flush_actions(&mut self) {
        let queued = self.actions.drain();
        if queued.is_empty() {
            return;
        }
        let mut focus_search = false;
        let mut needs_rebuild = false;
        for act in queued {
            if matches!(act, UiAction::FocusSearch) {
                focus_search = true;
            } else {
                let _ = apply_action(&mut self.state, act);
                needs_rebuild = true;
            }
        }
        if needs_rebuild {
            self.rebuild_ui("action");
        }
        if focus_search
            && let Some(id) = find_node_by_element_id(self.app.root(), "wtm-search-input")
        {
            self.app.set_focus(Some(id), true);
            self.pending_reason = "focus";
            self.win_state.request_redraw();
        }
    }

    pub(super) fn drain_window_actions(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(win) = self.window.as_deref() {
            for action in self.app.take_window_actions() {
                execute_window_action(action, win, event_loop);
            }
        }
    }

    pub(super) fn present_frame(&mut self) {
        let t_total = Instant::now();
        let [w, h] = self.win_state.physical_size;
        #[allow(clippy::cast_possible_truncation)]
        let dpi_scale = self.win_state.scale_factor as f32;
        let clear = theme_clear_color(self.state.theme);
        let _ = self.app.take_dirty();
        if self.app.ensure_display_list(w, h, dpi_scale, clear).is_err() {
            return;
        }
        let t_gpu = Instant::now();
        let mut presented_gpu = false;
        if let Some(gpu) = &mut self.gpu {
            gpu.set_clear_color(clear);
            if gpu.present(&self.app, w, h, self.win_state.scale_factor).is_ok() {
                presented_gpu = true;
            } else {
                eprintln!("GPU presenter failed; falling back to CPU rendering");
                self.gpu = None;
                self.cpu_surface = self.window.as_ref().and_then(create_cpu_surface);
            }
        }
        if !presented_gpu && let Some(surface) = &mut self.cpu_surface {
            present_cpu_fallback(&mut self.app, surface, w, h, dpi_scale, clear);
        }
        self.win_state.clear_dirty();
        self.frame_count += 1;
        log_frame_perf(
            self.perf_log,
            self.frame_count,
            self.pending_reason,
            self.last_build_ms,
            &self.app,
            t_gpu,
            t_total,
        );
        self.last_build_ms = 0.0;
    }

    pub(super) fn handle_wheel(&mut self, delta: MouseScrollDelta) {
        let [dx, dy] = scroll_delta_to_offset(delta, self.win_state.scale_factor);
        let [x, y] = self.pointer_logical;
        let Some((sid, offset)) = self.app.wheel_scroll(x, y, dx, dy).scrolled else {
            return;
        };
        let tab = self.state.tab;
        if let Some(id_str) = virt_scroll_id_for_tab(tab)
            && find_node_by_element_id(self.app.root(), id_str) == Some(sid)
        {
            self.state.set_scroll_y_for_tab(tab, offset[1]);
            if (offset[1] - self.last_built_scroll_y).abs() >= SCROLL_REBUILD_STEP_PX {
                self.rebuild_ui("scroll-window");
                return;
            }
        }
        self.pending_reason = "scroll";
        self.win_state.request_redraw();
    }

    pub(super) fn sync_cursor(&mut self) {
        let cur = self.app.cursor();
        if self.last_cursor != Some(cur) && let Some(win) = &self.window {
            win.set_cursor(to_cursor_icon(cur));
            self.last_cursor = Some(cur);
        }
    }
}
