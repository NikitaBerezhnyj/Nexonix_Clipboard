# Glossary

- **Clip**: one history entry: a kind, its content, a timestamp and a pinned flag.
- **Kind**: `text`, `image`, `files` or `html`.
- **History**: the ordered set of clips, newest first, pinned clips on top.
- **Pin**: keeps a clip on top and exempt from eviction and Clear.
- **Popup**: the window that shows history; opened from the tray or the hotkey.
- **Watcher**: the backend thread that reacts to clipboard change notifications and records clips.
- **Own write**: a clipboard write made by the app when the user picks a clip; the watcher must not record it again.
