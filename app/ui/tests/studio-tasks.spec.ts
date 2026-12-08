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
  await expect(page.locator(studio === "classes" ? ".cl-first, .cl-tabs" : ".ws-grid").first()).toBeVisible({ timeout: 30_000 });
  return sent;
}
const tab = (page: Page, name: string) => page.getByRole("tab", { name }).click();

test("a first class from an empty studio: name it, put it in a mode of your own, play it", async ({ page }) => {
  const sent = await open(page, "classes", { classes: classStatus({ classes: [], installed: [] }) });
  await expect(page.getByText("A class is a kind of player")).toBeVisible();
  await page.locator('[data-starter="scout"]').click();
  await page.keyboard.type("Speedy Pete");
  await expect(page.getByText("Not in any mode yet")).toBeVisible();
  // a mode made in Game Mode Studio: its graph gets the list too (building it writes the list again)
  const graph = { schema: "loner-strike/graph", version: 4, mode: { id: "mymode", name: "My mode", description: "" }, variables: [], comments: [], nodes: [], edges: [] };
  let saved: { graph: Record<string, unknown> } | null = null;
  await page.route("**/api/tools/studio/graphs", (r) => r.fulfill({ json: { graphs: [{ id: "mymode", name: "My mode", modified: 0, installed: true }] } }));
  await page.route("**/api/tools/studio/graph/mymode", (r) => (r.request().method() === "POST" ? ((saved = r.request().postDataJSON()), r.fulfill({ json: { ok: true } })) : r.fulfill({ json: { graph } })));
  await tab(page, "Who");
  await page.getByRole("button", { name: "Add to modes…" }).first().click();
  await page.getByRole("dialog").getByRole("checkbox", { name: "My mode" }).check();
  await page.getByRole("dialog").getByRole("button", { name: "Done" }).click();
  await expect(page.getByText(/Everyone can pick it in My mode\. \(once you save\)/)).toBeVisible();
  expect(sent.classes).toEqual([]);
  // renamed before it's ever saved: the mode has it by its new name
  await tab(page, "Look");
  await page.getByRole("textbox", { name: "Name", exact: true }).fill("Speedy Pete Jr");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.classModes.length).toBe(1);
  await expect(page.getByText("On in My mode")).toBeVisible();
  expect((sent.classes[0].classes as { name: string; display: string }[])[0]).toMatchObject({ name: "speedy_pete_jr", display: "Speedy Pete Jr" });
  expect(sent.classModes[0]).toMatchObject({ mode: "mymode", pick: "menu", classes: [{ class: "speedy_pete_jr", team: "any" }] });
  await expect.poll(() => saved?.graph).toMatchObject({ mode: { id: "mymode" }, classes: { classes: [{ class: "speedy_pete_jr", team: "any" }] } });
  // Play it: in the mode it's on in
  const launched: unknown[] = [];
  await page.route("**/api/app/launch", (r) => (launched.push(r.request().postDataJSON()), r.fulfill({ json: { ok: true } })));
  await page.getByRole("button", { name: "Play it" }).click();
  await expect(page.getByRole("dialog").getByRole("combobox", { name: "Game mode" })).toHaveValue("mymode");
  await page.getByRole("button", { name: "Start the game" }).click();
  await expect.poll(() => launched).toEqual([{ mode: "mymode", lang: "en" }]);
});

test("Play it saves, turns it on in the mode picked and starts the game, all in one", async ({ page }) => {
  const sent = await open(page, "classes", { classes: classStatus({ classes: [], installed: [] }) });
  await page.locator('[data-starter="scout"]').click();
  const launched: unknown[] = [];
  await page.route("**/api/app/launch", (r) => (launched.push(r.request().postDataJSON()), r.fulfill({ json: { ok: true } })));
  await page.getByRole("button", { name: "Save and play" }).click();
  await page.getByRole("button", { name: "Start the game" }).click();
  await expect.poll(() => launched).toEqual([{ mode: "classic", lang: "en" }]);
  expect(sent.classes).toHaveLength(1);
  expect(sent.classModes[0]).toMatchObject({ mode: "classic", classes: [{ class: "my_scout", team: "any" }] });
});

test("Play it: the running game's class at once, or a restart once it's been changed", async ({ page }) => {
  await open(page, "classes", { classes: classStatus({ classes: [cls("plain", { display: "Plain" })] }), live: { running: true, plugin: true, classes: ["plain"] } });
  const tried: unknown[] = [], launched: unknown[] = [];
  await page.route("**/api/tools/classes/try", (r) => (tried.push(r.request().postDataJSON()), r.fulfill({ json: { ok: true } })));
  await page.route("**/api/app/launch", (r) => (launched.push(r.request().postDataJSON()), r.fulfill({ json: { ok: true } })));
  await page.getByRole("button", { name: "Play it" }).click();
  await expect(page.getByText("You're Plain now.")).toBeVisible();
  expect(tried).toEqual([{ name: "plain" }]);
  await tab(page, "Stats");
  await page.getByRole("button", { name: "Tough" }).click();
  await page.getByRole("button", { name: "Save and play" }).click();
  await page.getByRole("button", { name: "Restart the game" }).click();
  await expect.poll(() => launched).toEqual([{ mode: "classic", lang: "en", restart: true }]);
});

