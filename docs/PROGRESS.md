# Progress notes

Facts for later sessions that the code does not show.

- Linux/Wayland/macOS code paths are unverified: the only dev machine is Windows.
- Local rustc 1.90 is older than the newest Tauri 2 crates (need 1.92). `src-tauri/Cargo.lock` was generated with `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback`; keep the lockfile, and use that variable if you must regenerate it, or update rustc.
- Watcher, store (`<app data dir>/history.db`) and commands are wired in `run()`; history limit is the const `HISTORY_LIMIT` (50) until the settings task. Tray/popup behaviour (click toggle, blur hide, cursor placement) is compiled but not run-tested; `list_clips` returns image PNGs as JSON byte arrays, so the UI task may want a lighter thumbnail path.
- Popup UI (`src/main.js`) is syntax-checked only, not run: the Tauri window was not launched in this session. The CSP forbids inline styles, so keep styling in `styles.css`. Image clips are still sent as JSON byte arrays and base64-encoded in JS. Extra shortcuts: Ctrl+P pins, Ctrl+Delete deletes the selected clip.
- Settings (`<app config dir>/settings.json`) and the global hotkey are compiled and unit-tested (load/save/defaults) but the hotkey toggle was not run-tested. `save_settings`/`get_settings` commands serve the settings view; `get_settings` returns `hotkey_error` (null when registered). `save_settings` toggles `tauri-plugin-autostart` and returns an error (shown in the UI) if the OS refuses.
- The settings view lives inside the popup window (gear button; tray "Settings" emits `open-settings`) and closes on window blur. It, the hotkey recorder and autostart are compiled but not run-tested.
