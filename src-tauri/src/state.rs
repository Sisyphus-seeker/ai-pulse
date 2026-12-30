use crate::models::{
    AppSettings, AppSnapshot, ChatMessage, EventLogItem, IncomingEvent, OutboxItem, SessionRecord,
    SessionStatus, ToastAlert, ToolKind,
};
use crate::tray::update_tray_status;
use crate::win32::{is_tool_foreground, show_without_focus};
use chrono::Utc;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

#[derive(Default)]
struct InnerState {
    sessions: HashMap<String, SessionRecord>,
    toasts: Vec<ToastAlert>,
    history: Vec<EventLogItem>,
    outbox: Vec<OutboxItem>,
    settings: AppSettings,
    active_port: u16,
    server_online: bool,
    snapped_edge: String,
}

#[derive(Clone)]
pub struct SharedState {
    inner: Arc<Mutex<InnerState>>,
}

impl SharedState {
    pub fn new() -> Self {
        let settings = load_settings();
        let active_port = settings.port;
        Self {
            inner: Arc::new(Mutex::new(InnerState {
                settings,
                active_port,
                server_online: false,
                snapped_edge: "none".into(),
                ..Default::default()
            })),
        }
    }

    pub fn snapshot(&self) -> AppSnapshot {
        let guard = self.inner.lock().unwrap();
        build_snapshot(&guard)
    }

    pub fn port(&self) -> u16 {
        let guard = self.inner.lock().unwrap();
        if guard.active_port > 0 {
            guard.active_port
        } else {
            guard.settings.port
        }
    }

    pub fn set_server_status(&self, app: &AppHandle, port: u16, online: bool) {
        let snap = {
            let mut guard = self.inner.lock().unwrap();
            guard.active_port = port;
            guard.server_online = online;
            build_snapshot(&guard)
        };
        self.broadcast(app, &snap);
    }

    pub fn save_bar_position(&self, x: i32, y: i32) {
        let mut guard = self.inner.lock().unwrap();
        if guard.settings.bar_x != Some(x) || guard.settings.bar_y != Some(y) {
            guard.settings.bar_x = Some(x);
            guard.settings.bar_y = Some(y);
            save_settings(&guard.settings);
        }
    }

    pub fn set_snapped_edge(&self, app: &AppHandle, edge: &str) {
        let maybe_snap = {
            let mut guard = self.inner.lock().unwrap();
            if guard.snapped_edge != edge {
                guard.snapped_edge = edge.to_string();
                Some(build_snapshot(&guard))
            } else {
                None
            }
        };
        if let Some(snap) = maybe_snap {
            self.broadcast(app, &snap);
        }
    }

    pub fn snapped_edge(&self) -> String {
        self.inner.lock().unwrap().snapped_edge.clone()
    }

    pub fn clear_bar_position(&self, app: &AppHandle) -> AppSnapshot {
        let snap = {
            let mut guard = self.inner.lock().unwrap();
            guard.settings.bar_x = None;
            guard.settings.bar_y = None;
            guard.snapped_edge = "none".into();
            save_settings(&guard.settings);
            build_snapshot(&guard)
        };
        self.broadcast(app, &snap);
        snap
    }

    pub fn update_settings(&self, app: &AppHandle, settings: AppSettings) -> AppSnapshot {
        let snap = {
            let mut guard = self.inner.lock().unwrap();
            guard.settings = settings;
            save_settings(&guard.settings);
            build_snapshot(&guard)
        };
        self.broadcast(app, &snap);
        snap
    }

    pub fn toggle_dnd(&self, app: &AppHandle) -> bool {
        let (dnd, snap) = {
            let mut guard = self.inner.lock().unwrap();
            guard.settings.dnd = !guard.settings.dnd;
            save_settings(&guard.settings);
            (guard.settings.dnd, build_snapshot(&guard))
        };
        self.broadcast(app, &snap);
        dnd
    }