test("a class is for any mode: zombie and Jailbreak settings are folded away", async ({ page }) => {
  await open(page, "classes", { classes: classStatus({ classes: [cls("plain", { display: "Plain" }), cls("guard", { display: "Guard", role: "guard" })] }) });
  for (const t of ["Look", "Stats", "Weapons", "Abilities"]) {
    await tab(page, t);
    await expect(page.getByRole("tabpanel")).not.toContainText(/Zombie|Jailbreak/i);
  }
  await tab(page, "Who");
  await expect(page.getByRole("group", { name: "In Jailbreak" })).toHaveCount(0);
  const guard = page.getByRole("option", { name: /Guard/ });
  if (!(await guard.isVisible())) await page.locator(".cl-switch").click();
  await guard.click();
  await expect(page.locator(".cl-more > summary").last()).toContainText("Guards");
});

test("a tank for CTs with a double jump: one click each", async ({ page }) => {
  const sent = await open(page, "classes", { classes: classStatus({ classes: [cls("plain", { display: "Plain" })] }) });
  await tab(page, "Stats");
  await page.getByRole("button", { name: "Tough" }).click();
  await tab(page, "Who");
  await page.getByRole("group", { name: "Who can pick it" }).getByRole("button", { name: "CTs" }).click();
  await tab(page, "Abilities");
  for (const [n, p] of [[1, "double_jump"], [2, "dash"]]) {
    await page.locator(`[data-slot="${n}"]`).click();
    await page.locator(`[data-preset="${p}"]`).click();
  }
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.classes.length).toBe(1);
  const c = (sent.classes[0].classes as Record<string, unknown>[])[0];
  expect(c).toMatchObject({ health: 200, armor: 100, helmet: 1, team: "ct", side: "any", role: "any" });
  expect(c.abilities).toMatchObject([{ behaviors: "double_jump jumps=1 up=300", key: "jump_air" }, { behaviors: "dash force=700 up=120", key: "flashlight" }, { behaviors: "" }]);
});

test("someone can't pick it: the reasons, in a line and one by one", async ({ page }) => {
  await open(page, "classes", { classes: classStatus({ classes: [cls("tank", { display: "Tank", team: "ct", limit: 2 })] }), live: { running: true, plugin: true, classes: [] } });
  await tab(page, "Who");
  await expect(page.getByText("CTs can pick it in Deathmatch.")).toBeVisible();
  await page.getByText("Someone can't pick it?").click();
  const list = page.locator(".cl-checks");
  for (const t of ["It's on in Deathmatch.", "It's saved.", "Only CTs can pick it.", "Only 2 players on each team can have it.", "Your running game gets it with the next map."]) await expect(list).toContainText(t);
  await expect(page.locator(".sk-how").filter({ hasText: "/class" })).toBeVisible();
});

