mod bar_dock;
mod hook_cli;
mod integrations;
mod models;
mod push;
mod reply;
mod server;
mod state;
mod tray;
mod win32;

use bar_dock::BarDockController;
use models::{
    AppSettings, AppSnapshot, IncomingEvent, IntegrationStatus, RemotePushConfig, SessionStatus,
    ToolKind,
};
use state::{position_toast_window, spawn_reaper, SharedState};
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, State, WindowEvent};

pub fn run_hook_mode(args: &[String]) {
    hook_cli::run_hook_cli(args);
}

#[tauri::command]
fn get_snapshot(state: State<'_, SharedState>) -> AppSnapshot {
    state.snapshot()
}

#[tauri::command]
fn update_settings(
    app: AppHandle,
    state: State<'_, SharedState>,
    dock: State<'_, BarDockController>,
    settings: AppSettings,
) -> AppSnapshot {
    let corner = settings.toast_corner.clone();
    let edge_enabled = settings.bar_edge_snap_hide;
    let _ = state.update_settings(&app, settings);
    if let Some(toast) = app.get_webview_window("toast") {
        position_toast_window(&app, &toast, &corner);
    }
    if !edge_enabled {
        dock.set_edge_hidden(&app, &state, false);
        state.set_snapped_edge(&app, "none");
    } else {
        dock.snap_if_near_edge(&app, &state);
    }
    state.snapshot()
}

#[tauri::command]
fn dismiss_toast(app: AppHandle, state: State<'_, SharedState>, toast_id: String) -> AppSnapshot {
    state.dismiss_toast(&app, &toast_id)
}

#[tauri::command]
fn clear_session(
    app: AppHandle,
    state: State<'_, SharedState>,
    session_key: String,
) -> AppSnapshot {
    state.clear_session(&app, &session_key)
}

#[tauri::command]
fn clear_history(app: AppHandle, state: State<'_, SharedState>) -> AppSnapshot {
    state.clear_history(&app)
}

#[tauri::command]
fn focus_session(
    app: AppHandle,
    state: State<'_, SharedState>,
    tool: String,
    cwd: Option<String>,
    pid: Option<u32>,
    window_hint: Option<String>,
    session_key: Option<String>,
) -> bool {
    if let Some(key) = session_key {
        state.mark_session_read(&app, &key);
    }
    let kind = ToolKind::from_str_loose(&tool);
    win32::focus_tool_window(&kind, cwd.as_deref(), pid, window_hint.as_deref())
}

#[tauri::command]
fn set_bar_expanded(
    app: AppHandle,
    dock: State<'_, BarDockController>,
    expanded: bool,
    _item_count: usize,
    compact: Option<bool>,
) {
    if dock.is_hidden() {
        return;
    }
    if let Some(win) = app.get_webview_window("bar") {
        let mon = win.current_monitor().ok().flatten();
        let scale = mon.as_ref().map(|m| m.scale_factor()).unwrap_or(1.0);
        let is_compact = compact.unwrap_or(false) && !expanded;
        let (logical_w, logical_h): (f64, f64) = if expanded {
            (700.0, 496.0)
        } else if is_compact {
            (220.0, 24.0)
        } else {
            (368.0, 52.0)
        };
        let phys_w = (logical_w * scale) as u32;
        let phys_h = (logical_h * scale) as u32;

        dock.mark_programmatic_briefly();
        win32::set_no_activate(&win, !expanded);
        let _ = win.set_size(PhysicalSize::new(phys_w, phys_h));

        if let (Some(m), Ok(pos)) = (mon, win.outer_position()) {
            let work = m.work_area();
            let wx = work.position.x;
            let wy = work.position.y;
            let ww = work.size.width as i32;
            let wh = work.size.height as i32;
            let nx = pos.x.clamp(wx, (wx + ww - phys_w as i32).max(wx));
            let ny = pos.y.clamp(wy, (wy + wh - phys_h as i32).max(wy));
            if nx != pos.x || ny != pos.y {
                let _ = win.set_position(PhysicalPosition::new(nx, ny));
            }
        }
        if expanded {
            let _ = win.set_focus();
        }
    }
}

#[tauri::command]
fn mark_session_read(
    app: AppHandle,
    state: State<'_, SharedState>,
    session_key: String,
) -> AppSnapshot {
    state.mark_session_read(&app, &session_key)
}

#[tauri::command]
async fn send_reply(
    app: AppHandle,
    state: State<'_, SharedState>,
    session_key: String,
    text: String,
    auto_enter: bool,
) -> Result<String, String> {
    let trimmed = text.trim().to_string();
    if trimmed.is_empty() {
        return Err("发送内容不能为空".into());
    }
    let Some(session) = state.get_session(&session_key) else {
        return Err("找不到对应的活跃会话".into());
    };
    let tool = session.tool.clone();
    let cwd = session.cwd.clone();
    let pid = session.pid;
    let hint = session.window_hint.clone();
    let text_for_paste = trimmed.clone();

    let note = tauri::async_runtime::spawn_blocking(move || {
        reply::send_via_window_paste(
            &tool,
            cwd.as_deref(),
            pid,
            hint.as_deref(),
            &text_for_paste,
            auto_enter,
        )
    })
    .await
    .map_err(|e| e.to_string())??;

    state.record_user_reply(&app, &session_key, &trimmed, note.clone());
    Ok(note)
}

#[tauri::command]
fn open_windows_notification_settings() {
    reply::open_windows_notification_settings();
}

#[tauri::command]
fn set_bar_edge_hidden(
    app: AppHandle,
    state: State<'_, SharedState>,
    dock: State<'_, BarDockController>,
    hidden: bool,
) {
    dock.set_edge_hidden(&app, &state, hidden);
}

