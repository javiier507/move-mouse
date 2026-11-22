//! Cycle logic, independent of the interface and the input device.

use std::fmt;
use std::time::Instant;

use crate::mouse::MouseError;

pub const MIN_INTERVAL: u32 = 1;
pub const MAX_INTERVAL: u32 = 3600;
pub const DEFAULT_INTERVAL: u32 = 30;

pub const MIN_DISTANCE: u32 = 1;
pub const MAX_DISTANCE: u32 = 20;
pub const DEFAULT_DISTANCE: u32 = 8;

/// Idle margin: our own movement resets the system counter, so with no real
/// use the idle time when the deadline expires is about the interval.
pub const IDLE_TOLERANCE: f64 = 1.0;

/// Pause between the outward move and the return. Sent back to back, the compositor
/// processes them before redrawing and the pointer never appears to move.
pub const RETURN_DELAY: f64 = 0.25;

/// Seconds from a monotonic clock.
pub type Clock = Box<dyn Fn() -> f64>;
/// Sends a relative pointer movement.
pub type MoveFn = Box<dyn FnMut(i32, i32) -> Result<(), MouseError>>;
/// Seconds since the user's last input, or `None` if it is unknown.
pub type IdleFn = Box<dyn FnMut() -> Option<f64>>;

/// Real monotonic clock. `Instant` does not advance during suspend, like
/// `time.monotonic` on Linux.
pub fn monotonic_clock() -> Clock {
    let start = Instant::now();
    Box::new(move || start.elapsed().as_secs_f64())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidValue(pub &'static str);

impl fmt::Display for InvalidValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for InvalidValue {}

pub fn validate_interval(value: i64) -> Result<u32, InvalidValue> {
    if (MIN_INTERVAL as i64..=MAX_INTERVAL as i64).contains(&value) {
        Ok(value as u32)
    } else {
        Err(InvalidValue(
            "The interval must be an integer between 1 and 3600 seconds.",
        ))
    }
}

pub fn validate_distance(value: i64) -> Result<u32, InvalidValue> {
    if (MIN_DISTANCE as i64..=MAX_DISTANCE as i64).contains(&value) {
        Ok(value as u32)
    } else {
        Err(InvalidValue(
            "The distance must be an integer between 1 and 20 pixels.",
        ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickResult {
    /// The deadline has not expired yet, or the cycle is stopped.
    None,
    Moved,
    /// Skipped because the user was using the computer.
    Skipped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CycleOptions {
    pub interval: u32,
    pub distance: u32,
    pub return_to_origin: bool,
    pub idle_only: bool,
}

impl Default for CycleOptions {
    fn default() -> Self {
        Self {
            interval: DEFAULT_INTERVAL,
            distance: DEFAULT_DISTANCE,
            return_to_origin: true,
            idle_only: true,
        }
    }
}

pub struct MouseCycle {
    interval: u32,
    distance: u32,
    return_to_origin: bool,
    idle_only: bool,
    idle_seconds: Option<IdleFn>,
    move_fn: MoveFn,
    clock: Clock,
    deadline: Option<f64>,
    return_at: Option<f64>,
    /// Net movement accumulated from the pointer's starting point.
    offset: (i32, i32),
    count: u32,
    skipped: u32,
}

impl MouseCycle {
    pub fn new(
        move_fn: MoveFn,
        options: CycleOptions,
        clock: Clock,
        idle_seconds: Option<IdleFn>,
    ) -> Result<Self, InvalidValue> {
        Ok(Self {
            interval: validate_interval(options.interval.into())?,
            distance: validate_distance(options.distance.into())?,
            return_to_origin: options.return_to_origin,
            idle_only: options.idle_only,
            idle_seconds,
            move_fn,
            clock,
            deadline: None,
            return_at: None,
            offset: (0, 0),
            count: 0,
            skipped: 0,
        })
    }

    fn now(&self) -> f64 {
        (self.clock)()
    }

    pub fn interval(&self) -> u32 {
        self.interval
    }

    pub fn distance(&self) -> u32 {
        self.distance
    }

    pub fn return_to_origin(&self) -> bool {
        self.return_to_origin
    }

    pub fn idle_only(&self) -> bool {
        self.idle_only
    }

    pub fn count(&self) -> u32 {
        self.count
    }

    pub fn skipped(&self) -> u32 {
        self.skipped
    }

    pub fn running(&self) -> bool {
        self.deadline.is_some()
    }

    pub fn remaining(&self) -> u32 {
        match self.deadline {
            None => self.interval,
            Some(deadline) => (deadline - self.now()).ceil().max(0.0) as u32,
        }
    }

    pub fn progress(&self) -> f64 {
        match self.deadline {
            None => 0.0,
            Some(deadline) => {
                (1.0 - (deadline - self.now()) / f64::from(self.interval)).clamp(0.0, 1.0)
            }
        }
    }

    pub fn start(&mut self) {
        if !self.running() {
            self.deadline = Some(self.now() + f64::from(self.interval));
        }
    }

    pub fn stop(&mut self) {
        self.deadline = None;
        if self.return_at.take().is_some() {
            // If the device failed, there is nothing else to do.
            let _ = self.return_home();
        }
    }

    pub fn set_interval(&mut self, value: i64) -> Result<(), InvalidValue> {
        let value = validate_interval(value)?;
        if self.interval == value {
            return Ok(());
        }
        self.interval = value;
        if self.running() {
            self.deadline = Some(self.now() + f64::from(value));
        }
        Ok(())
    }

    pub fn set_distance(&mut self, value: i64) -> Result<(), InvalidValue> {
        self.distance = validate_distance(value)?;
        Ok(())
    }

    pub fn set_return_to_origin(&mut self, value: bool) {
        self.return_to_origin = value;
    }

    pub fn set_idle_only(&mut self, value: bool) {
        self.idle_only = value;
    }

    fn user_active(&mut self) -> bool {
        if !self.idle_only {
            return false;
        }
        let interval = f64::from(self.interval);
        // When in doubt (no monitor, or no answer), it moves: that is what the user expects.
        match self.idle_seconds.as_mut().and_then(|idle| idle()) {
            Some(idle) => idle < interval - IDLE_TOLERANCE,
            None => false,
        }
    }

    fn apply(&mut self, dx: i32, dy: i32) -> Result<(), MouseError> {
        (self.move_fn)(dx, dy)?;
        self.offset = (self.offset.0 + dx, self.offset.1 + dy);
        Ok(())
    }

    fn return_home(&mut self) -> Result<(), MouseError> {
        if self.offset != (0, 0) {
            self.apply(-self.offset.0, -self.offset.1)?;
        }
        Ok(())
    }

    pub fn tick(&mut self) -> Result<TickResult, MouseError> {
        if self.return_at.is_some_and(|at| self.now() >= at) {
            self.return_at = None;
            if let Err(error) = self.return_home() {
                self.stop();
                return Err(error);
            }
        }
        match self.deadline {
            Some(deadline) if self.now() >= deadline => {}
            _ => return Ok(TickResult::None),
        }
        if self.user_active() {
            self.skipped += 1;
            self.deadline = Some(self.now() + f64::from(self.interval));
            return Ok(TickResult::Skipped);
        }
        let distance = self.distance as i32;
        let vector = (distance, (distance + 1) / 2);
        let result = if self.offset != (0, 0) {
            // Returns the pointer exactly to the origin, even if the distance
            // or the mode changed since the previous movement.
            self.return_home()
        } else if self.return_to_origin {
            self.apply(vector.0, vector.1).map(|()| {
                self.return_at = Some(self.now() + RETURN_DELAY);
            })
        } else {
            self.apply(vector.0, vector.1)
        };
        if let Err(error) = result {
            self.stop();
            return Err(error);
        }
        self.count += 1;
        // Do not replay overdue movements after suspend or a system lock.
        self.deadline = Some(self.now() + f64::from(self.interval));
        Ok(TickResult::Moved)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    /// Simulated clock, movements, and idle time.
    #[derive(Clone)]
    pub(crate) struct Fake {
        pub now: Rc<Cell<f64>>,
        pub moves: Rc<RefCell<Vec<(i32, i32)>>>,
        pub idle: Rc<Cell<Option<f64>>>,
        pub fail: Rc<Cell<bool>>,
    }

    impl Fake {
        pub fn new() -> Self {
            Self {
                now: Rc::new(Cell::new(100.0)),
                moves: Rc::default(),
                idle: Rc::default(),
                fail: Rc::default(),
            }
        }

        pub fn clock(&self) -> Clock {
            let now = self.now.clone();
            Box::new(move || now.get())
        }

        pub fn move_fn(&self) -> MoveFn {
            let moves = self.moves.clone();
            let fail = self.fail.clone();
            Box::new(move |dx, dy| {
                if fail.get() {
                    return Err(MouseError::new("Device disconnected"));
                }
                moves.borrow_mut().push((dx, dy));
                Ok(())
            })
        }

        pub fn idle_fn(&self) -> IdleFn {
            let idle = self.idle.clone();
            Box::new(move || idle.get())
        }

        pub fn moves(&self) -> Vec<(i32, i32)> {
            self.moves.borrow().clone()
        }

        fn cycle(&self, options: CycleOptions) -> MouseCycle {
            MouseCycle::new(self.move_fn(), options, self.clock(), Some(self.idle_fn())).unwrap()
        }

        fn advance(&self, cycle: &mut MouseCycle, seconds: f64) -> TickResult {
            self.now.set(self.now.get() + seconds);
            cycle.tick().unwrap()
        }
    }

    fn no_return() -> CycleOptions {
        CycleOptions {
            return_to_origin: false,
            ..CycleOptions::default()
        }
    }

    fn started(fake: &Fake, options: CycleOptions) -> MouseCycle {
        let mut cycle = fake.cycle(options);
        cycle.start();
        cycle
    }

    // --- Basic cycle (no return to origin) ---

    #[test]
    fn default_is_stopped_at_30_seconds() {
        let fake = Fake::new();
        let mut cycle = fake.cycle(no_return());
        assert!(!cycle.running());
        assert_eq!(cycle.remaining(), 30);
        assert_eq!(cycle.progress(), 0.0);
        assert_eq!(fake.advance(&mut cycle, 100.0), TickResult::None);
        assert!(fake.moves().is_empty());
    }

    #[test]
    fn first_move_only_after_full_interval() {
        let fake = Fake::new();
        let mut cycle = started(&fake, no_return());
        assert_eq!(fake.advance(&mut cycle, 29.5), TickResult::None);
        assert_eq!(cycle.remaining(), 1);
        assert!((cycle.progress() - 29.5 / 30.0).abs() < 1e-9);
        assert_eq!(fake.advance(&mut cycle, 0.5), TickResult::Moved);
        assert_eq!(fake.moves(), [(8, 4)]);
        assert_eq!(cycle.count(), 1);
        assert_eq!(cycle.remaining(), 30);
    }

    #[test]
    fn alternates_direction() {
        let fake = Fake::new();
        let mut cycle = started(&fake, no_return());
        for _ in 0..4 {
            fake.advance(&mut cycle, 30.0);
        }
        assert_eq!(fake.moves(), [(8, 4), (-8, -4), (8, 4), (-8, -4)]);
        assert_eq!(cycle.count(), 4);
    }

    #[test]
    fn stop_prevents_pending_movement_and_restart_uses_full_interval() {
        let fake = Fake::new();
        let mut cycle = started(&fake, no_return());
        fake.advance(&mut cycle, 29.0);
        cycle.stop();
        assert_eq!(fake.advance(&mut cycle, 100.0), TickResult::None);
        cycle.start();
        assert_eq!(fake.advance(&mut cycle, 29.0), TickResult::None);
        assert_eq!(fake.advance(&mut cycle, 1.0), TickResult::Moved);
        assert_eq!(fake.moves().len(), 1);
    }

    #[test]
    fn interval_change_restarts_running_countdown() {
        let fake = Fake::new();
        let mut cycle = started(&fake, no_return());
        fake.advance(&mut cycle, 20.0);
        cycle.set_interval(5).unwrap();
        assert_eq!(cycle.remaining(), 5);
        assert_eq!(fake.advance(&mut cycle, 4.0), TickResult::None);
        assert_eq!(fake.advance(&mut cycle, 1.0), TickResult::Moved);
    }

    #[test]
    fn setting_same_interval_does_not_restart_countdown() {
        let fake = Fake::new();
        let mut cycle = started(&fake, no_return());
        fake.advance(&mut cycle, 20.0);
        cycle.set_interval(30).unwrap();
        assert_eq!(cycle.remaining(), 10);
        cycle.start();
        assert_eq!(cycle.remaining(), 10);
    }

    #[test]
    fn interval_change_while_stopped_does_not_start() {
        let fake = Fake::new();
        let mut cycle = fake.cycle(no_return());
        cycle.set_interval(120).unwrap();
        assert!(!cycle.running());
        assert_eq!(cycle.remaining(), 120);
    }

    #[test]
    fn invalid_intervals_leave_state_unchanged() {
        let fake = Fake::new();
        let mut cycle = started(&fake, no_return());
        for value in [0, -1, 3601] {
            assert!(cycle.set_interval(value).is_err(), "{value}");
        }
        assert_eq!(cycle.interval(), 30);
        assert!(cycle.running());
    }

    #[test]
    fn minimum_and_maximum_intervals() {
        let fake = Fake::new();
        let mut cycle = fake.cycle(no_return());
        for value in [1, 3600] {
            cycle.stop();
            cycle.set_interval(value).unwrap();
            cycle.start();
            assert_eq!(cycle.remaining(), value as u32);
            assert_eq!(fake.advance(&mut cycle, value as f64), TickResult::Moved);
        }
    }

    #[test]
    fn no_burst_after_suspend() {
        let fake = Fake::new();
        let mut cycle = started(&fake, no_return());
        assert_eq!(fake.advance(&mut cycle, 3600.0), TickResult::Moved);
        assert_eq!(fake.moves().len(), 1);
        assert_eq!(cycle.tick().unwrap(), TickResult::None);
        assert_eq!(cycle.remaining(), 30);
    }

    #[test]
    fn backend_failure_stops_cycle_without_counting() {
        let fake = Fake::new();
        fake.fail.set(true);
        let mut cycle = started(&fake, CycleOptions::default());
        fake.now.set(fake.now.get() + 30.0);
        assert!(cycle.tick().is_err());
        assert!(!cycle.running());
        assert_eq!(cycle.count(), 0);
    }

    #[test]
    fn invalid_options_are_rejected() {
        let fake = Fake::new();
        let options = CycleOptions {
            distance: 0,
            ..CycleOptions::default()
        };
        assert!(MouseCycle::new(fake.move_fn(), options, fake.clock(), None).is_err());
        let options = CycleOptions {
            interval: 3601,
            ..CycleOptions::default()
        };
        assert!(MouseCycle::new(fake.move_fn(), options, fake.clock(), None).is_err());
    }

    // --- Movement options ---

    fn net_offset(fake: &Fake) -> (i32, i32) {
        fake.moves()
            .iter()
            .fold((0, 0), |acc, m| (acc.0 + m.0, acc.1 + m.1))
    }

    #[test]
    fn defaults_match_design() {
        let fake = Fake::new();
        let cycle =
            MouseCycle::new(fake.move_fn(), CycleOptions::default(), fake.clock(), None).unwrap();
        assert_eq!(cycle.distance(), 8);
        assert!(cycle.return_to_origin());
        assert!(cycle.idle_only());
    }

    #[test]
    fn return_to_origin_comes_back_after_a_visible_pause() {
        let fake = Fake::new();
        let mut cycle = started(&fake, CycleOptions::default());
        assert_eq!(fake.advance(&mut cycle, 30.0), TickResult::Moved);
        assert_eq!(fake.moves(), [(8, 4)]); // Out and back sent together would not be visible.
        assert_eq!(fake.advance(&mut cycle, 0.1), TickResult::None);
        assert_eq!(fake.moves(), [(8, 4)]);
        assert_eq!(fake.advance(&mut cycle, RETURN_DELAY), TickResult::None);
        assert_eq!(fake.moves(), [(8, 4), (-8, -4)]);
        assert_eq!(cycle.count(), 1);
        assert_eq!(cycle.remaining(), 30); // The return does not change the countdown.
        fake.advance(&mut cycle, 30.0 - 0.1 - RETURN_DELAY);
        fake.advance(&mut cycle, RETURN_DELAY);
        assert_eq!(fake.moves(), [(8, 4), (-8, -4), (8, 4), (-8, -4)]);
        assert_eq!(cycle.count(), 2);
    }

    #[test]
    fn stopping_mid_return_still_restores_origin() {
        let fake = Fake::new();
        let mut cycle = started(
            &fake,
            CycleOptions {
                distance: 16,
                ..CycleOptions::default()
            },
        );
        fake.advance(&mut cycle, 30.0);
        cycle.stop();
        assert_eq!(fake.moves(), [(16, 8), (-16, -8)]);
        assert_ne!(fake.advance(&mut cycle, 1.0), TickResult::Moved);
        assert_eq!(fake.moves().len(), 2);
    }

    #[test]
    fn failed_return_stops_cycle() {
        let fake = Fake::new();
        let mut cycle = started(&fake, CycleOptions::default());
        fake.advance(&mut cycle, 30.0);
        fake.fail.set(true);
        fake.now.set(fake.now.get() + 1.0);
        assert!(cycle.tick().is_err());
        assert!(!cycle.running());
    }

    #[test]
    fn distance_scales_the_movement() {
        for (distance, vector) in [(1, (1, 1)), (5, (5, 3)), (20, (20, 10))] {
            let fake = Fake::new();
            let mut cycle = started(
                &fake,
                CycleOptions {
                    distance,
                    ..no_return()
                },
            );
            fake.advance(&mut cycle, 30.0);
            assert_eq!(fake.moves(), [vector], "distance {distance}");
        }
    }

    #[test]
    fn distance_change_mid_cycle_does_not_drift() {
        let fake = Fake::new();
        let mut cycle = started(&fake, no_return());
        fake.advance(&mut cycle, 30.0);
        cycle.set_distance(20).unwrap();
        fake.advance(&mut cycle, 30.0);
        assert_eq!(fake.moves(), [(8, 4), (-8, -4)]);
        fake.advance(&mut cycle, 30.0);
        assert_eq!(fake.moves().last(), Some(&(20, 10)));
    }

    #[test]
    fn switching_to_return_mode_first_restores_origin() {
        let fake = Fake::new();
        let mut cycle = started(&fake, no_return());
        fake.advance(&mut cycle, 30.0);
        cycle.set_return_to_origin(true);
        fake.advance(&mut cycle, 30.0);
        assert_eq!(fake.moves(), [(8, 4), (-8, -4)]);
        fake.advance(&mut cycle, 30.0);
        fake.advance(&mut cycle, RETURN_DELAY);
        assert_eq!(fake.moves()[2..], [(8, 4), (-8, -4)]);
        assert_eq!(net_offset(&fake), (0, 0));
        assert_eq!(cycle.count(), 3);
    }

    #[test]
    fn skips_while_user_is_active() {
        let fake = Fake::new();
        let mut cycle = started(&fake, CycleOptions::default());
        fake.idle.set(Some(3.0));
        assert_eq!(fake.advance(&mut cycle, 30.0), TickResult::Skipped);
        assert!(fake.moves().is_empty());
        assert_eq!(cycle.count(), 0);
        assert_eq!(cycle.skipped(), 1);
        assert_eq!(cycle.remaining(), 30);
        assert!(cycle.running());
        fake.idle.set(Some(29.5)); // Inside the tolerance: no use since the previous deadline.
        assert_eq!(fake.advance(&mut cycle, 30.0), TickResult::Moved);
        assert_eq!(cycle.count(), 1);
    }

    #[test]
    fn moves_when_idle_time_is_unknown() {
        let fake = Fake::new();
        let mut cycle = started(&fake, CycleOptions::default());
        fake.idle.set(None);
        assert_eq!(fake.advance(&mut cycle, 30.0), TickResult::Moved);

        let mut cycle =
            MouseCycle::new(fake.move_fn(), CycleOptions::default(), fake.clock(), None).unwrap();
        cycle.start();
        assert_eq!(fake.advance(&mut cycle, 30.0), TickResult::Moved);
    }

    #[test]
    fn idle_only_disabled_ignores_activity() {
        let fake = Fake::new();
        let mut cycle = started(
            &fake,
            CycleOptions {
                idle_only: false,
                ..CycleOptions::default()
            },
        );
        fake.idle.set(Some(0.0));
        assert_eq!(fake.advance(&mut cycle, 30.0), TickResult::Moved);
        cycle.set_idle_only(true);
        assert_eq!(fake.advance(&mut cycle, 30.0), TickResult::Skipped);
    }

    #[test]
    fn option_changes_do_not_restart_countdown() {
        let fake = Fake::new();
        let mut cycle = started(&fake, CycleOptions::default());
        fake.advance(&mut cycle, 20.0);
        cycle.set_distance(3).unwrap();
        cycle.set_return_to_origin(false);
        cycle.set_idle_only(false);
        assert_eq!(cycle.remaining(), 10);
    }

    #[test]
    fn invalid_distance() {
        for value in [0, 21, -1] {
            assert!(validate_distance(value).is_err(), "{value}");
        }
        let fake = Fake::new();
        let mut cycle = started(&fake, CycleOptions::default());
        assert!(cycle.set_distance(0).is_err());
        assert_eq!(cycle.distance(), 8);
    }
}
