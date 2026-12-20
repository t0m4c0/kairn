import { api, type Entry, type Listing, type Place, type Drive, type Platform, type JobProgress, type Remote, type MountInfo, type RcloneInfo } from './api';
import { collator, category, joinPath } from './util';

// ------------------------------------------------------------------ settings

export interface Favorite { name: string; path: string }
export interface Settings {
  theme: 'dark' | 'light' | 'auto';
  accent: string;
  density: 'compact' | 'normal' | 'comfy';
  showHidden: boolean;
  foldersFirst: boolean;
  confirmDelete: boolean;
  nativeTitlebar: boolean;
  defaultView: 'grid' | 'list';
  iconSize: number;
  thumbnails: boolean;
  showPreview: boolean;
  singleClick: boolean;
  terminal: string;
  rclonePath: string;
  keepMounts: boolean;
  autoMount: string[];
  favorites: Favorite[];
  restoreTabs: boolean;
  session: { panes: string[][]; active: number[]; dual: boolean } | null;
  sidebarWidth: number;
  previewWidth: number;
  dualPane: boolean;
  recent: string[];
  tags: Record<string, string>;
  collapsed: Record<string, boolean>;
  openWith: Record<string, string>;
}

export const defaults: Settings = {
  theme: 'dark',
  accent: '#ff6a3d',
  density: 'normal',
  showHidden: false,
  foldersFirst: true,
  confirmDelete: true,
  nativeTitlebar: false,
  defaultView: 'grid',
  iconSize: 88,
  thumbnails: true,
  showPreview: true,
  singleClick: false,
  terminal: '',
  rclonePath: '',
  keepMounts: false,
  autoMount: [],
  favorites: [],
  restoreTabs: true,
  session: null,
  sidebarWidth: 232,
  previewWidth: 320,
  dualPane: false,
  recent: [],
  tags: {},
  collapsed: {},
  openWith: {},
};

export const TAG_COLORS = ['#ff5a5a', '#ff9f43', '#f7d046', '#4cd681', '#3dc4ff', '#9b7bff', '#ff6bd5', '#a0a8b5'];

// ------------------------------------------------------------------ tabs

export type SortKey = 'name' | 'size' | 'modified' | 'type';
export const TRASH = 'kairn://trash';

export class Tab {
  id = Math.random().toString(36).slice(2);
  path = $state('');
  listing = $state.raw<Listing | null>(null);
  entries = $state.raw<Entry[]>([]);
  loading = $state(false);
  error = $state<string | null>(null);
  selected = $state.raw<Set<string>>(new Set());
  anchor = $state<string | null>(null);
  focus = $state<string | null>(null);
  renaming = $state<string | null>(null);
  view = $state<'grid' | 'list'>('grid');
  sortKey = $state<SortKey>('name');
  sortDir = $state<1 | -1>(1);
  filter = $state('');
  search = $state<{ id: number; query: string; results: Entry[]; running: boolean; scanned?: number } | null>(null);
  history: string[] = [];
  hIndex = $state(-1);
  scrollTop = 0;
  private reqId = 0;

  constructor(path: string, view: 'grid' | 'list') {
    this.view = view;
    this.go(path);
  }

  get title() {
    if (this.path === TRASH) return 'Corbeille';
    if (this.search) return `🔍 ${this.search.query}`;
    const segs = this.listing?.segments;
    return segs?.length ? segs[segs.length - 1].name : this.path;
  }

  visible = $derived.by(() => {
    const src = this.search ? this.search.results : this.entries;
    const f = this.filter.trim().toLowerCase();
    const hidden = app.settings.showHidden;
    let list = src.filter((e) => (hidden || !e.isHidden) && (!f || e.name.toLowerCase().includes(f)));
    const k = this.sortKey;
    const d = this.sortDir;
    const ff = app.settings.foldersFirst;
    list.sort((a, b) => {
      if (ff && a.isDir !== b.isDir) return a.isDir ? -1 : 1;
      let r = 0;
      if (k === 'size') r = a.size - b.size;
      else if (k === 'modified') r = (a.modified ?? 0) - (b.modified ?? 0);
      else if (k === 'type') r = collator.compare(a.isDir ? '' : category(a) + a.ext, b.isDir ? '' : category(b) + b.ext);
      if (r === 0) r = collator.compare(a.name, b.name);
      return r * d;
    });
    return list;
  });

