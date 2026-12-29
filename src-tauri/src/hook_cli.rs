use crate::win32;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::mpsc;
use std::time::Duration;

fn get_arg(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn read_runtime_port(cli_port: Option<u16>) -> u16 {
    if let Some(p) = cli_port {
        return p;
    }
    if let Some(cfg) = dirs::config_dir() {
        let rt = cfg.join("ai-pulse").join("runtime.json");
        if let Ok(text) = std::fs::read_to_string(rt) {
            if let Ok(v) = serde_json::from_str::<Value>(&text) {
                if let Some(p) = v.get("port").and_then(|x| x.as_u64()) {
                    return p as u16;
                }
            }
        }
    }
    std::env::var("AI_PULSE_PORT")
        .ok()
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(17320)
}

fn read_stdin_with_timeout(ms: u64) -> String {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = String::new();
        let _ = std::io::stdin().read_to_string(&mut buf);
        let _ = tx.send(buf);
    });
    rx.recv_timeout(Duration::from_millis(ms)).unwrap_or_default()
}

fn truncate(s: &str, max_chars: usize) -> String {
    let clean: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let count = clean.chars().count();
    if count <= max_chars {
        clean
    } else {
        let mut out: String = clean.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

fn str_field<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a str> {
    for k in keys {
        if let Some(s) = v.get(*k).and_then(|x| x.as_str()) {
            if !s.trim().is_empty() {
                return Some(s);
            }
        }
    }
    None
}

fn build_payload(tool: &str, raw: &Value, fallback_ev: &str) -> Option<Value> {
    let hook_name = str_field(raw, &["hookEventName", "hook_event_name"]).unwrap_or(fallback_ev);
    let cwd = str_field(raw, &["cwd"])
        .map(String::from)
        .or_else(|| {
            raw.get("workspacePaths")
                .and_then(|a| a.as_array())
                .and_then(|a| a.first())
                .and_then(|x| x.as_str())
                .map(String::from)
        })
        .or_else(|| std::env::current_dir().ok().map(|p| p.to_string_lossy().into_owned()));

    let session_id = str_field(raw, &["conversationId", "session_id", "sessionId", "thread_id"])
        .unwrap_or("default");

    let host_pid = win32::find_ancestor_window_pid();

    if tool == "antigravity" {
        if hook_name == "PreInvocation"
            && raw.get("invocationNum").and_then(|x| x.as_u64()).unwrap_or(0) > 0
        {
            return None;
        }
        if hook_name == "PreToolUse" {
            let tname = raw
                .get("toolCall")
                .and_then(|t| t.get("name"))
                .and_then(|x| x.as_str())
                .unwrap_or("");
            if !tname.to_lowercase().contains("question") {
                return None;
            }
            let q = raw
                .pointer("/toolCall/args/questions/0/question")
                .and_then(|x| x.as_str())
                .unwrap_or("需要你回答问题以继续");
            return Some(json!({
                "tool": "antigravity",
                "session_id": session_id,
                "event": "waiting_input",
                "message": truncate(q, 140),
                "cwd": cwd,
                "pid": host_pid,
                "window_hint": "Antigravity"
            }));
        }
        if hook_name == "Stop" {
            let reason = raw.get("terminationReason").and_then(|x| x.as_str()).unwrap_or("");
            if reason == "USER_CANCELED" {
                return Some(json!({ "tool": "antigravity", "session_id": session_id, "event": "idle", "cwd": cwd }));
            }
            let err = str_field(raw, &["error"]);
            let is_err = err.is_some() || reason == "ERROR";
            let msg = err
                .or_else(|| str_field(raw, &["lastUserInput"]))
                .unwrap_or("Antigravity 会话已完成");
            return Some(json!({
                "tool": "antigravity",
                "session_id": session_id,
                "event": if is_err { "error" } else { "completed" },
                "message": truncate(msg, 140),
                "cwd": cwd,
                "pid": host_pid,
                "window_hint": "Antigravity"
            }));
        }
        let msg = str_field(raw, &["lastUserInput"]).unwrap_or("正在执行任务...");
        return Some(json!({
            "tool": "antigravity",
            "session_id": session_id,
            "event": "working",
            "message": truncate(msg, 140),
            "cwd": cwd,
            "pid": host_pid,
            "window_hint": "Antigravity"
        }));
    }

    let ev_l = hook_name.to_lowercase();
    let event = if ev_l == "stop" || ev_l == "subagentstop" || ev_l == "turn-ended" || ev_l == "afteragent" || ev_l == "after_agent" {
        if str_field(raw, &["error"]).is_some() { "error" } else { "completed" }
    } else if ev_l.contains("permission") || ev_l.contains("notif") || ev_l.contains("input") || ev_l.contains("ask") {
        "waiting_input"
    } else if ev_l.contains("prompt") || ev_l.contains("start") || ev_l == "working" || ev_l == "beforeagent" || ev_l == "before_agent" {
        "working"
    } else if !fallback_ev.is_empty() {
        fallback_ev
    } else {
        "working"
    };

    let msg = str_field(
        raw,
        &["last_assistant_message", "message", "error", "prompt", "tool_name", "notification_type"],
    )
    .unwrap_or(match event {
        "waiting_input" => "等待你的输入或权限确认",
        "completed" => "当前回合任务已完成",
        "error" => "任务执行出现异常",
        _ => "正在处理任务...",
    });

    let hint = match tool {
        "codex" => Some("Codex"),
        "workbuddy" => Some("WorkBuddy"),
        "claude_code" => Some("Claude"),
        "cursor" => Some("Cursor"),
        "gemini_cli" => Some("Gemini"),
        "opencode" => Some("OpenCode"),
        _ => None,
    };

    Some(json!({
        "tool": tool,
        "session_id": session_id,
        "event": event,
        "message": truncate(msg, 140),
        "cwd": cwd,
        "pid": host_pid,
        "window_hint": hint
    }))
}

fn post_json(port: u16, body: &str) {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(600)) else {
        return;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(800)));
    let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
    let req = format!(
        "POST /api/event HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(req.as_bytes());
    let mut resp = [0u8; 64];
    let _ = stream.read(&mut resp);
}

pub fn run_hook_cli(args: &[String]) {
    let tool = get_arg(args, "--tool").unwrap_or_else(|| "custom".into());
    let fallback_ev = get_arg(args, "--event").unwrap_or_default();
    let cli_port = get_arg(args, "--port").and_then(|s| s.parse::<u16>().ok());
    let port = read_runtime_port(cli_port);

    let stdin_text = read_stdin_with_timeout(250);
    let raw: Value = if stdin_text.trim_start().starts_with('{') {
        serde_json::from_str(&stdin_text).unwrap_or_else(|_| json!({}))
    } else {
        json!({})
    };

    if let Some(payload) = build_payload(&tool, &raw, &fallback_ev) {
        if let Ok(body) = serde_json::to_string(&payload) {
            post_json(port, &body);
        }
    }

    if tool == "antigravity" {
        let _ = std::io::stdout().write_all(b"{}\n");
        let _ = std::io::stdout().flush();
    }
}
