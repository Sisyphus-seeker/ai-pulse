export type ToolKind =
  | "codex"
  | "antigravity"
  | "workbuddy"
  | "deepseek_harness"
  | "claude_code"
  | "cursor"
  | "gemini_cli"
  | "opencode"
  | "custom";

export type SessionStatus = "working" | "waiting_input" | "completed" | "error" | "idle";

export interface ChatMessage {
  id: string;
  role: "assistant" | "user" | "system" | string;
  content: string;
  status: SessionStatus;
  timestamp: number;
  delivery_note?: string | null;
}

export interface SessionRecord {
  key: string;
  tool: ToolKind;
  session_id: string;
  status: SessionStatus;
  title: string;
  message: string;
  messages: ChatMessage[];
  cwd?: string | null;
  pid?: number | null;
  window_hint?: string | null;
  started_at: number;
  updated_at: number;
  unread: boolean;
  unread_count: number;
}

export interface ToastAlert {
  id: string;
  session_key: string;
  tool: ToolKind;
  status: SessionStatus;
  title: string;
  message: string;
  cwd?: string | null;
  pid?: number | null;
  window_hint?: string | null;
  created_at: number;
  auto_dismiss_ms: number;
}

export interface EventLogItem {
  id: string;
  tool: ToolKind;
  status: SessionStatus;
  title: string;
  message: string;
  cwd?: string | null;
  timestamp: number;
}

export interface RemotePushConfig {
  enabled: boolean;
  provider: "feishu" | "dingtalk" | "wecom" | "bark" | "ntfy" | "webhook" | string;
  endpoint: string;
  delay_secs: number;
  only_waiting: boolean;
}

export interface AppSettings {
  port: number;
  dnd: boolean;
  sound_enabled: boolean;
  suppress_when_focused: boolean;
  min_duration_secs: number;
  toast_duration_ms: number;
  bar_visible: boolean;
  enabled_tools: string[];
  toast_corner: "bottom_right" | "top_right" | "bottom_left" | string;
  popup_mode: "island_only" | "waiting_only" | "all" | string;
  notify_only_waiting: boolean;
  bar_auto_hide: boolean;
  bar_edge_snap_hide: boolean;
  bar_x?: number | null;
  bar_y?: number | null;
  language: "zh-CN" | "en-US" | string;
  remote_push: RemotePushConfig;
}

export interface IntegrationStatus {
  id: string;
  name: string;
  detected: boolean;
  installed: boolean;
  has_backup: boolean;
  config_path: string;
  detail: string;
}

export interface AppSnapshot {
  sessions: SessionRecord[];
  toasts: ToastAlert[];
  history: EventLogItem[];
  settings: AppSettings;
  overall_status: SessionStatus;
  server_port: number;
  server_online: boolean;
  snapped_edge: "none" | "top" | "left" | "right" | string;
}

export interface IncomingEvent {
  tool: string;
  session_id?: string;
  event: string;
  title?: string;
  message?: string;
  cwd?: string;
  pid?: number;
  window_hint?: string;
}
