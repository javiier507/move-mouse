//! Tiempo de inactividad del usuario según el sistema.
//!
//! `create_idle_monitor()` devuelve una función que da los segundos desde la última
//! entrada del usuario (o `None` si la consulta falla), o `None` si el sistema no
//! ofrece ningún método conocido.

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

/// Método de consulta de la inactividad.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// GNOME (Mutter), también en Wayland.
    Mutter,
    /// KDE Plasma. GNOME responde NotSupported a este método.
    Kde,
    /// Extensión MIT-SCREEN-SAVER de X11.
    X11,
    Windows,
    MacOs,
}

/// Métodos a probar, por orden de preferencia, en Linux.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn linux_methods(env: crate::session::Env) -> Vec<Method> {
    let mut methods = vec![Method::Mutter, Method::Kde];
    // En Wayland, XWayland sólo vería la actividad de las ventanas X11.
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
        _ => Err("no disponible en este sistema".into()),
    }
}

/// Elige el primer método cuya consulta de prueba responde.
fn select(
    methods: Vec<Method>,
    mut open: impl FnMut(Method) -> Result<IdleMonitor, String>,
) -> Option<IdleMonitor> {
    for method in methods {
        // Si el método no existe en este escritorio o no responde, se prueba el siguiente.
        if let Ok(mut monitor) = open(method)
            && monitor().is_some()
        {
            return Some(monitor);
        }
    }
    logging::info("No se puede detectar la inactividad en este sistema");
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
        assert_eq!(linux_methods(&env), [Method::Mutter, Method::Kde, Method::X11]);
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
        assert!(select(vec![Method::Mutter, Method::Kde], |_| Err("sin D-Bus".into())).is_none());
        assert!(select(Vec::new(), |_| unreachable!()).is_none());
    }
}

#[cfg(test)]
mod system_tests {
    /// Consulta el escritorio real: `cargo test -- --ignored`.
    #[test]
    #[ignore = "necesita una sesión gráfica"]
    fn detects_idle_time_on_this_desktop() {
        let mut monitor = super::create_idle_monitor().expect("sin método de inactividad");
        let idle = monitor().expect("la consulta no respondió");
        assert!(idle >= 0.0);
    }
}
