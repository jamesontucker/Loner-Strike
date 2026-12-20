// Career flow audit D's fixes (loner-strike-bench/ux-sweep/UX-d.md): P1 the night's three ways on
// the first screen and a Coach's own line, P2 a co-op night's page leads with the co-op card and
// Needs you says so, P3 Hardcore's real rule in New career, P7 a dead bot caller in the overlay and
// the call box, P8 the first-week guide in the order it happens. Every request is faked
// (tests/bots.config.ts: at 1440x900 and 1024x680). LS_SHOTS=<folder>: also takes pictures.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { MAPS, open, shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
type V = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
const fixture = (name: string): V => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `career-uxd-${name}`);
const ID = "c-20430-1";

/** one career's answers: the list, the view (changed with `set`), and what's posted */
function career(start: V, more: (path: string, post: boolean, body: unknown) => unknown = () => undefined) {
  let view = start;
  const posts: [string, unknown][] = [];
  return {
    posts,
    set: (v: V) => (view = v),
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      const own = more(path, post, body);
      if (own !== undefined) return own;
      if (path === "/api/career") return fixture("list");
      if (path === "/api/career/world") return fixture("world");
      if (path === "/api/career/hall") return { hall: [] };
      if (path.endsWith("/call")) return { ok: true };
      return structuredClone(view);
    },
  };
}
const inside = (page: Page, tab: string, guide = false) =>
  page.addInitScript(
    ([tab, guide, id]) => {
      if (window.top !== window || sessionStorage.getItem("t.init")) return;
      sessionStorage.setItem("t.init", "1");
      localStorage.setItem("ls.career.inside", "1");
      localStorage.setItem("ls.career", id);
      localStorage.setItem("ls.career.tab", tab);
      if (!guide) localStorage.setItem("ls.career.guide.off", JSON.stringify([id]));
    },
    [tab, guide, ID] as const,
  );
/** the whole element inside the window, no scrolling */
const inView = (page: Page, sel: string) =>
  page.locator(sel).first().evaluate((el) => {
    const r = el.getBoundingClientRect();
    return r.top >= 0 && r.bottom <= window.innerHeight && r.left >= 0 && r.right <= window.innerWidth;
  });

