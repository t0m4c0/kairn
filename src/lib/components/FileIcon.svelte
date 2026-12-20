<script lang="ts" module>
  import { Folder, Image, Film, Music, FileArchive, FileCode, FileText, FileSpreadsheet, Presentation, Cpu, Type, Disc3, Box, File, FileType } from '@lucide/svelte';
  import type { Category } from '../util';
  export const catIcon: Record<Category, any> = {
    folder: Folder, image: Image, video: Film, audio: Music, archive: FileArchive, code: FileCode, text: FileText,
    pdf: FileType, doc: FileText, sheet: FileSpreadsheet, slide: Presentation, exec: Cpu, font: Type, disk: Disc3, model: Box, file: File,
  };
</script>

<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core';
  import type { Entry } from '../api';
  import { category, catColor } from '../util';
  import { app } from '../state.svelte';
  import { Home, Monitor, Download, FileText as Docs, Image as Pics, Music as Mus, Video, Cloud, Link } from '@lucide/svelte';

  let { entry, size = 64, thumb = false }: { entry: Entry; size?: number; thumb?: boolean } = $props();

  const cat = $derived(category(entry));
  const color = $derived(catColor[cat]);
  let thumbFailed = $state(false);
  const showThumb = $derived(thumb && !thumbFailed && cat === 'image' && size >= 48 && app.settings.thumbnails && !['psd', 'xcf', 'kra', 'raw', 'cr2', 'nef', 'heic', 'heif', 'tif', 'tiff', 'ico'].includes(entry.ext));
  const src = $derived(showThumb ? convertFileSrc(entry.path) : '');

  const glyph = $derived.by(() => {
    if (!entry.isDir) return null;
    const place = app.places.find((p) => p.path === entry.path);
    if (place) return ({ home: Home, desktop: Monitor, downloads: Download, documents: Docs, pictures: Pics, music: Mus, videos: Video } as any)[place.id] ?? null;
    if (app.mounts.some((m) => m.mountpoint === entry.path)) return Cloud;
    return null;
  });
</script>

{#if size <= 24}
  {@const Icon = catIcon[cat]}
  <span class="small" style:color style:width="{size}px" style:height="{size}px">
    {#if entry.isDir}
      <svg viewBox="0 0 24 24" width={size} height={size} aria-hidden="true">
        <path d="M2.5 6.2c0-1 .8-1.7 1.7-1.7h4.6c.5 0 .9.2 1.2.5l1.3 1.3h8.5c1 0 1.7.8 1.7 1.7v10.3c0 1-.8 1.7-1.7 1.7H4.2c-1 0-1.7-.8-1.7-1.7z" fill="var(--c-folder-tab)" />
        <path d="M2.5 9.2c0-1 .8-1.7 1.7-1.7h15.6c1 0 1.7.8 1.7 1.7v8.6c0 1-.8 1.7-1.7 1.7H4.2c-1 0-1.7-.8-1.7-1.7z" fill="var(--c-folder)" />
      </svg>
    {:else}
      <Icon size={size - 2} strokeWidth={1.7} />
    {/if}
    {#if entry.isSymlink}<span class="link"><Link size={8} strokeWidth={3} /></span>{/if}
  </span>
{:else if entry.isDir}
  {@const G = glyph}
  <span class="big" style:width="{size}px" style:height="{size}px">
    <svg viewBox="0 0 64 64" width={size} height={size} aria-hidden="true">
      <path d="M6 15.5C6 12.5 8.4 10 11.5 10h12.2c1.4 0 2.7.6 3.7 1.6l2.8 2.9c.6.6 1.4 1 2.3 1H52.5c3 0 5.5 2.5 5.5 5.5v25.5c0 3-2.5 5.5-5.5 5.5h-41C8.4 52 6 49.5 6 46.5z" fill="var(--c-folder-tab)" />
      <path d="M6 24c0-3 2.4-5.5 5.5-5.5h41c3 0 5.5 2.5 5.5 5.5v24c0 3-2.5 5.5-5.5 5.5h-41C8.4 53.5 6 51 6 48z" fill="var(--c-folder)" />
      <path d="M6 24c0-3 2.4-5.5 5.5-5.5h41c3 0 5.5 2.5 5.5 5.5v1.2H6z" fill="#fff" opacity=".22" />
    </svg>
    {#if G}<span class="glyph" style:top="{size * 0.44}px"><G size={Math.round(size * 0.3)} strokeWidth={2.2} /></span>{/if}
    {#if entry.isSymlink}<span class="link big-link"><Link size={Math.max(9, size / 7)} strokeWidth={2.6} /></span>{/if}
  </span>
{:else if showThumb}
  <span class="big thumb" style:width="{size}px" style:height="{size}px">
    <img {src} alt="" loading="lazy" decoding="async" draggable="false" onerror={() => (thumbFailed = true)} />
  </span>
{:else}
  {@const Icon = catIcon[cat]}
  <span class="big" style:width="{size}px" style:height="{size}px">
    <svg viewBox="0 0 64 64" width={size} height={size} aria-hidden="true">
      <path d="M14 6h25l13 13v36.5c0 1.4-1.1 2.5-2.5 2.5h-35.5c-1.4 0-2.5-1.1-2.5-2.5v-47C11.5 7.1 12.6 6 14 6z" fill="var(--bg-3)" stroke="var(--line-2)" stroke-width="1" />
      <path d="M39 6v10.5c0 1.4 1.1 2.5 2.5 2.5H52z" fill="var(--bg-4)" />
      <rect x="11.5" y="40" width="40.5" height="18" rx="0" fill={color} opacity=".16" />
      <rect x="11.5" y="40" width="3" height="18" fill={color} />
    </svg>
    <span class="ficon" style:color style:top="{size * 0.24}px"><Icon size={Math.round(size * 0.26)} strokeWidth={1.8} /></span>
    {#if entry.ext}
      <span class="ext mono" style:color style:font-size="{Math.max(8, size * 0.13)}px" style:bottom="{size * 0.12}px">{entry.ext.slice(0, 5).toUpperCase()}</span>
    {/if}
    {#if entry.isSymlink}<span class="link big-link"><Link size={Math.max(9, size / 7)} strokeWidth={2.6} /></span>{/if}
  </span>
{/if}

<style>
  .small { position: relative; display: inline-grid; place-items: center; flex: none; }
  .big { position: relative; display: inline-block; flex: none; }
  .big svg { display: block; filter: drop-shadow(0 2px 3px rgba(0, 0, 0, 0.18)); }
  .glyph { position: absolute; left: 50%; transform: translateX(-50%); color: var(--bg-2); opacity: 0.55; display: grid; }
  :global([data-theme='light']) .glyph { color: #fff; opacity: 0.9; }
  .ficon { position: absolute; left: 50%; transform: translateX(-46%); display: grid; }
  .ext { position: absolute; left: 25%; font-weight: 700; letter-spacing: 0.04em; }
  .thumb { display: grid; place-items: center; }
  .thumb img { max-width: 100%; max-height: 100%; object-fit: contain; border-radius: 4px; box-shadow: 0 2px 10px rgba(0, 0, 0, 0.35), 0 0 0 1px var(--line-2); background: repeating-conic-gradient(var(--bg-3) 0 25%, var(--bg-2) 0 50%) 0 0 / 12px 12px; }
  .link { position: absolute; right: -3px; bottom: -2px; background: var(--bg-2); border-radius: 50%; color: var(--fg-2); display: grid; padding: 1px; }
  .big-link { right: 8%; bottom: 10%; padding: 3px; box-shadow: 0 0 0 1px var(--line-2); }
</style>
