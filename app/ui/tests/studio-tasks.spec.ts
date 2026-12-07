// What someone new does in Weapon Studio and Class Studio, start to finish: starts from a ready-made
// one or one of the game's guns, sees that it isn't in any mode yet, turns it on. Classes are for any
// mode: what only some modes use is folded away at the end.
import { fakeModels } from "./range-models";
import { expect, test, type Page } from "@playwright/test";
import { classStatus, cls, fakeStudios, weapon, weaponStatus } from "./studio-fakes";

async function open(page: Page, studio: string, o: Parameters<typeof fakeStudios>[1] = {}) {
  const sent = await fakeStudios(page, o);
  await fakeModels(page);
  await page.goto(`/tools-dev.html?open=${studio}`);
  await expect(page.getByRole("button", { name: /^New (class|weapon)…/ })).toBeVisible({ timeout: 30_000 });
  return sent;
}
const steps = (page: Page) => page.getByRole("list", { name: "Getting it into the game" }).getByRole("listitem");

test("a first class from an empty studio: start, save, turn it on in a mode of your own", async ({ page }) => {
  const sent = await open(page, "classes", { classes: classStatus({ classes: [], installed: [] }) });
  await expect(page.getByText("Make your first class")).toBeVisible();
  await page.locator('.sk-start [data-starter="scout"]').click();
  await page.getByRole("alertdialog").getByRole("textbox").fill("Speedy Pete");
  await page.getByRole("alertdialog").getByRole("button", { name: "Make" }).click();
  await expect(page.getByRole("option", { name: /Speedy Pete.*speedy_pete/ })).toBeVisible();
  await expect(steps(page).nth(0)).toHaveAttribute("data-done", "false");
  await expect(steps(page).nth(1)).toContainText("players can't pick it yet");
  await expect(page.getByRole("combobox", { name: "Turn it on in…" })).toBeDisabled();
  await steps(page).nth(0).getByRole("button", { name: "Save now" }).click();
  await expect(steps(page).nth(0)).toHaveAttribute("data-done", "true");
  expect((sent.classes[0].classes as { name: string; display: string }[])[0]).toMatchObject({ name: "speedy_pete", display: "Speedy Pete" });
  // a mode made in Game Mode Studio: its graph gets the list too (building it writes the list again)
  const graph = { schema: "loner-strike/graph", version: 4, mode: { id: "mymode", name: "My mode", description: "" }, variables: [], comments: [], nodes: [], edges: [] };
  let saved: { graph: Record<string, unknown> } | null = null;
  await page.route("**/api/tools/studio/graphs", (r) => r.fulfill({ json: { graphs: [{ id: "mymode", name: "My mode", modified: 0, installed: true }] } }));
  await page.route("**/api/tools/studio/graph/mymode", (r) => (r.request().method() === "POST" ? ((saved = r.request().postDataJSON()), r.fulfill({ json: { ok: true } })) : r.fulfill({ json: { graph } })));
  await page.getByRole("combobox", { name: "Turn it on in…" }).selectOption("mymode");
  await expect(steps(page).nth(1)).toHaveAttribute("data-done", "true");
  await expect(steps(page).nth(1)).toContainText("My mode");
  expect(sent.classModes[0]).toMatchObject({ mode: "mymode", pick: "menu", classes: [{ class: "speedy_pete", team: "any" }] });
  expect(saved!.graph).toMatchObject({ mode: { id: "mymode" }, classes: { classes: [{ class: "speedy_pete", team: "any" }] } });
});

test("a class is for any mode: zombie and Jailbreak settings are folded away, unless they're set", async ({ page }) => {
  await open(page, "classes", { classes: classStatus({ classes: [cls("plain", { display: "Plain" }), cls("guard", { display: "Guard", role: "guard" })] }) });
  await page.getByRole("option", { name: /Plain/ }).click();
  const part = page.locator('[data-section="cl-modes"]');
  await expect(part).not.toHaveAttribute("open", "");
  await expect(page.getByRole("group", { name: "Jailbreak" })).toBeHidden();
  await expect(page.locator('[data-section="cl-identity"]')).not.toContainText(/Zombie|Jailbreak/);
  await expect(page.getByText(/Classes work in any mode, including ones you make in Game Mode Studio/)).toBeVisible();
  await page.getByRole("option", { name: /Guard/ }).click();
  await expect(part).toHaveAttribute("open", "");
  await expect(part.locator("summary")).toContainText("Guards");
});

