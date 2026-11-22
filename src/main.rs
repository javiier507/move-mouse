// No console on Windows when built in release mode.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = move_mouse::run() {
        move_mouse::logging::error(&format!("Could not open the window: {error}"));
        std::process::exit(1);
    }
}
