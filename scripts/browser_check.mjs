#!/usr/bin/env node
// Browser check for the single-file build (PLAN.md §15.5): headless Chromium with WebGPU on
// SwiftShader (its compositor on lavapipe's Vulkan) opens the HTML from file:// and checks the front end through the page's
// `document.body.dataset.frontend` (the app writes its front-end mode there) and screenshots.
//   desktop 960x540: title → 11 s untouched → attract (DEMO PLAY) → a key → title again
//   phone 844x390 (isMobile, hasTouch): boots into attract → tap ☰ → its menu
//   portrait 390x844: boots into attract → a tap → the title → a tap → the menu (touch play)
//   touch play, 844x390 and 390x844: New Game, two fingers (stick and look), pause button, flick back
// Console errors and page errors fail the check.
//   node scripts/browser_check.mjs dist/<file>.html [out/browser]
import { execSync } from 'node:child_process';
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

const file = process.argv[2];
const outDir = process.argv[3] || 'out/browser';
if (!file || !fs.existsSync(file)) {
  console.error('usage: node scripts/browser_check.mjs <game.html> [outdir]');
  process.exit(2);
}
fs.mkdirSync(outDir, { recursive: true });

async function loadPlaywright() {
  try {
    return await import('playwright');
  } catch {
    const root = execSync('npm root -g').toString().trim();
    return createRequire(path.join(root, 'noop.js'))('playwright');
  }
}

const { chromium } = await loadPlaywright();
// Chrome 158 destroys a WebGPU device that draws to a canvas when its compositor runs on
// SwiftShader; with ANGLE and the compositor on lavapipe's Vulkan it lives (BUILD_LOG 2026-11-29).
// WebGPU itself still runs on SwiftShader.
const args = [
  '--enable-unsafe-webgpu',
  '--enable-features=Vulkan',
  '--use-vulkan=native',
  '--use-angle=vulkan',
  '--disable-vulkan-surface',
  '--ignore-gpu-blocklist',
];
const lavapipe = '/usr/share/vulkan/icd.d/lvp_icd.json';
const env = fs.existsSync(lavapipe) ? { ...process.env, VK_ICD_FILENAMES: lavapipe } : process.env;
const browser = await chromium.launch({ headless: true, args, env });
const url = pathToFileURL(path.resolve(file)).href;
const results = [];
let failed = false;
const t0 = Date.now();
const secs = () => ((Date.now() - t0) / 1000).toFixed(1);

function report(name, ok, detail = '') {
  results.push({ name, ok, detail });
  console.log(`${ok ? 'PASS' : 'FAIL'} ${name}${detail ? ' — ' + detail : ''} [${secs()} s]`);
  if (!ok) failed = true;
}

function watchConsole(page, label) {
  const errors = [];
  page.on('console', (m) => {
    const text = m.text();
    // Chrome's intervention when a touch comes while the page is stuck in a frame: on the software
    // GPU a frame blocks the main thread for seconds, so Chrome stops waiting for the page and
    // marks later touches uncancelable. A phone answers in milliseconds, and the page's
    // touch-action: none lets nothing scroll either way.
    const busy = /Ignored attempt to cancel a touch\w* event with cancelable=false/.test(text);
    if (m.type() === 'error' && !busy) errors.push(text);
    if (/frontend:|demo_stall|panic|error|touch/i.test(text)) console.log(`  [${label} console.${m.type()}] ${text.slice(0, 200)}`);
  });
  page.on('pageerror', (e) => errors.push(String(e)));
  return errors;
}

const mode = (page) => page.evaluate(() => document.body.dataset.frontend || '');

// Screenshots wait for a frame; software WebGPU frames can take seconds.
async function shot(page, file) {
  try {
    await page.screenshot({ path: file, timeout: 180000 });
  } catch (e) {
    console.log(`  (screenshot ${file} failed: ${String(e).split('\n')[0]})`);
  }
}

// Animation frames per second over `ms` (the page's own clock).
async function fps(page, ms = 4000) {
  return page.evaluate(
    (ms) =>
      new Promise((done) => {
        let n = 0;
        const t0 = performance.now();
        const tick = () => {
          n++;
          if (performance.now() - t0 < ms) requestAnimationFrame(tick);
          else done((n * 1000) / (performance.now() - t0));
        };
        requestAnimationFrame(tick);
      }),
    ms,
  );
}

async function waitMode(page, want, timeoutMs) {
  const end = Date.now() + timeoutMs;
  let last = '';
  while (Date.now() < end) {
    last = await mode(page).catch(() => '');
    if (want.includes(last)) return last;
    await page.waitForTimeout(250);
  }
  return last;
}

