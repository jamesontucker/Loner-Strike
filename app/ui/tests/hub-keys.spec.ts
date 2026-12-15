// The app's Ctrl/Cmd+1-9 hub keys leave a key a page already used alone: Game Mode Studio's
// canvas bookmarks are Ctrl+1-9 too, and jumping to one sent the user off to Career (R-027).
import { expect, test } from "@playwright/test";
import { open } from "./app-fakes";

test("a hub key a page already handled doesn't change the hub (R-027)", async ({ page }) => {
  const handle = (path: string) => (path === "/api/career" ? { careers: [] } : undefined);
  const { errors } = await open(page, { section: "play", handle });
  const career = page.getByRole("heading", { name: "Run a Counter-Strike clan", level: 1 });
  // a page's own handler (as the Studio canvas does with its bookmarks) takes Ctrl/Cmd+1 first
  await page.evaluate(() => {
    const own = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.code === "Digit1") e.preventDefault();
    };
    (window as unknown as { own: typeof own }).own = own;
    document.addEventListener("keydown", own);
  });
  await page.keyboard.press("ControlOrMeta+1");
  await page.waitForTimeout(500);
  await expect(career).toHaveCount(0);
  // nobody took it: Career opens
  await page.evaluate(() => document.removeEventListener("keydown", (window as unknown as { own: (e: KeyboardEvent) => void }).own));
  await page.keyboard.press("ControlOrMeta+1");
  await expect(career).toBeVisible();
  expect(errors).toEqual([]);
});
