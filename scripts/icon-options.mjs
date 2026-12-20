// Generates candidate app icons + a comparison sheet (assets/icon-options/).
import { Resvg } from '@resvg/resvg-js';
import { mkdirSync, writeFileSync } from 'node:fs';

const C = { bg: '#141922', edge: '#252C38', bone: '#EDE6D6', tab: '#C9BDA3', acc: '#FF5A36', mid: '#8C8676', dark: '#3A4252', ink: '#141922' };
const tile = (inner, bg = C.bg) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">` +
  `<rect x="64" y="64" width="896" height="896" rx="208" fill="${bg}"/>` +
  `<rect x="66" y="66" width="892" height="892" rx="206" fill="none" stroke="${C.edge}" stroke-width="4"/>${inner}</svg>`;
const rr = (x, y, w, h, r, fill, extra = '') => `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${fill}" ${extra}/>`;
// folder: back panel with tab + front panel
const folder = (x, y, w, h, { back = C.tab, front = C.bone, tabW = w * 0.4, tabH = h * 0.14, r = h * 0.1, lift = h * 0.12 } = {}) =>
  rr(x, y, tabW, tabH + r * 2, r, back) + rr(x, y + tabH, w, h - tabH, r, back) + rr(x, y + tabH + lift, w, h - tabH - lift, r, front);

const options = {
  // 1. Onglets : le dossier porte des onglets comme un navigateur
  onglets: tile(
    rr(612, 268, 196, 150, 40, C.dark) + rr(408, 268, 220, 150, 40, C.mid) +
    rr(196, 250, 232, 170, 44, C.bone) +
    rr(196, 360, 632, 420, 64, C.bone) +
    rr(268, 452, 488, 64, 32, C.ink, 'opacity=".9"') + `<circle cx="306" cy="484" r="14" fill="${C.acc}"/>` +
    rr(268, 560, 300, 30, 15, C.mid, 'opacity=".55"') + rr(268, 620, 220, 30, 15, C.mid, 'opacity=".55"') + rr(268, 680, 260, 30, 15, C.mid, 'opacity=".55"')
  ),
  // 2. Boussole : un dossier avec une aiguille d'orientation
  boussole: tile(
    folder(176, 270, 672, 500) +
    `<circle cx="512" cy="562" r="150" fill="${C.ink}"/>` +
    `<path d="M512 432 L560 562 L512 692 L464 562 Z" fill="${C.mid}"/>` +
    `<path d="M512 432 L560 562 L464 562 Z" fill="${C.acc}"/>` +
    `<circle cx="512" cy="562" r="18" fill="${C.bone}"/>`
  ),
  // 3. Strates : trois dossiers empilés en profondeur
  strates: tile(
    folder(300, 196, 540, 400, { back: '#2A313E', front: '#3A4252' }) +
    folder(240, 300, 560, 420, { back: '#6E6A60', front: C.mid }) +
    folder(180, 410, 580, 420, { back: C.tab, front: C.bone }) +
    rr(240, 720, 140, 30, 15, C.acc)
  ),
  // 4. Chemin : fil d'Ariane ›› sur un dossier
  chemin: tile(
    folder(176, 270, 672, 500) +
    `<path d="M330 450 L450 562 L330 674" fill="none" stroke="${C.ink}" stroke-width="64" stroke-linecap="round" stroke-linejoin="round"/>` +
    `<path d="M520 450 L640 562 L520 674" fill="none" stroke="${C.acc}" stroke-width="64" stroke-linecap="round" stroke-linejoin="round"/>`
  ),
  // 5. Double panneau : un dossier coupé en deux vues
  panneaux: tile(
    rr(176, 270, 270, 110, 50, C.tab) + rr(176, 330, 672, 440, 60, C.tab) +
    rr(176, 400, 324, 370, 60, C.bone) + rr(524, 400, 324, 370, 60, C.acc) +
    rr(222, 460, 200, 26, 13, C.mid, 'opacity=".6"') + rr(222, 516, 150, 26, 13, C.mid, 'opacity=".6"') + rr(222, 572, 180, 26, 13, C.mid, 'opacity=".6"') +
    rr(570, 460, 200, 26, 13, '#fff', 'opacity=".45"') + rr(570, 516, 140, 26, 13, '#fff', 'opacity=".45"')
  ),
  // 6. Loupe : dossier + lentille d'exploration
  loupe: tile(
    folder(150, 250, 600, 460) +
    `<circle cx="660" cy="640" r="150" fill="${C.bg}"/>` +
    `<circle cx="640" cy="620" r="112" fill="none" stroke="${C.acc}" stroke-width="52"/>` +
    `<path d="M722 702 L812 792" stroke="${C.acc}" stroke-width="64" stroke-linecap="round"/>`
  ),
  // 7. Dossier ouvert : perspective, avec un fichier qui dépasse
  ouvert: tile(
    rr(190, 250, 260, 120, 46, C.tab) + rr(190, 310, 644, 470, 56, C.tab) +
    `<g transform="rotate(-8 520 420)">${rr(300, 260, 360, 300, 24, '#fff')}${rr(350, 320, 220, 24, 12, C.mid, 'opacity=".5"')}${rr(350, 370, 260, 24, 12, C.mid, 'opacity=".5"')}</g>` +
    `<g transform="rotate(5 560 430)">${rr(380, 290, 340, 280, 24, C.acc)}</g>` +
    `<path d="M160 470 Q160 430 200 430 L830 430 Q872 430 866 472 L834 740 Q828 780 788 780 L236 780 Q196 780 192 740 Z" fill="${C.bone}"/>`
  ),
  // 8. Monogramme K : la lettre formée par un dossier
  monogramme: tile(
    folder(176, 270, 672, 500, { back: C.tab, front: C.bone }) +
    `<path d="M380 450 L380 690 M380 580 L520 450 M430 540 L560 690" fill="none" stroke="${C.ink}" stroke-width="58" stroke-linecap="round" stroke-linejoin="round"/>` +
    `<circle cx="650" cy="660" r="34" fill="${C.acc}"/>`
  ),
};

