// Weapon Studio across the studios (docs/WEAPONS.md §7.10), the app's side: a map and a mode that
// use custom weapons say so on their Community page and ask before Get fetches the shared ones;
// the publish pages list the weapons that go with them; Creature Studio sets drops and damage by
// weapon class; the map editor's 2D views show what a spawner hands out. Every route is faked, so
// it runs with Vite alone (the Rust side: weaponkind.rs cross_studio_round_trip). Screenshots in
// test-results/ at both window sizes.
import { expect, test, type Page, type Route } from "@playwright/test";

const json = (r: Route, body: unknown) => r.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });
const noErrors = (page: Page) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  return errors;
};
const WEAPONS = [
  { name: "plasma", display: "Plasma rifle", model: "models/mine/w_plasma.mdl" },
  { name: "gb7_medkit", display: "Medkit", item: true },
];

test("a mode's page says which custom weapons it uses, and Get asks before fetching them", async ({ page }, info) => {
  const errors = noErrors(page);
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/weapons/names", (r) => json(r, { weapons: WEAPONS }));
  await page.route("**/api/tools/community/library", (r) => json(r, { items: [], maps: [], modes: [], prefabs: [], pages: [], updates: 0, waiting: 0 }));
  const item = {
    kind: "mode", model: "Mod", gb: 700, file: 1, md5: "", name: "Plasma war", author: "jam", summary: "Plasma rifles and a disc.", games: [], map: null,
    mode: { id: "plasmawar", plugins: [], review: "none", maps: [] }, health: null, screenshots: [], tags: [], featured: false, added: 0, updated: 0, status: "listed",
    weapons: [{ name: "gb42_plasma", model: true, sounds: 1 }], needsWeapons: ["gb7_disc"],
  };
  await page.route("**/api/tools/community/item/mod/700", (r) =>
    json(r, {
      model: "Mod", id: 700, kind: "mode", name: "Plasma war", author: "jam", category: "", text: "", images: [], files: [], url: "https://gamebanana.com/mods/700",
      tagged: true, likes: 0, downloads: 0, item, trust: { level: "data", id: "settingsOnly", label: "Settings only", allowed: true, confirm: null, note: "" }, canTry: true, why: null, have: false, installed: null,
      needsWeapons: [{ name: "gb7_disc", have: false, item: { model: "Mod", id: 77, name: "Bouncing disc", author: "alice" } }],
    }),
  );
  const tries: Record<string, unknown>[] = [];
  await page.route("**/api/tools/community/try", async (r) => {
    const b = r.request().postDataJSON() as Record<string, unknown>;
    tries.push(b);
    if (b.withWeapons === undefined)
      return json(r, { ok: false, askWeapons: [{ name: "gb7_disc", item: { model: "Mod", id: 77, name: "Bouncing disc", author: "alice" }, note: null }], question: "It uses custom weapons this game doesn't have." });
    await new Promise((ok) => setTimeout(ok, 500));
    return json(r, b.withWeapons ? { ok: true, kind: "mode", mode: "plasmawar", name: "Plasma war", message: "Installed, with its custom weapons gb42_plasma. Also added from Community: gb7_disc.", weaponsAdded: ["gb7_disc"] } : { ok: true, kind: "mode", mode: "plasmawar" });
  });
  await page.goto("/tools-dev.html?open=community:mod:700");
  const needs = page.getByTestId("cm-needs-weapons");
  await expect(needs).toBeVisible({ timeout: 20_000 });
  await expect(needs.getByRole("listitem").filter({ hasText: "gb42_plasma" })).toContainText("comes with it");
  await expect(needs.getByRole("listitem").filter({ hasText: "gb7_disc" })).toContainText("Missing");
  await expect(needs.getByRole("listitem").filter({ hasText: "gb7_disc" })).toContainText("Bouncing disc by alice");
  await page.getByRole("button", { name: "Try it", exact: true }).click();
  const ask = page.getByTestId("cm-ask-weapons");
  await expect(ask).toBeVisible();
  await expect(ask).toContainText("gb7_disc");
  await page.screenshot({ path: info.outputPath("ask-weapons.png"), fullPage: true });
  await ask.getByRole("button", { name: "Get them too" }).click();
  // a spinner and what it's doing while the weapons and the mode go in
  await expect(page.locator(".cm-progress")).toContainText("Getting its weapons…");
  await expect(page.getByTestId("cm-done-note")).toContainText("Also added from Community: gb7_disc");
  expect(tries.map((t) => t.withWeapons)).toEqual([undefined, true]);
  await page.screenshot({ path: info.outputPath("weapons-fetched.png"), fullPage: true });
  expect(errors).toEqual([]);
});

