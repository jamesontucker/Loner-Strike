// Weapon Studio's creative layer (docs/WEAPONS.md §7): kind and role, effects with their
// pictures, projectile physics, behaviors on triggers, items. The weapons route is faked with the
// server's schema (tests/weapons-layer.schema.json mirrors weaponlayer.rs `schema`), so it runs
// with Vite alone. Screenshots in test-results/ at both window sizes.
import { expect, test, type Page, type Route } from "@playwright/test";
import { advanced, openSections } from "./studio-fakes";
import { fakeModels } from "./range-models";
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

/** The weapons route's answer, for these weapons. */
const listing = (weapons: unknown[]) => ({
  game: "Counter-Strike", file: "addons/amxmodx/configs/gamemodes/weapons.ini", exists: true, weapons, installed: [], problems: [],
  templates: [
    row("cluster_grenade", { display: "Cluster grenade launcher", projectile: "grenade", more: { proj_split: "cluster_bomblet", proj_fuse: "1.5" } }),
    row("cluster_bomblet", { display: "Cluster bomblet", projectile: "grenade", more: { part: "1" } }),
    { ...row("shock_rifle", { display: "Shock rifle (with logic)", spread: "laser" }), logic: { schema: "loner-strike/graph", version: 4, mode: { id: "lsw_shock_rifle", name: "Shock rifle logic", description: "", weapon: "shock_rifle" }, variables: [], comments: [], nodes: [{ id: "n1", type: "wpn.on_hit", pos: { x: 80, y: 80 }, params: { name: "shock_rifle" } }], edges: [] } },
  ],
  bases: [{ name: "usp", class: "pistol", mode: "semi", rate: 0.15, clip: 12, ammo_max: 100, slot: 1, speed: 250, team: 0 }],
  limits: { ranges: [], classes: ["pistol", "smg", "shotgun", "rifle", "sniper", "mg"], fireModes: ["semi", "auto", "burst", "pump", "bolt"], spreads: ["laser", "cone", "pattern"], projectiles: ["none", "bolt", "rocket", "grenade", "plasma"], effects: ["none", "tracer", "explode", "fire", "freeze"], teams: ["any", "t", "ct"], maxWeapons: 128, maxName: 24, maxDisplay: 47, layer: schema },
});

test.beforeEach(async ({ page }) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
  await openSections(page);
  await advanced(page);
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/weapons", (r) => json(r, listing(WEAPONS)));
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
  await expect(bh.getByRole("combobox", { name: "Power" })).toHaveValue("teleport");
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
  await page.getByRole("button", { name: "Basics", exact: true }).click();
  await expect(page.locator('[data-section="item"]')).toBeVisible();
  await expect(page.locator('[data-section="behaviors"]').getByRole("tab", { name: /Use/ })).toBeVisible();
  await expect(page.locator('[data-section="behaviors"]').getByRole("tab", { name: /^Fire/ })).toHaveCount(0);
  await page.locator('[data-section="item"]').scrollIntoViewIfNeeded();
  await page.screenshot({ path: info.outputPath("weapons-item.png"), fullPage: false });
  // a weapon's logic graph: made on Game Mode Studio's canvas, marked with the weapon
  let made: Record<string, unknown> | null = null;
  await page.route("**/api/tools/studio/graph/lsw_chain", (r) => (r.request().method() === "POST" ? ((made = r.request().postDataJSON()), json(r, { ok: true })) : r.fulfill({ status: 404, body: "{}" })));
  await page.getByText("chain", { exact: true }).first().click();
  await page.getByRole("button", { name: "Advanced", exact: true }).click();
  await page.locator('[data-section="logic"] summary').click();
  await page.getByRole("button", { name: "Edit in Game Mode Studio" }).click();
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
  await page.route("**/api/tools/studio/graph/*", (r) => (r.request().method() === "POST" ? (saved.push(r.request().postDataJSON()), json(r, { ok: true })) : r.fulfill({ status: 404, body: "{}" })));
  await page.goto("/tools-dev.html?open=weapons");
  await page.getByRole("button", { name: "New weapon…" }).click();
  await page.locator('[data-starter="cluster_grenade"]').click();
  await expect(page.getByRole("option", { name: /My Cluster grenade launcher/ })).toBeVisible();
  await expect(page.getByRole("option", { name: /Cluster bomblet.*Part/ })).toBeVisible();
  await page.getByRole("button", { name: "New weapon…" }).click();
  await page.locator('[data-starter="shock_rifle"]').click();
  await expect.poll(() => saved.length).toBe(1);
  const g = (saved[0] as { graph: { mode: { id: string; weapon: string }; nodes: { params: { name: string } }[] } }).graph;
  expect(g.mode).toMatchObject({ id: "lsw_my_shock_rifle", weapon: "my_shock_rifle" });
  expect(g.nodes[0].params.name).toBe("my_shock_rifle");
  expect(errors).toEqual([]);
});

// ---- the 3D test range (views/tools/range) ------------------------------------------------------

const range = (page: Page) => page.getByTestId("range");
const still = (page: Page) => expect(page.locator(".rg-view")).toHaveAttribute("data-state", "idle", { timeout: 30_000 });
async function open(page: Page, name: string) {
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=weapons");
  await page.getByRole("option", { name: new RegExp(name) }).first().click();
  await expect(range(page)).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".rg-wait")).toHaveCount(0);
}

