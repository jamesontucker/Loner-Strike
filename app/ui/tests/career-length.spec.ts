// Career length (length.rs, past.rs): the New career screen's start year and season length with
// the estimate updating as you pick, what's sent to start it, and inside a career the Length row
// in Settings (short to normal between seasons) and the League page's history. Every request is
// faked (app-fakes.ts). LS_SHOTS=<folder>: pictures at the project's width and at 440.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerTab, careerNav, newCareerStep } from "./app-fakes";
import { moreCareer, openMore } from "./more-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `length-${name}`);
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
const tab = (page: Page, name: string) => careerNav(page, name);

/** the same state at 440 wide (a phone), then back */
async function narrow(page: Page, name: string) {
  const w = page.viewportSize()!;
  await page.setViewportSize({ width: 440, height: 900 });
  await shot(page, name);
  expect(await noSideScroll(page)).toBe(true);
  await page.setViewportSize(w);
}

/** what the app sends with the world (length.rs choices) */
const CHOICES = { years: [2003, 2004, 2005, 2006, 2007], default: 2004, lengths: ["normal", "short"], finale: 2007, seasonsPerYear: 4, weeks: { normal: 8, short: 6 }, clans: { normal: 8, short: 6 }, playoffNights: 2, minutesPerNight: 26, lockWeek: { normal: 6, short: 4 } };

/** a short career that started in 2006, between two seasons, with the league's past */
function shortView() {
  const v = fixture("fresh");
  v.career.year = 2006;
  v.length = { startYear: 2006, length: "short", weeks: 6, clans: 6, lockWeek: 4, toNormal: true, wasShort: null, estimate: { seasons: 8, nights: 64, hours: 27.7, months: 7.4 } };
  const s = (season: string, year: number, champion: string, championName: string, runnerUp: string, runnerUpName: string, before = true) => ({ season, year, division: "open", league: null, champion, championName, runnerUp, runnerUpName, final: [16, 12], before });
  v.past = {
    founded: 2003,
    rivalry: { a: "ns", b: "lb", aName: "Rampage Gaming", bName: "Syndicate", finals: 3 },
    seasons: [
      s("winter", 2005, "ns", "Rampage Gaming", "lb", "Syndicate"), s("fall", 2005, "lb", "Syndicate", "ns", "Rampage Gaming"), s("summer", 2005, "ns", "Rampage Gaming", "pr", "Outlaws"),
      s("spring", 2005, "56k", "Lethal Injection", "ns", "Rampage Gaming"), s("winter", 2004, "ns", "Rampage Gaming", "lb", "Syndicate"), s("fall", 2004, "pr", "Outlaws", "cad", "Ctrl+Alt+Defeat"),
      s("summer", 2004, "lb", "Syndicate", "duh", "Dial-Up Demons"), s("spring", 2004, "ns", "Rampage Gaming", "nsn", "No-Scope Nation"),
    ],
  };
  return v;
}

function career(start: string) {
  let now = start;
  const posts: [string, unknown][] = [];
  const views: Record<string, unknown> = {};
  const view = (n: string) => (views[n] ??= n === "short" ? shortView() : fixture(n));
  return {
    posts,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return now === "none" ? { careers: [] } : fixture("rooms-list");
      if (path === "/api/career/world") return { ...fixture("world"), length: CHOICES };
      if (path === "/api/career/hall") return fixture("hall");
      if (path === "/api/career/new") return (now = "fresh"), view(now);
      if (path.endsWith("/length")) {
        const v = structuredClone(view(now)) as ReturnType<typeof shortView>;
        v.length = { ...v.length, length: "normal", toNormal: false, wasShort: { season: "spring", year: 2006 } };
        return (views[now] = v);
      }
      return view(now);
    },
  };
}

