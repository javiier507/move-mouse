//! Registro mínimo en stderr con el mismo formato que la versión de Python.

pub fn info(message: &str) {
    eprintln!("INFO: {message}");
}

pub fn warning(message: &str) {
    eprintln!("WARNING: {message}");
}

pub fn error(message: &str) {
    eprintln!("ERROR: {message}");
}
