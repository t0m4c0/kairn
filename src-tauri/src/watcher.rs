//! Watches the folders currently displayed and notifies the UI of changes.

use notify::RecursiveMode;
use notify_debouncer_mini::{new_debouncer, DebounceEventResult, Debouncer};
use parking_lot::Mutex;
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Default)]
pub struct Watcher {
    inner: Mutex<Option<(Debouncer<notify::RecommendedWatcher>, HashSet<PathBuf>)>>,
}

impl Watcher {
    pub fn set(&self, app: &AppHandle, dirs: Vec<String>) {
        let mut g = self.inner.lock();
        if g.is_none() {
            let app = app.clone();
            let deb = new_debouncer(Duration::from_millis(350), move |res: DebounceEventResult| {
                if let Ok(events) = res {
                    let mut dirs: HashSet<String> = HashSet::new();
                    for e in events {
                        if let Some(p) = e.path.parent() {
                            dirs.insert(p.to_string_lossy().to_string());
                        }
                        dirs.insert(e.path.to_string_lossy().to_string());
                    }
                    let _ = app.emit("fs-changed", dirs.into_iter().collect::<Vec<_>>());
                }
            });
            match deb {
                Ok(d) => *g = Some((d, HashSet::new())),
                Err(_) => return,
            }
        }
        let (deb, watched) = g.as_mut().unwrap();
        let want: HashSet<PathBuf> = dirs.into_iter().map(PathBuf::from).filter(|p| p.is_dir()).collect();
        for old in watched.difference(&want).cloned().collect::<Vec<_>>() {
            let _ = deb.watcher().unwatch(&old);
            watched.remove(&old);
        }
        for new in want.difference(&watched.clone()).cloned().collect::<Vec<_>>() {
            if deb.watcher().watch(&new, RecursiveMode::NonRecursive).is_ok() {
                watched.insert(new);
            }
        }
    }
}
