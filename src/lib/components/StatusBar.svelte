<script lang="ts">
  import { app, type Tab } from '../state.svelte';
  import { api } from '../api';
  import { fmtSize } from '../util';
  import { LoaderCircle, X } from '@lucide/svelte';

  let { tab }: { tab: Tab } = $props();

  let free = $state<[number, number] | null>(null);
  $effect(() => {
    const p = tab.path;
    if (!p || p.startsWith('kairn://')) { free = null; return; }
    api.freeSpace(p).then((f) => (free = f)).catch(() => (free = null));
  });

  const total = $derived(tab.visible.length);
  const sel = $derived(tab.selection);
  const selSize = $derived(sel.reduce((a, e) => a + (e.isDir ? 0 : e.size), 0));
  const dirs = $derived(tab.visible.filter((e) => e.isDir).length);
  const job = $derived(app.jobs[0]);
  const pct = $derived(job?.progress && job.progress.bytesTotal ? job.progress.bytesDone / job.progress.bytesTotal : job?.progress?.itemsTotal ? job.progress.itemsDone / job.progress.itemsTotal : 0);
</script>

<div class="sb"><footer class="status mono">
  <span>{total} élément{total > 1 ? 's' : ''}{#if dirs && total !== dirs}&nbsp;· {dirs} dossier{dirs > 1 ? 's' : ''}{/if}</span>
  {#if sel.length}
    <span class="acc">· {sel.length} sélectionné{sel.length > 1 ? 's' : ''}{#if selSize} ({fmtSize(selSize)}){/if}</span>
  {/if}
  {#if app.clipboard}<span class="dim">· presse-papiers : {app.clipboard.paths.length} ({app.clipboard.mode === 'cut' ? 'couper' : 'copier'})</span>{/if}

  <span class="grow"></span>

  {#if job}
    <button class="job" onclick={() => app.ask('jobs')} title="Voir les opérations">
      <LoaderCircle size={12} class="spin" />
      <span class="jl">{job.label}{app.jobs.length > 1 ? ` +${app.jobs.length - 1}` : ''}</span>
      <span class="pbar"><span style:width="{pct * 100}%"></span></span>
      <span>{Math.round(pct * 100)}%</span>
    </button>
    <button class="x" title="Annuler" onclick={() => api.cancelJob(job.id)}><X size={11} /></button>
  {/if}

  {#if free}
    <span class="free" title="Espace libre sur ce volume">
      <span class="fbar"><span style:width="{(1 - free[0] / Math.max(1, free[1])) * 100}%"></span></span>
      {fmtSize(free[0])} libres
    </span>
  {/if}
  <input class="zoom" type="range" min="56" max="192" step="8" bind:value={app.settings.iconSize} onchange={() => app.save()} title="Taille des icônes" disabled={tab.view === 'list'} />
</footer></div>

<style>
  .sb { container-type: inline-size; flex: none; }
  @container (max-width: 560px) { .zoom, .free, .dim { display: none !important; } }
  .status { height: 26px; flex: none; display: flex; align-items: center; gap: 8px; padding: 0 12px; font-size: 10.5px; color: var(--fg-3); border-top: 1px solid var(--line); background: var(--bg-1); white-space: nowrap; overflow: hidden; }
  .acc { color: var(--accent); }
  .dim { opacity: 0.8; }
  .grow { flex: 1; }
  .job { display: flex; align-items: center; gap: 7px; border: 0; background: var(--accent-soft); color: var(--fg-2); border-radius: 5px; padding: 2px 8px; font: inherit; }
  .jl { max-width: 220px; overflow: hidden; text-overflow: ellipsis; }
  .pbar, .fbar { width: 70px; height: 3px; border-radius: 3px; background: var(--bg-4); overflow: hidden; display: inline-block; }
  .pbar span, .fbar span { display: block; height: 100%; background: var(--accent); transition: width 0.2s; }
  .fbar { width: 44px; }
  .fbar span { background: var(--fg-3); }
  .free { display: flex; align-items: center; gap: 6px; }
  .x { border: 0; background: none; color: var(--fg-3); display: grid; place-items: center; width: 18px; height: 18px; border-radius: 4px; }
  .x:hover { background: var(--bg-3); color: var(--danger); }
  .zoom { width: 80px; accent-color: var(--accent); height: 3px; }
  .zoom:disabled { opacity: 0.3; }
</style>
