// WINBENCH-2.0-r62 (Windows bench, Loner-Strike 2.0 installer): the new-player findings the app's
// pages can show, with every request faked (Vite only):
//   npx playwright test tests/winbench-r62.spec.ts
// LS_SHOTS=<folder> also saves pictures.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { features, guideOff, open } from "./app-fakes";

const BOTH = { installs: [{ hl: "C:\\Games\\Half-Life", kind: "steam", steam: false, games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: false, components: [], foreign: false }, { id: "czero", name: "Condition Zero", installed: false, components: [], foreign: false }] }], catalog: [], native_mac: false };
const NONE = { installs: [], catalog: [], native_mac: false };

async function shot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/r62-${name}-${test.info().project.name}.png`, fullPage: true });
}

// ---- finding 1: both games, found after setup opened -----------------------------------------

test("r62-1: No game found, then Choose the game folder with CS and CZ in it: setup names both and Install sends both", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  let chosen = false;
  const { errors } = await open(page, {
    section: "play",
    posts,
    noCore: true,
    handle: (path, post) => {
      if (path === "/api/setup/scan") return chosen ? BOTH : NONE;
      if (path === "/api/servers/pick-folder" && post) return { dir: "C:\\Games\\Half-Life" };
      if (path === "/api/app/game-folder" && post) {
        chosen = true;
        return { ok: true };
      }
      if (path === "/api/setup/install" && post) return { ok: true, job: "j1" };
      return undefined;
    },
    answers: {
      "/api/setup/running": { running: false },
      "/api/setup/job": { state: "idle", steps: [], progress: 0 },
      "/api/features": features("laptop"),
      "/api/features/get": { ok: true },
      "/api/downloads": { items: [], percent: null, all_paused: false, wanted: [] },
    },
  });
  await expect(page.getByRole("heading", { name: "No game found" })).toBeVisible();
  await page.getByRole("button", { name: "Choose the game folder" }).click();
  await page.getByRole("button", { name: "Set it up" }).click();
  const found = page.locator(".chooser .found");
  await expect(found).toContainText("Found Counter-Strike 1.6 and Condition Zero");
  await shot(page, "found-both");
  await page.getByRole("button", { name: "Install" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/setup/install")?.[1]?.games).toEqual(["cstrike", "czero"]);
  expect(errors).toEqual([]);
});

test("r62-1: Change picks one of the two, and Install sends that one", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  await open(page, {
    section: "play",
    posts,
    noCore: true,
    handle: (path, post) => (path === "/api/setup/install" && post ? { ok: true, job: "j1" } : undefined),
    answers: {
      "/api/setup/scan": BOTH,
      "/api/setup/running": { running: false },
      "/api/setup/job": { state: "idle", steps: [], progress: 0 },
      "/api/features": features("laptop"),
      "/api/features/get": { ok: true },
      "/api/downloads": { items: [], percent: null, all_paused: false, wanted: [] },
    },
  });
  await page.getByRole("button", { name: "Set it up" }).click();
  await page.locator(".chooser .found").getByRole("button", { name: "Change" }).click();
  await expect(page.getByRole("heading", { name: "Which game?" })).toBeVisible();
  // (both start picked: a click on Condition Zero leaves CS 1.6)
  const cz = page.locator(".game-card", { hasText: "Condition Zero" });
  await expect(page.locator(".game-card", { hasText: "Counter-Strike 1.6" })).toHaveAttribute("aria-pressed", "true");
  await expect(cz).toHaveAttribute("aria-pressed", "true");
  await cz.click();
  await page.getByRole("button", { name: "Continue" }).click();
  await expect(page.locator(".chooser .found")).toContainText("Found Counter-Strike 1.6");
  await expect(page.locator(".chooser .found")).not.toContainText("Condition Zero");
  await page.getByRole("button", { name: "Install" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/setup/install")?.[1]?.games).toEqual(["cstrike"]);
});

// ---- finding 4: the first "Let bots play" downloads Valve's server ---------------------------

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));

function careerFakes(base: { ready: boolean; getting?: boolean }) {
  const posts: [string, unknown][] = [];
  const views = { fresh: fixture("fresh"), simulating: fixture("simulating") };
  let now: keyof typeof views = "fresh";
  return {
    posts,
    base,
    handle: (path: string, post: boolean, body: unknown) => {
      if (path === "/api/servers/base") return { ready: base.ready, mb: 1100, minutes: [10, 20], getting: !!base.getting };
      if (path === "/api/servers/base/get" && post) return posts.push([path, body]), (base.getting = true), { ok: true, job: "base1" };
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return fixture("list");
      if (path.endsWith("/skip")) return (now = "simulating"), views.simulating;
      return views[now];
    },
  };
}

test.describe("r62-4", () => {
  test.beforeEach(async ({ page }) => {
    await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
    await guideOff(page);
  });

  test("before Valve's server is here: the week offers it with its size, and the first Let bots play says what it downloads", async ({ page }) => {
    const c = careerFakes({ ready: false });
    const { errors } = await open(page, { section: "career", handle: c.handle });
    const tonight = page.locator(".wk-day.now");
    const offer = page.locator("[data-base-offer]").first();
    await expect(offer).toContainText("about 1100 MB");
    await expect(offer).toContainText("10 to 20 minutes");
    await shot(page, "base-offer");
    // the first bots match asks first; Cancel starts nothing
    await tonight.getByRole("button", { name: "Let bots play" }).click();
    const dialog = page.getByRole("alertdialog");
    await expect(dialog).toContainText("downloads Valve's dedicated server (about 1100 MB)");
    await expect(dialog).toContainText("usually 10 to 20 minutes");
    await shot(page, "first-skip-ask");
    await dialog.getByRole("button", { name: "Cancel" }).click();
    expect(c.posts.filter(([p]) => p.endsWith("/skip"))).toEqual([]);
    // Download and play: the night starts (the hidden server downloads it, with its progress)
    await tonight.getByRole("button", { name: "Let bots play" }).click();
    await page.getByRole("alertdialog").getByRole("button", { name: "Download and play" }).click();
    await expect.poll(() => c.posts.find(([p]) => p.endsWith("/skip"))?.[0]).toBe("/api/career/c-20430-1/skip");
    expect(errors).toEqual([]);
  });

  test("Download it now starts the download, and the week shows how far it is", async ({ page }) => {
    const c = careerFakes({ ready: false });
    await open(page, { section: "career", handle: c.handle, answers: { "/api/setup/job": { id: "base1", state: "running", kind: "server", steps: [{ id: "cstrike/base-download", label: "Downloading the server from Valve", state: "running", detail: "312 of 1,100 MB" }], progress: 0.3 } } });
    await page.locator("[data-base-offer]").first().getByRole("button", { name: "Download it now" }).click();
    await expect.poll(() => c.posts.find(([p]) => p === "/api/servers/base/get")?.[1]).toEqual({ game: "cstrike" });
    await expect(page.locator("[data-base-offer]").first()).toContainText("Downloading Valve's server for Let bots play: 30%");
    await shot(page, "base-getting");
  });

  test("with Valve's server here, nothing is offered and Let bots play starts at once", async ({ page }) => {
    const c = careerFakes({ ready: true });
    await open(page, { section: "career", handle: c.handle });
    await page.locator(".wk-day.now").getByRole("button", { name: "Let bots play" }).click();
    await expect.poll(() => c.posts.find(([p]) => p.endsWith("/skip"))?.[0]).toBe("/api/career/c-20430-1/skip");
    await expect(page.locator("[data-base-offer]")).toHaveCount(0);
  });
});

// ---- finding 8: a setup the app was killed in the middle of -------------------------------

const UNFINISHED = { hl: "C:\\Games\\Half-Life", games: ["cstrike"], components: ["mode-zombie", "addon-parachute"], started: 1766200000 };

test("r62-7: the next start says setup didn't finish, and Finish setup runs the same setup again", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const { errors } = await open(page, {
    section: "play",
    posts,
    handle: (path, post) => (path === "/api/setup/install" && post ? { ok: true, job: "j2" } : undefined),
    answers: {
      "/api/setup/unfinished": { unfinished: UNFINISHED },
      "/api/setup/job": { state: "idle", steps: [], progress: 0 },
      // (Finish setup opens Setup, which asks for the AI features as the app answers them)
      "/api/features": features("laptop"),
      "/api/features/get": { ok: true },
      "/api/downloads": { items: [], percent: null, all_paused: false, wanted: [] },
    },
  });
  const banner = page.locator("[data-unfinished-setup]");
  await expect(banner).toContainText("Setup didn't finish last time.");
  await expect(banner).toContainText("while it was setting up Counter-Strike 1.6");
  await expect(banner.getByRole("button", { name: "Repair" })).toBeVisible();
  await shot(page, "unfinished");
  await banner.getByRole("button", { name: "Finish setup" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/setup/install")?.[1]).toEqual({ hl: UNFINISHED.hl, games: ["cstrike"], components: ["mode-zombie", "addon-parachute"] });
  await expect(banner).toHaveCount(0);
  expect(errors).toEqual([]);
});

for (const [name, answer] of [["failed", { error: "The app couldn't read this computer's parts." }], ["empty", {}]] as const) {
  test(`r62-7: with the AI features' answer ${name}, Finish setup still opens Setup and runs it`, async ({ page }) => {
    const posts: [string, Record<string, unknown>][] = [];
    const { errors } = await open(page, {
      section: "play",
      posts,
      handle: (path, post) => (path === "/api/setup/install" && post ? { ok: true, job: "j2" } : undefined),
      answers: { "/api/setup/unfinished": { unfinished: UNFINISHED }, "/api/setup/job": { state: "idle", steps: [], progress: 0 }, "/api/features": answer },
    });
    // (Setup asks for the features as it opens; the page used to fall over reading their parts)
    const asked = page.waitForResponse((r) => new URL(r.url()).pathname === "/api/features");
    await page.locator("[data-unfinished-setup]").getByRole("button", { name: "Finish setup" }).click();
    await expect.poll(() => posts.find(([p]) => p === "/api/setup/install")?.[1]).toEqual({ hl: UNFINISHED.hl, games: ["cstrike"], components: ["mode-zombie", "addon-parachute"] });
    await expect(page.locator("[data-unfinished-setup]")).toHaveCount(0);
    await asked;
    await expect(page.locator(".setup")).toBeVisible();
    await expect(page.getByRole("heading", { name: "This page didn't load" })).toHaveCount(0);
    expect(errors).toEqual([]);
  });
}

