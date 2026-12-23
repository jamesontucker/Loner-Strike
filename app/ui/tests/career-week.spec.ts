// The Career Week tab and its pages (mockup v5 06-week, 10-match-night, 11-match, 12-result,
// 13-coach-after) with every request faked, from the fixtures the Rust side wrote
// (tests/fixtures/career). LS_SHOTS=<folder>: also a picture of each, at the project's width
// and on a phone.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerTab, guideOff } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

/** a picture at the project's width, then on a phone */
async function shots(page: Page, name: string) {
  await picture(page, `career-week-${name}`);
  if (!process.env.LS_SHOTS) return;
  const w = page.viewportSize()!;
  if (w.width !== 1440) return;
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/career-week-${name}-phone.png`, fullPage: true });
  // (the page's own content fits, but for the tables that scroll sideways; the shell's top bar is the shell's)
  expect(await page.evaluate(() => [...document.querySelectorAll(".wk-page *")].filter((e) => !e.closest(".wk-fullboard, .wk-rtab-wrap") && e.getBoundingClientRect().right > window.innerWidth + 1).map((e) => `${e.tagName}.${e.className}`).slice(0, 5))).toEqual([]);
  await page.setViewportSize(w);
}

/** the scrim reputation the app sends (career/reputation.rs view) */
const REP = { level: "reliable", score: 0.72, lines: [{ good: true, key: "showed", args: { n: 3, of: 4 } }, { good: true, key: "toLast", args: {} }, { good: true, key: "noQuit", args: {} }, { good: false, key: "declined", args: { clan: "Rampage Gaming", count: 2 } }, { good: false, key: "noShows", args: { count: 1 } }] };

function career(views: Record<string, Record<string, unknown>>, start: string) {
  let now = start;
  const posts: [string, unknown][] = [];
  // (the fixtures carry the real reputation: "new" before any scrim; these tests show a worked-in one)
  for (const v of Object.values(views)) if (!v.reputation || (v.reputation as { level?: string }).level === "new") v.reputation = REP;
  return {
    posts,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      // (crest pictures are written as a career opens: crestFiles.ts, career-clan.spec.ts tests them)
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return fixture("list");
      if (path.endsWith("/play")) return (now = "playing"), views.playing;
      if (path.endsWith("/skip")) return (now = "simulating"), views.simulating;
      if (path.endsWith("/stop")) return { ok: true };
      if (path.endsWith("/decline")) return views[now];
      if (path.endsWith("/call")) return { ok: true };
      if (path.endsWith("/why")) return { ok: true, round: (body as { round: number }).round, won: false, reasons: [{ key: "why.openedLost", args: { by: "clamp", of: "Vex", t: 12.4, traded: false } }, { key: "why.ended", args: { why: "defuse", won: false } }], said: null };
      return views[now];
    },
  };
}
const VIEWS = () => Object.fromEntries(["fresh", "playing", "simulating", "stopped", "after-scrim", "after-match", "league", "realtime", "realtime-open", "calling"].map((n) => [n, fixture(n)]));

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  // (the first-week guide has its own spec: career-ux.spec.ts)
  await guideOff(page);
});

test("the week: tonight's scrim with its three ways, the free days in a row as one card, the rhythm", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await expect(page.getByRole("heading", { name: "The week" })).toBeVisible();
  // (the 12-11 audit: five equal "Free day" columns; now Mon-Tue and Thu-Sat are one card each)
  const days = page.locator(".wk-day");
  await expect(days).toHaveCount(4);
  // own pace: the in-world week (spring 2004 week 1 starts Mon Feb 16); the scrim on Wed, the match on Sun
  await expect(days.nth(0)).toContainText("Mon - Tue");
  await expect(days.nth(0)).toContainText("Feb 16");
  await expect(days.nth(0)).toContainText("2 free days");
  await expect(days.nth(1)).toContainText("Scrim");
  await expect(days.nth(1)).toContainText("Hiisi");
  await expect(days.nth(1)).toContainText("tonight");
  await expect(days.nth(2)).toContainText("Thu - Sat");
  await expect(days.nth(2)).toContainText("3 free days");
  await expect(days.nth(3)).toContainText("Match night");
  await expect(days.nth(3)).toContainText("Rampage Gaming");
  await expect(days.nth(3)).toContainText("League round 1");
  await expect(page.locator(".wk-day.rest")).toHaveCount(2);
  await expect(page.locator(".wk-day.wk-free[data-days='3']")).toHaveCount(1);
  const tonight = page.locator(".wk-day.now");
  await expect(tonight.getByRole("button", { name: "Play it", exact: true })).toBeEnabled();
  await expect(tonight.getByRole("button", { name: "Watch" })).toBeEnabled();
  await expect(tonight.getByRole("button", { name: "Let bots play" })).toBeEnabled();
  await expect(tonight.getByRole("button", { name: "Turn it down" })).toBeVisible();
  await expect(tonight).toContainText("Ethan007 plays for you");
  await expect(days.nth(3).getByRole("button", { name: "Get ready" })).toBeVisible();
  // (careerux: Home's one next thing, with one main button; on your own pace no rhythm line)
  await expect(page.locator(".hm-next")).toContainText("Wednesday");
  await expect(page.locator(".hm-next")).toContainText("Hiisi");
  await expect(page.getByRole("button", { name: "Get ready for Wednesday" })).toBeVisible();
  await expect(page.locator(".wk-rhythm")).toHaveCount(0);
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "fresh");
  // the reputation from the app: on the League page now
  await careerTab(page, "League");
  await expect(page.locator(".wk-rep-box")).toContainText("Reliable");
  await expect(page.locator(".wk-rep-box")).toContainText("Turned Rampage Gaming down 2 times");
  await expect(page.getByRole("meter", { name: "Scrim reputation" })).toHaveAttribute("aria-valuenow", "72");
  await careerTab(page, "Home");
  await tonight.getByRole("button", { name: "Let bots play" }).click();
  await expect.poll(() => c.posts[0]).toEqual(["/api/career/c-20430-1/skip", { night: "scrim1", resume: false }]);
  expect(errors).toEqual([]);
});

test("the week mid-season: results with how they went, Why you lost, the feed and the bots", async ({ page }) => {
  const views = VIEWS();
  // (this week's match night lost, with its rounds: last week's real result)
  const lost = views["after-match"].career.nights[1].result;
  views.league.career.nights.find((n: { id: string }) => n.id === "w2").result = lost;
  const c = career(views, "league");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  // done nights: score and how; a lost one with rounds: Why you lost
  const sun = page.locator(".wk-day").last();
  await expect(sun).toContainText("Lost 4 : 16");
  await expect(sun).toContainText("League round 2. You played");
  await expect(sun.getByRole("button", { name: "Why you lost" })).toBeVisible();
  // the league's results, newest first, with the news line written about them
  const feed = page.locator(".wk-feed li");
  await expect(feed.first()).toBeVisible();
  expect(await feed.count()).toBeLessThanOrEqual(6);
  // the league's match being played by bots: its score from the hidden server, progress, round
  const bots = page.locator(".wk-bgq .wk-well");
  await expect(bots).toHaveCount(1);
  await expect(bots.first()).toContainText("7 : 4");
  await expect(bots.first()).toContainText("Round 12");
  await expect(bots.first().getByRole("progressbar")).toHaveAttribute("aria-valuenow", "36");
  await expect(page.locator(".wk-wait")).toHaveCount(0);
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "league");
  await sun.getByRole("button", { name: "Why you lost" }).click();
  await expect(page.getByRole("heading", { name: "Why you lost, 4 : 16 against Syndicate" })).toBeVisible();
  expect(errors).toEqual([]);
});

test("a lost night opens Why you lost: the coach's notes, every round, the coach's why", async ({ page }) => {
  const views = VIEWS();
  const c = career(views, "after-match");
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "result"));
  const { errors } = await open(page, { section: "career", handle: c.handle });
  // (last week's match: from its result, the coach's notes open every round)
  await page.locator(".wk-coach-box").getByRole("button", { name: "Why you lost" }).click();
  const r = views["after-match"].career.nights[1].result;
  await expect(page.getByRole("heading", { name: "Why you lost, 4 : 16 against Rampage Gaming" })).toBeVisible();
  await expect(page.locator(".wk-wn")).toHaveCount(r.coach.length);
  await expect(page.locator(".wk-rstrip li")).toHaveCount(r.log.length);
  await expect(page.locator(".wk-rtab tbody tr")).toHaveCount(r.log.length);
  // the coach's noted rounds are underlined (rounds 11 and 20)
  await expect(page.locator(".wk-rstrip li.c")).toHaveCount(2);
  // only the rounds that cost you
  await page.getByRole("button", { name: "Rounds that cost you" }).click();
  await expect(page.locator(".wk-rtab tbody tr")).toHaveCount(r.log.filter((x: { w: number }) => x.w === 1).length);
  await page.getByRole("button", { name: "All rounds" }).click();
  // why a round went
  await page.locator(".wk-rtab tbody tr").first().getByRole("button", { name: "Why?" }).click();
  await expect(page.locator(".career-why-answer")).toContainText("clamp");
  expect(c.posts.at(-1)).toEqual(["/api/career/c-20430-1/why", { night: "w1", round: 0 }]);
  await expect(page.locator(".wk-fullboard")).toHaveCount(2);
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "why");
  await page.getByRole("button", { name: "Back home" }).click();
  await expect(page.getByRole("heading", { name: "The week" })).toBeVisible();
  expect(errors).toEqual([]);
});

test("the result: Defeat with the score, player of the match, coach's notes, what it changed, the scoreboard", async ({ page }) => {
  const views = VIEWS();
  const c = career(views, "after-match");
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "result"));
  const { errors } = await open(page, { section: "career", handle: c.handle });
  const r = views["after-match"].career.nights[1].result;
  await expect(page.locator(".career-hero h1")).toHaveText("Defeat");
  await expect(page.locator(".career-hero-score")).toHaveText("4 : 16");
  await expect(page.locator(".career-potm b")).not.toBeEmpty();
  await expect(page.locator(".career-note")).toHaveCount(r.coach.length);
  await expect(page.locator(".career-changed li").first()).toBeVisible();
  await expect(page.locator(".wk-board tbody tr")).toHaveCount(r.teams[0].length + r.teams[1].length);
  // (people wait in the Locker room after this one: that's the first step, the week second)
  await expect(page.locator(".wk-rs-btns .wk-go")).toContainText("Open the Locker room");
  await expect(page.getByRole("button", { name: "Back home" })).toBeVisible();
  // the scrim's result too
  await page.getByRole("button", { name: /Scrim: vs Hiisi/ }).click();
  await expect(page.locator(".career-hero")).toContainText("Hiisi");
  await page.getByRole("button", { name: /Match night: vs Rampage Gaming/ }).click();
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "result");
  await page.getByRole("button", { name: "Back home" }).click();
  await expect(page.getByRole("heading", { name: "The week" })).toBeVisible();
  expect(errors).toEqual([]);
});

test("match night: the lineup, the steps, the server, your caller, tonight; Play from it", async ({ page }) => {
  const c = career(VIEWS(), "after-scrim");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  // (people wait in the Locker room: Home's one button says who; League's Get ready still opens the night)
  await expect(page.locator(".hm-next .wk-go")).toContainText(/^Answer /);
  await careerTab(page, "League");
  await page.locator(".lg-stage").getByRole("button", { name: "Get ready" }).click();
  await expect(page.locator(".wk-ritn")).toHaveText("Match night");
  await expect(page.locator(".wk-vsline")).toContainText("League round 1 against Rampage Gaming");
  await expect(page.locator(".wk-rit li")).toHaveCount(6);
  await expect(page.locator(".wk-con")).toContainText("Ascension vs Rampage Gaming");
  await expect(page.getByRole("heading", { name: "Your caller" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Tonight" })).toBeVisible();
  // the Locker room waits first
  // (careerfix: only a question that holds the night stops it, named)
  await expect(page.locator(".wk-rit li").first()).toContainText("Sable's question in the Locker room holds tonight: answer it first.");
  await expect(page.locator(".wk-golive").getByRole("button", { name: "Answer Sable" })).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "night");
  await page.getByRole("button", { name: "Back", exact: true }).click();
  await expect(page.getByRole("heading", { name: "The week" })).toBeVisible();
  expect(errors).toEqual([]);
});

test("match night with nothing waiting: Play it in the game", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  await open(page, { section: "career", handle: c.handle });
  // Get ready starts at Lineup; To tonight on its step bar goes to the night (F-15: "Play now" didn't play)
  await page.getByRole("button", { name: "Get ready for Wednesday" }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "lineup");
  await expect(page.locator(".lu-card")).not.toHaveCount(0);
  await page.locator(".hm-rail").getByRole("button", { name: "To tonight ›" }).click();
  await expect(page.locator(".wk-ritn")).toHaveText("Scrim");
  await page.locator(".wk-golive").getByRole("button", { name: "Play it", exact: true }).click();
  await expect.poll(() => c.posts[0]?.[0]).toBe("/api/career/c-20430-1/play");
});

test("the match while bots play it: score, round, progress, the rounds as they come, Stop", async ({ page }) => {
  const c = career(VIEWS(), "simulating");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  const tonight = page.locator(".wk-day.now");
  await expect(tonight).toContainText("Bots are playing it (3x)");
  await expect(tonight.locator(".career-live-score")).toHaveText("Round 5 of 12: 2 - 2");
  // the bots column has your night too
  await expect(page.locator(".wk-bgq .wk-well").first()).toContainText("2 : 2");
  await tonight.getByRole("button", { name: "Watch live" }).click();
  await expect(page.locator(".wk-sc.T")).toHaveText("2");
  await expect(page.locator(".wk-sc.CT")).toHaveText("2");
  await expect(page.locator(".wk-ck")).toContainText("Round 5");
  await expect(page.locator(".wk-ros").first().locator(".wk-pl")).toHaveCount(5);
  await expect(page.locator(".wk-view").getByRole("progressbar")).toHaveAttribute("aria-valuenow", "40");
  await expect(page.locator(".wk-say")).toContainText("4 rounds before you opened this page");
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "match");
  await page.locator(".wk-ctl").getByRole("button", { name: "Stop" }).click();
  await expect.poll(() => c.posts.map(([p]) => p)).toContain("/api/career/c-20430-1/stop");
  expect(errors).toEqual([]);
});

test("the match you play: the live score and the calls to your caller", async ({ page }) => {
  const c = career(VIEWS(), "calling");
  const { errors } = await open(page, { section: "career", handle: c.handle, game_open: true });
  await page.locator(".wk-day.now").getByRole("button", { name: "Open the match" }).click();
  await expect(page.locator(".wk-view .career-calls")).toBeVisible();
  await page.locator(".wk-view .career-calls").getByRole("combobox", { name: "Plan" }).fill("Rush B");
  await page.locator(".wk-view .career-calls").getByRole("button", { name: "Overrule: run it" }).click();
  await expect.poll(() => c.posts.map(([p]) => p)).toContain("/api/career/c-20430-1/call");
  expect(errors).toEqual([]);
});

test("Real time: tonight's time on the card, moving it under the strip, the pace panel", async ({ page }) => {
  const c = career(VIEWS(), "realtime");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  const match = page.locator(".wk-night").filter({ hasText: "Rampage Gaming" });
  await expect(match).toContainText("Match night");
  await expect(page.locator(".wk-rhythm")).toContainText("Your match nights:");
  await expect(page.getByText("Arranged in IRC")).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "realtime");
  expect(errors).toEqual([]);
});

/** the answer to Play when tonight's map isn't on this computer (career/mod.rs missing_map) */
const MISSING = { ok: false, error: "Tonight is on de_cpl_mill, which isn't on this computer yet. Get it first, or play tonight on de_train.", missingMap: { map: "de_cpl_mill", night: "scrim1", fetch: true, size: 3683868, instead: "de_train" } };

test("a night on a map that isn't here: it downloads first and the button says how far", async ({ page }) => {
  const views = VIEWS();
  const c = career(views, "fresh");
  let got = false;
  let polls = 0;
  const handle = (path: string, post: boolean, body: unknown) => {
    if (path === "/api/gb/jobs") return [{ id: "j1", mod: 83491, file: 317605, section: "maps", state: ++polls > 6 ? ((got = true), "done") : "downloading", got: polls > 6 ? 2018675 : 1009337, size: 2018675, message: "", maps: ["de_cpl_mill"], kept: [] }];
    if (path.endsWith("/get-map")) return c.posts.push([path, body]), { ok: true, job: "j1", map: "de_cpl_mill", size: 3683868 };
    if (path.endsWith("/play") && !got) return c.posts.push([path, body]), MISSING;
    return c.handle(path, post, body);
  };
  const { errors } = await open(page, { section: "career", handle });
  const tonight = page.locator(".wk-day.now");
  await tonight.getByRole("button", { name: "Play it", exact: true }).click();
  await expect(tonight.getByRole("button", { name: "Downloading 50%" })).toBeVisible();
  // (the activity line up top names the map)
  await expect(page.getByRole("status").getByText("Getting de_cpl_mill… 50%")).toBeVisible();
  await shots(page, "map-getting");
  await expect(page.getByText("de_cpl_mill is in. Starting the night…")).toBeVisible();
  await expect.poll(() => c.posts.map((p) => p[0].split("/").pop())).toEqual(["play", "get-map", "play"]);
  expect(errors).toEqual([]);
});

test("a night whose map can't be downloaded: asked, it plays on the stock map, and the week says so", async ({ page }) => {
  const views = VIEWS();
  const c = career(views, "fresh");
  let moved = false;
  const handle = (path: string, post: boolean, body: unknown) => {
    if (path === "/api/gb/jobs") return [{ id: "j1", mod: 83491, file: 317605, section: "maps", state: "error", got: 0, size: 0, message: "couldn't reach GameBanana", maps: [], kept: [] }];
    if (path.endsWith("/get-map")) return c.posts.push([path, body]), { ok: true, job: "j1", map: "de_cpl_mill", size: 3683868 };
    if (path.endsWith("/map-instead")) {
      c.posts.push([path, body]);
      moved = true;
      const v = structuredClone(views.fresh) as { career: { nights: { id: string; map: string; map_was?: string }[] } };
      Object.assign(v.career.nights.find((n) => n.id === "scrim1")!, { map: "de_train", map_was: "de_cpl_mill" });
      views.fresh = v as unknown as Record<string, unknown>;
      return v;
    }
    if (path.endsWith("/play") && !moved) return c.posts.push([path, body]), MISSING;
    if (path.endsWith("/play")) {
      c.posts.push([path, body]);
      // (the night stays shown as it was, so the week's line about the map can be checked)
      return views.fresh;
    }
    return c.handle(path, post, body);
  };
  const { errors } = await open(page, { section: "career", handle });
  const tonight = page.locator(".wk-day.now");
  await tonight.getByRole("button", { name: "Play it", exact: true }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("de_cpl_mill isn't on this computer and can't be downloaded right now");
  await shots(page, "map-instead-ask");
  await ask.getByRole("button", { name: "Play on de_train" }).click();
  await expect.poll(() => c.posts.map((p) => p[0].split("/").pop())).toEqual(["play", "get-map", "map-instead", "play"]);
  await expect(tonight).toContainText("de_train");
  await expect(tonight).toContainText("Instead of de_cpl_mill, which couldn't be downloaded");
  await shots(page, "map-instead-done");
  expect(errors).toEqual([]);
});
