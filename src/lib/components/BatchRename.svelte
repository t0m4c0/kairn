<script lang="ts">
  import { app, type Tab } from '../state.svelte';
  import { api, type Entry } from '../api';

  let { entries, tab }: { entries: Entry[]; tab: Tab } = $props();

  let mode = $state<'replace' | 'pattern' | 'affix' | 'case'>('replace');
  let find = $state('');
  let repl = $state('');
  let regex = $state(false);
  let pattern = $state('Fichier ###');
  let start = $state(1);
  let prefix = $state('');
  let suffix = $state('');
  let caseMode = $state<'lower' | 'upper' | 'title'>('lower');
  let keepExt = $state(true);
  let busy = $state(false);

  function split(n: string, isDir: boolean): [string, string] {
    if (isDir || !keepExt) return [n, ''];
    const i = n.lastIndexOf('.');
    return i > 0 ? [n.slice(0, i), n.slice(i)] : [n, ''];
  }

  const preview = $derived.by(() => {
    let re: RegExp | null = null;
    let reErr = '';
    if (mode === 'replace' && regex && find) {
      try { re = new RegExp(find, 'g'); } catch (e) { reErr = String(e); }
    }
    const out = entries.map((e, i) => {
      const [stem, ext] = split(e.name, e.isDir);
      let s = stem;
      if (mode === 'replace' && find) s = re ? s.replace(re, repl) : s.split(find).join(repl);
      else if (mode === 'pattern') {
        const n = start + i;
        s = pattern.replace(/#+/g, (m) => String(n).padStart(m.length, '0')).replace(/\{name\}/g, stem);
      } else if (mode === 'affix') s = prefix + s + suffix;
      else if (mode === 'case') s = caseMode === 'lower' ? s.toLowerCase() : caseMode === 'upper' ? s.toUpperCase() : s.toLowerCase().replace(/(^|[\s_\-.])(\p{L})/gu, (_, a, b) => a + b.toUpperCase());
      return { e, name: s + ext };
    });
    const names = out.map((o) => o.name);
    const dup = new Set(names.filter((n, i) => names.indexOf(n) !== i));
    return { out, dup, reErr };
  });
  const changes = $derived(preview.out.filter((o) => o.name !== o.e.name && o.name.trim()));

  async function apply() {
    if (preview.dup.size) return;
    busy = true;
    try {
      const res = await api.batchRename(changes.map((c) => [c.e.path, c.name]));
      const errs = res.filter((r) => 'Err' in r);
      app.toast(errs.length ? `${changes.length - errs.length} renommé(s), ${errs.length} erreur(s)` : `${changes.length} élément(s) renommé(s)`, errs.length ? 'error' : 'ok');
      await tab.refresh();
      app.closeModal(null);
    } catch (e) { app.toast(String(e), 'error'); }
    busy = false;
  }
</script>

<h3>Renommer {entries.length} éléments</h3>
<div class="tabs">
  {#each [['replace', 'Rechercher / remplacer'], ['pattern', 'Numéroter'], ['affix', 'Préfixe / suffixe'], ['case', 'Casse']] as [v, l] (v)}
    <button class:on={mode === v} onclick={() => (mode = v as any)}>{l}</button>
  {/each}
</div>

<div class="opts">
  {#if mode === 'replace'}
    <input class="field" bind:value={find} placeholder="Rechercher" spellcheck="false" />
    <input class="field" bind:value={repl} placeholder="Remplacer par" spellcheck="false" />
    <label class="chk"><input type="checkbox" bind:checked={regex} />Regex</label>
  {:else if mode === 'pattern'}
    <input class="field" bind:value={pattern} placeholder="Vacances ### ou {'{name}'}_##" spellcheck="false" />
    <input class="field num" type="number" bind:value={start} min="0" title="Début" />
  {:else if mode === 'affix'}
    <input class="field" bind:value={prefix} placeholder="Préfixe" spellcheck="false" />
    <input class="field" bind:value={suffix} placeholder="Suffixe" spellcheck="false" />
  {:else}
    <select class="field" bind:value={caseMode}><option value="lower">minuscules</option><option value="upper">MAJUSCULES</option><option value="title">Première Lettre En Majuscule</option></select>
  {/if}
  <label class="chk"><input type="checkbox" bind:checked={keepExt} />Garder l'extension</label>
</div>
{#if mode === 'pattern'}<small class="dim"># = numéro (### → 001), {'{name}'} = nom d'origine</small>{/if}
{#if preview.reErr}<small class="err">{preview.reErr}</small>{/if}

<div class="table">
  {#each preview.out as o (o.e.path)}
    <div class="r" class:changed={o.name !== o.e.name} class:dup={preview.dup.has(o.name)}>
      <span class="mono">{o.e.name}</span><span class="arrow">→</span><span class="mono">{o.name}</span>
    </div>
  {/each}
</div>
<div class="row">
  {#if preview.dup.size}<span class="err">Noms en double</span>{/if}
  <button class="btn ghost" onclick={() => app.closeModal(null)}>Annuler</button>
  <button class="btn primary" disabled={!changes.length || busy || preview.dup.size > 0} onclick={apply}>Renommer {changes.length}</button>
</div>

<style>
  .tabs { display: flex; gap: 4px; background: var(--bg-1); border-radius: 8px; padding: 3px; border: 1px solid var(--line); }
  .tabs button { flex: 1; border: 0; background: none; color: var(--fg-2); padding: 6px; border-radius: 6px; font-size: 12px; }
  .tabs button.on { background: var(--bg-4); color: var(--fg); }
  .opts { display: flex; gap: 8px; align-items: center; }
  .num { width: 80px; flex: none; }
  .chk { display: flex; align-items: center; gap: 6px; white-space: nowrap; font-size: 12px; color: var(--fg-2); }
  .chk input { accent-color: var(--accent); }
  .table { max-height: 300px; overflow: auto; border: 1px solid var(--line); border-radius: 8px; background: var(--bg-1); padding: 4px; }
  .r { display: grid; grid-template-columns: 1fr 20px 1fr; gap: 8px; padding: 4px 8px; font-size: 11.5px; color: var(--fg-3); border-radius: 4px; }
  .r span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .r.changed span:last-child { color: var(--accent); }
  .r.dup { background: color-mix(in oklab, var(--danger) 14%, transparent); }
  .arrow { text-align: center; }
  .dim { color: var(--fg-3); }
  .err { color: var(--danger); font-size: 12px; margin-right: auto; align-self: center; }
  .row { display: flex; justify-content: flex-end; gap: 8px; margin-top: 6px; }
</style>