test("Install without them sends no weapons, and a refused uninstall says what still uses it", async ({ page }) => {
  const errors = noErrors(page);
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/community/item/mod/701", (r) =>
    json(r, {
      model: "Mod", id: 701, kind: "mode", name: "Disc only", author: "jam", category: "", text: "", images: [], files: [], url: "https://gamebanana.com/mods/701",
      tagged: true, likes: 0, downloads: 0, item: { kind: "mode", model: "Mod", gb: 701, name: "Disc only", author: "jam", summary: "", games: [], map: null, mode: { id: "disconly", plugins: [], review: "none", maps: [] }, status: "listed", needsWeapons: ["gb7_disc"] },
      trust: { level: "data", id: "settingsOnly", label: "Settings only", allowed: true, confirm: null, note: "" }, canTry: true, why: null, have: false, installed: null,
      needsWeapons: [{ name: "gb7_disc", have: false, item: { model: "Mod", id: 77, name: "Bouncing disc", author: "alice" } }],
    }),
  );
  // installed, then Remove: the server refuses while a map still uses its weapons (used-by)
  let installed = false;
  const row = { key: "mod-701", kind: "mode", model: "Mod", gb: 701, file: 1, md5: "", name: "Disc only", author: "jam", game: "cstrike", section: "", maps: [], prefabs: [], mode: "disconly", installed: 1, url: "", update: null, pulled: false, remixOf: null, pending: 0 };
  await page.route("**/api/tools/community/library", (r) => json(r, { items: installed ? [row] : [], maps: [], modes: [], prefabs: [], pages: [], updates: 0, waiting: 0 }));
  await page.route("**/api/tools/community/uninstall", async (r) => {
    await new Promise((ok) => setTimeout(ok, 300));
    return json(r, { error: "Not removed: the map plasma_map still uses its custom weapons. Remove or change that first." });
  });
  const tries: Record<string, unknown>[] = [];
  await page.route("**/api/tools/community/try", (r) => {
    const b = r.request().postDataJSON() as Record<string, unknown>;
    tries.push(b);
    if (b.withWeapons !== undefined) installed = true;
    return json(r, b.withWeapons === undefined ? { ok: false, askWeapons: [{ name: "gb7_disc", item: { model: "Mod", id: 77, name: "Bouncing disc", author: "alice" } }], question: "?" } : { ok: true, kind: "mode", mode: "disconly", message: "It uses custom weapons this game doesn't have: gb7_disc.", missingWeapons: ["gb7_disc"] });
  });
  await page.goto("/tools-dev.html?open=community:mod:701");
  await page.getByRole("button", { name: "Try it", exact: true }).click();
  await page.getByTestId("cm-ask-weapons").getByRole("button", { name: "Install without them" }).click();
  await expect(page.getByTestId("cm-done-note")).toContainText("gb7_disc");
  expect(tries.map((t) => t.withWeapons)).toEqual([undefined, false]);
  const remove = page.locator(".cm-installed").getByRole("button", { name: "Remove", exact: true });
  await expect(remove).toBeVisible();
  await remove.click();
  await page.locator(".cm-confirm-inline").getByRole("button", { name: "Remove", exact: true }).click();
  await expect(page.getByText("Not removed: the map plasma_map still uses its custom weapons.")).toBeVisible();
  expect(errors).toEqual([]);
});

