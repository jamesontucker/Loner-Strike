// The c13 Windows bench (~/loner-strike-bench/windows-c13/README.md): a brand-new player with no
// Counter-Strike on the computer, after "Continue anyway". Every request is faked (app-fakes.ts).
//   B-W7  Play's "No game yet" and the top bar: where to get the game (Steam), Look again, Choose the game folder
//   B-W1  Host: says up front that servers need the game; New server is off, with why
//   B-W3  Career: the landing page and New career say Career needs the game, with the same choices
//   B-W5  Bots › AI & voice and Settings › Downloads: "Unpacking…" once the voice pack's download is in
// Screenshots (LS_SHOTS) at 1440×900 and 1280×800 (the Steam Deck's size).
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { bv, open } from "./app-fakes";

const NO_SCAN = { "/api/setup/scan": { installs: [], catalog: [], native_mac: false } };
const SIZES = [
  { width: 1440, height: 900 },
  { width: 1280, height: 800 },
];

async function shots(page: Page, name: string) {
  const dir = process.env.LS_SHOTS;
  if (!dir) return;
  const was = page.viewportSize()!;
  for (const s of SIZES) {
    await page.setViewportSize(s);
    await page.mouse.move(2, 2);
    await page.waitForTimeout(400);
    await page.screenshot({ path: `${dir}/c13-${name}-${s.width}x${s.height}.png` });
  }
  await page.setViewportSize(was);
}

/** The app with no game found and "Continue anyway" clicked on the first screen. */
async function noGame(page: Page, section: string, more: Parameters<typeof open>[1] = {}) {
  await page.addInitScript(() => localStorage.setItem("ls.setupLater", "1"));
  return open(page, { noGame: true, section, ...more, answers: { ...NO_SCAN, ...(more.answers ?? {}) } });
}

const steamLinks = async (page: Page, scope = page.locator("body")) => {
  await expect(scope.getByRole("link", { name: "Counter-Strike 1.6" }).first()).toHaveAttribute("href", "https://store.steampowered.com/app/10/");
  await expect(scope.getByRole("link", { name: "Condition Zero" }).first()).toHaveAttribute("href", "https://store.steampowered.com/app/80/");
};

test("B-W7: Play's No game yet keeps the Steam links, and the top bar offers the game", async ({ page }) => {
  const { errors } = await noGame(page, "play");
  const help = page.getByTestId("no-game-help");
  await expect(help.getByRole("heading", { name: "No game yet" })).toBeVisible();
  await steamLinks(page, help);
  await expect(help.getByRole("button", { name: "Look again" })).toBeVisible();
  await expect(help.getByRole("button", { name: "Choose the game folder" })).toBeVisible();
  // the top bar: a way back to it from any page
  await expect(page.locator(".strip-get-game")).toHaveText("Get the game");
  await shots(page, "play-nogame");
  await page.goto("/");
  // (from another page, Get the game lands on Play's page)
  await page.evaluate(() => localStorage.setItem("ls.section", "mods"));
  await page.reload();
  await page.locator(".strip-get-game").click();
  await expect(page.getByTestId("no-game-help").getByRole("heading", { name: "No game yet" })).toBeVisible();
  expect(errors).toEqual([]);
});

