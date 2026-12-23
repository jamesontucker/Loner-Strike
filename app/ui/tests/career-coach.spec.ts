// The coach (career/coach.rs, halftime.rs): his map on the result (where you died, where they did,
// a numbered pin where a note points), his notes in his own words when AI Conversation is on (the
// written note kept under them), and his half-time notes on the match page, in the overlay window
// and on its phone view. Every request is faked (bots.config.ts).
// LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { MAPS, open, shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `coach-${name}`);
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

type Note = { kind: string; key: string; args: Record<string, unknown>; rounds: number[]; replay: null; at?: number[]; said?: string };
type Night = { id: string; state: string; result?: { coach?: Note[] }; half?: unknown };

const NOTES: Note[] = [
  { kind: "keep", key: "coach.keepPlan", args: { plan: "Split A", won: 4, of: 5 }, rounds: [3, 7, 9, 12], replay: null },
  { kind: "cost", key: "coach.costPlaceAlone", args: { place: "Long A", count: 5, deaths: 14, alone: 4 }, rounds: [2, 4, 5, 8, 11], replay: null, at: [900, -400, 0] },
  { kind: "try", key: "coach.trySite", args: { site: "B", count: 6, of: 9, held: 2 }, rounds: [1, 2, 4, 6, 8, 10], replay: null },
];

/** the coach's map as halftime.rs answers it: deaths and kills in the picture's pixels, one pin */
const MAP = {
  ok: true, map: "de_dust2", w: 1024, h: 768, picture: "/api/tools/overview/de_dust2/preview.png?style=game&orient=north&marks=bomb,rescue&background=black",
  dots: [
    { round: 2, t: 41.2, fell: [610, 300], at: [640, 280], ours: true, of: "nap", by: "Kevin" },
    { round: 4, t: 55, fell: [620, 310], at: [640, 290], ours: true, of: "leek", by: "Kevin" },
    { round: 6, t: 50, fell: [300, 500], at: [320, 480], ours: false, of: "Kevin", by: "nap" },
  ],
  pins: [{ n: 1, kind: "cost", at: [615, 305] }],
};

/** a small map picture (the Radar maker's preview stands in) */
const PNG = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAgAAAAGCAIAAABxZ0isAAAAEUlEQVR4nGPQsJHDihgGUgIAJv8YYStMPGgAAAAASUVORK5CYII=", "base64");

function fakes(viewName: string, opts: { talk?: boolean; half?: boolean } = {}) {
  const view = fixture(viewName) as { talk?: boolean; career: { id: string; nights: Night[] } };
  view.talk = !!opts.talk;
  const w1 = view.career.nights.find((n) => n.id === "w1");
  if (w1?.result) w1.result.coach = structuredClone(NOTES);
  if (opts.half) {
    const on = view.career.nights.find((n) => n.state === "playing")!;
    on.half = { match: "m1", round: 6, score: [3, 3], map: "de_dust2", notes: structuredClone(NOTES) };
  }
  const posts: [string, unknown][] = [];
  return {
    view,
    posts,
    handle: (path: string, post: boolean, body: unknown) => {
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") {
        const l = fixture("list") as { careers: { tonight?: boolean }[] };
        const on = view.career.nights.some((n) => n.state === "playing");
        l.careers.forEach((c) => (c.tonight = on));
        return l;
      }
      if (path.includes("/coach-map/")) return MAP;
      if (path.endsWith("/preview.png")) return PNG;
      if (path.endsWith("/coach-say")) {
        const half = (body as { half: boolean }).half;
        return { ok: true, talk: true, said: half ? ["Split A works. Keep it.", "Long A eats us alive alone.", "They love B. Stack it."] : ["Split A is our bread and butter.", null, "Two on B, from the start."] };
      }
      if (path.startsWith("/api/career/")) return view;
      if (path === "/api/app/overlay/settings") return { borderless: false, menu: true, key_on: true, key: "f9", keys: ["f9"], conflict: null, fullscreen: false, told_fullscreen: false };
      if (path === "/api/app/phone") return { enabled: false };
      return undefined;
    },
  };
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
});

