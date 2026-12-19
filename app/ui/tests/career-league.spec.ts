// Career's League, Practice and Scouting tabs (views/career/LeagueTab.tsx, PracticeTab.tsx,
// Scouting.tsx; mockup v5 09, 14, 15) with every request faked. The views are the Rust side's
// fixtures (tests/fixtures/career), a few with candidates or a scouting report put in.
// LS_SHOTS=<folder>: also takes pictures at the project's width and on a phone.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerTab, careerNav, newCareerStep } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const tab = (page: Page, name: string) => careerNav(page, name);
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
/** a picture at the project's width, then one on a phone (390 x 844) */
async function shots(page: Page, name: string) {
  await page.evaluate(() => document.querySelectorAll("*").forEach((e) => { if (e.scrollTop > 0 && !e.matches("[role=log]")) e.scrollTop = 0; }));
  await picture(page, `career-${name}`);
  const w = page.viewportSize()!;
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(200);
  const wide = await page.evaluate(() => [...document.querySelectorAll(".lg *, .pr *, .sc *")].filter((e) => e.getBoundingClientRect().right > window.innerWidth + 1).slice(0, 6).map((e) => `${e.tagName}.${e.className}`));
  expect(wide).toEqual([]);
  if (w.width === 1440) await picture(page, `career-${name}`);
  await page.setViewportSize(w);
}

type V = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
/** The career's answers: the list, the view, and what the page posts */
function career(view: V) {
  const posts: [string, unknown][] = [];
  let now = view;
  return {
    posts,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      // (crest pictures are written as a career opens: crestFiles.ts, career-clan.spec.ts tests them)
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return fixture("list");
      if (path === "/api/career/hall") return fixture("hall");
      if (path.endsWith("/say")) {
        now = structuredClone(now);
        const b = body as { chan: string; text: string };
        now.career.messages.push({ n: 999, chan: b.chan, who: "you", key: "talk.raw", args: { text: b.text }, night: "" });
        return now;
      }
      if (path.endsWith("/tryout")) {
        now = structuredClone(now);
        const b = body as { player: string; what: string };
        if (b.what === "report") now.career.players.find((p: V) => p.id === b.player).known = "report";
        return now;
      }
      return now;
    },
  };
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
});

test("league tab: the next match on the stage, the season road, the map and the table", async ({ page }) => {
  const c = career(fixture("league"));
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await tab(page, "League").click();
  // the stage: your next match night (week 4 at Ctrl Alt Defeat), crests, two of each five
  const stage = page.getByRole("region", { name: "Your next match" });
  await expect(stage).toContainText("Basement Heroes");
  await expect(stage).toContainText("Ctrl Alt Defeat");
  await expect(stage).toContainText("Week 4 of 7 on de_cbble.");
  await expect(stage.locator(".career-crest")).toHaveCount(2);
  await expect(stage.locator(".career-portrait")).toHaveCount(4);
  // the road: seven league weeks, three played with their scores, week 4 now; playoffs and Worlds to come
  const league = page.getByRole("region", { name: "Dial Tone League" });
  await expect(league.locator(".lg-step")).toHaveCount(7);
  // (as seen: the won/lost mark is for color vision modes only, hidden in the usual colors)
  await expect(league.locator(".lg-step.past")).toHaveText(["4 : 16", "16 : 14", "19 : 15"], { useInnerText: true });
  await expect(league.locator(".lg-step.past .lost")).toHaveCount(1);
  await expect(league.locator(".lg-step.now")).toHaveText("Week 4");
  await expect(page.getByRole("region", { name: "Playoffs" }).locator(".lg-q")).toHaveCount(2);
  await expect(page.getByRole("region", { name: "World Finals" })).toContainText("A ballroom in Rotterdam");
  // the table: crests, you, the dashes under 4th, the rivals
  const rows = page.locator(".lg-table tbody tr");
  await expect(rows).toHaveCount(8);
  await expect(rows.locator(".career-crest")).toHaveCount(8);
  await expect(rows.nth(3)).toHaveClass(/you/);
  await expect(rows.nth(3)).toHaveClass(/cut/);
  await expect(page.locator(".lg-tablebox")).toContainText("Above the dashes goes to the playoffs.");
  // the map: home is North America; another region shows its line
  await expect(page.locator(".lg-world path[data-reg].home")).toHaveCount(1);
  await expect(page.locator(".lg-wcap")).toContainText("Dial Tone League. Every clan has a Kevin. Some have two.");
  await page.getByRole("group", { name: "Regions" }).getByRole("button", { name: "Western Europe" }).click();
  await expect(page.locator(".lg-wcap")).toContainText("Western Europe. Nine languages on one vent server.");
  await expect(page.locator(".lg-wcap")).toContainText("From here: Sauna Rush.");
  await page.getByRole("group", { name: "Regions" }).getByRole("button", { name: "North America" }).click();
  // the week's matches and the rest are still there
  await expect(page.locator(".career-fixture", { hasText: "Round 12 of 30" })).toHaveCount(1);
  // (the league's settings live in Career settings now; the League tab links there)
  await expect(page.getByRole("radiogroup", { name: "Match simulation" })).toHaveCount(0);
  await expect(page.locator(".lg-settings-link").getByRole("button", { name: "Career settings" })).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "league2");
  // Get ready: the night's own page, as Get ready is on the Week
  await stage.getByRole("button", { name: "Get ready" }).click();
  await expect(page.locator(".wk-nightpage, .wk-matchpage")).toBeVisible();
  expect(errors).toEqual([]);
});

