<script lang="ts">
  import { Plus, X, Trash2, Search, Columns2 } from '@lucide/svelte';
  import { app, TRASH } from '../state.svelte';
  import Toolbar from './Toolbar.svelte';
  import FileView from './FileView.svelte';
  import TrashView from './TrashView.svelte';
  import StatusBar from './StatusBar.svelte';
  import FileIcon from './FileIcon.svelte';

  let { index }: { index: number } = $props();
  const pane = $derived(app.panes[index]);
  const isActive = $derived(!app.dual || app.activePane === index);
  let dragTab = $state<number | null>(null);
  let dropTab = $state<number | null>(null);
  let dropOnTab = $state<number | null>(null);

  function activate() {
    if (app.dual && app.activePane !== index) app.activePane = index;
  }

  function tabMenu(e: MouseEvent, i: number) {
    const t = pane.tabs[i];
    app.openMenu(e, [
      { label: 'Nouvel onglet', shortcut: 'Ctrl+T', run: () => pane.open(t.path) },
      { label: 'Dupliquer', run: () => { pane.active = i; pane.open(t.path); } },
      { label: "Ouvrir dans l'autre panneau", run: () => { app.setDual(true); app.panes[index ? 0 : 1].open(t.path); } },
      { label: 'Ajouter aux favoris', disabled: t.path === TRASH, run: () => app.addFavorite(t.path) },
      { separator: true },
      { label: 'Fermer', shortcut: 'Ctrl+W', run: () => pane.close(i) },
      { label: 'Fermer les autres onglets', disabled: pane.tabs.length < 2, run: () => { pane.tabs = [t]; pane.active = 0; app.syncWatch(); } },
      { label: 'Fermer les onglets à droite', disabled: i === pane.tabs.length - 1, run: () => { pane.tabs = pane.tabs.slice(0, i + 1); pane.active = Math.min(pane.active, i); app.syncWatch(); } },
      { label: 'Rouvrir un onglet fermé', shortcut: 'Ctrl+Shift+T', disabled: !app.closedTabs.length, run: () => app.reopenClosed() },
    ]);
  }

  function onTabDragStart(e: DragEvent, i: number) {
    dragTab = i;
    e.dataTransfer!.effectAllowed = 'move';
    e.dataTransfer!.setData('text/x-kairn-tab', String(i));
  }
  function onTabDragOver(e: DragEvent, i: number) {
    if (dragTab !== null) { e.preventDefault(); dropTab = i; }
    else if (app.dragPaths) { e.preventDefault(); dropOnTab = i; e.dataTransfer!.dropEffect = e.ctrlKey ? 'copy' : 'move'; }
  }
  function onTabDrop(e: DragEvent, i: number) {
    e.preventDefault();
    if (dragTab !== null) pane.move(dragTab, i);
    else if (app.dragPaths && pane.tabs[i].path !== TRASH) app.transfer(app.dragPaths, pane.tabs[i].path, e.ctrlKey ? 'copy' : 'move');
    dragTab = dropTab = dropOnTab = null;
  }
</script>

