//! Filesystem primitives: listing, metadata, create / rename / delete, previews.

use serde::Serialize;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub type Res<T> = Result<T, String>;

pub fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub is_hidden: bool,
    pub size: u64,
    pub modified: Option<i64>,
    pub created: Option<i64>,
    pub ext: String,
    pub readonly: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    pub name: String,
    pub path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    pub path: String,
    pub parent: Option<String>,
    pub segments: Vec<Segment>,
    pub entries: Vec<Entry>,
}

pub fn to_ms(t: std::io::Result<SystemTime>) -> Option<i64> {
    t.ok()
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
}

/// Expand `~` and strip redundant trailing separators.
pub fn normalize(p: &str) -> PathBuf {
    let p = p.trim();
    let expanded = if p == "~" {
        dirs::home_dir().unwrap_or_else(|| PathBuf::from(p))
    } else if let Some(rest) = p.strip_prefix("~/").or_else(|| p.strip_prefix("~\\")) {
        dirs::home_dir().map(|h| h.join(rest)).unwrap_or_else(|| PathBuf::from(p))
    } else {
        PathBuf::from(p)
    };
    #[cfg(windows)]
    {
        // "C:" -> "C:\"
        let s = expanded.to_string_lossy().to_string();
        if s.len() == 2 && s.ends_with(':') {
            return PathBuf::from(format!("{s}\\"));
        }
    }
    let mut out = PathBuf::new();
    for c in expanded.components() {
        out.push(c.as_os_str());
    }
    if out.as_os_str().is_empty() {
        expanded
    } else {
        out
    }
}

pub fn path_str(p: &Path) -> String {
    p.to_string_lossy().to_string()
}

#[cfg(windows)]
fn hidden_attr(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & 0x2 != 0
}

pub fn make_entry(path: &Path) -> Option<Entry> {
    let lmeta = fs::symlink_metadata(path).ok()?;
    let is_symlink = lmeta.file_type().is_symlink();
    let meta = if is_symlink {
        fs::metadata(path).unwrap_or(lmeta.clone())
    } else {
        lmeta.clone()
    };
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path_str(path));
    #[allow(unused_mut)]
    let mut is_hidden = name.starts_with('.');
    #[cfg(windows)]
    {
        is_hidden = is_hidden || hidden_attr(&lmeta);
    }
    let is_dir = meta.is_dir();
    let ext = if is_dir {
        String::new()
    } else {
        path.extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default()
    };
    Some(Entry {
        path: path_str(path),
        name,
        is_dir,
        is_symlink,
        is_hidden,
        size: if is_dir { 0 } else { meta.len() },
        modified: to_ms(meta.modified()),
        created: to_ms(meta.created()),
        ext,
        readonly: meta.permissions().readonly(),
    })
}

pub fn segments(p: &Path) -> Vec<Segment> {
    let mut v: Vec<Segment> = p
        .ancestors()
        .map(|a| Segment {
            name: a
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path_str(a)),
            path: path_str(a),
        })
        .filter(|s| !s.path.is_empty())
        .collect();
    v.reverse();
    v
}

pub fn list_dir(path: &str) -> Res<Listing> {
    let p = normalize(path);
    let rd = fs::read_dir(&p).map_err(|e| format!("{}: {}", path_str(&p), e))?;
    let mut entries = Vec::with_capacity(256);
    for de in rd.flatten() {
        if let Some(e) = make_entry(&de.path()) {
            entries.push(e);
        }
    }
    Ok(Listing {
        parent: p.parent().map(path_str).filter(|s| !s.is_empty()),
        segments: segments(&p),
        path: path_str(&p),
        entries,
    })
}

fn validate_name(name: &str) -> Res<()> {
    let n = name.trim();
    if n.is_empty() || n == "." || n == ".." {
        return Err("Nom invalide".into());
    }
    if n.contains('/') || (cfg!(windows) && n.chars().any(|c| "\\:*?\"<>|".contains(c))) {
        return Err("Le nom contient des caractères interdits".into());
    }
    Ok(())
}

