// Bot voices on the Bots page's AI & voice tab, with every request faked (bots.config.ts): the voice
// pack's states, live lines' download and states, where they run, and Remove.
// LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { bv, open, shot as picture, type Fake } from "./app-fakes";

const block = (page: Page) => page.getByRole("region", { name: "Bot voices", exact: true });
const status = (page: Page) => block(page).locator(".sc-status");
async function openTab(page: Page, fake: Fake) {
  const r = await open(page, fake);
  await page.locator(".bots-tabs").getByRole("tab", { name: "AI & voice" }).click();
  await expect(block(page)).toBeVisible();
  return r;
}

const STATES: [string, object, string, string | null][] = [
  ["pack-ready", bv(), "On. 245 voices ready.", "Off. Bots say pack lines and type the rest."],
  ["pack-downloading", bv(0, {}, { pack: { here: false, offered: true, voices: 245, bytes: 74e6, percent: 37, error: null } }), "Downloading the voice pack… 37% of 74 MB", "Off. Bots say pack lines and type the rest."],
  ["pack-failed", bv(0, {}, { pack: { here: false, offered: true, voices: 245, bytes: 74e6, percent: null, error: "Couldn't connect." } }), "Couldn't download the voice pack. Couldn't connect. Bots type their chat for now.", null],
  ["off", bv(245, {}, { on: false }), "Off. Bots type their chat.", null],
  ["live-downloading", bv(245, { on: true, percent: 12, state: "downloading" }), "On. 245 voices ready.", "On. It starts by itself once the voice model has downloaded."],
  ["live-ready-card", bv(245, { on: true, downloaded: true, state: "ready", ms: 940, runsOn: "gpu: NVIDIA GeForce RTX 2080 Ti, 8100 MB free" }), "On. 245 voices ready.", "Ready on NVIDIA GeForce RTX 2080 Ti. A line takes about 0.9 s."],
  ["live-ready-cpu", bv(245, { on: true, downloaded: true, state: "ready", ms: 2600, device: "cpu", runsOn: "cpu" }), "On. 245 voices ready.", "Ready on the processor. A line takes about 2.6 s."],
  ["live-slow", bv(245, { on: true, downloaded: true, state: "slow", ms: 5200, runsOn: "cpu" }), "On. 245 voices ready.", "Too slow on this computer (a line took 5.2 s). Bots say pack lines and type the rest."],
  ["live-failed", bv(245, { on: true, downloaded: true, state: "failed", reason: "can't load the model: out of memory" }), "On. 245 voices ready.", "Not working. can't load the model: out of memory Bots say pack lines and type the rest."],
];
for (const [name, b, packSays, liveSays] of STATES) {
  test(`bot voices: ${name}`, async ({ page }) => {
    const { errors } = await openTab(page, { bv: b });
    await expect(status(page).first()).toHaveText(packSays);
    const live = block(page).locator(".bv-live");
    if (liveSays === null) {
      // (with bot voices off there's no live lines block; a failed pack keeps it, with its own state)
      if ((b as { on: boolean }).on === false) await expect(live).toHaveCount(0);
    } else {
      await expect(live.locator(".sc-status").first()).toHaveText(liveSays);
    }
    if (name === "live-downloading") await expect(block(page).locator("progress").last()).toHaveAttribute("value", "12");
    if (name === "pack-failed") await expect(block(page).getByRole("button", { name: "Try again" })).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await picture(page, `bot-voices-${name}`);
    expect(errors).toEqual([]);
  });
}

test("turning live lines on asks first, with the download's size, then posts", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  await openTab(page, { bv: bv(), posts });
  await block(page).locator(".bv-live").getByRole("switch", { name: "Live lines" }).click();
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toContainText("Live lines need the voice model (2.3 GB). Download it now?");
  await dialog.getByRole("button", { name: "Download and turn on" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/botvoice/set")?.[1]).toEqual({ live: true });
});

test("where it runs and Remove", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  await openTab(page, { bv: bv(245, { on: true, downloaded: true, state: "ready", ms: 940, runsOn: "gpu: Radeon RX 6600, 7000 MB free" }), posts });
  const live = block(page).locator(".bv-live");
  await expect(live.getByRole("radio", { name: /Graphics card/ })).toBeChecked();
  await live.getByRole("radio", { name: /Processor/ }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/botvoice/set")?.[1]).toEqual({ device: "cpu" });
  await live.getByRole("button", { name: "Remove" }).click();
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toContainText("Remove the voice model (2.3 GB)? Live lines turn off. The voice pack stays.");
  await dialog.getByRole("button", { name: "Remove" }).click();
  await expect.poll(() => posts.some(([p]) => p === "/api/botvoice/remove")).toBe(true);
});
