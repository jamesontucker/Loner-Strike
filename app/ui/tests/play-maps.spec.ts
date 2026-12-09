// The map lists' switches on the Play page (every request faked, bots.config.ts): Show all maps
// in every mode, and Zombie Escape's old zm_ escape maps, both remembered per mode.
// LS_SHOTS=<folder>: also takes pictures.
import { expect, test, type Page } from "@playwright/test";
import { MODES, open } from "./app-fakes";

const map = (name: string, zmEscape?: string) => ({ name, cat: name.split("_")[0], nav: true, thumb: null, by: "", source: "added", fav: false, hidden: false, recent: -1, ...(zmEscape ? { zmEscape } : {}) });
const MAPS = [map("de_dust2"), map("de_nuke"), map("ze_jurassicpark4"), map("zm_osprey_escape", "known"), map("zm_tower_run", "content"), map("zm_ice_attack3")];
const ZE_MODES = [...MODES, { ...MODES[0], id: "ze", name: "Zombie Escape" }];
const shot = async (page: Page, name: string) => {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/maps-${name}-${page.viewportSize()!.width}.png` });
};
const options = (page: Page) => page.getByRole("listbox").getByRole("option");
const names = async (page: Page) => (await options(page).evaluateAll((els) => els.map((e) => e.firstChild?.textContent ?? ""))).map((s) => s.trim());

test("the start's map list: old zm_ escape maps in Zombie Escape, Show all maps, remembered per mode", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const { errors } = await open(page, { section: "play", maps: MAPS, modes: ZE_MODES, posts });
  await page.getByRole("button", { name: "Mode Classic" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Zombie Escape" }).click();
  await page.locator(".map-picker > button").click();
  // the ze_ map and the zm_ escape maps (tagged), not the infection map or the classics
  await expect.poll(() => names(page)).toEqual(["ze_jurassicpark4", "zm_osprey_escape", "zm_tower_run"]);
  await expect(page.getByRole("option", { name: /zm_osprey_escape/ }).locator(".map-tag")).toHaveText("zm_ escape");
  const zm = page.getByRole("switch", { name: "Include old zm_ escape maps" });
  const all = page.getByRole("switch", { name: "Show all maps" });
  await expect(zm).toHaveAttribute("aria-checked", "true");
  await expect(all).toHaveAttribute("aria-checked", "false");
  await shot(page, "picker-ze");
  await zm.click();
  await expect.poll(() => names(page)).toEqual(["ze_jurassicpark4"]);
  await all.click();
  await expect(page.locator(".map-picker-group")).toHaveText(["Maps for Zombie Escape", "Other maps"]);
  await expect.poll(() => names(page)).toEqual(["ze_jurassicpark4", "de_dust2", "de_nuke", "zm_ice_attack3", "zm_osprey_escape", "zm_tower_run"]);
  await shot(page, "picker-ze-all");
  // remembered for Zombie Escape after a reload; Classic has its own (off)
  await page.reload();
  await page.locator(".map-picker > button").click();
  await expect(page.getByRole("switch", { name: "Include old zm_ escape maps" })).toHaveAttribute("aria-checked", "false");
  await expect(page.getByRole("switch", { name: "Show all maps" })).toHaveAttribute("aria-checked", "true");
  await page.getByRole("switch", { name: "Include old zm_ escape maps" }).click();
  await page.getByRole("option", { name: /zm_tower_run/ }).click();
  await page.getByRole("button", { name: "Mode Zombie Escape" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Classic" }).click();
  await page.locator(".map-picker > button").click();
  await expect(page.getByRole("switch", { name: "Include old zm_ escape maps" })).toHaveCount(0);
  await expect(page.getByRole("switch", { name: "Show all maps" })).toHaveAttribute("aria-checked", "false");
  await expect.poll(() => names(page)).toEqual(["de_dust2", "de_nuke"]);
  // back in Zombie Escape: a zm_ escape map starts as Zombie Escape
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Mode Classic" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Zombie Escape" }).click();
  await page.locator(".map-picker > button").click();
  await page.getByRole("option", { name: /zm_osprey_escape/ }).click();
  await page.locator(".btn.launch").click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/app/launch").map(([, b]) => [b.mode, b.map])).toEqual([["ze", "zm_osprey_escape"]]);
  expect(errors).toEqual([]);
});

test("in a game: Switch mode's list, and a zm_ escape map in Zombie Escape stays Zombie Escape", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const { errors } = await open(page, { section: "play", maps: MAPS, modes: ZE_MODES, posts, live: true, state: { mode: "ze", map: "ze_jurassicpark4" } });
  await page.getByRole("button", { name: "Switch mode…" }).click();
  await page.getByRole("dialog", { name: "Pick a mode" }).getByRole("button", { name: "Zombie Escape" }).click();
  const sheet = page.getByRole("dialog", { name: "Play Zombie Escape" });
  const cards = () => sheet.locator(".map-card .map-label").allTextContents();
  await expect.poll(cards).toEqual(["ze_jurassicpark4", "zm_osprey_escape", "zm_tower_run"]);
  await expect(sheet.locator(".map-card", { hasText: "zm_tower_run" }).locator(".map-tag")).toHaveText("zm_ escape");
  await sheet.getByRole("switch", { name: "Show all maps" }).click();
  await expect(sheet.getByRole("heading", { name: "Other maps" })).toBeVisible();
  await expect.poll(cards).toEqual(["ze_jurassicpark4", "zm_osprey_escape", "zm_tower_run", "de_dust2", "de_nuke", "zm_ice_attack3"]);
  await shot(page, "switch-ze-all");
  await sheet.locator(".map-card", { hasText: "zm_tower_run" }).click();
  await sheet.getByRole("button", { name: "Change to zm_tower_run" }).click();
  // explicit: gm_mode ze <map>, so the server's zm_* preset doesn't switch to Zombie Plague
  await expect.poll(() => posts.filter(([, b]) => /gm_mode|gm_map/.test(JSON.stringify(b ?? {}))).map(([, b]) => b)).toEqual([expect.objectContaining({ args: ["ze", "zm_tower_run"] })]);
  // the switches stay with the mode: Show all maps on for Zombie Escape only
  await page.getByRole("button", { name: "Switch mode…" }).click();
  await page.getByRole("dialog", { name: "Pick a mode" }).getByRole("button", { name: "Classic" }).click();
  const classic = page.getByRole("dialog", { name: "Play Classic" });
  await expect(classic.getByRole("switch", { name: "Show all maps" })).toHaveAttribute("aria-checked", "false");
  await expect(classic.getByRole("heading", { name: "Other maps" })).toHaveCount(0);
  await expect(classic.getByRole("switch", { name: "Include old zm_ escape maps" })).toHaveCount(0);
  expect(errors).toEqual([]);
});
