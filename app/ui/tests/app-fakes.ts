// The app's own page with every request faked, for bots-tabs.spec.ts and play-page.spec.ts.
import { expect, type Locator, type Page } from "@playwright/test";

const set = (cvar: string, name: string, values: string, labels: string, value: string) => ({ cvar, name, cat: 1, scope: 1, value, values, labels, visible: 1 });
export const SETTINGS = [
  set("bot_difficulty", "Difficulty", "0 1 2 3", "Easy|Normal|Hard|Expert", "2"),
  set("bot_chatter", "Voice callouts", "normal minimal radio off", "Normal|Minimal|Radio only|Off", "normal"),
  set("gm_botchat", "Typed chat", "0 1 2 3", "Off|Now and then|Normal|Chatty", "2"),
  set("gm_botchat_humans", "Bots answer your chat", "1 0", "On Off", "1"),
  set("gm_botchat_obey", "Bots follow orders", "0 1 2 3", "Rarely|Their own way|Mostly|Always", "2"),
  set("bot_ls_plans", "Bots use tactics", "0 1 2", "Never|Sometimes|Always", "1"),
  set("gm_trail", "Plan trail", "0 1", "Off|On", "0"),
  set("bot_defer_to_human", "Bots let you lead", "0 1", "Off On", "0"),
  set("gm_voice_heard", "Show what voice heard", "0 1", "Off On", "0"),
  set("gm_memory", "Bots remember you", "1 0", "On Off", "1"),
  set("gm_clans", "Clans", "0 1", "Off On", "0"),
  set("gm_botvoice_talk", "Talk vs type", "0 25 40 60 80 100", "Always type|Mostly type|Some talk|Like a pub|Mostly talk|Always talk", "60"),
  set("gm_micspam", "Mic spammers", "0 1", "Off On", "0"),
  set("gm_micspam_bots", "How many bots", "1 2 3", "Rare|Some|Lots", "1"),
  set("gm_micspam_rate", "How often they play", "1 2 3", "Now and then|Often|Constantly", "1"),
  set("gm_micspam_music", "Music on the mic", "1 0", "On Off", "1"),
  set("gm_micspam_sounds", "Sound spam", "1 0", "On Off", "1"),
];
export const MODES = ["classic Classic", "csdm Deathmatch", "gungame Gun Game", "hns Hide and Seek", "jailbreak Jailbreak", "surf Surf", "zombie Zombie Plague"].map((m) => ({ id: m.split(" ")[0], name: m.slice(m.indexOf(" ") + 1), desc: "Bomb and hostage maps, the way it's always been.", flags: "", own: false }));
export const MAPS = ["de_dust2", "de_inferno", "de_nuke", "cs_office", "de_aztec"].map((name, i) => ({ name, cat: name.split("_")[0], nav: true, thumb: null, by: "", source: "stock", fav: i < 2, hidden: false, recent: i }));
const STATE = { mode: "classic", map: "de_dust2", nav: 1, career: 0, navbatch: 0, navleft: 0, bots: 9, quota: 9, humans: 1, maxplayers: 16, timeleft: 600, presets: 0, addons_pending: 0, version: "1.2.0", crashmap: "", preset: "", peaceful: 0, paused: 0, recording: 0, timelimit: 20 };
export const LIVE = { online: true, state: STATE, modes: MODES, settings: SETTINGS, addons: [], addonsets: [], players: [], presets: [], events: [], me: {} };
export const ai = (have: boolean, o: object = {}) => ({
  enabled: false, model: "full", supported: true, download: null, status: { state: "off", reason: null, running: null, trial: false },
  models: ["light", "full"].map((id) => ({ id, name: id === "full" ? "AI Conversation Full" : "AI Conversation Light", size: id === "full" ? 1.323e9 : 547e6, speed: "", good_at: "", credit: "Alibaba", page: "", mode: "", downloaded: have, tier: id, langs: id === "full" ? ["en", "zh-CN", "de", "es", "pt-BR", "uk", "pl", "ru"] : ["en"] })),
  choice: { current: "full", tiers: ["light", "full"].map((tier) => ({ tier, model: tier, name: tier === "full" ? "AI Conversation Full" : "AI Conversation Light", size: tier === "full" ? 1.323e9 : 547e6, downloaded: have, recommended: tier === "full", slow: false })) },
  ...o,
});
export const voice = (have: boolean, o: object = {}) => ({
  mode: "off", key: "c", picked_key: "c", voice_key: "c", mic: "", asked: have, supported: true, program: true, mac: true, installed: have, installing: false, progress: 0, install_error: null, model_bytes: 148e6, game: false, hosting: false,
  running: false, ready: false, talking: false, ptt: false, level: 0, metering: false, mic_name: "", heard: [], log: [], silent: false, error: null,
  choice: { lang: "auto", app_lang: "en", effective: "en", size: "base", cores: 10, sizes: [{ size: "base", bytes: 148e6, downloaded: have, recommended: true, slow: false }, { size: "small", bytes: 488e6, downloaded: false, recommended: false, slow: false }] },
  ...o,
});
/** Bot voices (/api/botvoice): the pack here with `voices` voices, live lines off unless `live` says */
export const bv = (voices = 245, live: object = {}, o: object = {}) => ({
  on: true, built: true, spoken: ["en", "zh", "fr", "de", "it", "ja", "ko", "pt", "ru", "es"],
  pack: { here: voices > 0, offered: true, voices, bytes: 74e6, percent: null, error: null },
  live: { on: false, downloaded: false, local: false, bytes: 2.33e9, percent: null, error: null, device: "auto", runsOn: null, state: "off", reason: null, ms: null, page: "https://huggingface.co/Qwen/Qwen3-TTS-12Hz-1.7B-CustomVoice", ...live },
  ...o,
});
/** Mic spammers' soundboard (/api/micspam): Loner-Strike's own clips, and `o` */
export const micspam = (o: object = {}) => ({
  clips: [
    { id: "m_airhorn", name: "Air horn", kind: "sound", secs: 2.0, on: true, source: "made", from: "" },
    { id: "m_siren", name: "Siren", kind: "sound", secs: 3.2, on: true, source: "made", from: "" },
    { id: "m_badumtss", name: "Ba dum tss", kind: "sound", secs: 1.9, on: true, source: "made", from: "" },
    { id: "m_loner_loop", name: "Loner Loop (chiptune)", kind: "music", secs: 28.6, on: true, source: "made", from: "" },
    { id: "m_site_boogie", name: "Bomb Site Boogie (chiptune)", kind: "music", secs: 25.8, on: true, source: "made", from: "" },
  ],
  sounds: [],
  max: 200, musicSecs: 57, soundSecs: 12, maxMb: 48,
  ...o,
});
export const ON = { mode: "ptt" };
export const PLAYING = { ...ON, game: true, hosting: true, running: true, ready: true };
export const AI_ON = (state: string) => ({ enabled: true, model: "full", status: { state, reason: null, running: state === "ready" ? "full" : null, trial: false } });

