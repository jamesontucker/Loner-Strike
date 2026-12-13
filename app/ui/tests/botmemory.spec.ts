// What bots remember (views/botmemory, botmemory.rs) with every request faked (bots.config.ts): each
// bot's memories in plain words grouped by kind, forgetting one, "forget me", clear all, the switch
// (yours and each hosted server's, with its own clear), the slow actions' spinners, the ways in
// (Settings › Privacy, Bots › AI & voice, Jump to), and a hosted server's "Bring my saved bases"
// (savedbases.rs) on its Base Builder rules.
// LS_SHOTS=<folder>: pictures at 1440, 1280 x 800, 1024 x 680 and 390 wide.
import { expect, test, type Page } from "@playwright/test";
import { open, shot as picture } from "./app-fakes";
import { answer, resetFake } from "./fake-app/fake-api";

const NOW = Math.floor(Date.now() / 1000);
const DAY = 86400;
const m = (kind: string, map: string, daysAgo: number, good: boolean, o: object = {}) => ({ kind, good, map, first: NOW - daysAgo * DAY, last: NOW - daysAgo * DAY, strength: 2, detail: 0, until: NOW + (good ? 25 : 6) * DAY, text: "", ...o });
const VIEW = () => ({
  ok: true, game: true, on: true, you: "STEAM_0:1:42",
  bots: [
    { bot: "Nap", nickname: "clutch god", numbers: { feeling: 25, days: 4, killed_you: 3, you_killed: 7, last_seen: NOW - DAY, text: "" }, moments: [m("clutch", "de_inferno", 3, true, { detail: 3, last: NOW - DAY }), m("kept", "de_dust2", 1, true, { detail: 1 }), m("tk", "de_dust2", 2, false)] },
    { bot: "Mira", nickname: "", numbers: { feeling: -15, days: 2, killed_you: 5, you_killed: 1, last_seen: NOW - 2 * DAY, text: "" }, moments: [m("broke", "de_aztec", 2, false, { detail: 1 }), m("rude", "cs_office", 1, false)] },
    { bot: "Bandit", nickname: "stabby", numbers: null, moments: [m("knifed", "de_nuke", 1, false), m("knife", "de_nuke", 5, true), m("trade", "de_inferno", 4, true)] },
    { bot: "Kettle", nickname: "", numbers: { feeling: 35, days: 6, killed_you: 0, you_killed: 2, last_seen: NOW - 3 * DAY, text: "" }, moments: [] },
  ],
  servers: [{ id: "s1", name: "Dust2 only", remote: false, on: true }, { id: "s3", name: "Surf EU", remote: true, on: false }],
});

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

const openMemory = (page: Page, f: ReturnType<typeof memory>, slow: Record<string, number> = {}) => open(page, { section: "memory", handle: f.handle, slow });
const card = (page: Page, bot: string) => page.getByRole("listitem", { name: bot, exact: true });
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

test("each bot's memories in plain words, grouped by kind, with its nickname and how it feels", async ({ page }) => {
  const f = memory();
  const { errors } = await openMemory(page, f);
  await expect(page.getByRole("heading", { name: "What bots remember", level: 2 })).toBeVisible();
  await expect(page.locator(".bm-card")).toHaveCount(4);
  const nap = card(page, "Nap");
  await expect(nap).toContainText('calls you "clutch god"');
  await expect(nap).toContainText("Nap likes you · 4 days together · killed you 3 times · you killed them 7 times");
  // grouped: Clutches, Promises, Teamkills (in the page's order), each moment in words
  await expect(nap.locator(".bm-group h4")).toHaveText(["Clutches", "Promises", "Teamkills"]);
  await expect(nap).toContainText("You clutched a 1v3 with Nap on your side on inferno");
  await expect(nap).toContainText("more than once");
  await expect(nap).toContainText("You promised Nap a drop on dust2 and gave it");
  await expect(nap.locator(".bm-moment.bad")).toContainText("You teamkilled Nap on dust2");
  await expect(nap.locator(".bm-moment.bad")).toContainText("a bad one: fades in 6 days");
  await expect(card(page, "Mira")).toContainText("You promised Mira a drop on aztec and never gave it");
  await expect(card(page, "Mira")).toContainText("Mira doesn't like you much");
  await expect(card(page, "Bandit").locator(".bm-group h4")).toHaveText(["Trades", "Knife kills"]);
  await expect(card(page, "Kettle")).toContainText("No moments to tell, only the time you've played together.");
  await expect(card(page, "Kettle")).toContainText("Kettle really likes you · 6 days together · you killed them 2 times");
  await expect(card(page, "Kettle")).not.toContainText("killed you 0");
  // every option says what it does
  await expect(page.locator(".bm-switch")).toContainText("Off: nothing new is remembered or brought up");
  await expect(nap.locator(".bm-card-foot")).toContainText("Nap forgets everything about you: moments, nickname and how they feel about you.");
  await expect(page.locator(".bm-danger")).toContainText("Every bot in your game forgets everything about you, for good.");
  await expect(page.locator(".bm-servers-box")).toContainText("remember its players by their Steam ID");
  await shots(page, "page");
  expect(errors).toEqual([]);
});

