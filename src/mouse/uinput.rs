//! Relative Linux mouse through uinput: it works on Wayland and on X11.

use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, BusType, EventType, InputEvent, InputId, KeyCode, RelativeAxisCode};

use super::{MouseBackend, MouseError};

pub struct UInputMouse {
    device: Option<VirtualDevice>,
}

impl UInputMouse {
    /// Only the left button is advertised so libinput recognizes it as a mouse;
    /// it is never pressed.
    pub fn new() -> std::io::Result<Self> {
        let device = VirtualDevice::builder()?
            .name("Move Mouse virtual pointer")
            .input_id(InputId::new(BusType::BUS_USB, 0x1209, 0x0001, 1))
            .with_keys(&AttributeSet::from_iter([KeyCode::BTN_LEFT]))?
            .with_relative_axes(&AttributeSet::from_iter([
                RelativeAxisCode::REL_X,
                RelativeAxisCode::REL_Y,
            ]))?
            .build()?;
        Ok(Self {
            device: Some(device),
        })
    }
}

impl MouseBackend for UInputMouse {
    fn name(&self) -> &str {
        "Linux · uinput"
    }

    fn move_by(&mut self, dx: i32, dy: i32) -> Result<(), MouseError> {
        let device = self
            .device
            .as_mut()
            .ok_or_else(|| MouseError::new("The input device is closed."))?;
        // emit() appends the final SYN_REPORT.
        device
            .emit(&[
                InputEvent::new(EventType::RELATIVE.0, RelativeAxisCode::REL_X.0, dx),
                InputEvent::new(EventType::RELATIVE.0, RelativeAxisCode::REL_Y.0, dy),
            ])
            .map_err(|error| {
                MouseError::new(format!(
                    "Could not send the movement to the system: {error}"
                ))
            })
    }

    fn close(&mut self) {
        // Closing the descriptor makes the kernel destroy the virtual device.
        self.device = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registered() -> bool {
        std::fs::read_to_string("/proc/bus/input/devices")
            .unwrap()
            .contains("Move Mouse virtual pointer")
    }

    /// Uses the real /dev/uinput but does not move the pointer: `cargo test -- --ignored`.
    #[test]
    #[ignore = "needs access to /dev/uinput"]
    fn creates_and_releases_virtual_device() {
        let mut mouse = UInputMouse::new().expect("no access to /dev/uinput");
        assert!(registered());
        mouse.close();
        mouse.close();
        assert!(!registered());
        assert!(mouse.move_by(8, 4).is_err());
    }
}
