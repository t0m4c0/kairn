import type { Entry } from './api';

export function fmtSize(n: number | null | undefined, digits = 1): string {
  if (n == null || isNaN(n)) return '—';
  if (n < 1024) return `${n} o`;
  const u = ['Ko', 'Mo', 'Go', 'To', 'Po'];
  let i = -1;
  let v = n;
  do { v /= 1024; i++; } while (v >= 1024 && i < u.length - 1);
  return `${v.toFixed(v >= 100 ? 0 : digits)} ${u[i]}`;
}

const dtf = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });
const df = new Intl.DateTimeFormat(undefined, { day: '2-digit', month: 'short', year: 'numeric' });
const tf = new Intl.DateTimeFormat(undefined, { hour: '2-digit', minute: '2-digit' });

export function fmtDate(ms: number | null | undefined, full = false): string {
  if (!ms) return '—';
  const d = new Date(ms);
  if (full) return dtf.format(d);
  const now = new Date();
  if (d.toDateString() === now.toDateString()) return `Aujourd'hui ${tf.format(d)}`;
  const y = new Date(now); y.setDate(now.getDate() - 1);
  if (d.toDateString() === y.toDateString()) return `Hier ${tf.format(d)}`;
  return df.format(d);
}

export function fmtMode(mode: number | null): string {
  if (mode == null) return '—';
  const r = (m: number) => (m & 4 ? 'r' : '-') + (m & 2 ? 'w' : '-') + (m & 1 ? 'x' : '-');
  return r((mode >> 6) & 7) + r((mode >> 3) & 7) + r(mode & 7) + `  (${(mode & 0o777).toString(8)})`;
}

export type Category = 'folder' | 'image' | 'video' | 'audio' | 'archive' | 'code' | 'text' | 'pdf' | 'doc' | 'sheet' | 'slide' | 'exec' | 'font' | 'disk' | 'model' | 'file';

const cats: Record<string, Category> = {};
const reg = (c: Category, exts: string) => exts.split(' ').forEach((e) => (cats[e] = c));
reg('image', 'png jpg jpeg gif webp bmp svg ico tif tiff avif heic heif raw cr2 nef psd xcf kra');
reg('video', 'mp4 mkv webm avi mov wmv flv m4v mpg mpeg 3gp ogv ts');
reg('audio', 'mp3 wav flac ogg oga m4a aac opus wma aiff mid midi');
reg('archive', 'zip rar 7z tar gz tgz bz2 xz zst lz4 cab jar war cbz cbr');
reg('code', 'js mjs cjs ts tsx jsx svelte vue rs py rb go java kt c h cpp hpp cc cs php swift lua sh bash zsh fish ps1 bat cmd sql html htm css scss sass less json jsonc yaml yml toml xml ini cfg conf gradle cmake makefile dockerfile r dart zig nim ex exs erl hs ml clj scala pl glsl hlsl wgsl uproject uplugin gd');
reg('text', 'txt md markdown rst log csv tsv nfo srt vtt tex org adoc env gitignore');
reg('pdf', 'pdf');
reg('doc', 'doc docx odt rtf pages epub');
reg('sheet', 'xls xlsx ods numbers');
reg('slide', 'ppt pptx odp key');
reg('exec', 'exe msi appimage deb rpm dmg apk flatpakref run bin elf');
reg('font', 'ttf otf woff woff2');
reg('disk', 'iso img vhd vhdx vmdk qcow2');
reg('model', 'obj fbx gltf glb blend stl 3ds dae uasset umap');

export function category(e: Pick<Entry, 'isDir' | 'ext'>): Category {
  if (e.isDir) return 'folder';
  return cats[e.ext] ?? 'file';
}

export const catColor: Record<Category, string> = {
  folder: 'var(--c-folder)',
  image: '#c38bff',
  video: '#ff6b8b',
  audio: '#ffb547',
  archive: '#d8a26b',
  code: '#5ee0c0',
  text: '#9fb3c8',
  pdf: '#ff6a4d',
  doc: '#5b9dff',
  sheet: '#4fd18b',
  slide: '#ff9454',
  exec: '#e86bff',
  font: '#f4d35e',
  disk: '#8fa6bf',
  model: '#68d6ff',
  file: '#8a96a8',
};

export const catLabel: Record<Category, string> = {
  folder: 'Dossier', image: 'Image', video: 'Vidéo', audio: 'Audio', archive: 'Archive', code: 'Code source',
  text: 'Texte', pdf: 'PDF', doc: 'Document', sheet: 'Tableur', slide: 'Présentation', exec: 'Exécutable',
  font: 'Police', disk: 'Image disque', model: 'Modèle 3D', file: 'Fichier',
};

export function typeLabel(e: Entry): string {
  if (e.isDir) return 'Dossier';
  const c = category(e);
  return e.ext ? `${catLabel[c] === 'Fichier' ? 'Fichier' : catLabel[c]} ${e.ext.toUpperCase()}` : 'Fichier';
}

export function previewable(e: Entry): 'image' | 'video' | 'audio' | 'pdf' | 'text' | null {
  if (e.isDir) return null;
  const c = category(e);
  if (c === 'image' && !['psd', 'xcf', 'kra', 'raw', 'cr2', 'nef', 'heic', 'heif', 'tif', 'tiff'].includes(e.ext)) return 'image';
  if (c === 'video' && ['mp4', 'webm', 'ogv', 'm4v', 'mov', 'mkv'].includes(e.ext)) return 'video';
  if (c === 'audio' && ['mp3', 'wav', 'ogg', 'oga', 'flac', 'm4a', 'aac', 'opus'].includes(e.ext)) return 'audio';
  if (c === 'pdf') return 'pdf';
  if (c === 'code' || c === 'text' || e.ext === '' ) return 'text';
  return null;
}

/** Natural, case-insensitive comparison ("file2" < "file10"). */
export const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' });

export function joinPath(dir: string, name: string, sep: string): string {
  return dir.endsWith(sep) || dir.endsWith('/') ? dir + name : dir + sep + name;
}

export function baseName(p: string): string {
  const parts = p.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] ?? p;
}

export function dirName(p: string): string {
  const i = Math.max(p.lastIndexOf('/'), p.lastIndexOf('\\'));
  if (i <= 0) return p.slice(0, 1) === '/' ? '/' : p;
  const d = p.slice(0, i);
  return /^[A-Za-z]:$/.test(d) ? d + '\\' : d;
}

export function debounce<T extends (...a: any[]) => void>(fn: T, ms: number): T {
  let t: ReturnType<typeof setTimeout> | undefined;
  return ((...a: any[]) => {
    clearTimeout(t);
    t = setTimeout(() => fn(...a), ms);
  }) as T;
}
