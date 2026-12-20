<script lang="ts">
  import { CircleCheck, CircleAlert, Info, X } from '@lucide/svelte';
  import { app } from '../state.svelte';
</script>

<div class="toasts">
  {#each app.toasts as t (t.id)}
    <div class="toast {t.kind}">
      {#if t.kind === 'ok'}<CircleCheck size={16} />{:else if t.kind === 'error'}<CircleAlert size={16} />{:else}<Info size={16} />{/if}
      <span class="tx">{t.text}</span>
      {#if t.action}<button class="act" onclick={() => { t.action!.run(); app.toasts = app.toasts.filter((x) => x.id !== t.id); }}>{t.action.label}</button>{/if}
      <button class="x" aria-label="Fermer" onclick={() => (app.toasts = app.toasts.filter((x) => x.id !== t.id))}><X size={12} /></button>
    </div>
  {/each}
</div>

<style>
  .toasts { position: fixed; right: 16px; bottom: 40px; z-index: 95; display: flex; flex-direction: column; gap: 8px; align-items: flex-end; pointer-events: none; }
  .toast {
    pointer-events: auto; display: flex; align-items: center; gap: 10px; max-width: 460px; padding: 10px 10px 10px 14px; border-radius: 10px;
    background: var(--glass); backdrop-filter: blur(16px); -webkit-backdrop-filter: blur(16px); box-shadow: var(--shadow); font-size: 12.5px; animation: pop-in 0.18s var(--ease);
    border-left: 2px solid var(--fg-3);
  }
  .toast.ok { border-left-color: var(--ok); }
  .toast.ok :global(svg:first-child) { color: var(--ok); }
  .toast.error { border-left-color: var(--danger); }
  .toast.error :global(svg:first-child) { color: var(--danger); }
  .tx { flex: 1; word-break: break-word; user-select: text; -webkit-user-select: text; }
  .act { border: 0; background: var(--accent-soft); color: var(--accent); border-radius: 6px; padding: 4px 10px; font-weight: 600; font-size: 12px; }
  .x { border: 0; background: none; color: var(--fg-3); width: 20px; height: 20px; border-radius: 5px; display: grid; place-items: center; }
  .x:hover { background: var(--bg-3); color: var(--fg); }
</style>
