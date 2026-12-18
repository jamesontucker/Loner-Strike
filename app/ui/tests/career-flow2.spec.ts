// The second half of the 12-18 Career walkthrough (CAREER-FLOW.md C-007..C-029, careerflow2-120):
// half-time "try" notes for the coming half, the coach's goals set after the last night, the
// result's "What it changed" in one line per shared memory, Why you lost's note markers, the
// League road's eighth week and the stages played without you, the region's league in the
// texts, Rival skill and storage numbers that match, the fund's ledger, the Locker room after
// your season ended, a "sits out" with nobody on the bench, the watch page outside Get ready,
// the takeover preview's seed. Every request faked (bots.config.ts).
// LS_SHOTS=<folder>: a picture of each.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { careerNav, guideOff, newCareerStep, open, shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `flow2-${name}`);
type V = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any

/** a career whose view is `view` (changed by the test), and what the page posts */
function fake(view: V, extra?: (path: string, post: boolean, body: unknown) => unknown) {
  const posts: [string, unknown][] = [];
  return {
    posts,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      const x = extra?.(path, post, body);
      if (x !== undefined) return x;
      if (path === "/api/career") {
        const list = fixture("list");
        list.careers = [{ ...list.careers[0], id: view.career.id, name: view.career.clan.name }];
        return list;
      }
      if (path === "/api/career/hall") return { careers: [] };
      if (path.includes("/coach-map/")) return { ok: false, error: "no map" };
      return structuredClone(view);
    },
  };
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  await guideOff(page);
});

test("half-time: a try about the side you just left says when it applies (C-007)", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "night"));
  const v = fixture("calling");
  const on = v.career.nights.find((n: V) => n.state === "playing");
  on.half = {
    match: "m1", round: 6, score: [1, 5], map: "de_dust2",
    notes: [
      { kind: "cost", key: "coach.costAhead", args: { count: 2, rounds: "2, 4" }, rounds: [2, 4], replay: null },
      { kind: "try", key: "coach.tryTrades", args: { count: 5, deaths: 9 }, rounds: [1, 2, 3], replay: null },
      { kind: "later", key: "coach.trySite", args: { site: "A", count: 5, of: 5, held: 0, again: "CT" }, rounds: [1, 2, 3, 4, 5], replay: null },
    ],
  };
  const f = fake(v);
  const { errors } = await open(page, { section: "career", handle: f.handle });
  const half = page.locator("[data-half-notes]").first();
  await expect(half).toBeVisible();
  await expect(half.locator("li").nth(1)).toContainText("Next half");
  await expect(half.locator("li").nth(1)).toContainText("weren't traded");
  const later = half.locator("li.later");
  await expect(later).toContainText("When you're CT again");
  await expect(later).toContainText("On their T side they hit A in 5 of 5 rounds");
  await expect(later).not.toContainText("Next half");
  await shot(page, "half-later");
  expect(errors).toEqual([]);
});

test("the result: one line for what the five remember, a goal says which night set it (C-015, C-028)", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "result"));
  const v = fixture("feel-after");
  const w1 = v.career.nights.find((n: V) => n.id === "w1");
  // (the goal was set from the scrim's notes, and missed)
  w1.feel.contracts = [{ ...w1.feel.contracts[0], kind: "plant", target: 2, text: "plant 2 bombs", done: "2 plants", from: "coach.keepSide", why: "You won 5 of 6 T rounds last time: get the bomb down.", after: "scrim1" }];
  w1.feelResult = { ...(w1.feelResult ?? {}), contracts: [{ kind: "plant", who: "", target: 2, count: 1, done: 0 }] };
  w1.feelRewards = [];
  // a player who left the clan, with a memory of last season's night with the same id
  const lineup = w1.result.teams[0].map((l: V) => l.id).filter(Boolean);
  const left = v.career.players.find((p: V) => p.clan !== v.career.clan.id && !lineup.includes(p.id) && p.clan !== w1.vs);
  left.memories = [{ week: 1, night: "w1", key: "memories.scrimWorst.0", args: { d: 7, k: 5, star: "Nap", starId: "nap" }, weight: 2, count: 1 }];
  const mine = v.career.players.filter((p: V) => lineup.includes(p.id));
  mine.forEach((p: V) => (p.memories = [{ week: 1, night: "w1", key: "memories.nightMatchLost", args: { us: w1.result.score[0], them: w1.result.score[1], vsName: "Night Shift", k: 10, d: 12 }, weight: -1, count: 1 }]));
  const f = fake(v);
  const { errors } = await open(page, { section: "career", handle: f.handle });
  const changed = page.locator(".career-changed");
  await expect(changed).toBeVisible();
  const many = changed.locator('li[data-changed="many"]');
  await expect(many).toHaveCount(1);
  await expect(many).toContainText("remember it: lost to Night Shift");
  await expect(many).toContainText(`${mine[0].name} 10-12`);
  await expect(changed).not.toContainText(left.name);
  const goals = page.locator("[data-feel-goals]");
  await expect(goals).toContainText("Missed: plant 2 bombs (1 of 2)");
  await expect(goals).toContainText("Set after Scrim vs Sauna Rush. You won 5 of 6 T rounds last time");
  await shot(page, "result");
  expect(errors).toEqual([]);
});

