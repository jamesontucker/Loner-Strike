// The game modes in groups (ux-a-modes-120, modeGroups.ts): every place the full mode list shows,
// on the app's own page with the whole fake app behind it (bots.config.ts, at 1440 and 1024).
// The modes are the shipped modes.ini's (its names) plus four that aren't built in: a Studio mode
// with a category, a Community mode with one and one without, and one added from a file.
// LS_SHOTS=<folder>: also takes the pictures (drop-downs closed, and open as their list shows).
import { expect, test, type Locator, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { answer } from "./fake-app/fake-api";
import { modeGroupsAnswer } from "./fake-app/mode-groups-fake";
import { app, openPage } from "./ux-a-fakes";
import { fakeAll, openTool } from "./walk-fakes";

const here = dirname(fileURLToPath(import.meta.url));
// (the shipped list: id and menu name of each line)
const BUILTIN = readFileSync(join(here, "../../../plugins/configs/gamemodes/modes.ini"), "utf8")
  .split("\n")
  .map((l) => l.match(/^([a-z0-9_]+)\s+"([^"]*)"\s+"([^"]*)"/))
  .filter((m): m is RegExpMatchArray => !!m)
  .map(([, id, name, desc]) => ({ id, name, desc, flags: "", own: false, settings: {} }));
const custom = (id: string, name: string, desc: string) => ({ id, name, desc, flags: "", own: true, settings: {} });
const MODES = [...BUILTIN, custom("lava", "Floor is lava", "The floor burns: stay on the boxes"), custom("jet", "Jetpacks", "Fly with a jetpack and shoot it out"), custom("armsrace", "Arms Race", "Gun Game with a new gun each kill"), custom("zm_hunt", "Zombie Hunt", "One zombie hunts the rest")];
// (their modes.ini lines' sixth field: the Studio mode's category, the Community mode's)
const CATEGORY = { lava: "party", armsrace: "dm" };
const ORIGINS = { maps: {}, prefabs: {}, creatures: {}, modes: { lava: { kind: "mine" }, jet: { kind: "community", author: "brainz", name: "Jetpacks" }, armsrace: { kind: "community", author: "mapper_mo", name: "Arms Race" }, zm_hunt: { kind: "file" } } };
const ORDER = ["Classic", "Deathmatch", "Weapon only", "Zombies", "Survival", "Movement", "Party", "RPG", "More modes"];

/** The spec's answers: every list has the modes above; Move to… is kept (a POST changes it) */
function answers(idle = false) {
  const moved: Record<string, string> = {};
  const withModes = (path: string, f: (a: Record<string, unknown>) => Record<string, unknown> = (a) => ({ ...a, modes: MODES })) => (post: boolean, body: Record<string, unknown> | null, target: string | null) => {
    const a = answer(path, post, body, target) as Record<string, unknown> | null;
    if (post || !a || typeof a !== "object") return undefined;
    if (path === "/api/state" && !a.online) return undefined;
    return f(a);
  };
  return {
    moved,
    own: {
      "/api/app/mode-groups": (post: boolean, body: Record<string, unknown> | null) => modeGroupsAnswer(MODES.map((m) => m.id), moved, post, body, CATEGORY),
      "/api/app/start-options": { mode: "classic", modes: MODES },
      "/api/app/saved-settings": withModes("/api/app/saved-settings"),
      // (your game not hosting: the fake app's own answer, which says so)
      ...(idle ? {} : { "/api/state": withModes("/api/state") }),
      "/api/tools/community/origins": ORIGINS,
      "/api/servers/s2/modes": { modes: MODES, mode: "zombie" },
      "/api/extras": withModes("/api/extras", (a) => {
        const s = a.settings as { empty: Record<string, unknown> };
        return { ...a, modes: MODES.map((m) => ({ id: m.id, name: m.name })), settings: { ...s, empty: { ...s.empty, on: true, mode: "" } } };
      }),
    } as Record<string, unknown>,
  };
}

async function shot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/modes-${name}-${page.viewportSize()!.width}.png` });
}
/** A native drop-down's open list doesn't show in a picture: its look-alike (the same options and
 *  group headings, 12 rows high, scrolling) is drawn under the closed select for the shot, then removed. */
async function shotOpen(page: Page, select: Locator, name: string) {
  if (!process.env.LS_SHOTS) return;
  await select.scrollIntoViewIfNeeded();
  await select.evaluate((s) => {
    const x = s as HTMLSelectElement;
    const r = x.getBoundingClientRect();
    const c = x.cloneNode(true) as HTMLSelectElement;
    c.removeAttribute("id");
    c.className = "shot-open-list";
    c.size = 12;
    const below = window.innerHeight - r.bottom > 260;
    const cs = getComputedStyle(x);
    Object.assign(c.style, { position: "fixed", left: `${r.left}px`, top: below ? `${r.bottom + 2}px` : "", bottom: below ? "" : `${window.innerHeight - r.top + 2}px`, width: `${Math.max(r.width, 240)}px`, height: "auto", zIndex: "9999", font: cs.font, color: cs.color, background: cs.backgroundColor === "rgba(0, 0, 0, 0)" ? "#20221c" : cs.backgroundColor, border: "1px solid #555", boxShadow: "0 10px 28px rgba(0,0,0,.55)", padding: "2px", appearance: "auto" });
    document.body.appendChild(c);
    c.value = x.value;
  });
  await shot(page, name);
  await page.evaluate(() => document.querySelectorAll(".shot-open-list").forEach((e) => e.remove()));
}
/** a select's group headings, in order (polled: a select can show before its modes are in) */
const optgroups = (select: Locator) => select.locator("optgroup").evaluateAll((l) => l.map((g) => (g as HTMLOptGroupElement).label));
const groupOfOption = (select: Locator, value: string) => select.locator(`option[value="${value}"]`).evaluate((o) => (o.parentElement as HTMLOptGroupElement).label ?? "");
const headings = (scope: Locator) => scope.locator(".modes-group > .modes-head").allTextContents();

test("Quick play's mode picker: groups in order, Recently played on top, a search keeps the groups", async ({ page }) => {
  const a = answers(true);
  await page.addInitScript(() => localStorage.setItem("ls.playDraft", JSON.stringify({ state: { drafts: {}, recentModes: { cstrike: ["zombie", "surf"] } }, version: 1 })));
  const { errors } = await app(page, "play", { idle: true, own: a.own });
  await page.locator("#start-mode").locator("xpath=..").getByRole("button").first().click();
  const sheet = page.getByRole("dialog", { name: "Pick a mode" });
  await expect(sheet.locator(".modes-group").first()).toBeVisible();
  // Recently played first, then the groups: Classic first, More modes last
  await expect(sheet.locator(".modes-lately, .modes-group").first()).toHaveClass(/modes-lately/);
  expect(await headings(sheet)).toEqual(ORDER);
  // each group's own modes, built-in order first; a Studio or Community mode in the group its category says
  await expect(sheet.locator('.modes-group[data-group="classic"] .mode-name')).toHaveCount(3);
  await expect(sheet.locator('.modes-group[data-group="classic"] .mode-name').first()).toHaveText("Classic");
  await expect(sheet.locator('.modes-group[data-group="party"] .mode-name').last()).toHaveText("Floor is lava");
  await expect(sheet.locator('.modes-group[data-group="dm"] .mode-name').last()).toHaveText("Arms Race");
  await expect(sheet.locator('.modes-group[data-group="more"] .mode-name')).toHaveText(["Jetpacks", "Zombie Hunt"]);
  // badges on what isn't built in
  const card = (name: string) => sheet.locator(".modes-group .mode-wrap", { hasText: name });
  await expect(card("Floor is lava").locator(".src-badge")).toHaveText("Yours");
  await expect(card("Jetpacks").locator(".src-badge")).toHaveText("Community");
  await expect(card("Zombie Hunt").locator(".src-badge")).toHaveText("Added");
  await expect(sheet.locator('.modes-group[data-group="classic"] .src-badge')).toHaveCount(0);
  await shot(page, "1-quick-play-top");
  await sheet.locator('.modes-group[data-group="more"]').scrollIntoViewIfNeeded();
  await shot(page, "2-quick-play-end");
  // a search keeps the groups and leaves out the empty ones
  await sheet.getByRole("searchbox", { name: "Search modes" }).fill("zombie");
  await expect(sheet.locator(".modes-lately")).toHaveCount(0);
  expect(await headings(sheet)).toEqual(["Zombies", "More modes"]);
  await shot(page, "3-quick-play-search");
  await sheet.getByRole("searchbox", { name: "Search modes" }).fill("");
  // Move to…: listed under Movement on this computer, then put back
  await card("Jetpacks").getByRole("button", { name: "Move Jetpacks to…" }).click();
  await shot(page, "4-move-to-menu");
  await page.getByRole("menuitemcheckbox", { name: "Movement" }).click();
  await expect(sheet.locator('.modes-group[data-group="movement"] .mode-name').last()).toHaveText("Jetpacks");
  await expect(sheet.locator('.modes-group[data-group="more"] .mode-name')).toHaveText(["Zombie Hunt"]);
  expect(a.moved).toEqual({ jet: "movement" });
  await card("Jetpacks").getByRole("button", { name: "Move Jetpacks to…" }).click();
  await expect(page.getByRole("menuitem", { name: "Put back where it came" })).toBeVisible();
  await shot(page, "5-move-to-put-back");
  await page.getByRole("menuitem", { name: "Put back where it came" }).click();
  await expect(sheet.locator('.modes-group[data-group="more"] .mode-name')).toHaveText(["Jetpacks", "Zombie Hunt"]);
  expect(a.moved).toEqual({});
  expect(errors).toEqual([]);
});

test("Switch mode while playing, and a server's Modes tab", async ({ page }) => {
  const { errors } = await app(page, "play", { own: answers().own });
  await page.getByRole("button", { name: /Switch mode/ }).first().click();
  const sheet = page.locator(".sheet");
  await expect(sheet.locator(".modes-group").first()).toBeVisible();
  expect(await headings(sheet)).toEqual(ORDER);
  await shot(page, "6-switch-sheet");
  await page.keyboard.press("Escape");
  // a running server's Modes tab: the same cards
  await openPage(page, "servers@s1:modes");
  const content = page.locator(".content");
  await expect(content.locator(".modes-group").first()).toBeVisible({ timeout: 15_000 });
  expect(await headings(content)).toEqual(ORDER);
  await shot(page, "7-server-modes-tab");
  // a stopped server's Modes tab: the mode it starts in, under the same group names
  await openPage(page, "servers@s2:modes");
  const cards = page.locator(".start-mode-cards");
  await expect(cards).toBeVisible({ timeout: 15_000 });
  await expect(cards.locator(".start-mode-group")).toHaveText(ORDER);
  await shot(page, "8-stopped-server-modes-tab");
  expect(errors).toEqual([]);
});

test("Rules' Settings for, its i, and the mode vote list", async ({ page }) => {
  const { errors } = await app(page, "match", { idle: true, own: answers(true).own });
  const select = page.locator(".mode-pick select");
  await expect(select).toBeVisible();
  await expect.poll(() => optgroups(select)).toEqual(ORDER);
  expect(await groupOfOption(select, "lava")).toBe("Party");
  expect(await groupOfOption(select, "jet")).toBe("More modes");
  // a closed select, normal size
  expect((await select.boundingBox())!.height).toBeLessThan(60);
  await shot(page, "9-rules-settings-for-closed");
  await shotOpen(page, select, "10-rules-settings-for-open");
  // the i beside it: the same groups as headings
  await page.locator(".mode-pick").getByRole("button", { name: /Game mode/ }).click();
  const info = page.locator(".options-info");
  await expect(info.locator(".options-info-group")).toHaveText(ORDER);
  await shot(page, "11-rules-settings-for-info");
  await info.getByRole("button", { name: "Close" }).click();
  expect(errors).toEqual([]);
});

test("a server's Start in, and its i", async ({ page }) => {
  const { errors } = await app(page, "play", { idle: true, own: answers(true).own });
  await openPage(page, "servers@s2:overview");
  const select = page.locator(".start-mode select");
  await expect(select).toBeVisible({ timeout: 15_000 });
  await expect.poll(() => optgroups(select)).toEqual(ORDER);
  await expect(select).toHaveValue("zombie");
  expect((await select.boundingBox())!.height).toBeLessThan(60);
  await select.scrollIntoViewIfNeeded();
  await shot(page, "12-server-start-in-closed");
  await shotOpen(page, select, "13-server-start-in-open");
  await page.locator(".start-mode").getByRole("button", { name: /Game mode/ }).click();
  await expect(page.locator(".options-info .options-info-group")).toHaveText(ORDER);
  await shot(page, "14-server-start-in-info");
  expect(errors).toEqual([]);
});

test("Rotation & extras: Which rotation and When it empties", async ({ page }) => {
  const { errors } = await app(page, "extras", { own: answers().own });
  const rot = page.getByRole("combobox", { name: "Which rotation" });
  await expect(rot).toBeVisible({ timeout: 15_000 });
  await expect.poll(() => optgroups(rot)).toEqual(ORDER);
  await shotOpen(page, rot, "15-which-rotation-open");
  await page.locator(".extras-nav").getByText("When it empties", { exact: true }).first().click();
  const empty = page.getByRole("combobox", { name: "Mode to go back to" });
  await expect(empty).toBeVisible();
  await expect.poll(() => optgroups(empty)).toEqual(ORDER);
  expect((await empty.boundingBox())!.height).toBeLessThan(60);
  await shot(page, "16-when-it-empties-closed");
  await shotOpen(page, empty, "17-when-it-empties-open");
  expect(errors).toEqual([]);
});

test("the overlay's Switch menu", async ({ page }) => {
  const { errors } = await app(page, "play", { query: "overlay=1", own: answers().own });
  await page.locator(".ovp").getByRole("button", { name: /Switch/ }).first().click();
  const menu = page.getByRole("menu");
  await expect(menu.locator(".qmenu-head")).toHaveText(ORDER);
  await shot(page, "18-overlay-switch");
  expect(errors).toEqual([]);
});

test("Game Mode Studio: the mode's Category", async ({ page }) => {
  // (the Studio's first load is the slow one)
  test.setTimeout(60_000);
  const sent: string[] = [];
  page.on("request", (r) => {
    if (r.method() === "POST" && /\/api\/tools\/studio\/(graph\/|validate)/.test(r.url())) sent.push(r.postData() ?? "");
  });
  const req = { id: "floor_is_lava", defaultMap: null, maps: [], content: [], known: { components: [], creatures: [], brain: true }, warnings: [], missing: [], installedMaps: [] };
  await fakeAll(page, { own: { "/api/tools/community/origins": ORIGINS } });
  await page.route((u) => u.pathname.startsWith("/api/tools/requirements/"), (r) => r.fulfill({ json: req }));
  await openTool(page, "studio", false);
  await page.getByRole("button", { name: "Blank mode" }).first().click({ timeout: 30_000 });
  await page.getByRole("textbox").last().fill("Floor is lava");
  await page.getByRole("button", { name: "Create", exact: true }).last().click();
  // (a small window starts with Details folded)
  const title = page.getByRole("heading", { name: "This mode" });
  const details = page.getByRole("button", { name: "Details", exact: true });
  await expect(title.or(details).first()).toBeVisible({ timeout: 20_000 });
  if (!(await title.isVisible())) await details.click();
  await expect(title).toBeVisible({ timeout: 10_000 });
  const cat = page.getByRole("combobox", { name: "Category" });
  await expect(cat).toHaveValue("");
  await expect(cat.locator("option")).toHaveText(["None (listed under More modes)", ...ORDER.slice(0, -1)]);
  await cat.selectOption("party");
  await expect(cat).toHaveValue("party");
  await expect.poll(() => sent.some((b) => b.includes('"category":"party"')), { timeout: 10_000 }).toBe(true);
  await shot(page, "19-studio-category");
});

