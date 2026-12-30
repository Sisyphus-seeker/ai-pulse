use std::fs;
use std::path::Path;

fn main() {
    // Bootstrap an empty placeholder on clean checkouts so `tauri_build::build()`
    // can validate `bundle.resources` before `ai-pulse-hook` is compiled.
    // `tauri.conf.json` maps it to `resources/ai-pulse-hook.exe` so it never
    // overwrites Cargo's own `target/<profile>/ai-pulse-hook.exe` output.
    let res_hook = Path::new("resources").join("ai-pulse-hook.exe");
    if !res_hook.exists() {
        if let Some(parent) = res_hook.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&res_hook, b"");
    }
    tauri_build::build()
}