    pub fn toggle_sound(&self, app: &AppHandle) -> bool {
        let (sound, snap) = {
            let mut guard = self.inner.lock().unwrap();
            guard.settings.sound_enabled = !guard.settings.sound_enabled;
            save_settings(&guard.settings);
            (guard.settings.sound_enabled, build_snapshot(&guard))
        };
        self.broadcast(app, &snap);
        sound
    }

    pub fn ingest_event(&self, app: &AppHandle, ev: IncomingEvent) -> AppSnapshot {
        let now = Utc::now().timestamp_millis();
        let tool = ToolKind::from_str_loose(&ev.tool);
        let status = SessionStatus::from_event_name(&ev.event);
        let session_id = ev
            .session_id
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "default".into());
        let key = format!("{}:{}", tool.as_id(), session_id);

        let folder = ev
            .cwd
            .as_deref()
            .and_then(|p| std::path::Path::new(p).file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("");

        let title = ev.title.filter(|s| !s.trim().is_empty()).unwrap_or_else(|| {
            if folder.is_empty() {
                tool.display_name().to_string()
            } else {
                format!("{} · {}", tool.display_name(), folder)
            }
        });
        let message = ev.message.unwrap_or_else(|| match status {
            SessionStatus::Working => "正在处理任务...".into(),
            SessionStatus::WaitingInput => "需要你的输入或权限确认".into(),
            SessionStatus::Completed => "当前会话任务已完成".into(),
            SessionStatus::Error => "任务执行出现异常".into(),
            SessionStatus::Idle => "会话空闲".into(),
        });

        let full_body = ev
            .full_content
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| message.clone());

