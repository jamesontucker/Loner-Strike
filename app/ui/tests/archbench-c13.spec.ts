// The c13 Arch bench (~/loner-strike-bench/linux-c13/README.md), the app's side. Every request is faked (app-fakes.ts).
//   H1  Host: a game found but not set up yet says "Set up Loner-Strike first" (not "couldn't find either
//       one here"), New server waits with why, and Set it up opens setup
import { expect, test } from "@playwright/test";
import { features, open } from "./app-fakes";

const FOUND_NOT_SET_UP = {
  "/api/setup/scan": {
    installs: [{ hl: "/fake", kind: "linux", bottle: null, games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: false, components: [], foreign: false }] }],
    catalog: [],
    native_mac: false,
  },
  // (what setup asks for when it opens)
  "/api/setup/running": { running: false },
  "/api/setup/job": { state: "idle", steps: [], progress: 0 },
  "/api/features": features("pc"),
  "/api/downloads": { items: [], percent: null, all_paused: false, wanted: [] },
};

test("H1: Host with a game that isn't set up yet asks for setup, not for the game", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.setupLater", "1"));
  const { errors } = await open(page, { section: "servers", noCore: true, answers: FOUND_NOT_SET_UP });
  const card = page.getByTestId("host-not-set-up");
  await expect(card.getByRole("heading", { name: /^Set up Loner\W{1,3}Strike first$/ })).toBeVisible();
  // (the app writes its name with a non-breaking hyphen)
  await expect(card).toContainText(/Loner\W{1,3}Strike found Counter-Strike 1\.6, but it isn't set up there yet/);
  // (not the no-game card's "couldn't find either one here")
  await expect(page.getByTestId("no-game-help")).toHaveCount(0);
  await expect(page.getByText("It couldn't find either one here")).toHaveCount(0);
  const make = page.locator(".section-head").getByRole("button", { name: "New server" });
  await expect(make).toBeDisabled();
  await expect(make).toHaveAttribute("title", /Set up Loner\W{1,3}Strike in your game first/);
  await card.getByRole("button", { name: "Set it up" }).click();
  // (setup opens at its first step)
  await expect(page.getByRole("list", { name: "Setup steps" })).toBeVisible();
  expect(errors).toEqual([]);
});

test("H1: Host with no game at all still says it needs the game", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.setupLater", "1"));
  const { errors } = await open(page, { section: "servers", noGame: true, answers: { "/api/setup/scan": { installs: [], catalog: [], native_mac: false } } });
  await expect(page.getByTestId("no-game-help").getByRole("heading", { name: "Hosting needs the game" })).toBeVisible();
  await expect(page.getByTestId("host-not-set-up")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("P1: Mods lists Practice with the built-in modes", async ({ page }) => {
  const { errors } = await open(page, { section: "mods" });
  const card = page.locator(".mod-name", { hasText: /^Practice/ }).first();
  await expect(card).toBeVisible();
  await expect(card).toContainText(/Built.in/);
  expect(errors).toEqual([]);
});