export type Fake = { state?: Record<string, unknown>; handle?: (path: string, post: boolean, body: unknown, query: URLSearchParams) => unknown; section?: string; game_open?: boolean; noGame?: boolean; failModes?: boolean; slow?: Record<string, number>; maps?: object[]; posts?: [string, Record<string, unknown>][]; live?: boolean; noCore?: boolean; modes?: typeof MODES; voice?: object; ai?: object; bv?: object; micspam?: object; phone?: boolean; query?: string; players?: object[]; answers?: Record<string, unknown> };
/** Counts the page's asks; quiet() waits until none has been on its way for 800 ms. Call it before the
 * page's first ask. (waitForLoadState("networkidle") is done once a load has been quiet one time, so after
 * clicks it doesn't wait; a reload that cuts an ask off is a page error in WebKit, "... due to access
 * control checks".) */
export function asks(page: Page) {
  let on = 0;
  let last = Date.now();
  const done = () => ((on = Math.max(0, on - 1)), (last = Date.now()));
  page.on("request", () => ((on += 1), (last = Date.now())));
  page.on("requestfinished", done);
  page.on("requestfailed", done);
  return { quiet: () => expect.poll(() => on === 0 && Date.now() - last > 800, { timeout: 15_000, intervals: [100] }).toBe(true) };
}
/** /api/share for the person's own game, not shared, with no server name saved (sharing.rs status_for
 *  + default_name): Play's Server name field shows "Player's game" as its placeholder. */