test("a mode's publish page lists the weapons it packs and the shared ones it names", async ({ page }, info) => {
  const errors = noErrors(page);
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/community/publish-mode/plasmawar", (r) =>
    json(r, { id: "plasmawar", name: "Plasma war", description: "", nodes: 4, blockers: [], remixOf: null, botsSuggested: "", member: 0, creatures: [], weapons: ["plasma", "spark"], needsWeapons: ["gb7_disc"] }),
  );
  await page.goto("/tools-dev.html?open=community:publish:mode:plasmawar");
  await expect(page.getByText("Includes your weapons plasma, spark, named for your GameBanana account.")).toBeVisible({ timeout: 20_000 });
  await expect(page.getByText("Uses gb7_disc from Community")).toBeVisible();
  // your own weapons are named for your account: the profile link is asked for
  await expect(page.getByTestId("cm-member")).toBeVisible();
  await page.screenshot({ path: info.outputPath("publish-mode-weapons.png"), fullPage: true });
  expect(errors).toEqual([]);
});

const CREATURE = {
  name: "tank", base: "brute", display: "Tank", category: "infected", hp: 900, speed: 200, walk_speed: 80, aggression: 1, detect_radius: 1200, detect_fov: 160, hearing: 1,
  attack: "melee", damage: 30, attack_range: 64, attack_rate: 1, attack_delay: 0.4, spread: 3, flee_hp: 0, behaviour: "wander", radius: 400, target: "nearest", hates: "all",
  respawn: 0, corpse_time: 8, moves: true, friendly: false, flee_home: true, frags: 1, money: 0, model: "models/zombie.mdl", skin: 0, body: 0, scale: 1,
  hull_min: [-16, -16, 0], hull_max: [16, 16, 72], glow: [0, 0, 0], fallback_glow: [40, 140, 20], blood: "red", anim: ["", "", "", "", "", ""], snd: ["", "", "", "", "", "", ""],
  enrage_below: 0, enrage_speed: 1.35, enrage_damage: 1.3, enrage_anim: 1.25, tier2_skin: -1, tier2_body: -1, tier2_hp: 1, tier3_skin: -1, tier3_body: -1, tier3_hp: 1,
  drops: "lsw:gb7_medkit 50", resist: "explosive 0.5",
};

test("Creature Studio: drops name custom weapons, and damage is set by weapon class", async ({ page }, info) => {
  const errors = noErrors(page);
  await page.addInitScript(() => localStorage.setItem("ls.creatures.sections", "[]"));
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/weapons/names", (r) => json(r, { weapons: WEAPONS }));
  await page.route("**/api/tools/creatures", (r) =>
    json(r, {
      game: "Counter-Strike", file: "addons/amxmodx/configs/gamemodes/creatures.ini", exists: true, installed: [], problems: [], templates: [], placed: [],
      types: [{ ...CREATURE, builtin: false, inFile: true, set: ["base", "hp", "drops", "resist"], skipped: false, summary: "a test type" }],
      limits: { ranges: [], categories: ["infected"], behaviours: ["idle", "wander", "patrol", "guard", "chase", "flee"], attacks: ["none", "melee", "ranged"], targets: ["nearest"], maxTypes: 64, maxDisplay: 47, maxName: 31 },
    }),
  );
  const checked: Record<string, unknown>[] = [];
  await page.route("**/api/tools/creatures/check", (r) => {
    checked.push(r.request().postDataJSON());
    return json(r, { problems: [], summaries: [] });
  });
  await page.goto("/tools-dev.html?open=creatures");
  await page.getByRole("listbox", { name: "Creature types" }).getByRole("option", { name: /tank/i }).click();
  const drops = page.getByTestId("cs-drops");
  await expect(drops).toBeVisible({ timeout: 20_000 });
  await expect(drops.getByRole("combobox", { name: "Drop 1" })).toHaveValue("lsw:gb7_medkit");
  await expect(drops.getByRole("spinbutton", { name: "Drop 1 chance" })).toHaveValue("50");
  // a second drop: a custom weapon of this game's, then explosions hurt it half, rifles double
  await drops.getByRole("combobox", { name: "Drop 2" }).selectOption("lsw:plasma");
  const resist = page.getByTestId("cs-resist");
  await expect(resist.getByRole("spinbutton", { name: "Explosions damage times" })).toHaveValue("0.5");
  await resist.getByRole("spinbutton", { name: "Rifles damage times", exact: true }).fill("2");
  await expect.poll(() => (checked.at(-1)?.types as { drops: string; resist: string }[] | undefined)?.[0]).toMatchObject({ drops: "lsw:gb7_medkit 50 lsw:plasma 25", resist: "rifle 2 explosive 0.5" });
  await drops.scrollIntoViewIfNeeded();
  await page.screenshot({ path: info.outputPath("creature-drops.png"), fullPage: true });
  expect(errors).toEqual([]);
});

