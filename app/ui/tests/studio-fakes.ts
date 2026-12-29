// Weapon Studio's and Class Studio's routes faked with a little of everything (every kind of weapon, a
// class with abilities and triggers, modes), for the specs that look at the studios as a whole.
import type { Page, Route } from "@playwright/test";
import schema from "./weapons-layer.schema.json" with { type: "json" };

const json = (r: Route, body: unknown) => r.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });
const range = (key: string, min: number, max: number, whole = false) => ({ key, min, max, whole });

const gun = {
  base: "auto", class: "rifle", model_v: "", model_p: "", model_w: "", snd_fire: "", snd_reload: "", damage: 30, headshot: 4, range_mod: 0.97, range: 8192, clip: 30, reserve: 90, rate: 0.1, reload: 2.5, recoil: 1, spread: "cone", spread_deg: 1.5, pellets: 1, pattern: "", fire_mode: "auto", burst: 3,
  projectile: "none", proj_speed: 2000, proj_gravity: 0, proj_model: "", effect: "none", effect_radius: 0, effect_damage: 0, speed: 0, zoom: 0, cost: 2500, ammo_cost: 60, team: "any", modes: "", hud: "",
};
export const weapon = (name: string, more: Record<string, unknown> = {}, base = "ak47") => ({ ...gun, name, display: name, summary: "Auto rifle, 30 damage.", picked: { base, auto: true, slot: 1, rate: 0.1 }, ...more });
export const WEAPONS = [
  weapon("rifle", { display: "Field rifle" }),
  weapon("pump", { display: "Pump shotgun", class: "shotgun", damage: 18, pellets: 9, fire_mode: "pump", rate: 0.9 }, "m3"),
  weapon("rocket", { display: "Rocket launcher", class: "sniper", damage: 60, clip: 1, rate: 1.2, fire_mode: "semi", projectile: "rocket", proj_speed: 900, effect: "explode", effect_radius: 150, effect_damage: 110, more: { fx_fire: "smoke count=2", fx_impact: "explosion size=20" } }, "awp"),
  weapon("chain", { display: "Chain lightning", damage: 45, spread: "laser", more: { chain: "3", chain_range: "400", fx_trail: "beam color=120,170,255 size=30 life=0.2", fx_hit: "light color=120,170,255 size=150 life=0.3 | sparks count=2", on_hit: "slow time=2 factor=0.5" } }),
  weapon("medkit", { display: "Medkit", more: { kind: "item", item_use: "carry", on_use: "heal hps=50 who=self" } }, "usp"),
];
export const weaponStatus = (more: Record<string, unknown> = {}) => ({
  game: "Counter-Strike 1.6", file: "addons/amxmodx/configs/gamemodes/weapons.ini", exists: true, weapons: WEAPONS, installed: [{ ...weapon("gb7_laser", { display: "Laser" }), from: "mod-7" }], problems: [],
  templates: [weapon("plasma_rifle", { display: "Plasma rifle", projectile: "plasma" }), weapon("rocket_launcher", { display: "Rocket launcher", projectile: "rocket", effect: "explode", effect_radius: 150 }, "awp"), weapon("medkit", { display: "Medkit", more: { kind: "item", item_use: "carry", on_use: "heal hps=50" } })],
  bases: ["ak47", "m4a1", "m3", "awp", "usp", "deagle"].map((name) => ({ name, class: name === "m3" ? "shotgun" : name === "awp" ? "sniper" : /usp|deagle/.test(name) ? "pistol" : "rifle", mode: "auto", rate: 0.1, clip: 30, ammo_max: 90, slot: 1, speed: 221, team: 0 })),
  limits: {
    ranges: [range("damage", 0, 1000), range("headshot", 0, 20), range("clip", 1, 250, true), range("reserve", 0, 500, true), range("rate", 0.05, 5), range("reload", 0, 10), range("recoil", 0, 3), range("spread_deg", 0, 30), range("pellets", 1, 24, true), range("range_mod", 0.1, 1), range("range", 64, 8192, true), range("cost", 0, 16000, true), range("ammo_cost", 0, 16000, true), range("speed", 0, 400, true), range("zoom", 0, 2, true), range("proj_speed", 100, 4000, true), range("proj_gravity", 0, 2), range("effect_radius", 0, 1000, true), range("effect_damage", 0, 1000, true), range("burst", 2, 10, true)],
    classes: ["pistol", "smg", "shotgun", "rifle", "sniper", "mg"], fireModes: ["semi", "auto", "burst", "pump", "bolt"], spreads: ["laser", "cone", "pattern"], projectiles: ["none", "bolt", "rocket", "grenade", "plasma"], effects: ["none", "tracer", "explode", "fire", "freeze"], teams: ["any", "t", "ct"], maxWeapons: 128, maxName: 24, maxDisplay: 31, layer: schema,
  },
  ...more,
});

