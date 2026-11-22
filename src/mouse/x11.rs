//! Fallback for native X11 through the XTEST extension.

use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::xproto::MOTION_NOTIFY_EVENT;
use x11rb::protocol::xtest::{self, ConnectionExt as _};
use x11rb::rust_connection::RustConnection;

use super::{MouseBackend, MouseError};

pub struct X11Mouse {
    connection: Option<RustConnection>,
}

impl X11Mouse {
    pub fn new() -> Result<Self, String> {
        let (connection, _) = x11rb::connect(None).map_err(|error| error.to_string())?;
        let has_xtest = connection
            .extension_information(xtest::X11_EXTENSION_NAME)
            .map_err(|error| error.to_string())?
            .is_some();
        if !has_xtest {
            return Err("the X11 server does not support the XTEST extension.".into());
        }
        Ok(Self {
            connection: Some(connection),
        })
    }
}

impl MouseBackend for X11Mouse {
    fn name(&self) -> &str {
        "Linux · X11"
    }

    fn move_by(&mut self, dx: i32, dy: i32) -> Result<(), MouseError> {
        let connection = self
            .connection
            .as_ref()
            .ok_or_else(|| MouseError::new("The X11 connection is closed."))?;
        let to_i16 = |value: i32| value.clamp(i16::MIN.into(), i16::MAX.into()) as i16;
        // detail = 1 means a relative movement and avoids overwriting the position
        // if the user moves the mouse at the same time.
        let send = || -> Result<(), x11rb::errors::ReplyError> {
            connection
                .xtest_fake_input(
                    MOTION_NOTIFY_EVENT,
                    1,
                    x11rb::CURRENT_TIME,
                    x11rb::NONE,
                    to_i16(dx),
                    to_i16(dy),
                    0,
                )?
                .check()?;
            connection.flush()?;
            Ok(())
        };
        send().map_err(|error| {
            MouseError::new(format!("Could not move the pointer through X11: {error}"))
        })
    }

    fn close(&mut self) {
        self.connection = None;
    }
}
