// Screenshots of the main pages in a language, against made-up app data (no app or Rust needed):
// for checking right-to-left layout and fonts (docs/notes/I18N-SCRIPTS.md).
//
//   npx vite --port 5191 &                       (in app/ui)
//   node scripts/i18n-shots.mjs <out dir> [lang ...] [--webkit] [--port 5191]
//
// lang: any locale folder or a pseudo-locale (en-XB: English mirrored, right to left). Every /api
// request is answered here (see FIX); unknown ones get {} and are listed at the end.
import { chromium, webkit } from "playwright";
import { mkdirSync } from "node:fs";

const args = process.argv.slice(2);
const flag = (n) => args.includes(n);
const opt = (n, d) => (args.includes(n) ? args[args.indexOf(n) + 1] : d);
const plain = args.filter((a, i) => !a.startsWith("--") && !(i > 0 && args[i - 1] === "--port"));
const out = plain[0] ?? "i18n-shots";
const langs = plain.slice(1).length ? plain.slice(1) : ["en-XB"];
const port = opt("--port", "5191");
const engine = flag("--webkit") ? webkit : chromium;
mkdirSync(out, { recursive: true });

const now = Math.floor(Date.now() / 1000);
const setting = (cvar, name, cat, value, values = "", labels = "") => ({ cvar, name, cat, scope: 0, value, values, labels, visible: 1 });
const bot = (uid, name, team, frags, deaths) => ({ uid, name, team, bot: 1, alive: 1, hp: 100, armor: 100, money: 3200, frags, deaths, god: 0, noclip: 0, frozen: 0, host: 0, steamid: "BOT" });
const STATE = {
  online: true,
  state: { mode: "classic", map: "de_dust2", nav: 1, career: 0, navbatch: 0, navleft: 0, bots: 9, quota: 9, humans: 1, maxplayers: 16, timeleft: 1260, presets: 2, addons_pending: 0, version: "1.1.1", crashmap: "", preset: "", peaceful: 0, paused: 0, recording: 0, timelimit: 30, rounds_t: 4, rounds_ct: 6, nextmap: "de_inferno" },
  modes: [
    { id: "classic", name: "Classic", desc: "Plant the bomb or defuse it.", flags: "", options: 0 },
    { id: "deathmatch", name: "Deathmatch", desc: "Respawn right away, buy anything.", flags: "", options: 3 },
    { id: "battleroyale", name: "Battle Royale", desc: "Last one standing wins.", flags: "", options: 5 },
  ],
  settings: [
    setting("bot_difficulty", "Bot skill", 1, "2", "0,1,2,3", "Easy,Normal,Hard,Expert"),
    setting("bot_quota", "Bots", 1, "9"),
    setting("bot_join_team", "Bots join", 1, "any", "any,T,CT", "Any,T,CT"),
    setting("mp_roundtime", "Round time", 2, "2.5"),
    setting("mp_freezetime", "Freeze time", 2, "3"),
    setting("gm_personality", "Personalities", 1, "1", "0,1", "Off,On"),
  ],
  addons: [{ id: "dice", name: "Dice", desc: "Roll for a random effect.", on: 1, loaded: 1 }],
  addonsets: [],
  players: [
    { ...bot(1, "Jameson", "CT", 12, 4), bot: 0, host: 1, steamid: "STEAM_0:1:123456" },
    bot(2, "[LS] Dozer", "CT", 7, 6), bot(3, "Vlad", "T", 9, 8), bot(4, "Mei", "T", 3, 9), bot(5, "Ahmed", "T", 5, 5),
  ],
  presets: [{ id: "p1", name: "Friday night", desc: "", mode: "classic", map: "de_dust2", bots: 9, user: 1 }],
  events: [],
  me: { uid: 1, haspos: 1 },
};
const map = (name, cat, extra = {}) => ({ name, cat, nav: true, thumb: null, by: "Valve", source: "stock", fav: false, hidden: false, recent: 0, ...extra });
const MAPS = [map("de_dust2", "de", { fav: true, recent: now - 3600 }), map("de_inferno", "de"), map("de_nuke", "de"), map("cs_office", "cs"), map("cs_italy", "cs"), map("aim_map", "aim", { source: "download", by: "someone" }), map("fy_iceworld", "fy", { nav: false }), map("de_aztec", "de")];
const SERVER = {
  id: "s1", name: "Loner-Strike Pub #1", host: "203.0.113.7", address: "203.0.113.7:27015", connect: "203.0.113.7:27015", game: "cstrike", port: 27015,
  visibility: "listed", map: "de_inferno", maxplayers: 20, ready: true, state: "running", uptime: 86400 * 2 + 3600, error: null, imported: false, loner: true,
  dir: "/home/ls/servers/s1", password: "", installed: ["core"], ls_listed: true, tick_rate: 100,
};
const FIX = {
  "/api/state": STATE,
  "/api/app": { version: "1.1.1", update: null, game: { id: "cstrike", dir: "C:/Steam/steamapps/common/Half-Life/cstrike", hl: "C:/Steam/steamapps/common/Half-Life", port: 27015, installed: ["core"], outdated: [] }, bots: 9, lastmap: "de_dust2" },
  "/api/maps": MAPS,
  "/api/setup/scan": { installs: [{ hl: "C:/Steam/steamapps/common/Half-Life", kind: "steam", bottle: null, games: [{ id: "cstrike", name: "Counter-Strike", installed: true, components: ["core"], foreign: false }] }], catalog: [], native_mac: false },
  "/api/servers": { selected: "local", local: null, servers: [SERVER, { ...SERVER, id: "s2", name: "Surf & Chill", host: null, address: "192.168.1.20:27016", connect: "192.168.1.20:27016", port: 27016, map: "surf_ski_2", state: "stopped", visibility: "lan", uptime: 0, ls_listed: false }], steamcmd: true },
  "/api/admins": { people: [{ id: "STEAM_0:1:123456", name: "Jameson", role: "owner", expires: null, note: "", expired: false }], seen: [], bans: [], today: "2026-12-05", users_ini: true },
  "/api/setup/job": null,
  "/api/tools/community/library": { maps: {}, modes: {}, prefabs: {}, pages: {} },
  "/api/tools/community/origins": { maps: {}, modes: {}, prefabs: {} },
  "/api/browser/list": { servers: [] },
  "/api/backup/auto": { on: false, dir: "", servers: [] },
  "/api/app/prefs": { auto_update: true, keep_servers: false, game_folders: ["C:/Steam/steamapps/common/Half-Life"], notify_joins: true, notify_helpers: true, auto_backups: false },
  "/api/community/reports": { reports: [] },
};
const missing = new Set();

