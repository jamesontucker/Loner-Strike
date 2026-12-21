// Getting around the studios: Back and the breadcrumbs always go somewhere (asking first about unsaved
// edits), the Modes tabs are steps that keep what's unsaved, a new weapon starts simple and Automatic, the
// save bar is at the window's bottom under a short page, the range's sound is muted and stays so, and Game
// Mode Studio keeps weapons' logic apart from modes. Routes faked: it runs with Vite alone.
import { expect, test, type Page } from "@playwright/test";
import { fakeModels } from "./range-models";
import { cls, classStatus, fakeStudios, weapon, weaponStatus } from "./studio-fakes";

async function open(page: Page, at: string, o: Parameters<typeof fakeStudios>[1] = {}) {
  const sent = await fakeStudios(page, o);
  await fakeModels(page);
  await page.goto(`/tools-dev.html?open=${at}`);
  return sent;
}
const part = (page: Page, name: string) => page.getByRole("group", { name: "Part", exact: true }).getByRole("button", { name, exact: true });
const crumbs = (page: Page) => page.locator(".tools-crumbs");
const back = (page: Page) => crumbs(page).getByRole("button", { name: "Back" });
const bar = (page: Page) => page.locator(".tl-actionbar");
const overview = (page: Page) => expect(page.locator(".tools-cards").first()).toBeVisible();

for (const [tool, label, tab] of [["weapons", "Weapon Studio", "Weapons & items"], ["classes", "Class Studio", "Classes"]] as const) {
  test(`${label}: Back and the breadcrumb leave the Modes tab, and what's unsaved stays`, async ({ page }, info) => {
    await open(page, tool);
    const modes = page.getByTestId("studio-modes");
    for (const leave of [back(page), crumbs(page).getByRole("button", { name: label })]) {
      await part(page, "Modes").click();
      await modes.getByRole("option", { name: /Classic/ }).click();
      await modes.locator(".ws-add").click();
      await page.getByRole("dialog").getByRole("checkbox").first().click();
      await page.getByRole("dialog").getByRole("button", { name: "Done" }).click();
      await page.screenshot({ path: info.outputPath("modes.png") });
      await leave.click();
      await expect(modes).toHaveCount(0);
      await expect(part(page, tab)).toHaveAttribute("aria-pressed", "true");
      await expect(page.locator(".sheet")).toHaveCount(0);
    }
    // (checked, then unchecked again)
    await expect(bar(page)).toContainText("No unsaved changes");
    await page.goBack();
    await expect(modes).toBeVisible();
    // opened again on the tab it was left on, with nothing before it
    await page.evaluate(() => history.replaceState(null, ""));
    await page.reload();
    await expect(modes).toBeVisible();
    await back(page).click();
    await expect(modes).toHaveCount(0);
  });

  test(`${label}: its breadcrumb does what Back does, and asks first`, async ({ page }) => {
    await open(page, tool);
    const edit = async () => {
      if (tool === "weapons") await page.locator('[data-section="look"]').getByRole("textbox").fill("Changed");
      else await page.getByRole("textbox", { name: "Name", exact: true }).fill("Changed");
      await expect(bar(page)).toContainText("Unsaved changes");
    };
    const crumb = crumbs(page).getByRole("button", { name: label });
    await edit();
    for (const go of [crumb, back(page)]) {
      await go.click();
      const ask = page.locator(".sheet");
      await expect(ask).toContainText(/without saving/i);
      await ask.getByRole("button", { name: "Cancel" }).click();
      await expect(ask).toHaveCount(0);
      await expect(bar(page)).toContainText("Unsaved changes");
    }
    await crumb.click();
    await page.locator(".sheet").getByRole("button", { name: "Leave", exact: true }).click();
    await overview(page);
  });
}

