// Class Studio (docs/CLASSES.md, docs/notes/CLASS-STUDIO.md): make a class with a custom weapon
// and an ability and save it, the player-model check (missing hit groups are errors, missing
// animations notes), the charts, a mode's class list, Send to servers, the publish page and Remix, and an uninstall the app
// refuses because something still uses the class. Every route is faked (the shapes are
// tools/classes.rs, classviz.rs, classsend.rs and classkind.rs), so it runs with Vite alone.
// Screenshots of every view in test-results/ at both window sizes.
import { fakeModels } from "./range-models";
import { expect, test, type Page, type Route } from "@playwright/test";
import schema from "./weapons-layer.schema.json" with { type: "json" };

const json = (r: Route, body: unknown) => r.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });
const noErrors = (page: Page) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  return errors;
};
const noWiderThanWindow = async (page: Page) => expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(1);

const slot = (key: string, more: Record<string, unknown> = {}) => ({ behaviors: "", name: "", key, cd: 10, uses: 0, snd: "", fx: "", bot: "fight", ...more });
const cls = (name: string, more: Record<string, unknown> = {}) => ({
  name, display: name, desc: "", model: "", model_t: "", model_ct: "", team: "any", side: "any", role: "any", health: 100, armor: 0, helmet: 0, speed: 1, gravity: 1, jump: 1, knockback: 1,
  weapons: "", strip: 0, allow: "", forbid: "", abilities: [slot("flashlight"), slot("nightvision"), slot("spray")], low_health: 30, timer: 10, limit: 0, bot: "assault", modes: "", snd_pick: "", triggers: {},
  summary: "100 health", ...more,
});
const SCOUT = cls("scout", {
  display: "Scout", desc: "Fast and light.", model: "broken", model_ct: "nohands", health: 90, speed: 1.15, jump: 1.2, gravity: 0.9, weapons: "knife usp",
  abilities: [slot("flashlight", { behaviors: "dash force=700 up=120", name: "Dash", cd: 6, bot: "move" }), slot("jump_air", { behaviors: "double_jump jumps=1 up=300", name: "Double jump", cd: 1 }), slot("spray")],
  triggers: { on_timer: "heal hps=5 who=self" }, summary: "90 health, 115% speed, Dash (flashlight, 6 s)",
});
const TANK = cls("tank", { display: "Tank", health: 200, armor: 100, helmet: 1, speed: 0.85, knockback: 0.4, summary: "200 health, 100 armor and helmet" });
const NINJA = { ...cls("gb42_ninja", { display: "Ninja", summary: "Quiet." }), from: "mod-42" };
const LIMITS = {
  ranges: [
    { key: "health", min: 1, max: 10000, whole: true }, { key: "armor", min: 0, max: 255, whole: true }, { key: "speed", min: 0.3, max: 2, whole: false }, { key: "gravity", min: 0.1, max: 3, whole: false },
    { key: "jump", min: 0.5, max: 3, whole: false }, { key: "knockback", min: 0, max: 5, whole: false }, { key: "low_health", min: 1, max: 100, whole: true }, { key: "timer", min: 1, max: 300, whole: false }, { key: "limit", min: 0, max: 32, whole: true },
  ],
  abilityRanges: [{ key: "cd", min: 0, max: 300, whole: false }, { key: "uses", min: 0, max: 100, whole: true }],
  teams: ["any", "t", "ct"], sides: ["any", "human", "zombie"], roles: ["any", "guard", "prisoner"], bots: ["assault", "support", "sniper", "scout", "tank", "stealth"],
  abilityKeys: ["flashlight", "nightvision", "spray", "use_hold", "jump_air", "passive"], abilityBots: ["fight", "escape", "move", "heal", "support", "never"], slotKeys: ["flashlight", "nightvision", "spray"],
  triggers: ["spawn", "kill", "hurt", "hit", "low_health", "death", "timer"], weaponClasses: ["pistol", "smg", "shotgun", "rifle", "sniper", "mg", "grenade"], stockItems: ["knife", "hegrenade", "flashbang", "smokegrenade", "c4"],
  picks: ["menu", "team", "random", "forced"], whens: ["spawn", "round"], changes: ["next", "now"], minCd: 0.5, maxClasses: 32, maxName: 24, maxDisplay: 31, maxDesc: 63, maxWeapons: 8, maxAbilities: 3, maxTriggers: 8, maxList: 4,
  layer: schema,
};
const status = (classes = [SCOUT, TANK]) => ({
  game: "Counter-Strike", server: false, file: "addons/amxmodx/configs/gamemodes/classes.ini", exists: true, classes, installed: [NINJA], problems: [],
  templates: [SCOUT, cls("medic", { display: "Medic" })], weapons: [{ name: "plasma", display: "Plasma rifle", item: false, class: "rifle" }], limits: LIMITS,
});
const stats = (name: string, display: string, k: number) => ({
  name, display, health: 100 * k, armor: 0, helmet: false, speedKnife: 250 * k, speedRifle: 221 * k, ehp: 100 * k, jumpHeight: 45 * k, airTime: 0.67, knockback: 1, gravity: 1,
  ehpByWeapon: ["ak47", "m4a1", "awp", "deagle", "usp", "mp5navy", "m3", "knife"].map((w) => ({ weapon: w, pierce: 1, ehp: 100 * k })),
});
const VIZ = {
  stats: stats("scout", "Scout", 1.15), compare: [stats("stock", "Stock player", 1), stats("tank", "Tank", 0.85)],
  summary: "Scout runs 287.5 with a knife (stock 250), takes 115 damage from a rifle to go down (stock 100, 1.15×), jumps 60 units (stock 45).",
  timeline: {
    secs: 60, timer: [10, 20, 30, 40, 50, 60], triggers: ["timer"],
    abilities: [
      { slot: 1, name: "Dash", key: "flashlight", passive: false, cd: 6, activeTime: 0, limit: 0, uses: [0, 6, 12, 18, 24, 30, 36, 42, 48, 54], active: [], cooldown: [0, 6, 12, 18, 24, 30, 36, 42, 48, 54].map((t) => ({ from: t, to: t + 6 })), count: 10 },
      { slot: 2, name: "Shield", key: "nightvision", passive: false, cd: 20, activeTime: 4, limit: 2, uses: [0, 20], active: [{ from: 0, to: 4 }, { from: 20, to: 24 }], cooldown: [{ from: 0, to: 20 }, { from: 20, to: 40 }], count: 2 },
    ],
  },
};

