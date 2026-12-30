// The range's measurements: every number drawn is what the simulation then does.
import { fakeModels } from "./range-models";
import { expect, test, type Page } from "@playwright/test";
import { advanced, classStatus, cls, fakeStudios, slot, weapon, weaponStatus, openSections } from "./studio-fakes";

const gun = (o: Record<string, unknown> = {}) => weapon("gun", { spread: "laser", damage: 40, clip: 30, reserve: 90, rate: 0.1, fire_mode: "semi", range_mod: 0.7, range: 8192, headshot: 4, recoil: 0, ...o });
/** what's said for a setup with everything on, and what really happens when it fires */
const both = (page: Page, w: unknown, setup: Record<string, unknown> = {}, act = "fire") =>
  page.evaluate(
    async ([w, setup, act]) => {
      const { RangeSim } = await import(/* @vite-ignore */ String("/src/views/tools/range/sim.ts"));
      const { measure } = await import(/* @vite-ignore */ String("/src/views/tools/range/measure.ts"));
      const full = { w, all: w ? [w] : [], dist: 600, stance: "still", aim: "target", seed: 7, target: "still", ...(setup as object) };
      const said: Record<string, Record<string, string | number>> = {};
      const m = measure(new RangeSim(full), () => true, (k: string, v: Record<string, string | number> = {}) => {
        said[k] ??= v;
        return k;
      });
      const s = new RangeSim(full);
      s.act(act);
      const r = { blastAt: -1, blastR: 0, blastX: 0, hits: [] as { n: number; part: string }[], bounces: 0, top: 0, targetFar: 0 };
      const home = [...s.target.pos];
      for (let t = 0; t < 4; t += 0.01) {
        s.advance(0.01);
        for (const e of s.out.splice(0)) {
          if (e.t === "blast" && r.blastAt < 0) [r.blastAt, r.blastR, r.blastX] = [s.t, e.r, e.at[0]];
          if (e.t === "hit") r.hits.push({ n: e.n, part: e.part });
          if (e.t === "said" && e.key === "bounce") r.bounces++;
        }
        r.top = Math.max(r.top, s.me.pos[2]);
        if (s.target.hp > 0) r.targetFar = Math.max(r.targetFar, Math.abs(s.target.pos[0] - home[0]));
      }
      return { said, keys: m.says.map((x: { text: string }) => x.text) as string[], marks: m.marks.length as number, bad: m.marks.some((k: { pts: number[][] }) => k.pts.flat().some((v) => !Number.isFinite(v))), r };
    },
    [w, setup, act] as const,
  );
const M = 0.0254;

test("a gun's: the distance, the damage there, how far it reaches, the hit areas", async ({ page }) => {
  await page.goto("/tools-dev.html");
  const { said, r, bad, keys } = await both(page, gun(), { dist: 1200 });
  expect(bad).toBe(false);
  expect(said.dist).toEqual({ m: "30.5", u: 1200 });
  const chest = r.hits.find((h) => h.part === "chest")!;
  expect(Math.abs(Number(said.damageHere.n) - chest.n)).toBeLessThan(1);
  expect(Number(said["part.head"].x)).toBe(4);
  // half the damage, where the rule says
  expect(40 * Math.pow(0.7, Number(said.damageBand.m) / M / 500)).toBeCloseTo(Number(said.damageBand.n), 0);
  // what doesn't apply isn't drawn
  for (const k of ["spread", "hits", "goesOff", "edge", "maxReach"]) expect(keys).not.toContain(k);
  const short = await both(page, gun({ range: 300 }), { dist: 600 });
  expect(short.said.maxReach.m).toBe("7.6");
  expect(short.said.damageHere.n).toBe(0);
  expect(short.r.hits).toEqual([]);
  const wide = await both(page, gun({ spread: "cone", spread_deg: 4 }), { stance: "moving" });
  expect(wide.said.spread.deg).toBe("6.4");
});

