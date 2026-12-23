// Compose the App Store screenshots: a caption over the app's own picture,
// in a Mac window or an iPad frame, at the exact pixel sizes App Store
// Connect accepts. Input pictures come from the ignored GUI test
// `store_screenshots` (crates/app-gui/src/app/gui_tests/store_shots.rs).
//
//   node scripts/store/compose.mjs <shots-folder> <out-folder>
//
// The captions are in scripts/store/captions.json. Needs Playwright.
import { execSync } from 'node:child_process';
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

// Playwright from this folder's node_modules or the global npm folder.
const require = createRequire(import.meta.url);
const globalRoot = (() => {
  try { return execSync('npm root -g', { encoding: 'utf8' }).trim(); } catch { return ''; }
})();
const { chromium } = require(require.resolve('playwright', { paths: [process.cwd(), globalRoot].filter(Boolean) }));

const here = path.dirname(fileURLToPath(import.meta.url));
const fonts = path.resolve(here, '../../crates/app-gui/assets/fonts');
const [shots, out] = process.argv.slice(2);
if (!shots || !out) throw new Error('usage: compose.mjs <shots-folder> <out-folder>');
const spec = JSON.parse(fs.readFileSync(path.join(here, 'captions.json'), 'utf8'));

// Canvas sizes App Store Connect accepts (Mac 16:10, iPad 13-inch landscape).
const DEVICES = {
  mac: { w: 2880, h: 1800, top: 372, scale: 0.95, frame: 'mac' },
  ipad: { w: 2752, h: 2064, top: 392, scale: 0.92, frame: 'ipad' },
};

const css = `
@font-face { font-family: Inter; src: url('${pathToFileURL(path.join(fonts, 'Inter-Regular.otf'))}'); font-weight: 400; }
@font-face { font-family: Inter; src: url('${pathToFileURL(path.join(fonts, 'Inter-SemiBold.ttf'))}'); font-weight: 600; }
* { margin: 0; box-sizing: border-box; }
body { font-family: Inter, sans-serif; overflow: hidden; color: #fff;
  background:
    radial-gradient(1400px 900px at 8% 0%, rgba(45, 212, 191, 0.22), transparent 70%),
    radial-gradient(1600px 1000px at 100% 100%, rgba(99, 102, 241, 0.30), transparent 70%),
    linear-gradient(160deg, #0b1026 0%, #141a3c 55%, #1a1d4d 100%); }
.grid { position: absolute; inset: 0; opacity: .07;
  background-image: linear-gradient(#9fb3ff 1px, transparent 1px), linear-gradient(90deg, #9fb3ff 1px, transparent 1px);
  background-size: 96px 96px; mask-image: linear-gradient(180deg, #000 0%, transparent 45%); }
.caption { position: absolute; left: 0; right: 0; text-align: center; display: flex; flex-direction: column; justify-content: center; }
.headline { font-weight: 600; letter-spacing: -0.02em; line-height: 1.05; }
.sub { font-weight: 400; color: #c3cbe8; line-height: 1.3; }
.shot { position: absolute; left: 50%; transform: translateX(-50%); overflow: hidden; }
.shot img { display: block; width: 100%; height: 100%; }
.mac { border-radius: 22px; box-shadow: 0 40px 120px rgba(0,0,0,.55), 0 0 0 1.5px rgba(255,255,255,.18); }
.lights { position: absolute; top: 0; left: 0; display: flex; gap: 0; }
.lights i { position: absolute; width: 24px; height: 24px; border-radius: 50%; box-shadow: inset 0 0 0 1px rgba(0,0,0,.12); }
.ipad { border-radius: 64px; background: #0a0a0f; box-shadow: 0 40px 120px rgba(0,0,0,.55), 0 0 0 3px #2b2e3a; }
.ipad .screen { position: absolute; overflow: hidden; border-radius: 34px; }
`;

function page(device, shot, img) {
  const d = DEVICES[device];
  const [iw, ih] = img.size;
  let frame;
  if (d.frame === 'mac') {
    const w = Math.round(iw * d.scale), h = Math.round(ih * d.scale);
    const s = d.scale * 2; // one point of the window, in canvas pixels
    // The close, minimise and zoom buttons macOS draws in the title bar.
    const lights = ['#ff5f57', '#febc2e', '#28c840']
      .map((c, i) => `<i style="background:${c};left:${(14 + i * 20) * s - 12 * d.scale}px;top:${14 * s - 12 * d.scale}px;width:${12 * s}px;height:${12 * s}px"></i>`)
      .join('');
    frame = `<div class="shot mac" style="top:${d.top}px;width:${w}px;height:${h}px">
      <img src="${img.url}"><div class="lights">${lights}</div></div>`;
  } else {
    const bezel = 34;
    const w = Math.round(iw * d.scale), h = Math.round(ih * d.scale);
    frame = `<div class="shot ipad" style="top:${d.top}px;width:${w + 2 * bezel}px;height:${h + 2 * bezel}px">
      <div class="screen" style="left:${bezel}px;top:${bezel}px;width:${w}px;height:${h}px"><img src="${img.url}"></div></div>`;
  }
  const k = d.w / 2880;
  return `<!doctype html><html><head><meta charset="utf-8"><style>${css}</style></head>
  <body style="width:${d.w}px;height:${d.h}px"><div class="grid"></div>
  <div class="caption" style="top:0;height:${d.top - Math.round(28 * k)}px">
    <div class="headline" style="font-size:${Math.round(112 * k)}px">${shot.heading}</div>
    <div class="sub" style="font-size:${Math.round(46 * k)}px;margin-top:${Math.round(26 * k)}px">${shot.sub}</div>
  </div>${frame}</body></html>`;
}

function pngSize(file) {
  const b = fs.readFileSync(file);
  return [b.readUInt32BE(16), b.readUInt32BE(20)];
}

const browser = await chromium.launch();
const ctx = await browser.newContext({ deviceScaleFactor: 1 });
const p = await ctx.newPage();
for (const device of Object.keys(DEVICES)) {
  const d = DEVICES[device];
  fs.mkdirSync(path.join(out, device), { recursive: true });
  await p.setViewportSize({ width: d.w, height: d.h });
  let n = 0;
  for (const shot of spec[device]) {
    const file = path.resolve(shots, device, `${shot.shot}.png`);
    if (!fs.existsSync(file)) { console.warn(`missing ${file}`); continue; }
    n += 1;
    const html = page(device, shot, { url: pathToFileURL(file).href, size: pngSize(file) });
    const tmp = path.join(out, device, '.page.html');
    fs.writeFileSync(tmp, html);
    await p.goto(pathToFileURL(tmp).href);
    await p.evaluate(() => document.fonts.ready);
    const name = `${String(n).padStart(2, '0')}-${shot.shot}.png`;
    await p.screenshot({ path: path.join(out, device, name), omitBackground: false });
    fs.unlinkSync(tmp);
    console.log(device, name);
  }
}
await browser.close();