async function fake(page: Page) {
  const seen: Record<string, unknown[]> = { save: [], modes: [], send: [], remix: [], publish: [], uninstall: [] };
  let current = [SCOUT, TANK];
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/classes", (r) => json(r, status(current)));
  await page.route("**/api/tools/classes/check", (r) => json(r, { problems: [], classes: [] }));
  await page.route("**/api/tools/classes/live", (r) => json(r, { running: false, message: "Your game isn't running a map." }));
  await page.route("**/api/tools/classes/viz", (r) => json(r, VIZ));
  await page.route("**/api/tools/classes/save", async (r) => {
    const b = r.request().postDataJSON() as { classes: ReturnType<typeof cls>[] };
    seen.save.push(b);
    await new Promise((ok) => setTimeout(ok, 400));
    current = b.classes.map((c) => ({ ...c, summary: "saved" }));
    return json(r, { ok: true, changed: true, message: "Saved 3 classes.", status: status(current) });
  });
  await page.route("**/api/tools/classes/model-check", (r) => {
    const m = (r.request().postDataJSON() as { model: string }).model;
    const path = `models/player/${m}/${m}.mdl`;
    if (m === "broken")
      return json(r, {
        model: m, path, found: true, from: "game", hitGroups: [3, 4, 5, 6, 7], missingGroups: ["head", "chest"], sequences: 20, missingSequences: ["ref_aim_knife"],
        problems: [
          { at: "", field: "model", text: `${path} has no hitboxes for: head, chest. Shots there wouldn't count (headshots wouldn't work): use a player model with the player's hitboxes.`, error: true },
          { at: "", field: "model", text: `${path} doesn't have the animations ref_aim_knife: those show the stock pose.`, error: false },
        ],
      });
    if (m === "nohands")
      return json(r, { model: m, path, found: true, from: "game", hitGroups: [1, 2, 3, 4, 5, 6, 7], missingGroups: [], sequences: 60, missingSequences: ["crouch_aim_c4"], problems: [{ at: "", field: "model", text: `${path} doesn't have the animations crouch_aim_c4: those show the stock pose.`, error: false }] });
    return json(r, { model: m, path, found: true, from: "game", hitGroups: [1, 2, 3, 4, 5, 6, 7], missingGroups: [], sequences: 90, missingSequences: [], problems: [] });
  });
  await page.route("**/api/tools/creatures/model?**", (r) => {
    const path = new URL(r.request().url()).searchParams.get("models") ?? "";
    return json(r, { report: { candidates: [{ path, found: true, kind: "custom", note: "" }], picked: 0, standIn: false }, model: { folder: "cstrike", path }, picks: [], sequences: [] });
  });
  await page.route("**/api/tools/creatures/models", (r) => json(r, { models: [{ path: "models/player/broken/broken.mdl", folder: "cstrike", kind: "custom", note: "", group: "player", size: 1 }, { path: "models/player/gign/gign.mdl", folder: "cstrike", kind: "game", note: "", group: "player", size: 1 }] }));
  await page.route("**/api/tools/assets/**", (r) => r.fulfill({ status: 404, body: "" }));
  await page.route("**/api/tools/weapons/names", (r) => json(r, { weapons: [{ name: "plasma", display: "Plasma rifle" }] }));
  // modes
  let modes = {
    modes: [
      { id: "classic", name: "Classic", own: false, pick: "menu", when: "spawn", change: "next", classes: [] },
      { id: "deathmatch", name: "Deathmatch", own: true, pick: "random", when: "spawn", change: "now", classes: [{ class: "tank", team: "ct" }] },
    ],
    classes: [{ name: "scout", display: "Scout", team: "any" }, { name: "tank", display: "Tank", team: "any" }], picks: ["menu", "team", "random", "forced"], whens: ["spawn", "round"], changes: ["next", "now"],
  };
  await page.route("**/api/tools/classes/modes", (r) => json(r, modes));
  await page.route("**/api/tools/classes/modes/save", async (r) => {
    const b = r.request().postDataJSON() as { mode: string; pick: string; when: string; change: string; classes: { class: string; team: string }[] };
    seen.modes.push(b);
    await new Promise((ok) => setTimeout(ok, 400));
    modes = { ...modes, modes: modes.modes.map((m) => (m.id === b.mode ? { ...m, own: true, pick: b.pick, when: b.when, change: b.change, classes: b.classes as never[] } : m)) };
    return json(r, { ok: true, changed: true, message: "Saved Classic's classes.", status: modes });
  });
  // send
  await page.route("**/api/tools/classes/servers", (r) =>
    json(r, { servers: [{ id: "s1", name: "My pub", remote: false, game: "cstrike", sameGame: true, classes: [{ name: "scout", state: "changed" }] }] }),
  );
  await page.route("**/api/tools/classes/send-preview**", (r) => json(r, { servers: [{ id: "s1", name: "My pub", plan: "p", modes: [] }] }));
  await page.route("**/api/tools/classes/send", async (r) => {
    seen.send.push(r.request().postDataJSON());
    await new Promise((ok) => setTimeout(ok, 400));
    return json(r, { ok: true, message: "Sent to 1 server.", results: [{ id: "s1", name: "My pub", ok: true, sent: ["scout"], weapons: ["plasma"], kept: [], skipped: [] }] });
  });
  // share and remix
  await page.route("**/api/tools/community/publish-class/scout", (r) => {
    if (r.request().method() === "GET") return json(r, { name: "scout", display: "Scout", includes: ["models/player/broken/broken.mdl"], weapons: ["plasma"], declared: [], blockers: [], remixOf: null, member: 31337 });
    seen.publish.push(r.request().postDataJSON());
    return json(r, {
      package: { file: "jo.scout-class-loner-strike.zip", size: 2048, md5: "abc", sha256: "", contents: ["classes/classes.ini"], screenshots: [], warnings: [], item: { kind: "class", name: "Scout" } },
      form: { submitUrl: "https://gamebanana.com/mods/add", game: "Counter-Strike 1.6", category: "Skins > Players", title: "Scout", text: "A class", tag: { title: "Software Used", value: "LonerStrike" }, file: "jo.scout-class-loner-strike.zip", md5: "abc" },
    });
  });
  await page.route("**/api/tools/community/remix-class", async (r) => {
    seen.remix.push(r.request().postDataJSON());
    await new Promise((ok) => setTimeout(ok, 300));
    current = [...current, cls("ninja", { display: "Ninja" })];
    return json(r, { ok: true, name: "ninja", message: "Made ninja, your own copy of gb42_ninja. Share it when you've made it yours." });
  });
  return seen;
}

