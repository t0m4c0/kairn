<p align="center">
  <img src="assets/icon.svg" width="112" alt="Kairn logo" />
</p>

<h1 align="center">Kairn</h1>

<p align="center">
  <b>A fast, modern, open-source file explorer for Linux and Windows.</b><br/>
  Tabs · split view · previews · archives · Google Drive, SFTP, SMB, WebDAV, S3 mounts.
</p>

<p align="center">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-ff6a3d" />
  <img alt="Platforms" src="https://img.shields.io/badge/platform-Linux%20%7C%20Windows-141922" />
  <img alt="Built with" src="https://img.shields.io/badge/built%20with-Tauri%202%20%C2%B7%20Rust%20%C2%B7%20Svelte%205-e9dfca" />
</p>

<p align="center">
  <img src="docs/screenshots/grid.png" alt="Kairn — grid view" width="900" />
</p>

> A *cairn* is a stack of stones that marks a path. Kairn helps you find yours through your files.

## Why Kairn

- **Light** — native Rust core + system webview (Tauri). ~4 MB installer, low RAM, starts instantly.
- **Complete** — everything you expect from a file manager, plus the things you wish yours had.
- **Remote drives built-in** — mount Google Drive, OneDrive, Dropbox, SFTP, SMB, WebDAV/Nextcloud, FTP, S3/R2/MinIO, MEGA… as regular folders.
- **Keyboard first** — command palette (`Ctrl K`), shortcuts for everything, type-to-select.
- **Good-looking** — dark & light themes, custom accent color, crisp typography.

## Features

| | |
|---|---|
| **Navigation** | Tabs (drag to reorder, middle-click, reopen closed), dual-pane split view, breadcrumbs with sub-folder dropdowns, editable path with autocompletion, back/forward/up, mouse back/forward buttons, session restore |
| **Views** | Virtualized grid (with image thumbnails) and detailed list, adjustable icon size, sort by name/date/size/type, folders-first, hidden files toggle, density settings |
| **File operations** | Copy / cut / paste with progress & cancel, conflict resolution (keep both / replace / skip), drag & drop (Ctrl = copy), inline rename, batch rename (find/replace, regex, numbering, case), new file/folder, trash & permanent delete |
| **Trash** | Browse, restore, purge, empty (Linux freedesktop trash & Windows Recycle Bin) |
| **Search** | Instant filter in the current folder, recursive search with wildcards (`*.rs`, `img_??.png`), optional content search, streamed results |
| **Preview** | Side panel for images, video, audio, PDF, text/code with line numbers, folder size, quick look (`Space`) |
| **Archives** | Compress to ZIP, extract ZIP / TAR / TAR.GZ |
| **Organisation** | Favorites (drag folders onto the sidebar), color tags, recent folders, drives with usage bars |
| **Tools** | Properties (dates, permissions editor, SHA-256), open terminal here, "Open with…" with per-extension memory, copy path |
| **Remote drives** | Add connections from the UI (OAuth in your browser for Google Drive/OneDrive/Dropbox…), mount/unmount, auto-mount at startup, quota display |
| **Live** | Folders refresh automatically when files change on disk |

<p align="center">
  <img src="docs/screenshots/list.png" alt="List view with preview" width="49%" />
  <img src="docs/screenshots/dual-light.png" alt="Dual pane, light theme" width="49%" />
</p>
<p align="center">
  <img src="docs/screenshots/remotes.png" alt="Remote drives" width="49%" />
  <img src="docs/screenshots/palette.png" alt="Command palette" width="49%" />
</p>

## Install

Download the latest release from the [**Releases**](../../releases) page:

| OS | File |
|---|---|
| Windows 10/11 | `Kairn_x.y.z_x64-setup.exe` (or `.msi`) |
| Debian / Ubuntu / Mint | `kairn_x.y.z_amd64.deb` |
| Fedora / openSUSE | `kairn-x.y.z-1.x86_64.rpm` |
| Any Linux | `kairn_x.y.z_amd64.AppImage` |