  async go(path: string, push = true) {
    if (push) {
      this.history = this.history.slice(0, this.hIndex + 1);
      this.history.push(path);
      this.hIndex = this.history.length - 1;
    }
    this.cancelSearch();
    this.search = null;
    this.filter = '';
    this.renaming = null;
    this.scrollTop = 0;
    const ok = await this.load(path, true);
    if (ok) app.pushRecent(this.path);
    app.syncWatch();
    app.persistSession();
  }

  async load(path = this.path, fresh = false) {
    const req = ++this.reqId;
    if (path === TRASH) {
      this.path = TRASH;
      this.listing = null;
      this.entries = [];
      this.selected = new Set();
      return true;
    }
    this.loading = true;
    try {
      const l = await api.listDir(path);
      if (req !== this.reqId) return false;
      this.listing = l;
      this.path = l.path;
      this.entries = l.entries;
      this.error = null;
      if (fresh) {
        this.selected = new Set();
        this.anchor = null;
        this.focus = null;
      } else {
        const names = new Set(l.entries.map((e) => e.path));
        const kept = [...this.selected].filter((p) => names.has(p));
        if (kept.length !== this.selected.size) this.selected = new Set(kept);
      }
      if (this.history[this.hIndex] !== l.path && this.hIndex >= 0) this.history[this.hIndex] = l.path;
      return true;
    } catch (e) {
      if (req !== this.reqId) return false;
      this.error = String(e);
      this.path = path;
      this.listing = null;
      this.entries = [];
      return false;
    } finally {
      if (req === this.reqId) this.loading = false;
    }
  }

  refresh() {
    if (this.search) return;
    return this.load(this.path);
  }
  get canBack() { return this.hIndex > 0; }
  get canForward() { return this.hIndex < this.history.length - 1; }
  back() { if (this.canBack) { this.hIndex--; this.go(this.history[this.hIndex], false); } }
  forward() { if (this.canForward) { this.hIndex++; this.go(this.history[this.hIndex], false); } }
  up() {
    if (this.search) { this.clearSearch(); return; }
    const p = this.listing?.parent;
    if (p) {
      const from = this.path;
      this.go(p).then(() => this.selectOnly(from));
    }
  }

  selectOnly(path: string | null) {
    this.selected = new Set(path ? [path] : []);
    this.anchor = path;
    this.focus = path;
  }
  toggle(path: string) {
    const s = new Set(this.selected);
    s.has(path) ? s.delete(path) : s.add(path);
    this.selected = s;
    this.anchor = path;
    this.focus = path;
  }
  selectRange(path: string, additive = false) {
    const list = this.visible;
    const a = list.findIndex((e) => e.path === (this.anchor ?? path));
    const b = list.findIndex((e) => e.path === path);
    if (a < 0 || b < 0) return this.selectOnly(path);
    const [lo, hi] = a < b ? [a, b] : [b, a];
    const s = additive ? new Set(this.selected) : new Set<string>();
    for (let i = lo; i <= hi; i++) s.add(list[i].path);
    this.selected = s;
    this.focus = path;
  }
  selectAll() { this.selected = new Set(this.visible.map((e) => e.path)); }
  invertSelection() { this.selected = new Set(this.visible.filter((e) => !this.selected.has(e.path)).map((e) => e.path)); }
  get selection(): Entry[] { return this.visible.filter((e) => this.selected.has(e.path)); }

  async startSearch(query: string, content = false) {
    if (!query.trim() || this.path === TRASH) return;
    this.cancelSearch();
    this.search = { id: -1, query, results: [], running: true };
    this.selected = new Set();
    const id = await api.search(this.path, { query, content, hidden: app.settings.showHidden, caseSensitive: false, maxResults: 5000 });
    if (this.search) this.search.id = id;
  }
  cancelSearch() {
    if (this.search?.running && this.search.id >= 0) api.cancelJob(this.search.id);
  }
  clearSearch() {
    this.cancelSearch();
    this.search = null;
    this.selected = new Set();
  }
}

