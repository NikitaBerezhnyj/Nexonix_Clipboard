# Watch clipboard changes instead of hooking keys

Status: accepted

The old version hooked global key events (`rdev`) and read the clipboard 500 ms after Ctrl+C. That misses mouse and menu copies, races with the source app, needs X11 on Linux (no Wayland) and looks like a keylogger.

Decision: use clipboard change notifications (`clipboard-rs` watcher). On GNOME Wayland background clipboard access and global hotkeys are restricted by the compositor, so Wayland support is deferred until it can be tested on a real machine (candidates: `wlr-data-control` where available, a GNOME Shell extension, the xdg GlobalShortcuts portal). Windows is the first supported platform.
