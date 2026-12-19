// Bots › Memory (views/botmemory, botmemory.rs) with every request faked (bots.config.ts), with 80
// bots as in a normal Play history: the switch first, one compact row per bot (newest first; name,
// nickname, how it feels, memories, last played), search, filters, 20 at a time with Show more; a row
// opens inline (its memories by kind, Forget each, Forget me), Clear all; the busy spinners; the ways
// in (Jump to, Bots › AI & voice, Settings › Privacy; no Library row); a hosted server's own switch
// and Clear in its AI & voice tab; Bot people showing a regular's and a friend's memories; and a
// hosted server's "Bring my saved bases" (savedbases.rs) on its Base Builder rules.
// LS_SHOTS=<folder>: pictures at 1440, 1280 x 800, 1024 x 680 and 390 wide.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture } from "./app-fakes";
import { answer, resetFake } from "./fake-app/fake-api";

const NOW = Math.floor(Date.now() / 1000);
const DAY = 86400;
type M = { kind: string; good: boolean; map: string; first: number; last: number; strength: number; detail: number; until: number; text: string };
type B = { bot: string; nickname: string; numbers: { feeling: number; days: number; killed_you: number; you_killed: number; last_seen: number; text: string } | null; moments: M[] };
const m = (kind: string, map: string, daysAgo: number, good: boolean, o: Partial<M> = {}): M => ({ kind, good, map, first: NOW - daysAgo * DAY, last: NOW - daysAgo * DAY, strength: 2, detail: 0, until: NOW + (good ? 25 : 6) * DAY, text: "", ...o });
const nums = (feeling: number, days: number, k: number, d: number, ago: number) => ({ feeling, days, killed_you: k, you_killed: d, last_seen: NOW - Math.round(ago * DAY), text: "" });
const NAMES = ["Gravel", "Sauna", "Wisp", "Tank", "Pixel", "Echo", "Moth", "Rook", "Dusty", "Fang", "Jolt", "Kilo", "Lumen", "Mako", "Nova", "Opal"];
const KINDS: [string, boolean][] = [["clutch", true], ["trade", true], ["knife", true], ["kept", true], ["tk", false], ["knifed", false], ["rude", false], ["broke", false]];
const MAPS = ["de_dust2", "de_inferno", "de_nuke", "cs_office", "de_aztec", "de_train"];
/** 80 bots: four known ones first (newest), then 76 others, older and older */
function bots(): B[] {
  const list: B[] = [
    { bot: "Nap", nickname: "clutch god", numbers: nums(25, 4, 3, 7, 0.2), moments: [m("clutch", "de_inferno", 3, true, { detail: 3, last: NOW - DAY }), m("kept", "de_dust2", 1, true, { detail: 1 }), m("tk", "de_dust2", 2, false)] },
    { bot: "Mira", nickname: "", numbers: nums(-15, 2, 5, 1, 0.4), moments: [m("broke", "de_aztec", 2, false, { detail: 1 }), m("rude", "cs_office", 1, false)] },
    { bot: "Bandit", nickname: "stabby", numbers: null, moments: [m("knifed", "de_nuke", 0.5, false), m("knife", "de_nuke", 5, true), m("trade", "de_inferno", 4, true)] },
    { bot: "Kettle", nickname: "", numbers: nums(35, 6, 0, 2, 0.8), moments: [] },
  ];
  for (let i = 0; i < 76; i++) {
    const ago = 1 + i * 0.6;
    const feeling = ((i * 37) % 81) - 40;
    const n = i % 4;
    const moments = Array.from({ length: n }, (_, j) => {
      const [kind, good] = KINDS[(i + j * 3) % KINDS.length];
      return m(kind, MAPS[(i + j) % MAPS.length], ago + j, good, { detail: kind === "clutch" ? 2 + (i % 3) : kind === "kept" || kind === "broke" ? 1 : 0 });
    });
    list.push({ bot: `${NAMES[i % NAMES.length]}${i >= NAMES.length ? Math.floor(i / NAMES.length) + 1 : ""}`, nickname: i % 5 === 0 ? ["my guy", "tk guy", "stabby", "1v3 guy", "flake"][i % 5 === 0 ? (i / 5) % 5 : 0] : "", numbers: nums(feeling, 1 + (i % 9), i % 6, (i * 3) % 7, ago), moments });
  }
  return list;
}
const VIEW = () => ({ ok: true, game: true, on: true, you: "STEAM_0:1:42", bots: bots(), servers: [{ id: "s1", name: "Dust2 only", remote: false, on: true }, { id: "s3", name: "Surf EU", remote: true, on: false }] });

