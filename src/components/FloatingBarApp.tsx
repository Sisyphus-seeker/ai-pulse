import { useEffect, useRef, useState } from "react";
import { BellOff, ChevronDown, ChevronUp, ExternalLink, Settings, X } from "lucide-react";
import { api } from "../lib/api";
import { getText, statusLabel } from "../lib/i18n";
import type { AppSnapshot, SessionRecord } from "../types/events";
import { formatRelativeTime, STATUS_META, ToolBadge } from "./ToolBadge";

export function FloatingBarApp() {
  const [snap, setSnap] = useState<AppSnapshot | null>(null);
  const [expanded, setExpanded] = useState(false);
  const [hovered, setHovered] = useState(false);
  const [edgeHidden, setEdgeHidden] = useState(false);
  const hideTimerRef = useRef<number | null>(null);

  useEffect(() => {
    api.getSnapshot().then(setSnap).catch(() => {});
    const unlistenPromise = api.onState((next) => setSnap(next));
    return () => {
      unlistenPromise.then((fn) => fn());
    };
  }, []);

  const sessions = snap?.sessions ?? [];
  const overall = snap?.overall_status ?? "idle";
  const meta = STATUS_META[overall];
  const autoHide = Boolean(snap?.settings.bar_auto_hide);
  const edgeSnapEnabled = Boolean(snap?.settings.bar_edge_snap_hide);
  const snappedEdge = snap?.snapped_edge ?? "none";
  const isUrgent = overall === "waiting_input" || overall === "error";

  const shouldEdgeHide =
    edgeSnapEnabled && snappedEdge !== "none" && !hovered && !expanded && !isUrgent;

  useEffect(() => {
    if (hideTimerRef.current) {
      window.clearTimeout(hideTimerRef.current);
      hideTimerRef.current = null;
    }
    if (shouldEdgeHide) {
      hideTimerRef.current = window.setTimeout(() => {
        setEdgeHidden(true);
        api.setBarEdgeHidden(true).catch(() => {});
      }, 450);
    } else if (edgeHidden) {
      setEdgeHidden(false);
      api.setBarEdgeHidden(false).catch(() => {});
    }
    return () => {
      if (hideTimerRef.current) {
        window.clearTimeout(hideTimerRef.current);
        hideTimerRef.current = null;
      }
    };
  }, [shouldEdgeHide, edgeHidden]);

  const isCompact =
    !edgeHidden && autoHide && !expanded && !hovered && !isUrgent;

  useEffect(() => {
    if (!edgeHidden) {
      api.setBarExpanded(expanded, sessions.length, isCompact).catch(() => {});
    }
  }, [expanded, sessions.length, isCompact, edgeHidden]);

  const lang = snap?.settings.language;
  const t = getText(lang);
  const waitingCount = sessions.filter((s) => s.status === "waiting_input").length;
  const workingCount = sessions.filter((s) => s.status === "working").length;
  const unreadDone = sessions.filter((s) => s.status === "completed" && s.unread).length;

  const summary =
    waitingCount > 0
      ? t.barWaiting(waitingCount)
      : overall === "error"
      ? t.barError
      : workingCount > 0
      ? t.barWorking(workingCount)
      : unreadDone > 0
      ? t.barDone(unreadDone)
      : t.barIdle;

  const handleFocus = (s: SessionRecord) => {
    api.focusSession({
      tool: s.tool,
      cwd: s.cwd,
      pid: s.pid,
      windowHint: s.window_hint,
      sessionKey: s.key,
    });
  };

  if (edgeHidden) {
    const isTop = snappedEdge === "top";
    const isLeft = snappedEdge === "left";
    const shellCls = isTop
      ? "h-full w-full items-start justify-center"
      : isLeft
      ? "h-full w-full items-center justify-start"
      : "h-full w-full items-center justify-end";
    const pillCls = isTop
      ? "h-[6px] w-full rounded-b-full border-x border-b border-white/25 bg-slate-950/90 flex items-center justify-center"
      : isLeft
      ? "w-[6px] h-full rounded-r-full border-y border-r border-white/25 bg-slate-950/90 flex items-center justify-center"
      : "w-[6px] h-full rounded-l-full border-y border-l border-white/25 bg-slate-950/90 flex items-center justify-center";
    const glowCls = isTop
      ? `h-[3px] w-12 rounded-full ${meta.dot}`
      : `w-[3px] h-10 rounded-full ${meta.dot}`;
    return (
      <div
        onMouseEnter={() => setHovered(true)}
        className={`flex cursor-pointer bg-transparent ${shellCls}`}
        title={summary}
      >
        <div className={pillCls}>
          <span className={glowCls} />
        </div>
      </div>
    );
  }

  if (isCompact) {
    return (
      <div
        onMouseEnter={() => setHovered(true)}
        data-tauri-drag-region
        className="flex h-full w-full items-center justify-center bg-transparent text-slate-100"
      >
        <div
          data-tauri-drag-region
          className="flex h-full w-full items-center justify-center gap-2 rounded-full border border-white/15 bg-slate-950/92 px-3 backdrop-blur-xl"
        >
          <span className={`h-2 w-2 rounded-full ${meta.dot}`} />
          <span className="truncate text-[10px] font-medium text-slate-300">{summary}</span>
        </div>
      </div>
    );
  }

  return (
    <div
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      className="flex h-full w-full flex-col bg-transparent p-0.5 text-slate-100"
    >
      <div
        data-tauri-drag-region
        className="flex h-[48px] w-full items-center justify-between gap-2 rounded-2xl border border-white/15 bg-slate-950/95 px-3 backdrop-blur-xl"
      >
        <div
          data-tauri-drag-region
          className="flex min-w-0 flex-1 items-center gap-2.5 cursor-grab active:cursor-grabbing"
        >
          <span className="relative flex h-3 w-3 shrink-0 items-center justify-center">
            {(overall === "waiting_input" || overall === "working") && (
              <span
                className={`animate-pulse-ring absolute inline-flex h-full w-full rounded-full ${meta.dot}`}
              />
            )}
            <span className={`relative inline-flex h-2.5 w-2.5 rounded-full ${meta.dot}`} />
          </span>

          <div className="min-w-0 flex-1">
            <div className="truncate text-[13px] font-semibold tracking-tight text-slate-100">
              {summary}
            </div>
          </div>

          {sessions.length > 0 && (
            <div className="flex items-center -space-x-1">
              {sessions.slice(0, 3).map((s) => (
                <span
                  key={s.key}
                  className={`h-2 w-2 rounded-full ring-2 ring-slate-950 ${STATUS_META[s.status].dot}`}
                  title={s.title}
                />
              ))}
            </div>
          )}
        </div>

        <div className="flex items-center gap-1">
          {snap?.settings.dnd && (
            <span
              className="rounded-lg bg-amber-500/15 p-1 text-amber-300"
              title="勿扰模式已开启"
            >
              <BellOff className="h-3.5 w-3.5" />
            </span>
          )}
          <button
            onClick={() => setExpanded((v) => !v)}
            className="flex h-7 w-7 items-center justify-center rounded-lg text-slate-400 outline-none transition hover:bg-white/10 hover:text-white focus:outline-none"
            title={expanded ? "收起会话列表" : "展开会话列表"}
          >
            {expanded ? <ChevronUp className="h-4 w-4" /> : <ChevronDown className="h-4 w-4" />}
          </button>
          <button
            onClick={() => api.openSettingsWindow()}
            className="flex h-7 w-7 items-center justify-center rounded-lg text-slate-400 outline-none transition hover:bg-white/10 hover:text-white focus:outline-none"
            title="打开工具接入与设置"
          >
            <Settings className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {expanded && (
        <div className="mt-1.5 flex min-h-0 flex-1 flex-col overflow-hidden rounded-2xl border border-white/15 bg-slate-950/95 backdrop-blur-xl">
          <div className="flex items-center justify-between border-b border-white/10 px-3 py-2 text-[11px] text-slate-400">
            <span>{t.activeSessions(sessions.length)}</span>
            <span>{t.clickToJump}</span>
          </div>

          <div className="custom-scroll flex-1 space-y-1.5 overflow-y-auto p-2">
            {sessions.length === 0 ? (
              <div className="py-5 text-center text-xs text-slate-500">
                {t.noSessions}
              </div>
            ) : (
              sessions.map((s) => {
                const sm = STATUS_META[s.status];
                return (
                  <div
                    key={s.key}
                    onClick={() => handleFocus(s)}
                    className="group flex cursor-pointer items-start gap-2.5 rounded-xl border border-white/8 bg-white/[0.03] p-2 transition hover:border-white/20 hover:bg-white/[0.08]"
                  >
                    <ToolBadge tool={s.tool} />
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center justify-between gap-1.5">
                        <span className="truncate text-xs font-medium text-slate-100">
                          {s.title}
                        </span>
                        <span
                          className={`shrink-0 rounded-md border px-1.5 py-0.5 text-[10px] font-medium ${sm.badge}`}
                        >
                          {statusLabel(s.status, lang)}
                        </span>
                      </div>
                      <p className="mt-0.5 truncate text-[11px] text-slate-400">{s.message}</p>
                      <div className="mt-1 flex items-center justify-between text-[10px] text-slate-500">
                        <span>{formatRelativeTime(s.updated_at)}</span>
                        <span className="flex items-center gap-0.5 text-sky-400 opacity-0 transition group-hover:opacity-100">
                          {t.jumpBack} <ExternalLink className="h-2.5 w-2.5" />
                        </span>
                      </div>
                    </div>
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        api.clearSession(s.key);
                      }}
                      className="rounded p-0.5 text-slate-500 opacity-0 transition hover:bg-white/10 hover:text-slate-200 group-hover:opacity-100"
                      title="移除此会话"
                    >
                      <X className="h-3.5 w-3.5" />
                    </button>
                  </div>
                );
              })
            )}
          </div>
        </div>
      )}
    </div>
  );
}
