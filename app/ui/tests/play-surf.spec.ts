// Surf on the Play page (every request faked, bots.config.ts): setup's core install brings the two surf maps
// (catalog/funmaps.json: surf_ski_2, surf_water-run), so picking Surf offers them, with bots, and starts on one.
// LS_SHOTS=<folder>: also takes pictures.
import { expect, test, type Page } from "@playwright/test";
import { open } from "./app-fakes";

const map = (name: string, by = "", recent = -1) => ({ name, cat: name.split("_")[0], nav: true, thumb: null, by, source: "added", fav: false, hidden: false, recent });
// what a fresh setup has: the stock maps and the core install's (the surf maps among them)
const MAPS = [map("de_dust2", "Valve", 0), map("de_inferno", "Valve"), map("cs_office", "Valve"), map("fy_iceworld", "Other"), map("surf_ski_2", "Super Mario"), map("surf_water-run", "*Mario and Nutz")];
const shot = async (page: Page, name: string) => {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/surf-${name}-${page.viewportSize()!.width}.png` });
};
const names = async (page: Page) => (await page.getByRole("listbox").getByRole("option").evaluateAll((els) => els.map((e) => e.firstChild?.textContent ?? ""))).map((s) => s.trim());

test("Surf offers the core install's surf maps, with bots, and starts on one", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const { errors } = await open(page, { section: "play", maps: MAPS, posts });
  await page.getByRole("button", { name: "Mode Classic" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Surf" }).click();
  // the last map (de_dust2) isn't a surf map: one of Surf's own is a click away, not "Get maps"
  const hint = page.locator(".map-hint");
  await expect(hint).toContainText("de_dust2 isn't made for Surf");
  await expect(hint.getByRole("button", { name: "surf_ski_2" })).toBeVisible();
  await expect(hint.getByRole("button", { name: "Get maps" })).toHaveCount(0);
  await shot(page, "picked");
  await hint.getByRole("button", { name: "surf_ski_2" }).click();
  await expect(hint).toHaveCount(0);
  // the map list in Surf: both surf maps (and the map last played, as in every mode), not the other maps
  await page.locator(".map-picker > button").click();
  await expect(page.locator(".map-picker-group")).toHaveText(["Recently played", "Maps for Surf"]);
  await expect.poll(() => names(page)).toEqual(["de_dust2", "surf_ski_2", "surf_water-run"]);
  await shot(page, "maps");
  await page.getByRole("option", { name: /surf_water-run/ }).click();
  // bots: the count and their level are there as in any mode
  await expect(page.getByRole("group", { name: "Bots" }).getByRole("button", { name: "9" })).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByRole("group", { name: "Difficulty" })).toBeVisible();
  await shot(page, "ready");
  await page.locator(".btn.launch").click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/app/launch").map(([, b]) => [b.mode, b.map])).toEqual([["surf", "surf_water-run"]]);
  expect(errors).toEqual([]);
});
