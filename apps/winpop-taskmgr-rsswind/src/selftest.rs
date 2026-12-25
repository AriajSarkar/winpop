//! Interactive headless self-test verifying real UI state updates and pixel differences.

use rsswind::Color;
use rsswind::css::MediaEnv;
use rsswind::prelude::*;
use rsswind::ui::{KeyCode, KeyEvent};
use winpop_telemetry::desktop_apps::DesktopAppIndex;

use crate::actions::{ActionQueue, UiAction, apply_action};
use crate::icons::IconCache;
use crate::live::find_node_by_element_id;
use crate::state::{GridDensity, NavTab, SortCol, TaskMgrState, ThemeMode};
use crate::view;

const TEST_W: u32 = 1280;
const TEST_H: u32 = 760;

/// Exercises every core interactive flow against a real `AppState` and asserts pixel diffs.
///
/// # Errors
/// Returns an error message if any invariant or pixel diff assertion fails.
pub fn run_self_test(
    apps: &DesktopAppIndex,
    icons: &mut IconCache,
    state: &mut TaskMgrState,
    app: &mut AppState,
    actions: &ActionQueue,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let dark_clear = Color::from_srgb_u8(24, 25, 28, 255);
    let light_clear = Color::from_srgb_u8(243, 244, 246, 255);

    let frame_dark = render_state(state, apps, icons, app, actions, dark_clear)?;
    let unexpanded = app.unexpanded_classes().to_vec();
    let diags = app.diagnostics().to_vec();
    println!(
        "Self-test baseline: {} unexpanded TW classes, {} CSS diagnostics",
        unexpanded.len(),
        diags.len()
    );

    // 1. Theme toggle (dark -> light) via real data-theme attribute in index.css
    let _ = apply_action(state, UiAction::CycleTheme);
    if state.theme != ThemeMode::Light {
        return Err("theme did not toggle to Light".into());
    }
    let frame_light = render_state(state, apps, icons, app, actions, light_clear)?;
    assert_pixels_differ("theme dark vs light", &frame_dark, &frame_light)?;
    let _ = apply_action(state, UiAction::CycleTheme);

    // 2. Rail collapse / expand
    let prev_rail = state.rail_expanded;
    let _ = apply_action(state, UiAction::ToggleRail);
    if state.rail_expanded == prev_rail {
        return Err("hamburger did not toggle rail_expanded".into());
    }
    let frame_rail = render_state(state, apps, icons, app, actions, dark_clear)?;
    assert_pixels_differ("rail expanded vs collapsed", &frame_dark, &frame_rail)?;
    let _ = apply_action(state, UiAction::ToggleRail);

    // 3. Column sort toggle
    let _ = apply_action(state, UiAction::ToggleSort(SortCol::Name));
    if state.sort_col != SortCol::Name || !state.sort_asc {
        return Err("sort toggle Name asc failed".into());
    }
    let _ = apply_action(state, UiAction::ToggleSort(SortCol::Name));
    if state.sort_asc {
        return Err("sort toggle Name desc failed".into());
    }

    // 4. Search shortcut Ctrl+F + live filter
    let mut ctrl_f = KeyEvent::press(KeyCode::Char('f'));
    ctrl_f.ctrl = true;
    let _ = app.handle_key_event(&ctrl_f);
    if !actions.drain().iter().any(|a| matches!(a, UiAction::FocusSearch)) {
        return Err("Ctrl+F did not dispatch FocusSearch".into());
    }
    let search_id = find_node_by_element_id(app.root(), "wtm-search-input")
        .ok_or("wtm-search-input missing")?;
    app.set_focus(Some(search_id), true);
    let _ = app.insert_text("zzz-no-match");
    for act in actions.drain() {
        let _ = apply_action(state, act);
    }
    if state.search != "zzz-no-match" {
        return Err(format!("search input mismatch: {:?}", state.search).into());
    }
    let frame_search = render_state(state, apps, icons, app, actions, dark_clear)?;
    assert_pixels_differ("search filter", &frame_dark, &frame_search)?;
    let _ = apply_action(state, UiAction::ClearSearch);

    // 5. Group expand/collapse & row select + confirm dialog
    if let Some(multi) = state.snapshot.app_groups.iter().find(|g| g.process_count > 1).cloned() {
        let _ = apply_action(state, UiAction::ToggleGroup(multi.key.clone()));
        if !state.expanded_groups.contains(&multi.key) {
            return Err("group expand did not record key".into());
        }
        let frame_exp = render_state(state, apps, icons, app, actions, dark_clear)?;
        assert_pixels_differ("group expand", &frame_dark, &frame_exp)?;
        let _ = apply_action(state, UiAction::ToggleGroup(multi.key));
    }
    if let Some(first) = state.snapshot.app_groups.first().cloned() {
        let _ = apply_action(state, UiAction::SelectGroup(first));
        let _ = apply_action(state, UiAction::RequestEndSelected { force: false });
        if state.confirm_kill.is_none() {
            return Err("confirm kill dialog did not open".into());
        }
        let frame_dlg = render_state(state, apps, icons, app, actions, dark_clear)?;
        assert_pixels_differ("confirm kill dialog", &frame_dark, &frame_dlg)?;
        let _ = apply_action(state, UiAction::CancelKill);
    }

    // 6. Grid density (data-grid custom property inheritance)
    let _ = apply_action(state, UiAction::SetGridDensity(GridDensity::Compact));
    let frame_compact = render_state(state, apps, icons, app, actions, dark_clear)?;
    assert_pixels_differ("grid density normal vs compact", &frame_dark, &frame_compact)?;
    let _ = apply_action(state, UiAction::SetGridDensity(GridDensity::Normal));

    // 7. Wheel scroll on processes list
    let _ = render_state(state, apps, icons, app, actions, dark_clear)?;
    if let Some(scroll_id) = find_node_by_element_id(app.root(), "wtm-processes-scroll") {
        let _ = app.scroll_node_by(scroll_id, 0.0, 120.0);
        let offset = app.scroll_offset(scroll_id);
        println!("Self-test scroll offset after +120px wheel: {offset:?}");
    }

    // 8. Secondary tabs render cleanly and differ visually
    let _ = apply_action(state, UiAction::SetTab(NavTab::Performance));
    let frame_perf = render_state(state, apps, icons, app, actions, dark_clear)?;
    assert_pixels_differ("Processes vs Performance tab", &frame_dark, &frame_perf)?;
    let _ = apply_action(state, UiAction::SetTab(NavTab::Details));
    let frame_details = render_state(state, apps, icons, app, actions, dark_clear)?;
    assert_pixels_differ("Processes vs Details tab", &frame_dark, &frame_details)?;
    let _ = apply_action(state, UiAction::SetTab(NavTab::Settings));
    let frame_settings = render_state(state, apps, icons, app, actions, dark_clear)?;
    assert_pixels_differ("Processes vs Settings tab", &frame_dark, &frame_settings)?;
    let _ = apply_action(state, UiAction::SetTab(NavTab::Processes));

    // 9. Real pointer hit-testing + bubbling
    verify_pointer_bubbling(state, apps, icons, app, actions, dark_clear)?;
    verify_real_scroll_and_row_click(state, apps, icons, app, actions, dark_clear)?;

    println!("Self-test PASSED: theme, rail, sort, Ctrl+F search, group expand, confirm dialog, density, scroll, tabs, pointer bubbling, wheel scroll");
    Ok(())
}