test("a projectile's: when and where it goes off, its blast, its bounces", async ({ page }) => {
  await page.goto("/tools-dev.html");
  const rocket = await both(page, gun({ projectile: "rocket", proj_speed: 900, proj_gravity: 0.3, effect: "explode", effect_radius: 150, effect_damage: 80 }));
  expect(Number(rocket.said.goesOff.secs)).toBeCloseTo(rocket.r.blastAt, 1);
  expect(Math.abs(Number(rocket.said.goesOff.m) - (rocket.r.blastX - 16) * M)).toBeLessThan(0.3);
  expect(Number(rocket.said.edge.m)).toBeCloseTo(rocket.r.blastR * M, 1);
  expect(rocket.said.damage.n).toBe(80);
  const nade = await both(page, gun({ projectile: "grenade", proj_speed: 700, proj_gravity: 1, effect: "explode", effect_radius: 120, effect_damage: 60, more: { proj_bounces: "3", proj_fuse: "2", proj_elastic: "0.5" } }), { aim: "floor" });
  expect(nade.r.bounces).toBeGreaterThan(0);
  expect(nade.keys.filter((k) => k === "bounce").length).toBe(nade.r.bounces);
  expect(Number(nade.said.goesOff.secs)).toBeCloseTo(nade.r.blastAt, 1);
});

test("pushes: how far and how high", async ({ page }) => {
  await page.goto("/tools-dev.html");
  const push = await both(page, gun({ damage: 5, more: { on_hit: "knockback force=600 up=200" } }));
  expect(Math.abs(Number(push.said.theyMove.m) - push.r.targetFar * M)).toBeLessThan(0.3);
  const kit = { speed: 1, jump: 1.5, gravity: 0.8, knockback: 1, health: 100, abilities: [{ behaviors: "aura hps=10 time=5 radius=200", fx: "", key: "use", cd: 5, snd: "" }], triggers: {} };
  const jump = await both(page, null, { cls: kit }, "jump");
  expect(Math.abs(Number(jump.said.youMove.up) - jump.r.top * M)).toBeLessThan(0.1);
});

test("on the page: switched on they're drawn and follow an edit, switched off they're gone; a setting in hand shows its own", async ({ page }) => {
  await openSections(page);
  await advanced(page);
  await fakeStudios(page, { weapons: weaponStatus({ weapons: [gun({ spread: "cone", spread_deg: 2 })] }), classes: classStatus({ classes: [cls("scout", { abilities: [slot("use")] })] }) });
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=weapons");
  await expect(page.locator(".rg-view canvas")).toBeVisible({ timeout: 30_000 });
  const says = page.locator(".rg-view");
  await expect(page.locator(".rg-say")).toHaveCount(0);
  await page.getByRole("button", { name: "View", exact: true }).click();
  const pop = page.getByRole("dialog", { name: "View" });
  await pop.getByLabel("All measurements").check();
  await expect(says).toHaveAttribute("data-says", /Spread 2°/);
  await expect(page.locator(".rg-read")).toContainText("Distance: 5.1 m");
  await page.keyboard.press("Escape");
  // (a typed number is sent on Enter or leaving the box, numberSlider.tsx; Enter keeps it in hand)
  await page.getByRole("spinbutton", { name: "Cone (number)", exact: true }).fill("5");
  await page.getByRole("spinbutton", { name: "Cone (number)", exact: true }).press("Enter");
  await expect(says).toHaveAttribute("data-says", /Spread 5°/);
  // no two words over each other
  const boxes = await page.locator(".rg-say:not([hidden])").evaluateAll((l) => l.map((e) => e.getBoundingClientRect()).map((r) => [r.left, r.top, r.right, r.bottom]));
  expect(boxes.length).toBeGreaterThan(2);
  for (const [i, a] of boxes.entries()) for (const b of boxes.slice(i + 1)) expect(a[0] >= b[2] || b[0] >= a[2] || a[1] + 1 >= b[3] || b[1] + 1 >= a[3]).toBe(true);
  await page.getByRole("button", { name: "View", exact: true }).click();
  await pop.getByLabel("All measurements").uncheck();
  await page.keyboard.press("Escape");
  await expect(page.locator(".rg-say, .rg-read")).toHaveCount(0);
  await page.getByRole("spinbutton", { name: "Cone (number)", exact: true }).focus();
  await expect(says).toHaveAttribute("data-says", /^Spread 5°/);
  await page.getByRole("spinbutton", { name: "Cone (number)", exact: true }).blur();
  await expect(page.locator(".rg-say")).toHaveCount(0);
});
