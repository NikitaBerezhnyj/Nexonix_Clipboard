# Watch clipboard changes instead of hooking keys

Status: accepted; the Wayland part is superseded by 0002

The old version hooked global key events (`rdev`) and read the clipboard 500 ms after Ctrl+C. That misses mouse and menu copies, races with the source app, needs X11 on Linux (no Wayland) and looks like a keylogger.

Decision: use clipboard change notifications (`clipboard-rs` watcher). On GNOME Wayland background clipboard access and global hotkeys are restricted by the compositor; that part is decided in [0002](0002-gnome-shell-extension-on-wayland.md). Windows is the first supported platform.
