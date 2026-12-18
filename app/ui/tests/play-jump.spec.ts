// Jump straight in on the Play page (every request faked, bots.config.ts): in a mode that plays on its own maps
// (Surf's surf_, Zombie Escape's ze_ and old zm_ escape maps, Classic's de_/cs_/as_...), only the maps that fit it,
// by the same test as the map hint and the map list's "Maps for {mode}"; none installed: a line to Get maps instead.
// A mode that plays on any map (Deathmatch) keeps the recent maps as before.
// LS_SHOTS=<folder>: also takes pictures.
import { expect, test, type Page } from "@playwright/test";
import { MODES, open } from "./app-fakes";

const map = (name: string, recent = -1, more = {}) => ({ name, cat: name.split("_")[0], nav: true, thumb: null, by: "", source: "added", fav: false, hidden: false, recent, ...more });
const MAPS = [
  map("de_dust2", 0), map("surf_water-run", 1), map("cs_office", 2), map("fy_iceworld", 3), map("de_inferno"),
  map("surf_ski_2"), map("ze_jurassicpark_c4"), map("zm_toxic_house", -1, { zmEscape: true }), map("zm_hidden_ze", -1, { hidden: true, zmEscape: true }),
];
const ALL_MODES = [...MODES, { ...MODES[0], id: "ze", name: "Zombie Escape" }];
const shot = async (page: Page, name: string) => {
  if (!process.env.LS_SHOTS) return;
  await page.locator(".jump").scrollIntoViewIfNeeded();
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/jump-${name}-${page.viewportSize()!.width}.png` });
};
// (soft: a miss still takes the pictures that follow)
const cards = (page: Page) => page.locator(".jump .map-card .map-label");
// the map list's "Maps for {mode}" group: what the hint and the list call this mode's maps
const listed = async (page: Page, mode: string) => {
  await page.locator(".map-picker > button").click();
  const group = page.locator(".map-picker-list > div", { has: page.locator(".map-picker-group", { hasText: `Maps for ${mode}` }) });
  const names = await group.getByRole("option").evaluateAll((els) => els.map((e) => e.firstChild?.textContent?.trim() ?? ""));
  await page.locator(".map-picker > button").click();
  return names;
};
const pickMode = async (page: Page, from: string, to: string) => {
  await page.getByRole("button", { name: `Mode ${from}` }).click();
  await page.getByRole("dialog").getByRole("button", { name: new RegExp(`^${to}( |$)`) }).click();
};

test("Jump straight in shows only the maps that fit the chosen mode", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const { errors } = await open(page, { section: "play", maps: MAPS, modes: ALL_MODES, posts });
  // Classic plays on de_/cs_/as_ maps: the recent surf and fy_ maps aren't offered (the hint says the same of them)
  await expect.soft(cards(page)).toHaveText(["de_dust2", "cs_office", "de_inferno"]);
  await shot(page, "classic");
  // Surf: the recent surf map first, then the other
  await pickMode(page, "Classic", "Surf");
  await expect.soft(cards(page)).toHaveText(["surf_water-run", "surf_ski_2"]);
  await shot(page, "surf");
  expect(await listed(page, "Surf")).toEqual(["surf_ski_2", "surf_water-run"]);
  // and a card starts the mode on a map made for it
  await page.locator(".jump .map-card", { hasText: "surf_ski_2" }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/app/launch").map(([, b]) => [b.mode, b.map])).toEqual([["surf", "surf_ski_2"]]);
  // Zombie Escape: ze_ maps and the old zm_ escape maps (not hidden ones), as its map list has them
  await pickMode(page, "Surf", "Zombie Escape");
  await expect.soft(cards(page)).toHaveText(["ze_jurassicpark_c4", "zm_toxic_house"]);
  await shot(page, "ze");
  expect((await listed(page, "Zombie Escape")).sort()).toEqual(["ze_jurassicpark_c4", "zm_toxic_house"]);
  // Jailbreak, with no jail_/jb_ map: a line to get some, no cards
  await pickMode(page, "Zombie Escape", "Jailbreak");
  await expect.soft(page.locator(".jump .map-card")).toHaveCount(0);
  await expect.soft(page.locator(".jump-none")).toHaveText("No maps for Jailbreak yet. Get maps made for it.");
  await shot(page, "none");
  await page.locator(".jump-none").getByRole("button", { name: "Get maps" }).click();
  await expect(page.locator(".jump")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("a mode that plays on any map keeps the recent maps", async ({ page }) => {
  const { errors } = await open(page, { section: "play", maps: MAPS, modes: ALL_MODES });
  await pickMode(page, "Classic", "Deathmatch");
  await expect.soft(cards(page)).toHaveText(["de_dust2", "surf_water-run", "cs_office", "fy_iceworld"]);
  await shot(page, "deathmatch");
  expect(errors).toEqual([]);
});