export class Pane {
  tabs = $state<Tab[]>([]);
  active = $state(0);
  get tab(): Tab { return this.tabs[Math.min(this.active, this.tabs.length - 1)]; }
  constructor(paths: string[], active = 0) {
    this.tabs = paths.map((p) => new Tab(p, app.settings.defaultView));
    this.active = Math.min(active, this.tabs.length - 1);
  }
  open(path: string, background = false) {
    const t = new Tab(path, app.settings.defaultView);
    this.tabs.splice(this.active + 1, 0, t);
    if (!background) this.active = this.active + 1;
    app.syncWatch();
    return t;
  }
  close(i = this.active) {
    if (this.tabs.length === 1) {
      app.closedTabs.push(this.tabs[0].path);
      this.tabs[0].go(app.platform?.home ?? '/');
      return;
    }
    const [t] = this.tabs.splice(i, 1);
    t.cancelSearch();
    app.closedTabs.push(t.path);
    if (this.active >= this.tabs.length) this.active = this.tabs.length - 1;
    else if (i < this.active) this.active--;
    app.syncWatch();
    app.persistSession();
  }
  move(from: number, to: number) {
    if (from === to) return;
    const cur = this.tabs[this.active];
    const [t] = this.tabs.splice(from, 1);
    this.tabs.splice(to, 0, t);
    this.active = this.tabs.indexOf(cur);
  }
}

// ------------------------------------------------------------------ app

export interface Toast { id: number; kind: 'info' | 'ok' | 'error'; text: string; action?: { label: string; run: () => void } }
export interface Job { id: number; kind: string; label: string; progress: JobProgress | null }
export interface MenuItem { label?: string; icon?: any; shortcut?: string; danger?: boolean; disabled?: boolean; run?: () => void; separator?: boolean; children?: MenuItem[]; swatches?: { color: string; active: boolean; run: () => void }[] }

class App {
  settings = $state<Settings>({ ...defaults });
  ready = $state(false);
  platform = $state<Platform | null>(null);
  places = $state<Place[]>([]);
  drives = $state<Drive[]>([]);
  remotes = $state<Remote[]>([]);
  mounts = $state<MountInfo[]>([]);
  rclone = $state<RcloneInfo | null>(null);
  panes = $state<Pane[]>([]);
  activePane = $state(0);
  dual = $state(false);
  clipboard = $state<{ paths: string[]; mode: 'copy' | 'cut' } | null>(null);
  jobs = $state<Job[]>([]);
  toasts = $state<Toast[]>([]);
  menu = $state<{ x: number; y: number; items: MenuItem[] } | null>(null);
  modal = $state<{ type: string; props?: any } | null>(null);
  palette = $state(false);
  dragPaths = $state<string[] | null>(null);
  closedTabs: string[] = [];
  doneIds = new Set<number>();
  addJob(j: Job) {
    if (!this.doneIds.has(j.id)) this.jobs.push(j);
  }
  private saveTimer: any;
  private toastId = 0;

  get pane(): Pane { return this.panes[this.dual ? this.activePane : 0]; }
  get tab(): Tab { return this.pane.tab; }
  get sep() { return this.platform?.sep ?? '/'; }

  async init() {
    const [platform, saved] = await Promise.all([api.platform(), api.loadSettings().catch(() => null)]);
    this.platform = platform;
    if (saved && typeof saved === 'object') this.settings = { ...defaults, ...saved };
    if (!this.settings.favorites.length) {
      const pl = await api.places();
      this.settings.favorites = pl.filter((p) => ['home', 'desktop', 'documents', 'downloads'].includes(p.id)).map((p) => ({ name: p.name, path: p.path }));
    }
    const s = this.settings.session;
    if (this.settings.restoreTabs && s?.panes?.length) {
      this.panes = [new Pane(s.panes[0]?.length ? s.panes[0] : [platform.home], s.active?.[0] ?? 0), new Pane(s.panes[1]?.length ? s.panes[1] : [platform.home], s.active?.[1] ?? 0)];
      this.dual = !!s.dual;
    } else {
      this.panes = [new Pane([platform.home]), new Pane([platform.home])];
      this.dual = this.settings.dualPane;
    }
    this.ready = true;
    this.refreshSidebar();
    this.initRemotes();
    setInterval(() => this.refreshDrives(), 15000);
  }