const CREATURE = {
  name: "tank", base: "brute", display: "Tank", category: "infected", hp: 900, speed: 200, walk_speed: 80, aggression: 1, detect_radius: 1200, detect_fov: 160, hearing: 1,
  attack: "melee", damage: 30, attack_range: 64, attack_rate: 1, attack_delay: 0.4, spread: 3, flee_hp: 0, behaviour: "wander", radius: 400, target: "nearest", hates: "all",
  respawn: 0, corpse_time: 8, moves: true, friendly: false, flee_home: true, frags: 1, money: 0, model: "models/zombie.mdl", skin: 0, body: 0, scale: 1,
  hull_min: [-16, -16, 0], hull_max: [16, 16, 72], glow: [0, 0, 0], fallback_glow: [40, 140, 20], blood: "red", anim: ["", "", "", "", "", ""], snd: ["", "", "", "", "", "", ""],
  enrage_below: 0, enrage_speed: 1.35, enrage_damage: 1.3, enrage_anim: 1.25, tier2_skin: -1, tier2_body: -1, tier2_hp: 1, tier3_skin: -1, tier3_body: -1, tier3_hp: 1,
  drops: "lsw:gb7_medkit 50", resist: "explosive 0.5",
};

test("Creature Studio and a Game Mode Studio mode: the breadcrumb goes back too", async ({ page }) => {
  await open(page, "creatures");
  await page.route("**/api/tools/creatures", (r) => r.fulfill({ json: { game: "Counter-Strike", file: "x", exists: true, installed: [], problems: [], templates: [], placed: [], types: [{ ...CREATURE, builtin: false, inFile: true, set: [], skipped: false, summary: "" }], limits: { ranges: [], categories: ["infected"], behaviours: ["idle", "wander", "patrol", "guard", "chase", "flee"], attacks: ["none", "melee", "ranged"], targets: ["nearest"], maxTypes: 64, maxDisplay: 47, maxName: 31 } } }));
  await page.reload();
  await expect(crumbs(page).locator(".here")).toHaveText("Tank", { timeout: 20_000 });
  await crumbs(page).getByRole("button", { name: "Creature Studio" }).click();
  await overview(page);

  await page.route("**/api/tools/studio/validate", (r) => r.fulfill({ json: { problems: [] } }));
  await page.route("**/api/tools/studio/graphs", (r) => r.fulfill({ json: { graphs: [] } }));
  await page.route("**/api/tools/studio/graph/mymode", (r) => r.fulfill({ json: { graph: { schema: "loner-strike/graph", version: 4, mode: { id: "mymode", name: "My mode", description: "", weapon: "rifle" }, variables: [], comments: [], nodes: [], edges: [] } } }));
  await page.goto("/tools-dev.html?open=studio:mymode");
  await expect(crumbs(page).locator(".here")).toHaveText("My mode", { timeout: 20_000 });
  await crumbs(page).getByRole("button", { name: "Game Mode Studio" }).click();
  await expect(page.getByTestId("studio-examples")).toBeVisible();
});

test("a new weapon from a template that names its gun keeps it, till its kind changes", async ({ page }) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
  const sent = await open(page, "weapons", { weapons: weaponStatus({ weapons: [], templates: [weapon("translocator", { display: "Translocator", base: "deagle", class: "pistol", fire_mode: "semi", rate: 0.6, more: { on_secondary: "teleport telefrag=1" } })] }) });
  await page.getByRole("button", { name: /New weapon/ }).first().click();
  await page.locator(".sheet").last().locator('[data-starter="translocator"]').click();
  await page.locator('[data-section="look"]').getByRole("textbox").fill("Mine");
  await expect(page.locator(".sk-head h3")).toHaveText("Mine");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => (sent.weapons[0]?.weapons as { name: string; base: string }[] | undefined)?.map((w) => w.base)).toEqual(["deagle"]);
  await page.getByRole("group", { name: "Kind" }).getByRole("button", { name: /Shotgun/ }).click();
  await page.getByRole("button", { name: "Advanced", exact: true }).click();
  await page.locator('[data-section="files"] summary').click();
  await expect(page.getByRole("combobox", { name: "Works like" })).toHaveValue("auto");
});

