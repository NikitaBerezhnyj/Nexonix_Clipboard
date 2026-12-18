mod commands;
mod popup;
mod store;
mod watcher;

use std::fs;
use std::sync::{Arc, Mutex};

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};

use commands::{notify_changed, AppState};
use store::Store;
use watcher::WatcherState;

const HISTORY_LIMIT: usize = 50;

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::list_clips,
            commands::copy_clip,
            commands::toggle_pin,
            commands::delete_clip,
            commands::clear_history,
            commands::show_popup,
            commands::hide_popup,
        ])
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            fs::create_dir_all(&dir)?;
            let store = Arc::new(Mutex::new(Store::open(&dir.join("history.db"))?));
            let watcher_state = Arc::new(WatcherState::default());
            app.manage(AppState { store: store.clone(), watcher: watcher_state.clone() });

            let handle = app.handle().clone();
            let evict_store = store.clone();
            watcher::spawn(
                store,
                watcher_state.clone(),
                Box::new(move || {
                    if let Ok(store) = evict_store.lock() {
                        if let Err(e) = store.evict(HISTORY_LIMIT) {
                            eprintln!("evicting old clips failed: {e}");
                        }
                    }
                    notify_changed(&handle);
                }),
            );

            popup::init(app.handle());

            let show = MenuItem::with_id(app, "show", "Show history", true, None::<&str>)?;
            let pause = MenuItem::with_id(app, "pause", "Pause listening", true, None::<&str>)?;
            let clear = MenuItem::with_id(app, "clear", "Clear history", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &pause, &clear, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "show" => popup::show(app),
                    "pause" => {
                        let paused = !watcher_state.is_paused();
                        watcher_state.set_paused(paused);
                        let _ = pause.set_text(if paused { "Resume listening" } else { "Pause listening" });
                    }
                    "clear" => commands::clear_history_from_tray(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        popup::toggle(tray.app_handle());
                    }
                })
                .build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Nexonix Clipboard");
}
