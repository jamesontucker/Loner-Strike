// The UX audit group A's specs (ux-a-120: Jump to's settings, Bots' list, the overlay's round):
// the app's own page with the whole fake app behind it (fake-app/fake-api.ts), plus the answers it
// doesn't give (the AI features, bot voices, Crosshair & config).
import { expect, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { answer, resetFake } from "./fake-app/fake-api";
import { ai, bv, features, micspam, voice } from "./app-fakes";

export type Post = [string, Record<string, unknown> | null];
export const CFG = {
  games: [{ game: "cstrike", label: "Counter-Strike 1.6", exists: true, current: { crosshair: "1", cl_crosshair_color: "50 250 50", cl_crosshair_size: "auto", cl_crosshair_translucent: "1", cl_dynamiccrosshair: "1", sensitivity: "2.5", zoom_sensitivity_ratio: "1.2", m_rawinput: "1", m_filter: "0", volume: "0.6", voice_enable: "1", voice_scale: "1" }, binds: {}, ours: { settings: {}, binds: [] }, hasBlock: false, ownLines: 0, overridden: [], canRestore: false }],
  running: false,
};
/** The game's resolution (gamevideo.rs): set to the screen's size, borderless on and used */
export const VIDEO = {
  store: "registry", can_set: true, current: { w: 1920, h: 1080, windowed: false }, pending: null, screen: [1920, 1080],
  sizes: [[640, 480], [800, 600], [1024, 768], [1152, 864], [1280, 720], [1280, 800], [1280, 960], [1280, 1024], [1366, 768], [1400, 1050], [1440, 900], [1600, 900], [1600, 1200], [1680, 1050], [1920, 1080]],
  running: false, borderless: true, borderless_used: true, steam: [],
};
const here = dirname(fileURLToPath(import.meta.url));
const fx = (n: string) => JSON.parse(readFileSync(join(here, "fixtures", "botchat", `${n}.json`), "utf8"));
/** Bot people and Bot chat's answers (the fake app's are bare): their fixtures */
const BOT_PAGES = { "/api/tools/people": fx("people-status"), "/api/tools/people/hobby-words": fx("hobby-words-en"), "/api/tools/people/hobby-uses": fx("hobby-uses-wow"), "/api/tools/people/check": { problems: [], who: [] }, "/api/tools/botchat": fx("status-en"), "/api/tools/botchat/check": fx("check-line") };
const NO_DL = { items: [], percent: null, all_paused: false, wanted: [] };
/** Chat commands' words (chatwords.rs): the fake app has none, and Rotation & extras' Chat commands part reads them */
const CW_IDS = ["weapons", "use", "class", "abilities", "help", "welcome", "rtv", "nominate", "rtm", "votekick", "voteban", "report", "vip", "donate", "gm", "guns", "shop", "ready", "score", "pause"];
const CHATWORDS = { commands: CW_IDS.map((id) => ({ id, words: id === "weapons" ? ["guns", "buy"] : [] })), taken: ["weapons", "use", "class", "rtv", "gm", "help"], modes: [{ id: "csdm", name: "Deathmatch", words: ["guns"] }], max: 16, max_bytes: 31, max_words: 5, plugin: true };

export type AppOpts = {
  /** your game not hosting */
  idle?: boolean;
  /** the page's address after the "/" (overlay=1) */
  query?: string;
  /** answers of the spec's own, first (a function gets the request) */
  own?: Record<string, unknown | ((post: boolean, body: Record<string, unknown> | null, target: string | null) => unknown)>;
  saved?: Record<string, string>;
};

export async function app(page: Page, section = "play", o: AppOpts = {}) {
  resetFake();
  const errors: string[] = [];
  const posts: Post[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => /^https?:$/.test(u.protocol) && !/^(127\.0\.0\.1|localhost)$/.test(u.hostname), (r) => r.abort());
  const gaps: Record<string, unknown> = { "/api/features": features(), "/api/downloads": NO_DL, "/api/botvoice": bv(), "/api/micspam": micspam(), "/api/playvoice/mics": { mics: [{ name: "USB Headset", default: true }] }, "/api/tools/playercfg": CFG, "/api/tools/playercfg/video": VIDEO, "/api/chatwords": CHATWORDS, "/api/playvoice": voice(false), "/api/smartchat": ai(false), ...BOT_PAGES };
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    let body: Record<string, unknown> | null = null;
    try {
      body = post ? (req.postDataJSON() as Record<string, unknown> | null) : null;
    } catch {
      body = null;
    }
    if (post) posts.push([url.pathname, body]);
    const target = (await req.headerValue("x-target")) || null;
    const t = target === "local" ? null : target;
    const own = o.own?.[url.pathname];
    if (own !== undefined) {
      const v = typeof own === "function" ? (own as (p: boolean, b: Record<string, unknown> | null, t: string | null) => unknown)(post, body, t) : own;
      if (v !== undefined) return r.fulfill({ json: v });
    }
    if (!post && url.pathname in gaps) return r.fulfill({ json: gaps[url.pathname] });
    if (o.idle && url.pathname === "/api/state" && !t) return r.fulfill({ json: { online: false, reason: "The game isn't running.", reason_key: "game.offline", game_open: false } });
    return r.fulfill({ json: answer(url.pathname, post, body, t) ?? {} });
  });
  await page.addInitScript(([s, saved]) => {
    if (window.top !== window || sessionStorage.getItem("ls-test-init")) return;
    sessionStorage.setItem("ls-test-init", "1");
    localStorage.setItem("ls.section", s);
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
    localStorage.setItem("ls.careerHint", "1");
    for (const [k, v] of Object.entries(saved)) localStorage.setItem(k, v);
  }, [section, o.saved ?? {}] as const);
  await page.goto(o.query ? `/?${o.query}` : "/");
  await expect(page.locator(o.query?.includes("overlay") ? ".ovwin, .shell" : ".shell").first()).toBeVisible({ timeout: 30_000 });
  return { errors, posts };
}

/** Goes to a page as the app's own code does (hubs.ts openPage: links, Jump to, the Go menu). */
export const openPage = (page: Page, key: string) => page.evaluate((k) => import("/src/hubs.ts").then((m) => m.openPage(k, null)), key);

/** Jump to, with something typed in it */
export async function jump(page: Page, q: string) {
  await page.keyboard.press("Escape");
  await page.locator(".jump-btn").click();
  const box = page.getByRole("combobox", { name: "Jump to" });
  await box.fill(q);
  return page.locator("#jump-list li");
}

/** The game commands the page sent (POST /api/cmd: cmd and args) */
export const commands = (posts: Post[]) => posts.filter(([p]) => p === "/api/cmd").map(([, b]) => [b?.cmd, ...((b?.args as string[]) ?? [])].join(" "));

export async function shot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/uxa-${name}-${page.viewportSize()!.width}.png` });
}
