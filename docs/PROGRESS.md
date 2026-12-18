# Progress notes

Facts for later sessions that the code does not show.

- Linux/Wayland/macOS code paths are unverified: the only dev machine is Windows.
- Local rustc 1.90 is older than the newest Tauri 2 crates (need 1.92). `src-tauri/Cargo.lock` was generated with `CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback`; keep the lockfile, and use that variable if you must regenerate it, or update rustc.
- The popup window is declared hidden in tauri.conf.json; tray shows only Quit until the popup task wires showing it.
