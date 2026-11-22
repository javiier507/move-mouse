//! Persistence of settings in the user's configuration directory.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::cycle::{
    DEFAULT_DISTANCE, DEFAULT_INTERVAL, InvalidValue, validate_distance, validate_interval,
};
use crate::logging;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub interval: u32,
    pub idle_only: bool,
    pub distance: u32,
    pub return_to_origin: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            interval: DEFAULT_INTERVAL,
            idle_only: true,
            distance: DEFAULT_DISTANCE,
            return_to_origin: true,
        }
    }
}

impl Settings {
    fn validate(&self) -> Result<(), InvalidValue> {
        validate_interval(self.interval.into())?;
        validate_distance(self.distance.into())?;
        Ok(())
    }

    /// Same format the Python version wrote (`json.dump` plus a trailing newline).
    fn to_json(self) -> String {
        format!(
            "{{\"interval\": {}, \"idle_only\": {}, \"distance\": {}, \"return_to_origin\": {}}}\n",
            self.interval, self.idle_only, self.distance, self.return_to_origin
        )
    }
}

#[derive(Debug)]
pub enum SaveError {
    Invalid(InvalidValue),
    Io(std::io::Error),
}

fn env_dir(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

#[allow(deprecated)] // `home_dir` is the right call on current Rust versions.
fn home() -> PathBuf {
    std::env::home_dir().unwrap_or_default()
}

pub fn config_path() -> PathBuf {
    let base = if cfg!(windows) {
        env_dir("APPDATA").unwrap_or_else(|| home().join("AppData").join("Roaming"))
    } else if cfg!(target_os = "macos") {
        home().join("Library").join("Application Support")
    } else {
        env_dir("XDG_CONFIG_HOME").unwrap_or_else(|| home().join(".config"))
    };
    base.join("move-mouse").join("settings.json")
}

/// Strict JSON integer: rejects `true`, `2.5`, `30.0`, and `"30"`.
fn json_int(value: &Value) -> Option<i64> {
    value.as_i64()
}

/// Each missing or invalid field takes its default without affecting the others.
pub fn load_settings(path: &Path) -> Settings {
    let mut settings = Settings::default();
    let Ok(text) = fs::read_to_string(path) else {
        return settings;
    };
    let Ok(Value::Object(data)) = serde_json::from_str::<Value>(&text) else {
        return settings;
    };
    if let Some(value) = data.get("interval").and_then(json_int)
        && let Ok(value) = validate_interval(value)
    {
        settings.interval = value;
    }
    if let Some(value) = data.get("distance").and_then(json_int)
        && let Ok(value) = validate_distance(value)
    {
        settings.distance = value;
    }
    if let Some(value) = data.get("idle_only").and_then(Value::as_bool) {
        settings.idle_only = value;
    }
    if let Some(value) = data.get("return_to_origin").and_then(Value::as_bool) {
        settings.return_to_origin = value;
    }
    settings
}

/// Atomic save: a temporary file is written in the same directory and then renamed.
pub fn save_settings(settings: &Settings, path: &Path) -> Result<(), SaveError> {
    settings.validate().map_err(SaveError::Invalid)?;
    let directory = path.parent().unwrap_or(Path::new("."));
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let temporary = directory.join(format!(".settings-{}-{nonce}.tmp", std::process::id()));
    let result = fs::create_dir_all(directory)
        .and_then(|()| {
            let mut file = fs::File::create(&temporary)?;
            file.write_all(settings.to_json().as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| fs::rename(&temporary, path));
    if let Err(error) = result {
        logging::warning(&format!(
            "Could not save settings to {}: {error}",
            path.display()
        ));
        if temporary.exists()
            && let Err(error) = fs::remove_file(&temporary)
        {
            logging::warning(&format!(
                "Could not remove temporary file {}: {error}",
                temporary.display()
            ));
        }
        return Err(SaveError::Io(error));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Private temporary directory, removed when the test ends.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let path =
                std::env::temp_dir().join(format!("move-mouse-test-{}-{name}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn settings_path(&self) -> PathBuf {
            self.0.join("move-mouse").join("settings.json")
        }

        fn write(&self, content: &str) -> PathBuf {
            let path = self.settings_path();
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, content).unwrap();
            path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn entries(directory: &Path) -> Vec<PathBuf> {
        let mut entries: Vec<_> = fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        entries.sort();
        entries
    }

    #[test]
    fn missing_file_returns_defaults() {
        let dir = TempDir::new("missing");
        assert_eq!(
            load_settings(&dir.settings_path()),
            Settings {
                interval: 30,
                idle_only: true,
                distance: 8,
                return_to_origin: true
            }
        );
    }

    #[test]
    fn roundtrip_and_atomic_replacement() {
        let dir = TempDir::new("roundtrip");
        let path = dir.settings_path();
        let custom = Settings {
            interval: 15,
            idle_only: false,
            distance: 20,
            return_to_origin: false,
        };
        save_settings(&custom, &path).unwrap();
        assert_eq!(load_settings(&path), custom);
        let other = Settings {
            interval: 3600,
            distance: 1,
            ..Settings::default()
        };
        save_settings(&other, &path).unwrap();
        assert_eq!(load_settings(&path), other);
        assert_eq!(entries(path.parent().unwrap()), std::slice::from_ref(&path));
    }

    #[test]
    fn file_format_matches_python_version() {
        let dir = TempDir::new("format");
        let path = dir.settings_path();
        save_settings(&Settings::default(), &path).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "{\"interval\": 30, \"idle_only\": true, \"distance\": 8, \"return_to_origin\": true}\n"
        );
    }

    #[test]
    fn previous_format_keeps_interval() {
        let dir = TempDir::new("previous");
        let path = dir.write(r#"{"interval": 45}"#);
        assert_eq!(
            load_settings(&path),
            Settings {
                interval: 45,
                ..Settings::default()
            }
        );
    }

    #[test]
    fn corrupt_configuration_returns_defaults() {
        let dir = TempDir::new("corrupt");
        for content in ["oops", "[]", "{}", "null", "42"] {
            let path = dir.write(content);
            assert_eq!(load_settings(&path), Settings::default(), "{content}");
        }
    }

    #[test]
    fn invalid_field_falls_back_without_losing_others() {
        let dir = TempDir::new("invalid-field");
        let valid = Settings {
            interval: 60,
            idle_only: false,
            distance: 12,
            return_to_origin: false,
        };
        let invalid: [(&str, &[&str]); 4] = [
            ("interval", &["0", "true", "\"30\"", "3601", "30.0"]),
            ("idle_only", &["1", "\"true\"", "null"]),
            ("distance", &["0", "21", "2.5", "true"]),
            ("return_to_origin", &["0", "\"false\"", "null"]),
        ];
        let defaults = Settings::default();
        for (field, values) in invalid {
            for value in values {
                let mut data = serde_json::json!({
                    "interval": 60, "idle_only": false, "distance": 12, "return_to_origin": false,
                });
                data[field] = serde_json::from_str(value).unwrap();
                let path = dir.write(&data.to_string());
                let mut expected = valid;
                match field {
                    "interval" => expected.interval = defaults.interval,
                    "idle_only" => expected.idle_only = defaults.idle_only,
                    "distance" => expected.distance = defaults.distance,
                    _ => expected.return_to_origin = defaults.return_to_origin,
                }
                assert_eq!(load_settings(&path), expected, "{field} = {value}");
            }
        }
    }

    #[test]
    fn saving_invalid_settings_fails_without_writing() {
        let dir = TempDir::new("save-invalid");
        let path = dir.settings_path();
        let result = save_settings(
            &Settings {
                distance: 0,
                ..Settings::default()
            },
            &path,
        );
        assert!(matches!(result, Err(SaveError::Invalid(_))));
        assert!(!path.exists());
    }

    #[test]
    fn write_error_cleans_up_temporary_file() {
        let dir = TempDir::new("write-error");
        let path = dir.settings_path();
        // A directory at the destination makes the rename fail.
        fs::create_dir_all(&path).unwrap();
        let result = save_settings(
            &Settings {
                interval: 20,
                ..Settings::default()
            },
            &path,
        );
        assert!(matches!(result, Err(SaveError::Io(_))));
        assert_eq!(entries(path.parent().unwrap()), std::slice::from_ref(&path));
    }
}
