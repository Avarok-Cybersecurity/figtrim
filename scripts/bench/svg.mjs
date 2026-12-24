// Draws one horizontal grouped-bar chart (linear scale from zero, lower is better) as SVG text.
import { fmtNs } from './data.mjs';

export const THEMES = {
  light: { surface: '#fcfcfb', text: '#17151f', muted: '#55516a', grid: '#e4e2ea',
    colors: ['#4338ca', '#a16207', '#c9c5d6', '#8a85a0', '#5f5a75'] },
  dark: { surface: '#15131d', text: '#f1eefb', muted: '#b9b2cf', grid: '#2e2a3b',
    colors: ['#a5b4fc', '#facc15', '#4f4b63', '#7d7896', '#a8a3bd'] },
};

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');

/**
 * groups: [{ label, bars: [{ series, value }] }], series: [{ id, label }].
 * Returns { svg, alt } where alt states every value, for the img alt text.
 */
export function barChart({ title, subtitle, groups, series, theme }) {
  const t = THEMES[theme];
  const W = 900, left = 150, right = 110, top = 70, barH = 14, gap = 3, groupGap = 18;
  const values = groups.flatMap((g) => g.bars.map((b) => b.value)).filter((v) => v !== null);
  const step = [1, 2, 5, 10, 20, 25, 50, 100, 200, 250, 500, 1000].find((t) => Math.max(...values) / t <= 6);
  const hi = Math.ceil(Math.max(...values) / step) * step;
  const x = (v) => left + (v / hi) * (W - left - right);
  const groupH = series.length * (barH + gap) + groupGap;
  const H = top + groups.length * groupH + 50;
  const out = [];
  out.push(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}" role="img" aria-label="${esc(title)}">`);
  out.push(`<rect width="${W}" height="${H}" fill="${t.surface}"/>`);
  out.push(`<g font-family="ui-sans-serif, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif">`);
  out.push(`<text x="20" y="30" font-size="18" font-weight="600" fill="${t.text}">${esc(title)}</text>`);
  out.push(`<text x="20" y="52" font-size="13" fill="${t.muted}">${esc(subtitle)}</text>`);
  for (let v = 0; v <= hi; v += step) {
    const gx = x(v);
    out.push(`<line x1="${gx.toFixed(1)}" y1="${top - 6}" x2="${gx.toFixed(1)}" y2="${H - 40}" stroke="${t.grid}"/>`);
    out.push(`<text x="${gx.toFixed(1)}" y="${H - 24}" font-size="11" text-anchor="middle" fill="${t.muted}">${esc(v === 0 ? '0' : fmtNs(v))}</text>`);
  }
  const alt = [];
  groups.forEach((g, gi) => {
    const y0 = top + gi * groupH;
    out.push(`<text x="${left - 10}" y="${y0 + (series.length * (barH + gap)) / 2 + 4}" font-size="13" text-anchor="end" fill="${t.text}">${esc(g.label)}</text>`);
    series.forEach((s, si) => {
      const bar = g.bars.find((b) => b.series === s.id);
      const y = y0 + si * (barH + gap);
      if (!bar || bar.value === null) return;
      const w = Math.max(1, x(bar.value) - left);
      out.push(`<rect x="${left}" y="${y}" width="${w.toFixed(1)}" height="${barH}" rx="2" fill="${t.colors[si]}"/>`);
      out.push(`<text x="${(left + w + 6).toFixed(1)}" y="${y + barH - 3}" font-size="11" fill="${t.muted}">${esc(fmtNs(bar.value))}</text>`);
      alt.push(`${g.label} ${s.label} ${fmtNs(bar.value)}`);
    });
  });
  let lx = 20;
  series.forEach((s, si) => {
    out.push(`<rect x="${lx}" y="${H - 14}" width="10" height="10" rx="2" fill="${t.colors[si]}"/>`);
    out.push(`<text x="${lx + 14}" y="${H - 5}" font-size="11" fill="${t.text}">${esc(s.label)}</text>`);
    lx += 14 + Math.ceil(s.label.length * 6.2) + 22;
  });
  if (lx > W) throw new Error(`legend of ${title} is wider than the chart (${lx} > ${W})`);
  out.push('</g></svg>');
  return { svg: out.join('\n') + '\n', alt: alt.join('; ') };
}