type Post = [string, Record<string, unknown>];
/** The memory routes: the view, changed by what the page posts */
function memory(start = VIEW()) {
  const v = start;
  const posts: Post[] = [];
  return {
    v,
    posts,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/botmemory")) return undefined;
      const b = (body ?? {}) as Record<string, unknown>;
      if (!post) return structuredClone(v);
      posts.push([path, b]);
      if (path.endsWith("/forget")) {
        const bot = v.bots.find((x) => x.bot === b.bot);
        if (bot) bot.moments = bot.moments.filter((x) => !(x.kind === b.kind && x.first === b.first));
      } else if (path.endsWith("/clear") && !b.server) {
        v.bots = b.bot ? v.bots.filter((x) => x.bot !== b.bot) : [];
      } else if (path.endsWith("/switch")) {
        if (b.server) v.servers = v.servers.map((s) => (s.id === b.server ? { ...s, on: b.on as boolean } : s));
        else v.on = b.on as boolean;
        return { ok: true, on: b.on, how: b.server ? "live" : "saved" };
      }
      return { ok: true };
    },
  };
}

/** Your game's Bots page on its Memory tab, as Jump to and the links open it */
async function openMemory(page: Page, f: ReturnType<typeof memory>, slow: Record<string, number> = {}) {
  const r = await open(page, { section: "bots", handle: f.handle, slow });
  await page.getByRole("tab", { name: "Memory" }).click();
  await expect(page.getByRole("heading", { name: "Bots that remember you" })).toBeVisible();
  return r;
}
const rows = (page: Page) => page.locator(".bm-row");
const row = (page: Page, bot: string) => page.locator(".bm-row").filter({ has: page.locator(".bm-row-name b", { hasText: new RegExp(`^${bot}$`) }) });
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1);

/** A picture at each of the four sizes */
async function shots(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  const was = page.viewportSize()!;
  for (const [w, h] of [[1440, 900], [1280, 800], [1024, 680], [390, 844]]) {
    await page.setViewportSize({ width: w, height: h });
    await page.waitForTimeout(250);
    expect(await noSideScroll(page), `${name} scrolls sideways at ${w}`).toBe(true);
    await picture(page, `botmemory-${name}-${h}`);
  }
  await page.setViewportSize(was);
}

test("80 bots: the switch first, compact rows newest first, 20 at a time, collapsed", async ({ page }) => {
  const f = memory();
  const { errors } = await openMemory(page, f);
  await expect(page.getByRole("tab", { name: "Memory" })).toHaveAttribute("aria-selected", "true");
  // the switch comes first, with the line about servers
  const sw = page.locator(".bm-settings");
  await expect(sw.getByRole("switch", { name: "Bots remember you" })).toBeVisible();
  await expect(sw).toContainText("Your servers' bots remember players too: set it in each server");
  await expect(page.locator(".bm-bots-head")).toContainText("80 bots remember something about you.");
  await expect(rows(page)).toHaveCount(20);
  await expect(page.locator(".bm-more")).toContainText("Showing 20 of 80");
  // newest first: Nap, Mira, Kettle (last played), then Bandit by its newest moment
  await expect(rows(page).locator(".bm-row-name b").first()).toHaveText("Nap");
  const nap = row(page, "Nap");
  await expect(nap).toContainText('calls you "clutch god"');
  await expect(nap.locator(".bm-feel")).toHaveText("Likes you");
  await expect(nap.locator(".bm-count")).toHaveText("3 memories · 1 bad");
  await expect(nap.locator(".bm-last")).toContainText("last played");
  await expect(row(page, "Kettle").locator(".bm-count")).toHaveText("No moments yet");
  await expect(row(page, "Bandit").locator(".bm-feel")).toHaveText("Just met");
  // collapsed by default
  await expect(page.locator(".bm-row-body")).toHaveCount(0);
  await expect(nap.getByRole("button").first()).toHaveAttribute("aria-expanded", "false");
  await shots(page, "list");
  await page.getByRole("button", { name: "Show 20 more" }).click();
  await expect(rows(page)).toHaveCount(40);
  await expect(page.locator(".bm-more")).toContainText("Showing 40 of 80");
  expect(errors).toEqual([]);
});