// ---- desktop
if (!process.argv.includes('--phone-only') && !process.argv.includes('--touch-only')) {
  const page = await browser.newPage({ viewport: { width: 960, height: 540 } });
  // SwiftShader under load can take longer than Playwright's 30 s to load the page.
  page.setDefaultNavigationTimeout(180000);
  const errors = watchConsole(page, 'desktop');
  await page.goto(url);
  const m1 = await waitMode(page, ['title'], 180000);
  report('desktop boots to the title', m1 === 'title', `mode=${m1}`);
  await page.waitForTimeout(1500);
  console.log(`  title fps on this machine: ${(await fps(page)).toFixed(2)}`);
  await shot(page, `${outDir}/desktop_title.png`);
  // Untouched for 11 s (wall clock): attract.
  const idleStart = Date.now();
  const m2 = await waitMode(page, ['attract'], 60000);
  const idle = (Date.now() - idleStart) / 1000;
  report('11 s idle → attract (DEMO PLAY)', m2 === 'attract', `mode=${m2} after ${idle.toFixed(1)} s untouched`);
  await page.waitForTimeout(6000);
  await shot(page, `${outDir}/desktop_attract.png`);
  // Any input: straight back to the title.
  const before = Date.now();
  await page.keyboard.press('KeyK');
  const m3 = await waitMode(page, ['title'], 20000);
  report('a key in attract → title', m3 === 'title', `mode=${m3} after ${((Date.now() - before) / 1000).toFixed(1)} s`);
  await page.waitForTimeout(2500);
  await shot(page, `${outDir}/desktop_back_to_title.png`);
  report('desktop: no console errors', errors.length === 0, errors.slice(0, 5).join(' | '));
  // Persistence (localStorage): the first run saved its settings; a save put there survives a
  // reload and the app finds both (it lists them in data-store).
  const keys = await page.evaluate(() => Object.keys(localStorage));
  report('settings saved to localStorage', keys.some((k) => k.endsWith('.settings')), `keys=${keys.join(',')}`);
  const prefix = (keys.find((k) => k.endsWith('.settings')) || 'blacktap.settings').replace(/\.settings$/, '');
  await page.evaluate((p) => localStorage.setItem(`${p}.progress`, JSON.stringify({ version: 1, rounds_done: 2, best_round: 3, continue_scene: 'blacktap/round/3' })), prefix);
  await page.reload();
  const m4 = await waitMode(page, ['title'], 180000);
  const found = await page.evaluate(() => document.body.dataset.store || '');
  report('after a reload the app finds settings and progress', m4 === 'title' && found.includes('settings') && found.includes('progress'), `data-store=${found}`);
  await page.close();
}

const touchOnly = process.argv.includes('--touch-only');
// ---- phones (isMobile, hasTouch): boot into attract; the ☰ button opens the phone menu; a tap
// on the game goes to the title ("Tap to start") and a tap there opens the menu, where touch play
// starts. Landscape (844x390) and portrait (390x844).
for (const [name, viewport] of touchOnly ? [] : [['phone', { width: 844, height: 390 }], ['portrait', { width: 390, height: 844 }]]) {
  const ctx = await browser.newContext({ viewport, isMobile: true, hasTouch: true, deviceScaleFactor: 1 });
  const page = await ctx.newPage();
  page.setDefaultNavigationTimeout(180000);
  const errors = watchConsole(page, name);
  await page.goto(url);
  const m1 = await waitMode(page, ['attract'], 180000);
  report(`${name} boots into attract`, m1 === 'attract', `mode=${m1}`);
  await page.waitForTimeout(6000);
  await shot(page, `${outDir}/${name}_attract.png`);
  const cdp = await ctx.newCDPSession(page);
  const tap = async (x, y) => {
    await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x, y }] });
    await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  };
  if (name === 'phone') {
    // The ☰ button: the app publishes its centre (CSS px) in data-menu-x/y.
    const pos = await page.evaluate(() => [Number(document.body.dataset.menuX || 0), Number(document.body.dataset.menuY || 0)]);
    const [mx, my] = pos[0] > 0 ? pos : [viewport.width - 34, 34];
    await tap(mx, my);
    const m2 = await waitMode(page, ['mobile_menu'], 20000);
    report('tap ☰ → the phone menu', m2 === 'mobile_menu', `mode=${m2} (tapped ${mx},${my})`);
    await page.waitForTimeout(3000);
    await shot(page, `${outDir}/phone_menu.png`);
  } else {
    // A tap on the game: the title, then the menu.
    await tap(viewport.width / 2, viewport.height * 0.6);
    const m2 = await waitMode(page, ['title'], 30000);
    report('portrait: a tap on the game → the title', m2 === 'title', `mode=${m2}`);
    // At once: a screenshot takes longer than the title's 10 s idle here (a software GPU).
    await tap(viewport.width / 2, viewport.height * 0.6);
    const m3 = await waitMode(page, ['menu'], 30000);
    report('portrait: a tap on the title → the menu', m3 === 'menu', `mode=${m3}`);
    await shot(page, `${outDir}/portrait_menu.png`);
  }
  report(`${name}: no console errors`, errors.length === 0, errors.slice(0, 5).join(' | '));
  await ctx.close();
}

