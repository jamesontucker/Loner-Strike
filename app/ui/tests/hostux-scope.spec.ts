// ux-b-120 item 4 (P5): a page says whose settings it changes. Play's pages and Library's content
// pages name your game ("Each server has its own"), a server's Game and Library pages say they're
// its own, and GameBanana's Install names where it installs.
import { expect, test } from "@playwright/test";
import { goTo, hostApp, openServer, openTab, shot } from "./hostux-fakes";

const DETAIL = { id: 2, name: "surf_mesa", author: "slidy", type: "Surf", images: [], audio: null, text: "A long, smooth surf map.", installed: false, url: "https://gamebanana.com/mods/2", files: [{ id: 11, file: "surf_mesa.zip", size: 4.2e6, supported: true, replaces: [], conflicts: [], listed: true, virus: false }] };
const SCOPE = "Your game's. Each server has its own, on its page under Host.";

test("Library's content pages and Play's pages name your game and say each server has its own", async ({ page }) => {
  const { errors } = await hostApp(page, { section: "sounds" });
  await expect(page.getByTestId("where-scope")).toHaveText(` · ${SCOPE}`);
  await expect(page.locator(".where")).toContainText("Your game");
  await shot(page, "hostux-scope-library-sounds");
  for (const s of ["maps", "mods", "more", "match", "extras"]) {
    await goTo(page, s);
    await expect(page.getByTestId("where-scope"), s).toBeVisible();
  }
  // (not Career, Create or Community: they aren't about your game)
  await goTo(page, "career");
  await expect(page.getByTestId("where-scope")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("a server's Game and Library pages are its own; its Overview doesn't say so", async ({ page }) => {
  const { errors } = await hostApp(page);
  await openServer(page, "Dust2 only");
  await openTab(page, "maps");
  await expect(page.getByTestId("server-scope")).toHaveText(" · Dust2 only's own. Your game's are in Library.");
  await shot(page, "hostux-scope-server-maps");
  await openTab(page, "match");
  await expect(page.getByTestId("server-scope")).toHaveText(" · Dust2 only's own. Your game's are in Play.");
  await openTab(page, "overview");
  await expect(page.getByTestId("server-scope")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("GameBanana's Install names where it goes: your game, or the server", async ({ page }) => {
  const { errors } = await hostApp(page, { section: "more", over: (p) => (p.startsWith("/api/gb/mod/") ? DETAIL : undefined) });
  await page.locator(".content").getByText("surf_mesa").first().click();
  await expect(page.locator(".sheet").getByRole("button", { name: "Install in your game" })).toBeVisible();
  await shot(page, "hostux-gb-install-game");
  // (closed with its own button: an Escape pressed while the sheet was still opening could miss it
  // under load, leaving it over the sidebar; the merged install-4 run timed out there at 1024)
  await page.locator(".sheet").getByRole("button", { name: "Close", exact: true }).click();
  await expect(page.locator(".sheet")).toHaveCount(0);
  await openServer(page, "Dust2 only");
  await openTab(page, "more");
  await expect(page.locator(".server-nav [aria-current=page]")).toHaveText("Get maps & more");
  await page.locator(".content").getByText("surf_mesa").first().click();
  await expect(page.locator(".sheet").getByRole("button", { name: "Install on Dust2 only" })).toBeVisible();
  await shot(page, "hostux-gb-install-server");
  expect(errors).toEqual([]);
});
