use super::{
    backup_path, has_our_marker, home_dir, DSH_PLUGIN_NAME, OPENCODE_PLUGIN_FILE,
    OPENCODE_PLUGIN_SRC,
};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::Path;

fn ensure_backup(path: &Path) {
    if path.exists() {
        let bak = backup_path(path);
        if !bak.exists() {
            let _ = fs::copy(path, bak);
        }
    }
}

fn restore_file_backup(path: &Path) -> Result<bool, String> {
    let bak = backup_path(path);
    if !bak.exists() {
        return Ok(false);
    }
    fs::copy(&bak, path).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&bak);
    Ok(true)
}

fn read_json_obj(path: &Path) -> Map<String, Value> {
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn write_json_obj(path: &Path, obj: &Map<String, Value>) -> Result<(), String> {
    ensure_backup(path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(&Value::Object(obj.clone())).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}

fn strip_marked_entries(arr: &mut Vec<Value>) {
    arr.retain(|item| !has_our_marker(&item.to_string()));
}

fn upsert_claude_style_hook(hooks_map: &mut Map<String, Value>, event_name: &str, cmd: &str) {
    let entry = hooks_map
        .entry(event_name.to_string())
        .or_insert_with(|| Value::Array(vec![]));
    if !entry.is_array() {
        *entry = Value::Array(vec![]);
    }
    let arr = entry.as_array_mut().unwrap();
    strip_marked_entries(arr);
    arr.push(json!({
        "matcher": "",
        "hooks": [{ "type": "command", "command": cmd, "timeout": 10 }]
    }));
}

fn remove_claude_style_hooks(hooks_map: &mut Map<String, Value>) {
    for val in hooks_map.values_mut() {
        if let Some(arr) = val.as_array_mut() {
            strip_marked_entries(arr);
        }
    }
    hooks_map.retain(|_, v| v.as_array().map(|a| !a.is_empty()).unwrap_or(true));
}

fn hook_cmd(exe_bin: &str, tool: &str, ev: &str) -> String {
    format!("\"{exe_bin}\" --hook --tool {tool} --event {ev}")
}

pub fn install_antigravity(exe_bin: &str) -> Result<(), String> {
    let path = home_dir()?.join(".gemini").join("config").join("hooks.json");
    let mut root = read_json_obj(&path);
    root.insert(
        "ai-pulse".into(),
        json!({
            "enabled": true,
            "SessionStart": [{ "type": "command", "command": hook_cmd(exe_bin, "antigravity", "session_start"), "timeout": 10 }],
            "PreInvocation": [{ "type": "command", "command": hook_cmd(exe_bin, "antigravity", "pre_invocation"), "timeout": 10 }],
            "PreToolUse": [{
                "matcher": "ask_question",
                "hooks": [{ "type": "command", "command": hook_cmd(exe_bin, "antigravity", "waiting_input"), "timeout": 10 }]
            }],
            "Stop": [{ "type": "command", "command": hook_cmd(exe_bin, "antigravity", "stop"), "timeout": 10 }]
        }),
    );
    write_json_obj(&path, &root)
}

pub fn uninstall_antigravity() -> Result<(), String> {
    let path = home_dir()?.join(".gemini").join("config").join("hooks.json");
    if !path.exists() {
        return Ok(());
    }
    let mut root = read_json_obj(&path);
    root.remove("ai-pulse");
    write_json_obj(&path, &root)
}

pub fn install_codex(exe_bin: &str) -> Result<(), String> {
    let codex_dir = home_dir()?.join(".codex");
    fs::create_dir_all(&codex_dir).map_err(|e| e.to_string())?;

    let toml_path = codex_dir.join("config.toml");
    ensure_backup(&toml_path);
    let raw_toml = fs::read_to_string(&toml_path).unwrap_or_default();
    let mut doc = raw_toml
        .parse::<toml_edit::DocumentMut>()
        .unwrap_or_else(|_| toml_edit::DocumentMut::new());
    if !doc.contains_key("features") {
        doc["features"] = toml_edit::table();
    }
    if let Some(table) = doc["features"].as_table_mut() {
        table["hooks"] = toml_edit::value(true);
    }
    fs::write(&toml_path, doc.to_string()).map_err(|e| e.to_string())?;

    let hooks_path = codex_dir.join("hooks.json");
    let mut root = read_json_obj(&hooks_path);
    let hooks_val = root.entry("hooks").or_insert_with(|| json!({}));
    if !hooks_val.is_object() {
        *hooks_val = json!({});
    }
    let hooks_map = hooks_val.as_object_mut().unwrap();
    upsert_claude_style_hook(hooks_map, "UserPromptSubmit", &hook_cmd(exe_bin, "codex", "working"));
    upsert_claude_style_hook(hooks_map, "Stop", &hook_cmd(exe_bin, "codex", "stop"));
    write_json_obj(&hooks_path, &root)
}

pub fn uninstall_codex() -> Result<(), String> {
    let hooks_path = home_dir()?.join(".codex").join("hooks.json");
    if !hooks_path.exists() {
        return Ok(());
    }
    let mut root = read_json_obj(&hooks_path);
    if let Some(hooks_map) = root.get_mut("hooks").and_then(|v| v.as_object_mut()) {
        remove_claude_style_hooks(hooks_map);
    }
    write_json_obj(&hooks_path, &root)
}

pub fn install_claude_compatible(exe_bin: &str, folder: &str, tool: &str) -> Result<(), String> {
    let settings_path = home_dir()?.join(folder).join("settings.json");
    let mut root = read_json_obj(&settings_path);
    let hooks_val = root.entry("hooks").or_insert_with(|| json!({}));
    if !hooks_val.is_object() {
        *hooks_val = json!({});
    }
    let hooks_map = hooks_val.as_object_mut().unwrap();
    upsert_claude_style_hook(hooks_map, "UserPromptSubmit", &hook_cmd(exe_bin, tool, "working"));
    upsert_claude_style_hook(hooks_map, "PermissionRequest", &hook_cmd(exe_bin, tool, "waiting_input"));
    upsert_claude_style_hook(hooks_map, "Notification", &hook_cmd(exe_bin, tool, "waiting_input"));
    upsert_claude_style_hook(hooks_map, "Stop", &hook_cmd(exe_bin, tool, "stop"));
    write_json_obj(&settings_path, &root)
}

pub fn uninstall_claude_compatible(folder: &str) -> Result<(), String> {
    let settings_path = home_dir()?.join(folder).join("settings.json");
    if !settings_path.exists() {
        return Ok(());
    }
    let mut root = read_json_obj(&settings_path);
    if let Some(hooks_map) = root.get_mut("hooks").and_then(|v| v.as_object_mut()) {
        remove_claude_style_hooks(hooks_map);
    }
    write_json_obj(&settings_path, &root)
}

const DSH_START_MARK: &str = "# ai-pulse-dsh-notifier:start";
const DSH_END_MARK: &str = "# ai-pulse-dsh-notifier:end";

fn strip_dsh_patch_block(content: &str) -> String {
    let mut out = Vec::new();
    let mut skipping = false;
    for line in content.lines() {
        if line.trim() == DSH_START_MARK {
            skipping = true;
            continue;
        }
        if line.trim() == DSH_END_MARK {
            skipping = false;
            continue;
        }
        if !skipping {
            out.push(line);
        }
    }
    let mut res = out.join("\n");
    while res.ends_with("\n\n") {
        res.pop();
    }
    if !res.is_empty() && !res.ends_with('\n') {
        res.push('\n');
    }
    res
}

fn dsh_profiles_to_patch() -> Result<Vec<std::path::PathBuf>, String> {
    let profiles_root = home_dir()?.join(".dsh").join("profiles");
    let mut dirs = Vec::new();
    for name in ["desktop", "web"] {
        let p = profiles_root.join(name);
        if p.exists() {
            dirs.push(p);
        }
    }
    if dirs.is_empty() {
        let fallback = profiles_root.join("desktop");
        fs::create_dir_all(&fallback).map_err(|e| e.to_string())?;
        dirs.push(fallback);
    }
    Ok(dirs)
}

pub fn install_dsh(dsh_plugin_dir: &Path, port: u16) -> Result<(), String> {
    let pkg_src = fs::read_to_string(dsh_plugin_dir.join("package.json")).map_err(|e| e.to_string())?;
    let patch_src = fs::read_to_string(dsh_plugin_dir.join("cordis.patch.yml")).map_err(|e| e.to_string())?;
    let index_src = fs::read_to_string(dsh_plugin_dir.join("index.js"))
        .map_err(|e| e.to_string())?
        .replace("\"17320\"", &format!("\"{port}\""));

    let block = format!(
        "{DSH_START_MARK}\n- insert:\n    - id: ai-pulse-notifier\n      name: {DSH_PLUGIN_NAME}\n{DSH_END_MARK}\n"
    );

    for profile_dir in dsh_profiles_to_patch()? {
        let mod_dir = profile_dir.join("node_modules").join(DSH_PLUGIN_NAME);
        fs::create_dir_all(&mod_dir).map_err(|e| e.to_string())?;
        fs::write(mod_dir.join("package.json"), &pkg_src).map_err(|e| e.to_string())?;
        fs::write(mod_dir.join("cordis.patch.yml"), &patch_src).map_err(|e| e.to_string())?;
        fs::write(mod_dir.join("index.js"), &index_src).map_err(|e| e.to_string())?;

        let patch_path = profile_dir.join("cordis.patch.yml");
        ensure_backup(&patch_path);
        let existing = fs::read_to_string(&patch_path).unwrap_or_default();
        let cleaned = strip_dsh_patch_block(&existing);
        fs::write(&patch_path, format!("{cleaned}{block}")).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn uninstall_dsh() -> Result<(), String> {
    for profile_dir in dsh_profiles_to_patch()? {
        let mod_dir = profile_dir.join("node_modules").join(DSH_PLUGIN_NAME);
        if mod_dir.exists() {
            let _ = fs::remove_dir_all(&mod_dir);
        }
        let patch_path = profile_dir.join("cordis.patch.yml");
        if patch_path.exists() {
            let existing = fs::read_to_string(&patch_path).unwrap_or_default();
            fs::write(&patch_path, strip_dsh_patch_block(&existing)).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn install_cursor(exe_bin: &str) -> Result<(), String> {
    let path = home_dir()?.join(".cursor").join("hooks.json");
    let mut root = read_json_obj(&path);
    root.entry("version").or_insert_with(|| json!(1));
    let hooks_val = root.entry("hooks").or_insert_with(|| json!({}));
    if !hooks_val.is_object() {
        *hooks_val = json!({});
    }
    let hooks_map = hooks_val.as_object_mut().unwrap();
    for (ev, mapped) in [("beforeSubmitPrompt", "working"), ("stop", "stop")] {
        let entry = hooks_map.entry(ev.to_string()).or_insert_with(|| json!([]));
        if !entry.is_array() {
            *entry = json!([]);
        }
        let arr = entry.as_array_mut().unwrap();
        strip_marked_entries(arr);
        arr.push(json!({ "command": hook_cmd(exe_bin, "cursor", mapped) }));
    }
    write_json_obj(&path, &root)
}

pub fn uninstall_cursor() -> Result<(), String> {
    let path = home_dir()?.join(".cursor").join("hooks.json");
    if !path.exists() {
        return Ok(());
    }
    let mut root = read_json_obj(&path);
    if let Some(hooks_map) = root.get_mut("hooks").and_then(|v| v.as_object_mut()) {
        remove_claude_style_hooks(hooks_map);
    }
    write_json_obj(&path, &root)
}

pub fn install_gemini_cli(exe_bin: &str) -> Result<(), String> {
    let path = home_dir()?.join(".gemini").join("settings.json");
    let mut root = read_json_obj(&path);
    let hooks_val = root.entry("hooks").or_insert_with(|| json!({}));
    if !hooks_val.is_object() {
        *hooks_val = json!({});
    }
    let hooks_map = hooks_val.as_object_mut().unwrap();
    upsert_claude_style_hook(hooks_map, "BeforeAgent", &hook_cmd(exe_bin, "gemini_cli", "working"));
    upsert_claude_style_hook(hooks_map, "Notification", &hook_cmd(exe_bin, "gemini_cli", "waiting_input"));
    upsert_claude_style_hook(hooks_map, "AfterAgent", &hook_cmd(exe_bin, "gemini_cli", "stop"));
    write_json_obj(&path, &root)
}

pub fn uninstall_gemini_cli() -> Result<(), String> {
    let path = home_dir()?.join(".gemini").join("settings.json");
    if !path.exists() {
        return Ok(());
    }
    let mut root = read_json_obj(&path);
    if let Some(hooks_map) = root.get_mut("hooks").and_then(|v| v.as_object_mut()) {
        remove_claude_style_hooks(hooks_map);
    }
    write_json_obj(&path, &root)
}

pub fn install_opencode() -> Result<(), String> {
    let dir = home_dir()?.join(".config").join("opencode").join("plugins");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join(OPENCODE_PLUGIN_FILE), OPENCODE_PLUGIN_SRC).map_err(|e| e.to_string())
}

pub fn uninstall_opencode() -> Result<(), String> {
    let path = home_dir()?
        .join(".config")
        .join("opencode")
        .join("plugins")
        .join(OPENCODE_PLUGIN_FILE);
    if path.exists() {
        fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn restore_backup(id: &str) -> Result<(), String> {
    let home = home_dir()?;
    let restored = match id {
        "antigravity" => restore_file_backup(&home.join(".gemini").join("config").join("hooks.json"))?,
        "codex" => {
            let a = restore_file_backup(&home.join(".codex").join("hooks.json"))?;
            let b = restore_file_backup(&home.join(".codex").join("config.toml"))?;
            a || b
        }
        "workbuddy" => restore_file_backup(&home.join(".workbuddy").join("settings.json"))?,
        "claude_code" => restore_file_backup(&home.join(".claude").join("settings.json"))?,
        "cursor" => restore_file_backup(&home.join(".cursor").join("hooks.json"))?,
        "gemini_cli" => restore_file_backup(&home.join(".gemini").join("settings.json"))?,
        "deepseek_harness" => {
            let mut any = false;
            for p in dsh_profiles_to_patch()? {
                let mod_dir = p.join("node_modules").join(DSH_PLUGIN_NAME);
                if mod_dir.exists() {
                    let _ = fs::remove_dir_all(&mod_dir);
                }
                if restore_file_backup(&p.join("cordis.patch.yml"))? {
                    any = true;
                }
            }
            any
        }
        _ => return Err(format!("不支持的工具标识: {id}")),
    };
    if !restored {
        return Err("未找到对应的 .ai-pulse.bak 备份文件".into());
    }
    Ok(())
}