test("forget one memory: asked first, a spinner while it goes, the rest stays", async ({ page }) => {
  const f = memory();
  await openMemory(page, f, { "/api/botmemory/forget": 900 });
  const nap = card(page, "Nap");
  const tk = nap.locator(".bm-moment", { hasText: "You teamkilled Nap" });
  await tk.getByRole("button", { name: "Forget" }).click();
  await expect(page.getByRole("alertdialog")).toContainText('Nap forgets this for good: "You teamkilled Nap on dust2". The bot\'s other memories stay.');
  await page.getByRole("alertdialog").getByRole("button", { name: "Forget it" }).click();
  await expect(tk.getByRole("button", { name: "Forgetting…" })).toBeDisabled();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/forget", { bot: "Nap", kind: "tk", first: NOW - 2 * DAY }]);
  await expect(nap.locator(".bm-moment")).toHaveCount(2);
  await expect(nap).not.toContainText("teamkilled");
  await expect(page.locator(".bm-card")).toHaveCount(4);
});

test("forget me for one bot, and clear all", async ({ page }) => {
  const f = memory();
  await openMemory(page, f, { "/api/botmemory/clear": 700 });
  await card(page, "Mira").getByRole("button", { name: "Forget me" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("Mira forgets everything about you for good");
  await page.getByRole("alertdialog").getByRole("button", { name: "Forget me" }).click();
  await expect(card(page, "Mira").getByRole("button", { name: "Forgetting…" })).toBeVisible();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/clear", { bot: "Mira" }]);
  await expect(card(page, "Mira")).toHaveCount(0);
  await page.locator(".bm-danger").getByRole("button", { name: "Clear all" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Clear all" }).click();
  await expect(page.locator(".bm-danger").getByRole("button", { name: "Clearing…" })).toBeVisible();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/clear", {}]);
  await expect(page.locator(".bm-empty")).toContainText("No bot remembers anything about you yet.");
  await shots(page, "empty");
});

test("the switch: yours and each server's, Saving… while it goes; a server's own clear", async ({ page }) => {
  const f = memory();
  await openMemory(page, f, { "/api/botmemory/switch": 800, "/api/botmemory/clear": 300 });
  const mine = page.locator(".bm-settings").getByRole("switch", { name: "Bots remember you" });
  await expect(mine).toHaveAttribute("aria-checked", "true");
  await mine.click();
  await expect(page.locator(".bm-settings")).toContainText("Saving…");
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/switch", { on: false }]);
  await expect(mine).toHaveAttribute("aria-checked", "false");
  const surf = page.locator(".bm-server", { hasText: "Surf EU" });
  await expect(surf).toContainText("Memory off");
  await surf.getByRole("switch", { name: "Bots remember players on Surf EU" }).click();
  await expect(surf).toContainText("Saving…");
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/switch", { on: true, server: "s3" }]);
  await expect(surf).toContainText("Bots remember players");
  const dust = page.locator(".bm-server", { hasText: "Dust2 only" });
  await dust.getByRole("button", { name: "Clear" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("The bots on Dust2 only forget everything about every player there, for good.");
  await page.getByRole("alertdialog").getByRole("button", { name: "Clear" }).click();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botmemory/clear", { server: "s1" }]);
});

test("easy to find: Settings › Privacy, Bots › AI & voice, Jump to", async ({ page }) => {
  const f = memory();
  // (Bots' AI & voice tab, where "Bots remember you" is)
  await open(page, { section: "bots", handle: f.handle });
  // Jump to (⌘K / Ctrl+K) finds it by what people would type
  await page.locator(".jump-btn").click();
  const jump = page.getByRole("dialog", { name: "Jump to" });
  await jump.getByRole("combobox").fill("forget");
  await expect(jump.getByRole("option").first()).toContainText("What bots remember");
  await page.keyboard.press("Escape");
  await page.getByRole("tab", { name: "AI & voice" }).click();
  const link = page.locator(".bm-link-line").getByRole("button", { name: "What bots remember" });
  await expect(link).toBeVisible();
  await link.scrollIntoViewIfNeeded();
  await shots(page, "bots-ai");
  await link.click();
  await expect(page.getByRole("heading", { name: "What bots remember", level: 2 })).toBeVisible();
});

test("Settings › Privacy: the switch and the way to the page", async ({ page }) => {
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
  await page.locator(".settings-jump").getByRole("button", { name: "Privacy" }).click();
  const box = page.locator("#settings-privacy");
  await expect(box).toContainText("Every bot's memories of you, one by one: forget one, have a bot forget you, or clear all.");
  await expect(box.getByRole("switch", { name: "Bots remember you" })).toHaveAttribute("aria-checked", "true");
  await box.scrollIntoViewIfNeeded();
  await shots(page, "settings-privacy");
  await box.getByRole("button", { name: "See what bots remember" }).click();
  await expect(page.getByRole("heading", { name: "What bots remember", level: 2 })).toBeVisible();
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
