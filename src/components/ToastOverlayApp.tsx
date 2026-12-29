import { useEffect, useRef, useState } from "react";
import { ExternalLink, Folder, X } from "lucide-react";
import { api } from "../lib/api";
import { getText, statusLabel } from "../lib/i18n";
import { playStatusChime } from "../lib/sound";
import type { AppSnapshot, ToastAlert } from "../types/events";
import { folderName, formatRelativeTime, STATUS_META, ToolBadge } from "./ToolBadge";

export function ToastOverlayApp() {
  const [snap, setSnap] = useState<AppSnapshot | null>(null);
  const soundRef = useRef(true);
  const timersRef = useRef<Map<string, number>>(new Map());

  useEffect(() => {
    api.getSnapshot().then((s) => {
      setSnap(s);
      soundRef.current = s.settings.sound_enabled;
    });
    const unState = api.onState((next) => {
      setSnap(next);
      soundRef.current = next.settings.sound_enabled;
    });
    const unToast = api.onToast((toast) => {
      if (soundRef.current) {
        playStatusChime(toast.status);
      }
    });
    return () => {
      unState.then((f) => f());
      unToast.then((f) => f());
    };
  }, []);

  const toasts = snap?.toasts ?? [];
  const lang = snap?.settings.language;
  const txt = getText(lang);

  useEffect(() => {
    const activeIds = new Set(toasts.map((t) => t.id));
    for (const [id, handle] of timersRef.current.entries()) {
      if (!activeIds.has(id)) {
        window.clearTimeout(handle);
        timersRef.current.delete(id);
      }
    }
    for (const t of toasts) {
      if (t.auto_dismiss_ms > 0 && !timersRef.current.has(t.id)) {
        const handle = window.setTimeout(() => {
          timersRef.current.delete(t.id);
          api.dismissToast(t.id).catch(() => {});
        }, t.auto_dismiss_ms);
        timersRef.current.set(t.id, handle);
      }
    }
  }, [toasts]);

  const handleJump = (t: ToastAlert) => {
    api.focusSession({
      tool: t.tool,
      cwd: t.cwd,
      pid: t.pid,
      windowHint: t.window_hint,
      sessionKey: t.session_key,
    });
    api.dismissToast(t.id);
  };

  return (
    <div className="flex h-full w-full flex-col justify-end gap-2 bg-transparent p-1 text-slate-100">
      {toasts.map((t) => {
        const sm = STATUS_META[t.status];
        const dir = folderName(t.cwd);
        const pinned = t.auto_dismiss_ms === 0;
        return (
          <div
            key={t.id}
            onClick={() => handleJump(t)}
            className="animate-slide-in group relative flex cursor-pointer overflow-hidden rounded-2xl border border-white/18 bg-slate-950/95 backdrop-blur-xl transition hover:border-white/35"
          >
            <div className={`w-1.5 shrink-0 ${sm.accent}`} />

            <div className="flex min-w-0 flex-1 flex-col p-3">
              <div className="flex items-center justify-between gap-2">
                <div className="flex min-w-0 items-center gap-2">
                  <ToolBadge tool={t.tool} />
                  <span className="truncate text-[13px] font-semibold text-white">
                    {t.title}
                  </span>
                </div>
                <div className="flex shrink-0 items-center gap-1.5">
                  <span className={`rounded-md border px-1.5 py-0.5 text-[10px] font-medium ${sm.badge}`}>
                    {statusLabel(t.status, lang)}
                  </span>
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      api.dismissToast(t.id);
                    }}
                    className="rounded-lg p-1 text-slate-400 transition hover:bg-white/10 hover:text-white"
                    title="Dismiss"
                  >
                    <X className="h-3.5 w-3.5" />
                  </button>
                </div>
              </div>

              <p className="mt-2 line-clamp-2 text-xs leading-relaxed text-slate-300">
                {t.message}
              </p>

              <div className="mt-2.5 flex items-center justify-between gap-2 border-t border-white/8 pt-2 text-[11px]">
                <div className="flex min-w-0 items-center gap-2 text-slate-400">
                  {dir && (
                    <span className="flex min-w-0 items-center gap-1 truncate">
                      <Folder className="h-3 w-3 shrink-0 text-slate-500" />
                      <span className="truncate">{dir}</span>
                    </span>
                  )}
                  <span className="shrink-0 text-slate-500">
                    {pinned ? txt.pinnedUntilHandled : formatRelativeTime(t.created_at)}
                  </span>
                </div>
                <span className="flex shrink-0 items-center gap-1 font-medium text-sky-400 group-hover:text-sky-300">
                  {txt.jumpBack} <ExternalLink className="h-3 w-3" />
                </span>
              </div>
            </div>
          </div>
        );
      })}
    </div>
  );
}
