//! Inactividad en Windows con `GetLastInputInfo`.

use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

use super::IdleMonitor;

pub fn monitor() -> IdleMonitor {
    Box::new(|| {
        let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        // SAFETY: `info` es una estructura válida con `cbSize` inicializado.
        if unsafe { GetLastInputInfo(&mut info) } == 0 {
            return None;
        }
        // Ambos contadores son de 32 bits y se desbordan a la vez cada ~49 días.
        let now = unsafe { GetTickCount() };
        Some(f64::from(now.wrapping_sub(info.dwTime)) / 1000.0)
    })
}
