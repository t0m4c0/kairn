<script lang="ts">
  import { onMount } from 'svelte';
  import { Plus, ArrowLeft, Trash2, FolderOpen, Unplug, Plug, LoaderCircle, RefreshCw, ExternalLink, Gauge, TriangleAlert } from '@lucide/svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { app } from '../state.svelte';
  import { api } from '../api';
  import { fmtSize } from '../util';

  let { add = false }: { add?: boolean } = $props();

  interface Field { key: string; label: string; type?: 'text' | 'password' | 'number' | 'select' | 'bool'; required?: boolean; placeholder?: string; options?: string[]; value?: string }
  interface Provider { id: string; name: string; color: string; oauth?: boolean; fixed?: Record<string, string>; fields?: Field[]; hint?: string }

  const providers: Provider[] = [
    { id: 'drive', name: 'Google Drive', color: '#4c8bf5', oauth: true, fixed: { scope: 'drive' }, hint: 'Votre navigateur va s\'ouvrir pour autoriser l\'accès à votre Google Drive.' },
    { id: 'onedrive', name: 'OneDrive', color: '#2f7ff0', oauth: true, hint: 'Autorisation Microsoft via le navigateur.' },
    { id: 'dropbox', name: 'Dropbox', color: '#3d7cff', oauth: true, hint: 'Autorisation Dropbox via le navigateur.' },
    { id: 'pcloud', name: 'pCloud', color: '#17bed0', oauth: true },
    { id: 'box', name: 'Box', color: '#2a78d6', oauth: true },
    { id: 'sftp', name: 'SFTP / SSH', color: '#5ee0c0', fields: [
      { key: 'host', label: 'Hôte', required: true, placeholder: 'serveur.exemple.com' },
      { key: 'port', label: 'Port', type: 'number', placeholder: '22' },
      { key: 'user', label: 'Utilisateur' },
      { key: 'pass', label: 'Mot de passe', type: 'password', placeholder: 'vide = clé SSH / agent' },
      { key: 'key_file', label: 'Clé privée (chemin)', placeholder: '~/.ssh/id_ed25519' },
    ] },
    { id: 'smb', name: 'SMB / Partage Windows', color: '#ffb547', fields: [
      { key: 'host', label: 'Hôte', required: true, placeholder: '192.168.1.10 ou nas.local' },
      { key: 'user', label: 'Utilisateur' },
      { key: 'pass', label: 'Mot de passe', type: 'password' },
      { key: 'domain', label: 'Domaine', placeholder: 'WORKGROUP' },
    ] },
    { id: 'webdav', name: 'WebDAV / Nextcloud', color: '#0082c9', fields: [
      { key: 'url', label: 'URL', required: true, placeholder: 'https://cloud.exemple.com/remote.php/dav/files/moi' },
      { key: 'vendor', label: 'Type', type: 'select', options: ['nextcloud', 'owncloud', 'sharepoint', 'fastmail', 'other'], value: 'nextcloud' },
      { key: 'user', label: 'Utilisateur' },
      { key: 'pass', label: 'Mot de passe', type: 'password' },
    ] },
    { id: 'ftp', name: 'FTP / FTPS', color: '#c38bff', fields: [
      { key: 'host', label: 'Hôte', required: true },
      { key: 'port', label: 'Port', type: 'number', placeholder: '21' },
      { key: 'user', label: 'Utilisateur', placeholder: 'anonymous' },
      { key: 'pass', label: 'Mot de passe', type: 'password' },
      { key: 'explicit_tls', label: 'TLS explicite (FTPS)', type: 'bool' },
    ] },
    { id: 's3', name: 'S3 / R2 / MinIO', color: '#ff9454', fields: [
      { key: 'provider', label: 'Fournisseur', type: 'select', options: ['AWS', 'Cloudflare', 'Minio', 'Wasabi', 'Scaleway', 'Other'], value: 'AWS' },
      { key: 'access_key_id', label: 'Access key ID', required: true },
      { key: 'secret_access_key', label: 'Secret access key', type: 'password', required: true },
      { key: 'region', label: 'Région', placeholder: 'eu-west-3' },
      { key: 'endpoint', label: 'Endpoint', placeholder: 'https://… (sauf AWS)' },
    ] },
    { id: 'mega', name: 'MEGA', color: '#ff5a5a', fields: [
      { key: 'user', label: 'E-mail', required: true },
      { key: 'pass', label: 'Mot de passe', type: 'password', required: true },
    ] },
  ];

  let view = $state<'list' | 'add'>('list');
  let provider = $state<Provider | null>(null);
  let name = $state('');
  let values = $state<Record<string, string>>({});
  let mountAfter = $state(true);
  let busy = $state(false);
  let error = $state<string | null>(null);
  let rclonePath = $state(app.settings.rclonePath);
  let checking = $state(false);
  let busyRemote = $state<string | null>(null);
  let quotas = $state<Record<string, string>>({});

  onMount(() => {
    if (add) view = 'add';
    app.refreshRemotes();
  });

  function pick(p: Provider) {
    provider = p;
    error = null;
    let base = p.id === 'drive' ? 'gdrive' : p.id;
    let n = base, i = 2;
    while (app.remotes.some((r) => r.name === n)) n = `${base}${i++}`;
    name = n;
    values = Object.fromEntries((p.fields ?? []).map((f) => [f.key, f.value ?? (f.type === 'bool' ? 'false' : '')]));
  }

  async function create() {
    if (!provider) return;
    const missing = (provider.fields ?? []).filter((f) => f.required && !values[f.key]?.trim());
    if (missing.length) { error = `Champ requis : ${missing.map((f) => f.label).join(', ')}`; return; }
    if (app.remotes.some((r) => r.name === name.trim())) { error = 'Une connexion porte déjà ce nom'; return; }
    busy = true;
    error = null;
    const params: Record<string, string> = { ...(provider.fixed ?? {}) };
    for (const [k, v] of Object.entries(values)) if (v.trim() && v !== 'false') params[k] = v.trim();
    try {
      await api.rcloneCreate(name.trim(), provider.id, params);
      await app.refreshRemotes();
      app.toast(`Connexion « ${name} » créée`, 'ok');
      const n = name.trim();
      view = 'list';
      provider = null;
      if (mountAfter) { app.closeModal(null); app.mountRemote(n); }
    } catch (e) {
      error = String(e);
    }
    busy = false;
  }

  function cancelCreate() {
    api.rcloneCancelCreate();
    busy = false;
  }

  async function recheck() {
    checking = true;
    app.settings.rclonePath = rclonePath.trim();
    app.save();
    await app.initRemotes();
    checking = false;
  }

  async function remove(n: string) {
    if (!(await app.confirm('Supprimer la connexion ?', `La connexion « ${n} » sera retirée de la configuration rclone. Vos fichiers distants ne sont pas touchés.`, { ok: 'Supprimer', danger: true }))) {
      app.ask('remotes');
      return;
    }
    try { await api.rcloneDelete(n); app.settings.autoMount = app.settings.autoMount.filter((x) => x !== n); app.save(); } catch (e) { app.toast(String(e), 'error'); }
    await app.refreshRemotes();
    app.ask('remotes');
  }

  async function toggleMount(n: string) {
    busyRemote = n;
    if (app.mounts.some((m) => m.name === n)) await app.unmountRemote(n);
    else await app.mountRemote(n, false);
    busyRemote = null;
  }

  async function quota(n: string) {
    quotas[n] = '…';
    try {
      const a = await api.rcloneAbout(n);
      quotas[n] = a.total ? `${fmtSize(a.used)} / ${fmtSize(a.total)}` : a.used ? `${fmtSize(a.used)} utilisés` : 'non disponible';
    } catch { quotas[n] = 'non disponible'; }
  }

  const prov = (kind: string) => providers.find((p) => p.id === kind);
  const isWin = $derived(app.platform?.os === 'windows');
