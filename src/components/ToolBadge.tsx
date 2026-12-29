import type { SessionStatus, ToolKind } from "../types/events";

export const TOOL_META: Record<
  ToolKind,
  { label: string; short: string; bg: string; text: string; ring: string }
> = {
  codex: {
    label: "Codex",
    short: "CX",
    bg: "bg-emerald-500/20",
    text: "text-emerald-300",
    ring: "ring-emerald-400/35",
  },
  antigravity: {
    label: "Antigravity",
    short: "AG",
    bg: "bg-sky-500/20",
    text: "text-sky-300",
    ring: "ring-sky-400/35",
  },
  workbuddy: {
    label: "WorkBuddy",
    short: "WB",
    bg: "bg-violet-500/20",
    text: "text-violet-300",
    ring: "ring-violet-400/35",
  },
  deepseek_harness: {
    label: "DeepSeek",
    short: "DS",
    bg: "bg-indigo-500/20",
    text: "text-indigo-300",
    ring: "ring-indigo-400/35",
  },
  claude_code: {
    label: "Claude Code",
    short: "CC",
    bg: "bg-orange-500/20",
    text: "text-orange-300",
    ring: "ring-orange-400/35",
  },
  cursor: {
    label: "Cursor",
    short: "CU",
    bg: "bg-cyan-500/20",
    text: "text-cyan-300",
    ring: "ring-cyan-400/35",
  },
  gemini_cli: {
    label: "Gemini CLI",
    short: "GM",
    bg: "bg-blue-500/20",
    text: "text-blue-300",
    ring: "ring-blue-400/35",
  },
  opencode: {
    label: "OpenCode",
    short: "OC",
    bg: "bg-teal-500/20",
    text: "text-teal-300",
    ring: "ring-teal-400/35",
  },
  custom: {
    label: "AI Agent",
    short: "AI",
    bg: "bg-slate-500/20",
    text: "text-slate-300",
    ring: "ring-slate-400/35",
  },
};

export const STATUS_META: Record<
  SessionStatus,
  { label: string; dot: string; badge: string; accent: string }
> = {
  waiting_input: {
    label: "等你输入",
    dot: "bg-amber-400",
    badge: "bg-amber-500/20 text-amber-300 border-amber-400/35",
    accent: "bg-amber-400",
  },
  working: {
    label: "运行中",
    dot: "bg-sky-400",
    badge: "bg-sky-500/20 text-sky-300 border-sky-400/35",
    accent: "bg-sky-400",
  },
  completed: {
    label: "已完成",
    dot: "bg-emerald-400",
    badge: "bg-emerald-500/20 text-emerald-300 border-emerald-400/35",
    accent: "bg-emerald-400",
  },
  error: {
    label: "异常",
    dot: "bg-rose-400",
    badge: "bg-rose-500/20 text-rose-300 border-rose-400/35",
    accent: "bg-rose-400",
  },
  idle: {
    label: "待命",
    dot: "bg-slate-400",
    badge: "bg-slate-500/20 text-slate-300 border-slate-400/30",
    accent: "bg-slate-400",
  },
};

export function ToolBadge({ tool }: { tool: ToolKind }) {
  const m = TOOL_META[tool] ?? TOOL_META.custom;
  return (
    <span
      className={`inline-flex h-6 w-6 shrink-0 items-center justify-center rounded-lg text-[10px] font-bold tracking-tight ring-1 ${m.bg} ${m.text} ${m.ring}`}
    >
      {m.short}
    </span>
  );
}

export function formatRelativeTime(ts: number): string {
  const diff = Math.max(0, Math.floor((Date.now() - ts) / 1000));
  if (diff < 5) return "刚刚";
  if (diff < 60) return `${diff}秒前`;
  const min = Math.floor(diff / 60);
  if (min < 60) return `${min}分钟前`;
  return `${Math.floor(min / 60)}小时前`;
}

export function folderName(cwd?: string | null): string {
  if (!cwd) return "";
  const parts = cwd.replace(/\\/g, "/").split("/").filter(Boolean);
  return parts[parts.length - 1] ?? "";
}
