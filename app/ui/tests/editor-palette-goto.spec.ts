// 2.0: one palette idea for ⌘K (Ctrl+K). In the map editor it's the editor's own command
// palette: its commands stay first, and the app's pages come after under "Go to", only once a
// page's name is being typed; ⌘⇧P (Ctrl+Shift+P) opens it too. Elsewhere it's the app's Jump to
// (nav-hubs.spec.ts). Runs on editor-dev.html against the tools dev server.
import { expect, test, type Page } from "@playwright/test";

const MOD = process.platform === "darwin" ? "Meta" : "Control";

async function newMap(page: Page) {
  await page.addInitScript(() => {
    localStorage.setItem("ls.editor.nav", JSON.stringify({ preset: "unreal", speed: 3 }));
    localStorage.setItem("ls.editor.navHint", "1");
    localStorage.setItem("ls.editor.tour", JSON.stringify({ offered: true, never: true }));
  });
  await page.goto("/editor-dev.html");
  await page.getByRole("button", { name: "New map" }).click();
  const leave = page.getByRole("button", { name: "Leave them" });
  if (await leave.waitFor({ timeout: 1500 }).then(() => true, () => false)) await leave.click();
  await page.locator(".ed-pane").first().waitFor();
  await page.waitForTimeout(800);
}

test("⌘K in the map editor: commands first, Go to pages only for a page's name", async ({ page }) => {
  await newMap(page);
  await page.locator(".ed-pane").first().click({ position: { x: 40, y: 40 } });
  await page.keyboard.press(`${MOD}+k`);
  const d = page.getByRole("dialog", { name: "Find a command" });
  await expect(d).toBeVisible();
  const box = d.getByRole("searchbox");
  // nothing typed, or a command's name: no pages
  await expect(d.locator(".ed-palette-head")).toHaveCount(0);
  await box.fill("undo");
  await expect(d.getByRole("option").first()).toContainText("Undo");
  await expect(d.locator(".ed-palette-head")).toHaveCount(0);
  // a page's name: Go to, after every command that matches
  await box.fill("map");
  await expect(d.locator(".ed-palette-head")).toHaveText("Go to");
  const opts = d.getByRole("option");
  const labels = await opts.allInnerTexts();
  const firstPage = labels.findIndex((l) => /^Maps\b/.test(l));
  expect(firstPage).toBeGreaterThan(0);
  // (every option before the pages is a command or an entity, none after it)
  expect(labels.slice(0, firstPage).some((l) => /^Maps\b/.test(l))).toBe(false);
  if (process.env.LS_SHOTS) await page.screenshot({ path: `${process.env.LS_SHOTS}/editor-palette-goto-${page.viewportSize()!.width}.png` });
  // the same keys as Jump to: Enter on a page goes there (the app keeps where you went)
  await box.fill("bots");
  await expect(d.locator(".ed-palette-head")).toHaveText("Go to");
  await d.getByRole("option", { name: /^Bots/ }).first().click();
  await expect(d).toBeHidden();
  await expect.poll(() => page.evaluate(() => localStorage.getItem("ls.section"))).toBe("bots");
});

test("⌘⇧P still opens the editor's palette", async ({ page }) => {
  await newMap(page);
  await page.locator(".ed-pane").first().click({ position: { x: 40, y: 40 } });
  await page.keyboard.press(`${MOD}+Shift+p`);
  await expect(page.getByRole("dialog", { name: "Find a command" })).toBeVisible();
});