</script>

<div class="head">
  {#if view === 'add'}<button class="icon-btn" onclick={() => { if (provider && !busy) provider = null; else if (!busy) view = 'list'; }} aria-label="Retour"><ArrowLeft size={16} /></button>{/if}
  <h3>{view === 'list' ? 'Disques distants' : provider ? provider.name : 'Nouvelle connexion'}</h3>
  <span class="grow"></span>
  {#if app.rclone?.available}<span class="mono ver">{app.rclone.version}</span>{/if}
</div>

{#if !app.rclone?.available}
  <div class="setup">
    <TriangleAlert size={20} />
    <div>
      <b>rclone est nécessaire pour les disques distants</b>
      <p>Kairn utilise <a href="https://rclone.org" onclick={(e) => { e.preventDefault(); openUrl('https://rclone.org/downloads/'); }}>rclone</a> (open source) pour Google Drive, OneDrive, Dropbox, SFTP, SMB, WebDAV, S3 et 70+ services.</p>
      {#if isWin}
        <code class="mono">winget install Rclone.Rclone WinFsp.WinFsp</code>
        <p class="dim">WinFsp permet de monter les disques comme des lecteurs (X:).</p>
      {:else}
        <code class="mono">sudo apt install rclone fuse3</code>
        <p class="dim">ou : <span class="mono">sudo -v ; curl https://rclone.org/install.sh | sudo bash</span></p>
      {/if}
      <div class="inline">
        <input class="field mono" bind:value={rclonePath} placeholder="Chemin de rclone (optionnel)" spellcheck="false" />
        <button class="btn" onclick={recheck} disabled={checking}><RefreshCw size={13} class={checking ? 'spin' : ''} />Vérifier</button>
      </div>
    </div>
  </div>
{:else if view === 'list'}
  {#if app.rclone && !app.rclone.fuse}
    <div class="warn"><TriangleAlert size={15} />{isWin ? 'WinFsp n\'est pas installé : le montage en lecteur est impossible.' : 'FUSE (fusermount3) est introuvable : installez le paquet fuse3.'}
      {#if isWin}<button class="btn ghost" onclick={() => openUrl('https://winfsp.dev/rel/')}><ExternalLink size={13} />winfsp.dev</button>{/if}
    </div>
  {/if}
  <div class="remotes">
    {#each app.remotes as r (r.name)}
      {@const m = app.mounts.find((x) => x.name === r.name)}
      {@const p = prov(r.kind)}
      <div class="remote">
        <span class="mono-badge" style:background={p?.color ?? 'var(--bg-4)'}>{(p?.name ?? r.kind).slice(0, 1).toUpperCase()}</span>
        <div class="rinfo">
          <div class="rn">{r.name} <span class="kind">{p?.name ?? r.kind}</span></div>
          <div class="rs mono">{#if m}<span class="live">●</span> {m.mountpoint}{:else}non monté{/if}{#if quotas[r.name]} · {quotas[r.name]}{/if}</div>
        </div>
        <label class="auto" title="Monter au démarrage de Kairn">
          <span class="switch"><input type="checkbox" checked={app.settings.autoMount.includes(r.name)} onchange={(e) => { const on = (e.currentTarget as HTMLInputElement).checked; app.settings.autoMount = on ? [...app.settings.autoMount, r.name] : app.settings.autoMount.filter((x) => x !== r.name); app.save(); }} /><span></span></span>
          <span class="label">auto</span>
        </label>
        <button class="icon-btn" title="Espace utilisé" onclick={() => quota(r.name)}><Gauge size={15} /></button>
        {#if m}<button class="icon-btn" title="Ouvrir" onclick={() => { app.closeModal(null); app.tab.go(m.mountpoint); }}><FolderOpen size={15} /></button>{/if}
        <button class="btn" onclick={() => toggleMount(r.name)} disabled={busyRemote === r.name}>
          {#if busyRemote === r.name}<LoaderCircle size={13} class="spin" />{:else if m}<Unplug size={13} />{:else}<Plug size={13} />{/if}
          {m ? 'Démonter' : 'Monter'}
        </button>
        <button class="icon-btn danger" title="Supprimer la connexion" onclick={() => remove(r.name)}><Trash2 size={15} /></button>
      </div>
    {:else}
      <div class="empty">Aucune connexion. Ajoutez Google Drive, un serveur SFTP, un NAS…</div>
    {/each}
  </div>
  <label class="keep">
    <span class="switch"><input type="checkbox" bind:checked={app.settings.keepMounts} onchange={() => { app.save(); api.setKeepMounts(app.settings.keepMounts); }} /><span></span></span>
    Garder les disques montés après la fermeture de Kairn
  </label>
  <div class="row">
    <button class="btn ghost" onclick={() => app.closeModal(null)}>Fermer</button>
    <button class="btn primary" onclick={() => { view = 'add'; provider = null; }}><Plus size={14} />Ajouter une connexion</button>
  </div>
{:else if !provider}
  <div class="grid">
    {#each providers as p (p.id)}
      <button class="prov" onclick={() => pick(p)}>
        <span class="mono-badge big" style:background={p.color}>{p.name.slice(0, 1)}</span>
        <span>{p.name}</span>
        {#if p.oauth}<span class="tagline">Connexion via navigateur</span>{/if}
      </button>
    {/each}
  </div>
  <p class="dim small">Besoin d'un autre service (Proton Drive, Backblaze, Azure, iCloud…) ? Configurez-le avec <span class="mono">rclone config</span> : il apparaîtra ici automatiquement.</p>
{:else}
  <div class="form">
    <label><span class="label">Nom de la connexion</span><input class="field" bind:value={name} spellcheck="false" disabled={busy} /></label>
    {#each provider.fields ?? [] as f (f.key)}
      <label>
        <span class="label">{f.label}{f.required ? ' *' : ''}</span>
        {#if f.type === 'select'}
          <select class="field" bind:value={values[f.key]} disabled={busy}>{#each f.options ?? [] as o (o)}<option value={o}>{o}</option>{/each}</select>
        {:else if f.type === 'bool'}
          <span class="switch"><input type="checkbox" checked={values[f.key] === 'true'} onchange={(e) => (values[f.key] = (e.currentTarget as HTMLInputElement).checked ? 'true' : 'false')} disabled={busy} /><span></span></span>
        {:else}
          <input class="field" type={f.type === 'password' ? 'password' : f.type === 'number' ? 'number' : 'text'} bind:value={values[f.key]} placeholder={f.placeholder ?? ''} spellcheck="false" disabled={busy} />
        {/if}
      </label>
    {/each}
    {#if provider.hint}<p class="dim small">{provider.hint}</p>{/if}
    <label class="keep"><span class="switch"><input type="checkbox" bind:checked={mountAfter} /><span></span></span>Monter et ouvrir après création</label>
    {#if error}<div class="error mono">{error}</div>{/if}
    {#if busy && provider.oauth}
      <div class="waiting"><LoaderCircle size={16} class="spin" /><span>En attente de l'autorisation dans votre navigateur…</span></div>
    {/if}
    <div class="row">
      {#if busy}<button class="btn" onclick={cancelCreate}>Annuler</button>{/if}
      <button class="btn primary" onclick={create} disabled={busy || !name.trim()}>{#if busy}<LoaderCircle size={14} class="spin" />{/if}{provider.oauth ? 'Se connecter' : 'Créer la connexion'}</button>
    </div>
  </div>
{/if}

<style>
  .head { display: flex; align-items: center; gap: 8px; }
  .head h3 { margin: 0 !important; }
  .grow { flex: 1; }
  .ver { font-size: 10.5px; color: var(--fg-3); }
  .setup { display: flex; gap: 14px; padding: 16px; border-radius: 10px; background: var(--bg-1); border: 1px solid var(--line-2); color: var(--fg-2); }
  .setup :global(svg) { color: #ffb547; flex: none; margin-top: 2px; }
  .setup p { margin: 6px 0; line-height: 1.5; font-size: 12.5px; }
  .setup a { color: var(--accent); }
  code { display: block; padding: 8px 12px; border-radius: 6px; background: var(--bg); margin: 8px 0 4px; font-size: 12px; user-select: text; -webkit-user-select: text; color: var(--fg); }
  .inline { display: flex; gap: 8px; margin-top: 10px; }
  .warn { display: flex; align-items: center; gap: 10px; padding: 8px 12px; border-radius: 8px; background: color-mix(in oklab, #ffb547 12%, transparent); color: #ffb547; font-size: 12.5px; }
  .remotes { display: flex; flex-direction: column; gap: 6px; max-height: 50vh; overflow-y: auto; margin-top: 4px; }
  .remote { display: flex; align-items: center; gap: 10px; padding: 10px 12px; border-radius: 10px; background: var(--bg-1); border: 1px solid var(--line); }
  .mono-badge { width: 30px; height: 30px; border-radius: 8px; display: grid; place-items: center; color: #fff; font-weight: 700; font-family: var(--mono); flex: none; font-size: 13px; }
  .mono-badge.big { width: 40px; height: 40px; border-radius: 11px; font-size: 17px; }
  .rinfo { flex: 1; min-width: 0; }
  .rn { font-weight: 600; }
  .kind { font-weight: 400; color: var(--fg-3); font-size: 11.5px; margin-left: 6px; }
  .rs { font-size: 10.5px; color: var(--fg-3); margin-top: 3px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .live { color: var(--ok); }
  .auto { display: flex; align-items: center; gap: 6px; }
  .icon-btn.danger:hover { color: var(--danger); }
  .empty { padding: 30px; text-align: center; color: var(--fg-3); border: 1px dashed var(--line-2); border-radius: 10px; }
  .keep { display: flex; align-items: center; gap: 10px; font-size: 12.5px; color: var(--fg-2); margin-top: 6px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 8px; }
  .prov { display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 16px 8px; border-radius: 12px; border: 1px solid var(--line); background: var(--bg-1); color: var(--fg); transition: border-color 0.15s, transform 0.15s; }
  .prov:hover { border-color: var(--accent-line); transform: translateY(-2px); }
  .tagline { font-size: 10.5px; color: var(--fg-3); }
  .form { display: flex; flex-direction: column; gap: 10px; }
  .form label { display: flex; flex-direction: column; gap: 5px; }
  .form label.keep { flex-direction: row; }
  .dim { color: var(--fg-3); }
  .small { font-size: 11.5px; margin: 4px 0 0; }
  .error { padding: 10px 12px; border-radius: 8px; background: color-mix(in oklab, var(--danger) 12%, transparent); color: var(--danger); font-size: 11.5px; word-break: break-word; user-select: text; -webkit-user-select: text; }
  .waiting { display: flex; align-items: center; gap: 10px; padding: 10px 12px; border-radius: 8px; background: var(--accent-soft); color: var(--fg); font-size: 12.5px; }
  .row { display: flex; justify-content: flex-end; gap: 8px; margin-top: 10px; }
</style>
