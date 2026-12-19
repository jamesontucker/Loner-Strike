// The Play page with every request faked (bots.config.ts): its layout, and that starting a game
// sends everything picked. LS_SHOTS=<folder>: also takes pictures.
import { expect, test, type Page } from "@playwright/test";
import { ai, AI_ON, features, MAPS, ON, open, voice, type Fake, botsTabOpen } from "./app-fakes";

const READY: Fake = { section: "play", maps: MAPS, voice: voice(true, ON), ai: ai(true, AI_ON("waiting")) };
const play = (page: Page) => page.locator(".btn.launch");
async function start(page: Page, o: Fake = {}) {
  // (Career opened before: no one-time "New in 2.0: Career" card above the form, career-hint.spec's)
  await page.addInitScript(() => localStorage.setItem("ls.careerHint", "1"));
  const posts: [string, Record<string, unknown>][] = [];
  const r = await open(page, { ...READY, ...o, posts });
  return { ...r, posts, launched: () => posts.filter(([p]) => p === "/api/app/launch").map(([, b]) => { const { lang: _, ...rest } = b; return rest; }) };
}
const shot = async (page: Page, name: string) => {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/play-${name}-${page.viewportSize()!.width}.png` });
};

test("a first start sends what's shown", async ({ page }) => {
  const { launched, errors } = await start(page);
  await expect(play(page)).toHaveText("Play Classic on de_dust2");
  await expect(page.locator(".bot-talk > *")).toHaveText(["Voice: on, hold C", "AI Conversation: Full", "More: Bots, Rules, Add-ons", "Open main menu"]);
  // the Play button and the start of Jump straight in, without scrolling
  await page.setViewportSize({ width: page.viewportSize()!.width, height: page.viewportSize()!.width === 1024 ? 680 : 900 });
  await expect(play(page)).toBeInViewport({ ratio: 1 });
  await expect(page.locator(".jump .maps > *").first()).toBeInViewport({ ratio: 0.5 });
  // two columns, aligned
  const x = await page.locator(".start-grid > *").evaluateAll((els) => [...new Set(els.map((e) => Math.round(e.getBoundingClientRect().left)))]);
  expect(x).toHaveLength(2);
  await shot(page, "idle");
  await play(page).click();
  await expect.poll(launched).toEqual([{ map: "de_dust2", bots: 9, mode: "classic", settings: { bot_difficulty: "2", gm_botstyle: "1" } }]);
  await expect(play(page)).toHaveText("Starting…");
  expect(errors).toEqual([]);
});

test("everything picked is sent, and remembered", async ({ page }) => {
  const { launched } = await start(page);
  await page.getByRole("button", { name: "Mode Classic" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Deathmatch" }).click();
  await page.locator(".map-picker > button").click();
  await page.getByRole("option", { name: "de_nuke" }).first().click();
  const rules = page.locator(".start-rules");
  await expect(rules).toHaveText(/Rules: the mode's time limit, friendly fire off/);
  await rules.click();
  await page.getByLabel("Time limit").selectOption("20");
  await page.getByRole("group", { name: "Friendly fire" }).getByRole("button", { name: "On" }).click();
  await shot(page, "rules-open");
  await rules.click();
  await expect(page.getByLabel("Time limit")).toHaveCount(0);
  await expect(rules).toHaveText(/Rules: 20 min, friendly fire on/);
  await expect(rules).toHaveClass(/changed/);
  await page.getByRole("group", { name: "Bots", exact: true }).getByRole("button", { name: "15" }).click();
  await page.getByRole("group", { name: "Bot difficulty" }).getByRole("button", { name: "Expert" }).click();
  await page.getByRole("button", { name: "Bot style Pub server" }).click();
  await page.getByRole("listbox", { name: "Bot style" }).getByRole("option", { name: /^Veterans/ }).click();
  await expect(page.getByRole("listbox")).toHaveCount(0);
  await page.reload();
  await expect(play(page)).toHaveText("Play Deathmatch on de_nuke");
  await expect(rules).toHaveText(/Rules: 20 min, friendly fire on/);
  await play(page).click();
  await expect.poll(launched).toEqual([{ map: "de_nuke", bots: 15, mode: "csdm", settings: { mp_timelimit: "20", mp_friendlyfire: "1", bot_difficulty: "3", gm_botstyle: "3" } }]);
});

test("no bots moves nothing, and Jump straight in sends the same", async ({ page }) => {
  const { launched } = await start(page);
  // (measured once the form has what it starts: before the modes and maps arrive the button says
  // less and is narrower, which WebKit under load still showed)
  await expect(play(page)).toHaveText("Play Classic on de_dust2");
  await expect(page.getByRole("button", { name: "Expert" })).toBeEnabled();
  const at = await play(page).boundingBox();
  await page.getByRole("group", { name: "Bots", exact: true }).getByRole("button", { name: "None" }).click();
  await expect(page.getByRole("button", { name: "Expert" })).toBeDisabled();
  expect(await play(page).boundingBox()).toEqual(at);
  await page.locator(".jump .maps").getByText("cs_office").click();
  await expect.poll(launched).toEqual([{ map: "cs_office", bots: 0, mode: "classic", settings: { bot_difficulty: "2", gm_botstyle: "1" } }]);
});

test("nothing moves while the modes and statuses load", async ({ page }) => {
  await start(page, { slow: { "/api/app/start-options": 1500, "/api/playvoice": 2500 } });
  await expect(page.getByText("Loading modes…")).toBeVisible();
  const places = () => page.locator(".start-grid > .field, .launch, .bot-talk, .jump").evaluateAll((els) => els.map((e) => Math.round(e.getBoundingClientRect().top)));
  await expect(page.locator(".jump")).toBeVisible();
  const was = await places();
  await expect(page.locator(".bot-talk")).toBeVisible({ timeout: 8000 });
  await expect(page.getByRole("button", { name: "Mode Classic" })).toBeVisible();
  expect(await places()).toEqual(was);
});

test("the modes not loading still starts", async ({ page }) => {
  const { launched } = await start(page, { failModes: true });
  await expect(page.getByText("Couldn't load modes")).toBeVisible({ timeout: 8000 });
  await play(page).click();
  await expect.poll(launched).toEqual([{ map: "de_dust2", bots: 9 }]);
});

test("the game already open: restart and play, after asking", async ({ page }) => {
  const { launched } = await start(page, { game_open: true });
  await expect(play(page)).toHaveText("Restart and play");
  await shot(page, "open");
  await play(page).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("Counter-Strike 1.6 is open");
  await shot(page, "open-ask");
  await ask.getByRole("button", { name: "Restart and start" }).click();
  await expect.poll(launched).toEqual([{ map: "de_dust2", bots: 9, mode: "classic", settings: { bot_difficulty: "2", gm_botstyle: "1" }, restart: true }]);
});

test("Open main menu, and the line's links", async ({ page }) => {
  const { launched } = await start(page);
  await page.getByRole("button", { name: "Open main menu" }).click();
  await expect.poll(launched).toEqual([{ menu: true }]);
  await page.getByRole("button", { name: "Voice: on, hold C" }).click();
  await expect(botsTabOpen(page)).toHaveAttribute("data-bots-tab", "ai");
  await page.locator("aside").getByRole("button", { name: "Quick play", exact: true }).click();
  await page.locator(".bot-talk").getByRole("button", { name: "Bots", exact: true }).click();
  await expect(botsTabOpen(page)).toHaveAttribute("data-bots-tab", "bots");
});

test("in a game: the mode being played, and Switch mode", async ({ page }) => {
  const { posts, errors } = await start(page, { live: true });
  await expect(page.locator(".now-mode")).toContainText("Classic");
  await expect(page.locator(".mode")).toHaveCount(0);
  await expect(page.locator(".bot-talk > *")).toHaveText(["Voice: on, hold C", "AI Conversation: Full", "More: Bots, Rules, Add-ons"]);
  await expect(page.locator(".content .maps > *").first()).toBeInViewport({ ratio: 0.5 });
  await shot(page, "live");
  await page.getByRole("button", { name: "Switch mode…" }).click();
  await shot(page, "live-switch");
  await page.getByRole("dialog", { name: "Pick a mode" }).getByRole("button", { name: "Deathmatch" }).click();
  const on = page.getByRole("dialog", { name: "Play Deathmatch" });
  await on.getByRole("button", { name: "Play Deathmatch on de_nuke" }).click();
  await expect.poll(() => posts.filter(([, b]) => JSON.stringify(b ?? {}).includes("gm_mode")).map(([, b]) => b)).toEqual([expect.objectContaining({ args: ["csdm", "de_nuke"] })]);
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("first run: not set up, or no game", async ({ page }) => {
  await start(page, { noCore: true });
  await expect(page.getByRole("heading", { name: "Not set up yet" })).toBeVisible();
  await expect(page.locator(".bot-talk")).toHaveCount(0);
  await shot(page, "first-run");
  await expect(page.getByRole("button", { name: "Set it up" })).toBeVisible();
});
test("first run: no game found", async ({ page }) => {
  await start(page, { noGame: true });
  await expect(page.getByRole("heading", { name: "No game yet" })).toBeVisible();
  await shot(page, "no-game");
});

test("no game found: the game folder chosen counts at once, with no restart (B3)", async ({ page }) => {
  // the app started with no game; the folder chosen is its game from then on (the app answers so)
  let added = false;
  const game = { id: "cstrike", dir: "/fake/cstrike", hl: "/fake", installed: ["core", "foundation"] };
  const { errors } = await start(page, {
    handle: (path, post) => {
      // (setup asks for what it could download, before it knows there's no game)
      if (path === "/api/features") return features();
      if (path === "/api/servers/pick-folder") return { dir: "/fake" };
      if (path === "/api/app/game-folder" && post) {
        added = true;
        return { ok: true, game_folders: ["/fake"] };
      }
      if (path === "/api/setup/scan" && !added) return { installs: [], catalog: [], native_mac: false };
      if (path === "/api/app") return { version: "1.2.0", update: null, game: added ? game : null, bots: 9, lastmap: "de_dust2" };
      return undefined;
    },
  });
  await expect(page.getByRole("heading", { name: "No game found" })).toBeVisible();
  await page.getByRole("button", { name: "Choose the game folder" }).click();
  await expect(play(page)).toHaveText("Play Classic on de_dust2");
  await expect(page.getByRole("heading", { name: "No game yet" })).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("a phone with the game open is told what to do there", async ({ page, baseURL }) => {
  await page.route("http://phone.test/**", async (r) => {
    const u = new URL(r.request().url());
    await r.fulfill({ response: await r.fetch({ url: `${baseURL}${u.pathname}${u.search}` }) });
  });
  const go = page.goto.bind(page);
  page.goto = (() => go("http://phone.test/")) as typeof page.goto;
  await page.setViewportSize({ width: 390, height: 844 });
  const { launched } = await start(page, { game_open: true });
  await expect(page.getByText("is open on the computer")).toBeVisible();
  await shot(page, "phone");
  // (not asked: the app answers with what to do)
  await play(page).click();
  await expect.poll(launched).toEqual([{ map: "de_dust2", bots: 9, mode: "classic", settings: { bot_difficulty: "2", gm_botstyle: "1" }, restart: true }]);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
});
