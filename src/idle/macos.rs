//! Inactividad en macOS con CoreGraphics.

use super::IdleMonitor;

const COMBINED_SESSION_STATE: i32 = 0;
const ANY_INPUT_EVENT: u32 = u32::MAX;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(state: i32, event_type: u32) -> f64;
}

pub fn monitor() -> IdleMonitor {
    Box::new(|| {
        // SAFETY: función pura de CoreGraphics sin punteros.
        Some(unsafe { CGEventSourceSecondsSinceLastEventType(COMBINED_SESSION_STATE, ANY_INPUT_EVENT) })
    })
}
