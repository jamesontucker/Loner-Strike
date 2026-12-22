// Class Studio's page as a whole (docs/notes/CLASS-STUDIO.md): every field is still there and saved the
// way the page before it saved it, nothing sticks out of its panel or makes the page scroll sideways
// from 360 to 1920 px, and all of it works from the keyboard.
import { expect, test, type Page } from "@playwright/test";
import { fakeModels } from "./range-models";
import { classStatus, cls, fakeStudios, slot } from "./studio-fakes";

const START = cls("my_scout", {
  display: "Scout", desc: "Fast and light. Dashes and jumps twice.", model: "arctic", health: 90, speed: 1.15, gravity: 0.9, jump: 1.2, weapons: "knife usp", bot: "scout",
  abilities: [slot("flashlight", { behaviors: "dash force=700 up=120", name: "Dash", cd: 6, bot: "move", snd: "player/pl_jump2.wav", fx: "trail color=80,200,255 size=6 life=1 | light size=80 life=0.3" }), slot("jump_air", { behaviors: "double_jump jumps=1 up=300", name: "Double jump", cd: 1, bot: "move" }), slot("spray")],
});
/** What the page before this one saved for the same edits (test-120, bd71e581b). */
const SAVED = {
  name: "my_scout", display: "Tester", desc: "A line.", model: "vader", model_t: "terror", model_ct: "urban", team: "ct", side: "human", role: "guard", health: 150, armor: 55, helmet: 1, speed: 1.3, gravity: 0.8, jump: 1.6, knockback: 0.5,
  weapons: "knife usp lsw:plasma", strip: 1, allow: "rifle", forbid: "awp",
  abilities: [
    { behaviors: "dash force=900 up=120", name: "Zoom", key: "use_hold", cd: 9, uses: 4, snd: "player/pl_jump2.wav items/medshot4.wav", fx: "trail color=80,200,255 size=6 life=1 | light size=80 life=0.3 | sparks", bot: "never" },
    { behaviors: "freeze time=1.5", name: "Freeze", key: "nightvision", cd: 15, uses: 0, snd: "", fx: "", bot: "fight" },
    { behaviors: "heal hps=10 time=5 max=100 who=self", name: "Heal yourself", key: "spray", cd: 20, uses: 0, snd: "", fx: "light color=80,255,120 size=120 life=0.5", bot: "heal" },
  ],
  low_health: 40, timer: 15, limit: 3, bot: "stealth", modes: "cow", snd_pick: "radio/go.wav", triggers: { on_low_health: "knockback", fx_low_health: "sparks" },
};
const PLAYERS = ["arctic", "gign", "terror", "urban", "vader"];

async function open(page: Page, classes: unknown[] = [START], more: Record<string, unknown> = {}) {
  const sent = await fakeStudios(page, { classes: classStatus({ classes, installed: [], ...more }) });
  await fakeModels(page);
  await page.route("**/api/tools/creatures/models", (r) => r.fulfill({ json: { models: PLAYERS.map((m) => ({ path: `models/player/${m}/${m}.mdl`, folder: "cstrike", kind: m === "vader" ? "custom" : "game", note: "", group: "player", size: 1 })) } }));
  await page.route("**/list?kind=sound*", (r) => r.fulfill({ json: { items: ["player/pl_jump2.wav", "items/medshot4.wav", "radio/go.wav"].map((f) => ({ kind: "sound", folder: "cstrike", path: `sound/${f}` })), downloads: [], game: true } }));
  await page.route("**/api/tools/weapons/names", (r) => r.fulfill({ json: { weapons: [{ name: "plasma", display: "Plasma rifle" }] } }));
  await page.route("**/api/tools/classes/modes", (r) => r.fulfill({ json: { modes: [["classic", "Classic"], ["cow", "Capture the Cow"]].map(([id, name]) => ({ id, name, own: false, pick: "menu", when: "spawn", change: "next", classes: [] })), classes: [], picks: ["menu", "team", "random", "forced"], whens: ["spawn", "round"], changes: ["next", "now"] } }));
  await page.goto("/tools-dev.html?open=classes");
  await expect(page.locator(".cl-tabs, .cl-first").first()).toBeVisible({ timeout: 30_000 });
  return sent;
}

