use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::popup;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub hotkey: String,
    pub history_limit: usize,
    pub autostart: bool,
    pub paused: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { hotkey: "Ctrl+Alt+V".into(), history_limit: 50, autostart: false, paused: false }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(path, serde_json::to_string_pretty(self)?)
    }
}

pub struct SettingsState {
    path: PathBuf,
    current: Mutex<Settings>,
    hotkey_error: Mutex<Option<String>>,
}

#[derive(Serialize)]
pub struct SettingsView {
    #[serde(flatten)]
    pub settings: Settings,
    pub hotkey_error: Option<String>,
}

impl SettingsState {
    pub fn new(path: PathBuf) -> Self {
        let current = Settings::load(&path);
        Self { path, current: Mutex::new(current), hotkey_error: Mutex::new(None) }
    }

    pub fn get(&self) -> Settings {
        self.current.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn view(&self) -> SettingsView {
        let hotkey_error = self.hotkey_error.lock().ok().and_then(|e| e.clone());
        SettingsView { settings: self.get(), hotkey_error }
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> Settings {
        let mut guard = match self.current.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        change(&mut guard);
        if let Err(e) = guard.save(&self.path) {
            eprintln!("saving settings failed: {e}");
        }
        guard.clone()
    }

    fn set_hotkey_error(&self, error: Option<String>) {
        if let Ok(mut guard) = self.hotkey_error.lock() {
            *guard = error;
        }
    }
}

/// Replaces the registered hotkey. On failure the error is kept for the UI and no hotkey stays registered.
pub fn register_hotkey(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    let result = try_register(app, hotkey);
    if let Err(e) = &result {
        eprintln!("registering hotkey failed: {e}");
    }
    app.state::<SettingsState>().set_hotkey_error(result.clone().err());
    result
}

fn try_register(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    let shortcut: Shortcut = hotkey.parse().map_err(|e| format!("invalid hotkey '{hotkey}': {e}"))?;
    let shortcuts = app.global_shortcut();
    shortcuts.unregister_all().map_err(|e| e.to_string())?;
    shortcuts
        .on_shortcut(shortcut, |app, _, event| {
            if event.state == ShortcutState::Pressed {
                popup::toggle(app);
            }
        })
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nexonix-settings-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("settings.json")
    }

    #[test]
    fn defaults_when_file_missing() {
        let settings = Settings::load(&temp_path("missing"));
        assert_eq!(settings, Settings::default());
        assert_eq!(settings.hotkey, "Ctrl+Alt+V");
        assert_eq!(settings.history_limit, 50);
        assert!(!settings.autostart && !settings.paused);
    }

    #[test]
    fn defaults_when_file_invalid() {
        let path = temp_path("invalid");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "not json {").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
    }

    #[test]
    fn missing_fields_use_defaults() {
        let path = temp_path("partial");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"history_limit": 10}"#).unwrap();
        let settings = Settings::load(&path);
        assert_eq!(settings.history_limit, 10);
        assert_eq!(settings.hotkey, "Ctrl+Alt+V");
    }

    #[test]
    fn save_then_load_round_trips() {
        let path = temp_path("roundtrip");
        let settings = Settings { hotkey: "Ctrl+Shift+H".into(), history_limit: 7, autostart: true, paused: true };
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path), settings);
    }

    #[test]
    fn state_update_persists() {
        let path = temp_path("state");
        let state = SettingsState::new(path.clone());
        state.update(|s| s.paused = true);
        assert!(Settings::load(&path).paused);
    }
}
