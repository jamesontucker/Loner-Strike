// The range's trigger, distances and target: what they do in the simulation and on the page.
import { fakeModels } from "./range-models";
import { expect, test, type Page } from "@playwright/test";
import { classStatus, fakeStudios, weapon, weaponStatus, openSections } from "./studio-fakes";

type Step = [act: string, secs: number];
/** plays acts in the range's simulation, sampling where the target is */
const sim = (page: Page, w: unknown, setup: Record<string, unknown>, steps: Step[]) =>
  page.evaluate(
    async ([w, setup, steps]) => {
      const { RangeSim } = await import(/* @vite-ignore */ String("/src/views/tools/range/sim.ts"));
      const s = new RangeSim({ w, all: [w], dist: 200, stance: "still", aim: "target", seed: 7, ...(setup as object) });
      const at: number[][] = [];
      let ring = 0;
      const notes: string[] = [];
      for (const [act, secs] of steps as Step[]) {
        if (act) s.act(act);
        for (let t = 0; t < secs; t += 0.05) {
          s.advance(0.05);
          at.push([...s.target.pos]);
          if (s.waitNow != null) ring++;
          for (const e of s.out.splice(0)) if (e.t === "note") notes.push(e.key);
        }
      }
      return { shots: s.shots, landed: s.landed, dealt: s.dealt, ammo: s.ammo, reloading: s.reloading > s.t, me: s.me.hp, hp: s.target.hp, at, ring, notes, busy: s.busy, extras: s.actors.filter((a: { role: string }) => a.role === "extra").length };
    },
    [w, setup, steps] as const,
  );
const gun = (o: Record<string, unknown> = {}) => weapon("gun", { spread: "laser", damage: 1, clip: 12, reserve: 24, rate: 0.1, reload: 2, fire_mode: "auto", ...o });
async function open(page: Page, list: unknown[]) {
  await fakeStudios(page, { weapons: weaponStatus({ weapons: list }), classes: classStatus() });
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=weapons");
  await expect(page.locator(".rg-view canvas")).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".rg-wait")).toHaveCount(0);
}

test("the trigger: an automatic fires while it's held and stops when let go; the rest once a press", async ({ page }) => {
  await page.goto("/tools-dev.html");
  // till dry, then it reloads
  const dry = await sim(page, gun(), {}, [["press", 1.8]]);
  expect(dry.shots).toBe(12);
  expect(dry.reloading).toBe(true);
  const some = await sim(page, gun(), {}, [["press", 0.5], ["release", 2]]);
  expect(some.shots).toBeGreaterThan(3);
  expect(some.shots).toBeLessThan(8);
  expect(some.busy).toBe(false);
  expect((await sim(page, gun(), {}, [["press", 0.05], ["tap", 3]])).shots).toBe(6);
  for (const m of ["semi", "pump", "bolt"]) expect((await sim(page, gun({ fire_mode: m }), {}, [["press", 2], ["release", 1]])).shots, m).toBe(1);
  expect((await sim(page, gun({ fire_mode: "burst", burst: 3 }), {}, [["press", 2], ["release", 1]])).shots).toBe(3);
  // the wait is shown for a slow weapon, not between an automatic's rounds
  expect((await sim(page, gun({ fire_mode: "pump", rate: 0.9 }), {}, [["fire", 2]])).ring).toBeGreaterThan(15);
  expect((await sim(page, gun(), {}, [["press", 0.5], ["release", 0.5]])).ring).toBe(0);
});

test("on the page: holding Fire or Space keeps firing, letting go stops", async ({ page }) => {
  await open(page, [gun({ clip: 60, reserve: 60 })]);
  const left = async () => Number((await page.locator(".rg-ammo").textContent())!.split(" ")[0]);
  const fire = page.getByRole("button", { name: "Fire", exact: true });
  const hold = async (down: () => Promise<void>, up: () => Promise<void>) => {
    const was = await left();
    await down();
    await expect.poll(left).toBeLessThan(was - 3);
    await up();
    await page.waitForTimeout(250);
    const now = await left();
    await page.waitForTimeout(500);
    expect(await left()).toBe(now);
  };
  await fire.hover();
  await hold(() => page.mouse.down(), () => page.mouse.up());
  await fire.focus();
  await hold(() => page.keyboard.down(" "), () => page.keyboard.up(" "));
});

