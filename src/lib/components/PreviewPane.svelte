<script lang="ts">
  import { convertFileSrc } from '@tauri-apps/api/core';
  import { ExternalLink, Link, Info, LoaderCircle, FileWarning } from '@lucide/svelte';
  import { app, TRASH } from '../state.svelte';
  import { api, type Entry, type TextPreview, type DirSize } from '../api';
  import { fmtSize, fmtDate, typeLabel, previewable } from '../util';
  import FileIcon from './FileIcon.svelte';

  const tab = $derived(app.tab);
  const sel = $derived(tab?.selection ?? []);
  const one = $derived(sel.length === 1 ? sel[0] : null);
  const kind = $derived(one ? previewable(one) : null);

  let text = $state<TextPreview | null>(null);
  let dsize = $state<DirSize | null>(null);
  let dims = $state<string>('');
  let loading = $state(false);
  let imgFailed = $state(false);
  let token = 0;

  $effect(() => {
    const e = one;
    const k = kind;
    text = null;
    dsize = null;
    dims = '';
    imgFailed = false;
    const t = ++token;
    if (!e) return;
    if (e.isDir) {
      loading = true;
      const timer = setTimeout(() => {
        api.dirSize(e.path, 2500).then((d) => { if (t === token) dsize = d; }).catch(() => {}).finally(() => { if (t === token) loading = false; });
      }, 250);
      return () => clearTimeout(timer);
    }
    if (k === 'text' && e.size < 50 * 1024 * 1024) {
      api.readText(e.path, 64 * 1024).then((r) => { if (t === token) text = r; }).catch(() => {});
    }
  });

  const multiSize = $derived(sel.reduce((a, e) => a + (e.isDir ? 0 : e.size), 0));
  const lines = $derived(text ? text.text.split('\n').slice(0, 1500) : []);
</script>

