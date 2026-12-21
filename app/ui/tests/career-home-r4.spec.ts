// Career Home and the match night page (round-4 review, batch B8), every request faked
// (bots.config.ts). Your own clan with nobody signed yet: the guide has a speaker, and no night
// but a tryout offers Play until four are signed (U-022). The match night's two fives: all ten
// portraits inside the stage at every width from 820 up (U-064). Watching another clan's match
// sits under League, without your night's Get ready rail: career-live.spec.ts (U-018).
//   LS_SHOTS=<folder>: pictures too
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { careerTab, guideOff, open } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));

/** Career's answers: the list and one career's view */
function career(start: string) {
  const view = fixture(start);
  return {
    handle: (path: string) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (path === "/api/career") return fixture("list");
      if (path === "/api/career/world") return fixture("world");
      if (path === "/api/career/hall") return fixture("hall");
      return view;
    },
  };
}

async function shot(page: Page, name: string, at?: string) {
  if (!process.env.LS_SHOTS) return;
  const w = page.viewportSize()!;
  await page.mouse.move(2, 2);
  if (at) await page.locator(at).first().scrollIntoViewIfNeeded();
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/b8-${name}-${w.width}x${w.height}.png` });
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
});

test("own clan, nobody signed: the guide has a speaker, nights wait for four, Tryouts is the way on", async ({ page }) => {
  const { errors } = await open(page, { section: "career", handle: career("own-new").handle });
  // (the guide speaks in someone's voice: a #findclan candidate while the clan has nobody, never "<>")
  const say = page.locator(".hm-guide-say b").first();
  await expect(say).toBeVisible();
  await expect(say).not.toHaveText("<>");
  await expect(say).toHaveText(/^<.+>$/);
  // Home's night card: the reason, and no button that would only error
  const need = page.locator(".career-ways").first().locator("xpath=..").locator("[data-need-four]");
  if (await page.locator(".career-ways").count()) {
    await expect(need).toContainText("Sign 4 more players in Tryouts");
    for (const b of await page.locator(".career-ways").first().getByRole("button").all()) await expect(b).toBeDisabled();
  }
  await shot(page, "own-new-home");
  // the match night page: the same, with the way to Tryouts first
  await careerTab(page, "match night");
  const go = page.locator(".wk-golive");
  await expect(go.locator("[data-need-four]")).toContainText("Sign 4 more players in Tryouts");
  await expect(go.getByRole("button", { name: "Play it" })).toBeDisabled();
  await expect(go.getByRole("button", { name: "Watch" })).toBeDisabled();
  await shot(page, "own-new-night", ".wk-golive");
  await go.getByRole("button", { name: "Open Tryouts" }).click();
  await expect(page.locator(".career-tryouts")).toBeVisible();
  expect(errors).toEqual([]);
});

for (const [width, height] of [[1440, 900], [1180, 800], [1024, 640], [820, 600]] as const) {
  test(`match night at ${width}x${height}: all ten portraits inside the stage`, async ({ page }) => {
    await guideOff(page);
    await page.setViewportSize({ width, height });
    const { errors } = await open(page, { section: "career", handle: career("fresh").handle });
    await careerTab(page, "match night");
    const stage = page.locator(".wk-pre");
    await expect(stage).toBeVisible();
    const men = stage.locator(".career-portrait");
    await expect(men).toHaveCount(10);
    const box = (await stage.boundingBox())!;
    for (const m of await men.all()) {
      const b = (await m.boundingBox())!;
      expect(b.x).toBeGreaterThanOrEqual(box.x - 1);
      expect(b.x + b.width).toBeLessThanOrEqual(box.x + box.width + 1);
      // (square, and big enough to see who it is)
      expect(Math.abs(b.width - b.height)).toBeLessThanOrEqual(1);
      expect(b.width).toBeGreaterThanOrEqual(40);
      expect(b.width).toBeLessThanOrEqual(113);
    }
    await shot(page, `night-fives-${test.info().project.name}`, ".wk-pre");
    expect(errors).toEqual([]);
  });
}

test("watching another clan's match: under League, without your night's Get ready", async ({ page }) => {
  test.setTimeout(40_000);
  await guideOff(page);
  const v = fixture("league");
  const handle = (path: string, post: boolean, body: unknown) => {
    if (path.endsWith("/live/watch")) return { ok: true, speed: (body as { speed?: number })?.speed ?? 1, own: 3 };
    if (path.endsWith("/live/keep")) return { ok: true, keep: true };
    if (path.endsWith("/live")) return { ok: true, on: false, why: "noton" };
    if (path.includes("/live/")) return undefined;
    if (!path.startsWith("/api/career")) return undefined;
    if (path === "/api/career") return fixture("list");
    return v;
  };
  const { errors } = await open(page, { section: "career", handle });
  const card = page.locator(".wk-bgq .wk-well").filter({ hasText: "Rampage Gaming" }).first();
  await card.getByRole("button", { name: "Watch live" }).click();
  await expect(page.getByTestId("watch-match")).toBeVisible();
  const check = async () => {
    await expect(page.locator(".hm-rail")).toHaveCount(0);
    await expect(page.locator(".career-crumb")).toHaveText(/League\s*›\s*Watching$/);
    await expect(page.locator(".career-crumb [aria-current=page]")).toHaveText("Watching");
    await expect(page.locator(".career-menu .career-menu-item[aria-current=page]")).toHaveText(/League/);
  };
  await check();
  // (still so after the pick that opened it went stale, weekKit picked: 5 s)
  await page.waitForTimeout(5_500);
  await page.setViewportSize({ width: page.viewportSize()!.width - 20, height: page.viewportSize()!.height });
  await check();
  await shot(page, "watching", ".career-head");
  // the crumb's League goes there
  await page.locator(".career-crumb").getByRole("button", { name: "League" }).click();
  await expect(page.getByTestId("watch-match")).toHaveCount(0);
  expect(errors).toEqual([]);
});