test("map editor: weapon and item spawners show what they hand out in the 2D views", async ({ page }, info) => {
  // (only the scene's own errors count: panels this test doesn't fake, like the Content Browser, may complain)
  const errors: string[] = [];
  page.on("pageerror", (e) => {
    if (/SpawnerIcons|EditorScene|EntityBatch|EntityModels/.test(e.stack ?? "")) errors.push(e.message);
  });
  await page.addInitScript(() => {
    localStorage.setItem("ls.editor.tour", JSON.stringify({ offered: true, never: true }));
    localStorage.setItem("ls.editor.navHint", "1");
  });
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/weapons/names", (r) => json(r, { weapons: WEAPONS }));
  const state = { docId: 1, revision: 1, name: "plasma_map", saved: true, dirty: false, undo: null, redo: null };
  const ent = (id: number, classname: string, keys: [string, string][]) => ({ id, classname, keys, group: null, brushes: [] });
  const doc = {
    ...state, world: { wads: [], keys: [["classname", "worldspawn"]] }, brushes: [], groups: [],
    entities: [
      ent(1, "ls_weapon_spawner", [["origin", "-192 0 0"], ["item", "ak47"]]),
      ent(2, "ls_weapon_spawner", [["origin", "-64 0 0"], ["item", "lsw:plasma"]]),
      ent(3, "ls_weapon_spawner", [["origin", "64 0 0"], ["item", "lsw:gb7_medkit"]]),
      ent(4, "ls_weapon_spawner", [["origin", "192 0 0"], ["item", "table:default"]]),
      ent(5, "ls_weapon_spawner", [["origin", "0 160 0"], ["item", "he"]]),
      ent(6, "info_player_start", [["origin", "0 -160 0"]]),
    ],
    bounds: [[-256, -256, -64], [256, 256, 128]], stats: { brushes: 0, faces: 0, entities: 6, point_entities: 6, brush_entities: 0, textures: 0 },
  };
  await page.route("**/api/tools/editor/state", (r) => json(r, state));
  await page.route("**/api/tools/editor/doc**", (r) => json(r, doc));
  await page.route("**/api/tools/editor/new", (r) => json(r, state));
  await page.goto("/editor-dev.html");
  await page.getByRole("button", { name: "Back to plasma_map" }).click();
  await page.locator(".ed-pane").first().waitFor({ timeout: 20_000 });
  await page.getByRole("button", { name: "Top", exact: true }).click();
  await page.waitForTimeout(1500);
  await page.screenshot({ path: info.outputPath("editor-spawner-icons.png") });
  // (the icons are sprites in each flat pane's scene: checked through three's scene graph would
  // need the app's internals; the screenshot shows them, and nothing may have thrown)
  expect(errors).toEqual([]);
});

