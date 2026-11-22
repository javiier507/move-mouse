//! Application state: joins the cycle, the device, and the settings with what
//! the window shows. It does not depend on Slint, so it is tested without a UI.

use std::cell::RefCell;
use std::rc::Rc;

use crate::cycle::{Clock, CycleOptions, IdleFn, MouseCycle, TickResult};
use crate::format::{format_countdown, format_interval};
use crate::logging;
use crate::mouse::{Backend, MouseError};
use crate::settings::Settings;

/// `AppWindow` properties controlled by the application.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewState {
    pub interval: u32,
    pub interval_label: String,
    pub running: bool,
    pub has_error: bool,
    pub status: String,
    pub countdown: String,
    pub remaining: u32,
    pub progress: f32,
    pub movement_count: u32,
    pub last_movement: String,
    pub backend_label: String,
    pub notice: String,
    pub idle_only: bool,
    pub idle_available: bool,
    pub distance: u32,
    pub return_to_origin: bool,
    pub skipped_notice: bool,
    pub help_text: String,
    pub help_command: String,
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            interval: 30,
            interval_label: "30 s".into(),
            running: false,
            has_error: false,
            status: "Stopped".into(),
            countdown: "00:30".into(),
            remaining: 30,
            progress: 0.0,
            movement_count: 0,
            last_movement: String::new(),
            backend_label: "Local system control".into(),
            notice: String::new(),
            idle_only: true,
            idle_available: false,
            distance: 8,
            return_to_origin: true,
            skipped_notice: false,
            help_text: String::new(),
            help_command: String::new(),
        }
    }
}

/// Instructions for the user when the pointer cannot be controlled:
/// (text, and a command or rule that can be copied).
pub fn permission_help() -> (&'static str, &'static str) {
    if cfg!(target_os = "linux") {
        (
            "An administrator can give your user access with this udev rule and \
             by rebooting. If /dev/uinput does not exist, they must first run \
             \"sudo modprobe uinput\". Do not run Move Mouse with sudo.",
            "# /etc/udev/rules.d/70-move-mouse-uinput.rules\n\
             SUBSYSTEM==\"misc\", KERNEL==\"uinput\", TAG+=\"uaccess\", OPTIONS+=\"static_node=uinput\"",
        )
    } else if cfg!(target_os = "macos") {
        (
            "Allow Move Mouse in System Settings → Privacy & Security → \
             Accessibility, then try again.",
            "",
        )
    } else {
        ("", "")
    }
}

/// What the application needs from the system; tests replace it.
pub struct Deps {
    pub settings: Settings,
    pub idle: Option<IdleFn>,
    pub create_backend: Box<dyn FnMut() -> Result<Backend, MouseError>>,
    pub save: Box<dyn FnMut(&Settings) -> bool>,
    pub clock: Clock,
    /// Current local time as `HH:MM:SS`.
    pub time_label: Box<dyn Fn() -> String>,
}

impl Deps {
    pub fn system() -> Self {
        let path = crate::settings::config_path();
        Self {
            settings: crate::settings::load_settings(&path),
            idle: crate::idle::create_idle_monitor(),
            create_backend: Box::new(crate::mouse::create_backend),
            save: Box::new(move |settings| crate::settings::save_settings(settings, &path).is_ok()),
            clock: crate::cycle::monotonic_clock(),
            time_label: Box::new(|| chrono::Local::now().format("%H:%M:%S").to_string()),
        }
    }
}

type SharedBackend = Rc<RefCell<Option<Backend>>>;

pub struct Application {
    view: ViewState,
    cycle: MouseCycle,
    backend: SharedBackend,
    settings: Settings,
    create_backend: Box<dyn FnMut() -> Result<Backend, MouseError>>,
    save: Box<dyn FnMut(&Settings) -> bool>,
    time_label: Box<dyn Fn() -> String>,
}

impl Application {
    pub fn new(deps: Deps) -> Self {
        let backend: SharedBackend = Rc::default();
        let move_backend = backend.clone();
        let move_fn = Box::new(move |dx, dy| match move_backend.borrow_mut().as_mut() {
            Some(backend) => backend.move_by(dx, dy),
            None => Err(MouseError::new("No input device is available.")),
        });
        let idle_available = deps.idle.is_some();
        let settings = deps.settings;
        let options = CycleOptions {
            interval: settings.interval,
            distance: settings.distance,
            return_to_origin: settings.return_to_origin,
            idle_only: settings.idle_only,
        };
        let cycle = MouseCycle::new(move_fn, options, deps.clock, deps.idle)
            .expect("loaded settings are already validated");
        let (help_text, help_command) = permission_help();
        let mut app = Self {
            view: ViewState {
                interval: cycle.interval(),
                interval_label: format_interval(cycle.interval()),
                idle_available,
                idle_only: cycle.idle_only(),
                distance: cycle.distance(),
                return_to_origin: cycle.return_to_origin(),
                help_text: help_text.into(),
                help_command: help_command.into(),
                ..ViewState::default()
            },
            cycle,
            backend,
            settings,
            create_backend: deps.create_backend,
            save: deps.save,
            time_label: deps.time_label,
        };
        app.refresh();
        app
    }