#[tauri::command]
fn reset_bar_position(
    app: AppHandle,
    state: State<'_, SharedState>,
    dock: State<'_, BarDockController>,
) -> AppSnapshot {
    dock.set_edge_hidden(&app, &state, false);
    if let Some(bar) = app.get_webview_window("bar") {
        dock.mark_programmatic_briefly();
        position_bar_top_center(&bar);
        dock.init_anchor(&bar);
    }
    state.clear_bar_position(&app)
}

#[tauri::command]
fn open_settings_window(app: AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

#[tauri::command]
fn hide_bar_window(app: AppHandle) {
    if let Some(w) = app.get_webview_window("bar") {
        let _ = w.hide();
    }
}

#[tauri::command]
fn simulate_event(
    app: AppHandle,
    state: State<'_, SharedState>,
    event: IncomingEvent,
) -> AppSnapshot {
    state.ingest_event(&app, event)
}

#[tauri::command]
fn list_integrations() -> Vec<IntegrationStatus> {
    integrations::list_integrations()
}

#[tauri::command]
fn install_integration(
    state: State<'_, SharedState>,
    id: String,
) -> Result<Vec<IntegrationStatus>, String> {
    integrations::install_integration(&id, state.port())
}

#[tauri::command]
fn uninstall_integration(id: String) -> Result<Vec<IntegrationStatus>, String> {
    integrations::uninstall_integration(&id)
}

#[tauri::command]
fn restore_backup(id: String) -> Result<Vec<IntegrationStatus>, String> {
    integrations::restore_backup(&id)
}

#[tauri::command]
fn install_all_detected(state: State<'_, SharedState>) -> Result<Vec<IntegrationStatus>, String> {
    integrations::install_all_detected(state.port())
}

#[tauri::command]
fn get_autostart() -> bool {
    win32::get_autostart()
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<bool, String> {
    win32::set_autostart(enabled)
}

#[tauri::command]
async fn test_remote_push(config: RemotePushConfig) -> Result<String, String> {
    push::send_remote_push(
        &config,
        &SessionStatus::WaitingInput,
        "AI Pulse 远程推送测试",
        "恭喜！你的离席手机/IM 补发通道已连通。",
    )
    .await?;
    Ok("测试推送已发送成功".into())
}

fn position_bar_top_center(win: &tauri::WebviewWindow) {
    if let Ok(Some(monitor)) = win.primary_monitor() {
        let work = monitor.work_area();
        let scale = monitor.scale_factor();
        let bar_w = (368.0 * scale) as i32;
        let x = work.position.x + (work.size.width as i32 - bar_w) / 2;
        let y = work.position.y + (10.0 * scale) as i32;
        let _ = win.set_position(PhysicalPosition::new(x, y));
    }
}

fn position_bar_initial(win: &tauri::WebviewWindow, saved_x: Option<i32>, saved_y: Option<i32>) {
    if let (Some(x), Some(y)) = (saved_x, saved_y) {
        if let Ok(monitors) = win.available_monitors() {
            let valid = monitors.iter().any(|m| {
                let w = m.work_area();
                x >= w.position.x - 100
                    && x < w.position.x + w.size.width as i32 - 40
                    && y >= w.position.y - 20
                    && y < w.position.y + w.size.height as i32 - 20
            });
            if valid {
                let _ = win.set_position(PhysicalPosition::new(x, y));
                return;
            }
        }
    }
    position_bar_top_center(win);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shared_state = SharedState::new();
    let dock_ctrl = BarDockController::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("settings") {
                let _ = w.show();
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .manage(shared_state.clone())
        .manage(dock_ctrl.clone())
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            update_settings,
            dismiss_toast,
            clear_session,
            clear_history,
            focus_session,
            mark_session_read,
            send_reply,
            open_windows_notification_settings,
            set_bar_expanded,
            set_bar_edge_hidden,
            reset_bar_position,
            open_settings_window,
            hide_bar_window,
            simulate_event,
            list_integrations,
            install_integration,
            uninstall_integration,
            restore_backup,
            install_all_detected,
            get_autostart,
            set_autostart,
            test_remote_push
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            let _ = integrations::ensure_runtime_scripts();
            let init_settings = shared_state.snapshot().settings;

            if let Some(bar) = app.get_webview_window("bar") {
                let _ = bar.set_shadow(false);
                position_bar_initial(&bar, init_settings.bar_x, init_settings.bar_y);
                dock_ctrl.init_anchor(&bar);
                win32::mark_no_activate_toolwindow(&bar);
                if init_settings.bar_visible {
                    win32::show_without_focus(&bar);
                } else {
                    let _ = bar.hide();
                }
                if init_settings.bar_edge_snap_hide {
                    dock_ctrl.snap_if_near_edge(&handle, &shared_state);
                }
                let st = shared_state.clone();
                let dc = dock_ctrl.clone();
                let app_h = handle.clone();
                bar.on_window_event(move |event| {
                    if let WindowEvent::Moved(pos) = event {
                        dc.on_bar_moved(app_h.clone(), st.clone(), *pos);
                    }
                });
            }

            if let Some(toast) = app.get_webview_window("toast") {
                let _ = toast.set_shadow(false);
                position_toast_window(&handle, &toast, &init_settings.toast_corner);
                win32::mark_no_activate_toolwindow(&toast);
                let _ = toast.hide();
            }

            if let Some(settings) = app.get_webview_window("settings") {
                win32::apply_dark_rounded_frame(&settings);
                let s_win = settings.clone();
                settings.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = s_win.hide();
                    }
                });
            }

            tray::setup_tray(&handle, shared_state.clone())?;
            server::spawn_server(handle.clone(), shared_state.clone());
            spawn_reaper(handle, shared_state.clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running AI Pulse");
}