test("Why you lost: each round points at its note, the note is written once (C-029)", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "why"));
  const v = fixture("after-match");
  const w1 = v.career.nights.find((n: V) => n.id === "w1");
  w1.result.coach = [
    { kind: "keep", key: "coach.keepBest", args: { name: "Nap", k: 15, d: 16 }, rounds: [], replay: null },
    { kind: "cost", key: "coach.costPlace", args: { place: "Alley", count: 15, deaths: 42 }, rounds: [1, 2, 3, 4], replay: null },
  ];
  const f = fake(v);
  const { errors } = await open(page, { section: "career", handle: f.handle });
  // (the "this cost you" note first, as the page sorts them)
  await expect(page.locator(".wk-whyn .wk-wn").first()).toContainText("Note 1");
  const refs = page.locator(".wk-rtab .wk-note-ref");
  await expect(refs).toHaveCount(4);
  await expect(refs.first()).toHaveText("Note 1: This cost you");
  await expect(page.locator(".wk-rtab")).not.toContainText("15 of your 42 deaths");
  await shot(page, "why");
  expect(errors).toEqual([]);
});

test("League: week 8 is on the road from week 1, the region's league in its history (C-018, C-016)", async ({ page }) => {
  const v = fixture("regions-eu-new");
  v.past.seasons = [{ season: "fall", year: 2003, division: "open", league: "Night Bus League", champion: "euo7", championName: "Last Bus Home", runnerUp: "euo6", runnerUpName: "Fika Break", final: [13, 9], before: true }];
  const f = fake(v);
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await careerNav(page, "League").click();
  const road = page.locator(".lg-road .lg-leg").first();
  await expect(road.locator(".lg-step")).toHaveCount(8);
  await expect(road.locator(".lg-step").last()).toContainText("Week 8: by the table");
  await expect(page.locator(".lg-stage, .career-league")).toContainText("of 8");
  await expect(page.locator(".career-past")).toContainText("The Night Bus League since spring 2003.");
  await expect(page.locator(".career-past")).not.toContainText("Dial Tone");
  await shot(page, "league-road");
  expect(errors).toEqual([]);
});

test("season end: the playoffs and the World Finals played without you show who won, not ? (C-027)", async ({ page }) => {
  const v = fixture("regions-away");
  const s = v.career.league;
  const me = v.career.clan.id;
  const others = s.clans.filter((c: string) => c !== me);
  s.fixtures.push({ week: 9, stage: "semi", a: me, b: others[0], map: "de_dust2", score: [8, 13], how: "quick" });
  s.fixtures.push({ week: 9, stage: "semi", a: others[1], b: others[2], map: "de_dust2", score: [13, 6], how: "quick" });
  s.fixtures.push({ week: 10, stage: "final", a: others[0], b: others[1], map: "de_inferno", score: [13, 11], how: "quick" });
  s.ended = "semi";
  v.career.nights.forEach((n: V) => (n.state = "done"));
  const f = fake(v);
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await careerNav(page, "League").click();
  const legs = page.locator(".lg-road .lg-leg");
  const playoffs = legs.nth(1);
  await expect(playoffs.locator(".lg-step").first()).toContainText("8 : 13");
  const fin = playoffs.locator(".lg-step").last();
  await expect(fin).toHaveClass(/without/);
  await expect(fin).toContainText("Final:");
  await expect(fin.locator(".lg-q")).toHaveCount(0);
  const worlds = legs.nth(2);
  await expect(worlds.locator(".lg-step.without")).toHaveCount(3);
  await expect(worlds.locator(".lg-step").last()).toContainText("Grand final:");
  await expect(page.locator(".lg-road")).not.toContainText("?");
  await shot(page, "season-end-road");
  expect(errors).toEqual([]);
});

test("Career settings: Rival skill in the takeover list's numbers, one storage limit (C-021)", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "settings"));
  const v = fixture("regions-eu-new");
  const f = fake(v);
  const { errors } = await open(page, { section: "career", handle: f.handle });
  const clans = v.world.regions.find((r: V) => r.home).clans.filter((x: V) => x.id !== v.career.clan.id).map((x: V) => Math.round(x.strength));
  await expect(page.getByText(`The Night Bus League's other clans now: strength ${Math.min(...clans)} to ${Math.max(...clans)}`)).toBeVisible();
  await expect(page.locator(".career-recordings")).toContainText("Up to 500 MB");
  await expect(page.locator(".career-recordings")).not.toContainText("2 GB");
  await expect(page.getByText("Open clans about")).toHaveCount(0);
  await shot(page, "settings");
  expect(errors).toEqual([]);
});

