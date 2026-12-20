// WINBENCH-2.0-r62 (Windows bench, Loner-Strike 2.0 installer): the new-player findings the app's
// pages can show, with every request faked (Vite only):
//   npx playwright test tests/winbench-r62.spec.ts
// LS_SHOTS=<folder> also saves pictures.
import { expect, test, type Page } from "@playwright/test";
import { features, open } from "./app-fakes";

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
