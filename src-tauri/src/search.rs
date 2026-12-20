//! Recursive search (by name with wildcards, optionally by content), streamed to the UI.

use crate::fsops::{make_entry, normalize, Entry};
use crate::jobs::Jobs;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SearchOpts {
    pub query: String,
    pub content: bool,
    pub hidden: bool,
    pub case_sensitive: bool,
    pub max_results: Option<usize>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Batch {
    id: u64,
    entries: Vec<Entry>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SearchDone {
    id: u64,
    count: usize,
    scanned: u64,
    cancelled: bool,
}

/// Glob matcher supporting `*` and `?`.
fn glob(p: &[char], s: &[char]) -> bool {
    let (mut pi, mut si) = (0usize, 0usize);
    let (mut star, mut mark) = (usize::MAX, 0usize);
    while si < s.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == s[si]) {
            pi += 1;
            si += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = pi;
            mark = si;
            pi += 1;
        } else if star != usize::MAX {
            pi = star + 1;
            mark += 1;
            si = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

pub fn start(app: AppHandle, root: String, opts: SearchOpts) -> u64 {
    let jobs = app.state::<Jobs>();
    let (id, cancel) = jobs.register();
    std::thread::spawn(move || {
        let norm = |s: &str| if opts.case_sensitive { s.to_string() } else { s.to_lowercase() };
        let q = norm(opts.query.trim());
        let is_glob = q.contains('*') || q.contains('?');
        let pat: Vec<char> = q.chars().collect();
        let max = opts.max_results.unwrap_or(5000);
        let mut batch = vec![];
        let mut count = 0usize;
        let mut scanned = 0u64;
        let mut last = Instant::now();
        let hidden = opts.hidden;
        let walker = walkdir::WalkDir::new(normalize(&root))
            .min_depth(1)
            .into_iter()
            .filter_entry(move |e| hidden || !e.file_name().to_string_lossy().starts_with('.'));
        for e in walker.flatten() {
            if cancel.load(Ordering::Relaxed) || count >= max {
                break;
            }
            scanned += 1;
            let name = norm(&e.file_name().to_string_lossy());
            let mut hit = if q.is_empty() {
                false
            } else if is_glob {
                glob(&pat, &name.chars().collect::<Vec<_>>())
            } else {
                name.contains(&q)
            };
            if !hit && opts.content && !q.is_empty() && e.file_type().is_file() {
                if let Ok(m) = e.metadata() {
                    if m.len() <= 8 * 1024 * 1024 {
                        if let Ok(mut f) = std::fs::File::open(e.path()) {
                            let mut buf = Vec::new();
                            if f.read_to_end(&mut buf).is_ok() && !buf.iter().take(8192).any(|b| *b == 0) {
                                hit = norm(&String::from_utf8_lossy(&buf)).contains(&q);
                            }
                        }
                    }
                }
            }
            if hit {
                if let Some(en) = make_entry(e.path()) {
                    batch.push(en);
                    count += 1;
                }
            }
            if !batch.is_empty() && (batch.len() >= 200 || last.elapsed() > Duration::from_millis(150)) {
                let _ = app.emit("search-results", Batch { id, entries: std::mem::take(&mut batch) });
                last = Instant::now();
            }
        }
        if !batch.is_empty() {
            let _ = app.emit("search-results", Batch { id, entries: batch });
        }
        let _ = app.emit(
            "search-done",
            SearchDone { id, count, scanned, cancelled: cancel.load(Ordering::Relaxed) },
        );
        app.state::<Jobs>().finish(id);
    });
    id
}

#[cfg(test)]
mod tests {
    use super::glob;
    fn g(p: &str, s: &str) -> bool {
        glob(&p.chars().collect::<Vec<_>>(), &s.chars().collect::<Vec<_>>())
    }
    #[test]
    fn globbing() {
        assert!(g("*.rs", "main.rs"));
        assert!(g("ma?n.*", "main.rs"));
        assert!(!g("*.rs", "main.rsx"));
        assert!(g("*a*b*", "xxaxxbxx"));
    }
}