test("P1: the night's Play it, Watch and Let bots play are on the first screen, under the vs line", async ({ page }) => {
  const c = career(fixture("answered"));
  await inside(page, "night");
  const { errors } = await open(page, { section: "career", handle: c.handle, game_open: true });
  const go = page.locator(".wk-stage [data-night-go]");
  await expect(go.getByRole("button", { name: "Play it", exact: true })).toBeVisible();
  await expect(go.getByRole("button", { name: "Watch" })).toBeVisible();
  await expect(go.getByRole("button", { name: "Let bots play" })).toBeVisible();
  expect(await inView(page, ".wk-stage [data-night-go]")).toBe(true);
  expect(await inView(page, ".wk-stage .wk-golive-note")).toBe(true);
  await expect(page.locator(".wk-stage .wk-golive-note")).toHaveText(/You're one of the five/);
  // (the server box keeps its log only)
  await expect(page.locator(".wk-three-night [data-night-go]")).toHaveCount(0);
  await shot(page, "night");
  expect(errors).toEqual([]);
});

test("P1: a Coach's night says what Watch and Let bots play do for a coach, not 'one of the five'", async ({ page }) => {
  const v = fixture("answered");
  v.role.kind = "coach";
  if (v.next) v.next.you_play = false;
  const c = career(v);
  await inside(page, "night");
  await open(page, { section: "career", handle: c.handle, game_open: true });
  const go = page.locator(".wk-stage [data-night-go]");
  await expect(go.getByRole("button", { name: "Watch" })).toBeVisible();
  await expect(go.getByRole("button", { name: "Play it", exact: true })).toHaveCount(0);
  await expect(page.locator(".wk-stage .wk-golive-note")).toHaveText(/^You're the coach: Watch puts you on the side/);
  await expect(page.locator(".wk-nightpage")).not.toContainText("You're one of the five");
});

/** a fresh career with co-op on and Kev, a friend, in tonight's five (the co-op panel as coop/mod.rs answers) */
function coopCareer() {
  const v = fixture("fresh");
  v.career.coop = { on: true };
  v.career.players = v.career.players.map((p: V) => (p.id === "squishy" ? { ...p, bench: true } : p));
  v.career.players.push({ id: "coop-m1", name: "Kev", clan: v.career.clan.id, pos: "entry", stats: { aim: 60, reflexes: 55, nerve: 50, teamwork: 50, aggression: 70, utility: 45 }, gun: "ak47", age: 24, region: "uk", feel: 0, morale: 0, bench: false, memories: [], coop: "m1" });
  const friend = { id: "m1", name: "Kev", steam: true, player: { id: "coop-m1", name: "Kev", game_name: "[bH]Kev", pos: "entry", gun: "ak47", age: 24, region: "uk", bench: false, human: true, form: "steady" }, seen: Math.floor(Date.now() / 1000) - 10, online: true, officer: false, version: "2.0.0", added: "2026-12-10 20:00", ready: null, measured: null };
  const hv = {
    on: true, host: "Gizmo", settings: { wait: 3, pings: false, balance: true, binding: false, spectators: false, port: 27015, game_address: "" },
    friends: [friend], invites: [], max_friends: 4, people: 2, cap: 10, reach: { addresses: ["203.0.113.40"], port: 27030 }, ready: null as V | null, server: null,
    balance: { shift: 0, why: null, expected: null, start_up: false, started_up: false }, votes: [], suggestions: [], offnights: [], former: [],
  };
  return career(v, (path, post, body) => {
    if (!path.endsWith("/coop")) return undefined;
    if (post && (body as V).do === "ready-start") hv.ready = { night: (body as V).night, since: Math.floor(Date.now() / 1000), due: 0, late: false, missing: [] };
    return post ? { ok: true } : hv;
  });
}

test("P2: a co-op night's page leads with the co-op card; the solo three say they play without your friends", async ({ page }) => {
  const c = coopCareer();
  await inside(page, "night");
  const { errors } = await open(page, { section: "career", handle: c.handle, game_open: true });
  const go = page.locator(".wk-stage [data-night-go]");
  const card = go.locator("[data-coop-tonight]");
  await expect(card).toContainText("1 friend is in the five tonight");
  await expect(go.locator("[data-solo-ways]")).toHaveText("Or without your friends, as a night of your own:");
  // (the co-op start is the main button, the solo Play it isn't)
  await expect(go.getByRole("button", { name: "Play it", exact: true })).not.toHaveClass(/wk-go/);
  expect(await inView(page, ".wk-stage [data-coop-tonight]")).toBe(true);
  await card.getByRole("button", { name: "Start the ready check" }).click();
  await expect.poll(() => c.posts.find(([p, b]) => p.endsWith("/coop") && (b as V).do === "ready-start")?.[1]).toMatchObject({ night: "scrim1" });
  // (the ready list grows the stage: the card and the solo three are never clipped by it)
  await expect(card.locator("[data-coop-ready]")).toBeVisible({ timeout: 8000 });
  const inStage = await page.evaluate(() => {
    const st = document.querySelector(".wk-stage")!.getBoundingClientRect();
    return [...document.querySelectorAll(".wk-stage [data-coop-tonight], .wk-stage [data-solo-ways], .wk-stage [data-night-go] .wk-btn")].every((e) => {
      const r = e.getBoundingClientRect();
      return r.top >= st.top && r.bottom <= st.bottom;
    });
  });
  expect(inStage).toBe(true);
  await shot(page, "coop-night");
  expect(errors).toEqual([]);
});

test("P2: Needs you says a friend is in tonight's five, and Open tonight goes to the night's page", async ({ page }) => {
  const c = coopCareer();
  await inside(page, "week");
  await open(page, { section: "career", handle: c.handle, game_open: true });
  const row = page.locator(".hm-needs [data-need=coop]");
  await expect(row).toContainText("Co-op tonight: Kev is in the five");
  await expect(row).toContainText("Start the ready check on tonight's page first.");
  await shot(page, "coop-home");
  await row.getByRole("button", { name: "Open tonight" }).click();
  await expect(page.locator(".wk-stage [data-coop-tonight]")).toBeVisible();
});

test("P2: co-op off, no Co-op tonight row and no co-op card", async ({ page }) => {
  const c = career(fixture("answered"));
  await inside(page, "night");
  await open(page, { section: "career", handle: c.handle, game_open: true });
  await expect(page.locator(".wk-stage [data-night-go]").getByRole("button", { name: "Play it", exact: true })).toHaveClass(/wk-go/);
  await expect(page.locator("[data-solo-ways]")).toHaveCount(0);
  await page.locator(".career-menu .career-menu-item").filter({ hasText: /^\s*Home\s*\d*\s*$/ }).first().click();
  await expect(page.locator(".hm-needs [data-need=coop]")).toHaveCount(0);
});

test("P3: New career's Hardcore says how a clan really dies", async ({ page }) => {
  const c = career(fixture("fresh"), (path) => (path === "/api/career" ? { careers: [] } : path === "/api/career/league-template" ? fixture("league-template") : undefined));
  await open(page, { section: "career", handle: c.handle });
  await page.getByRole("button", { name: "Start your first career" }).click();
  await page.getByRole("button", { name: "Set it up yourself" }).click();
  await page.getByRole("navigation", { name: "New career steps" }).getByRole("button", { name: "3. How it plays" }).click();
  await page.getByRole("radio", { name: /^Hardcore/ }).or(page.getByRole("button", { name: /^Hardcore/ })).first().click();
  const note = page.locator(".rooms-note").filter({ hasText: "One career, saved after every step" }).first();
  await expect(note).toContainText("5 match weeks of one season with the bills unpaid and still broke when it ends");
  await expect(note).toContainText("three of the four who play with you leaving in one off-season");
  await expect(page.locator(".content")).not.toContainText("broke a whole season");
});

/** the overlay window over a Career night where Celery calls, his live state from the night's feed */
async function overlay(page: Page, celeryAlive: boolean, posts: [string, Record<string, unknown>][]) {
  const view = fixture("calling");
  const feed = { ok: true, on: true, phase: "live", round: 7, maxrounds: 12, half: 2, score: [4, 3], players: [{ n: 3, id: "celery", name: "[bH]Celery", clan: 0, bot: true, side: "CT", alive: celeryAlive, hp: celeryAlive ? 100 : 0, x: null, y: null, z: null, yaw: null, k: 2, d: 3 }], kills: [], last: 0 };
  const handle = (path: string) => {
    if (path === "/api/career") {
      const l = fixture("list");
      l.careers.forEach((x: V) => (x.tonight = true));
      return l;
    }
    if (path.endsWith("/live")) return feed;
    if (path.endsWith("/call")) return { ok: true };
    if (path.startsWith("/api/career/")) return view;
    if (path === "/api/app/overlay/settings") return { borderless: false, menu: true, key_on: true, key: "f9", keys: ["f9"], conflict: null, fullscreen: false, told_fullscreen: false };
    if (path === "/api/app/overlay") return { ok: true, open: true, pinned: false };
    if (path === "/api/cmd" || path === "/api/scrim/action") return { ok: true, output: [] };
    return undefined;
  };
  const me = { uid: 2, name: "you", team: "CT", bot: 0, alive: 1, hp: 100, armor: 100, money: 4750, frags: 4, deaths: 1, god: 0, noclip: 0, frozen: 0, host: 1 };
  await page.setViewportSize({ width: 440, height: 720 });
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "night")));
  await open(page, { section: "career", live: true, maps: MAPS, players: [me], state: { lsc: 1 }, handle, posts, query: "overlay=1" });
  return page.locator(".ovwin .ovp");
}

