// Compose the App Store's product-page header and search-result artwork:
// plots from the app as background art around the icon and name, which
// stay inside Apple's art safe area for each size.
//
//   node scripts/store/banners.mjs <plot-crops-folder> <out-folder>
//
// The crops (contour, canonical, survival, chart, trace, forecast .png) are
// plot canvases cut from the store screenshots (see compose.mjs).
import { execSync } from 'node:child_process';
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const require = createRequire(import.meta.url);
const globalRoot = (() => {
  try { return execSync('npm root -g', { encoding: 'utf8' }).trim(); } catch { return ''; }
})();
const { chromium } = require(require.resolve('playwright', { paths: [process.cwd(), globalRoot].filter(Boolean) }));

const here = path.dirname(fileURLToPath(import.meta.url));
const assets = path.resolve(here, '../../crates/app-gui/assets');
const [crops, out] = process.argv.slice(2);
if (!crops || !out) throw new Error('usage: banners.mjs <plot-crops-folder> <out-folder>');
const url = (f) => pathToFileURL(f).href;
const crop = (n) => url(path.resolve(crops, `${n}.png`));

// Sizes and art safe areas from App Store Connect's creative asset specifications.
const FORMATS = [
  { name: 'search-results-3840x2560', w: 3840, h: 2560, safe: { x: 836, y: 765, w: 2168, h: 1030 }, showcase: true },
  { name: 'product-page-header-3840x1646', w: 3840, h: 1646, safe: { x: 1097, y: 493, w: 1646, h: 661 } },
  { name: 'universal-5244x2950', w: 5244, h: 2950, safe: { x: 1921, y: 660, w: 1402, h: 962 } },
];

// Plot cards around the safe area: [crop, x, y, width, tilt°] as fractions of the canvas.
const CARDS = [
  ['contour', -0.02, 0.06, 0.30, -6],
  ['canonical', 0.70, 0.03, 0.30, 5],
  ['survival', 0.76, 0.58, 0.28, -4],
  ['chart', -0.05, 0.60, 0.30, 4],
  ['trace', 0.30, 0.80, 0.22, -2],
  ['forecast', 0.50, -0.14, 0.22, 3],
];

