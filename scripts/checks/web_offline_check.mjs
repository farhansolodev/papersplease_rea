// Milestone 0, 1a, 1b, 2, 3a, 3b, 3c, 4a and 4b check: drives a real browser (headless Edge or
// Chrome, with a throwaway profile in build/) against the local server and
// reports (every page opens on the start screen; the check clicks its button
// with a real mouse click, as a player would):
//   1. the picture's size and place on the canvas, from the canvas pixels,
//      at a whole-number zoom and with the start screen's "fill the window";
//   2. exact pixel values of the test card (grey 128, ramp step, red);
//   3. whether the service worker installed, and what it stored;
//   4. the font pages (milestone 1a): the whole canvas compared byte for byte
//      with the Python reference's page, for several pages, and the arrow
//      keys changing the page (needs extracted/previews/m1, made by
//      scripts/reference/fontpage.py; skipped without it);
//   4a. the title screen (milestone 1b, alive since 3a): it differs from the
//      Python reference's still while rising; after a key skips the rise the
//      whole canvas is byte for byte the reference's; the mouse over STORY
//      draws the hand cursor, a press shows STORY pressed and plays
//      button-down, the release plays button-up; all with the frame counter
//      (?fps) shown over the page (needs extracted/previews/m1b,
//      made by scripts/reference/titlescreen.py; skipped without it);
//   4b. that F5, F12, Ctrl+R and the right-click menu are not blocked
//      (defaultPrevented stays false on events sent to the canvas);
//   4c. sound (milestone 2): on the title, Theme plays, is downloaded once by
//      the service worker and is then in Cache Storage; the sound test page
//      gets all 108 effects, three of them compared sample for sample with
//      extracted/audio (skipped without it); a looping effect plays and
//      stops; a volume key gives the setting squared as the gain;
//   4d. screen changes (milestone 3b): the title's settings button fades to
//      black and opens the settings screen, compared with the Python
//      reference (extracted/previews/m3b, made by
//      scripts/reference/settingsscreen.py; skipped without it), Theme
//      playing on; Music minus kept in the page's storage and heard; the
//      Fullscreen box following the window; Escape back to the title; the
//      volume kept after a reload;
//   4e. the intro pages (milestone 3c, ?page=intro): page 1 types on and
//      comes to rest, identical to the Python reference
//      (extracted/previews/m3c, made by scripts/reference/introscreen.py;
//      skipped without it); NEXT starts each next page and a press hurries
//      it, each page at rest identical to the reference but for the cursor;
//      the last NEXT fades to the title at rest, Theme playing on;
//   4f. the start of day 1 (milestone 4a, ?page=day): the opening card with
//      the whole date, identical to the Python reference
//      (extracted/previews/m4f since milestone 4f, made by
//      scripts/reference/boothscreen.py; skipped without it); then the booth
//      uncovered, identical to the reference but for the blinking booth
//      button; booth-intro started;
//   4g. the shutter and the pause (milestone 4b, on the same day page):
//      Escape shows the pause screen, identical to the Python reference
//      (pause_a, made by scripts/reference/pausescreen.py) and plays
//      button-drop; MAIN MENU opens the confirm box (pause_b, but for the
//      cursor); Escape presses CANCEL (pause_a again); Escape presses RESUME
//      (the booth again, hover-up); a click on the shutter switch opens the
//      shutter (shutter_open, but for the cursor and the blinking button),
//      with shutter-rise;
//   4h. the rulebook (milestone 4c, on the same day page): the switch closes
//      the shutter (booth_normal); the rulebook pressed at its dock and
//      dragged onto the desk opens there, and once let go it lies still
//      (rulebook_open, but for the cursor and the blinking button); pressed
//      on its page and dragged back over the counter it closes, and once
//      let go it goes back to its dock (booth_normal again);
//      paper-dragstart and paper-dragstop started;
//   4i. the rulebook's pages (milestone 4d, on the same day page): opened on
//      the desk again, "Basic Rules" clicked, then the next corner (the
//      map), "Kolechia" on the map, the bookmark (the contents again): each
//      page identical to the reference but for the cursor and the blinking
//      button; paper-turnpage started;
//   4j. the bulletin (milestone 4e, on the same day page): "Booth Info"
//      clicked in the rulebook, then the bulletin's corner, which shows
//      under it: the bulletin comes to the top and turns; on to its news
//      page (the third headline is the master seed's, given in the
//      address), one page back; the rulebook's corner beside it: the
//      rulebook on top again; each identical to the reference but for the
//      cursor and the blinking button;
//   4k. the stamp bar (milestone 4f, on the same day page): the bulletin and
//      the transcript put where the reference has them, the bar's edge
//      clicked (bar_open), a stamp pressed (the sounds stamp-down and
//      stamp-up; the page draws too seldom here to catch it down), the bar
//      clicked again (bar_closed);
//   5. whether the page still starts with the network switched off, showing
//      the same font page, and the title's Theme plays from the cache.
//
//   node scripts/checks/web_offline_check.mjs [port] [part]     (server running)
//
// `part` is `day` (only 4f to 4k, the day page) or `rest` (everything else);
// without it, everything. The two parts use browsers of their own, so they
// can run at the same time, which takes about half as long.
//
// Nothing is changed outside build/_browser_profile (_day, _rest), which is
// deleted.

