//! Minimal stderr log in the same format as the Python version.

pub fn info(message: &str) {
    eprintln!("INFO: {message}");
}

pub fn warning(message: &str) {
    eprintln!("WARNING: {message}");
}

pub fn error(message: &str) {
    eprintln!("ERROR: {message}");
}