    pub fn view(&self) -> &ViewState {
        &self.view
    }

    pub fn cycle(&self) -> &MouseCycle {
        &self.cycle
    }

    pub fn has_backend(&self) -> bool {
        self.backend.borrow().is_some()
    }

    pub fn toggle(&mut self) {
        self.view.skipped_notice = false;
        if self.cycle.running() {
            self.cycle.stop();
            self.view.status = "Stopped".into();
            self.view.notice.clear();
        } else if let Err(error) = self.start() {
            self.show_error(&error);
        } else {
            self.view.has_error = false;
            self.view.status = "Running".into();
            self.view.notice.clear();
        }
        self.refresh();
    }

    fn start(&mut self) -> Result<(), MouseError> {
        if self.backend.borrow().is_none() {
            let backend = (self.create_backend)()?;
            *self.backend.borrow_mut() = Some(backend);
        }
        if let Some(backend) = self.backend.borrow().as_ref() {
            self.view.backend_label = backend.name().into();
        }
        self.cycle.start();
        Ok(())
    }

    pub fn set_interval(&mut self, value: i64) {
        if let Err(error) = self.cycle.set_interval(value) {
            logging::warning(&error.to_string());
            return;
        }
        self.settings.interval = self.cycle.interval();
        self.view.interval = self.cycle.interval();
        self.view.interval_label = format_interval(self.cycle.interval());
        self.save();
        self.refresh();
    }

    pub fn set_idle_only(&mut self, value: bool) {
        self.cycle.set_idle_only(value);
        self.settings.idle_only = value;
        self.view.idle_only = value;
        self.save();
    }

    pub fn set_distance(&mut self, value: i64) {
        if let Err(error) = self.cycle.set_distance(value) {
            logging::warning(&error.to_string());
            return;
        }
        self.settings.distance = self.cycle.distance();
        self.view.distance = self.cycle.distance();
        self.save();
    }

    pub fn set_return_to_origin(&mut self, value: bool) {
        self.cycle.set_return_to_origin(value);
        self.settings.return_to_origin = value;
        self.view.return_to_origin = value;
        self.save();
    }

    fn save(&mut self) {
        if !(self.save)(&self.settings) {
            self.view.notice =
                "Setting applied; it could not be saved for the next session.".into();
        } else if !self.view.has_error {
            self.view.notice.clear();
        }
    }

    fn release_backend(&mut self) {
        if let Some(mut backend) = self.backend.borrow_mut().take() {
            backend.close();
        }
    }

    fn show_error(&mut self, error: &MouseError) {
        logging::error(&format!("Error controlling the mouse: {error}"));
        self.cycle.stop();
        self.view.has_error = true;
        self.view.status = "No mouse access".into();
        self.view.notice = error.to_string();
        self.release_backend();
        self.refresh();
    }

    pub fn tick(&mut self) {
        match self.cycle.tick() {
            Ok(TickResult::Moved) => {
                self.view.last_movement = (self.time_label)();
                self.view.skipped_notice = false;
            }
            Ok(TickResult::Skipped) => {
                logging::info("Movement skipped: the user was active during the interval");
                self.view.skipped_notice = true;
            }
            Ok(TickResult::None) => {}
            Err(error) => self.show_error(&error),
        }
        self.refresh();
    }

    fn refresh(&mut self) {
        self.view.running = self.cycle.running();
        self.view.remaining = self.cycle.remaining();
        self.view.countdown = format_countdown(self.cycle.remaining());
        self.view.progress = self.cycle.progress() as f32;
        self.view.movement_count = self.cycle.count();
    }

