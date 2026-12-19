// The Career additions (views/career/more/): the way in is the Career menu (careerux: each page
// is a sub-item of its menu item, only for the Living world features that are on), and each page
// opens under its menu item. Every request is faked.
import { expect, test } from "@playwright/test";
import { careerTab } from "./app-fakes";
import { moreCareer, openMore } from "./more-fakes";

const SUBS: Record<string, string[]> = {
  Clan: ["Fund", "Gear", "Crest & tag", "Trophies", "Scoreboards"],
  League: ["This season", "Rivals"],
  Web: ["Our site", "Forums", "fragwire.net", "HLTV"],
  Team: ["Roster", "Recruit", "Transfers", "Away", "Friends & co-op"],
};
const subs = (page: import("@playwright/test").Page) => page.locator(".career-menu-subs .career-menu-sub");

test("a Full world lists every page under its menu item, each opens under it", async ({ page }) => {
  const c = moreCareer("more-full");
  const { errors } = await openMore(page, c, "clan");
  for (const [item, names] of Object.entries(SUBS)) {
    await careerTab(page, item);
    for (const n of names) await expect(subs(page).filter({ hasText: n }).first()).toBeVisible();
  }
  await careerTab(page, "League");
  await subs(page).filter({ hasText: "Rivals" }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "m-rivals");
  await expect(page.locator(".career-menu .career-menu-item[data-open]")).toContainText("League");
  expect(errors).toEqual([]);
});

test("a Focused world keeps the clan site and forums, not the extras", async ({ page }) => {
  const c = moreCareer("more-focused");
  await openMore(page, c, "clan");
  await expect(subs(page).filter({ hasText: "Trophies" })).toBeVisible();
  await expect(subs(page).filter({ hasText: "Gear" })).toHaveCount(0);
  await careerTab(page, "Web");
  await expect(subs(page).filter({ hasText: "Our site" })).toBeVisible();
  await expect(subs(page).filter({ hasText: "Forums" })).toBeVisible();
  await expect(subs(page).filter({ hasText: "HLTV" })).toHaveCount(0);
  await expect(subs(page).filter({ hasText: "fragwire.net" })).toHaveCount(0);
});
