// The Career page (views/career/Career.tsx) with every request faked (bots.config.ts). The
// answers are fixtures the Rust side wrote from real results of Career nights played on the
// bench (career/mod.rs, career_ui_fixtures), so the page is tested against what the app sends.
// LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `career-${name}`);
const tab = (page: Page, name: string) => page.locator(".career-tabs").getByRole("tab", { name });
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

/** Career's answers: a list, and the open career's view (changed by what the page posts) */
function career(views: Record<string, unknown>, start: string, posts: [string, unknown][] = []) {
  let now = start;
  const list = fixture("list");
  return {
    posts,
    set: (v: string) => (now = v),
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post) posts.push([path, body]);
      if (path === "/api/career") return now === "none" ? { careers: [] } : list;
      if (path === "/api/career/new") return (now = "fresh"), views.fresh;
      if (path.endsWith("/play")) return (now = "playing"), views.playing;
      if (path.endsWith("/answer")) return (now = "answered"), views.answered;
      return views[now];
    },
  };
}
const VIEWS = () => Object.fromEntries(["fresh", "playing", "after-scrim", "answered", "after-match"].map((n) => [n, fixture(n)]));

test("first time: start a career, then the week", async ({ page }) => {
  const c = career(VIEWS(), "none");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await expect(page.getByRole("heading", { name: "Career", level: 1 })).toBeVisible();
  await expect(page.locator(".career-first .career-sub")).toHaveText("Run a CS clan, 2003-2007");
  await expect(page.locator("aside").getByRole("button", { name: /Career/ })).toContainText("Run a CS clan, 2003-2007");
  await shot(page, "first");
  await page.getByRole("button", { name: "Start a career" }).click();
  await expect(page.getByRole("heading", { name: "Basement Heroes", level: 1 })).toBeVisible();
  expect(c.posts.map(([p]) => p)).toEqual(["/api/career/new"]);
  // the two nights, the scrim first with Play; tonight's five with their numbers
  const nights = page.locator(".career-night");
  await expect(nights).toHaveCount(2);
  await expect(nights.nth(0)).toContainText("vs Sauna Rush");
  await expect(nights.nth(0)).toContainText("12 rounds, all of them played");
  await expect(nights.nth(1)).toContainText("vs Night Shift");
  await expect(nights.nth(1)).toContainText("First to 16 of 30 rounds");
  await expect(nights.nth(0).getByRole("button", { name: "Play it in the game" })).toBeEnabled();
  await expect(nights.nth(1).getByRole("button")).toHaveCount(0);
  const five = page.locator(".career-players").first().locator(".career-player h4");
  await expect(five).toHaveText(["You", "Leek", "Nap", "Celery", "Squishy"]);
  await expect(page.getByRole("meter", { name: "Aim" }).first()).toHaveAttribute("aria-valuenow", "78");
  await expect(page.locator(".career-bench")).toContainText("Ethan007");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "week");
  expect(errors).toEqual([]);
});

test("playing a night: it starts the game, then shows the live score", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  await open(page, { section: "career", handle: c.handle, game_open: true });
  const play = page.locator(".career-night").first().getByRole("button", { name: "Play it in the game" });
  await play.click();
  await expect(page.locator(".career-playing")).toContainText("Round 8 of 12: 4 - 3");
  expect(c.posts).toEqual([["/api/career/c-20430-1/play", { night: "scrim1", lang: expect.any(String) }]]);
  await expect(page.locator(".career-playing")).toContainText("Finish it in the game");
  await shot(page, "playing");
});

test("a night with no result back: play it again", async ({ page }) => {
  const c = career(VIEWS(), "playing");
  await open(page, { section: "career", handle: c.handle });
  await expect(page.locator(".career-playing")).toContainText("No result came back");
  await expect(page.getByRole("button", { name: "Play it again" })).toBeEnabled();
});

test("after the scrim: the Locker room waits, the answers go back", async ({ page }) => {
  const views = VIEWS();
  const c = career(views, "after-scrim");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  // the match night waits for the Locker room
  await expect(page.locator(".career-night").nth(1)).toContainText("waiting for an answer first");
  await expect(tab(page, /Locker room/)).toContainText(String(views["after-scrim"].waiting));
  await tab(page, /Locker room/).click();
  const log = page.getByRole("log");
  await expect(log).toContainText("vs Sauna Rush");
  // the event's lines, then its numbered answers
  const answers = page.locator(".career-irc-choice");
  await expect(answers.first()).toBeVisible();
  // who's waiting is shown with what they remember
  await expect(page.locator(".career-person h4")).toContainText("remembers");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "locker");
  await answers.first().click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0][0]).toBe("/api/career/c-20430-1/answer");
  expect(c.posts[0][1]).toEqual({ event: expect.any(Number), choice: 0 });
  // all answered: no choices left anywhere, and the match can be played
  await expect(page.locator(".career-irc-choice")).toHaveCount(0);
  await tab(page, "This week").click();
  await expect(page.locator(".career-night").nth(1).getByRole("button", { name: "Play it in the game" })).toBeEnabled();
  expect(errors).toEqual([]);
});

test("the result: score, player of the match, rounds, scoreboards, what it changed", async ({ page }) => {
  const views = VIEWS();
  const c = career(views, "after-match");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await tab(page, "Last result").click();
  const match = views["after-match"].career.nights[1].result;
  const [us, them] = match.score;
  await expect(page.locator(".career-hero h1")).toHaveText(us > them ? "Victory" : us < them ? "Defeat" : "Draw");
  await expect(page.locator(".career-hero-score")).toHaveText(`${us} : ${them}`);
  await expect(page.locator(".career-round")).toHaveCount(match.log.length);
  await expect(page.locator(".career-board")).toHaveCount(2);
  await expect(page.locator(".career-board").first().locator("tbody tr")).toHaveCount(match.teams[0].length);
  await expect(page.locator(".career-potm b")).not.toBeEmpty();
  await expect(page.locator(".career-changed li").first()).toContainText("remembers");
  // the scrim's result too
  await page.getByRole("button", { name: /Scrim: vs Sauna Rush/ }).click();
  await expect(page.locator(".career-hero")).toContainText("Sauna Rush");
  expect(await noSideScroll(page)).toBe(true);
  await page.getByRole("button", { name: /Match night: vs Night Shift/ }).click();
  await shot(page, "result");
  expect(errors).toEqual([]);
});

test("Play links back to the career", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  await open(page, { section: "play", handle: c.handle });
  await expect(page.locator(".continue-career")).toContainText("Continue your career: Basement Heroes, Spring 2004 week 1");
  await page.locator(".continue-career").getByRole("button", { name: "Open Career" }).click();
  await expect(page.getByRole("heading", { name: "Basement Heroes", level: 1 })).toBeVisible();
});
