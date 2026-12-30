import { Bell, ExternalLink, RotateCcw, Sparkles, Volume2 } from "lucide-react";
import { api } from "../lib/api";
import { playStatusChime } from "../lib/sound";
import type { AppSettings, ToolKind } from "../types/events";
import { TOOL_META } from "./ToolBadge";

interface Props {
  settings: AppSettings;
  autostart: boolean;
  onPatch: (patch: Partial<AppSettings>) => void;
  onAutostartChange: (v: boolean) => void;
  onResetBarPos: () => void;
}

const ALL_TOOLS: ToolKind[] = [
  "antigravity",
  "codex",
  "workbuddy",
  "deepseek_harness",
  "claude_code",
  "cursor",
  "gemini_cli",
  "opencode",
  "custom",
];

export function RulesPanel({
  settings,
  autostart,
  onPatch,
  onAutostartChange,
  onResetBarPos,
}: Props) {
  const toggleTool = (id: string) => {
    const exists = settings.enabled_tools.includes(id);
    const next = exists
      ? settings.enabled_tools.filter((t) => t !== id)
      : [...settings.enabled_tools, id];
    onPatch({ enabled_tools: next });
  };

  return (
    <div className="space-y-4">
      <div className="rounded-2xl border border-white/10 bg-slate-900/75 p-4 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div>
            <div className="text-xs font-semibold text-white">
              防通知重合策略（避免与 Windows 原生通知重叠）
            </div>
            <div className="mt-0.5 text-[11px] text-slate-400">
              推荐使用「仅灵动岛收件箱」：所有回复汇入顶部灵动岛消息中心，彻底不与右下角系统通知打架。
            </div>
          </div>
          <button
            onClick={() => api.openWindowsNotificationSettings()}
            className="flex items-center gap-1 rounded-xl border border-white/10 bg-white/5 px-3 py-1.5 text-[11px] text-slate-200 hover:bg-white/10"
          >
            打开 Windows 通知设置 <ExternalLink className="h-3 w-3" />
          </button>
        </div>
        <div className="grid grid-cols-1 gap-2 md:grid-cols-3">
          {[
            {
              id: "island_only",
              label: "仅灵动岛收件箱（推荐 · 零重合）",
            },
            {
              id: "waiting_only",
              label: "仅「等你输入/异常」弹角落卡片",
            },
            {
              id: "all",
              label: "全部事件都弹角落卡片",
            },
          ].map((m) => (
            <button
              key={m.id}
              onClick={() => onPatch({ popup_mode: m.id })}
              className={`rounded-xl border px-3 py-2 text-xs font-medium transition ${
                settings.popup_mode === m.id
                  ? "border-sky-400 bg-sky-500/20 text-sky-200"
                  : "border-white/10 bg-white/5 text-slate-300 hover:bg-white/10"
              }`}
            >
              {m.label}
            </button>
          ))}
        </div>
      </div>

      <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
        {[
          {
            title: "勿扰模式 (DND)",
            desc: "暂停弹窗与提示音，仅静默更新悬浮条和托盘",
            checked: settings.dnd,
            onChange: (v: boolean) => onPatch({ dnd: v }),
          },
          {
            title: "仅提醒「等待输入 / 异常」",
            desc: "普通任务完成只更新悬浮条，不弹打扰卡片",
            checked: settings.notify_only_waiting,
            onChange: (v: boolean) => onPatch({ notify_only_waiting: v }),
          },
          {
            title: "前台窗口防打扰",
            desc: "目标 AI 窗口已在前台使用时，完成事件静默不弹窗",
            checked: settings.suppress_when_focused,
            onChange: (v: boolean) => onPatch({ suppress_when_focused: v }),
          },
          {
            title: "灵动岛贴边吸附隐藏",
            desc: "拖到屏幕上 / 左 / 右边缘自动吸附并隐藏为极窄状态光带，鼠标移入或有紧急提醒自动滑出",
            checked: settings.bar_edge_snap_hide,
            onChange: (v: boolean) => onPatch({ bar_edge_snap_hide: v }),
          },
          {
            title: "空闲时自动变窄",
            desc: "未吸附贴边时，空闲/运行中自动收成细胶囊，鼠标移入恢复完整高度",
            checked: settings.bar_auto_hide,
            onChange: (v: boolean) => onPatch({ bar_auto_hide: v }),
          },
          {
            title: "开机静默自启",
            desc: "登录 Windows 后后台无黑框启动，直接常驻悬浮条与托盘",
            checked: autostart,
            onChange: onAutostartChange,
          },
          {
            title: "分级提示音",
            desc: "不同事件播放不同和弦提示音，支持下方试听",
            checked: settings.sound_enabled,
            onChange: (v: boolean) => onPatch({ sound_enabled: v }),
          },
        ].map((opt) => (
          <label
            key={opt.title}
            className="flex cursor-pointer items-center justify-between gap-4 rounded-2xl border border-white/10 bg-slate-900/75 p-3.5"
          >
            <div>
              <div className="text-sm font-medium text-white">{opt.title}</div>
              <div className="mt-0.5 text-xs text-slate-400">{opt.desc}</div>
            </div>
            <input
              type="checkbox"
              checked={opt.checked}
              onChange={(e) => opt.onChange(e.target.checked)}
              className="h-4 w-4 shrink-0 accent-sky-400"
            />
          </label>
        ))}
      </div>

      <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
        <div className="rounded-2xl border border-white/10 bg-slate-900/75 p-4 space-y-3">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold text-white">弹窗角落与悬浮条位置</span>
            <button
              onClick={onResetBarPos}
              className="flex items-center gap-1 rounded-lg border border-white/10 bg-white/5 px-2.5 py-1 text-[11px] text-slate-300 hover:bg-white/10"
            >
              <RotateCcw className="h-3 w-3" /> 悬浮条回顶部居中
            </button>
          </div>
          <div className="grid grid-cols-3 gap-2">
            {[
              { id: "bottom_right", label: "右下角" },
              { id: "top_right", label: "右上角" },
              { id: "bottom_left", label: "左下角" },
            ].map((c) => (
              <button
                key={c.id}
                onClick={() => onPatch({ toast_corner: c.id })}
                className={`rounded-xl border py-1.5 text-xs font-medium transition ${
                  settings.toast_corner === c.id
                    ? "border-sky-400 bg-sky-500/20 text-sky-200"
                    : "border-white/10 bg-white/5 text-slate-300 hover:bg-white/10"
                }`}
              >
                {c.label}
              </button>
            ))}
          </div>

          <div className="pt-1">
            <div className="flex items-center justify-between text-xs text-slate-300">
              <span>最短耗时过滤（短任务不弹窗）</span>
              <span className="font-mono text-sky-300">{settings.min_duration_secs} 秒</span>
            </div>
            <input
              type="range"
              min={0}
              max={30}
              value={settings.min_duration_secs}
              onChange={(e) => onPatch({ min_duration_secs: Number(e.target.value) })}
              className="mt-1.5 w-full accent-sky-400"
            />
          </div>

          <div>
            <div className="flex items-center justify-between text-xs text-slate-300">
              <span>完成卡片停留时长（0 为常驻）</span>
              <span className="font-mono text-sky-300">
                {settings.toast_duration_ms === 0
                  ? "常驻"
                  : `${Math.round(settings.toast_duration_ms / 1000)} 秒`}
              </span>
            </div>
            <input
              type="range"
              min={0}
              max={20}
              value={Math.round(settings.toast_duration_ms / 1000)}
              onChange={(e) => onPatch({ toast_duration_ms: Number(e.target.value) * 1000 })}
              className="mt-1.5 w-full accent-sky-400"
            />
          </div>
        </div>

        <div className="rounded-2xl border border-white/10 bg-slate-900/75 p-4 space-y-3">
          <div className="text-xs font-semibold text-white">按工具独立启用提醒</div>
          <div className="flex flex-wrap gap-2">
            {ALL_TOOLS.map((t) => {
              const on = settings.enabled_tools.includes(t);
              return (
                <button
                  key={t}
                  onClick={() => toggleTool(t)}
                  className={`rounded-xl border px-3 py-1.5 text-xs font-medium transition ${
                    on
                      ? "border-emerald-400/50 bg-emerald-500/15 text-emerald-200"
                      : "border-white/10 bg-white/5 text-slate-500 line-through"
                  }`}
                >
                  {TOOL_META[t].label}
                </button>
              );
            })}
          </div>

          <div className="pt-2 border-t border-white/10">
            <div className="mb-2 flex items-center gap-1.5 text-xs font-semibold text-white">
              <Volume2 className="h-3.5 w-3.5 text-sky-400" /> 提示音试听
            </div>
            <div className="grid grid-cols-3 gap-2">
              {[
                { st: "waiting_input" as const, label: "等你输入" },
                { st: "completed" as const, label: "任务完成" },
                { st: "error" as const, label: "异常报错" },
              ].map((b) => (
                <button
                  key={b.st}
                  onClick={() => playStatusChime(b.st)}
                  className="rounded-xl border border-white/10 bg-white/5 py-1.5 text-xs text-slate-200 hover:border-sky-400/40 hover:bg-sky-500/15"
                >
                  试听 · {b.label}
                </button>
              ))}
            </div>
          </div>
        </div>
      </div>

      <div className="rounded-2xl border border-white/10 bg-slate-900/75 p-4">
        <div className="flex items-center gap-2 text-sm font-semibold text-white">
          <Sparkles className="h-4 w-4 text-amber-400" />
          模拟多 AI 事件测试（立即预览悬浮条 + 自绘卡片 + 托盘变色）
        </div>
        <div className="mt-3 grid grid-cols-2 gap-2.5 md:grid-cols-4">
          {[
            {
              label: "Antigravity 等待回答",
              ev: {
                tool: "antigravity",
                session_id: "demo-ag",
                event: "waiting_input",
                title: "Antigravity 需要选择方案",
                message: "请确认是否发布 v0.2.0 静默完整版？",
                cwd: "D:\\01_Workspace\\06_ProjectSet\\04_ai任务提醒",
                window_hint: "Antigravity",
              },
            },
            {
              label: "Codex 任务完成",
              ev: {
                tool: "codex",
                session_id: "demo-cx",
                event: "completed",
                title: "Codex · backend-api",
                message: "已完成 12 个接口迁移并通过全部集成测试。",
                cwd: "D:\\Projects\\backend-api",
                window_hint: "Codex",
              },
            },
            {
              label: "WorkBuddy 权限审批",
              ev: {
                tool: "workbuddy",
                session_id: "demo-wb",
                event: "waiting_input",
                title: "WorkBuddy 请求执行命令",
                message: "即将运行 npm run deploy:staging，是否批准执行？",
                cwd: "C:\\Users\\19437\\WorkBuddy",
                window_hint: "WorkBuddy",
              },
            },
            {
              label: "DeepSeek Harness 完成",
              ev: {
                tool: "deepseek_harness",
                session_id: "demo-dsh",
                event: "completed",
                title: "DeepSeek Harness · harness",
                message: "长任务推理与代码生成已完成，请审阅修改摘要。",
                cwd: "D:\\Documents\\deepseek-harness",
                window_hint: "DeepSeek",
              },
            },
          ].map((btn) => (
            <button
              key={btn.label}
              onClick={() => api.simulateEvent(btn.ev)}
              className="flex items-center justify-center gap-1.5 rounded-xl border border-white/10 bg-white/5 px-3 py-2.5 text-xs font-medium text-slate-200 transition hover:border-sky-400/40 hover:bg-sky-500/15 hover:text-white"
            >
              <Bell className="h-3.5 w-3.5 text-sky-400" /> {btn.label}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
