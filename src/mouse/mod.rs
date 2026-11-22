//! Real pointer movement.

use std::fmt;

#[cfg(any(windows, target_os = "macos"))]
mod enigo;
#[cfg(target_os = "linux")]
mod uinput;
#[cfg(target_os = "linux")]
mod x11;

/// Pointer-control error, suitable to show to the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MouseError(String);

impl MouseError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl fmt::Display for MouseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for MouseError {}

pub trait MouseBackend {
    fn name(&self) -> &str;
    fn move_by(&mut self, dx: i32, dy: i32) -> Result<(), MouseError>;
    /// Releases the device. Calling it more than once has no effect.
    fn close(&mut self);
}

pub type Backend = Box<dyn MouseBackend>;

#[cfg(target_os = "linux")]
pub fn create_backend() -> Result<Backend, MouseError> {
    choose_linux(
        &crate::session::system_env,
        || uinput::UInputMouse::new().map(|mouse| Box::new(mouse) as Backend),
        || x11::X11Mouse::new().map(|mouse| Box::new(mouse) as Backend),
    )
}

#[cfg(any(windows, target_os = "macos"))]
pub fn create_backend() -> Result<Backend, MouseError> {
    enigo::EnigoMouse::new().map(|mouse| Box::new(mouse) as Backend)
}

#[cfg(not(any(target_os = "linux", windows, target_os = "macos")))]
pub fn create_backend() -> Result<Backend, MouseError> {
    Err(MouseError::new(format!(
        "Unsupported operating system: {}",
        std::env::consts::OS
    )))
}

/// uinput works on Wayland and X11. If it fails, XTEST is tried only on native X11:
/// XWayland does not reliably control Wayland's global pointer.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn choose_linux(
    env: crate::session::Env,
    uinput: impl FnOnce() -> std::io::Result<Backend>,
    x11: impl FnOnce() -> Result<Backend, String>,
) -> Result<Backend, MouseError> {
    let error = match uinput() {
        Ok(backend) => return Ok(backend),
        Err(error) => error,
    };
    if crate::session::is_x11(env) {
        return x11().map_err(|x11_error| {
            MouseError::new(format!(
                "Could not access the mouse through X11: {x11_error}"
            ))
        });
    }
    Err(MouseError::new(match error.kind() {
        std::io::ErrorKind::NotFound => {
            "/dev/uinput does not exist: the uinput module is not loaded.".into()
        }
        std::io::ErrorKind::PermissionDenied => {
            "You do not have permission to write to /dev/uinput.".into()
        }
        _ => format!("Could not create the virtual device on /dev/uinput: {error}."),
    }))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::session::fake_env;
    use std::cell::RefCell;
    use std::io;
    use std::rc::Rc;

    /// Simulated backend that records movements and closes.
    #[derive(Clone, Default)]
    pub(crate) struct FakeBackend {
        pub log: Rc<RefCell<FakeLog>>,
    }

    #[derive(Default)]
    pub(crate) struct FakeLog {
        pub moves: Vec<(i32, i32)>,
        pub closes: u32,
        pub fail: Option<String>,
    }

    impl MouseBackend for FakeBackend {
        fn name(&self) -> &str {
            "Test backend"
        }

        fn move_by(&mut self, dx: i32, dy: i32) -> Result<(), MouseError> {
            let mut log = self.log.borrow_mut();
            if let Some(message) = &log.fail {
                return Err(MouseError::new(message.clone()));
            }
            log.moves.push((dx, dy));
            Ok(())
        }

        fn close(&mut self) {
            self.log.borrow_mut().closes += 1;
        }
    }

    fn named(name: &'static str) -> Backend {
        struct Named(&'static str);
        impl MouseBackend for Named {
            fn name(&self) -> &str {
                self.0
            }
            fn move_by(&mut self, _: i32, _: i32) -> Result<(), MouseError> {
                Ok(())
            }
            fn close(&mut self) {}
        }
        Box::new(Named(name))
    }

    fn denied() -> io::Result<Backend> {
        Err(io::Error::from(io::ErrorKind::PermissionDenied))
    }

    #[test]
    fn prefers_uinput() {
        let env = fake_env(&[("DISPLAY", ":0")]);
        let backend = choose_linux(&env, || Ok(named("uinput")), || panic!("must not use X11"));
        assert_eq!(backend.unwrap().name(), "uinput");
    }

    #[test]
    fn wayland_does_not_fall_back_to_xwayland() {
        let env = fake_env(&[("XDG_SESSION_TYPE", "wayland"), ("DISPLAY", ":0")]);
        let error = choose_linux(&env, denied, || panic!("must not use XWayland"))
            .err()
            .unwrap();
        assert!(error.to_string().contains("/dev/uinput"), "{error}");
    }

    #[test]
    fn x11_fallback() {
        let env = fake_env(&[
            ("XDG_SESSION_TYPE", "x11"),
            ("DISPLAY", ":0"),
            ("WAYLAND_DISPLAY", ""),
        ]);
        assert_eq!(
            choose_linux(&env, denied, || Ok(named("x11")))
                .unwrap()
                .name(),
            "x11"
        );
        let error = choose_linux(&env, denied, || Err("no XTEST".into()))
            .err()
            .unwrap();
        assert_eq!(
            error.to_string(),
            "Could not access the mouse through X11: no XTEST"
        );
    }

    #[test]
    fn missing_device_has_its_own_message() {
        let env = fake_env(&[]);
        let error = choose_linux(
            &env,
            || Err(io::ErrorKind::NotFound.into()),
            || unreachable!(),
        )
        .err()
        .unwrap();
        assert!(
            error.to_string().starts_with("/dev/uinput does not exist"),
            "{error}"
        );
    }
}