test("New career: the start year and season length, the estimate as you pick", async ({ page }) => {
  const c = career("none");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await page.getByRole("button", { name: "Start your first career" }).click();
  await expect(page.getByRole("heading", { name: "New career", level: 1 })).toBeVisible();
  // (careerux: the start year and season length are in step 4, More options)
  await newCareerStep(page, "More options");
  const world = page.locator(".rooms-ncs").first();
  const years = page.getByRole("radiogroup", { name: "Starts in" });
  const length = page.getByRole("radiogroup", { name: "Season length" });
  const est = world.locator(".rooms-estimate");
  const sum = page.locator(".rooms-ncr");
  // the defaults: spring 2004, normal seasons: 16 seasons to the finale, about 70 hours
  await expect(years.getByRole("radio")).toHaveCount(5);
  await expect(years.getByRole("radio", { name: /Spring 2004/ })).toHaveAttribute("aria-checked", "true");
  await expect(length.getByRole("radio", { name: /^Normal/ })).toHaveAttribute("aria-checked", "true");
  await expect(est).toHaveText(/About 16 seasons to the 2007 finale · ~70 h at a typical mix/);
  await expect(world).toContainText("The league already has 4 seasons behind it");
  await expect(sum).toContainText("Spring 2004");
  await expect(sum).toContainText("Normal, 16 seasons · ~70 h");
  await newCareerStep(page, "How it plays");
  await expect(page.locator(".rooms-rc svg")).toHaveAttribute("aria-label", /Open, 2004 to .* Invite, 2007/);
  await newCareerStep(page, "More options");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "new-default");
  await narrow(page, "new-default");
  // 2003: the league's first season, no past
  await years.getByRole("radio", { name: /Spring 2003/ }).click();
  await expect(world).toContainText("The CXL – Cyberstrike Amateur League's first season");
  await expect(est).toHaveText(/About 20 seasons/);
  // spring 2006, short seasons: 8 seasons of 8 nights, about 30 hours; the text says why it's fair
  await years.getByRole("radio", { name: /Spring 2006/ }).click();
  await length.getByRole("radio", { name: /^Short/ }).click();
  await expect(length.getByRole("radio", { name: /^Short/ })).toContainText("6 clans, 6 league weeks");
  await expect(world).toContainText("6 clans: everyone plays everyone once (5 weeks), week 6 by the table, then the playoffs.");
  await expect(world).toContainText("rosters lock after week 4");
  await expect(world).toContainText("The league already has 12 seasons behind it");
  await expect(est).toHaveText(/About 8 seasons to the 2007 finale · ~30 h at a typical mix/);
  await expect(sum).toContainText("Spring 2006");
  await expect(sum).toContainText("Short, 8 seasons · ~30 h");
  // Rival skill's chart starts in the start year
  await expect(est).not.toContainText("Real time");
  await newCareerStep(page, "How it plays");
  await expect(page.locator(".rooms-rc svg")).toHaveAttribute("aria-label", /Open, 2006 to .* Invite, 2009/);
  // Real time: the months on the calendar, with the nights picked (two: about 7; three: about 5)
  await page.getByRole("radiogroup", { name: "Pace" }).getByRole("radio", { name: /^Real time/ }).click();
  await expect(sum).toContainText("Real time: about 7 months");
  await page.getByRole("group", { name: "Match nights" }).getByRole("button", { name: "Friday" }).click();
  await newCareerStep(page, "More options");
  await expect(est).toContainText("Real time: about 5 months");
  await expect(sum).toContainText("Real time: about 5 months");
  // normal again: 8 seasons of 10 nights, about 35 hours and 6 months on three nights
  await length.getByRole("radio", { name: /^Normal/ }).click();
  await expect(est).toContainText("About 8 seasons to the 2007 finale · ~35 h");
  await expect(est).toContainText("Real time: about 6 months");
  await length.getByRole("radio", { name: /^Short/ }).click();
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "new-2006-short");
  await narrow(page, "new-2006-short");
  // started: the year and length go with the rest
  await sum.getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0][0]).toBe("/api/career/new");
  expect(c.posts[0][1]).toMatchObject({ start_year: 2006, length: "short", pace: "realtime", nights: [0, 3, 5] });
  expect(errors).toEqual([]);
});

