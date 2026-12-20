// UX pass 4 (ux4-120): a server's page in five sections (serverSections.ts, SectionBar.tsx), your
// game as the first row of Host's list with its own sectioned page (YourGame.tsx), Settings ›
// Overlay as the overlay settings' one home, and Bots as bot count's. Every old way in still
// works: tab ids, older tab names, page ids, "servers@<id>:<tab>", the Go menu, Jump to.
// The app's own page with the whole fake app behind it (fake-app/fake-api.ts, the same answers
// `npm run fake:app` gives):   npx playwright test -c tests/bots.config.ts server-sections
// LS_SHOTS=<folder> also saves pictures.
import { expect, test, type Page } from "@playwright/test";
import { answer, resetFake } from "./fake-app/fake-api";

const MOD = process.platform === "darwin" ? "Meta" : "Control";
type Post = [string, Record<string, unknown> | null];

async function app(page: Page, section = "play", o: { saved?: Record<string, string>; /** your game not hosting */ idle?: boolean } = {}) {
  resetFake();
  const errors: string[] = [];
  const posts: Post[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    const body = post ? (req.postDataJSON() as Record<string, unknown> | null) : null;
    if (post) posts.push([url.pathname, body]);
    const target = (await req.headerValue("x-target")) || null;
    if (o.idle && url.pathname === "/api/state" && (!target || target === "local")) return r.fulfill({ json: { online: false, reason: "The game isn't running.", reason_key: "game.offline", game_open: false } });
    return r.fulfill({ json: answer(url.pathname, post, body, target === "local" ? null : target) ?? {} });
  });
  await page.addInitScript(([s, saved]) => {
    if (sessionStorage.getItem("ls-test-init")) return;
    sessionStorage.setItem("ls-test-init", "1");
    localStorage.setItem("ls.section", s);
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
    for (const [k, v] of Object.entries(saved)) localStorage.setItem(k, v);
  }, [section, o.saved ?? {}] as const);
  await page.goto("/");
  await expect(page.locator(".shell")).toBeVisible();
  return { errors, posts };
}
const side = (page: Page) => page.locator("aside");
// Your game's page: its bar of sections and its tabs (SectionBar)
const bar = (page: Page) => page.locator(".sec-bar");
const tabs = (page: Page) => page.locator(".sec-tabs");
const section = (page: Page, name: string) => bar(page).locator(".sec-btn", { hasText: name });
// a server's page: its list down the left (SideNav), each section a heading, its tabs the items
// (a tab's own parts, Rotation & extras' say, are indented under it: .settings-nav-sub)
const list = (page: Page) => page.locator(".server-nav .settings-nav");
const esc = (x: string) => x.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
const item = (page: Page, name: string | RegExp) => list(page).locator(".settings-nav-item:not(.settings-nav-sub)").filter({ hasText: typeof name === "string" ? new RegExp(`^\\s*${esc(name)}\\s*\\d*\\s*$`) : name });
/** the open tab's item (with its own parts open under it, it's "location": the part is the page) */
const current = (page: Page) => list(page).locator(".settings-nav-item:not(.settings-nav-sub)[aria-current]");
const group = (page: Page, sec: string) => list(page).locator(".settings-nav-group").filter({ has: page.locator(".settings-nav-head", { hasText: new RegExp(`^${sec}$`) }) });
const inSection = (page: Page, sec: string) => expect(group(page, sec).locator(".settings-nav-item:not(.settings-nav-sub)[aria-current]")).toHaveCount(1);
/** Goes to a page as the app's own code does (hubs.ts openPage: links, Jump to, the Go menu). */
const openPage = (page: Page, key: string) => page.evaluate((k) => import("/src/hubs.ts").then((m) => m.openPage(k, null)), key);
const openServerTab = (page: Page, tab: string) => page.evaluate((t) => import("/src/store.ts").then((m) => m.useNav.getState().openServerTab(t as never)), tab);
async function openServer(page: Page, name: string) {
  const host = side(page).locator(".hub-head", { hasText: "Host" });
  if (!(await side(page).locator(".side-server").first().isVisible().catch(() => false))) await host.click();
  await side(page).locator(".side-server", { hasText: name }).click();
  await expect(page.locator(".server-title")).toContainText(name);
}
async function shot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/ux4-${name}-${page.viewportSize()!.width}.png` });
}

// every tab of today's page, by section (the "where each tab went" table)
const PLACED: [string, string[]][] = [
  ["Overview", ["Overview", "Health", "Who can join"]],
  ["Game", ["Modes", "Rotation & extras", "Rules", "Bots", "Mic spammers", "AI & voice", "Effects", "Add-ons"]],
  ["Players", ["Players", "Moderation", "Admins", "Stats", "Welcome page"]],
  ["Library", ["Maps", "Mods", "Skins & models", "Sounds", "Get maps & more", "Community content"]],
  ["Advanced", ["Spectators & demos", "Shared control", "Website, downloads & Discord"]],
];

test("a server's page: five sections, each a heading with its tabs as items; all 25 of today's tabs are there and open", async ({ page }) => {
  const { errors } = await app(page);
  // (the Linux server has every tab, Website, downloads & Discord included)
  await openServer(page, "Surf EU");
  await expect(list(page).locator(".settings-nav-head")).toHaveText(PLACED.map(([s]) => s));
  let n = 0;
  for (const [sec, names] of PLACED) {
    await expect(group(page, sec).locator(".settings-nav-item:not(.settings-nav-sub)")).toHaveText(names);
    for (const name of names) {
      const tab = item(page, name);
      await tab.click();
      await expect(tab).toHaveAttribute("aria-current", /^(page|location)$/);
      await inSection(page, sec);
      // its own page opened, without a crash
      await page.waitForTimeout(150);
      expect(errors, `${sec} › ${name}`).toEqual([]);
      n++;
    }
  }
  expect(n).toBe(25);
  expect(errors).toEqual([]);
});

test("the server page opens where you were", async ({ page }) => {
  const { errors } = await app(page);
  await openServer(page, "Dust2 only");
  await expect(current(page)).toHaveText("Overview");
  await inSection(page, "Overview");
  await item(page, /^\s*Moderation/).click();
  await expect(current(page)).toHaveText(/^Moderation/);
  // another server opens on the same tab, as before
  await openServer(page, "Zombie night");
  await expect(current(page)).toHaveText(/^Moderation/);
  expect(errors).toEqual([]);
});

test("what needs a look is counted on its item: reports (Moderation), updates (Health)", async ({ page }) => {
  await app(page);
  await openServer(page, "Dust2 only");
  await expect(item(page, /^\s*Health/).locator(".attn")).toHaveText("2");
  await expect(item(page, /^\s*Moderation/).locator(".attn")).toHaveText("2");
  // (a heading is a title, not a choice: no count, nothing to press)
  await expect(list(page).locator(".settings-nav-head .attn")).toHaveCount(0);
  await expect(list(page).locator(".settings-nav-head button")).toHaveCount(0);
  await shot(page, "server-players");
});

test("old ways in: tab ids, older tab names and section names, servers@<id>:<tab>, Jump to", async ({ page }) => {
  const { errors } = await app(page);
  await openServer(page, "Dust2 only");
  const selected = current(page);
  // a tab by its id (links on other tabs, the phone's Players button)
  await openServerTab(page, "welcome");
  await expect(selected).toHaveText("Welcome page");
  await inSection(page, "Players");
  // older names redirect: community → Moderation, friends → Who can join, voice/chatty → AI & voice
  for (const [old, now] of [["community", /^Moderation/], ["friends", /^Who can join/], ["voice", /^AI & voice/], ["chatty", /^AI & voice/], ["aiConversation", /^AI & voice/], ["getMore", /^Get maps & more/]] as const) {
    await openServerTab(page, old);
    await expect(selected).toHaveText(now);
  }
  // a section's name opens its first tab
  await openServerTab(page, "advanced");
  await expect(selected).toHaveText("Spectators & demos");
  // a deep link from anywhere: servers@<id>:<tab>
  await openPage(page, "play");
  await expect(page.locator(".server-title")).toHaveCount(0);
  await openPage(page, "servers@s1:stats");
  await expect(page.locator(".server-title")).toContainText("Dust2 only");
  await expect(selected).toHaveText("Stats");
  await openPage(page, "servers@s2");
  await expect(page.locator(".server-title")).toContainText("Zombie night");
  // Jump to finds the open server's tabs
  await page.keyboard.press(`${MOD}+k`);
  await page.getByRole("combobox", { name: "Jump to" }).fill("rotation");
  // (the page; single settings on it are found too, after it: ux-a-120)
  await page.locator(".jump-palette [role=option]", { hasText: /^Rotation & extras ·/ }).filter({ hasText: "Zombie night" }).click();
  await expect(selected).toHaveText("Rotation & extras");
  await inSection(page, "Game");
  // its own parts under it, the first open
  await expect(list(page).locator('.settings-nav-sub[aria-current="page"]')).toHaveText("Map rotation");
  // its updates: one notice at the top (What's in them opens Health), not the strip too
  await openServer(page, "Dust2 only");
  await expect(page.locator(".strip-pill-btn")).toHaveCount(0);
  await page.locator(".server-notice").getByRole("button", { name: "What's in them" }).click();
  await page.getByRole("button", { name: "Open Health" }).click();
  await expect(selected).toHaveText(/^Health/);
  expect(errors).toEqual([]);
});

test("the header says each thing once: one update notice, the needs-a-look count only, the section's purpose over the tab", async ({ page }) => {
  const { errors, posts } = await app(page);
  await openServer(page, "Dust2 only");
  // one notice about this server's updates: not the app-wide Files bar, the strip's pill or a line on Overview
  const notice = page.locator(".server-notice");
  await expect(notice).toHaveCount(1);
  await expect(notice).toContainText("Updates waiting for this server (plugins, bot brain).");
  await expect(page.locator(".files-bar:not(.server-notice)")).toHaveCount(0);
  await expect(page.locator(".strip-pill-btn")).toHaveCount(0);
  await expect(page.getByText("Loner-Strike updates are waiting for this server")).toHaveCount(0);
  // What's in them: the parts by name, Update now there too
  await notice.getByRole("button", { name: "What's in them" }).click();
  const sheet = page.getByRole("dialog");
  await expect(sheet).toContainText(/Strike.s own plugins/);
  await expect(sheet).toContainText("The bot brain (ReGameDLL)");
  await sheet.getByRole("button", { name: "Close" }).click();
  // Update now: this server's apply-updates
  await notice.getByRole("button", { name: "Update now" }).click();
  await expect.poll(() => posts.some(([p]) => p === "/api/servers/s1/apply-updates")).toBe(true);
  // on Health its Updates block says it, so the notice steps aside
  await item(page, /^\s*Health/).click();
  await expect(notice).toHaveCount(0);
  await expect(page.locator(".update-note")).toBeVisible();
  // only what needs a look is counted; the open section's purpose over its tab
  await expect(item(page, /^\s*Health/).locator(".attn")).toHaveText("2");
  await expect(page.locator(".sec-why")).toHaveText("Is it up, can people get in");
  await item(page, "Modes").click();
  // (and whose these are: ux-b-120)
  await expect(page.locator(".sec-why")).toHaveText("What's played and how · Dust2 only's own. Your game's are in Play.");
  // × hides it until something new is waiting
  await item(page, "Overview").click();
  await expect(notice).toHaveCount(1);
  await notice.getByRole("button", { name: "Hide until new updates" }).click();
  await expect(notice).toHaveCount(0);
  // a server without updates: no notice; the Linux one too
  await openServer(page, "Surf EU");
  await expect(notice).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("a server shared with you: every section shows, tabs not for your role are dimmed and say whose", async ({ page }) => {
  const { errors } = await app(page);
  await openServer(page, "Pals' pub");
  // a moderator starts on Players
  await inSection(page, "Players");
  await expect(item(page, /^\s*Admins/)).toHaveClass(/muted/);
  await expect(item(page, /^\s*Admins/)).toHaveAttribute("title", /.+/);
  await expect(group(page, "Game").locator(".settings-nav-item").first()).toHaveClass(/muted/);
  await group(page, "Game").locator(".settings-nav-item").first().click();
  await expect(page.getByText("Only the server's owner")).toBeVisible();
  expect(errors).toEqual([]);
});

test("keyboard: arrows move along the list's items, over the headings", async ({ page }) => {
  await app(page);
  await openServer(page, "Dust2 only");
  await item(page, "Who can join").focus();
  await page.keyboard.press("ArrowDown");
  await expect(item(page, "Modes")).toBeFocused();
  await page.keyboard.press("End");
  const last = list(page).locator(".settings-nav-item").last();
  await expect(last).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(last).toHaveAttribute("aria-current", "page");
  await inSection(page, "Advanced");
});

test("Your game is the first row of Host's list; its page has Overview, Game, Players and Library", async ({ page }) => {
  const { errors } = await app(page, "servers");
  const rows = side(page).locator(".side-server");
  await expect(rows.nth(0)).toContainText("All servers");
  await expect(rows.nth(1)).toContainText("Your game");
  // the four people rows are gone from the sidebar (they're tabs of Your game now)
  await expect(side(page).getByRole("button", { name: "Moderation" })).toHaveCount(0);
  await expect(side(page).locator(".nav-subgroup", { hasText: "Your game" })).toHaveCount(0);
  await rows.nth(1).click();
  await expect(page.locator(".server-title")).toHaveText("Your game");
  await expect(rows.nth(1)).toHaveAttribute("aria-current", "page");
  await expect(bar(page).locator(".sec-name")).toHaveText(["Overview", "Game", "Players", "Library"]);
  await expect(page.locator(".yg-card").first()).toContainText("Hosting now");
  await shot(page, "your-game-overview");
  // Game: links to the Play pages, each with a way back
  await section(page, "Game").click();
  await expect(page.locator(".yg-link b")).toHaveText(["Quick play", "Bots", "Rules", "Effects", "Add-ons", "Rotation & extras", "Play with friends"]);
  await page.locator(".yg-link", { hasText: "Rules" }).click();
  await expect(page.getByRole("heading", { name: "Rules", level: 2 })).toBeVisible();
  await page.getByRole("button", { name: "Back to Your game" }).click();
  await expect(section(page, "Game")).toHaveAttribute("aria-current", "true");
  // Players: who's on, then the four people pages
  await section(page, "Players").click();
  await expect(tabs(page).getByRole("tab")).toHaveText(["Players", /^Moderation/, "Admins", "Stats", "Welcome page"]);
  await tabs(page).getByRole("tab", { name: /^Moderation/ }).click();
  await expect(page.locator(".server-title")).toHaveText("Your game");
  await expect(tabs(page).getByRole("tab", { name: /^Moderation/ })).toHaveAttribute("aria-selected", "true");
  await shot(page, "your-game-moderation");
  // Back goes back a tab (each is its own page, as before)
  await tabs(page).getByRole("tab", { name: "Stats" }).click();
  await page.goBack();
  await expect(tabs(page).getByRole("tab", { name: /^Moderation/ })).toHaveAttribute("aria-selected", "true");
  // Library: links, with the mods update count
  await section(page, "Library").click();
  await expect(page.locator(".yg-link", { hasText: "Mods" }).locator(".attn")).toHaveText("1");
  expect(errors).toEqual([]);
});

test("old page ids open your game's tabs: saved place, the Go menu, Jump to, ⌘3", async ({ page }) => {
  // an app left on 1.1's Moderation id ("community")
  const { errors } = await app(page, "community");
  await expect(page.locator(".server-title")).toHaveText("Your game");
  await expect(tabs(page).getByRole("tab", { name: /^Moderation/ })).toHaveAttribute("aria-selected", "true");
  // the macOS Go menu's items
  for (const [id, tab] of [["stats", "Stats"], ["admins", "Admins"], ["welcome", "Welcome page"], ["moderation", /^Moderation/]] as const) {
    await page.evaluate((d) => window.dispatchEvent(new CustomEvent("ls-menu", { detail: `section:${d}` })), id);
    await expect(tabs(page).getByRole("tab", { name: tab })).toHaveAttribute("aria-selected", "true");
  }
  await page.evaluate(() => window.dispatchEvent(new CustomEvent("ls-menu", { detail: "section:yourgame" })));
  await expect(page.locator(".server-title")).toHaveText("Your game");
  // Jump to: "Moderation (your game)"
  await openPage(page, "play");
  await page.keyboard.press(`${MOD}+k`);
  await page.getByRole("combobox", { name: "Jump to" }).fill("welcome");
  await page.locator(".jump-palette [role=option]", { hasText: "Welcome page (your game)" }).click();
  await expect(tabs(page).getByRole("tab", { name: "Welcome page" })).toHaveAttribute("aria-selected", "true");
  // ⌘3 (Host) reopens it, the hub's last page
  await openPage(page, "play");
  await page.keyboard.press(`${MOD}+3`);
  await expect(tabs(page).getByRole("tab", { name: "Welcome page" })).toHaveAttribute("aria-selected", "true");
  // yourgame:<section> opens a section
  await openPage(page, "yourgame:library");
  await expect(section(page, "Library")).toHaveAttribute("aria-current", "true");
  expect(errors).toEqual([]);
});

test("Settings › Overlay is the overlay settings' home; What it looks like shows them with a link there", async ({ page }) => {
  const { errors, posts } = await app(page, "settings");
  // (each of Settings' parts is its own view, picked in the list on the left)
  await page.locator(".settings-nav").getByRole("button", { name: /^Overlay/ }).click();
  const ov = page.locator("#settings-overlay");
  await expect(ov.getByRole("heading", { name: "Overlay" })).toBeVisible();
  const borderless = ov.getByRole("switch", { name: "Start the game as a borderless window" });
  await expect(borderless).toHaveAttribute("aria-checked", "false");
  await borderless.click();
  await expect.poll(() => posts.find(([p]) => p === "/api/app/overlay/settings")?.[1]).toEqual({ borderless: true });
  await expect(borderless).toHaveAttribute("aria-checked", "true");
  await expect(ov.getByRole("switch", { name: "Open the in-game menu instead of the overlay" })).toHaveAttribute("aria-checked", "true");
  await expect(ov).toContainText("Phone access is on");
  // the overlay key: on by default (F9), another key, said plainly; off
  const key = ov.getByRole("switch", { name: "Overlay key" });
  await expect(key).toHaveAttribute("aria-checked", "true");
  await expect(ov.locator(".overlay-key-setting")).toContainText("Press F9 in a game you started or joined from");
  await ov.getByRole("combobox", { name: "The overlay key" }).selectOption("f8");
  await expect.poll(() => posts.find(([p, b]) => p === "/api/app/overlay/settings" && b?.key)?.[1]).toEqual({ key: "f8" });
  await expect(ov.locator(".overlay-key-setting")).toContainText("Press F8");
  // (the select and the switch side by side)
  const [sel, sw] = [await ov.getByRole("combobox", { name: "The overlay key" }).boundingBox(), await key.boundingBox()];
  expect(Math.abs(sel!.y + sel!.height / 2 - (sw!.y + sw!.height / 2))).toBeLessThan(8);
  await key.click();
  await expect(key).toHaveAttribute("aria-checked", "false");
  await expect(ov.locator(".overlay-key-setting")).toContainText("no key is bound for the overlay");
  await ov.getByRole("button", { name: "Open the overlay" }).click();
  await expect.poll(() => posts.some(([p]) => p === "/api/app/overlay")).toBe(true);
  await shot(page, "settings-overlay");
  // the phone page's switch is Settings › Phone's
  await ov.getByRole("button", { name: "Use on your phone →" }).click();
  await expect(page.locator(".settings-lit")).toContainText("Use on your phone");
  // the side list: back to Overlay
  await page.locator(".settings-nav").getByRole("button", { name: /^Overlay/ }).click();
  await expect(page.locator(".settings-nav").getByRole("button", { name: /^Overlay/ })).toHaveAttribute("aria-current", "page");
  await expect(ov).toBeVisible();
  // What it looks like: the preview opens over Settings (careerux: no Career › Overlay page), shows the
  // values, and its Change link closes it on Settings › Overlay
  await ov.getByRole("button", { name: "What it looks like →" }).click();
  const line = page.locator(".ovsetline");
  await expect(line).toContainText("Borderless window on · in-game menu on · phone page on");
  await expect(page.locator(".ovs .ck")).toHaveCount(0);
  await line.getByRole("button", { name: "Change in Settings › Overlay →" }).click();
  await expect(line).toHaveCount(0);
  await expect(ov).toBeVisible();
  expect(errors).toEqual([]);
});

test("bot count: Bots is its home; Quick play and the overlay say they're the same, and when it applies", async ({ page }) => {
  // (Quick play's start form: your game not hosting)
  const { errors, posts } = await app(page, "play", { idle: true });
  const note = page.locator(".same-as");
  await expect(note).toContainText("Same as Bots");
  await expect(note).toContainText("changes apply when you start a game");
  await page.getByRole("group", { name: "Bots" }).getByRole("button", { name: "5", exact: true }).click();
  // (with the mode picked: each mode keeps its own bot count since the per-mode bot count)
  await expect.poll(() => posts.find(([p]) => p === "/api/app/saved-settings/bots")?.[1]).toEqual({ bots: 5, mode: "classic" });
  await note.getByRole("button", { name: "Bots" }).click();
  await expect(page.getByRole("heading", { name: "Bots", level: 2 })).toBeVisible();
  // the Bots page has the same count
  await expect(page.locator("#botCount")).toHaveValue("5");
  expect(errors).toEqual([]);
});

test("phone: the list is a select (the sections its groups), nothing is wider than the screen", async ({ page }) => {
  await page.setViewportSize({ width: 440, height: 900 });
  const { errors } = await app(page);
  await openPage(page, "servers@s3");
  await expect(page.locator(".server-title")).toContainText("Surf EU");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await expect(list(page)).toBeHidden();
  const pick = page.locator(".server-nav .settings-nav-select select");
  expect((await pick.boundingBox())!.width).toBeLessThanOrEqual(440);
  await expect(pick.locator("optgroup")).toHaveCount(5);
  await expect(pick.locator('optgroup[label="Library"] option')).toHaveCount(6);
  await pick.selectOption({ label: "Spectators & demos" });
  await expect(pick).toHaveValue("hltv");
  // a tab with its own parts: those are indented options under it
  await pick.selectOption({ label: "Rotation & extras" });
  await expect(pick).toHaveValue("sub:rotation");
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await shot(page, "server-phone");
  expect(errors).toEqual([]);
});

// U-103: the Who can join tab's top line says what friends need in plain words; the switch keeps its name
test("Who can join: friends need Counter-Strike installed, the own-copy switch as it was", async ({ page }) => {
  const { errors } = await app(page);
  await openServer(page, "My first server");
  await item(page, "Who can join").click();
  // (the server's own game by name: My first server is Counter-Strike 1.6)
  await expect(page.getByText("Friends join My first server. They need Counter-Strike 1.6 installed. Pick how they connect.")).toBeVisible();
  await expect(page.getByText("own copy of Counter-Strike")).toHaveCount(0);
  await expect(page.getByRole("switch", { name: "Allow players with their own copy of the game" })).toBeVisible();
  await shot(page, "who-can-join");
  expect(errors).toEqual([]);
});

test("a new server's Overview: next steps, ticked from what it has, each a link to its tab; gone once all are done", async ({ page }) => {
  const { errors } = await app(page);
  await openServer(page, "My first server");
  const card = page.locator(".next-steps");
  await expect(card.getByRole("heading", { name: "Next steps for a new server" })).toBeVisible();
  await expect(card).toContainText("4 of 4 left");
  await expect(card.getByRole("button")).toHaveText(["Pick its mode →", "Set its map rotation →", "Decide who can join →", "Add an admin →"]);
  await shot(page, "next-steps");
  for (const [step, tab, sec] of [["Set its map rotation →", "Rotation & extras", "Game"], ["Decide who can join →", "Who can join", "Overview"], ["Add an admin →", "Admins", "Players"]] as const) {
    await item(page, "Overview").click();
    await card.getByRole("button", { name: step }).click();
    await expect(current(page)).toHaveText(tab);
    await inSection(page, sec);
  }
  // one left: the rest are ticked, not links
  await openServer(page, "Zombie night");
  await item(page, "Overview").click();
  await expect(card).toContainText("1 of 4 left");
  await expect(card.getByRole("button")).toHaveText(["Add an admin →"]);
  await expect(card.locator("li.done")).toHaveCount(3);
  // all done: no card
  await openServer(page, "Dust2 only");
  await item(page, "Overview").click();
  await expect(page.locator(".server-title")).toContainText("Dust2 only");
  await expect(card).toHaveCount(0);
  expect(errors).toEqual([]);
});
