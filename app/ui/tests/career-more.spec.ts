// The Career additions (views/career/more/, mockups v6): the way in from each tab, only for the
// Living world features that are on, and each page opening inside its tab. Every request is faked.
import { expect, test } from "@playwright/test";
import { moreCareer, openMore } from "./more-fakes";

const LINKS: Record<string, string[]> = {
  clan: ["m-site", "m-gear", "m-cabinet"],
  league: ["m-forum", "m-rivals", "m-claim", "m-cup"],
  week: ["m-hltv"],
  team: ["m-life", "m-transfers", "m-make"],
};

test("a Full world shows every page's link, each opens inside its tab", async ({ page }) => {
  const c = moreCareer("more-full");
  const { errors } = await openMore(page, c, "clan");
  for (const [tab, pages] of Object.entries(LINKS)) {
    await page.locator(".career-tabs").getByRole("tab", { name: { clan: "Clan", league: "League", week: "Week", team: "Team", locker: "Locker room" }[tab]! }).click();
    for (const p of pages) await expect(page.locator(`[data-more-link="${p}"]`)).toBeVisible();
  }
  await page.locator(".career-tabs").getByRole("tab", { name: "League" }).click();
  await page.locator('[data-more-link="m-forum"]').click();
  await expect(page.locator(".career-tabs").getByRole("tab", { name: "League" })).toHaveAttribute("aria-selected", "true");
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "m-forum");
  expect(errors).toEqual([]);
});

test("a Focused world shows only the core pages", async ({ page }) => {
  const c = moreCareer("more-focused");
  await openMore(page, c, "clan");
  await expect(page.locator('[data-more-link="m-cabinet"]')).toBeVisible();
  await expect(page.locator('[data-more-link="m-site"]')).toHaveCount(0);
  await expect(page.locator('[data-more-link="m-gear"]')).toHaveCount(0);
});
