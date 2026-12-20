<script lang="ts">
  import { onMount } from 'svelte';
  import { Search, CornerDownLeft, Folder, Zap, Star, Clock, Cloud } from '@lucide/svelte';
  import { app } from '../state.svelte';
  import { commands, fmtKeys } from '../commands';

  interface Item { id: string; label: string; hint?: string; keys?: string; icon: any; run: () => void }

  let q = $state('');
  let idx = $state(0);
  let input = $state<HTMLInputElement>();
  let listEl = $state<HTMLDivElement>();

  onMount(() => input?.focus());

  function score(text: string, query: string): number {
    if (!query) return 1;
    const t = text.toLowerCase();
    const qq = query.toLowerCase();
    const i = t.indexOf(qq);
    if (i >= 0) return 100 - i;
    let ti = 0, s = 0;
    for (const ch of qq) {
      const f = t.indexOf(ch, ti);
      if (f < 0) return 0;
      s += f === ti ? 3 : 1;
      ti = f + 1;
    }
    return s;
  }

  const items = $derived.by(() => {
    const all: Item[] = [];
    const query = q.trim();
    if (/^([~/\\]|[A-Za-z]:)/.test(query)) all.push({ id: 'goto', label: `Aller à ${query}`, icon: CornerDownLeft, run: () => app.tab.go(query) });
    for (const f of app.settings.favorites) all.push({ id: 'fav:' + f.path, label: f.name, hint: f.path, icon: Star, run: () => app.tab.go(f.path) });
    for (const r of app.settings.recent) all.push({ id: 'rec:' + r, label: r.split(/[\\/]/).filter(Boolean).pop() || r, hint: r, icon: Clock, run: () => app.tab.go(r) });
    for (const r of app.remotes) all.push({ id: 'rem:' + r.name, label: `Distant : ${r.name}`, hint: r.kind, icon: Cloud, run: () => app.mountRemote(r.name) });
    for (const c of commands()) all.push({ id: c.id, label: c.label, hint: c.group, keys: c.keys, icon: Zap, run: c.run });
    for (const e of app.tab.visible.filter((x) => x.isDir).slice(0, 300)) all.push({ id: 'dir:' + e.path, label: e.name, hint: 'Dossier courant', icon: Folder, run: () => app.tab.go(e.path) });
    const seen = new Set<string>();
    const out = all
      .map((it) => ({ it, s: score(it.label + ' ' + (it.hint ?? ''), query) + (it.id === 'goto' ? 1000 : 0) }))
      .filter((x) => x.s > 0 && !seen.has(x.it.id) && seen.add(x.it.id))
      .sort((a, b) => b.s - a.s)
      .slice(0, 60)
      .map((x) => x.it);
    return query ? out : out.filter((i) => !i.id.startsWith('dir:')).slice(0, 40);
  });

  $effect(() => { void q; idx = 0; });

  function run(it: Item) {
    app.palette = false;
    setTimeout(() => it.run(), 0);
  }

  function key(e: KeyboardEvent) {
    if (e.key === 'Escape') { app.palette = false; e.preventDefault(); }
    else if (e.key === 'ArrowDown') { idx = Math.min(items.length - 1, idx + 1); e.preventDefault(); scroll(); }
    else if (e.key === 'ArrowUp') { idx = Math.max(0, idx - 1); e.preventDefault(); scroll(); }
    else if (e.key === 'Enter' && items[idx]) { run(items[idx]); e.preventDefault(); }
    e.stopPropagation();
  }
  function scroll() {
    requestAnimationFrame(() => listEl?.querySelector('.on')?.scrollIntoView({ block: 'nearest' }));
  }
</script>

<div class="overlay" onmousedown={(e) => e.target === e.currentTarget && (app.palette = false)} role="presentation">
  <div class="palette">
    <div class="in">
      <Search size={16} />
      <input bind:this={input} bind:value={q} onkeydown={key} placeholder="Tapez une commande, un dossier, un chemin…" spellcheck="false" />
      <span class="kbd">Échap</span>
    </div>
    <div class="list" bind:this={listEl}>
      {#each items as it, i (it.id)}
        <button class="it" class:on={i === idx} onmouseenter={() => (idx = i)} onclick={() => run(it)}>
          <span class="ic"><it.icon size={14} /></span>
          <span class="lb">{it.label}</span>
          {#if it.hint}<span class="hint mono">{it.hint}</span>{/if}
          {#if it.keys}<span class="kbd">{fmtKeys(it.keys)}</span>{/if}
        </button>
      {:else}
        <div class="none">Aucun résultat</div>
      {/each}
    </div>
  </div>
</div>

<style>
  .overlay { position: fixed; inset: 0; z-index: 85; background: rgba(4, 6, 10, 0.4); display: flex; justify-content: center; padding-top: 12vh; animation: fade-in 0.12s; }
  .palette { width: min(620px, calc(100vw - 40px)); max-height: 62vh; display: flex; flex-direction: column; background: var(--glass); backdrop-filter: blur(22px) saturate(1.4); -webkit-backdrop-filter: blur(22px) saturate(1.4); border-radius: 14px; box-shadow: var(--shadow); overflow: hidden; animation: pop-in 0.14s var(--ease); align-self: flex-start; }
  .in { display: flex; align-items: center; gap: 10px; padding: 0 14px; height: 50px; border-bottom: 1px solid var(--line-2); color: var(--fg-3); }
  .in input { flex: 1; border: 0; outline: none; background: none; font-size: 15px; color: var(--fg); }
  .list { overflow-y: auto; padding: 6px; }
  .it { width: 100%; display: flex; align-items: center; gap: 10px; height: 36px; padding: 0 10px; border: 0; border-radius: 8px; background: none; color: var(--fg); text-align: left; }
  .it.on { background: var(--accent-soft); }
  .it.on .ic { color: var(--accent); }
  .ic { color: var(--fg-3); display: grid; flex: none; }
  .lb { flex: none; max-width: 50%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .hint { flex: 1; font-size: 10.5px; color: var(--fg-3); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; text-align: right; }
  .none { padding: 24px; text-align: center; color: var(--fg-3); }
</style>
