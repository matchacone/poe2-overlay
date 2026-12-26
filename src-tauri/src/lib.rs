pub mod currency_exchange;
pub mod error;
pub mod gear_compare;
pub mod item_parser;
pub mod market_client;
pub mod overlay_shell;
pub mod price_check;

use std::sync::Arc;
use std::time::Duration;

use overlay_shell::window_tracker::{
    compute_window_state, create_platform_tracker, OverlayWindowState, PhysicalRect,
};
use overlay_shell::{HealthStatus, OverlayRuntimeState};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WebviewWindow};
use tracing_subscriber::EnvFilter;

pub const WINDOW_STATE_EVENT: &str = "overlay://window-state";

#[tauri::command]
fn health_check() -> HealthStatus {
    overlay_shell::build_health_status()
}

#[tauri::command]
fn get_window_state(state: State<'_, OverlayRuntimeState>) -> OverlayWindowState {
    state
        .window_state
        .lock()
        .map(|guard| guard.clone())
        .unwrap_or_default()
}

#[tauri::command]
fn set_demo_mode(
    enabled: bool,
    app: AppHandle,
    state: State<'_, OverlayRuntimeState>,
) -> OverlayWindowState {
    let overlay_hwnd = state.overlay_hwnd.lock().ok().and_then(|g| *g);
    let game = state.tracker.find_game_window();
    let foreground = state.tracker.foreground_hwnd();
    let next_state = compute_window_state(game.as_ref(), foreground, overlay_hwnd, enabled);

    if let Ok(mut guard) = state.window_state.lock() {
        *guard = next_state.clone();
    }

    if let Some(window) = app.get_webview_window("overlay") {
        apply_window_visibility(&window, next_state.overlay_visible);
    }

    let _ = app.emit(WINDOW_STATE_EVENT, &next_state);
    next_state
}

fn apply_window_bounds(window: &WebviewWindow, bounds: &PhysicalRect) {
    let _ = window.set_position(PhysicalPosition::new(bounds.x, bounds.y));
    let _ = window.set_size(PhysicalSize::new(bounds.width, bounds.height));
}

fn apply_window_visibility(window: &WebviewWindow, visible: bool) {
    if visible {
        let _ = window.show();
    } else {
        let _ = window.hide();
    }
}

fn spawn_window_monitor(app: AppHandle, window: WebviewWindow) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_millis(250));
        let mut last_bounds: Option<PhysicalRect> = None;
        let mut last_visible: Option<bool> = None;
        let mut last_state: Option<OverlayWindowState> = None;

        loop {
            interval.tick().await;

            let runtime = app.state::<OverlayRuntimeState>();
            let demo_mode = runtime
                .window_state
                .lock()
                .map(|g| g.demo_mode)
                .unwrap_or(true);
            let overlay_hwnd = runtime.overlay_hwnd.lock().ok().and_then(|g| *g);

            let game = runtime.tracker.find_game_window();
            let foreground = runtime.tracker.foreground_hwnd();

            if let Some(snapshot) = &game {
                if let Ok(mut hwnd_guard) = runtime.last_game_hwnd.lock() {
                    *hwnd_guard = Some(snapshot.hwnd);
                }
            }

            let next_state =
                compute_window_state(game.as_ref(), foreground, overlay_hwnd, demo_mode);

            if next_state.game_found {
                if let Some(bounds) = &next_state.bounds {
                    if last_bounds.as_ref() != Some(bounds) {
                        apply_window_bounds(&window, bounds);
                        last_bounds = Some(bounds.clone());
                    }
                }
            } else {
                last_bounds = None;
            }

            if last_visible != Some(next_state.overlay_visible) {
                apply_window_visibility(&window, next_state.overlay_visible);
                last_visible = Some(next_state.overlay_visible);
            }

            if last_state.as_ref() != Some(&next_state) {
                if let Ok(mut guard) = runtime.window_state.lock() {
                    *guard = next_state.clone();
                }
                let _ = app.emit(WINDOW_STATE_EVENT, &next_state);
                last_state = Some(next_state);
            }
        }
    });
}

pub fn run() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();

    let tracker: Arc<dyn overlay_shell::window_tracker::WindowTracker> =
        Arc::from(create_platform_tracker());
    let runtime_state = OverlayRuntimeState::new(tracker);

    tauri::Builder::default()
        .manage(runtime_state)
        .setup(|app| {
            if let Some(window) = app.get_webview_window("overlay") {
                #[cfg(windows)]
                {
                    if let Ok(raw_hwnd) = window.hwnd() {
                        let hwnd_val = raw_hwnd.0 as isize;
                        overlay_shell::win32::apply_overlay_window_styles(hwnd_val);
                        if let Ok(mut guard) =
                            app.state::<OverlayRuntimeState>().overlay_hwnd.lock()
                        {
                            *guard = Some(hwnd_val);
                        }
                    }
                }
                spawn_window_monitor(app.handle().clone(), window);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            health_check,
            get_window_state,
            set_demo_mode
        ])
        .run(tauri::generate_context!())
        .expect("error while running poe2-overlay");
}
