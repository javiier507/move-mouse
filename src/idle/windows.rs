//! Idle time on Windows with `GetLastInputInfo`.

use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

use super::IdleMonitor;

pub fn monitor() -> IdleMonitor {
    Box::new(|| {
        let mut info = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        // SAFETY: `info` is a valid structure with `cbSize` initialized.
        if unsafe { GetLastInputInfo(&mut info) } == 0 {
            return None;
        }
        // Both counters are 32-bit and wrap at the same time, about every 49 days.
        let now = unsafe { GetTickCount() };
        Some(f64::from(now.wrapping_sub(info.dwTime)) / 1000.0)
    })
}
