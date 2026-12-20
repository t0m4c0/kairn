<script lang="ts">
  import { Palette, FolderCog, Cloud, Info, Keyboard, ExternalLink } from '@lucide/svelte';
  import { openUrl } from '@tauri-apps/plugin-opener';
  import { app, defaults } from '../state.svelte';
  import { api } from '../api';

  let section = $state<'look' | 'behavior' | 'remote' | 'about'>('look');
  const accents = ['#ff6a3d', '#ffb020', '#c6f432', '#3ddc97', '#2ad4e6', '#4c8bf5', '#9b7bff', '#ff5fa8'];
  const save = () => app.save();
</script>

<div class="wrap">
  <nav>
    <h3>Paramètres</h3>
    <button class:on={section === 'look'} onclick={() => (section = 'look')}><Palette size={15} />Apparence</button>
    <button class:on={section === 'behavior'} onclick={() => (section = 'behavior')}><FolderCog size={15} />Comportement</button>
    <button class:on={section === 'remote'} onclick={() => (section = 'remote')}><Cloud size={15} />Distants & outils</button>
    <button class:on={section === 'about'} onclick={() => (section = 'about')}><Info size={15} />À propos</button>
  </nav>

  <div class="content">
    {#if section === 'look'}
      <div class="set">
        <div><b>Thème</b><small>Clair, sombre ou selon le système</small></div>
        <div class="seg">
          {#each [['dark', 'Sombre'], ['light', 'Clair'], ['auto', 'Auto']] as [v, l] (v)}
            <button class:on={app.settings.theme === v} onclick={() => { app.settings.theme = v as any; save(); }}>{l}</button>
          {/each}
        </div>
      </div>
      <div class="set">
        <div><b>Couleur d'accent</b><small>Sélection, focus, indicateurs</small></div>
        <div class="swatches">
          {#each accents as c (c)}
            <button class="sw" class:on={app.settings.accent === c} style:background={c} aria-label={c} onclick={() => { app.settings.accent = c; save(); }}></button>
          {/each}
          <input type="color" bind:value={app.settings.accent} onchange={save} title="Personnalisée" />
        </div>
      </div>
      <div class="set">
        <div><b>Densité</b><small>Hauteur des lignes et de la barre latérale</small></div>
        <div class="seg">
          {#each [['compact', 'Compacte'], ['normal', 'Normale'], ['comfy', 'Aérée']] as [v, l] (v)}
            <button class:on={app.settings.density === v} onclick={() => { app.settings.density = v as any; save(); }}>{l}</button>
          {/each}
        </div>
      </div>
      <div class="set">
        <div><b>Vue par défaut</b><small>Pour les nouveaux onglets</small></div>
        <div class="seg">
          <button class:on={app.settings.defaultView === 'grid'} onclick={() => { app.settings.defaultView = 'grid'; save(); }}>Grille</button>
          <button class:on={app.settings.defaultView === 'list'} onclick={() => { app.settings.defaultView = 'list'; save(); }}>Liste</button>
        </div>
      </div>
      <div class="set">
        <div><b>Taille des icônes</b><small>{app.settings.iconSize}px · Ctrl +/−</small></div>
        <input type="range" min="56" max="192" step="8" bind:value={app.settings.iconSize} onchange={save} />
      </div>
      <label class="set"><div><b>Miniatures d'images</b><small>Afficher le contenu des images en grille</small></div><span class="switch"><input type="checkbox" bind:checked={app.settings.thumbnails} onchange={save} /><span></span></span></label>
      <label class="set"><div><b>Barre de titre native</b><small>Utiliser les décorations du système</small></div><span class="switch"><input type="checkbox" bind:checked={app.settings.nativeTitlebar} onchange={save} /><span></span></span></label>
    {:else if section === 'behavior'}
      <label class="set"><div><b>Ouvrir en un clic</b><small>Au lieu du double-clic</small></div><span class="switch"><input type="checkbox" bind:checked={app.settings.singleClick} onchange={save} /><span></span></span></label>
      <label class="set"><div><b>Fichiers cachés</b><small>Afficher les fichiers commençant par « . »</small></div><span class="switch"><input type="checkbox" bind:checked={app.settings.showHidden} onchange={save} /><span></span></span></label>
      <label class="set"><div><b>Dossiers en premier</b><small>Lors du tri</small></div><span class="switch"><input type="checkbox" bind:checked={app.settings.foldersFirst} onchange={save} /><span></span></span></label>
      <label class="set"><div><b>Confirmer la mise à la corbeille</b><small>La suppression définitive demande toujours confirmation</small></div><span class="switch"><input type="checkbox" bind:checked={app.settings.confirmDelete} onchange={save} /><span></span></span></label>
      <label class="set"><div><b>Restaurer les onglets</b><small>Rouvrir la session précédente au démarrage</small></div><span class="switch"><input type="checkbox" bind:checked={app.settings.restoreTabs} onchange={save} /><span></span></span></label>
      <div class="set col">
        <div><b>Associations « Ouvrir avec »</b><small>Programmes mémorisés par extension</small></div>
        {#each Object.entries(app.settings.openWith) as [ext, prog] (ext)}
          <div class="assoc"><span class="mono">.{ext}</span><span class="mono dim">{prog}</span><button class="btn ghost" onclick={() => { delete app.settings.openWith[ext]; save(); }}>Retirer</button></div>
        {:else}
          <small class="dim">Aucune. Utilisez « Ouvrir avec… » dans le menu contextuel.</small>
        {/each}
      </div>
    {:else if section === 'remote'}
      <div class="set col">
        <div><b>Terminal</b><small>Commande lancée par « Ouvrir un terminal ici » (vide = détection auto)</small></div>
        <input class="field mono" bind:value={app.settings.terminal} onchange={save} placeholder={app.platform?.os === 'windows' ? 'wt / powershell / cmd' : 'kitty, gnome-terminal, konsole…'} spellcheck="false" />
      </div>
      <div class="set col">
        <div><b>Chemin de rclone</b><small>{app.rclone?.available ? `Détecté : ${app.rclone.version}` : 'Non détecté'}</small></div>
        <input class="field mono" bind:value={app.settings.rclonePath} onchange={() => { save(); app.initRemotes(); }} placeholder="rclone (PATH)" spellcheck="false" />
      </div>
      <label class="set"><div><b>Garder les disques montés</b><small>Ne pas démonter à la fermeture de Kairn</small></div><span class="switch"><input type="checkbox" bind:checked={app.settings.keepMounts} onchange={() => { save(); api.setKeepMounts(app.settings.keepMounts); }} /><span></span></span></label>
      <div class="set"><div><b>Connexions</b><small>Google Drive, SFTP, SMB, WebDAV, S3…</small></div><button class="btn" onclick={() => app.ask('remotes')}><Cloud size={14} />Gérer</button></div>
    {:else}
      <div class="about">
        <img src="/kairn.svg" alt="" width="84" height="84" />
        <div>
          <div class="title">Kairn <span class="mono dim">v{app.platform?.version}</span></div>
          <p>Un explorateur de fichiers rapide, léger et libre pour Linux et Windows.<br />Construit avec Tauri, Rust et Svelte. Disques distants propulsés par rclone.</p>
          <p class="dim">Un cairn est un empilement de pierres qui balise un chemin.</p>
          <div class="links">
            <button class="btn" onclick={() => openUrl('https://github.com/t0m4c0')}><ExternalLink size={13} />GitHub</button>
            <button class="btn" onclick={() => app.ask('shortcuts')}><Keyboard size={13} />Raccourcis</button>
            <button class="btn ghost" onclick={async () => { if (await app.confirm('Réinitialiser ?', 'Tous les paramètres (hors favoris) reviendront à leurs valeurs par défaut.')) { app.settings = { ...defaults, favorites: app.settings.favorites }; save(); } app.ask('settings'); }}>Réinitialiser</button>
          </div>
        </div>
      </div>
    {/if}
  </div>
</div>
<div class="row"><button class="btn primary" onclick={() => app.closeModal(null)}>Terminé</button></div>

<style>
  .wrap { display: flex; gap: 22px; min-height: 420px; }
  nav { width: 180px; flex: none; display: flex; flex-direction: column; gap: 2px; border-right: 1px solid var(--line); padding-right: 14px; }
  nav h3 { margin-bottom: 12px !important; }
  nav button { display: flex; align-items: center; gap: 10px; height: 32px; padding: 0 10px; border: 0; border-radius: 7px; background: none; color: var(--fg-2); text-align: left; }
  nav button:hover { background: var(--bg-3); color: var(--fg); }
  nav button.on { background: var(--accent-soft); color: var(--fg); }
  nav button.on :global(svg) { color: var(--accent); }
  .content { flex: 1; min-width: 0; display: flex; flex-direction: column; overflow-y: auto; max-height: 64vh; padding-right: 4px; }
  .set { display: flex; align-items: center; justify-content: space-between; gap: 16px; padding: 13px 0; border-bottom: 1px solid var(--line); }
  .set.col { flex-direction: column; align-items: stretch; gap: 8px; }
  .set > div:first-child { display: flex; flex-direction: column; gap: 3px; }
  .set b { font-weight: 550; font-size: 13px; }
  .set small { color: var(--fg-3); font-size: 11.5px; }
  .seg { display: flex; background: var(--bg-1); border: 1px solid var(--line-2); border-radius: 8px; padding: 2px; }
  .seg button { border: 0; background: none; color: var(--fg-2); padding: 5px 12px; border-radius: 6px; font-size: 12px; }
  .seg button.on { background: var(--bg-4); color: var(--fg); }
  .swatches { display: flex; gap: 7px; align-items: center; }
  .sw { width: 22px; height: 22px; border-radius: 50%; border: 0; padding: 0; transition: transform 0.12s; }
  .sw:hover { transform: scale(1.15); }
  .sw.on { box-shadow: 0 0 0 2px var(--bg-2), 0 0 0 4px var(--fg); }
  input[type='color'] { width: 26px; height: 26px; border: 0; padding: 0; background: none; border-radius: 50%; }
  input[type='range'] { accent-color: var(--accent); width: 160px; }
  .assoc { display: flex; align-items: center; gap: 12px; font-size: 12px; }
  .assoc .dim { flex: 1; }
  .dim { color: var(--fg-3); }
  .about { display: flex; gap: 22px; padding: 10px 0; }
  .about .title { font-size: 20px; font-weight: 700; }
  .about p { color: var(--fg-2); line-height: 1.6; margin: 10px 0; font-size: 12.5px; }
  .links { display: flex; gap: 8px; margin-top: 14px; }
  .row { display: flex; justify-content: flex-end; margin-top: 8px; }
</style>
