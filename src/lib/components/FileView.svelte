<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { FolderOpen, ExternalLink, Copy, Scissors, ClipboardPaste, Pencil, Archive, PackageOpen, Link, Trash2, Info, Star, Terminal, FolderPlus, FilePlus, Tag, AppWindow, ChevronUp, ChevronDown, Search, X, TriangleAlert, FolderSearch, Columns2 } from '@lucide/svelte';
  import { app, TAG_COLORS, type Tab, type MenuItem, type SortKey } from '../state.svelte';
  import type { Entry } from '../api';
  import { fmtSize, fmtDate, typeLabel, dirName } from '../util';
  import FileIcon from './FileIcon.svelte';

  let { tab, active }: { tab: Tab; active: boolean } = $props();

  let el = $state<HTMLDivElement>();
  let width = $state(800);
  let height = $state(600);
  let scrollTop = $state(0);
  let dropHere = $state(false);
  let dropFolder = $state<string | null>(null);
  let marquee = $state<{ x0: number; y0: number; x1: number; y1: number } | null>(null);
  let renameValue = $state('');
  let renameInput = $state<HTMLInputElement>();
  let renameArea = $state<HTMLTextAreaElement>();
  let lastFocus: string | null = null;

  const items = $derived(tab.visible);
  const isList = $derived(tab.view === 'list');
  const PAD = 12;
  const GAP = 6;
  const rowH = $derived(app.settings.density === 'compact' ? 26 : app.settings.density === 'comfy' ? 36 : 30);
  const icon = $derived(app.settings.iconSize);
  const cols = $derived(isList ? 1 : Math.max(1, Math.floor((width - PAD * 2 + GAP) / (icon + 40 + GAP))));
  const tileW = $derived(isList ? width : (width - PAD * 2 - GAP * (cols - 1)) / cols);
  const tileH = $derived(icon + 54);
  const strideY = $derived(isList ? rowH : tileH + GAP);
  const padY = $derived(isList ? 4 : PAD);
  const rows = $derived(Math.ceil(items.length / cols));
  const totalH = $derived(rows * strideY + padY * 2);
  const first = $derived(Math.max(0, Math.floor((scrollTop - padY) / strideY) - 3));
  const last = $derived(Math.min(rows, Math.ceil((scrollTop + height) / strideY) + 3));
  const windowItems = $derived(items.slice(first * cols, last * cols).map((e, k) => ({ e, i: first * cols + k })));
  const showType = $derived(width > 620);
  const showDate = $derived(width > 460);
  const cutSet = $derived(new Set(app.clipboard?.mode === 'cut' ? app.clipboard.paths : []));

  function pos(i: number) {
    const r = Math.floor(i / cols);
    const c = i % cols;
    return isList ? { x: 0, y: padY + r * rowH, w: width, h: rowH } : { x: PAD + c * (tileW + GAP), y: padY + r * (tileH + GAP), w: tileW, h: tileH };
  }

  onMount(() => {
    const ro = new ResizeObserver(() => {
      if (!el) return;
      width = el.clientWidth;
      height = el.clientHeight;
    });
    ro.observe(el!);
    el!.scrollTop = tab.scrollTop;
    scrollTop = tab.scrollTop;
    if (active) el!.focus({ preventScroll: true });
    return () => ro.disconnect();
  });

  function onScroll() {
    scrollTop = el!.scrollTop;
    tab.scrollTop = scrollTop;
  }

  function ensureVisible(i: number) {
    if (!el || i < 0) return;
    const p = pos(i);
    const top = p.y - padY;
    if (top < el.scrollTop) el.scrollTop = top;
    else if (p.y + p.h + padY > el.scrollTop + el.clientHeight) el.scrollTop = p.y + p.h + padY - el.clientHeight;
  }

  // keep the focused item visible (e.g. after going up a folder)
  $effect(() => {
    const f = tab.focus;
    if (!f || f === lastFocus) return;
    lastFocus = f;
    const i = items.findIndex((e) => e.path === f);
    tick().then(() => ensureVisible(i));
  });

  $effect(() => {
    if (active && el && !app.modal && document.activeElement === document.body) el.focus({ preventScroll: true });
  });

  // ------------------------------------------------------------ rename
  $effect(() => {
    const r = tab.renaming;
    if (!r) return;
    const e = items.find((x) => x.path === r);
    if (!e) return;
    renameValue = e.name;
    ensureVisible(items.indexOf(e));
    tick().then(() => {
      const inp = renameInput ?? renameArea;
      if (!inp) return;
      inp.focus();
      const dot = e.isDir ? -1 : e.name.lastIndexOf('.');
      inp.setSelectionRange(0, dot > 0 ? dot : e.name.length);
    });
  });

  function renameKey(ev: KeyboardEvent, e: Entry) {
    ev.stopPropagation();
    if (ev.key === 'Enter') app.renameCommit(tab, e.path, renameValue);
    else if (ev.key === 'Escape') { tab.renaming = null; el?.focus(); }
  }

  // ------------------------------------------------------------ mouse
  let pendingSelect: string | null = null;

  function itemDown(ev: MouseEvent, e: Entry) {
    if (tab.renaming === e.path) return;
    el?.focus({ preventScroll: true });
    if (ev.button === 2) {
      if (!tab.selected.has(e.path)) tab.selectOnly(e.path);
      return;
    }
    if (ev.button !== 0) return;
    if (ev.ctrlKey || ev.metaKey) tab.toggle(e.path);
    else if (ev.shiftKey) tab.selectRange(e.path);
    else if (!tab.selected.has(e.path)) tab.selectOnly(e.path);
    else pendingSelect = e.path;
  }

  function itemClick(ev: MouseEvent, e: Entry) {
    if (pendingSelect === e.path && !ev.ctrlKey && !ev.shiftKey) tab.selectOnly(e.path);
    pendingSelect = null;
    if (app.settings.singleClick && !ev.ctrlKey && !ev.shiftKey && ev.detail === 1) app.open(e, tab);
  }

  function itemDbl(ev: MouseEvent, e: Entry) {
    if (tab.renaming || app.settings.singleClick) return;
    app.open(e, tab);
  }

  function itemAux(ev: MouseEvent, e: Entry) {
    if (ev.button === 1 && e.isDir) { ev.preventDefault(); app.pane.open(e.path, true); }
  }

  function bgDown(ev: MouseEvent) {
    if (ev.target !== el && !(ev.target as HTMLElement).classList.contains('spacer')) return;
    el?.focus({ preventScroll: true });
    if (ev.button !== 0) return;
    const r = el!.getBoundingClientRect();
    const x = ev.clientX - r.left;
    const y = ev.clientY - r.top + el!.scrollTop;
    if (x > el!.clientWidth) return; // scrollbar
    const additive = ev.ctrlKey || ev.shiftKey;
    const base = additive ? new Set(tab.selected) : new Set<string>();
    if (!additive) tab.selectOnly(null);
    marquee = { x0: x, y0: y, x1: x, y1: y };
    const move = (m: MouseEvent) => {
      const rr = el!.getBoundingClientRect();
      if (m.clientY > rr.bottom - 20) el!.scrollTop += 18;
      else if (m.clientY < rr.top + 20) el!.scrollTop -= 18;
      marquee = { x0: x, y0: y, x1: Math.max(0, Math.min(el!.clientWidth, m.clientX - rr.left)), y1: Math.max(0, m.clientY - rr.top + el!.scrollTop) };
      const lx = Math.min(marquee.x0, marquee.x1), hx = Math.max(marquee.x0, marquee.x1);
      const ly = Math.min(marquee.y0, marquee.y1), hy = Math.max(marquee.y0, marquee.y1);
      const s = new Set(base);
      const r0 = Math.max(0, Math.floor((ly - padY) / strideY));
      const r1 = Math.min(rows - 1, Math.floor((hy - padY) / strideY));
      for (let row = r0; row <= r1; row++) {
        for (let c = 0; c < cols; c++) {
          const i = row * cols + c;
          if (i >= items.length) break;
          const p = pos(i);
          const nameW = isList ? Math.min(width * 0.5, 420) : p.w;
          if (p.x < hx && p.x + nameW > lx && p.y < hy && p.y + p.h > ly) s.add(items[i].path);
        }
      }
      tab.selected = s;
    };
    const up = () => {
      marquee = null;
      window.removeEventListener('mousemove', move);
      window.removeEventListener('mouseup', up);
    };
    window.addEventListener('mousemove', move);
    window.addEventListener('mouseup', up);
  }

  // ------------------------------------------------------------ drag & drop
  function dragStart(ev: DragEvent, e: Entry) {
    if (!tab.selected.has(e.path)) tab.selectOnly(e.path);
    pendingSelect = null;
    const paths = [...tab.selected];
    app.dragPaths = paths;
    ev.dataTransfer!.effectAllowed = 'copyMove';
    ev.dataTransfer!.setData('text/plain', paths.join('\n'));
    const ghost = document.createElement('div');
    ghost.className = 'drag-ghost';
    ghost.textContent = paths.length > 1 ? `${paths.length} éléments` : e.name;
    document.body.appendChild(ghost);
    ev.dataTransfer!.setDragImage(ghost, -10, -10);
    setTimeout(() => ghost.remove(), 0);
  }
  function dragEnd() {
    app.dragPaths = null;
    dropHere = false;
    dropFolder = null;
  }
  function folderOver(ev: DragEvent, e: Entry) {
    if (!app.dragPaths || !e.isDir || app.dragPaths.includes(e.path)) return;
    ev.preventDefault();
    ev.stopPropagation();
    ev.dataTransfer!.dropEffect = ev.ctrlKey ? 'copy' : 'move';
    dropFolder = e.path;
    dropHere = false;
  }
  function folderDrop(ev: DragEvent, e: Entry) {
    if (!app.dragPaths || !e.isDir) return;
    ev.preventDefault();
    ev.stopPropagation();
    const p = app.dragPaths;
    dragEnd();
    app.transfer(p, e.path, ev.ctrlKey ? 'copy' : 'move');
  }
  function bgOver(ev: DragEvent) {
    if (!app.dragPaths || tab.search) return;
    if (app.dragPaths.every((p) => app.sameDir(p, tab.path))) return;
    ev.preventDefault();
    ev.dataTransfer!.dropEffect = ev.ctrlKey ? 'copy' : 'move';
    dropHere = true;
    dropFolder = null;
  }
  function bgDrop(ev: DragEvent) {
    ev.preventDefault();
    const p = app.dragPaths;
    dragEnd();
    if (p?.length && !tab.search) app.transfer(p, tab.path, ev.ctrlKey ? 'copy' : 'move');
  }

  // ------------------------------------------------------------ keyboard
  let typeBuf = '';
  let typeTimer: any;

  function key(ev: KeyboardEvent) {
    if (tab.renaming) return;
    const n = items.length;
    const cur = items.findIndex((e) => e.path === tab.focus);
    let next = -1;
    const pageRows = Math.max(1, Math.floor(height / strideY) - 1);
    switch (ev.key) {
      case 'ArrowDown': next = cur < 0 ? 0 : Math.min(n - 1, cur + cols); break;
      case 'ArrowUp': next = cur < 0 ? 0 : Math.max(0, cur - cols); break;
      case 'ArrowRight': if (isList || ev.altKey || ev.ctrlKey) return; next = Math.min(n - 1, cur + 1); break;
      case 'ArrowLeft': if (isList || ev.altKey || ev.ctrlKey) return; next = Math.max(0, cur - 1); break;
      case 'Home': next = 0; break;
      case 'End': next = n - 1; break;
      case 'PageDown': next = Math.min(n - 1, Math.max(cur, 0) + pageRows * cols); break;
      case 'PageUp': next = Math.max(0, cur - pageRows * cols); break;
      case 'Enter': {
        if (ev.altKey) return;
        const sel = tab.selection;
        if (sel.length === 1) app.open(sel[0], tab, ev.ctrlKey);
        else if (sel.length > 1) sel.filter((s) => !s.isDir).slice(0, 12).forEach((s) => app.open(s, tab));
        ev.preventDefault();
        return;
      }
      case 'Escape':
        if (tab.search) tab.clearSearch();
        else if (tab.filter) tab.filter = '';
        else tab.selectOnly(null);
        return;
      default:
        if (ev.key.length === 1 && !ev.ctrlKey && !ev.altKey && !ev.metaKey && ev.key !== ' ') {
          clearTimeout(typeTimer);
          typeBuf += ev.key.toLowerCase();
          typeTimer = setTimeout(() => (typeBuf = ''), 800);
          const start = typeBuf.length === 1 ? cur + 1 : Math.max(cur, 0);
          const order = [...items.slice(start), ...items.slice(0, start)];
          const hit = order.find((e) => e.name.toLowerCase().startsWith(typeBuf));
          if (hit) tab.selectOnly(hit.path);
          ev.preventDefault();
        }
        return;
    }
    if (next < 0 || next >= n) return;
    ev.preventDefault();
    ev.stopPropagation();
    if (ev.shiftKey) {
      if (!tab.anchor) tab.anchor = items[Math.max(cur, 0)].path;
      tab.selectRange(items[next].path);
    } else if (ev.ctrlKey) tab.focus = items[next].path;
    else tab.selectOnly(items[next].path);
  }

  // ------------------------------------------------------------ menus
  function itemMenu(ev: MouseEvent, e: Entry) {
    ev.preventDefault();
    ev.stopPropagation();
    if (!tab.selected.has(e.path)) tab.selectOnly(e.path);
    const sel = tab.selection;
    const paths = sel.map((s) => s.path);
    const single = sel.length === 1 ? sel[0] : null;
    const archive = single && !single.isDir && /\.(zip|jar|cbz|tar|tgz|tar\.gz)$/i.test(single.name);
    const tagNow = single ? app.settings.tags[single.path] : null;
    const items: MenuItem[] = [];
    if (single?.isDir) {
      items.push({ label: 'Ouvrir', icon: FolderOpen, shortcut: 'Entrée', run: () => app.open(single, tab) });
      items.push({ label: 'Ouvrir dans un nouvel onglet', icon: ExternalLink, shortcut: 'Clic molette', run: () => app.pane.open(single.path, true) });
      items.push({ label: "Ouvrir dans l'autre panneau", icon: Columns2, run: () => { app.setDual(true); app.panes[app.activePane ? 0 : 1].tab.go(single.path); } });
    } else if (single) {
      items.push({ label: 'Ouvrir', icon: ExternalLink, shortcut: 'Entrée', run: () => app.open(single, tab) });
      items.push({ label: 'Ouvrir avec…', icon: AppWindow, run: () => app.ask('openWith', { entry: single }) });
    } else {
      items.push({ label: `Ouvrir ${sel.filter((s) => !s.isDir).length} fichiers`, icon: ExternalLink, disabled: !sel.some((s) => !s.isDir), run: () => sel.filter((s) => !s.isDir).forEach((s) => app.open(s, tab)) });
    }
    if (tab.search && single) items.push({ label: "Ouvrir l'emplacement", icon: FolderSearch, run: () => { const d = dirName(single.path); tab.go(d).then(() => tab.selectOnly(single.path)); } });
    items.push({ separator: true });
    items.push({ label: 'Couper', icon: Scissors, shortcut: 'Ctrl+X', run: () => app.copy(paths, 'cut') });
    items.push({ label: 'Copier', icon: Copy, shortcut: 'Ctrl+C', run: () => app.copy(paths, 'copy') });
    if (single?.isDir && app.clipboard) items.push({ label: 'Coller dans ce dossier', icon: ClipboardPaste, run: () => app.paste(single.path) });
    items.push({ label: sel.length > 1 ? 'Renommer en lot…' : 'Renommer', icon: Pencil, shortcut: 'F2', run: () => app.startRename(tab) });
    items.push({ separator: true });
    items.push({ label: 'Compresser en ZIP', icon: Archive, run: () => app.compress(paths, tab.search ? dirName(paths[0]) : tab.path) });
    if (archive) items.push({ label: 'Extraire ici', icon: PackageOpen, run: () => app.extract(single!.path, dirName(single!.path)) });
    items.push({ label: 'Copier le chemin', icon: Link, shortcut: 'Ctrl+Shift+C', run: () => app.copyText(paths.join('\n')) });
    items.push({
      label: 'Étiquette', icon: Tag,
      swatches: [
        ...TAG_COLORS.map((c) => ({ color: c, active: tagNow === c, run: () => app.setTag(paths, tagNow === c ? null : c) })),
        { color: '', active: false, run: () => app.setTag(paths, null) },
      ],
    });
    if (single?.isDir) {
      items.push({ label: app.isFavorite(single.path) ? 'Retirer des favoris' : 'Ajouter aux favoris', icon: Star, run: () => (app.isFavorite(single.path) ? app.removeFavorite(single.path) : app.addFavorite(single.path)) });
      items.push({ label: 'Ouvrir un terminal ici', icon: Terminal, run: () => app.openTerminal(single.path) });
    }
    items.push({ separator: true });
    items.push({ label: 'Mettre à la corbeille', icon: Trash2, shortcut: 'Suppr', danger: true, run: () => app.trash(paths) });
    items.push({ label: 'Supprimer définitivement', shortcut: 'Maj+Suppr', danger: true, run: () => app.trash(paths, true) });
    items.push({ separator: true });
    items.push({ label: 'Propriétés', icon: Info, shortcut: 'Alt+Entrée', run: () => app.ask('props', { path: paths[0], paths }) });
    app.openMenu(ev, items);
  }

  function bgMenu(ev: MouseEvent) {
    if (ev.target !== el && !(ev.target as HTMLElement).classList.contains('spacer')) return;
    ev.preventDefault();
    tab.selectOnly(null);
    const sortItem = (k: SortKey, l: string): MenuItem => ({ label: l + (tab.sortKey === k ? (tab.sortDir === 1 ? '  ↑' : '  ↓') : ''), run: () => { if (tab.sortKey === k) tab.sortDir = tab.sortDir === 1 ? -1 : 1; else tab.sortKey = k; } });
    app.openMenu(ev, [
      { label: 'Nouveau dossier', icon: FolderPlus, shortcut: 'Ctrl+Maj+N', disabled: !!tab.search, run: () => app.newFolder(tab) },
      { label: 'Nouveau fichier', icon: FilePlus, shortcut: 'Ctrl+Alt+N', disabled: !!tab.search, run: () => app.newFile(tab) },
      { separator: true },
      { label: app.clipboard ? `Coller (${app.clipboard.paths.length})` : 'Coller', icon: ClipboardPaste, shortcut: 'Ctrl+V', disabled: !app.clipboard || !!tab.search, run: () => app.paste(tab.path) },
      { separator: true },
      { label: 'Trier par', children: [sortItem('name', 'Nom'), sortItem('modified', 'Date'), sortItem('size', 'Taille'), sortItem('type', 'Type')] },
      { label: 'Affichage', children: [
        { label: 'Grille', shortcut: 'Ctrl+1', run: () => (tab.view = 'grid') },
        { label: 'Liste', shortcut: 'Ctrl+2', run: () => (tab.view = 'list') },
        { label: (app.settings.showHidden ? 'Masquer' : 'Afficher') + ' les fichiers cachés', shortcut: 'Ctrl+H', run: () => { app.settings.showHidden = !app.settings.showHidden; app.save(); } },
      ] },
      { label: 'Tout sélectionner', shortcut: 'Ctrl+A', run: () => tab.selectAll() },
      { separator: true },
      { label: 'Ouvrir un terminal ici', icon: Terminal, shortcut: 'Ctrl+Alt+T', run: () => app.openTerminal(tab.path) },
      { label: app.isFavorite(tab.path) ? 'Retirer des favoris' : 'Ajouter aux favoris', icon: Star, run: () => (app.isFavorite(tab.path) ? app.removeFavorite(tab.path) : app.addFavorite(tab.path)) },
      { label: 'Propriétés', icon: Info, run: () => app.ask('props', { path: tab.path }) },
    ]);
  }

  function headerSort(k: SortKey) {
    if (tab.sortKey === k) tab.sortDir = tab.sortDir === 1 ? -1 : 1;
    else { tab.sortKey = k; tab.sortDir = k === 'name' || k === 'type' ? 1 : -1; }
  }