const dir = new URL('../assets/icon-options/', import.meta.url);
mkdirSync(dir, { recursive: true });
const names = Object.keys(options);
for (const n of names) writeFileSync(new URL(`${n}.svg`, dir), options[n]);

// comparison sheet: big + small (taskbar size) previews, on dark and light backgrounds
const cell = 300, cols = 4, rows = Math.ceil(names.length / cols);
const W = cols * cell, H = rows * (cell + 40);
const inner = (svg) => svg.replace(/^<svg[^>]*>/, '').replace(/<\/svg>$/, '');
let sheet = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}"><rect width="${W}" height="${H}" fill="#2b2f36"/>`;
names.forEach((n, i) => {
  const x = (i % cols) * cell, y = Math.floor(i / cols) * (cell + 40);
  sheet += `<g transform="translate(${x + 30} ${y + 20}) scale(${200 / 1024})">${inner(options[n])}</g>`;
  sheet += `<rect x="${x + 240}" y="${y + 30}" width="44" height="44" rx="8" fill="#e9ecf0"/>`;
  sheet += `<g transform="translate(${x + 246} ${y + 36}) scale(${32 / 1024})">${inner(options[n])}</g>`;
  sheet += `<g transform="translate(${x + 246} ${y + 90}) scale(${32 / 1024})">${inner(options[n])}</g>`;
  sheet += `<text x="${x + 130}" y="${y + 252}" fill="#fff" font-family="sans-serif" font-size="22" font-weight="700" text-anchor="middle">${i + 1}. ${n}</text>`;
});
sheet += '</svg>';
writeFileSync(new URL('sheet.png', dir), new Resvg(sheet, { font: { loadSystemFonts: true } }).render().asPng());
console.log('ok', names.join(', '));
