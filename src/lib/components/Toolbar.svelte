<script lang="ts">
  import { ArrowLeft, ArrowRight, ArrowUp, RotateCw, ChevronRight, Search, X, LayoutGrid, List, FolderPlus, ArrowDownUp, Eye, EyeOff, PanelRight, EllipsisVertical, FileSearch, Terminal, Star, Check } from '@lucide/svelte';
  import { app, TRASH, type Tab, type SortKey } from '../state.svelte';
  import { api, type Entry } from '../api';
  import { onMount, tick } from 'svelte';

  let { tab }: { tab: Tab } = $props();

  let editing = $state(false);
  let pathText = $state('');
  let pathInput = $state<HTMLInputElement>();
  let searchInput = $state<HTMLInputElement>();
  let searchText = $state('');
  let contentSearch = $state(false);
  let suggestions = $state<Entry[]>([]);
  let sugIndex = $state(-1);
  let sugCache: { dir: string; entries: Entry[] } | null = null;
  const isActive = $derived(app.tab === tab);

  onMount(() => {
    const edit = () => isActive && startEdit();
    const find = () => { if (isActive) { searchInput?.focus(); searchInput?.select(); } };
    window.addEventListener('kairn:edit-path', edit);
    window.addEventListener('kairn:focus-search', find);
    return () => { window.removeEventListener('kairn:edit-path', edit); window.removeEventListener('kairn:focus-search', find); };
  });

  $effect(() => {
    searchText = tab.search?.query ?? tab.filter;
  });

  async function startEdit() {
    if (tab.path === TRASH) return;
    pathText = tab.path;
    editing = true;
    await tick();
    pathInput?.focus();
    pathInput?.select();
  }

  async function commitPath() {
    const p = pathText.trim();
    editing = false;
    suggestions = [];
    if (!p || p === tab.path) return;
    const exists = await api.pathExists(p);
    if (!exists) { app.toast(`Chemin introuvable : ${p}`, 'error'); return; }
    const st = await api.stat(p);
    if (st && !st.isDir) { app.open(st, tab); return; }
    tab.go(p);
  }

  async function updateSuggestions() {
    const t = pathText;
    const i = Math.max(t.lastIndexOf('/'), t.lastIndexOf('\\'));
    if (i < 0) { suggestions = []; return; }
    const dir = t.slice(0, i + 1);
    const prefix = t.slice(i + 1).toLowerCase();
    if (sugCache?.dir !== dir) {
      try { sugCache = { dir, entries: (await api.listDir(dir)).entries.filter((e) => e.isDir) }; }
      catch { sugCache = { dir, entries: [] }; }
    }
    suggestions = sugCache.entries
      .filter((e) => e.name.toLowerCase().startsWith(prefix) && (app.settings.showHidden || !e.isHidden || prefix.startsWith('.')))
      .sort((a, b) => a.name.localeCompare(b.name))
      .slice(0, 8);
    sugIndex = -1;
  }

  function pathKey(e: KeyboardEvent) {
    if (e.key === 'Escape') { editing = false; suggestions = []; }
    else if (e.key === 'Enter') {
      if (sugIndex >= 0 && suggestions[sugIndex]) { pathText = suggestions[sugIndex].path; suggestions = []; }
      commitPath();
    } else if (e.key === 'Tab' && suggestions.length) {
      e.preventDefault();
      pathText = suggestions[Math.max(0, sugIndex)].path + app.sep;
      updateSuggestions();
    } else if (e.key === 'ArrowDown' && suggestions.length) { e.preventDefault(); sugIndex = (sugIndex + 1) % suggestions.length; }
    else if (e.key === 'ArrowUp' && suggestions.length) { e.preventDefault(); sugIndex = (sugIndex - 1 + suggestions.length) % suggestions.length; }
  }

  async function crumbMenu(e: MouseEvent, path: string) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    try {
      const l = await api.listDir(path);
      const dirs = l.entries.filter((x) => x.isDir && (app.settings.showHidden || !x.isHidden)).sort((a, b) => a.name.localeCompare(b.name, undefined, { numeric: true }));
      app.openMenu({ x: r.left, y: r.bottom + 4 }, dirs.length ? dirs.slice(0, 60).map((d) => ({ label: d.name, run: () => tab.go(d.path) })) : [{ label: 'Aucun sous-dossier', disabled: true }]);
    } catch (err) { app.toast(String(err), 'error'); }
  }

  function onSearchInput() {
    if (tab.search) return;
    tab.filter = searchText;
  }
  function searchKey(e: KeyboardEvent) {
    if (e.key === 'Enter' && searchText.trim()) { tab.filter = ''; tab.startSearch(searchText.trim(), contentSearch); }
    else if (e.key === 'Escape') { clearSearch(); (e.target as HTMLElement).blur(); }
    else if (e.key === 'ArrowDown') { (e.target as HTMLElement).blur(); document.querySelector<HTMLElement>('.fileview.active')?.focus(); }
  }
  function clearSearch() {
    searchText = '';
    tab.filter = '';
    if (tab.search) tab.clearSearch();
  }

  const sorts: [SortKey, string][] = [['name', 'Nom'], ['modified', 'Date de modification'], ['size', 'Taille'], ['type', 'Type']];
  function sortMenu(e: MouseEvent) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    app.openMenu({ x: r.right - 220, y: r.bottom + 4 }, [
      ...sorts.map(([k, l]) => ({ label: l, icon: tab.sortKey === k ? Check : undefined, run: () => (tab.sortKey = k) })),
      { separator: true },
      { label: 'Croissant', icon: tab.sortDir === 1 ? Check : undefined, run: () => (tab.sortDir = 1) },
      { label: 'Décroissant', icon: tab.sortDir === -1 ? Check : undefined, run: () => (tab.sortDir = -1) },
      { separator: true },
      { label: 'Dossiers en premier', icon: app.settings.foldersFirst ? Check : undefined, run: () => { app.settings.foldersFirst = !app.settings.foldersFirst; app.save(); } },
    ]);
  }

  function moreMenu(e: MouseEvent) {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    app.openMenu({ x: r.right - 240, y: r.bottom + 4 }, [
      { label: 'Affichage', children: [
        { label: 'Grille', icon: tab.view === 'grid' ? Check : undefined, shortcut: 'Ctrl+1', run: () => (tab.view = 'grid') },
        { label: 'Liste', icon: tab.view === 'list' ? Check : undefined, shortcut: 'Ctrl+2', run: () => (tab.view = 'list') },
        { label: 'Fichiers cachés', icon: app.settings.showHidden ? Check : undefined, shortcut: 'Ctrl+H', run: () => { app.settings.showHidden = !app.settings.showHidden; app.save(); } },
        { label: "Panneau d'aperçu", icon: app.settings.showPreview ? Check : undefined, shortcut: 'Ctrl+P', run: () => { app.settings.showPreview = !app.settings.showPreview; app.save(); } },
      ] },
      { label: 'Trier par', children: sorts.map(([k, l]) => ({ label: l + (tab.sortKey === k ? (tab.sortDir === 1 ? '  ↑' : '  ↓') : ''), run: () => { if (tab.sortKey === k) tab.sortDir = tab.sortDir === 1 ? -1 : 1; else tab.sortKey = k; } })) },
      { separator: true },
      { label: 'Nouveau fichier', shortcut: 'Ctrl+Alt+N', run: () => app.newFile(tab) },
      { label: 'Ouvrir un terminal ici', icon: Terminal, shortcut: 'Ctrl+Alt+T', run: () => app.openTerminal(tab.path) },
      { label: app.isFavorite(tab.path) ? 'Retirer des favoris' : 'Ajouter aux favoris', icon: Star, shortcut: 'Ctrl+D', run: () => (app.isFavorite(tab.path) ? app.removeFavorite(tab.path) : app.addFavorite(tab.path)) },
      { label: 'Copier le chemin', run: () => app.copyText(tab.path) },
      { separator: true },
      { label: 'Tout sélectionner', shortcut: 'Ctrl+A', run: () => tab.selectAll() },
      { label: 'Inverser la sélection', shortcut: 'Ctrl+I', run: () => tab.invertSelection() },
      { separator: true },
      { label: 'Propriétés du dossier', shortcut: 'Alt+Enter', run: () => app.ask('props', { path: tab.path }) },
      { label: 'Disques distants…', shortcut: 'Ctrl+Shift+R', run: () => app.ask('remotes') },
      { label: 'Paramètres', shortcut: 'Ctrl+,', run: () => app.ask('settings') },
      { label: 'Raccourcis clavier', shortcut: 'F1', run: () => app.ask('shortcuts') },
    ]);
  }

  function crumbDrop(e: DragEvent, path: string) {
    e.preventDefault();
    if (app.dragPaths) app.transfer(app.dragPaths, path, e.ctrlKey ? 'copy' : 'move');
  }
