<p align="center">
  <img src="./assets/logo.svg" width="84" height="84" alt="AI Pulse Logo" />
</p>

<h1 align="center">AI Pulse</h1>

<p align="center">
  <b>Windows 三合一多 AI 编程工具桌面提醒中心</b><br/>
  悬浮状态条 · 自绘堆叠卡片 · 动态系统托盘 · 离席手机/IM 补发
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?style=flat-square&logo=windows" alt="Windows" />
  <img src="https://img.shields.io/badge/Built%20with-Tauri%20v2%20%2B%20Rust-F97316?style=flat-square&logo=tauri" alt="Tauri v2" />
  <img src="https://img.shields.io/badge/Version-v0.3.0-38BDF8?style=flat-square" alt="Version" />
  <img src="https://img.shields.io/badge/License-MIT-10B981?style=flat-square" alt="MIT License" />
</p>

<p align="center">
  <b>简体中文</b> | <a href="./README_EN.md">English</a> | <a href="./CHANGELOG.md">更新日志</a> | <a href="https://github.com/Sisyphus-seeker/ai-pulse/releases">下载安装包</a>
</p>

---

## 界面预览

<p align="center">
  <img src="./docs/screenshots/floating-bar-compact.png" width="380" alt="AI Pulse 悬浮状态条" /><br/>
  <sub>顶部常驻悬浮状态条（置顶不抢焦点，支持自由拖拽与贴边收起）</sub>
</p>

<p align="center">
  <img src="./docs/screenshots/floating-bar-expanded.png" width="380" alt="AI Pulse 展开活跃会话" /><br/>
  <sub>展开查看所有活跃 AI 会话，点击条目一键跳回原窗口</sub>
</p>

<p align="center">
  <img src="./docs/screenshots/settings-integrations.png" width="840" alt="AI Pulse 工具接入管理" /><br/>
  <sub>一体化深色设置与工具接入中心（支持 8 款主流 AI 工具一键全部接入与备份恢复）</sub>
</p>

---

## 为什么需要 AI Pulse？

当你同时运行 **Codex、Antigravity、WorkBuddy、DeepSeek Harness、Claude Code、Cursor** 等 AI 助手时，它们常常在后台静默等待你的权限审批或回答问题，或者长任务跑完后你却浑然不知。

**AI Pulse** 基于 **Tauri v2 (Rust) + React + Tailwind CSS** 构建，专为 Windows 桌面打造：

- **悬浮状态条（Floating Signal Bar）**：置顶半透明胶囊（Win32 `WS_EX_NOACTIVATE` 不抢输入焦点），记忆拖拽位置、支持多屏校验与贴边自动收起，点击展开活跃会话并一键跳回原窗口。
- **自绘堆叠提醒卡片**：支持右下/右上/左下角，区分「等你输入（常驻直至处理）」「任务完成」「异常报错」，配合 Web Audio 分级提示音与前台防打扰。
- **动态变色系统托盘**：托盘状态灯随全局最高优先级实时变色（橙=待确认 / 红=异常 / 蓝=运行中 / 绿=已完成 / 灰=待命）。
- **零 Node.js 依赖原生上报器**：内置 `ai-pulse-hook.exe`，无需目标机器安装 Node，自动回溯 Windows 父进程链精准定位宿主窗口，并自动巡检归档僵尸会话。
- **离席延迟补发**：若桌面提醒超过设定秒数仍未处理，自动转发到 **飞书 / 钉钉 / 企业微信 / Bark / ntfy / 通用 Webhook**。
- **安全一键接入与恢复**：修改外部配置前自动保留 `.ai-pulse.bak` 备份，支持一键接入、无痕卸载与恢复备份。

---

## 支持的 AI 工具（8 款一键接入 + 通用 Webhook）

| AI 工具 | 接入方式 | 配置路径 |
| :--- | :--- | :--- |
| **Antigravity** | 原生 Lifecycle Hooks (`ai-pulse-hook.exe`) | `~/.gemini/config/hooks.json` |
| **Codex** | `hooks.json` + 启用 `[features].hooks`（保留原 `notify`） | `~/.codex/hooks.json` |
| **WorkBuddy** | 原生 Hooks (`PermissionRequest` / `Notification` / `Stop`) | `~/.workbuddy/settings.json` |
| **DeepSeek Harness** | 原生 Cordis 插件监听 `session/event` | `~/.dsh/profiles/desktop/cordis.patch.yml` |
| **Claude Code** | 原生 Hooks (`UserPromptSubmit` / `Permission` / `Stop`) | `~/.claude/settings.json` |
| **Cursor** | 原生 Hooks (`beforeSubmitPrompt` / `stop`) | `~/.cursor/hooks.json` |
| **Gemini CLI** | 原生 Hooks (`BeforeAgent` / `Notification` / `AfterAgent`) | `~/.gemini/settings.json` |
| **OpenCode** | 原生事件插件 (`session.idle` / `permission` / `error`) | `~/.config/opencode/plugins/ai-pulse-opencode.js` |
| **任意其他工具/脚本** | 本地 HTTP Webhook (`POST http://127.0.0.1:17320/api/event`) | 支持自动端口顺延与 `runtime.json` |

---

## 安装与使用

1. 前往 [GitHub Releases](https://github.com/Sisyphus-seeker/ai-pulse/releases) 下载 `AI-Pulse-v*-windows-x64-setup.exe`（NSIS 安装包）或 `portable.zip`（免安装便携版）。
2. 启动后屏幕顶部出现悬浮条，点击右上角齿轮（或左键点击托盘图标）进入 **工具接入** 页面。
3. 点击右上角 **「一键全部接入」**（或逐个点击「接入」），重启对应 AI 客户端一次即可生效。

---

## 本地开发与打包

```bash
npm install
npm run tauri dev

# 一键产出 NSIS 安装包 + 便携版 ZIP + SHA256SUMS.txt
pwsh -File scripts/build-release.ps1
```

## License

[MIT](./LICENSE)
