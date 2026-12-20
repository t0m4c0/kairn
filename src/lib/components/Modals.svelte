<script lang="ts">
  import { tick } from 'svelte';
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { X, CopyPlus, Replace, SkipForward } from '@lucide/svelte';
  import { app } from '../state.svelte';
  import { api } from '../api';
  import { commands, fmtKeys } from '../commands';
  import { previewable, fmtSize } from '../util';
  import FileIcon from './FileIcon.svelte';
  import PropsDialog from './PropsDialog.svelte';
  import RemotesDialog from './RemotesDialog.svelte';
  import SettingsDialog from './SettingsDialog.svelte';
  import BatchRename from './BatchRename.svelte';

  const m = $derived(app.modal);
  let value = $state('');
  let input = $state<HTMLInputElement>();
  let text = $state('');
  let program = $state('');
  let remember = $state(false);

  $effect(() => {
    if (m?.type === 'prompt') {
      value = m.props.value ?? '';
      tick().then(() => {
        if (!input) return;
        input.focus();
        const dot = value.lastIndexOf('.');
        if (m.props.selectStem && dot > 0) input.setSelectionRange(0, dot);
        else input.select();
      });
    }
    if (m?.type === 'quicklook') {
      text = '';
      const e = m.props.entry;
      if (previewable(e) === 'text') api.readText(e.path, 200_000).then((t) => (text = t.binary ? '(binaire)' : t.text));
    }
    if (m?.type === 'openWith') { program = app.settings.openWith[m.props.entry.ext] ?? ''; remember = false; }
  });

  function key(e: KeyboardEvent) {
    if (e.key === 'Escape') { e.stopPropagation(); app.closeModal(null); }
    if (m?.type === 'quicklook' && (e.key === ' ' || e.key === 'Enter')) { e.preventDefault(); app.closeModal(null); }
    if (m?.type === 'confirm' && e.key === 'Enter') { e.preventDefault(); app.closeModal(true); }
  }

  const wide = $derived(['props', 'remotes', 'settings', 'batchRename', 'shortcuts', 'quicklook', 'jobs'].includes(m?.type ?? ''));
  const groups = $derived.by(() => {
    const g: Record<string, ReturnType<typeof commands>> = {};
    if (m?.type === 'shortcuts') for (const c of commands()) if (c.keys) (g[c.group] ??= []).push(c);
    return g;
  });
</script>