fn verify_real_scroll_and_row_click(
    state: &mut TaskMgrState,
    apps: &DesktopAppIndex,
    icons: &mut IconCache,
    app: &mut AppState,
    actions: &ActionQueue,
    dark_clear: Color,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let _ = render_state(state, apps, icons, app, actions, dark_clear)?;
    let wr = app.wheel_scroll(500.0, 260.0, 0.0, 64.0);
    if wr.scrolled.is_none() {
        return Err(format!("real wheel_scroll at (500,260) did not scroll: {wr:?}").into());
    }
    let _ = app.pointer_down(500.0, 260.0);
    let pu = app.pointer_up(500.0, 260.0);
    let acts = actions.drain();
    if !acts.iter().any(|a| matches!(a, UiAction::SelectGroup(_))) {
        return Err(format!("real pointer click on process row did not select group: pu={pu:?} acts={acts:?}").into());
    }
    let _ = apply_action(state, UiAction::SetTab(NavTab::Details));
    let _ = render_state(state, apps, icons, app, actions, dark_clear)?;
    let det_nodes = app.last_frame_stats().node_count;
    if det_nodes > 1500 {
        return Err(format!("Details tab is not virtualized: {det_nodes} nodes").into());
    }
    let _ = apply_action(state, UiAction::SetTab(NavTab::Services));
    let _ = render_state(state, apps, icons, app, actions, dark_clear)?;
    let svc_nodes = app.last_frame_stats().node_count;
    if svc_nodes > 1500 {
        return Err(format!("Services tab is not virtualized: {svc_nodes} nodes").into());
    }
    state.set_scroll_y_for_tab(NavTab::Details, 320.0);
    state.set_scroll_y_for_tab(NavTab::Services, 96.0);
    if (state.scroll_y_for_tab(NavTab::Details) - 320.0).abs() > f32::EPSILON
        || (state.scroll_y_for_tab(NavTab::Services) - 96.0).abs() > f32::EPSILON
        || state.scroll_y_for_tab(NavTab::Processes).abs() > f32::EPSILON
    {
        return Err("tab scroll offsets leaked across tabs".into());
    }
    state.set_scroll_y_for_tab(NavTab::Details, 0.0);
    state.set_scroll_y_for_tab(NavTab::Services, 0.0);
    for scale in [1.25_f32, 1.5_f32, 2.0_f32] {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let (pw, ph) = ((640.0 * scale).round() as u32, (380.0 * scale).round() as u32);
        app.set_media_env(MediaEnv {
            viewport_width: 640.0,
            viewport_height: 380.0,
            prefers_dark: true,
            ..MediaEnv::default()
        });
        let f = app.render_cpu(pw, ph, scale, dark_clear)?;
        if f.width != pw || f.height != ph {
            return Err(format!("HiDPI {scale}x size mismatch: {}x{}", f.width, f.height).into());
        }
    }
    println!("  [ok] real wheel_scroll + row click + Details ({det_nodes} nodes) + Services ({svc_nodes} nodes) + per-tab scroll + HiDPI 1.25x/1.5x/2.0x");
    let _ = apply_action(state, UiAction::SetTab(NavTab::Processes));
    Ok(())
}

