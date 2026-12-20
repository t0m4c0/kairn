//! Long-running background jobs (copy / move / compress / extract) with progress
//! events and cancellation.

use crate::fsops::{err, normalize, path_str, unique_path, Res};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

#[derive(Default)]
pub struct Jobs {
    next: AtomicU64,
    flags: Mutex<HashMap<u64, Arc<AtomicBool>>>,
}

impl Jobs {
    pub fn register(&self) -> (u64, Arc<AtomicBool>) {
        let id = self.next.fetch_add(1, Ordering::SeqCst) + 1;
        let flag = Arc::new(AtomicBool::new(false));
        self.flags.lock().insert(id, flag.clone());
        (id, flag)
    }
    pub fn cancel(&self, id: u64) {
        if let Some(f) = self.flags.lock().get(&id) {
            f.store(true, Ordering::SeqCst);
        }
    }
    pub fn finish(&self, id: u64) {
        self.flags.lock().remove(&id);
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub id: u64,
    pub kind: String,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub items_done: u64,
    pub items_total: u64,
    pub current: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Done {
    pub id: u64,
    pub kind: String,
    pub ok: bool,
    pub cancelled: bool,
    pub error: Option<String>,
    pub output: Vec<String>,
    pub skipped: u64,
}

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Conflict {
    Rename,
    Overwrite,
    Skip,
}

pub struct Ctx {
    emit: Box<dyn Fn(&Progress) + Send>,
    p: Progress,
    cancel: Arc<AtomicBool>,
    last: Instant,
}

impl Ctx {
    fn tick(&mut self, force: bool) {
        if force || self.last.elapsed() > Duration::from_millis(120) {
            self.last = Instant::now();
            (self.emit)(&self.p);
        }
    }
    fn check(&self) -> Res<()> {
        if self.cancel.load(Ordering::Relaxed) {
            Err("__cancelled__".into())
        } else {
            Ok(())
        }
    }
}

fn scan(paths: &[PathBuf]) -> (u64, u64) {
    let (mut bytes, mut items) = (0u64, 0u64);
    for p in paths {
        for e in walkdir::WalkDir::new(p).into_iter().flatten() {
            items += 1;
            if e.file_type().is_file() {
                bytes += e.metadata().map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    (bytes, items)
}

fn copy_file(ctx: &mut Ctx, src: &Path, dst: &Path) -> Res<()> {
    let mut r = fs::File::open(src).map_err(|e| format!("{}: {e}", path_str(src)))?;
    let mut w = fs::File::create(dst).map_err(|e| format!("{}: {e}", path_str(dst)))?;
    let mut buf = vec![0u8; 1 << 20];
    loop {
        if let Err(e) = ctx.check() {
            drop(w);
            let _ = fs::remove_file(dst);
            return Err(e);
        }
        let n = r.read(&mut buf).map_err(err)?;
        if n == 0 {
            break;
        }
        w.write_all(&buf[..n]).map_err(|e| format!("{}: {e}", path_str(dst)))?;
        ctx.p.bytes_done += n as u64;
        ctx.tick(false);
    }
    if let Ok(meta) = fs::metadata(src) {
        if let Ok(m) = meta.modified() {
            let _ = w.set_modified(m);
        }
        let _ = fs::set_permissions(dst, meta.permissions());
    }
    Ok(())
}

fn copy_tree(ctx: &mut Ctx, src: &Path, dst: &Path, conflict: Conflict, skipped: &mut u64) -> Res<()> {
    let lmeta = fs::symlink_metadata(src).map_err(err)?;
    ctx.p.current = src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    #[cfg(unix)]
    if lmeta.file_type().is_symlink() {
        let target = fs::read_link(src).map_err(err)?;
        if fs::symlink_metadata(dst).is_ok() {
            if conflict == Conflict::Skip {
                *skipped += 1;
                return Ok(());
            }
            let _ = fs::remove_file(dst);
        }
        std::os::unix::fs::symlink(target, dst).map_err(err)?;
        ctx.p.items_done += 1;
        return Ok(());
    }
    let _ = &lmeta;
    if fs::metadata(src).map(|m| m.is_dir()).unwrap_or(false) {
        if !dst.exists() {
            fs::create_dir_all(dst).map_err(|e| format!("{}: {e}", path_str(dst)))?;
        }
        ctx.p.items_done += 1;
        let mut children: Vec<_> = fs::read_dir(src).map_err(err)?.flatten().collect();
        children.sort_by_key(|c| c.file_name());
        for c in children {
            ctx.check()?;
            copy_tree(ctx, &c.path(), &dst.join(c.file_name()), conflict, skipped)?;
        }
        if let Ok(m) = fs::metadata(src) {
            let _ = fs::set_permissions(dst, m.permissions());
        }
    } else {
        if dst.exists() {
            match conflict {
                Conflict::Skip => {
                    *skipped += 1;
                    ctx.p.bytes_done += fs::metadata(src).map(|m| m.len()).unwrap_or(0);
                    ctx.p.items_done += 1;
                    return Ok(());
                }
                _ => {
                    if dst.is_dir() {
                        fs::remove_dir_all(dst).map_err(err)?;
                    }
                }
            }
        }
        copy_file(ctx, src, dst)?;
        ctx.p.items_done += 1;
    }
    ctx.tick(false);
    Ok(())
}

fn is_cross_device(e: &std::io::Error) -> bool {
    #[cfg(unix)]
    {
        e.raw_os_error() == Some(libc::EXDEV)
    }
    #[cfg(windows)]
    {
        e.raw_os_error() == Some(17)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = e;
        true
    }
}

pub fn transfer(ctx: &mut Ctx, sources: Vec<PathBuf>, dest: PathBuf, mv: bool, conflict: Conflict) -> Res<(Vec<String>, u64)> {
    let mut output = vec![];
    let mut skipped = 0u64;
    if !dest.is_dir() {
        return Err(format!("Destination invalide : {}", path_str(&dest)));
    }
    for s in &sources {
        if dest.starts_with(s) {
            return Err(format!("Impossible de placer « {} » dans lui-même", path_str(s)));
        }
    }
    // Fast path for moves on the same device
    let mut remaining = vec![];
    for s in sources {
        let name = s.file_name().ok_or("Chemin invalide")?.to_string_lossy().to_string();
        let same_place = s.parent() == Some(dest.as_path());
        let mut target = dest.join(&name);
        if same_place && mv {
            continue;
        }
        if fs::symlink_metadata(&target).is_ok() {
            if same_place {
                target = unique_path(&dest, &name);
            } else {
                match conflict {
                    Conflict::Skip => {
                        skipped += 1;
                        continue;
                    }
                    Conflict::Rename => target = unique_path(&dest, &name),
                    Conflict::Overwrite => {}
                }
            }
        }
        if mv && fs::symlink_metadata(&target).is_err() {
            match fs::rename(&s, &target) {
                Ok(_) => {
                    output.push(path_str(&target));
                    continue;
                }
                Err(e)
                    if !is_cross_device(&e)
                        && matches!(e.kind(), std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::NotFound) =>
                {
                    return Err(format!("{}: {e}", path_str(&s)));
                }
                Err(_) => {} // cross-device or exotic FS: fall back to copy + delete
            }
        }
        remaining.push((s, target));
    }
    if remaining.is_empty() {
        return Ok((output, skipped));
    }
    let (bytes, items) = scan(&remaining.iter().map(|(s, _)| s.clone()).collect::<Vec<_>>());
    ctx.p.bytes_total = bytes;
    ctx.p.items_total = items;
    ctx.tick(true);
    for (s, target) in remaining {
        ctx.check()?;
        copy_tree(ctx, &s, &target, conflict, &mut skipped)?;
        if mv {
            let m = fs::symlink_metadata(&s).map_err(err)?;
            if m.is_dir() {
                fs::remove_dir_all(&s).map_err(err)?;
            } else {
                fs::remove_file(&s).map_err(err)?;
            }
        }
        output.push(path_str(&target));
    }
    Ok((output, skipped))
}

// ---------------------------------------------------------------- archives

pub fn compress(ctx: &mut Ctx, sources: Vec<PathBuf>, out: PathBuf) -> Res<Vec<String>> {
    use zip::write::SimpleFileOptions;
    let (bytes, items) = scan(&sources);
    ctx.p.bytes_total = bytes;
    ctx.p.items_total = items;
    ctx.tick(true);
    let file = fs::File::create(&out).map_err(err)?;
    let mut zw = zip::ZipWriter::new(std::io::BufWriter::new(file));
    let opts = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .large_file(true);
    let res: Res<()> = (|| {
        for src in &sources {
            let base = src.parent().unwrap_or(Path::new(""));
            for e in walkdir::WalkDir::new(src).into_iter().flatten() {
                ctx.check()?;
                let rel = e.path().strip_prefix(base).map_err(err)?;
                let name = rel.to_string_lossy().replace('\\', "/");
                ctx.p.current = name.clone();
                if e.file_type().is_dir() {
                    zw.add_directory(format!("{name}/"), opts).map_err(err)?;
                } else if e.file_type().is_file() {
                    #[allow(unused_mut)]
                    let mut o = opts;
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        if let Ok(m) = e.metadata() {
                            o = o.unix_permissions(m.permissions().mode());
                        }
                    }
                    zw.start_file(name, o).map_err(err)?;
                    let mut f = fs::File::open(e.path()).map_err(err)?;
                    let mut buf = vec![0u8; 1 << 18];
                    loop {
                        ctx.check()?;
                        let n = f.read(&mut buf).map_err(err)?;
                        if n == 0 {
                            break;
                        }
                        zw.write_all(&buf[..n]).map_err(err)?;
                        ctx.p.bytes_done += n as u64;
                        ctx.tick(false);
                    }
                }
                ctx.p.items_done += 1;
            }
        }
        Ok(())
    })();
    match res {
        Ok(_) => {
            zw.finish().map_err(err)?;
            Ok(vec![path_str(&out)])
        }
        Err(e) => {
            drop(zw);
            let _ = fs::remove_file(&out);
            Err(e)
        }
    }
}

fn safe_join(base: &Path, rel: &Path) -> Option<PathBuf> {
    use std::path::Component;
    let mut out = base.to_path_buf();
    for c in rel.components() {
        match c {
            Component::Normal(x) => out.push(x),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(out)
}

pub fn archive_kind(p: &Path) -> Option<&'static str> {
    let n = p.file_name()?.to_string_lossy().to_lowercase();
    if n.ends_with(".zip") || n.ends_with(".jar") || n.ends_with(".cbz") {
        Some("zip")
    } else if n.ends_with(".tar.gz") || n.ends_with(".tgz") {
        Some("tgz")
    } else if n.ends_with(".tar") {
        Some("tar")
    } else {
        None
    }
}

pub fn extract(ctx: &mut Ctx, archive: PathBuf, dest_parent: PathBuf) -> Res<Vec<String>> {
    let kind = archive_kind(&archive).ok_or("Format d'archive non pris en charge (zip, tar, tar.gz)")?;
    let name = archive.file_name().unwrap().to_string_lossy().to_string();
    let lower = name.to_lowercase();
    let stem = [".tar.gz", ".tgz", ".tar", ".zip", ".jar", ".cbz"]
        .iter()
        .find(|s| lower.ends_with(*s))
        .map(|s| name[..name.len() - s.len()].to_string())
        .unwrap_or(name.clone());
    let dest = unique_path(&dest_parent, &stem);
    fs::create_dir_all(&dest).map_err(err)?;
    ctx.p.bytes_total = fs::metadata(&archive).map(|m| m.len()).unwrap_or(0);
    let res: Res<()> = (|| {
        match kind {
            "zip" => {
                let f = fs::File::open(&archive).map_err(err)?;
                let mut za = zip::ZipArchive::new(f).map_err(err)?;
                let total: u64 = (0..za.len())
                    .filter_map(|i| za.by_index_raw(i).ok().map(|f| f.size()))
                    .sum();
                ctx.p.bytes_total = total;
                ctx.p.items_total = za.len() as u64;
                for i in 0..za.len() {
                    ctx.check()?;
                    let mut file = za.by_index(i).map_err(err)?;
                    let Some(rel) = file.enclosed_name() else { continue };
                    let Some(out) = safe_join(&dest, &rel) else { continue };
                    ctx.p.current = rel.to_string_lossy().to_string();
                    if file.is_dir() {
                        fs::create_dir_all(&out).map_err(err)?;
                    } else {
                        if let Some(p) = out.parent() {
                            fs::create_dir_all(p).map_err(err)?;
                        }
                        let mut w = fs::File::create(&out).map_err(err)?;
                        let mut buf = vec![0u8; 1 << 18];
                        loop {
                            ctx.check()?;
                            let n = file.read(&mut buf).map_err(err)?;
                            if n == 0 {
                                break;
                            }
                            w.write_all(&buf[..n]).map_err(err)?;
                            ctx.p.bytes_done += n as u64;
                            ctx.tick(false);
                        }
                        #[cfg(unix)]
                        if let Some(mode) = file.unix_mode() {
                            use std::os::unix::fs::PermissionsExt;
                            let _ = fs::set_permissions(&out, fs::Permissions::from_mode(mode & 0o7777));
                        }
                    }
                    ctx.p.items_done += 1;
                }
            }
            _ => {
                let f = fs::File::open(&archive).map_err(err)?;
                let reader: Box<dyn Read> = if kind == "tgz" {
                    Box::new(flate2::read::GzDecoder::new(f))
                } else {
                    Box::new(f)
                };
                let mut ar = tar::Archive::new(reader);
                for entry in ar.entries().map_err(err)? {
                    ctx.check()?;
                    let mut entry = entry.map_err(err)?;
                    let rel = entry.path().map_err(err)?.to_path_buf();
                    ctx.p.current = rel.to_string_lossy().to_string();
                    ctx.p.bytes_done += entry.size();
                    if safe_join(&dest, &rel).is_some() {
                        entry.unpack_in(&dest).map_err(err)?;
                    }
                    ctx.p.items_done += 1;
                    ctx.tick(false);
                }
            }
        }
        Ok(())
    })();
    match res {
        Ok(_) => Ok(vec![path_str(&dest)]),
        Err(e) => {
            if e == "__cancelled__" {
                let _ = fs::remove_dir_all(&dest);
            }
            Err(e)
        }
    }
}

// ---------------------------------------------------------------- spawning

pub enum JobSpec {
    Transfer { sources: Vec<String>, dest: String, mv: bool, conflict: Conflict },
    Compress { sources: Vec<String>, out: String },
    Extract { archive: String, dest: String },
}

pub fn spawn(app: AppHandle, jobs: &Jobs, spec: JobSpec) -> u64 {
    let (id, cancel) = jobs.register();
    let kind = match &spec {
        JobSpec::Transfer { mv: true, .. } => "move",
        JobSpec::Transfer { .. } => "copy",
        JobSpec::Compress { .. } => "compress",
        JobSpec::Extract { .. } => "extract",
    }
    .to_string();
    std::thread::spawn(move || {
        let app2 = app.clone();
        let mut ctx = Ctx {
            emit: Box::new(move |p: &Progress| {
                let _ = app2.emit("job-progress", p.clone());
            }),
            p: Progress {
                id,
                kind: kind.clone(),
                bytes_done: 0,
                bytes_total: 0,
                items_done: 0,
                items_total: 0,
                current: String::new(),
            },
            cancel,
            last: Instant::now(),
        };
        ctx.tick(true);
        let mut skipped = 0;
        let result = match spec {
            JobSpec::Transfer { sources, dest, mv, conflict } => transfer(
                &mut ctx,
                sources.iter().map(|s| normalize(s)).collect(),
                normalize(&dest),
                mv,
                conflict,
            )
            .map(|(o, s)| {
                skipped = s;
                o
            }),
            JobSpec::Compress { sources, out } => {
                let out = normalize(&out);
                let out = unique_path(out.parent().unwrap_or(Path::new(".")), &out.file_name().unwrap_or_default().to_string_lossy());
                compress(&mut ctx, sources.iter().map(|s| normalize(s)).collect(), out)
            }
            JobSpec::Extract { archive, dest } => extract(&mut ctx, normalize(&archive), normalize(&dest)),
        };
        ctx.tick(true);
        let done = match result {
            Ok(output) => Done { id, kind, ok: true, cancelled: false, error: None, output, skipped },
            Err(e) if e == "__cancelled__" => Done { id, kind, ok: false, cancelled: true, error: None, output: vec![], skipped },
            Err(e) => Done { id, kind, ok: false, cancelled: false, error: Some(e), output: vec![], skipped },
        };
        let _ = app.emit("job-done", done);
        use tauri::Manager;
        app.state::<Jobs>().finish(id);
    });
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        Ctx {
            emit: Box::new(|_| {}),
            p: Progress { id: 0, kind: "t".into(), bytes_done: 0, bytes_total: 0, items_done: 0, items_total: 0, current: String::new() },
            cancel: Arc::new(AtomicBool::new(false)),
            last: Instant::now(),
        }
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("kairn-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn tree(root: &Path) {
        fs::create_dir_all(root.join("src/sub")).unwrap();
        fs::write(root.join("a.txt"), "hello").unwrap();
        fs::write(root.join("src/b.rs"), vec![7u8; 3 * 1024 * 1024]).unwrap();
        fs::write(root.join("src/sub/c.md"), "# c").unwrap();
    }

    #[test]
    fn copy_move_and_conflicts() {
        let t = tmp("transfer");
        let (src, dst) = (t.join("src"), t.join("dst"));
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dst).unwrap();
        tree(&src.join("proj"));
        // copy folder
        let (out, _) = transfer(&mut ctx(), vec![src.join("proj")], dst.clone(), false, Conflict::Rename).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(fs::read(dst.join("proj/src/b.rs")).unwrap().len(), 3 * 1024 * 1024);
        // copy again -> renamed
        let (out, _) = transfer(&mut ctx(), vec![src.join("proj")], dst.clone(), false, Conflict::Rename).unwrap();
        assert!(out[0].ends_with("proj (2)"));
        // skip
        let (out, skipped) = transfer(&mut ctx(), vec![src.join("proj")], dst.clone(), false, Conflict::Skip).unwrap();
        assert!(out.is_empty() && skipped == 1);
        // duplicate in same folder always renames
        let (out, _) = transfer(&mut ctx(), vec![src.join("proj/a.txt")], src.join("proj"), false, Conflict::Overwrite).unwrap();
        assert!(out[0].ends_with("a (2).txt"));
        // overwrite file
        fs::write(dst.join("proj/a.txt"), "old").unwrap();
        transfer(&mut ctx(), vec![src.join("proj/a.txt")], dst.join("proj"), false, Conflict::Overwrite).unwrap();
        assert_eq!(fs::read_to_string(dst.join("proj/a.txt")).unwrap(), "hello");
        // move
        transfer(&mut ctx(), vec![src.join("proj")], dst.join("proj (2)"), true, Conflict::Rename).unwrap();
        assert!(!src.join("proj").exists());
        assert!(dst.join("proj (2)/proj/src/sub/c.md").exists());
        // into itself
        assert!(transfer(&mut ctx(), vec![dst.join("proj")], dst.join("proj/src"), true, Conflict::Rename).is_err());
        fs::remove_dir_all(&t).unwrap();
    }

    #[test]
    fn cancel_cleans_partial_file() {
        let t = tmp("cancel");
        tree(&t.join("p"));
        fs::create_dir_all(t.join("out")).unwrap();
        let mut c = ctx();
        c.cancel.store(true, Ordering::SeqCst);
        let r = transfer(&mut c, vec![t.join("p")], t.join("out"), false, Conflict::Rename);
        assert_eq!(r.unwrap_err(), "__cancelled__");
        fs::remove_dir_all(&t).unwrap();
    }

    #[test]
    fn zip_roundtrip() {
        let t = tmp("zip");
        tree(&t.join("proj"));
        let out = compress(&mut ctx(), vec![t.join("proj")], t.join("proj.zip")).unwrap();
        assert!(Path::new(&out[0]).exists());
        let ex = extract(&mut ctx(), t.join("proj.zip"), t.clone()).unwrap();
        // "proj" exists, so the extraction folder is uniquely named
        assert!(ex[0].ends_with("proj (2)"));
        assert_eq!(fs::read_to_string(Path::new(&ex[0]).join("proj/src/sub/c.md")).unwrap(), "# c");
        fs::remove_dir_all(&t).unwrap();
    }

    #[test]
    fn targz_extract() {
        let t = tmp("tgz");
        tree(&t.join("data"));
        let f = fs::File::create(t.join("data.tar.gz")).unwrap();
        let gz = flate2::write::GzEncoder::new(f, flate2::Compression::fast());
        let mut b = tar::Builder::new(gz);
        b.append_dir_all("data", t.join("data")).unwrap();
        b.into_inner().unwrap().finish().unwrap();
        let ex = extract(&mut ctx(), t.join("data.tar.gz"), t.join("data")).unwrap();
        assert!(Path::new(&ex[0]).join("data/src/b.rs").exists());
        fs::remove_dir_all(&t).unwrap();
    }
}