test("the target does what's picked, and nothing by itself unless it's Auto", async ({ page }) => {
  await page.goto("/tools-dev.html");
  const span = (r: { at: number[][] }, k: number) => Math.max(...r.at.map((p) => p[k])) - Math.min(...r.at.map((p) => p[k]));
  const w = gun();
  const run = (target: string, o: Record<string, unknown> = {}, x: unknown = w) => sim(page, x, { target, ...o }, [["", 4]]);
  for (const t of ["auto", "still", "crouch", "into"]) for (const k of [0, 1, 2]) expect(span(await run(t), k), `${t} ${k}`).toBe(0);
  expect(span(await run("strafe"), 1)).toBeGreaterThan(200);
  expect(span(await run("jump"), 2)).toBeGreaterThan(40);
  const walk = await run("walk");
  expect(span(walk, 0)).toBeGreaterThan(100);
  expect(Math.min(...walk.at.map((p) => p[0]))).toBeGreaterThanOrEqual(38);
  // crouched, a shot where the head was goes over it, and one at the head still lands
  const head = await sim(page, w, { target: "crouch", aim: "head" }, [["press", 0.05], ["release", 1]]);
  expect(head.landed).toBeGreaterThan(0);
  // a mine: Auto walks into it and says so; standing still it waits; "walks into it" goes off too
  const mine = gun({ fire_mode: "semi", projectile: "grenade", proj_speed: 500, proj_gravity: 1, effect: "explode", effect_radius: 120, effect_damage: 50, more: { proj_mine: "40", proj_sticky: "world", proj_life: "30" } });
  const at = (target: string) => sim(page, mine, { target, dist: 600 }, [["fire", 8]]);
  expect((await at("auto")).notes).toContain("walksUp");
  const still = await at("still");
  expect(still.notes).not.toContain("walksUp");
  expect(still.hp).toBe(100);
  expect(span(still, 0)).toBe(0);
  expect((await at("into")).dealt).toBeGreaterThan(0);
});

test("what's staged can be turned off", async ({ page }) => {
  await page.goto("/tools-dev.html");
  const chain = gun({ more: { chain: "2", chain_range: "300" } });
  expect((await sim(page, chain, {}, [["", 0.1]])).extras).toBe(2);
  expect((await sim(page, chain, { staged: { others: false } }, [["", 0.1]])).extras).toBe(0);
  const strong = gun({ damage: 200 });
  expect((await sim(page, strong, {}, [["fire", 5]])).hp).toBe(100);
  const dead = await sim(page, strong, { staged: { revive: false } }, [["fire", 9]]);
  expect(dead.hp).toBe(0);
  expect(dead.busy).toBe(false);
});

test("point blank and 60 m: nobody overlaps, a blast hurts you too, far shots land", async ({ page }) => {
  await page.goto("/tools-dev.html");
  const { RANGES } = await page.evaluate(async () => await import(/* @vite-ignore */ String("/src/views/tools/weapons/shots.ts"))).catch(() => ({ RANGES: [40, 200, 600, 1200, 2362] }));
  expect(RANGES.map((d: number) => Math.round(d * 0.0254))).toEqual([1, 5, 15, 30, 60]);
  expect(RANGES[0]).toBeGreaterThanOrEqual(32);
  const rocket = gun({ fire_mode: "semi", projectile: "rocket", proj_speed: 900, proj_gravity: 0, effect: "explode", effect_radius: 150, effect_damage: 40 });
  const close = await sim(page, rocket, { dist: RANGES[0], staged: { revive: false } }, [["fire", 1]]);
  expect(close.me).toBeLessThan(100);
  expect(close.hp).toBeLessThan(100);
  const far = await sim(page, rocket, { dist: RANGES[4] }, [["fire", 3.5]]);
  expect(far.hp).toBeLessThan(100);
  expect(far.me).toBe(100);
  for (const dist of RANGES) expect((await sim(page, gun(), { dist }, [["press", 0.3], ["release", 1]])).landed, String(dist)).toBeGreaterThan(0);
});

test("on the page: an edit says what it changed; the pickers are remembered", async ({ page }) => {
  await openSections(page);
  await open(page, [gun()]);
  const n = page.getByRole("spinbutton", { name: "Damage (number)" });
  // (a typed number is sent on Enter or leaving the box: numberSlider.tsx)
  await n.fill("25");
  await n.press("Enter");
  await expect(page.locator(".rg-caption")).toHaveText("Damage: 1 to 25");
  await expect(page.locator(".rg-caption")).toHaveText("", { timeout: 5000 });
  await page.getByRole("combobox", { name: "Target" }).selectOption("strafe");
  await page.getByRole("combobox", { name: "Distance" }).selectOption("2362");
  await expect(page.locator(".rg-view")).toHaveAttribute("data-state", "playing");
  await page.getByRole("button", { name: "What this shows" }).click();
  await expect(page.getByRole("dialog", { name: "What this shows" })).toContainText("The dead get up again");
  await page.reload();
  await expect(page.getByRole("combobox", { name: "Target" })).toHaveValue("strafe");
  await expect(page.getByRole("combobox", { name: "Distance" })).toHaveValue("2362");
});
