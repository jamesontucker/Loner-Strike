// Every setting of a weapon, an item or a class that can be seen changes what the test range does: each
// is changed on a weapon where it matters, and the range's run (shots, hits, flights, effects, what it
// says) must come out different. What can't be shown is listed, with why (docs/notes/STUDIO-UX.md).
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { fakeModels } from "./range-models";
import { cls, fakeStudios, slot, weapon, openSections } from "./studio-fakes";
import schema from "./weapons-layer.schema.json" with { type: "json" };

type W = ReturnType<typeof weapon>;
type Row = { key: string; a: W; b: W; act?: string; acts?: string[]; /** seconds between and after the acts */ secs?: number; stance?: string; aim?: string; dist?: number };

const g = (o: Record<string, unknown> = {}, more: Record<string, string> = {}) => weapon("gun", { ...o, more }) as W;
const nade = (more: Record<string, string> = {}, o: Record<string, unknown> = {}) => g({ projectile: "grenade", proj_speed: 900, proj_gravity: 0.8, fire_mode: "semi", spread: "laser", clip: 6, effect: "explode", effect_radius: 120, effect_damage: 60, ...o }, more);
const child = weapon("bit", { projectile: "grenade", proj_speed: 400, proj_gravity: 1, effect: "explode", effect_radius: 80, effect_damage: 30, more: { part: "1" } }) as W;
const item = (more: Record<string, string> = {}) => g({}, { kind: "item", item_use: "touch", on_pickup: "heal hps=30 who=self", on_use: "heal hps=30 who=self", ...more });

// ---- the weapon's own keys ----------------------------------------------------------------------
const rows: Row[] = [];
const own = (key: string, a: unknown, b: unknown, o: Record<string, unknown> = {}, more: Record<string, string> = {}, x: Partial<Row> = {}) => rows.push({ key, a: g({ ...o, [key]: a }, more), b: g({ ...o, [key]: b }, more), ...x });
own("damage", 20, 40);
own("headshot", 2, 6, { damage: 10, spread: "laser", fire_mode: "semi" }, {}, { aim: "head" });
own("range_mod", 0.98, 0.6, {}, {}, { dist: 1200 });
own("range", 8192, 150);
own("clip", 30, 5);
own("reserve", 90, 2, { clip: 3 }, {}, { acts: ["fire", "fire", "reload"] });
own("reload", 1, 2.6, {}, {}, { act: "reload" });
own("rate", 0.1, 0.3);
for (const m of ["semi", "burst", "pump", "bolt"]) if (m !== "pump" && m !== "bolt") own("fire_mode", "auto", m);
own("burst", 2, 5, { fire_mode: "burst" });
own("recoil", 0.5, 3);
own("spread", "cone", "laser", { spread_deg: 8, pellets: 6 });
own("spread", "cone", "pattern", { spread_deg: 6, pattern: "0 0, 4 0, -4 0" });
own("spread_deg", 1, 12);
own("pellets", 1, 9, { spread_deg: 3 });
own("pattern", "0 0, 2 0", "0 0, 2 0, -2 0, 0 3", { spread: "pattern" });
for (const p of ["bolt", "rocket", "grenade", "plasma"]) own("projectile", "none", p);
own("proj_speed", 600, 2000, { projectile: "rocket" });
own("proj_gravity", 0, 1, { projectile: "rocket", proj_speed: 700 });
own("proj_model", "", "models/w_hegrenade.mdl", { projectile: "rocket" });
for (const e of ["tracer", "explode", "fire", "freeze"]) own("effect", "none", e);
own("effect_radius", 60, 240, { effect: "explode", projectile: "rocket" });
own("effect_damage", 20, 90, { effect: "explode", projectile: "rocket" });
own("speed", 120, 300, {}, {}, { stance: "moving" });
own("zoom", 0, 2, {}, {}, { act: "alt" });
own("snd_fire", "", "weapons/x.wav");
own("snd_reload", "", "weapons/x.wav", {}, {}, { act: "reload" });
for (const s of ["moving", "air", "ducking"]) rows.push({ key: `stance ${s}`, a: g(), b: g({ name: "gun" }), stance: s, act: "fire" });

