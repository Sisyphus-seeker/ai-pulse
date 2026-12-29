# Contributing to AI Pulse

感谢你对 **AI Pulse** 的兴趣！欢迎提交 Bug 反馈、新 AI 工具适配器或功能改进 PR。

## 开发环境要求

- Windows 10 / 11
- [Node.js](https://nodejs.org/) 20+
- [Rust](https://rustup.rs/) stable toolchain + MSVC Build Tools

## 本地运行

```bash
npm install
npm run tauri dev
```

构建正式发布包（NSIS 安装器 + 便携版 ZIP + SHA256）：

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

## 如何新增一款 AI 工具适配器

1. 在 `src-tauri/src/models.rs` 的 `ToolKind` 枚举中增加新工具类型。
2. 在 `src-tauri/src/win32.rs` 的 `tool_keywords` 中补充对应进程名/窗口标题关键词，确保点击提醒能精准切窗。
3. 在 `src-tauri/src/integrations/mod.rs` 和 `installers.rs` 中实现：
   - 本地目录检测 (`detected`) 与接入状态检测 (`installed`)
   - 幂等安装（改写外部文件前调用 `ensure_backup` 备份原配置）
   - 无痕卸载与恢复备份
4. 在 `src/components/ToolBadge.tsx` 和 `src/components/RulesPanel.tsx` 中注册图标缩写与配色。
5. 运行 `npm run build` 与 `cargo check --manifest-path src-tauri/Cargo.toml` 确保零报错后提交 PR。