### Remote drives (optional)

Kairn uses [rclone](https://rclone.org) to talk to 70+ storage services.

- **Linux**: `sudo apt install rclone fuse3` (or your distro's equivalent)
- **Windows**: `winget install Rclone.Rclone WinFsp.WinFsp` — [WinFsp](https://winfsp.dev) lets remotes appear as drive letters.

Then open **Remote drives** in the sidebar → *Add a connection*. Remotes you already configured with `rclone config` show up automatically. Kairn can also use a portable `rclone` placed next to its executable, or a custom path set in the settings.

## Keyboard shortcuts

| Action | Shortcut | Action | Shortcut |
|---|---|---|---|
| Command palette | `Ctrl K` | New tab / close tab | `Ctrl T` / `Ctrl W` |
| Edit path | `Ctrl L` | Reopen closed tab | `Ctrl Shift T` |
| Search | `Ctrl F` | Next / previous tab | `Ctrl Tab` / `Ctrl Shift Tab` |
| Back / forward / up | `Alt ←` `Alt →` `Alt ↑` | Go to tab N | `Alt 1…9` |
| Rename / batch rename | `F2` | Dual pane | `F3` |
| Trash / delete forever | `Del` / `Shift Del` | Grid / list | `Ctrl 1` / `Ctrl 2` |
| Copy / cut / paste | `Ctrl C` `X` `V` | Hidden files | `Ctrl H` |
| New folder / file | `Ctrl Shift N` / `Ctrl Alt N` | Preview panel | `Ctrl P` |
| Properties | `Alt Enter` | Quick look | `Space` |
| Terminal here | `Ctrl Alt T` | Zoom icons | `Ctrl +` / `Ctrl -` |
| Add to favorites | `Ctrl D` | All shortcuts | `F1` |

## Build from source

Requirements: [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 20+, and on Linux the WebKitGTK headers:

```bash
# Debian / Ubuntu
sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev build-essential pkg-config
# Fedora
sudo dnf install webkit2gtk4.1-devel librsvg2-devel libappindicator-gtk3-devel
```

```bash
git clone https://github.com/t0m4c0/kairn.git
cd kairn
npm install
npm run tauri dev      # run in development
npm run tauri build    # build installers into src-tauri/target/release/bundle
```

UI-only development in a regular browser (mocked filesystem): `npm run dev` then open http://localhost:1420.

Tests: `cargo test --manifest-path src-tauri/Cargo.toml` (add `-- --ignored` to also run the real rclone mount test).

### Releasing

Push a tag like `v0.1.0`: the [release workflow](.github/workflows/release.yml) builds Windows and Linux installers and attaches them to a draft GitHub release.

### Regenerating the icon

The icon is a hand-made SVG (`assets/icon.svg`). After editing it run `npm run icons` to regenerate every PNG/ICO/ICNS size.

## Architecture

```
src/                 Svelte 5 UI
  lib/state.svelte.ts  app state: tabs, panes, settings, actions
  lib/commands.ts      commands + keyboard shortcuts (palette)
  lib/components/      UI components (FileView is virtualized)
src-tauri/src/       Rust core
  fsops.rs             listing, metadata, create/rename/delete, previews
  jobs.rs              background copy/move/zip/extract with progress & cancel
  search.rs            streamed recursive search
  remotes.rs           rclone integration (remotes, mounts)
  system.rs            drives, places, trash, terminal, settings
  watcher.rs           live folder refresh
```

Settings are stored in `~/.config/kairn/settings.json` (Linux) or `%APPDATA%\kairn\settings.json` (Windows).

## Roadmap

- [ ] English / multi-language UI (currently French)
- [ ] Thumbnail cache for videos & PDFs
- [ ] Tree view in the sidebar
- [ ] Plugins / custom actions
- [ ] macOS build

Contributions welcome — open an issue or a PR.

## License

[MIT](LICENSE) © 2026 Malik
