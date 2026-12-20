// UX audit C (2.0, ux-c.config.ts): P5 "Ready for bots": one checklist of what bots have for a map, on the Map doctor's
// report and in Library › Maps' sheet, each row with the tool that does it.
// The whole app's page with every request faked (walk-fakes.ts, ux-c-maps-fakes.ts), at 1440 and 1024.
import { expect, test } from "@playwright/test";
import { fakeAll, openTool } from "./walk-fakes";
import { READY, readyFakes, shot } from "./ux-c-maps-fakes";

test("P5: the Map doctor's report starts with Ready for bots, and a row opens its tool", async ({ page }) => {
  await fakeAll(page);
  await readyFakes(page);
  await openTool(page, "doctor", false);
  await page.getByText("de_dust2", { exact: true }).last().click();
  const box = page.getByTestId("ready-for-bots");
  await expect(box).toBeVisible({ timeout: 20_000 });
  await expect(box.getByRole("heading")).toContainText("Ready for bots");
  // the five that count (tactics are optional): nav done, the rest not yet
  await expect(box).toContainText("1 of 5 done");
  await expect(box.locator('[data-row="nav"]')).toHaveClass(/ok/);
  await expect(box.locator('[data-row="knowledge"]')).toContainText("Partly worked out");
  await expect(box.locator('[data-row="tactics"]')).toContainText("(optional)");
  // it sits above the old checklist, and everything fits
  const ready = await box.boundingBox();
  const summary = await page.locator(".doc-summary").boundingBox();
  expect(ready!.y).toBeLessThan(summary!.y);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1)).toBe(true);
  await shot(page, "ready-doctor");
  await box.locator('[data-row="places"]').getByRole("button", { name: "Callouts" }).click();
  await expect(page.locator(".tools-head h2")).toHaveText("Callouts");
});

test("P5: all set, and a map with no nav says Teach bots first", async ({ page }) => {
  await fakeAll(page);
  await readyFakes(page, READY({ nav: { ok: false, areas: null, problem: "missing" }, knowledge: "none" }));
  await openTool(page, "doctor", false);
  await page.getByText("de_dust2", { exact: true }).last().click();
  const box = page.getByTestId("ready-for-bots");
  await expect(box.locator('[data-row="nav"]')).toContainText("None yet");
  await expect(box.locator('[data-row="nav"]').getByRole("button", { name: "Teach bots" })).toBeVisible();
  await expect(box.locator('[data-row="places"]')).toContainText("Needs the nav first");
  await expect(box.locator('[data-row="places"] button')).toHaveCount(0);
});

test("P5: Library › Maps' sheet shows Ready for bots too, and its rows open the tools", async ({ page }) => {
  await fakeAll(page);
  await readyFakes(page, READY({ places: 18, knowledge: "done", radar: true, tactics: 3, sim: { when: 1765400000, verdict: "good", mode: "classic" } }));
  await page.addInitScript(() => (localStorage.setItem("ls.section", "maps"), localStorage.setItem("ls-seen-version", "2.0.0"), localStorage.setItem("ls.navMoved", "done")));
  await page.goto("/");
  await page.locator(".content").first().waitFor({ timeout: 45_000 });
  await page.locator("button.map-card", { hasText: "de_dust2" }).first().click();
  const box = page.getByTestId("ready-for-bots");
  await expect(box).toBeVisible({ timeout: 20_000 });
  await expect(box).toContainText("All set");
  await expect(box.locator('[data-row="sim"]')).toContainText("Last run");
  await shot(page, "ready-maps-sheet");
  await box.locator('[data-row="sim"]').getByRole("button", { name: "See the report" }).click();
  await expect(page.locator(".tools-head h2")).toHaveText("Map simulator");
});