test("league tab: a season's end on the stage, and the World Finals on the road", async ({ page }) => {
  const c = career(fixture("worlds-veto"));
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "League").click();
  const worlds = page.getByRole("region", { name: "World Finals" });
  await expect(worlds).toHaveClass(/on/);
  await expect(page.locator(".career-worlds-groups .career-crest").first()).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "league2-worlds");
});

test("practice tab: the scrim night, #find-a-scrim, offers, plans to drill, what they know, the coach", async ({ page }) => {
  const v = fixture("after-match");
  v.knows = fixture("practice").knows;
  v.knows.sides = { "3-1-1 A": "T", "Split B": "T", "Execute A": "T", "2-2-1 B": "CT" };
  const c = career(v);
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await tab(page, "Practice").click();
  await expect(page.locator(".pr-hdr")).toContainText(/(Mon|Tues|Wednes|Thurs|Fri|Satur|Sun)day is a scrim night\. 1 book an opponent below or pick a sparring team, 2 for a dry run or a sparring team, tick the plans to drill; 3 play it or watch\./);
  // (careerux: the scrim's booked, so #find-a-scrim and the offers are one line until opened)
  await expect(page.locator(".pr-booked")).toContainText("Sauna Rush");
  await page.locator(".pr-booked").getByRole("button").click();
  // #find-a-scrim's log, and a line to post
  const fsc = page.getByRole("region", { name: "#find-a-scrim" });
  await expect(fsc.getByRole("log").locator(".pr-ln")).not.toHaveCount(0);
  // the week's scrim: Sauna Rush, booked
  const offers = page.locator(".pr-offs");
  await expect(offers).toContainText(/Offers for (Mon|Tues|Wednes|Thurs|Fri|Satur|Sun)day/);
  await expect(offers.locator(".pr-off").first()).toContainText("Sauna Rush");
  await expect(offers.locator(".pr-off").first()).toContainText("Booked");
  await expect(offers.locator(".career-crest").first()).toBeVisible();
  // the setup: the scrim first; what they know with the sides
  await expect(page.getByRole("radio", { name: /^Scrim/ })).toHaveAttribute("aria-checked", "true");
  const grid = page.getByRole("table", { name: "How well they know each plan" });
  await expect(grid.locator("tbody tr")).toHaveCount(5);
  await expect(grid.locator("thead small.CT")).toHaveCount(1);
  await expect(grid.locator(".career-portrait")).toHaveCount(5);
  // a dry run with one plan ticked: the green numbers show what it should gain
  await page.getByRole("radio", { name: /^Dry run/ }).click();
  await page.getByRole("group", { name: "Plans to drill" }).getByRole("checkbox", { name: /Split B/ }).check();
  await expect(grid.locator("tbody tr").first().locator("td").nth(3).locator("small")).toHaveText("+24");
  await expect(grid.locator("tbody tr").first().locator("td").nth(0).locator("small")).toHaveText("−2");
  await expect(page.locator(".pr-coach h2")).toHaveText(/^Coach/);
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "practice2");
  await page.getByRole("button", { name: "Set up and go to the night" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/practice", { what: "dryrun", style: "", drill: ["Split B"] }]);
  // (Set up and go to the night: the night's page, or the Week when the fake's view has no practice night)
  await expect(page.locator(".wk-nightpage, .wk-matchpage, .wk-week").first()).toBeVisible();
  // a sparring team playing like the rival; and a line posted in #find-a-scrim
  await expect(page.locator(".career").first()).not.toHaveAttribute("data-tab", "practice");
  await tab(page, "Practice").click();
  await page.getByRole("radio", { name: /^Sparring team/ }).click();
  await page.getByRole("radiogroup", { name: "They play like" }).getByRole("radio", { name: /Like Night Shift/ }).click();
  await page.getByRole("button", { name: "Set up and go to the night" }).click();
  await expect.poll(() => c.posts.length).toBe(2);
  expect(c.posts[1]).toEqual(["/api/career/c-20430-1/practice", { what: "spar", style: "rival", drill: [] }]);
  await expect(page.locator(".career").first()).not.toHaveAttribute("data-tab", "practice");
  await tab(page, "Practice").click();
  await page.locator(".pr-hdr").waitFor();
  if (await page.locator(".pr-booked").isVisible()) await page.locator(".pr-booked").getByRole("button").click();
  await fsc.locator(".pr-talk button").first().click();
  await expect.poll(() => c.posts.length).toBe(3);
  expect(c.posts[2][0]).toBe("/api/career/c-20430-1/say");
  expect(c.posts[2][1]).toMatchObject({ chan: "#find-a-scrim", event: null });
  await expect(fsc.getByRole("log")).toContainText("LF scrim");
  expect(errors).toEqual([]);
});

test("scouting tab: candidates and their five next to yours, the role's needs, what decides, their habits", async ({ page }) => {
  const v = fixture("league");
  const leek = v.career.players.find((p: V) => p.id === "leek");
  v.career.players.push(
    { ...structuredClone(leek), id: "wei", name: "Wei99", clan: "trial", pos: "entry", known: "seen", stats: { aim: 80, reflexes: 78, nerve: 72, teamwork: 66, aggression: 74, utility: 58 }, form: [0.9, 1.1, 1.3], memories: [], line: 1 },
    { ...structuredClone(leek), id: "toxic", name: "Toxic", clan: "trial", pos: "awp", known: "report", range: { aim: [88, 96], reflexes: [85, 95], nerve: [72, 88], teamwork: [20, 40], aggression: [70, 90], utility: [35, 55] }, report: { best: "aim", worst: "teamwork" }, form: [], memories: [], line: 2 },
  );
  v.scout = { clan: "cad", t_rounds: 24, ct_rounds: 22, t: [{ plan: "Fake A, go B", runs: 11, won: 6 }, { plan: "Rush B", runs: 8, won: 3 }], ct: [{ plan: "2-1-2", runs: 14, won: 8 }], t_site: "B", nights: 0, matches: 3 };
  const c = career(v);
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await tab(page, "Scouting").click();
  await expect(page.locator(".sc-hdr")).toContainText("Numbers are the players’ real ratings.");
  const people = page.getByRole("navigation", { name: "People to scout" });
  await expect(people.locator(".sc-pers")).toHaveCount(7);
  // (careerux: in Get ready tonight's five come first, then who's looking for a clan; F-02: tonight's
  // clan, the scrim's Sauna Rush, not the match night's)
  await expect(people).toContainText("Sauna Rush's five");
  await expect(people.locator(".sc-pers").first()).toContainText("Sauna Rush");
  await expect(people.locator(".sc-pers").filter({ hasText: "Wei99" })).toContainText("Entry, aim 80");
  await expect(people.locator(".sc-pers").filter({ hasText: "Wei99" })).toContainText("Seen at tryouts");
  await expect(people.locator(".sc-pers").filter({ hasText: "Toxic" })).toContainText("AWPer, aim 88–96");
  await people.locator(".sc-pers").filter({ hasText: "Wei99" }).click();
  // Wei99 next to your entry, Leek: exact numbers, the legend above the bars, the deciding gap
  const cmp = page.getByRole("region", { name: "Wei99 next to Leek" });
  await expect(cmp.getByRole("meter", { name: "Wei99: Aim" })).toHaveAttribute("aria-valuetext", "80");
  // Utility (grenades): its own row, the same bars and words as the rest
  await expect(cmp.locator(".sc-sl").filter({ hasText: "Utility" })).toContainText("how well the grenades land");
  await expect(cmp.getByRole("meter", { name: "Wei99: Utility" })).toHaveAttribute("aria-valuetext", "58");
  await expect(cmp.getByRole("meter", { name: "Leek: Utility" })).toHaveCount(1);
  await expect(cmp.locator(".sc-row")).toHaveCount(7);
  const legend = await cmp.locator(".sc-legend").boundingBox();
  const bar = await cmp.getByRole("meter").first().boundingBox();
  expect(legend!.y).toBeLessThan(bar!.y);
  await expect(cmp.locator(".sc-strk s")).not.toHaveCount(0);
  await expect(cmp.locator(".sc-dec")).toContainText("The deciding difference");
  await expect(cmp.locator(".sc-sl.hi")).toHaveCount(1);
  expect(await noSideScroll(page)).toBe(true);
  await shots(page, "scouting2");
  // Toxic: ranges, next to Nap; scout him again, invite him
  await people.locator(".sc-pers").filter({ hasText: "Toxic" }).click();
  const cmp2 = page.getByRole("region", { name: "Toxic next to Nap" });
  await expect(cmp2.getByRole("meter", { name: "Toxic: Teamwork" })).toHaveAttribute("aria-valuetext", "20–40");
  await expect(cmp2.locator(".sc-strk .sc-rng")).toHaveCount(6);
  await expect(cmp2.getByRole("meter", { name: "Toxic: Utility" })).toHaveAttribute("aria-valuetext", "35–55");
  await cmp2.getByRole("button", { name: "Invite to a tryout night" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/tryout", { player: "toxic", what: "night" }]);
  // an opponent: exact, plays for them (the invite goes on to the week once the app has it)
  await expect(page.locator(".career").first()).not.toHaveAttribute("data-tab", "scouting");
  await tab(page, "Scouting").click();
  await people.locator(".sc-pers").filter({ hasText: "Sauna Rush" }).first().click();
  await expect(page.locator(".sc-cmpw")).toContainText("Plays for Sauna Rush. Exact.");
  // the match night opponent's habits, said to be theirs
  await expect(page.locator("[data-scout-match]")).toContainText("Ctrl Alt Defeat's, your match night's opponent");
  const habits = page.locator(".sc-habits");
  await expect(habits).toContainText("Ctrl Alt Defeat's habits");
  await expect(habits).toContainText("Fake A, go B");
  await expect(habits.locator(".career-crest")).toHaveCount(1);
  expect(errors).toEqual([]);
});
