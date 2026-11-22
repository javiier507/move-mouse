//! Window state with Slint's testing backend: it opens no windows and
//! needs no graphical session. The backend can be started only once per process,
//! so every scenario lives in a single #[test].

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use move_mouse::app::{Application, Deps};
use move_mouse::mouse::{Backend, MouseBackend, MouseError};
use move_mouse::settings::Settings;
use move_mouse::ui::{self, AppWindow, SharedApp};

#[derive(Default)]
struct Log {
    moves: Vec<(i32, i32)>,
}

struct FakeBackend(Rc<RefCell<Log>>);

impl MouseBackend for FakeBackend {
    fn name(&self) -> &str {
        "Test backend"
    }
    fn move_by(&mut self, dx: i32, dy: i32) -> Result<(), MouseError> {
        self.0.borrow_mut().moves.push((dx, dy));
        Ok(())
    }
    fn close(&mut self) {}
}

struct Fixture {
    window: AppWindow,
    app: SharedApp,
    now: Rc<Cell<f64>>,
    idle: Rc<Cell<Option<f64>>>,
    log: Rc<RefCell<Log>>,
    saved: Rc<RefCell<Vec<Settings>>>,
    factory_error: Rc<RefCell<Option<String>>>,
}

impl Fixture {
    fn new() -> Self {
        let now = Rc::new(Cell::new(100.0));
        let idle = Rc::new(Cell::new(None));
        let log = Rc::new(RefCell::new(Log::default()));
        let saved = Rc::new(RefCell::new(Vec::new()));
        let factory_error: Rc<RefCell<Option<String>>> = Rc::default();
        let deps = Deps {
            settings: Settings::default(),
            idle: Some(Box::new({
                let idle = idle.clone();
                move || idle.get()
            })),
            create_backend: Box::new({
                let log = log.clone();
                let error = factory_error.clone();
                move || match error.borrow().clone() {
                    Some(message) => Err(MouseError::new(message)),
                    None => Ok(Box::new(FakeBackend(log.clone())) as Backend),
                }
            }),
            save: Box::new({
                let saved = saved.clone();
                move |settings| {
                    saved.borrow_mut().push(*settings);
                    true
                }
            }),
            clock: Box::new({
                let now = now.clone();
                move || now.get()
            }),
            time_label: Box::new(|| "12:00:00".into()),
        };
        let window = AppWindow::new().unwrap();
        let app: SharedApp = Rc::new(RefCell::new(Application::new(deps)));
        ui::bind(&window, &app);
        Self {
            window,
            app,
            now,
            idle,
            log,
            saved,
            factory_error,
        }
    }

    fn advance(&self, seconds: f64) {
        self.now.set(self.now.get() + seconds);
        ui::tick(&self.window, &self.app);
    }

    fn moves(&self) -> Vec<(i32, i32)> {
        self.log.borrow().moves.clone()
    }
}

fn counter_is_default_even_after_reopening() {
    let f = Fixture::new();
    assert!(!f.window.get_settings_open());
    f.window.set_settings_open(true);
    let reopened = AppWindow::new().unwrap();
    assert!(!reopened.get_settings_open());
}

fn initial_state_is_stopped() {
    let f = Fixture::new();
    assert!(!f.window.get_running());
    assert_eq!(f.window.get_status(), "Stopped");
    assert_eq!(f.window.get_countdown(), "00:30");
    assert_eq!(f.window.get_remaining(), 30);
    assert_eq!(f.window.get_interval_label(), "30 s");
}

fn opening_settings_does_not_restart_or_stop_cycle() {
    let f = Fixture::new();
    f.window.invoke_toggle_requested();
    f.advance(10.0);
    assert_eq!(f.window.get_countdown(), "00:20");
    f.window.set_settings_open(true);
    f.advance(10.0);
    assert!(f.window.get_running());
    assert_eq!(f.window.get_countdown(), "00:10");
    f.window.set_settings_open(false);
    f.advance(10.0);
    assert_eq!(f.window.get_movement_count(), 1);
    assert_eq!(f.moves(), [(8, 4)]);
}

fn settings_apply_to_counter_and_stop_is_available() {
    let f = Fixture::new();
    f.window.invoke_toggle_requested();
    f.window.set_settings_open(true);
    f.window.invoke_interval_selected(15);
    assert_eq!(f.window.get_interval(), 15);
    assert_eq!(f.window.get_interval_label(), "15 s");
    assert_eq!(f.window.get_countdown(), "00:15");
    assert_eq!(
        *f.saved.borrow(),
        [Settings {
            interval: 15,
            ..Settings::default()
        }]
    );
    f.window.set_settings_open(false);
    assert_eq!(f.window.get_countdown(), "00:15");
    f.window.set_settings_open(true);
    f.window.invoke_toggle_requested();
    assert!(!f.window.get_running());
    f.advance(60.0);
    assert!(f.moves().is_empty());
}

fn movement_settings_round_trip_through_window() {
    let f = Fixture::new();
    assert!(f.window.get_idle_available());
    assert!(f.window.get_idle_only());
    assert_eq!(f.window.get_distance(), 8);
    assert!(f.window.get_return_to_origin());
    assert!(!f.window.get_skipped_notice());
    f.window.set_settings_open(true);
    f.window.invoke_distance_changed(12);
    f.window.invoke_idle_only_changed(false);
    f.window.invoke_return_to_origin_changed(false);
    assert_eq!(f.window.get_distance(), 12);
    assert!(!f.window.get_idle_only());
    assert!(!f.window.get_return_to_origin());
    assert_eq!(f.app.borrow().cycle().distance(), 12);
    assert_eq!(f.saved.borrow().len(), 3);
}

fn skipped_notice_reaches_window() {
    let f = Fixture::new();
    f.window.invoke_toggle_requested();
    f.idle.set(Some(1.0));
    f.advance(30.0);
    assert!(f.window.get_skipped_notice());
    assert!(f.moves().is_empty());
}

fn error_state_shows_help_and_can_retry() {
    let f = Fixture::new();
    *f.factory_error.borrow_mut() = Some("Permission denied".into());
    f.window.invoke_toggle_requested();
    assert!(f.window.get_has_error());
    assert_eq!(f.window.get_notice(), "Permission denied");
    assert!(!f.window.get_help_text().contains("README"));
    *f.factory_error.borrow_mut() = None;
    f.window.invoke_toggle_requested();
    assert!(f.window.get_running());
    assert!(!f.window.get_has_error());
}

#[test]
fn window_state() {
    i_slint_backend_testing::init_no_event_loop();
    counter_is_default_even_after_reopening();
    initial_state_is_stopped();
    opening_settings_does_not_restart_or_stop_cycle();
    settings_apply_to_counter_and_stop_is_available();
    movement_settings_round_trip_through_window();
    skipped_notice_reaches_window();
    error_state_shows_help_and_can_retry();
}