export const SHARE_OFF = { installed: true, connected: false, claim: null, phase: "off", error: "", address: null, account: "", name: "", password: "", method: "playit", tailscale: { installed: false }, port: 27015, shared_port: 27015, default_name: "Player's game" };
/** Opens the app on a page (Bots unless said); the returned object changes what's answered. */
export async function open(page: Page, fake: Fake = {}) {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const installed = fake.noCore ? [] : ["core", "foundation"];
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    const post = r.request().method() === "POST";
    // (a file's bytes, an imported career's: not JSON, the spec sees null)
    const json = () => {
      try {
        return r.request().postDataJSON();
      } catch {
        return null;
      }
    };
    if (post) fake.posts?.push([path, json()]);
    if (fake.slow?.[path]) await new Promise((done) => setTimeout(done, fake.slow![path]));
    if (fake.failModes && path === "/api/app/start-options") return r.fulfill({ status: 500, body: "no" });
    // (a spec's own answers first: Career's)
    const own = fake.handle?.(path, post, post ? json() : null, new URL(r.request().url()).searchParams);
    if (own instanceof Buffer) return r.fulfill({ body: own, contentType: "application/octet-stream" });
    // (raw bytes with headers: a part of a big file, X-Total-Size and all)
    if (own && typeof own === "object" && (own as { __raw?: Buffer }).__raw instanceof Buffer) return r.fulfill({ body: (own as { __raw: Buffer }).__raw, contentType: "application/octet-stream", headers: (own as { headers?: Record<string, string> }).headers ?? {} });
    if (own !== undefined) return r.fulfill({ json: own });
    // (LS_MODEL_API: the game's own player models from a running tools dev server, `cargo test
    // serve_tools_dev`, for Career's portraits and lineup in screenshots; without it they 404
    // and the page draws its stand-ins)
    if (path.startsWith("/api/tools/assets/model")) {
      const api = process.env.LS_MODEL_API;
      if (!api) return r.fulfill({ status: 404, body: "" });
      const u = new URL(r.request().url());
      try {
        const res = await r.fetch({ url: api + u.pathname + u.search });
        const body = await res.body();
        return await r.fulfill({ status: res.status(), headers: res.headers(), body });
      } catch {
        // (the page or test moved on while the model was on its way)
        return r.fulfill({ status: 404, body: "" }).catch(() => undefined);
      }
    }
    const answer: Record<string, unknown> = {
      "/api/app": { version: "1.2.0", update: null, game: fake.noGame ? null : { id: "cstrike", dir: "/fake/cstrike", hl: "/fake", installed }, bots: 9, lastmap: "de_dust2" },
      "/api/state": fake.live ? { ...LIVE, modes: fake.modes ?? MODES, players: fake.players ?? LIVE.players, state: { ...LIVE.state, ...(fake.state ?? {}) } } : { online: false, reason: "The game isn't running.", reason_key: "game.offline", game_open: !!fake.game_open },
      "/api/setup/scan": { installs: [{ hl: "/fake", kind: "steam", games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: true, components: ["core"], foreign: false }] }], catalog: [], native_mac: false },
      "/api/app/start-options": { mode: "classic", modes: (fake.modes ?? MODES).map((m) => ({ ...m, settings: {} })) },
      "/api/maps": fake.maps ?? [],
      "/api/app/launch": { ok: true },
      // (the own game's sharing: no name saved, so Play's Server name shows its default)
      "/api/share": { ...SHARE_OFF, ...(post ? { ok: true } : {}) },
      "/api/modes/csdm/maps": ["de_nuke"],
      "/api/app/saved-settings": post ? { ok: true } : { mode: "classic", map: "de_dust2", bots: 9, modes: fake.modes ?? MODES, settings: SETTINGS, addons: [], addonsets: [], foundation: true },
      "/api/smartchat": fake.ai ?? ai(false),
      "/api/botvoice": fake.bv ?? bv(),
      "/api/micspam": fake.micspam ?? micspam(),
      "/api/playvoice": fake.voice ?? voice(false),
      "/api/playvoice/mics": { mics: [{ name: "USB Headset", default: true }] },
      "/api/tools/community/library": { maps: {}, modes: {}, prefabs: {}, creatures: {} },
      "/api/tools/community/origins": { maps: {}, modes: {}, prefabs: {}, creatures: {} },
      "/api/servers": { servers: [] },
      "/api/botmemory": { ok: true, game: true, on: true, you: "STEAM_0:1:42", bots: [], servers: [] },
      ...fake.answers,
    };
    return r.fulfill({ json: answer[path] ?? {} });
  });
  await page.addInitScript((section) => {
    // (init scripts run in every frame: a sandboxed one, like Career's match report, has no storage;
    // WebKit throws "The operation is insecure." there, Chromium "… is sandboxed …")
    if (window.top !== window) return;
    localStorage.setItem("ls.section", section);
    localStorage.setItem("ls-seen-version", "1.2.0");
  }, fake.section ?? "bots");
  await page.goto(fake.query ? `/?${fake.query}` : "/");
  if (!fake.section) await expect(page.getByRole("heading", { name: "Bots", exact: true, level: 2 })).toBeVisible();
  return { errors, fake };
}
/** Settings: one of its parts (each is its own view), from the list on the left, or the select that
 *  takes its place in a narrow window. `id` is the part's id (hubs.ts SETTINGS_PARTS). */