test("a tank for CTs with a double jump: one click each", async ({ page }) => {
  const sent = await open(page, "classes", { classes: classStatus({ classes: [cls("plain", { display: "Plain" })] }) });
  await page.getByRole("button", { name: "Tough" }).click();
  await page.getByRole("group", { name: "Who can pick it" }).getByRole("button", { name: "CTs" }).click();
  await page.locator('[data-section="cl-ability1"] [data-preset="double_jump"]').click();
  await page.locator('[data-section="cl-ability2"] [data-preset="dash"]').click();
  // (a third slot shows, and no more)
  await expect(page.locator('[data-section="cl-ability3"]')).toBeVisible();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.classes.length).toBe(1);
  const c = (sent.classes[0].classes as Record<string, unknown>[])[0];
  expect(c).toMatchObject({ health: 200, armor: 100, helmet: 1, team: "ct", side: "any", role: "any" });
  expect(c.abilities).toMatchObject([{ behaviors: "double_jump jumps=1 up=300", key: "jump_air" }, { behaviors: "dash force=700 up=120", key: "flashlight" }, { behaviors: "" }]);
});

test("a first gun from one of the game's", async ({ page }) => {
  const sent = await open(page, "weapons", { weapons: weaponStatus({ weapons: [], installed: [] }) });
  await expect(page.getByText("Make your first weapon")).toBeVisible();
  await page.getByRole("combobox", { name: /Copy one of the game's guns/ }).selectOption("awp");
  await page.getByRole("alertdialog").getByRole("button", { name: "Make" }).click();
  await expect(page.getByRole("option", { name: /My AWP.*my_awp/ })).toBeVisible();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.weapons.length).toBe(1);
  expect((sent.weapons[0].weapons as unknown[])[0]).toMatchObject({ name: "my_awp", display: "My AWP", base: "awp", class: "sniper", damage: 115, clip: 10, zoom: 2, projectile: "none" });
});

test("chain lightning: every link's beam is drawn, whatever the hit effects", async ({ page }) => {
  await open(page, "weapons");
  const w = weapon("zap", { damage: 20, spread: "laser", fire_mode: "semi", rate: 0.5, more: { chain: "3", chain_range: "400", fx_fire: "light | sparks", fx_trail: "beam color=120,170,255 size=30", fx_hit: "light | sparks count=3 | ring | blood" } });
  const beams = await page.evaluate(async (gun) => {
    const { RangeSim } = await import(/* @vite-ignore */ "/src/views/tools/range/sim.ts" as string);
    const s = new RangeSim({ w: gun, all: [gun], dist: 200, stance: "still", aim: "target", seed: 7 });
    s.act("fire");
    const out: { t: string; fx?: { kind: string }; at: number[]; to: number[] }[] = [];
    for (let i = 0; i < 10; i++) {
      out.push(...s.out.splice(0));
      s.advance(0.02);
    }
    return { links: out.filter((e) => e.t === "fx" && e.fx!.kind === "beam").map((e) => [e.at, e.to]), hits: out.filter((e) => e.t === "hit").length, fx: out.filter((e) => e.t === "fx").length };
  }, w);
  // the shot and three links, each from where the last one ended; the other effects still capped at 6
  expect(beams.hits).toBe(4);
  expect(beams.links.length).toBe(4);
  expect(beams.links[2][0]).toEqual(beams.links[1][1]);
  expect(beams.links[3][0]).toEqual(beams.links[2][1]);
  expect(beams.fx).toBeLessThanOrEqual(4 + 6);
});
