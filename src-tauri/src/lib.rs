mod fsops;
mod jobs;
mod remotes;
mod search;
mod system;
mod watcher;

use fsops::Res;
use jobs::{Conflict, JobSpec, Jobs};
use remotes::Rclone;
use std::collections::HashMap;
use tauri::{AppHandle, Manager, State};
use watcher::Watcher;

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Res<T> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

// ------------------------------------------------------------ filesystem

#[tauri::command]
async fn list_dir(path: String) -> Res<fsops::Listing> {
    blocking(move || fsops::list_dir(&path)).await
}

#[tauri::command]
async fn stat(path: String) -> Res<Option<fsops::Entry>> {
    blocking(move || Ok(fsops::make_entry(&fsops::normalize(&path)))).await
}

#[tauri::command]
async fn create_dir(parent: String, name: String) -> Res<String> {
    blocking(move || fsops::create_dir(&parent, &name)).await
}

#[tauri::command]
async fn create_file(parent: String, name: String) -> Res<String> {
    blocking(move || fsops::create_file(&parent, &name)).await
}

#[tauri::command]
async fn rename(path: String, new_name: String) -> Res<String> {
    blocking(move || fsops::rename(&path, &new_name)).await
}

#[tauri::command]
async fn batch_rename(items: Vec<(String, String)>) -> Res<Vec<Result<String, String>>> {
    blocking(move || Ok(items.iter().map(|(p, n)| fsops::rename(p, n)).collect())).await
}

#[tauri::command]
async fn delete(paths: Vec<String>, permanent: bool) -> Res<()> {
    blocking(move || fsops::delete(&paths, permanent)).await
}

#[tauri::command]
async fn dir_size(path: String, max_ms: Option<u64>) -> Res<fsops::DirSize> {
    blocking(move || Ok(fsops::dir_size(&path, max_ms))).await
}

#[tauri::command]
async fn read_text(path: String, max: Option<usize>) -> Res<fsops::TextPreview> {
    blocking(move || fsops::read_text(&path, max.unwrap_or(256 * 1024))).await
}

#[tauri::command]
async fn write_text(path: String, content: String) -> Res<()> {
    blocking(move || fsops::write_text(&path, &content)).await
}

#[tauri::command]
async fn hash_file(path: String) -> Res<String> {
    blocking(move || fsops::hash_file(&path)).await
}

#[tauri::command]
async fn props(path: String) -> Res<fsops::Props> {
    blocking(move || fsops::props(&path)).await
}

#[tauri::command]
async fn set_mode(path: String, mode: u32) -> Res<()> {
    blocking(move || fsops::set_mode(&path, mode)).await
}

#[tauri::command]
fn path_exists(path: String) -> bool {
    fsops::normalize(&path).exists()
}

#[tauri::command]
fn is_archive(path: String) -> bool {
    jobs::archive_kind(&fsops::normalize(&path)).is_some()
}

// ------------------------------------------------------------ jobs

#[tauri::command]
fn transfer(app: AppHandle, jobs: State<Jobs>, sources: Vec<String>, dest: String, mode: String, conflict: Conflict) -> u64 {
    jobs::spawn(app, &jobs, JobSpec::Transfer { sources, dest, mv: mode == "move", conflict })
}

#[tauri::command]
fn compress(app: AppHandle, jobs: State<Jobs>, sources: Vec<String>, out: String) -> u64 {
    jobs::spawn(app, &jobs, JobSpec::Compress { sources, out })
}

#[tauri::command]
fn extract(app: AppHandle, jobs: State<Jobs>, archive: String, dest: String) -> u64 {
    jobs::spawn(app, &jobs, JobSpec::Extract { archive, dest })
}

#[tauri::command]
fn search(app: AppHandle, root: String, opts: search::SearchOpts) -> u64 {
    search::start(app, root, opts)
}

#[tauri::command]
fn cancel_job(jobs: State<Jobs>, id: u64) {
    jobs.cancel(id)
}

// ------------------------------------------------------------ system

#[tauri::command]
fn platform() -> system::Platform {
    system::platform()
}

#[tauri::command]
fn places() -> Vec<system::Place> {
    system::places()
}

#[tauri::command]
async fn drives() -> Res<Vec<system::Drive>> {
    blocking(|| Ok(system::drives())).await
}

#[tauri::command]
async fn free_space(path: String) -> Res<Option<(u64, u64)>> {
    blocking(move || Ok(system::free_space(&path))).await
}