test("New career: the defaults send nothing new (an older app reads it the same)", async ({ page }) => {
  const c = career("none");
  await open(page, { section: "career", handle: c.handle });
  await page.getByRole("button", { name: "Start your first career" }).click();
  await page.locator("[data-quick-start]").getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  const body = c.posts[0][1] as Record<string, unknown>;
  expect("start_year" in body || "length" in body).toBe(false);
});

test("Inside a short career: Settings' Length row turns it normal between seasons; the League's history", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  const c = career("short");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await careerTab(page, "Career settings");
  const row = page.locator(".rooms-length-row");
  await expect(row).toContainText("Started spring 2006");
  await expect(row).toContainText("Short seasons");
  await expect(row).toContainText("between two seasons, never back");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "settings");
  await narrow(page, "settings");
  await row.getByRole("button", { name: "Normal seasons from next season" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Normal seasons from next season" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/length", { length: "normal" }]);
  await expect(row).toContainText("Normal seasons");
  await expect(row).toContainText("Short seasons until Spring 2006");
  await expect(row.getByRole("button", { name: "Normal seasons from next season" })).toHaveCount(0);
  // League › Past seasons: the champions, newest first, the older ones folded (UX-d P6)
  await tab(page, "League").click();
  await careerTab(page, "past seasons");
  const past = page.locator(".career-past");
  await expect(past.getByRole("heading", { name: "League history" })).toBeVisible();
  await expect(past).toContainText("The CXL Open since spring 2003. Rampage Gaming and Syndicate have met in 3 finals.");
  await expect(past.locator("> .panel > ul > li")).toHaveCount(6);
  await expect(past.locator("li").first()).toContainText("Winter 2005: Rampage Gaming beat Syndicate 16-12 in the final · before you");
  await expect(past.getByText("2 more seasons")).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  // (the history is far down the page, which scrolls inside the window: a picture of it alone)
  for (const width of [page.viewportSize()!.width, 440]) {
    const w = page.viewportSize()!;
    await page.setViewportSize({ width, height: 900 });
    await past.locator("summary").click();
    if (process.env.LS_SHOTS) await past.screenshot({ path: `${process.env.LS_SHOTS}/length-league-${width}.png` });
    expect(await noSideScroll(page)).toBe(true);
    await past.locator("summary").click();
    await page.setViewportSize(w);
  }
  expect(errors).toEqual([]);
});

test("A rival's site shows its league titles from the history", async ({ page }) => {
  const c = moreCareer("more-full", (v) => {
    v.past = { founded: 2003, rivalry: null, seasons: [
      { season: "winter", year: 2003, division: "open", league: null, champion: "ns", championName: "Rampage Gaming", runnerUp: "lb", runnerUpName: "Syndicate", final: [16, 9], before: true },
      { season: "summer", year: 2003, division: "open", league: null, champion: "ns", championName: "Rampage Gaming", runnerUp: "pr", runnerUpName: "Outlaws", final: [16, 14], before: true },
      { season: "spring", year: 2003, division: "open", league: null, champion: "lb", championName: "Syndicate", runnerUp: "ns", runnerUpName: "Rampage Gaming", final: [16, 12], before: true },
    ] };
  });
  const { errors } = await openMore(page, c, "m-rivalsite", "ns");
  const block = page.locator('[data-more="RivalSite"] [data-block="titles"]');
  await expect(block).toContainText("League titles");
  await expect(block.locator("li")).toHaveText(["Winter 2003: beat Syndicate 16-9", "Summer 2003: beat Outlaws 16-14"]);
  if (process.env.LS_SHOTS) await page.locator('[data-more="RivalSite"] .lcol').first().screenshot({ path: `${process.env.LS_SHOTS}/length-rivalsite-${page.viewportSize()!.width}.png` });
  expect(errors).toEqual([]);
});