test("a new weapon: only its name and kind are open, and Works like is Automatic", async ({ page }, info) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
  const sent = await open(page, "weapons", { weapons: weaponStatus({ weapons: [weapon("old", { display: "Old one", base: "deagle", class: "pistol" })], templates: [weapon("hook", { display: "Hook", base: "deagle", class: "pistol", projectile: "bolt", more: { on_stick: "grapple speed=900 time=4", fx_fire: "smoke count=2" } })] }) });
  const opened = () => page.locator(".ws-traits details[open]").evaluateAll((d) => d.map((x) => x.getAttribute("data-section")));
  const like = page.getByRole("combobox", { name: "Works like" });
  // (one opened before doesn't open in a new weapon)
  await page.locator('[data-section="damage"] summary').click();
  expect(await opened()).toEqual(["look", "damage"]);
  await page.getByRole("button", { name: /New weapon/ }).click();
  await page.locator('[data-starter="hook"]').click();
  await page.locator('[data-section="look"]').getByRole("textbox").fill("Mine");
  await expect(page.locator(".sk-head h3")).toHaveText("Mine");
  await page.waitForTimeout(500);
  expect(await opened()).toEqual(["look"]);
  await page.screenshot({ path: info.outputPath("new-weapon.png") });
  await expect(page.locator('[data-section="look"]')).toContainText(/Looks like the (USP|Deagle|Desert)/);
  await page.getByRole("group", { name: "Kind" }).getByRole("button", { name: /Shotgun/ }).click();
  await expect(page.locator('[data-section="look"]')).toContainText("Looks like the M3");
  await page.getByRole("button", { name: "Advanced", exact: true }).click();
  await page.locator('[data-section="files"] summary').click();
  await expect(like).toHaveValue("auto");
  // your saved ones are as they were
  await page.getByRole("option", { name: /Old one/ }).click();
  await expect(like).toHaveValue("deagle");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => (sent.weapons[0]?.weapons as { name: string; base: string }[] | undefined)?.map((w) => [w.name, w.base])).toEqual([["old", "deagle"], ["mine", "auto"]]);
});

test("the save bar is at the window's bottom, on a short page and a long one", async ({ page }, info) => {
  await open(page, "weapons", { weapons: weaponStatus({ weapons: [weapon("rifle")], installed: [] }) });
  await expect(part(page, "Modes")).toBeVisible();
  const size = page.viewportSize()!;
  const low = async (what: string) => {
    await page.waitForTimeout(400);
    const b = (await bar(page).boundingBox())!;
    expect(Math.abs(b.y + b.height - page.viewportSize()!.height), what).toBeLessThanOrEqual(1);
    await page.screenshot({ path: info.outputPath(`bar-${what}.png`) });
  };
  for (const [w, h] of [[size.width, size.height], [1920, 1400], [800, 600]]) {
    await page.setViewportSize({ width: w, height: h });
    await page.goto("/tools-dev.html?open=weapons");
    await part(page, "Weapons & items").click();
    await expect(page.locator(".ws-traits")).toBeVisible({ timeout: 20_000 });
    await low(`weapon-${w}`);
    await part(page, "Modes").click();
    await low(`weapon-modes-${w}`);
    await page.goto("/tools-dev.html?open=classes");
    await part(page, "Classes").click();
    await expect(page.locator(".cl-tabs")).toBeVisible({ timeout: 20_000 });
    await low(`class-${w}`);
    await part(page, "Modes").click();
    await low(`class-modes-${w}`);
  }
});