test("every field is still there, and saved as before", async ({ page }) => {
  test.setTimeout(120_000);
  const sent = await open(page);
  const panel = page.getByRole("tabpanel");
  const tab = (n: string) => page.locator(`[data-tab="${n}"]`).click();
  const more = (i = 0) => panel.locator(":scope .cl-more > summary").nth(i).click();
  const num = (label: string, v: number) => page.getByRole("spinbutton", { name: `${label} (number)`, exact: true }).fill(String(v));
  const model = async (group: string, m: string) => {
    await page.getByRole("group", { name: group, exact: true }).locator(".cs-model-btn").click();
    await page.locator(".cs-pop-list .cs-pick", { hasText: `player/${m}/${m}.mdl` }).click();
  };
  const sound = async (label: string, q: string) => {
    await page.getByRole("button", { name: label, exact: true }).click();
    await page.locator(".cs-pop .cs-pick", { hasText: q }).click();
  };
  const seg = (g: string, o: string) => page.getByRole("group", { name: g, exact: true }).getByRole("button", { name: o, exact: true }).click();

  await page.getByRole("textbox", { name: "Name", exact: true }).fill("Tester");
  await page.getByRole("textbox", { name: "Tagline" }).fill("A line.");
  await page.locator('[data-model="vader"]').click();
  await more();
  await model("Look as a Terrorist", "terror");
  await model("Look as a CT", "urban");
  await sound("Sound when picked", "radio");

  await tab("stats");
  await num("Health", 150);
  await num("Armor", 55);
  await page.getByLabel("With a helmet").check();
  await num("Speed", 130);
  await num("Jump", 160);
  await more();
  await num("Gravity", 80);
  await num("Pushed by hits", 50);

  await tab("weapons");
  await page.getByRole("button", { name: "+ Add a weapon" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Plasma rifle" }).click();
  await seg("The mode's own weapons", "Only these");
  await more();
  await page.getByRole("combobox", { name: "Can only use" }).selectOption("rifle");
  await page.getByRole("combobox", { name: "Can't use" }).selectOption("awp");

  await tab("abilities");
  const s = (i: number) => page.locator(`[data-slot="${i}"]`);
  await s(2).locator(".cl-slot-btn").click();
  // (its end is right at the save bar's edge)
  await s(2).getByRole("button", { name: "Remove" }).evaluate((b) => b.scrollIntoView({ block: "center" }));
  await s(2).getByRole("button", { name: "Remove" }).click();
  await s(2).click();
  await page.locator('[data-preset="freeze"]').click();
  await s(3).click();
  await page.locator('[data-preset="heal"]').click();
  await s(1).locator(".cl-slot-btn").click();
  await page.getByRole("textbox", { name: "Ability 1 name" }).fill("Zoom");
  await page.getByRole("combobox", { name: "Ability 1 key" }).selectOption("use_hold");
  await s(1).getByRole("spinbutton", { name: "Ready again after (number)" }).fill("9");
  await s(1).getByRole("spinbutton", { name: "Power (number)" }).fill("900");
  await s(1).locator(".cl-more > summary").click();
  await s(1).getByRole("spinbutton", { name: "Uses each life (number)" }).fill("4");
  await sound("Ability 1 sound", "medshot");
  await page.getByRole("button", { name: "Add an effect to ability 1" }).click();
  await page.getByRole("combobox", { name: "When bots use ability 1" }).selectOption("never");
  await panel.getByText("Happens by itself").click();
  const when = page.getByRole("combobox", { name: "When", exact: true });
  await when.selectOption("low_health");
  await page.getByRole("button", { name: "Add a power for this moment" }).click();
  await num("When health drops below", 40);
  await page.getByRole("button", { name: "Add an effect for this moment" }).click();
  await when.selectOption("timer");
  await num("Every", 15);

  await tab("where");
  await seg("Who can pick it", "CTs");
  await panel.getByText("More", { exact: true }).click();
  await num("How many at once", 3);
  await page.getByRole("combobox", { name: "Only in these modes" }).selectOption("cow");
  await seg("In zombie modes", "Humans");
  await seg("In Jailbreak", "Guards");
  await page.getByRole("combobox", { name: "Bots", exact: true }).selectOption("stealth");

  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.classes.length).toBe(1);
  const got = (sent.classes[0].classes as Record<string, unknown>[])[0];
  expect(Object.keys(SAVED).sort()).toEqual(Object.keys(got).sort());
  expect(got).toEqual(SAVED);
});

/** Visible things that stick out of the panel, sheet or picture they're in (or the window). */
const sticksOut = (page: Page) =>
  page.evaluate(() => {
    const out: string[] = [];
    if (document.documentElement.scrollWidth > innerWidth + 1) out.push(`the page is ${document.documentElement.scrollWidth - innerWidth} px too wide`);
    for (const box of document.querySelectorAll<HTMLElement>(".cl .panel, .cl-head, .cl-view, .cl-slot, .cl-card, .cl-tile, .sheet, .tl-actionbar")) {
      const b = box.getBoundingClientRect();
      if (!b.width) continue;
      for (const el of box.querySelectorAll<HTMLElement>("*")) {
        const r = el.getBoundingClientRect();
        if (!r.width || !r.height || el.closest(".sr-only, .rg-over, svg *, .cl-ehp, .ws-offers-wrap, .cs-pop, .ws-sound-list, option, .sk-tip") || el.checkVisibility?.({ visibilityProperty: true }) === false) continue;
        if (r.left < b.left - 1.5 || r.right > b.right + 1.5) out.push(`${el.tagName}.${el.getAttribute("class")} "${(el.textContent ?? "").slice(0, 24)}" out of ${box.getAttribute("class")}: ${Math.round(r.left - b.left)}, ${Math.round(r.right - b.right)}`);
      }
      // (a panel that scrolls sideways)
      if (!box.matches(".cl-card, .cl-tile") && box.scrollWidth > box.clientWidth + 1 && getComputedStyle(box).overflowX !== "visible" && !box.matches(".cl-view")) out.push(`${box.getAttribute("class")} scrolls sideways`);
    }
    return [...new Set(out)];
  });

const LONG = cls("the_extraordinarily_long", {
  ...START, name: "the_extraordinarily_long", display: "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW", desc: "W".repeat(63), model_ct: "gign", weapons: "knife usp lsw:plasma lsw:gone hegrenade flashbang smokegrenade awp", strip: 1, allow: "rifle sniper lsw:plasma awp", forbid: "awp", limit: 2, side: "human", role: "guard", modes: "classic cow",
  abilities: (START.abilities as Record<string, unknown>[]).map((a, i) => ({ ...a, behaviors: ["dash | aura hps=5 | explode", "speed", "knockback"][i], name: "W".repeat(31) })), triggers: { on_timer: "heal hps=5 who=self | explode", fx_timer: "sparks | trail | beam" },
});

for (const [name, classes] of [["a few", [START, LONG]], ["thirty", Array.from({ length: 30 }, (_, i) => ({ ...(i % 2 ? START : LONG), name: `c${i}` }))], ["none", []]] as [string, unknown[]][])
  test(`nothing sticks out from 360 to 1920 px (${name})`, async ({ page }) => {
    test.setTimeout(240_000);
    await open(page, classes, { problems: classes.length ? [{ at: (classes[0] as { name: string }).name, field: "health", text: "Far too strong for anyone's good, whatever the mode.", error: true }] : [] });
    const widths = [360, 390, 480, 600, 680, 760, 900, 1024, 1180, 1280, 1440, 1920];
    if (!classes.length) {
      for (const width of widths) {
        await page.setViewportSize({ width, height: 800 });
        await page.waitForTimeout(120);
        expect(await sticksOut(page), `${width}`).toEqual([]);
      }
      return;
    }
    // the one with everything set, long
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.getByRole("option").nth(name === "a few" ? 1 : 0).click();
    for (const t of ["look", "stats", "weapons", "abilities", "where"]) {
      await page.locator(`[data-tab="${t}"]`).click();
      if (t === "abilities") await page.locator(".cl-slot-btn").first().click();
      await page.waitForTimeout(300);
      for (let i = 0; i < 2; i++) await page.evaluate(() => document.querySelectorAll<HTMLDetailsElement>(".cl details").forEach((d) => (d.open = true))), await page.waitForTimeout(500);
      for (const width of widths) {
        await page.setViewportSize({ width, height: 800 });
        await page.waitForTimeout(120);
        expect(await sticksOut(page), `${t} at ${width}`).toEqual([]);
      }
      await page.setViewportSize({ width: 1440, height: 900 });
    }
  });

test("the sheets fit a phone", async ({ page }) => {
  await open(page, [START, LONG]);
  await page.setViewportSize({ width: 360, height: 740 });
  const see = async (what: string, act: () => Promise<unknown>) => {
    await act();
    await page.waitForTimeout(300);
    expect(await sticksOut(page), what).toEqual([]);
    await page.keyboard.press("Escape");
    await expect(page.locator(".sheet")).toHaveCount(0);
  };
  await see("cards", () => page.locator(".cl-switch").click());
  await page.locator('[data-tab="weapons"]').click();
  await see("weapons", () => page.getByRole("button", { name: "+ Add a weapon" }).click());
  await page.locator('[data-tab="abilities"]').click();
  await see("powers", () => page.locator(".cl-slot-empty").click());
  await see("play", () => page.getByRole("button", { name: "Playtest" }).first().click());
  await page.locator('[data-tab="where"]').click();
  await page.getByRole("tabpanel").getByText("More", { exact: true }).click();
  // (a mode's whole list is the Modes tab)
  await page.getByRole("button", { name: "See every mode" }).click();
  await expect(page.getByTestId("studio-modes")).toBeVisible();
  expect(await sticksOut(page), "the modes").toEqual([]);
});

/** Safari's engine only stops at fields with Tab unless macOS's keyboard navigation is on; Option turns that
 *  around, which is the same as having it on. */
const tabKey = (browser: string) => (browser === "webkit" ? "Alt+Tab" : "Tab");
/** WebKit outside macOS (Playwright's Windows build) has no Option key to turn that on: Tab and
 *  Alt+Tab both pass links by (as Safari does by default), so there only the fields are looked at. */
const linksTab = (browser: string) => browser !== "webkit" || process.platform === "darwin";

test("Tab reaches everything", async ({ page, browserName }) => {
  test.setTimeout(180_000);
  await open(page, [LONG, START], { problems: [] });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.waitForTimeout(1500);
  for (const t of ["look", "stats", "weapons", "abilities", "where"]) {
    await page.locator(`[data-tab="${t}"]`).click();
    if (t === "abilities") await page.locator(".cl-slot-btn").first().click();
    for (let i = 0; i < 2; i++) await page.evaluate(() => document.querySelectorAll<HTMLDetailsElement>(".cl details").forEach((d) => (d.open = true))), await page.waitForTimeout(500);
    await page.evaluate(() => {
      document.querySelectorAll("[data-seen]").forEach((e) => e.removeAttribute("data-seen"));
      const w = window as unknown as { seeing?: boolean };
      if (!w.seeing) document.addEventListener("focusin", (e) => (e.target as HTMLElement).setAttribute("data-seen", ""));
      w.seeing = true;
      (document.querySelector(".cl-new") as HTMLElement).focus();
    });
    for (let i = 0; i < 260; i++) {
      await page.keyboard.press(tabKey(browserName));
      if (await page.evaluate(() => document.activeElement === document.body || !!document.activeElement?.closest(".tl-actionbar"))) break;
    }
    const missed = await page.evaluate((links) =>
      [...document.querySelectorAll<HTMLElement>(`.cl-box :is(button, input, select, textarea, summary, ${links ? "a[href], " : ""}[tabindex])`)]
        .filter((e) => e.tabIndex >= 0 && !e.matches(":disabled") && !e.hasAttribute("data-seen") && e.checkVisibility({ visibilityProperty: true }) && e.getBoundingClientRect().width > 0)
        .map((e) => `${e.tagName}${e.getAttribute("type") ? "[" + e.getAttribute("type") + "]" : ""}.${e.className} "${(e.getAttribute("aria-label") || e.textContent || "").trim().slice(0, 30)}"`),
      linksTab(browserName),
    );
    expect(missed, t).toEqual([]);
  }
});

test("all of it from the keyboard", async ({ page, browserName }) => {
  const Tab = tabKey(browserName);
  const sent = await open(page, [START, cls("tank", { display: "Tank" })]);
  await page.setViewportSize({ width: 1440, height: 900 });
  const at = () => page.evaluate(() => { const e = document.activeElement!; return (e.getAttribute("aria-label") || e.textContent || "").trim().slice(0, 40); });
  // the cards: arrows
  await page.getByRole("option").first().focus();
  await page.keyboard.press("ArrowDown");
  await expect(page.getByRole("option", { name: /Tank/ })).toBeFocused();
  await expect(page.getByRole("option", { name: /Tank/ })).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("Home");
  // the tabs: arrows, around the end; only the open one is a Tab stop
  await page.locator('[data-tab="look"]').focus();
  await page.keyboard.press("ArrowLeft");
  await expect(page.locator('[data-tab="where"]')).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await expect(page.locator('[data-tab="stats"]')).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press(Tab);
  expect(await at()).toBe("Normal");
  for (let i = 0; i < 4; i++) await page.keyboard.press(Tab);
  // (the number box, then its slider)
  await expect(page.getByRole("spinbutton", { name: "Health (number)" })).toBeFocused();
  await page.keyboard.press(Tab);
  await page.keyboard.press("ArrowRight");
  // an ability: the empty slot, the gallery, Escape gives the focus back
  await page.locator('[data-tab="abilities"]').focus();
  await page.keyboard.press("Enter");
  await page.locator(".cl-slot-empty").focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog", { name: "Pick an ability" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.locator(".cl-slot-empty")).toBeFocused();
  await page.keyboard.press("Enter");
  await page.locator('[data-preset="shield"]').focus();
  await page.keyboard.press("Enter");
  await expect(page.locator('[data-slot="3"]')).toContainText("Shield");
  // More opens with Enter
  await page.locator("summary", { hasText: "Timing" }).focus();
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: "Save", exact: true }).focus();
  await page.keyboard.press("Enter");
  await expect.poll(() => sent.classes.length).toBe(1);
  expect((sent.classes[0].classes as { health: number; abilities: { behaviors: string }[] }[])[0]).toMatchObject({ health: 91, abilities: [{}, {}, { behaviors: "shield time=4 block=0.6" }] });
});

