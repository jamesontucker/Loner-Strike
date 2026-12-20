// UX audit C (2.0, ux-c.config.ts): P7 Publish's landing offers every kind it takes, each listing what you made of it.
// The whole app's page with every request faked (walk-fakes.ts, ux-c-maps-fakes.ts), at 1440 and 1024.
import { expect, test } from "@playwright/test";
import { fakeAll, openTool } from "./walk-fakes";
import { json, shot } from "./ux-c-maps-fakes";

test("P7: Publish asks what you're publishing with every kind, and lists what you made of each", async ({ page }) => {
  await fakeAll(page);
  await page.route("**/api/tools/skins/list", (r) => json(r, { game: "cstrike", skins: [{ id: "s1", name: "Desert AK", weapon: "ak47", created: 1, applied: false, textures: 1 }, { id: "s2", name: "Career gold", weapon: "awp", created: 1, applied: false, textures: 1, earned: { label: "Gold" } }] }));
  await page.route("**/api/practice/drills", (r) => json(r, { drills: [], kinds: [], tools: [] }));
  await page.addInitScript(() => localStorage.setItem("ls.tools.community.tab", "publish"));
  await openTool(page, "community", false);
  await page.getByRole("tab", { name: "Publish" }).or(page.getByRole("button", { name: "Publish", exact: true })).first().click();
  const kinds = page.getByRole("group", { name: "What to publish" });
  await expect(kinds.getByRole("button")).toHaveText(["Map", "Game mode", "Prefab", "Weapon", "Class", "Creature", "Skin", "Drill"]);
  await expect(page.getByTestId("cm-pub-plugins")).toContainText("Plugins");
  await kinds.getByRole("button", { name: "Weapon" }).click();
  await expect(page.getByTestId("cm-pub-weapon-list")).toContainText("Field rifle");
  await shot(page, "publish-kinds-weapon");
  await kinds.getByRole("button", { name: "Creature" }).click();
  await expect(page.getByTestId("cm-pub-creature-list")).toContainText("The Swamp Thing");
  await expect(page.getByTestId("cm-pub-creature-list")).not.toContainText("Zombie");
  await kinds.getByRole("button", { name: "Skin" }).click();
  await expect(page.getByTestId("cm-pub-skin-list")).toContainText("Desert AK");
  await expect(page.getByTestId("cm-pub-skin-list")).not.toContainText("Career gold");
  // a kind with nothing made yet says where to make one
  await kinds.getByRole("button", { name: "Drill" }).click();
  await expect(page.getByText("No drills of your own yet")).toBeVisible();
  await expect(page.getByRole("button", { name: "Build a drill" })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1)).toBe(true);
  await shot(page, "publish-kinds-drill");
  // picking one opens the same page its studio's Publish… does
  await kinds.getByRole("button", { name: "Weapon" }).click();
  await page.getByTestId("cm-pub-weapon-list").getByRole("button", { name: /Field rifle/ }).click();
  await expect(page.getByTestId("cm-pub-weapon-list")).toHaveCount(0);
});
