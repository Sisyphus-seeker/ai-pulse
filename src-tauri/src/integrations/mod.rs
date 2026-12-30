mod installers;

use crate::models::IntegrationStatus;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const DSH_PKG_SRC: &str = include_str!("../../../scripts/dsh-plugin/package.json");
pub const DSH_PATCH_SRC: &str = include_str!("../../../scripts/dsh-plugin/cordis.patch.yml");
pub const DSH_INDEX_SRC: &str = include_str!("../../../scripts/dsh-plugin/index.js");
pub const OPENCODE_PLUGIN_SRC: &str = include_str!("../../../scripts/ai-pulse-opencode.js");

pub const LEGACY_MARKER: &str = "ai-pulse-hook.mjs";
pub const NATIVE_MARKER: &str = "ai-pulse-hook.exe";
pub const ALT_MARKER: &str = "--hook --tool";
pub const DSH_PLUGIN_NAME: &str = "ai-pulse-dsh-notifier";
pub const OPENCODE_PLUGIN_FILE: &str = "ai-pulse-opencode.js";

pub fn has_our_marker(text: &str) -> bool {
    text.contains(NATIVE_MARKER) || text.contains(ALT_MARKER) || text.contains(LEGACY_MARKER)
}

pub fn backup_path(path: &Path) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(".ai-pulse.bak");
    PathBuf::from(os)
}

fn is_valid_pe_executable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() || meta.len() < 1024 {
        return false;
    }
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    let mut magic = [0u8; 2];
    file.read_exact(&mut magic).is_ok() && &magic == b"MZ"
}

fn sync_hook_binary(src: &Path, dst: &Path) {
    if !is_valid_pe_executable(src) {
        return;
    }
    if is_valid_pe_executable(dst) {
        if let (Ok(sm), Ok(dm)) = (fs::metadata(src), fs::metadata(dst)) {
            if sm.len() == dm.len() && sm.modified().ok() == dm.modified().ok() {
                return;
            }
        }
    }
    let tmp = dst.with_extension("exe.tmp");
    if fs::copy(src, &tmp).is_ok() && is_valid_pe_executable(&tmp) {
        if fs::rename(&tmp, dst).is_err() {
            let _ = fs::remove_file(&tmp);
        }
    } else {
        let _ = fs::remove_file(&tmp);
    }
}

pub fn ensure_runtime_scripts() -> Result<PathBuf, String> {
    let base = dirs::config_dir()
        .ok_or_else(|| "无法定位系统配置目录".to_string())?
        .join("ai-pulse");
    let dsh_dir = base.join("dsh-plugin");
    fs::create_dir_all(&dsh_dir).map_err(|e| e.to_string())?;
    fs::write(dsh_dir.join("package.json"), DSH_PKG_SRC).map_err(|e| e.to_string())?;
    fs::write(dsh_dir.join("cordis.patch.yml"), DSH_PATCH_SRC).map_err(|e| e.to_string())?;
    fs::write(dsh_dir.join("index.js"), DSH_INDEX_SRC).map_err(|e| e.to_string())?;

    if let Ok(cur) = std::env::current_exe() {
        if let Some(dir) = cur.parent() {
            let candidates = [
                dir.join("ai-pulse-hook.exe"),
                dir.join("resources").join("ai-pulse-hook.exe"),
            ];
            if let Some(src_hook) = candidates.into_iter().find(|p| is_valid_pe_executable(p)) {
                let bin_dir = base.join("bin");
                let _ = fs::create_dir_all(&bin_dir);
                sync_hook_binary(&src_hook, &bin_dir.join("ai-pulse-hook.exe"));
            }
        }
    }
    Ok(dsh_dir)
}

