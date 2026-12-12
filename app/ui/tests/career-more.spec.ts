// The Career additions (views/career/more/): the way in is the Career menu (careerux: each page
// is a sub-item of its menu item, only for the Living world features that are on), and each page
// opens under its menu item. Every request is faked.
import { expect, test } from "@playwright/test";
import { careerTab } from "./app-fakes";
import { moreCareer, openMore } from "./more-fakes";

const SUBS: Record<string, string[]> = {
  Clan: ["Crest & tag", "Gear", "Trophies", "Scrapbook"],
  League: ["This season", "Rivals"],
  Browser: ["Our clan site", "League forums", "fragwire.net", "HLTV"],
  Team: ["Roster", "Your role", "Recruit", "Transfers", "Real life", "Friends"],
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
  await careerTab(page, "Browser");
  await expect(subs(page).filter({ hasText: "Our clan site" })).toBeVisible();
  await expect(subs(page).filter({ hasText: "League forums" })).toBeVisible();
  await expect(subs(page).filter({ hasText: "HLTV" })).toHaveCount(0);
  await expect(subs(page).filter({ hasText: "fragwire.net" })).toHaveCount(0);
});
