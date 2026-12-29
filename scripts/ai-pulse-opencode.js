import fs from "node:fs";
import path from "node:path";

const DEFAULT_PORT = 17320;

function resolvePort() {
  try {
    const appData = process.env.APPDATA;
    if (appData) {
      const rt = path.join(appData, "ai-pulse", "runtime.json");
      if (fs.existsSync(rt)) {
        const parsed = JSON.parse(fs.readFileSync(rt, "utf8"));
        if (parsed?.port) return Number(parsed.port) || DEFAULT_PORT;
      }
    }
  } catch {
    // fallback
  }
  return DEFAULT_PORT;
}

function sendEvent(payload) {
  const port = resolvePort();
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 1200);
  fetch(`http://127.0.0.1:${port}/api/event`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      tool: "opencode",
      window_hint: "OpenCode",
      pid: process.pid,
      ...payload,
    }),
    signal: controller.signal,
  })
    .catch(() => {})
    .finally(() => clearTimeout(timer));
}

export const AiPulseOpenCodePlugin = async ({ directory }) => ({
  event: async ({ event }) => {
    const type = String(event?.type || "");
    const sid = event?.properties?.sessionID || event?.properties?.id || "default";
    if (type === "session.idle") {
      sendEvent({
        session_id: sid,
        event: "completed",
        message: "OpenCode 当前会话已完成",
        cwd: directory,
      });
    } else if (type === "permission.updated" || type === "permission.asked") {
      sendEvent({
        session_id: sid,
        event: "waiting_input",
        message: event?.properties?.title || "OpenCode 请求权限审批",
        cwd: directory,
      });
    } else if (type === "session.error") {
      sendEvent({
        session_id: sid,
        event: "error",
        message: String(event?.properties?.error?.message || "OpenCode 会话出错"),
        cwd: directory,
      });
    }
  },
});
