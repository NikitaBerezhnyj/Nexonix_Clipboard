# Nexonix Clipboard

<p align="center">
  <img src="./src-tauri/icons/128x128.png" alt="Nexonix Clipboard icon" width="128">
</p>

A lightweight clipboard history manager, like Win+V, for Linux and Windows.

## Overview

Nexonix Clipboard lives in the system tray and remembers what you copy. Click the tray icon or press a global hotkey to open a popup with your history, search it, and put any entry back on the clipboard.

It watches the clipboard itself instead of hooking keystrokes, so copies made with the mouse, a context menu or a script are captured too. History is stored locally and never leaves your machine.

## Features

- History of text, images, files and HTML
- Popup opened from the tray icon or a global hotkey (default `Ctrl+Alt+V`, configurable)
- Search, pin and delete entries; keyboard-only navigation
- Copying an existing entry moves it to the top instead of duplicating it
- Pause listening and clear history from the tray menu
- Skips content that password managers mark as excluded from clipboard history (Windows)
- Configurable history size and launch at login

> Windows is the supported platform for now. Linux X11 is untested, and Wayland (GNOME) is not supported yet because the compositor restricts background clipboard access and global hotkeys.

## Technologies Used

- [Tauri 2](https://tauri.app/) with a Rust backend
- [clipboard-rs](https://crates.io/crates/clipboard-rs) for clipboard access and change notifications
- SQLite ([rusqlite](https://crates.io/crates/rusqlite)) for history storage
- Vanilla HTML, CSS and JavaScript for the UI

## Getting Started

To get started with Nexonix Clipboard, follow these steps:

1. Install [Rust](https://rustup.rs/) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your OS.
2. Install the Tauri CLI: `cargo install tauri-cli --version "^2"`
3. Clone the repository: `git clone https://github.com/NikitaBerezhnyj/Nexonix_Clipboard.git`
4. Enter the project folder: `cd Nexonix_Clipboard`
5. Run the app: `cargo tauri dev`

To build an installer, run `cargo tauri build`.

## Usage

Once the project is running, you can:

1. Copy anything as usual; it appears in the history.
2. Click the tray icon or press `Ctrl+Alt+V` to open the history popup.
3. Type to search, use the arrow keys to select, and press `Enter` (or click) to copy an entry back to the clipboard. `Esc` closes the popup.
4. Pin entries you want to keep, or delete them.
5. Use the tray menu to pause listening, clear history, open settings or quit.

## License & Community Guidelines

- [License](LICENSE) — project license.
- [Code of Conduct](CODE_OF_CONDUCT.md) — expected behavior for contributors.
- [Contributing Guide](CONTRIBUTING.md) — how to help the project.
- [Security Policy](SECURITY.md) — reporting security issues.