test("the fund: a Locker room spend is a line of the week (C-024)", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "fund"));
  const v = fixture("after-match");
  v.money.ledger.push({ week: 2, night: "", fund: 23, lines: [{ key: "more.money.locker", label: "lockerroom:ev.lanMoney.choices.0.label", args: { name: "Celery", cost: 15 }, amount: -15 }] });
  v.career.fund = 23;
  const f = fake(v);
  const { errors } = await open(page, { section: "career", handle: f.handle });
  const led = page.locator(".rooms-led");
  await expect(led.locator("tr")).toHaveCount(5);
  await expect(led).toContainText("Locker room:");
  await expect(led).toContainText("−$15");
  await expect(led).toContainText("Server");
  await shot(page, "fund");
  expect(errors).toEqual([]);
});

test("the Locker room after your season ended says next season; sitting out with no bench says so (C-020, C-019)", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.tab", "locker"));
  const v = fixture("after-match");
  const c = v.career;
  c.events.forEach((e: V) => (e.answer = e.answer ?? 0));
  c.events.push({ id: "warmupRoutine", who: "nap", chan: "#clan", night: "w1", args: { name: "Nap", g: "m", off: true }, answer: null });
  const i = c.events.length - 1;
  v.locker = { pending: [{ i, id: "warmupRoutine", key: "lockerroom:ev.warmupRoutine", ctx: "lockerroom:ev.warmupRoutine.context", choices: 2, default: 0, deck: true, fx: [[{ k: "teamUp" }], [{ k: "sitOutNoBench" }]] }] };
  const f = fake(v);
  const { errors } = await open(page, { section: "career", handle: f.handle });
  const ans = page.locator('.career-irc-answer[data-event="warmupRoutine"]');
  await expect(ans).toBeVisible();
  await expect(ans.locator('[data-choice="0"]')).toContainText("warmup is mandatory. starting next season");
  await expect(ans).not.toContainText("sunday");
  await expect(ans.locator('[data-choice="1"]')).toContainText("Nobody's on the bench, so");
  await shot(page, "locker-off");
  expect(errors).toEqual([]);
});

test("watching another clan's match: no Get ready steps above it (C-017)", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem("ls.career.tab", "night");
    sessionStorage.setItem("ls.career.pick", JSON.stringify({ tab: "night", night: "match:0:m-x", at: Date.now() }));
  });
  const v = fixture("league");
  const f = fake(v);
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await expect(page.locator(".career[data-tab='night']")).toBeVisible();
  await expect(page.locator(".hm-rail")).toHaveCount(0);
  await shot(page, "watch-other");
  expect(errors).toEqual([]);
});

test("new career: the region's league in the world text; the takeover preview and the career share a seed (C-016, C-023)", async ({ page }) => {
  await page.addInitScript(() => localStorage.removeItem("ls.career.inside"));
  const world = fixture("world");
  const regions = fixture("regions-eu-new").world.regions.map((r: V) => ({ id: r.id, league: r.league, countries: r.countries }));
  const asked: string[] = [];
  const posts: [string, unknown][] = [];
  const { errors } = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: unknown, q?: URLSearchParams) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post) posts.push([path, body]);
      if (path === "/api/career") return fixture("rooms-list");
      if (path === "/api/career/world") {
        asked.push(`${q?.get("region") ?? ""}|${q?.get("seed") ?? ""}`);
        return q?.get("region") === "eu" ? fixture("regions-takeover-eu") : { ...world, regions };
      }
      if (path === "/api/career/hall") return { careers: [] };
      return fixture("regions-eu-new");
    },
  });
  await page.getByRole("button", { name: "New career" }).click();
  await newCareerStep(page, "Your clan");
  await page.getByRole("group", { name: "Your clan" }).getByRole("button", { name: /Build your own/ }).click();
  await page.locator(".career-own").getByLabel("Home country").selectOption("de");
  await newCareerStep(page, "More options");
  await expect(page.getByText(/A world from \d+: the Night Bus League/)).toBeVisible();
  await expect(page.getByText(/the Dial Tone League, its clans/)).toHaveCount(0);
  await shot(page, "newc-world");
  // take over a clan in Western Europe: the preview asked with a seed, the start sends the same
  await newCareerStep(page, "Your clan");
  await page.getByRole("group", { name: "Your clan" }).getByRole("button", { name: /Take over a clan/ }).click();
  await page.getByRole("group", { name: "The region to take over a clan in" }).getByRole("button", { name: "Western Europe" }).click();
  await expect(page.locator(".rooms-tlist").getByRole("radio")).toHaveCount(7);
  const eu = asked.find((a) => a.startsWith("eu|"))!;
  const seed = eu.split("|")[1];
  expect(seed).toMatch(/^w[a-z0-9]+$/);
  await page.locator(".rooms-ncr").getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/career/new").length).toBe(1);
  expect(posts.find(([p]) => p === "/api/career/new")![1]).toMatchObject({ kind: "takeover", takeover_region: "eu", seed });
  expect(errors).toEqual([]);
});
