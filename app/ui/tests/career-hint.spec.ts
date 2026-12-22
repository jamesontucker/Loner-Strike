// Play's one-time "New in 2.0: Career" card (ContinueCareer.tsx CareerHint, hubs.ts useCareerHint):
// on the first visit to Quick play with no career yet; × hides it for good, and so does opening
// Career any way; it stays hidden after a reload. Not without a game, not on a phone.
// Every request is faked (Vite only):   npx playwright test -c tests/bots.config.ts career-hint
// LS_SHOTS=<folder> also saves pictures.
import { expect, test, type Page } from "@playwright/test";
import { asks, open, shot } from "./app-fakes";

const NO_CAREERS = { "/api/career": { careers: [] } };
const card = (page: Page) => page.locator(".career-hint");
const startForm = async (page: Page) => expect(page.getByRole("button", { name: /^Play Classic on/ })).toBeVisible();

test("it shows on the first visit, beside the Start a game form, and × hides it for good", async ({ page }) => {
  const net = asks(page);
  const { errors } = await open(page, { section: "play", answers: NO_CAREERS });
  await startForm(page);
  await expect(card(page)).toContainText("New in 2.0: Career, run your own Counter-Strike clan.");
  await expect(card(page).getByRole("button", { name: "Open Career" })).toBeVisible();
  // quiet: one short line, its button the small size, well under the Play button's height
  const box = (await card(page).boundingBox())!;
  expect(box.height).toBeLessThan(48);
  const open_ = (await card(page).getByRole("button", { name: "Open Career" }).boundingBox())!;
  const play = (await page.getByRole("button", { name: /^Play Classic on/ }).boundingBox())!;
  expect(open_.height).toBeLessThan(play.height);
  await shot(page, "career-hint");
  await card(page).getByRole("button", { name: "Hide this" }).click();
  await expect(card(page)).toHaveCount(0);
  expect(await page.evaluate(() => localStorage.getItem("ls.careerHint"))).toBe("1");
  await net.quiet();
  await page.reload();
  await startForm(page);
  await expect(card(page)).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("opening Career from the card hides it, after a reload too", async ({ page }) => {
  const net = asks(page);
  const { errors } = await open(page, { section: "play", answers: NO_CAREERS });
  await card(page).getByRole("button", { name: "Open Career" }).click();
  await expect(page.getByRole("heading", { name: "Run a Counter-Strike clan", level: 1 })).toBeVisible();
  await page.locator(".sidebar").getByRole("button", { name: /^Play/ }).first().click();
  await startForm(page);
  await expect(card(page)).toHaveCount(0);
  // (Career's page asked for its portraits' models; a reload cutting one off is a page error in WebKit, b25)
  await net.quiet();
  await page.reload();
  await startForm(page);
  await expect(card(page)).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("opening Career any other way (the sidebar) hides it too", async ({ page }) => {
  await open(page, { section: "play", answers: NO_CAREERS });
  await expect(card(page)).toBeVisible();
  await page.locator(".sidebar").getByRole("button", { name: /^Career/ }).first().click();
  await expect(page.getByRole("heading", { name: "Run a Counter-Strike clan", level: 1 })).toBeVisible();
  expect(await page.evaluate(() => localStorage.getItem("ls.careerHint"))).toBe("1");
});

test("not with a career already (Continue your career is there), and not without a game", async ({ page }) => {
  await open(page, { section: "play", answers: { "/api/career": { careers: [{ id: "ns", clan: "Rampage Gaming", tag: "rmp", year: 2004, week: 3, season: "spring" }] } } });
  await startForm(page);
  await expect(page.locator(".continue-career")).toContainText("Rampage Gaming");
  await expect(card(page)).toHaveCount(0);
  const p2 = await page.context().newPage();
  await open(p2, { section: "play", noGame: true, answers: NO_CAREERS });
  await expect(p2.locator(".no-game-help").first()).toBeVisible();
  await expect(card(p2)).toHaveCount(0);
});

test("not on a phone-width window", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page, { section: "play", answers: NO_CAREERS });
  await expect(page.getByRole("button", { name: /^Play Classic on/ })).toBeVisible();
  await expect(card(page)).toHaveCount(0);
});