test("r62-7: Not now forgets it; with nothing unfinished nothing shows", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  await open(page, { section: "play", posts, answers: { "/api/setup/unfinished": { unfinished: UNFINISHED }, "/api/setup/job": { state: "idle", steps: [], progress: 0 } } });
  await page.locator("[data-unfinished-setup]").getByRole("button", { name: "Not now" }).click();
  await expect.poll(() => posts.some(([p]) => p === "/api/setup/unfinished/dismiss")).toBe(true);
  await expect(page.locator("[data-unfinished-setup]")).toHaveCount(0);
});

test("r62-7: nothing unfinished, no banner", async ({ page }) => {
  await open(page, { section: "play", answers: { "/api/setup/unfinished": { unfinished: null } } });
  await expect(page.locator(".shell")).toBeVisible();
  await expect(page.locator("[data-unfinished-setup]")).toHaveCount(0);
});

// ---- r63d: the game's own files 1.1.0's nav pack wrote over -----------------------------------

const VERIFY = "Steam's Verify integrity of game files will put back 7 of Counter-Strike: Condition Zero's own files.";
const REMOVED = { id: "j9", state: "done", kind: "uninstall", steps: [], progress: 1, notes: [VERIFY], notes_keys: ["setup.verifyPutsBack"], notes_args: [{ count: 7, game: "Counter-Strike: Condition Zero" }] };