test("the range is muted in both studios, and stays muted", async ({ page }, info) => {
  await page.addInitScript(() => {
    const w = window as unknown as { heard: number; AudioContext?: unknown };
    w.heard = 0;
    if (typeof AudioContext === "undefined") {
      // (Playwright's WebKit on Windows has no Web Audio at all; the Mac app's WebKit has it. A stand-in with
      // what the range's SoundPlayer uses, so mute is checked there too: every start() is a sound heard)
      class Node { connect<T>(n: T) { return n; } disconnect() {} }
      class Source extends Node { buffer: unknown = null; onended: (() => void) | null = null; start() { w.heard++; } stop() {} }
      class Gain extends Node { gain = { value: 1 }; }
      class Ctx {
        state = "running";
        sampleRate = 22050;
        destination = new Node();
        async resume() {}
        createBuffer(channels: number, length: number, sampleRate: number) { return { numberOfChannels: channels, length, sampleRate, duration: length / sampleRate }; }
        async decodeAudioData() { return this.createBuffer(1, 4000, 22050); }
        createBufferSource() { return new Source(); }
        createGain() { return new Gain(); }
      }
      w.AudioContext = Ctx;
      return;
    }
    AudioContext.prototype.decodeAudioData = async function () {
      return this.createBuffer(1, 4000, 22050);
    } as typeof AudioContext.prototype.decodeAudioData;
    const start = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (...a: []) {
      w.heard++;
      return start.apply(this, a);
    };
  });
  await open(page, "weapons");
  await page.route("**/api/tools/**sound**", (r) => r.fulfill({ body: "x" }));
  const heard = () => page.evaluate(() => (window as unknown as { heard: number }).heard);
  const fire = async () => {
    await page.getByRole("button", { name: "Fire", exact: true }).click();
    await page.waitForTimeout(1200);
  };
  await expect(page.locator(".rg-view canvas")).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".rg-wait")).toHaveCount(0);
  await fire();
  expect(await heard()).toBeGreaterThan(0);
  await page.getByRole("button", { name: "Mute the sounds" }).click();
  await page.screenshot({ path: info.outputPath("muted-weapon.png") });
  const was = await heard();
  await fire();
  expect(await heard()).toBe(was);
  await page.goto("/tools-dev.html?open=classes");
  await page.locator('[data-tab="abilities"]').click();
  await expect(page.getByRole("button", { name: "Turn the sounds on" })).toBeVisible({ timeout: 30_000 });
  await page.waitForTimeout(800);
  await page.screenshot({ path: info.outputPath("muted-class.png") });
});

test("a weapon added to a mode says how to get it in the game", async ({ page }, info) => {
  await open(page, "weapons", { weapons: weaponStatus({ weapons: [weapon("pump", { display: "Pump" })] }) });
  await page.getByRole("button", { name: "Add to modes…" }).click();
  await page.getByRole("dialog").getByRole("checkbox", { name: "Classic" }).check();
  await page.getByRole("dialog").getByRole("button", { name: "Done" }).click();
  await expect(page.locator(".sk-how")).toHaveText("In the game, say /weapons to buy it.");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.locator(".toast")).toContainText("players type /weapons to buy it");
  await page.screenshot({ path: info.outputPath("how-to-buy.png") });
});

test("Class Studio's Modes tab: off until added, and one's own limit doesn't keep it out", async ({ page }, info) => {
  const sent = await open(page, "classes", { classes: classStatus({ classes: [cls("scout", { display: "Scout", modes: "classic" })], installed: [] }) });
  await part(page, "Modes").click();
  const modes = page.getByTestId("studio-modes");
  await modes.getByRole("option", { name: /My mode/ }).click();
  await expect(modes).toContainText("No classes in this mode.");
  await modes.getByRole("button", { name: "Add classes…" }).click();
  await page.getByRole("dialog").getByRole("checkbox", { name: "Scout" }).check();
  await page.getByRole("dialog").getByRole("button", { name: "Done" }).click();
  await expect(modes).toContainText("Players say /class to pick one of these. (once you save)");
  expect(sent.classModes).toEqual([]);
  await page.waitForTimeout(400);
  await page.screenshot({ path: info.outputPath("class-in-mode.png") });
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.classModes.length).toBe(1);
  expect(sent.classModes[0]).toMatchObject({ mode: "mymode", pick: "menu", classes: [{ class: "scout", team: "any" }] });
  expect((sent.classes[0].classes as { modes: string }[])[0].modes).toBe("classic mymode");
});

