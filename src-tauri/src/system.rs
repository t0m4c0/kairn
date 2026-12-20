//! OS integration: places, drives, trash, terminals, opening files, settings.

use crate::fsops::{err, normalize, path_str, Res};
use serde::Serialize;
use std::path::PathBuf;
use std::process::Command;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Platform {
    pub os: String,
    pub sep: String,
    pub home: String,
    pub version: String,
}

pub fn platform() -> Platform {
    Platform {
        os: std::env::consts::OS.into(),
        sep: std::path::MAIN_SEPARATOR.to_string(),
        home: dirs::home_dir().map(|p| path_str(&p)).unwrap_or_default(),
        version: env!("CARGO_PKG_VERSION").into(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    pub id: String,
    pub name: String,
    pub path: String,
}

pub fn places() -> Vec<Place> {
    let mut v = vec![];
    let mut add = |id: &str, name: &str, p: Option<PathBuf>| {
        if let Some(p) = p {
            if p.is_dir() && !v.iter().any(|x: &Place| x.path == path_str(&p)) {
                v.push(Place { id: id.into(), name: name.into(), path: path_str(&p) });
            }
        }
    };
    add("home", "Dossier personnel", dirs::home_dir());
    add("desktop", "Bureau", dirs::desktop_dir());
    add("documents", "Documents", dirs::document_dir());
    add("downloads", "Téléchargements", dirs::download_dir());
    add("pictures", "Images", dirs::picture_dir());
    add("music", "Musique", dirs::audio_dir());
    add("videos", "Vidéos", dirs::video_dir());
    v
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Drive {
    pub name: String,
    pub path: String,
    pub fs: String,
    pub total: u64,
    pub free: u64,
    pub removable: bool,
    pub kind: String,
    pub remote: bool,
}

pub fn drives() -> Vec<Drive> {
    let disks = sysinfo::Disks::new_with_refreshed_list();
    let mut out: Vec<Drive> = vec![];
    for d in disks.list() {
        let mp = path_str(d.mount_point());
        let fs = d.file_system().to_string_lossy().to_string();
        if cfg!(unix) {
            let skip_prefix = ["/snap", "/var/snap", "/boot", "/run/credentials", "/var/lib/docker", "/proc", "/sys", "/dev"];
            if skip_prefix.iter().any(|p| mp == *p || mp.starts_with(&format!("{p}/"))) {
                continue;
            }
            if ["squashfs", "overlay", "tmpfs", "devtmpfs", "efivarfs", "ramfs"].contains(&fs.as_str()) {
                continue;
            }
        }
        if out.iter().any(|x| x.path == mp) {
            continue;
        }
        let label = d.name().to_string_lossy().to_string();
        let name = if mp == "/" {
            "Système".to_string()
        } else if cfg!(windows) {
            if label.is_empty() { format!("Disque local ({})", mp.trim_end_matches('\\')) } else { format!("{label} ({})", mp.trim_end_matches('\\')) }
        } else {
            d.mount_point().file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(mp.clone())
        };
        out.push(Drive {
            name,
            path: mp,
            remote: fs.contains("rclone") || fs.contains("fuse.") || fs == "cifs" || fs == "nfs" || fs == "nfs4",
            fs,
            total: d.total_space(),
            free: d.available_space(),
            removable: d.is_removable(),
            kind: format!("{:?}", d.kind()),
        });
    }
    out.sort_by_key(|a| (a.path != "/", a.removable, a.path.clone()));
    out
}

pub fn free_space(path: &str) -> Option<(u64, u64)> {
    let p = normalize(path);
    let disks = sysinfo::Disks::new_with_refreshed_list();
    disks
        .list()
        .iter()
        .filter(|d| p.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(|d| (d.available_space(), d.total_space()))
}

// ---------------------------------------------------------------- processes

pub fn hide_console(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    cmd
}

pub fn open_terminal(dir: &str, preferred: Option<String>) -> Res<()> {
    let d = normalize(dir);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        if let Some(p) = preferred.filter(|p| !p.trim().is_empty()) {
            return Command::new(p.trim()).current_dir(&d).spawn().map(|_| ()).map_err(err);
        }
        if Command::new("wt").arg("-d").arg(&d).spawn().is_ok() {
            return Ok(());
        }
        return Command::new("cmd")
            .current_dir(&d)
            .creation_flags(0x0000_0010) // CREATE_NEW_CONSOLE
            .spawn()
            .map(|_| ())
            .map_err(err);
    }
    #[cfg(target_os = "macos")]
    {
        let _ = preferred;
        return Command::new("open").args(["-a", "Terminal"]).arg(&d).spawn().map(|_| ()).map_err(err);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let mut candidates: Vec<(String, Vec<String>)> = vec![];
        let ds = path_str(&d);
        if let Some(p) = preferred.filter(|p| !p.trim().is_empty()) {
            candidates.push((p.trim().to_string(), vec![]));
        }
        if let Ok(t) = std::env::var("TERMINAL") {
            candidates.push((t, vec![]));
        }
        let known: [(&str, &[&str]); 12] = [
            ("ptyxis", &["--working-directory"]),
            ("gnome-terminal", &["--working-directory"]),
            ("kgx", &["--working-directory"]),
            ("konsole", &["--workdir"]),
            ("xfce4-terminal", &["--working-directory"]),
            ("tilix", &["--working-directory"]),
            ("kitty", &["--directory"]),
            ("alacritty", &["--working-directory"]),
            ("wezterm", &["start", "--cwd"]),
            ("foot", &["-D"]),
            ("x-terminal-emulator", &[]),
            ("xterm", &[]),
        ];
        for (bin, args) in known {
            let mut a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
            if !a.is_empty() {
                a.push(ds.clone());
            }
            candidates.push((bin.into(), a));
        }
        for (bin, args) in candidates {
            if Command::new(&bin).args(&args).current_dir(&d).spawn().is_ok() {
                return Ok(());
            }
        }
        Err("Aucun terminal trouvé. Définissez-en un dans les paramètres.".into())
    }
}

pub fn open_with(path: &str, program: &str) -> Res<()> {
    let mut parts = program.split_whitespace();
    let bin = parts.next().ok_or("Programme invalide")?;
    Command::new(bin).args(parts).arg(normalize(path)).spawn().map(|_| ()).map_err(err)
}

// ---------------------------------------------------------------- trash

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashEntry {
    pub id: String,
    pub name: String,
    pub original_parent: String,
    pub deleted: i64,
}

#[cfg(any(windows, all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android"))))]
mod trash_impl {
    use super::*;
    use trash::os_limited;

    pub fn list() -> Res<Vec<TrashEntry>> {
        let mut v: Vec<TrashEntry> = os_limited::list()
            .map_err(err)?
            .into_iter()
            .map(|t| TrashEntry {
                id: t.id.to_string_lossy().to_string(),
                name: t.name.to_string_lossy().to_string(),
                original_parent: path_str(&t.original_parent),
                deleted: t.time_deleted * 1000,
            })
            .collect();
        v.sort_by_key(|a| std::cmp::Reverse(a.deleted));
        Ok(v)
    }
    fn pick(ids: &[String]) -> Res<Vec<trash::TrashItem>> {
        Ok(os_limited::list()
            .map_err(err)?
            .into_iter()
            .filter(|t| ids.contains(&t.id.to_string_lossy().to_string()))
            .collect())
    }
    pub fn restore(ids: &[String]) -> Res<()> {
        os_limited::restore_all(pick(ids)?).map_err(|e| format!("{e:?}"))
    }
    pub fn purge(ids: Option<Vec<String>>) -> Res<()> {
        let items = match ids {
            Some(ids) => pick(&ids)?,
            None => os_limited::list().map_err(err)?,
        };
        os_limited::purge_all(items).map_err(err)
    }
}

#[cfg(not(any(windows, all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android")))))]
mod trash_impl {
    use super::*;
    pub fn list() -> Res<Vec<TrashEntry>> { Err("Non pris en charge".into()) }
    pub fn restore(_: &[String]) -> Res<()> { Err("Non pris en charge".into()) }
    pub fn purge(_: Option<Vec<String>>) -> Res<()> { Err("Non pris en charge".into()) }
}

pub use trash_impl::{list as trash_list, purge as trash_purge, restore as trash_restore};

// ---------------------------------------------------------------- settings

fn config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("kairn")
}

pub fn data_dir() -> PathBuf {
    dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("kairn")
}

pub fn load_settings() -> serde_json::Value {
    std::fs::read_to_string(config_dir().join("settings.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or(serde_json::Value::Null)
}

pub fn save_settings(v: &serde_json::Value) -> Res<()> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir).map_err(err)?;
    let tmp = dir.join("settings.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(v).map_err(err)?).map_err(err)?;
    std::fs::rename(tmp, dir.join("settings.json")).map_err(err)
}