const tab = (page: Page, name: string) => page.getByRole("tab", { name }).click();
const menu = async (page: Page, item: string) => {
  // (Send to servers has a button of its own in the bar)
  if (/send/i.test(item)) return page.locator(".tl-actionbar").getByRole("button", { name: item }).click();
  await page.locator(".tl-actionbar").getByRole("button", { name: "More" }).click();
  await page.getByRole("menuitem", { name: item }).click();
};
const pick = async (page: Page, name: RegExp) => {
  const card = page.getByRole("option", { name }).first();
  // (a small window has the cards behind the class's own button)
  if (!(await card.isVisible())) await page.locator(".cl-switch").click();
  await card.click();
};
const ready = (page: Page) => expect(page.getByRole("tablist", { name: "Steps" })).toBeVisible({ timeout: 20_000 });

test("make a class with a custom weapon and an ability, and save it", async ({ page }, info) => {
  const errors = noErrors(page);
  const seen = await fake(page);
  await page.goto("/tools-dev.html?open=classes");
  await ready(page);
  await page.screenshot({ path: info.outputPath("classes-list.png") });
  const fresh = page.getByRole("button", { name: "+ New class" });
  if (!(await fresh.isVisible())) await page.locator(".cl-switch").click();
  await fresh.click();
  await page.locator('[data-starter="_blank"]').click();
  // it's there at once, its name ready to be typed
  await expect(page.getByRole("textbox", { name: "Name", exact: true })).toBeFocused();
  // a custom weapon to start with
  await tab(page, "Weapons");
  await page.getByRole("button", { name: "+ Add a weapon" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Plasma rifle" }).click();
  await expect(page.locator(".cl-loadout li")).toHaveText(/Plasma rifle\s*Yours/);
  // a dash on the flashlight key
  await tab(page, "Abilities");
  await page.locator('[data-slot="1"]').click();
  await page.locator('[data-preset="dash"]').click();
  const slot1 = page.locator('[data-slot="1"]');
  await expect(slot1).toContainText("F, the flashlight key");
  await expect(slot1).toContainText("every 6 s");
  await slot1.getByRole("slider", { name: "Power" }).fill("900");
  await slot1.getByText("More", { exact: true }).click();
  await expect(slot1.getByRole("combobox", { name: "Power" })).toHaveValue("dash");
  await slot1.getByRole("button", { name: "Add an effect to ability 1" }).click();
  await page.screenshot({ path: info.outputPath("classes-ability.png") });
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.locator(".tl-actionbar").getByRole("button", { name: /Saving…/ })).toBeVisible();
  await expect(page.locator(".toast", { hasText: "not in any mode yet" })).toBeVisible();
  const body = seen.save[0] as { classes: ReturnType<typeof cls>[] };
  const mine = body.classes.find((c) => c.name === "my_class")!;
  expect(mine.weapons).toBe("lsw:plasma");
  expect(mine.abilities[0]).toMatchObject({ name: "Dash", key: "flashlight", behaviors: "dash force=900 up=120" });
  expect(mine.abilities[0].fx).toMatch(/^trail .*\| sparks/);
  await noWiderThanWindow(page);
  expect(errors).toEqual([]);
});

test("the model check: missing hit groups are errors, missing animations notes", async ({ page }, info) => {
  const errors = noErrors(page);
  await fake(page);
  await page.goto("/tools-dev.html?open=classes");
  await ready(page);
  const check = page.getByTestId("cl-model-check");
  // as a T: no model of its own for T, the class's own (broken) one
  await expect(check.locator(".cs-error")).toContainText("has no hitboxes for: head, chest");
  await expect(check.locator(".cs-warning")).toContainText("ref_aim_knife");
  await page.screenshot({ path: info.outputPath("classes-model.png") });
  // as a CT: its own model, all hit groups there, one animation missing (a note only)
  await page.getByRole("button", { name: "As a CT" }).click();
  await expect(check.locator(".cs-warning")).toContainText("crouch_aim_c4");
  await expect(check.locator(".cs-error")).toHaveCount(0);
  // a class with no model: a normal player's, nothing to check
  await pick(page, /Tank/);
  await expect(page.getByRole("radio", { name: "Normal player" })).toBeChecked();
  await expect(check).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("the charts: stats against a stock player, and the ability timeline", async ({ page }, info) => {
  const errors = noErrors(page);
  await fake(page);
  await page.goto("/tools-dev.html?open=classes");
  await ready(page);
  await tab(page, "Stats");
  const panel = page.getByRole("tabpanel");
  await panel.locator(".cl-more > summary").click();
  await expect(page.getByRole("img", { name: /Speed with a knife: Scout 288, a stock player 250/ })).toBeVisible();
  await page.getByRole("img", { name: /Effective health/ }).hover();
  await expect(page.getByRole("status").filter({ hasText: /Effective health/ })).toBeVisible();
  await page.screenshot({ path: info.outputPath("classes-stats.png") });
  await page.getByRole("button", { name: "Show a table" }).click();
  await expect(panel.locator("table").first()).toContainText("Stock player");
  await tab(page, "Abilities");
  await panel.getByText("Timing", { exact: true }).click();
  await expect(page.getByRole("img", { name: /Over 60 s: Dash 10 uses, Shield 2 uses/ })).toBeVisible();
  await noWiderThanWindow(page);
  expect(errors).toEqual([]);
});

test("a mode's class list: which classes, who may pick each, how players get one", async ({ page }, info) => {
  const errors = noErrors(page);
  const seen = await fake(page);
  await page.goto("/tools-dev.html?open=classes");
  await ready(page);
  await tab(page, "Who");
  await page.getByRole("button", { name: "Add to modes…" }).first().click();
  await page.getByRole("dialog").getByRole("checkbox", { name: "Classic" }).check();
  await page.getByRole("dialog").getByRole("button", { name: "Done" }).click();
  // like everything else, kept by Save: said, and nothing sent till then
  const line = page.getByRole("tabpanel").getByText(/Everyone can pick it in Classic\./);
  await expect(line).toContainText("(once you save)");
  await expect(page.locator(".tl-actionbar")).toContainText("Unsaved changes");
  await page.locator(".tl-head").getByRole("button", { name: "Modes", exact: true }).click();
  await page.getByTestId("studio-modes").getByRole("option", { name: /Classic/ }).click();
  // its whole list, on the Modes tab
  const sheet = page.getByTestId("studio-modes");
  await sheet.getByRole("button", { name: "Add classes…" }).click();
  await page.getByRole("dialog").getByRole("checkbox", { name: "Tank" }).check();
  await page.getByRole("dialog").getByRole("button", { name: "Done" }).click();
  await sheet.getByRole("combobox", { name: "Who may pick Scout" }).selectOption("t");
  await sheet.getByRole("button", { name: "By team" }).click();
  await sheet.getByRole("button", { name: "Each round" }).click();
  await page.screenshot({ path: info.outputPath("classes-modes.png") });
  await page.locator(".tools-crumbs").getByRole("button", { name: "Back" }).click();
  await expect(page.locator(".cl-line")).toContainText("Terrorists are given it in Classic.");
  expect(seen.modes).toEqual([]);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => seen.modes.length).toBe(1);
  expect(seen.modes[0]).toEqual({ mode: "classic", pick: "team", when: "round", change: "next", classes: [{ class: "scout", team: "t" }, { class: "tank", team: "any" }], reset: false });
  // (only the mode's list changed: the classes weren't sent)
  expect(seen.save).toEqual([]);
  await expect(page.locator(".tl-actionbar")).not.toContainText("Unsaved changes");
  // who can pick it is for every mode it's in: Terrorists only goes, with the save
  await page.getByRole("group", { name: "Who can pick it" }).getByRole("button", { name: "CTs" }).click();
  await expect(page.locator(".cl-line")).toContainText("CTs are given it in Classic.");
  await page.getByRole("button", { name: "Undo changes" }).click();
  await expect(page.locator(".cl-line")).toContainText("Terrorists are given it in Classic.");
  await page.getByRole("button", { name: "On in Classic" }).click();
  await page.getByRole("dialog").getByRole("checkbox", { name: "Classic" }).uncheck();
  await page.getByRole("dialog").getByRole("button", { name: "Done" }).click();
  await expect(page.getByText("Nobody can pick it yet")).toBeVisible();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => seen.modes.length).toBe(2);
  expect(seen.modes[1]).toMatchObject({ mode: "classic", classes: [{ class: "tank", team: "any" }] });
  await noWiderThanWindow(page);
  expect(errors).toEqual([]);
});

test("send to servers", async ({ page }, info) => {
  const errors = noErrors(page);
  const seen = await fake(page);
  await page.goto("/tools-dev.html?open=classes");
  await ready(page);
  await menu(page, "Send to servers…");
  const sheet = page.getByRole("dialog", { name: "Send my classes to…" });
  await expect(sheet).toContainText("Changed here");
  await sheet.getByRole("checkbox", { name: /My pub/ }).check();
  await expect(sheet.getByRole("checkbox", { name: "scout" })).toBeChecked();
  await sheet.getByRole("button", { name: "Send", exact: true }).click();
  await expect(sheet.getByRole("button", { name: /Sending to 1 server…/ })).toBeVisible();
  await expect(sheet.getByRole("list", { name: "What was sent" })).toContainText("sent Scout; with the weapons plasma");
  expect(seen.send[0]).toEqual({ servers: ["s1"], classes: ["scout"], remove: [], modes: true, plans: { s1: "p" } });
  await page.screenshot({ path: info.outputPath("classes-send.png"), fullPage: false });
  expect(errors).toEqual([]);
});

test("Share opens the publish page; an installed class is read only with Remix", async ({ page }, info) => {
  const errors = noErrors(page);
  const seen = await fake(page);
  await page.goto("/tools-dev.html?open=classes");
  await ready(page);
  // an installed one: read only (its More still opens), and your own copy of it is one click away
  await pick(page, /Ninja/);
  await expect(page.getByText("Installed from Community.")).toBeVisible();
  await expect(page.getByRole("textbox", { name: "Name", exact: true })).toBeDisabled();
  await page.locator(".cl-more > summary").first().click();
  await expect(page.getByText("Look as a CT")).toBeVisible();
  await page.getByRole("button", { name: "Remix…" }).click();
  await expect(page.getByText(/Made ninja, your own copy of gb42_ninja/)).toBeVisible();
  expect(seen.remix[0]).toEqual({ name: "gb42_ninja", to: "" });
  await expect(page.getByRole("textbox", { name: "Name", exact: true })).toBeEnabled();
  // Publish…: the class's publish page
  await pick(page, /Scout/);
  await page.locator(".tl-actionbar").getByRole("button", { name: "Publish…" }).click();
  const pub = page.getByTestId("cm-pub-class");
  await expect(pub).toContainText("models/player/broken/broken.mdl", { timeout: 30_000 });
  await expect(pub).toContainText("plasma");
  await page.screenshot({ path: info.outputPath("classes-publish.png"), fullPage: true });
  const make = page.getByRole("button", { name: "Make the package" });
  await expect(make).toBeDisabled();
  await page.locator(".cm-creature-view").evaluate((el) => {
    const c = document.createElement("canvas");
    c.width = 64;
    c.height = 64;
    const g = c.getContext("2d")!;
    g.fillStyle = "#3a6";
    g.fillRect(0, 0, 64, 64);
    el.prepend(c);
  });
  await page.getByRole("button", { name: "Take the picture" }).click();
  await page.getByRole("textbox", { name: "Made by" }).fill("jo");
  await expect(make).toBeEnabled();
  await make.click();
  await expect.poll(() => seen.publish.length).toBe(1);
  expect(seen.publish[0]).toMatchObject({ title: "Scout", author: "jo", member: 31337 });
  await expect(page.getByText(/Skins > Players/).first()).toBeVisible();
  expect(errors).toEqual([]);
});

test("an uninstall is refused while a mode still uses the class, naming it", async ({ page }, info) => {
  const errors = noErrors(page);
  await page.route("**/api/**", (r) => json(r, {}));
  const item = {
    key: "mod-42", kind: "class", model: "Mod", gb: 42, file: 1, md5: "", name: "Ninja", author: "alice", game: "cstrike", section: "", maps: [], prefabs: [], mode: "", installed: 1_700_000_000,
    url: "https://gamebanana.com/mods/42", update: null, pulled: false, remixOf: null, pending: 0, previousFile: 0, canGoBack: false,
  };
  await page.route("**/api/tools/community/library", (r) => json(r, { items: [item], maps: {}, modes: {}, prefabs: {}, pages: {}, updates: 0, waiting: 0 }));
  await page.route("**/api/tools/community/uninstall", async (r) => {
    await new Promise((ok) => setTimeout(ok, 300));
    return json(r, { error: "Not removed: the mode classic still uses its classes. Remove or change that first." });
  });
  await page.goto("/tools-dev.html?open=community");
  await page.getByRole("radio", { name: /^Installed/ }).or(page.getByRole("button", { name: /^Installed/ })).or(page.getByRole("tab", { name: /^Installed/ })).first().click();
  const row = page.locator(".cm-lib-row").filter({ hasText: "Ninja" });
  await expect(row).toContainText("In Class Studio", { timeout: 20_000 });
  await row.getByRole("button", { name: "Remove" }).click();
  await row.getByRole("alertdialog").getByRole("button", { name: "Remove" }).click();
  await expect(page.getByText("Not removed: the mode classic still uses its classes. Remove or change that first.")).toBeVisible();
  await expect(row).toBeVisible();
  await page.screenshot({ path: info.outputPath("classes-used-by.png"), fullPage: false });
  expect(errors).toEqual([]);
});

test("the picture: abilities play, run and jump against a normal player, what it's about on each tab", async ({ page }, info) => {
  const errors = noErrors(page);
  await fake(page);
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=classes");
  await ready(page);
  const range = page.getByTestId("range");
  await expect(range).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".rg-wait")).toHaveCount(0);
  await tab(page, "Abilities");
  await expect(range.getByRole("button", { name: "Replay" })).toHaveCount(0);
  await page.getByRole("button", { name: "Play Dash" }).click();
  await expect(range.getByRole("status")).toContainText("Dash: pushed forward at 700 units a second.");
  await expect(range.getByRole("button", { name: "Replay" })).toBeVisible();
  await page.screenshot({ path: info.outputPath("classes-range.png") });
  await range.getByRole("button", { name: "Reset" }).click();
  await tab(page, "Stats");
  await range.getByRole("button", { name: "Race a normal player" }).click();
  await expect(range.getByRole("status")).toContainText(/This class ran 9 m in/);
  await expect(range.getByRole("status")).toContainText(/The stock player ran 9 m in/);
  await range.getByRole("button", { name: "Jump", exact: true }).click();
  await expect(range.getByRole("status")).toContainText(/a stock player 45/);
  await tab(page, "Weapons");
  await expect(range.getByRole("status")).toHaveText("Spawns with Knife, USP");
  await tab(page, "Who");
  await expect(page.getByRole("img", { name: /The menu players pick a class from: Scout/ })).toBeVisible();
  expect(errors).toEqual([]);
});

