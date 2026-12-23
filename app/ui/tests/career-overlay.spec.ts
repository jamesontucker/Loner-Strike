// The overlay (mockup v5 18-21): what it looks like over the game (OverlayTab.tsx; careerux: a sheet
// from the Match night page, "How it looks over the game", not a Career page of its own), and the overlay
// window itself (/?overlay=1, LiveOverlay.tsx) over a normal game and over a Career night.
// LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { MAPS, open, shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `career-overlay-${name}`);
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
/** nothing on this page runs past the window's edge (the Career top bar is the shell's) */
const pageFits = (page: Page) => page.evaluate(() => [...document.querySelectorAll(".ovpage *")].every((e) => e.getBoundingClientRect().right <= window.innerWidth + 1));

/** Career's answers (a list and one view), the overlay's settings, the phone page, game commands */
function fakes(viewName: string, posts: [string, unknown][] = [], trail?: { t: string[]; ct: string[] }) {
  const view = fixture(viewName);
  const settings = { borderless: false, menu: true, key_on: true, key: "f9", keys: ["f8", "f9", "ins"], conflict: null as string | null, fullscreen: false, told_fullscreen: false };
  let phone = { enabled: false };
  let pinned = false;
  return {
    posts,
    settings,
    view,
    handle: (path: string, post: boolean, body: unknown) => {
      // (crest pictures are written as a career opens: crestFiles.ts, career-clan.spec.ts tests them)
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") {
        // (as the app: the career with a night on now says so, career/mod.rs summary)
        const l = fixture("list") as { careers: { tonight?: boolean }[] };
        const on = (view.career.nights as { state: string; how?: string }[]).some((n) => n.state === "playing" || (n.state === "simulating" && n.how === "coop"));
        l.careers.forEach((c) => (c.tonight = on));
        return l;
      }
      // (tonight's plans for your clan, each side: career/mod.rs api_trail)
      if (path.startsWith("/api/career/") && path.endsWith("/trail")) return trail ? { ok: true, map: "de_dust2", ...trail } : { ok: false, why: "game" };
      if (path.startsWith("/api/career/")) return path.endsWith("/call") ? { ok: true } : view;
      if (path === "/api/app/overlay/settings") return post ? Object.assign(settings, body) : settings;
      if (path === "/api/app/phone") return post ? (phone = { enabled: (body as { enabled: boolean }).enabled }) : phone;
      if (path === "/api/app/overlay") {
        if (post && typeof (body as { pin?: boolean }).pin === "boolean") pinned = (body as { pin: boolean }).pin;
        return { ok: true, open: true, pinned };
      }
      if (path === "/api/cmd") return { ok: true, output: [] };
      if (path === "/api/scrim/action") return { ok: true };
      if (path === "/api/admins/kick") return { ok: true };
      return undefined;
    },
  };
}

const BOTS = ["Fudge", "Kevin", "xX_sn1per_Xx", "grandpa_joe"].map((name, i) => ({ uid: 10 + i, name, team: i % 2 ? "CT" : "T", bot: 1, alive: 1, hp: 100, armor: 0, money: 800, frags: [12, 3, 9, 7][i], deaths: 2, god: 0, noclip: 0, frozen: 0, host: 0 }));
const ME = { uid: 2, name: "you", team: "CT", bot: 0, alive: 1, hp: 100, armor: 100, money: 4750, frags: 4, deaths: 1, god: 0, noclip: 0, frozen: 0, host: 1 };

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem("ls.career.inside", "1");
    localStorage.setItem("ls.career.tab", "night");
  });
});

