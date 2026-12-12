// Quick play's pickers (bots.config.ts): Pick a mode's search box and Recently played row, and
// the Bot style panel under its field. LS_SHOTS=<folder>: also takes pictures at the sizes Quick
// play is checked at (1440, 1024x680, 1280x800, 390).
import { expect, test, type Page } from "@playwright/test";
import { ai, AI_ON, MAPS, ON, open, voice, type Fake } from "./app-fakes";

const READY: Fake = { section: "play", maps: MAPS, voice: voice(true, ON), ai: ai(true, AI_ON("waiting")) };
const play = (page: Page) => page.locator(".btn.launch");
const history = (page: Page, modes: string[]) =>
  page.addInitScript((modes) => localStorage.setItem("ls.playDraft", JSON.stringify({ state: { drafts: {}, recentModes: { cstrike: modes } }, version: 1 })), modes);
const shot = async (page: Page, name: string) => {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(250);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/pickers-${name}-${page.viewportSize()!.width}.png` });
};

test("Pick a mode: Recently played first, and a search box", async ({ page }) => {
  await history(page, ["zombie", "csdm", "classic", "surf"]);
  const { errors } = await open(page, READY);
  await page.getByRole("button", { name: "Mode Classic" }).click();
  const sheet = page.getByRole("dialog", { name: "Pick a mode" });
  const recent = sheet.getByRole("region", { name: "Recently played" });
  // the last three played, newest first, then every mode
  await expect(recent.locator(".mode-name")).toHaveText(["Zombie Plague", "Deathmatch", "Classic"]);
  await expect(sheet.getByRole("heading", { name: "All modes" })).toBeVisible();
  await expect(sheet.locator(".modes").last().locator(".mode")).toHaveCount(7);
  // search: by name, the row of recent ones gives way, Enter picks the first found
  const find = sheet.getByRole("searchbox", { name: "Search modes" });
  await expect(find).toBeFocused();
  await find.fill("jail");
  await expect(recent).toHaveCount(0);
  await expect(sheet.locator(".mode-name")).toHaveText(["Jailbreak"]);
  await find.fill("nothing like it");
  await expect(sheet.getByRole("status")).toHaveText("No modes match “nothing like it”.");
  await find.fill("gun");
  await find.press("Enter");
  await expect(sheet).toHaveCount(0);
  await expect(play(page)).toHaveText("Play Gun Game on de_dust2");
  expect(errors).toEqual([]);
});

test("Pick a mode: no history, no Recently played", async ({ page }) => {
  await open(page, READY);
  await page.getByRole("button", { name: "Mode Classic" }).click();
  const sheet = page.getByRole("dialog", { name: "Pick a mode" });
  await expect(sheet.locator(".mode")).toHaveCount(7);
  await expect(sheet.getByRole("heading", { name: "Recently played" })).toHaveCount(0);
  await expect(sheet.getByRole("heading", { name: "All modes" })).toHaveCount(0);
});

test("Switch mode in a game: Recently played leaves out the mode playing now", async ({ page }) => {
  await history(page, ["csdm", "zombie"]);
  await open(page, { ...READY, live: true, state: { mode: "csdm", map: "de_nuke" } });
  await page.getByRole("button", { name: "Switch mode…" }).click();
  const sheet = page.getByRole("dialog", { name: "Pick a mode" });
  await expect(sheet.getByRole("region", { name: "Recently played" }).locator(".mode-name")).toHaveText(["Zombie Plague"]);
});

test("Bot style: a panel under the field, by keys or a click", async ({ page }) => {
  await open(page, READY);
  const button = page.getByRole("button", { name: "Bot style Pub server" });
  // (the page may scroll to show the panel: what's under the field keeps its place next to it)
  const gap = async () => (await play(page).boundingBox())!.y - (await button.boundingBox())!.y;
  const at = await gap();
  await button.click();
  const list = page.getByRole("listbox", { name: "Bot style" });
  await expect(list).toBeFocused();
  await expect(list.getByRole("group")).toHaveText([/^Easy going/, /^Like a real server/, /^Good players/, /^Very hard/]);
  await expect(list.getByRole("option")).toHaveCount(11);
  await expect(list.getByRole("option", { selected: true })).toHaveText(/^Pub server/);
  // over the page: the form doesn't move, and the panel is about as wide as the form
  expect(await gap()).toBe(at);
  const form = (await page.locator(".start-grid").boundingBox())!;
  const pop = (await page.locator(".style-pop").boundingBox())!;
  expect(Math.abs(pop.x - form.x)).toBeLessThan(2);
  expect(Math.abs(pop.width - form.width)).toBeLessThan(2);
  // the whole panel shows
  await expect(page.locator(".style-pop")).toBeInViewport({ ratio: 1 });
  // keys: down twice from Pub server is LAN party, Enter picks it and closes
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(list).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Bot style LAN party" })).toBeFocused();
  // Esc closes without a change
  await page.keyboard.press("ArrowDown");
  await expect(list).toBeFocused();
  await page.keyboard.press("End");
  await page.keyboard.press("Escape");
  await expect(list).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Bot style LAN party" })).toBeFocused();
  // a click picks; a click outside closes
  await page.getByRole("button", { name: "Bot style LAN party" }).click();
  await list.getByRole("option", { name: /^Gods/ }).click();
  await expect(page.getByRole("button", { name: "Bot style Gods" })).toBeVisible();
  await page.getByRole("button", { name: "Bot style Gods" }).click();
  await page.locator("h1").first().click();
  await expect(list).toHaveCount(0);
});

for (const [w, h] of [[1440, 900], [1024, 680], [1280, 800], [390, 844]] as const) {
  test(`pictures at ${w}x${h}`, async ({ page }) => {
    test.skip(!process.env.LS_SHOTS || test.info().project.name !== "large", "pictures only");
    await page.setViewportSize({ width: w, height: h });
    await history(page, ["zombie", "csdm", "classic"]);
    await open(page, READY);
    await expect(play(page)).toBeVisible();
    await shot(page, "idle");
    await page.getByRole("button", { name: "Mode Classic" }).click();
    await shot(page, "modes");
    await page.getByRole("dialog").getByRole("searchbox").fill("zomb");
    await shot(page, "modes-search");
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await page.getByRole("button", { name: /^Bot style/ }).click();
    await shot(page, "style");
  });
}
