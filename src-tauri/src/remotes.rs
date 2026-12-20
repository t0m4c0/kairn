//! Remote storage via rclone: Google Drive, OneDrive, Dropbox, SFTP, SMB, WebDAV, FTP, S3...
//! Remotes are mounted as regular folders (FUSE on Linux, WinFsp on Windows) so every
//! feature of the explorer works on them transparently.

use crate::fsops::{err, path_str, Res};
use crate::system::{data_dir, hide_console};
use parking_lot::Mutex;
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub struct Mount {
    child: Child,
    remote: String,
    mountpoint: String,
}

#[derive(Default)]
pub struct Rclone {
    pub custom_path: Mutex<Option<String>>,
    mounts: Mutex<HashMap<String, Mount>>,
    pending: Mutex<Option<Child>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RcloneInfo {
    pub available: bool,
    pub version: String,
    pub path: String,
    pub fuse: bool,
    pub os: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Remote {
    pub name: String,
    pub kind: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MountInfo {
    pub name: String,
    pub remote: String,
    pub mountpoint: String,
    pub alive: bool,
    pub external: bool,
}

impl Rclone {
    fn bin(&self) -> String {
        if let Some(p) = self.custom_path.lock().clone().filter(|p| !p.trim().is_empty()) {
            return p;
        }
        // portable: rclone next to the executable
        if let Ok(exe) = std::env::current_exe() {
            let name = if cfg!(windows) { "rclone.exe" } else { "rclone" };
            if let Some(dir) = exe.parent() {
                let c = dir.join(name);
                if c.exists() {
                    return path_str(&c);
                }
            }
        }
        "rclone".into()
    }

    fn cmd(&self) -> Command {
        let mut c = Command::new(self.bin());
        hide_console(&mut c);
        c.stdin(Stdio::null());
        c
    }

    fn run(&self, args: &[String]) -> Res<String> {
        let out = self
            .cmd()
            .args(args)
            .output()
            .map_err(|e| format!("rclone introuvable ({e}). Installez-le depuis https://rclone.org/downloads/"))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).to_string())
        } else {
            Err(clean_err(&String::from_utf8_lossy(&out.stderr)))
        }
    }

    pub fn info(&self) -> RcloneInfo {
        let bin = self.bin();
        let version = self
            .run(&["version".into()])
            .ok()
            .and_then(|s| s.lines().next().map(|l| l.trim().to_string()));
        RcloneInfo {
            available: version.is_some(),
            version: version.unwrap_or_default(),
            path: bin,
            fuse: fuse_available(),
            os: std::env::consts::OS.into(),
        }
    }