pub fn current_exe_hook_bin() -> Result<String, String> {
    let base = dirs::config_dir()
        .ok_or_else(|| "无法定位系统配置目录".to_string())?
        .join("ai-pulse");
    let synced = base.join("bin").join("ai-pulse-hook.exe");
    if is_valid_pe_executable(&synced) {
        return Ok(synced.to_string_lossy().replace('\\', "/"));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let sibling = exe
        .parent()
        .and_then(|p| {
            [
                p.join("ai-pulse-hook.exe"),
                p.join("resources").join("ai-pulse-hook.exe"),
            ]
            .into_iter()
            .find(|c| is_valid_pe_executable(c))
        })
        .unwrap_or(exe);
    Ok(sibling.to_string_lossy().replace('\\', "/"))
}

pub fn home_dir() -> Result<PathBuf, String> {
    dirs::home_dir().ok_or_else(|| "无法定位用户主目录".to_string())
}

pub fn list_integrations() -> Vec<IntegrationStatus> {
    let Ok(home) = home_dir() else {
        return vec![];
    };

    let agy_dir = home.join(".gemini").join("config");
    let agy_hooks = agy_dir.join("hooks.json");
    let agy_installed = fs::read_to_string(&agy_hooks)
        .map(|s| has_our_marker(&s) || s.contains("\"ai-pulse\""))
        .unwrap_or(false);

    let codex_dir = home.join(".codex");
    let codex_hooks = codex_dir.join("hooks.json");
    let codex_installed = fs::read_to_string(&codex_hooks)
        .map(|s| has_our_marker(&s))
        .unwrap_or(false);

    let wb_dir = home.join(".workbuddy");
    let wb_settings = wb_dir.join("settings.json");
    let wb_installed = fs::read_to_string(&wb_settings)
        .map(|s| has_our_marker(&s))
        .unwrap_or(false);

    let dsh_dir = home.join(".dsh");
    let dsh_patch = dsh_dir.join("profiles").join("desktop").join("cordis.patch.yml");
    let dsh_mod = dsh_dir
        .join("profiles")
        .join("desktop")
        .join("node_modules")
        .join(DSH_PLUGIN_NAME)
        .join("index.js");
    let dsh_installed = dsh_mod.exists()
        && fs::read_to_string(&dsh_patch)
            .map(|s| s.contains(DSH_PLUGIN_NAME))
            .unwrap_or(false);

    let claude_dir = home.join(".claude");
    let claude_settings = claude_dir.join("settings.json");
    let claude_installed = fs::read_to_string(&claude_settings)
        .map(|s| has_our_marker(&s))
        .unwrap_or(false);

    let cursor_dir = home.join(".cursor");
    let cursor_hooks = cursor_dir.join("hooks.json");
    let cursor_installed = fs::read_to_string(&cursor_hooks)
        .map(|s| has_our_marker(&s))
        .unwrap_or(false);

    let gemini_settings = home.join(".gemini").join("settings.json");
    let gemini_installed = fs::read_to_string(&gemini_settings)
        .map(|s| has_our_marker(&s))
        .unwrap_or(false);

    let opencode_dir = home.join(".config").join("opencode");
    let opencode_plugin = opencode_dir.join("plugins").join(OPENCODE_PLUGIN_FILE);
    let opencode_installed = opencode_plugin.exists();

    vec![
        IntegrationStatus {
            id: "antigravity".into(),
            name: "Antigravity".into(),
            detected: agy_dir.exists() || home.join(".gemini").exists(),
            installed: agy_installed,
            has_backup: backup_path(&agy_hooks).exists(),
            config_path: agy_hooks.to_string_lossy().into_owned(),
            detail: "零 Node 原生 --hook (PreInvocation / ask_question / Stop)".into(),
        },
        IntegrationStatus {
            id: "codex".into(),
            name: "Codex".into(),
            detected: codex_dir.exists(),
            installed: codex_installed,
            has_backup: backup_path(&codex_hooks).exists()
                || backup_path(&codex_dir.join("config.toml")).exists(),
            config_path: codex_hooks.to_string_lossy().into_owned(),
            detail: "零 Node 原生 --hook + 启用 [features].hooks（保留原有 notify）".into(),
        },
        IntegrationStatus {
            id: "workbuddy".into(),
            name: "WorkBuddy".into(),
            detected: wb_dir.exists(),
            installed: wb_installed,
            has_backup: backup_path(&wb_settings).exists(),
            config_path: wb_settings.to_string_lossy().into_owned(),
            detail: "零 Node 原生 --hook (UserPromptSubmit / Permission / Notification / Stop)".into(),
        },
        IntegrationStatus {
            id: "deepseek_harness".into(),
            name: "DeepSeek Harness".into(),
            detected: dsh_dir.exists(),
            installed: dsh_installed,
            has_backup: backup_path(&dsh_patch).exists(),
            config_path: dsh_patch.to_string_lossy().into_owned(),
            detail: "原生 Cordis 插件监听 session/event (turn/start, ask_user, turn/end)".into(),
        },
        IntegrationStatus {
            id: "claude_code".into(),
            name: "Claude Code".into(),
            detected: claude_dir.exists(),
            installed: claude_installed,
            has_backup: backup_path(&claude_settings).exists(),
            config_path: claude_settings.to_string_lossy().into_owned(),
            detail: "零 Node 原生 --hook (UserPromptSubmit / Permission / Notification / Stop)".into(),
        },
        IntegrationStatus {
            id: "cursor".into(),
            name: "Cursor".into(),
            detected: cursor_dir.exists(),
            installed: cursor_installed,
            has_backup: backup_path(&cursor_hooks).exists(),
            config_path: cursor_hooks.to_string_lossy().into_owned(),
            detail: "Cursor Hooks (~/.cursor/hooks.json: beforeSubmitPrompt / stop)".into(),
        },
        IntegrationStatus {
            id: "gemini_cli".into(),
            name: "Gemini CLI".into(),
            detected: gemini_settings.exists() || home.join(".gemini").exists(),
            installed: gemini_installed,
            has_backup: backup_path(&gemini_settings).exists(),
            config_path: gemini_settings.to_string_lossy().into_owned(),
            detail: "Gemini CLI Hooks (BeforeAgent / Notification / AfterAgent)".into(),
        },
        IntegrationStatus {
            id: "opencode".into(),
            name: "OpenCode".into(),
            detected: opencode_dir.exists(),
            installed: opencode_installed,
            has_backup: false,
            config_path: opencode_plugin.to_string_lossy().into_owned(),
            detail: "OpenCode 原生插件 (session.idle / permission / session.error)".into(),
        },
    ]
}

pub fn install_integration(id: &str, port: u16) -> Result<Vec<IntegrationStatus>, String> {
    let dsh_dir = ensure_runtime_scripts()?;
    let exe_bin = current_exe_hook_bin()?;

    match id {
        "antigravity" => installers::install_antigravity(&exe_bin)?,
        "codex" => installers::install_codex(&exe_bin)?,
        "workbuddy" => installers::install_claude_compatible(&exe_bin, ".workbuddy", "workbuddy")?,
        "claude_code" => installers::install_claude_compatible(&exe_bin, ".claude", "claude_code")?,
        "cursor" => installers::install_cursor(&exe_bin)?,
        "gemini_cli" => installers::install_gemini_cli(&exe_bin)?,
        "opencode" => installers::install_opencode()?,
        "deepseek_harness" => installers::install_dsh(&dsh_dir, port)?,
        _ => return Err(format!("不支持的工具标识: {id}")),
    }
    Ok(list_integrations())
}

pub fn uninstall_integration(id: &str) -> Result<Vec<IntegrationStatus>, String> {
    match id {
        "antigravity" => installers::uninstall_antigravity()?,
        "codex" => installers::uninstall_codex()?,
        "workbuddy" => installers::uninstall_claude_compatible(".workbuddy")?,
        "claude_code" => installers::uninstall_claude_compatible(".claude")?,
        "cursor" => installers::uninstall_cursor()?,
        "gemini_cli" => installers::uninstall_gemini_cli()?,
        "opencode" => installers::uninstall_opencode()?,
        "deepseek_harness" => installers::uninstall_dsh()?,
        _ => return Err(format!("不支持的工具标识: {id}")),
    }
    Ok(list_integrations())
}

pub fn restore_backup(id: &str) -> Result<Vec<IntegrationStatus>, String> {
    installers::restore_backup(id)?;
    Ok(list_integrations())
}

pub fn install_all_detected(port: u16) -> Result<Vec<IntegrationStatus>, String> {
    let detected_ids: Vec<String> = list_integrations()
        .into_iter()
        .filter(|item| item.detected)
        .map(|item| item.id)
        .collect();
    let mut errors = Vec::new();
    for id in detected_ids {
        if let Err(err) = install_integration(&id, port) {
            errors.push(format!("{id}: {err}"));
        }
    }
    if !errors.is_empty() {
        return Err(errors.join("；"));
    }
    Ok(list_integrations())
}