// ---- the creative layer's --------------------------------------------------------------------------
const lay = (key: string, a: string, b: string, make: (m: Record<string, string>) => W, more: Record<string, string> = {}, x: Partial<Row> = {}) => rows.push({ key, a: make({ ...more, ...(a === "" ? {} : { [key]: a }) }), b: make({ ...more, [key]: b }), ...x });
const gun = (m: Record<string, string>) => g({ spread: "laser", fire_mode: "semi" }, m);
lay("ammo_use", "", "3", gun);
lay("ammo_use", "", "0", gun);
lay("proj_accel", "", "1500", nade);
lay("proj_drag", "", "2", nade);
for (const sticky of ["", "world", "players", "both"]) lay("proj_bounces", "0", "4", nade, sticky ? { proj_sticky: sticky, proj_fuse: "3" } : { proj_fuse: "3" });
for (const n of ["0", "4"]) lay("proj_sticky", "", "world", nade, { proj_bounces: n, proj_life: "9", proj_elastic: "0.4", proj_friction: "0.5" }, { aim: "floor", dist: 1200, secs: 8 });
for (const s of ["players", "both"]) lay("proj_sticky", "", s, (m) => nade(m, { proj_gravity: 0, effect: "none" }), { proj_life: "6" });
lay("proj_elastic", "0.2", "0.9", nade, { proj_bounces: "4", proj_fuse: "3" });
lay("proj_friction", "0", "0.8", nade, { proj_bounces: "4", proj_fuse: "3" });
lay("proj_pierce", "", "2", (m) => nade(m, { proj_gravity: 0, damage: 20 }));
lay("proj_life", "0.2", "5", (m) => nade(m, { proj_speed: 300 }));
lay("proj_fuse", "0.3", "2", nade, { proj_bounces: "9" }, { aim: "wall" });
lay("proj_arm", "0", "2", (m) => nade(m, { proj_gravity: 0, damage: 20 }));
lay("proj_homing", "", "8", (m) => nade(m, { proj_gravity: 0, proj_speed: 400 }), {}, { dist: 600 });
lay("proj_home_cone", "20", "170", (m) => nade(m, { proj_gravity: 0, proj_speed: 400, effect: "none" }), { proj_homing: "8" }, { dist: 600 });
lay("proj_return", "", "0.3", (m) => nade(m, { proj_gravity: 0, proj_speed: 300 }), { proj_life: "6" });
lay("proj_orbit", "", "90", nade);
lay("proj_orbit_speed", "90", "400", nade, { proj_orbit: "90" });
lay("proj_split", "", "bit", nade);
lay("proj_split_count", "2", "6", nade, { proj_split: "bit" });
for (const on of ["bounce", "timer"]) lay("proj_split_on", "", on, nade, { proj_split: "bit", proj_bounces: "3", proj_fuse: "2.5", proj_split_time: "0.4" });
// (with a fuse, at the end of its life and on impact are the same moment)
lay("proj_split_on", "", "expire", nade, { proj_split: "bit", proj_bounces: "50", proj_life: "1" }, { aim: "floor", dist: 1200 });
lay("proj_split_spread", "10", "120", nade, { proj_split: "bit" });
lay("proj_split_time", "0.2", "1", nade, { proj_split: "bit", proj_split_on: "timer", proj_bounces: "5", proj_fuse: "4" });
lay("proj_remote", "", "1", nade, {}, { acts: ["fire", "alt"] });
lay("proj_size", "", "40", (m) => nade(m, { proj_gravity: 0, effect: "none", spread: "cone", spread_deg: 6 }), {}, { dist: 600 });
lay("proj_max", "", "1", nade, { proj_remote: "1" }, { acts: ["fire", "fire"], aim: "wall" });
lay("proj_mine", "", "100", nade);
lay("ricochet", "", "3", (m) => gun(m), { ricochet_angle: "80" }, { aim: "floor" });
lay("ricochet_angle", "5", "85", (m) => gun(m), { ricochet: "3" }, { aim: "floor" });
lay("penetrate", "", "64", gun, {}, { aim: "wall" });
lay("chain", "", "3", gun);
lay("chain_range", "40", "400", gun, { chain: "3" });
lay("chain_keep", "0.2", "0.9", gun, { chain: "3" });
lay("beam_heal", "", "1", gun);
lay("cone_area", "", "40", gun, { cone_range: "400" });
lay("cone_range", "100", "500", gun, { cone_area: "40" });
lay("kind", "", "item", (m) => g({}, m), { on_pickup: "heal hps=30 who=self" });
lay("item_use", "", "carry", item, {}, { acts: ["pickup"] });
lay("snd_use", "", "items/x.wav", item, {}, { act: "pickup" });
for (const e of schema.fxEvents) {
  const make = ["impact", "bounce"].includes(e) ? nade : e === "kill" || e === "headshot" ? (m: Record<string, string>) => g({ damage: 400, spread: "laser", fire_mode: "semi", headshot: 4 }, m) : gun;
  lay(`fx_${e}`, "", "ring color=255,0,0", make, e === "bounce" ? { proj_bounces: "3", proj_fuse: "3" } : {}, { aim: e === "world" ? "wall" : e === "headshot" ? "head" : "target" });
}
// each effect, and each of its settings
for (const { kind } of schema.fxKinds) {
  lay("fx_hit", "", kind, gun, {}, { aim: "target" });
  for (const kv of ["size=99", "life=3", "color=1,2,3", "count=5"]) lay("fx_hit", kind, `${kind} ${kv}`, gun);
}
// each behavior where it can happen, and each of its numbers
const WHERE: Record<string, [string, (m: Record<string, string>) => W, Record<string, string>, Partial<Row>]> = {
  mine: ["on_stick", nade, { proj_sticky: "world" }, {}], homing: ["on_secondary", (m) => nade(m, { proj_gravity: 0, proj_speed: 300 }), {}, { acts: ["fire", "alt"], dist: 600, secs: 0.5 }], detonate: ["on_secondary", nade, { proj_sticky: "world", proj_life: "9" }, { acts: ["fire", "alt"] }],
  teleport: ["on_secondary", nade, { proj_sticky: "world", proj_life: "9" }, { acts: ["fire", "alt"] }], release: ["on_secondary", gun, {}, { act: "alt" }], grapple: ["on_secondary", gun, {}, { act: "alt" }], charge: ["on_primary", gun, {}, {}], shield: ["on_secondary", gun, {}, { act: "alt" }], zoom: ["on_secondary", gun, {}, { acts: ["alt", "alt"] }],
  dash: ["on_secondary", gun, {}, { act: "alt" }], jetpack: ["on_secondary", gun, {}, { act: "alt" }], boost: ["on_secondary", gun, {}, { act: "alt" }], double_jump: ["on_secondary", gun, {}, { act: "alt" }], wall_climb: ["on_secondary", gun, {}, { act: "alt" }], aura: ["on_secondary", gun, {}, { act: "alt" }], scream: ["on_secondary", gun, {}, { act: "alt" }], mode: ["on_secondary", gun, {}, { act: "alt" }],
};
const VALUE: Record<string, string> = { to: "bit", proj: "bit", type: "zombie", color: "0,0,255", telefrag: "1", deflect: "1", who: "self", factor: "0.2", block: "0.1", part: "0.9", alpha: "200", time: "0.7", arm: "3", jumps: "3", count: "2", level: "2", mult: "9", value: "2", spread: "120", cone: "170", strength: "15", amount: "7", max: "45", hps: "3", dps: "50", radius: "90", damage: "5", force: "90", up: "20", speed: "300" };
for (const { behavior, keys } of schema.behaviors) {
  const [trg, make, extra, x] = WHERE[behavior] ?? ["on_hit", gun, {}, {}];
  const need = behavior === "spawn" ? "spawn proj=bit" : behavior === "mode" ? "mode to=bit" : behavior;
  lay(trg, "", need, make, extra, x);
  for (const k of keys) if (!need.includes(`${k}=`) && !(behavior === "homing" && k === "cone")) lay(trg, need, `${need} ${k}=${behavior === "teleport" && k === "to" ? "aim" : behavior === "aura" && k === "who" ? "enemy" : k === "who" && ["pull", "speed", "invisible", "power", "armor", "ammo"].includes(behavior) ? "target" : behavior === "grapple" && k === "time" ? "0.2" : (VALUE[k] ?? "77")}`, make, extra, x);
}
for (const t of ["primary", "secondary", "reload", "held", "timer", "hit", "kill", "bounce", "stick", "pierce", "split", "return", "expire", "proj_hit", "impact"]) {
  const proj = ["bounce", "stick", "pierce", "split", "return", "expire", "proj_hit", "impact"].includes(t);
  const extra: Record<string, Record<string, string>> = { bounce: { proj_bounces: "2", proj_fuse: "3" }, stick: { proj_sticky: "world" }, pierce: { proj_pierce: "2" }, split: { proj_split: "bit" }, return: { proj_return: "0.3", proj_life: "5" }, expire: { proj_life: "0.4" } };
  lay(`on_${t}`, "", "boost force=300 up=300", proj ? (m) => nade(m, ["pierce", "return", "proj_hit"].includes(t) ? { proj_gravity: 0, damage: 20, effect: "none" } : {}) : (m) => g({ damage: t === "kill" ? 400 : 20, spread: "laser", fire_mode: "semi" }, m), extra[t] ?? {}, { act: { secondary: "alt", reload: "reloadkey", held: "held", timer: "timer" }[t] ?? "fire", aim: ["stick", "return", "expire", "bounce"].includes(t) ? "wall" : "target" });
}

