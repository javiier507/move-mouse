//! Textos de la cuenta regresiva y del intervalo.

/// `mm:ss`, o `h:mm:ss` a partir de una hora.
pub fn format_countdown(seconds: u32) -> String {
    let (hours, rest) = (seconds / 3600, seconds % 3600);
    let (minutes, secs) = (rest / 60, rest % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes:02}:{secs:02}")
    }
}

/// Etiqueta corta del intervalo: "45 s", "1 min", "1 min 30 s", "1 h".
pub fn format_interval(seconds: u32) -> String {
    if seconds == 3600 {
        return "1 h".into();
    }
    match (seconds / 60, seconds % 60) {
        (0, secs) => format!("{secs} s"),
        (minutes, 0) => format!("{minutes} min"),
        (minutes, secs) => format!("{minutes} min {secs} s"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown() {
        assert_eq!(format_countdown(0), "00:00");
        assert_eq!(format_countdown(59), "00:59");
        assert_eq!(format_countdown(600), "10:00");
        assert_eq!(format_countdown(3599), "59:59");
        assert_eq!(format_countdown(3600), "1:00:00");
        assert_eq!(format_countdown(3661), "1:01:01");
    }

    #[test]
    fn interval_label() {
        assert_eq!(format_interval(1), "1 s");
        assert_eq!(format_interval(45), "45 s");
        assert_eq!(format_interval(60), "1 min");
        assert_eq!(format_interval(90), "1 min 30 s");
        assert_eq!(format_interval(120), "2 min");
        assert_eq!(format_interval(3599), "59 min 59 s");
        assert_eq!(format_interval(3600), "1 h");
    }
}