        let (snap, new_toast, should_chime, push_task) = {
            let mut guard = self.inner.lock().unwrap();
            if !guard
                .settings
                .enabled_tools
                .iter()
                .any(|t| t == tool.as_id())
            {
                return build_snapshot(&guard);
            }

            let prev = guard.sessions.get(&key).cloned();
            let prev_started = prev.as_ref().map(|s| s.started_at);
            let started_at = if status == SessionStatus::Working {
                now
            } else {
                prev_started.unwrap_or(now)
            };
            let elapsed_secs = ((now - started_at).max(0) / 1000) as u64;

            let is_alert_status = matches!(
                status,
                SessionStatus::WaitingInput | SessionStatus::Completed | SessionStatus::Error
            );

            let mut messages = prev.as_ref().map(|s| s.messages.clone()).unwrap_or_default();
            if is_alert_status {
                let duplicate = messages
                    .last()
                    .map(|m| m.role == "assistant" && m.content == full_body && (now - m.timestamp).abs() < 2000)
                    .unwrap_or(false);
                if !duplicate {
                    messages.push(ChatMessage {
                        id: Uuid::new_v4().to_string(),
                        role: "assistant".into(),
                        content: full_body.clone(),
                        status: status.clone(),
                        timestamp: now,
                        delivery_note: None,
                    });
                    if messages.len() > 40 {
                        let drop_n = messages.len() - 40;
                        messages.drain(0..drop_n);
                    }
                }
            }

            let prev_unread_count = prev.as_ref().map(|s| s.unread_count).unwrap_or(0);
            let unread_count = if is_alert_status {
                prev_unread_count.saturating_add(1)
            } else {
                prev_unread_count
            };

            let record = SessionRecord {
                key: key.clone(),
                tool: tool.clone(),
                session_id: session_id.clone(),
                status: status.clone(),
                title: title.clone(),
                message: message.clone(),
                messages,
                cwd: ev.cwd.clone().or_else(|| prev.as_ref().and_then(|s| s.cwd.clone())),
                pid: ev.pid.or_else(|| prev.as_ref().and_then(|s| s.pid)),
                window_hint: ev
                    .window_hint
                    .clone()
                    .or_else(|| prev.as_ref().and_then(|s| s.window_hint.clone())),
                started_at,
                updated_at: now,
                unread: is_alert_status || prev.as_ref().map(|s| s.unread).unwrap_or(false),
                unread_count,
            };
            guard.sessions.insert(key.clone(), record);

            if is_alert_status {
                guard.history.insert(
                    0,
                    EventLogItem {
                        id: Uuid::new_v4().to_string(),
                        tool: tool.clone(),
                        status: status.clone(),
                        title: title.clone(),
                        message: message.clone(),
                        cwd: ev.cwd.clone(),
                        timestamp: now,
                    },
                );
                guard.history.truncate(80);
            }

            let mut created_toast = None;
            let urgent = matches!(status, SessionStatus::WaitingInput | SessionStatus::Error);
            let allowed_by_mode = urgent || !guard.settings.notify_only_waiting;
            let duration_ok = urgent
                || prev_started.is_none()
                || elapsed_secs >= guard.settings.min_duration_secs;
            let focus_ok = !guard.settings.suppress_when_focused
                || urgent
                || !is_tool_foreground(&tool, ev.cwd.as_deref(), ev.pid, ev.window_hint.as_deref());

            let popup_allowed = match guard.settings.popup_mode.as_str() {
                "all" => true,
                "waiting_only" => urgent,
                _ => false, // "island_only" avoids overlapping Windows native bottom-right toasts
            };

            let alert_active = is_alert_status && allowed_by_mode && !guard.settings.dnd && duration_ok && focus_ok;

            if alert_active && popup_allowed {
                let toast = ToastAlert {
                    id: Uuid::new_v4().to_string(),
                    session_key: key.clone(),
                    tool: tool.clone(),
                    status: status.clone(),
                    title: title.clone(),
                    message: message.clone(),
                    cwd: ev.cwd,
                    pid: ev.pid,
                    window_hint: ev.window_hint,
                    created_at: now,
                    auto_dismiss_ms: if status == SessionStatus::WaitingInput {
                        0
                    } else {
                        guard.settings.toast_duration_ms
                    },
                };
                guard.toasts.retain(|t| t.session_key != key);
                guard.toasts.insert(0, toast.clone());
                guard.toasts.truncate(4);
                created_toast = Some(toast);
            }

            let rp = guard.settings.remote_push.clone();
            let push_eligible = is_alert_status
                && rp.enabled
                && !rp.endpoint.trim().is_empty()
                && (!rp.only_waiting || urgent);
            let push_job = if push_eligible {
                Some((rp, key.clone(), now, status.clone(), title, full_body))
            } else {
                None
            };

            let chime = if alert_active && guard.settings.sound_enabled {
                Some(status.clone())
            } else {
                None
            };

            (build_snapshot(&guard), created_toast, chime, push_job)
        };

