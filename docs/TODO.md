# TODO

## refactor: tauri 2 foundation

- [x] chore: migrate the app to Tauri 2 and drop the template leftovers
  - Do: upgrade `src-tauri` to Tauri 2 (Cargo.toml, tauri.conf.json v2 format, capabilities file, `lib.rs` + thin `main.rs`). Remove `rdev`, `arboard`, `tauri-plugin-clipboard`, the Tauri 1 allowlist and `csp: null` (set a restrictive CSP). Identifier `com.nexonix.clipboard`, version `0.1.0`, productName `Nexonix Clipboard`. Keep a tray icon with a Quit item only. Replace `src/` with a blank popup page (title, empty list container) and delete the template assets/`greet` code. `git rm` the two stray `clipboard_history.json` files (`config/` and `src-tauri/`). Update the Run command in README to Tauri 2 CLI.
  - Done when: app starts with only a tray icon and a Quit item; no references to rdev, arboard or the old history path remain.
  - Check: `cargo check --manifest-path src-tauri/Cargo.toml`

## feat: clip store

- [x] feat: add SQLite clip store with pin, dedupe and eviction
  - Do: new module `store` using `rusqlite` (bundled). DB file in the Tauri app data dir. Clip kinds text/image/files/html (image as PNG BLOB, files as JSON path list, html with plain-text fallback). Operations: insert (dedupe by content hash moves existing clip to top and updates timestamp), list (pinned first, then newest), search by text, pin/unpin, delete, clear unpinned, evict unpinned beyond a limit. Store takes a path/connection so tests use an in-memory DB.
  - Done when: unit tests cover insert, dedupe, ordering, pin survives clear and eviction, search, eviction limit.
  - Check: `cargo test --manifest-path src-tauri/Cargo.toml store`

## feat: clipboard watcher

- [x] feat: record clipboard changes of all kinds with clipboard-rs
  - Do: new module `watcher`: a thread running the `clipboard-rs` change watcher; on change read, in order of preference, files, image, html, text; skip empty; skip images over 10 MB; store through `store`. Add a shared "own write" guard so a clip the app itself puts back is not re-recorded (it only moves to top). Add a shared pause flag. Never log clip contents. Handle errors by logging the error kind and continuing, no `unwrap` in the thread.
  - Done when: copying text, an image, files and HTML from other apps adds clips; copying with the mouse works; pausing stops recording.
  - Check: `cargo check --manifest-path src-tauri/Cargo.toml`

- [x] feat: skip clips flagged as excluded from history on Windows
  - Do: on Windows, before recording, check the registered clipboard formats `ExcludeClipboardContentFromMonitorProcessing` and `CanIncludeInClipboardHistory`/`CanUploadToCloudClipboard` (value 0) and skip the clip. Gate behind `cfg(windows)`; other platforms compile without it.
  - Done when: code compiles on Windows; a function `is_excluded()` has a doc line explaining which formats it checks.
  - Check: `cargo check --manifest-path src-tauri/Cargo.toml`

## feat: history popup

- [x] feat: add backend commands and popup window lifecycle
  - Do: Tauri commands `list_clips(query)`, `copy_clip(id)` (writes through clipboard-rs, sets the own-write guard, hides popup), `toggle_pin(id)`, `delete_clip(id)`, `clear_history`. Emit a `history-changed` event after any store change. Create the hidden undecorated always-on-top popup window at start (about 380x520, no taskbar entry, skip taskbar); show it centered near the cursor on a `show_popup` call, hide on blur. Tray left click toggles the popup; tray menu: Show history, Pause/Resume listening, Clear history, Quit (clean `app.exit(0)`).
  - Done when: tray click opens and closes the popup; commands are registered and capabilities allow them.
  - Check: `cargo check --manifest-path src-tauri/Cargo.toml`