/** Can't be seen in the range, and why. */
const UNSEEN: Record<string, string> = {
  cost: "price", ammo_cost: "price", team: "who may buy it", modes: "which modes sell it", hud: "a picture in the weapon list (the form shows it)", base: "its models, sounds and kick (pickBase below)", class: "picks the gun it's built on (pickBase below)", display: "its name", model_v: "a model (the specs' models are one box)", model_p: "a model", model_w: "a model (the Model tab)", model_item: "a model",
  role: "what bots do with it", part: "whether it's sold", alt_rate: "how often alt fire may be pressed", timer: "how often its timer goes", proj_retarget: "how often homing looks again", proj_spin: "drawn by the stage", penetrate_keep: "the range's wall is too thick to come through", item_time: "how long a power-up lasts", item_stack: "a second power-up while one runs",
};
/** Make no difference here, as in the game: a telefrag with nobody in the way, the lift of a push that
 *  comes from a hit above the middle. */
const SAME = /telefrag=1$|knockback up=/;

const run = (page: Page, list: Row[], all: W[]) =>
  page.evaluate(
    async ([list, all]) => {
      const { RangeSim } = await import(/* @vite-ignore */ "/src/views/tools/range/sim.ts" as string);
      const one = (r: (typeof list)[number], w: unknown, stance: string) => {
        const s = new RangeSim({ w, all: [w, ...all], dist: r.dist ?? 200, stance, aim: r.aim ?? "target", seed: 7 });
        const out: unknown[] = [s.eye().map(Math.round), s.spreadNow(), s.ammo, s.spare, s.walk];
        const acts = r.acts ?? [r.act ?? ((w as { more: Record<string, string> }).more.kind === "item" ? "pickup" : "fire")];
        for (const a of acts) {
          s.act(a);
          for (let i = 0; i < (r.secs ?? 3) * 20; i++) {
            out.push(...s.out.splice(0).map((e: unknown) => JSON.stringify(e)));
            s.advance(0.05);
            if (i % 3 === 0) out.push([s.aura, s.zoom, s.ammo, s.kick.toFixed(2), s.carrying, s.reloading > s.t, s.actors.map((a: { hp: number; pos: number[]; alpha: number; shell: unknown; gravity: number }) => [a.hp.toFixed(1), a.pos.map(Math.round), a.alpha, a.gravity, a.shell]), s.projs.map((p: { pos: number[]; stopped: boolean; mine: number; homing: number; w: { proj_model: string } }) => [p.pos.map(Math.round), p.stopped, p.mine, p.homing, p.w.proj_model])]);
          }
        }
        return JSON.stringify(out).replaceAll(/"name":"[^"]*"/g, "");
      };
      return list.map((r) => one(r, r.a, "still") !== one(r, r.b, r.stance ?? "still"));
    },
    [list, all] as const,
  );

