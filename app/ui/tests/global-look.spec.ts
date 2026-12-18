// The app's global look (round 4, B14): titles draw a plain hyphen while the logo keeps the
// Counter-Strike gunman (U-034); the top strip keeps Live / Not running whole at the 820 px
// minimum width (U-091); with no game, the pages that need one say where to get it instead of
// "Start a game" (U-094); Friends' join address is in a monospace face (U-096). Fake app, Vite only:
//   npx playwright test -c tests/global-look.config.ts        (Chromium at 1440 x 900, and WebKit)
// LS_SHOTS=<folder> also saves the pictures.
import { expect, test, type Page } from "@playwright/test";
import { features, open } from "./app-fakes";

const SHOTS = process.env.LS_SHOTS;
const snap = async (page: Page, name: string) => {
  if (SHOTS) await page.screenshot({ path: `${SHOTS}/${name}-${page.viewportSize()!.width}.png` });
};

/** How wide "-" is drawn in the element's own font, in ems: the gunman is 0.73, a hyphen under 0.5. */
async function hyphenEm(page: Page, selector: string) {
  return page.locator(selector).first().evaluate(async (el) => {
    // (both faces loaded; not fonts.ready, which waits on every other font the page is loading)
    await Promise.race([Promise.all([document.fonts.load(`24px "Counter-Strike"`, "-"), document.fonts.load(`24px "Counter-Strike Text"`, "A"), document.fonts.load(`24px "Counter-Strike Text"`, "-")]), new Promise((r) => setTimeout(r, 4000))]);
    // (a span of its own on the page, in the element's font: React may redraw the element meanwhile)
    const f = getComputedStyle(el);
    const s = document.createElement("span");
    s.textContent = "-";
    s.style.cssText = "position:absolute;left:0;top:0;visibility:hidden;white-space:pre;letter-spacing:0";
    s.style.fontFamily = f.fontFamily;
    s.style.fontWeight = f.fontWeight;
    s.style.fontSize = "100px";
    document.body.appendChild(s);
    const w = s.offsetWidth / 100;
    s.remove();
    if (!(w > 0)) throw new Error(`nothing measured in ${f.fontFamily}`);
    return w;
  });
}

test.describe("titles and the logo", () => {
  test("a title's hyphen is a hyphen; the logo keeps the gunman", async ({ page }) => {
    await open(page, { section: "addons", live: true });
    const title = page.getByRole("heading", { name: "Add-ons", level: 2 });
    await expect(title).toBeVisible();
    expect(await hyphenEm(page, "h2:text-is('Add-ons')")).toBeLessThan(0.5);
    expect(await hyphenEm(page, ".brand")).toBeGreaterThan(0.6);
    // the rest of the title is still the Counter-Strike font
    expect(await title.evaluate((el) => getComputedStyle(el).fontFamily)).toContain("Counter-Strike Text");
    await snap(page, "addons-title");
  });

  test("the setup screen's name keeps the gunman, the Pick modes title doesn't", async ({ page }) => {
    const scan = { installs: [{ hl: "/fake/hl", kind: "steam", games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: false, components: [], foreign: false }] }], catalog: [{ id: "mode-zombie", name: "Zombie Plague", kind: "mode", description: "Humans hold out against an infection", bots: "great" }, { id: "addon-hook", name: "Grappling hook", kind: "addon", description: "Bind a key to +hook" }], native_mac: false };
    await open(page, {
      section: "play",
      noCore: true,
      answers: { "/api/setup/scan": scan, "/api/setup/running": { running: false }, "/api/setup/job": { state: "idle", steps: [], progress: 0 }, "/api/features": features(), "/api/features/get": features(), "/api/downloads": { items: [], percent: null, all_paused: false, wanted: [] } },
    });
    await expect(page.locator(".setup-pane h1.brand-name")).toBeVisible();
    expect(await hyphenEm(page, ".setup-pane h1.brand-name"), await page.locator(".setup-pane h1.brand-name").evaluate((e) => getComputedStyle(e).fontFamily)).toBeGreaterThan(0.6);
    await page.getByRole("button", { name: "Set it up" }).click();
    await page.getByRole("button", { name: "Pick modes…" }).click();
    const sheet = page.getByRole("dialog", { name: "Game modes and add-ons" });
    await expect(sheet).toBeVisible();
    expect(await hyphenEm(page, "[role=dialog] h2, [role=dialog] h3")).toBeLessThan(0.5);
    await snap(page, "setup-pick-modes");
  });
});

test.describe("Friends", () => {
  test("the join address is in a monospace face", async ({ page }) => {
    const share = { installed: true, connected: true, claim: null, phase: "online", error: "", address: { host: "fuzzy-panda.playit.gg", ip: "147.185.221.10", port: 41234 }, account: "you@example.com", name: "Loner-Strike", password: "", method: "playit", tailscale: { installed: false }, port: 27015, shared_port: 27015 };
    await open(page, { section: "friends", live: true, answers: { "/api/share": share, "/api/app/vlans": {} } });
    const address = page.locator(".address").first();
    await expect(address).toContainText("147.185.221.10:41234");
    expect(await address.evaluate((el) => getComputedStyle(el).fontFamily)).toMatch(/monospace/);
    await address.scrollIntoViewIfNeeded();
    await snap(page, "friends-address");
  });
});