test("search and filters find a bot among 80", async ({ page }) => {
  const f = memory();
  await openMemory(page, f);
  const find = page.getByRole("searchbox", { name: "Find a bot" });
  await find.fill("mira");
  await expect(rows(page)).toHaveCount(1);
  await find.fill("tk guy");
  await expect(rows(page).first()).toContainText('calls you "tk guy"');
  await find.fill("zzz");
  await expect(page.getByText('No bot called "zzz" remembers you.')).toBeVisible();
  await find.fill("");
  const filters = page.getByRole("group", { name: "Show" });
  await filters.getByRole("button", { name: "Doesn't like you" }).click();
  await expect(filters.getByRole("button", { name: "Doesn't like you" })).toHaveAttribute("aria-pressed", "true");
  const feels = await page.locator(".bm-row .bm-feel").allTextContents();
  expect(feels.length).toBeGreaterThan(3);
  expect(feels.every((x) => x === "Doesn't like you much" || x === "Can't stand you"), feels.join(", ")).toBe(true);
  await filters.getByRole("button", { name: "Has bad memories" }).click();
  const counts = await page.locator(".bm-row .bm-count").allTextContents();
  expect(counts.every((x) => / bad$/.test(x)), counts.join(", ")).toBe(true);
  await filters.getByRole("button", { name: "Likes you" }).click();
  expect((await page.locator(".bm-row .bm-feel").allTextContents()).every((x) => x === "Likes you" || x === "Really likes you")).toBe(true);
});