const WIDE = (o: Record<string, unknown> = {}) => {
  const st = classStatus({ classes: [cls("plain", { display: "Plain" })], installed: [] });
  return { limits: { ...st.limits, maxAbilities: 16, shownAbilities: 3, menuKeys: ["use_hold", "nightvision", "spray", "flashlight"], abilityKeys: [...st.limits.abilityKeys, "menu"] }, ...o };
};

test("as many abilities as the game takes: three places, then one more at a time; keys, then the ability menu", async ({ page }) => {
  const sent = await open(page, [cls("plain", { display: "Plain" })], WIDE());
  await page.locator('[data-tab="abilities"]').click();
  const empty = page.locator(".cl-slot-empty"), rows = page.locator(".cl-slot-btn");
  await expect(empty).toHaveCount(3);
  await expect(page.getByRole("tabpanel")).not.toContainText(/up to|of 3/i);
  const add = async (id: string) => {
    await empty.first().click();
    await page.locator(`[data-preset="${id}"]`).click();
  };
  for (const id of ["dash", "shield", "heal"]) await add(id);
  await expect(empty).toHaveCount(1);
  await expect(rows.nth(2)).toContainText("T, the spray key");
  // past the keys: the menu, opened by E
  for (const id of ["freeze", "explode"]) await add(id);
  await expect(rows.nth(3)).toContainText("Ability menu (Hold E)");
  await expect(page.getByText("The rest are on a quick menu: Hold E, then a number.")).toBeVisible();
  // the same key twice: the second is on the menu, and says why
  await page.getByRole("combobox", { name: "Ability 5 key" }).selectOption("flashlight");
  await expect(page.getByText("Another ability has F, so this one is on the ability menu.")).toBeVisible();
  // another key opens it: what was on that key is on the menu
  await page.getByRole("combobox", { name: /The ability menu opens with/ }).selectOption("nightvision");
  await expect(rows.nth(1)).toContainText("Ability menu (N)");
  // one open at a time; moved, copied, removed
  await rows.nth(0).click();
  await expect(page.locator(".cl-slot.open")).toHaveCount(1);
  await page.getByRole("button", { name: "Move down" }).click();
  await expect(rows.nth(1)).toContainText("Dash");
  await rows.nth(1).press("Alt+ArrowUp");
  await expect(rows.nth(0)).toContainText("Dash");
  await page.locator(".cl-slot.open").getByRole("button", { name: "Duplicate" }).click();
  await expect(rows).toHaveCount(6);
  await page.locator(".cl-slot.open").getByRole("button", { name: "Remove" }).click();
  await expect(rows).toHaveCount(5);
  for (let i = 5; i < 16; i++) await add("dash");
  await expect(rows).toHaveCount(16);
  await expect(empty).toHaveCount(0);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.classes.length).toBe(1);
  const got = (sent.classes[0].classes as { menu_key: string; abilities: { key: string }[] }[])[0];
  expect(got.abilities).toHaveLength(16);
  expect(got.menu_key).toBe("nightvision");
  expect(got.abilities.slice(0, 5).map((a) => a.key)).toEqual(["flashlight", "nightvision", "spray", "menu", "flashlight"]);
});