</script>

<div class="toolbar"><div class="tb">
  <div class="nav">
    <button class="icon-btn" title="Précédent (Alt+←)" disabled={!tab.canBack} onclick={() => tab.back()}><ArrowLeft size={16} /></button>
    <button class="icon-btn wide-only" title="Suivant (Alt+→)" disabled={!tab.canForward} onclick={() => tab.forward()}><ArrowRight size={16} /></button>
    <button class="icon-btn" title="Parent (Alt+↑)" disabled={!tab.listing?.parent && !tab.search} onclick={() => tab.up()}><ArrowUp size={16} /></button>
    <button class="icon-btn" title="Actualiser (F5)" onclick={() => tab.refresh()}><RotateCw size={15} class={tab.loading ? 'spin' : ''} /></button>
  </div>

  <div class="address" class:editing>
    {#if editing}
      <input bind:this={pathInput} class="path-input mono" bind:value={pathText} onkeydown={pathKey} oninput={updateSuggestions} onblur={() => setTimeout(() => { editing = false; suggestions = []; }, 150)} spellcheck="false" />
      {#if suggestions.length}
        <div class="sugs">
          {#each suggestions as s, i (s.path)}
            <button class="sug" class:on={i === sugIndex} onmousedown={(e) => { e.preventDefault(); pathText = s.path; commitPath(); }}>{s.name}</button>
          {/each}
        </div>
      {/if}
    {:else}
      <div class="crumbs" onclick={(e) => { if (e.target === e.currentTarget) startEdit(); }} role="presentation">
        {#if tab.path === TRASH}
          <span class="crumb last">Corbeille</span>
        {:else}
          {#each tab.listing?.segments ?? [] as s, i (s.path)}
            {@const last = i === (tab.listing?.segments.length ?? 0) - 1}
            {#if i > 0 || s.name !== '/'}
              <button class="crumb" class:last onclick={() => tab.go(s.path)} ondragover={(e) => app.dragPaths && e.preventDefault()} ondrop={(e) => crumbDrop(e, s.path)}>{s.name === '/' ? '' : s.name}</button>
            {/if}
            <button class="sep" onclick={(e) => crumbMenu(e, s.path)} aria-label="Sous-dossiers"><ChevronRight size={13} /></button>
          {/each}
          {#if tab.error && !tab.listing}<span class="crumb last mono">{tab.path}</span>{/if}
        {/if}
        <span class="fill" onclick={startEdit} role="presentation"></span>
      </div>
    {/if}
  </div>

  <div class="search" class:active={!!tab.search || !!tab.filter}>
    <Search size={14} />
    <input bind:this={searchInput} bind:value={searchText} oninput={onSearchInput} onkeydown={searchKey} placeholder={tab.search ? 'Recherche…' : 'Rechercher'} title="Tapez pour filtrer · Entrée pour une recherche récursive" spellcheck="false" disabled={tab.path === TRASH} />
    <button class="opt" class:on={contentSearch} title="Chercher aussi dans le contenu des fichiers" onclick={() => (contentSearch = !contentSearch)}><FileSearch size={14} /></button>
    {#if searchText || tab.search}<button class="opt" title="Effacer (Échap)" onclick={clearSearch}><X size={14} /></button>{/if}
  </div>

  <div class="actions">
    <button class="icon-btn" title="Nouveau dossier (Ctrl+Shift+N)" disabled={tab.path === TRASH} onclick={() => app.newFolder(tab)}><FolderPlus size={16} /></button>
    <div class="seg wide-only">
      <button class="icon-btn" class:on={tab.view === 'grid'} title="Grille (Ctrl+1)" onclick={() => (tab.view = 'grid')}><LayoutGrid size={15} /></button>
      <button class="icon-btn" class:on={tab.view === 'list'} title="Liste (Ctrl+2)" onclick={() => (tab.view = 'list')}><List size={16} /></button>
    </div>
    <button class="icon-btn wide-only" title="Trier" onclick={sortMenu}><ArrowDownUp size={15} /></button>
    <button class="icon-btn wide-only" class:on={app.settings.showHidden} title="Fichiers cachés (Ctrl+H)" onclick={() => { app.settings.showHidden = !app.settings.showHidden; app.save(); }}>
      {#if app.settings.showHidden}<Eye size={15} />{:else}<EyeOff size={15} />{/if}
    </button>
    <button class="icon-btn wide-only" class:on={app.settings.showPreview} title="Aperçu (Ctrl+P)" onclick={() => { app.settings.showPreview = !app.settings.showPreview; app.save(); }}><PanelRight size={15} /></button>
    <button class="icon-btn" title="Plus" onclick={moreMenu}><EllipsisVertical size={16} /></button>
  </div>
</div></div>

<style>
  .toolbar { container-type: inline-size; }
  .tb { display: flex; align-items: center; gap: 8px; padding: 7px 10px; flex: none; border-bottom: 1px solid var(--line); background: var(--bg-1); }
  .nav, .actions { display: flex; align-items: center; gap: 1px; flex: none; }
  .seg { display: flex; padding: 0 2px; margin: 0 2px; border-left: 1px solid var(--line); border-right: 1px solid var(--line); }
  .address {
    flex: 1; min-width: 120px; height: 32px; position: relative; border-radius: 8px; background: var(--bg-2); border: 1px solid var(--line);
    transition: border-color 0.15s, box-shadow 0.15s;
  }
  .address.editing { border-color: var(--accent-line); box-shadow: 0 0 0 3px var(--accent-soft); }
  .crumbs { height: 100%; display: flex; align-items: center; justify-content: flex-end; padding: 0 4px; overflow: hidden; cursor: text; }
  .crumbs > * { flex-shrink: 0; }
  .crumbs > .fill { flex: 1 1 0; min-width: 0; }
  .crumb {
    flex: none; max-width: 220px; height: 24px; padding: 0 6px; border: 0; border-radius: 5px; background: none; color: var(--fg-2);
    overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12.5px; cursor: pointer;
  }
  .crumb:hover { background: var(--bg-4); color: var(--fg); }
  .crumb.last { color: var(--fg); font-weight: 550; }
  .sep { flex: none; width: 18px; height: 24px; border: 0; border-radius: 4px; background: none; color: var(--fg-3); display: grid; place-items: center; padding: 0; }
  .sep:hover { background: var(--bg-4); color: var(--fg); }
  .crumbs > .sep:last-of-type { opacity: 0.4; }
  .fill { flex: 1; align-self: stretch; }
  .path-input { width: 100%; height: 100%; border: 0; outline: none; background: transparent; padding: 0 12px; font-size: 12px; }
  .sugs { position: absolute; left: 0; right: 0; top: calc(100% + 6px); z-index: 30; background: var(--glass); backdrop-filter: blur(16px); border-radius: 9px; box-shadow: var(--shadow); padding: 4px; animation: pop-in 0.12s var(--ease); }
  .sug { display: block; width: 100%; text-align: left; border: 0; background: none; padding: 6px 10px; border-radius: 6px; color: var(--fg-2); }
  .sug:hover, .sug.on { background: var(--accent-soft); color: var(--fg); }
  .search {
    flex: none; width: clamp(160px, 22%, 300px); height: 32px; display: flex; align-items: center; gap: 6px; padding: 0 4px 0 10px;
    border-radius: 8px; background: var(--bg-2); border: 1px solid var(--line); color: var(--fg-3); transition: border-color 0.15s, box-shadow 0.15s;
  }
  .search:focus-within, .search.active { border-color: var(--accent-line); }
  .search:focus-within { box-shadow: 0 0 0 3px var(--accent-soft); }
  .search input { flex: 1; min-width: 0; border: 0; outline: none; background: none; font-size: 12.5px; }
  .search input::placeholder { color: var(--fg-3); }
  .opt { width: 24px; height: 24px; border: 0; border-radius: 5px; background: none; color: var(--fg-3); display: grid; place-items: center; flex: none; }
  .opt:hover { background: var(--bg-4); color: var(--fg); }
  .opt.on { color: var(--accent); background: var(--accent-soft); }
  @container (max-width: 760px) {
    .search { width: 150px; }
    .wide-only { display: none !important; }
  }
  @container (max-width: 540px) {
    .search { width: 34px; padding: 0; justify-content: center; overflow: hidden; transition: width 0.2s var(--ease); }
    .search:focus-within, .search.active { width: 150px; padding: 0 4px 0 10px; justify-content: flex-start; }
    .search:not(:focus-within):not(.active) input, .search:not(:focus-within):not(.active) .opt { display: none; }
  }
</style>
