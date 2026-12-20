// Demo mode: lets the UI run in a plain browser (`npm run dev`) with a fake filesystem.
// Used for UI development and README screenshots. Never loaded inside the Tauri app.
import { mockIPC, mockWindows, mockConvertFileSrc } from '@tauri-apps/api/mocks';

const HOME = '/home/demo';
const now = Date.now();
const day = 86400000;
type F = { name: string; dir?: boolean; size?: number; age?: number; hidden?: boolean };
const tree: Record<string, F[]> = {
  [HOME]: [
    { name: 'Bureau', dir: true }, { name: 'Documents', dir: true }, { name: 'Téléchargements', dir: true }, { name: 'Images', dir: true },
    { name: 'Musique', dir: true }, { name: 'Vidéos', dir: true }, { name: 'Projets', dir: true }, { name: 'Remotes', dir: true },
    { name: '.config', dir: true, hidden: true }, { name: '.bashrc', size: 3771, hidden: true },
    { name: 'notes.md', size: 4210, age: 0.1 }, { name: 'budget-2027.xlsx', size: 48230, age: 2 }, { name: 'cv-malik.pdf', size: 182340, age: 12 },
  ],
  [`${HOME}/Projets`]: [
    { name: 'kairn', dir: true, age: 0 }, { name: 'archange-unreal', dir: true, age: 3 }, { name: 'site-portfolio', dir: true, age: 20 },
    { name: 'synthwave-shader.glsl', size: 8120, age: 1 }, { name: 'roadmap.md', size: 2210, age: 0.3 }, { name: 'logo-v3.svg', size: 6400, age: 4 },
    { name: 'build-2026-12.tar.gz', size: 734003200, age: 6 }, { name: 'demo-reel.mp4', size: 1288490188, age: 9 }, { name: 'ambient-loop.flac', size: 38200000, age: 14 },
    { name: 'concept-art.png', size: 4200000, age: 2 }, { name: 'server.rs', size: 18230, age: 0.05 }, { name: 'config.toml', size: 920, age: 5 },
    { name: 'presentation.pptx', size: 9800000, age: 30 }, { name: 'model-ship.glb', size: 21000000, age: 11 }, { name: 'installer.AppImage', size: 98000000, age: 40 },
    { name: 'fonts.zip', size: 5600000, age: 60 }, { name: 'README.txt', size: 1200, age: 90 }, { name: 'backup.iso', size: 4700000000, age: 120 },
  ],
};

function entry(dir: string, f: F) {
  const ext = f.dir ? '' : (f.name.includes('.') ? f.name.split('.').pop()!.toLowerCase() : '');
  return {
    name: f.name, path: `${dir}/${f.name}`, isDir: !!f.dir, isSymlink: false, isHidden: !!f.hidden, size: f.size ?? 0,
    modified: now - (f.age ?? Math.random() * 30) * day, created: now - 200 * day, ext, readonly: false,
  };
}

function list(path: string) {
  const p = path.replace(/\/+$/, '') || '/';
  const files = tree[p] ?? [{ name: 'exemple.txt', size: 1024 }, { name: 'dossier', dir: true }];
  const segs = p.split('/').filter(Boolean);
  const segments = [{ name: '/', path: '/' }, ...segs.map((s, i) => ({ name: s, path: '/' + segs.slice(0, i + 1).join('/') }))];
  return { path: p, parent: p === '/' ? null : '/' + segs.slice(0, -1).join('/'), segments, entries: files.map((f) => entry(p, f)) };
}

const q = new URLSearchParams(location.search);
let settings: any = {
  theme: q.get('theme') ?? 'dark',
  defaultView: q.get('view') ?? 'grid',
  accent: q.get('accent') ? '#' + q.get('accent') : '#ff6a3d',
  session: { panes: [[q.get('path') ?? HOME, `${HOME}/Documents`], [`${HOME}/Projets`]], active: [0, 0], dual: q.has('dual') },
  tags: { [`${HOME}/Projets/roadmap.md`]: '#3dc4ff', [`${HOME}/Projets/kairn`]: '#ff9f43', [`${HOME}/Projets/concept-art.png`]: '#9b7bff' },
};

mockWindows('main');
mockConvertFileSrc('linux');
mockIPC((cmd, args: any) => {
  switch (cmd) {
    case 'platform': return { os: 'linux', sep: '/', home: HOME, version: '0.1.0' };
    case 'load_settings': return settings;
    case 'save_settings': settings = args.settings; return null;
    case 'places': return [
      { id: 'home', name: 'Dossier personnel', path: HOME }, { id: 'desktop', name: 'Bureau', path: `${HOME}/Bureau` },
      { id: 'documents', name: 'Documents', path: `${HOME}/Documents` }, { id: 'downloads', name: 'Téléchargements', path: `${HOME}/Téléchargements` },
      { id: 'pictures', name: 'Images', path: `${HOME}/Images` }, { id: 'music', name: 'Musique', path: `${HOME}/Musique` }, { id: 'videos', name: 'Vidéos', path: `${HOME}/Vidéos` },
    ];
    case 'drives': return [
      { name: 'Système', path: '/', fs: 'ext4', total: 3.7e12, free: 5.4e11, removable: false, kind: 'SSD', remote: false },
      { name: 'DATA', path: '/mnt/data', fs: 'btrfs', total: 8e12, free: 3.1e12, removable: false, kind: 'HDD', remote: false },
      { name: 'USB-KEY', path: '/media/demo/USB-KEY', fs: 'exfat', total: 6.4e10, free: 5.9e10, removable: true, kind: 'Unknown', remote: false },
    ];
    case 'free_space': return [5.4e11, 3.7e12];
    case 'list_dir': return list(args.path);
    case 'stat': return null;
    case 'path_exists': return true;
    case 'watch': return null;
    case 'dir_size': return { size: 2.4e9, files: 1840, dirs: 212, partial: false };
    case 'read_text': return { text: '# Roadmap Kairn\n\n- [x] Onglets & double panneau\n- [x] Disques distants (rclone)\n- [x] Recherche récursive\n- [ ] Plugins\n', truncated: false, binary: false };
    case 'rclone_info': return { available: true, version: 'rclone v1.74.0', path: 'rclone', fuse: true, os: 'linux' };
    case 'rclone_remotes': return [{ name: 'gdrive', kind: 'drive' }, { name: 'nas', kind: 'smb' }, { name: 'vps', kind: 'sftp' }];
    case 'rclone_mounts': return [{ name: 'gdrive', remote: 'gdrive:', mountpoint: `${HOME}/Remotes/gdrive`, alive: true, external: false }];
    case 'trash_list': return [{ id: '1', name: 'ancien-logo.png', originalParent: `${HOME}/Images`, deleted: now - day }];
    case 'search': return 1;
    case 'transfer': case 'compress': case 'extract': return 1;
    default:
      if (cmd.startsWith('plugin:event|listen')) return Math.floor(Math.random() * 1e6);
      if (cmd === 'plugin:window|is_maximized') return false;
      return null;
  }
});
