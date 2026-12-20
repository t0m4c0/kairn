<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { app } from './lib/state.svelte';
  import { api, on, type JobProgress, type JobDone } from './lib/api';
  import { handleGlobalKey } from './lib/commands';
  import TitleBar from './lib/components/TitleBar.svelte';
  import Sidebar from './lib/components/Sidebar.svelte';
  import PaneView from './lib/components/PaneView.svelte';
  import PreviewPane from './lib/components/PreviewPane.svelte';
  import ContextMenu from './lib/components/ContextMenu.svelte';
  import Modals from './lib/components/Modals.svelte';
  import Palette from './lib/components/Palette.svelte';
  import Toasts from './lib/components/Toasts.svelte';
  import Splitter from './lib/components/Splitter.svelte';

  let systemDark = $state(true);

  onMount(() => {
    const mq = window.matchMedia('(prefers-color-scheme: dark)');
    systemDark = mq.matches;
    mq.onchange = (e) => (systemDark = e.matches);
    app.init();
    const un = [
      on<string[]>('fs-changed', (p) => app.onFsChanged(p)),
      on<JobProgress>('job-progress', (p) => {
        const j = app.jobs.find((j) => j.id === p.id);
        if (j) j.progress = p;
      }),
      on<JobDone>('job-done', (d) => {
        app.doneIds.add(d.id);
        // the job may not be registered yet if it finished instantly
        setTimeout(() => {
          app.jobs = app.jobs.filter((j) => j.id !== d.id);
          if (d.cancelled) app.toast('Opération annulée', 'info');
          else if (!d.ok) app.toast(d.error ?? 'Erreur', 'error');
          else {
            const verb: Record<string, string> = { copy: 'Copie terminée', move: 'Déplacement terminé', compress: 'Archive créée', extract: 'Extraction terminée' };
            app.toast(verb[d.kind] + (d.skipped ? ` (${d.skipped} ignoré${d.skipped > 1 ? 's' : ''})` : ''), 'ok');
          }
          app.refreshAll();
          if (d.output.length === 1 && (d.kind === 'compress' || d.kind === 'extract')) {
            const t = app.tab;
            setTimeout(() => t.selectOnly(d.output[0]), 300);
          }
        }, 50);
      }),
      on<{ id: number; entries: any[] }>('search-results', (b) => {
        for (const p of app.panes) for (const t of p.tabs) if (t.search?.id === b.id) t.search.results = [...t.search.results, ...b.entries];
      }),
      on<{ id: number; count: number; scanned: number; cancelled: boolean }>('search-done', (d) => {
        for (const p of app.panes) for (const t of p.tabs) if (t.search?.id === d.id) { t.search.running = false; t.search.scanned = d.scanned; }
      }),
    ];
    const prevent = (e: MouseEvent) => {
      const t = e.target as HTMLElement;
      if (!t.closest('input, textarea')) e.preventDefault();
    };
    window.addEventListener('contextmenu', prevent);
    // flush pending settings (session, favorites…) before the window closes
    const unClose = getCurrentWindow().onCloseRequested(async () => {
      app.persistSession();
      await api.saveSettings($state.snapshot(app.settings)).catch(() => {});
    });
    un.push(unClose as any);
    return () => {
      un.forEach((p) => p.then((f) => f()));
      window.removeEventListener('contextmenu', prevent);
    };
  });

  const theme = $derived(app.settings.theme === 'auto' ? (systemDark ? 'dark' : 'light') : app.settings.theme);
  $effect(() => {
    const r = document.documentElement;
    r.dataset.theme = theme;
    r.dataset.density = app.settings.density;
    r.style.setProperty('--accent', app.settings.accent);
  });
  $effect(() => {
    if (app.ready) getCurrentWindow().setDecorations(app.settings.nativeTitlebar).catch(() => {});
  });
  $effect(() => {
    if (app.ready) document.title = `${app.tab?.title ?? ''} — Kairn`;
  });

  function mouseNav(e: MouseEvent) {
    if (e.button === 3) { e.preventDefault(); app.tab.back(); }
    if (e.button === 4) { e.preventDefault(); app.tab.forward(); }
  }
</script>

<svelte:window onkeydown={handleGlobalKey} onmouseup={mouseNav} />

<div class="shell" class:native={app.settings.nativeTitlebar}>
  {#if !app.settings.nativeTitlebar}<TitleBar />{/if}
  {#if app.ready}
    <div class="body">
      <Sidebar />
      <Splitter bind:size={app.settings.sidebarWidth} min={170} max={420} onend={() => app.save()} />
      <main class="panes" class:dual={app.dual}>
        <PaneView index={0} />
        {#if app.dual}
          <div class="divider"></div>
          <PaneView index={1} />
        {/if}
      </main>
      {#if app.settings.showPreview}
        <Splitter bind:size={app.settings.previewWidth} min={240} max={640} invert onend={() => app.save()} />
        <PreviewPane />
      {/if}
    </div>
  {:else}
    <div class="boot"><img src="/kairn.svg" alt="" /></div>
  {/if}
</div>

<ContextMenu />
<Modals />
{#if app.palette}<Palette />{/if}
<Toasts />

<style>
  .shell { height: 100%; display: flex; flex-direction: column; background: var(--bg); }
  .body { flex: 1; display: flex; min-height: 0; }
  .panes { flex: 1; display: flex; min-width: 0; background: var(--bg-1); border-left: 1px solid var(--line); border-right: 1px solid var(--line); }
  .panes > :global(*) { flex: 1; min-width: 0; }
  .divider { flex: 0 0 1px !important; background: var(--line-2); }
  .boot { flex: 1; display: grid; place-items: center; }
  .boot img { width: 72px; opacity: 0.6; animation: fade-in 0.6s; }
</style>
