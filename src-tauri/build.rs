use std::fs;
use std::path::Path;

fn main() {
    let res_hook = Path::new("resources").join("ai-pulse-hook.exe");
    if !res_hook.exists() {
        if let Some(parent) = res_hook.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&res_hook, b"");
    }
    tauri_build::build()
}
