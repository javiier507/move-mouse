//! Ventana Slint: vuelca el estado de la aplicación y conecta los callbacks.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use slint::{ComponentHandle, Timer, TimerMode};

use crate::app::{Application, Deps, ViewState};

slint::include_modules!();

pub type SharedApp = Rc<RefCell<Application>>;

/// El temporizador revisa el ciclo cada 100 ms; no hay esperas en el hilo de la UI.
const TICK: Duration = Duration::from_millis(100);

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

/// Ejecuta una acción sobre la aplicación y refleja el resultado en la ventana.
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
    window.on_interval_selected(handler(window, app, |app, value: i32| app.set_interval(value.into())));
    window.on_idle_only_changed(handler(window, app, Application::set_idle_only));
    window.on_distance_changed(handler(window, app, |app, value: i32| app.set_distance(value.into())));
    window.on_return_to_origin_changed(handler(window, app, Application::set_return_to_origin));
    render(window, app.borrow().view());
}

pub fn tick(window: &AppWindow, app: &SharedApp) {
    app.borrow_mut().tick();
    render(window, app.borrow().view());
}

pub fn run() -> Result<(), slint::PlatformError> {
    let window = AppWindow::new()?;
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
    // Cerrar la ventana detiene el ciclo y libera el dispositivo.
    timer.stop();
    app.borrow_mut().close();
    result
}
