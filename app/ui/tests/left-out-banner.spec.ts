// The studios' "left out" banner (LeftOut.tsx): it says which game it was (mode, map, time) and that
// it was the person's classes or weapons, not something the studio checked on a map; it has no
// button to open the studio it's already in; Dismiss hides it for that game only (a later game's
// list shows again); and a list emptied since (servercontent.rs drops what changed after the game)
// takes it away without a reload. The studios' requests are faked (studio-fakes.ts):
//   npx playwright test -c tests/left-out.config.ts
import { expect, test, type Page } from "@playwright/test";
import { fakeModels } from "./range-models";
import { fakeStudios } from "./studio-fakes";

const SHOTS = process.env.LS_SHOTS || "../test-results/left-out";
const now = Math.floor(Date.now() / 1000);
const status = (time: number, left = true) => ({
  items: [],
  slots: {
    map: "ze_dustwood_lb", mode: "ze", models: 201, sounds: 355, generic: 7, time,
    left_out: left
      ? [
          { for: "class My Scout (my_scout)", kind: "model", file: "models/player/barney/barney.mdl", why: "broken", map_models: 13 },
          { for: "weapon Plasma Rifle (plasma_rifle)", kind: "model", file: "models/ls/weapons/plasma_rifle/v_plasma.mdl", why: "broken", map_models: 13 },
        ]
      : [],
  },
});

async function open(page: Page, tool: "classes" | "weapons", content: { current: unknown }) {
  await fakeStudios(page);
  await fakeModels(page);
  await page.route("**/api/servercontent", (r) => r.fulfill({ json: content.current }));
  await page.goto(`/tools-dev.html?open=${tool}`);
}
// (WebKit reports a fetch that page.reload() cut off as "Fetch API cannot load … due to access
//  control checks", a page error; Chromium doesn't. Those are the reload's, not the page's)
const aborted = (m: string) => / due to access control checks\.?$/.test(m);
const banner = (page: Page) => page.locator("section.left-out");
/** A reload once the page's own files are in: one that cuts off a page file still on its way makes
 *  WebKit report "Importing a module script failed." for the page it left (play-hub.spec.ts too);
 *  the app loads its pages from inside itself, and lazyPage reloads once if one is ever missing. */
async function settledReload(page: Page) {
  await page.waitForLoadState("networkidle");
  await page.reload();
}
const clock = (t: number) => new Intl.DateTimeFormat("en-US", { hour: "numeric", minute: "2-digit" }).format(t * 1000);

test("Class Studio: which game, the classes' file, no button to the studio it's in", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => aborted(e.message) || errors.push(e.message));
  const content = { current: status(now - 60) as unknown };
  await open(page, "classes", content);
  await expect(banner(page)).toBeVisible({ timeout: 30_000 });
  await expect(banner(page).locator("#left-out-title")).toHaveText(`Your last game (Zombie Escape on ze_dustwood_lb, ${clock(now - 60)}) couldn't load 1 file from your classes`);
  await expect(banner(page)).toContainText("Class: My Scout");
  await expect(banner(page)).not.toContainText("Plasma");
  await expect(banner(page).getByRole("button", { name: "Open Class Studio" })).toHaveCount(0);
  await banner(page).screenshot({ path: `${SHOTS}/classes-${test.info().project.name}.png` });
  // Dismiss: gone, and still gone after a reload
  await banner(page).getByRole("button", { name: "Dismiss" }).click();
  await expect(banner(page)).toHaveCount(0);
  await settledReload(page);
  // (the studio back: "+ New class" beside the list, or "+ New" in the header where the window is too narrow for the list)
  await expect(page.getByRole("button", { name: /^\+ New( class)?$/ }).first()).toBeVisible({ timeout: 30_000 });
  await expect(banner(page)).toHaveCount(0);
  // a later game that leaves something out shows again
  content.current = status(now);
  await settledReload(page);
  await expect(banner(page)).toBeVisible({ timeout: 30_000 });
  expect(errors).toEqual([]);
});

test("Weapon Studio: its weapons only, and the banner goes once the list is empty", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => aborted(e.message) || errors.push(e.message));
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
  const content = { current: status(now - 3 * 86400) as unknown };
  await open(page, "weapons", content);
  await expect(banner(page)).toBeVisible({ timeout: 30_000 });
  // (a game on another day says the day)
  await expect(banner(page).locator("#left-out-title")).toContainText(/^Your last game \(Zombie Escape on ze_dustwood_lb, [A-Z][a-z]{2} \d{1,2}, \d{1,2}:\d{2} [AP]M\) couldn't load 1 file from your weapons$/);
  await expect(banner(page)).toContainText("Weapon: Plasma Rifle");
  await expect(banner(page)).not.toContainText("My Scout");
  await expect(banner(page).getByRole("button", { name: "Open Weapon Studio" })).toHaveCount(0);
  await banner(page).screenshot({ path: `${SHOTS}/weapons-${test.info().project.name}.png` });
  // fixed (the app drops what changed after that game): the banner goes on its own
  content.current = status(now - 3 * 86400, false);
  await expect(banner(page)).toHaveCount(0, { timeout: 25_000 });
  expect(errors).toEqual([]);
});
