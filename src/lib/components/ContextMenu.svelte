<script lang="ts">
  import { tick } from 'svelte';
  import { ChevronRight, X } from '@lucide/svelte';
  import { app, type MenuItem } from '../state.svelte';

  let el = $state<HTMLDivElement>();
  let x = $state(0);
  let y = $state(0);
  let sub = $state<{ items: MenuItem[]; x: number; y: number } | null>(null);
  let subEl = $state<HTMLDivElement>();
  let hoverIdx = $state(-1);

  $effect(() => {
    const m = app.menu;
    sub = null;
    hoverIdx = -1;
    if (!m) return;
    x = m.x;
    y = m.y;
    tick().then(() => {
      if (!el) return;
      const r = el.getBoundingClientRect();
      if (x + r.width > innerWidth - 6) x = Math.max(6, innerWidth - r.width - 6);
      if (y + r.height > innerHeight - 6) y = Math.max(6, innerHeight - r.height - 6);
      el.focus();
    });
  });

  function run(it: MenuItem) {
    if (it.disabled || it.children) return;
    app.menu = null;
    it.run?.();
  }

  async function openSub(ev: MouseEvent, it: MenuItem) {
    if (!it.children) { sub = null; return; }
    const r = (ev.currentTarget as HTMLElement).getBoundingClientRect();
    sub = { items: it.children, x: r.right + 2, y: r.top - 5 };
    await tick();
    if (subEl) {
      const sr = subEl.getBoundingClientRect();
      if (sr.right > innerWidth - 6) sub = { ...sub, x: r.left - sr.width - 2 };
      if (sr.bottom > innerHeight - 6) sub = { ...sub!, y: innerHeight - sr.height - 6 };
    }
  }

  function key(e: KeyboardEvent) {
    const items = app.menu?.items.filter((i) => !i.separator && !i.disabled && !i.swatches) ?? [];
    if (e.key === 'Escape') { app.menu = null; e.preventDefault(); }
    else if (e.key === 'ArrowDown') { hoverIdx = (hoverIdx + 1) % items.length; e.preventDefault(); }
    else if (e.key === 'ArrowUp') { hoverIdx = (hoverIdx - 1 + items.length) % items.length; e.preventDefault(); }
    else if (e.key === 'Enter' && items[hoverIdx]) { run(items[hoverIdx]); e.preventDefault(); }
    e.stopPropagation();
  }

  const selectable = $derived(app.menu?.items.filter((i) => !i.separator && !i.disabled && !i.swatches) ?? []);
</script>

{#snippet list(items: MenuItem[], isSub: boolean)}
  {#each items as it, i (i)}
    {#if it.separator}
      <div class="sep"></div>
    {:else if it.swatches}
      <div class="sw-row">
        {#if it.icon}<span class="ic"><it.icon size={14} /></span>{/if}
        <span class="sw-label">{it.label}</span>
        {#each it.swatches as s (s.color)}
          <button class="sw" class:on={s.active} style:background={s.color || 'transparent'} aria-label="Couleur" onclick={() => { app.menu = null; s.run(); }}>
            {#if !s.color}<X size={10} />{/if}
          </button>
        {/each}
      </div>
    {:else}
      <button
        class="mi" class:danger={it.danger} class:hot={!isSub && selectable[hoverIdx] === it} disabled={it.disabled}
        onclick={() => run(it)}
        onmouseenter={(e) => { if (!isSub) openSub(e, it); }}
      >
        <span class="ic">{#if it.icon}<it.icon size={14} />{/if}</span>
        <span class="lb">{it.label}</span>
        {#if it.shortcut}<span class="sc mono">{it.shortcut}</span>{/if}
        {#if it.children}<ChevronRight size={13} />{/if}
      </button>
    {/if}
  {/each}
{/snippet}

{#if app.menu}
  <div class="backdrop" onmousedown={() => (app.menu = null)} oncontextmenu={(e) => { e.preventDefault(); app.menu = null; }} role="presentation"></div>
  <div class="menu" bind:this={el} style:left="{x}px" style:top="{y}px" tabindex="-1" onkeydown={key} role="menu">
    {@render list(app.menu.items, false)}
  </div>
  {#if sub}
    <div class="menu" bind:this={subEl} style:left="{sub.x}px" style:top="{sub.y}px" role="menu">
      {@render list(sub.items, true)}
    </div>
  {/if}
{/if}

<style>
  .backdrop { position: fixed; inset: 0; z-index: 90; }
  .menu {
    position: fixed; z-index: 91; min-width: 220px; max-width: 420px; max-height: calc(100vh - 12px); overflow-y: auto; padding: 5px;
    border-radius: 10px; background: var(--glass); backdrop-filter: blur(18px) saturate(1.3); -webkit-backdrop-filter: blur(18px) saturate(1.3);
    box-shadow: var(--shadow); outline: none; animation: pop-in 0.11s var(--ease);
  }
  .mi {
    width: 100%; display: flex; align-items: center; gap: 10px; height: 30px; padding: 0 10px 0 8px; border: 0; border-radius: 6px;
    background: transparent; color: var(--fg); text-align: left; font-size: 12.5px;
  }
  .mi:hover:not(:disabled), .mi.hot { background: var(--accent-soft); }
  .mi:disabled { opacity: 0.4; cursor: default; }
  .mi.danger { color: var(--danger); }
  .ic { width: 16px; display: grid; place-items: center; color: var(--fg-2); flex: none; }
  .danger .ic { color: var(--danger); }
  .lb { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sc { font-size: 10.5px; color: var(--fg-3); }
  .sep { height: 1px; background: var(--line-2); margin: 4px 6px; }
  .sw-row { display: flex; align-items: center; gap: 5px; padding: 5px 8px; }
  .sw-label { flex: 1; font-size: 12.5px; margin-left: 4px; margin-right: 6px; }
  .sw { width: 15px; height: 15px; border-radius: 50%; border: 1px solid var(--line-2); padding: 0; display: grid; place-items: center; color: var(--fg-3); transition: transform 0.1s; }
  .sw:hover { transform: scale(1.2); }
  .sw.on { box-shadow: 0 0 0 2px var(--bg-1), 0 0 0 3.5px var(--fg); }
</style>
