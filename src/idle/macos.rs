//! Idle time on macOS with CoreGraphics.

use super::IdleMonitor;

const COMBINED_SESSION_STATE: i32 = 0;
const ANY_INPUT_EVENT: u32 = u32::MAX;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(state: i32, event_type: u32) -> f64;
}

pub fn monitor() -> IdleMonitor {
    Box::new(|| {
        // SAFETY: pure CoreGraphics function with no pointers.
        Some(unsafe {
            CGEventSourceSecondsSinceLastEventType(COMBINED_SESSION_STATE, ANY_INPUT_EVENT)
        })
    })
}