<section class="pane" class:inactive={!isActive} onmousedown={activate} role="presentation">
  <div class="tabs" ondblclick={(e) => { if (e.target === e.currentTarget) pane.open(pane.tab.path === TRASH ? app.platform!.home : pane.tab.path); }} role="tablist" tabindex="-1">
    {#each pane.tabs as t, i (t.id)}
      <div
        class="tab" class:on={i === pane.active} class:drop-l={dropTab === i && dragTab !== null && dragTab > i} class:drop-r={dropTab === i && dragTab !== null && dragTab < i}
        class:drop-in={dropOnTab === i}
        role="tab" tabindex="0" aria-selected={i === pane.active}
        draggable="true"
        onclick={() => (pane.active = i)}
        onkeydown={(e) => e.key === 'Enter' && (pane.active = i)}
        onauxclick={(e) => { if (e.button === 1) { e.preventDefault(); pane.close(i); } }}
        oncontextmenu={(e) => tabMenu(e, i)}
        ondragstart={(e) => onTabDragStart(e, i)}
        ondragover={(e) => onTabDragOver(e, i)}
        ondragleave={() => { dropTab = null; dropOnTab = null; }}
        ondrop={(e) => onTabDrop(e, i)}
        ondragend={() => (dragTab = dropTab = null)}
        title={t.path}
      >
        <span class="ti">
          {#if t.path === TRASH}<Trash2 size={13} />
          {:else if t.search}<Search size={13} />
          {:else}<FileIcon entry={{ name: '', path: t.path, isDir: true, isSymlink: false, isHidden: false, size: 0, modified: null, created: null, ext: '', readonly: false }} size={15} />{/if}
        </span>
        <span class="tt">{t.title}</span>
        {#if t.loading || t.search?.running}<span class="busy"></span>{/if}
        <button class="tx" aria-label="Fermer l'onglet" onclick={(e) => { e.stopPropagation(); pane.close(i); }}><X size={12} /></button>
      </div>
    {/each}
    <button class="add" title="Nouvel onglet (Ctrl+T)" onclick={() => pane.open(pane.tab.path === TRASH ? app.platform!.home : pane.tab.path)}><Plus size={15} /></button>
    {#if index === 0}
      <button class="add dual" class:on={app.dual} title="Double panneau (F3)" onclick={() => app.setDual(!app.dual)}><Columns2 size={14} /></button>
    {/if}
  </div>

  {#key pane.tab.id}
    <Toolbar tab={pane.tab} />
    {#if pane.tab.path === TRASH}
      <TrashView tab={pane.tab} />
    {:else}
      <FileView tab={pane.tab} active={isActive} />
    {/if}
    <StatusBar tab={pane.tab} />
  {/key}
</section>

<style>
  .pane { display: flex; flex-direction: column; min-height: 0; position: relative; }
  .pane.inactive { opacity: 0.82; }
  .pane.inactive::after { content: ''; position: absolute; inset: 0; pointer-events: none; }
  .tabs {
    display: flex; align-items: flex-end; gap: 2px; padding: 6px 8px 0; height: 40px; flex: none;
    background: var(--bg); border-bottom: 1px solid var(--line); overflow-x: auto; overflow-y: hidden; scrollbar-width: none;
  }
  .tabs::-webkit-scrollbar { display: none; }
  .tab {
    position: relative; display: flex; align-items: center; gap: 8px; height: 33px; padding: 0 6px 0 12px;
    min-width: 110px; max-width: 220px; flex: 0 1 200px; border-radius: 8px 8px 0 0; color: var(--fg-3);
    border: 1px solid transparent; border-bottom: 0; transition: background 0.12s, color 0.12s;
  }
  .tab:hover { background: var(--bg-2); color: var(--fg-2); }
  .tab.on { background: var(--bg-1); color: var(--fg); border-color: var(--line); margin-bottom: -1px; height: 34px; }
  .tab.on::before { content: ''; position: absolute; left: 10px; right: 10px; top: -1px; height: 2px; border-radius: 0 0 2px 2px; background: var(--accent); }
  .inactive .tab.on::before { background: var(--fg-3); }
  .tab.drop-l { box-shadow: inset 2px 0 0 var(--accent); }
  .tab.drop-r { box-shadow: inset -2px 0 0 var(--accent); }
  .tab.drop-in { background: var(--accent-soft); }
  .ti { display: grid; flex: none; }
  .tt { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12.5px; }
  .tx { width: 20px; height: 20px; border-radius: 5px; border: 0; background: none; color: inherit; display: grid; place-items: center; opacity: 0; flex: none; }
  .tab:hover .tx, .tab.on .tx { opacity: 0.7; }
  .tx:hover { background: var(--bg-4); opacity: 1 !important; }
  .busy { width: 10px; height: 10px; border-radius: 50%; border: 1.5px solid var(--accent); border-right-color: transparent; animation: spin 0.8s linear infinite; flex: none; }
  .add { width: 28px; height: 28px; margin: 0 0 3px 4px; border-radius: 7px; border: 0; background: none; color: var(--fg-3); display: grid; place-items: center; flex: none; }
  .add:hover { background: var(--bg-2); color: var(--fg); }
  .add.dual { margin-left: auto; }
  .add.on { color: var(--accent); }
</style>