    pub fn remotes(&self) -> Res<Vec<Remote>> {
        let dump = self.run(&["config".into(), "dump".into()])?;
        let v: serde_json::Value = serde_json::from_str(&dump).map_err(err)?;
        let mut out: Vec<Remote> = v
            .as_object()
            .map(|o| {
                o.iter()
                    .map(|(k, v)| Remote {
                        name: k.clone(),
                        kind: v.get("type").and_then(|t| t.as_str()).unwrap_or("?").to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        out.sort_by_key(|a| a.name.to_lowercase());
        Ok(out)
    }

    /// Creates a remote. OAuth backends (drive, onedrive, dropbox...) open the browser
    /// and block until the user authorizes access (or `cancel_create` is called).
    pub fn create(&self, name: &str, kind: &str, params: HashMap<String, String>) -> Res<()> {
        let name = name.trim();
        if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || "-_ .".contains(c)) {
            return Err("Nom de connexion invalide (lettres, chiffres, - _ espace)".into());
        }
        let mut args: Vec<String> = vec!["config".into(), "create".into(), name.into(), kind.into()];
        for (k, v) in params {
            if !v.trim().is_empty() {
                args.push(format!("{k}={v}"));
            }
        }
        args.push("--obscure".into());
        let child = self
            .cmd()
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("rclone introuvable : {e}"))?;
        *self.pending.lock() = Some(child);
        // wait without holding the lock so cancel_create can kill it
        loop {
            std::thread::sleep(Duration::from_millis(250));
            let mut g = self.pending.lock();
            let Some(c) = g.as_mut() else {
                return Err("Création annulée".into());
            };
            if let Some(_status) = c.try_wait().map_err(err)? {
                let c = g.take().unwrap();
                let out = c.wait_with_output().map_err(err)?;
                if out.status.success() {
                    return Ok(());
                }
                let msg = String::from_utf8_lossy(&out.stderr).to_string() + &String::from_utf8_lossy(&out.stdout);
                return Err(clean_err(&msg));
            }
        }
    }

    pub fn cancel_create(&self) {
        if let Some(mut c) = self.pending.lock().take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    pub fn delete(&self, name: &str) -> Res<()> {
        let _ = self.unmount(name);
        self.run(&["config".into(), "delete".into(), name.into()]).map(|_| ())
    }

    pub fn about(&self, name: &str) -> Res<serde_json::Value> {
        let s = self.run(&["about".into(), format!("{name}:"), "--json".into()])?;
        serde_json::from_str(&s).map_err(err)
    }

    pub fn mount(&self, name: &str, mountpoint: Option<String>, read_only: bool, cache_mode: Option<String>) -> Res<MountInfo> {
        if let Some(m) = self.mounts.lock().get_mut(name) {
            if m.child.try_wait().ok().flatten().is_none() {
                return Ok(MountInfo { name: name.into(), remote: m.remote.clone(), mountpoint: m.mountpoint.clone(), alive: true, external: false });
            }
        }
        let mp = match mountpoint.filter(|m| !m.trim().is_empty()) {
            Some(m) => m,
            None => default_mountpoint(name)?,
        };
        #[cfg(unix)]
        {
            let p = PathBuf::from(&mp);
            std::fs::create_dir_all(&p).map_err(|e| format!("{mp}: {e}"))?;
            if is_mounted(&mp) {
                return Err(format!("{mp} est déjà un point de montage"));
            }
            if std::fs::read_dir(&p).map(|mut r| r.next().is_some()).unwrap_or(false) {
                return Err(format!("Le dossier {mp} n'est pas vide"));
            }
        }
        let logs = data_dir().join("logs");
        let _ = std::fs::create_dir_all(&logs);
        let log = logs.join(format!("mount-{}.log", name.replace(|c: char| !c.is_alphanumeric(), "_")));
        let _ = std::fs::remove_file(&log);
        let remote = format!("{name}:");
        let mut args: Vec<String> = vec![
            "mount".into(),
            remote.clone(),
            mp.clone(),
            "--vfs-cache-mode".into(),
            cache_mode.unwrap_or_else(|| "full".into()),
            "--dir-cache-time".into(),
            "30s".into(),
            "--poll-interval".into(),
            "15s".into(),
            "--volname".into(),
            name.into(),
            "--log-level".into(),
            "NOTICE".into(),
            "--log-file".into(),
            path_str(&log),
        ];
        if read_only {
            args.push("--read-only".into());
        }
        if cfg!(windows) {
            args.push("--network-mode".into());
        }
        let mut child = self
            .cmd()
            .args(&args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("rclone introuvable : {e}"))?;
        let start = Instant::now();
        loop {
            if let Some(_s) = child.try_wait().map_err(err)? {
                let tail = std::fs::read_to_string(&log).unwrap_or_default();
                let tail: String = tail.lines().rev().take(6).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
                return Err(format!("Échec du montage : {}", clean_err(&tail)));
            }
            if is_mounted(&mp) {
                break;
            }
            if start.elapsed() > Duration::from_secs(20) {
                break; // still running, assume slow remote
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        let info = MountInfo { name: name.into(), remote: remote.clone(), mountpoint: mp.clone(), alive: true, external: false };
        self.mounts.lock().insert(name.into(), Mount { child, remote, mountpoint: mp });
        Ok(info)
    }

    pub fn unmount(&self, name: &str) -> Res<()> {
        let m = self.mounts.lock().remove(name);
        match m {
            Some(mut m) => {
                #[cfg(unix)]
                fuse_unmount(&m.mountpoint);
                let _ = m.child.kill();
                let _ = m.child.wait();
                #[cfg(unix)]
                {
                    let _ = std::fs::remove_dir(&m.mountpoint);
                }
                Ok(())
            }
            None => {
                // externally mounted (e.g. kept from a previous session)
                #[cfg(unix)]
                if let Some(ext) = external_mounts().into_iter().find(|e| e.name == name) {
                    fuse_unmount(&ext.mountpoint);
                    return Ok(());
                }
                Err("Ce disque n'est pas monté".into())
            }
        }
    }

    pub fn mounts(&self) -> Vec<MountInfo> {
        #[allow(unused_mut)]
        let mut v: Vec<MountInfo> = self
            .mounts
            .lock()
            .iter_mut()
            .map(|(k, m)| MountInfo {
                name: k.clone(),
                remote: m.remote.clone(),
                mountpoint: m.mountpoint.clone(),
                alive: m.child.try_wait().ok().flatten().is_none(),
                external: false,
            })
            .collect();
        #[cfg(unix)]
        for e in external_mounts() {
            if !v.iter().any(|m| m.mountpoint == e.mountpoint) {
                v.push(e);
            }
        }
        v
    }

    pub fn unmount_all(&self) {
        let names: Vec<String> = self.mounts.lock().keys().cloned().collect();
        for n in names {
            let _ = self.unmount(&n);
        }
        self.cancel_create();
    }
}

fn clean_err(s: &str) -> String {
    let lines: Vec<&str> = s
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    let msg = lines.iter().rev().take(3).rev().cloned().collect::<Vec<_>>().join(" — ");
    if msg.is_empty() { "Erreur rclone inconnue".into() } else { msg }
}

fn default_mountpoint(name: &str) -> Res<String> {
    #[cfg(windows)]
    {
        let _ = name;
        for l in ('D'..='Z').rev() {
            let p = format!("{l}:");
            if !PathBuf::from(format!("{p}\\")).exists() {
                return Ok(p);
            }
        }
        Err("Aucune lettre de lecteur libre".into())
    }
    #[cfg(not(windows))]
    {
        let home = dirs::home_dir().ok_or("Dossier personnel introuvable")?;
        Ok(path_str(&home.join("Remotes").join(name)))
    }
}

fn fuse_available() -> bool {
    #[cfg(windows)]
    {
        // WinFsp installs its DLL here
        let pf = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".into());
        let pf2 = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".into());
        PathBuf::from(pf).join("WinFsp").exists() || PathBuf::from(pf2).join("WinFsp").exists()
    }
    #[cfg(not(windows))]
    {
        ["fusermount3", "fusermount"].iter().any(|b| {
            std::env::var_os("PATH")
                .map(|p| std::env::split_paths(&p).any(|d| d.join(b).exists()))
                .unwrap_or(false)
        }) || cfg!(target_os = "macos")
    }
}

#[cfg(unix)]
fn proc_mounts() -> Vec<(String, String, String)> {
    std::fs::read_to_string("/proc/mounts")
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let mut it = l.split_whitespace();
            Some((it.next()?.to_string(), unescape(it.next()?), it.next()?.to_string()))
        })
        .collect()
}

#[cfg(unix)]
fn unescape(s: &str) -> String {
    s.replace("\\040", " ").replace("\\011", "\t").replace("\\134", "\\")
}

fn is_mounted(mp: &str) -> bool {
    #[cfg(unix)]
    {
        proc_mounts().iter().any(|(_, m, _)| m == mp.trim_end_matches('/'))
    }
    #[cfg(windows)]
    {
        PathBuf::from(format!("{}\\", mp.trim_end_matches('\\'))).exists()
    }
}

#[cfg(unix)]
fn external_mounts() -> Vec<MountInfo> {
    proc_mounts()
        .into_iter()
        .filter(|(_, _, fs)| fs == "fuse.rclone")
        .map(|(dev, mp, _)| MountInfo {
            name: dev.trim_end_matches(':').split(':').next().unwrap_or(&dev).to_string(),
            remote: dev,
            mountpoint: mp,
            alive: true,
            external: true,
        })
        .collect()
}

#[cfg(unix)]
fn fuse_unmount(mp: &str) {
    for bin in ["fusermount3", "fusermount"] {
        if Command::new(bin).args(["-uz", mp]).stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false) {
            return;
        }
    }
    let _ = Command::new("umount").arg(mp).status();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Needs rclone + FUSE. Run with: cargo test -- --ignored rclone
    #[test]
    #[ignore]
    fn rclone_memory_mount() {
        let cfg = std::env::temp_dir().join(format!("kairn-rclone-{}.conf", std::process::id()));
        std::env::set_var("RCLONE_CONFIG", &cfg);
        let r = Rclone::default();
        assert!(r.info().available);
        r.create("kairn-test", "memory", HashMap::new()).unwrap();
        assert!(r.remotes().unwrap().iter().any(|x| x.name == "kairn-test" && x.kind == "memory"));
        let mp = std::env::temp_dir().join(format!("kairn-mnt-{}", std::process::id()));
        let info = r.mount("kairn-test", Some(path_str(&mp)), false, Some("writes".into())).unwrap();
        assert!(info.alive);
        std::fs::write(mp.join("hello.txt"), "hi").unwrap();
        assert_eq!(std::fs::read_to_string(mp.join("hello.txt")).unwrap(), "hi");
        assert!(r.mounts().iter().any(|m| m.name == "kairn-test"));
        r.unmount("kairn-test").unwrap();
        assert!(!is_mounted(&path_str(&mp)));
        r.delete("kairn-test").unwrap();
        let _ = std::fs::remove_file(cfg);
    }
}
