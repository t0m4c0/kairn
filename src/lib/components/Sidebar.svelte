<script lang="ts">
  import { Star, HardDrive, Usb, Cloud, CloudOff, Trash2, Plus, ChevronDown, Home, Monitor, Download, FileText, Image, Music, Video, Server, Settings, Clock, Folder, Plug } from '@lucide/svelte';
  import { app, TRASH, type MenuItem } from '../state.svelte';
  import { fmtSize } from '../util';
  import { api } from '../api';

  const placeIcon: Record<string, any> = { home: Home, desktop: Monitor, documents: FileText, downloads: Download, pictures: Image, music: Music, videos: Video };
  const current = $derived(app.tab?.path);
  let dropTarget = $state<string | null>(null);

  function isOn(path: string) {
    return current === path;
  }
  function go(path: string, e?: MouseEvent) {
    if (e && (e.button === 1 || e.ctrlKey)) app.pane.open(path);
    else app.tab.go(path);
  }
  function toggle(sec: string) {
    app.settings.collapsed[sec] = !app.settings.collapsed[sec];
    app.save();
  }

  function onDragOver(e: DragEvent, path: string) {
    if (!app.dragPaths) return;
    e.preventDefault();
    e.dataTransfer!.dropEffect = e.ctrlKey ? 'copy' : 'move';
    dropTarget = path;
  }
  function onDrop(e: DragEvent, path: string) {
    e.preventDefault();
    dropTarget = null;
    const paths = app.dragPaths;
    if (paths?.length) app.transfer(paths, path, e.ctrlKey ? 'copy' : 'move');
  }
  function onFavDrop(e: DragEvent) {
    e.preventDefault();
    dropTarget = null;
    app.dragPaths?.forEach((p) => {
      const ent = app.tab.entries.find((x) => x.path === p);
      if (!ent || ent.isDir) app.addFavorite(p);
    });
  }

  function favMenu(e: MouseEvent, f: { name: string; path: string }, i: number) {
    const items: MenuItem[] = [
      { label: 'Ouvrir dans un nouvel onglet', run: () => app.pane.open(f.path) },
      { label: 'Renommer le favori', run: async () => { const n = await app.prompt('Renommer le favori', f.name); if (n) { app.settings.favorites[i].name = n; app.save(); } } },
      { label: 'Monter', disabled: i === 0, run: () => { const a = app.settings.favorites; [a[i - 1], a[i]] = [a[i], a[i - 1]]; app.save(); } },
      { label: 'Descendre', disabled: i === app.settings.favorites.length - 1, run: () => { const a = app.settings.favorites; [a[i + 1], a[i]] = [a[i], a[i + 1]]; app.save(); } },
      { separator: true },
      { label: 'Retirer des favoris', danger: true, run: () => app.removeFavorite(f.path) },
    ];
    app.openMenu(e, items);
  }

  function remoteMenu(e: MouseEvent, name: string) {
    const mounted = app.mounts.find((m) => m.name === name);
    const auto = app.settings.autoMount.includes(name);
    app.openMenu(e, [
      mounted ? { label: 'Ouvrir', run: () => app.tab.go(mounted.mountpoint) } : { label: 'Monter et ouvrir', run: () => app.mountRemote(name) },
      mounted ? { label: 'Démonter', run: () => app.unmountRemote(name) } : { label: 'Monter en arrière-plan', run: () => app.mountRemote(name, false) },
      { label: auto ? 'Ne plus monter au démarrage' : 'Monter au démarrage', run: () => { app.settings.autoMount = auto ? app.settings.autoMount.filter((n) => n !== name) : [...app.settings.autoMount, name]; app.save(); } },
      { separator: true },
      { label: 'Gérer les connexions…', run: () => app.ask('remotes') },
    ]);
  }

  function driveMenu(e: MouseEvent, path: string) {
    app.openMenu(e, [
      { label: 'Ouvrir dans un nouvel onglet', run: () => app.pane.open(path) },
      { label: 'Propriétés', run: () => app.ask('props', { path }) },
      { label: 'Ouvrir un terminal ici', run: () => app.openTerminal(path) },
    ]);
  }

  const remoteIcon = (kind: string) => (['sftp', 'ftp', 'smb', 'webdav'].includes(kind) ? Server : Cloud);
  const drives = $derived(app.drives.filter((d) => !app.mounts.some((m) => m.mountpoint === d.path)));
</script>

