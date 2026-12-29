fn main() {
    let args: Vec<String> = std::env::args().collect();
    ai_pulse_lib::run_hook_mode(&args);
}
