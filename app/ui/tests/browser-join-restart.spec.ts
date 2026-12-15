// R-021: Join in Find servers never closes a game started outside Steam without asking. The app
// answers need_restart_game; the page asks, and only "Restart and join" sends restart: true.
// The app's own page with every request faked (app-fakes.ts):
//   npx playwright test -c tests/bots.config.ts browser-join-restart
import { expect, test, type Page } from "@playwright/test";
import { open } from "./app-fakes";

const ROW = { address: "203.0.113.7:27015", info: { name: "Surf EU", map: "surf_ski_2", game: "cstrike", players: 5, bots: 0, max_players: 24, password: false, secure: true }, ping: 38, answered: true };

async function browser(page: Page) {
  const posts: [string, Record<string, unknown>][] = [];
  await page.addInitScript(() => localStorage.setItem("ls.navMoved", "done"));
  await open(page, {
    section: "play",
    posts,
    handle: (path, post, body) => {
      if (path === "/api/browser/list") return { servers: [ROW], favorites: [] };
      if (path === "/api/browser/server") return { info: ROW.info, players: [], rules: {} };
      if (path === "/api/browser/connect" && post) return (body as { restart?: boolean }).restart ? { ok: true } : { ok: true, need_restart_game: true };
      return undefined;
    },
  });
  await page.locator("aside").getByRole("button", { name: "Find servers" }).click();
  const row = page.locator(".browser-row", { hasText: "Surf EU" });
  await expect(row).toBeVisible();
  return { posts, row, connects: () => posts.filter(([p]) => p === "/api/browser/connect").map(([, b]) => b.restart) };
}

test("a game open outside Steam: Join asks first, Cancel closes nothing", async ({ page }) => {
  const { row, connects } = await browser(page);
  await row.dblclick();
  const dialog = page.getByRole("alertdialog").filter({ hasText: "wasn't started by Steam" });
  await expect(dialog).toContainText("Surf EU");
  await expect(dialog).toContainText("Anything unsaved in the game is lost");
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(dialog).toBeHidden();
  expect(connects()).toEqual([false]);
});

test("a game open outside Steam: Restart and join sends restart only then", async ({ page }) => {
  const { row, connects } = await browser(page);
  await row.dblclick();
  await page.getByRole("button", { name: "Restart and join" }).click();
  await expect(page.getByText("Joining Surf EU")).toBeVisible();
  expect(connects()).toEqual([false, true]);
});