#[tauri::command]
fn open_path(path: String) -> Res<()> {
    tauri_plugin_opener::open_path(fsops::normalize(&path), None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_with(path: String, program: String) -> Res<()> {
    system::open_with(&path, &program)
}

#[tauri::command]
fn open_terminal(dir: String, terminal: Option<String>) -> Res<()> {
    system::open_terminal(&dir, terminal)
}

#[tauri::command]
fn watch(app: AppHandle, watcher: State<Watcher>, dirs: Vec<String>) {
    watcher.set(&app, dirs)
}

#[tauri::command]
async fn trash_list() -> Res<Vec<system::TrashEntry>> {
    blocking(system::trash_list).await
}

#[tauri::command]
async fn trash_restore(ids: Vec<String>) -> Res<()> {
    blocking(move || system::trash_restore(&ids)).await
}

#[tauri::command]
async fn trash_purge(ids: Option<Vec<String>>) -> Res<()> {
    blocking(move || system::trash_purge(ids)).await
}

#[tauri::command]
fn load_settings() -> serde_json::Value {
    system::load_settings()
}

#[tauri::command]
fn save_settings(settings: serde_json::Value) -> Res<()> {
    system::save_settings(&settings)
}

// ------------------------------------------------------------ rclone

#[tauri::command]
async fn rclone_info(app: AppHandle, path: Option<String>) -> Res<remotes::RcloneInfo> {
    blocking(move || {
        let r = app.state::<Rclone>();
        *r.custom_path.lock() = path;
        Ok(r.info())
    })
    .await
}

#[tauri::command]
async fn rclone_remotes(app: AppHandle) -> Res<Vec<remotes::Remote>> {
    blocking(move || app.state::<Rclone>().remotes()).await
}

#[tauri::command]
async fn rclone_create(app: AppHandle, name: String, kind: String, params: HashMap<String, String>) -> Res<()> {
    blocking(move || app.state::<Rclone>().create(&name, &kind, params)).await
}

#[tauri::command]
fn rclone_cancel_create(rclone: State<Rclone>) {
    rclone.cancel_create()
}

#[tauri::command]
async fn rclone_delete(app: AppHandle, name: String) -> Res<()> {
    blocking(move || app.state::<Rclone>().delete(&name)).await
}

#[tauri::command]
async fn rclone_about(app: AppHandle, name: String) -> Res<serde_json::Value> {
    blocking(move || app.state::<Rclone>().about(&name)).await
}

#[tauri::command]
async fn rclone_mount(app: AppHandle, name: String, mountpoint: Option<String>, read_only: bool, cache_mode: Option<String>) -> Res<remotes::MountInfo> {
    blocking(move || app.state::<Rclone>().mount(&name, mountpoint, read_only, cache_mode)).await
}

#[tauri::command]
async fn rclone_unmount(app: AppHandle, name: String) -> Res<()> {
    blocking(move || app.state::<Rclone>().unmount(&name)).await
}

#[tauri::command]
async fn rclone_mounts(app: AppHandle) -> Res<Vec<remotes::MountInfo>> {
    blocking(move || Ok(app.state::<Rclone>().mounts())).await
}

/// Set by the UI: keep rclone mounts alive after Kairn exits.
#[tauri::command]
fn set_keep_mounts(keep: State<KeepMounts>, value: bool) {
    keep.0.store(value, std::sync::atomic::Ordering::SeqCst);
}

#[derive(Default)]
struct KeepMounts(std::sync::atomic::AtomicBool);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(Jobs::default())
        .manage(Rclone::default())
        .manage(Watcher::default())
        .manage(KeepMounts::default())
        .invoke_handler(tauri::generate_handler![
            list_dir, stat, create_dir, create_file, rename, batch_rename, delete, dir_size,
            read_text, write_text, hash_file, props, set_mode, path_exists, is_archive,
            transfer, compress, extract, search, cancel_job,
            platform, places, drives, free_space, open_path, open_with, open_terminal, watch,
            trash_list, trash_restore, trash_purge, load_settings, save_settings,
            rclone_info, rclone_remotes, rclone_create, rclone_cancel_create, rclone_delete,
            rclone_about, rclone_mount, rclone_unmount, rclone_mounts, set_keep_mounts
        ])
        .build(tauri::generate_context!())
        .expect("error while building Kairn");

    app.run(|handle, event| {
        if let tauri::RunEvent::Exit = event {
            let keep = handle.state::<KeepMounts>().0.load(std::sync::atomic::Ordering::SeqCst);
            if !keep {
                handle.state::<Rclone>().unmount_all();
            }
        }
    });
}
