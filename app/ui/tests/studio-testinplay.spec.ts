// 2.0 UX: Test in Play is each studio's one way to play what's open (stores/studioPlay.tsx): off,
// with the reason, while nothing is open; run, it starts a game with what's open. The tools dev
// server (docs/TOOLS-DEV.md) over the test game; starting the game itself is caught here.
//   npx playwright test studio-testinplay
import { expect, test, type Page } from "@playwright/test";

const head = (page: Page) => page.locator(".tools-head");
const button = (page: Page) => head(page).getByRole("button", { name: "Test in Play" });
async function open(page: Page, address: string) {
  await page.goto(`/tools-dev.html?open=${address}`);
  await expect(head(page)).toBeVisible({ timeout: 30_000 });
}
/** Catches the game starting; the body each start sent */
async function launches(page: Page) {
  const sent: Record<string, unknown>[] = [];
  await page.route("**/api/app/launch", (r) => (sent.push(r.request().postDataJSON()), r.fulfill({ json: { ok: true } })));
  return sent;
}

test("with nothing open it's off and says why (map editor, Game Mode Studio, Plugin Studio, Skin Studio)", async ({ page }) => {
  await open(page, "editor");
  await expect(button(page)).toBeDisabled();
  await expect(head(page).locator(".test-in-play-wrap")).toHaveAttribute("title", /Open or make a map first/);
  await open(page, "studio");
  await expect(button(page)).toBeDisabled();
  await expect(head(page).locator(".test-in-play-wrap")).toHaveAttribute("title", /Open or make a mode first/);
  await open(page, "plugins");
  await expect(button(page)).toBeDisabled();
  await expect(head(page).locator(".test-in-play-wrap")).toHaveAttribute("title", /Open a plugin first/);
  await open(page, "skins");
  await expect(button(page)).toBeDisabled();
  await expect(head(page).locator(".test-in-play-wrap")).toHaveAttribute("title", /Pick a skin or make changes first/);
});

test("Creature Studio: starts a mode that uses the creature; with creatures in the running game, applies and spawns one", async ({ page }) => {
  await page.route("**/api/tools/creatures/live", (r) => r.fulfill({ json: { running: false } }));
  const sent = await launches(page);
  await open(page, "creatures");
  // (the in-page Apply to game is folded into Test in Play)
  await expect(page.getByRole("button", { name: /Apply to game/ })).toHaveCount(0);
  // Runner is in Last Stand's waves (its built-in round table when the test game's waves.ini has no [laststand])
  await page.locator(".cs-item", { hasText: "Runner" }).first().click();
  await expect(head(page).locator(".test-in-play-wrap")).toHaveAttribute("title", /starts Last Stand's waves/);
  await button(page).click();
  await expect.poll(() => sent).toEqual([{ mode: "laststand", lang: "en" }]);
  await expect(page.getByText("Starting the game in Last Stand's waves.")).toBeVisible();
  // a game with creatures running: applied, and one in front of you
  await page.unroute("**/api/tools/creatures/live");
  await page.route("**/api/tools/creatures/live", (r) => r.fulfill({ json: { running: true, creatures: true, alive: 0, types: [] } }));
  const posted: string[] = [];
  await page.route("**/api/tools/creatures/reload", (r) => (posted.push("reload"), r.fulfill({ json: { ok: true } })));
  await page.route("**/api/tools/creatures/spawn", (r) => (posted.push(`spawn ${r.request().postDataJSON().type}`), r.fulfill({ json: { ok: true, message: "One's in front of you." } })));
  await page.reload();
  await expect(head(page)).toBeVisible({ timeout: 30_000 });
  await page.locator(".cs-item", { hasText: "Runner" }).first().click();
  await button(page).click();
  await expect.poll(() => posted).toEqual(["reload", "spawn runner"]);
  expect(sent).toHaveLength(1);
});

test("Creature Studio: a type no mode or map uses says so", async ({ page }) => {
  await page.route("**/api/tools/creatures/live", (r) => r.fulfill({ json: { running: false } }));
  await open(page, "creatures");
  // (Sentry: Last Stand's own rounds bring hounds, snarks and bosses, so those are used)
  await page.locator(".cs-item", { hasText: "Sentry" }).first().click();
  await expect(button(page)).toBeDisabled();
  await expect(head(page).locator(".test-in-play-wrap")).toHaveAttribute("title", /No mode or map uses turret yet/);
});

test("focus mode: the focus bar has Test in Play (the header is hidden there)", async ({ page }) => {
  await open(page, "creatures");
  await page.locator(".cs-item").first().click();
  await head(page).getByRole("button", { name: /Focus/ }).click();
  await expect(head(page)).toBeHidden();
  await expect(page.locator(".tools-focus-bar").getByRole("button", { name: "Test in Play" })).toBeVisible();
});
