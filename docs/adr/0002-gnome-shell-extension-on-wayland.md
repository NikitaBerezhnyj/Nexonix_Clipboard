# GNOME Shell extension as the Wayland half

Status: accepted. Not yet verified on a running GNOME session.

Supersedes the Wayland part of [0001](0001-clipboard-watching.md).

On GNOME Wayland the app cannot do four things by itself:

- **Background clipboard watching.** Mutter sends selection events only to the focused client and does not implement `wlr-data-control` or `ext-data-control`. `clipboard-rs` is X11-only (`x11rb`), so it sees only XWayland apps.
- **Global hotkey.** `tauri-plugin-global-shortcut` grabs keys through X11. The GlobalShortcuts portal reached GNOME in 49; Debian 13 ships 48.
- **Popup placement and always-on-top.** Wayland clients cannot set their own position or stay on top; `set_position`, `always_on_top` and `cursor_position` do nothing useful.
- **Tray.** Stock GNOME has no status area.

None of these depends on the toolkit, so a GTK4 rewrite would hit the same limits. The shell itself can do all four.

Decision:
- Ship a small GNOME Shell extension (JS, `shell-version` 48) with the app deb. It watches the selection, registers the hotkey, shows a panel indicator and, when the popup window is mapped, moves it to the pointer, raises and activates it.
- The Tauri app stays the owner of the store, settings and UI. Extension and app talk over the session bus: the extension calls `Submit` and `Toggle` on `com.nexonix.Clipboard`; the app calls `SetClipboard` and `SetHotkey` on the extension.
- The clipboard source is chosen at start: `clipboard-rs` on Windows and X11, the bridge when `XDG_SESSION_TYPE=wayland` and the desktop is GNOME. No shared `core` crate and no GTK frontend; add them only if a second frontend is ever wanted.

Consequences:
- JS that cannot be tested on the Windows dev machine; test loop is the VM and `journalctl -f -o cat /usr/bin/gnome-shell`.
- Wayland shells do not reload extensions: first install needs a log out and in.
- Tied to the shell version in `metadata.json`; each new GNOME release needs a check.
- Revisit if Mutter gains `ext-data-control`, or on GNOME 49+ where the GlobalShortcuts portal could replace the extension's hotkey.
