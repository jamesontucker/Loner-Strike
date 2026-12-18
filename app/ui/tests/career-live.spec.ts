// The live match page (career/live/, mockup v5 11-match and 06-week's "Being played by bots"):
// the map with everyone on it, the kill feed and each player's kills and deaths as they come, a
// skipped night watched at 1x, another clan's match watched live from the week, Replay later and
// Replay. Every request faked (career/live.rs's feed as it answers), the map the real de_dust2
// picture the app draws (tests/fixtures/career/live-de_dust2.png and its framing).
//   npx playwright test -c tests/career-live.config.ts      (LS_SHOTS=<folder>: pictures too)
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { guideOff, open } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const PICTURE = readFileSync(join(here, "fixtures", "career", "live-de_dust2.png"));
const FRAME = JSON.parse(readFileSync(join(here, "fixtures", "career", "live-de_dust2.json"), "utf8"));
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

/** pictures at the project's width (and on a phone, for the large one) */
async function shots(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  const w = page.viewportSize()!;
  await page.setViewportSize({ width: w.width, height: 1100 });
  await page.waitForTimeout(1200);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/${name}-${w.width}.png` });
  if (w.width === 1440) {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.waitForTimeout(1200);
    await page.screenshot({ path: `${process.env.LS_SHOTS}/${name}-phone.png`, fullPage: true });
    expect(await noSideScroll(page)).toBe(true);
  }
  await page.setViewportSize(w);
}

type P = { n: number; id: string; name: string; clan: 0 | 1; side: "T" | "CT"; at: [number, number]; yaw: number; alive?: boolean; k: number; d: number; hp?: number };
/** the feed as career/live.rs answers it */
function feed(o: { players: P[]; kills?: object[]; last?: number; score?: [number, number]; round?: number; sides?: [string, string]; speed?: { own: number; now: number } | null; fallen?: object[]; bomb?: [number, number] | null; match?: string; why?: string; recording?: boolean }) {
  return {
    ok: true,
    on: true,
    match: o.match ?? "c_20430_1_scrim1_1",
    map: "de_dust2",
    phase: "live",
    round: o.round ?? 8,
    maxrounds: 12,
    half: 2,
    score: o.score ?? [4, 3],
    sides: o.sides ?? ["T", "CT"],
    players: o.players.map((p) => ({ n: p.n, id: p.id, name: p.name, clan: p.clan, bot: p.id !== "you", side: p.side, alive: p.alive ?? true, hp: p.alive === false ? 0 : p.hp ?? 100, x: p.at[0], y: p.at[1], z: 0, yaw: p.yaw, k: p.k, d: p.d })),
    kills: o.kills ?? [],
    last: o.last ?? 0,
    fallen: o.fallen ?? [],
    bomb: o.bomb ?? null,
    recording: o.recording ?? true,
    picture: { state: "ready", map: "de_dust2", frame: FRAME },
    speed: o.speed ?? null,
    why: o.why,
    t: 100,
  };
}
const kill = (n: number, by: string, byId: string, byClan: number, bySide: string, of: string, ofId: string, ofClan: number, ofSide: string, weapon: string, hs = false) => ({ n, t: 90 + n, by, byId, byClan, bySide, of, ofId, ofClan, ofSide, hs, weapon, at: [0, 0], round: true });

// your scrim against Sauna Rush on de_dust2: you and four of yours on T, theirs on CT
const US: P[] = [
  { n: 1, id: "you", name: "Tester", clan: 0, side: "T", at: [-420, 980], yaw: 90, k: 5, d: 3 },
  { n: 2, id: "leek", name: "Leek", clan: 0, side: "T", at: [-1450, 1950], yaw: 80, k: 6, d: 4, alive: false },
  { n: 3, id: "nap", name: "Nap", clan: 0, side: "T", at: [380, 330], yaw: 60, k: 4, d: 3 },
  { n: 4, id: "celery", name: "Celery", clan: 0, side: "T", at: [-600, -700], yaw: 45, k: 2, d: 5 },
  { n: 5, id: "squishy", name: "Squishy", clan: 0, side: "T", at: [-1800, 1200], yaw: 90, k: 3, d: 4 },
];
const THEM: P[] = [
  { n: 6, id: "kiuas", name: "kiuas", clan: 1, side: "CT", at: [-1500, 2500], yaw: -90, k: 7, d: 3 },
  { n: 7, id: "loyly", name: "loyly", clan: 1, side: "CT", at: [1200, 2450], yaw: 180, k: 4, d: 4 },
  { n: 8, id: "sisu", name: "sisu", clan: 1, side: "CT", at: [250, 2300], yaw: -100, k: 3, d: 5, alive: false },
  { n: 9, id: "vihta", name: "vihta", clan: 1, side: "CT", at: [-300, 1650], yaw: -80, k: 2, d: 4 },
  { n: 10, id: "tonttu", name: "tonttu", clan: 1, side: "CT", at: [700, 1100], yaw: -120, k: 5, d: 2 },
];
const moved = (ps: P[], dx: number, dy: number) => ps.map((p) => ({ ...p, at: [p.at[0] + dx, p.at[1] + dy] as [number, number] }));

/** Career's fakes, with the live feed answering in turn (the last one again after the list) */
function career(views: Record<string, unknown>, start: string, feeds: unknown[]) {
  let now = start;
  let fed = 0;
  const posts: [string, unknown][] = [];
  const gets: string[] = [];
  return {
    posts,
    gets,
    setView: (v: string) => (now = v),
    handle: (path: string, post: boolean, body: unknown) => {
      if (path === "/api/tools/recordings") return gets.push(path), { recordings: [{ id: "r1", file: "C:/x/tools/recordings/career-c_20430_1_f3_1_de_dust2_1.csv" }] };
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return fixture("list");
      if (path.includes("/live/map/")) return PICTURE;
      if (path.endsWith("/live/watch")) return { ok: true, speed: (body as { speed: number }).speed, own: 3 };
      if (path.endsWith("/live/keep")) return { ok: true, keep: (body as { keep: boolean }).keep };
      if (path.endsWith("/live")) {
        gets.push(path);
        return feeds[Math.min(fed++, feeds.length - 1)];
      }
      if (path.endsWith("/stop")) return { ok: true };
      return views[now];
    },
  };
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  await guideOff(page);
});

test("your night in your game: the map with everyone on it, the kill feed, kills and deaths as they come", async ({ page }) => {
  const f1 = feed({ players: [...US, ...THEM], kills: [kill(14, "kiuas", "kiuas", 1, "CT", "Leek", "leek", 0, "T", "awp", true), kill(15, "Tester", "you", 0, "T", "sisu", "sisu", 1, "CT", "ak47")], last: 15, fallen: [{ at: [-1450, 1950], side: "T" }, { at: [250, 2300], side: "CT" }] });
  // a second later: everyone moved on, Nap traded with tonttu, the bomb's down at A
  const us2 = moved(US, 60, 120).map((p) => (p.id === "nap" ? { ...p, alive: false, d: 4 } : p));
  const them2 = moved(THEM, -40, -60).map((p) => (p.id === "tonttu" ? { ...p, k: 6 } : p));
  const f2 = feed({ players: [...us2, ...them2], kills: [kill(16, "tonttu", "tonttu", 1, "CT", "Nap", "nap", 0, "T", "m4a1")], last: 16, fallen: [{ at: [-1450, 1950], side: "T" }, { at: [250, 2300], side: "CT" }, { at: [440, 450], side: "T" }], bomb: [1150, 2500] });
  // (the first answers for 4 s, then the next second's)
  const c = career({ playing: fixture("playing") }, "playing", [f1, f1, f1, f1, f2]);
  const { errors } = await open(page, { section: "career", handle: c.handle, game_open: true });
  await page.locator(".wk-day.now").getByRole("button", { name: "Open the match" }).click();
  const map = page.getByTestId("live-map");
  await expect(map.locator("svg")).toBeVisible();
  await expect(map.locator("svg")).toHaveAttribute("aria-label", "de_dust2 from above, with everyone on it");
  const before = await map.locator('.lv-dot[data-name="Tester"]').evaluate((e) => (e as SVGGElement).style.transform);
  // the living on the map (Leek and sisu are dead), you marked out
  await expect(map.locator(".lv-dot")).toHaveCount(8);
  await expect(map.locator(".lv-dot.you text")).toHaveText("You");
  await expect(map.locator(".lv-dot.T")).toHaveCount(4);
  await expect(map.locator(".lv-dot.CT")).toHaveCount(4);
  await expect(map.locator(".lv-fallen")).toHaveCount(2);
  // the kill feed: who, the gun, a headshot, whom; you by name as "You"
  const rows = map.locator(".lv-feed li");
  await expect(rows).toHaveCount(2);
  await expect(rows.first()).toHaveText(/kiuas\s*AWP\s*HS\s*Leek/);
  await expect(rows.nth(1)).toHaveText(/You\s*AK-47\s*sisu/);
  // the score boxes by side, the roster with kills big and deaths small, the dead dimmed
  await expect(page.getByTestId("score-us")).toHaveClass(/\bT\b/);
  const leek = page.getByTestId("live-player").filter({ hasText: "Leek" });
  await expect(leek.locator(".lv-kd")).toHaveAttribute("aria-label", "6 kills, 4 deaths");
  await expect(leek).toHaveClass(/dead/);
  await expect(page.getByTestId("live-player").filter({ hasText: "kiuas" }).locator(".lv-kd b")).toHaveText("7");
  await shots(page, "career-live-night");
  // a second later: Nap down, the trade in the feed, the bomb, dots moved
  await expect(rows).toHaveCount(3, { timeout: 10_000 });
  await expect(rows.nth(2)).toHaveText(/tonttu\s*M4A1\s*Nap/);
  await expect(page.getByTestId("live-player").filter({ hasText: "Nap" })).toHaveClass(/dead/);
  await expect(page.getByTestId("live-player").filter({ hasText: "tonttu" }).locator(".lv-kd b")).toHaveText("6");
  await expect(map.locator(".lv-bomb")).toBeVisible();
  await expect(map.locator(".lv-dot")).toHaveCount(7);
  const after = await map.locator('.lv-dot[data-name="Tester"]').evaluate((e) => (e as SVGGElement).style.transform);
  expect(after).not.toEqual(before);
  // the page asks once a second, and asks for the kills after the last it has
  const n = c.gets.length;
  await page.waitForTimeout(3000);
  expect(c.gets.length - n).toBeGreaterThanOrEqual(2);
  expect(c.gets.length - n).toBeLessThanOrEqual(4);
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "career-live-night2");
  expect(errors).toEqual([]);
});

test("asked for while it's shown only: a hidden page asks nothing", async ({ page }) => {
  const c = career({ playing: fixture("playing") }, "playing", [feed({ players: [...US, ...THEM] })]);
  await open(page, { section: "career", handle: c.handle, game_open: true });
  await page.locator(".wk-day.now").getByRole("button", { name: "Open the match" }).click();
  await expect(page.getByTestId("live-map").locator("svg")).toBeVisible();
  // (the window minimized, the phone asleep: document.hidden)
  await page.evaluate(() => {
    Object.defineProperty(document, "hidden", { configurable: true, get: () => true });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await page.waitForTimeout(1500);
  const n = c.gets.length;
  await page.waitForTimeout(3000);
  expect(c.gets.length).toBe(n);
  // shown again: it asks again
  await page.evaluate(() => {
    Object.defineProperty(document, "hidden", { configurable: true, get: () => false });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await expect.poll(() => c.gets.length).toBeGreaterThan(n);
});

test("bots playing your night: watched at 1x, the speed buttons, back to 3x on leaving", async ({ page }) => {
  const sim = fixture("simulating");
  const f = feed({ players: [...US.filter((p) => p.id !== "you"), { ...US[0], id: "ethan", name: "Ethan007" }, ...THEM], speed: { own: 3, now: 1 }, score: [2, 2], round: 5 });
  const c = career({ simulating: sim }, "simulating", [f]);
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await page.locator(".wk-day.now").getByRole("button", { name: "Watch live" }).click();
  await expect(page.getByTestId("live-map").locator("svg")).toBeVisible();
  await expect(page.locator(".lv-label")).toHaveText("Bots are playing it, at 1x while you watch");
  // 1x asked for at once, and again while the page is open
  await expect.poll(() => c.posts.filter(([p]) => p.endsWith("/live/watch")).map(([, b]) => (b as { speed: number }).speed)).toContain(1);
  expect(c.posts.find(([p]) => p.endsWith("/live/watch"))![1]).toEqual({ night: "scrim1", speed: 1 });
  const speed = page.getByRole("group", { name: "Speed" });
  await expect(speed.getByRole("button")).toHaveText(["1x", "2x", "3x"]);
  await expect(speed.getByRole("button", { name: "1x" })).toHaveAttribute("aria-pressed", "true");
  await speed.getByRole("button", { name: "2x" }).click();
  await expect.poll(() => c.posts.filter(([p]) => p.endsWith("/live/watch")).map(([, b]) => (b as { speed: number }).speed)).toContain(2);
  // the progress under the map
  await expect(page.locator(".lv-under").getByRole("progressbar")).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "career-live-skipped");
  // leaving: its own speed at once
  await page.locator(".wk-ctl").getByRole("button", { name: "Back" }).click();
  await expect.poll(() => c.posts.filter(([p]) => p.endsWith("/live/watch")).map(([, b]) => (b as { speed: number }).speed).slice(-1)[0]).toBe(99);
  expect(errors).toEqual([]);
});

test("another clan's match: Watch live from the week, Replay later, then Replay from the League", async ({ page }) => {
  const v = fixture("league");
  const s = v.career.league;
  s.fixtures[10].map = "de_dust2";
  const mid = s.running[1];
  const p = (n: number, id: string, name: string, clan: 0 | 1, side: "T" | "CT", at: [number, number], k: number, d: number, alive = true): P => ({ n, id, name, clan, side, at, yaw: clan ? -90 : 90, k, d, alive });
  const players = [
    p(1, "lawnchair", "lawnchair", 0, "T", [-700, -600], 9, 2), p(2, "clamp", "clamp", 0, "T", [-1500, 1300], 7, 6), p(3, "kevin", "Kevin", 0, "T", [-300, 900], 16, 2), p(4, "radiator", "radiator", 0, "T", [400, 400], 10, 6), p(5, "soggy", "soggy", 0, "T", [-900, 300], 4, 6, false),
    p(6, "quickscope", "qu1ckscope", 1, "CT", [1100, 2450], 6, 9), p(7, "hardscope", "H4rdscope", 1, "CT", [-1450, 2550], 5, 10), p(8, "crosshair", "xhair", 1, "CT", [200, 2200], 5, 9), p(9, "flick", "fl1ck", 1, "CT", [-400, 1600], 4, 10, false), p(10, "tapdance", "tapd4nce", 1, "CT", [700, 1300], 2, 8),
  ];
  const f = feed({ players, match: mid, score: [7, 4], round: 12, speed: { own: 3, now: 1 }, kills: [kill(40, "Kevin", "kevin", 0, "T", "fl1ck", "flick", 1, "CT", "deagle", true)], last: 40 });
  const c = career({ league: v }, "league", [f]);
  const { errors } = await open(page, { section: "career", handle: c.handle });
  const card = page.locator(".wk-bgq .wk-well").filter({ hasText: "Night Shift" }).first();
  await expect(card).toContainText("7 : 4");
  await card.getByRole("button", { name: "Watch live" }).click();
  const watch = page.getByTestId("watch-match");
  await expect(watch).toBeVisible();
  await expect(watch.locator(".wk-sb")).toContainText("Night Shift");
  await expect(watch.locator(".wk-sc").first()).toHaveText("7");
  await expect(watch.getByTestId("live-map").locator(".lv-dot")).toHaveCount(8);
  await expect(watch.locator(".lv-feed li").first()).toHaveText(/Kevin\s*Deagle\s*HS\s*fl1ck/);
  await expect(watch.getByTestId("live-player").filter({ hasText: "Kevin" }).locator(".lv-kd")).toHaveAttribute("aria-label", "16 kills, 2 deaths");
  await expect(watch.getByTestId("live-player")).toHaveCount(10);
  await expect.poll(() => c.posts.find(([p]) => p.endsWith("/live/watch"))?.[1]).toEqual({ match: mid, speed: 1 });
  // Replay later: kept, the button says so
  await watch.locator(".wk-ctl").getByRole("button", { name: "Replay later" }).click();
  await expect.poll(() => c.posts.find(([p]) => p.endsWith("/live/keep"))?.[1]).toEqual({ fixture: 10, keep: true });
  await expect(watch.locator(".wk-ctl").getByRole("button", { name: "Kept for Replay" })).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "career-live-other");
  // over: its result and recording; the League's row has Replay
  const done = structuredClone(v);
  done.career.league.running = null;
  done.career.league.fixtures[10] = { ...done.career.league.fixtures[10], score: [16, 9], how: "skip", recording: "career-c_20430_1_f3_1_de_dust2_1.csv", keep: true };
  done.league_sim = null;
  const c2 = career({ league: done }, "league", [{ ok: true, on: false, why: "noton" }]);
  await page.unrouteAll({ behavior: "ignoreErrors" });
  await open(page, { section: "career", handle: c2.handle });
  await page.locator(".career-menu .career-menu-item").filter({ hasText: /^\s*League\s*$/ }).first().click();
  const row = page.locator(".career-fixture").filter({ hasText: "16 : 9" }).first();
  await expect(row.getByRole("button", { name: "Replay" })).toBeVisible();
  await row.getByRole("button", { name: "Replay" }).click();
  // (Replay opens the recording by the app's list of them: career/weekKit.tsx useReplay)
  await expect.poll(() => c2.gets).toContain("/api/tools/recordings");
  expect(errors).toEqual([]);
});

test("regional cup and World Finals games: Watch live from the week and the League, Replay later, Replay once played", async ({ page }) => {
  // (career-regions: a cup's game between two other clans running on the hidden server, another one played and recorded)
  const v = fixture("regions-watch");
  const q = 1048577;
  const games = v.world.cups.flatMap((k: { games: object[] }) => k.games) as { q: number; match?: string; recording?: string; score: unknown; running: boolean }[];
  const run = games.find((g) => g.q === q)!;
  run.match = "c_20430_1_f1048577_1";
  v.career.league.running = [q, run.match];
  v.league_sim = { run: { kind: "career", phase: "playing", detail: "Round 9 of 24: 5 - 3", error: null }, active: true, elapsed: 200, left: 400, fraction: 0.35 };
  const played = games.find((g) => g.score && !g.running)!;
  played.recording = "career-c_20430_1_f1048585_1_de_dust2_1.csv";
  const f = feed({ players: [], match: run.match, score: [5, 3], round: 9, speed: { own: 3, now: 1 } });
  const c = career({ w: v }, "w", [f]);
  const { errors } = await open(page, { section: "career", handle: c.handle });
  const card = page.locator(".wk-bgq .wk-well").filter({ hasText: "Dial Tone Cup" }).first();
  await expect(card).toContainText("5 : 3");
  await card.getByRole("button", { name: "Replay later" }).click();
  await expect.poll(() => c.posts.find(([p]) => p.endsWith("/live/keep"))?.[1]).toEqual({ fixture: q, keep: true });
  await expect(card.getByRole("button", { name: "Kept for Replay" })).toBeVisible();
  await card.getByRole("button", { name: "Watch live" }).click();
  const watch = page.getByTestId("watch-match");
  await expect(watch.locator(".wk-sb")).toContainText("Dial Tone Cup");
  await expect(watch.locator(".wk-sc").first()).toHaveText("5");
  await expect.poll(() => c.posts.find(([p]) => p.endsWith("/live/watch"))?.[1]).toEqual({ match: run.match, speed: 1 });
  await expect(watch.getByTestId("live-player")).toHaveCount(10);
  await shots(page, "career-live-cup");
  // the League tab: the running game's row has Watch live; the played one Replay
  await page.locator(".career-menu .career-menu-item").filter({ hasText: /^\s*League\s*$/ }).first().click();
  const rows = page.locator(".rg-game");
  await expect(rows.filter({ has: page.getByRole("button", { name: "Watch live" }) })).toHaveCount(1);
  const rec = rows.filter({ has: page.getByRole("button", { name: "Replay" }) });
  await expect(rec).toHaveCount(1);
  await rec.getByRole("button", { name: "Replay" }).click();
  await expect.poll(() => c.gets).toContain("/api/tools/recordings");
  expect(errors).toEqual([]);
  // the World Finals played without you: a recorded game has Replay
  const away = fixture("regions-away");
  away.world.lanGames[1].recording = "career-c_20430_1_f2097153_1_de_nuke_1.csv";
  const c2 = career({ a: away }, "a", [{ ok: true, on: false, why: "noton" }]);
  await page.unrouteAll({ behavior: "ignoreErrors" });
  await open(page, { section: "career", handle: c2.handle });
  await page.locator(".career-menu .career-menu-item").filter({ hasText: /^\s*League\s*$/ }).first().click();
  const lan = page.locator(".lv-lan-games");
  await expect(lan.locator(".rg-game")).toHaveCount(1);
  await expect(lan.getByRole("button", { name: "Replay" })).toBeVisible();
  await shots(page, "career-live-lan");
});

test("half-time: the coach's notes sit under the map with the calls (career-locker's HalfTimeNotes in the page's parts)", async ({ page }) => {
  const v = fixture("calling");
  const n = v.career.nights.find((x: { state: string }) => x.state === "playing");
  n.half = {
    match: "m1", round: 6, score: [3, 3], map: "de_dust2",
    notes: [
      { kind: "keep", key: "coach.keepPlan", args: { plan: "Split A", won: 4, of: 5 }, rounds: [3, 7, 9, 12], replay: null },
      { kind: "cost", key: "coach.costPlaceAlone", args: { place: "Long A", count: 5, deaths: 14, alone: 4 }, rounds: [2, 4, 5, 8, 11], replay: null, at: [900, -400, 0] },
      { kind: "try", key: "coach.trySite", args: { site: "B", count: 6, of: 9, held: 2 }, rounds: [1, 2, 4, 6, 8, 10], replay: null },
    ],
  };
  const c = career({ calling: v }, "calling", [feed({ players: [...US, ...THEM], round: 8 })]);
  const { errors } = await open(page, { section: "career", handle: c.handle, game_open: true });
  await page.locator(".wk-day.now").getByRole("button", { name: "Open the match" }).click();
  const under = page.locator(".lv-under");
  await expect(page.getByTestId("live-map").locator("svg")).toBeVisible();
  const half = under.locator("[data-half-notes]");
  await expect(half).toBeVisible();
  await expect(half.locator("h4")).toContainText("3 : 3 after 6 rounds");
  await expect(half.locator("li")).toHaveCount(3);
  // the calls first, then the notes, both under the map, inside the middle column
  const calls = under.locator(".career-calls");
  await expect(calls).toBeVisible();
  const [cb, hb, view] = await Promise.all([calls.boundingBox(), half.boundingBox(), page.locator(".wk-view").boundingBox()]);
  expect(hb!.y).toBeGreaterThan(cb!.y + cb!.height - 1);
  expect(hb!.x).toBeGreaterThanOrEqual(view!.x - 1);
  expect(hb!.x + hb!.width).toBeLessThanOrEqual(view!.x + view!.width + 1);
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "career-live-halftime");
  expect(errors).toEqual([]);
});

test("no recorder in your game: the score page says why there's no map", async ({ page }) => {
  const f = { ...feed({ players: [], recording: false }), recording: false, why: "norecorder" };
  const c = career({ playing: fixture("playing") }, "playing", [f]);
  await open(page, { section: "career", handle: c.handle, game_open: true });
  await page.locator(".wk-day.now").getByRole("button", { name: "Open the match" }).click();
  await expect(page.getByTestId("live-norecorder")).toContainText("couldn't add its match recorder to your game");
  await expect(page.getByTestId("live-norecorder")).not.toContainText("gm_simrec");
  await expect(page.getByTestId("live-map")).toHaveCount(0);
  await expect(page.locator(".wk-view-score")).toHaveText("4 : 3");
});
