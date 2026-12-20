import { app, TRASH } from './state.svelte';
import { getCurrentWindow } from '@tauri-apps/api/window';

export interface Command { id: string; label: string; group: string; keys?: string; run: () => void; when?: () => boolean }

const sel = () => app.tab.selection.map((e) => e.path);

export function commands(): Command[] {
  const t = app.tab;
  const list: Command[] = [
    // navigation
    { id: 'back', label: 'Précédent', group: 'Navigation', keys: 'Alt+ArrowLeft', run: () => app.tab.back() },
    { id: 'forward', label: 'Suivant', group: 'Navigation', keys: 'Alt+ArrowRight', run: () => app.tab.forward() },
    { id: 'up', label: 'Dossier parent', group: 'Navigation', keys: 'Alt+ArrowUp', run: () => app.tab.up() },
    { id: 'home', label: 'Dossier personnel', group: 'Navigation', keys: 'Alt+Home', run: () => app.tab.go(app.platform!.home) },
    { id: 'refresh', label: 'Actualiser', group: 'Navigation', keys: 'F5', run: () => { app.tab.refresh(); app.refreshDrives(); } },
    { id: 'location', label: "Modifier l'adresse", group: 'Navigation', keys: 'Ctrl+L', run: () => window.dispatchEvent(new CustomEvent('kairn:edit-path')) },
    { id: 'find', label: 'Rechercher', group: 'Navigation', keys: 'Ctrl+F', run: () => window.dispatchEvent(new CustomEvent('kairn:focus-search')) },
    { id: 'trash', label: 'Ouvrir la corbeille', group: 'Navigation', run: () => app.tab.go(TRASH) },
    // tabs
    { id: 'newtab', label: 'Nouvel onglet', group: 'Onglets', keys: 'Ctrl+T', run: () => app.pane.open(app.tab.path === TRASH ? app.platform!.home : app.tab.path) },
    { id: 'closetab', label: "Fermer l'onglet", group: 'Onglets', keys: 'Ctrl+W', run: () => app.pane.close() },
    { id: 'reopen', label: 'Rouvrir le dernier onglet fermé', group: 'Onglets', keys: 'Ctrl+Shift+T', run: () => app.reopenClosed() },
    { id: 'nexttab', label: 'Onglet suivant', group: 'Onglets', keys: 'Ctrl+Tab', run: () => { const p = app.pane; p.active = (p.active + 1) % p.tabs.length; } },
    { id: 'prevtab', label: 'Onglet précédent', group: 'Onglets', keys: 'Ctrl+Shift+Tab', run: () => { const p = app.pane; p.active = (p.active - 1 + p.tabs.length) % p.tabs.length; } },
    { id: 'dual', label: 'Vue double panneau', group: 'Affichage', keys: 'F3', run: () => app.setDual(!app.dual) },
    { id: 'switchpane', label: 'Changer de panneau', group: 'Affichage', keys: 'Ctrl+ArrowRight', when: () => app.dual, run: () => (app.activePane = app.activePane ? 0 : 1) },
    // file ops
    { id: 'newfolder', label: 'Nouveau dossier', group: 'Fichiers', keys: 'Ctrl+Shift+N', run: () => app.newFolder() },
    { id: 'newfile', label: 'Nouveau fichier', group: 'Fichiers', keys: 'Ctrl+Alt+N', run: () => app.newFile() },
    { id: 'copy', label: 'Copier', group: 'Fichiers', keys: 'Ctrl+C', run: () => app.copy(sel(), 'copy') },
    { id: 'cut', label: 'Couper', group: 'Fichiers', keys: 'Ctrl+X', run: () => app.copy(sel(), 'cut') },
    { id: 'paste', label: 'Coller', group: 'Fichiers', keys: 'Ctrl+V', run: () => app.paste() },
    { id: 'rename', label: 'Renommer', group: 'Fichiers', keys: 'F2', run: () => app.startRename() },
    { id: 'delete', label: 'Mettre à la corbeille', group: 'Fichiers', keys: 'Delete', run: () => app.trash(sel()) },
    { id: 'delete-perm', label: 'Supprimer définitivement', group: 'Fichiers', keys: 'Shift+Delete', run: () => app.trash(sel(), true) },
    { id: 'copypath', label: 'Copier le chemin', group: 'Fichiers', keys: 'Ctrl+Shift+C', run: () => app.copyText(sel().join('\n') || app.tab.path) },
    { id: 'compress', label: 'Compresser en ZIP', group: 'Fichiers', run: () => app.compress(sel(), app.tab.path) },
    { id: 'props', label: 'Propriétés', group: 'Fichiers', keys: 'Alt+Enter', run: () => { const s = app.tab.selection; app.ask('props', { path: s[0]?.path ?? app.tab.path }); } },
    { id: 'terminal', label: 'Ouvrir un terminal ici', group: 'Fichiers', keys: 'Ctrl+Alt+T', run: () => app.openTerminal() },
    { id: 'favorite', label: 'Ajouter le dossier aux favoris', group: 'Fichiers', keys: 'Ctrl+D', run: () => app.addFavorite(app.tab.path) },
    // selection
    { id: 'selectall', label: 'Tout sélectionner', group: 'Sélection', keys: 'Ctrl+A', run: () => app.tab.selectAll() },
    { id: 'invert', label: 'Inverser la sélection', group: 'Sélection', keys: 'Ctrl+I', run: () => app.tab.invertSelection() },
    // view
    { id: 'grid', label: 'Affichage en grille', group: 'Affichage', keys: 'Ctrl+1', run: () => (app.tab.view = 'grid') },
    { id: 'list', label: 'Affichage en liste', group: 'Affichage', keys: 'Ctrl+2', run: () => (app.tab.view = 'list') },
    { id: 'hidden', label: 'Afficher / masquer les fichiers cachés', group: 'Affichage', keys: 'Ctrl+H', run: () => { app.settings.showHidden = !app.settings.showHidden; app.save(); } },
    { id: 'preview', label: "Panneau d'aperçu", group: 'Affichage', keys: 'Ctrl+P', run: () => { app.settings.showPreview = !app.settings.showPreview; app.save(); } },
    { id: 'quicklook', label: 'Aperçu rapide', group: 'Affichage', keys: 'Space', run: () => { const s = app.tab.selection[0]; if (s) app.ask('quicklook', { entry: s }); } },
    { id: 'zoomin', label: 'Agrandir les icônes', group: 'Affichage', keys: 'Ctrl+=', run: () => { app.settings.iconSize = Math.min(192, app.settings.iconSize + 16); app.save(); } },
    { id: 'zoomout', label: 'Réduire les icônes', group: 'Affichage', keys: 'Ctrl+-', run: () => { app.settings.iconSize = Math.max(56, app.settings.iconSize - 16); app.save(); } },
    { id: 'theme', label: 'Basculer thème clair / sombre', group: 'Affichage', run: () => { app.settings.theme = app.settings.theme === 'light' ? 'dark' : 'light'; app.save(); } },
    // app
    { id: 'remotes', label: 'Disques distants (Google Drive, SFTP…)', group: 'Kairn', keys: 'Ctrl+Shift+R', run: () => app.ask('remotes') },
    { id: 'settings', label: 'Paramètres', group: 'Kairn', keys: 'Ctrl+,', run: () => app.ask('settings') },
    { id: 'shortcuts', label: 'Raccourcis clavier', group: 'Kairn', keys: 'F1', run: () => app.ask('shortcuts') },
    { id: 'palette', label: 'Palette de commandes', group: 'Kairn', keys: 'Ctrl+K', run: () => (app.palette = true) },
    { id: 'quit', label: 'Quitter', group: 'Kairn', keys: 'Ctrl+Q', run: () => getCurrentWindow().close() },
  ];
  void t;
  return list.filter((c) => !c.when || c.when());
}