test("a first gun from one of the game's", async ({ page }) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
  const sent = await open(page, "weapons", { weapons: weaponStatus({ weapons: [], installed: [] }) });
  await expect(page.getByText("Make your first weapon")).toBeVisible();
  await page.getByRole("combobox", { name: /Copy one of the game's guns/ }).selectOption("awp");
  await expect(page.getByRole("option", { name: /My AWP/ })).toBeVisible();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.weapons.length).toBe(1);
  expect((sent.weapons[0].weapons as unknown[])[0]).toMatchObject({ name: "my_awp", display: "My AWP", base: "auto", class: "sniper", damage: 115, clip: 10, zoom: 2, projectile: "none" });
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

test("a weapon is off until it's added to a mode: several at once, fine-tuned, and the Modes tab shows what's on", async ({ page }) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
  const sent = await open(page, "weapons", { live: { running: false } });
  // a mode of your own comes first
  await page.route("**/api/tools/studio/graphs", (r) => r.fulfill({ json: { graphs: [{ id: "mymode", name: "My mode", modified: 0, installed: true }] } }));
  let graph: { graph: { weapons: unknown } } | null = null;
  await page.route("**/api/tools/studio/graph/mymode", (r) => (r.request().method() === "POST" ? ((graph = r.request().postDataJSON()), r.fulfill({ json: { ok: true } })) : r.fulfill({ json: { graph: { schema: "loner-strike/graph", version: 4, mode: { id: "mymode", name: "My mode", description: "" }, variables: [], comments: [], nodes: [], edges: [] } } })));
  // (the page reads your modes as it opens)
  await page.reload();
  await page.locator("button.cs-item").nth(1).click();
  const head = page.locator(".sk-head");
  await expect(page.locator(".sk-how")).toContainText("Not in any mode yet");
  await head.getByRole("button", { name: "Add to modes…" }).first().click();
  const sheet = page.getByRole("dialog");
  await expect(sheet.getByRole("checkbox").first()).not.toBeChecked();
  await expect(sheet.locator(".ps-row").first()).toContainText("My mode");
  await sheet.getByRole("checkbox", { name: "My mode" }).check();
  await sheet.getByRole("checkbox", { name: "Classic" }).check();
  await sheet.getByRole("spinbutton", { name: /Classic/ }).fill("1200");
  await sheet.getByRole("button", { name: "Done" }).click();
  // nothing is kept until Save, and it says so
  await expect(head).toContainText("On in 2 modes (once you save)");
  expect(sent.weaponModes).toEqual([]);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(head).not.toContainText("once you save");
  await expect(head).toContainText("On in 2 modes");
  await expect(head.getByRole("button", { name: "Play it" })).toBeVisible();
  expect(sent.weaponModes).toEqual(expect.arrayContaining([expect.objectContaining({ mode: "classic", offers: [{ weapon: "pump", price: 1200, team: null, give: "buy" }] }), expect.objectContaining({ mode: "mymode", offers: [{ weapon: "pump", price: null, team: null, give: "buy" }] })]));
  expect(graph!.graph.weapons).toEqual([{ weapon: "pump", price: null, team: null, give: "buy" }]);
  // its modes open the same thing; taking it out of one
  await head.getByRole("button", { name: "On in 2 modes" }).click();
  await sheet.getByRole("checkbox", { name: "My mode" }).uncheck();
  await sheet.getByRole("button", { name: "Done" }).click();
  await expect(head).toContainText("On in Classic (once you save)");
  // the Modes tab: what's on, and nothing else; more added from a list
  await page.getByRole("button", { name: "Modes", exact: true }).click();
  await page.getByRole("option", { name: /Classic/ }).click();
  await expect(page.locator(".ws-offers tr")).toHaveCount(1);
  await page.getByRole("option", { name: /My mode/ }).click();
  await expect(page.getByText("No custom weapons in this mode.")).toBeVisible();
  await page.getByRole("button", { name: "Add weapons…" }).click();
  await sheet.getByRole("checkbox", { name: /Medkit/ }).check();
  await sheet.getByRole("button", { name: "Done" }).click();
  await expect(page.locator(".ws-offers tr")).toHaveCount(1);
  await expect(page.getByText("buy these. (once you save)")).toBeVisible();
  // what saves first says so
  await expect(page.getByRole("button", { name: "Save and send to servers…" })).toBeVisible();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.weaponModes[sent.weaponModes.length - 1]).toMatchObject({ mode: "mymode", offers: [{ weapon: "medkit", give: "buy" }] });
});

test("a weapon's Play it is the class's: saves, turns it on in the mode picked and starts the game", async ({ page }) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
  const sent = await open(page, "weapons", { weapons: weaponStatus({ installed: [] }), live: { running: false } });
  await page.locator("button.cs-item").nth(1).click();
  await page.locator('[data-section="look"]').getByRole("textbox").fill("Boom");
  const launched: unknown[] = [];
  await page.route("**/api/app/launch", (r) => (launched.push(r.request().postDataJSON()), r.fulfill({ json: { ok: true } })));
  await page.getByRole("button", { name: "Save and play" }).click();
  const sheet = page.getByRole("dialog", { name: "Play Boom" });
  await expect(sheet).toContainText("This also turns it on in Classic");
  await expect(sheet).toContainText("say /weapons to buy it");
  await sheet.getByRole("button", { name: "Start the game" }).click();
  await expect.poll(() => launched).toEqual([{ mode: "classic", lang: "en" }]);
  expect(sent.weapons).toHaveLength(1);
  expect(sent.weaponModes[0]).toMatchObject({ mode: "classic", offers: [{ weapon: "pump", give: "buy" }] });
});

test("a weapon's Play it: in your hands at once, or a restart once it's been changed", async ({ page }) => {
  await open(page, "weapons", { live: { running: true, plugin: true, weapons: ["rifle"] } });
  const given: unknown[] = [];
  await page.route("**/api/tools/weapons/give", (r) => (given.push(r.request().postDataJSON()), r.fulfill({ json: { ok: true } })));
  await page.getByRole("button", { name: "Play it" }).click();
  await expect(page.getByText("It's in your hands in the game.")).toBeVisible();
  expect(given).toEqual([{ name: "rifle" }]);
  await page.locator('[data-section="look"]').getByRole("textbox").fill("Other");
  await page.getByRole("button", { name: "Save and play" }).click();
  await expect(page.getByRole("button", { name: "Restart the game" })).toBeVisible();
  await page.getByRole("button", { name: "Get it without restarting" }).click();
  await expect.poll(() => given.length).toBe(2);
});
