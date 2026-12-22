// The Play hub's rows by what they're for (ux-a-120, the UX audit's P3): Quick play, Practice and
// Match reviews first; Your game's settings (Bots, Bot people, Bot chat, Rules, Effects, Add-ons,
// Rotation & extras); In a game (Players); Online. Bot people and Bot chat moved here from Library ›
// Yours, so going between them and Bots no longer changes hubs; every way in still lands, and a
// Library that remembered one of them opens it in its new place.
//   npx playwright test -c tests/bots.config.ts play-hub      (LS_SHOTS=<folder>: pictures)
import { expect, test, type Page } from "@playwright/test";
import { app, jump, openPage, shot } from "./ux-a-fakes";

test.beforeEach(() => test.setTimeout(60_000));

const side = (page: Page) => page.locator("aside");
const hub = (page: Page, name: string) => side(page).locator(".hub-head", { hasText: name });
const rows = (page: Page) => side(page).locator(".hub-pages").first();
const current = (page: Page) => side(page).locator(".hub-page[aria-current=page] .hub-page-name");
/** Waits until the page has had no ask on its way for a while. (waitForLoadState("networkidle") is done
 * once a load has been quiet one time, so after clicks it doesn't wait: Bot people asks its checks
 * 300 ms after its list is in, and a reload cutting that ask off is a page error in WebKit,
 * "... people/check due to access control checks"; t6, 3 of 20.) */
function asks(page: Page) {
  let on = 0;
  let last = Date.now();
  const done = () => ((on = Math.max(0, on - 1)), (last = Date.now()));
  page.on("request", () => ((on += 1), (last = Date.now())));
  page.on("requestfinished", done);
  page.on("requestfailed", done);
  return { quiet: () => expect.poll(() => on === 0 && Date.now() - last > 800, { timeout: 15_000, intervals: [100] }).toBe(true) };
}

test("the Play hub's groups and rows, and Library › Yours without the bot pages", async ({ page }) => {
  const { errors } = await app(page, "play", { idle: true });
  const play = rows(page);
  await expect(play.locator(".nav-subgroup")).toHaveText(["Your game's settings", "In a game", "Online"]);
  // (the untitled rows first, then each group's, in order)
  await expect(play.locator(".hub-page-name")).toHaveText(["Quick play", "Practice", "Match reviews", "Bots", "Bot people", "Bot chat", "Rules", "Effects", "Add-ons", "Rotation & extras", "Players", "Play with friends", "Find servers"]);
  await expect(play.getByRole("group", { name: "Your game's settings" }).locator(".hub-page-name")).toHaveText(["Bots", "Bot people", "Bot chat", "Rules", "Effects", "Add-ons", "Rotation & extras"]);
  await shot(page, "play-hub");
  await hub(page, "Library").click();
  await expect(rows(page).getByRole("group", { name: "Yours" }).locator(".hub-page-name")).toHaveText(["Crosshair & config", "Spray maker", "Demos"]);
  expect(errors).toEqual([]);
});

test("Bots ↔ Bot people and Bot chat: the sidebar stays on Play", async ({ page }) => {
  await app(page, "bots", { idle: true });
  await page.getByRole("button", { name: /Who the bots are: Bot people/ }).click();
  await expect(current(page)).toHaveText("Bot people");
  await expect(hub(page, "Play")).toHaveAttribute("aria-expanded", "true");
  await expect(hub(page, "Library")).toHaveAttribute("aria-expanded", "false");
  await shot(page, "bot-people-in-play");
  await side(page).getByRole("button", { name: /^\s*Bots/ }).first().click();
  await page.locator('.bots-nav [data-part="go:tools:botchat"]').click();
  await expect(current(page)).toHaveText("Bot chat");
  await expect(hub(page, "Play")).toHaveAttribute("aria-expanded", "true");
});

test("every way in still lands: links by page key, Jump to", async ({ page }) => {
  await app(page, "maps", { idle: true });
  await openPage(page, "tools:people");
  await expect(current(page)).toHaveText("Bot people");
  await expect(hub(page, "Play")).toHaveAttribute("aria-expanded", "true");
  const list = await jump(page, "bot chat");
  const hit = list.filter({ hasText: /^Bot chat ·/ }).first();
  await expect(hit).toContainText("Play");
  await hit.click();
  await expect(current(page)).toHaveText("Bot chat");
});

// (someone coming from before the move: Library remembered Bot people, or Bot chat, as its page)
for (const [key, name] of [["tools:people", "Bot people"], ["tools:botchat", "Bot chat"]] as const) {
  test(`a Library that remembered ${name} opens it in its new place, once`, async ({ page }) => {
    const net = asks(page);
    const { errors } = await app(page, "play", { idle: true, saved: { "ls.hubLast": JSON.stringify({ library: key, play: "play" }) } });
    await expect(current(page)).toHaveText("Quick play");
    // (the folded Library says where a click goes)
    await expect(side(page).locator(".sr-only", { hasText: `Opens ${name}` })).toHaveCount(1);
    await hub(page, "Library").click();
    await expect(current(page)).toHaveText(name);
    await expect(hub(page, "Play")).toHaveAttribute("aria-expanded", "true");
    // the memory moved with it: Play reopens it, Library its own first page
    const last = await page.evaluate(() => JSON.parse(localStorage.getItem("ls.hubLast") ?? "{}"));
    expect(last.play).toBe(key);
    expect(last.library).toBeUndefined();
    await hub(page, "Library").click();
    await expect(current(page)).toHaveText("Maps");
    await hub(page, "Play").click();
    await expect(current(page)).toHaveText(name);
    // and after a restart too (once the page's own files are in: a reload that cuts off a page file
    // still on its way makes WebKit report "Importing a module script failed." for the page it left;
    // the app itself loads its pages from inside it, and lazyPage reloads once if one is ever missing)
    await net.quiet();
    await page.reload();
    await hub(page, "Library").click();
    await expect(current(page)).toHaveText("Maps");
    expect(errors).toEqual([]);
  });
}

// After a reload on Bot chat, while Create's code is still on its way: the sidebar marks Bot chat and
// keeps Play open from the start (it marked Overview until the Tools page was up, then jumped to Play
// under a click already on its way: a Library click there landed on nothing, play-hub/nav-hubs in WebKit)
test("after a reload, the sidebar is on Bot chat before Create's code is in, and a click then lands", async ({ page }) => {
  const net = asks(page);
  const { errors } = await app(page, "play", { idle: true });
  await openPage(page, "tools:botchat");
  await expect(current(page)).toHaveText("Bot chat");
  await net.quiet();
  // (Create's page held back after the reload until the checks are done: what the sidebar says
  // then is what it says while the page's code is on its way)
  let held = 0;
  let release = () => {};
  const gate = new Promise<void>((done) => (release = done));
  const tools = (u: URL) => u.pathname.endsWith("/src/views/tools/Tools.tsx");
  await page.route(tools, async (r) => {
    held++;
    await gate;
    await r.fallback();
  });
  await page.reload();
  await expect(page.locator(".shell")).toBeVisible();
  await expect.poll(() => held).toBe(1);
  await expect(current(page)).toHaveText("Bot chat");
  await expect(hub(page, "Play")).toHaveAttribute("aria-expanded", "true");
  await hub(page, "Library").click();
  await expect(current(page)).toHaveText("Maps");
  release();
  await page.unroute(tools);
  expect(errors).toEqual([]);
});
