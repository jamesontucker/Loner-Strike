// ux-b-120 item 6 (P8): Get maps & more says where GameBanana's plugins go (they aren't in its
// catalog) and opens Mods at Your own plugins, your game's or the open server's.
import { expect, test } from "@playwright/test";
import { hostApp, openServer, openTab, shot } from "./hostux-fakes";

test("Library's Get maps & more: plugins go in Mods › Your own plugins, opened in view", async ({ page }) => {
  const { errors } = await hostApp(page, { section: "more" });
  const line = page.getByTestId("gb-plugins");
  await expect(line).toContainText("Plugins (.amxx or .sma files) aren't in this catalog.");
  await shot(page, "hostux-gb-plugins");
  await line.getByRole("button", { name: "Mods › Your own plugins ›" }).click();
  await expect(page.locator("#own-plugins")).toBeInViewport({ timeout: 8000 });
  await expect(page.locator("#own-plugins")).toContainText("Your own plugins");
  expect(errors).toEqual([]);
});

test("a server's Get maps & more: its own Mods tab, at Your own plugins", async ({ page }) => {
  const { errors } = await hostApp(page);
  await openServer(page, "Dust2 only");
  await openTab(page, "more");
  await page.getByTestId("gb-plugins").getByRole("button", { name: "this server's Mods › Your own plugins ›" }).click();
  await expect(page.locator(".server-nav [aria-current=page]")).toHaveText("Mods");
  await expect(page.locator("#own-plugins")).toBeInViewport({ timeout: 8000 });
  expect(errors).toEqual([]);
});

test("a server's Maps › Get maps (maps only) has no plugins line", async ({ page }) => {
  const { errors } = await hostApp(page);
  await openServer(page, "Dust2 only");
  await openTab(page, "maps");
  await page.locator(".content").getByRole("button", { name: "Get maps", exact: true }).first().click();
  await expect(page.getByText("Back to Maps")).toBeVisible();
  await expect(page.getByTestId("gb-plugins")).toHaveCount(0);
  expect(errors).toEqual([]);
});
