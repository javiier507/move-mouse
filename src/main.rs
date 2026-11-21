// Sin consola en Windows al compilar en modo release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = move_mouse::run() {
        move_mouse::logging::error(&format!("No se pudo abrir la ventana: {error}"));
        std::process::exit(1);
    }
}
