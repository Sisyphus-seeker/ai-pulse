import { useEffect, useRef, useState } from "react";
import { BellOff, ChevronDown, ChevronUp, Settings } from "lucide-react";
import { api } from "../lib/api";
import { getText } from "../lib/i18n";
import { playStatusChime } from "../lib/sound";
import type { AppSnapshot } from "../types/events";
import { MessageHubDrawer } from "./MessageHubDrawer";
import { STATUS_META } from "./ToolBadge";

export function FloatingBarApp() {
  const [snap, setSnap] = useState<AppSnapshot | null>(null);
  const [expanded, setExpanded] = useState(false);
  const [hovered, setHovered] = useState(false);
  const [edgeHidden, setEdgeHidden] = useState(false);
  const hideTimerRef = useRef<number | null>(null);

  useEffect(() => {
    api.getSnapshot().then(setSnap).catch(() => {});
    const unState = api.onState((next) => setSnap(next));
    const unChime = api.onChime((status) => playStatusChime(status));
    return () => {
      unState.then((fn) => fn());
      unChime.then((fn) => fn());
    };
  }, []);

  const sessions = snap?.sessions ?? [];
  const overall = snap?.overall_status ?? "idle";
  const meta = STATUS_META[overall];
  const autoHide = Boolean(snap?.settings.bar_auto_hide);
  const edgeSnapEnabled = Boolean(snap?.settings.bar_edge_snap_hide);
  const snappedEdge = snap?.snapped_edge ?? "none";
  const isUrgent = overall === "waiting_input" || overall === "error";

  const isEdgeDocked = edgeSnapEnabled && snappedEdge !== "none";
  const shouldEdgeHide = isEdgeDocked && !hovered && !expanded && !isUrgent;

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

  const isCompact = !isEdgeDocked && !edgeHidden && autoHide && !expanded && !hovered && !isUrgent;

  useEffect(() => {
    if (!edgeHidden) {
      api.setBarExpanded(expanded, sessions.length, isCompact).catch(() => {});
    }
  }, [expanded, sessions.length, isCompact, edgeHidden]);

  const lang = snap?.settings.language;
  const t = getText(lang);
  const waitingCount = sessions.filter((s) => s.status === "waiting_input").length;
  const workingCount = sessions.filter((s) => s.status === "working").length;
  const totalUnread = sessions.reduce((acc, s) => acc + (s.unread_count || (s.unread ? 1 : 0)), 0);

  const summary =
    waitingCount > 0
      ? t.barWaiting(waitingCount)
      : overall === "error"
      ? t.barError
      : workingCount > 0
      ? t.barWorking(workingCount)
      : totalUnread > 0
      ? t.barDone(totalUnread)
      : t.barIdle;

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
        className="flex h-[48px] w-full shrink-0 items-center justify-between gap-2 rounded-2xl border border-white/15 bg-slate-950/95 px-3 backdrop-blur-xl"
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

          <div data-tauri-drag-region className="min-w-0 flex-1">
            <div className="truncate text-[13px] font-semibold tracking-tight text-slate-100">
              {summary}
            </div>
          </div>

          {totalUnread > 0 && (
            <span
              onClick={() => setExpanded(true)}
              className="inline-flex h-5 min-w-5 cursor-pointer items-center justify-center rounded-full bg-amber-400 px-1.5 text-[10px] font-bold text-slate-950"
              title="点击打开消息收发中心"
            >
              {totalUnread > 99 ? "99+" : totalUnread}
            </span>
          )}
        </div>

        <div className="flex items-center gap-1">
          {snap?.settings.dnd && (
            <span className="rounded-lg bg-amber-500/15 p-1 text-amber-300" title="勿扰模式已开启">
              <BellOff className="h-3.5 w-3.5" />
            </span>
          )}
          <button
            onClick={() => setExpanded((v) => !v)}
            className="flex h-7 w-7 items-center justify-center rounded-lg text-slate-400 outline-none transition hover:bg-white/10 hover:text-white focus:outline-none"
            title={expanded ? "收起消息收发中心" : "展开消息收发中心"}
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

      {expanded && <MessageHubDrawer sessions={sessions} lang={lang} />}
    </div>
  );
}
