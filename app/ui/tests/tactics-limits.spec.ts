// Tactics' edges: limits said where they're met, files from a newer app, maps without a nav or
// without place names, names that follow a rename, a hold's time to leave, and leaving with
// unsaved plans. Every route is faked (tactics-fakes.ts). LS_SHOTS=<dir> keeps screenshots.
import { expect, test, type Page } from "@playwright/test";
import { fakeTactics, group, MAP, plan, stop } from "./tactics-fakes";

const open = async (page: Page, more: Parameters<typeof fakeTactics>[1] = {}, ready = ".tc-floor canvas") => {
  const f = await fakeTactics(page, more);
  await page.goto(`/tools-dev.html?open=tactics:${MAP}`);
  await expect(page.locator(ready).first()).toBeVisible({ timeout: 30_000 });
  return f;
};
const shot = async (page: Page, name: string) => {
  const dir = process.env.LS_SHOTS;
  if (dir) await page.screenshot({ path: `${dir}/${test.info().project.name}-${name}.png` });
};
const form = (page: Page) => page.locator(".tc-form");
const bar = (page: Page) => page.locator(".tl-actionbar");
const wide = async (page: Page) => expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);

test("limits are said where they're met: plans, groups, stops, the playbook", async ({ page }) => {
  await open(page, { limits: { plans: 4, groups: 2, stops: 3, book: 2 } });
  // (three T/CT plans and one for another mode: the map is full)
  await expect(page.getByRole("button", { name: "New plan…" })).toBeDisabled();
  await expect(page.locator(".tc-plans")).toContainText("A map can have up to 4 plans.");
  await expect(page.locator(".tc-plans")).toContainText("+1 plan for another game mode");
  await expect(form(page).getByRole("button", { name: "2 groups at most" })).toBeDisabled();
  await expect(form(page).locator(".tc-group").first().getByRole("button", { name: "3 at most" })).toBeDisabled();
  await shot(page, "limits");
  await wide(page);
  await page.getByRole("button", { name: "Playbook", exact: true }).click();
  const pistol = page.locator('[data-slot="pistol"]');
  await pistol.getByRole("button", { name: "Choose a plan" }).click();
  await pistol.getByRole("button", { name: "Add another" }).click();
  await expect(page.locator('[data-slot="won"]').getByRole("button", { name: "2 lines at most" })).toBeDisabled();
});

test("a file from a newer Loner-Strike, and lines that couldn't be read, are said", async ({ page }) => {
  const { sent } = await open(page, { newer: true, skipped: ['Couldn\'t read "plan t".'] });
  await expect(page.locator(".banner", { hasText: "made with a newer Loner-Strike" })).toBeVisible();
  await expect(page.locator(".banner", { hasText: "1 line of this map's plans couldn't be read. Saving leaves it out." })).toBeVisible();
  // the other mode's plan and what the app doesn't know go back as they came
  await form(page).getByLabel("Plan name").fill("Right split 2");
  await page.keyboard.press("ControlOrMeta+s");
  await expect.poll(() => sent.length).toBe(1);
  expect(sent[0].plans.find((p) => p.side === "zombies")?.name).toBe("Swarm");
  expect(sent[0].plans[0].lines).toEqual(["dance 1"]);
});

test("a map the bots don't know says how to fix it, and another map can be picked", async ({ page }) => {
  await open(page, { nav: "none" }, ".tl-empty");
  await expect(page.locator(".tl-empty")).toContainText("Bots don't know this map yet");
  await expect(page.getByRole("button", { name: "Open the map doctor" })).toBeVisible();
  await shot(page, "no-nav");
  await page.getByRole("button", { name: "Other map" }).click();
  await expect(page.getByText("Pick a map to make plans for")).toBeVisible();
});

test("a nav without place names: stops are named by the sites and spawns near them", async ({ page }) => {
  await open(page, { nav: "unnamed" });
  // (the first plan's last stop is on A's zone)
  await expect(form(page).locator('[data-row="0-2"] .tc-stop-name')).toHaveText("2. Near A site");
  const note = form(page).locator('[data-note="no-places"]');
  await expect(note).toContainText("no place names");
  await expect(note.getByRole("button", { name: "Name places in Callouts" })).toBeVisible();
  await shot(page, "unnamed");
  await wide(page);
});

test("names follow a rename into the plan's own lines; a hold's time to leave; no backslashes", async ({ page }) => {
  const plans = [
    plan("t", "Right split", [group("Right", 3, [stop(0, -1400), stop(1300, -100, { do: "hold" }), stop(1100, 1300)])], { lines: ["if contact at=0,0,0 name=B rush"] }),
    plan("t", "B rush", [group("Rush", 5, [stop(0, -1400), stop(-1100, 1300)])]),
  ];
  const { sent } = await open(page, { plans, throws: [] });
  await page.locator(".tc-plan", { hasText: "B rush" }).click();
  const name = form(page).getByLabel("Plan name");
  await name.fill("B hit\\now");
  await expect(name).toHaveValue("B hitnow");
  await name.fill("B hit");
  await name.blur();
  await page.locator(".tc-plan", { hasText: "Right split" }).click();
  await form(page).locator('[data-row="0-1"] .tc-stop-name').click();
  const row = form(page).locator('[data-row="0-1"]');
  await row.locator("summary", { hasText: "More" }).click();
  await row.getByLabel("Leave by").fill("20");
  await shot(page, "hold");
  await bar(page).getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.length).toBe(1);
  expect(sent[0].plans[0].lines).toEqual(["if contact at=0,0,0 name=B hit"]);
  expect(sent[0].plans[0].groups[0].stops[1].opts).toEqual({ do: "hold", until: "20" });
});

test("Other map with unsaved plans: Save and leave saves them first", async ({ page }) => {
  const { sent } = await open(page);
  await form(page).getByLabel("Plan name").fill("Keep me");
  await page.getByRole("button", { name: "Other map" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Save and leave" }).click();
  await expect(page.getByText("Pick a map to make plans for")).toBeVisible();
  expect(sent[0]?.plans[0].name).toBe("Keep me");
});

test("plans that came with the map: those past the map's room are said", async ({ page }) => {
  await open(page, { plans: [], limits: { plans: 1 }, shared: [{ side: "t", name: "B rush" }, { side: "t", name: "A rush" }] });
  await page.locator(".banner").getByRole("button", { name: "Add to my plans" }).click();
  await expect(page.getByText("1 plan wasn't added: a map can have up to 1.")).toBeVisible();
  await expect(page.locator(".tc-plan")).toHaveCount(1);
});