import { spawn, spawnSync } from 'node:child_process';
import { existsSync, rmSync, mkdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const PORT = process.argv[2] || '8080';
const URL = `http://localhost:${PORT}/`;
const PART = process.argv[3] || 'all';
if (!['all', 'day', 'rest'].includes(PART)) { console.error('the part is day or rest'); process.exit(1); }
const DEBUG_PORT = { all: 9333, day: 9334, rest: 9335 }[PART];
const REFERENCE = path.join(ROOT, 'extracted', 'previews', 'm1');
const TITLE_REFERENCE = path.join(ROOT, 'extracted', 'previews', 'm1b', 'title.rgba');
const SETTINGS_REFERENCE = path.join(ROOT, 'extracted', 'previews', 'm3b', 'settings_a.rgba');
const INTRO_REFERENCE = path.join(ROOT, 'extracted', 'previews', 'm3c');
const DAY_REFERENCE = path.join(ROOT, 'extracted', 'previews', 'm4f');
const PAUSE_REFERENCE = path.join(ROOT, 'extracted', 'previews', 'm4b');
const AUDIO = path.join(ROOT, 'extracted', 'audio');
const PROFILE_NAME = `_browser_profile_${PART}`;
const PROFILE = path.join(ROOT, 'build', PROFILE_NAME);
const BROWSERS = [
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
];
const exe = BROWSERS.find(existsSync);
if (!exe) { console.error('no Edge or Chrome found'); process.exit(1); }

// Stop the whole check if something hangs (10 minutes since 4b: the whole
// run took about 5 with step 1i, which the earlier 5-minute limit cut off).
setTimeout(() => { console.log('   RESULT: FAILED - hung for 10 minutes'); stopProfileBrowsers(); process.exit(2); }, 600000).unref?.();
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Stops every browser process that uses the throwaway profile (the
// browser starts helper processes that outlive it and lock the folder).
function stopProfileBrowsers() {
  spawnSync('powershell', ['-NoProfile', '-Command',
    `Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -like '*${PROFILE_NAME}*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }`]);
}
stopProfileBrowsers();
rmSync(PROFILE, { recursive: true, force: true, maxRetries: 10, retryDelay: 500 });
mkdirSync(PROFILE, { recursive: true });

const browser = spawn(exe, [
  '--headless=new', `--remote-debugging-port=${DEBUG_PORT}`, `--user-data-dir=${PROFILE}`,
  '--no-first-run', '--no-default-browser-check', '--window-size=1400,900',
  '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist',
  'about:blank',
], { stdio: 'ignore' });

async function connect() {
  for (let i = 0; i < 50; i++) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${DEBUG_PORT}/json`)).json();
      const page = list.find((t) => t.type === 'page');
      if (page) return page.webSocketDebuggerUrl;
    } catch { /* not up yet */ }
    await sleep(200);
  }
  throw new Error('browser did not start');
}

let id = 0;
const waiting = new Map();
let ws;
function send(method, params = {}) {
  return new Promise((resolve, reject) => {
    const n = ++id;
    waiting.set(n, { resolve, reject });
    ws.send(JSON.stringify({ id: n, method, params }));
  });
}
async function evaluate(expression, ms = 8000) {
  const r = await Promise.race([
    send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }),
    sleep(ms).then(() => { throw new Error(`page did not answer in ${ms / 1000} s`); }),
  ]);
  if (r.exceptionDetails) throw new Error(JSON.stringify(r.exceptionDetails));
  return r.result.value;
}

// Runs in the page: waits for the canvas, then reads pixels from the
// graphics context right after a frame (the only moment they are valid).
const PIXELS = `(async () => {
  const c = document.getElementById('game');
  const gl = c.getContext('webgl2');
  const frame = () => new Promise((r) => requestAnimationFrame(() => r()));
  await frame(); await frame();
  const px = (x, y) => { const b = new Uint8Array(4); gl.readPixels(x, c.height - 1 - y, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, b); return Array.from(b); };
  const W = c.width, H = c.height, cx = (W >> 1) + 1, cy = (H >> 1) + 1;
  let top = -1, bot = -1, left = -1, right = -1;
  for (let y = 0; y < H; y++) if (px(cx, y)[0] > 200) { if (top < 0) top = y; bot = y; }
  for (let x = 0; x < W; x++) if (px(x, cy)[0] > 200) { if (left < 0) left = x; right = x; }
  const zoom = (right - left + 1) / 570;
  const at = (gx, gy) => px(left + Math.round(gx * zoom), top + Math.round(gy * zoom));
  return { dpr: devicePixelRatio, canvas: [W, H], left, top, width: right - left + 1, height: bot - top + 1, zoom,
           grey128: at(30, 100), ramp7: at(20 + 24 * 7 + 5, 55), red: at(30, 75), build: window.ppBuild };
})()`;

// The whole canvas as 570 x 320 x 4 bytes (rows top to bottom), base64.
const READ = `(async () => {
  const c = document.getElementById('game');
  const gl = c.getContext('webgl2');
  const frame = () => new Promise((r) => requestAnimationFrame(() => r()));
  await frame(); await frame();
  const W = c.width, H = c.height;
  const raw = new Uint8Array(W * H * 4);
  gl.readPixels(0, 0, W, H, gl.RGBA, gl.UNSIGNED_BYTE, raw);
  const out = new Uint8Array(W * H * 4);
  for (let y = 0; y < H; y++) out.set(raw.subarray((H - 1 - y) * W * 4, (H - y) * W * 4), y * W * 4);
  let s = '';
  for (let i = 0; i < out.length; i += 32768) s += String.fromCharCode.apply(null, out.subarray(i, i + 32768));
  return { W, H, data: btoa(s) };
})()`;

// Waits until the canvas (at 570 x 320) equals the reference's page n.
async function expectPage(n, what) {
  await expectPicture(path.join(REFERENCE, `page_${String(n).padStart(3, '0')}.rgba`), `page ${n}`, what);
}

// Waits until the canvas (at 570 x 320) equals a reference picture.
async function expectPicture(file, name, what) {
  const want = readFileSync(file);
  let last = 'nothing read';
  for (let i = 0; i < 60; i++) {
    const r = await evaluate(READ, 40000);
    if (r.W === 570 && r.H === 320) {
      const got = Buffer.from(r.data, 'base64');
      const differ = got.reduce((k, b, j) => k + (b !== want[j] ? 1 : 0), 0);
      if (differ === 0) { console.log(`   ${name}: identical to the reference (${what})`); return; }
      last = `${differ} bytes differ`;
    } else last = `canvas is ${r.W} x ${r.H}, not 570 x 320`;
    await sleep(500);
  }
  throw new Error(`${name} (${what}): ${last}`);
}

async function key(code, keyCode, name = code) {
  for (const type of ['rawKeyDown', 'keyUp']) {
    await send('Input.dispatchKeyEvent', { type, key: name, code, windowsVirtualKeyCode: keyCode, nativeVirtualKeyCode: keyCode });
  }
}

const WORKER = `(async () => {
  const regs = await navigator.serviceWorker.getRegistrations();
  const out = { registrations: regs.length, active: regs.some((r) => r.active), controlled: !!navigator.serviceWorker.controller, caches: {} };
  for (const k of await caches.keys()) {
    out.caches[k] = (await (await caches.open(k)).keys()).map((r) => new URL(r.url).pathname);
  }
  return out;
})()`;

// Waits for the start screen's button, clicks it with the mouse (a real
// click, which is what lets the page play sound), then waits for the game.
async function start(what) {
  // The start screen is hidden once a page has started, so this waits for
  // the new page rather than the one being left.
  await waitFor(`(() => { const b = document.getElementById('go');
    return !!b && !b.disabled && !document.getElementById('start').hidden; })()`, 'the start button: ' + what);
  const r = await evaluate(`(() => { const b = document.getElementById('go').getBoundingClientRect(); return [b.x + b.width / 2, b.y + b.height / 2]; })()`);
  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', { type, x: r[0], y: r[1], button: 'left', clickCount: 1 });
  }
  await waitFor('!!window.ppBuild', what);
}

// The title's song: its position in seconds, or null while it is not playing.
const THEME_AT = `(() => { const p = window.ppAudio; if (!p) return null;
  for (const [id, s] of p.playing) if (s.filename === 'Theme.ogg') return p.position(id); return null; })()`;

// Waits until Theme has played for more than a second.
async function expectTheme(what) {
  await waitFor(`(${THEME_AT}) > 1`, 'Theme to play: ' + what, 30000);
  console.log(`   Theme plays (${what}), at ${(await evaluate(THEME_AT)).toFixed(2)} s`);
}

// A WAV file's samples as the browser holds them (sample / 32768), per channel.
function wavChannels(file) {
  const b = readFileSync(file);
  const channels = b.readUInt16LE(22);
  const frames = (b.length - 44) / 2 / channels;
  const out = Array.from({ length: channels }, () => new Float32Array(frames));
  for (let i = 0; i < frames; i++) {
    for (let c = 0; c < channels; c++) out[c][i] = b.readInt16LE(44 + 2 * (i * channels + c)) / 32768;
  }
  return out;
}

// The bytes of the canvas (at 570 x 320) that differ from a reference
// picture, counted from row `fromRow` down, and the box around them.
async function differences(want, fromRow = 0) {
  const r = await evaluate(READ, 40000);
  if (r.W !== 570 || r.H !== 320) throw new Error(`canvas is ${r.W} x ${r.H}, not 570 x 320`);
  const got = Buffer.from(r.data, 'base64');
  let n = 0;
  const box = [570, 320, -1, -1];
  for (let j = fromRow * 570 * 4; j < got.length; j++) {
    if (got[j] === want[j]) continue;
    n++;
    const p = j >> 2, x = p % 570, y = Math.floor(p / 570);
    box[0] = Math.min(box[0], x); box[1] = Math.min(box[1], y);
    box[2] = Math.max(box[2], x); box[3] = Math.max(box[3], y);
  }
  return { n, box };
}

const within = (box, r) => box[0] >= r[0] && box[1] >= r[1] && box[2] < r[0] + r[2] && box[3] < r[1] + r[3];

// Milestone 3a on the title (docs/milestone-3.md): the title rises, a key
// skips the rise, then the screen at rest is the 1b still; the game's own
// cursor; a button's pressed look and its two sounds. The logo bobs with the
// music, so the cursor and button checks look only below row 230 (the
// buttons are at 236 and below).
async function titleAlive() {
  const want = readFileSync(TITLE_REFERENCE);
  await evaluate(`(() => { window.ppStarts = []; const p = window.ppAudio, s = p.start.bind(p);
    p.start = (...a) => { window.ppStarts.push(a[2]); return s(...a); }; return 1; })()`);
  await waitFor(`(${THEME_AT}) > 0.5`, 'Theme to start', 30000);
  const rising = await differences(want);
  console.log(`   rising: ${rising.n} bytes differ from the title at rest, Theme at ${(await evaluate(THEME_AT)).toFixed(2)} s`);
  if (rising.n === 0) throw new Error('the title is not rising');
  // A key skips the rise; the logo is up 40% of each bar (about 1 s), so the
  // still shows within a few seconds, long before the rise would end (23.6 s).
  await key('Space', 32, ' ');
  const t0 = Date.now();
  for (;;) {
    if ((await differences(want)).n === 0) break;
    if (Date.now() - t0 > 8000) throw new Error('the key did not skip the rise (no still within 8 s)');
    await sleep(100);
  }
  console.log(`   a key skipped the rise: identical to the reference ${((Date.now() - t0) / 1000).toFixed(1)} s later, Theme at ${(await evaluate(THEME_AT)).toFixed(2)} s`);

  // STORY: 129 x 19 at (220, 236). The hand's picture sits at (-6, -2).
  const story = [220, 236, 129, 19];
  const [mx, my] = [284, 245];
  const hand = [mx - 6, my - 2, 19, 26];
  const mouse = (type) => send('Input.dispatchMouseEvent', { type, x: mx, y: my, button: 'left', clickCount: 1 });
  const settle = async (test, what) => {
    for (let i = 0; i < 40; i++) { const d = await differences(want, 230); if (test(d)) return d; await sleep(100); }
    throw new Error(what);
  };
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: mx, y: my });
  const over = await settle((d) => d.n > 0 && within(d.box, hand), 'no hand cursor over STORY');
  console.log(`   the hand cursor over STORY: ${over.n} bytes differ, all inside the hand's picture`, JSON.stringify(over.box));
  await mouse('mousePressed');
  const pressed = await settle((d) => d.n > over.n * 2 && d.box[0] <= story[0] + 2 && d.box[2] >= story[0] + story[2] - 3,
    'STORY does not show pressed');
  const union = [story[0], story[1], story[2], hand[1] + hand[3] - story[1]];
  if (!within(pressed.box, union)) throw new Error('pressing changed pixels outside STORY and the cursor');
  console.log(`   STORY pressed: ${pressed.n} bytes differ, inside the button and the cursor`, JSON.stringify(pressed.box));
  await mouse('mouseReleased');
  await settle((d) => d.n === over.n && within(d.box, hand), 'STORY does not come back up after the click');
  await waitFor(`window.ppStarts.includes('button-up.wav')`, 'the click sound', 5000);
  const starts = await evaluate('window.ppStarts');
  console.log('   sounds started:', JSON.stringify(starts));
  const down = starts.indexOf('button-down.wav'), up = starts.indexOf('button-up.wav');
  if (down < 0 || up < down) throw new Error('button-down then button-up were not played');
}

// Milestone 3b (docs/milestone-3.md): from the title at rest, the settings
// button fades to black and opens the settings screen (identical to the
// Python reference but for the cursor) with Theme playing on; Music minus
// sets the setting to 0.9 (kept in the page's storage, music gain 0.81); the
// Fullscreen box follows what the browser allows; Escape presses DONE and
// fades back to a title that does not rise; after a reload the volume is
// still 0.9. The mouse is moved with real mouse events.
async function settingsScreen() {
  const wantSettings = readFileSync(SETTINGS_REFERENCE);
  const wantTitle = readFileSync(TITLE_REFERENCE);
  const THEME_ID = `(() => { for (const [id, s] of window.ppAudio.playing) if (s.filename === 'Theme.ogg') return id; return null; })()`;
  const themeBefore = await evaluate(THEME_ID);
  const click = async (x, y) => {
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y });
    await sleep(100);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 });
      await sleep(100);
    }
  };
  // The arrow's picture (19 x 26) sits at (-1, -1) from the mouse.
  const arrowAt = (x, y) => [x - 1, y - 1, 19, 26];
  // A hidden headless page is drawn about once a second and each drawing
  // runs at most 0.1 s of game time, so the game's 1.2 s screen change can
  // take 15 s or more here: the waits are long.
  const settleOn = async (want, cursor, what, ms = 40000) => {
    const t0 = Date.now();
    for (;;) {
      const d = await differences(want);
      if (d.n === 0 || within(d.box, cursor)) return { d, s: (Date.now() - t0) / 1000 };
      if (Date.now() - t0 > ms) throw new Error(`${what} (last: ${d.n} bytes differ in ${JSON.stringify(d.box)})`);
      await sleep(100);
    }
  };

  // The settings button, bottom left: 29 x 29 at (10, 281).
  await click(24, 295);
  const t0 = Date.now();
  for (;;) {
    const r = await evaluate(READ, 40000);
    const got = Buffer.from(r.data, 'base64');
    let lit = 0;
    for (let j = 0; j < 270 * 570 * 4; j += 4) if (got[j] || got[j + 1] || got[j + 2]) lit++;
    if (lit === 0) break;
    if (Date.now() - t0 > 15000) throw new Error('no black screen within 15 s of the click');
  }
  console.log(`   the settings button: the screen is black ${((Date.now() - t0) / 1000).toFixed(2)} s after the click`);
  const opened = await settleOn(wantSettings, arrowAt(24, 295), 'the settings screen did not appear');
  console.log(`   the settings screen: identical to the reference but for the cursor, ${opened.s.toFixed(1)} s after the black screen`);
  const themeAfter = await evaluate(THEME_ID);
  console.log(`   Theme plays on: play id ${themeBefore} before, ${themeAfter} after, at ${(await evaluate(THEME_AT)).toFixed(2)} s`);
  if (themeAfter !== themeBefore) throw new Error('Theme was started again');

  // Music minus: 15 x 15 at (358, 198).
  await click(365, 205);
  await waitFor(`JSON.parse(localStorage.getItem('pp.settings') || '{}').musicVolume === 0.9`, 'music 0.9 kept by the page', 5000);
  await waitFor('Math.abs(window.ppAudio.groupVolume[1] - 0.81) < 1e-6', 'the music gain 0.81', 5000);
  console.log('   Music minus: kept as', JSON.stringify(JSON.parse(await evaluate(`localStorage.getItem('pp.settings')`))),
    '; music gain', await evaluate('window.ppAudio.groupVolume[1]'));

  // The Fullscreen box at (358, 122): whatever the browser does, the box and
  // the kept setting end up agreeing with the window.
  for (const turn of ['on', 'off']) {
    await click(365, 129);
    await sleep(4000);
    const fs = await evaluate(`({ window: !!document.fullscreenElement, kept: JSON.parse(localStorage.getItem('pp.settings')).fullscreen })`);
    console.log(`   the Fullscreen box clicked (${turn}): window full screen ${fs.window}, kept ${fs.kept}`);
    if (fs.window !== fs.kept) throw new Error('the Fullscreen setting does not follow the window');
    if (!fs.window) break;
  }

  // Escape presses DONE: back to a title at rest (no rise) within seconds.
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 500, y: 200 });
  await key('Escape', 27, 'Escape');
  const back = await settleOn(wantTitle, arrowAt(500, 200), 'no title at rest after Escape');
  console.log(`   Escape: the title at rest, ${back.s.toFixed(1)} s later (a second title does not rise)`);

  // Kept after a reload.
  await send('Page.reload');
  await start('the title after a reload');
  await waitFor('Math.abs(window.ppAudio.groupVolume[1] - 0.81) < 1e-6', 'the music gain 0.81 after a reload', 10000);
  console.log('   after a reload: music setting', await evaluate('window.ppConfig.settings.musicVolume'), ', music gain', await evaluate('window.ppAudio.groupVolume[1]'));
  await evaluate(`localStorage.removeItem('pp.settings'), 1`);
}