  async refreshSidebar() {
    this.places = await api.places().catch(() => []);
    await this.refreshDrives();
  }
  async refreshDrives() {
    this.drives = await api.drives().catch(() => this.drives);
  }

  async initRemotes() {
    api.setKeepMounts(this.settings.keepMounts);
    this.rclone = await api.rcloneInfo(this.settings.rclonePath).catch(() => null);
    if (!this.rclone?.available) return;
    await this.refreshRemotes();
    for (const name of this.settings.autoMount) {
      if (this.remotes.some((r) => r.name === name) && !this.mounts.some((m) => m.name === name)) {
        api.rcloneMount(name, null, false).then(() => this.refreshRemotes()).catch((e) => this.toast(`Montage auto de ${name} : ${e}`, 'error'));
      }
    }
  }
  async refreshRemotes() {
    if (!this.rclone?.available) return;
    [this.remotes, this.mounts] = await Promise.all([api.rcloneRemotes().catch(() => []), api.rcloneMounts().catch(() => [])]);
    this.refreshDrives();
  }

  save() {
    clearTimeout(this.saveTimer);
    this.saveTimer = setTimeout(() => api.saveSettings($state.snapshot(this.settings)).catch(() => {}), 400);
  }

  persistSession() {
    if (!this.ready) return;
    this.settings.session = {
      panes: this.panes.map((p) => p.tabs.map((t) => (t.path === TRASH ? this.platform?.home ?? '/' : t.path))),
      active: this.panes.map((p) => p.active),
      dual: this.dual,
    };
    this.save();
  }

  pushRecent(path: string) {
    if (!path || path === TRASH) return;
    const r = this.settings.recent.filter((p) => p !== path);
    r.unshift(path);
    this.settings.recent = r.slice(0, 15);
  }

  syncWatch() {
    if (!this.ready) return;
    const dirs = new Set<string>();
    this.panes.forEach((p, i) => {
      if (i === 0 || this.dual) p.tabs.forEach((t) => t.path && t.path !== TRASH && dirs.add(t.path));
    });
    api.watch([...dirs]).catch(() => {});
  }

  onFsChanged(paths: string[]) {
    const set = new Set(paths);
    for (const p of this.panes) for (const t of p.tabs) if (set.has(t.path) && !t.search) t.refresh();
  }

  refreshAll() {
    for (const p of this.panes) for (const t of p.tabs) if (!t.search) t.refresh();
  }

  toast(text: string, kind: Toast['kind'] = 'info', action?: Toast['action'], ms = 4200) {
    const id = ++this.toastId;
    this.toasts.push({ id, kind, text, action });
    setTimeout(() => (this.toasts = this.toasts.filter((t) => t.id !== id)), kind === 'error' ? ms * 1.6 : ms);
  }

  openMenu(e: MouseEvent | { x: number; y: number }, items: MenuItem[]) {
    if ('preventDefault' in e) e.preventDefault();
    this.menu = { x: (e as any).clientX ?? e.x, y: (e as any).clientY ?? e.y, items };
  }

  // ---- dialogs (promise based)
  private resolver: ((v: any) => void) | null = null;
  ask<T = any>(type: string, props?: any): Promise<T> {
    this.resolver?.(null);
    this.modal = { type, props };
    return new Promise<T>((res) => (this.resolver = res));
  }
  closeModal(value: any = null) {
    const r = this.resolver;
    this.resolver = null;
    this.modal = null;
    r?.(value);
  }
  prompt(title: string, value = '', opts: { label?: string; selectStem?: boolean; ok?: string } = {}) {
    return this.ask<string | null>('prompt', { title, value, ...opts });
  }
  confirm(title: string, message: string, opts: { ok?: string; danger?: boolean } = {}) {
    return this.ask<boolean>('confirm', { title, message, ...opts }).then((v) => !!v);
  }

  // ---- file actions
  async open(e: Entry, tab = this.tab, newTab = false) {
    if (e.isDir) {
      if (newTab) this.pane.open(e.path, true);
      else tab.go(e.path);
      return;
    }
    const custom = this.settings.openWith[e.ext];
    try {
      if (custom) await api.openWith(e.path, custom);
      else await api.openPath(e.path);
    } catch (err) {
      this.toast(`Impossible d'ouvrir : ${err}`, 'error');
    }
  }

