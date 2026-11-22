//! User idle time, according to the system.
//!
//! `create_idle_monitor()` returns a function that gives the seconds since the user's
//! last input (or `None` if the query fails), or `None` if the system offers no
//! known method.

use crate::logging;

#[cfg(target_os = "linux")]
mod dbus;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;
#[cfg(target_os = "linux")]
mod x11;

pub use crate::cycle::IdleFn as IdleMonitor;

/// How idle time is queried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// GNOME (Mutter), including on Wayland.
    Mutter,
    /// KDE Plasma. GNOME answers NotSupported for this method.
    Kde,
    /// X11 MIT-SCREEN-SAVER extension.
    X11,
    Windows,
    MacOs,
}

/// Methods to try, in order of preference, on Linux.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn linux_methods(env: crate::session::Env) -> Vec<Method> {
    let mut methods = vec![Method::Mutter, Method::Kde];
    // On Wayland, XWayland would only see activity in X11 windows.
    if crate::session::is_x11(env) {
        methods.push(Method::X11);
    }
    methods
}

fn methods() -> Vec<Method> {
    if cfg!(target_os = "linux") {
        linux_methods(&crate::session::system_env)
    } else if cfg!(windows) {
        vec![Method::Windows]
    } else if cfg!(target_os = "macos") {
        vec![Method::MacOs]
    } else {
        Vec::new()
    }
}

fn open(method: Method) -> Result<IdleMonitor, String> {
    match method {
        #[cfg(target_os = "linux")]
        Method::Mutter => dbus::monitor(dbus::MUTTER),
        #[cfg(target_os = "linux")]
        Method::Kde => dbus::monitor(dbus::KDE),
        #[cfg(target_os = "linux")]
        Method::X11 => x11::monitor(),
        #[cfg(windows)]
        Method::Windows => Ok(windows::monitor()),
        #[cfg(target_os = "macos")]
        Method::MacOs => Ok(macos::monitor()),
        #[allow(unreachable_patterns)]
        _ => Err("not available on this system".into()),
    }
}

/// Picks the first method whose probe query answers.
fn select(
    methods: Vec<Method>,
    mut open: impl FnMut(Method) -> Result<IdleMonitor, String>,
) -> Option<IdleMonitor> {
    for method in methods {
        // If the method does not exist on this desktop, or does not answer, try the next one.
        if let Ok(mut monitor) = open(method)
            && monitor().is_some()
        {
            return Some(monitor);
        }
    }
    logging::info("Idle time cannot be detected on this system");
    None
}

pub fn create_idle_monitor() -> Option<IdleMonitor> {
    select(methods(), open)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::fake_env;
    use std::cell::RefCell;

    fn fixed(value: Option<f64>) -> IdleMonitor {
        Box::new(move || value)
    }

    #[test]
    fn wayland_prefers_gnome_then_kde_and_never_xwayland() {
        let env = fake_env(&[("XDG_SESSION_TYPE", "wayland"), ("DISPLAY", ":0")]);
        assert_eq!(linux_methods(&env), [Method::Mutter, Method::Kde]);
        let env = fake_env(&[("DISPLAY", ":0"), ("WAYLAND_DISPLAY", "wayland-0")]);
        assert_eq!(linux_methods(&env), [Method::Mutter, Method::Kde]);
    }

    #[test]
    fn x11_session_uses_screensaver_extension_as_last_resort() {
        let env = fake_env(&[("DISPLAY", ":0")]);
        assert_eq!(
            linux_methods(&env),
            [Method::Mutter, Method::Kde, Method::X11]
        );
    }

    #[test]
    fn selects_first_method_that_answers_and_queries_it_again() {
        let tried = RefCell::new(Vec::new());
        let mut monitor = select(vec![Method::Mutter, Method::Kde], |method| {
            tried.borrow_mut().push(method);
            Ok(fixed(Some(1.5)))
        })
        .unwrap();
        assert_eq!(monitor(), Some(1.5));
        assert_eq!(*tried.borrow(), [Method::Mutter]);
    }

    #[test]
    fn falls_back_when_a_method_fails_or_does_not_answer() {
        let tried = RefCell::new(Vec::new());
        let mut monitor = select(vec![Method::Mutter, Method::Kde, Method::X11], |method| {
            tried.borrow_mut().push(method);
            match method {
                Method::Mutter => Err("NotSupported".into()),
                Method::Kde => Ok(fixed(None)),
                _ => Ok(fixed(Some(4.0))),
            }
        })
        .unwrap();
        assert_eq!(monitor(), Some(4.0));
        assert_eq!(*tried.borrow(), [Method::Mutter, Method::Kde, Method::X11]);
    }

    #[test]
    fn none_when_no_method_works() {
        assert!(
            select(
                vec![Method::Mutter, Method::Kde],
                |_| Err("no D-Bus".into())
            )
            .is_none()
        );
        assert!(select(Vec::new(), |_| unreachable!()).is_none());
    }
}

#[cfg(test)]
mod system_tests {
    /// Queries the real desktop: `cargo test -- --ignored`.
    #[test]
    #[ignore = "needs a graphical session"]
    fn detects_idle_time_on_this_desktop() {
        let mut monitor = super::create_idle_monitor().expect("no idle method");
        let idle = monitor().expect("the query did not respond");
        assert!(idle >= 0.0);
    }
}
