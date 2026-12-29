import fs from "node:fs";
import path from "node:path";

export const name = "ai-pulse-notifier";

const DEFAULT_PORT = Number(process.env.AI_PULSE_PORT || "17320") || 17320;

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

function truncate(str, max = 140) {
  if (!str || typeof str !== "string") return "";
  const clean = str.replace(/\s+/g, " ").trim();
  return clean.length > max ? clean.slice(0, max - 1) + "…" : clean;
}

function sendEvent(payload) {
  const port = resolvePort();
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 1200);
  fetch(`http://127.0.0.1:${port}/api/event`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      tool: "deepseek_harness",
      window_hint: "DeepSeek",
      pid: process.pid,
      ...payload,
    }),
    signal: controller.signal,
  })
    .catch(() => {})
    .finally(() => clearTimeout(timer));
}

export function apply(ctx) {
  if (typeof ctx?.on !== "function") return;
  const lastMessageBySession = new Map();

  const offSession = ctx.on(
    "session/event",
    (session, event) => {
      try {
        const sessionId = session?.id || "default";
        const cwd = session?.cwd || session?.workspacePath || undefined;
        const type = String(event?.type || "");

        if (type === "assistant/message" || type === "text") {
          const text = event?.data?.text || event?.data?.content || "";
          if (typeof text === "string" && text.trim()) {
            lastMessageBySession.set(sessionId, truncate(text));
          }
          return;
        }

        if (type === "turn/start") {
          sendEvent({
            session_id: sessionId,
            event: "working",
            message: "DeepSeek Harness 正在执行任务...",
            cwd,
          });
          return;
        }

        if (type === "tool/call") {
          const toolName = String(event?.data?.name || event?.data?.toolName || "");
          if (/ask_user|user_question|approval|confirm/i.test(toolName)) {
            const q =
              event?.data?.input?.question ||
              event?.data?.arguments?.question ||
              "DeepSeek Harness 需要你的输入或确认";
            sendEvent({
              session_id: sessionId,
              event: "waiting_input",
              message: truncate(String(q)),
              cwd,
            });
          }
          return;
        }

        if (type.includes("approval") || type.includes("question")) {
          sendEvent({
            session_id: sessionId,
            event: "waiting_input",
            message: truncate(String(event?.data?.question || event?.data?.reason || "DeepSeek Harness 需要你的确认")),
            cwd,
          });
          return;
        }

        if (type === "turn/end") {
          const err = event?.data?.error;
          sendEvent({
            session_id: sessionId,
            event: err ? "error" : "completed",
            message: err
              ? truncate(String(err.message || err))
              : lastMessageBySession.get(sessionId) || "DeepSeek Harness 回合已完成",
            cwd,
          });
        }
      } catch {
        // fail open
      }
    },
    { global: true }
  );

  ctx.effect?.(() => () => {
    offSession?.();
  });
}
