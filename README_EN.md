<p align="center">
  <img src="./assets/logo.svg" width="84" height="84" alt="AI Pulse Logo" />
</p>

<h1 align="center">AI Pulse</h1>

<p align="center">
  <b>Unified Windows Desktop Signal Bar, Alert Cards & Tray Monitor for AI Coding Agents</b>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D6?style=flat-square&logo=windows" alt="Windows" />
  <img src="https://img.shields.io/badge/Built%20with-Tauri%20v2%20%2B%20Rust-F97316?style=flat-square&logo=tauri" alt="Tauri v2" />
  <img src="https://img.shields.io/badge/Version-v0.3.1-38BDF8?style=flat-square" alt="Version" />
  <img src="https://img.shields.io/badge/License-MIT-10B981?style=flat-square" alt="MIT License" />
</p>

<p align="center">
  <a href="./README.md">简体中文</a> | <b>English</b> | <a href="./CHANGELOG.md">Changelog</a> | <a href="https://github.com/Sisyphus-seeker/ai-pulse/releases">Download</a>
</p>

---

## Screenshots

<p align="center">
  <img src="./docs/screenshots/floating-bar-compact.png" width="380" alt="AI Pulse Floating Signal Bar" /><br/>
  <sub>Always-on-top Floating Signal Bar (no focus stealing, draggable, edge auto-collapse)</sub>
</p>

<p align="center">
  <img src="./docs/screenshots/floating-bar-expanded.png" width="380" alt="AI Pulse Expanded Sessions" /><br/>
  <sub>Expandable live session list with Click-to-Focus window switching</sub>
</p>

<p align="center">
  <img src="./docs/screenshots/settings-integrations.png" width="840" alt="AI Pulse Tool Integrations Hub" /><br/>
  <sub>Unified dark Settings & Tool Integrations Hub (one-click Connect All + automatic backup/restore)</sub>
</p>

---

## Highlights

Built with **Tauri v2 (Rust) + React + TypeScript + Tailwind CSS** for lightweight, all-day Windows background residency:

- **Always-on-Top Floating Signal Bar**: Non-intrusive translucent capsule (`WS_EX_NOACTIVATE`), remembers position across monitors, supports edge auto-collapse, and expands to list live sessions with **Click-to-Focus** window switching.
- **Custom Stacked Alert Cards**: Clean corner notifications (`bottom-right` / `top-right` / `bottom-left`) with synthesized Web Audio chimes, foreground anti-disturb, and pinned cards for `waiting_input` approvals.
- **Dynamic Color System Tray**: Tray beacon shifts color in real time (Amber = input needed, Red = error, Blue = running, Green = done, Slate = idle).
- **Zero-Node Native Hook Reporter (`ai-pulse-hook.exe`)**: Sub-20ms pure Rust pipe reporter that walks the Windows parent-process chain for accurate host window targeting, with automatic stale/dead-PID session reaping.
- **Away-from-Desk Remote Push**: Automatically forwards unread alerts after a configurable delay to **Feishu / Lark, DingTalk, WeCom, Bark, ntfy, or any custom Webhook**.
- **Safe One-Click Setup & Backup**: Auto-creates `.ai-pulse.bak` backups before touching any config file; one click to connect, remove, or restore.

---

## Supported AI Tools (8 Native Adapters + Universal Webhook)

- **Antigravity** (`~/.gemini/config/hooks.json`)
- **OpenAI Codex** (`~/.codex/hooks.json` + `[features].hooks`, preserves existing `notify`)
- **WorkBuddy** (`~/.workbuddy/settings.json`)
- **DeepSeek Harness** (Native Cordis plugin via `cordis.patch.yml`)
- **Claude Code** (`~/.claude/settings.json`)
- **Cursor** (`~/.cursor/hooks.json`)
- **Gemini CLI** (`~/.gemini/settings.json`)
- **OpenCode** (`~/.config/opencode/plugins/ai-pulse-opencode.js`)
- **Any Tool / Script**: `POST http://127.0.0.1:17320/api/event` (auto-port fallback persisted to `%APPDATA%/ai-pulse/runtime.json`)

---

## Build from Source

```bash
npm install
npm run tauri dev

# Build NSIS installer + Portable ZIP + SHA256SUMS.txt
pwsh -File scripts/build-release.ps1
```

## License

[MIT](./LICENSE)