test("the Overlay page: a normal game, the window on top, the panel's Game tab and the settings for the whole app", async ({ page }) => {
  const f = fakes("calling");
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await page.getByRole("button", { name: "How it looks over the game" }).click();
  const pg = page.locator(".ovpage");
  await expect(pg.getByRole("heading", { name: "The overlay", level: 2 })).toBeVisible();
  await expect(pg.getByRole("button", { name: /A normal game/ })).toHaveAttribute("aria-pressed", "true");
  await expect(pg.getByRole("button", { name: /Window on top/ })).toHaveAttribute("aria-pressed", "true");
  const panel = pg.locator(".ovover .ovp");
  await expect(panel.getByRole("tab")).toHaveText(["Game", "Bots", "Orders", "Maps"]);
  await expect(panel.getByRole("tab", { name: "Game" })).toHaveAttribute("aria-selected", "true");
  await expect(panel.locator(".ovd")).toContainText("de_dust2");
  await expect(panel.getByRole("button", { name: "Hard" })).toHaveAttribute("aria-pressed", "true");
  await panel.getByRole("button", { name: "One bot more" }).click();
  await expect(panel.locator(".ovrow b")).toHaveText("10");
  await panel.getByRole("button", { name: "One bot fewer" }).click();
  // (bot count's home is Bots: the overlay's tooltip says it's the same count, and the note that it changes now;
  // r5 V-015: no "same as Bots" beside a "Bots" label)
  await expect(panel.locator(".ovrow .ovl2").first()).toHaveText("Bots");
  await expect(panel.locator(".ovrow .ovl2").first()).toHaveAttribute("title", /The same bot count as Play › Bots\./);
  await expect(panel).toContainText("Changes now, in this game.");
  // the box: what it does, where it works, the settings (whole app)
  const box = pg.locator(".ovs");
  await expect(box.getByRole("heading", { name: "Window on top" })).toBeVisible();
  await expect(box).toContainText("for the whole app");
  // where it works: Linux's window on top on X11 and Wayland alike (the overlay takes the focus on
  // GNOME Wayland too: no more "menu and phone" there)
  const linux = box.locator(".ovplat tr").filter({ has: page.locator("td", { hasText: /^Linux$/ }) });
  await expect(linux.locator(".bdg")).toHaveText(["Borderless"]);
  await expect(linux).toContainText("window on top on X11 and on Wayland");
  await expect(box.locator(".ovplat")).not.toContainText("menu and phone");
  // (ux4: their home is Settings › Overlay; here, their values and a link there; server-sections.spec.ts
  // switches them in Settings)
  await expect(box.locator(".ovsetline")).toContainText("Borderless window off · in-game menu on · phone page off");
  await expect(box.getByRole("button", { name: "Change in Settings › Overlay →" })).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "18-normal");
  // the other tabs
  await panel.getByRole("tab", { name: "Bots" }).click();
  await expect(panel.locator(".ovl li")).toHaveCount(4);
  await expect(panel.getByRole("button", { name: "Add a bot" })).toBeVisible();
  await panel.getByRole("tab", { name: "Orders" }).click();
  await expect(panel.locator(".ovb button")).toHaveText(["Follow me", "Hold here", "Go B", "Save", "Drop me an AWP"]);
  await panel.getByRole("tab", { name: "Maps" }).click();
  await expect(panel.locator(".ovl")).toContainText("Next: de_inferno");
  // Open the overlay (the real window)
  await box.getByRole("button", { name: "Open the overlay" }).click();
  await expect.poll(() => f.posts.find(([p]) => p === "/api/app/overlay")?.[1]).toEqual({ on: true });
  expect(errors).toEqual([]);
});

test("the Overlay page: a Career match adds the Career tab, and mode, map and bots are locked", async ({ page }) => {
  const f = fakes("calling");
  await open(page, { section: "career", handle: f.handle });
  await page.getByRole("button", { name: "How it looks over the game" }).click();
  const pg = page.locator(".ovpage");
  await pg.getByRole("button", { name: /A Career match/ }).click();
  const panel = pg.locator(".ovover .ovp");
  await expect(panel.getByRole("tab")).toHaveText(["Career", "Game", "Bots", "Orders", "Maps"]);
  await expect(panel.getByRole("tab", { name: "Career" })).toHaveAttribute("aria-selected", "true");
  await expect(panel.locator(".ovsc")).toContainText("9 : 7");
  await expect(panel).toContainText("Round 17, second half, you are T");
  await expect(panel.getByRole("button", { name: "Timeout (1 left)" })).toBeVisible();
  await expect(pg.locator(".ovhmsg")).toContainText("Mara: you hold mid doors");
  await shot(page, "19-career");
  await panel.getByRole("tab", { name: "Game" }).click();
  await expect(panel.getByRole("button", { name: "Switch…" })).toBeDisabled();
  await expect(panel.getByRole("button", { name: "Change…" })).toBeDisabled();
  await expect(panel.getByRole("button", { name: "One bot more" })).toBeDisabled();
  await expect(panel).toContainText("Locked by the league for this match.");
  await expect(panel).toContainText("Match (league rules)");
});