test("the result: the coach's map beside his notes, a pin where a note points, the deaths of the night", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "result"));
  const f = fakes("after-match");
  // (the map's picture is drawn on its first open: a few seconds here)
  const { errors } = await open(page, { section: "career", handle: f.handle, slow: { "/api/tools/overview/de_dust2/preview.png": 3000 } });
  const box = page.locator(".wk-coach-box");
  const map = box.locator("figure.cm");
  await expect(map).toBeVisible();
  // while it's drawn: a spinner and what's happening over the box, never a blank box
  const wait = map.locator(".cm-wait");
  await expect(wait).toHaveText("Drawing the map…");
  await expect(wait.locator(".spinner")).toBeVisible();
  await expect(map).toHaveAttribute("aria-busy", "true");
  await shot(page, "result-map-drawing");
  await expect(wait).toHaveCount(0, { timeout: 10000 });
  await expect(map).not.toHaveAttribute("aria-busy", "true");
  await expect(map.locator(".cm-us")).toHaveCount(2);
  await expect(map.locator(".cm-them")).toHaveCount(1);
  await expect(map.locator(".cm-pin")).toHaveCount(1);
  await expect(map.locator(".cm-pin text")).toHaveText("2");
  await expect(map.locator("image")).toHaveAttribute("href", MAP.picture);
  await expect(map.locator("figcaption")).toContainText("Your deaths");
  // the notes, worded from what happened
  const notes = box.locator(".wk-coach li");
  await expect(notes).toHaveCount(3);
  await expect(notes.nth(1)).toContainText("5 of your 14 deaths came at Long A, 4 of them with nobody close enough to trade.");
  await expect(notes.nth(2)).toContainText("On their T side they hit B in 6 of 9 rounds, and you held it 2 times.");
  // a note's rounds stand out on the map
  await notes.nth(1).hover();
  await expect(map.locator(".cm-us.off")).toHaveCount(0);
  await expect(map.locator(".cm-them.off")).toHaveCount(1);
  expect(await noSideScroll(page)).toBe(true);
  // (no AI Conversation: nobody asked the model)
  expect(f.posts.some(([p]) => p.endsWith("/coach-say"))).toBe(false);
  await shot(page, "result-map");
  expect(errors).toEqual([]);
});

test("a night that stopped twice: each stop says its try, and every try's calls count (winfix r65b)", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "result"));
  const f = fakes("after-match");
  const w1 = f.view.career.nights.find((n) => n.id === "w1") as Night & { stoplog?: unknown[]; result: { calls?: number[] } };
  const quit = { kind: "quit", reason: "quit", counts: true, lenient: false, forfeit: false, server: false, text: "You left the game." };
  // (both stops after round 1: try 1 left after it, try 2 in its own first round)
  w1.stoplog = [{ ...quit, at: 1765000600, rounds: 1, from_round: 2 }, { ...quit, at: 1765001200, rounds: 1, from_round: 2 }];
  // (the merged calls, as the app now keeps the second try's: two suggestions, one taken, one overrule)
  w1.result.calls = [2, 1, 1];
  const { errors } = await open(page, { section: "career", handle: f.handle });
  const stops = page.locator(".career-stops li");
  await expect(stops).toHaveCount(2);
  await expect(stops.nth(0)).toHaveText("Try 1, after round 1: you left (counted as leaving)");
  await expect(stops.nth(1)).toHaveText("Try 2, after round 1: you left (counted as leaving)");
  await expect(page.locator(".career-result")).toContainText("2 suggestions, 1 taken.");
  await shot(page, "result-two-stops");
  expect(errors).toEqual([]);
});

test("with AI Conversation the coach says his notes in his own words, the written note kept under", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "result"));
  const f = fakes("after-match", { talk: true });
  await open(page, { section: "career", handle: f.handle });
  await expect.poll(() => f.posts.find(([p]) => p.endsWith("/coach-say"))?.[1]).toEqual({ night: "w1", half: false });
  const notes = page.locator(".wk-coach-box .wk-coach li");
  await expect(notes.nth(0)).toContainText("Split A is our bread and butter.");
  await expect(notes.nth(0).locator(".cm-written")).toContainText("Split A won 4 of 5 rounds. Keep calling it.");
  // (the model didn't say the second: the written note stands, nothing under it)
  await expect(notes.nth(1)).toContainText("5 of your 14 deaths came at Long A");
  await expect(notes.nth(1).locator(".cm-written")).toHaveCount(0);
  await shot(page, "result-words");
});