test("Game Mode Studio keeps weapons' logic apart from the modes", async ({ page }, info) => {
  await fakeStudios(page);
  const g = (id: string, name: string, weapon: string) => ({ id, name, description: "", nodes: 4, modified: 1765000000, installed: !weapon, weapon });
  await page.route("**/api/tools/studio/graphs", (r) => r.fulfill({ json: { graphs: [g("arena", "Arena", ""), g("lsw_rifle", "Field rifle logic", "rifle"), g("gun", "Gun race", "")] } }));
  await page.route("**/api/tools/studio/validate", (r) => r.fulfill({ json: { problems: [] } }));
  await page.route("**/api/tools/studio/graph/lsw_rifle", (r) => r.fulfill({ json: { graph: { schema: "loner-strike/graph", version: 4, mode: { id: "lsw_rifle", name: "Field rifle logic", description: "", weapon: "rifle" }, variables: [], comments: [], nodes: [{ id: "n1", type: "wpn.on_hit", pos: { x: 80, y: 80 }, params: { name: "rifle" } }], edges: [] } } }));
  let played = 0;
  await page.route("**/api/tools/studio/playtest", (r) => (played++, r.fulfill({ json: {} })));
  await page.goto("/tools-dev.html?open=studio");
  const logic = page.getByTestId("studio-weapon-graphs");
  await expect(page.getByTestId("studio-your-modes").locator(".st-mode-card strong")).toHaveText(["Arena", "Gun race"], { timeout: 20_000 });
  await expect(logic.locator(".st-mode-card strong")).toHaveText(["Field rifle logic"]);
  await expect(logic.locator(".st-tag")).toHaveText("Weapon: rifle");
  await logic.getByRole("button", { name: "More for Field rifle logic" }).click();
  await expect(logic.getByRole("menuitem")).toHaveText(["Open in Weapon Studio", "Delete…"]);
  await page.keyboard.press("Escape");
  await page.screenshot({ path: info.outputPath("weapon-logic.png") });
  // it can't be played (F5) or shared as a mode
  await logic.getByRole("button", { name: "Open Field rifle logic" }).click();
  await expect(page.getByTestId("studio-weapon-logic")).toBeVisible();
  await page.locator(".st-toolbar").click({ position: { x: 2, y: 2 } });
  await page.keyboard.press("F5");
  await page.waitForTimeout(600);
  expect(played).toBe(0);
  await page.goto("/tools-dev.html?open=community:publish");
  await page.getByRole("group", { name: "Community" }).getByRole("button", { name: "Publish" }).click();
  await page.getByRole("button", { name: "Game mode", exact: true }).click();
  await expect(page.locator(".tl-map", { hasText: "Arena" })).toBeVisible();
  await expect(page.getByText("Field rifle logic")).toHaveCount(0);
});

test("both studios have the same save bar, and Duplicate and Remove beside the name: Remove asks, and waits for Save", async ({ page }, info) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
  const sent = await open(page, "weapons");
  for (const [tool, key, name] of [["weapons", "weapons", "Field rifle"], ["classes", "classes", "Scout"]] as const) {
    if (tool === "classes") await page.goto("/tools-dev.html?open=classes");
    const button = (n: string) => bar(page).getByRole("button", { name: n, exact: true });
    const here = crumbs(page).locator(".here");
    await expect(here).toHaveText(name, { timeout: 20_000 });
    await expect(bar(page).getByRole("button")).toHaveText(["Publish…", "Send to servers…", /More/, "Save"]);
    await page.waitForTimeout(1500);
    await page.screenshot({ path: info.outputPath(`same-${tool}.png`) });
    await bar(page).getByRole("button", { name: "More" }).click();
    await expect(page.getByRole("menuitem").first()).toContainText("Export");
    await page.screenshot({ path: info.outputPath(`same-${tool}-more.png`) });
    await page.keyboard.press("Escape");
    // asked first, and Undo changes brings it back
    const ask = page.locator(".sheet");
    await page.locator(".sk-own").getByRole("button", { name: /^Remove / }).click();
    await expect(ask).toContainText(`Remove ${name}?`);
    await expect(ask).toContainText("once you press Save");
    await page.screenshot({ path: info.outputPath(`same-${tool}-ask.png`) });
    await ask.getByRole("button", { name: "Cancel" }).click();
    await expect(here).toHaveText(name);
    const del = async () => {
      await page.locator(".sk-own").getByRole("button", { name: /^Remove / }).click();
      await ask.getByRole("button", { name: "Remove" }).click();
      await expect(here).not.toHaveText(name);
    };
    await del();
    await page.screenshot({ path: info.outputPath(`same-${tool}-unsaved.png`) });
    expect(sent[key]).toEqual([]);
    await button("Undo changes").click();
    await expect(here).toHaveText(name);
    await expect(bar(page)).toContainText("No unsaved changes");
    // a copy that was never saved can't come back: it says so
    await page.locator(".sk-own").getByRole("button", { name: /^Duplicate / }).click();
    await page.locator(".sk-own").getByRole("button", { name: /^Remove / }).click();
    await expect(ask).toContainText("never saved");
    await ask.getByRole("button", { name: "Remove" }).click();
    await expect(bar(page)).toContainText("No unsaved changes");
    // the Modes tab: the bar, with nothing to delete
    await part(page, "Modes").click();
    await expect(button("Save")).toBeVisible();
    await expect(page.locator(".sk-own").getByRole("button", { name: /^Remove / })).toHaveCount(0);
    await part(page, tool === "weapons" ? "Weapons & items" : "Classes").click();
    if (tool === "weapons") await page.getByRole("option", { name }).click();
    else {
      const card = page.getByRole("option", { name }).first();
      if (!(await card.isVisible())) await page.locator(".cl-switch").click();
      await card.click();
    }
    await del();
    await button("Save").click();
    await expect.poll(() => (sent[key][0]?.[key] as { display: string }[] | undefined)?.some((x) => x.display === name)).toBe(false);
  }
});

