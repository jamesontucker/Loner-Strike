// The overlay's Game tab has the round (ux-a-120, the UX audit's P6): restart it, friendly fire,
// the time limit. And Quick play, while your game runs, names the key that opens the overlay.
//   npx playwright test -c tests/bots.config.ts overlay-round      (LS_SHOTS=<folder>: pictures)
import { expect, test, type Page } from "@playwright/test";
import { answer } from "./fake-app/fake-api";
import { app, commands, shot } from "./ux-a-fakes";

test.beforeEach(() => test.setTimeout(60_000));

/** your game hosting de_dust2, with the round's two settings in its list */
const STATE = (ff: string, time: string) => (post: boolean, body: Record<string, unknown> | null, target: string | null) => {
  const s = answer("/api/state", post, body, target) as { settings?: object[] };
  if (target || !s?.settings) return undefined;
  const set = (cvar: string, name: string, value: string) => ({ cvar, name, cat: 2, scope: 1, value, values: "", labels: "", visible: 1 });
  return { ...s, settings: [...s.settings.filter((x) => !["mp_friendlyfire", "mp_timelimit"].includes((x as { cvar: string }).cvar)), set("mp_friendlyfire", "Friendly fire", ff), set("mp_timelimit", "Time limit", time)] };
};
const overlay = (page: Page, ff = "0", time = "20") => app(page, "play", { query: "overlay=1", own: { "/api/state": STATE(ff, time) } });

test("the Game tab's Round: restart, friendly fire and the time limit change the game", async ({ page }) => {
  const { posts, errors } = await overlay(page);
  const round = page.locator("[data-ov-round]");
  await expect(round).toBeVisible();
  await expect(round.getByRole("group", { name: "Friendly fire" }).getByRole("button", { name: "Off" })).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator(".ovp").getByRole("button", { name: /20 min/ })).toBeVisible();
  await shot(page, "overlay-round");
  await round.getByRole("button", { name: "Restart round" }).click();
  await round.getByRole("group", { name: "Friendly fire" }).getByRole("button", { name: "On" }).click();
  await page.locator(".ovp").getByRole("button", { name: /20 min/ }).click();
  await page.getByRole("menuitemcheckbox", { name: /30 min/ }).click();
  await expect.poll(() => commands(posts)).toEqual(["gm_match restart", "gm_set mp_friendlyfire 1", "gm_set mp_timelimit 30"]);
  expect(errors).toEqual([]);
});

test("a game without a time limit says No limit; Back to game stays where it was", async ({ page }) => {
  await overlay(page, "1", "0");
  await expect(page.locator(".ovp").getByRole("button", { name: /No limit/ })).toBeVisible();
  await expect(page.locator("[data-ov-round]").getByRole("group", { name: "Friendly fire" }).getByRole("button", { name: "On" })).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByRole("button", { name: /Back to game/ })).toBeVisible();
});

test("Quick play while your game runs names the overlay key, with the way to change it", async ({ page }) => {
  const settings = { borderless: false, menu: false, key_on: true, key: "f9", keys: ["f8", "f9", "ins"], conflict: null as string | null, fullscreen: false, told_fullscreen: false };
  const { errors } = await app(page, "play", { own: { "/api/app/overlay/settings": (post: boolean, body: Record<string, unknown> | null) => (post ? Object.assign(settings, body) : settings) } });
  const line = page.locator("[data-overlay-key]");
  await expect(line).toContainText("In the game, F9 opens the overlay");
  await shot(page, "live-key-line");
  await line.getByRole("button", { name: "Settings › Overlay" }).click();
  await expect(page.locator('.settings-nav [data-part="overlay"]')).toHaveAttribute("aria-current", "page");
  expect(errors).toEqual([]);
});

test("the key line says what the key does when it's the in-game menu, taken or off", async ({ page }) => {
  const settings = { borderless: false, menu: true, key_on: true, key: "ins", keys: ["f8", "f9", "ins"], conflict: null as string | null, fullscreen: false, told_fullscreen: false };
  await app(page, "play", { own: { "/api/app/overlay/settings": () => settings } });
  const line = page.locator("[data-overlay-key]");
  // (the app keeps "Loner-Strike" on one line with a word joiner)
  await expect(line).toContainText(/Insert opens Loner-\u2060?Strike's in-game menu/);
  settings.menu = false;
  settings.conflict = "+voicerecord";
  await page.reload();
  await expect(line).toContainText("Insert already does “+voicerecord” in your game");
  settings.conflict = null;
  settings.key_on = false;
  await page.reload();
  await expect(line).toContainText("The overlay key is off");
});

// linuxfix2-120: joined your own dedicated server from the game, the overlay said "No game running"
// (it only knew the game's own listen server). The app reads where the game is from its console
// (overlay.rs GET /api/app/overlay/game) and the Game tab shows and changes that server.
test("in your own server, the Game tab is that server's; in someone else's it says so", async ({ page }) => {
  const where: { server: string | null; name?: string; elsewhere?: boolean; game_open?: boolean } = { server: "s1", name: "Dust2 only" };
  const cmdTargets: (string | null)[] = [];
  const idle = { online: false, reason: "The game isn't running.", reason_key: "game.offline", game_open: true };
  const { posts, errors } = await app(page, "play", {
    query: "overlay=1",
    own: {
      "/api/app/overlay/game": () => where,
      "/api/cmd": (_post: boolean, _body: Record<string, unknown> | null, target: string | null) => void cmdTargets.push(target),
      // your game isn't hosting: only the server answers
      "/api/state": (post: boolean, body: Record<string, unknown> | null, target: string | null) => (target ? answer("/api/state", post, body, target) : idle),
    },
  });
  await expect(page.getByTestId("overlay-server")).toHaveText("On your server Dust2 only");
  await expect(page.getByTestId("overlay-no-game")).toHaveCount(0);
  await expect(page.locator("[data-ov-round]")).toBeVisible();
  await page.locator("[data-ov-round]").getByRole("button", { name: "Restart round" }).click();
  await expect.poll(() => commands(posts)).toEqual(["gm_match restart"]);
  expect(cmdTargets).toEqual(["s1"]);
  // left for a friend's server: back to your own game, and said plainly
  where.server = null;
  where.elsewhere = true;
  where.game_open = true;
  await expect(page.getByTestId("overlay-no-game")).toHaveText("You're in a game on someone else's server, so it can't be changed from here.", { timeout: 9000 });
  expect(errors).toEqual([]);
});