        self.broadcast(app, &snap);
        if let Some(st) = should_chime {
            let _ = app.emit("ai-pulse:chime", &st);
        }
        if let Some(toast) = new_toast {
            let _ = app.emit("ai-pulse:toast", &toast);
            if let Some(win) = app.get_webview_window("toast") {
                position_toast_window(app, &win, &snap.settings.toast_corner);
                show_without_focus(&win);
            }
        }
        if let Some((rp, skey, ts, st, t_title, t_msg)) = push_task {
            let state_clone = self.clone();
            tauri::async_runtime::spawn(async move {
                if rp.delay_secs > 0 {
                    tokio::time::sleep(std::time::Duration::from_secs(rp.delay_secs)).await;
                }
                if state_clone.is_session_still_unread(&skey, ts) {
                    let _ = crate::push::send_remote_push(&rp, &st, &t_title, &t_msg).await;
                }
            });
        }
        snap
    }

    pub fn is_session_still_unread(&self, key: &str, expected_updated_at: i64) -> bool {
        let guard = self.inner.lock().unwrap();
        guard
            .sessions
            .get(key)
            .map(|s| s.unread && s.updated_at == expected_updated_at)
            .unwrap_or(false)
    }

    pub fn reap_stale_sessions(&self, app: &AppHandle) {
        let now = Utc::now().timestamp_millis();
        let stale_ms: i64 = 30 * 60 * 1000;
        let maybe_snap = {
            let mut guard = self.inner.lock().unwrap();
            let mut changed = false;
            for rec in guard.sessions.values_mut() {
                if rec.status == SessionStatus::Working {
                    let pid_dead = rec.pid.map(|p| !crate::win32::is_pid_alive(p)).unwrap_or(false);
                    let too_old = now - rec.updated_at > stale_ms;
                    if pid_dead || too_old {
                        rec.status = SessionStatus::Idle;
                        rec.unread = false;
                        rec.message = if pid_dead {
                            "关联进程已退出（已自动归档）".into()
                        } else {
                            "超过 30 分钟无更新（已自动归档）".into()
                        };
                        changed = true;
                    }
                }
            }
            if changed {
                Some(build_snapshot(&guard))
            } else {
                None
            }
        };
        if let Some(snap) = maybe_snap {
            self.broadcast(app, &snap);
        }
    }

    pub fn dismiss_toast(&self, app: &AppHandle, toast_id: &str) -> AppSnapshot {
        let snap = {
            let mut guard = self.inner.lock().unwrap();
            guard.toasts.retain(|t| t.id != toast_id);
            build_snapshot(&guard)
        };
        if snap.toasts.is_empty() {
            if let Some(win) = app.get_webview_window("toast") {
                let _ = win.hide();
            }
        }
        self.broadcast(app, &snap);
        snap
    }

    pub fn clear_session(&self, app: &AppHandle, session_key: &str) -> AppSnapshot {
        let snap = {
            let mut guard = self.inner.lock().unwrap();
            guard.sessions.remove(session_key);
            guard.toasts.retain(|t| t.session_key != session_key);
            build_snapshot(&guard)
        };
        if snap.toasts.is_empty() {
            if let Some(win) = app.get_webview_window("toast") {
                let _ = win.hide();
            }
        }
        self.broadcast(app, &snap);
        snap
    }

    pub fn get_session(&self, session_key: &str) -> Option<SessionRecord> {
        self.inner.lock().unwrap().sessions.get(session_key).cloned()
    }

    pub fn record_user_reply(
        &self,
        app: &AppHandle,
        session_key: &str,
        text: &str,
        delivery_note: String,
    ) -> AppSnapshot {
        let now = Utc::now().timestamp_millis();
        let snap = {
            let mut guard = self.inner.lock().unwrap();
            if let Some(s) = guard.sessions.get_mut(session_key) {
                s.messages.push(ChatMessage {
                    id: Uuid::new_v4().to_string(),
                    role: "user".into(),
                    content: text.to_string(),
                    status: SessionStatus::Working,
                    timestamp: now,
                    delivery_note: Some(delivery_note),
                });
                if s.messages.len() > 40 {
                    let drop_n = s.messages.len() - 40;
                    s.messages.drain(0..drop_n);
                }
                s.unread = false;
                s.unread_count = 0;
                s.status = SessionStatus::Working;
                s.started_at = now;
                s.updated_at = now;
                s.message = format!("已发送：{}", text.lines().next().unwrap_or(text));
            }
            guard.toasts.retain(|t| t.session_key != session_key);
            build_snapshot(&guard)
        };
        if snap.toasts.is_empty() {
            if let Some(win) = app.get_webview_window("toast") {
                let _ = win.hide();
            }
        }
        self.broadcast(app, &snap);
        snap
    }

    pub fn drain_outbox(&self, tool: &str) -> Vec<OutboxItem> {
        let mut guard = self.inner.lock().unwrap();
        let mut matched = Vec::new();
        let mut rest = Vec::new();
        for item in guard.outbox.drain(..) {
            if item.tool == tool {
                matched.push(item);
            } else {
                rest.push(item);
            }
        }
        guard.outbox = rest;
        matched
    }

    pub fn mark_session_read(&self, app: &AppHandle, session_key: &str) -> AppSnapshot {
        let snap = {
            let mut guard = self.inner.lock().unwrap();
            if let Some(s) = guard.sessions.get_mut(session_key) {
                s.unread = false;
                s.unread_count = 0;
                if matches!(s.status, SessionStatus::Completed | SessionStatus::WaitingInput) {
                    s.status = SessionStatus::Idle;
                }
            }
            guard.toasts.retain(|t| t.session_key != session_key);
            build_snapshot(&guard)
        };
        if snap.toasts.is_empty() {
            if let Some(win) = app.get_webview_window("toast") {
                let _ = win.hide();
            }
        }
        self.broadcast(app, &snap);
        snap
    }

    pub fn clear_history(&self, app: &AppHandle) -> AppSnapshot {
        let snap = {
            let mut guard = self.inner.lock().unwrap();
            guard.history.clear();
            build_snapshot(&guard)
        };
        self.broadcast(app, &snap);
        snap
    }

    fn broadcast(&self, app: &AppHandle, snap: &AppSnapshot) {
        update_tray_status(app, &snap.overall_status);
        let _ = app.emit("ai-pulse:state", snap);
    }
}