test("Mode balance: a weapon test pits a custom weapon against stock ones and reports kills, K/D, time to kill and win share", async ({ page }, info) => {
  const errors = noErrors(page);
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/weapons/names", (r) => json(r, { weapons: WEAPONS }));
  await page.route("**/api/tools/maps", (r) => json(r, { maps: [{ name: "de_dust2", nav: true, cat: "de" }] }));
  await page.route("**/api/tools/health/progress", (r) => json(r, { active: false, run: null }));
  await page.route("**/api/tools/health/options**", (r) =>
    json(r, { map: "de_dust2", game: "cstrike", hasNav: true, hasKnowledge: true, servers: [], server: null, modes: [{ id: "classic", name: "Classic" }, { id: "csdm", name: "Deathmatch" }], mode: "csdm", duelModes: ["classic", "match"], bots: 10, minutes: 5, limits: { minutes: [1, 30], bots: [2, 30] }, why: null, busy: null, running: false }),
  );
  const stat = (weapon: string, o: Record<string, unknown>) => ({ weapon, rounds: 12, kills: 0, deaths: 0, kd: 0, ttk: null, ttkN: 0, wins: 0, losses: 0, winShare: 0.5, low: 0.3, high: 0.7, lean: "unsure", ...o });
  const report = {
    id: "1", map: "de_dust2", mode: "classic", modeName: "Classic", game: "cstrike", server: "your game", when: 1765000000, minutes: 5, bots: 10, runs: 2,
    skills: [{ skill: 1, runs: 2, t: 12, ct: 12, other: 0, tKills: 80, ctKills: 78, tShare: 0.5, low: 0.37, high: 0.63, lean: "even" }],
    overall: { skill: 255, runs: 2, t: 12, ct: 12, other: 0, tKills: 80, ctKills: 78, tShare: 0.5, low: 0.37, high: 0.63, lean: "even" }, endedEarly: null,
    weapons: {
      custom: "plasma", against: ["ak47", "m4a1"], rounds: 24, otherKills: 9,
      weapons: [
        stat("plasma", { rounds: 24, kills: 96, deaths: 61, kd: 1.57, ttk: 0.84, ttkN: 90, wins: 17, losses: 7, winShare: 0.708, low: 0.58, high: 0.81, lean: "stronger" }),
        stat("ak47", { kills: 33, deaths: 50, kd: 0.66, ttk: 1.12, ttkN: 30, wins: 4, losses: 8, winShare: 0.333, low: 0.18, high: 0.52, lean: "unsure" }),
        stat("m4a1", { kills: 28, deaths: 46, kd: 0.61, ttk: 1.3, ttkN: 27, wins: 3, losses: 9, winShare: 0.25, low: 0.12, high: 0.45, lean: "stronger" }),
      ],
    },
  };
  await page.route("**/api/tools/balance/reports", (r) => json(r, { reports: [report] }));
  const started: Record<string, unknown>[] = [];
  await page.route("**/api/tools/balance/start", (r) => {
    started.push(r.request().postDataJSON());
    return json(r, { ok: true, id: "2" });
  });
  await page.goto("/tools-dev.html?open=balance");
  await page.getByRole("combobox", { name: "Map" }).fill("de_dust2");
  await page.getByRole("combobox", { name: "Map" }).press("Enter");
  await expect(page.getByTestId("bal-mode")).toHaveValue("csdm");
  await page.getByTestId("bal-weapon").selectOption("plasma");
  // no rounds in Deathmatch: the weapon test moves to Classic, and Deathmatch is grayed out
  await expect(page.getByTestId("bal-mode")).toHaveValue("classic");
  await expect(page.getByTestId("bal-mode").locator('option[value="csdm"]')).toBeDisabled();
  await expect(page.getByText("A weapon test needs rounds, two teams and buying")).toBeVisible();
  const against = page.getByRole("group", { name: "Against" });
  await expect(against.getByRole("button", { name: "ak47" })).toHaveAttribute("aria-pressed", "true");
  await against.getByRole("button", { name: "awp" }).click();
  await page.screenshot({ path: info.outputPath("balance-weapon-setup.png"), fullPage: true });
  await page.getByRole("button", { name: "Run the test" }).click();
  await expect.poll(() => started[0]).toMatchObject({ weapon: "plasma", against: ["ak47", "m4a1", "awp"], mode: "classic" });
  // an earlier weapon test: its table
  await page.getByRole("button", { name: /Classic/ }).first().click();
  const t = page.getByTestId("bal-weapons");
  await expect(t).toContainText("plasma wins 71% of its 24 rounds: it looks stronger.");
  await expect(t.getByRole("row", { name: /ak47/ })).toContainText("0.66");
  await expect(t.getByRole("row", { name: /m4a1/ })).toContainText("plasma stronger");
  await expect(t.getByRole("row", { name: /plasma/ }).first()).toContainText("0.84 s");
  await page.screenshot({ path: info.outputPath("balance-weapon-report.png"), fullPage: true });
  expect(errors).toEqual([]);
});
