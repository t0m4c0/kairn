<script lang="ts">
  import { onMount } from 'svelte';
  import { RotateCcw, Trash2, TriangleAlert } from '@lucide/svelte';
  import { app, type Tab } from '../state.svelte';
  import { api, type TrashEntry } from '../api';
  import { fmtDate } from '../util';
  import FileIcon from './FileIcon.svelte';

  let { tab }: { tab: Tab } = $props();
  let items = $state<TrashEntry[]>([]);
  let selected = $state<Set<string>>(new Set());
  let error = $state<string | null>(null);
  let loading = $state(true);

  async function load() {
    loading = true;
    try { items = await api.trashList(); error = null; } catch (e) { error = String(e); }
    loading = false;
    selected = new Set();
  }
  onMount(load);

  function click(e: MouseEvent, id: string) {
    const s = new Set(e.ctrlKey || e.shiftKey ? selected : []);
    s.has(id) && (e.ctrlKey || e.shiftKey) ? s.delete(id) : s.add(id);
    selected = s;
  }

  async function restore(ids: string[]) {
    try { await api.trashRestore(ids); app.toast(`${ids.length} élément(s) restauré(s)`, 'ok'); app.refreshAll(); } catch (e) { app.toast(String(e), 'error'); }
    load();
  }
  async function purge(ids?: string[]) {
    const ok = await app.confirm(ids ? 'Supprimer définitivement ?' : 'Vider la corbeille ?', ids ? `${ids.length} élément(s) seront supprimés définitivement.` : `Les ${items.length} éléments de la corbeille seront supprimés définitivement.`, { ok: 'Supprimer', danger: true });
    if (!ok) return;
    try { await api.trashPurge(ids); app.toast('Corbeille mise à jour', 'ok'); } catch (e) { app.toast(String(e), 'error'); }
    load();
  }
  function menu(e: MouseEvent, id: string) {
    if (!selected.has(id)) selected = new Set([id]);
    const ids = [...selected];
    app.openMenu(e, [
      { label: 'Restaurer', icon: RotateCcw, run: () => restore(ids) },
      { label: 'Supprimer définitivement', icon: Trash2, danger: true, run: () => purge(ids) },
    ]);
  }
  const ext = (n: string) => (n.includes('.') ? n.split('.').pop()!.toLowerCase() : '');
  $effect(() => { void tab; });
</script>

<div class="bar">
  <span class="label">Corbeille · {items.length} élément{items.length > 1 ? 's' : ''}</span>
  <span class="grow"></span>
  <button class="btn" disabled={!selected.size} onclick={() => restore([...selected])}><RotateCcw size={14} />Restaurer</button>
  <button class="btn" disabled={!selected.size} onclick={() => purge([...selected])}>Supprimer</button>
  <button class="btn danger" disabled={!items.length} onclick={() => purge()}><Trash2 size={14} />Vider</button>
</div>

<div class="list">
  {#if error}
    <div class="empty"><TriangleAlert size={28} /><div>{error}</div></div>
  {:else if !items.length && !loading}
    <div class="empty"><Trash2 size={34} /><div>La corbeille est vide</div></div>
  {:else}
    {#each items as t (t.id)}
      <div class="row" class:sel={selected.has(t.id)} onclick={(e) => click(e, t.id)} ondblclick={() => restore([t.id])} oncontextmenu={(e) => menu(e, t.id)} role="option" aria-selected={selected.has(t.id)} tabindex="-1" onkeydown={() => {}}>
        <FileIcon entry={{ name: t.name, path: t.id, isDir: !t.name.includes('.'), isSymlink: false, isHidden: false, size: 0, modified: null, created: null, ext: ext(t.name), readonly: false }} size={18} />
        <span class="nm">{t.name}</span>
        <span class="orig mono">{t.originalParent}</span>
        <span class="dt mono">{fmtDate(t.deleted)}</span>
      </div>
    {/each}
  {/if}
</div>

<style>
  .bar { display: flex; align-items: center; gap: 6px; padding: 8px 12px; border-bottom: 1px solid var(--line); flex: none; }
  .grow { flex: 1; }
  .list { flex: 1; overflow: auto; padding: 4px 6px; position: relative; }
  .row { display: flex; align-items: center; gap: 12px; height: var(--row); padding: 0 10px; border-radius: 6px; }
  .row:hover { background: color-mix(in oklab, var(--fg) 5%, transparent); }
  .row.sel { background: var(--accent-soft); box-shadow: inset 0 0 0 1px var(--accent-line); }
  .nm { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .orig { width: 38%; font-size: 11px; color: var(--fg-3); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; direction: rtl; text-align: left; }
  .dt { width: 140px; font-size: 11px; color: var(--fg-2); }
  .empty { position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; color: var(--fg-3); }
</style>
