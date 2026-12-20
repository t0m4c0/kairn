<script lang="ts">
  import { getCurrentWindow } from '@tauri-apps/api/window';
  import { Minus, Square, X, Search, Copy } from '@lucide/svelte';
  import { app } from '../state.svelte';
  import { onMount } from 'svelte';

  const win = getCurrentWindow();
  let maximized = $state(false);

  onMount(() => {
    win.isMaximized().then((m) => (maximized = m));
    const un = win.onResized(() => win.isMaximized().then((m) => (maximized = m)));
    return () => { un.then((f) => f()); };
  });

  function drag(e: MouseEvent) {
    if (e.button !== 0 || (e.target as HTMLElement).closest('button')) return;
    if (e.detail === 2) win.toggleMaximize();
    else win.startDragging();
  }
</script>

<header class="titlebar" onmousedown={drag} role="presentation">
  <div class="brand">
    <svg viewBox="150 230 724 580" width="20" height="16" aria-hidden="true">
      <rect x="176" y="270" width="269" height="130" rx="50" fill="var(--c-folder-tab)"/>
      <rect x="176" y="326" width="672" height="444" rx="50" fill="var(--c-folder-tab)"/>
      <rect x="176" y="380" width="672" height="390" rx="50" fill="var(--c-folder)"/>
      <path d="M380 450 L380 690 M380 580 L520 450 M430 540 L560 690" fill="none" stroke="var(--bg)" stroke-width="58" stroke-linecap="round" stroke-linejoin="round"/>
      <circle cx="650" cy="660" r="34" fill="var(--accent)"/>
    </svg>
    <span class="name mono">KAIRN</span>
  </div>

  <button class="cmd" onclick={() => (app.palette = true)}>
    <Search size={13} />
    <span>Commandes, dossiers récents…</span>
    <span class="kbd">Ctrl K</span>
  </button>

  <div class="controls">
    <button aria-label="Réduire" onclick={() => win.minimize()}><Minus size={15} /></button>
    <button aria-label="Agrandir" onclick={() => win.toggleMaximize()}>
      {#if maximized}<Copy size={12} />{:else}<Square size={12} />{/if}
    </button>
    <button aria-label="Fermer" class="close" onclick={() => win.close()}><X size={16} /></button>
  </div>
</header>

<style>
  .titlebar {
    height: 38px; flex: none; display: grid; grid-template-columns: 1fr auto 1fr; align-items: center;
    padding-left: 14px; background: var(--bg); border-bottom: 1px solid var(--line);
  }
  .brand { display: flex; align-items: center; gap: 9px; }
  .name { font-size: 11px; font-weight: 700; letter-spacing: 0.32em; color: var(--fg-2); }
  .cmd {
    width: min(420px, 40vw); height: 26px; display: flex; align-items: center; gap: 8px; padding: 0 6px 0 10px;
    border-radius: 7px; border: 1px solid var(--line); background: var(--bg-1); color: var(--fg-3); font-size: 12px;
    transition: border-color 0.15s, color 0.15s;
  }
  .cmd:hover { border-color: var(--line-2); color: var(--fg-2); }
  .cmd span:nth-child(2) { flex: 1; text-align: left; }
  .controls { justify-self: end; display: flex; height: 100%; }
  .controls button {
    width: 46px; height: 100%; border: 0; background: transparent; color: var(--fg-2); display: grid; place-items: center;
  }
  .controls button:hover { background: var(--bg-3); color: var(--fg); }
  .controls .close:hover { background: #e5484d; color: #fff; }
</style>
