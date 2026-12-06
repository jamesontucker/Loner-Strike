// Weapon Studio's creative layer (docs/WEAPONS.md §7): kind and role, effects with their
// pictures, projectile physics, behaviors on triggers, items. The weapons route is faked with the
// server's schema (tests/weapons-layer.schema.json mirrors weaponlayer.rs `schema`), so it runs
// with Vite alone. Screenshots in test-results/ at both window sizes.
import { expect, test, type Route } from "@playwright/test";
import schema from "./weapons-layer.schema.json" with { type: "json" };

const json = (r: Route, body: unknown) => r.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });

const base = {
  display: "", base: "auto", class: "rifle", model_v: "", model_p: "", model_w: "", snd_fire: "", snd_reload: "", damage: 30, headshot: 4, range_mod: 0.97, range: 8192, clip: 30, reserve: 90,
  rate: 0.1, reload: 2.5, recoil: 1, spread: "cone", spread_deg: 1.5, pellets: 1, pattern: "", fire_mode: "auto", burst: 3, projectile: "none", proj_speed: 2000, proj_gravity: 0, proj_model: "",
  effect: "none", effect_radius: 0, effect_damage: 0, speed: 0, zoom: 0, cost: 2500, ammo_cost: 60, team: "any", modes: "", hud: "",
};
const row = (name: string, w: Record<string, unknown>) => ({ ...base, name, display: name, ...w, picked: { base: "usp", auto: true, slot: 1, rate: 0.15 }, summary: "a test weapon" });
export const WEAPONS = [
  row("translocator", { class: "pistol", damage: 0, clip: 1, reserve: 0, rate: 0.6, fire_mode: "semi", projectile: "grenade", proj_speed: 900, proj_gravity: 0.8, more: { role: "movement", ammo_use: "0", proj_bounces: "4", proj_elastic: "0.45", proj_sticky: "world", proj_life: "30", proj_max: "1", on_secondary: "teleport telefrag=1", fx_trail: "trail color=80,160,255 size=4 life=0.6", fx_bounce: "sparks" } }),
  row("chain", { model_v: "models/mine/v_chain.mdl", damage: 30, rate: 0.5, fire_mode: "semi", spread: "laser", more: { chain: "3", chain_range: "400", fx_trail: "beam color=120,170,255 size=30 life=0.2", fx_hit: "light color=120,170,255 size=150 life=0.3 | sparks count=2", fx_kill: "ring color=255,80,60 size=200 | shake who=near" } }),
  row("medkit", { more: { kind: "item", item_use: "carry", on_use: "heal hps=50" } }),
];

test.beforeEach(async ({ page }) => {
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/weapons", (r) =>
    json(r, {
      game: "Counter-Strike", file: "addons/amxmodx/configs/gamemodes/weapons.ini", exists: true, weapons: WEAPONS, installed: [], problems: [],
      templates: [
        row("cluster_grenade", { display: "Cluster grenade launcher", projectile: "grenade", more: { proj_split: "cluster_bomblet", proj_fuse: "1.5" } }),
        row("cluster_bomblet", { display: "Cluster bomblet", projectile: "grenade", more: { part: "1" } }),
        { ...row("shock_rifle", { display: "Shock rifle (with logic)", spread: "laser" }), logic: { schema: "loner-strike/graph", version: 4, mode: { id: "lsw_shock_rifle", name: "Shock rifle logic", description: "", weapon: "shock_rifle" }, variables: [], comments: [], nodes: [{ id: "n1", type: "wpn.on_hit", pos: { x: 80, y: 80 }, params: { name: "shock_rifle" } }], edges: [] } },
      ],
      bases: [{ name: "usp", class: "pistol", mode: "semi", rate: 0.15, clip: 12, ammo_max: 100, slot: 1, speed: 250, team: 0 }],
      limits: { ranges: [], classes: ["pistol", "smg", "shotgun", "rifle", "sniper", "mg"], fireModes: ["semi", "auto", "burst", "pump", "bolt"], spreads: ["laser", "cone", "pattern"], projectiles: ["none", "bolt", "rocket", "grenade", "plasma"], effects: ["none", "tracer", "explode", "fire", "freeze"], teams: ["any", "t", "ct"], maxWeapons: 32, maxName: 24, maxDisplay: 47, layer: schema },
    }),
  );
  await page.route("**/api/tools/weapons/asset-check", (r) => {
    const b = r.request().postDataJSON() as { path: string };
    return json(r, b.path.includes("mine") ? { ok: false, path: b.path, custom: true, problems: ["It has no reload animation (a sequence named like reload): the weapon shows the wrong pose or none for that."] } : { ok: true, path: b.path, custom: false, problems: [] });
  });
  await page.route("**/api/tools/weapons/check", (r) => json(r, { problems: [{ at: "chain", field: "fx_kill", text: "shake: who isn't one of its settings.", error: false }], weapons: [] }));
});

