import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Activity,
  Globe,
  History,
  Minus,
  Plug,
  Sliders,
  Smartphone,
  Square,
  Trash2,
  X,
} from "lucide-react";
import { api } from "../lib/api";
import { getText, normalizeLang, statusLabel } from "../lib/i18n";
import type { AppSettings, AppSnapshot, IntegrationStatus } from "../types/events";
import { IntegrationPanel } from "./IntegrationPanel";
import { RemotePushPanel } from "./RemotePushPanel";
import { RulesPanel } from "./RulesPanel";
import { formatRelativeTime, STATUS_META, ToolBadge } from "./ToolBadge";

type TabKey = "integrations" | "rules" | "push" | "history";

export function SettingsApp() {
  const [tab, setTab] = useState<TabKey>("integrations");
  const [snap, setSnap] = useState<AppSnapshot | null>(null);
  const [integrations, setIntegrations] = useState<IntegrationStatus[]>([]);
  const [autostart, setAutostart] = useState(false);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [successMsg, setSuccessMsg] = useState<string | null>(null);

  const loadAll = () => {
    api.getSnapshot().then(setSnap).catch(() => {});
    api.listIntegrations().then(setIntegrations).catch(() => {});
    api.getAutostart().then(setAutostart).catch(() => {});
  };

  useEffect(() => {
    loadAll();
    const unState = api.onState(setSnap);
    return () => {
      unState.then((fn) => fn());
    };
  }, []);

  const patchSettings = (patch: Partial<AppSettings>) => {
    if (!snap) return;
    api.updateSettings({ ...snap.settings, ...patch }).then(setSnap);
  };

  const runAction = async (id: string, fn: (id: string) => Promise<IntegrationStatus[]>) => {
    setBusyId(id);
    setErrorMsg(null);
    setSuccessMsg(null);
    try {
      setIntegrations(await fn(id));
    } catch (e) {
      setErrorMsg(String(e));
    } finally {
      setBusyId(null);
    }
  };

  const handleInstallAll = async () => {
    setBusyId("__all__");
    setErrorMsg(null);
    setSuccessMsg(null);
    try {
      const next = await api.installAllDetected();
      setIntegrations(next);
      const count = next.filter((i) => i.detected && i.installed).length;
      setSuccessMsg(getText(snap?.settings.language).installAllDone(count));
    } catch (e) {
      setErrorMsg(String(e));
      api.listIntegrations().then(setIntegrations).catch(() => {});
    } finally {
      setBusyId(null);
    }
  };

  const lang = normalizeLang(snap?.settings.language);
  const t = getText(lang);
  const online = snap?.server_online ?? false;
  const appWindow = getCurrentWindow();

  return (
    <div className="flex h-full w-full flex-col overflow-hidden border border-white/10 bg-slate-950 text-slate-100">
      <header
        data-tauri-drag-region
        onDoubleClick={() => appWindow.toggleMaximize().catch(() => {})}
        className="flex items-center justify-between gap-3 border-b border-white/10 bg-slate-900/90 py-2.5 pl-4 pr-2.5 select-none"
      >
        <div data-tauri-drag-region className="flex min-w-0 items-center gap-3">
          <div
            data-tauri-drag-region
            className="flex h-8 w-8 shrink-0 items-center justify-center rounded-xl bg-sky-500/20 text-sky-400 ring-1 ring-sky-400/30"
          >
            <Activity className="h-4 w-4" />
          </div>
          <div data-tauri-drag-region className="min-w-0">
            <div data-tauri-drag-region className="flex items-center gap-2">
              <h1 className="text-sm font-semibold tracking-tight text-white">AI Pulse v0.4.0</h1>
              <span
                className={`inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[10px] font-medium ${
                  online
                    ? "bg-emerald-500/15 text-emerald-300"
                    : "bg-rose-500/15 text-rose-300"
                }`}
              >
                <span
                  className={`h-1.5 w-1.5 rounded-full ${
                    online ? "bg-emerald-400" : "bg-rose-400"
                  }`}
                />
                {online ? `127.0.0.1:${snap?.server_port}` : t.offline}
              </span>
            </div>
            <p data-tauri-drag-region className="truncate text-[11px] text-slate-400">
              {t.subtitle}
            </p>
          </div>
        </div>

        <div className="flex shrink-0 items-center gap-2">
          <nav className="flex items-center gap-1 rounded-xl border border-white/10 bg-black/30 p-1">
            {[
              { key: "integrations" as const, label: t.tabIntegrations, icon: Plug },
              { key: "rules" as const, label: t.tabRules, icon: Sliders },
              { key: "push" as const, label: t.tabPush, icon: Smartphone },
              { key: "history" as const, label: t.tabHistory, icon: History },
            ].map(({ key, label, icon: Icon }) => (
              <button
                key={key}
                onClick={() => setTab(key)}
                className={`flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-medium transition ${
                  tab === key
                    ? "bg-sky-500 text-slate-950"
                    : "text-slate-300 hover:bg-white/5 hover:text-white"
                }`}
              >
                <Icon className="h-3.5 w-3.5" /> {label}
              </button>
            ))}
          </nav>

          <button
            onClick={() =>
              patchSettings({ language: lang === "zh-CN" ? "en-US" : "zh-CN" })
            }
            className="flex items-center gap-1 rounded-xl border border-white/10 bg-white/5 px-2.5 py-1.5 text-xs font-medium text-slate-200 hover:bg-white/10"
            title="Switch Language / 切换中英文"
          >
            <Globe className="h-3.5 w-3.5 text-sky-400" />
            {lang === "zh-CN" ? "EN" : "中"}
          </button>

          <div className="ml-1 flex items-center gap-0.5 border-l border-white/10 pl-2">
            <button
              onClick={() => appWindow.minimize().catch(() => {})}
              className="flex h-7 w-7 items-center justify-center rounded-lg text-slate-400 transition hover:bg-white/10 hover:text-white"
              title="最小化"
            >
              <Minus className="h-3.5 w-3.5" />
            </button>
            <button
              onClick={() => appWindow.toggleMaximize().catch(() => {})}
              className="flex h-7 w-7 items-center justify-center rounded-lg text-slate-400 transition hover:bg-white/10 hover:text-white"
              title="最大化 / 还原"
            >
              <Square className="h-3 w-3" />
            </button>
            <button
              onClick={() => appWindow.hide().catch(() => {})}
              className="flex h-7 w-7 items-center justify-center rounded-lg text-slate-400 transition hover:bg-rose-500/85 hover:text-white"
              title="关闭到托盘"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>
      </header>

      <main className="custom-scroll flex-1 overflow-y-auto p-5">
        {tab === "integrations" && (
          <IntegrationPanel
            items={integrations}
            port={snap?.server_port ?? 17320}
            lang={lang}
            busyId={busyId}
            errorMsg={errorMsg}
            successMsg={successMsg}
            onRefresh={loadAll}
            onInstall={(id) => runAction(id, api.installIntegration)}
            onInstallAll={handleInstallAll}
            onUninstall={(id) => runAction(id, api.uninstallIntegration)}
            onRestore={(id) => runAction(id, api.restoreBackup)}
          />
        )}

        {tab === "rules" && snap?.settings && (
          <RulesPanel
            settings={snap.settings}
            autostart={autostart}
            onPatch={patchSettings}
            onAutostartChange={(v) => api.setAutostart(v).then(setAutostart).catch(() => {})}
            onResetBarPos={() => api.resetBarPosition().then(setSnap).catch(() => {})}
          />
        )}

        {tab === "push" && snap?.settings && (
          <RemotePushPanel
            config={snap.settings.remote_push}
            lang={lang}
            onChange={(remote_push) => patchSettings({ remote_push })}
          />
        )}

        {tab === "history" && (
          <div className="space-y-3">
            <div className="flex items-center justify-between">
              <h2 className="text-sm font-semibold text-white">
                {t.historyTitle(snap?.history.length ?? 0)}
              </h2>
              <button
                onClick={() => api.clearHistory()}
                className="flex items-center gap-1 rounded-xl border border-white/10 bg-white/5 px-3 py-1.5 text-xs text-slate-300 hover:bg-white/10"
              >
                <Trash2 className="h-3.5 w-3.5" /> {t.clearHistory}
              </button>
            </div>
            {(snap?.history.length ?? 0) === 0 ? (
              <div className="rounded-2xl border border-dashed border-white/10 py-12 text-center text-xs text-slate-500">
                {t.emptyHistory}
              </div>
            ) : (
              <div className="space-y-2">
                {snap!.history.map((h) => {
                  const sm = STATUS_META[h.status];
                  return (
                    <div
                      key={h.id}
                      onClick={() => api.focusSession({ tool: h.tool, cwd: h.cwd })}
                      className="flex cursor-pointer items-start gap-3 rounded-2xl border border-white/8 bg-slate-900/70 p-3.5 transition hover:border-white/20"
                    >
                      <ToolBadge tool={h.tool} />
                      <div className="min-w-0 flex-1">
                        <div className="flex items-center justify-between gap-2">
                          <span className="truncate text-xs font-semibold text-white">
                            {h.title}
                          </span>
                          <div className="flex items-center gap-2">
                            <span className={`rounded-md border px-1.5 py-0.5 text-[10px] ${sm.badge}`}>
                              {statusLabel(h.status, lang)}
                            </span>
                            <span className="text-[11px] text-slate-500">
                              {formatRelativeTime(h.timestamp)}
                            </span>
                          </div>
                        </div>
                        <p className="mt-1 text-xs text-slate-400">{h.message}</p>
                      </div>
                    </div>
                  );
                })}
              </div>
            )}
          </div>
        )}
      </main>
    </div>
  );
}