</script>

{#if tab.search}
  <div class="banner">
    <Search size={14} />
    <span>
      {#if tab.search.running}Recherche de « <b>{tab.search.query}</b> »… {tab.search.results.length} résultat{tab.search.results.length > 1 ? 's' : ''}
      {:else}{tab.search.results.length} résultat{tab.search.results.length > 1 ? 's' : ''} pour « <b>{tab.search.query}</b> »{#if tab.search.scanned} <span class="dim">· {tab.search.scanned.toLocaleString()} éléments parcourus</span>{/if}{/if}
    </span>
    {#if tab.search.running}<span class="scanbar"><span></span></span>{/if}
    <button class="btn ghost" onclick={() => (tab.search?.running ? tab.cancelSearch() : tab.clearSearch())}><X size={13} />{tab.search.running ? 'Arrêter' : 'Fermer'}</button>
  </div>
{/if}

{#if isList}
  <div class="lhead">
    <button class="c-name" onclick={() => headerSort('name')}>Nom {#if tab.sortKey === 'name'}{#if tab.sortDir === 1}<ChevronUp size={12} />{:else}<ChevronDown size={12} />{/if}{/if}</button>
    {#if showDate}<button class="c-date" onclick={() => headerSort('modified')}>Modifié {#if tab.sortKey === 'modified'}{#if tab.sortDir === 1}<ChevronUp size={12} />{:else}<ChevronDown size={12} />{/if}{/if}</button>{/if}
    {#if showType}<button class="c-type" onclick={() => headerSort('type')}>Type {#if tab.sortKey === 'type'}{#if tab.sortDir === 1}<ChevronUp size={12} />{:else}<ChevronDown size={12} />{/if}{/if}</button>{/if}
    <button class="c-size" onclick={() => headerSort('size')}>Taille {#if tab.sortKey === 'size'}{#if tab.sortDir === 1}<ChevronUp size={12} />{:else}<ChevronDown size={12} />{/if}{/if}</button>
  </div>
{/if}

<div
  bind:this={el}
  class="fileview" class:active class:drop-here={dropHere} class:list={isList}
  tabindex="0" role="listbox" aria-multiselectable="true"
  onscroll={onScroll}
  onkeydown={key}
  onmousedown={bgDown}
  oncontextmenu={bgMenu}
  ondragover={bgOver}
  ondragleave={(e) => { if (e.target === el) dropHere = false; }}
  ondrop={bgDrop}
>
  <div class="spacer" style:height="{totalH}px"></div>

  {#each windowItems as { e, i } (e.path)}
    {@const p = pos(i)}
    {@const sel = tab.selected.has(e.path)}
    {@const tag = app.settings.tags[e.path]}
    <div
      class="item" class:sel class:focus={tab.focus === e.path && active} class:cut={cutSet.has(e.path)} class:hidden={e.isHidden} class:drop={dropFolder === e.path}
      style:transform="translate({p.x}px, {p.y}px)" style:width="{p.w}px" style:height="{p.h}px"
      role="option" aria-selected={sel} tabindex="-1"
      draggable={tab.renaming !== e.path}
      onmousedown={(ev) => { ev.stopPropagation(); itemDown(ev, e); }}
      onclick={(ev) => itemClick(ev, e)}
      ondblclick={(ev) => itemDbl(ev, e)}
      onauxclick={(ev) => itemAux(ev, e)}
      oncontextmenu={(ev) => itemMenu(ev, e)}
      ondragstart={(ev) => dragStart(ev, e)}
      ondragend={dragEnd}
      ondragover={(ev) => folderOver(ev, e)}
      ondragleave={() => dropFolder === e.path && (dropFolder = null)}
      ondrop={(ev) => folderDrop(ev, e)}
      onkeydown={() => {}}
      title={isList ? '' : `${e.name}\n${e.isDir ? 'Dossier' : fmtSize(e.size)} · ${fmtDate(e.modified, true)}`}
    >
      {#if isList}
        <span class="c-name">
          <FileIcon entry={e} size={18} />
          {#if tab.renaming === e.path}
            <input bind:this={renameInput} class="rename" bind:value={renameValue} onkeydown={(ev) => renameKey(ev, e)} onblur={() => app.renameCommit(tab, e.path, renameValue)} onmousedown={(ev) => ev.stopPropagation()} spellcheck="false" />
          {:else}
            <span class="nm">{e.name}</span>
            {#if tab.search}<span class="loc mono">{dirName(e.path)}</span>{/if}
          {/if}
          {#if tag}<span class="tag" style:background={tag}></span>{/if}
        </span>
        {#if showDate}<span class="c-date mono">{fmtDate(e.modified)}</span>{/if}
        {#if showType}<span class="c-type">{typeLabel(e)}</span>{/if}
        <span class="c-size mono">{e.isDir ? '' : fmtSize(e.size)}</span>
      {:else}
        <span class="ic"><FileIcon entry={e} size={icon} thumb /></span>
        {#if tab.renaming === e.path}
          <textarea bind:this={renameArea} class="rename grid" bind:value={renameValue} onkeydown={(ev) => { if (ev.key === 'Enter') ev.preventDefault(); renameKey(ev, e); }} onblur={() => app.renameCommit(tab, e.path, renameValue)} onmousedown={(ev) => ev.stopPropagation()} spellcheck="false"></textarea>
        {:else}
          <span class="label-name">{#if tag}<span class="tag" style:background={tag}></span>{/if}{e.name}</span>
        {/if}
      {/if}
    </div>
  {/each}

  {#if marquee}
    <div class="marquee" style:left="{Math.min(marquee.x0, marquee.x1)}px" style:top="{Math.min(marquee.y0, marquee.y1)}px" style:width="{Math.abs(marquee.x1 - marquee.x0)}px" style:height="{Math.abs(marquee.y1 - marquee.y0)}px"></div>
  {/if}

  {#if !items.length && !tab.loading}
    <div class="empty">
      {#if tab.error}
        <TriangleAlert size={30} />
        <div class="t">Impossible d'ouvrir ce dossier</div>
        <div class="s mono">{tab.error}</div>
        <button class="btn" onclick={() => tab.up()}>Dossier parent</button>
      {:else if tab.search}
        <Search size={30} />
        <div class="t">{tab.search.running ? 'Recherche en cours…' : 'Aucun résultat'}</div>
      {:else if tab.filter}
        <div class="t">Aucun élément ne correspond à « {tab.filter} »</div>
      {:else}
        <svg viewBox="0 0 64 64" width="56" height="56" aria-hidden="true"><path d="M6 24c0-3 2.4-5.5 5.5-5.5h41c3 0 5.5 2.5 5.5 5.5v24c0 3-2.5 5.5-5.5 5.5h-41C8.4 53.5 6 51 6 48z" fill="none" stroke="currentColor" stroke-width="1.5" stroke-dasharray="4 4" /></svg>
        <div class="t">Ce dossier est vide</div>
        {#if tab.entries.length}<div class="s">{tab.entries.length} élément(s) caché(s) — Ctrl+H pour les afficher</div>{/if}
      {/if}
    </div>
  {/if}
</div>

<style>
  .fileview {
    flex: 1; position: relative; overflow-y: auto; overflow-x: hidden; outline: none; min-height: 0;
    background-image: radial-gradient(var(--grid-dot) 1px, transparent 1px); background-size: 22px 22px; background-attachment: local;
  }
  .fileview.drop-here { box-shadow: inset 0 0 0 2px var(--accent-line); background-color: var(--accent-soft); }
  .spacer { width: 1px; pointer-events: none; }
  .item { position: absolute; left: 0; top: 0; border-radius: 9px; contain: layout style; will-change: transform; }
  .item:not(.sel):hover { background: color-mix(in oklab, var(--fg) 5%, transparent); }
  .item.sel { background: var(--accent-soft); box-shadow: inset 0 0 0 1px var(--accent-line); }
  .item.focus { outline: 1px dashed var(--accent-line); outline-offset: -2px; }
  .item.cut, .item.hidden { opacity: 0.5; }
  .item.drop { background: var(--accent-soft); box-shadow: inset 0 0 0 2px var(--accent); }

  /* grid */
  .ic { display: grid; place-items: center; height: calc(100% - 46px); padding-top: 8px; pointer-events: none; }
  .label-name {
    display: -webkit-box; -webkit-line-clamp: 2; line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden;
    text-align: center; font-size: 12px; line-height: 16px; padding: 4px 6px 0; word-break: break-word; color: var(--fg);
  }
  .item.sel .label-name { color: var(--fg); }
  .tag { display: inline-block; width: 8px; height: 8px; border-radius: 50%; margin-right: 5px; vertical-align: 0; flex: none; box-shadow: 0 0 0 2px var(--bg-1); }

  /* list */
  .list .item { border-radius: 6px; display: flex; align-items: center; padding: 0 10px; gap: 12px; width: calc(100% - 12px) !important; margin-left: 6px; }
  .lhead { display: flex; gap: 12px; padding: 0 16px; height: 28px; align-items: center; border-bottom: 1px solid var(--line); flex: none; background: var(--bg-1); }
  .lhead button { display: flex; align-items: center; gap: 4px; border: 0; background: none; color: var(--fg-3); font-size: 11px; font-weight: 600; letter-spacing: 0.04em; text-transform: uppercase; padding: 0; height: 100%; }
  .lhead button:hover { color: var(--fg); }
  .c-name { flex: 1; min-width: 0; display: flex; align-items: center; gap: 10px; }
  .c-date { width: 150px; flex: none; color: var(--fg-2); font-size: 11.5px; }
  .c-type { width: 130px; flex: none; color: var(--fg-3); font-size: 12px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .c-size { width: 80px; flex: none; text-align: right; color: var(--fg-2); font-size: 11.5px; justify-content: flex-end; }
  .nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .loc { font-size: 10.5px; color: var(--fg-3); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; flex: 1; min-width: 0; direction: rtl; text-align: left; }

  .rename { flex: 1; min-width: 0; height: 22px; border: 1px solid var(--accent); border-radius: 4px; background: var(--bg-1); outline: none; padding: 0 6px; font-size: 12.5px; box-shadow: 0 0 0 3px var(--accent-soft); }
  .rename.grid { display: block; width: calc(100% - 8px); margin: 2px 4px 0; height: 38px; resize: none; text-align: center; font-size: 12px; line-height: 16px; padding: 2px 4px; }

  .marquee { position: absolute; border: 1px solid var(--accent); background: var(--accent-soft); border-radius: 3px; pointer-events: none; z-index: 3; }

  .banner { display: flex; align-items: center; gap: 10px; padding: 6px 8px 6px 14px; background: var(--bg-2); border-bottom: 1px solid var(--line); font-size: 12.5px; color: var(--fg-2); flex: none; position: relative; overflow: hidden; }
  .banner > span:nth-child(2) { flex: 1; }
  .banner b { color: var(--fg); }
  .dim { color: var(--fg-3); }
  .scanbar { position: absolute; left: 0; right: 0; bottom: 0; height: 2px; overflow: hidden; }
  .scanbar span { display: block; width: 40%; height: 100%; background: linear-gradient(90deg, transparent, var(--accent), transparent); animation: scan 1.2s linear infinite; }

  .empty { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; color: var(--fg-3); pointer-events: none; text-align: center; padding: 20px; }
  .empty .btn { pointer-events: auto; }
  .empty .t { font-size: 14px; color: var(--fg-2); }
  .empty .s { font-size: 11.5px; max-width: 480px; word-break: break-all; }
  :global(.drag-ghost) { position: fixed; top: -100px; left: -100px; padding: 6px 12px; border-radius: 8px; background: var(--accent); color: #fff; font: 600 12px var(--font); white-space: nowrap; }
</style>
