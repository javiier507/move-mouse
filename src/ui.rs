//! Slint window: pushes application state and wires the callbacks.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, Timer, TimerMode};

use crate::app::{Application, Deps, ViewState};

slint::include_modules!();

pub type SharedApp = Rc<RefCell<Application>>;

/// The timer checks the cycle every 100 ms; the UI thread never blocks on a wait.
const TICK: Duration = Duration::from_millis(100);

/// Desktop-file basename for native Linux packages (RPM and the tarball).
const NATIVE_APP_ID: &str = "move-mouse";

/// Flatpak application id. Must match the renamed desktop entry inside the sandbox.
const FLATPAK_APP_ID: &str = "io.github.javiier507.MoveMouse";

/// Wayland and X11 look up the icon from this id. Flatpak renames the desktop
/// file to the reverse-DNS app id; native packages keep `move-mouse.desktop`.
fn xdg_app_id() -> &'static str {
    if std::env::var_os("FLATPAK_ID").is_some() {
        FLATPAK_APP_ID
    } else {
        NATIVE_APP_ID
    }
}

pub fn render(window: &AppWindow, view: &ViewState) {
    window.set_interval(view.interval as i32);
    window.set_interval_label(view.interval_label.as_str().into());
    window.set_running(view.running);
    window.set_has_error(view.has_error);
    window.set_status(view.status.as_str().into());
    window.set_countdown(view.countdown.as_str().into());
    window.set_remaining(view.remaining as i32);
    window.set_progress(view.progress);
    window.set_movement_count(view.movement_count as i32);
    window.set_last_movement(view.last_movement.as_str().into());
    window.set_backend_label(view.backend_label.as_str().into());
    window.set_notice(view.notice.as_str().into());
    window.set_idle_only(view.idle_only);
    window.set_idle_available(view.idle_available);
    window.set_distance(view.distance as i32);
    window.set_return_to_origin(view.return_to_origin);
    window.set_skipped_notice(view.skipped_notice);
    window.set_help_text(view.help_text.as_str().into());
    window.set_help_command(view.help_command.as_str().into());
}

/// Runs an action on the application and reflects the result in the window.
fn handler<A: 'static>(
    window: &AppWindow,
    app: &SharedApp,
    action: impl Fn(&mut Application, A) + 'static,
) -> impl Fn(A) + 'static {
    let window = window.as_weak();
    let app = app.clone();
    move |argument| {
        action(&mut app.borrow_mut(), argument);
        if let Some(window) = window.upgrade() {
            render(&window, app.borrow().view());
        }
    }
}

pub fn bind(window: &AppWindow, app: &SharedApp) {
    let toggle = handler(window, app, |app, ()| app.toggle());
    window.on_toggle_requested(move || toggle(()));
    window.on_interval_selected(handler(window, app, |app, value: i32| {
        app.set_interval(value.into())
    }));
    window.on_idle_only_changed(handler(window, app, Application::set_idle_only));
    window.on_distance_changed(handler(window, app, |app, value: i32| {
        app.set_distance(value.into())
    }));
    window.on_return_to_origin_changed(handler(window, app, Application::set_return_to_origin));
    render(window, app.borrow().view());
}

pub fn tick(window: &AppWindow, app: &SharedApp) {
    app.borrow_mut().tick();
    render(window, app.borrow().view());
}

pub fn run() -> Result<(), slint::PlatformError> {
    let window = AppWindow::new()?;
    // The id is the desktop-file name. Wayland and X11 use it to find the icon.
    // Set it before the window is shown: the native window reads it at creation.
    slint::set_xdg_app_id(xdg_app_id())?;
    let app: SharedApp = Rc::new(RefCell::new(Application::new(Deps::system())));
    bind(&window, &app);

    let timer = Timer::default();
    {
        let window = window.as_weak();
        let app = app.clone();
        timer.start(TimerMode::Repeated, TICK, move || {
            if let Some(window) = window.upgrade() {
                tick(&window, &app);
            }
        });
    }

    let result = window.run();
    // Closing the window stops the cycle and releases the device.
    timer.stop();
    app.borrow_mut().close();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_packages_keep_the_short_desktop_id() {
        // CI and unit tests are not a Flatpak sandbox.
        assert!(std::env::var_os("FLATPAK_ID").is_none());
        assert_eq!(xdg_app_id(), NATIVE_APP_ID);
    }
}
