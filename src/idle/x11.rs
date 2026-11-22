//! Idle time on native X11 with the MIT-SCREEN-SAVER extension.

use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::screensaver::{self, ConnectionExt as _};

use super::IdleMonitor;

pub fn monitor() -> Result<IdleMonitor, String> {
    let (connection, screen) = x11rb::connect(None).map_err(|error| error.to_string())?;
    let supported = connection
        .extension_information(screensaver::X11_EXTENSION_NAME)
        .map_err(|error| error.to_string())?
        .is_some();
    if !supported {
        return Err("the X11 server does not support MIT-SCREEN-SAVER.".into());
    }
    let root = connection.setup().roots[screen].root;
    Ok(Box::new(move || {
        let reply = connection.screensaver_query_info(root).ok()?.reply().ok()?;
        Some(f64::from(reply.ms_since_user_input) / 1000.0)
    }))
}