function removing(posts: [string, Record<string, unknown>][], job: object) {
  let started = false;
  return {
    section: "settings",
    posts,
    handle: (path: string, post: boolean) => {
      if (path === "/api/setup/uninstall" && post) {
        started = true;
        return { ok: true, job: "j9" };
      }
      if (path === "/api/setup/job") return started ? job : { state: "idle", steps: [], progress: 0 };
      if (path === "/api/app/restart" && post) return { ok: true };
      return undefined;
    },
  };
}

test("r63d: Settings › Remove from the game says how many of the game's own files Steam's Verify puts back, before the app restarts", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const { errors } = await open(page, removing(posts, REMOVED));
  await page.getByRole("button", { name: "Setup", exact: true }).first().click();
  await page.getByRole("button", { name: /^Remove from Counter-Strike/ }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: /^Remove from Counter-Strike/ }).click();
  const note = page.getByRole("alertdialog");
  await expect(note).toContainText(VERIFY, { timeout: 10_000 });
  // (only something to read: OK, no Cancel; the restart waits for it)
  await expect(note.getByRole("button", { name: "Cancel" })).toHaveCount(0);
  expect(posts.some(([p]) => p === "/api/app/restart")).toBe(false);
  await shot(page, "verify-note");
  await note.getByRole("button", { name: "OK" }).click();
  await expect.poll(() => posts.some(([p]) => p === "/api/app/restart")).toBe(true);
  expect(errors).toEqual([]);
});

test("r63d: with nothing for Steam to put back, the app restarts with no note", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  await open(page, removing(posts, { ...REMOVED, notes: [], notes_keys: [], notes_args: [] }));
  await page.getByRole("button", { name: "Setup", exact: true }).first().click();
  await page.getByRole("button", { name: /^Remove from Counter-Strike/ }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: /^Remove from Counter-Strike/ }).click();
  await expect.poll(() => posts.some(([p]) => p === "/api/app/restart"), { timeout: 10_000 }).toBe(true);
  await expect(page.getByText("Verify integrity")).toHaveCount(0);
});
