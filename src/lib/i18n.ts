import type { SessionStatus } from "../types/events";

export type Lang = "zh-CN" | "en-US";

export function normalizeLang(raw?: string): Lang {
  return raw === "en-US" ? "en-US" : "zh-CN";
}

const DICT = {
  "zh-CN": {
    subtitle: "零 Node 依赖原生 Hook · 悬浮条 / 自绘弹窗 / 动态托盘三合一",
    offline: "服务未就绪",
    tabIntegrations: "工具接入",
    tabRules: "规则与测试",
    tabPush: "远程推送",
    tabHistory: "提醒历史",
    barIdle: "AI Pulse · 待命中",
    barError: "有 AI 任务执行异常",
    barWaiting: (n: number) => `${n} 个 AI 等你输入`,
    barWorking: (n: number) => `${n} 个 AI 运行中...`,
    barDone: (n: number) => `${n} 个任务已完成`,
    activeSessions: (n: number) => `活跃会话 (${n})`,
    clickToJump: "点击条目跳回原窗口",
    noSessions: "暂无活跃 AI 会话，可在设置中接入工具或模拟测试",
    jumpBack: "跳回窗口",
    pinnedUntilHandled: "常驻直至处理",
    integrationsTitle: "AI 工具接入管理（支持 8 款主流工具）",
    integrationsDesc: "自动备份原始配置并安全合并 Hook / 插件，随时可一键卸载或恢复备份。",
    installAllBtn: (n: number) => `一键全部接入 (${n})`,
    installAllDone: (n: number) => `已完成全部 ${n} 款已检测 AI 工具的接入配置`,
    rescan: "重新扫描",
    detected: "● 本机已检测到",
    notDetected: "○ 未检测到目录",
    installed: "已接入",
    installBtn: "接入",
    updateBtn: "更新配置",
    uninstallBtn: "卸载",
    restoreBtn: "恢复备份",
    workingBtn: "处理中...",
    webhookTitle: "通用本地 Webhook 接口（支持任意其他 AI 工具或脚本）",
    copyExample: "复制示例",
    copied: "已复制",
    historyTitle: (n: number) => `最近提醒记录 (${n})`,
    clearHistory: "清空历史",
    emptyHistory: "暂无历史提醒记录",
  },
  "en-US": {
    subtitle: "Zero-Node Native Hook · Signal Bar / Alert Cards / Dynamic Tray",
    offline: "Server Offline",
    tabIntegrations: "Tools",
    tabRules: "Rules & Test",
    tabPush: "Remote Push",
    tabHistory: "History",
    barIdle: "AI Pulse · Idle",
    barError: "AI task error detected",
    barWaiting: (n: number) => `${n} AI waiting for input`,
    barWorking: (n: number) => `${n} AI working...`,
    barDone: (n: number) => `${n} task(s) finished`,
    activeSessions: (n: number) => `Active Sessions (${n})`,
    clickToJump: "Click item to focus window",
    noSessions: "No active AI sessions yet. Connect tools or simulate in Settings.",
    jumpBack: "Focus",
    pinnedUntilHandled: "Pinned until handled",
    integrationsTitle: "AI Tool Integrations (8 Tools Supported)",
    integrationsDesc: "Backs up original configs automatically before merging hooks/plugins.",
    installAllBtn: (n: number) => `Connect All (${n})`,
    installAllDone: (n: number) => `Connected all ${n} detected AI tools`,
    rescan: "Rescan",
    detected: "● Detected locally",
    notDetected: "○ Not detected",
    installed: "Connected",
    installBtn: "Connect",
    updateBtn: "Update",
    uninstallBtn: "Remove",
    restoreBtn: "Restore Backup",
    workingBtn: "Working...",
    webhookTitle: "Universal Local Webhook API (Any AI Tool or Script)",
    copyExample: "Copy curl",
    copied: "Copied",
    historyTitle: (n: number) => `Recent Alerts (${n})`,
    clearHistory: "Clear",
    emptyHistory: "No alert history yet",
  },
} as const;

export function getText(lang?: string) {
  return DICT[normalizeLang(lang)];
}

export function statusLabel(status: SessionStatus, lang?: string): string {
  const en = normalizeLang(lang) === "en-US";
  switch (status) {
    case "waiting_input":
      return en ? "Input Needed" : "等你输入";
    case "working":
      return en ? "Running" : "运行中";
    case "completed":
      return en ? "Completed" : "已完成";
    case "error":
      return en ? "Error" : "异常";
    default:
      return en ? "Idle" : "待命";
  }
}
