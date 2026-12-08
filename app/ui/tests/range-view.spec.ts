// The range's View menu: what's drawn over the picture, on and off, remembered, only what applies.
import { fakeModels } from "./range-models";
import { expect, test, type Page } from "@playwright/test";
import { classStatus, fakeStudios, weapon, weaponStatus } from "./studio-fakes";

export const ROCKET = weapon("rocket", { projectile: "rocket", effect: "explode", splash_dmg: 90, splash_radius: 150, spread_deg: 2 });
async function open(page: Page, list: unknown[]) {
  await fakeStudios(page, { weapons: weaponStatus({ weapons: list }), classes: classStatus() });
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=weapons");
  await expect(page.locator(".rg-view canvas")).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".rg-wait")).toHaveCount(0);
}
const menu = (page: Page) => page.getByRole("button", { name: "View", exact: true });
const shown = (page: Page) => page.locator("[data-layers]").first().getAttribute("data-layers");

test("each layer goes on and off, the menu stays open, and it's remembered", async ({ page }) => {
  await open(page, [ROCKET]);
  await menu(page).click();
  const pop = page.getByRole("dialog", { name: "View" });
  const boxes = pop.locator("[data-layer]");
  for (const b of await boxes.all()) {
    const l = (await b.getAttribute("data-layer"))!, was = await b.isChecked();
    await b.click();
    await expect(b).toBeChecked({ checked: !was });
    await expect.poll(async () => (await shown(page))!.split(" ").includes(l)).toBe(!was);
    await b.click();
  }
  await expect(pop).toBeVisible();
  await pop.getByRole("button", { name: "Hide all" }).click();
  await expect.poll(() => shown(page)).not.toMatch(/numbers|bars|grid|ammo|spread/);
  await page.keyboard.press("Escape");
  await expect(pop).toHaveCount(0);
  // nothing is drawn over it
  await page.getByRole("button", { name: "Fire", exact: true }).click();
  await page.waitForTimeout(1500);
  await expect(page.locator(".rg-num:not([hidden]), .rg-bar:not([hidden]), .rg-ammo:not([hidden])")).toHaveCount(0);
  await page.reload();
  await expect(page.locator(".rg-view canvas")).toBeVisible({ timeout: 30_000 });
  await expect.poll(() => shown(page)).not.toMatch(/numbers|bars|grid|ammo|spread/);
  await menu(page).click();
  await page.getByRole("dialog", { name: "View" }).getByRole("button", { name: "Reset" }).click();
  await expect.poll(() => shown(page)).toMatch(/numbers bars hits/);
});

test("only what applies is listed, and it fits a small window", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 640 });
  await open(page, [weapon("rifle", { spread_deg: 2, spread: "spread" })]);
  await menu(page).click();
  const pop = page.getByRole("dialog", { name: "View" });
  await expect(pop.getByLabel("Damage numbers")).toBeVisible();
  // what the game draws itself is apart from what only the studio does
  await expect(pop.getByRole("group", { name: "Shown here, not in the game" }).getByLabel("Damage numbers")).toBeVisible();
  await expect(pop.getByRole("group", { name: "In the game too" }).getByLabel("Hit marks")).toBeVisible();
  await expect(pop.getByLabel("Blast and reach circles")).toHaveCount(0);
  await expect(pop.getByLabel("Trails and paths")).toHaveCount(0);
  const b = (await pop.boundingBox())!;
  expect(b.x).toBeGreaterThanOrEqual(0);
  expect(b.y).toBeGreaterThanOrEqual(0);
  expect(b.x + b.width).toBeLessThanOrEqual(390);
  expect(b.y + b.height).toBeLessThanOrEqual(640);
});

test("the wait between shots is a ring around the aim: first person only", async ({ page }, info) => {
  await open(page, [weapon("slow", { display: "Slow", fire_mode: "bolt", rate: 4, more: { fx_trail: "beam color=120,170,255 size=30 life=2" } })]);
  const ring = page.locator(".rg-ring"), fire = page.getByRole("button", { name: "Fire", exact: true });
  await fire.click();
  await expect(ring).toBeVisible();
  await page.getByRole("button", { name: "Side view", exact: true }).click();
  await page.waitForTimeout(300);
  await page.screenshot({ path: info.outputPath("ring-side.png") });
  await expect(ring).toBeHidden();
  await menu(page).click();
  await expect(page.getByRole("dialog", { name: "View" }).locator('[data-layer="wait"]')).toHaveCount(0);
});