/// Returns a non-existing path in `dir` based on `name` ("file (2).txt").
pub fn unique_path(dir: &Path, name: &str) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() && fs::symlink_metadata(&candidate).is_err() {
        return candidate;
    }
    let (stem, ext) = split_name(name);
    for i in 2..10_000 {
        let n = if ext.is_empty() {
            format!("{stem} ({i})")
        } else {
            format!("{stem} ({i}).{ext}")
        };
        let c = dir.join(n);
        if fs::symlink_metadata(&c).is_err() {
            return c;
        }
    }
    candidate
}

fn split_name(name: &str) -> (String, String) {
    // keep compound extensions like .tar.gz together
    let lower = name.to_lowercase();
    for compound in [".tar.gz", ".tar.xz", ".tar.bz2", ".tar.zst"] {
        if lower.ends_with(compound) && name.len() > compound.len() {
            let cut = name.len() - compound.len();
            return (name[..cut].to_string(), name[cut + 1..].to_string());
        }
    }
    match name.rfind('.') {
        Some(i) if i > 0 => (name[..i].to_string(), name[i + 1..].to_string()),
        _ => (name.to_string(), String::new()),
    }
}

pub fn create_dir(parent: &str, name: &str) -> Res<String> {
    validate_name(name)?;
    let p = normalize(parent).join(name.trim());
    if p.exists() {
        return Err("Un élément portant ce nom existe déjà".into());
    }
    fs::create_dir_all(&p).map_err(err)?;
    Ok(path_str(&p))
}

pub fn create_file(parent: &str, name: &str) -> Res<String> {
    validate_name(name)?;
    let p = normalize(parent).join(name.trim());
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&p)
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                "Un élément portant ce nom existe déjà".to_string()
            } else {
                err(e)
            }
        })?;
    Ok(path_str(&p))
}

pub fn rename(path: &str, new_name: &str) -> Res<String> {
    validate_name(new_name)?;
    let src = normalize(path);
    let parent = src.parent().ok_or("Impossible de renommer la racine")?;
    let dst = parent.join(new_name.trim());
    if dst == src {
        return Ok(path_str(&dst));
    }
    // allow case-only renames on case-insensitive filesystems
    let case_only = path_str(&dst).to_lowercase() == path_str(&src).to_lowercase();
    if dst.exists() && !case_only {
        return Err(format!("« {} » existe déjà", new_name.trim()));
    }
    fs::rename(&src, &dst).map_err(err)?;
    Ok(path_str(&dst))
}