const browser = await engine.launch();
for (const lang of langs) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  const errors = [];
  page.on("pageerror", (e) => errors.push(`${e.message} @ ${(e.stack ?? "").split("\n").slice(1, 3).join(" ").trim()}`));
  await page.addInitScript((l) => {
    try {
      localStorage.setItem("ls.lang", l);
      localStorage.setItem("ls.pseudo", "1");
    } catch {}
  }, lang);
  await page.route("**/api/**", (route) => {
    const u = new URL(route.request().url());
    if (u.pathname in FIX) return route.fulfill({ json: FIX[u.pathname] });
    missing.add(`${route.request().method()} ${u.pathname}`);
    return route.fulfill({ json: {} });
  });
  await page.route("**/thumb/**", (route) => route.fulfill({ status: 404, body: "" }));
  const base = `http://localhost:${port}/`;
  await page.goto(base);
  await page.waitForSelector("aside.sidebar", { timeout: 20000 });
  await page.waitForTimeout(800);
  const dir = await page.evaluate(() => document.documentElement.dir);
  // the sidebar's buttons, by their section (nav-item order follows NAV in App.tsx)
  const shot = async (name) => {
    await page.waitForTimeout(700);
    await page.screenshot({ path: `${out}/${lang}-${name}.png` });
  };
  const go = async (n) => {
    await page.keyboard.press(`Control+${n}`);
    await page.waitForTimeout(400);
  };
  const click = async (sel) => {
    const b = page.locator(sel).first();
    if (await b.count()) await b.click();
  };
  await go(1);
  await shot("play");
  // a menu (the quick bar's), a dialog (changing the map asks first) and what follows it (a toast)
  await click("button:has(.caret)");
  await shot("menu");
  await page.keyboard.press("Escape");
  await click(".map-card");
  await shot("dialog");
  await click("[role='dialog'] .btn.primary, [role='alertdialog'] .btn.primary");
  await shot("toast");
  await go(7);
  await shot("players");
  await go(2);
  await shot("bots");
  await page.keyboard.press("Control+,");
  await shot("settings");
  // the language picker (and the note when the game can't show the language)
  await page.locator(".app-settings select").first().scrollIntoViewIfNeeded().catch(() => {});
  await shot("settings-language");
  // Maps, Servers and the Studio by their sidebar buttons (past the ⌘1-9 range)
  // Maps: the 14th section (App.tsx NAV)
  await page.locator("aside.sidebar .nav-item:not(.nav-fold)").nth(13).click();
  await shot("maps");
  await click("aside.sidebar .side-server.overview");
  await shot("servers");
  await click("aside.sidebar .side-server:not(.overview):not(.add):not(.more)");
  await shot("server");
  console.log(`${lang}: dir=${dir}${errors.length ? `, errors: ${errors.slice(0, 3).join(" | ")}` : ""}`);
  await page.close();
}
// the Studio (tools-dev page: its own entry)
for (const lang of langs) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  await page.route("**/api/**", (route) => route.fulfill({ json: {} }));
  await page.goto(`http://localhost:${port}/tools-dev.html?open=studio&lang=${lang}`).catch(() => {});
  await page.waitForTimeout(2500);
  await page.screenshot({ path: `${out}/${lang}-studio.png` });
  await page.close();
}
await browser.close();
if (missing.size) console.log(`answered {} for: ${[...missing].sort().join(", ")}`);