// Milestone 3c (docs/milestone-3.md): ?page=intro. Page 1 comes to rest by
// itself (no mouse yet, so no cursor: the whole canvas must equal the
// reference); then for each page NEXT is clicked, the new page starts (the
// canvas changes), a press on NEXT's spot hurries it, and the page at rest
// equals the reference but for the cursor. The last NEXT fades to the
// title at rest; Theme plays on (the same play id) throughout.
async function introPages() {
  const THEME_ID = `(() => { for (const [id, s] of window.ppAudio.playing) if (s.filename === 'Theme.ogg') return id; return null; })()`;
  const [nx, ny] = [285, 299];                       // inside NEXT, 129 x 19 at (220, 290)
  const cursor = [nx - 7, ny - 3, 21, 28];           // the arrow (-1, -1) or the hand (-6, -2), 19 x 26
  const press = async (type) => { await send('Input.dispatchMouseEvent', { type, x: nx, y: ny, button: 'left', clickCount: 1 }); await sleep(300); };
  const click = async () => { await press('mousePressed'); await press('mouseReleased'); };
  const rest = async (name, ms = 60000) => {
    const want = readFileSync(path.join(INTRO_REFERENCE, name + '.rgba'));
    const t0 = Date.now();
    for (;;) {
      const d = await differences(want);
      if (d.n === 0 || within(d.box, cursor)) return { d, s: (Date.now() - t0) / 1000 };
      if (Date.now() - t0 > ms) throw new Error(`${name}: not reached (last: ${d.n} bytes differ in ${JSON.stringify(d.box)})`);
      await sleep(200);
    }
  };
  const changed = async (name, ms = 30000) => {
    const want = readFileSync(path.join(INTRO_REFERENCE, name + '.rgba'));
    const t0 = Date.now();
    for (;;) {
      const d = await differences(want);
      if (d.n > 0 && !within(d.box, cursor)) return;
      if (Date.now() - t0 > ms) throw new Error(`NEXT on ${name} did not start the next page`);
      await sleep(200);
    }
  };

  await send('Page.navigate', { url: URL + '?page=intro' });
  await start('the intro to start');
  await waitFor(`(${THEME_AT}) > 0`, 'Theme to start', 30000);
  const theme = await evaluate(THEME_ID);
  const first = await rest('page1_rest');
  if (first.d.n !== 0) throw new Error('page 1 differs from the reference with no cursor shown');
  console.log(`   page 1 typed on and came to rest: identical to the reference (${first.s.toFixed(1)} s)`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: nx, y: ny });
  const pages = ['page1_rest', 'page2_rest', 'page3_hurried', 'page4_rest', 'page5_rest'];
  for (let i = 1; i < pages.length; i++) {
    await click();
    await changed(pages[i - 1]);
    await press('mousePressed');                      // hurries the page; NEXT, shown at once, must not click
    await press('mouseReleased');
    const r = await rest(pages[i]);
    console.log(`   NEXT, then a press: page ${i + 1} at rest, identical to the reference but for the cursor (${r.s.toFixed(1)} s)`);
  }
  await click();
  const title = readFileSync(TITLE_REFERENCE);
  const t0 = Date.now();
  for (;;) {
    const d = await differences(title);
    if (d.n === 0 || within(d.box, cursor)) break;
    if (Date.now() - t0 > 60000) throw new Error(`no title at rest after the last NEXT (last: ${d.n} bytes differ in ${JSON.stringify(d.box)})`);
    await sleep(200);
  }
  console.log(`   the last NEXT: the title at rest ${((Date.now() - t0) / 1000).toFixed(1)} s later (it does not rise)`);
  const after = await evaluate(THEME_ID);
  console.log(`   Theme plays on: play id ${theme} on the intro, ${after} on the title`);
  if (after !== theme) throw new Error('Theme was started again');
}