test("the Overlay page: the in-game menu and the phone, both cases", async ({ page }) => {
  const f = fakes("calling");
  await open(page, { section: "career", handle: f.handle });
  await page.getByRole("button", { name: "How it looks over the game" }).click();
  const pg = page.locator(".ovpage");
  await pg.getByRole("button", { name: /In-game menu/ }).click();
  const menu = pg.locator(".amx");
  await expect(menu).toContainText("1. Game mode (Classic)");
  await expect(menu).toContainText("7. Vote");
  await expect(menu).toContainText("0. Exit");
  await expect(pg.locator(".ovs h2")).toHaveText("In-game menu");
  await shot(page, "20-menu");
  await pg.getByRole("button", { name: /A Career match/ }).click();
  await expect(menu).toContainText(/Strike: Career/);
  await expect(menu).toContainText("Map (locked)");
  await pg.getByRole("button", { name: /A normal game/ }).click();
  await pg.getByRole("button", { name: /Phone/ }).first().click();
  const phone = pg.locator(".ovphone-in .phn");
  await expect(phone).toContainText("Classic on de_dust2");
  await expect(phone).toContainText("Bots 9");
  await expect(pg.locator(".ovs h2")).toHaveText("Phone");
  await shot(page, "21-phone");
  await pg.getByRole("button", { name: /A Career match/ }).click();
  await expect(phone.locator(".ovsc")).toContainText("9 : 7");
});

test("the Overlay page on a phone: the panel and the phone below the picture, full size", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  const f = fakes("calling");
  await open(page, { section: "career", handle: f.handle });
  await page.getByRole("button", { name: "How it looks over the game" }).click();
  const pg = page.locator(".ovpage");
  await expect(pg.locator(".ovover .ovp")).toBeHidden();
  const below = pg.locator(".ovpm .ovp");
  await expect(below).toBeVisible();
  const box = await below.boundingBox();
  expect(box!.width).toBeGreaterThan(300);
  await shot(page, "18-normal");
  expect(await pageFits(page)).toBe(true);
  await pg.getByRole("button", { name: /A Career match/ }).click();
  await expect(below.getByRole("tab", { name: "Career" })).toHaveAttribute("aria-selected", "true");
  await shot(page, "19-career");
  await pg.getByRole("button", { name: /A normal game/ }).click();
  await pg.getByRole("button", { name: /In-game menu/ }).click();
  await expect(pg.locator(".amx")).toBeVisible();
  await shot(page, "20-menu");
  await pg.getByRole("button", { name: /Phone/ }).first().click();
  await expect(pg.locator(".phm .phn")).toBeVisible();
  expect(await pageFits(page)).toBe(true);
  await shot(page, "21-phone");
});

test("the overlay window over a normal game: the panel, its commands go to the game", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const f = fakes("fresh");
  await page.setViewportSize({ width: 440, height: 720 });
  await open(page, { section: "career", live: true, maps: MAPS, players: [ME, ...BOTS], handle: f.handle, posts, query: "overlay=1" });
  await expect(page.locator(".overlay-bar")).toBeVisible();
  const panel = page.locator(".ovwin .ovp");
  await expect(panel.getByRole("tab")).toHaveText(["Game", "Bots", "Orders", "Maps"]);
  await expect(panel.locator(".ovd")).toContainText("Classic");
  await expect(panel.locator(".ovd")).toContainText("de_dust2");
  await expect(panel.locator(".ovrow b")).toHaveText("9");
  await shot(page, "window-normal");
  const cmds = () => posts.filter(([p]) => p === "/api/cmd").map(([, b]) => b);
  await panel.getByRole("button", { name: "Expert" }).click();
  await expect.poll(cmds).toContainEqual({ cmd: "gm_set", args: ["bot_difficulty", "3"] });
  await panel.getByRole("button", { name: "One bot more" }).click();
  await expect.poll(cmds).toContainEqual({ cmd: "gm_bots", args: ["count", "10"] });
  await panel.getByRole("button", { name: "Switch…" }).click();
  await page.getByRole("menuitemcheckbox", { name: "Deathmatch" }).click();
  await expect.poll(cmds).toContainEqual({ cmd: "gm_mode", args: ["csdm"] });
  await panel.getByRole("tab", { name: "Bots" }).click();
  await expect(panel.locator(".ovl li").first()).toContainText("Fudge, 12 kills");
  await panel.getByRole("button", { name: "Kick" }).first().click();
  await expect.poll(() => posts.find(([p]) => p === "/api/admins/kick")?.[1]).toEqual({ uid: 10, reason: "" });
  await panel.getByRole("tab", { name: "Orders" }).click();
  await panel.getByRole("button", { name: "Hold here" }).click();
  await expect.poll(cmds).toContainEqual({ cmd: "gm_order", args: ["2", "hold"] });
  await expect(page.getByText("Order sent: Hold here")).toBeVisible();
  await panel.getByRole("tab", { name: "Maps" }).click();
  await panel.getByRole("button", { name: "Vote" }).click();
  await expect.poll(cmds).toContainEqual({ cmd: "gm_do", args: ["votemap"] });
  expect(await noSideScroll(page)).toBe(true);
  // the whole app is a click away, and back
  await page.locator(".overlay-bar").getByRole("button", { name: "Full app" }).click();
  await expect(page.locator(".ovwin")).toHaveCount(0);
  await page.locator(".overlay-bar").getByRole("button", { name: "Panel" }).click();
  await expect(page.locator(".ovwin")).toBeVisible();
});