<aside class="preview" style:width="{app.settings.previewWidth}px">
  {#if !tab || tab.path === TRASH}
    <div class="center dim">Aperçu</div>
  {:else if one}
    <div class="stage" class:media={kind === 'image' || kind === 'video' || kind === 'pdf'}>
      {#if kind === 'image' && imgFailed}
        <div class="big"><FileIcon entry={one} size={128} /></div>
      {:else if kind === 'image'}
        <img src={convertFileSrc(one.path)} alt={one.name} onload={(ev) => { const i = ev.currentTarget as HTMLImageElement; dims = `${i.naturalWidth} × ${i.naturalHeight}`; }} onerror={() => (imgFailed = true)} />
      {:else if kind === 'video'}
        <!-- svelte-ignore a11y_media_has_caption -->
        <video src={convertFileSrc(one.path)} controls preload="metadata"></video>
      {:else if kind === 'audio'}
        <div class="aud"><FileIcon entry={one} size={96} /><audio src={convertFileSrc(one.path)} controls preload="metadata"></audio></div>
      {:else if kind === 'pdf'}
        <iframe src={convertFileSrc(one.path)} title={one.name}></iframe>
      {:else if kind === 'text' && text && !text.binary}
        <pre class="code mono">{#each lines as l, i}<span class="ln">{i + 1}</span>{l}{'\n'}{/each}{#if text.truncated}<span class="more">… aperçu tronqué</span>{/if}</pre>
      {:else if kind === 'text' && text?.binary}
        <div class="center dim"><FileWarning size={28} /><span>Fichier binaire</span></div>
      {:else}
        <div class="big"><FileIcon entry={one} size={128} thumb /></div>
      {/if}
    </div>

    <div class="info">
      <div class="title" title={one.name}>{one.name}</div>
      <div class="sub">{typeLabel(one)}{#if dims} · <span class="mono">{dims}</span>{/if}</div>

      <dl>
        <dt>Taille</dt>
        <dd class="mono">
          {#if one.isDir}
            {#if dsize}{dsize.partial ? '> ' : ''}{fmtSize(dsize.size)} · {dsize.files} fichiers · {dsize.dirs} dossiers{:else if loading}<LoaderCircle size={11} class="spin" /> calcul…{:else}—{/if}
          {:else}{fmtSize(one.size)} <span class="dim">({one.size.toLocaleString()} o)</span>{/if}
        </dd>
        <dt>Modifié</dt><dd class="mono">{fmtDate(one.modified, true)}</dd>
        <dt>Créé</dt><dd class="mono">{fmtDate(one.created, true)}</dd>
        <dt>Chemin</dt><dd class="mono path">{one.path}</dd>
        {#if one.isSymlink}<dt>Lien</dt><dd>Lien symbolique</dd>{/if}
        {#if one.readonly}<dt>Accès</dt><dd>Lecture seule</dd>{/if}
      </dl>

      <div class="actions">
        <button class="btn primary" onclick={() => app.open(one, tab)}><ExternalLink size={14} />Ouvrir</button>
        <button class="btn" title="Copier le chemin" onclick={() => app.copyText(one.path)}><Link size={14} /></button>
        <button class="btn" title="Propriétés" onclick={() => app.ask('props', { path: one.path })}><Info size={14} /></button>
      </div>
    </div>
  {:else if sel.length > 1}
    <div class="stage multi">
      {#each sel.slice(0, 4) as e, i (e.path)}
        <span class="stack" style:transform="translate({i * 14 - 20}px, {i * -8}px) rotate({(i - 1.5) * 5}deg)"><FileIcon entry={e} size={88} /></span>
      {/each}
    </div>
    <div class="info">
      <div class="title">{sel.length} éléments sélectionnés</div>
      <div class="sub">{sel.filter((e) => e.isDir).length} dossier(s) · {sel.filter((e) => !e.isDir).length} fichier(s)</div>
      <dl><dt>Taille</dt><dd class="mono">{fmtSize(multiSize)} <span class="dim">(fichiers)</span></dd></dl>
    </div>
  {:else if tab.listing}
    {@const cur = { name: tab.title, path: tab.path, isDir: true, isSymlink: false, isHidden: false, size: 0, modified: null, created: null, ext: '', readonly: false } as Entry}
    <div class="stage"><div class="big"><FileIcon entry={cur} size={112} /></div></div>
    <div class="info">
      <div class="title">{tab.title}</div>
      <div class="sub">{tab.entries.length} élément(s)</div>
      <dl><dt>Chemin</dt><dd class="mono path">{tab.path}</dd></dl>
    </div>
  {/if}
</aside>

<style>
  .preview { flex: none; display: flex; flex-direction: column; background: var(--bg); min-width: 0; overflow: hidden; }
  .stage { height: 46%; min-height: 200px; display: grid; place-items: center; padding: 16px; border-bottom: 1px solid var(--line); position: relative; overflow: hidden; background: radial-gradient(circle at 50% 40%, var(--bg-2), var(--bg) 70%); }
  .stage.media { padding: 10px; }
  .stage img, .stage video { max-width: 100%; max-height: 100%; border-radius: 6px; box-shadow: 0 10px 30px rgba(0, 0, 0, 0.4); }
  .stage img { background: repeating-conic-gradient(var(--bg-3) 0 25%, var(--bg-2) 0 50%) 0 0 / 14px 14px; }
  .stage iframe { width: 100%; height: 100%; border: 0; border-radius: 6px; background: #fff; }
  .aud { display: flex; flex-direction: column; align-items: center; gap: 16px; width: 100%; }
  .aud audio { width: 100%; }
  .code { align-self: stretch; justify-self: stretch; margin: 0; overflow: auto; font-size: 11px; line-height: 1.55; color: var(--fg-2); white-space: pre; text-align: left; user-select: text; -webkit-user-select: text; tab-size: 4; }
  .ln { display: inline-block; width: 34px; padding-right: 10px; text-align: right; color: var(--fg-3); opacity: 0.6; user-select: none; }
  .more { color: var(--fg-3); font-style: italic; }
  .multi .stack { position: absolute; }
  .info { padding: 16px 18px; overflow-y: auto; flex: 1; }
  .title { font-size: 15px; font-weight: 600; word-break: break-word; line-height: 1.3; }
  .sub { color: var(--fg-3); margin-top: 4px; font-size: 12px; }
  dl { display: grid; grid-template-columns: 70px 1fr; gap: 8px 12px; margin: 18px 0; font-size: 12px; }
  dt { color: var(--fg-3); font-size: 11px; padding-top: 1px; }
  dd { margin: 0; color: var(--fg-2); font-size: 11.5px; word-break: break-all; display: flex; align-items: center; gap: 5px; flex-wrap: wrap; }
  dd.path { user-select: text; -webkit-user-select: text; }
  .dim { color: var(--fg-3); }
  .center { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 8px; height: 100%; }
  .actions { display: flex; gap: 6px; }
</style>