test("a row opens inline: memories by kind, Forget one (asked, spinner), Forget me", async ({ page }) => {
  const f = memory();
  await openMemory(page, f, { "/api/botmemory/forget": 900, "/api/botmemory/clear": 700 });
  const nap = row(page, "Nap");
  await nap.locator(".bm-row-head").click();
  await expect(nap.locator(".bm-row-head")).toHaveAttribute("aria-expanded", "true");
  const body = nap.locator(".bm-row-body");
  await expect(body.locator(".bm-group h4")).toHaveText(["Clutches", "Promises", "Teamkills"]);
  await expect(body).toContainText("You clutched a 1v3 with Nap on your side on inferno");
  await expect(body).toContainText("more than once");
  await expect(body).toContainText("You promised Nap a drop on dust2 and gave it");
  await expect(body).toContainText("Nap likes you · 4 days together · killed you 3 times · you killed them 7 times");
  await expect(body.locator(".bm-moment.bad")).toContainText("a bad one: fades in 6 days");
  await expect(body.locator(".bm-card-foot")).toContainText("Nap forgets everything about you: moments, nickname and how they feel about you.");
  await shots(page, "open");
  const tk = body.locator(".bm-moment", { hasText: "You teamkilled Nap" });
  await tk.getByRole("button", { name: "Forget" }).click();
  await expect(page.getByRole("alertdialog")).toContainText('Nap forgets this for good: "You teamkilled Nap on dust2". The bot\'s other memories stay.');
  await page.getByRole("alertdialog").getByRole("button", { name: "Forget it" }).click();
  await expect(tk.getByRole("button", { name: "Forgetting…" })).toBeDisabled();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/forget", { bot: "Nap", kind: "tk", first: NOW - 2 * DAY }]);
  await expect(body.locator(".bm-moment")).toHaveCount(2);
  await expect(nap.locator(".bm-count")).toHaveText("2 memories");
  // opening another row closes this one
  await row(page, "Mira").locator(".bm-row-head").click();
  await expect(page.locator(".bm-row-body")).toHaveCount(1);
  await row(page, "Mira").getByRole("button", { name: "Forget me" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("Mira forgets everything about you for good");
  await page.getByRole("alertdialog").getByRole("button", { name: "Forget me" }).click();
  await expect(row(page, "Mira").getByRole("button", { name: "Forgetting…" })).toBeVisible();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/clear", { bot: "Mira" }]);
  await expect(row(page, "Mira")).toHaveCount(0);
  await expect(page.locator(".bm-bots-head")).toContainText("79 bots");
});

test("the switch (Saving…) and Clear all", async ({ page }) => {
  const f = memory();
  await openMemory(page, f, { "/api/botmemory/switch": 800, "/api/botmemory/clear": 600 });
  const mine = page.locator(".bm-settings").getByRole("switch", { name: "Bots remember you" });
  await expect(mine).toHaveAttribute("aria-checked", "true");
  await mine.click();
  await expect(page.locator(".bm-settings")).toContainText("Saving…");
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/switch", { on: false }]);
  await expect(mine).toHaveAttribute("aria-checked", "false");
  await page.locator(".bm-danger").getByRole("button", { name: "Clear all" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Clear all" }).click();
  await expect(page.locator(".bm-danger").getByRole("button", { name: "Clearing…" })).toBeVisible();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/clear", {}]);
  await expect(page.locator(".bm-empty")).toContainText("No bot remembers anything about you yet.");
  await shots(page, "empty");
});

test("ways in: Jump to and Bots › AI & voice open Bots › Memory; no Library row", async ({ page }) => {
  const f = memory();
  await open(page, { section: "play", handle: f.handle });
  await expect(page.locator("aside")).not.toContainText("What bots remember");
  await page.locator(".jump-btn").click();
  const jump = page.getByRole("dialog", { name: "Jump to" });
  await jump.getByRole("combobox").fill("forget");
  await expect(jump.getByRole("option").first()).toContainText("Bot memory");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("tab", { name: "Memory" })).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("heading", { name: "Bots that remember you" })).toBeVisible();
  // from AI & voice's How bots respond
  await page.getByRole("tab", { name: "AI & voice" }).click();
  const link = page.locator(".bm-link-line").getByRole("button", { name: "What bots remember" });
  await link.scrollIntoViewIfNeeded();
  await link.click();
  await expect(page.getByRole("tab", { name: "Memory" })).toHaveAttribute("aria-selected", "true");
});

test("Settings › Privacy: the switch and the way to Bots › Memory", async ({ page }) => {
  resetFake();
  const f = memory();
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const url = new URL(r.request().url());
    const post = r.request().method() === "POST";
    const body = post ? (r.request().postDataJSON() as Record<string, unknown> | null) : null;
    const own = f.handle(url.pathname, post, body);
    return r.fulfill({ json: own ?? answer(url.pathname, post, body, null) ?? {} });
  });
  await page.addInitScript(() => (localStorage.setItem("ls.section", "settings"), localStorage.setItem("ls-seen-version", "2.0.0"), localStorage.setItem("ls.navMoved", "done")));
  await page.goto("/");
  await page.locator(".settings-nav").getByRole("button", { name: /^Privacy/ }).click();
  const box = page.locator("#settings-privacy");
  await expect(box).toContainText("Every bot's memories of you, one by one");
  await expect(box.getByRole("switch", { name: "Bots remember you" })).toHaveAttribute("aria-checked", "true");
  await box.getByRole("button", { name: "See what bots remember" }).click();
  await expect(page.getByRole("tab", { name: "Memory" })).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("heading", { name: "Bots that remember you" })).toBeVisible();
});

