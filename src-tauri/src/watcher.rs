use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use clipboard_rs::common::RustImage;
use clipboard_rs::{
    Clipboard, ClipboardContext, ClipboardHandler, ClipboardWatcher, ClipboardWatcherContext,
    ContentFormat,
};

use crate::store::{Content, Store};

const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;

#[derive(Default)]
pub struct WatcherState {
    paused: AtomicBool,
    own_write: Mutex<Option<i64>>,
}

impl WatcherState {
    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    /// Call right before the app writes clip `id` to the clipboard: the next change is not recorded, the clip only moves to the top.
    pub fn expect_own_write(&self, id: i64) {
        if let Ok(mut guard) = self.own_write.lock() {
            *guard = Some(id);
        }
    }

    pub fn take_own_write(&self) -> Option<i64> {
        self.own_write.lock().ok().and_then(|mut g| g.take())
    }
}

struct Handler {
    ctx: ClipboardContext,
    store: Arc<Mutex<Store>>,
    state: Arc<WatcherState>,
    on_change: Box<dyn Fn() + Send>,
}

fn read_content(ctx: &ClipboardContext) -> Result<Option<Content>, Box<dyn std::error::Error + Send + Sync>> {
    if ctx.has(ContentFormat::Files) {
        return Ok(Some(Content::Files { paths: ctx.get_files()? }));
    }
    if ctx.has(ContentFormat::Image) {
        let png = ctx.get_image()?.to_png()?;
        let png = png.get_bytes();
        if png.len() > MAX_IMAGE_BYTES {
            return Ok(None);
        }
        return Ok(Some(Content::Image { png: png.to_vec() }));
    }
    if ctx.has(ContentFormat::Html) {
        let html = ctx.get_html()?;
        let text = ctx.get_text().unwrap_or_default();
        return Ok(Some(Content::Html { html, text }));
    }
    if ctx.has(ContentFormat::Text) {
        return Ok(Some(Content::Text { text: ctx.get_text()? }));
    }
    Ok(None)
}

/// Windows only: true if the clipboard carries `ExcludeClipboardContentFromMonitorProcessing`, or a `CanIncludeInClipboardHistory` / `CanUploadToCloudClipboard` DWORD equal to 0.
#[cfg(windows)]
fn is_excluded() -> bool {
    use clipboard_win::{raw, Clipboard};

    let Ok(_clipboard) = Clipboard::new_attempts(10) else {
        return false;
    };
    let registered = |name| raw::register_format(name).map(|f| f.get());
    if registered("ExcludeClipboardContentFromMonitorProcessing").is_some_and(raw::is_format_avail) {
        return true;
    }
    ["CanIncludeInClipboardHistory", "CanUploadToCloudClipboard"]
        .into_iter()
        .filter_map(registered)
        .filter(|&format| raw::is_format_avail(format))
        .any(|format| {
            let mut data = Vec::new();
            raw::get_vec(format, &mut data).is_ok() && data.len() >= 4 && data[..4] == [0; 4]
        })
}

#[cfg(not(windows))]
fn is_excluded() -> bool {
    false
}

impl Handler {
    fn record(&self) {
        let stored = match self.state.take_own_write() {
            Some(id) => self.with_store(|store| store.touch(id)),
            None => {
                if self.state.is_paused() || is_excluded() {
                    return;
                }
                let content = match read_content(&self.ctx) {
                    Ok(Some(content)) => content,
                    Ok(None) => return,
                    Err(e) => {
                        eprintln!("watcher: reading clipboard failed: {e}");
                        return;
                    }
                };
                self.with_store(|store| store.insert(&content).map(|_| ()))
            }
        };
        if stored {
            (self.on_change)();
        }
    }

    /// The store lock is released before returning: `on_change` locks the store again.
    fn with_store(&self, op: impl FnOnce(&Store) -> rusqlite::Result<()>) -> bool {
        let Ok(store) = self.store.lock() else {
            eprintln!("watcher: store lock poisoned");
            return false;
        };
        match op(&store) {
            Ok(()) => true,
            Err(e) => {
                eprintln!("watcher: updating history failed: {e}");
                false
            }
        }
    }
}

impl ClipboardHandler for Handler {
    fn on_clipboard_change(&mut self) {
        self.record();
    }
}

pub fn spawn(store: Arc<Mutex<Store>>, state: Arc<WatcherState>, on_change: Box<dyn Fn() + Send>) {
    thread::spawn(move || {
        let ctx = match ClipboardContext::new() {
            Ok(ctx) => ctx,
            Err(e) => return eprintln!("watcher: clipboard unavailable: {e}"),
        };
        let mut watcher = match ClipboardWatcherContext::new() {
            Ok(w) => w,
            Err(e) => return eprintln!("watcher: change watcher unavailable: {e}"),
        };
        watcher.add_handler(Handler { ctx, store, state, on_change });
        watcher.start_watch();
    });
}