export const slot = (key: string, more: Record<string, unknown> = {}) => ({ behaviors: "", name: "", key, cd: 10, uses: 0, snd: "", fx: "", bot: "fight", ...more });
export const cls = (name: string, more: Record<string, unknown> = {}) => ({
  name, display: name, desc: "", model: "", model_t: "", model_ct: "", team: "any", side: "any", role: "any", health: 100, armor: 0, helmet: 0, speed: 1, gravity: 1, jump: 1, knockback: 1,
  weapons: "", strip: 0, allow: "", forbid: "", abilities: [slot("flashlight"), slot("nightvision"), slot("spray")], low_health: 30, timer: 10, limit: 0, bot: "assault", modes: "", snd_pick: "", triggers: {}, summary: "100 health", ...more,
});
export const CLASSES = [
  cls("scout", {
    display: "Scout", desc: "Fast and light.", health: 90, speed: 1.15, jump: 1.2, gravity: 0.9, weapons: "knife usp", summary: "90 health, 115% speed, Dash (flashlight, 6 s)",
    abilities: [slot("flashlight", { behaviors: "dash force=700 up=120", name: "Dash", cd: 6, bot: "move", fx: "trail color=80,200,255 size=6 life=1" }), slot("jump_air", { behaviors: "double_jump jumps=1 up=300", name: "Double jump", cd: 1 }), slot("spray")], triggers: { on_timer: "heal hps=5 who=self" },
  }),
  cls("tank", { display: "Tank", health: 200, armor: 100, helmet: 1, speed: 0.85, knockback: 0.4, team: "ct", allow: "shotgun mg", forbid: "awp" }),
];
export const CLASS_LIMITS = {
  ranges: [range("health", 1, 10000, true), range("armor", 0, 255, true), range("speed", 0.3, 2), range("gravity", 0.1, 3), range("jump", 0.5, 3), range("knockback", 0, 5), range("low_health", 1, 100, true), range("timer", 1, 300), range("limit", 0, 32, true)],
  abilityRanges: [range("cd", 0, 300), range("uses", 0, 100, true)], teams: ["any", "t", "ct"], sides: ["any", "human", "zombie"], roles: ["any", "guard", "prisoner"], bots: ["assault", "support", "sniper", "scout", "tank", "stealth"],
  abilityKeys: ["flashlight", "nightvision", "spray", "use_hold", "jump_air", "passive"], abilityBots: ["fight", "escape", "move", "heal", "support", "never"], slotKeys: ["flashlight", "nightvision", "spray"], triggers: ["spawn", "kill", "hurt", "hit", "low_health", "death", "timer"],
  weaponClasses: ["pistol", "smg", "shotgun", "rifle", "sniper", "mg", "grenade"], stockItems: ["knife", "hegrenade", "flashbang", "smokegrenade", "c4"], picks: ["menu", "team", "random", "forced"], whens: ["spawn", "round"], changes: ["next", "now"], minCd: 0.5, maxClasses: 32, maxName: 24, maxDisplay: 31, maxDesc: 63, maxWeapons: 8, maxAbilities: 3, maxTriggers: 8, maxList: 4, layer: schema,
};
export const classStatus = (more: Record<string, unknown> = {}) => ({
  game: "Counter-Strike 1.6", server: false, file: "addons/amxmodx/configs/gamemodes/classes.ini", exists: true, classes: CLASSES, installed: [{ ...cls("gb42_ninja", { display: "Ninja", summary: "Quiet." }), from: "mod-42" }], problems: [],
  templates: [CLASSES[0], cls("medic", { display: "Medic" }), CLASSES[1]], weapons: [{ name: "plasma", display: "Plasma rifle", item: false, class: "rifle" }], limits: CLASS_LIMITS, ...more,
});
const stats = (name: string, display: string, k: number) => ({ name, display, health: 100 * k, armor: 0, helmet: false, speedKnife: 250 * k, speedRifle: 221 * k, ehp: 100 * k, jumpHeight: 45 * k, airTime: 0.67, knockback: 1, gravity: 1, ehpByWeapon: ["ak47", "m4a1", "awp", "deagle"].map((w) => ({ weapon: w, pierce: 1, ehp: 100 * k })) });
const viz = (name: string) => ({
  stats: stats(name, name, 1.15), compare: [stats("stock", "Stock player", 1), stats("tank", "Tank", 0.85)], summary: "Runs 287.5 with a knife (stock 250).",
  timeline: {
    secs: 60, timer: [10, 20, 30, 40, 50, 60], triggers: ["timer"],
    abilities: [
      { slot: 1, name: "Dash", key: "flashlight", passive: false, cd: 6, activeTime: 0, limit: 0, uses: [0, 6, 12], active: [], cooldown: [0, 6, 12].map((t) => ({ from: t, to: t + 6 })), count: 10 },
      { slot: 2, name: "Shield", key: "nightvision", passive: false, cd: 20, activeTime: 4, limit: 2, uses: [0, 20], active: [{ from: 0, to: 4 }], cooldown: [{ from: 0, to: 20 }], count: 2 },
    ],
  },
});

