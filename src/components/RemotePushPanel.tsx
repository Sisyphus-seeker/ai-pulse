import { Send, Smartphone } from "lucide-react";
import { useState } from "react";
import { api } from "../lib/api";
import { normalizeLang } from "../lib/i18n";
import type { RemotePushConfig } from "../types/events";

interface Props {
  config: RemotePushConfig;
  lang?: string;
  onChange: (next: RemotePushConfig) => void;
}

const PROVIDERS = [
  { id: "feishu", zh: "飞书机器人", en: "Feishu / Lark", hint: "https://open.feishu.cn/open-apis/bot/v2/hook/..." },
  { id: "dingtalk", zh: "钉钉机器人", en: "DingTalk", hint: "https://oapi.dingtalk.com/robot/send?access_token=..." },
  { id: "wecom", zh: "企业微信", en: "WeCom", hint: "https://qyapi.weixin.qq.com/cgi-bin/webhook/send?key=..." },
  { id: "bark", zh: "Bark (iOS)", en: "Bark (iOS)", hint: "https://api.day.app/YOUR_DEVICE_KEY" },
  { id: "ntfy", zh: "ntfy.sh", en: "ntfy.sh", hint: "https://ntfy.sh/my-ai-pulse-topic" },
  { id: "webhook", zh: "通用 Webhook", en: "Custom Webhook", hint: "https://example.com/webhook" },
];

export function RemotePushPanel({ config, lang, onChange }: Props) {
  const en = normalizeLang(lang) === "en-US";
  const [testing, setTesting] = useState(false);
  const [feedback, setFeedback] = useState<{ ok: boolean; text: string } | null>(null);

  const activeProvider = PROVIDERS.find((p) => p.id === config.provider) ?? PROVIDERS[0];

  const handleTest = async () => {
    setTesting(true);
    setFeedback(null);
    try {
      const msg = await api.testRemotePush(config);
      setFeedback({ ok: true, text: en ? "Test push sent successfully!" : msg });
    } catch (e) {
      setFeedback({ ok: false, text: String(e) });
    } finally {
      setTesting(false);
    }
  };

  return (
    <div className="space-y-4">
      <div className="rounded-2xl border border-white/10 bg-slate-900/75 p-4">
        <div className="flex items-center justify-between gap-4">
          <div className="flex items-center gap-3">
            <div className="flex h-9 w-9 items-center justify-center rounded-xl bg-amber-500/15 text-amber-300 ring-1 ring-amber-400/30">
              <Smartphone className="h-4 w-4" />
            </div>
            <div>
              <div className="text-sm font-semibold text-white">
                {en ? "Away-from-Desk Remote Push Relay" : "离席手机 / IM 延迟补发"}
              </div>
              <div className="mt-0.5 text-xs text-slate-400">
                {en
                  ? "If an alert stays unread on desktop past the delay, forward it automatically to your phone or team chat."
                  : "离开工位时，若桌面提醒超过设定延迟仍未被点击处理，自动转发到手机或飞书/钉钉/企微。"}
              </div>
            </div>
          </div>
          <input
            type="checkbox"
            checked={config.enabled}
            onChange={(e) => onChange({ ...config, enabled: e.target.checked })}
            className="h-4 w-4 shrink-0 accent-sky-400"
          />
        </div>
      </div>

      <div className="rounded-2xl border border-white/10 bg-slate-900/75 p-4 space-y-4">
        <div>
          <div className="mb-2 text-xs font-semibold text-slate-200">
            {en ? "Push Channel" : "选择推送通道"}
          </div>
          <div className="grid grid-cols-2 gap-2 md:grid-cols-3">
            {PROVIDERS.map((p) => (
              <button
                key={p.id}
                onClick={() => onChange({ ...config, provider: p.id })}
                className={`rounded-xl border px-3 py-2 text-xs font-medium transition ${
                  config.provider === p.id
                    ? "border-sky-400 bg-sky-500/20 text-sky-200"
                    : "border-white/10 bg-white/5 text-slate-300 hover:bg-white/10"
                }`}
              >
                {en ? p.en : p.zh}
              </button>
            ))}
          </div>
        </div>

        <div>
          <label className="mb-1.5 block text-xs font-semibold text-slate-200">
            {en ? "Webhook / Push URL" : "推送地址 (Webhook / Endpoint URL)"}
          </label>
          <input
            type="text"
            value={config.endpoint}
            onChange={(e) => onChange({ ...config, endpoint: e.target.value })}
            placeholder={activeProvider.hint}
            className="w-full rounded-xl border border-white/12 bg-black/40 px-3 py-2 font-mono text-xs text-slate-100 placeholder:text-slate-600 focus:border-sky-400 focus:outline-none"
          />
        </div>

        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
          <div>
            <div className="flex items-center justify-between text-xs text-slate-300">
              <span>{en ? "Unread Delay Before Push" : "未处理延迟补发时间（0 为立即推送）"}</span>
              <span className="font-mono text-sky-300">{config.delay_secs}s</span>
            </div>
            <input
              type="range"
              min={0}
              max={180}
              step={5}
              value={config.delay_secs}
              onChange={(e) => onChange({ ...config, delay_secs: Number(e.target.value) })}
              className="mt-1.5 w-full accent-sky-400"
            />
          </div>

          <label className="flex cursor-pointer items-center justify-between gap-3 rounded-xl border border-white/8 bg-black/25 px-3.5 py-2.5">
            <div>
              <div className="text-xs font-medium text-white">
                {en ? "Urgent Alerts Only" : "仅补发「等待输入 / 异常」"}
              </div>
              <div className="text-[11px] text-slate-400">
                {en ? "Skip ordinary task completions" : "避免普通完成消息频繁轰炸手机"}
              </div>
            </div>
            <input
              type="checkbox"
              checked={config.only_waiting}
              onChange={(e) => onChange({ ...config, only_waiting: e.target.checked })}
              className="h-4 w-4 accent-sky-400"
            />
          </label>
        </div>

        {feedback && (
          <div
            className={`rounded-xl border px-3 py-2 text-xs ${
              feedback.ok
                ? "border-emerald-500/35 bg-emerald-500/10 text-emerald-200"
                : "border-rose-500/35 bg-rose-500/10 text-rose-200"
            }`}
          >
            {feedback.text}
          </div>
        )}

        <div className="flex justify-end">
          <button
            disabled={testing || !config.endpoint.trim()}
            onClick={handleTest}
            className="flex items-center gap-1.5 rounded-xl bg-sky-500 px-4 py-2 text-xs font-medium text-slate-950 transition hover:bg-sky-400 disabled:opacity-45"
          >
            <Send className="h-3.5 w-3.5" />
            {testing
              ? en
                ? "Sending..."
                : "发送中..."
              : en
              ? "Send Test Push"
              : "发送远程测试"}
          </button>
        </div>
      </div>
    </div>
  );
}
