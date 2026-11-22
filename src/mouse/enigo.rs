//! Windows and macOS through enigo.

use enigo::{Coordinate, Enigo, Mouse, Settings};

use super::{MouseBackend, MouseError};

pub struct EnigoMouse {
    enigo: Option<Enigo>,
}

impl EnigoMouse {
    pub fn new() -> Result<Self, MouseError> {
        let enigo = Enigo::new(&Settings::default())
            .map_err(|error| MouseError::new(format!("Could not access the mouse: {error}")))?;
        Ok(Self { enigo: Some(enigo) })
    }
}

fn failed(error: impl std::fmt::Display) -> MouseError {
    MouseError::new(format!("Could not move the pointer: {error}"))
}

/// The corners of the main screen act as an emergency stop, as PyAutoGUI did:
/// moving the pointer into one stops the cycle.
fn in_corner((x, y): (i32, i32), (width, height): (i32, i32)) -> bool {
    (x == 0 || x == width - 1) && (y == 0 || y == height - 1)
}

impl MouseBackend for EnigoMouse {
    fn name(&self) -> &str {
        if cfg!(target_os = "macos") {
            "macOS · Enigo"
        } else {
            "Windows · Enigo"
        }
    }

    fn move_by(&mut self, dx: i32, dy: i32) -> Result<(), MouseError> {
        let enigo = self
            .enigo
            .as_mut()
            .ok_or_else(|| MouseError::new("The input device is closed."))?;
        let position = enigo.location().map_err(failed)?;
        let display = enigo.main_display().map_err(failed)?;
        if in_corner(position, display) {
            return Err(MouseError::new(
                "The pointer is in a corner of the screen: the cycle stops for safety.",
            ));
        }
        enigo.move_mouse(dx, dy, Coordinate::Rel).map_err(failed)
    }

    fn close(&mut self) {
        self.enigo = None;
    }
}

#[cfg(test)]
mod tests {
    use super::in_corner;

    #[test]
    fn corners() {
        let display = (1920, 1080);
        for corner in [(0, 0), (1919, 0), (0, 1079), (1919, 1079)] {
            assert!(in_corner(corner, display));
        }
        assert!(!in_corner((0, 500), display));
        assert!(!in_corner((960, 540), display));
    }
}