test("every setting that can be seen changes what the range does", async ({ page }) => {
  test.setTimeout(200_000);
  await fakeStudios(page);
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=weapons");
  const same = await run(page, rows, [child]);
  const dead = rows.filter((_, i) => !same[i]).map((r) => {
    const a = r.a as unknown as Record<string, unknown>, b = r.b as unknown as Record<string, unknown>;
    const va = (a.more as Record<string, string>)[r.key] ?? a[r.key], vb = (b.more as Record<string, string>)[r.key] ?? b[r.key];
    return `${r.key}: ${va ?? "-"} -> ${vb ?? "-"}`;
  });
  expect(dead.filter((d) => !SAME.test(d))).toEqual([]);
  // and no setting was forgotten
  const seen = new Set(rows.map((r) => r.key));
  const all = [...schema.keys.map((k) => k.key), "damage", "headshot", "range_mod", "range", "clip", "reserve", "rate", "reload", "recoil", "spread", "spread_deg", "pellets", "pattern", "fire_mode", "burst", "projectile", "proj_speed", "proj_gravity", "proj_model", "effect", "effect_radius", "effect_damage", "speed", "zoom", "cost", "ammo_cost", "team", "modes", "hud", "base", "class", "display", "model_v", "model_p", "model_w", "snd_fire", "snd_reload"];
  expect(all.filter((k) => !seen.has(k) && !UNSEEN[k] && !/^on_(use|pickup)$/.test(k))).toEqual([]);
});

