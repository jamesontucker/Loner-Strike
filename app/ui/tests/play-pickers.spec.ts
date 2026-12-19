// Quick play's pickers (bots.config.ts): Pick a mode's search box and Recently played row, and
// the Bot style panel under its field. LS_SHOTS=<folder>: also takes pictures at the sizes Quick
// play is checked at (1440, 1024x680, 1280x800, 1280x720, 1024x600, 390).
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
  // (the page may scroll to show the panel: what's under the field keeps its place next to it;
  // both read at once: the Career card arriving above the form between two separate reads moved
  // one and not the other, in WebKit, which is slower to get there)
  const gap = () => page.evaluate(() => document.querySelector(".btn.launch")!.getBoundingClientRect().top - document.querySelector(".style-picker-button")!.getBoundingClientRect().top);
  await expect(button).toBeVisible();
  await expect(play(page)).toBeVisible();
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

// (the whole panel inside the window and the page's own box, and the picked row in view in it)
async function fits(page: Page) {
  const pop = page.locator(".style-pop");
  await expect(pop).toBeVisible();
  const r = await pop.evaluate((el) => {
    const p = el.getBoundingClientRect();
    const sel = el.querySelector('[aria-selected="true"]')!.getBoundingClientRect();
    const head = el.querySelector('[aria-selected="true"]')!.closest(".style-group")!.querySelector(".style-group-name")!.getBoundingClientRect();
    const covered = head.right > sel.left + 1 ? Math.max(p.top, head.bottom) : p.top;
    const tab = document.querySelector(".tabbar");
    const tabTop = tab && getComputedStyle(tab).display !== "none" ? tab.getBoundingClientRect().top : innerHeight;
    return { top: p.top, bottom: p.bottom, right: p.right, w: innerWidth, h: Math.min(innerHeight, tabTop), selTop: sel.top, selBottom: sel.bottom, covered, popBottom: el.getBoundingClientRect().top + el.clientTop + el.clientHeight };
  });
  expect(r.top).toBeGreaterThanOrEqual(0);
  expect(r.bottom).toBeLessThanOrEqual(r.h);
  expect(r.right).toBeLessThanOrEqual(r.w);
  expect(r.selTop).toBeGreaterThanOrEqual(r.covered - 1);
  expect(r.selBottom).toBeLessThanOrEqual(r.popBottom + 1);
}

test("Bot style on a short window: the panel fits and scrolls, with the picked style in view", async ({ page }) => {
  await page.setViewportSize({ width: 1024, height: 600 });
  await open(page, READY);
  await page.getByRole("button", { name: "Bot style Pub server" }).click();
  await fits(page);
  // (it doesn't all fit: it scrolls inside)
  expect(await page.locator(".style-pop").evaluate((el) => el.scrollHeight > el.clientHeight)).toBe(true);
  // the last one, by keys: still in view
  await page.keyboard.press("End");
  await expect(page.getByRole("option", { name: /^Hackers/ })).toHaveClass(/active/);
  await expect(page.getByRole("option", { name: /^Hackers/ })).toBeInViewport({ ratio: 1 });
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("ArrowUp");
  await shot(page, "style-short-scrolled");
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  // opened again with Hackers picked: Hackers in view
  await page.getByRole("button", { name: "Bot style Hackers" }).click();
  await fits(page);
  // the first one, by keys
  await page.keyboard.press("Home");
  await expect(page.getByRole("option", { name: /^Original/ })).toBeInViewport({ ratio: 1 });
});

for (const [w, h] of [[1440, 900], [1280, 720], [1024, 600], [390, 844]] as const) {
  test(`Bot style fits at ${w}x${h}`, async ({ page }) => {
    test.skip(test.info().project.name !== "large", "sizes set here");
    await page.setViewportSize({ width: w, height: h });
    await page.addInitScript(() => localStorage.setItem("ls.playDraft", JSON.stringify({ state: { drafts: { cstrike: { mode: "classic", changed: { gm_botstyle: "7" } } }, recentModes: {} }, version: 1 })));
    await open(page, READY);
    await page.getByRole("button", { name: /^Bot style/ }).click();
    await fits(page);
  });
}

for (const [w, h] of [[1440, 900], [1024, 680], [1280, 800], [1280, 720], [1024, 600], [390, 844]] as const) {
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
    await shot(page, `style-${h}`);
    await page.keyboard.press("End");
    await page.keyboard.press("ArrowUp");
    await page.keyboard.press("ArrowUp");
    await shot(page, `style-end-${h}`);
    // scrolled down the page, the field near the top: it opens down
    if (w > 760) {
      await page.keyboard.press("Escape");
      await page.locator(".content").evaluate((el) => el.scrollBy(0, 300));
      await page.getByRole("button", { name: /^Bot style/ }).click();
      await shot(page, `style-scrolled-${h}`);
    }
  });
}