function page(f, withText) {
  const s = f.safe;
  const cards = CARDS.map(([n, x, y, w, r]) =>
    `<img class="card" src="${crop(n)}" style="left:${x * f.w}px;top:${y * f.h}px;width:${w * f.w}px;transform:rotate(${r}deg)">`).join('');
  // The key art fills the safe area's height: icon, then name and line.
  // A safe area narrower than about 1.8:1 stacks the name under the icon.
  const stacked = s.w / s.h < 1.8;
  const icon = Math.round(s.h * (withText ? (stacked ? 0.46 : 0.62) : 0.9));
  const title = Math.round(s.h * (stacked ? 0.15 : 0.2));
  const line = Math.round(s.h * (stacked ? 0.06 : 0.075));
  if (f.showcase) {
    const around = [
      ['forecast', -0.03, 0.05, 0.30, -5],
      ['chart', 0.70, 0.02, 0.32, 4],
      ['trace', 0.74, 0.62, 0.28, -4],
      ['survival', -0.05, 0.60, 0.27, 5],
    ].map(([n, x, y, w, r]) =>
      `<img class="card" src="${crop(n)}" style="left:${x * f.w}px;top:${y * f.h}px;width:${w * f.w}px;transform:rotate(${r}deg)">`).join('');
    return showcase(f, withText, around);
  }
  const text = withText ? `<div class="words"><div class="name" style="font-size:${title}px">AnovaCraft</div>
      <div class="line" style="font-size:${line}px;margin-top:${Math.round(line * 0.5)}px">Statistics at full depth</div></div>` : '';
  return `<!doctype html><html><head><meta charset="utf-8"><style>
  @font-face { font-family: Inter; src: url('${url(path.join(assets, 'fonts/Inter-Regular.otf'))}'); font-weight: 400; }
  @font-face { font-family: Inter; src: url('${url(path.join(assets, 'fonts/Inter-SemiBold.ttf'))}'); font-weight: 600; }
  * { margin: 0; box-sizing: border-box; }
  body { width: ${f.w}px; height: ${f.h}px; overflow: hidden; position: relative; font-family: Inter, sans-serif; color: #fff;
    background:
      radial-gradient(${f.w * 0.5}px ${f.h * 0.6}px at 15% 10%, rgba(45, 212, 191, 0.25), transparent 70%),
      radial-gradient(${f.w * 0.6}px ${f.h * 0.7}px at 90% 95%, rgba(99, 102, 241, 0.35), transparent 70%),
      linear-gradient(160deg, #0b1026 0%, #141a3c 55%, #1a1d4d 100%); }
  .card { position: absolute; border-radius: ${f.w * 0.008}px; opacity: .55; filter: saturate(.9);
    box-shadow: 0 ${f.w * 0.01}px ${f.w * 0.03}px rgba(0,0,0,.6); }
  .veil { position: absolute; inset: 0;
    background: radial-gradient(${s.w * 1.0}px ${s.h * 1.05}px at ${s.x + s.w / 2}px ${s.y + s.h / 2}px, rgba(11,16,38,.96) 35%, rgba(11,16,38,.55) 70%, rgba(11,16,38,0) 100%); }
  .key { position: absolute; left: ${s.x}px; top: ${s.y}px; width: ${s.w}px; height: ${s.h}px;
    display: flex; align-items: center; justify-content: center; gap: ${Math.round(s.h * 0.06)}px; }
  /* icon-1024.png has a dark margin round its rounded square: show the square only. */
  .icon { width: ${icon}px; height: ${icon}px; border-radius: 22%; overflow: hidden; flex: none; }
  .icon img { width: 125.6%; height: 125.6%; margin: -12.8%; display: block; }
  .name { font-weight: 600; letter-spacing: -0.02em; line-height: 1; }
  .line { color: #9ff3e2; font-weight: 400; }
  </style></head><body>${cards}<div class="veil"></div>
  <div class="key" style="flex-direction:${stacked ? 'column' : 'row'};text-align:${stacked ? 'center' : 'left'}"><div class="icon"><img src="${url(path.join(assets, 'icon-1024.png'))}"></div>${text}</div></body></html>`;
}