// Milestone 4a on ?page=day (docs/milestone-4.md): the card with the date
// typed whole, then, once the card has fallen, the booth. The booth button
// blinks every 0.375 s, faster than the canvas can be read reliably, so the
// booth is compared outside the button's 56 x 38 at (146, 65). No mouse
// moves, so no cursor is drawn.
async function dayStart() {
  const wait = async (name, allow, ms = 60000) => {
    const want = readFileSync(path.join(DAY_REFERENCE, name + '.rgba'));
    const t0 = Date.now();
    for (;;) {
      let d;
      try { d = await differences(want); } catch (e) { d = { n: -1, box: e.message }; }   // the canvas still resizing
      if (d.n === 0 || (d.n > 0 && allow && within(d.box, allow))) return { d, s: (Date.now() - t0) / 1000 };
      if (Date.now() - t0 > ms) throw new Error(`${name}: not reached (last: ${d.n} bytes differ in ${JSON.stringify(d.box)})`);
      await sleep(200);
    }
  };
  await send('Page.navigate', { url: URL + '?page=day&seed=12345' });   // boothscreen.py's MASTER
  await start('day 1 to start');
  await evaluate(`(() => { window.ppStarts = []; const p = window.ppAudio, s = p.start.bind(p);
    p.start = (...a) => { window.ppStarts.push(a[2]); return s(...a); }; return 1; })()`);
  const card = await wait('card_full', null);
  console.log(`   the opening card with the whole date: identical to the reference (${card.s.toFixed(1)} s)`);
  const booth = await wait('booth_normal', [146, 65, 56, 38]);
  console.log(`   the booth uncovered: identical to the reference outside the booth button (${booth.d.n} bytes differ there; ${booth.s.toFixed(1)} s later)`);
  const starts = await evaluate('window.ppStarts');
  console.log('   sounds started after the start:', JSON.stringify([...new Set(starts.map((f) => f.replace(/[0-9]*\.(wav|ogg)$/, '')))]));
  if (!starts.some((f) => f.startsWith('booth-intro'))) throw new Error('booth-intro did not play');
}

