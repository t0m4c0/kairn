import './app.css';
import { mount } from 'svelte';

async function start() {
  // Outside Tauri (plain browser during development), run against a mocked backend.
  if (import.meta.env.DEV && !('__TAURI_INTERNALS__' in window)) await import('./lib/mock');
  const { default: App } = await import('./App.svelte');
  mount(App, { target: document.getElementById('app')! });
  if (import.meta.env.DEV && !('__TAURI_IPC__' in window)) {
    const q = new URLSearchParams(location.search);
    const { app } = await import('./lib/state.svelte');
    (window as any).kairn = app;
    setTimeout(() => {
      if (q.get('select')) app.tab.selectOnly(app.tab.path + '/' + q.get('select'));
      if (q.get('modal')) app.ask(q.get('modal')!, q.get('modal') === 'props' ? { path: app.tab.path } : undefined);
      if (q.has('palette')) app.palette = true;
    }, 600);
  }
}

start();