test("the overlay window: its key and Back to game go back to the game; a true-fullscreen game is told once", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const f = fakes("fresh");
  await page.setViewportSize({ width: 440, height: 720 });
  await open(page, { section: "career", live: true, maps: MAPS, players: [ME, ...BOTS], handle: f.handle, posts, query: "overlay=1" });
  const bar = page.locator(".overlay-bar");
  const back = bar.getByRole("button", { name: "Back to game" });
  await expect(back).toBeVisible();
  // (one line at the overlay's own width: nothing wraps or runs out)
  expect(await bar.evaluate((b) => b.scrollWidth <= b.clientWidth + 1 && b.getBoundingClientRect().height <= 34)).toBe(true);
  // its × is always there; the window is told the height of what it shows (no empty space under
  // the panel: the page has no height of its own) and of its bar
  await expect(bar.getByRole("button", { name: "Close the overlay" })).toBeVisible();
  await expect.poll(() => posts.find(([p, b]) => p === "/api/app/overlay" && b && "fit" in b)?.[1]).toMatchObject({ fit: expect.any(Number), bar: expect.any(Number) });
  const fitted = () => posts.filter(([p, b]) => p === "/api/app/overlay" && b && "fit" in b).at(-1)![1] as { fit: number; bar: number };
  expect(fitted().bar).toBeLessThanOrEqual(34);
  await expect.poll(async () => Math.abs(fitted().fit - (await page.locator(".ovroot").evaluate((r) => r.getBoundingClientRect().height)))).toBeLessThanOrEqual(2);
  const closes = () => posts.filter(([p, b]) => p === "/api/app/overlay" && (b as { on?: boolean }).on === false).length;
  // the pin: pressed, the bar says Pinned (and still fits on one line); pressed again (Unpin), it
  // closes (overlay.rs set_pin: back to the game, hidden)
  const pin = bar.getByRole("button", { name: "Pin the overlay over the game" });
  await pin.click();
  await expect.poll(() => posts.filter(([p, b]) => p === "/api/app/overlay" && (b as { pin?: boolean }).pin === true).length).toBe(1);
  const unpin = bar.getByRole("button", { name: "Unpin the overlay" });
  await expect(unpin).toHaveAttribute("aria-pressed", "true");
  await expect(bar).toContainText("Pinned");
  expect(await bar.evaluate((b) => b.scrollWidth <= b.clientWidth + 1 && b.getBoundingClientRect().height <= 34)).toBe(true);
  await shot(page, "window-pinned");
  await expect(unpin).toHaveAttribute("title", "Unpin: the overlay closes, and you're back in the game");
  // back in the game (the window loses the focus): only the bar takes clicks (overlay.rs bar_hover),
  // and it says how to use the overlay and how to close it
  await page.evaluate(() => window.dispatchEvent(new Event("blur")));
  // (this game's key opens the in-game menu instead, settings.menu: so the bar doesn't offer it)
  const use = bar.getByRole("button", { name: "Pinned: click here to use it" });
  await expect(use).toBeVisible();
  expect(await bar.evaluate((b) => b.scrollWidth <= b.clientWidth + 1)).toBe(true);
  await shot(page, "window-pinned-over-game");
  await use.click();
  await expect.poll(() => posts.filter(([p, b]) => p === "/api/app/overlay" && (b as { on?: boolean }).on === true).length).toBeGreaterThan(0);
  await bar.getByRole("button", { name: "Close the overlay" }).click();
  await expect.poll(() => posts.filter(([p, b]) => p === "/api/app/overlay" && (b as { close?: boolean }).close === true).length).toBe(1);
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await unpin.click();
  await expect(pin).toHaveAttribute("aria-pressed", "false");
  await expect.poll(() => posts.filter(([p, b]) => p === "/api/app/overlay" && (b as { pin?: boolean }).pin === false).length).toBe(1);
  await back.click();
  await expect.poll(closes).toBe(1);
  // the overlay key (F9) closes it too, while the overlay has the keyboard; other keys don't
  await page.keyboard.press("F8");
  await page.keyboard.press("F9");
  await expect.poll(closes).toBe(2);
  // Esc too, but a menu open takes Esc first (it closes, the overlay stays), and so does a text box
  const panel = page.locator(".ovwin .ovp");
  await panel.getByRole("button", { name: "Switch…" }).click();
  await expect(page.getByRole("menu")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("menu")).toHaveCount(0);
  await page.waitForTimeout(300);
  expect(closes()).toBe(2);
  await page.keyboard.press("Escape");
  await expect.poll(closes).toBe(3);
  // a game in true fullscreen: said once, with the fix
  f.settings.fullscreen = true;
  await page.reload();
  const note = page.locator(".overlay-fullscreen");
  await expect(note).toContainText("Your game is in true fullscreen");
  await shot(page, "window-fullscreen");
  await note.getByRole("button", { name: "Start the game borderless" }).click();
  await expect.poll(() => posts.find(([p, b]) => p === "/api/app/overlay/settings" && (b as { told_fullscreen?: boolean }).told_fullscreen)?.[1]).toEqual({ borderless: true, told_fullscreen: true });
  await expect(note).toHaveCount(0);
});

