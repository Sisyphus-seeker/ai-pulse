import { CheckCircle2, Copy, Plug, RefreshCw, RotateCcw, Sparkles, Trash2 } from "lucide-react";
import { useState } from "react";
import { getText } from "../lib/i18n";
import type { IntegrationStatus, ToolKind } from "../types/events";
import { ToolBadge } from "./ToolBadge";

interface Props {
  items: IntegrationStatus[];
  port: number;
  lang?: string;
  busyId: string | null;
  errorMsg: string | null;
  successMsg: string | null;
  onRefresh: () => void;
  onInstall: (id: string) => void;
  onInstallAll: () => void;
  onUninstall: (id: string) => void;
  onRestore: (id: string) => void;
}

export function IntegrationPanel({
  items,
  port,
  lang,
  busyId,
  errorMsg,
  successMsg,
  onRefresh,
  onInstall,
  onInstallAll,
  onUninstall,
  onRestore,
}: Props) {
  const [copied, setCopied] = useState(false);
  const t = getText(lang);
  const detectedCount = items.filter((i) => i.detected).length;
  const allBusy = busyId === "__all__";
  const webhookSnippet = `curl -X POST http://127.0.0.1:${port}/api/event -H "Content-Type: application/json" -d "{\\"tool\\":\\"custom\\",\\"event\\":\\"completed\\",\\"title\\":\\"Build Done\\",\\"message\\":\\"All tests passed\\"}"`;

  const copyCurl = () => {
    navigator.clipboard.writeText(webhookSnippet).catch(() => {});
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  return (
    <div className="space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-base font-semibold text-white">{t.integrationsTitle}</h2>
          <p className="mt-0.5 text-xs text-slate-400">{t.integrationsDesc}</p>
        </div>
        <div className="flex items-center gap-2">
          <button
            disabled={allBusy || detectedCount === 0}
            onClick={onInstallAll}
            className="flex items-center gap-1.5 rounded-xl bg-sky-500 px-3.5 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-sky-400 disabled:opacity-45"
          >
            <Sparkles className="h-3.5 w-3.5" />
            {allBusy ? t.workingBtn : t.installAllBtn(detectedCount)}
          </button>
          <button
            disabled={allBusy}
            onClick={onRefresh}
            className="flex items-center gap-1.5 rounded-xl border border-white/10 bg-white/5 px-3 py-1.5 text-xs text-slate-200 transition hover:bg-white/10 disabled:opacity-45"
          >
            <RefreshCw className="h-3.5 w-3.5" /> {t.rescan}
          </button>
        </div>
      </div>

      {successMsg && (
        <div className="rounded-xl border border-emerald-500/35 bg-emerald-500/10 px-3.5 py-2.5 text-xs text-emerald-200">
          {successMsg}
        </div>
      )}

      {errorMsg && (
        <div className="rounded-xl border border-rose-500/35 bg-rose-500/10 px-3.5 py-2.5 text-xs text-rose-200">
          {errorMsg}
        </div>
      )}

      <div className="grid grid-cols-1 gap-3.5 md:grid-cols-2">
        {items.map((item) => {
          const loading = busyId === item.id;
          return (
            <div
              key={item.id}
              className="flex flex-col justify-between rounded-2xl border border-white/10 bg-slate-900/75 p-4 transition hover:border-white/20"
            >
              <div>
                <div className="flex items-center gap-2.5">
                  <ToolBadge tool={item.id as ToolKind} />
                  <div>
                    <div className="text-sm font-semibold text-white">{item.name}</div>
                    <div className="mt-0.5 flex items-center gap-1.5 text-[11px]">
                      <span className={item.detected ? "text-emerald-400" : "text-slate-500"}>
                        {item.detected ? t.detected : t.notDetected}
                      </span>
                      {item.installed && (
                        <span className="inline-flex items-center gap-0.5 rounded-md bg-emerald-500/15 px-1.5 py-0.5 text-[10px] font-medium text-emerald-300">
                          <CheckCircle2 className="h-3 w-3" /> {t.installed}
                        </span>
                      )}
                    </div>
                  </div>
                </div>

                <p className="mt-3 text-xs leading-relaxed text-slate-300">{item.detail}</p>
                <div className="mt-2 truncate rounded-lg bg-black/35 px-2.5 py-1.5 font-mono text-[10px] text-slate-400">
                  {item.config_path}
                </div>
              </div>

              <div className="mt-4 flex flex-wrap items-center justify-end gap-2">
                {item.has_backup && (
                  <button
                    disabled={loading}
                    onClick={() => onRestore(item.id)}
                    className="flex items-center gap-1 rounded-xl border border-amber-500/30 bg-amber-500/10 px-2.5 py-1.5 text-xs text-amber-200 transition hover:bg-amber-500/20 disabled:opacity-50"
                  >
                    <RotateCcw className="h-3.5 w-3.5" /> {t.restoreBtn}
                  </button>
                )}
                {item.installed ? (
                  <>
                    <button
                      disabled={loading}
                      onClick={() => onInstall(item.id)}
                      className="rounded-xl border border-white/10 bg-white/5 px-3 py-1.5 text-xs text-slate-200 transition hover:bg-white/10 disabled:opacity-50"
                    >
                      {loading ? t.workingBtn : t.updateBtn}
                    </button>
                    <button
                      disabled={loading}
                      onClick={() => onUninstall(item.id)}
                      className="flex items-center gap-1 rounded-xl border border-rose-500/30 bg-rose-500/10 px-3 py-1.5 text-xs text-rose-300 transition hover:bg-rose-500/20 disabled:opacity-50"
                    >
                      <Trash2 className="h-3.5 w-3.5" /> {t.uninstallBtn}
                    </button>
                  </>
                ) : (
                  <button
                    disabled={loading}
                    onClick={() => onInstall(item.id)}
                    className="flex items-center gap-1.5 rounded-xl bg-sky-500 px-3.5 py-1.5 text-xs font-medium text-slate-950 transition hover:bg-sky-400 disabled:opacity-50"
                  >
                    <Plug className="h-3.5 w-3.5" />
                    {loading ? t.workingBtn : t.installBtn}
                  </button>
                )}
              </div>
            </div>
          );
        })}
      </div>

      <div className="rounded-2xl border border-white/10 bg-slate-900/60 p-4">
        <div className="flex items-center justify-between">
          <div>
            <div className="text-xs font-semibold text-slate-200">{t.webhookTitle}</div>
            <div className="mt-0.5 text-[11px] text-slate-400">
              POST http://127.0.0.1:{port}/api/event · working / waiting_input / completed / error
            </div>
          </div>
          <button
            onClick={copyCurl}
            className="flex items-center gap-1 rounded-lg border border-white/10 bg-white/5 px-2.5 py-1 text-[11px] text-slate-200 hover:bg-white/10"
          >
            <Copy className="h-3 w-3" /> {copied ? t.copied : t.copyExample}
          </button>
        </div>
        <pre className="mt-2.5 overflow-x-auto rounded-xl bg-black/45 p-2.5 font-mono text-[11px] text-sky-300">
          {webhookSnippet}
        </pre>
      </div>
    </div>
  );
}
