use std::sync::{Arc, Mutex, MutexGuard};

use clipboard_rs::common::RustImage;
use clipboard_rs::{Clipboard, ClipboardContent, ClipboardContext, RustImageData};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::popup;
use crate::settings::{self, Settings, SettingsState, SettingsView};
use crate::store::{Clip, Content, Store};
use crate::watcher::WatcherState;

pub struct AppState {
    pub store: Arc<Mutex<Store>>,
    pub watcher: Arc<WatcherState>,
}

impl AppState {
    fn store(&self) -> Result<MutexGuard<'_, Store>, String> {
        self.store.lock().map_err(|_| "store lock poisoned".to_string())
    }
}

pub fn notify_changed(app: &AppHandle) {
    if let Err(e) = app.emit("history-changed", ()) {
        eprintln!("emitting history-changed failed: {e}");
    }
}

fn write_clipboard(content: &Content) -> Result<(), String> {
    let ctx = ClipboardContext::new().map_err(|e| e.to_string())?;
    match content {
        Content::Text { text } => ctx.set_text(text.clone()),
        Content::Html { html, text } => ctx.set(vec![
            ClipboardContent::Html(html.clone()),
            ClipboardContent::Text(text.clone()),
        ]),
        Content::Files { paths } => ctx.set_files(paths.clone()),
        Content::Image { png } => {
            let image = RustImageData::from_bytes(png).map_err(|e| e.to_string())?;
            ctx.set_image(image)
        }
    }
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_clips(state: State<AppState>, query: Option<String>) -> Result<Vec<Clip>, String> {
    let store = state.store()?;
    match query.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
        Some(q) => store.search(q),
        None => store.list(),
    }
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn copy_clip(app: AppHandle, state: State<AppState>, id: i64) -> Result<(), String> {
    let clip = state.store()?.get(id).map_err(|e| e.to_string())?.ok_or("clip not found")?;
    state.watcher.expect_own_write(id);
    if let Err(e) = write_clipboard(&clip.content) {
        state.watcher.take_own_write();
        return Err(e);
    }
    popup::hide(&app);
    Ok(())
}

#[tauri::command]
pub fn toggle_pin(app: AppHandle, state: State<AppState>, id: i64) -> Result<(), String> {
    {
        let store = state.store()?;
        let clip = store.get(id).map_err(|e| e.to_string())?.ok_or("clip not found")?;
        store.set_pinned(id, !clip.pinned).map_err(|e| e.to_string())?;
    }
    notify_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn delete_clip(app: AppHandle, state: State<AppState>, id: i64) -> Result<(), String> {
    state.store()?.delete(id).map_err(|e| e.to_string())?;
    notify_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn clear_history(app: AppHandle, state: State<AppState>) -> Result<(), String> {
    state.store()?.clear_unpinned().map_err(|e| e.to_string())?;
    notify_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn show_popup(app: AppHandle) {
    popup::show(&app);
}

#[tauri::command]
pub fn hide_popup(app: AppHandle) {
    popup::hide(&app);
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> SettingsView {
    app.state::<SettingsState>().view()
}

#[tauri::command]
pub fn save_settings(app: AppHandle, state: State<AppState>, mut settings: Settings) -> Result<SettingsView, String> {
    settings.history_limit = settings.history_limit.max(1);
    let stored = app.state::<SettingsState>();
    let previous = stored.get();

    let autolaunch = app.autolaunch();
    if autolaunch.is_enabled().unwrap_or(false) != settings.autostart {
        let result = if settings.autostart { autolaunch.enable() } else { autolaunch.disable() };
        result.map_err(|e| format!("launch at login: {e}"))?;
    }

    stored.update(|s| *s = settings.clone());
    state.watcher.set_paused(settings.paused);
    if stored.view().hotkey_error.is_some() || previous.hotkey != settings.hotkey {
        let _ = settings::register_hotkey(&app, &settings.hotkey);
    }
    if settings.history_limit < previous.history_limit {
        state.store()?.evict(settings.history_limit).map_err(|e| e.to_string())?;
        notify_changed(&app);
    }
    Ok(stored.view())
}

pub fn clear_history_from_tray(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Err(e) = clear_history(app.clone(), state) {
        eprintln!("clearing history failed: {e}");
    }
}
