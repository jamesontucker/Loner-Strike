// R-025: Weapon Studio keeps its selection inside the list. New weapon (selected at the end)
// then Undo changes shrinks the list; typing in the form after that edits the weapon now shown
// instead of crashing the page. The studio's requests are faked (studio-fakes.ts):
//   npx playwright test -c tests/bots.config.ts weapons-undo-select
import { expect, test } from "@playwright/test";
import { fakeModels } from "./range-models";
import { fakeStudios } from "./studio-fakes";

test.beforeEach(async ({ page }) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
});

test("after New weapon and Undo changes, the form edits the weapon shown", async ({ page }) => {
  test.setTimeout(60_000);
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await fakeStudios(page);
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=weapons");
  const add = page.getByRole("button", { name: /^New weapon…/ });
  await expect(add).toBeVisible({ timeout: 30_000 });
  await add.click();
  await page.locator('[data-starter="rocket_launcher"]').click();
  await page.locator('[data-section="look"]').getByRole("textbox").fill("Brand new");
  await expect(page.getByRole("option", { name: /Brand new/ })).toBeVisible();
  await page.getByRole("button", { name: "Undo changes" }).click();
  await expect(page.getByRole("option", { name: /Brand new/ })).toHaveCount(0);
  // the last weapon of the list is the one shown and selected; typing edits it
  await expect(page.locator('button.cs-item[data-i="4"]')).toHaveAttribute("aria-selected", "true");
  await page.getByRole("region", { name: "Traits" }).getByRole("textbox", { name: "Name" }).fill("Medkit two");
  await expect(page.getByRole("option", { name: /Medkit two/ })).toBeVisible();
  expect(errors).toEqual([]);
});