fn build_snapshot(guard: &InnerState) -> AppSnapshot {
    let mut sessions: Vec<SessionRecord> = guard.sessions.values().cloned().collect();
    sessions.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    let overall_status = compute_overall(&sessions);
    AppSnapshot {
        sessions,
        toasts: guard.toasts.clone(),
        history: guard.history.clone(),
        settings: guard.settings.clone(),
        overall_status,
        server_port: if guard.active_port > 0 {
            guard.active_port
        } else {
            guard.settings.port
        },
        server_online: guard.server_online,
        snapped_edge: if guard.snapped_edge.is_empty() {
            "none".into()
        } else {
            guard.snapped_edge.clone()
        },
    }
}

pub fn spawn_reaper(app: AppHandle, state: SharedState) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(20));
        loop {
            interval.tick().await;
            state.reap_stale_sessions(&app);
        }
    });
}

fn compute_overall(sessions: &[SessionRecord]) -> SessionStatus {
    if sessions.iter().any(|s| s.status == SessionStatus::WaitingInput) {
        SessionStatus::WaitingInput
    } else if sessions.iter().any(|s| s.status == SessionStatus::Error) {
        SessionStatus::Error
    } else if sessions.iter().any(|s| s.status == SessionStatus::Working) {
        SessionStatus::Working
    } else if sessions
        .iter()
        .any(|s| s.status == SessionStatus::Completed && s.unread)
    {
        SessionStatus::Completed
    } else {
        SessionStatus::Idle
    }
}

pub fn position_toast_window(_app: &AppHandle, win: &tauri::WebviewWindow, corner: &str) {
    if let Ok(Some(monitor)) = win.primary_monitor() {
        let work = monitor.work_area();
        let scale = monitor.scale_factor();
        let w = (396.0 * scale) as i32;
        let h = (460.0 * scale) as i32;
        let pad = (14.0 * scale) as i32;
        let (x, y) = match corner {
            "top_right" => (
                work.position.x + work.size.width as i32 - w - pad,
                work.position.y + pad,
            ),
            "bottom_left" => (
                work.position.x + pad,
                work.position.y + work.size.height as i32 - h - pad,
            ),
            _ => (
                work.position.x + work.size.width as i32 - w - pad,
                work.position.y + work.size.height as i32 - h - pad,
            ),
        };
        let _ = win.set_position(tauri::PhysicalPosition::new(x, y));
    }
}

fn settings_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("ai-pulse").join("settings.json"))
}

fn load_settings() -> AppSettings {
    settings_path()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_settings(settings: &AppSettings) {
    if let Some(p) = settings_path() {
        if let Some(parent) = p.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(settings) {
            let _ = fs::write(p, text);
        }
    }
}