test("the picture: slow runs an enemy at the speed and time asked; explode hurts by its radius and not its owner", async ({ page }) => {
  const errors = noErrors(page);
  await fake(page);
  await fakeModels(page);
  const wizard = cls("wizard", { display: "Wizard", abilities: [slot("flashlight", { behaviors: "slow time=3 factor=0.4", name: "Chill", cd: 0 }), slot("nightvision", { behaviors: "explode radius=150 damage=80", name: "Blast", cd: 0 }), slot("spray")], triggers: { on_death: "explode radius=200 damage=60" } });
  await page.route("**/api/tools/classes", (r) => json(r, { ...status(), classes: [wizard] }));
  await page.goto("/tools-dev.html?open=classes");
  await ready(page);
  await tab(page, "Abilities");
  const range = page.getByTestId("range");
  await expect(page.locator(".rg-wait")).toHaveCount(0);
  await page.getByRole("button", { name: "Play Chill" }).click();
  await expect(range.getByRole("status")).toContainText("slowed to 40% speed for 3 s");
  await expect(page.locator(".rg-view")).toHaveAttribute("data-state", "idle", { timeout: 20_000 });
  await page.getByRole("button", { name: "Play Blast" }).click();
  await expect(range.getByRole("status")).toContainText("Blast radius 150 units");
  await expect(page.locator(".rg-num:not([hidden])")).toHaveCount(1);
  await expect(page.locator(".rg-view")).toHaveAttribute("data-state", "idle", { timeout: 20_000 });
  // at the class itself: the enemy near is hurt, the class isn't
  await page.getByText("Happens by itself").click();
  await page.getByRole("button", { name: "Play it in the preview", exact: true }).last().click();
  await expect(range.getByRole("status")).toContainText("Blast radius 200 units");
  await expect(page.locator(".rg-num:not([hidden])")).toHaveCount(1);
  expect(errors).toEqual([]);
});