  copy(paths: string[], mode: 'copy' | 'cut') {
    if (!paths.length) return;
    this.clipboard = { paths, mode };
    this.toast(`${paths.length} élément${paths.length > 1 ? 's' : ''} ${mode === 'cut' ? 'coupé' : 'copié'}${paths.length > 1 ? 's' : ''}`, 'info', undefined, 1800);
  }

  async paste(dest = this.tab.path) {
    const c = this.clipboard;
    if (!c || dest === TRASH) return;
    await this.transfer(c.paths, dest, c.mode === 'cut' ? 'move' : 'copy');
    if (c.mode === 'cut') this.clipboard = null;
  }

  async transfer(paths: string[], dest: string, mode: 'copy' | 'move') {
    const destNames = new Set((this.panes.flatMap((p) => p.tabs).find((t) => t.path === dest)?.entries ?? []).map((e) => e.name));
    const conflicts = paths.filter((p) => destNames.has(p.split(/[\\/]/).pop()!) && !this.sameDir(p, dest));
    let conflict: 'rename' | 'overwrite' | 'skip' = 'rename';
    if (conflicts.length) {
      const r = await this.ask<'rename' | 'overwrite' | 'skip' | null>('conflict', { count: conflicts.length, names: conflicts.slice(0, 5).map((p) => p.split(/[\\/]/).pop()) });
      if (!r) return;
      conflict = r;
    }
    const id = await api.transfer(paths, dest, mode, conflict);
    this.addJob({ id, kind: mode, label: `${mode === 'move' ? 'Déplacement' : 'Copie'} de ${paths.length} élément${paths.length > 1 ? 's' : ''}`, progress: null });
  }

  sameDir(p: string, dir: string) {
    const i = Math.max(p.lastIndexOf('/'), p.lastIndexOf('\\'));
    const parent = p.slice(0, i) || '/';
    return parent === dir || parent + this.sep === dir;
  }

  async trash(paths: string[], permanent = false) {
    if (!paths.length) return;
    const n = paths.length;
    const what = n === 1 ? `« ${paths[0].split(/[\\/]/).pop()} »` : `${n} éléments`;
    if (permanent || this.settings.confirmDelete) {
      const ok = await this.confirm(
        permanent ? 'Supprimer définitivement ?' : 'Mettre à la corbeille ?',
        permanent ? `${what} sera supprimé${n > 1 ? 's' : ''} définitivement. Cette action est irréversible.` : `${what} ${n > 1 ? 'seront déplacés' : 'sera déplacé'} vers la corbeille.`,
        { ok: permanent ? 'Supprimer' : 'Corbeille', danger: true },
      );
      if (!ok) return;
    }
    try {
      await api.delete(paths, permanent);
      this.toast(permanent ? `${what} supprimé${n > 1 ? 's' : ''}` : `${what} → corbeille`, 'ok', permanent ? undefined : { label: 'Voir', run: () => this.tab.go(TRASH) });
      this.refreshAll();
    } catch (e) {
      this.toast(String(e), 'error');
    }
  }

  async newFolder(tab = this.tab) {
    if (tab.path === TRASH || tab.search) return;
    const name = await this.prompt('Nouveau dossier', 'Nouveau dossier', { label: 'Nom du dossier', ok: 'Créer' });
    if (!name) return;
    try {
      const p = await api.createDir(tab.path, name);
      await tab.refresh();
      tab.selectOnly(p);
    } catch (e) { this.toast(String(e), 'error'); }
  }

  async newFile(tab = this.tab) {
    if (tab.path === TRASH || tab.search) return;
    const name = await this.prompt('Nouveau fichier', 'nouveau.txt', { label: 'Nom du fichier', selectStem: true, ok: 'Créer' });
    if (!name) return;
    try {
      const p = await api.createFile(tab.path, name);
      await tab.refresh();
      tab.selectOnly(p);
    } catch (e) { this.toast(String(e), 'error'); }
  }