- [x] feat: build the popup UI
  - Do: vanilla HTML/CSS/JS in `src/`. Use the icon palette from `assets/icon/icon.svg`, dark theme, system font. Search input focused on open, clip list with previews (text snippet 2 lines, image thumbnail via data URL, file names, html shown as its plain text), pin and delete buttons, empty state, ArrowUp/Down selection, Enter or click copies, Esc hides, live refresh on `history-changed`. Load the `impeccable` skill for the visual pass.
  - Done when: popup is usable by keyboard only and reflects new clips while open.

## feat: settings and hotkey

- [x] feat: add persisted settings and the global hotkey
  - Do: module `settings` (JSON in app config dir, serde defaults): `hotkey` (default `Ctrl+Alt+V`), `history_limit` (default 50), `autostart` (false), `paused` (false). Register the hotkey with `tauri-plugin-global-shortcut` at start and re-register on change; if registration fails (taken, or unsupported on Wayland) keep running and surface the error to the UI. Apply `history_limit` in store eviction and `paused` in the watcher. Unit test settings load/save/defaults.
  - Done when: hotkey toggles the popup; settings survive restart; invalid or missing file falls back to defaults.
  - Check: `cargo test --manifest-path src-tauri/Cargo.toml settings`

- [x] feat: add settings page and autostart
  - Do: settings view reachable from the tray menu and a gear in the popup: hotkey recorder (captures a key combo, shows registration error), history limit number input, launch at login toggle (`tauri-plugin-autostart`). Commands `get_settings` / `save_settings`.
  - Done when: changing the hotkey takes effect without restart; autostart toggle registers and unregisters.
  - Check: `cargo check --manifest-path src-tauri/Cargo.toml`

## style: Nexonix Theme look

The popup predates `Nexonix_Theme` and uses an older green-tinted palette. Do this group first: it needs no Linux and can be checked on Windows with `cargo tauri dev`. Load the `impeccable` skill and read `../PRODUCT.md` (principle 2, native first) and `../Nexonix_Theme/tokens.json` before starting.

- [x] style: switch the popup colours to the Nexonix Theme tokens
  - Do: add `src/tokens.css` with the `dark` and `light` sets of `../Nexonix_Theme/tokens.json` as CSS variables (dark in `:root`, light under `@media (prefers-color-scheme: light)`), loaded before `styles.css` in `index.html`. Replace the old palette in `styles.css`. Roles: `bg` window, `view` list area, `row` / `hover` / `surface` for rows, selected and pressed, `border` outlines, `text` and `muted` text, `accent` for text, focus ring, pin and selection marker, `accent-bg` with `on-accent` for filled controls (Save, switch on), `danger` for delete, `warning` only if something needs it. One comment at the top of `tokens.css`: values are copied from `tokens.json`, change both. No colour literals anywhere else.
  - Done when: `styles.css` has no hex or `oklch` colour; popup renders with the new neutrals (no green tint) and the green accent.
  - Check: `grep -nE "#[0-9a-fA-F]{3,8}\b|oklch" src/styles.css` prints nothing, and `cargo check --manifest-path src-tauri/Cargo.toml`

- [x] style: follow the system colour scheme
  - Do: `color-scheme: dark light`; check every control in light: icons (`currentColor`), image thumbnails, scrollbar, `kbd`, switch, selection, hotkey recorder, error text. Window border uses `border`. The CSP forbids inline styles, so everything stays in the CSS files.
  - Done when: switching Windows app mode (Settings, Personalization, Colors) flips the popup without a restart; `text` and `muted` keep at least 4.5:1 on `row`, `hover` and `surface` in both schemes (compute it with a throwaway script, do not commit it).
  - Check: `node --check src/main.js`; run `cargo tauri dev` and look at both modes

