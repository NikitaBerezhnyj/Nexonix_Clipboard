# Nexonix Clipboard

Tauri 2 clipboard-history app (like Win+V) for Linux and Windows. Lives in the tray, opens a popup with history on tray click or a global hotkey. Details: docs/SPEC.md, plan: docs/TODO.md, discoveries: docs/PROGRESS.md, terms: docs/GLOSSARY.md, decisions: docs/adr/.

## Commands
- Run: `cargo tauri dev` (run from the repo root; needs `cargo install tauri-cli --version "^2"`)
- Rust check: `cargo check --manifest-path src-tauri/Cargo.toml`
- Rust tests: `cargo test --manifest-path src-tauri/Cargo.toml`

## Layout
- `src-tauri/src/` — Rust backend: clipboard watcher, SQLite store, tray, hotkey, commands
- `src/` — static frontend (vanilla HTML/CSS/JS, no bundler, `window.__TAURI__` global)
- `assets/icon/` — icon sources; `src-tauri/icons/` is generated from them

## Conventions
- `main` is merged only by the user, or when the user asks. Work happens on `type/description` branches cut from `dev` and merged back into `dev`.
- The only developer machine is Windows. Linux code must compile behind `cfg` and must not break the Windows build; it cannot be verified here, so say so in PROGRESS.md.
- Clipboard history is private data: never log clip contents, never commit history files.
- Code and comments in English. UI strings in English. Default: no comments.
