# Nexonix Clipboard

## Goal
A clipboard history manager for Linux (main target) that works like Windows Win+V, also usable on Windows. Finished for this round = a rewritten Tauri 2 app on Windows with a history popup, tray, global hotkey, four content kinds, settings and basic privacy. Linux/Wayland work comes later when the author can test it.

## Features
- History of clips of four kinds: text, image, file list, HTML (with plain-text fallback). Newest first.
- Clipboard is observed through change notifications, not by hooking keys, so copying by mouse, menu, Ctrl+X and scripts is captured. Empty content is ignored. The app's own writes are not re-recorded.
- Copying something already in history moves that clip to the top instead of duplicating it.
- Pinned clips stay above others and are never evicted or cleared by "Clear". Unpinned history is capped (default 50, configurable).
- Popup window: opens on tray icon left click and on a global hotkey (default `Ctrl+Alt+V`, configurable in settings). Search box focused on open, clip list with previews (text snippet, image thumbnail, file names), click or Enter copies the clip back to the clipboard and hides the popup, Esc and loss of focus hide it, pin and delete buttons per clip.
- Tray menu: Show history, Pause/Resume listening, Clear history, Settings, Quit. Quit exits cleanly.
- Settings (persisted JSON in the app config dir): hotkey, history limit, launch at login, pause state.
- Privacy: on Windows, content flagged as excluded from clipboard history (password managers) is not recorded. Image clips above 10 MB are skipped.
- Data lives in the OS app data dir (SQLite). Nothing is stored in the repo.

## Out of scope
- Auto-pasting into the focused window (only copy back to clipboard).
- Cloud sync, encryption of the database, per-app ignore lists.
- Linux Wayland capture and hotkey, macOS. See docs/adr/0001-clipboard-watching.md.
- Mobile.

## Technical decisions
- Tauri 2, Rust backend, vanilla JS frontend served from `src/` (no bundler: the UI is a single small popup and a settings page).
- `clipboard-rs` for reading/writing all kinds and the change watcher (Windows, macOS, X11). `arboard` and `rdev` are removed.
- `rusqlite` with the `bundled` feature for history; images stored as PNG BLOBs.
- `tauri-plugin-global-shortcut`, `tauri-plugin-autostart`.
- Popup is a hidden, undecorated, always-on-top window created at start and shown/hidden, not recreated.

## Current state
The old version (Tauri 1) is a tray-only app: it listens to Ctrl+C with `rdev`, reads the text clipboard 500 ms later and keeps 5 text entries in `../config/clipboard_history.json` (relative path, broken outside `cargo tauri dev`). The frontend is the unmodified Tauri template and calls a non-existent `greet` command. Two stray history JSON files with unrelated content are committed. The old build was not verified in this session.
