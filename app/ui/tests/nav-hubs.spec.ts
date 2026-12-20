// 2.0's sidebar (hubs.ts, HubNav.tsx): six hubs, the one you're in unfolded, each reopening its
// last page, ⌘1-⌘6, Jump to (⌘K / Ctrl+K), cross-links and
// the phone's More sheet. The app's own page with every request faked (app-fakes.ts):
//   npx playwright test -c tests/bots.config.ts nav-hubs
// LS_SHOTS=<folder> also saves pictures of the sidebar.
import { expect, test, type Page } from "@playwright/test";
import { open } from "./app-fakes";

const MOD = process.platform === "darwin" ? "Meta" : "Control";
const side = (page: Page) => page.locator("aside");
const hub = (page: Page, name: string) => side(page).locator(".hub-head", { hasText: name });
const career = { careers: [{ id: "c1", name: "Basement", clan: "Basement Heroes", tag: "BH", game: "cstrike", year: 2004, season: "spring", week: 3, played: 2, nights: 10, wins: 1, losses: 1, card: { waiting: 4 } }] };
const SERVERS = { servers: [
  { id: "s1", name: "Dust2 only", state: "running", uptime: 600, outdated: [], shared: null },
  { id: "s2", name: "Zombie night", state: "stopped", uptime: 0, outdated: [], shared: null },
] };
/** Opens the app as someone who already used 2.0 (no "the menu moved" note) */
async function app(page: Page, section = "play", answers: Record<string, unknown> = {}) {
  await page.addInitScript(() => localStorage.setItem("ls.navMoved", "done"));
  const r = await open(page, { section, answers: { "/api/career": career, ...answers } });
  await expect(page.locator(".shell")).toBeVisible();
  return r;
}
async function shot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/${name}-${page.viewportSize()!.width}.png` });
}

test("six hubs: the one you're in unfolds, the others are one row with a line and a pill", async ({ page }) => {
  await app(page, "play", { "/api/servers": SERVERS });
  await expect(page.getByRole("heading", { name: "Start a game" })).toBeVisible();
  await expect(side(page).locator(".hub-head")).toHaveCount(6);
  for (const name of ["Career", "Play", "Host", "Create", "Library", "Community"]) await expect(hub(page, name)).toBeVisible();
  // Play is open on Quick play (the page's title stays Start a game)
  await expect(hub(page, "Play")).toHaveAttribute("aria-expanded", "true");
  await expect(side(page).getByRole("button", { name: "Quick play" })).toHaveAttribute("aria-current", "page");
  await expect(side(page).getByRole("button", { name: "Find servers" })).toBeVisible();
  // the folded hubs: what they'd open, and their pills
  await expect(hub(page, "Career")).toContainText("Week 3 · Basement Heroes");
  await expect(hub(page, "Career").locator(".attn")).toHaveText("4");
  await expect(hub(page, "Host")).toContainText("1 of 2 running");
  await expect(hub(page, "Host")).toHaveAttribute("aria-expanded", "false");
  await expect(side(page).getByRole("button", { name: "Moderation" })).toHaveCount(0);
  // Settings stays at the bottom
  await expect(page.locator(".nav-pinned").getByRole("button", { name: "Settings" })).toBeVisible();
  await shot(page, "hubs-play");
});

test("Host has your game and your servers; your game's people pages are its Players tabs, Moderation keeps its id", async ({ page }) => {
  await app(page, "play", { "/api/servers": SERVERS });
  await hub(page, "Host").click();
  await expect(hub(page, "Host")).toHaveAttribute("aria-expanded", "true");
  const host = side(page).locator(".hub-pages");
  await expect(host.getByRole("button", { name: /Dust2 only/ })).toBeVisible();
  // (ux4: "Your game" is the list's first row; its Moderation, Stats, Admins and Welcome page are tabs of its page)
  await expect(host.locator(".side-server").nth(1)).toContainText("Your game");
  for (const name of ["Moderation", "Stats", "Admins", "Welcome page"]) await expect(host.getByRole("button", { name, exact: true })).toHaveCount(0);
  await shot(page, "hubs-host");
  await host.locator(".side-server", { hasText: "Your game" }).click();
  await page.locator(".sec-bar .sec-btn", { hasText: "Players" }).click();
  await page.locator(".sec-tabs").getByRole("tab", { name: /^Moderation/ }).click();
  await expect.poll(() => page.evaluate(() => localStorage.getItem("ls.section"))).toBe("moderation");
  await expect(host.locator(".side-server", { hasText: "Your game" })).toHaveAttribute("aria-current", "page");
});

test("a 1.1 app left on Moderation (id community) opens on Moderation", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.navMoved", "done"));
  await open(page, { section: "community", answers: { "/api/career": career } });
  await expect(page.locator(".sec-tabs").getByRole("tab", { name: /^Moderation/ })).toHaveAttribute("aria-selected", "true");
  await expect(side(page).locator(".side-server", { hasText: "Your game" })).toHaveAttribute("aria-current", "page");
  await expect(hub(page, "Host")).toHaveAttribute("aria-expanded", "true");
});

test("a click on a hub reopens its last page", async ({ page }) => {
  await app(page, "play");
  await side(page).getByRole("button", { name: "Rules" }).click();
  await expect.poll(() => page.evaluate(() => localStorage.getItem("ls.section"))).toBe("match");
  await hub(page, "Library").click();
  await expect(side(page).getByRole("button", { name: "Maps", exact: true })).toHaveAttribute("aria-current", "page");
  await side(page).getByRole("button", { name: "Sounds" }).click();
  // Play folded says where a click goes, and goes there
  await expect(hub(page, "Play")).toContainText("Rules");
  await hub(page, "Play").click();
  await expect(side(page).getByRole("button", { name: "Rules" })).toHaveAttribute("aria-current", "page");
  await hub(page, "Library").click();
  await expect(side(page).getByRole("button", { name: "Sounds" })).toHaveAttribute("aria-current", "page");
  // remembered across a restart (the fake app opens on Play again)
  await page.reload();
  await hub(page, "Library").click();
  await expect(side(page).getByRole("button", { name: "Sounds" })).toHaveAttribute("aria-current", "page");
});

test("⌘1-⌘6 open the hubs", async ({ page }) => {
  await app(page, "play");
  await page.locator("main").click({ position: { x: 5, y: 5 } });
  await page.keyboard.press(`${MOD}+5`);
  await expect(side(page).getByRole("button", { name: "Maps", exact: true })).toHaveAttribute("aria-current", "page");
  await page.keyboard.press(`${MOD}+3`);
  await expect(hub(page, "Host")).toHaveAttribute("aria-expanded", "true");
  await page.keyboard.press(`${MOD}+1`);
  await expect(hub(page, "Career")).toHaveAttribute("aria-current", "page");
  await page.keyboard.press(`${MOD}+2`);
  await expect(side(page).getByRole("button", { name: "Quick play" })).toHaveAttribute("aria-current", "page");
});

test("Jump to (⌘K): pages by name, hub or other words; Enter goes", async ({ page }) => {
  await app(page, "play", { "/api/servers": SERVERS });
  await page.keyboard.press(`${MOD}+k`);
  const dlg = page.getByRole("dialog", { name: "Jump to" });
  await expect(dlg).toBeVisible();
  await expect(dlg.getByRole("combobox")).toBeFocused();
  // with nothing typed: every page
  await expect(dlg.getByRole("option").first()).toBeVisible();
  await dlg.getByRole("combobox").fill("rules");
  await expect(dlg.getByRole("option").first()).toContainText("Rules");
  await shot(page, "jump");
  await page.keyboard.press("Enter");
  await expect(dlg).toBeHidden();
  await expect(side(page).getByRole("button", { name: "Rules" })).toHaveAttribute("aria-current", "page");
  // other words: GameBanana finds Get maps & more; a server by its name
  await side(page).locator(".jump-btn").click();
  await dlg.getByRole("combobox").fill("gamebanana");
  await expect(dlg.getByRole("option").first()).toContainText("Get maps & more");
  await dlg.getByRole("combobox").fill("zombie night");
  await expect(dlg.getByRole("option").first()).toContainText("Zombie night");
  // ⌘K again closes it
  await page.keyboard.press(`${MOD}+k`);
  await expect(dlg).toBeHidden();
});

test("Create: only the current group stays open; peek at another", async ({ page }) => {
  await app(page, "play");
  await hub(page, "Create").click();
  await expect(side(page).getByRole("button", { name: "Overview" })).toHaveAttribute("aria-current", "page");
  // from the overview: all folded, with counts
  const fold = side(page).locator(".hub-group-fold");
  await expect(fold).toHaveCount(3);
  await expect(fold.nth(1)).toContainText("Test & fix · 5");
  await fold.nth(1).click();
  await expect(side(page).getByRole("button", { name: "Replay" })).toBeVisible();
  await expect(side(page).getByRole("button", { name: "Map editor" })).toHaveCount(0);
  // Create's overview lists Create's tools only (the Library's and Community's are in their hubs)
  await expect(page.locator("main h2", { hasText: "Create" })).toBeVisible();
  await expect(page.locator(".tools-card", { hasText: "Spray maker" })).toHaveCount(0);
  await expect(page.locator(".tools-card", { hasText: "Weapon Studio" })).toBeVisible();
  await shot(page, "hubs-create");
});

test("a short window with Create unfolded: the sidebar scrolls as one column, Settings stays pinned (r5 V-004)", async ({ page }) => {
  await page.setViewportSize({ width: 1024, height: 680 });
  await app(page, "play");
  await hub(page, "Create").click();
  const fold = side(page).locator(".hub-group-fold");
  await fold.nth(0).click();
  await side(page).getByRole("button", { name: "Game Mode Studio" }).click();
  await side(page).locator(".hub-group-fold", { hasText: "Test & fix" }).click();
  const settings = await side(page).locator(".nav-pinned").boundingBox();
  expect(settings!.y + settings!.height).toBeLessThanOrEqual(680);
  // the open hub's pages have no scroll box of their own (they had about five rows in one): the
  // whole list scrolls, with the page you're on in view
  const pages = side(page).locator(".hub.open .hub-pages");
  expect(await pages.evaluate((n) => n.scrollHeight <= n.clientHeight + 1)).toBe(true);
  expect(await side(page).locator(".nav").evaluate((n) => n.scrollHeight > n.clientHeight)).toBe(true);
  await expect(side(page).getByRole("button", { name: "Game Mode Studio" })).toBeInViewport();
  await shot(page, "hubs-create-short");
  // the hubs below are a scroll away, above Settings
  await hub(page, "Community").scrollIntoViewIfNeeded();
  const b = await hub(page, "Community").boundingBox();
  expect(b!.y + b!.height).toBeLessThanOrEqual(settings!.y + 1);
});

test("a studio picked while Create's page is still loading is the page you're on at once (r63 WebKit)", async ({ page }) => {
  test.setTimeout(60_000);
  // (the Tools page and its tools load slowly, as on a busy machine or WebKit's first open)
  await page.route((u) => /\/src\/views\/tools\//.test(u.pathname), async (r) => {
    await new Promise((done) => setTimeout(done, 1000));
    await r.fallback();
  });
  await page.setViewportSize({ width: 1024, height: 680 });
  await app(page, "play");
  await hub(page, "Create").click();
  await side(page).locator(".hub-group-fold").nth(0).click();
  const studio = side(page).getByRole("button", { name: "Game Mode Studio" });
  await studio.click();
  // marked before its page is up (well before: it takes seconds here), and its group stays open
  // when another is looked in
  const soon = { timeout: 600 };
  await expect(studio).toHaveAttribute("aria-current", "page", soon);
  await expect(page.locator(".tools-head h2")).toHaveCount(0);
  await side(page).locator(".hub-group-fold", { hasText: "Test & fix" }).click();
  await expect(studio).toBeVisible(soon);
  await expect(side(page).getByRole("button", { name: "Replay" })).toBeVisible(soon);
  await expect(studio).toHaveAttribute("aria-current", "page", soon);
  // and the page that comes up is that studio
  await expect(page.locator(".tools-head h2")).toHaveText("Game Mode Studio", { timeout: 45_000 });
});

test("a single-page hub that's open (Career) takes only its row", async ({ page }) => {
  await app(page, "career");
  const c = await hub(page, "Career").boundingBox();
  const p = await hub(page, "Play").boundingBox();
  expect(p!.y - (c!.y + c!.height)).toBeLessThan(12);
});

test("cross-links: Bots ↔ Bot people, Playtest, Back to", async ({ page }) => {
  await app(page, "bots");
  await page.getByRole("button", { name: /Who the bots are: Bot people/ }).click();
  await expect(side(page).getByRole("button", { name: "Bot people" })).toHaveAttribute("aria-current", "page");
  // (Bot people sits beside Bots in Play since ux-a-120: the sidebar stays where it was)
  await expect(hub(page, "Play")).toHaveAttribute("aria-expanded", "true");
  const back = page.locator(".back-pill");
  await expect(back).toHaveText(/Back to Bots/);
  await shot(page, "back-pill");
  await back.click();
  await expect(page.getByRole("heading", { name: "Bots", exact: true, level: 2 })).toBeVisible();
  await expect(back).toHaveCount(0);
});

test("Play's banner after Playtest says where you came from", async ({ page }) => {
  await app(page, "play");
  // (as Playtest leaves it: the studio is where it came from)
  await page.evaluate(async () => {
    // (the module the app loaded: after an edit Vite serves it with a ?t= stamp)
    const url = performance.getEntriesByType("resource").map((e) => e.name).find((n) => /\/src\/hubs\.ts/.test(n)) ?? "/src/hubs.ts";
    const m = await import(/* @vite-ignore */ url);
    m.useOrigin.getState().set({ key: "tools:weapons", label: "Weapon Studio" });
  });
  await expect(page.locator(".banner", { hasText: "You came from Weapon Studio." })).toBeVisible();
  await expect(page.getByRole("button", { name: "Edit in Weapon Studio" })).toBeVisible();
  // (one way back, not two: the banner's Edit in)
  await expect(page.locator(".back-pill")).toHaveCount(0);
  await shot(page, "play-edit-in");
});

test("phone: the bottom bar stays; More lists the hubs with Jump to on top", async ({ page }) => {
  await page.setViewportSize({ width: 440, height: 900 });
  await app(page, "play", { "/api/servers": SERVERS });
  const bar = page.getByRole("navigation", { name: "Sections" });
  // the same four tabs with or without servers, named like the desktop hubs (Host, not Servers), with Career
  const tabs = ["Play", "Career", "Players", "Host", "More"];
  await expect(bar.getByRole("button")).toHaveText(tabs.map((x) => new RegExp(`^${x}`)));
  await bar.getByRole("button", { name: "Career" }).click();
  await expect(bar.getByRole("button", { name: "Career" })).toHaveAttribute("aria-current", "page");
  await bar.getByRole("button", { name: "Host" }).click();
  await expect(bar.getByRole("button", { name: "Host" })).toHaveAttribute("aria-current", "page");
  await bar.getByRole("button", { name: "More" }).click();
  const sheet = page.locator(".more-sheet");
  await expect(sheet.locator(".jump-btn")).toBeVisible();
  await expect(sheet.locator(".hub-head")).toHaveCount(6);
  await shot(page, "phone-more");
  await sheet.locator(".hub-head", { hasText: "Library" }).click();
  await expect(page.getByRole("heading", { name: "Maps", level: 2 })).toBeVisible();
});

test("phone: the bottom bar is the same without servers (Bots doesn't swap in)", async ({ page }) => {
  await page.setViewportSize({ width: 440, height: 900 });
  await app(page, "play", { "/api/servers": { servers: [] } });
  const bar = page.getByRole("navigation", { name: "Sections" });
  await expect(bar.getByRole("button")).toHaveText(["Play", "Career", "Players", "Host", "More"].map((x) => new RegExp(`^${x}`)));
});

test("⌘K in the map editor is the editor's palette, not Jump to", async ({ page }) => {
  await app(page, "play");
  await page.evaluate(async () => {
    const at = (f: RegExp, d: string) => performance.getEntriesByType("resource").map((e) => e.name).find((n) => f.test(n)) ?? d;
    const tp = await import(/* @vite-ignore */ at(/\/src\/stores\/toolPage\.ts/, "/src/stores/toolPage.ts"));
    const st = await import(/* @vite-ignore */ at(/\/src\/store\.ts/, "/src/store.ts"));
    tp.useToolPage.setState({ tool: "editor" });
    st.useNav.setState({ section: "tools" });
  });
  // (the editor's workspace is up: its menu bar is there, and its own palette takes ⌘K)
  await page.evaluate(() => document.body.insertAdjacentHTML("beforeend", '<div class="ed-menubar" id="fake-menubar"></div>'));
  await page.keyboard.press(`${MOD}+k`);
  await page.waitForTimeout(300);
  await expect(page.getByRole("dialog", { name: "Jump to" })).toHaveCount(0);
  // on the editor's start card (no map open, so no palette of its own) ⌘K is Jump to, not a dead key
  await page.evaluate(() => document.getElementById("fake-menubar")?.remove());
  await page.keyboard.press(`${MOD}+k`);
  await expect(page.getByRole("dialog", { name: "Jump to" })).toBeVisible();
});

test("Career → Skin Studio → Back to Career", async ({ page }) => {
  await app(page, "career");
  // (as Career's Clan tab "Open Skin Studio" does)
  await page.evaluate(async () => {
    const url = performance.getEntriesByType("resource").map((e) => e.name).find((n) => /\/src\/hubs\.ts/.test(n)) ?? "/src/hubs.ts";
    const m = await import(/* @vite-ignore */ url);
    await m.crossGo("tools:skins", null, { key: "career", label: "Career · Basement Heroes" });
  });
  await expect(side(page).getByRole("button", { name: "Skin Studio" })).toHaveAttribute("aria-current", "page");
  const back = page.locator(".back-pill");
  await expect(back).toHaveText(/Back to Career · Basement Heroes/);
  await shot(page, "back-to-career");
  await back.click();
  await expect(hub(page, "Career")).toHaveAttribute("aria-current", "page");
  await expect(back).toHaveCount(0);
});

test("Jump to stays put while its list shrinks; New server's buttons stay in view on a short window", async ({ page }) => {
  await app(page, "play", { "/api/servers": SERVERS });
  await page.keyboard.press(`${MOD}+k`);
  const dlg = page.getByRole("dialog", { name: "Jump to" });
  await expect(dlg).toBeVisible();
  const top = (await dlg.boundingBox())!.y;
  await dlg.getByRole("combobox").fill("sk");
  await expect(dlg.getByRole("option").first()).toBeVisible();
  expect(Math.abs((await dlg.boundingBox())!.y - top)).toBeLessThan(2);
  await page.keyboard.press("Escape");
  await hub(page, "Host").click();
  await side(page).getByRole("button", { name: "New server" }).click();
  const make = page.getByRole("dialog", { name: "New server" }).getByRole("button", { name: "Make the server" });
  await expect(make).toBeInViewport();
});