test("a game that takes three abilities: no Add past the third", async ({ page }) => {
  await open(page);
  await page.locator('[data-tab="abilities"]').click();
  await page.locator(".cl-slot-empty").click();
  await page.locator('[data-preset="shield"]').click();
  await expect(page.locator(".cl-slot-empty")).toHaveCount(0);
});

test("an ability built from scratch is My ability, its name ready to be typed", async ({ page }) => {
  await open(page);
  await page.locator('[data-tab="abilities"]').click();
  await page.locator(".cl-slot-empty").click();
  await page.locator('[data-preset="own"]').click();
  const name = page.getByRole("textbox", { name: "Ability 3 name" });
  await expect(name).toHaveValue("My ability");
  await expect(name).toBeFocused();
  await page.keyboard.type("Shove");
  await expect(page.locator(".cl-slot.open")).toContainText("Shove");
  await page.locator(".cl-slot.open").getByRole("combobox", { name: "Power" }).selectOption("freeze");
  await expect(name).toHaveValue("Shove");
});

test("where the game sets the limits, the tab says so: a look's hitboxes, lag on speed and moves, the game's own keys", async ({ page }) => {
  await open(page);
  await expect(page.getByText("Imported looks are checked for the player's hitboxes and animations.")).toBeVisible();
  await page.locator('[data-tab="stats"]').click();
  await expect(page.getByText("With lag, speed and jump changes show a moment late.")).toBeVisible();
  await page.locator('[data-tab="abilities"]').click();
  await page.locator(".cl-slot-btn").first().click();
  await expect(page.getByText("The game's own keys only. Players' own binds: ls_ability 1. With lag, it shows a moment late.")).toBeVisible();
});

test("a check message carrying its translation key reads in English while a language has no words for it", async ({ page }) => {
  await open(page, [START], { problems: [{ at: "my_scout", field: "display", text: "It can't have \" ; % [ ] = | # // or line breaks.", text_key: "tools.classes.shownCharsAll", text_args: {}, error: true }] });
  await expect(page.locator(".cs-problems li").first()).toHaveText("It can't have \" ; % [ ] = | # // or line breaks.");
});