test("a class's settings change what the range does", async ({ page }) => {
  await fakeStudios(page);
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=classes");
  const base = { speed: 1, jump: 1, gravity: 1, knockback: 1, health: 100, armor: 0, helmet: false, abilities: [{ behaviors: "dash", fx: "", key: "flashlight", cd: 5, snd: "" }], triggers: { on_spawn: "heal hps=5 who=self" } as Record<string, string> };
  const table: [string, object, string][] = [
    ["speed", { speed: 1.4 }, "race"], ["jump", { jump: 2 }, "jump"], ["gravity", { gravity: 0.5 }, "jump"], ["knockback", { knockback: 3 }, "shot"], ["health", { health: 250 }, "shot"], ["armor", { armor: 100 }, "shot"], ["helmet", { armor: 100, helmet: true }, "shot"],
    ["ability", { abilities: [{ ...base.abilities[0], behaviors: "jetpack" }] }, "ability1"], ["ability's effects", { abilities: [{ ...base.abilities[0], fx: "ring" }] }, "ability1"], ["ability's sound", { abilities: [{ ...base.abilities[0], snd: "x.wav" }] }, "ability1"], ["trigger", { triggers: { on_spawn: "boost" } }, "trigger_spawn"], ["trigger's effects", { triggers: { ...base.triggers, fx_spawn: "ring" } }, "trigger_spawn"],
  ];
  const ok = await page.evaluate(
    async ([base, table]) => {
      const { RangeSim } = await import(/* @vite-ignore */ "/src/views/tools/range/sim.ts" as string);
      const one = (cls: unknown, act: string) => {
        const s = new RangeSim({ w: null, all: [], dist: 420, stance: "still", aim: "target", seed: 7, cls });
        const out: unknown[] = [];
        s.act(act);
        for (let i = 0; i < 80; i++) {
          out.push(...s.out.splice(0).map((e: unknown) => JSON.stringify(e)), s.actors.map((a: { hp: number; pos: number[] }) => [a.hp.toFixed(1), a.pos.map(Math.round)]));
          s.advance(0.05);
        }
        return JSON.stringify(out);
      };
      return table.map(([, o, act]) => one(base, act) !== one({ ...base, ...o }, act) && one({ ...base, armor: 100 }, "shot") !== one({ ...base, armor: 100, helmet: true }, "shot"));
    },
    [base, table] as const,
  );
  expect(table.filter((_, i) => !ok[i]).map(([k]) => k)).toEqual([]);
});

