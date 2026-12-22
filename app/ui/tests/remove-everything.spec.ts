// Remove everything (linuxfix2-120): what may be the player's is left in the game and named, and the
// app waits for Quit so the list can be read; a game's Remove names it too. The owner's rule: only
// what Loner-Strike put in the game goes (setup/record.rs maybe_yours, app_api clear_game_leftovers).
//   npx playwright test -c tests/bots.config.ts remove-everything
import { expect, test, type Page } from "@playwright/test";
import { app } from "./ux-a-fakes";

test.beforeEach(() => test.setTimeout(60_000));

const LEFT = "Left in place, may be yours: cstrike/maps/fy_snow.res, cstrike/../cstrike_downloads/maps/de_dl.res";
/** a removal job that's done at once, with the note a game's removal adds */
const job = () => {
  let n = 0;
  return () => (n++ < 1 ? { state: "running", steps: [], progress: 0.5 } : { state: "done", steps: [], progress: 1, notes: [LEFT], notes_keys: ["setup.leftInPlaceMaybeYours"], notes_args: [{ files: "cstrike/maps/fy_snow.res, cstrike/../cstrike_downloads/maps/de_dl.res", more: "" }] });
};

async function openSetup(page: Page) {
  await page.evaluate(() => import("/src/hubs.ts").then((m) => m.openSettingsPart("setup", null)));
  await expect(page.getByRole("button", { name: "Remove everything" })).toBeVisible();
}

test("Remove everything: what may be yours stays, named, and the app waits for Quit", async ({ page }) => {
  const { posts, errors } = await app(page, "settings", {
    own: {
      "/api/setup/job": job(),
      "/api/app/remove-everything": (post: boolean) => (post ? { ok: true, servers: [], failed: [], left_in_place: "Left in place, may be yours: cstrike/addons/amxmodx/data/vault/gm_people.vault" } : undefined),
    },
  });
  await openSetup(page);
  await page.getByRole("button", { name: "Remove everything" }).click();
  await page.getByRole("checkbox", { name: "I understand this can't be undone" }).check();
  await page.locator(".sheet-body").getByRole("button", { name: "Remove everything" }).click();
  const kept = page.getByTestId("nuke-kept");
  // (the app keeps "Loner-Strike" on one line with a word joiner)
  await expect(kept).toContainText(/Everything of Loner-\u2060?Strike's is removed\./, { timeout: 20_000 });
  await expect(kept).toContainText("cstrike/maps/fy_snow.res");
  // (both games' removals said the same here: said once)
  expect((await kept.textContent())!.split("fy_snow.res").length - 1).toBe(1);
  await expect(kept).toContainText("cstrike/addons/amxmodx/data/vault/gm_people.vault");
  await expect(page.getByRole("button", { name: /Quit Loner-\u2060?Strike/ })).toBeVisible();
  expect(posts.some(([p]) => p === "/api/app/remove-everything/quit")).toBe(false);
  await page.getByRole("button", { name: /Quit Loner-\u2060?Strike/ }).click();
  await expect.poll(() => posts.some(([p]) => p === "/api/app/remove-everything/quit")).toBe(true);
  expect(errors).toEqual([]);
});