test("the picture: each kind of ability has its shot, with what happens in it and said over their head", async ({ page }) => {
  const errors = noErrors(page);
  await fake(page);
  await fakeModels(page);
  const of = (i: number, behaviors: string, name: string) => slot(["flashlight", "nightvision", "spray"][i], { behaviors, name, cd: 0 });
  const one = cls("one", { display: "One", abilities: [of(0, "dash force=700 up=120", "Dash"), of(1, "slow time=3 factor=0.4", "Chill"), of(2, "scream radius=300 time=2 factor=0.3", "Scream")] });
  const two = cls("two", { display: "Two", abilities: [of(0, "speed factor=1.4 time=4 who=self", "Sprint"), of(1, "aura hps=5 radius=250 time=8 who=team", "Aura"), of(2, "invisible time=5 alpha=40 who=self", "Fade")] });
  await page.route("**/api/tools/classes", (r) => json(r, { ...status(), classes: [one, two], installed: [] }));
  await page.goto("/tools-dev.html?open=classes");
  await ready(page);
  await expect(page.locator(".rg-wait")).toHaveCount(0);
  const view = page.locator(".rg-view"), tag = page.locator(".rg-tag:visible");
  for (const [who, list] of [["One", [["Dash", "move", ""], ["Chill", "enemy", "Slowed to 40%"], ["Scream", "area", "Slowed to 30%"]]], ["Two", [["Sprint", "move", "140% speed"], ["Aura", "area", ""], ["Fade", "close", "16% visible"]]]] as [string, string[][]][]) {
    await pick(page, new RegExp(who));
    await tab(page, "Abilities");
    for (const [name, shot, said] of list) {
      await page.getByRole("button", { name: `Play ${name}`, exact: true }).click();
      await expect(view).toHaveAttribute("data-shot", shot);
      await expect(view).toHaveAttribute("data-state", "playing");
      if (said) {
        await expect(tag).toHaveText(said);
        const b = (await tag.boundingBox())!, v = (await view.boundingBox())!;
        expect(b.x >= v.x - 1 && b.x + b.width <= v.x + v.width + 1 && b.y >= v.y).toBe(true);
      }
      await expect(view).toHaveAttribute("data-state", "idle", { timeout: 20_000 });
    }
  }
  // a still camera while it's dashing, and back where it was afterward
  await pick(page, /One/);
  await tab(page, "Abilities");
  await page.waitForTimeout(1500);
  const cam = async () => (await view.getAttribute("data-cam"))!.split(" ").map(Number);
  const apart = (a: number[], b: number[]) => Math.hypot(...a.map((x, i) => x - b[i]));
  const before = await cam();
  await page.getByRole("button", { name: "Play Dash" }).click();
  await page.waitForTimeout(900);
  const a = await cam();
  await page.waitForTimeout(400);
  expect(apart(a, await cam())).toBeLessThan(4);
  expect(apart(before, a)).toBeGreaterThan(50);
  await expect(view).toHaveAttribute("data-state", "idle", { timeout: 20_000 });
  expect(apart(before, await cam())).toBeLessThan(3);
  expect(errors).toEqual([]);
});