test("the range: shots hit, hurt and kill; it stops drawing when still; a lost 3D context comes back", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await open(page, "chain");
  await expect(page.getByRole("tab", { name: "Weapons & items" }).or(page.getByRole("radio", { name: "Weapons & items" })).or(page.getByRole("button", { name: "Weapons & items" })).first()).toBeVisible();
  const fire = range(page).getByRole("button", { name: "Fire", exact: true });
  await fire.click();
  await expect(range(page).getByRole("status")).toContainText(/1 of 1 hit, \d+ damage/);
  // numbers over the ones it hit: the target and the chain's next
  await expect.poll(() => page.locator(".rg-num:not([hidden])").count()).toBeGreaterThan(1);
  await page.screenshot({ path: info.outputPath("range-chain.png") });
  for (let i = 0; i < 4; i++) {
    await fire.click();
    await page.waitForTimeout(250);
  }
  await expect(range(page).getByRole("status")).toContainText(/Killed/);
  // the ones killed get up, then nothing moves: no more frames
  await still(page);
  const frames = () => page.locator(".rg-view").getAttribute("data-frames");
  const was = await frames();
  await page.waitForTimeout(700);
  expect(await frames()).toBe(was);
  // the side view, slow motion, a replay
  await page.getByRole("radio", { name: "Side view" }).or(page.getByRole("button", { name: "Side view" })).first().click();
  await range(page).getByRole("button", { name: "Slow motion" }).click();
  await range(page).getByRole("button", { name: "Replay" }).click();
  await expect(page.locator(".rg-view")).toHaveAttribute("data-state", "playing");
  await range(page).getByRole("button", { name: "Slow motion" }).click();
  // the browser takes the 3D context: a new view, and it still works
  await page.evaluate(() => document.querySelector<HTMLCanvasElement>(".rg-view canvas")!.getContext("webgl2")!.getExtension("WEBGL_lose_context")!.loseContext());
  await page.waitForTimeout(1500);
  await fire.click();
  await expect(range(page).getByRole("status")).toContainText(/1 of 1 hit/);
  // charts as tabs below
  await expect(page.getByRole("radio", { name: "Damage", exact: true }).or(page.getByRole("button", { name: "Damage", exact: true })).first()).toBeVisible();
  expect(errors).toEqual([]);
});

test("the range: a translocator's disc, then its teleport", async ({ page }) => {
  await open(page, "translocator");
  const alt = range(page).getByRole("button", { name: "Alt fire" });
  await alt.click();
  await expect(range(page).getByRole("status")).toContainText("No projectile is out");
  await range(page).getByRole("button", { name: "Fire", exact: true }).click();
  await page.waitForTimeout(600);
  await alt.click();
  await expect(range(page).getByRole("status")).toContainText("Teleport: you're there now.");
});

test("the range: an item is picked up and used, with no gun tabs", async ({ page }) => {
  await open(page, "medkit");
  await expect(range(page).getByRole("button", { name: "Fire", exact: true })).toHaveCount(0);
  for (const t of ["Test fire", "Damage", "Recoil", "Timeline"]) await expect(page.getByRole("radio", { name: t, exact: true }).or(page.getByRole("button", { name: t, exact: true }))).toHaveCount(0);
  const use = range(page).getByRole("button", { name: "Use it" });
  await expect(use).toBeDisabled();
  await range(page).getByRole("button", { name: "Pick it up" }).click();
  await expect(range(page).getByRole("status")).toContainText("in your pocket");
  await use.click();
  await expect(range(page).getByRole("status")).toContainText("Heal: 50 health.");
});

test("the preview panel's last line can be reached above the save bar", async ({ page }) => {
  await open(page, "translocator");
  await page.getByRole("radio", { name: "Path" }).or(page.getByRole("button", { name: "Path", exact: true })).first().click();
  const last = page.locator(".ws-show > :last-child");
  // the wheel over the panel: its own scroll to the end, then the page's (the panel sticks)
  await page.locator(".ws-show").hover();
  for (let i = 0; i < 12; i++) {
    await page.mouse.wheel(0, 250);
    await page.waitForTimeout(120);
  }
  const b = (await last.boundingBox())!;
  const bar = (await page.locator(".tl-actionbar").boundingBox())!;
  if (page.viewportSize()!.width > 1180) expect(b.y + b.height).toBeLessThanOrEqual(bar.y + 1);
});

test("the range without 3D: the flat target instead", async ({ page }) => {
  await page.addInitScript(() => {
    const was = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = function (this: HTMLCanvasElement, k: string, ...a: unknown[]) {
      return k.startsWith("webgl") ? null : (was as (...x: unknown[]) => unknown).call(this, k, ...a);
    } as typeof was;
  });
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=weapons");
  await page.getByRole("option", { name: /medkit/ }).first().waitFor();
  await page.waitForTimeout(800);
  await expect(page.getByTestId("range")).toHaveCount(0);
  await page.getByRole("option", { name: /chain/ }).first().click();
  await expect(page.getByRole("img", { name: /A player-sized target/ })).toBeVisible();
});

test("the count note: the server's 128 weapons, near the cap", async ({ page }) => {
  // (128 on a server, all modes together; the note shows past three quarters of it)
  const many = Array.from({ length: 100 }, (_, i) => row(`w${String(i).padStart(3, "0")}`, {}));
  await page.route("**/api/tools/weapons", (r) => json(r, listing(many)));
  await page.goto("/tools-dev.html?open=weapons");
  const note = page.locator(".cs-note").filter({ hasText: "100 of 128 weapons" });
  await expect(note).toBeVisible();
  await expect(note.locator(".info")).toHaveAttribute("data-info", "The game takes up to 128 custom weapons, your own and the community's together.");
});
