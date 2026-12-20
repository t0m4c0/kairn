import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

export interface Entry {
  name: string;
  path: string;
  isDir: boolean;
  isSymlink: boolean;
  isHidden: boolean;
  size: number;
  modified: number | null;
  created: number | null;
  ext: string;
  readonly: boolean;
}
export interface Segment { name: string; path: string }
export interface Listing { path: string; parent: string | null; segments: Segment[]; entries: Entry[] }
export interface Place { id: string; name: string; path: string }
export interface Drive { name: string; path: string; fs: string; total: number; free: number; removable: boolean; kind: string; remote: boolean }
export interface Platform { os: string; sep: string; home: string; version: string }
export interface DirSize { size: number; files: number; dirs: number; partial: boolean }
export interface TextPreview { text: string; truncated: boolean; binary: boolean }
export interface Props { entry: Entry; accessed: number | null; mode: number | null; owner: string | null; linkTarget: string | null }
export interface TrashEntry { id: string; name: string; originalParent: string; deleted: number }
export interface JobProgress { id: number; kind: string; bytesDone: number; bytesTotal: number; itemsDone: number; itemsTotal: number; current: string }
export interface JobDone { id: number; kind: string; ok: boolean; cancelled: boolean; error: string | null; output: string[]; skipped: number }
export interface RcloneInfo { available: boolean; version: string; path: string; fuse: boolean; os: string }
export interface Remote { name: string; kind: string }
export interface MountInfo { name: string; remote: string; mountpoint: string; alive: boolean; external: boolean }
export interface SearchOpts { query: string; content: boolean; hidden: boolean; caseSensitive: boolean; maxResults?: number }
export type Conflict = 'rename' | 'overwrite' | 'skip';

export const api = {
  listDir: (path: string) => invoke<Listing>('list_dir', { path }),
  stat: (path: string) => invoke<Entry | null>('stat', { path }),
  createDir: (parent: string, name: string) => invoke<string>('create_dir', { parent, name }),
  createFile: (parent: string, name: string) => invoke<string>('create_file', { parent, name }),
  rename: (path: string, newName: string) => invoke<string>('rename', { path, newName }),
  batchRename: (items: [string, string][]) => invoke<({ Ok: string } | { Err: string })[]>('batch_rename', { items }),
  delete: (paths: string[], permanent: boolean) => invoke<void>('delete', { paths, permanent }),
  dirSize: (path: string, maxMs?: number) => invoke<DirSize>('dir_size', { path, maxMs: maxMs ?? null }),
  readText: (path: string, max?: number) => invoke<TextPreview>('read_text', { path, max }),
  writeText: (path: string, content: string) => invoke<void>('write_text', { path, content }),
  hashFile: (path: string) => invoke<string>('hash_file', { path }),
  props: (path: string) => invoke<Props>('props', { path }),
  setMode: (path: string, mode: number) => invoke<void>('set_mode', { path, mode }),
  pathExists: (path: string) => invoke<boolean>('path_exists', { path }),
  isArchive: (path: string) => invoke<boolean>('is_archive', { path }),

  transfer: (sources: string[], dest: string, mode: 'copy' | 'move', conflict: Conflict) =>
    invoke<number>('transfer', { sources, dest, mode, conflict }),
  compress: (sources: string[], out: string) => invoke<number>('compress', { sources, out }),
  extract: (archive: string, dest: string) => invoke<number>('extract', { archive, dest }),
  search: (root: string, opts: SearchOpts) => invoke<number>('search', { root, opts }),
  cancelJob: (id: number) => invoke<void>('cancel_job', { id }),

  platform: () => invoke<Platform>('platform'),
  places: () => invoke<Place[]>('places'),
  drives: () => invoke<Drive[]>('drives'),
  freeSpace: (path: string) => invoke<[number, number] | null>('free_space', { path }),
  openPath: (path: string) => invoke<void>('open_path', { path }),
  openWith: (path: string, program: string) => invoke<void>('open_with', { path, program }),
  openTerminal: (dir: string, terminal?: string) => invoke<void>('open_terminal', { dir, terminal }),
  watch: (dirs: string[]) => invoke<void>('watch', { dirs }),
  trashList: () => invoke<TrashEntry[]>('trash_list'),
  trashRestore: (ids: string[]) => invoke<void>('trash_restore', { ids }),
  trashPurge: (ids?: string[]) => invoke<void>('trash_purge', { ids: ids ?? null }),
  loadSettings: () => invoke<any>('load_settings'),
  saveSettings: (settings: any) => invoke<void>('save_settings', { settings }),

  rcloneInfo: (path?: string) => invoke<RcloneInfo>('rclone_info', { path: path || null }),
  rcloneRemotes: () => invoke<Remote[]>('rclone_remotes'),
  rcloneCreate: (name: string, kind: string, params: Record<string, string>) => invoke<void>('rclone_create', { name, kind, params }),
  rcloneCancelCreate: () => invoke<void>('rclone_cancel_create'),
  rcloneDelete: (name: string) => invoke<void>('rclone_delete', { name }),
  rcloneAbout: (name: string) => invoke<any>('rclone_about', { name }),
  rcloneMount: (name: string, mountpoint: string | null, readOnly: boolean, cacheMode?: string) =>
    invoke<MountInfo>('rclone_mount', { name, mountpoint, readOnly, cacheMode: cacheMode ?? null }),
  rcloneUnmount: (name: string) => invoke<void>('rclone_unmount', { name }),
  rcloneMounts: () => invoke<MountInfo[]>('rclone_mounts'),
  setKeepMounts: (value: boolean) => invoke<void>('set_keep_mounts', { value }),
};

export function on<T>(event: string, cb: (payload: T) => void): Promise<UnlistenFn> {
  return listen<T>(event, (e) => cb(e.payload));
}
