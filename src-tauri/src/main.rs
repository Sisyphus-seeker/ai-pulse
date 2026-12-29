#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--hook") {
        ai_pulse_lib::run_hook_mode(&args);
        return;
    }
    ai_pulse_lib::run();
}