test.describe("no game installed", () => {
  for (const [section, heading] of [["match", "Rules"], ["players", "Players"], ["fun", "Effects"]] as const) {
    test(`${heading} says where to get the game, not "Start a game"`, async ({ page }) => {
      await open(page, { section, noGame: true });
      await expect(page.getByRole("heading", { name: heading, level: 2 })).toBeVisible();
      const help = page.getByTestId("no-game-help");
      await expect(help).toBeVisible();
      await expect(help.getByRole("link", { name: "Counter-Strike 1.6" })).toBeVisible();
      await expect(page.getByRole("button", { name: "Start a game" })).toHaveCount(0);
      if (section === "match") await snap(page, "no-game-rules");
    });
  }

  test("Bots says it too, and its AI & voice tab still works", async ({ page }) => {
    await open(page, { section: "bots", noGame: true });
    await expect(page.getByRole("heading", { name: "Bots", level: 2 })).toBeVisible();
    await expect(page.getByTestId("no-game-help")).toBeVisible();
    await expect(page.getByRole("button", { name: "Start a game" })).toHaveCount(0);
    await snap(page, "no-game-bots");
    await page.getByRole("tab", { name: /AI & voice/ }).click();
    await expect(page.getByRole("tab", { name: /AI & voice/ })).toHaveAttribute("aria-selected", "true");
    await expect(page.locator("main")).not.toContainText("Something went wrong");
  });

  test("with the game there, Players still offers Start a game", async ({ page }) => {
    await open(page, { section: "players" });
    await expect(page.getByRole("button", { name: "Start a game" })).toBeVisible();
    await expect(page.getByTestId("no-game-help")).toHaveCount(0);
  });
});

test.describe("the top strip on a narrow window", () => {
  const LONG = "de_dust2_long_custom_remake_final_v3";
  const DOWNLOADING = { "/api/downloads": { items: [{ id: "m1", label: "Map pack", got: 4e7, total: 1e8, percent: 40, wait: null }], percent: 40, all_paused: false } };

  /** Everything in the strip is inside it, and the badge is whole and not trimmed. */
  async function fits(page: Page) {
    const strip = page.locator(".strip").first();
    const s = (await strip.boundingBox())!;
    const badge = (await strip.locator(".strip-actions > .live").boundingBox())!;
    expect(badge.width).toBeGreaterThan(30);
    expect(badge.x + badge.width).toBeLessThanOrEqual(s.x + s.width - 8);
    for (const b of await strip.locator(".strip-actions > :visible").all()) {
      const r = (await b.boundingBox())!;
      expect(r.x + r.width, await b.evaluate((e) => e.className)).toBeLessThanOrEqual(s.x + s.width);
    }
    const badgeText = await strip.locator(".strip-actions > .live").evaluate((e) => e.scrollWidth <= e.clientWidth + 1);
    expect(badgeText).toBe(true);
  }

  for (const width of [820, 900, 1000]) {
    test(`at ${width} px: a long map name, a download going and a busy label`, async ({ page }) => {
      await page.setViewportSize({ width, height: 600 });
      const fake = { section: "bots", live: true, state: { map: LONG }, answers: DOWNLOADING, slow: { "/api/cmd": 4000 } };
      await open(page, fake);
      await expect(page.locator(".dl-icon")).toBeVisible();
      await page.locator(".quick").getByRole("button", { name: "Pause", exact: true }).click();
      await expect(page.locator(".strip-actions .working")).toBeVisible();
      await fits(page);
      // Overlay and Radio keep their names (as icons, for screen readers and the tooltip)
      await expect(page.locator(".strip").getByRole("button", { name: "Overlay" })).toBeVisible();
      await expect(page.locator(".strip").getByRole("button", { name: /Radio/ })).toBeVisible();
      // the map's name trims rather than pushing the buttons off
      const name = page.locator(".strip .map-name");
      await expect(name).toHaveText(LONG);
      expect(await name.evaluate((e) => e.getBoundingClientRect().right)).toBeLessThanOrEqual((await page.locator(".score").boundingBox())!.x);
      await snap(page, "strip-live");
    });

    test(`at ${width} px: the idle strip`, async ({ page }) => {
      await page.setViewportSize({ width, height: 600 });
      await open(page, { section: "bots", answers: DOWNLOADING });
      await expect(page.locator(".dl-icon")).toBeVisible();
      await fits(page);
      await expect(page.locator(".strip .live")).toHaveText("Not running");
      await snap(page, "strip-idle");
    });
  }

  test("a wide window keeps the labels", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await open(page, { section: "bots", live: true });
    await expect(page.locator(".strip .score-kind")).toBeVisible();
    await expect(page.locator(".strip .strip-overlay .strip-label")).toBeVisible();
    await expect(page.locator(".strip .strip-overlay .strip-icon")).toBeHidden();
  });
});
