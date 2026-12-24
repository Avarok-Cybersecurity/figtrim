// Generates the figtrim mark: a row of digit bars after a decimal point, cut by a blade.
// The bars before the cut are the significant figures that are kept; the stubs after it
// are the trimmed tail. Colours come from assets/palette.json (SSOT).
// Usage: node scripts/brand-mark.mjs   (writes assets/mark.svg and assets/mark-ondark.svg)
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const ASSETS = new URL('../assets/', import.meta.url);
const POINT = { x: 7, y: 52, r: 4.5 };
const BAR = { w: 5.5, gap: 2.7, top: 12, bottom: 56, x0: 13.5 };
const KEPT = 4;
const STUBS = [{ x: 53.5, top: 40 }, { x: 59.5, top: 46 }];
const BLADE = { x1: 46.5, y1: 7, x2: 50.5, y2: 59, w: 3.5 };

export function markBody(colors) {
  const step = BAR.w + BAR.gap;
  const n = (v) => Number(v.toFixed(2));
  const kept = Array.from({ length: KEPT }, (_, i) =>
    `<rect x="${n(BAR.x0 + i * step)}" y="${BAR.top}" width="${BAR.w}" height="${BAR.bottom - BAR.top}" rx="1.5" fill="${colors.digit}"/>`);
  const stubs = STUBS.map((s) =>
    `<rect x="${s.x}" y="${s.top}" width="3.5" height="${BAR.bottom - s.top}" rx="1.5" fill="${colors.digit}" opacity="0.45"/>`);
  const point = `<circle cx="${POINT.x}" cy="${POINT.y}" r="${POINT.r}" fill="${colors.cut}"/>`;
  const blade = `<line x1="${BLADE.x1}" y1="${BLADE.y1}" x2="${BLADE.x2}" y2="${BLADE.y2}" stroke="${colors.cut}" stroke-width="${BLADE.w}" stroke-linecap="round"/>`;
  return [point, ...kept, ...stubs, blade].join('\n  ');
}

export function loadPalette() {
  return JSON.parse(readFileSync(new URL('palette.json', ASSETS), 'utf8'));
}

function markSvg(colors, name) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" role="img" aria-label="${name}">
  <title>${name}</title>
  ${markBody(colors)}
</svg>
`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const p = loadPalette();
  writeFileSync(new URL('mark.svg', ASSETS), markSvg(p.mark.light, p.name));
  writeFileSync(new URL('mark-ondark.svg', ASSETS), markSvg(p.mark.dark, p.name));
  console.log('wrote assets/mark.svg, assets/mark-ondark.svg');
}
