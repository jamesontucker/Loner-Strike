// Play > Match reviews and the coach's switch in Quick play (views/coach), with every request
// faked from reviews the Rust side made from a real Classic game on a server copy
// (career/localrun.rs local_coach_real): review.json read from the seat of a bot that played it
// (7-3, a plant), review-idle.json from the stand-in person's, who stood at spawn
// (playcoach/tests.rs review_again_from_a_recording). LS_SHOTS=<folder>: also pictures at
// 1440, 1280x800, 1024x680 and a phone (390).
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { MAPS, open } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const REVIEW = JSON.parse(readFileSync(join(here, "fixtures", "coach", "review.json"), "utf8"));
const IDLE = JSON.parse(readFileSync(join(here, "fixtures", "coach", "review-idle.json"), "utf8"));
const brief = (r: typeof REVIEW) => ({ id: r.id, at: r.at, map: r.map, mode: r.mode, score: r.outcome.score, rounds: r.outcome.rounds, minutes: r.minutes, bots: r.bots, team: r.team, you: { k: r.outcome.teams[0].find((l: { id: string }) => l.id === "you")?.k ?? 0, d: r.outcome.teams[0].find((l: { id: string }) => l.id === "you")?.d ?? 0 }, replay: !!r.recording, note: r.outcome.coach[0] ?? null });
const OLDER = { ...brief(REVIEW), id: "m1765500000", at: 1765500000, map: "de_inferno", score: [9, 4], note: null };

function coach(o: { on?: boolean; reviews?: unknown[]; recording?: boolean; idle?: boolean } = {}) {
  const state = { on: o.on ?? false, keep: 15, cap_mb: 300, modes: ["classic"], recording: o.recording ?? false, disk_mb: 31.4, reviews: o.reviews ?? [brief(REVIEW), OLDER] };
  const posts: [string, unknown][] = [];
  return {
    posts,
    state,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/coach")) return undefined;
      if (post) posts.push([path, body]);
      if (path === "/api/coach/settings") return Object.assign(state, body as object);
      if (path === "/api/coach") return state;
      if (path.endsWith("/delete")) return { ...state, reviews: state.reviews.slice(1) };
      const why = path.match(/\/why\/(\d+)$/);
      if (why) {
        const i = Number(why[1]);
        return { ok: true, round: i, won: REVIEW.outcome.log[i].w === 0, reasons: REVIEW.more[i].why, said: null };
      }
      if (path === `/api/coach/reviews/${REVIEW.id}`) return { ok: true, review: o.idle ? IDLE : REVIEW };
      return { ok: false, error: "That match review isn't here (it may have been removed)." };
    },
  };
}

const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

/** pictures: the project's own size, and from the large project also 1280x800 and a phone */
async function shots(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  const w = page.viewportSize()!;
  const sizes = w.width === 1440 ? [[1440, 900], [1280, 800], [390, 844]] : [[w.width, w.height]];
  for (const [width, height] of sizes) {
    await page.setViewportSize({ width, height });
    await page.waitForTimeout(350);
    expect(await noSideScroll(page), `${name} at ${width}: no sideways scroll`).toBe(true);
    await page.screenshot({ path: `${process.env.LS_SHOTS}/coach-${name}-${width}x${height}.png` });
    // (the page scrolls inside the window: a tall one shows all of it)
    const tall = await page.evaluate(() => Math.max(...[...document.querySelectorAll("main, .content")].map((e) => e.scrollHeight)) + 160);
    if (tall > height) {
      await page.setViewportSize({ width, height: Math.min(tall, 6000) });
      await page.waitForTimeout(350);
      await page.screenshot({ path: `${process.env.LS_SHOTS}/coach-${name}-${width}-all.png` });
    }
  }
  await page.setViewportSize(w);
}

