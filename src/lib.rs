//! Move Mouse: mueve el puntero del sistema periódicamente.

pub mod app;
pub mod cycle;
pub mod format;
pub mod idle;
pub mod logging;
pub mod mouse;
pub mod session;
pub mod settings;
pub mod ui;

pub use ui::run;