// ---- touch play in a game, on phones in both orientations, through the browser's own touch
// events: New Game; two fingers at once (a thumb on the stick, one turning the view): the touch
// controls show and the stick moves; a tap on their pause button pauses; a flick in the pause
// menu goes back to the game. The app publishes data-touch: "on PX,PY SX,SY" (the pause button's
// centre in CSS px, the stick in hundredths) or "off".
for (const [name, viewport] of [['touch landscape', { width: 844, height: 390 }], ['touch portrait', { width: 390, height: 844 }]]) {
  const ctx = await browser.newContext({ viewport, isMobile: true, hasTouch: true, deviceScaleFactor: 1 });
  const page = await ctx.newPage();
  page.setDefaultNavigationTimeout(180000);
  const errors = watchConsole(page, name);
  await page.goto(url);
  await waitMode(page, ['attract'], 180000);
  const cdp = await ctx.newCDPSession(page);
  const touch = (type, points) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: points });
  const tap = async (x, y) => {
    await touch('touchStart', [{ x, y, id: 1 }]);
    await touch('touchEnd', []);
  };
  const { width: w, height: h } = viewport;
  await tap(w / 2, h * 0.6);
  await waitMode(page, ['title'], 30000);
  await tap(w / 2, h * 0.6);
  await waitMode(page, ['menu'], 30000);
  // New Game (the first item of a fresh profile's menu).
  await page.keyboard.press('Enter');
  const m1 = await waitMode(page, ['play'], 300000);
  report(`${name}: New Game → play`, m1 === 'play', `mode=${m1}`);
  const touchState = () => page.evaluate(() => document.body.dataset.touch || '');
  const waitTouch = async (ok, ms) => {
    const t1 = Date.now();
    let s = '';
    while (Date.now() - t1 < ms) {
      s = await touchState();
      if (ok(s)) return s;
      await page.waitForTimeout(500);
    }
    return s;
  };
  // Two fingers: the stick (left, low) and a look drag (right, high), moved together.
  const stick = { x: w * 0.18, y: h * 0.78 };
  const look = { x: w * 0.75, y: h * 0.3 };
  await touch('touchStart', [{ ...stick, id: 1 }, { ...look, id: 2 }]);
  await touch('touchMove', [{ x: stick.x + 45, y: stick.y, id: 1 }, { x: look.x + 30, y: look.y, id: 2 }]);
  const s1 = await waitTouch((s) => /^on \d+,\d+ [1-9]\d*,/.test(s), 120000);
  report(`${name}: two fingers → the touch controls show and the stick moves`, /^on \d+,\d+ [1-9]\d*,/.test(s1), `data-touch=${s1}`);
  await touch('touchEnd', []);
  // The touch controls' pause button.
  const m = /^on (\d+),(\d+)/.exec(s1);
  if (m) await tap(Number(m[1]), Number(m[2]));
  const m2 = await waitMode(page, ['paused'], 60000);
  report(`${name}: the pause button → paused`, m2 === 'paused', `mode=${m2} (tapped ${m ? m[1] + ',' + m[2] : 'nothing'})`);
  // A flick in the pause menu: back to the game.
  await touch('touchStart', [{ x: w * 0.3, y: h * 0.5, id: 3 }]);
  await touch('touchMove', [{ x: w * 0.3 + 120, y: h * 0.5, id: 3 }]);
  await touch('touchMove', [{ x: w * 0.3 + 240, y: h * 0.5, id: 3 }]);
  await touch('touchEnd', []);
  const m3 = await waitMode(page, ['play'], 60000);
  report(`${name}: a flick in the pause menu → the game`, m3 === 'play', `mode=${m3}`);
  await shot(page, `${outDir}/${name.replace(' ', '_')}.png`);
  report(`${name}: no console errors`, errors.length === 0, errors.slice(0, 5).join(' | '));
  await ctx.close();
}

await browser.close();
fs.writeFileSync(`${outDir}/results.json`, JSON.stringify({ file, results }, null, 2));
console.log(failed ? 'browser_check: FAILED' : 'browser_check: all passed');
process.exit(failed ? 1 : 0);
