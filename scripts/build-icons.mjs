// Renders assets/icon.svg to a 1024px PNG used by `tauri icon`.
import { Resvg } from '@resvg/resvg-js';
import { readFileSync, writeFileSync, copyFileSync } from 'node:fs';
const svg = readFileSync(new URL('../assets/icon.svg', import.meta.url));
const png = new Resvg(svg, { fitTo: { mode: 'width', value: 1024 } }).render().asPng();
writeFileSync(new URL('../assets/icon-1024.png', import.meta.url), png);
copyFileSync(new URL('../assets/icon.svg', import.meta.url), new URL('../public/kairn.svg', import.meta.url));
console.log('assets/icon-1024.png written');