test("Class Studio has its save bar before there's a class too", async ({ page }) => {
  await open(page, "classes", { classes: classStatus({ classes: [], installed: [] }) });
  await expect(bar(page).getByRole("button", { name: "Save", exact: true })).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".sk-own").getByRole("button", { name: /^Remove / })).toHaveCount(0);
});

test("adding to a mode is the same in both studios: four clicks, or from the toast of one just saved", async ({ page }, info) => {
  for (const [tool, name, how] of [["weapons", "Solo", "In the game, say /weapons to buy it."], ["classes", "Solo", "In the game, say /class to pick it."]] as const) {
    const sent = await open(page, tool, { weapons: weaponStatus({ weapons: [weapon("solo", { display: name })], installed: [] }), classes: classStatus({ classes: [cls("solo", { display: name })], installed: [] }) });
    const head = page.locator(tool === "weapons" ? ".sk-head" : ".cl-head"), line = page.locator(".sk-how"), sheet = page.getByRole("dialog", { name: "Which modes have Solo?" });
    const key = tool === "weapons" ? "weaponModes" : "classModes";
    const chip = head.locator(".sk-state"), done = sheet.getByRole("button", { name: "Done" });
    await expect(line).toHaveText("Not in any mode yet. Players can't use it until you add it.", { timeout: 20_000 });
    await expect(chip).toHaveText("Off");
    await page.waitForTimeout(1200);
    await page.screenshot({ path: info.outputPath(`add-${tool}-1.png`) });
    // 1
    await head.getByRole("button", { name: "Add to modes…" }).click();
    await expect(sheet.getByRole("combobox")).toHaveCount(0);
    // 2 (its settings come under it)
    await sheet.getByRole("checkbox", { name: "Classic" }).check();
    await expect(sheet.getByRole("combobox")).toHaveCount(2);
    await page.waitForTimeout(400);
    await page.screenshot({ path: info.outputPath(`add-${tool}-2.png`) });
    // 3
    await done.click();
    await expect(chip).toHaveText("On in Classic (once you save)");
    await expect(line).toHaveText(how);
    expect(sent[key]).toEqual([]);
    // 4
    await page.getByRole("button", { name: "Save", exact: true }).click();
    await expect.poll(() => sent[key].length).toBe(1);
    await expect(chip).toHaveText("On in Classic");
    await expect(page.locator(".toast", { hasText: "Solo is in." })).toBeVisible();
    await page.waitForTimeout(400);
    await page.screenshot({ path: info.outputPath(`add-${tool}-3.png`) });
    // the chip opens the same thing; its settings there
    await chip.click();
    await sheet.getByRole("combobox").last().selectOption("ct");
    if (tool === "classes") await sheet.getByRole("combobox", { name: "How players get a class in Classic" }).selectOption("team");
    await done.click();
    await page.getByRole("button", { name: "Save", exact: true }).click();
    await expect.poll(() => sent[key][1]).toMatchObject(tool === "weapons" ? { mode: "classic", offers: [{ weapon: "solo", team: "ct" }] } : { mode: "classic", pick: "team", when: "spawn", classes: [{ class: "solo", team: "ct" }] });
    // a new one saved in no mode: the toast has the way there
    await page.locator(".sk-own").getByRole("button", { name: /^Duplicate / }).click();
    await page.getByRole("button", { name: "Save", exact: true }).click();
    const toast = page.locator(".toast", { hasText: "not in any mode yet" });
    await expect(toast).toBeVisible();
    await page.waitForTimeout(500);
    await page.screenshot({ path: info.outputPath(`add-${tool}-4.png`) });
    await toast.getByRole("button", { name: "Add to modes…" }).click();
    await expect(page.getByRole("dialog", { name: /Which modes have My Solo/ })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
  }
});

test("a new weapon is made at once, like a class: a card or a blank one, named in the form", async ({ page }, info) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
  const sent = await open(page, "weapons");
  await page.getByRole("button", { name: /New weapon/ }).click();
  const sheet = page.getByRole("dialog");
  await expect(sheet.locator(".sk-card").last()).toContainText("A blank gun");
  await page.waitForTimeout(400);
  await page.screenshot({ path: info.outputPath("new-weapon-cards.png") });
  await sheet.locator('[data-starter="_blank"]').click();
  await expect(page.locator(".sheet")).toHaveCount(0);
  await expect(page.locator(".sk-head h3")).toHaveText("My weapon");
  // typed straight away, without a pause in it
  await page.keyboard.type("Big Boomer");
  await expect(page.locator(".sk-head h3")).toHaveText("Big Boomer");
  await page.getByRole("button", { name: "Add to modes…" }).click();
  await page.getByRole("dialog").getByRole("checkbox", { name: "Classic" }).check();
  await page.getByRole("dialog").getByRole("button", { name: "Done" }).click();
  // (renamed before it's saved: the mode has it by its new name)
  await page.locator('[data-section="look"]').getByRole("textbox").fill("Little Boomer");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.weaponModes.length).toBe(1);
  expect((sent.weapons[0].weapons as { name: string; display: string; base: string }[]).at(-1)).toMatchObject({ name: "little_boomer", display: "Little Boomer" });
  expect(sent.weaponModes[0]).toMatchObject({ mode: "classic", offers: [{ weapon: "little_boomer" }] });
  // saved: its name in files stays
  await page.locator('[data-section="look"]').getByRole("textbox").fill("Other");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => (sent.weapons[1]?.weapons as { name: string }[] | undefined)?.at(-1)?.name).toBe("little_boomer");
});