// Milestone 4b on the day page that dayStart left (docs/milestone-4.md, 4b).
async function shutterAndPause() {
  const BUTTON = [146, 65, 56, 38];          // the border's blinking booth button
  const wait = async (name, allow, ms = 60000) => {
    const want = readFileSync(path.join(name.startsWith('pause_') ? PAUSE_REFERENCE : DAY_REFERENCE, name + '.rgba'));
    const t0 = Date.now();
    for (;;) {
      let d;
      try { d = await differences(want); } catch (e) { d = { n: -1, box: e.message }; }
      if (d.n === 0 || (d.n > 0 && allow && allow.some((r) => within(d.box, r)))) return { d, s: (Date.now() - t0) / 1000 };
      if (Date.now() - t0 > ms) throw new Error(`${name}: not reached (last: ${d.n} bytes differ in ${JSON.stringify(d.box)})`);
      await sleep(200);
    }
  };
  // Where a game pixel is on the page (the canvas fills the 570 x 320 view).
  const at = async (x, y) => evaluate(`(() => { const r = document.querySelector('canvas').getBoundingClientRect();
    return [r.x + (${x} + 0.5) * r.width / 570, r.y + (${y} + 0.5) * r.height / 320]; })()`);
  const click = async (x, y) => {
    const [px, py] = await at(x, y);
    await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: px, y: py });
    await sleep(300);
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', { type, x: px, y: py, button: 'left', clickCount: 1 });
      await sleep(1500);   // a hidden headless page draws about once a second
    }
  };
  const started = async () => [...new Set((await evaluate('window.ppStarts')).map((f) => f.replace(/[0-9]*\.(wav|ogg)$/, '')))];
  // The arrow (19 x 26) sits at (-1, -1) from the mouse; the hand further left.
  const cursorAt = (x, y) => [x - 10, y - 4, 32, 34];
  await evaluate('(window.ppStarts = [], 1)');
  // The mouse away from everything, then Escape.
  const [ax, ay] = await at(560, 10);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: ax, y: ay });
  await key('Escape', 27);
  const paused = await wait('pause_a', [cursorAt(560, 10)]);
  console.log(`   Escape: the pause screen, identical to the reference (${paused.d.n} bytes differ, around the cursor; ${paused.s.toFixed(1)} s)`);
  if (!(await started()).includes('button-drop')) throw new Error('button-drop did not play');
  await click(284, 279);
  const confirm = await wait('pause_b', [cursorAt(284, 279)]);
  console.log(`   MAIN MENU: the confirm box, identical to the reference but for the cursor (${confirm.d.n} bytes differ there)`);
  await key('Escape', 27);
  const cancelled = await wait('pause_a', [cursorAt(284, 279)]);
  console.log(`   Escape: CANCEL, the pause screen again (${cancelled.d.n} bytes differ, around the cursor)`);
  await evaluate('(window.ppStarts = [], 1)');
  await key('Escape', 27);
  const resumed = await wait('booth_normal', [BUTTON, cursorAt(284, 279)]);
  console.log(`   Escape: RESUME, the booth again (${resumed.d.n} bytes differ, in the blinking button or around the cursor; ${resumed.s.toFixed(1)} s)`);
  if (!(await started()).includes('hover-up')) throw new Error('hover-up did not play');
  await click(164, 118);
  const open = await wait('shutter_open', [BUTTON, [140, 100, 60, 60]]);
  console.log(`   the shutter switch: the shutter open (${open.d.n} bytes differ, in the blinking button or around the switch and cursor)`);
  console.log('   sounds started:', JSON.stringify(await started()));
  if (!(await started()).includes('shutter-rise')) throw new Error('shutter-rise did not play');
}

// Milestone 4c on the day page that shutterAndPause left (the shutter
// open; docs/milestone-4.md, 4c). A hidden headless page draws about once
// a second, so every move is held for 1.5 s: the game then runs its frames
// with the mouse still, the drag's speed dies away, and the page lies
// exactly where the cursor put it.
async function rulebook() {
  const BUTTON = [146, 65, 56, 38];
  const wait = async (name, allow, ms = 60000) => {
    const want = readFileSync(path.join(DAY_REFERENCE, name + '.rgba'));
    const t0 = Date.now();
    for (;;) {
      let d;
      try { d = await differences(want); } catch (e) { d = { n: -1, box: e.message }; }
      if (d.n === 0 || (d.n > 0 && allow && allow.some((r) => within(d.box, r)))) return { d, s: (Date.now() - t0) / 1000 };
      if (Date.now() - t0 > ms) throw new Error(`${name}: not reached (last: ${d.n} bytes differ in ${JSON.stringify(d.box)})`);
      await sleep(200);
    }
  };
  const at = async (x, y) => evaluate(`(() => { const r = document.querySelector('canvas').getBoundingClientRect();
    return [r.x + (${x} + 0.5) * r.width / 570, r.y + (${y} + 0.5) * r.height / 320]; })()`);
  const mouse = async (type, x, y) => {
    const [px, py] = await at(x, y);
    const extra = type === 'mouseMoved' ? {} : { button: 'left', clickCount: 1 };
    await send('Input.dispatchMouseEvent', { type, x: px, y: py, ...extra });
    await sleep(1500);
  };
  const started = async () => [...new Set((await evaluate('window.ppStarts')).map((f) => f.replace(/[0-9]*\.(wav|ogg)$/, '')))];
  const cursorAt = (x, y) => [x - 10, y - 4, 32, 34];
  // Close the shutter first (the reference's rulebook moves are made with
  // it closed).
  await mouse('mouseMoved', 164, 118);
  await mouse('mousePressed', 164, 118);
  await mouse('mouseReleased', 164, 118);
  const closed = await wait('booth_normal', [BUTTON, [140, 100, 60, 60]]);
  console.log(`   the switch: the shutter closed (${closed.d.n} bytes differ, in the blinking button or around the switch and cursor)`);
  await evaluate('(window.ppStarts = [], 1)');
  // The rulebook from its dock onto the desk.
  await mouse('mouseMoved', 126, 294);
  await mouse('mousePressed', 126, 294);
  await mouse('mouseMoved', 300, 250);
  await mouse('mouseMoved', 400, 200);
  await mouse('mouseReleased', 400, 200);
  const open = await wait('rulebook_open', [BUTTON, cursorAt(400, 200)]);
  console.log(`   dragged onto the desk: the rulebook open on its contents page (${open.d.n} bytes differ, in the blinking button or around the cursor; ${open.s.toFixed(1)} s)`);
  // Back over the counter: it closes and goes home.
  await mouse('mouseMoved', 300, 240);
  await mouse('mousePressed', 300, 240);
  await mouse('mouseMoved', 200, 220);
  await mouse('mouseMoved', 90, 200);
  await mouse('mouseReleased', 90, 200);
  const home = await wait('booth_normal', [BUTTON, cursorAt(90, 200)]);
  console.log(`   dragged back over the counter: closed and back at its dock (${home.d.n} bytes differ, in the blinking button or around the cursor; ${home.s.toFixed(1)} s)`);
  const sounds = await started();
  console.log('   sounds started:', JSON.stringify(sounds));
  for (const id of ['paper-dragstart', 'paper-dragstop']) {
    if (!sounds.includes(id)) throw new Error(id + ' did not play');
  }
}