<aside class="sidebar" style:width="{app.settings.sidebarWidth}px">
  <div class="scroll">
    <!-- favorites -->
    <section ondragover={(e) => { if (app.dragPaths) { e.preventDefault(); } }} ondrop={onFavDrop} role="list">
      <button class="head" onclick={() => toggle('fav')}>
        <span class="label">Favoris</span><ChevronDown size={12} class={app.settings.collapsed.fav ? 'rot' : ''} />
      </button>
      {#if !app.settings.collapsed.fav}
        {#each app.settings.favorites as f, i (f.path)}
          {@const place = app.places.find((p) => p.path === f.path)}
          {@const Icon = place ? placeIcon[place.id] ?? Folder : Star}
          <button
            class="item" class:on={isOn(f.path)} class:drop={dropTarget === f.path}
            onclick={(e) => go(f.path, e)} onauxclick={(e) => e.button === 1 && go(f.path, e)}
            oncontextmenu={(e) => favMenu(e, f, i)}
            ondragover={(e) => onDragOver(e, f.path)} ondragleave={() => (dropTarget = null)} ondrop={(e) => { e.stopPropagation(); onDrop(e, f.path); }}
            title={f.path}
          >
            <Icon size={15} /><span class="txt">{f.name}</span>
          </button>
        {/each}
        {#if !app.settings.favorites.length}<div class="hint">Glissez un dossier ici</div>{/if}
      {/if}
    </section>

    <!-- places -->
    <section>
      <button class="head" onclick={() => toggle('places')}>
        <span class="label">Emplacements</span><ChevronDown size={12} class={app.settings.collapsed.places ? 'rot' : ''} />
      </button>
      {#if !app.settings.collapsed.places}
        {#each app.places.filter((p) => !app.settings.favorites.some((f) => f.path === p.path)) as p (p.path)}
          {@const Icon = placeIcon[p.id] ?? Folder}
          <button class="item" class:on={isOn(p.path)} class:drop={dropTarget === p.path} onclick={(e) => go(p.path, e)}
            ondragover={(e) => onDragOver(e, p.path)} ondragleave={() => (dropTarget = null)} ondrop={(e) => onDrop(e, p.path)}>
            <Icon size={15} /><span class="txt">{p.name}</span>
          </button>
        {/each}
        <button class="item" class:on={current === TRASH} onclick={() => app.tab.go(TRASH)}>
          <Trash2 size={15} /><span class="txt">Corbeille</span>
        </button>
        {#if app.settings.recent.length}
          <button class="item" onclick={(e) => app.openMenu({ x: e.clientX, y: e.clientY }, app.settings.recent.slice(0, 12).map((r) => ({ label: r, run: () => app.tab.go(r) })))}>
            <Clock size={15} /><span class="txt">Récents</span>
          </button>
        {/if}
      {/if}
    </section>

    <!-- drives -->
    <section>
      <button class="head" onclick={() => toggle('drives')}>
        <span class="label">Disques</span><ChevronDown size={12} class={app.settings.collapsed.drives ? 'rot' : ''} />
      </button>
      {#if !app.settings.collapsed.drives}
        {#each drives as d (d.path)}
          {@const used = d.total ? (d.total - d.free) / d.total : 0}
          <button class="item drive" class:on={isOn(d.path)} class:drop={dropTarget === d.path} onclick={(e) => go(d.path, e)}
            oncontextmenu={(e) => driveMenu(e, d.path)} title="{d.path} · {d.fs}"
            ondragover={(e) => onDragOver(e, d.path)} ondragleave={() => (dropTarget = null)} ondrop={(e) => onDrop(e, d.path)}>
            {#if d.removable}<Usb size={15} />{:else if d.remote}<Cloud size={15} />{:else}<HardDrive size={15} />{/if}
            <span class="col">
              <span class="txt">{d.name}</span>
              <span class="bar"><span style:width="{used * 100}%" class:warn={used > 0.9}></span></span>
              <span class="meta mono">{fmtSize(d.free)} libres / {fmtSize(d.total)}</span>
            </span>
          </button>
        {/each}
      {/if}
    </section>

    <!-- remotes -->
    <section>
      <div class="head">
        <button class="head-btn" onclick={() => toggle('remotes')}><span class="label">Distants</span><ChevronDown size={12} class={app.settings.collapsed.remotes ? 'rot' : ''} /></button>
        <button class="mini" title="Ajouter une connexion" onclick={() => app.ask('remotes', { add: true })}><Plus size={13} /></button>
      </div>
      {#if !app.settings.collapsed.remotes}
        {#if !app.rclone?.available}
          <button class="item muted" onclick={() => app.ask('remotes')}><Plug size={15} /><span class="txt">Connecter un disque distant</span></button>
        {:else}
          {#each app.remotes as r (r.name)}
            {@const m = app.mounts.find((x) => x.name === r.name)}
            {@const Icon = remoteIcon(r.kind)}
            <button class="item" class:on={m && current?.startsWith(m.mountpoint)} onclick={() => app.mountRemote(r.name)} oncontextmenu={(e) => remoteMenu(e, r.name)} title="{r.name} ({r.kind})">
              {#if m}<Icon size={15} />{:else}<CloudOff size={15} class="dim" />{/if}
              <span class="txt">{r.name}</span>
              <span class="dot" class:live={!!m}></span>
            </button>
          {/each}
          {#each app.mounts.filter((m) => !app.remotes.some((r) => r.name === m.name)) as m (m.mountpoint)}
            <button class="item" onclick={() => app.tab.go(m.mountpoint)}><Cloud size={15} /><span class="txt">{m.name}</span><span class="dot live"></span></button>
          {/each}
          {#if !app.remotes.length}
            <button class="item muted" onclick={() => app.ask('remotes', { add: true })}><Plus size={15} /><span class="txt">Google Drive, SFTP, SMB…</span></button>
          {/if}
        {/if}
      {/if}
    </section>
  </div>

  <footer>
    <button class="icon-btn" title="Paramètres (Ctrl+,)" onclick={() => app.ask('settings')}><Settings size={16} /></button>
    <button class="icon-btn" title="Disques distants" onclick={() => app.ask('remotes')}><Cloud size={16} /></button>
    <span class="ver mono">v{app.platform?.version}</span>
  </footer>
</aside>

<style>
  .sidebar { flex: none; display: flex; flex-direction: column; background: var(--bg); min-width: 0; }
  .scroll { flex: 1; overflow-y: auto; padding: 8px 8px 16px; }
  section { margin-bottom: 10px; }
  .head { display: flex; align-items: center; justify-content: space-between; width: 100%; padding: 8px 8px 5px; background: none; border: 0; color: var(--fg-3); }
  .head-btn { display: flex; align-items: center; gap: 6px; background: none; border: 0; padding: 0; color: var(--fg-3); }
  button.head :global(.rot), .head-btn :global(.rot) { transform: rotate(-90deg); }
  .mini { width: 20px; height: 20px; border-radius: 5px; border: 0; background: none; color: var(--fg-3); display: grid; place-items: center; }
  .mini:hover { background: var(--bg-3); color: var(--fg); }
  .item {
    width: 100%; display: flex; align-items: center; gap: 10px; padding: 0 10px; min-height: var(--row);
    border: 0; border-radius: 7px; background: transparent; color: var(--fg-2); text-align: left; position: relative;
    transition: background 0.12s, color 0.12s;
  }
  .item :global(svg) { flex: none; }
  .item:hover { background: var(--bg-2); color: var(--fg); }
  .item.on { background: var(--bg-3); color: var(--fg); }
  .item.on::before { content: ''; position: absolute; left: 0; top: 7px; bottom: 7px; width: 2px; border-radius: 2px; background: var(--accent); }
  .item.drop { background: var(--accent-soft); box-shadow: inset 0 0 0 1px var(--accent-line); }
  .item.muted { color: var(--fg-3); font-size: 12px; }
  .item :global(.dim) { opacity: 0.5; }
  .txt { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .drive { padding-top: 6px; padding-bottom: 6px; align-items: flex-start; }
  .drive :global(svg) { margin-top: 1px; }
  .col { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 4px; }
  .bar { height: 3px; border-radius: 3px; background: var(--bg-4); overflow: hidden; }
  .bar span { display: block; height: 100%; background: var(--fg-3); border-radius: 3px; }
  .item.on .bar span, .item:hover .bar span { background: var(--accent); }
  .bar span.warn { background: var(--danger) !important; }
  .meta { font-size: 10px; color: var(--fg-3); }
  .dot { width: 6px; height: 6px; border-radius: 50%; background: var(--bg-4); flex: none; }
  .dot.live { background: var(--ok); box-shadow: 0 0 0 3px color-mix(in oklab, var(--ok) 20%, transparent); }
  .hint { font-size: 11px; color: var(--fg-3); padding: 4px 10px; }
  footer { display: flex; align-items: center; gap: 2px; padding: 6px 8px; border-top: 1px solid var(--line); }
  .ver { margin-left: auto; font-size: 10px; color: var(--fg-3); padding-right: 4px; }
</style>
