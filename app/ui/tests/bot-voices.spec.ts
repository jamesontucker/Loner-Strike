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
  ["pack-ready", bv(), "On. 245 voices ready.", "Off. Turn on to download the voice model (2.3 GB) and hear bots say anything. Until then they say pack lines and type the rest."],
  ["pack-downloading", bv(0, {}, { pack: { here: false, offered: true, voices: 245, bytes: 74e6, percent: 37, error: null } }), "Downloading the voice pack… 37% of 74 MB", "Off. Turn on to download the voice model (2.3 GB) and hear bots say anything. Until then they say pack lines and type the rest."],
  ["pack-failed", bv(0, {}, { pack: { here: false, offered: true, voices: 245, bytes: 74e6, percent: null, error: "Couldn't connect." } }), "Couldn't download the voice pack. Couldn't connect. Bots type their chat for now.", null],
  ["off", bv(245, {}, { on: false }), "Off. Bots type their chat.", null],
  // (live lines off: what turning them on gets you; with the model already here, no download is named)
  ["live-off-here", bv(245, { downloaded: true }), "On. 245 voices ready.", "Off. Turn on to hear bots say anything in their own voices (the voice model is already here). Until then they say pack lines and type the rest."],
  ["live-downloading", bv(245, { on: true, percent: 12, state: "downloading" }), "On. 245 voices ready.", "On. It starts by itself once the voice model has downloaded."],
  ["live-ready-card", bv(245, { on: true, downloaded: true, state: "ready", ms: 940, runsOn: "gpu: NVIDIA GeForce RTX 2080 Ti, 8100 MB free" }), "On. 245 voices ready.", "Ready on NVIDIA GeForce RTX 2080 Ti. A line takes about 0.9 s."],
  ["live-ready-cpu", bv(245, { on: true, downloaded: true, state: "ready", ms: 2600, device: "cpu", runsOn: "cpu" }), "On. 245 voices ready.", "Ready on the processor. A line takes about 2.6 s."],
  // (tested before it's on: too slow, the switch stays off, with why and Test again)
  ["live-slow", bv(245, { on: false, downloaded: true, state: "slow", ms: 5200, usableMs: 3000, runsOn: null }), "On. 245 voices ready.", "This computer made a line in 5.2 s (needs 3 s or less). Live lines can't run well here; bots say pack lines and type the rest."],
  ["live-testing", bv(245, { on: true, downloaded: true, state: "testing", ms: null }), "On. 245 voices ready.", "Testing this computer…"],
  // (once on, a busy game pauses live lines: the setting stays on)
  ["live-paused", bv(245, { on: true, downloaded: true, state: "paused", ms: 900, pausedMs: 21.5, runsOn: "gpu: Radeon RX 6600, 7000 MB free" }), "On. 245 voices ready.", "Paused: the game is busy (frame time 21.5 ms). Bots say pack lines until it calms down."],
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
      // (a paused line has its "why" after it)
      await expect(live.locator(".sc-status").first()).toHaveText(name === "live-paused" ? new RegExp(`^${liveSays.replace(/[().]/g, "\\$&")}`) : liveSays);
    }
    if (name === "live-downloading") await expect(block(page).locator("progress").last()).toHaveAttribute("value", "12");
    if (name === "pack-failed") await expect(block(page).getByRole("button", { name: "Try again" })).toBeVisible();
    if (name === "live-slow") {
      await expect(live.getByRole("switch", { name: "Live lines" })).toHaveAttribute("aria-checked", "false");
      await expect(live.getByRole("button", { name: "Test again" })).toBeVisible();
    }
    if (name === "live-paused") await expect(live.getByRole("switch", { name: "Live lines" })).toHaveAttribute("aria-checked", "true");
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

/** B4 (c12 Linux build): paused on the downloads panel, the page still said "Downloading… 7%", the
 *  model had another name than Settings', and the switch couldn't be turned off to stop it. */