test("B-W1: Host says servers need the game before any form, and New server waits for it", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const { errors } = await noGame(page, "servers", { posts });
  const help = page.getByTestId("no-game-help");
  await expect(help.getByRole("heading", { name: "Hosting needs the game" })).toBeVisible();
  await expect(help).toContainText("made from your own copy of Counter-Strike 1.6 or Condition Zero");
  await steamLinks(page, help);
  // the heading's New server is off and says why; the empty state's "downloads Valve's free server" pitch isn't shown
  const make = page.locator(".section-head").getByRole("button", { name: "New server" });
  await expect(make).toBeDisabled();
  // (no empty state offering one either)
  await expect(page.getByRole("heading", { name: "No servers yet" })).toHaveCount(0);
  await expect(make).toHaveAttribute("title", /get the game first/);
  await expect(page.getByText("Loner-Strike downloads Valve's free server")).toHaveCount(0);
  await shots(page, "host-nogame");
  // the sidebar's New server (Host) brings the player here, to why, instead of a form
  const side = page.locator(".sidebar").getByRole("button", { name: "New server" });
  if (await side.count()) {
    await side.first().click();
    await expect(help).toBeVisible();
    await expect(page.getByRole("heading", { name: "New server" })).toHaveCount(0);
  }
  // Choose the game folder asks for the folder right here (no detour through Settings)
  await help.getByRole("button", { name: "Choose the game folder" }).click();
  await expect.poll(() => posts.some(([p, b]) => p === "/api/servers/pick-folder" && b.purpose === "game")).toBe(true);
  expect(errors).toEqual([]);
});

test("B-W1: with the game, Host's New server opens the form as before", async ({ page }) => {
  const { errors } = await open(page, { section: "servers" });
  await expect(page.getByTestId("no-game-help")).toHaveCount(0);
  await page.getByRole("button", { name: "New server" }).first().click();
  await expect(page.getByRole("heading", { name: "New server" })).toBeVisible();
  expect(errors).toEqual([]);
});

test("B-W3: Career says it needs the game on its first page and on New career", async ({ page }) => {
  const handle = (path: string) => (path === "/api/career" ? { careers: [] } : path === "/api/career/hall" ? { hall: [] } : undefined);
  const { errors } = await noGame(page, "career", { handle });
  const help = page.getByTestId("no-game-help");
  await expect(help.getByRole("heading", { name: "Career needs the game" })).toBeVisible();
  await steamLinks(page, help);
  await expect(help.getByRole("button", { name: "Look again" })).toBeVisible();
  // nothing to start yet: the first career's button waits for the game
  await expect(page.getByRole("button", { name: "Start your first career" })).toHaveCount(0);
  await shots(page, "career-nogame");
  expect(errors).toEqual([]);
});

test("B-W3: New career (from the careers list) says so too, and Start career waits", async ({ page }) => {
  // a player with careers whose game has gone (another drive, uninstalled): New career from the list
  const fixture = (name: string) => JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "fixtures", "career", `${name}.json`), "utf8"));
  const [list, world, hall, fresh] = ["rooms-list", "world", "hall", "fresh"].map(fixture);
  const handle = (path: string) => (!path.startsWith("/api/career") ? undefined : path === "/api/career" ? list : path === "/api/career/world" ? world : path === "/api/career/hall" ? hall : fresh);
  const { errors } = await noGame(page, "career", { handle });
  await page.getByRole("button", { name: "New career" }).first().click();
  await expect(page.getByRole("heading", { name: "New career" })).toBeVisible();
  const help = page.getByTestId("no-game-help");
  await expect(help.getByRole("heading", { name: "Career needs the game" })).toBeVisible();
  await steamLinks(page, help);
  for (const b of await page.getByRole("button", { name: "Start career" }).all()) await expect(b).toBeDisabled();
  await shots(page, "newcareer-nogame");
  expect(errors).toEqual([]);
});

test("B-W5: the voice pack says Unpacking… once its download is in", async ({ page }) => {
  const unpacking = bv(0, {}, { pack: { here: false, offered: true, voices: 245, bytes: 77e6, percent: 100, unpacking: true, error: null } });
  const { errors } = await open(page, { bv: unpacking });
  await page.locator(".bots-tabs").getByRole("tab", { name: "AI & voice" }).click();
  await expect(page.getByText("Unpacking the voice pack… This takes up to a minute.")).toBeVisible();
  await expect(page.getByText(/Downloading the voice pack… 100%/)).toHaveCount(0);
  await page.getByText("Unpacking the voice pack… This takes up to a minute.").scrollIntoViewIfNeeded();
  await shots(page, "voicepack-unpacking");
  expect(errors).toEqual([]);
});
