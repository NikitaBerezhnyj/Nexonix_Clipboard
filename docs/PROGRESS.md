# Progress notes

Facts for later sessions that the code does not show.

- Linux/Wayland/macOS code paths are unverified: the only dev machine is Windows.
- Local rustc 1.90 is older than the newest Tauri 2 crates (need 1.92). `src-tauri/Cargo.lock` was generated with `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback`; keep the lockfile, and use that variable if you must regenerate it, or update rustc.
- Watcher, store (`<app data dir>/history.db`) and commands are wired in `run()`; history limit is the const `HISTORY_LIMIT` (50) until the settings task. Tray/popup behaviour (click toggle, blur hide, cursor placement) is compiled but not run-tested; `list_clips` returns image PNGs as JSON byte arrays, so the UI task may want a lighter thumbnail path.
- Popup UI (`src/main.js`) is syntax-checked only, not run: the Tauri window was not launched in this session. The CSP forbids inline styles, so keep styling in `styles.css`. Image clips are still sent as JSON byte arrays and base64-encoded in JS. Extra shortcuts: Ctrl+P pins, Ctrl+Delete deletes the selected clip.
