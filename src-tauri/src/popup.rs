use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, PhysicalPosition, WebviewWindow, WindowEvent};

pub const LABEL: &str = "popup";

// A tray click first blurs (hides) the popup, then toggles; without this the click would reopen it.
const REOPEN_GUARD: Duration = Duration::from_millis(250);

#[derive(Default)]
struct HiddenAt(Mutex<Option<Instant>>);

fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

pub fn init(app: &AppHandle) {
    app.manage(HiddenAt::default());
    let Some(window) = window(app) else { return };
    let handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::Focused(false) = event {
            hide(&handle);
        }
    });
}

pub fn hide(app: &AppHandle) {
    let Some(window) = window(app) else { return };
    if window.is_visible().unwrap_or(false) {
        if let Ok(mut at) = app.state::<HiddenAt>().0.lock() {
            *at = Some(Instant::now());
        }
        let _ = window.hide();
    }
}

pub fn show(app: &AppHandle) {
    let Some(window) = window(app) else { return };
    place_near_cursor(app, &window);
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn toggle(app: &AppHandle) {
    let Some(window) = window(app) else { return };
    if window.is_visible().unwrap_or(false) {
        hide(app);
        return;
    }
    let just_hidden = app
        .state::<HiddenAt>()
        .0
        .lock()
        .ok()
        .and_then(|at| *at)
        .is_some_and(|at| at.elapsed() < REOPEN_GUARD);
    if !just_hidden {
        show(app);
    }
}

fn place_near_cursor(app: &AppHandle, window: &WebviewWindow) {
    let (Ok(cursor), Ok(size)) = (app.cursor_position(), window.outer_size()) else {
        return;
    };
    let mut x = cursor.x as i32 - size.width as i32 / 2;
    let mut y = cursor.y as i32 - size.height as i32 / 2;
    if let Ok(Some(monitor)) = app.monitor_from_point(cursor.x, cursor.y) {
        let area = monitor.work_area();
        x = x.clamp(area.position.x, (area.position.x + area.size.width as i32 - size.width as i32).max(area.position.x));
        y = y.clamp(area.position.y, (area.position.y + area.size.height as i32 - size.height as i32).max(area.position.y));
    }
    let _ = window.set_position(PhysicalPosition::new(x, y));
}