export async function settingsPart(page: Page, id: string) {
  const sel = page.locator(".settings-nav-select select");
  await page.locator(".settings-view").waitFor();
  if (await sel.isVisible()) return void (await sel.selectOption(id));
  await page.locator(`.settings-nav [data-part="${id}"]`).click();
}
export async function shot(page: Page, name: string) {
  // (LS_SWEEP=1: the layout sweep at every width first, layout-measure.ts; it reports, never fails)
  if (process.env.LS_SWEEP) await (await import("./layout-measure")).sweep(page, name, { fail: false });
  if (!process.env.LS_SHOTS) return;
  const w = page.viewportSize()!;
  // (the page scrolls inside the window: a tall one shows it all)
  await page.setViewportSize({ width: w.width, height: 1650 });
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/${name}-${w.width}.png` });
  await page.setViewportSize(w);
}

/** Career's pages (careerux): the old tab names, reached the way the new navigation does. The menu's
 *  items (Home, Locker room, Team, League, Browser, Clan, Career settings) are clicked in the app's
 *  sidebar; a page inside Get ready or under a menu item (Practice, Scouting, Tryouts, Lineup...) is
 *  opened through the page's own history, the same path Back and Forward take. */
const CAREER_MENU: Record<string, string> = { week: "Home", "this week": "Home", home: "Home", "locker room": "Locker room", team: "Team", league: "League", browser: "Web", web: "Web", clan: "Clan", settings: "Career settings", "career settings": "Career settings", help: "Help" };
const CAREER_PAGE: Record<string, string> = { practice: "practice", scouting: "scouting", tryouts: "tryouts", lineup: "lineup", "match night": "night", result: "result", "past seasons": "past" };
export async function careerTab(page: Page, name: string) {
  const k = name.toLowerCase();
  if (CAREER_MENU[k]) return page.locator(".career-menu .career-menu-item").filter({ hasText: new RegExp(`^\\s*${CAREER_MENU[k]}\\s*\\d*\\s*$`) }).first().click();
  const id = CAREER_PAGE[k] ?? k;
  // (once the career is open: its page listens for Back and Forward)
  await page.locator(".career-menu").waitFor();
  await page.evaluate((career) => {
    history.pushState({ ls: 1, section: "career", server: null, career }, "");
    dispatchEvent(new PopStateEvent("popstate", { state: history.state }));
  }, id);
}
/** the menu item (or the page) that's open now */
export const careerMenuItem = (page: Page, name: string) => page.locator(".career-menu .career-menu-item").filter({ hasText: new RegExp(`^\\s*${CAREER_MENU[name.toLowerCase()] ?? name}\\s*\\d*\\s*$`) }).first();
/** the old tab helper's stand-in: a menu item's Locator (click, toContainText, aria-current), or for
 *  a page inside Get ready or under a menu item, something to click that opens it */
export const careerNav = (page: Page, name: string): Locator => (CAREER_MENU[name.toLowerCase()] ? careerMenuItem(page, name) : ({ click: () => careerTab(page, name) } as unknown as Locator));
/** New career (careerux): from Quick start into "Set it up yourself", at one of its 4 steps */
export async function newCareerStep(page: Page, step: "Your clan" | "You" | "How it plays" | "More options") {
  const yourself = page.getByRole("button", { name: "Set it up yourself" });
  if (await yourself.isVisible()) await yourself.click();
  const n = ["Your clan", "You", "How it plays", "More options"].indexOf(step) + 1;
  await page.getByRole("navigation", { name: "New career steps" }).getByRole("button", { name: `${n}. ${step}` }).click();
}
/** the first-week guide off for these careers (home.tsx: ls.career.guide.off), for specs about
 *  other things on a week-1 career */
export const guideOff = (page: Page, ids: string[] = ["c-20430-1", "c-20430-2", "c-20430-3", "c-20430-5", "c-test"]) => page.addInitScript((ids) => window.top === window && localStorage.setItem("ls.career.guide.off", JSON.stringify(ids)), ids);

// ---- what /api/features answers (onboarding.spec.ts, and setup reached from other specs) ----

const GB = 1e9;
const GIB = 1073741824;
export type Machine = "pc" | "laptop";
/** What /api/features answers for a strong PC, or an old laptop with a small disk */
export function features(m: Machine = "pc", o: { downloads?: object; free?: number } = {}) {
  const pc = m === "pc";
  return {
    machine: { cores: pc ? 16 : 4, ram: (pc ? 32 : 8) * GIB, gpu: pc ? { name: "NVIDIA GeForce RTX 3070", vram: 8 * GIB, apple: false } : null },
    auto_on: true,
    space: { models: { free: o.free ?? (pc ? 412 * GB : 2.4 * GB), place: "C:" }, game: { free: pc ? 412 * GB : 2.4 * GB, place: "C:" } },
    ai: {
      enabled: false, supported: true, model: "loner-chatty-light-v5", download: null,
      choice: { current: pc ? "full" : "light", tiers: [
        { tier: "light", model: "loner-chatty-light-v5", name: "AI Conversation Light", size: 547e6, downloaded: false, recommended: !pc, slow: false },
        { tier: "full", model: "loner-chatty-full-v6", name: "AI Conversation Full", size: 1.323e9, downloaded: false, recommended: pc, slow: !pc },
      ] },
    },
    orders: { shown: true, current: "small", sizes: [{ size: "small", bytes: 397e6, downloaded: false, recommended: true, slow: false }, { size: "big", bytes: 1.282e9, downloaded: false, recommended: false, slow: !pc }], downloaded: false, local: false, size: 397e6, percent: null },
    speech: { supported: true, installed: false, installing: false, progress: 0, error: null, on: false, choice: { size: pc ? "small" : "base", sizes: [{ size: "base", bytes: 148e6, downloaded: false, recommended: !pc, slow: false }, { size: "small", bytes: 190e6, downloaded: false, recommended: pc, slow: !pc }] } },
    voices: {
      on: true, built: true,
      pack: { here: false, offered: true, voices: 245, bytes: 47e6, percent: null, error: null },
      live: { on: false, downloaded: false, local: false, bytes: 2.334e9, percent: null, error: null, device: "auto", runsOn: null, state: "off", reason: null, ms: null, page: "", fit: pc ? "rec" : "slow", fit_why: pc ? "card" : "no-card" },
    },
    wanted: [],
    downloads: o.downloads ?? { items: [], percent: null, all_paused: false, wanted: [] },
  };
}

/** Bots' list down the left (SideNav.tsx), grouped by who's talking (ux-a-120): "Bots" opens the
 *  Bots tab (How they play's first item), "AI & voice" the AI & voice tab (its first block, AI
 *  Conversation), "Memory" is an item. */
export const botsTab = (page: Page, name: "Bots" | "AI & voice" | "Memory" | string): Locator =>
  name === "Memory"
    ? page.locator('.bots-nav .settings-nav [data-part="memory"]')
    : name === "AI & voice"
      ? page.locator('.bots-nav .settings-nav [data-part="ai:chat"]')
      : page.locator('.bots-nav .settings-nav [data-part^="bots:"]').first();
/** the Bots tab that's open: data-bots-tab is bots, ai or memory */
export const botsTabOpen = (page: Page) => page.locator("[data-bots-tab]");
/** an item in a page's list down the left (SideNav.tsx), by its name */
export const sideItem = (page: Page, name: string, scope = "") => page.locator(`${scope} .settings-nav .settings-nav-item`.trim()).filter({ hasText: new RegExp(`^\\s*${name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}\\s*\\d*\\s*$`) }).first();
