// Review 4 fixes in the smaller creator tools (U-031, U-079, U-081, U-083, U-084), on tools-dev.html
// with every request faked (no Rust side):
//   npx playwright test -c tests/creator-tools.config.ts creator-tools-r4
// - the nav-only map pickers (Nav fixer, Callouts, Tactics) don't offer the nav chips; the Map
//   doctor's chip and badge say the same "No bot nav"; "Nav for another version" once, in words
//   the translation pass sees;
// - Tactics at the smallest window (820x600) still shows its plans and New plan…;
// - removing a Community spray asks first;
// - Creature Studio's count and name note read as finished.
// LS_SHOTS=<folder>: also saves pictures.
import { expect, test, type Page, type Route } from "@playwright/test";
import { fakeTactics, MAP } from "./tactics-fakes";

const shot = async (page: Page, name: string) => {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/${test.info().project.name}-${name}.png` });
};

/** tools-dev.html with /api answered by `own` first, else an empty answer. */
async function tools(page: Page, open: string, own: (path: string, route: Route) => unknown) {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route(/\/api\//, (r) => {
    const path = new URL(r.request().url()).pathname;
    const mine = own(path, r);
    return r.fulfill({ json: mine === undefined ? {} : mine });
  });
  await page.goto(`/tools-dev.html?open=${open}`);
  return errors;
}

// three maps: a nav that fits, a nav for another version of its map, no nav
const FACTS = {
  maps: [
    { name: "de_dust2", cat: "defuse", source: "stock", nav: { version: 5, places: 12, matchesMap: true } },
    { name: "de_rebuilt", cat: "defuse", source: "download", nav: { version: 5, places: 0, matchesMap: false } },
    { name: "fy_nonav", cat: "", source: "download", nav: null },
  ],
};
const maps = (path: string) => (path === "/api/tools/maps" ? FACTS : undefined);
const chips = (page: Page) => page.getByRole("group", { name: "Filters" });
const card = (page: Page, name: string) => page.locator(".tl-mb-card", { hasText: name });

for (const tool of ["navfix", "callouts", "tactics"]) {
  test(`${tool}: a nav-only map picker has no nav chips`, async ({ page }) => {
    const errors = await tools(page, tool, maps);
    await expect(card(page, "de_dust2")).toBeVisible({ timeout: 20_000 });
    await expect(chips(page).getByRole("button", { name: "Recently used" })).toBeVisible();
    await expect(chips(page).getByRole("button", { name: "Problems found" })).toBeVisible();
    await expect(chips(page).getByRole("button", { name: "Has bot nav" })).toHaveCount(0);
    await expect(chips(page).getByRole("button", { name: /^No (bot )?nav/ })).toHaveCount(0);
    // (only maps with a nav at all; the one made for another version says so once)
    await expect(card(page, "fy_nonav")).toHaveCount(0);
    await expect(card(page, "de_rebuilt").getByText("Nav for another version", { exact: true })).toHaveCount(1);
    await chips(page).getByRole("button", { name: "Problems found" }).click();
    await expect(card(page, "de_rebuilt")).toBeVisible();
    await expect(card(page, "de_dust2")).toHaveCount(0);
    await shot(page, `${tool}-picker`);
    expect(errors).toEqual([]);
  });
}

test("Map doctor: the No bot nav chip and badge say the same", async ({ page }) => {
  const errors = await tools(page, "doctor", maps);
  await expect(card(page, "fy_nonav")).toBeVisible({ timeout: 20_000 });
  await expect(chips(page).getByRole("button", { name: "Has bot nav" })).toBeVisible();
  await chips(page).getByRole("button", { name: "No bot nav", exact: true }).click();
  await expect(card(page, "fy_nonav").getByText("No bot nav", { exact: true })).toBeVisible();
  await expect(card(page, "de_dust2")).toHaveCount(0);
  await shot(page, "doctor-no-bot-nav");
  expect(errors).toEqual([]);
});

test("Tactics at 820x600: the plans and New plan… stay in reach", async ({ page }) => {
  await page.setViewportSize({ width: 820, height: 600 });
  await fakeTactics(page);
  await page.goto(`/tools-dev.html?open=tactics:${MAP}`);
  await expect(page.locator(".tc-floor canvas")).toBeVisible({ timeout: 30_000 });
  const plans = page.getByRole("navigation", { name: "Plans" });
  const make = plans.getByRole("button", { name: "New plan…" });
  await make.scrollIntoViewIfNeeded();
  await expect(make).toBeVisible();
  const box = (await plans.boundingBox())!;
  expect(box.height, "the plans row isn't a sliver").toBeGreaterThan(40);
  expect((await make.boundingBox())!.height, "New plan… shows whole").toBeGreaterThan(24);
  const first = plans.locator(".tc-plan").first();
  await expect(first).toBeVisible();
  // a plan picked from the row opens
  const second = plans.locator(".tc-plan").nth(1);
  await second.click();
  await expect(second).toHaveAttribute("aria-pressed", "true");
  // the map and the open plan's form are there too, further down the page
  await expect(page.locator(".tc-floor canvas")).toBeVisible();
  await page.locator(".tc-form").scrollIntoViewIfNeeded();
  await expect(page.locator(".tc-form")).toBeVisible();
  await page.evaluate(() => document.querySelectorAll("*").forEach((e) => e.scrollTop && (e.scrollTop = 0)));
  await shot(page, "tactics-820");
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(wide, "no page wider than the window").toBeLessThanOrEqual(1);
});

test("Spray maker: removing a Community spray asks first", async ({ page }) => {
  const uninstalls: unknown[] = [];
  const errors = await tools(page, "spray", (path, r) => {
    if (path === "/api/tools/spray") return { games: [{ game: "cstrike", label: "Counter-Strike 1.6", current: null, readOnly: false, canRestore: false }], picked: null };
    if (path === "/api/tools/spray/designs") return { designs: [] };
    if (path === "/api/tools/community/library") return { items: [{ key: "spray-77", kind: "spray", name: "Skull tag", author: "tagger", url: "https://example.com/77", mode: "", update: null, pulled: false }] };
    if (path === "/api/tools/community/uninstall") return (uninstalls.push(r.request().postDataJSON()), { ok: true });
    return undefined;
  });
  const row = page.locator(".cm-hook-rows li", { hasText: "Skull tag" });
  await expect(row).toBeVisible({ timeout: 20_000 });
  await row.getByRole("button", { name: "Remove", exact: true }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("Remove Skull tag? Removing it puts back the spray you had before it.");
  await shot(page, "spray-remove-ask");
  await ask.getByRole("button", { name: "Cancel" }).click();
  await expect(ask).toHaveCount(0);
  await page.waitForTimeout(300);
  expect(uninstalls, "nothing removed on Cancel").toEqual([]);
  await row.getByRole("button", { name: "Remove", exact: true }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Remove" }).click();
  await expect.poll(() => uninstalls).toEqual([{ key: "spray-77" }]);
  expect(errors).toEqual([]);
});

const CREATURE = {
  name: "tank", base: "brute", display: "Tank", category: "infected", hp: 900, speed: 200, walk_speed: 80, aggression: 1, detect_radius: 1200, detect_fov: 160, hearing: 1,
  attack: "melee", damage: 30, attack_range: 64, attack_rate: 1, attack_delay: 0.4, spread: 3, flee_hp: 0, behaviour: "wander", radius: 400, target: "nearest", hates: "all",
  respawn: 0, corpse_time: 8, moves: true, friendly: false, flee_home: true, frags: 1, money: 0, model: "models/zombie.mdl", skin: 0, body: 0, scale: 1,
  hull_min: [-16, -16, 0], hull_max: [16, 16, 72], glow: [0, 0, 0], fallback_glow: [40, 140, 20], blood: "red", anim: ["", "", "", "", "", ""], snd: ["", "", "", "", "", "", ""],
  enrage_below: 0, enrage_speed: 1.35, enrage_damage: 1.3, enrage_anim: 1.25, tier2_skin: -1, tier2_body: -1, tier2_hp: 1, tier3_skin: -1, tier3_body: -1, tier3_hp: 1,
  builtin: false, inFile: true, set: [], skipped: false, summary: "",
};

test("Creature Studio: the type count and the shown name's note read as finished", async ({ page }) => {
  const errors = await tools(page, "creatures", (path) =>
    path === "/api/tools/creatures"
      ? { game: "Counter-Strike 1.6", file: "creatures.ini", exists: true, installed: [], problems: [], templates: [], placed: [], types: [CREATURE], limits: { ranges: [], categories: ["infected"], behaviours: ["idle", "wander", "patrol", "guard", "chase", "flee"], attacks: ["none", "melee", "ranged"], targets: ["nearest"], maxTypes: 64, maxDisplay: 47, maxName: 31 } }
      : undefined,
  );
  await expect(page.getByRole("listbox", { name: "Creature types" })).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".cs-list .cs-note").first()).toContainText("1 type (up to 64)");
  await expect(page.getByText(/of 64 types/)).toHaveCount(0);
  await page.getByRole("listbox", { name: "Creature types" }).getByRole("option").first().click();
  await expect(page.getByText("Shown in the Studio and in modes. The game itself doesn't show creature names.")).toBeVisible();
  await expect(page.getByText(/print it yet/)).toHaveCount(0);
  await shot(page, "creatures-wording");
  expect(errors).toEqual([]);
});