test("the coach's own words stay with their night: another night under Other nights shows its own notes (U-058)", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "result"));
  const f = fakes("after-match", { talk: true });
  const scrim = f.view.career.nights.find((n) => n.id === "scrim1")!;
  scrim.result!.coach = [{ kind: "keep", key: "coach.keepPlan", args: { plan: "Rush B", won: 3, of: 4 }, rounds: [1, 2, 5], replay: null }];
  // (the model says w1's notes; scrim1's it can't: nothing said, so a later look asks again)
  const handle = f.handle;
  f.handle = (path: string, post: boolean, body: unknown) => {
    if (path.endsWith("/coach-say") && (body as { night: string }).night === "scrim1") {
      f.posts.push([path, body]);
      return { ok: true, talk: true, said: [null] };
    }
    return handle(path, post, body);
  };
  await open(page, { section: "career", handle: (p, post, body) => f.handle(p, post, body) });
  const notes = page.locator(".wk-coach-box .wk-coach li");
  await expect(notes.nth(0)).toContainText("Split A is our bread and butter.");
  const chips = page.locator(".wk-other-results");
  await chips.getByRole("button", { name: /Hiisi/ }).click();
  await expect(notes).toHaveCount(1);
  await expect(notes.nth(0)).toContainText("Rush B won 3 of 4 rounds. Keep calling it.");
  await expect(page.locator(".wk-coach-box")).not.toContainText("bread and butter");
  await expect.poll(() => f.posts.filter(([p, b]) => p.endsWith("/coach-say") && (b as { night: string }).night === "scrim1").length).toBe(1);
  // back to the match night: its words again, from the first answer (asked once)
  await chips.getByRole("button", { name: /Rampage Gaming/ }).click();
  await expect(notes.nth(0)).toContainText("Split A is our bread and butter.");
  expect(f.posts.filter(([p, b]) => p.endsWith("/coach-say") && (b as { night: string }).night === "w1").length).toBe(1);
  // and the scrim again: nothing was said last time, so it's asked again
  await chips.getByRole("button", { name: /Hiisi/ }).click();
  await expect.poll(() => f.posts.filter(([p, b]) => p.endsWith("/coach-say") && (b as { night: string }).night === "scrim1").length).toBe(2);
  await expect(page.locator(".wk-coach-box")).not.toContainText("bread and butter");
});

test("half-time: the match page shows the coach's notes from the first half", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "night"));
  const f = fakes("calling", { half: true });
  const { errors } = await open(page, { section: "career", handle: f.handle });
  const half = page.locator("[data-half-notes]").first();
  await expect(half).toBeVisible();
  await expect(half.locator("h4")).toContainText("Half-time: the coach");
  await expect(half.locator("h4")).toContainText("3 : 3 after 6 rounds");
  await expect(half.locator("li")).toHaveCount(3);
  await expect(half.locator("li").nth(0)).toContainText("Working");
  await expect(half.locator("li").nth(1)).toContainText("Hurting you");
  await expect(half.locator("li").nth(2)).toContainText("Next half");
  await expect(half).toContainText("From what happened in the first half");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "half-match");
  expect(errors).toEqual([]);
});

test("half-time in the overlay window: the Career tab has the coach's notes, in his words with AI Conversation", async ({ page }) => {
  const f = fakes("calling", { half: true, talk: true });
  await page.setViewportSize({ width: 440, height: 760 });
  await open(page, { section: "career", live: true, maps: MAPS, players: [], state: { lsc: 1 }, handle: f.handle, query: "overlay=1" });
  const panel = page.locator(".ovwin .ovp");
  await expect(panel.getByRole("tab", { name: "Career" })).toHaveAttribute("aria-selected", "true");
  const half = panel.locator("[data-half-notes]");
  await expect(half).toBeVisible();
  await expect.poll(() => f.posts.find(([p]) => p.endsWith("/coach-say"))?.[1]).toEqual({ night: "scrim1", half: true });
  await expect(half.locator("li").nth(1)).toContainText("Long A eats us alive alone.");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "half-overlay");
});

test("half-time on the phone view of the overlay page (a preview with made-up notes)", async ({ page }) => {
  const f = fakes("calling");
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "night"));
  await open(page, { section: "career", handle: f.handle });
  await page.getByRole("button", { name: "How it looks over the game" }).click();
  const pg = page.locator(".ovpage");
  await pg.getByRole("button", { name: /A Career match/ }).click();
  await expect(pg.locator(".ovover .ovp [data-half-notes]")).toContainText("Half-time: the coach");
  await pg.getByRole("button", { name: /Phone/ }).first().click();
  const phone = pg.locator(".ovphone-in .phn");
  await expect(phone.locator("[data-half-notes]")).toContainText("8 : 7 after 15 rounds");
  await expect(phone.locator("[data-half-notes] li")).toHaveCount(3);
  await shot(page, "half-phone");
});

test("a coach map answer the page can't draw: the notes stay, the map says it isn't there, nothing breaks", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "result"));
  const f = fakes("after-match");
  // (an older or broken answer: not the map's shape)
  const handle = (path: string, post: boolean, body: unknown) => (path.includes("/coach-map/") ? { ok: true, map: "de_dust2" } : f.handle(path, post, body));
  const { errors } = await open(page, { section: "career", handle });
  const box = page.locator(".wk-coach-box");
  await expect(box.locator(".cm-none")).toHaveText("The coach's map needs de_dust2 in your game.");
  await expect(box.locator(".wk-coach li")).toHaveCount(3);
  await expect(box.getByRole("button", { name: "Why you lost" })).toBeVisible();
  expect(errors).toEqual([]);
});