pub fn delete(paths: &[String], permanent: bool) -> Res<()> {
    let list: Vec<PathBuf> = paths.iter().map(|p| normalize(p)).collect();
    if permanent {
        for p in &list {
            let m = fs::symlink_metadata(p).map_err(err)?;
            if m.is_dir() {
                fs::remove_dir_all(p).map_err(|e| format!("{}: {}", path_str(p), e))?;
            } else {
                fs::remove_file(p).map_err(|e| format!("{}: {}", path_str(p), e))?;
            }
        }
        Ok(())
    } else {
        trash::delete_all(&list).map_err(|e| format!("Corbeille : {e}"))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirSize {
    pub size: u64,
    pub files: u64,
    pub dirs: u64,
    pub partial: bool,
}

/// Recursive size. `max_ms` bounds the walk for interactive previews.
pub fn dir_size(path: &str, max_ms: Option<u64>) -> DirSize {
    let mut s = DirSize { size: 0, files: 0, dirs: 0, partial: false };
    let start = std::time::Instant::now();
    for e in walkdir::WalkDir::new(normalize(path)).min_depth(1).into_iter().flatten() {
        if let Some(ms) = max_ms {
            if (s.files + s.dirs) % 512 == 0 && start.elapsed().as_millis() as u64 > ms {
                s.partial = true;
                break;
            }
        }
        if e.file_type().is_dir() {
            s.dirs += 1;
        } else {
            s.files += 1;
            if let Ok(m) = e.metadata() {
                s.size += m.len();
            }
        }
    }
    s
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextPreview {
    pub text: String,
    pub truncated: bool,
    pub binary: bool,
}

pub fn read_text(path: &str, max: usize) -> Res<TextPreview> {
    let mut f = fs::File::open(normalize(path)).map_err(err)?;
    let mut buf = Vec::with_capacity(max.min(1 << 20));
    f.by_ref().take(max as u64 + 1).read_to_end(&mut buf).map_err(err)?;
    let truncated = buf.len() > max;
    buf.truncate(max);
    let binary = buf.iter().take(8192).any(|b| *b == 0);
    Ok(TextPreview {
        text: if binary { String::new() } else { String::from_utf8_lossy(&buf).to_string() },
        truncated,
        binary,
    })
}

pub fn hash_file(path: &str) -> Res<String> {
    use sha2::{Digest, Sha256};
    let mut f = fs::File::open(normalize(path)).map_err(err)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(err)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Props {
    pub entry: Entry,
    pub accessed: Option<i64>,
    pub mode: Option<u32>,
    pub owner: Option<String>,
    pub link_target: Option<String>,
}

pub fn props(path: &str) -> Res<Props> {
    let p = normalize(path);
    let entry = make_entry(&p).ok_or("Élément introuvable")?;
    let meta = fs::metadata(&p).map_err(err)?;
    #[cfg(unix)]
    let (mode, owner) = {
        use std::os::unix::fs::MetadataExt;
        (Some(meta.mode() & 0o7777), Some(format!("{}:{}", meta.uid(), meta.gid())))
    };
    #[cfg(not(unix))]
    let (mode, owner) = (None, None);
    Ok(Props {
        accessed: to_ms(meta.accessed()),
        link_target: fs::read_link(&p).ok().map(|t| path_str(&t)),
        entry,
        mode,
        owner,
    })
}

#[cfg(unix)]
pub fn set_mode(path: &str, mode: u32) -> Res<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(normalize(path), fs::Permissions::from_mode(mode)).map_err(err)
}

#[cfg(not(unix))]
pub fn set_mode(path: &str, mode: u32) -> Res<()> {
    let p = normalize(path);
    let mut perm = fs::metadata(&p).map_err(err)?.permissions();
    perm.set_readonly(mode & 0o200 == 0);
    fs::set_permissions(p, perm).map_err(err)
}

pub fn write_text(path: &str, content: &str) -> Res<()> {
    let p = normalize(path);
    let tmp = p.with_extension("kairn-tmp");
    fs::write(&tmp, content).map_err(err)?;
    fs::rename(&tmp, &p).map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basics() {
        let d = std::env::temp_dir().join(format!("kairn-fs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let ds = path_str(&d);
        let f = create_file(&ds, "note.txt").unwrap();
        assert!(create_file(&ds, "note.txt").is_err());
        assert!(create_dir(&ds, "a/b").is_err());
        create_dir(&ds, "Dossier").unwrap();
        let r = rename(&f, "renamed.txt").unwrap();
        assert!(r.ends_with("renamed.txt"));
        assert_eq!(unique_path(&d, "renamed.txt").file_name().unwrap(), "renamed (2).txt");
        assert_eq!(unique_path(&d, "Dossier").file_name().unwrap(), "Dossier (2)");
        fs::write(d.join("x.tar.gz"), "").unwrap();
        assert_eq!(unique_path(&d, "x.tar.gz").file_name().unwrap(), "x (2).tar.gz");
        let l = list_dir(&ds).unwrap();
        assert_eq!(l.entries.len(), 3);
        assert_eq!(l.segments.last().unwrap().path, ds);
        fs::write(d.join(".hidden"), "abc").unwrap();
        assert!(make_entry(&d.join(".hidden")).unwrap().is_hidden);
        let t = read_text(&path_str(&d.join(".hidden")), 2).unwrap();
        assert!(t.truncated && t.text == "ab");
        assert_eq!(dir_size(&ds, None).files, 3);
        delete(&[path_str(&d.join("Dossier")), r], true).unwrap();
        assert_eq!(list_dir(&ds).unwrap().entries.len(), 2);
        assert_eq!(hash_file(&path_str(&d.join(".hidden"))).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        fs::remove_dir_all(&d).unwrap();
    }
}