test("P7: a dead bot caller: the overlay says so, and the call box says his answer waits for the next round", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const panel = await overlay(page, false, posts);
  await expect(panel.locator(".ovd [data-caller-down]")).toHaveText(/dead: a suggestion waits for the next round/, { timeout: 8000 });
  await panel.getByRole("button", { name: "Suggest a plan" }).click();
  await expect(panel.locator("[data-caller-down]").last()).toHaveText("Celery is dead. Your suggestion gets an answer when the next round starts.");
  await expect(panel.getByRole("button", { name: /^Suggest it to/ })).toHaveCount(0);
  await panel.getByRole("combobox", { name: "Plan" }).fill("Rush B");
  await panel.getByRole("button", { name: "Suggest it for the next round" }).click();
  await expect.poll(() => posts.find(([p]) => p.endsWith("/call"))?.[1]).toMatchObject({ how: "suggest", plan: "Rush B" });
  await expect(page.getByText("Suggested Rush B. Celery is dead: the answer comes in the game's chat when the next round starts.")).toBeVisible();
  await shot(page, "overlay-caller-dead");
});

test("P7: a living caller is suggested to by name, as before", async ({ page }) => {
  const panel = await overlay(page, true, []);
  await panel.getByRole("button", { name: "Suggest a plan" }).click();
  await expect(panel.getByRole("button", { name: "Suggest it to Celery" })).toBeVisible({ timeout: 8000 });
  await expect(panel.locator("[data-caller-down]")).toHaveCount(0);
});

