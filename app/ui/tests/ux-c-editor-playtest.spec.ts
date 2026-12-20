// UX audit C (2.0): Playtest saves the project first (a map never saved asks once).
//   npx playwright test -c tests/ux-c.config.ts ux-c-editor-playtest
import { expect, test } from "@playwright/test";
import { compileTab, editor, shot, started } from "./ux-c-editor-fakes";

test("Playtest saves a project with changes before it compiles", async ({ page }) => {
  const asked = await editor(page, { doc: { saved: true, dirty: true }, start: () => ({ error: "(test: stop at the compile)" }) });
  await page.keyboard.press("F5");
  await expect.poll(() => started(asked).length, { timeout: 15_000 }).toBe(1);
  const save = asked.findIndex((a) => a.path.endsWith("/editor/save"));
  const start = asked.findIndex((a) => a.path.endsWith("/compile/start"));
  expect(save).toBeGreaterThan(-1);
  expect(save).toBeLessThan(start);
});

test("Playtest on a map never saved asks once: Save first, or play without saving", async ({ page }) => {
  const asked = await editor(page, { doc: { saved: false, dirty: true }, start: () => ({ error: "(test: stop at the compile)" }) });
  await compileTab(page);
  await page.locator(".compile-panel").getByRole("button", { name: "Playtest", exact: true }).last().click();
  const dialog = page.getByRole("dialog").or(page.getByRole("alertdialog")).first();
  await expect(dialog).toContainText("hasn't been saved as a project yet");
  await expect(dialog.getByRole("button", { name: "Save first" })).toBeVisible();
  await shot(page, "playtest-asks-to-save");
  await dialog.getByRole("button", { name: "Play without saving" }).click();
  await expect.poll(() => started(asked).length).toBe(1);
  expect(asked.some((a) => a.path.endsWith("/editor/save"))).toBe(false);
  // (asked once for this map: the next Playtest just plays)
  await page.waitForTimeout(800);
  await page.locator(".compile-panel").getByRole("button", { name: "Playtest", exact: true }).last().click();
  await expect.poll(() => started(asked).length).toBe(2);
  await expect(page.getByRole("dialog").or(page.getByRole("alertdialog"))).toHaveCount(0);
});
