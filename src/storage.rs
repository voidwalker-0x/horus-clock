use crate::models::{sanitize_loaded_state, AppState};
use chrono::Local;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .filter(|p| !p.as_os_str().is_empty() && p.is_absolute())
        .or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .filter(|p| !p.as_os_str().is_empty() && p.is_absolute())
        })
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("Horus");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn state_file_path() -> PathBuf {
    data_dir().join("state.json")
}

pub fn log_event(level: &str, context: &str, message: &str) {
    let log_path = data_dir().join("horus.log");
    let ts = Local::now().format("%Y-%m-%dT%H:%M:%S%.3f");
    let safe_msg: String = message
        .chars()
        .map(|c| if c == '\r' || c == '\n' || c.is_control() { ' ' } else { c })
        .collect();
    let line = format!("[{ts}] [{level}] [{context}] {safe_msg}\n");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(log_path) {
        let _ = f.write_all(line.as_bytes());
    }
}

pub fn load_state_from_path_with_lang(path: &Path, default_lang: &str) -> (AppState, bool) {
    match fs::read_to_string(path) {
        Ok(raw) => match serde_json::from_str::<AppState>(&raw) {
            Ok(mut state) => {
                sanitize_loaded_state(&mut state);
                (state, false)
            }
            Err(err) => {
                log_event(
                    "WARN",
                    "storage::load_state_from_path",
                    &format!("invalid JSON at {}: {err}", path.display()),
                );
                (AppState::default_for_lang(default_lang), false)
            }
        },
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            (AppState::default_for_lang(default_lang), true)
        }
        Err(err) => {
            log_event(
                "WARN",
                "storage::load_state_from_path",
                &format!("failed to read {}: {err}", path.display()),
            );
            (AppState::default_for_lang(default_lang), false)
        }
    }
}

pub fn load_state_from_path(path: &Path) -> AppState {
    load_state_from_path_with_lang(path, "en").0
}

pub fn save_state_to_path(path: &Path, state: &AppState) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_name = format!(
        "{}.{}.{}.tmp",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("state.json"),
        std::process::id(),
        nanos
    );
    let tmp_path = path.with_file_name(tmp_name);
    let json = serde_json::to_string_pretty(state)?;
    {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        f.write_all(json.as_bytes())?;
    }
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp_path, path)?;
    Ok(())
}

pub fn load_state_with_default_lang(default_lang: &str) -> (AppState, bool) {
    load_state_from_path_with_lang(&state_file_path(), default_lang)
}

pub fn load_state() -> AppState {
    load_state_from_path(&state_file_path())
}

pub fn save_state(state: &AppState) -> anyhow::Result<()> {
    let p = state_file_path();
    if let Err(err) = save_state_to_path(&p, state) {
        log_event(
            "ERROR",
            "storage::save_state",
            &format!("failed to save {}: {err}", p.display()),
        );
        return Err(err);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_reloads_atomically() {
        let dir = std::env::temp_dir().join(format!("horus_test_storage_{}", std::process::id()));
        let path = dir.join("state.json");
        let _ = fs::remove_dir_all(&dir);

        let mut state = AppState::default();
        state.settings.alarm_volume = 55;
        state.settings.alarm_sound = "Eco".to_string();
        save_state_to_path(&path, &state).expect("save");

        let loaded = load_state_from_path(&path);
        assert_eq!(loaded.settings.alarm_volume, 55);
        assert_eq!(loaded.settings.alarm_sound, "echo");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn falls_back_gracefully_on_corrupted_json() {
        let dir = std::env::temp_dir().join(format!("horus_test_corrupt_{}", std::process::id()));
        let path = dir.join("state.json");
        let _ = fs::create_dir_all(&dir);
        fs::write(&path, "{ invalid json !!!").expect("write corrupt");

        let loaded = load_state_from_path(&path);
        assert_eq!(loaded, AppState::default());
        let _ = fs::remove_dir_all(&dir);
    }
}
