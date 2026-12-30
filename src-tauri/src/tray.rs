use crate::models::{IncomingEvent, SessionStatus};
use crate::state::SharedState;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

const TRAY_ID: &str = "ai-pulse-tray";

fn status_rgb(status: &SessionStatus) -> ([u8; 3], [u8; 3]) {
    match status {
        SessionStatus::WaitingInput => ([42, 24, 8], [245, 158, 11]),
        SessionStatus::Error => ([45, 14, 18], [239, 68, 68]),
        SessionStatus::Working => ([12, 28, 46], [56, 189, 248]),
        SessionStatus::Completed => ([10, 36, 28], [16, 185, 129]),
        SessionStatus::Idle => ([22, 30, 46], [148, 163, 184]),
    }
}

fn build_dot_icon(status: &SessionStatus) -> Image<'static> {
    let size: u32 = 32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let (bg, fg) = status_rgb(status);
    let c = (size as f32 - 1.0) / 2.0;
    let r_outer = size as f32 * 0.45;
    let r_ring = size as f32 * 0.34;
    let r_inner = size as f32 * 0.23;

    for y in 0..size {
        for x in 0..size {
            let d = ((x as f32 - c).powi(2) + (y as f32 - c).powi(2)).sqrt();
            let idx = ((y * size + x) * 4) as usize;
            if d <= r_outer {
                let alpha = ((r_outer - d) * 2.0).clamp(0.0, 1.0);
                let col = if d <= r_inner || (d >= r_ring && d <= r_outer - 1.2) {
                    fg
                } else {
                    bg
                };
                rgba[idx] = col[0];
                rgba[idx + 1] = col[1];
                rgba[idx + 2] = col[2];
                rgba[idx + 3] = (alpha * 255.0) as u8;
            }
        }
    }
    Image::new_owned(rgba, size, size)
}

pub fn update_tray_status(app: &AppHandle, status: &SessionStatus) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_icon(Some(build_dot_icon(status)));
        let tip = match status {
            SessionStatus::WaitingInput => "AI Pulse — 有 AI 正在等待你的输入/确认",
            SessionStatus::Error => "AI Pulse — 有 AI 会话异常报错",
            SessionStatus::Working => "AI Pulse — AI 任务运行中",
            SessionStatus::Completed => "AI Pulse — 有 AI 任务已完成",
            SessionStatus::Idle => "AI Pulse — 所有 AI 空闲待命",
        };
        let _ = tray.set_tooltip(Some(tip));
    }
}

pub fn setup_tray(app: &AppHandle, state: SharedState) -> tauri::Result<()> {
    let toggle_bar = MenuItem::with_id(app, "toggle_bar", "显示 / 隐藏悬浮状态条", true, None::<&str>)?;
    let open_settings = MenuItem::with_id(app, "open_settings", "打开接入中心与设置", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let dnd_item = CheckMenuItem::with_id(app, "toggle_dnd", "勿扰模式 (暂停弹窗与声音)", true, false, None::<&str>)?;
    let sound_item = CheckMenuItem::with_id(app, "toggle_sound", "提示音开关", true, true, None::<&str>)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let test_alert = MenuItem::with_id(app, "test_alert", "发送模拟提醒测试", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出 AI Pulse", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &toggle_bar,
            &open_settings,
            &sep1,
            &dnd_item,
            &sound_item,
            &sep2,
            &test_alert,
            &quit_item,
        ],
    )?;

    let dnd_ref = dnd_item.clone();
    let sound_ref = sound_item.clone();
    let state_for_menu = state.clone();

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(build_dot_icon(&SessionStatus::Idle))
        .tooltip("AI Pulse — 多 AI 桌面提醒工具")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "toggle_bar" => {
                if let Some(w) = app.get_webview_window("bar") {
                    if w.is_visible().unwrap_or(true) {
                        let _ = w.hide();
                    } else {
                        crate::win32::show_without_focus(&w);
                    }
                }
            }
            "open_settings" => {
                if let Some(w) = app.get_webview_window("settings") {
                    let _ = w.show();
                    let _ = w.unminimize();
                    let _ = w.set_focus();
                }
            }
            "toggle_dnd" => {
                let dnd = state_for_menu.toggle_dnd(app);
                let _ = dnd_ref.set_checked(dnd);
            }
            "toggle_sound" => {
                let sound = state_for_menu.toggle_sound(app);
                let _ = sound_ref.set_checked(sound);
            }
            "test_alert" => {
                state_for_menu.ingest_event(
                    app,
                    IncomingEvent {
                        tool: "codex".into(),
                        session_id: Some("demo-tray".into()),
                        event: "waiting_input".into(),
                        title: Some("Codex 需要你的确认".into()),
                        message: Some("准备执行数据库迁移脚本，请确认是否继续。".into()),
                        full_content: Some("已完成 schema 变更对比，准备执行数据库迁移脚本（影响 3 张表），请确认是否继续执行。".into()),
                        cwd: Some("D:\\01_Workspace\\06_ProjectSet\\04_ai任务提醒".into()),
                        pid: None,
                        window_hint: Some("Codex".into()),
                    },
                );
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(w) = app.get_webview_window("settings") {
                    let _ = w.show();
                    let _ = w.unminimize();
                    let _ = w.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
}