- [x] style: match libadwaita shapes and states
  - Do: make rows, entry, buttons, switch, focus ring and selection look like their libadwaita counterparts under the Nexonix theme: flat icon buttons, a filled accent button for Save (`accent-bg` / `on-accent`), a visible `accent` focus ring on every control, hover and pressed from `hover` / `surface`, radii in one scale, system font stack. Keep the layout and keyboard behaviour; do not add features or animation beyond what the theme needs.
  - Done when: popup and settings view look like one family with `Nexonix_Welcome`; every control is reachable and visible by keyboard.
  - Check: `node --check src/main.js`; compare with a screenshot of a libadwaita window in the VM if one is at hand

- [x] docs: note what is left over after the redesign
  - Do: in `docs/PROGRESS.md` record that `tokens.css` is a manual copy of `tokens.json` (a generator in `Nexonix_Theme/build.py` is worth it when a second web UI appears), that `Nexonix_Theme/README.md` still says the dark values come from this app (the other way round now), and that `assets/icon/icon.svg` and the tray icon still use the old green.
  - Done when: the three notes are in PROGRESS.md.

## feat: Wayland support through a GNOME Shell extension

Decision and reasons: `docs/adr/0002-gnome-shell-extension-on-wayland.md`. None of this can be run on the Windows dev machine: keep Linux code behind `cfg(target_os = "linux")` so the Windows build is unaffected, keep the pure logic (format conversion, backend choice) unit-testable on Windows, and say in PROGRESS.md what was not run in a real GNOME session. The `/factory` can only compile these tasks; the real check is the VM.

- [ ] refactor: choose the clipboard backend at start
  - Do: a small enum `Backend { Native, GnomeShell }` chosen once from `XDG_SESSION_TYPE=wayland` and `XDG_CURRENT_DESKTOP` containing `GNOME` (a pure function over those two strings, with tests). `watcher::spawn` and `commands::write_clipboard` branch on it; `Native` is today's `clipboard-rs` code unchanged. `GnomeShell` can be a stub that logs "bridge not ready" until the next task.
  - Done when: behaviour on Windows is unchanged and the choice function is tested for Windows, X11 GNOME and Wayland GNOME.
  - Check: `cargo test --manifest-path src-tauri/Cargo.toml backend`

- [ ] feat: add the D-Bus service the extension talks to
  - Do: with `zbus`, Linux only. Own the name `com.nexonix.Clipboard` at `/com/nexonix/Clipboard`. Methods: `Submit(formats: a{say})` (mime type to bytes), `Toggle()`. `Submit` converts the dict to a `Content` with the same preference order as `read_content` (files from `text/uri-list`, then `image/png`, `text/html` with `text/plain`, then `text/plain`), skips the clip when the app is paused, when an own write is expected (move it to top, as the watcher does), when it is over the 10 MB image limit, or when the formats include `x-kde-passwordManagerHint`. The conversion is a pure function with unit tests that run on Windows. Never log contents.
  - Done when: `busctl --user call com.nexonix.Clipboard /com/nexonix/Clipboard com.nexonix.Clipboard Submit 'a{say}' 1 text/plain 5 104 101 108 108 111` adds a clip in a Linux session (manual); the conversion tests pass.
  - Check: `cargo test --manifest-path src-tauri/Cargo.toml bridge` and `cargo check --manifest-path src-tauri/Cargo.toml`

- [ ] feat: GNOME Shell extension that records text
  - Do: `gnome-extension/nexonix-clipboard@nexonix/` with `metadata.json` (`shell-version: ["48"]`, uuid is provisional like the app id) and `extension.js` (ESM, `resource:///org/gnome/shell/extensions/extension.js`). On `Meta.Selection` `owner-changed` for the clipboard, read `text/plain;charset=utf-8` and call `Submit` on the app over the session bus. Do nothing when the app is not on the bus. No other formats yet.
  - Done when: after installing the extension and logging out and in, copying text in Text Editor adds a clip to the history (manual, in the VM).
  - Check: `node --check gnome-extension/nexonix-clipboard@nexonix/extension.js`; `journalctl -f -o cat /usr/bin/gnome-shell` shows no errors from the extension

