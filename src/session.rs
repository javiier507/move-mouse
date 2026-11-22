//! Graphical session type, from environment variables.

/// Read of an environment variable; injectable in tests.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

pub fn system_env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

fn non_empty(env: Env, name: &str) -> bool {
    env(name).is_some_and(|value| !value.is_empty())
}

pub fn is_wayland(env: Env) -> bool {
    env("XDG_SESSION_TYPE").as_deref() == Some("wayland") || non_empty(env, "WAYLAND_DISPLAY")
}

/// Native X11. On Wayland, XWayland is not used: it does not control the global
/// pointer and does not see activity outside X11 windows.
pub fn is_x11(env: Env) -> bool {
    !is_wayland(env) && non_empty(env, "DISPLAY")
}

#[cfg(test)]
pub(crate) fn fake_env(vars: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let vars: Vec<(String, String)> = vars
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    move |name| vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_session_type() {
        assert!(is_wayland(&fake_env(&[("XDG_SESSION_TYPE", "wayland")])));
        assert!(is_wayland(&fake_env(&[("WAYLAND_DISPLAY", "wayland-0")])));
        assert!(!is_wayland(&fake_env(&[
            ("WAYLAND_DISPLAY", ""),
            ("DISPLAY", ":0")
        ])));
        assert!(is_x11(&fake_env(&[
            ("XDG_SESSION_TYPE", "x11"),
            ("DISPLAY", ":0")
        ])));
        assert!(!is_x11(&fake_env(&[
            ("DISPLAY", ":0"),
            ("WAYLAND_DISPLAY", "wayland-0")
        ])));
        assert!(!is_x11(&fake_env(&[])));
    }
}