  async renameCommit(tab: Tab, path: string, name: string) {
    if (tab.renaming !== path) return; // already committed / cancelled
    tab.renaming = null;
    const old = path.split(/[\\/]/).pop();
    if (!name.trim() || name === old) return;
    try {
      const np = await api.rename(path, name);
      if (this.settings.tags[path]) { this.settings.tags[np] = this.settings.tags[path]; delete this.settings.tags[path]; this.save(); }
      await tab.refresh();
      tab.selectOnly(np);
    } catch (e) { this.toast(String(e), 'error'); }
  }

  startRename(tab = this.tab) {
    const sel = tab.selection;
    if (sel.length > 1) return this.ask('batchRename', { entries: sel, tab });
    if (sel.length === 1) tab.renaming = sel[0].path;
  }

  async compress(paths: string[], dir: string) {
    if (!paths.length) return;
    const base = paths.length === 1 ? paths[0].split(/[\\/]/).pop()! : 'Archive';
    const name = await this.prompt('Compresser en ZIP', `${base}.zip`, { label: "Nom de l'archive", selectStem: true, ok: 'Compresser' });
    if (!name) return;
    const id = await api.compress(paths, joinPath(dir, name.endsWith('.zip') ? name : name + '.zip', this.sep));
    this.addJob({ id, kind: 'compress', label: `Compression → ${name}`, progress: null });
  }

  async extract(path: string, dir: string) {
    const id = await api.extract(path, dir);
    this.addJob({ id, kind: 'extract', label: `Extraction de ${path.split(/[\\/]/).pop()}`, progress: null });
  }

  addFavorite(path: string, name?: string) {
    if (this.settings.favorites.some((f) => f.path === path)) return;
    this.settings.favorites.push({ name: name ?? (path.split(/[\\/]/).filter(Boolean).pop() || path), path });
    this.save();
    this.toast('Ajouté aux favoris', 'ok', undefined, 1600);
  }
  removeFavorite(path: string) {
    this.settings.favorites = this.settings.favorites.filter((f) => f.path !== path);
    this.save();
  }
  isFavorite(path: string) { return this.settings.favorites.some((f) => f.path === path); }

  setTag(paths: string[], color: string | null) {
    for (const p of paths) {
      if (color) this.settings.tags[p] = color;
      else delete this.settings.tags[p];
    }
    this.save();
  }

  async openTerminal(dir = this.tab.path) {
    try { await api.openTerminal(dir, this.settings.terminal || undefined); } catch (e) { this.toast(String(e), 'error'); }
  }

  async copyText(text: string, what = 'Chemin') {
    try {
      const { writeText } = await import('@tauri-apps/plugin-clipboard-manager');
      await writeText(text);
      this.toast(`${what} copié`, 'ok', undefined, 1500);
    } catch (e) { this.toast(String(e), 'error'); }
  }

  setDual(v: boolean) {
    this.dual = v;
    if (!v) this.activePane = 0;
    this.syncWatch();
    this.persistSession();
  }

  reopenClosed() {
    const p = this.closedTabs.pop();
    if (p) this.pane.open(p);
  }

  async mountRemote(name: string, navigate = true) {
    const existing = this.mounts.find((m) => m.name === name);
    if (existing) { if (navigate) this.tab.go(existing.mountpoint); return; }
    if (this.rclone && !this.rclone.fuse) {
      this.toast(this.rclone.os === 'windows' ? 'WinFsp est requis pour monter des disques : https://winfsp.dev' : 'FUSE est requis (paquet fuse3)', 'error');
      return;
    }
    this.toast(`Montage de ${name}…`, 'info', undefined, 2000);
    try {
      const m = await api.rcloneMount(name, null, false);
      await this.refreshRemotes();
      this.toast(`${name} monté sur ${m.mountpoint}`, 'ok');
      if (navigate) this.tab.go(m.mountpoint);
    } catch (e) { this.toast(String(e), 'error'); }
  }

  async unmountRemote(name: string) {
    try {
      const m = this.mounts.find((x) => x.name === name);
      for (const p of this.panes) for (const t of p.tabs) if (m && t.path.startsWith(m.mountpoint)) t.go(this.platform?.home ?? '/');
      await api.rcloneUnmount(name);
      await this.refreshRemotes();
      this.toast(`${name} démonté`, 'ok', undefined, 1800);
    } catch (e) { this.toast(String(e), 'error'); }
  }
}

export const app = new App();