// Milestone 4d on the day page that rulebook() left (the rulebook at its
// dock on its contents page; docs/milestone-4.md, 4d).
async function rulebookPages() {
  const BUTTON = [146, 65, 56, 38];
  const at = async (x, y) => evaluate(`(() => { const r = document.querySelector('canvas').getBoundingClientRect();
    return [r.x + (${x} + 0.5) * r.width / 570, r.y + (${y} + 0.5) * r.height / 320]; })()`);
  const mouse = async (type, x, y) => {
    const [px, py] = await at(x, y);
    const extra = type === 'mouseMoved' ? {} : { button: 'left', clickCount: 1 };
    await send('Input.dispatchMouseEvent', { type, x: px, y: py, ...extra });
    await sleep(1500);
  };
  const shows = async (name, x, y, what) => {
    const want = readFileSync(path.join(DAY_REFERENCE, name + '.rgba'));
    const cursor = [x - 10, y - 4, 32, 34];
    const t0 = Date.now();
    for (;;) {
      let d;
      try { d = await differences(want); } catch (e) { d = { n: -1, box: e.message }; }
      if (d.n === 0 || (d.n > 0 && [BUTTON, cursor].some((r) => within(d.box, r)))) {
        console.log(`   ${what}: ${name}, ${d.n} bytes differ, in the blinking button or around the cursor`);
        return;
      }
      if (Date.now() - t0 > 30000) throw new Error(`${name}: not reached (last: ${d.n} bytes differ in ${JSON.stringify(d.box)})`);
      await sleep(200);
    }
  };
  await evaluate('(window.ppStarts = [], 1)');
  await mouse('mouseMoved', 126, 294);
  await mouse('mousePressed', 126, 294);
  await mouse('mouseMoved', 300, 250);
  await mouse('mouseMoved', 400, 200);
  await mouse('mouseReleased', 400, 200);
  await shows('rulebook_open', 400, 200, 'on the desk again');
  // The page lies at (277, 120); the same places as in the reference's script.
  const clicks = async (list) => {
    for (const [name, x, y, what] of list) {
      await mouse('mouseMoved', x, y);
      await mouse('mousePressed', x, y);
      await mouse('mouseReleased', x, y);
      if (name) await shows(name, x, y, what);
    }
  };
  await clicks([
    ['page_basic', 447, 166, 'Basic Rules'],
    ['page_map', 504, 270, 'the next corner'],
    ['page_kolechia', 445, 144, 'Kolechia on the map'],
    ['rulebook_open', 293, 128, 'the bookmark'],
  ]);
  const turns = (await evaluate('window.ppStarts')).filter((f) => f.startsWith('paper-turnpage')).length;
  console.log(`   paper-turnpage started ${turns} times`);
  if (turns !== 4) throw new Error('paper-turnpage did not start once a page');

  if (!existsSync(path.join(DAY_REFERENCE, 'bulletin_news.rgba'))) {
    console.log('1l. SKIPPED: no reference bulletin in extracted/previews/m4f');
    return;
  }
  console.log('1l. the bulletin (milestone 4e)');
  await clicks([
    ['page_reopened', 447, 200, 'Booth Info in the rulebook'],
    ['bulletin_lesson', 438, 296, "the bulletin's corner under the rulebook"],
    ['bulletin_booth', 438, 296, 'its next corner'],
    ['bulletin_news', 438, 296, 'its next corner again'],
    [null, 306, 296, 'one page back'],
    ['papers_swapped', 504, 270, "the rulebook's corner beside it"],
  ]);

  if (!existsSync(path.join(DAY_REFERENCE, 'bar_open.rgba'))) {
    console.log('1m. SKIPPED: no reference stamp bar in extracted/previews/m4f');
    return;
  }
  console.log('1m. the stamp bar (milestone 4f)');
  const drag = async (x0, y0, x1, y1) => {
    await mouse('mouseMoved', x0, y0);
    await mouse('mousePressed', x0, y0);
    await mouse('mouseMoved', (x0 + x1) >> 1, (y0 + y1) >> 1);
    await mouse('mouseMoved', x1, y1);
    await mouse('mouseReleased', x1, y1);
  };
  await clicks([[null, 306, 296, ''], [null, 306, 296, '']]);   // the bulletin back to its first page
  await drag(400, 290, 60, 200);
  await drag(89, 297, 480, 200);
  await drag(52, 292, 290, 210);
  await shows('all_open', 290, 210, 'the transcript and the bulletin moved');
  await evaluate('(window.ppStarts = [], 1)');
  await clicks([
    ['bar_open', 565, 140, "the bar's edge"],
    [null, 367, 160, ''],
  ]);
  await sleep(3000);
  await clicks([['bar_closed', 428, 180, 'the bar between its stamps']]);
  const heard = [...new Set((await evaluate('window.ppStarts')).map((f) => f.replace(/[0-9]*\.(wav|ogg)$/, '')))];
  console.log('   sounds started:', JSON.stringify(heard));
  for (const id of ['stampbar-open', 'stamp-down', 'stamp-up', 'stampbar-close']) {
    if (!heard.includes(id)) throw new Error(id + ' did not play');
  }
}

async function waitFor(expression, what, ms = 60000) {
  const t0 = Date.now();
  while (Date.now() - t0 < ms) {
    try { if (await evaluate(expression)) return; } catch { /* page reloading */ }
    await sleep(500);
  }
  let state = '';
  try {
    state = await evaluate(`JSON.stringify({ href: location.href, ready: document.readyState, status: (document.getElementById('status')||{}).textContent,
      controller: !!navigator.serviceWorker.controller, resources: performance.getEntriesByType('resource').map((e) => e.name.split('/').pop() + ' ' + Math.round(e.duration) + 'ms') })`);
  } catch (e) { state = 'page state unavailable: ' + e.message; }
  console.log('   page state:', state);
  throw new Error('timed out waiting for ' + what);
}