/** The whole fake app (fake-app/fake-api.ts), with some answers of a test's own */
async function fakeApp(page: Page, own: (path: string, post: boolean, body: Record<string, unknown> | null, target: string | null) => Promise<unknown> | unknown) {
  resetFake();
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    const body = post ? (req.postDataJSON() as Record<string, unknown> | null) : null;
    const target = (await req.headerValue("x-target")) || null;
    const mine = await own(url.pathname, post, body, target === "local" ? null : target);
    return r.fulfill({ json: mine ?? answer(url.pathname, post, body, target === "local" ? null : target) ?? {} });
  });
  await page.addInitScript(() => {
    if (sessionStorage.getItem("ls-test-init")) return;
    sessionStorage.setItem("ls-test-init", "1");
    localStorage.setItem("ls.section", "play");
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
  });
  await page.goto("/");
  await expect(page.locator(".shell")).toBeVisible();
}
async function openServer(page: Page, name: string) {
  const host = page.locator("aside .hub-head", { hasText: "Host" });
  if (!(await page.locator("aside .side-server").first().isVisible().catch(() => false))) await host.click();
  await page.locator("aside .side-server", { hasText: name }).click();
  await expect(page.locator(".server-title")).toContainText(name);
}

test("a hosted server's own switch and Clear, in its AI & voice tab", async ({ page }) => {
  const f = memory();
  await fakeApp(page, async (path, post, body) => {
    if (post && path.startsWith("/api/botmemory")) await new Promise((d) => setTimeout(d, 600));
    return f.handle(path, post, body);
  });
  await openServer(page, "Dust2 only");
  await page.getByRole("group", { name: "Dust2 only sections" }).getByRole("button", { name: "Game" }).click();
  await page.getByRole("tab", { name: "AI & voice", exact: true }).click();
  const box = page.locator(".bm-server-box");
  await expect(box).toContainText("Bots on this server remember its players by their Steam ID");
  await box.scrollIntoViewIfNeeded();
  await shots(page, "server");
  const sw = box.getByRole("switch", { name: "Bots remember players on Dust2 only" });
  await expect(sw).toHaveAttribute("aria-checked", "true");
  await sw.click();
  await expect(box).toContainText("Saving…");
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/switch", { on: false, server: "s1" }]);
  await expect(sw).toHaveAttribute("aria-checked", "false");
  await box.getByRole("button", { name: "Clear" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("The bots on Dust2 only forget everything about every player there, for good.");
  await page.getByRole("alertdialog").getByRole("button", { name: "Clear" }).click();
  await expect(box.getByRole("button", { name: "Clearing…" })).toBeVisible();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/clear", { server: "s1" }]);
});

const here = dirname(fileURLToPath(import.meta.url));
const PEOPLE = {
  game: "cstrike",
  people: { archetypes: [{ name: "joker", weight: 10, letter: "c", style: "-", fixed: [], group: "" }], weights: [], conflicts: [] },
  problems: [], names: ["Nap", "Gravel", "Zed"], regulars: [], newBeside: false, canRestore: false,
  catalog: { traits: [], hobbies: [], letters: [] },
};

test("Bot people: a regular and a bot friend who remember you show it, opened in place", async ({ page }) => {
  const f = memory();
  const friends = JSON.parse(readFileSync(join(here, "fixtures", "botfriends", "list.json"), "utf8"));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    const post = r.request().method() === "POST";
    const own = f.handle(path, post, post ? r.request().postDataJSON() : null);
    if (own !== undefined) return r.fulfill({ json: own });
    if (path === "/api/botfriends") return r.fulfill({ json: friends });
    if (path === "/api/tools/people") return r.fulfill({ json: PEOPLE });
    if (path === "/api/tools/people/check") return r.fulfill({ json: { problems: [], who: [] } });
    return r.fulfill({ json: {} });
  });
  await page.goto("/tools-dev.html?open=people");
  await page.getByRole("button", { name: "Regulars' names", exact: true }).click();
  const nap = page.locator(".pp-name-row", { hasText: "Nap" });
  await expect(nap.getByRole("button", { name: "Remembers you: 3 memories" })).toBeVisible();
  // (a name no bot remembers you by: nothing)
  await expect(page.locator(".pp-name-row", { hasText: "Zed" }).locator(".bm-inline")).toHaveCount(0);
  await nap.getByRole("button", { name: "Remembers you: 3 memories" }).click();
  await expect(nap).toContainText("You clutched a 1v3 with Nap on your side on inferno");
  await expect(nap.getByRole("button", { name: "Forget me" })).toBeVisible();
  await shots(page, "people-names");
  await page.getByRole("button", { name: "Bot friends", exact: true }).click();
  const card = page.locator(".bf-card", { hasText: "Mira" });
  await card.getByRole("button", { name: "Remembers you: 2 memories" }).click();
  await expect(card).toContainText("You promised Mira a drop on aztec and never gave it");
  await expect(card.getByRole("button", { name: "Hide what Mira remembers" })).toHaveAttribute("aria-expanded", "true");
});

