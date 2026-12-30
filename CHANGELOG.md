# Changelog

All notable changes to **AI Pulse** are documented in this file.

## [0.4.0] - 2026-12-30

### Added
- **Unified Multi-AI Message Hub (Dynamic Island Drawer)**: Expanding the floating island now opens a two-pane IM-style message hub (`700×496`) showing all active AI sessions on the left and full conversation replies + reply composer on the right.
- **Full Reply Capture**: Upgraded `ai-pulse-hook.exe` and the DeepSeek Harness plugin to capture complete AI replies (including reading Antigravity's `transcriptPath` JSONL, Codex `last_assistant_message`, and multi-chunk DSH assistant messages up to 6,000 chars) with copyable bubbles.
- **Direct Reply Composer with Safe Clipboard Delivery**: Type a reply or click quick-reply chips directly in the Message Hub to send messages back to the target AI window (backs up and restores your clipboard automatically, with an inline "Paste only / 仅粘贴不回车" safety toggle).
- **Anti-Overlap Notification Policy**: Defaults to `island_only` mode (aggregates into the Dynamic Island badge + chime without popping duplicate bottom-right cards over Windows native notifications), plus a one-click button to open Windows Notification Settings (`ms-settings:notifications`).

## [0.3.1] - 2026-12-30

### Added
- **Floating Island Edge-Snap Auto-Hide**: Optional setting to snap the floating bar to top/left/right screen edges (multi-monitor & DPI aware) and collapse into a slim live-status edge beacon when idle, automatically revealing on hover or urgent (`waiting_input` / `error`) alerts.

### Fixed
- **Hook Binary Packaging Integrity**: Mapped `bundle.resources` to `resources/ai-pulse-hook.exe` so the clean-checkout placeholder never overwrites Cargo's compiled `target/<profile>/ai-pulse-hook.exe`.
- **PE Executable Validation & Atomic Sync**: Verified PE `MZ` header and minimum file size (`>= 1024B`) before syncing `ai-pulse-hook.exe` to `%APPDATA%/ai-pulse/bin/`, with release build assertions in CI and local build scripts.

## [0.3.0] - 2026-12-29

### Added
- **8 One-Click AI Tool Adapters**: Antigravity, OpenAI Codex, WorkBuddy, DeepSeek Harness, Claude Code, Cursor, Gemini CLI, and OpenCode, plus a universal local HTTP Webhook (`POST /api/event`).
- **One-Click Connect All**: Batch-connect all locally detected AI tools from the Tool Integrations page.
- **Zero-Node Native Hook Reporter (`ai-pulse-hook.exe`)**: Pure Rust synchronous pipe reporter with no Node.js runtime requirement and Windows parent-process chain lookup for accurate Click-to-Focus.
- **Away-from-Desk Remote Push Relay**: Forward unread alerts after a configurable delay to Feishu/Lark, DingTalk, WeCom, Bark, ntfy, or custom Webhooks (auto-cancels if handled on desktop first).
- **Bilingual UI (`zh-CN` / `en-US`)**: Instant language switch in the header across the Floating Bar, Alert Cards, and Settings Hub.
- **Unified Dark Custom Title Bar**: Windows 11 DWM dark rounded frame (`DWMWCP_ROUND`) with integrated window controls.
- **Automatic Config Backups & Restore**: Creates `.ai-pulse.bak` before modifying any external AI tool config, with one-click restore.
- **Release Packaging & CI**: Official Windows NSIS installer (Chinese/English, currentUser mode), Portable ZIP, SHA256 checksums, multi-resolution brand icon, and GitHub Actions release workflow.

### Fixed
- Removed clipped rectangular shadow halo around transparent floating bar and toast overlay windows on Windows.
- Resolved `dsh` PATH shadowing by installing the DeepSeek Harness Cordis plugin directly into `~/.dsh/profiles/*/cordis.patch.yml`.

## [0.2.0] - 2026-12-29

### Added
- Single-instance protection (`tauri-plugin-single-instance`).
- Adaptive local port binding (`17320..17335`) persisted to `%APPDATA%/ai-pulse/runtime.json`.
- Floating bar position persistence with multi-monitor bounds validation and edge auto-collapse mode.
- Background stale/dead-PID session reaper (checks every 20s).
- Full rules panel: toast corner selector, minimum duration filter, per-tool toggles, and Web Audio chime preview.

## [0.1.0] - 2026-12-28

### Added
- Initial Windows three-in-one release: Floating Signal Bar, Stacked Alert Cards, Dynamic Color System Tray, Win32 Click-to-Focus, and silent autostart.