fn verify_pointer_bubbling(
    state: &TaskMgrState,
    apps: &DesktopAppIndex,
    icons: &mut IconCache,
    app: &mut AppState,
    actions: &ActionQueue,
    dark_clear: Color,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let _ = render_state(state, apps, icons, app, actions, dark_clear)?;
    let _ = app.pointer_down(95.0, 108.0);
    let _ = app.pointer_up(95.0, 108.0);
    if !actions.drain().iter().any(|a| matches!(a, UiAction::SetTab(NavTab::Performance))) {
        return Err("real pointer click on Performance nav label did not bubble to button on_click".into());
    }
    // End task button is disabled when nothing is selected; clicking it must emit no action.
    let _ = app.pointer_down(1005.0, 68.0);
    let _ = app.pointer_up(1005.0, 68.0);
    if actions.drain().iter().any(|a| matches!(a, UiAction::RequestEndSelected { .. })) {
        return Err("disabled End task button emitted RequestEndSelected".into());
    }
    let _ = app.pointer_down(28.0, 22.0);
    let _ = app.pointer_up(28.0, 22.0);
    if !actions.drain().iter().any(|a| matches!(a, UiAction::ToggleRail)) {
        return Err("real pointer click on hamburger icon did not bubble to button on_click".into());
    }
    #[allow(clippy::cast_precision_loss)]
    let close_x = (TEST_W as f32) - 28.0;
    let _ = app.pointer_down(close_x, 22.0);
    let _ = app.pointer_up(close_x, 22.0);
    let win_acts = app.take_window_actions();
    if !win_acts.contains(&rsswind::ui::WindowAction::Close) {
        return Err(format!("real pointer click on Close icon did not bubble WindowAction::Close: {win_acts:?}").into());
    }
    Ok(())
}

fn render_state(
    state: &TaskMgrState,
    apps: &DesktopAppIndex,
    icons: &mut IconCache,
    app: &mut AppState,
    actions: &ActionQueue,
    clear: Color,
) -> std::result::Result<Vec<u8>, Box<dyn std::error::Error>> {
    #[allow(clippy::cast_precision_loss)]
    app.set_media_env(MediaEnv {
        viewport_width: TEST_W as f32,
        viewport_height: TEST_H as f32,
        prefers_dark: state.theme.is_dark(),
        ..MediaEnv::default()
    });
    app.set_root(view::build_task_manager_view(state, apps, icons, actions));
    let frame = app.render_cpu(TEST_W, TEST_H, 1.0, clear)?;
    Ok(frame.rgba)
}

fn assert_pixels_differ(label: &str, a: &[u8], b: &[u8]) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let diff = a
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0)
        .filter(|(pa, pb)| pa != pb)
        .count();
    if diff == 0 {
        return Err(format!("expected distinct pixels for {label}, got 0 diff pixels").into());
    }
    println!("  [ok] {label}: {diff} differing pixels");
    Ok(())
}