    /// Stops the cycle (finishing a pending return) and releases the device.
    pub fn close(&mut self) {
        self.cycle.stop();
        self.release_backend();
        self.refresh();
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::cycle::tests::Fake;
    use crate::mouse::tests::FakeBackend;
    use std::cell::Cell;

    pub(crate) struct Harness {
        pub fake: Fake,
        pub backend: FakeBackend,
        pub saved: Rc<RefCell<Vec<Settings>>>,
        pub save_ok: Rc<Cell<bool>>,
        pub factory_error: Rc<RefCell<Option<String>>>,
        pub factory_calls: Rc<Cell<u32>>,
    }

    impl Harness {
        pub fn new() -> Self {
            Self {
                fake: Fake::new(),
                backend: FakeBackend::default(),
                saved: Rc::default(),
                save_ok: Rc::new(Cell::new(true)),
                factory_error: Rc::default(),
                factory_calls: Rc::default(),
            }
        }

        pub fn deps(&self, settings: Settings, idle_available: bool) -> Deps {
            let backend = self.backend.clone();
            let error = self.factory_error.clone();
            let calls = self.factory_calls.clone();
            let saved = self.saved.clone();
            let save_ok = self.save_ok.clone();
            Deps {
                settings,
                idle: idle_available.then(|| self.fake.idle_fn()),
                create_backend: Box::new(move || {
                    calls.set(calls.get() + 1);
                    match error.borrow().clone() {
                        Some(message) => Err(MouseError::new(message)),
                        None => Ok(Box::new(backend.clone()) as Backend),
                    }
                }),
                save: Box::new(move |settings| {
                    saved.borrow_mut().push(*settings);
                    save_ok.get()
                }),
                clock: self.fake.clock(),
                time_label: Box::new(|| "12:34:56".into()),
            }
        }

        pub fn app(&self) -> Application {
            Application::new(self.deps(Settings::default(), true))
        }

        pub fn advance(&self, app: &mut Application, seconds: f64) {
            self.fake.now.set(self.fake.now.get() + seconds);
            app.tick();
        }

        pub fn moves(&self) -> Vec<(i32, i32)> {
            self.backend.log.borrow().moves.clone()
        }

        pub fn closes(&self) -> u32 {
            self.backend.log.borrow().closes
        }
    }

    #[test]
    fn start_move_stop_and_no_move_after_close() {
        let h = Harness::new();
        let mut app = h.app();
        app.toggle();
        assert!(app.view().running);
        assert_eq!(app.view().backend_label, "Test backend");
        h.advance(&mut app, 30.0);
        assert_eq!(h.moves(), [(8, 4)]);
        assert_eq!(app.view().movement_count, 1);
        assert_eq!(app.view().last_movement, "12:34:56");
        h.advance(&mut app, 0.3);
        assert_eq!(h.moves(), [(8, 4), (-8, -4)]);
        app.toggle();
        assert!(!app.view().running);
        h.advance(&mut app, 30.0);
        assert_eq!(h.moves().len(), 2);
        app.close();
        h.advance(&mut app, 30.0);
        assert_eq!(h.moves().len(), 2);
    }

    #[test]
    fn closing_mid_return_restores_origin_before_releasing_device() {
        let h = Harness::new();
        let mut app = h.app();
        app.toggle();
        h.advance(&mut app, 30.0);
        app.close();
        assert_eq!(h.moves(), [(8, 4), (-8, -4)]);
        assert_eq!(h.closes(), 1);
        assert!(!app.has_backend());
    }

    #[test]
    fn interval_callback_updates_model_view_and_settings() {
        let h = Harness::new();
        let mut app = h.app();
        app.set_interval(1);
        assert_eq!(app.cycle().interval(), 1);
        assert_eq!(app.view().interval, 1);
        assert_eq!(app.view().countdown, "00:01");
        assert_eq!(app.view().interval_label, "1 s");
        assert_eq!(
            *h.saved.borrow(),
            [Settings {
                interval: 1,
                ..Settings::default()
            }]
        );
    }

    #[test]
    fn invalid_interval_is_ignored() {
        let h = Harness::new();
        let mut app = h.app();
        app.set_interval(0);
        app.set_distance(21);
        assert_eq!(app.view().interval, 30);
        assert_eq!(app.view().distance, 8);
        assert!(h.saved.borrow().is_empty());
    }

    #[test]
    fn movement_options_update_cycle_view_and_settings() {
        let h = Harness::new();
        let mut app = h.app();
        assert!(app.view().idle_available);
        assert!(app.view().idle_only);
        assert_eq!(app.view().distance, 8);
        assert!(app.view().return_to_origin);
        app.set_idle_only(false);
        app.set_distance(15);
        app.set_return_to_origin(false);
        assert!(!app.cycle().idle_only());
        assert_eq!(app.cycle().distance(), 15);
        assert!(!app.cycle().return_to_origin());
        let view = app.view();
        assert_eq!(
            (view.idle_only, view.distance, view.return_to_origin),
            (false, 15, false)
        );
        let saved = h.saved.borrow();
        assert_eq!(saved.len(), 3);
        assert_eq!(
            saved[2],
            Settings {
                interval: 30,
                idle_only: false,
                distance: 15,
                return_to_origin: false
            }
        );
    }

    #[test]
    fn loaded_settings_configure_cycle() {
        let h = Harness::new();
        let saved = Settings {
            interval: 45,
            idle_only: false,
            distance: 3,
            return_to_origin: false,
        };
        let app = Application::new(h.deps(saved, false));
        assert_eq!(app.cycle().interval(), 45);
        assert_eq!(app.cycle().distance(), 3);
        assert!(!app.cycle().return_to_origin());
        assert!(!app.cycle().idle_only());
        assert!(!app.view().idle_available);
        assert_eq!(app.view().distance, 3);
        assert_eq!(app.view().interval_label, "45 s");
        assert_eq!(app.view().countdown, "00:45");
    }

    #[test]
    fn skipped_movement_shows_notice_until_next_move() {
        let h = Harness::new();
        let mut app = h.app();
        app.toggle();
        h.fake.idle.set(Some(2.0));
        h.advance(&mut app, 30.0);
        assert!(h.moves().is_empty());
        assert!(app.view().skipped_notice);
        assert_eq!(app.view().movement_count, 0);
        assert_eq!(app.view().countdown, "00:30");
        h.fake.idle.set(Some(30.0));
        h.advance(&mut app, 30.0);
        assert!(!app.view().skipped_notice);
        assert_eq!(app.view().movement_count, 1);
        h.fake.idle.set(Some(2.0));
        h.advance(&mut app, 30.0);
        assert!(app.view().skipped_notice);
        app.toggle();
        assert!(!app.view().skipped_notice);
    }

    #[test]
    fn status_and_notice_on_start_and_stop() {
        let h = Harness::new();
        let mut app = h.app();
        assert_eq!(app.view().status, "Stopped");
        assert_eq!(app.view().interval_label, "30 s");
        app.toggle();
        assert_eq!(app.view().status, "Running");
        assert_eq!(app.view().notice, "");
        app.toggle();
        assert_eq!(app.view().status, "Stopped");
        assert_eq!(app.view().notice, "");
    }

    #[test]
    fn remaining_and_countdown_track_cycle() {
        let h = Harness::new();
        let mut app = h.app();
        app.toggle();
        h.advance(&mut app, 12.0);
        assert_eq!(app.view().remaining, 18);
        assert_eq!(app.view().countdown, "00:18");
        app.set_interval(3600);
        assert_eq!(app.view().countdown, "1:00:00");
    }

    #[test]
    fn permission_help_is_for_users_not_the_repo() {
        let h = Harness::new();
        let app = h.app();
        assert!(!app.view().help_text.contains("README"));
        if cfg!(target_os = "linux") {
            assert!(app.view().help_text.contains("modprobe uinput"));
            assert!(app.view().help_command.contains("uaccess"));
        }
    }

    #[test]
    fn initialization_error_stays_stopped_and_can_retry() {
        let h = Harness::new();
        let mut app = h.app();
        *h.factory_error.borrow_mut() = Some("Permission denied".into());
        app.toggle();
        assert!(!app.view().running);
        assert!(app.view().has_error);
        assert_eq!(app.view().status, "No mouse access");
        assert_eq!(app.view().notice, "Permission denied");
        *h.factory_error.borrow_mut() = None;
        app.toggle();
        assert!(app.view().running);
        assert!(!app.view().has_error);
        assert_eq!(h.factory_calls.get(), 2);
    }

    #[test]
    fn move_error_stops_and_releases_backend() {
        let h = Harness::new();
        let mut app = h.app();
        app.toggle();
        h.backend.log.borrow_mut().fail = Some("Device disconnected".into());
        h.advance(&mut app, 30.0);
        assert!(!app.view().running);
        assert!(app.view().has_error);
        assert_eq!(app.view().notice, "Device disconnected");
        assert_eq!(app.view().movement_count, 0);
        assert_eq!(h.closes(), 1);
        assert!(!app.has_backend());
    }

    #[test]
    fn save_error_does_not_stop_cycle() {
        let h = Harness::new();
        let mut app = h.app();
        app.toggle();
        h.save_ok.set(false);
        app.set_interval(60);
        assert!(app.view().running);
        assert_eq!(app.view().countdown, "01:00");
        assert!(app.view().notice.contains("could not be saved"));
    }
}