test("P8: the guide in the order it happens: after the first result, answering is step 6 of 7, not step 2 again", async ({ page }) => {
  const c = career(fixture("fresh"));
  await inside(page, "week", true);
  await open(page, { section: "career", handle: c.handle, game_open: true });
  const bar = page.locator(".hm-guide");
  await expect(bar).toContainText(/step 1 of 7/i);
  await expect(bar.locator(".hm-guide-steps li")).toHaveText(["Meet your clan", "🔒 Look round the Locker room", "🔒 Get ready for your first scrim", "🔒 Play it, watch it, or let bots play", "🔒 Read the result", "🔒 Answer the Locker room", "🔒 Your first match night"]);
  // the scrim played; the result opens by itself, its Next, then the answers are step 6
  await page.evaluate(() => localStorage.setItem("ls.career.guide.done", JSON.stringify(["c-20430-1:team", "c-20430-1:locker"])));
  c.set(fixture("after-scrim"));
  await page.reload();
  await page.locator(".career-menu").waitFor();
  await page.evaluate(() => {
    history.pushState({ ls: 1, section: "career", server: null, career: "result" }, "");
    dispatchEvent(new PopStateEvent("popstate", { state: history.state }));
  });
  await expect(bar).toContainText(/step 5 of 7/i);
  await bar.getByRole("button", { name: /^Next/ }).click();
  await expect(bar).toContainText(/step 6 of 7 · Answer the Locker room/i);
  await expect(bar).not.toContainText(/step 2 of/i);
  // (the step list: step 2 stays Look round, done)
  await expect(bar.locator(".hm-guide-steps li").nth(1)).toHaveText("Look round the Locker room");
  await shot(page, "guide-answer");
  await bar.getByRole("button", { name: "Open the Locker room" }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "locker");
  // (answering ticks it: no Next on this step)
  await expect(bar.getByRole("button", { name: /^Next/ })).toHaveCount(0);
  // answered: the match night is the step, and nothing went back to an earlier step
  c.set(fixture("answered"));
  await page.reload();
  await expect(bar).toContainText(/step 7 of 7/i);
});

test("P8: the guide's Get ready step opens Get ready on its first step, and a scrim's breadcrumb says Practice", async ({ page }) => {
  const c = career(fixture("fresh"));
  await page.addInitScript(() => window.top === window && localStorage.setItem("ls.career.guide.done", JSON.stringify(["c-20430-1:team", "c-20430-1:locker"])));
  await inside(page, "week", true);
  await open(page, { section: "career", handle: c.handle });
  const bar = page.locator(".hm-guide");
  await bar.getByRole("button", { name: "Get ready for your first scrim" }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "lineup");
  await page.locator(".hm-rail button").filter({ hasText: /^\s*3\./ }).first().click();
  await expect(page.locator(".hm-rail button").filter({ hasText: /^\s*3\./ }).first()).toContainText("3. Practice");
  await expect(page.locator("nav.career-crumb")).toContainText("3. Practice");
});