test("a narrow window keeps the range beside the form, with the weapons behind a button", async ({ page }, info) => {
  await open(page, "weapons");
  for (const [w, h] of [[1440, 900], [1180, 760], [1024, 680], [900, 640], [800, 600], [390, 800]]) {
    await page.setViewportSize({ width: w, height: h });
    await expect(page.locator(".rg-view")).toBeVisible({ timeout: 30_000 });
    await page.waitForTimeout(700);
    await page.screenshot({ path: info.outputPath(`narrow-${w}.png`) });
    expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(0);
    const show = (await page.locator(".ws-show").boundingBox())!, form = (await page.locator(".ws-traits").boundingBox())!;
    if (w > 820) expect(form.x).toBeGreaterThanOrEqual(show.x + show.width);
    const out = await page.locator(".ws-show, .ws-traits, .ws-head").evaluateAll((l) => l.filter((e) => e.scrollWidth > e.clientWidth + 1).map((e) => e.className));
    expect(out, String(w)).toEqual([]);
  }
  await page.setViewportSize({ width: 1024, height: 680 });
  await page.locator(".ws-switch").first().click();
  await page.getByRole("dialog").getByRole("option", { name: /Pump shotgun/ }).click();
  await expect(page.locator(".ws-switch strong")).toHaveText("Pump shotgun");
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("Basics and Advanced: remembered, and what's set in Advanced is a line in Basics", async ({ page }, info) => {
  await page.route("**/api/tools/studio/graphs", (r) => r.fulfill({ json: { graphs: [] } }));
  await open(page, "weapons", { weapons: weaponStatus({ weapons: [weapon("plain", { display: "Plain" }), weapon("odd", { display: "Odd", model_v: "models/v_x.mdl", more: { on_hit: "slow time=2 factor=0.5", fx_hit: "sparks" } })], installed: [] }) });
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
  const sections = () => page.locator(".ws-traits details").evaluateAll((d) => d.map((x) => x.getAttribute("data-section")));
  await expect(page.locator(".ws-traits")).toBeVisible({ timeout: 20_000 });
  expect(await sections()).toEqual(["look", "projectile", "damage", "ammo", "firing", "buying"]);
  await expect(page.locator(".ws-also")).toHaveCount(0);
  await page.getByRole("option", { name: /Odd/ }).click();
  await expect(page.locator(".ws-also button")).toHaveText([/Models, sounds, icon.*1 set/, /Lights, sparks and smoke.*1 set/, /Special powers.*1 set/]);
  await page.waitForTimeout(800);
  await page.screenshot({ path: info.outputPath("basics.png") });
  await page.locator(".ws-also button", { hasText: "Special powers" }).click();
  await expect(page.locator('[data-section="behaviors"]')).toHaveAttribute("open", "");
  expect(await sections()).toEqual(["spread", "files", "kind", "effects", "hitscan", "behaviors", "logic"]);
  await page.waitForTimeout(400);
  await page.screenshot({ path: info.outputPath("advanced.png") });
  await page.reload();
  await expect(page.locator('[data-section="spread"]')).toBeVisible({ timeout: 20_000 });
});

for (const tool of ["weapons", "classes"] as const)
  test(`${tool}: Cmd/Ctrl+S saves, and leaving can save first`, async ({ page }, info) => {
    const sent = await open(page, tool);
    const box = tool === "weapons" ? page.locator('[data-section="look"]').getByRole("textbox") : page.getByRole("textbox", { name: "Name", exact: true });
    await box.fill("One");
    await box.press("ControlOrMeta+s");
    await expect.poll(() => sent[tool].length).toBe(1);
    await expect(bar(page)).toContainText("Saved");
    // nothing to save: nothing sent
    await box.press("ControlOrMeta+s");
    await page.waitForTimeout(300);
    expect(sent[tool]).toHaveLength(1);
    await box.fill("Two");
    await back(page).click();
    const ask = page.getByRole("alertdialog");
    await expect(ask.getByRole("button")).toHaveText(["Cancel", "Leave", "Save and leave"]);
    await page.waitForTimeout(300);
    await page.screenshot({ path: info.outputPath(`leave-${tool}.png`) });
    // it couldn't be saved: still here
    await page.route(`**/api/tools/${tool}/save`, (r) => r.fulfill({ json: { error: "The disk is full." } }));
    await ask.getByRole("button", { name: "Save and leave" }).click();
    await expect(ask).toContainText("Your changes are still here.");
    await page.unroute(`**/api/tools/${tool}/save`);
    await page.route(`**/api/tools/${tool}/save`, (r) => (sent[tool].push(r.request().postDataJSON()), r.fulfill({ json: { ok: true, status: { ...(tool === "weapons" ? weaponStatus() : classStatus()), [tool]: r.request().postDataJSON()[tool] } } })));
    await ask.getByRole("button", { name: "Save and leave" }).click();
    await overview(page);
    expect((sent[tool][1][tool] as { display: string }[])[0].display).toBe("Two");
  });

test("a weapon's way to its logic graph asks about what's unsaved", async ({ page }) => {
  await open(page, "weapons");
  await page.route("**/api/tools/studio/graph/lsw_rifle", (r) => (r.request().method() === "POST" ? r.fulfill({ json: { ok: true } }) : r.fulfill({ status: 404, json: {} })));
  await page.locator('[data-section="look"]').getByRole("textbox").fill("Changed");
  await page.getByRole("button", { name: "Advanced", exact: true }).click();
  await page.locator('[data-section="logic"] summary').click();
  await page.getByRole("button", { name: "Edit in Game Mode Studio" }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText(/without saving/i);
  await ask.getByRole("button", { name: "Cancel" }).click();
  await expect(bar(page)).toContainText("Unsaved changes");
});
