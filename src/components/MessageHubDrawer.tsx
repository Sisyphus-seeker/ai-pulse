import { useEffect, useRef, useState } from "react";
import { Check, Copy, ExternalLink, Folder, Send, X } from "lucide-react";
import { api } from "../lib/api";
import { normalizeLang, statusLabel } from "../lib/i18n";
import type { SessionRecord } from "../types/events";
import { folderName, formatRelativeTime, STATUS_META, TOOL_META, ToolBadge } from "./ToolBadge";

interface Props {
  sessions: SessionRecord[];
  lang?: string;
}

const QUICK_REPLIES_ZH = ["同意，继续执行", "先给方案再改代码", "跑一下测试检查"];
const QUICK_REPLIES_EN = ["Approved, continue", "Show plan first", "Run tests to verify"];

export function MessageHubDrawer({ sessions, lang }: Props) {
  const en = normalizeLang(lang) === "en-US";
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [onlyUnread, setOnlyUnread] = useState(false);
  const [draft, setDraft] = useState("");
  const [pasteOnly, setPasteOnly] = useState(false);
  const [sending, setSending] = useState(false);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const endRef = useRef<HTMLDivElement | null>(null);

  const visibleSessions = onlyUnread ? sessions.filter((s) => s.unread) : sessions;

  useEffect(() => {
    if (visibleSessions.length === 0) {
      setSelectedKey(null);
      return;
    }
    if (!selectedKey || !visibleSessions.some((s) => s.key === selectedKey)) {
      const preferred =
        visibleSessions.find((s) => s.status === "waiting_input") ??
        visibleSessions.find((s) => s.unread) ??
        visibleSessions[0];
      setSelectedKey(preferred.key);
    }
  }, [visibleSessions, selectedKey]);

  const active = visibleSessions.find((s) => s.key === selectedKey) ?? null;

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [active?.key, active?.messages?.length]);

  const handleSend = async () => {
    if (!active || !draft.trim() || sending) return;
    setSending(true);
    setFeedback(null);
    try {
      const note = await api.sendReply(active.key, draft.trim(), !pasteOnly);
      setDraft("");
      setFeedback({ ok: true, text: note });
      window.setTimeout(() => setFeedback(null), 2600);
    } catch (e) {
      setFeedback({ ok: false, text: String(e) });
    } finally {
      setSending(false);
    }
  };

  const handleCopy = (id: string, text: string) => {
    navigator.clipboard.writeText(text).catch(() => {});
    setCopiedId(id);
    window.setTimeout(() => setCopiedId(null), 1500);
  };

  const quickChips = en ? QUICK_REPLIES_EN : QUICK_REPLIES_ZH;

  return (
    <div className="mt-1.5 flex min-h-0 flex-1 overflow-hidden rounded-2xl border border-white/15 bg-slate-950/96 backdrop-blur-xl">
      {/* Left: Sessions List */}
      <aside className="flex w-[212px] shrink-0 flex-col border-r border-white/10 bg-slate-900/50">
        <div className="flex items-center justify-between border-b border-white/10 px-2.5 py-2">
          <span className="text-[11px] font-semibold text-slate-300">
            {en ? `Inbox (${sessions.length})` : `消息收件箱 (${sessions.length})`}
          </span>
          <button
            onClick={() => setOnlyUnread((v) => !v)}
            className={`rounded-md px-1.5 py-0.5 text-[10px] transition ${
              onlyUnread
                ? "bg-sky-500/25 text-sky-300"
                : "text-slate-400 hover:bg-white/10 hover:text-white"
            }`}
          >
            {onlyUnread ? (en ? "Unread" : "仅未读") : en ? "All" : "全部"}
          </button>
        </div>

        <div className="custom-scroll flex-1 space-y-1 overflow-y-auto p-1.5">
          {visibleSessions.length === 0 ? (
            <div className="px-2 py-8 text-center text-[11px] text-slate-500">
              {en ? "No AI messages yet" : "暂无 AI 消息，可在设置里模拟测试或接入工具"}
            </div>
          ) : (
            visibleSessions.map((s) => {
              const sm = STATUS_META[s.status];
              const isSel = s.key === active?.key;
              return (
                <div
                  key={s.key}
                  onClick={() => {
                    setSelectedKey(s.key);
                    setFeedback(null);
                  }}
                  className={`group flex cursor-pointer items-start gap-2 rounded-xl border p-2 transition ${
                    isSel
                      ? "border-sky-400/45 bg-sky-500/12"
                      : "border-transparent bg-white/[0.02] hover:border-white/12 hover:bg-white/[0.06]"
                  }`}
                >
                  <ToolBadge tool={s.tool} />
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center justify-between gap-1">
                      <span className="truncate text-[11px] font-semibold text-slate-100">
                        {s.title}
                      </span>
                      {s.unread_count > 0 ? (
                        <span className="inline-flex h-4 min-w-4 shrink-0 items-center justify-center rounded-full bg-amber-400 px-1 text-[9px] font-bold text-slate-950">
                          {s.unread_count > 9 ? "9+" : s.unread_count}
                        </span>
                      ) : (
                        <span className={`h-2 w-2 shrink-0 rounded-full ${sm.dot}`} />
                      )}
                    </div>
                    <p className="mt-0.5 truncate text-[10px] text-slate-400">{s.message}</p>
                    <div className="mt-1 flex items-center justify-between text-[9px] text-slate-500">
                      <span>{formatRelativeTime(s.updated_at)}</span>
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          api.clearSession(s.key);
                        }}
                        className="rounded p-0.5 text-slate-500 opacity-0 hover:bg-white/10 hover:text-slate-200 group-hover:opacity-100"
                        title={en ? "Remove" : "移除"}
                      >
                        <X className="h-3 w-3" />
                      </button>
                    </div>
                  </div>
                </div>
              );
            })
          )}
        </div>
      </aside>

      {/* Right: Conversation Thread + Reply Composer */}
      <section className="flex min-w-0 flex-1 flex-col">
        {!active ? (
          <div className="flex flex-1 flex-col items-center justify-center p-6 text-center text-xs text-slate-500">
            <p>{en ? "Select a session on the left to view full replies and reply directly." : "在左侧选择任意 AI 会话，查看完整回复并直接发消息"}</p>
          </div>
        ) : (
          <>
            <div className="flex items-center justify-between gap-2 border-b border-white/10 bg-slate-900/40 px-3 py-2">
              <div className="flex min-w-0 items-center gap-2">
                <ToolBadge tool={active.tool} />
                <div className="min-w-0">
                  <div className="flex items-center gap-1.5">
                    <span className="truncate text-xs font-semibold text-white">
                      {active.title}
                    </span>
                    <span
                      className={`shrink-0 rounded border px-1.5 py-0.5 text-[9px] font-medium ${STATUS_META[active.status].badge}`}
                    >
                      {statusLabel(active.status, lang)}
                    </span>
                  </div>
                  {active.cwd && (
                    <div className="flex items-center gap-1 truncate text-[10px] text-slate-500">
                      <Folder className="h-2.5 w-2.5 shrink-0" />
                      <span className="truncate">{folderName(active.cwd)}</span>
                    </div>
                  )}
                </div>
              </div>

              <div className="flex shrink-0 items-center gap-1.5">
                {active.unread && (
                  <button
                    onClick={() => api.markSessionRead(active.key)}
                    className="rounded-lg border border-white/10 bg-white/5 px-2 py-1 text-[10px] text-slate-300 hover:bg-white/10"
                  >
                    {en ? "Mark Read" : "标为已读"}
                  </button>
                )}
                <button
                  onClick={() =>
                    api.focusSession({
                      tool: active.tool,
                      cwd: active.cwd,
                      pid: active.pid,
                      windowHint: active.window_hint,
                      sessionKey: active.key,
                    })
                  }
                  className="flex items-center gap-1 rounded-lg border border-sky-400/30 bg-sky-500/15 px-2 py-1 text-[10px] font-medium text-sky-300 hover:bg-sky-500/25"
                >
                  {en ? "Open App" : "切回窗口"} <ExternalLink className="h-2.5 w-2.5" />
                </button>
              </div>
            </div>

            <div className="custom-scroll flex-1 space-y-2.5 overflow-y-auto p-3 select-text">
              {(active.messages?.length ? active.messages : [{
                id: "latest",
                role: "assistant",
                content: active.message,
                status: active.status,
                timestamp: active.updated_at,
              }]).map((m) => {
                const isUser = m.role === "user";
                return (
                  <div
                    key={m.id}
                    className={`flex flex-col ${isUser ? "items-end" : "items-start"}`}
                  >
                    <div
                      className={`group relative max-w-[92%] rounded-2xl border px-3 py-2 text-xs leading-relaxed ${
                        isUser
                          ? "rounded-tr-sm border-sky-400/30 bg-sky-500/20 text-sky-100"
                          : "rounded-tl-sm border-white/10 bg-white/[0.05] text-slate-200"
                      }`}
                    >
                      <div className="whitespace-pre-wrap break-words font-sans">
                        {m.content}
                      </div>
                      <div className="mt-1.5 flex items-center justify-between gap-3 text-[10px] text-slate-400">
                        <span>
                          {formatRelativeTime(m.timestamp)}
                          {m.delivery_note ? ` · ${m.delivery_note}` : ""}
                        </span>
                        <button
                          onClick={() => handleCopy(m.id, m.content)}
                          className="flex items-center gap-0.5 text-slate-400 opacity-0 transition hover:text-white group-hover:opacity-100"
                        >
                          {copiedId === m.id ? (
                            <Check className="h-3 w-3 text-emerald-400" />
                          ) : (
                            <Copy className="h-3 w-3" />
                          )}
                        </button>
                      </div>
                    </div>
                  </div>
                );
              })}
              <div ref={endRef} />
            </div>

            <div className="border-t border-white/10 bg-slate-900/60 p-2.5 space-y-2">
              <div className="flex flex-wrap items-center gap-1.5">
                {quickChips.map((chip) => (
                  <button
                    key={chip}
                    onClick={() => setDraft(chip)}
                    className="rounded-lg border border-white/10 bg-white/[0.04] px-2 py-0.5 text-[10px] text-slate-300 transition hover:border-sky-400/40 hover:bg-sky-500/15 hover:text-white"
                  >
                    {chip}
                  </button>
                ))}
              </div>

              {feedback && (
                <div
                  className={`rounded-lg px-2.5 py-1 text-[10px] ${
                    feedback.ok
                      ? "bg-emerald-500/15 text-emerald-300"
                      : "bg-rose-500/15 text-rose-300"
                  }`}
                >
                  {feedback.text}
                </div>
              )}

              <div className="flex items-end gap-2">
                <textarea
                  rows={2}
                  value={draft}
                  onChange={(e) => setDraft(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter" && !e.shiftKey) {
                      e.preventDefault();
                      handleSend();
                    }
                  }}
                  placeholder={
                    en
                      ? `Reply to ${TOOL_META[active.tool]?.label ?? "AI"}… (Enter to send)`
                      : `向 ${TOOL_META[active.tool]?.label ?? "AI"} 发送消息… (Enter 发送，Shift+Enter 换行)`
                  }
                  className="custom-scroll flex-1 resize-none rounded-xl border border-white/12 bg-black/45 px-2.5 py-2 text-xs text-slate-100 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none select-text"
                />
                <div className="flex flex-col items-end gap-1.5">
                  <label className="flex cursor-pointer items-center gap-1 text-[10px] text-slate-400 hover:text-slate-200">
                    <input
                      type="checkbox"
                      checked={pasteOnly}
                      onChange={(e) => setPasteOnly(e.target.checked)}
                      className="h-3 w-3 accent-sky-400"
                    />
                    {en ? "Paste only" : "仅粘贴不回车"}
                  </label>
                  <button
                    disabled={sending || !draft.trim()}
                    onClick={handleSend}
                    className="flex items-center gap-1 rounded-xl bg-sky-500 px-3 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-sky-400 disabled:opacity-40"
                  >
                    <Send className="h-3 w-3" />
                    {sending ? (en ? "Sending" : "发送中") : en ? "Send" : "发送"}
                  </button>
                </div>
              </div>
            </div>
          </>
        )}
      </section>
    </div>
  );
}
