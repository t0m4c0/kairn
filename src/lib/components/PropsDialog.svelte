<script lang="ts">
  import { onMount } from 'svelte';
  import { LoaderCircle, Hash, Copy } from '@lucide/svelte';
  import { app } from '../state.svelte';
  import { api, type Props, type DirSize } from '../api';
  import { fmtSize, fmtDate, fmtMode, typeLabel } from '../util';
  import FileIcon from './FileIcon.svelte';

  let { path, paths }: { path: string; paths?: string[] } = $props();
  let p = $state<Props | null>(null);
  let size = $state<DirSize | null>(null);
  let hash = $state<string | null>(null);
  let hashing = $state(false);
  let mode = $state(0);
  let err = $state<string | null>(null);

  onMount(async () => {
    try {
      p = await api.props(path);
      mode = p.mode ?? 0;
      if (p.entry.isDir) size = await api.dirSize(path);
    } catch (e) { err = String(e); }
  });

  async function doHash() {
    hashing = true;
    try { hash = await api.hashFile(path); } catch (e) { app.toast(String(e), 'error'); }
    hashing = false;
  }

  const bits = [['Propriétaire', 6], ['Groupe', 3], ['Autres', 0]] as const;
  function toggle(shift: number, b: number) { mode ^= b << shift; }
  async function applyMode() {
    try { await api.setMode(path, mode); app.toast('Permissions mises à jour', 'ok'); p = await api.props(path); } catch (e) { app.toast(String(e), 'error'); }
  }
</script>

<h3>Propriétés</h3>
{#if err}<p class="err">{err}</p>{/if}
{#if p}
  {@const e = p.entry}
  <div class="head">
    <FileIcon entry={e} size={64} thumb />
    <div>
      <div class="name">{e.name}</div>
      <div class="dim">{typeLabel(e)}{#if paths && paths.length > 1} · +{paths.length - 1} autre(s) sélectionné(s){/if}</div>
    </div>
  </div>
  <dl>
    <dt>Emplacement</dt><dd class="mono sel">{e.path}</dd>
    <dt>Taille</dt>
    <dd class="mono">
      {#if e.isDir}{#if size}{fmtSize(size.size)} ({size.size.toLocaleString()} o) · {size.files} fichiers, {size.dirs} dossiers{:else}<LoaderCircle size={12} class="spin" /> calcul…{/if}
      {:else}{fmtSize(e.size)} ({e.size.toLocaleString()} o){/if}
    </dd>
    <dt>Créé</dt><dd class="mono">{fmtDate(e.created, true)}</dd>
    <dt>Modifié</dt><dd class="mono">{fmtDate(e.modified, true)}</dd>
    <dt>Accédé</dt><dd class="mono">{fmtDate(p.accessed, true)}</dd>
    {#if p.linkTarget}<dt>Cible du lien</dt><dd class="mono sel">{p.linkTarget}</dd>{/if}
    {#if p.owner}<dt>UID:GID</dt><dd class="mono">{p.owner}</dd>{/if}
    <dt>Attributs</dt><dd>{e.readonly ? 'Lecture seule' : 'Lecture / écriture'}{e.isHidden ? ' · Caché' : ''}{e.isSymlink ? ' · Lien symbolique' : ''}</dd>
    {#if !e.isDir}
      <dt>SHA-256</dt>
      <dd>
        {#if hash}<span class="mono hash sel">{hash}</span><button class="icon-btn" title="Copier" onclick={() => app.copyText(hash!, 'Empreinte')}><Copy size={13} /></button>
        {:else}<button class="btn" onclick={doHash} disabled={hashing}>{#if hashing}<LoaderCircle size={13} class="spin" />{:else}<Hash size={13} />{/if}Calculer l'empreinte</button>{/if}
      </dd>
    {/if}
  </dl>

  {#if p.mode != null}
    <div class="label">Permissions · <span class="mono">{fmtMode(mode)}</span></div>
    <table class="perm">
      <thead><tr><th></th><th>Lire</th><th>Écrire</th><th>Exécuter</th></tr></thead>
      <tbody>
        {#each bits as [label, shift] (label)}
          <tr>
            <td>{label}</td>
            {#each [4, 2, 1] as b (b)}
              <td><input type="checkbox" checked={!!((mode >> shift) & b)} onchange={() => toggle(shift, b)} /></td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
{:else if !err}
  <div class="dim"><LoaderCircle size={14} class="spin" /></div>
{/if}
<div class="row">
  {#if p?.mode != null && mode !== p.mode}<button class="btn" onclick={applyMode}>Appliquer les permissions</button>{/if}
  <button class="btn primary" onclick={() => app.closeModal(null)}>Fermer</button>
</div>

<style>
  .head { display: flex; align-items: center; gap: 16px; padding: 6px 0 10px; border-bottom: 1px solid var(--line); }
  .name { font-size: 15px; font-weight: 600; word-break: break-all; }
  .dim { color: var(--fg-3); font-size: 12px; margin-top: 3px; }
  dl { display: grid; grid-template-columns: 110px 1fr; gap: 9px 14px; margin: 8px 0; }
  dt { color: var(--fg-3); font-size: 12px; }
  dd { margin: 0; font-size: 12px; color: var(--fg-2); word-break: break-all; display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .sel { user-select: text; -webkit-user-select: text; }
  .hash { font-size: 10.5px; }
  .err { color: var(--danger); }
  .perm { border-collapse: collapse; font-size: 12px; margin-top: 4px; }
  .perm th { color: var(--fg-3); font-weight: 500; padding: 4px 14px; font-size: 11px; }
  .perm td { padding: 4px 14px; text-align: center; color: var(--fg-2); }
  .perm td:first-child { text-align: left; padding-left: 0; }
  .perm input { accent-color: var(--accent); }
  .row { display: flex; justify-content: flex-end; gap: 8px; margin-top: 10px; }
</style>