// Search results are cropped to about the safe area on small screens, so the
// safe area itself carries the app: name on the left, a fan of plots on the right.
function showcase(f, withText, cards) {
  const s = f.safe;
  const icon = Math.round(s.h * 0.3);
  const fan = [
    ['survival', 0.52, 0.05, 0.42, 6],
    ['canonical', 0.46, 0.11, 0.44, -5],
    ['contour', 0.48, 0.30, 0.49, 1.5],
  ].map(([n, x, y, w, r]) =>
    `<img class="fan" src="${crop(n)}" style="left:${s.x + x * s.w}px;top:${s.y + y * s.h}px;width:${w * s.w}px;transform:rotate(${r}deg)">`).join('');
  const words = withText ? `<div class="name" style="font-size:${Math.round(s.h * 0.15)}px;margin-top:${Math.round(s.h * 0.05)}px">AnovaCraft</div>
      <div class="line" style="font-size:${Math.round(s.h * 0.058)}px;margin-top:${Math.round(s.h * 0.025)}px">Statistics at full depth</div>
      <div class="chips" style="margin-top:${Math.round(s.h * 0.06)}px">${['Experiments', 'Mixed models', 'Control charts', 'Survival', 'Bayesian', 'Scripting']
        .map((c) => `<span style="font-size:${Math.round(s.h * 0.036)}px">${c}</span>`).join('')}</div>` : '';
  return `<!doctype html><html><head><meta charset="utf-8"><style>
  @font-face { font-family: Inter; src: url('${url(path.join(assets, 'fonts/Inter-Regular.otf'))}'); font-weight: 400; }
  @font-face { font-family: Inter; src: url('${url(path.join(assets, 'fonts/Inter-SemiBold.ttf'))}'); font-weight: 600; }
  * { margin: 0; box-sizing: border-box; }
  body { width: ${f.w}px; height: ${f.h}px; overflow: hidden; position: relative; font-family: Inter, sans-serif; color: #fff;
    background:
      radial-gradient(${f.w * 0.45}px ${f.h * 0.5}px at 20% 25%, rgba(45, 212, 191, 0.45), transparent 70%),
      radial-gradient(${f.w * 0.5}px ${f.h * 0.55}px at 85% 75%, rgba(139, 92, 246, 0.55), transparent 70%),
      radial-gradient(${f.w * 0.35}px ${f.h * 0.35}px at 70% 20%, rgba(251, 146, 60, 0.25), transparent 70%),
      linear-gradient(160deg, #0b1026 0%, #151a44 55%, #22185a 100%); }
  .card { position: absolute; border-radius: ${f.w * 0.008}px; opacity: .8;
    box-shadow: 0 ${f.w * 0.01}px ${f.w * 0.03}px rgba(0,0,0,.6); }
  .veil { position: absolute; inset: 0;
    background: radial-gradient(${s.w * 0.75}px ${s.h * 0.8}px at ${s.x + s.w / 2}px ${s.y + s.h / 2}px, rgba(11,16,38,.85) 40%, rgba(11,16,38,0) 100%); }
  .fan { position: absolute; border-radius: ${s.h * 0.025}px;
    box-shadow: 0 ${s.h * 0.03}px ${s.h * 0.09}px rgba(0,0,0,.65), 0 0 0 ${s.h * 0.004}px rgba(255,255,255,.35), 0 0 ${s.h * 0.12}px rgba(94,234,212,.25); }
  .words { position: absolute; left: ${s.x + s.w * 0.03}px; top: ${s.y}px; width: ${s.w * 0.44}px; height: ${s.h}px;
    display: flex; flex-direction: column; justify-content: center; }
  .icon { width: ${icon}px; height: ${icon}px; border-radius: 22%; overflow: hidden; box-shadow: 0 0 ${icon * 0.4}px rgba(94,234,212,.35); }
  .icon img { width: 125.6%; height: 125.6%; margin: -12.8%; display: block; }
  .name { font-weight: 600; letter-spacing: -0.02em; line-height: 1; }
  .line { color: #9ff3e2; }
  .chips { display: flex; flex-wrap: wrap; gap: ${s.h * 0.018}px; }
  .chips span { padding: ${s.h * 0.012}px ${s.h * 0.028}px; border-radius: 999px; background: rgba(255,255,255,.1);
    border: ${Math.max(2, s.h * 0.002)}px solid rgba(255,255,255,.22); color: #e6ebff; }
  </style></head><body>${cards}<div class="veil"></div>${fan}
  <div class="words"><div class="icon"><img src="${url(path.join(assets, 'icon-1024.png'))}"></div>${words}</div></body></html>`;
}

fs.mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const p = await (await browser.newContext({ deviceScaleFactor: 1 })).newPage();
for (const f of FORMATS) {
  for (const withText of [true, false]) {
    await p.setViewportSize({ width: f.w, height: f.h });
    const tmp = path.join(out, '.page.html');
    fs.writeFileSync(tmp, page(f, withText));
    await p.goto(url(tmp));
    await p.evaluate(() => document.fonts.ready);
    const name = `${f.name}${withText ? '' : '-icon-only'}.png`;
    await p.screenshot({ path: path.join(out, name) });
    fs.unlinkSync(tmp);
    console.log(name);
  }
}
await browser.close();
