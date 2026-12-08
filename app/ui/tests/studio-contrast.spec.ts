// Nothing in Weapon Studio or Class Studio is too dark to read: every tab of both, for every kind of
// weapon and class, with every section open (tests/contrast.ts says how it's measured).
import { expect, test, type Page } from "@playwright/test";
import { unreadable } from "./contrast";
import { fakeModels } from "./range-models";
import { classStatus, fakeStudios, weaponStatus } from "./studio-fakes";

async function open(page: Page, studio: string, o: Parameters<typeof fakeStudios>[1] = {}) {
  await fakeStudios(page, o);
  await fakeModels(page);
  await page.goto(`/tools-dev.html?open=${studio}`);
}
/** Everything that folds is opened. */
const unfold = (page: Page) => page.evaluate(() => document.querySelectorAll("details").forEach((d) => (d.open = true)));
const found = new Map<string, string>();
async function look(page: Page, where: string, root?: string) {
  await unfold(page);
  for (const t of await unreadable(page, root)) if (!found.has(t)) found.set(t, where);
}
/** Each choice of a row of tabs in the preview, looked at. */
async function tabs(page: Page, label: string, where: string) {
  const group = page.locator(".ws-show").getByRole("group", { name: label, exact: true }).first();
  if (!(await group.count())) return;
  for (let i = 0; i < (await group.getByRole("button").count()); i++) {
    const b = group.getByRole("button").nth(i);
    await b.click();
    await page.waitForTimeout(250);
    const name = `${where} > ${await b.textContent()}`;
    const svg = page.locator(".ws-show .ws-svg").first();
    if (await svg.count()) await svg.hover({ position: { x: 120, y: 30 }, timeout: 500, force: true }).catch(() => undefined);
    await look(page, name);
    const table = page.getByRole("button", { name: "Show as a table" });
    if (await table.count()) {
      await table.first().click();
      await look(page, `${name} (table)`);
      await page.getByRole("button", { name: "Show the chart" }).first().click();
    }
  }
}
const say = () => [...found].map(([t, w]) => `${w}: ${t}`);

test("Weapon Studio: everything can be read, on every tab", async ({ page }) => {
  test.setTimeout(240_000);
  found.clear();
  await open(page, "weapons", { weapons: weaponStatus({ problems: [{ at: "rifle", field: "damage", text: "Too strong.", error: true }, { at: "rifle", field: "clip", text: "A big clip.", error: false }] }) });
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
  const options = page.locator("button.cs-item");
  await expect(options.first()).toBeVisible({ timeout: 30_000 });
  for (let i = 0; i < (await options.count()); i++) {
    await options.nth(i).click();
    await page.waitForTimeout(500);
    const name = (await options.nth(i).textContent()) ?? "";
    await look(page, name);
    await tabs(page, "Show", name);
  }
  await page.getByRole("button", { name: "Modes", exact: true }).first().click();
  await page.waitForTimeout(500);
  await look(page, "Modes");
  expect(say()).toEqual([]);
});

test("Class Studio: everything can be read, on every tab", async ({ page }) => {
  test.setTimeout(240_000);
  found.clear();
  await open(page, "classes", { classes: classStatus({ problems: [{ at: "scout", field: "health", text: "Too strong.", error: true }, { at: "scout", field: "speed", text: "Very fast.", error: false }] }) });
  await expect(page.locator(".cl-tabs")).toBeVisible({ timeout: 30_000 });
  await page.waitForTimeout(800);
  for (const who of [/Scout/, /Tank/, /Ninja/]) {
    const card = page.getByRole("option", { name: who });
    if (!(await card.isVisible())) {
      await page.locator(".cl-switch").click();
      await look(page, "the cards", ".sheet, .sheet");
    }
    await card.click();
    for (const t of ["look", "stats", "weapons", "abilities", "where"]) {
      await page.locator(`[data-tab="${t}"]`).click();
      const slot = page.locator(".cl-slot-btn").first();
      if (await slot.count()) await slot.click();
      await page.waitForTimeout(600);
      await unfold(page);
      await page.waitForTimeout(500);
      await look(page, `${who} > ${t}`);
    }
  }
  const sheet = async (name: string, openIt: () => Promise<unknown>) => {
    await openIt();
    await page.waitForTimeout(300);
    await look(page, name, ".sheet, .sheet");
    await page.keyboard.press("Escape");
    await page.waitForTimeout(300);
  };
  const tank = page.getByRole("option", { name: /Tank/ });
  if (!(await tank.isVisible())) await page.locator(".cl-switch").click();
  await tank.click();
  await sheet("its modes", () => page.getByRole("button", { name: "Add to modes…" }).first().click());
  await page.locator(".tl-head").getByRole("button", { name: "Modes", exact: true }).click();
  await expect(page.getByTestId("studio-modes")).toBeVisible();
  await look(page, "Modes");
  await sheet("add to a mode", () => page.getByRole("button", { name: "Add classes…" }).click());
  await page.locator(".tl-head").getByRole("button", { name: "Classes", exact: true }).click();
  await page.locator('[data-tab="weapons"]').click();
  await sheet("weapons", () => page.getByRole("button", { name: "+ Add a weapon" }).click());
  await page.locator('[data-tab="abilities"]').click();
  await sheet("powers", () => page.locator('[data-slot="1"]').click());
  expect(say()).toEqual([]);
});

test("empty studios: everything can be read", async ({ page }) => {
  found.clear();
  for (const s of ["weapons", "classes"]) {
    await page.unrouteAll();
    await open(page, s, { weapons: weaponStatus({ weapons: [], installed: [] }), classes: classStatus({ classes: [], installed: [] }) });
    await expect(page.locator(".ws-empty, .cl-first")).toBeVisible({ timeout: 30_000 });
    await look(page, `${s}, empty`);
  }
  expect(say()).toEqual([]);
});