/** Weapon Studio's Advanced settings, as if left on them. */
export const advanced = (page: Page) => page.addInitScript(() => localStorage.getItem("ls.range.weaponDetail") ?? localStorage.setItem("ls.range.weaponDetail", '"advanced"'));
/** Weapon Studio's sections all open, as if left that way (a new weapon's still start closed). */
export const openSections = (page: Page) =>
  page.addInitScript(() => localStorage.setItem("ls.studio.sections", JSON.stringify(Object.fromEntries(["look", "itemname", "projectile", "damage", "ammo", "firing", "spread", "files", "buying", "kind", "item", "effects", "physics", "hitscan", "behaviors"].map((k) => [k, true])))));

/** Both studios' routes; what's sent to save is kept. */
export async function fakeStudios(page: Page, o: { weapons?: unknown; classes?: unknown; live?: Record<string, unknown> } = {}) {
  const sent: Record<string, Record<string, unknown>[]> = { weapons: [], classes: [], weaponModes: [], classModes: [] };
  const W = (o.weapons ?? weaponStatus()) as ReturnType<typeof weaponStatus>, C = (o.classes ?? classStatus()) as ReturnType<typeof classStatus>;
  const ids = [["classic", "Classic"], ["deathmatch", "Deathmatch"], ["mymode", "My mode"]];
  let wm = ids.map(([id, name]) => ({ id, name, own: id === "deathmatch", offers: id === "deathmatch" ? [{ weapon: "rifle", price: 900, team: null, give: "buy" }] : [] }));
  let cm = ids.map(([id, name]) => ({ id, name, own: id === "deathmatch", pick: "menu", when: "spawn", change: "next", classes: id === "deathmatch" ? [{ class: "tank", team: "ct" }] : [] }));
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/assets/**", (r) => r.fulfill({ status: 404, body: "" }));
  await page.route("**/sprite/info**", (r) => json(r, { error: "no" }));
  await page.route("**/api/tools/creatures/models", (r) => json(r, { models: [{ path: "models/player/gign/gign.mdl", folder: "cstrike", kind: "game", note: "", group: "player", size: 1 }] }));
  await page.route("**/api/tools/creatures/sounds", (r) => json(r, { sounds: [] }));
  const at = (p: string, fn: (b: Record<string, never>, r: Route) => unknown) => page.route(`**/api/tools/${p}`, (r) => json(r, fn((r.request().method() === "POST" ? r.request().postDataJSON() : {}) as Record<string, never>, r)));
  await at("weapons", () => W);
  await at("weapons/check", () => ({ problems: W.problems, weapons: [] }));
  await at("weapons/asset-check", (b) => ({ ok: true, path: b.path, custom: false, problems: [] }));
  await at("weapons/names", () => ({ weapons: W.weapons.map((w) => ({ name: w.name, display: w.display })) }));
  await at("weapons/live", () => o.live ?? { running: false });
  await at("weapons/save", (b) => (sent.weapons.push(b), { ok: true, changed: true, message: "Saved.", status: { ...W, weapons: (b.weapons as unknown as typeof W.weapons).map((w) => ({ ...weapon(w.name), ...w })) } }));
  const wModes = () => ({ modes: wm, weapons: W.weapons.map((w) => ({ name: w.name, display: w.display, cost: w.cost, team: w.team })) });
  await at("weapons/modes", wModes);
  await at("weapons/modes/save", (b) => (sent.weaponModes.push(b), (wm = wm.map((m) => (m.id === b.mode ? { ...m, own: true, offers: b.offers } : m))), { ok: true, changed: true, message: "Saved.", status: wModes() }));
  await at("weapons/servers", () => ({ servers: [] }));
  await at("classes", () => C);
  await at("classes/check", () => ({ problems: C.problems, classes: [] }));
  await at("classes/live", () => o.live ?? { running: false });
  await at("classes/viz", (b) => viz((b.class as unknown as { name: string }).name));
  await at("classes/model-check", (b) => ({ model: b.model, path: "models/player/x/x.mdl", found: true, from: "game", hitGroups: [1, 2, 3, 4, 5, 6, 7], missingGroups: [], sequences: 90, missingSequences: [], problems: [] }));
  await at("classes/save", (b) => (sent.classes.push(b), { ok: true, changed: true, message: "Saved.", status: { ...C, classes: b.classes } }));
  const cModes = () => ({ modes: cm, classes: C.classes.map((c) => ({ name: c.name, display: c.display, team: c.team })), picks: ["menu", "team", "random", "forced"], whens: ["spawn", "round"], changes: ["next", "now"] });
  await at("classes/modes", cModes);
  await at("classes/modes/save", (b) => (sent.classModes.push(b), (cm = cm.map((m) => (m.id === b.mode ? { ...m, ...(b as object), id: m.id, own: true } : m))), { ok: true, changed: true, message: "Saved.", status: cModes() }));
  await at("classes/servers", () => ({ servers: [] }));
  return sent;
}