test("Kind picks the gun it's built on as the app does (weapons.rs pick_base)", async ({ page }) => {
  await fakeStudios(page);
  await page.goto("/tools-dev.html?open=weapons");
  // the app's own table, read from its source
  const rs = readFileSync(new URL("../../src-tauri/src/tools/weapons.rs", import.meta.url), "utf8");
  const bases = [...rs.matchAll(/Base \{ name: "(\w+)", class: "(\w+)", mode: "(\w+)", rate: ([\d.]+), clip: (\d+), ammo_max: (\d+), slot: (\d), speed: ([\d.]+), team: (\d)/g)].map((m) => ({ name: m[1], class: m[2], mode: m[3], rate: Number(m[4]), slot: Number(m[7]), speed: Number(m[8]), team: Number(m[9]) }));
  expect(bases.length).toBe(24);
  const cases: [object, string][] = [
    [{ class: "rifle", fire_mode: "auto", rate: 0.095 }, "ak47"], [{ class: "rifle", fire_mode: "auto", rate: 0.083 }, "famas"], [{ class: "smg", fire_mode: "auto", rate: 0.075 }, "mp5navy"], [{ class: "smg", fire_mode: "burst", rate: 0.065 }, "p90"], [{ class: "shotgun", fire_mode: "pump", rate: 0.9 }, "m3"], [{ class: "shotgun", fire_mode: "semi", rate: 0.25 }, "xm1014"],
    [{ class: "sniper", fire_mode: "bolt", rate: 1.4 }, "awp"], [{ class: "sniper", fire_mode: "bolt", rate: 1.2 }, "scout"], [{ class: "pistol", fire_mode: "semi", rate: 0.3 }, "deagle"], [{ class: "pistol", fire_mode: "semi", rate: 0.12 }, "glock18"], [{ class: "mg", fire_mode: "auto", rate: 0.1 }, "m249"], [{ class: "rifle", fire_mode: "auto", rate: 0.0955, team: "ct" }, "m4a1"], [{ class: "rifle", base: "awp", rate: 0.1 }, "awp"],
  ];
  const got = await page.evaluate(
    async ([bases, cases]) => {
      const { pickBase } = await import(/* @vite-ignore */ "/src/views/tools/weapons/pickBase.ts" as string);
      return cases.map(([o]) => pickBase({ base: "auto", team: "any", fire_mode: "auto", ...o }, bases).base);
    },
    [bases, cases] as const,
  );
  expect(got).toEqual(cases.map(([, b]) => b));
});

test("in the studio: an edit plays by itself, the stance is seen, the camera stays", async ({ page }) => {
  await openSections(page);
  await fakeStudios(page);
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=weapons");
  const view = page.locator(".rg-view");
  await expect(view.locator("canvas")).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".rg-wait")).toHaveCount(0);
  // stance: the eyes' height and the spread
  const stance = page.getByRole("combobox", { name: "Stance", exact: true });
  await expect(view).toHaveAttribute("data-spread", "1.50");
  await stance.selectOption("ducking");
  await expect(view).toHaveAttribute("data-spread", "1.20");
  await expect(view).toHaveAttribute("data-eye", "30");
  await stance.selectOption("air");
  await expect(view).toHaveAttribute("data-spread", "4.50");
  await expect(view).toHaveAttribute("data-eye", "93");
  // an edit: the picture's edge lights and it fires, with the new damage
  // (a typed number is sent on Enter or leaving the box: numberSlider.tsx)
  await page.getByRole("spinbutton", { name: "Damage (number)" }).fill("77");
  await page.getByRole("spinbutton", { name: "Damage (number)" }).press("Enter");
  await expect(page.locator(".rg-frame")).toHaveClass(/rg-edited/);
  await expect(view).toHaveAttribute("data-state", "playing");
  await expect(page.locator(".rg-ammo")).not.toHaveText("30 / 90");
  // a new name isn't one
  await expect(page.locator(".rg-frame")).not.toHaveClass(/rg-edited/);
  await page.getByRole("textbox", { name: "Name", exact: true }).fill("Another name");
  await page.waitForTimeout(900);
  await expect(page.locator(".rg-frame")).not.toHaveClass(/rg-edited/);
  // nothing to change where every shot goes straight
  await page.getByRole("button", { name: "Advanced", exact: true }).click();
  await page.getByRole("button", { name: "Laser", exact: true }).click();
  await expect(stance).toHaveCount(0);
});

test("settings that wait for another say so, with its numbers", async ({ page }) => {
  await fakeStudios(page);
  await page.goto("/tools-dev.html?open=weapons");
  const notes = await page.evaluate(
    async (list) => {
      const { pairNote } = await import(/* @vite-ignore */ "/src/views/tools/weapons/pairs.ts" as string);
      return list.map(([key, w]) => pairNote(w, key)?.k ?? null);
    },
    [
      ...["none", "world", "players", "both"].flatMap((s) => ["0", "4"].map((n) => ["proj_sticky", nade({ proj_sticky: s, proj_bounces: n })] as [string, W])),
      ["proj_bounces", nade({ proj_bounces: "4" })], ["proj_bounces", nade({ proj_bounces: "4", proj_fuse: "2" })], ["proj_fuse", nade({ proj_fuse: "2" })], ["proj_fuse", nade({ proj_fuse: "9", proj_life: "3" })], ["proj_remote", nade({ proj_remote: "1" }, { zoom: 1 })], ["proj_remote", nade({ proj_remote: "1", on_secondary: "dash" })], ["proj_mine", nade({ proj_mine: "90", proj_fuse: "3" })], ["zoom", gun({})], ["proj_split_on", nade({ proj_split: "bit", proj_fuse: "2" })],
    ] as [string, W][],
  );
  expect(notes).toEqual([null, null, null, "bounceStick", null, null, null, "bounceStick", "bounceEnd", "bounceFuse", "fuseHit", "lifeFuse", "remoteZoom", "remoteAlt", "mineFuse", null, "splitFuse"]);
});