{#if m}
  <div class="overlay" onmousedown={(e) => e.target === e.currentTarget && app.closeModal(null)} onkeydown={key} role="presentation">
    <div class="dialog" class:wide class:xl={m.type === 'quicklook' || m.type === 'remotes' || m.type === 'settings'} role="dialog" aria-modal="true" tabindex="-1">
      {#if m.type === 'prompt'}
        <h3>{m.props.title}</h3>
        {#if m.props.label}<label class="label" for="prompt-in">{m.props.label}</label>{/if}
        <input id="prompt-in" class="field" bind:this={input} bind:value onkeydown={(e) => e.key === 'Enter' && app.closeModal(value.trim() || null)} spellcheck="false" />
        <div class="row">
          <button class="btn ghost" onclick={() => app.closeModal(null)}>Annuler</button>
          <button class="btn primary" onclick={() => app.closeModal(value.trim() || null)}>{m.props.ok ?? 'OK'}</button>
        </div>

      {:else if m.type === 'confirm'}
        <h3>{m.props.title}</h3>
        <p>{m.props.message}</p>
        <div class="row">
          <button class="btn ghost" onclick={() => app.closeModal(false)}>Annuler</button>
          <!-- svelte-ignore a11y_autofocus -->
          <button class="btn {m.props.danger ? 'danger' : 'primary'}" autofocus onclick={() => app.closeModal(true)}>{m.props.ok ?? 'Confirmer'}</button>
        </div>

      {:else if m.type === 'conflict'}
        <h3>{m.props.count} élément{m.props.count > 1 ? 's' : ''} existe{m.props.count > 1 ? 'nt' : ''} déjà</h3>
        <p class="names mono">{m.props.names.join(', ')}{m.props.count > 5 ? '…' : ''}</p>
        <div class="choices">
          <button class="choice" onclick={() => app.closeModal('rename')}><CopyPlus size={18} /><span><b>Conserver les deux</b><small>Renommer en « nom (2) »</small></span></button>
          <button class="choice" onclick={() => app.closeModal('overwrite')}><Replace size={18} /><span><b>Remplacer</b><small>Écraser les fichiers existants</small></span></button>
          <button class="choice" onclick={() => app.closeModal('skip')}><SkipForward size={18} /><span><b>Ignorer</b><small>Ne pas copier les doublons</small></span></button>
        </div>
        <div class="row"><button class="btn ghost" onclick={() => app.closeModal(null)}>Annuler</button></div>

      {:else if m.type === 'openWith'}
        <h3>Ouvrir avec…</h3>
        <p class="mono names">{m.props.entry.name}</p>
        <label class="label" for="ow">Commande (ex : code, gimp, vlc, notepad++)</label>
        <input id="ow" class="field mono" bind:value={program} placeholder="programme --options" spellcheck="false" onkeydown={(e) => e.key === 'Enter' && program.trim() && (document.getElementById('ow-ok') as HTMLButtonElement)?.click()} />
        {#if m.props.entry.ext}
          <label class="check"><span class="switch"><input type="checkbox" bind:checked={remember} /><span></span></span>Toujours utiliser pour les fichiers .{m.props.entry.ext}</label>
        {/if}
        <div class="row">
          <button class="btn ghost" onclick={() => { api.openPath(m.props.entry.path); app.closeModal(null); }}>Application par défaut</button>
          <button id="ow-ok" class="btn primary" disabled={!program.trim()} onclick={async () => {
            const e = m.props.entry;
            if (remember) { app.settings.openWith[e.ext] = program.trim(); app.save(); }
            try { await api.openWith(e.path, program.trim()); app.closeModal(null); } catch (err) { app.toast(String(err), 'error'); }
          }}>Ouvrir</button>
        </div>

      {:else if m.type === 'quicklook'}
        {@const e = m.props.entry}
        {@const k = previewable(e)}
        <div class="ql-head"><FileIcon entry={e} size={18} /><span>{e.name}</span><span class="dim mono">{e.isDir ? '' : fmtSize(e.size)}</span><button class="icon-btn" onclick={() => app.closeModal(null)}><X size={16} /></button></div>
        <div class="ql">
          {#if k === 'image'}<img src={convertFileSrc(e.path)} alt="" />
          {:else if k === 'video'}<!-- svelte-ignore a11y_media_has_caption --><video src={convertFileSrc(e.path)} controls autoplay></video>
          {:else if k === 'audio'}<audio src={convertFileSrc(e.path)} controls autoplay></audio>
          {:else if k === 'pdf'}<iframe src={convertFileSrc(e.path)} title=""></iframe>
          {:else if k === 'text'}<pre class="mono">{text}</pre>
          {:else}<FileIcon entry={e} size={160} />{/if}
        </div>

      {:else if m.type === 'shortcuts'}
        <h3>Raccourcis clavier</h3>
        <div class="keys">
          {#each Object.entries(groups) as [g, cmds] (g)}
            <div class="kg">
              <div class="label">{g}</div>
              {#each cmds as c (c.id)}<div class="kr"><span>{c.label}</span><span class="kbd">{fmtKeys(c.keys)}</span></div>{/each}
            </div>
          {/each}
          <div class="kg">
            <div class="label">Souris</div>
            <div class="kr"><span>Ouvrir dans un nouvel onglet</span><span class="kbd">Clic molette</span></div>
            <div class="kr"><span>Copier au lieu de déplacer</span><span class="kbd">Ctrl + glisser</span></div>
            <div class="kr"><span>Sélection multiple</span><span class="kbd">Ctrl / Maj + clic</span></div>
            <div class="kr"><span>Recherche rapide par nom</span><span class="kbd">Tapez des lettres</span></div>
            <div class="kr"><span>Aller à l'onglet N</span><span class="kbd">Alt+1…9</span></div>
          </div>
        </div>
        <div class="row"><button class="btn primary" onclick={() => app.closeModal(null)}>Fermer</button></div>

      {:else if m.type === 'jobs'}
        <h3>Opérations en cours</h3>
        {#each app.jobs as j (j.id)}
          {@const p = j.progress}
          {@const pct = p?.bytesTotal ? p.bytesDone / p.bytesTotal : p?.itemsTotal ? p.itemsDone / p.itemsTotal : 0}
          <div class="job">
            <div class="jt"><span>{j.label}</span><span class="mono dim">{Math.round(pct * 100)}%</span><button class="btn ghost" onclick={() => api.cancelJob(j.id)}>Annuler</button></div>
            <div class="pb"><span style:width="{pct * 100}%"></span></div>
            {#if p}<div class="mono dim small">{fmtSize(p.bytesDone)} / {fmtSize(p.bytesTotal)} · {p.itemsDone}/{p.itemsTotal} · {p.current}</div>{/if}
          </div>
        {:else}<p>Aucune opération en cours.</p>{/each}
        <div class="row"><button class="btn primary" onclick={() => app.closeModal(null)}>Fermer</button></div>

      {:else if m.type === 'props'}
        <PropsDialog path={m.props.path} paths={m.props.paths} />
      {:else if m.type === 'remotes'}
        <RemotesDialog add={m.props?.add} />
      {:else if m.type === 'settings'}
        <SettingsDialog />
      {:else if m.type === 'batchRename'}
        <BatchRename entries={m.props.entries} tab={m.props.tab} />
      {/if}
    </div>
  </div>
{/if}

<style>
  .overlay { position: fixed; inset: 0; z-index: 80; background: rgba(4, 6, 10, 0.55); backdrop-filter: blur(3px); display: grid; place-items: center; animation: fade-in 0.15s; }
  .dialog {
    width: min(440px, calc(100vw - 40px)); max-height: calc(100vh - 60px); overflow: auto; background: var(--bg-2); border-radius: 14px;
    box-shadow: var(--shadow); padding: 20px 22px; animation: pop-in 0.16s var(--ease); outline: none; display: flex; flex-direction: column; gap: 10px;
  }
  .dialog.wide { width: min(640px, calc(100vw - 40px)); }
  .dialog.xl { width: min(860px, calc(100vw - 40px)); }
  .dialog :global(h3) { margin: 0 0 4px; font-size: 16px; font-weight: 650; }
  p { margin: 0; color: var(--fg-2); line-height: 1.5; }
  .names { font-size: 11.5px; color: var(--fg-3); word-break: break-all; }
  .row { display: flex; justify-content: flex-end; gap: 8px; margin-top: 10px; }
  .choices { display: flex; flex-direction: column; gap: 6px; margin-top: 6px; }
  .choice { display: flex; align-items: center; gap: 14px; padding: 12px 14px; border-radius: 10px; border: 1px solid var(--line-2); background: var(--bg-1); text-align: left; color: var(--fg-2); }
  .choice:hover { border-color: var(--accent-line); background: var(--accent-soft); color: var(--accent); }
  .choice span { display: flex; flex-direction: column; gap: 2px; color: var(--fg); }
  .choice small { color: var(--fg-3); font-size: 11.5px; }
  .check { display: flex; align-items: center; gap: 10px; font-size: 12.5px; color: var(--fg-2); margin-top: 4px; }
  .ql-head { display: flex; align-items: center; gap: 10px; font-weight: 600; }
  .ql-head span:nth-child(2) { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ql { height: min(70vh, 640px); display: grid; place-items: center; background: var(--bg); border-radius: 10px; overflow: hidden; }
  .ql img, .ql video { max-width: 100%; max-height: 100%; }
  .ql iframe { width: 100%; height: 100%; border: 0; background: #fff; }
  .ql pre { align-self: stretch; justify-self: stretch; margin: 0; padding: 14px; overflow: auto; font-size: 12px; line-height: 1.55; white-space: pre-wrap; user-select: text; -webkit-user-select: text; }
  .dim { color: var(--fg-3); }
  .small { font-size: 10.5px; margin-top: 4px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .keys { display: grid; grid-template-columns: 1fr 1fr; gap: 16px 26px; max-height: 60vh; overflow-y: auto; padding-right: 6px; }
  .kg { display: flex; flex-direction: column; gap: 5px; }
  .kg .label { margin-bottom: 4px; }
  .kr { display: flex; justify-content: space-between; gap: 10px; font-size: 12.5px; color: var(--fg-2); }
  .job { padding: 10px 0; border-bottom: 1px solid var(--line); }
  .jt { display: flex; align-items: center; gap: 10px; }
  .jt span:first-child { flex: 1; }
  .pb { height: 4px; border-radius: 4px; background: var(--bg-4); overflow: hidden; margin-top: 6px; }
  .pb span { display: block; height: 100%; background: var(--accent); transition: width 0.2s; }
</style>