test("Quick play: the coach's switch, off by default, says what it does and saves", async ({ page }) => {
  const c = coach();
  const { errors } = await open(page, { section: "play", maps: MAPS, handle: c.handle });
  const sw = page.locator(".coach-switch");
  await expect(sw).toBeVisible();
  await expect(sw.getByRole("button", { name: "Off" })).toHaveAttribute("aria-pressed", "true");
  await expect(sw).toContainText("Records this game and explains it afterward");
  await shots(page, "quickplay-off");
  await sw.getByRole("button", { name: "On" }).click();
  await expect.poll(() => c.posts).toEqual([["/api/coach/settings", { on: true }]]);
  await expect(sw.getByRole("button", { name: "On" })).toHaveAttribute("aria-pressed", "true");
  // another mode: Classic only, said
  await page.getByRole("button", { name: "Mode Classic" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Deathmatch" }).click();
  await expect(sw).toContainText("The coach reviews Classic games only.");
  // the reviews a click away
  await sw.getByRole("button", { name: "Match reviews" }).click();
  await expect(page.getByRole("heading", { name: "Match reviews", level: 2 })).toBeVisible();
  expect(errors).toEqual([]);
});

test("Match reviews: empty, then the list", async ({ page }) => {
  const c = coach({ reviews: [] });
  const { errors } = await open(page, { section: "reviews", handle: c.handle });
  await expect(page.getByRole("heading", { name: "Match reviews", level: 2 })).toBeVisible();
  await expect(page.locator(".coach-empty")).toContainText("No reviews yet. Turn the coach on, play a Classic game with bots");
  await shots(page, "empty");
  await page.getByRole("button", { name: "Go to Quick play" }).click();
  await expect(page.locator(".btn.launch")).toBeVisible();
  expect(errors).toEqual([]);
});

test("Match reviews: a review in full, with every round's why", async ({ page }) => {
  const c = coach({ on: true, recording: true });
  const { errors } = await open(page, { section: "reviews", handle: c.handle });
  await expect(page.locator(".coach-card")).toHaveCount(2);
  await expect(page.locator(".coach-rec")).toContainText("Recording your game now");
  await expect(page.locator(".coach-card").first()).toContainText(REVIEW.map);
  await expect(page.locator(".coach-card").first()).toContainText(`${REVIEW.outcome.score[0]} : ${REVIEW.outcome.score[1]}`);
  await shots(page, "list");
  await page.locator(".coach-card").first().click();
  const [us, them] = REVIEW.outcome.score;
  const title = us < them ? `Why you lost, ${us} : ${them}` : us > them ? `How you won, ${us} : ${them}` : `How it went, ${us} : ${them}`;
  await expect(page.getByRole("heading", { name: title, level: 2 })).toBeVisible();
  // Career's coach notes, the rounds that turned it, tips, every round
  await expect(page.locator(".wk-wn")).toHaveCount(REVIEW.outcome.coach.length);
  await expect(page.getByRole("heading", { name: "Rounds that turned it" })).toBeVisible();
  await expect(page.locator(".coach-swing")).toHaveCount(REVIEW.swings.length);
  await expect(page.locator(".coach-tips li")).toHaveCount(REVIEW.tips.length);
  await expect(page.locator(".wk-rstrip li")).toHaveCount(REVIEW.outcome.rounds);
  await expect(page.locator(".coach-rtab > tbody > tr")).toHaveCount(REVIEW.outcome.rounds);
  // Play's voice: your team's deaths, "keep doing this" about you, never a bot to build around
  const page1 = await page.locator(".coach-page").innerText();
  expect(page1).toContain("Your team died at");
  expect(page1).toContain("You went 7-3");
  expect(page1).not.toContain("Build around");
  // each round's Coach note is its own (or empty), not the map's note again and again
  const notes = await page.locator(".coach-rtab > tbody > tr > td:nth-child(7)").allInnerTexts();
  expect(notes.filter((x) => x.includes("Mid Doors") && x.includes("times out of"))).toHaveLength(0);
  expect(new Set(notes.filter(Boolean)).size).toBe(notes.filter(Boolean).length);
  // (no leftover keys: every line is words)
  expect(await page.locator(".coach-page").innerText()).not.toMatch(/\b(why|tip|swing|coach|review|week2)\.[a-zA-Z]+/);
  await shots(page, "review");
  // a lost round opened: why, its deaths, buys, grenades
  const lost = REVIEW.outcome.log.findIndex((x: { w: number }) => x.w === 1);
  const row = page.locator(".coach-rtab > tbody > tr").nth(lost);
  await row.getByRole("button", { name: "Why?" }).click();
  const open1 = page.locator(".coach-round-open");
  await expect(open1).toContainText(`Why we lost round ${lost + 1}`);
  await expect(open1.locator(".coach-deaths li")).toHaveCount(REVIEW.more[lost].deaths.length);
  await expect(open1).toContainText("Buys");
  await expect(open1).toContainText("Grenades");
  expect(await open1.innerText()).not.toMatch(/\b(why|review)\.[a-zA-Z]+/);
  await shots(page, "round");
  // the strip opens a round too
  await page.locator(".wk-strip-btn").first().click();
  await expect(page.locator(".coach-round-open")).toContainText("round 1");
  // delete asks, then goes back to the list
  await page.getByRole("button", { name: "Delete" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete" }).click();
  await expect.poll(() => c.posts.map(([p]) => p)).toContain(`/api/coach/reviews/${REVIEW.id}/delete`);
  await expect(page.locator(".coach-card")).toHaveCount(1);
  expect(errors).toEqual([]);
});

test("the stand-in's own review: a player who stood at spawn gets told, not praised", async ({ page }) => {
  const c = coach({ idle: true });
  const { errors } = await open(page, { section: "reviews", handle: c.handle });
  await page.locator(".coach-card").first().click();
  await expect(page.locator(".coach-tips")).toContainText("You stayed near where you spawned in 4 rounds");
  await expect(page.locator(".coach-tips")).not.toContainText("Keep playing like that");
  const text = await page.locator(".coach-page").innerText();
  expect(text).not.toContain("Build around");
  expect(text).toContain("Your team was 2 players up and lost the round.");
  await shots(page, "review-idle");
  expect(errors).toEqual([]);
});

test("a review that's gone says so", async ({ page }) => {
  const c = coach({ reviews: [OLDER] });
  await open(page, { section: "reviews", handle: c.handle });
  await page.locator(".coach-card").first().click();
  await expect(page.getByText("That review isn't here anymore.")).toBeVisible();
  await page.getByRole("button", { name: "All reviews" }).click();
  await expect(page.locator(".coach-card")).toHaveCount(1);
});

// The spinners say what they read; a review that can't be reached says so with Retry (U-048)
test("loading says what it reads, and an unreachable review offers Retry", async ({ page }) => {
  const c = coach();
  let down = true;
  const { errors } = await open(page, {
    section: "reviews",
    slow: { "/api/coach": 1200, [`/api/coach/reviews/${REVIEW.id}`]: 800 },
    handle: (path, post, body) => (path === `/api/coach/reviews/${REVIEW.id}` && down ? Buffer.alloc(0) : c.handle(path, post, body)),
  });
  await expect(page.getByText("Reading your match reviews…")).toBeVisible();
  await expect(page.locator(".coach-card")).toHaveCount(2);
  await page.locator(".coach-card").first().click();
  await expect(page.getByText("Opening the review…")).toBeVisible();
  // (an answer that isn't JSON: the request fails)
  await expect(page.getByText("Couldn't open this review.")).toBeVisible({ timeout: 10_000 });
  down = false;
  await page.getByRole("button", { name: "Retry" }).click();
  await expect(page.getByRole("button", { name: "Watch in Replay" }).or(page.getByText("The recording was trimmed")).first()).toBeVisible();
  expect(errors).toEqual([]);
});