test("the creative layer: effects with pictures, physics, behaviors, items", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto("/tools-dev.html?open=weapons");
  await page.getByText("translocator", { exact: true }).first().click();
  // physics for a projectile weapon; its behaviors under Alt fire
  await expect(page.locator('[data-section="physics"]')).toBeVisible();
  await expect(page.locator('[data-section="hitscan"]')).toHaveCount(0);
  const bh = page.locator('[data-section="behaviors"]');
  await bh.getByRole("tab", { name: /Alt fire/ }).click();
  await expect(bh.getByRole("combobox", { name: "Behavior" })).toHaveValue("teleport");
  await expect(bh.getByRole("checkbox")).toBeChecked();
  // the path: bounces drawn
  await page.getByRole("radio", { name: "Path" }).or(page.getByRole("button", { name: "Path", exact: true })).first().click();
  await expect(page.getByRole("img", { name: /A shot's path: [1-9]\d* bounces/ })).toBeVisible();
  await page.screenshot({ path: info.outputPath("weapons-path.png"), fullPage: false });
  await page.locator('[data-section="physics"]').scrollIntoViewIfNeeded();
  await page.screenshot({ path: info.outputPath("weapons-physics.png"), fullPage: false });
  // a hitscan weapon: bullet extras, effects with their pictures
  await page.getByText("chain", { exact: true }).first().click();
  await expect(page.locator('[data-section="hitscan"]')).toBeVisible();
  // its own first-person model: Custom, and the missing reload said under it
  await expect(page.locator(".ws-badge.custom").first()).toBeVisible();
  await expect(page.getByText(/no reload animation/)).toBeVisible();
  await page.locator(".ws-badge.custom").first().scrollIntoViewIfNeeded();
  await page.screenshot({ path: info.outputPath("weapons-filecheck.png"), fullPage: false });
  const fx = page.locator('[data-section="effects"]');
  await expect(fx.getByRole("img", { name: "Dynamic light" })).toBeVisible();
  await expect(fx.getByRole("img", { name: "Beam ring" })).toBeVisible();
  await fx.getByRole("button", { name: "Add an effect" }).first().click();
  await expect(fx.getByRole("img", { name: "Sparks" }).first()).toBeVisible();
  await fx.scrollIntoViewIfNeeded();
  await page.screenshot({ path: info.outputPath("weapons-effects.png"), fullPage: false });
  // an item: its own section and Use / Pickup triggers only
  await page.getByText("medkit", { exact: true }).first().click();
  await expect(page.locator('[data-section="item"]')).toBeVisible();
  await expect(page.locator('[data-section="behaviors"]').getByRole("tab", { name: /Use/ })).toBeVisible();
  await expect(page.locator('[data-section="behaviors"]').getByRole("tab", { name: /^Fire/ })).toHaveCount(0);
  await page.locator('[data-section="item"]').scrollIntoViewIfNeeded();
  await page.screenshot({ path: info.outputPath("weapons-item.png"), fullPage: false });
  // a weapon's logic graph: made on Game Mode Studio's canvas, marked with the weapon
  let made: Record<string, unknown> | null = null;
  await page.route("**/api/tools/studio/graph/lsw_chain", (r) => (r.request().method() === "POST" ? ((made = r.request().postDataJSON()), json(r, { ok: true })) : r.fulfill({ status: 404, body: "{}" })));
  await page.getByText("chain", { exact: true }).first().click();
  await page.getByRole("button", { name: "Open logic graph" }).click();
  await expect.poll(() => made).not.toBeNull();
  const g = (made as unknown as { graph: { mode: { weapon: string; id: string }; nodes: { type: string; params: { name: string } }[] } }).graph;
  expect(g.mode).toMatchObject({ id: "lsw_chain", weapon: "chain" });
  expect(g.nodes[0]).toMatchObject({ type: "wpn.on_fire", params: { name: "chain" } });
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(wide).toBeLessThanOrEqual(1);
  expect(errors).toEqual([]);
});

test("examples: a cluster grenade brings its bomblet, the shock rifle its logic graph", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const saved: Record<string, unknown>[] = [];
  await page.route("**/api/tools/studio/graph/*", (r) => (saved.push(r.request().postDataJSON()), json(r, { ok: true })));
  await page.goto("/tools-dev.html?open=weapons");
  await page.getByRole("combobox").filter({ hasText: /New from/ }).selectOption("cluster_grenade");
  await page.getByRole("alertdialog").getByRole("button", { name: "Make" }).click();
  await expect(page.getByRole("option", { name: /my_cluster_grenade · Rifle/ })).toBeVisible();
  await expect(page.getByRole("option", { name: /cluster_bomblet · Part/ })).toBeVisible();
  await page.getByRole("combobox").filter({ hasText: /New from/ }).selectOption("shock_rifle");
  await page.getByRole("alertdialog").getByRole("button", { name: "Make" }).click();
  await expect.poll(() => saved.length).toBe(1);
  const g = (saved[0] as { graph: { mode: { id: string; weapon: string }; nodes: { params: { name: string } }[] } }).graph;
  expect(g.mode).toMatchObject({ id: "lsw_my_shock_rifle", weapon: "my_shock_rifle" });
  expect(g.nodes[0].params.name).toBe("my_shock_rifle");
  expect(errors).toEqual([]);
});
