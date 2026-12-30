import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppSettings,
  AppSnapshot,
  IncomingEvent,
  IntegrationStatus,
  RemotePushConfig,
  SessionStatus,
  ToastAlert,
} from "../types/events";

export const api = {
  getSnapshot: () => invoke<AppSnapshot>("get_snapshot"),
  updateSettings: (settings: AppSettings) =>
    invoke<AppSnapshot>("update_settings", { settings }),
  dismissToast: (toastId: string) =>
    invoke<AppSnapshot>("dismiss_toast", { toastId }),
  clearSession: (sessionKey: string) =>
    invoke<AppSnapshot>("clear_session", { sessionKey }),
  clearHistory: () => invoke<AppSnapshot>("clear_history"),
  focusSession: (params: {
    tool: string;
    cwd?: string | null;
    pid?: number | null;
    windowHint?: string | null;
    sessionKey?: string | null;
  }) =>
    invoke<boolean>("focus_session", {
      tool: params.tool,
      cwd: params.cwd ?? null,
      pid: params.pid ?? null,
      windowHint: params.windowHint ?? null,
      sessionKey: params.sessionKey ?? null,
    }),
  markSessionRead: (sessionKey: string) =>
    invoke<AppSnapshot>("mark_session_read", { sessionKey }),
  sendReply: (sessionKey: string, text: string, autoEnter: boolean) =>
    invoke<string>("send_reply", { sessionKey, text, autoEnter }),
  openWindowsNotificationSettings: () =>
    invoke<void>("open_windows_notification_settings"),
  setBarExpanded: (expanded: boolean, itemCount: number, compact = false) =>
    invoke<void>("set_bar_expanded", { expanded, itemCount, compact }),
  setBarEdgeHidden: (hidden: boolean) =>
    invoke<void>("set_bar_edge_hidden", { hidden }),
  resetBarPosition: () => invoke<AppSnapshot>("reset_bar_position"),
  openSettingsWindow: () => invoke<void>("open_settings_window"),
  hideBarWindow: () => invoke<void>("hide_bar_window"),
  simulateEvent: (event: IncomingEvent) =>
    invoke<AppSnapshot>("simulate_event", { event }),
  listIntegrations: () => invoke<IntegrationStatus[]>("list_integrations"),
  installIntegration: (id: string) =>
    invoke<IntegrationStatus[]>("install_integration", { id }),
  uninstallIntegration: (id: string) =>
    invoke<IntegrationStatus[]>("uninstall_integration", { id }),
  restoreBackup: (id: string) =>
    invoke<IntegrationStatus[]>("restore_backup", { id }),
  installAllDetected: () =>
    invoke<IntegrationStatus[]>("install_all_detected"),
  getAutostart: () => invoke<boolean>("get_autostart"),
  setAutostart: (enabled: boolean) =>
    invoke<boolean>("set_autostart", { enabled }),
  testRemotePush: (config: RemotePushConfig) =>
    invoke<string>("test_remote_push", { config }),
  onState: (cb: (snap: AppSnapshot) => void): Promise<UnlistenFn> =>
    listen<AppSnapshot>("ai-pulse:state", (ev) => cb(ev.payload)),
  onToast: (cb: (toast: ToastAlert) => void): Promise<UnlistenFn> =>
    listen<ToastAlert>("ai-pulse:toast", (ev) => cb(ev.payload)),
  onChime: (cb: (status: SessionStatus) => void): Promise<UnlistenFn> =>
    listen<SessionStatus>("ai-pulse:chime", (ev) => cb(ev.payload)),
};