export function comboOf(e: KeyboardEvent): string {
  const parts: string[] = [];
  if (e.ctrlKey || e.metaKey) parts.push('Ctrl');
  if (e.altKey) parts.push('Alt');
  if (e.shiftKey) parts.push('Shift');
  let k = e.key;
  if (k === ' ') k = 'Space';
  else if (k === '+') k = '=';
  else if (k.length === 1) k = k.toUpperCase();
  if (!['Control', 'Alt', 'Shift', 'Meta'].includes(k)) parts.push(k);
  return parts.join('+');
}

const extraKeys: Record<string, string> = { Backspace: 'up', 'Ctrl+R': 'refresh', 'Ctrl+N': 'newtab', 'Ctrl+PageDown': 'nexttab', 'Ctrl+PageUp': 'prevtab', 'Ctrl+Shift+P': 'palette', 'Ctrl+E': 'find' };

export function handleGlobalKey(e: KeyboardEvent) {
  if (app.modal || app.palette) return;
  const target = e.target as HTMLElement;
  const typing = target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable);
  const combo = comboOf(e);
  // tab switching by number
  if (/^Alt\+[1-9]$/.test(combo)) {
    const n = +combo.slice(-1) - 1;
    if (n < app.pane.tabs.length) { app.pane.active = n; e.preventDefault(); }
    return;
  }
  const typingSafe = ['Ctrl+T', 'Ctrl+W', 'Ctrl+K', 'Ctrl+Shift+P', 'Ctrl+Tab', 'Ctrl+Shift+Tab', 'F5', 'F1', 'F3', 'Ctrl+,', 'Ctrl+Q', 'Ctrl+L', 'Ctrl+P', 'Ctrl+H'];
  if (typing && !typingSafe.includes(combo)) return;
  const all = commands();
  const id = extraKeys[combo] ?? all.find((c) => c.keys === combo)?.id;
  if (!id) return;
  if (app.tab.path === TRASH && ['copy', 'cut', 'paste', 'rename', 'delete', 'delete-perm', 'newfolder', 'newfile', 'compress'].includes(id)) return;
  const cmd = all.find((c) => c.id === id);
  if (cmd) {
    e.preventDefault();
    cmd.run();
  }
}

const keyNames: Record<string, string> = { ArrowLeft: '←', ArrowRight: '→', ArrowUp: '↑', ArrowDown: '↓', Delete: 'Suppr', Shift: 'Maj', Enter: 'Entrée', Space: 'Espace', Home: 'Début' };
export function fmtKeys(k?: string): string {
  return k ? k.split('+').map((p) => keyNames[p] ?? p).join(' + ') : '';
}
