# TODO

## refactor: tauri 2 foundation

- [ ] chore: migrate the app to Tauri 2 and drop the template leftovers
  - Do: upgrade `src-tauri` to Tauri 2 (Cargo.toml, tauri.conf.json v2 format, capabilities file, `lib.rs` + thin `main.rs`). Remove `rdev`, `arboard`, `tauri-plugin-clipboard`, the Tauri 1 allowlist and `csp: null` (set a restrictive CSP). Identifier `com.nexonix.clipboard`, version `0.1.0`, productName `Nexonix Clipboard`. Keep a tray icon with a Quit item only. Replace `src/` with a blank popup page (title, empty list container) and delete the template assets/`greet` code. `git rm` the two stray `clipboard_history.json` files (`config/` and `src-tauri/`). Update the Run command in README to Tauri 2 CLI.
  - Done when: app starts with only a tray icon and a Quit item; no references to rdev, arboard or the old history path remain.
  - Check: `cargo check --manifest-path src-tauri/Cargo.toml`

## feat: clip store

- [ ] feat: add SQLite clip store with pin, dedupe and eviction
  - Do: new module `store` using `rusqlite` (bundled). DB file in the Tauri app data dir. Clip kinds text/image/files/html (image as PNG BLOB, files as JSON path list, html with plain-text fallback). Operations: insert (dedupe by content hash moves existing clip to top and updates timestamp), list (pinned first, then newest), search by text, pin/unpin, delete, clear unpinned, evict unpinned beyond a limit. Store takes a path/connection so tests use an in-memory DB.
  - Done when: unit tests cover insert, dedupe, ordering, pin survives clear and eviction, search, eviction limit.
  - Check: `cargo test --manifest-path src-tauri/Cargo.toml store`

## feat: clipboard watcher

- [ ] feat: record clipboard changes of all kinds with clipboard-rs
  - Do: new module `watcher`: a thread running the `clipboard-rs` change watcher; on change read, in order of preference, files, image, html, text; skip empty; skip images over 10 MB; store through `store`. Add a shared "own write" guard so a clip the app itself puts back is not re-recorded (it only moves to top). Add a shared pause flag. Never log clip contents. Handle errors by logging the error kind and continuing, no `unwrap` in the thread.
  - Done when: copying text, an image, files and HTML from other apps adds clips; copying with the mouse works; pausing stops recording.
  - Check: `cargo check --manifest-path src-tauri/Cargo.toml`

- [ ] feat: skip clips flagged as excluded from history on Windows
  - Do: on Windows, before recording, check the registered clipboard formats `ExcludeClipboardContentFromMonitorProcessing` and `CanIncludeInClipboardHistory`/`CanUploadToCloudClipboard` (value 0) and skip the clip. Gate behind `cfg(windows)`; other platforms compile without it.
  - Done when: code compiles on Windows; a function `is_excluded()` has a doc line explaining which formats it checks.
  - Check: `cargo check --manifest-path src-tauri/Cargo.toml`

## feat: history popup

- [ ] feat: add backend commands and popup window lifecycle
  - Do: Tauri commands `list_clips(query)`, `copy_clip(id)` (writes through clipboard-rs, sets the own-write guard, hides popup), `toggle_pin(id)`, `delete_clip(id)`, `clear_history`. Emit a `history-changed` event after any store change. Create the hidden undecorated always-on-top popup window at start (about 380x520, no taskbar entry, skip taskbar); show it centered near the cursor on a `show_popup` call, hide on blur. Tray left click toggles the popup; tray menu: Show history, Pause/Resume listening, Clear history, Quit (clean `app.exit(0)`).
  - Done when: tray click opens and closes the popup; commands are registered and capabilities allow them.
  - Check: `cargo check --manifest-path src-tauri/Cargo.toml`

- [ ] feat: build the popup UI
  - Do: vanilla HTML/CSS/JS in `src/`. Use the icon palette from `assets/icon/icon.svg`, dark theme, system font. Search input focused on open, clip list with previews (text snippet 2 lines, image thumbnail via data URL, file names, html shown as its plain text), pin and delete buttons, empty state, ArrowUp/Down selection, Enter or click copies, Esc hides, live refresh on `history-changed`. Load the `impeccable` skill for the visual pass.
  - Done when: popup is usable by keyboard only and reflects new clips while open.

## feat: settings and hotkey

- [ ] feat: add persisted settings and the global hotkey
  - Do: module `settings` (JSON in app config dir, serde defaults): `hotkey` (default `Ctrl+Alt+V`), `history_limit` (default 50), `autostart` (false), `paused` (false). Register the hotkey with `tauri-plugin-global-shortcut` at start and re-register on change; if registration fails (taken, or unsupported on Wayland) keep running and surface the error to the UI. Apply `history_limit` in store eviction and `paused` in the watcher. Unit test settings load/save/defaults.
  - Done when: hotkey toggles the popup; settings survive restart; invalid or missing file falls back to defaults.
  - Check: `cargo test --manifest-path src-tauri/Cargo.toml settings`

- [ ] feat: add settings page and autostart
  - Do: settings view reachable from the tray menu and a gear in the popup: hotkey recorder (captures a key combo, shows registration error), history limit number input, launch at login toggle (`tauri-plugin-autostart`). Commands `get_settings` / `save_settings`.
  - Done when: changing the hotkey takes effect without restart; autostart toggle registers and unregisters.
  - Check: `cargo check --manifest-path src-tauri/Cargo.toml`

## docs: documentation

- [ ] docs: rewrite README for the new app
  - Do: keep the Ukrainian and English sections with the existing structure. Describe features, hotkey, install and run with Tauri 2, platform support table (Windows supported; Linux X11 untested; Wayland not yet), privacy note, and the link to the icon. Remove claims about "5 entries" and Ctrl+C listening.
  - Done when: README matches docs/SPEC.md.