- [ ] feat: record images, HTML and files, and write clips back
  - Do: extension reads `image/png`, `text/html` and `text/uri-list` next to text and sends them in one `Submit`. The extension exports `com.nexonix.ClipboardShell.SetClipboard(a{say})` and sets the selection with `Meta.SelectionSourceMemory`; on the `GnomeShell` backend `write_clipboard` calls it after `expect_own_write`.
  - Done when: copying an image from a GTK app and a file from Files records them, and choosing a clip in the popup pastes it into another app (manual, in the VM).
  - Check: `node --check` on the extension and `cargo check --manifest-path src-tauri/Cargo.toml`

- [ ] feat: global hotkey through the extension
  - Do: the extension registers the hotkey with `Main.wm.addKeybinding` (needs a GSettings schema shipped with the extension; verify how a system-installed extension gets its schema compiled) and calls `Toggle` on the app. On the `GnomeShell` backend `settings::register_hotkey` is replaced by a call to the extension's `SetHotkey(s)`, and the recorder in `main.js` produces GNOME accelerator syntax (`<Control><Alt>v`) there. A failure is shown in the settings view as it is today. Default stays `Ctrl+Alt+V`.
  - Done when: the hotkey opens and closes the popup while a native Wayland app has focus; changing it in settings works without a restart (manual, in the VM).
  - Check: `cargo test --manifest-path src-tauri/Cargo.toml settings`

- [ ] feat: panel indicator and popup placement in the extension
  - Do: a `PanelMenu.Button` with the app icon replaces the tray on this backend (same items: Show history, Pause or Resume, Clear history, Settings, Quit, each a call to the app; the app skips `TrayIconBuilder` on `GnomeShell`). On the window `map` signal of the popup (match its `wm_class`), move it near `global.get_pointer()`, clamped to the work area, then `make_above()` and activate it, replacing the `place_near_cursor` and `set_focus` calls on this backend.
  - Done when: the popup opens at the pointer on the right monitor with keyboard focus in the search box, and the indicator menu works (manual, in the VM).
  - Check: `node --check` on the extension and `cargo check --manifest-path src-tauri/Cargo.toml`

- [ ] chore: ship the extension in the deb
  - Do: in `tauri.conf.json` map `gnome-extension/nexonix-clipboard@nexonix` to `/usr/share/gnome-shell/extensions/nexonix-clipboard@nexonix` with `bundle.linux.deb.files`; depend on `gnome-shell`. Update the README install notes: log out and in once after the first install.
  - Done when: the built deb lists the extension files (`dpkg -c`).
  - Check: `cargo tauri build --bundles deb` on Linux; `dpkg -c` on the result

- [ ] docs: record what is verified
  - Do: in `docs/PROGRESS.md` note the VM test loop (`journalctl -f -o cat /usr/bin/gnome-shell`), the log-out requirement, and every item above that was not run in a real GNOME 48 session.
  - Done when: PROGRESS.md names each unverified item.

## Outside this repo (not for /factory)

- First, before the Wayland group: install the current deb in the VM and record `echo $XDG_SESSION_TYPE; gnome-shell --version`, tray, hotkey, a copy from Text Editor and the popup position. If the popup is blank in QEMU, try `WEBKIT_DISABLE_DMABUF_RENDERER=1` before blaming Wayland. Check the portal with `gdbus introspect --session --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop | grep -i global`. Copy inside the guest; host to VM paste is broken.
- `Nexonix_Theme/build.py` sets `enabled-extensions` to the User Themes extension only, and one gschema override wins per key. Enabling the clipboard extension by default needs one combined list there (or the app enabling itself with `gnome-extensions enable`). Decide when the extension works.
- `Nexonix_Theme/README.md`: the line "Dark values come from Nexonix Clipboard" is reversed after the redesign.