test("a slowed enemy glows as in the game: under a freeze and never over someone see-through; the glow is in the View menu as the game's", async ({ page }) => {
  await fake(page);
  await fakeModels(page);
  const one = cls("one", { display: "One", abilities: [slot("flashlight", { behaviors: "slow time=3 factor=0.4", name: "Chill", cd: 0 }), slot("nightvision"), slot("spray")] });
  await page.route("**/api/tools/classes", (r) => json(r, { ...status(), classes: [one], installed: [] }));
  await page.goto("/tools-dev.html?open=classes");
  await ready(page);
  const seen = await page.evaluate(async () => {
    const { RangeSim } = await import(/* @vite-ignore */ "/src/views/tools/range/sim.ts" as string);
    const play = (behaviors: string, at: number[]) => {
      const s = new RangeSim({ w: null, all: [], dist: 420, stance: "still", aim: "target", seed: 7, alone: true, cls: { speed: 1, jump: 1, gravity: 1, knockback: 1, health: 100, abilities: [{ behaviors, fx: "", key: "flashlight", cd: 0, snd: "" }], triggers: {} } });
      s.act("ability1");
      let t = 0;
      return at.map((to) => {
        s.advance(to - t);
        t = to;
        const a = s.target;
        return [!!a.shell, !!a.chill && s.t >= a.chill.from && s.t < a.chill.until];
      });
    };
    return { slow: play("slow time=3 factor=0.4", [0.6, 3, 4.5]), scream: play("scream radius=300 time=2 factor=0.3", [1]), freeze: play("freeze time=1.5", [0.5]), none: play("slow time=3 factor=1", [1]) };
  });
  expect(seen).toEqual({ slow: [[false, true], [false, true], [false, false]], scream: [[false, true]], freeze: [[true, false]], none: [[false, false]] });
  await tab(page, "Abilities");
  await page.getByRole("button", { name: /^View/ }).click();
  await expect(page.getByRole("group", { name: "In the game too" }).getByLabel(/Glow on players/)).toBeChecked();
  await page.keyboard.press("Escape");
  // (and it isn't said that nothing is drawn)
  await page.getByRole("button", { name: "Play Chill" }).click();
  await expect(page.getByTestId("range").getByRole("status")).toContainText("slowed to 40% speed");
  await expect(page.getByTestId("range").getByRole("status")).not.toContainText("draws nothing");
});
