#!/usr/bin/env node
/**
 * AI Pulse unified ultra-fast hook reporter.
 * Used by Antigravity, Codex, and WorkBuddy lifecycle hooks.
 * Always exits 0 and prints {} on stdout so it never blocks any AI tool.
 */

const args = process.argv.slice(2);
function getArg(name, fallback = "") {
  const idx = args.indexOf(`--${name}`);
  return idx !== -1 && idx + 1 < args.length ? args[idx + 1] : fallback;
}

const tool = getArg("tool", "custom");
const forcedEvent = getArg("event", "");
const port = Number(getArg("port", process.env.AI_PULSE_PORT || "17320")) || 17320;
const expectJsonStdout = tool === "antigravity";

async function readStdinSafe(timeoutMs = 300) {
  if (process.stdin.isTTY) return "";
  return new Promise((resolve) => {
    let data = "";
    const timer = setTimeout(() => {
      process.stdin.pause();
      resolve(data);
    }, timeoutMs);
    process.stdin.setEncoding("utf8");
    process.stdin.on("data", (chunk) => {
      data += chunk;
    });
    process.stdin.on("end", () => {
      clearTimeout(timer);
      resolve(data);
    });
    process.stdin.on("error", () => {
      clearTimeout(timer);
      resolve(data);
    });
  });
}

function truncate(text, max = 140) {
  if (!text || typeof text !== "string") return "";
  const clean = text.replace(/\s+/g, " ").trim();
  return clean.length > max ? clean.slice(0, max - 1) + "…" : clean;
}

function mapPayload(toolName, raw, fallbackEvent) {
  const hookName = raw.hookEventName || raw.hook_event_name || fallbackEvent || "";
  const cwd =
    raw.cwd ||
    (Array.isArray(raw.workspacePaths) ? raw.workspacePaths[0] : undefined) ||
    process.cwd();
  const sessionId =
    raw.conversationId || raw.session_id || raw.sessionId || raw.thread_id || "default";

  if (toolName === "antigravity") {
    if (hookName === "PreInvocation" && Number(raw.invocationNum || 0) > 0) {
      return null;
    }
    if (hookName === "PreToolUse") {
      const tName = raw.toolCall?.name || "";
      if (!/ask_question|question/i.test(tName)) return null;
      const q = raw.toolCall?.args?.questions?.[0]?.question || "需要你回答问题以继续";
      return {
        tool: "antigravity",
        session_id: sessionId,
        event: "waiting_input",
        message: truncate(q),
        cwd,
        pid: process.ppid || undefined,
        window_hint: "Antigravity",
      };
    }
    if (hookName === "Stop") {
      const reason = String(raw.terminationReason || "");
      const hasErr = Boolean(raw.error) || reason === "ERROR";
      if (reason === "USER_CANCELED") {
        return { tool: "antigravity", session_id: sessionId, event: "idle", cwd };
      }
      return {
        tool: "antigravity",
        session_id: sessionId,
        event: hasErr ? "error" : "completed",
        message: truncate(raw.error || raw.lastUserInput || "Antigravity 会话已完成"),
        cwd,
        pid: process.ppid || undefined,
        window_hint: "Antigravity",
      };
    }
    return {
      tool: "antigravity",
      session_id: sessionId,
      event: "working",
      message: truncate(raw.lastUserInput || "正在执行任务..."),
      cwd,
      pid: process.ppid || undefined,
      window_hint: "Antigravity",
    };
  }

  if (toolName === "codex") {
    const evLower = hookName.toLowerCase();
    let event = "working";
    let message = truncate(raw.last_assistant_message || raw.message || "");
    if (evLower === "stop" || evLower === "turn-ended") {
      event = raw.error ? "error" : "completed";
      message = message || "Codex 当前回合已完成";
    } else if (evLower.includes("permission") || evLower.includes("notif") || evLower.includes("input")) {
      event = "waiting_input";
      message = message || "Codex 等待你的输入或权限审批";
    } else {
      event = "working";
      message = message || "Codex 正在处理任务...";
    }
    return {
      tool: "codex",
      session_id: sessionId,
      event,
      message,
      cwd,
      pid: process.ppid || undefined,
      window_hint: "Codex",
    };
  }

  // WorkBuddy / Claude Code / generic
  const evLower = hookName.toLowerCase();
  let event = fallbackEvent || "working";
  if (evLower === "stop" || evLower === "subagentstop") event = "completed";
  else if (evLower.includes("permission") || evLower.includes("notif") || evLower.includes("ask")) {
    event = "waiting_input";
  } else if (evLower.includes("prompt") || evLower.includes("start")) {
    event = "working";
  }

  const msg = truncate(
    raw.message ||
      raw.prompt ||
      raw.tool_name ||
      raw.notification_type ||
      (event === "waiting_input" ? "等待你的输入或确认" : event === "completed" ? "任务已完成" : "正在执行...")
  );

  return {
    tool: toolName,
    session_id: sessionId,
    event,
    message: msg,
    cwd,
    pid: process.ppid || undefined,
    window_hint: toolName === "workbuddy" ? "WorkBuddy" : undefined,
  };
}

async function main() {
  try {
    const text = await readStdinSafe();
    let raw = {};
    if (text && text.trim().startsWith("{")) {
      try {
        raw = JSON.parse(text);
      } catch {
        raw = {};
      }
    }
    const payload = mapPayload(tool, raw, forcedEvent);
    if (payload) {
      const controller = new AbortController();
      const timer = setTimeout(() => controller.abort(), 1200);
      await fetch(`http://127.0.0.1:${port}/api/event`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
        signal: controller.signal,
      }).catch(() => {});
      clearTimeout(timer);
    }
  } catch {
    // Fail open: never block the AI agent
  } finally {
    if (expectJsonStdout) {
      process.stdout.write("{}\n");
    }
  }
}

main();