test("live lines' model download: its name, paused shows as paused, Pause/Resume and Cancel, off cancels", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const going = { items: [{ id: "live", label: "the live lines voice model", got: 163e6, total: 2.334e9, percent: 7, wait: { kind: "paused" }, key: "live", cancel: true }], percent: 7, all_paused: false, wanted: ["live"] };
  await openTab(page, { bv: bv(245, { on: true, percent: 7, state: "downloading", wait: { kind: "paused" } }), posts, answers: { "/api/downloads": going, "/api/downloads/resume": going } });
  const live = block(page).locator(".bv-live");
  await expect(live.locator(".sc-status").first()).toHaveText("On. The voice model's download is paused: resume it and live lines start by themselves once it's done.");
  await expect(live.locator(".sc-model-info b")).toHaveText("Live lines voice model");
  await expect(live).toContainText(/Download paused at 7% of 2\.3\sGB/);
  await live.getByRole("button", { name: "Resume" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/downloads/resume")?.[1]).toEqual({ id: "live" });
  // the switch turns off, which cancels the download: asked first
  const sw = live.getByRole("switch", { name: "Live lines" });
  await expect(sw).toBeEnabled();
  await sw.click();
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toContainText(/Live lines voice model: cancel the download\? What it has so far \(7% of 2\.3\sGB\) is deleted/);
  await dialog.getByRole("button", { name: "Cancel download" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/botvoice/set")?.[1]).toEqual({ live: false });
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

test("live lines off with the model here: how to turn them on", async ({ page }) => {
  await openTab(page, { bv: bv(245, { downloaded: true }) });
  await expect(block(page).locator(".bv-live .sc-status").first()).toHaveText("Off. Turn on to hear bots say anything in their own voices (the voice model is already here). Until then they say pack lines and type the rest.");
});

test("Talk vs type: the slider in Bot voices, its words, and it saves", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const { errors } = await openTab(page, { bv: bv(245, { on: true, downloaded: true, state: "ready", ms: 700, runsOn: "gpu: NVIDIA GeForce RTX 2080 Ti, 8100 MB free" }), posts, live: true });
  const talk = block(page).locator("[data-talk]");
  await expect(talk).toBeVisible();
  const slider = talk.getByRole("slider", { name: "Talk vs type" });
  await expect(slider).toHaveValue("60");
  await expect(talk).toContainText("60% said on the mic, 40% typed");
  // (live lines ready: no pack-only note)
  await expect(block(page).getByText("Until live lines are ready")).toHaveCount(0);
  await slider.focus();
  await page.keyboard.press("ArrowRight");
  // (sent once the keys are let go: gm_set gm_botvoice_talk 65)
  await expect.poll(() => JSON.stringify(posts), { timeout: 5000 }).toContain("gm_botvoice_talk");
  expect(JSON.stringify(posts)).toContain('"65"');
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await picture(page, "bot-voices-talk");
  expect(errors).toEqual([]);
});

test("Talk vs type with the pack alone says so", async ({ page }) => {
  await openTab(page, { bv: bv(), live: true });
  await expect(block(page).locator("[data-talk]")).toBeVisible();
  await expect(block(page)).toContainText("Until live lines are ready, bots say only the voice pack's lines (about 1 in 10 of their chat) and type the rest.");
});

test("it says which languages bots speak aloud, and that the rest are typed", async ({ page }) => {
  const { errors } = await openTab(page, { bv: bv(), live: true });
  await expect(block(page).locator(".bv-spoken")).toHaveText("Bots speak Chinese, English, French, German, Italian, Japanese, Korean, Portuguese, Russian, and Spanish aloud. Bots that chat in another language type their lines.");
  await picture(page, "bot-voices-languages");
  expect(errors).toEqual([]);
});

test("Talk vs type isn't in the Bots list itself (it's a slider with Bot voices)", async ({ page }) => {
  await open(page, { bv: bv(), live: true });
  await expect(page.locator(".settings-group").getByText("Talk vs type", { exact: true })).toHaveCount(0);
});