test("a hosted server's Base Builder rules: Bring my saved bases, Saving… while it goes", async ({ page }) => {
  resetFake();
  const posts: Post[] = [];
  let on = true;
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    const body = post ? (req.postDataJSON() as Record<string, unknown> | null) : null;
    const target = (await req.headerValue("x-target")) || null;
    if (url.pathname === "/api/basebuilder/play-bases") {
      if (post) {
        posts.push([url.pathname, body ?? {}]);
        await new Promise((d) => setTimeout(d, 700));
        on = !!body?.on;
        return r.fulfill({ json: { ok: true, on, onServer: on ? 3 : 0 } });
      }
      return r.fulfill({ json: { ok: true, on, count: 3, maps: [{ map: "bb_dust", bases: ["Corner", "Tunnel"] }, { map: "bb_castle", bases: ["Keep"] }], onServer: on ? 3 : 0 } });
    }
    const a = answer(url.pathname, post, body, target === "local" ? null : target) as Record<string, unknown> | null;
    // the server plays Base Builder, with its build time on Rules
    if (url.pathname === "/api/state" && target === "s1" && a && (a as { online?: boolean }).online) {
      const v = structuredClone(a) as { modes: object[]; state: Record<string, unknown>; settings: object[] };
      v.modes = [...v.modes, { id: "basebuilder", name: "Base Builder", desc: "Build a base, survive the zombies.", flags: "", own: true }];
      v.state = { ...v.state, mode: "basebuilder", map: "bb_dust" };
      v.settings = [...v.settings, { cvar: "bb_build_time", name: "Build time", cat: 2, scope: 2, value: "90", values: "45 90 145", labels: "45s|90s|145s", visible: 1 }];
      return r.fulfill({ json: v });
    }
    return r.fulfill({ json: a ?? {} });
  });
  await page.addInitScript(() => {
    if (sessionStorage.getItem("ls-test-init")) return;
    sessionStorage.setItem("ls-test-init", "1");
    localStorage.setItem("ls.section", "play");
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
  });
  await page.goto("/");
  await expect(page.locator(".shell")).toBeVisible();
  const host = page.locator("aside .hub-head", { hasText: "Host" });
  if (!(await page.locator("aside .side-server").first().isVisible().catch(() => false))) await host.click();
  await page.locator("aside .side-server", { hasText: "Dust2 only" }).click();
  await expect(page.locator(".server-title")).toContainText("Dust2 only");
  await page.getByRole("group", { name: "Dust2 only sections" }).getByRole("button", { name: "Game" }).click();
  await page.getByRole("tab", { name: "Rules", exact: true }).click();
  await expect(page.getByRole("tab", { name: "Base Builder" })).toHaveAttribute("aria-selected", "true");
  const box = page.locator(".play-bases");
  await expect(box).toContainText("Bring my saved bases");
  await expect(box).toContainText("The Base Builder bases you saved in Play (/savebase) go to this server too");
  await expect(box).toContainText("You have 3 saved bases in Play (bb_dust and bb_castle). 3 are on this server now.");
  await shots(page, "server-bases");
  await box.getByRole("switch", { name: "Bring my saved bases" }).click();
  await expect(box).toContainText("Saving…");
  await expect.poll(() => posts.at(-1)).toEqual(["/api/basebuilder/play-bases", { server: "s1", on: false }]);
  await expect(box.getByRole("switch", { name: "Bring my saved bases" })).toHaveAttribute("aria-checked", "false");
});
