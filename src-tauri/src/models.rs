use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ToolKind {
    Codex,
    Antigravity,
    Workbuddy,
    DeepseekHarness,
    ClaudeCode,
    Cursor,
    GeminiCli,
    Opencode,
    Custom,
}

impl ToolKind {
    pub fn from_str_loose(raw: &str) -> Self {
        match raw.trim().to_lowercase().as_str() {
            "codex" | "openai-codex" | "codex-cli" => Self::Codex,
            "antigravity" | "agy" => Self::Antigravity,
            "workbuddy" | "codebuddy" | "wb" => Self::Workbuddy,
            "deepseek_harness" | "deepseek-harness" | "deepseek" | "dsh" => Self::DeepseekHarness,
            "claude_code" | "claude-code" | "claude" => Self::ClaudeCode,
            "cursor" => Self::Cursor,
            "gemini_cli" | "gemini-cli" | "gemini" => Self::GeminiCli,
            "opencode" | "open-code" => Self::Opencode,
            _ => Self::Custom,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Codex => "Codex",
            Self::Antigravity => "Antigravity",
            Self::Workbuddy => "WorkBuddy",
            Self::DeepseekHarness => "DeepSeek Harness",
            Self::ClaudeCode => "Claude Code",
            Self::Cursor => "Cursor",
            Self::GeminiCli => "Gemini CLI",
            Self::Opencode => "OpenCode",
            Self::Custom => "AI Agent",
        }
    }

    pub fn as_id(&self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Antigravity => "antigravity",
            Self::Workbuddy => "workbuddy",
            Self::DeepseekHarness => "deepseek_harness",
            Self::ClaudeCode => "claude_code",
            Self::Cursor => "cursor",
            Self::GeminiCli => "gemini_cli",
            Self::Opencode => "opencode",
            Self::Custom => "custom",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Working,
    WaitingInput,
    Completed,
    Error,
    Idle,
}

impl SessionStatus {
    pub fn from_event_name(raw: &str) -> Self {
        match raw.trim().to_lowercase().as_str() {
            "working" | "running" | "start" | "session_start" | "turn_start" | "pre_invocation" | "before_agent" => {
                Self::Working
            }
            "waiting_input" | "waiting" | "permission" | "permission_request" | "approval" | "question" | "ask_user" | "notification" => {
                Self::WaitingInput
            }
            "completed" | "done" | "stop" | "turn_end" | "finished" | "after_agent" => Self::Completed,
            "error" | "failed" => Self::Error,
            _ => Self::Idle,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomingEvent {
    pub tool: String,
    pub session_id: Option<String>,
    pub event: String,
    pub title: Option<String>,
    pub message: Option<String>,
    pub full_content: Option<String>,
    pub cwd: Option<String>,
    pub pid: Option<u32>,
    pub window_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub role: String, // "assistant" | "user" | "system"
    pub content: String,
    pub status: SessionStatus,
    pub timestamp: i64,
    #[serde(default)]
    pub delivery_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub key: String,
    pub tool: ToolKind,
    pub session_id: String,
    pub status: SessionStatus,
    pub title: String,
    pub message: String,
    #[serde(default)]
    pub messages: Vec<ChatMessage>,
    pub cwd: Option<String>,
    pub pid: Option<u32>,
    pub window_hint: Option<String>,
    pub started_at: i64,
    pub updated_at: i64,
    pub unread: bool,
    #[serde(default)]
    pub unread_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboxItem {
    pub id: String,
    pub tool: String,
    pub session_id: String,
    pub text: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToastAlert {
    pub id: String,
    pub session_key: String,
    pub tool: ToolKind,
    pub status: SessionStatus,
    pub title: String,
    pub message: String,
    pub cwd: Option<String>,
    pub pid: Option<u32>,
    pub window_hint: Option<String>,
    pub created_at: i64,
    pub auto_dismiss_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventLogItem {
    pub id: String,
    pub tool: ToolKind,
    pub status: SessionStatus,
    pub title: String,
    pub message: String,
    pub cwd: Option<String>,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemotePushConfig {
    pub enabled: bool,
    pub provider: String, // "bark" | "feishu" | "dingtalk" | "wecom" | "ntfy" | "webhook"
    pub endpoint: String,
    pub delay_secs: u64,
    pub only_waiting: bool,
}

impl Default for RemotePushConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider: "feishu".into(),
            endpoint: String::new(),
            delay_secs: 45,
            only_waiting: true,
        }
    }
}

fn default_toast_corner() -> String {
    "top_right".into()
}

fn default_popup_mode() -> String {
    "island_only".into()
}

fn default_language() -> String {
    "zh-CN".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub port: u16,
    pub dnd: bool,
    pub sound_enabled: bool,
    pub suppress_when_focused: bool,
    pub min_duration_secs: u64,
    pub toast_duration_ms: u64,
    pub bar_visible: bool,
    pub enabled_tools: Vec<String>,
    #[serde(default = "default_toast_corner")]
    pub toast_corner: String,
    #[serde(default = "default_popup_mode")]
    pub popup_mode: String, // "island_only" | "waiting_only" | "all"
    #[serde(default)]
    pub notify_only_waiting: bool,
    #[serde(default)]
    pub bar_auto_hide: bool,
    #[serde(default)]
    pub bar_edge_snap_hide: bool,
    #[serde(default)]
    pub bar_x: Option<i32>,
    #[serde(default)]
    pub bar_y: Option<i32>,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub remote_push: RemotePushConfig,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            port: 17320,
            dnd: false,
            sound_enabled: true,
            suppress_when_focused: true,
            min_duration_secs: 2,
            toast_duration_ms: 8500,
            bar_visible: true,
            enabled_tools: vec![
                "codex".into(),
                "antigravity".into(),
                "workbuddy".into(),
                "deepseek_harness".into(),
                "claude_code".into(),
                "cursor".into(),
                "gemini_cli".into(),
                "opencode".into(),
                "custom".into(),
            ],
            toast_corner: default_toast_corner(),
            popup_mode: default_popup_mode(),
            notify_only_waiting: false,
            bar_auto_hide: false,
            bar_edge_snap_hide: false,
            bar_x: None,
            bar_y: None,
            language: default_language(),
            remote_push: RemotePushConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrationStatus {
    pub id: String,
    pub name: String,
    pub detected: bool,
    pub installed: bool,
    pub has_backup: bool,
    pub config_path: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSnapshot {
    pub sessions: Vec<SessionRecord>,
    pub toasts: Vec<ToastAlert>,
    pub history: Vec<EventLogItem>,
    pub settings: AppSettings,
    pub overall_status: SessionStatus,
    pub server_port: u16,
    pub server_online: bool,
    pub snapped_edge: String,
}
