<script lang="ts">
  let { size = $bindable(), min = 150, max = 600, invert = false, onend }: { size: number; min?: number; max?: number; invert?: boolean; onend?: () => void } = $props();
  let active = $state(false);

  function down(e: PointerEvent) {
    const start = e.clientX;
    const s0 = size;
    active = true;
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    const move = (ev: PointerEvent) => {
      const d = (ev.clientX - start) * (invert ? -1 : 1);
      size = Math.max(min, Math.min(max, s0 + d));
    };
    const up = () => {
      active = false;
      el.removeEventListener('pointermove', move);
      el.removeEventListener('pointerup', up);
      onend?.();
    };
    el.addEventListener('pointermove', move);
    el.addEventListener('pointerup', up);
  }
</script>

<div class="splitter" class:active onpointerdown={down} role="separator" aria-orientation="vertical"></div>

<style>
  .splitter { flex: 0 0 5px; margin: 0 -2px; cursor: col-resize; position: relative; z-index: 5; }
  .splitter::after { content: ''; position: absolute; inset: 0 2px; background: transparent; transition: background 0.15s; }
  .splitter:hover::after, .splitter.active::after { background: var(--accent-line); }
</style>
