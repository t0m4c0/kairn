import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

const silenced = new Set(['const_tag_deprecated', 'class_directive_deprecated']);

export default {
  preprocess: vitePreprocess(),
  compilerOptions: { warningFilter: (w) => !silenced.has(w.code) },
};