try {
  ws = new WebSocket(await connect());
  await new Promise((r) => (ws.onopen = r));
  ws.onmessage = (m) => {
    const d = JSON.parse(m.data);
    if (d.method === 'Runtime.exceptionThrown') console.log('   [page exception]', JSON.stringify(d.params.exceptionDetails).slice(0, 300));
    if (d.method === 'Runtime.consoleAPICalled' && ['error', 'warning'].includes(d.params.type)) {
      console.log('   [page ' + d.params.type + ']', d.params.args.map((a) => a.value ?? a.description).join(' ').slice(0, 300));
    }
    if (d.id && waiting.has(d.id)) {
      const w = waiting.get(d.id); waiting.delete(d.id);
      d.error ? w.reject(new Error(JSON.stringify(d.error))) : w.resolve(d.result);
    }
  };
  await send('Page.enable');
  await send('Runtime.enable');
  await send('Emulation.setFocusEmulationEnabled', { enabled: true });  // a headless page counts as focused and visible
  await send('Emulation.setDeviceMetricsOverride', { width: 1400, height: 900, deviceScaleFactor: 1, mobile: false });

  if (PART !== 'day') {   // to the end of 1g
  console.log('1. first visit, the milestone 0 test card', URL);
  await send('Page.navigate', { url: URL + '?page=testcard' });
  await start('the game to start');
  console.log('   picture:', JSON.stringify(await evaluate(PIXELS, 40000)));
  // Window sizes and the zoom the core's fit rule gives for each.
  for (const [w, h, zoom] of [[1800, 1000, 3], [1000, 700, 1], [1200, 1500, 2], [1710, 960, 3]]) {
    await send('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false });
    await sleep(1500);
    const r = await evaluate(PIXELS, 40000);
    const ok = r.zoom === zoom && r.width === 570 * zoom && r.height === 320 * zoom
      && r.left === Math.floor((w - 570 * zoom) / 2) && r.top === Math.floor((h - 320 * zoom) / 2);
    console.log(`   resize ${w}x${h}: zoom ${r.zoom} at (${r.left},${r.top}) expected zoom ${zoom} ->`, ok ? 'ok' : 'WRONG');
    if (!ok) throw new Error('resize check failed');
  }
  await send('Emulation.setDeviceMetricsOverride', { width: 1400, height: 900, deviceScaleFactor: 1, mobile: false });
  await sleep(1000);
  await waitFor(`(async()=>{const r=await navigator.serviceWorker.getRegistration(); return !!(r&&r.active)})()`, 'the service worker');
  console.log('   worker :', JSON.stringify(await evaluate(WORKER)));

  // The start screen's "fill the window": the picture keeps its shape and
  // fills the window's width here (1400 x 900: 1400 x 786 at y 57).
  await evaluate(`localStorage.setItem('pp.settings', JSON.stringify({ stretch: true })), 1`);
  await send('Page.navigate', { url: URL + '?page=testcard' });
  await start('the test card, stretched');
  await sleep(1000);
  {
    const r = await evaluate(PIXELS, 40000);
    const ok = Math.abs(r.width - 1400) <= 1 && Math.abs(r.height - 786) <= 1 && Math.abs(r.top - 57) <= 1 && r.left <= 1;
    console.log(`   stretched 1400x900: ${r.width} x ${r.height} at (${r.left},${r.top}) expected 1400 x 786 at (0,57) ->`, ok ? 'ok' : 'WRONG');
    if (!ok) throw new Error('stretch check failed');
  }
  await evaluate(`localStorage.removeItem('pp.settings'), 1`);

  // What the server has sent so far (scripts/serve.py), to count the song's
  // downloads during the title's first visit.
  const served = async () => (await fetch(URL + '_served.json')).json();
  const servedBefore = await served();

  if (existsSync(TITLE_REFERENCE)) {
    console.log('1a. the title screen alive (milestone 3a), against the Python reference at rest');
    await send('Emulation.setDeviceMetricsOverride', { width: 570, height: 320, deviceScaleFactor: 1, mobile: false });
    // With the frame counter on: it sits over the page, so the canvas must
    // still equal the reference.
    await send('Page.navigate', { url: URL + '?fps' });
    await start('the title screen to start');
    await waitFor(`/^\\d+ fps$/.test(document.getElementById('fps').textContent)`, 'the frame counter', 10000);
    console.log(`   the frame counter (?fps) shows "${await evaluate(`document.getElementById('fps').textContent`)}"`);
    await titleAlive();
  } else {
    console.log('1a. SKIPPED: no reference title in extracted/previews/m1b');
    await send('Page.navigate', { url: URL });
    await start('the title screen to start');
  }

  console.log('1d. sound: Theme on the title, kept by the service worker');
  await expectTheme('first visit, streamed');
  const songPath = await evaluate(`fetch('files.json').then((r) => r.json()).then((f) => '/' + f.songs['Theme.ogg'])`);
  const askWorker = `new Promise((r) => {
    const answer = (e) => { if (e.data && e.data.songDownloads) { navigator.serviceWorker.removeEventListener('message', answer); r(e.data); } };
    navigator.serviceWorker.addEventListener('message', answer);
    navigator.serviceWorker.controller.postMessage('song-downloads');
  })`;
  const sent = async () => {
    const now = (await served())[songPath] || {}, then = servedBefore[songPath] || {};
    return { whole: (now['200'] || 0) - (then['200'] || 0), parts: (now['206'] || 0) - (then['206'] || 0) };
  };
  try {
    await waitFor(`caches.keys().then(async (ks) => { for (const k of ks) if (await (await caches.open(k)).match('${songPath}')) return true; return false; })`,
      'Theme in Cache Storage', 30000);
  } catch (e) {
    console.log('   the worker says:', JSON.stringify(await evaluate(askWorker)));
    console.log('   the server sent:', JSON.stringify(await sent()));
    throw e;
  }
  const counts = await sent();
  console.log(`   ${songPath} is in Cache Storage; the server sent it whole ${counts.whole} time(s), in parts ${counts.parts} time(s);`,
    'the worker says:', JSON.stringify(await evaluate(askWorker)));
  if (counts.whole !== 1) throw new Error('Theme was not downloaded whole exactly once');
  const groups = await evaluate('window.ppAudio.groupVolume');
  console.log('   category volumes (settings 1.0):', JSON.stringify(groups));
  if (groups[0] !== 1 || groups[1] !== 1) throw new Error('category volumes are not 1');

  if (existsSync(TITLE_REFERENCE) && existsSync(SETTINGS_REFERENCE)) {
    console.log('1f. screen changes and the settings screen (milestone 3b)');
    await send('Emulation.setDeviceMetricsOverride', { width: 570, height: 320, deviceScaleFactor: 1, mobile: false });
    await settingsScreen();
  } else {
    console.log('1f. SKIPPED: no reference title or settings screen in extracted/previews');
  }

  if (existsSync(path.join(INTRO_REFERENCE, 'page1_rest.rgba')) && existsSync(TITLE_REFERENCE)) {
    console.log('1g. the intro pages (milestone 3c)');
    await send('Emulation.setDeviceMetricsOverride', { width: 570, height: 320, deviceScaleFactor: 1, mobile: false });
    await introPages();
  } else {
    console.log('1g. SKIPPED: no reference intro pages in extracted/previews/m3c or title in m1b');
  }

  }

  if (PART === 'rest') {
    console.log('1h to 1m. left to the part `day`');
  } else if (existsSync(path.join(DAY_REFERENCE, 'card_full.rgba'))) {
    console.log('1h. the start of day 1 (milestone 4a)');
    await send('Emulation.setDeviceMetricsOverride', { width: 570, height: 320, deviceScaleFactor: 1, mobile: false });
    await dayStart();
    if (existsSync(path.join(PAUSE_REFERENCE, 'pause_a.rgba'))) {
      console.log('1i. the shutter and the pause (milestone 4b)');
      await shutterAndPause();
      if (existsSync(path.join(DAY_REFERENCE, 'rulebook_open.rgba'))) {
        console.log('1j. the rulebook (milestone 4c)');
        await rulebook();
        if (existsSync(path.join(DAY_REFERENCE, 'page_basic.rgba'))) {
          console.log('1k. the rulebook\'s pages (milestone 4d)');
          await rulebookPages();
        } else {
          console.log('1k. SKIPPED: no reference pages in extracted/previews/m4f');
        }
      } else {
        console.log('1j. SKIPPED: no reference rulebook in extracted/previews/m4f');
      }
    } else {
      console.log('1i. SKIPPED: no reference pause screen in extracted/previews/m4b');
    }
  } else {
    console.log('1h. SKIPPED: no reference day start in extracted/previews/m4f');
  }

  if (PART === 'day') {
    console.log('   RESULT: the day page passed (the part `day` only)');
  } else {   // 1e to the end
  console.log('1e. the sound test page');
  await send('Emulation.setDeviceMetricsOverride', { width: 1400, height: 900, deviceScaleFactor: 1, mobile: false });
  await send('Page.navigate', { url: URL + '?page=sounds' });
  await start('the sound test page to start');
  await waitFor('window.ppAudio.clips.size === 108', 'the 108 effects', 30000);
  console.log('   108 effects handed to the sound player');
  if (existsSync(path.join(AUDIO, 'audio_index.json'))) {
    // The shortest effect of each kind: stereo 44.1 kHz, mono 44.1 kHz, mono 22.05 kHz.
    const rows = JSON.parse(readFileSync(path.join(AUDIO, 'audio_index.json'), 'utf-8')).filter((r) => r.fsb_codec === 'IMAADPCM');
    for (const [ch, rate] of [[2, 44100], [1, 44100], [1, 22050]]) {
      const r = rows.filter((x) => x.channels === ch && x.rate === rate).sort((a, b) => a.samples - b.samples)[0];
      const want = wavChannels(path.join(AUDIO, r.file));
      const got = await evaluate(`(() => { const b = window.ppAudio.clips.get('${r.path}'); const out = { rate: b.sampleRate, data: [] };
        for (let c = 0; c < b.numberOfChannels; c++) { const u = new Uint8Array(b.getChannelData(c).buffer.slice(0));
          let s = ''; for (let i = 0; i < u.length; i += 32768) s += String.fromCharCode.apply(null, u.subarray(i, i + 32768)); out.data.push(btoa(s)); }
        return out; })()`, 20000);
      let differ = got.rate === rate && got.data.length === ch ? 0 : 1;
      got.data.forEach((b64, c) => {
        const f = new Float32Array(new Uint8Array(Buffer.from(b64, 'base64')).buffer);
        if (f.length !== want[c].length) differ++;
        else for (let i = 0; i < f.length; i++) if (f[i] !== want[c][i]) differ++;
      });
      console.log(`   ${r.path} (${ch} ch, ${rate} Hz, ${r.samples} samples): ${differ ? differ + ' samples DIFFER' : 'identical to the WAV'}`);
      if (differ) throw new Error('an effect differs from the WAV');
    }
  } else {
    console.log('   SKIPPED the sample comparison: no extracted/audio');
  }
  // A click gives the canvas the keyboard focus; L plays the chosen (first)
  // effect looping, S stops everything, 1 lowers the sound setting.
  for (const type of ['mousePressed', 'mouseReleased']) {
    await send('Input.dispatchMouseEvent', { type, x: 700, y: 450, button: 'left', clickCount: 1 });
  }
  await key('KeyL', 76, 'l');
  await waitFor(`(() => { const p = window.ppAudio; const [id] = [...p.playing.keys()]; return id !== undefined && p.position(id) > 0.5; })()`,
    'a looping effect to play', 10000);
  const looping = await evaluate(`[...window.ppAudio.playing.values()].map((s) => s.filename + (s.loop ? ' (loop)' : ''))`);
  console.log('   L plays:', JSON.stringify(looping));
  await key('KeyS', 83, 's');
  await waitFor('window.ppAudio.playing.size === 0', 'S to stop it', 10000);
  console.log('   S stopped it');
  await key('Digit1', 49, '1');
  await waitFor('Math.abs(window.ppAudio.groupVolume[0] - 0.81) < 1e-9', 'the sound setting 0.9 to give 0.81', 10000);
  console.log('   key 1: sound setting 0.9, effects gain', await evaluate('window.ppAudio.groupVolume[0]'));

  const haveReference = existsSync(path.join(REFERENCE, 'pages.json'));
  if (haveReference) {
    console.log('1b. font pages against the Python reference');
    await send('Emulation.setDeviceMetricsOverride', { width: 570, height: 320, deviceScaleFactor: 1, mobile: false });
    await send('Page.navigate', { url: URL + '?page=fonts&p=4' });
    await start('the font pages to start');
    await expectPage(4, 'regular');
    // A click gives the canvas the keyboard focus; then the arrow keys.
    for (const type of ['mousePressed', 'mouseReleased']) {
      await send('Input.dispatchMouseEvent', { type, x: 100, y: 100, button: 'left', clickCount: 1 });
    }
    await key('ArrowRight', 39);
    await expectPage(5, 'after ArrowRight');
    // One key at a time: two presses inside one frame count as one.
    await key('ArrowLeft', 37);
    await expectPage(4, 'after ArrowLeft');
    await key('ArrowLeft', 37);
    await expectPage(3, 'after another ArrowLeft: digits');
    for (const n of [16, 34]) {
      await send('Page.navigate', { url: URL + `?page=fonts&p=${n}` });
      await start('the font pages to start');
      await expectPage(n, n < 16 ? 'text page' : 'font sheet part');
    }
  } else {
    console.log('1b. SKIPPED: no reference pages in extracted/previews/m1');
  }

  // The game must not swallow the browser's own keys (F5, F12, Ctrl+R) or
  // the right-click menu. A cancelable event is sent to the canvas; if the
  // game called preventDefault, defaultPrevented is true afterwards.
  console.log('1c. browser keys and right click are left alone');
  const swallowed = await evaluate(`(() => {
    const c = document.querySelector('#game');
    const out = {};
    const keys = [['F5', {}], ['F12', {}], ['r', { ctrlKey: true }]];
    for (const [k, extra] of keys) {
      const e = new KeyboardEvent('keydown', { key: k, code: k === 'r' ? 'KeyR' : k, bubbles: true, cancelable: true, ...extra });
      c.dispatchEvent(e);
      out[(extra.ctrlKey ? 'Ctrl+' : '') + k] = e.defaultPrevented;
    }
    const m = new MouseEvent('contextmenu', { button: 2, bubbles: true, cancelable: true });
    c.dispatchEvent(m);
    out.contextmenu = m.defaultPrevented;
    return out;
  })()`);
  console.log('   defaultPrevented:', JSON.stringify(swallowed));
  if (Object.values(swallowed).some(Boolean)) throw new Error('the game blocks a browser key or the right-click menu');

  console.log('2. reload (now controlled by the worker)');
  await send('Page.reload');
  await start('the game to start again');
  console.log('   worker :', JSON.stringify(await evaluate(WORKER)));

  console.log('3. network switched off, reload');
  await send('Network.enable');
  await send('Network.emulateNetworkConditions', { offline: true, latency: 0, downloadThroughput: -1, uploadThroughput: -1 });
  console.log('   page fetch of files.json while offline:',
    await evaluate(`fetch('files.json', {cache: 'no-cache'}).then((r) => 'status ' + r.status).catch((e) => 'FAILED ' + e)`));
  await send('Page.reload');
  await send('Page.bringToFront');
  await start('the game to start offline');
  if (haveReference) await expectPage(34, 'offline, from the service worker');
  else console.log('   picture:', JSON.stringify(await evaluate(PIXELS, 40000)));
  await send('Page.navigate', { url: URL });
  await start('the title to start offline');
  await expectTheme('offline, from Cache Storage');
  console.log('   RESULT: starts offline' + (PART === 'rest' ? ' (without the part `day`)' : ''));
  }
} catch (e) {
  console.log('   RESULT: FAILED -', e.message);
  process.exitCode = 1;
} finally {
  try { ws && ws.close(); } catch { /* ignore */ }
  stopProfileBrowsers();
  await sleep(2000);
  try {
    rmSync(PROFILE, { recursive: true, force: true, maxRetries: 10, retryDelay: 500 });
  } catch (e) {
    console.log('   (could not delete the browser profile in build yet:', e.code + ')');
  }
}