test("the overlay window reads no career when none has a night on (R-064)", async ({ page }) => {
  const f = fakes("fresh");
  const reads: string[] = [];
  page.on("request", (r) => {
    const p = new URL(r.url()).pathname;
    if (r.method() === "GET" && p.startsWith("/api/career/")) reads.push(p);
  });
  await page.setViewportSize({ width: 440, height: 720 });
  await open(page, { section: "career", live: true, maps: MAPS, players: [ME, ...BOTS], state: { lsc: 1 }, handle: f.handle, query: "overlay=1" });
  const panel = page.locator(".ovwin .ovp");
  await expect(panel.getByRole("tab", { name: "Game" })).toBeVisible();
  await page.waitForTimeout(3500);
  await expect(panel.getByRole("tab", { name: "Career" })).toHaveCount(0);
  expect(reads).toEqual([]);
});

test("the overlay window over a Career night: the Career tab first, the league's locks, a timeout", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const f = fakes("calling");
  await page.setViewportSize({ width: 440, height: 720 });
  await open(page, { section: "career", live: true, maps: MAPS, players: [ME, ...BOTS], state: { lsc: 1 }, handle: f.handle, posts, query: "overlay=1" });
  const panel = page.locator(".ovwin .ovp");
  await expect(panel.getByRole("tab")).toHaveText(["Career", "Game", "Bots", "Orders", "Maps"]);
  await expect(panel.getByRole("tab", { name: "Career" })).toHaveAttribute("aria-selected", "true");
  await expect(panel.locator(".ovsc")).toContainText("4 : 3");
  await expect(panel).toContainText("Round 8, second half");
  await expect(panel.locator(".ovd")).toContainText("Mara");
  await shot(page, "window-career");
  await panel.getByRole("button", { name: "Timeout" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/scrim/action")?.[1]).toEqual({ action: "timeout" });
  // suggest a plan to the caller: the Career page's call box
  await panel.getByRole("button", { name: "Suggest a plan" }).click();
  await panel.getByRole("combobox", { name: "Plan" }).fill("Rush B");
  await panel.getByRole("button", { name: "Suggest it to Mara" }).click();
  await expect.poll(() => posts.find(([p]) => p.endsWith("/call"))?.[1]).toMatchObject({ how: "suggest", plan: "Rush B" });
  await panel.getByRole("tab", { name: "Game" }).click();
  await expect(panel.getByRole("button", { name: "Switch…" })).toBeDisabled();
  await expect(panel.getByRole("button", { name: "One bot more" })).toBeDisabled();
  await expect(panel).toContainText("Locked by the league for this match.");
  await panel.getByRole("tab", { name: "Bots" }).click();
  await expect(panel).toContainText("League match: no adding or kicking.");
  await expect(panel.getByRole("button", { name: "Kick" })).toHaveCount(0);
  await shot(page, "window-career-game");
});

// winfix r65 Career night 1: a new clan's Plan list was empty (it listed only the plans its players had run, knows.rs)
// and the plan line said "none called yet" all round, though the bot caller had called one (the night's feed was
// written only at round ends). Now: tonight's plays for your side from the night's plan files, and the plan and your
// part of it as soon as the feed has them.
test("the overlay over a new clan's night: tonight's plays in the plan list, the caller's call and your part as they come", async ({ page }) => {
  // (three of the overlay's 3 s reads of the night)
  test.setTimeout(45_000);
  const posts: [string, Record<string, unknown>][] = [];
  const T = ["Eco rush B", "Force long A", "CSS pistol 2-2-1"];
  const CT = ["SK B all five", "Eco stack B"];
  const f = fakes("calling", posts, { t: T, ct: CT });
  // (a new clan: its players have run no plan yet; the round just started, nothing picked yet)
  f.view.knows = { ...(f.view.knows ?? {}), plans: [] };
  f.view.live = { ...f.view.live, side: "T", plan: "", you: "" };
  await page.setViewportSize({ width: 440, height: 720 });
  await open(page, { section: "career", live: true, maps: MAPS, players: [ME, ...BOTS], state: { lsc: 1 }, handle: f.handle, posts, query: "overlay=1" });
  const panel = page.locator(".ovwin .ovp");
  await expect(panel.locator(".ovd")).toContainText("none called yet");
  await shot(page, "window-career-before-call");
  // the caller picks his plan at the freeze time: the feed has it (and your part) and the panel says so
  f.view.live = { ...f.view.live, plan: "CSS pistol 2-2-1", you: "Long" };
  await expect(panel.locator(".ovd")).toContainText("CSS pistol 2-2-1", { timeout: 8000 });
  await expect(panel.locator(".ovd")).not.toContainText("none called yet");
  await expect(panel.locator("[data-part]")).toHaveText(" · Long");
  await shot(page, "window-career-after-call");
  // a call of yours over his head ("!": a person's call) shows as the plan too
  f.view.live = { ...f.view.live, plan: "!Force long A", you: "Long A (long)" };
  await expect(panel.locator(".ovd")).toContainText("Force long A", { timeout: 8000 });
  await expect(panel.locator("[data-part]")).toHaveText(" · Long A (long)");
  // the plan list: your side's plays tonight, the first one ready to suggest
  await panel.getByRole("button", { name: "Suggest a plan" }).click();
  const box = panel.getByRole("combobox", { name: "Plan" });
  await expect(box).toHaveValue("Eco rush B");
  await expect(panel.locator("#career-plan-names option")).toHaveCount(T.length);
  expect(await panel.locator("#career-plan-names option").evaluateAll((o) => o.map((x) => (x as HTMLOptionElement).value))).toEqual(T);
  await shot(page, "window-career-plan-list");
  await panel.getByRole("button", { name: "Suggest it to Mara" }).click();
  await expect.poll(() => posts.find(([p]) => p.endsWith("/call"))?.[1]).toMatchObject({ how: "suggest", plan: "Eco rush B" });
  // the second half on CT: the CT plays
  f.view.live = { ...f.view.live, side: "CT", plan: "", you: "" };
  await expect(panel.locator(".ovd")).toContainText("none called yet", { timeout: 8000 });
  await panel.getByRole("button", { name: "Suggest a plan" }).click();
  await panel.getByRole("button", { name: "Suggest a plan" }).click();
  await expect(panel.getByRole("combobox", { name: "Plan" })).toHaveValue("SK B all five");
  expect(await panel.locator("#career-plan-names option").evaluateAll((o) => o.map((x) => (x as HTMLOptionElement).value))).toEqual(CT);
});
