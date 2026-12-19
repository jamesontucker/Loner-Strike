// The Steam Deck (deck.rs, views/deck/Deck.tsx): the controls card on Play, Steam's keyboard for a
// tapped text box, and its switch in Settings › App, all only on a Deck. Against the whole fake
// Loner-Strike (its ?deck / ?gamemode address makes it a Deck):
//   LS_VITE_PORT=5300 npm run fake:app   then   LS_VITE_PORT=5300 npx playwright test -c tests/bots.config.ts deck
// LS_SHOTS=<folder> saves pictures at the Deck's 1280 x 800 (Game Mode's full screen) and 1280 x 720
// (Desktop Mode, maximized under the taskbar).
import { expect, test, type Page } from "@playwright/test";
import { settingsPart } from "./app-fakes";

async function openAt(page: Page, section: string, query: string) {
  await page.addInitScript((s) => {
    localStorage.setItem("ls.section", s);
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
  }, section);
  await page.goto(`/${query}`);
  await expect(page.locator(".shell")).toBeVisible();
}

/** How many times the page asked for Steam's keyboard. */
function keyboardCalls(page: Page) {
  const calls: string[] = [];
  page.on("request", (r) => r.url().includes("/api/app/deck/keyboard") && calls.push(r.method()));
  return calls;
}

const shot = (page: Page, name: string) => (process.env.LS_SHOTS ? page.screenshot({ path: `${process.env.LS_SHOTS}/${name}.png` }) : Promise.resolve());

test.describe("not a Deck", () => {
  test("no controls card, no keyboard switch, no keyboard", async ({ page }) => {
    const calls = keyboardCalls(page);
    await openAt(page, "play", "?idle");
    await expect(page.getByRole("button", { name: /^Play/ }).first()).toBeVisible();
    await expect(page.locator(".deck-controls")).toHaveCount(0);
    await openAt(page, "maps", "");
    await page.locator(".maps-search").click();
    await page.waitForTimeout(300);
    expect(calls).toEqual([]);
    await openAt(page, "settings", "");
    await settingsPart(page, "app");
    await expect(page.locator("#settings-app")).toBeVisible();
    await expect(page.getByRole("switch", { name: "Open Steam's keyboard when you tap a text box" })).toHaveCount(0);
  });
});

for (const size of [{ name: "800", width: 1280, height: 800 }, { name: "720", width: 1280, height: 720 }]) {
  test.describe(`Deck ${size.name}`, () => {
    test.use({ viewport: { width: size.width, height: size.height } });
    test("Play shows the Deck's controls, folded until opened, inside the window", async ({ page }) => {
      await openAt(page, "play", "?idle&deck");
      const card = page.locator(".deck-controls");
      await expect(card).toBeVisible();
      await expect(card.locator("table")).toBeHidden();
      await shot(page, `play-deck-${size.name}-folded`);
      await card.locator("summary").click();
      const rows = card.locator("tbody tr");
      await expect(rows).toHaveCount(7);
      await expect(rows.first()).toContainText("F3");
      await card.scrollIntoViewIfNeeded();
      // nothing past the right edge
      const box = await card.boundingBox();
      expect(box && box.x + box.width <= size.width + 1).toBeTruthy();
      expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(1);
      await shot(page, `play-deck-${size.name}-open`);
    });
  });
}

test.describe("Steam's keyboard", () => {
  test.use({ viewport: { width: 1280, height: 800 }, hasTouch: true });
  // (the fake keeps the switch between tests: on at the start of each)
  test.beforeEach(async ({ page }) => void (await page.request.post("/api/app/deck", { data: { keyboard: true } })));

  test("Desktop Mode: a tap on a text box opens it, a mouse click doesn't", async ({ page }) => {
    const calls = keyboardCalls(page);
    await openAt(page, "maps", "?deck");
    const search = page.locator(".maps-search");
    await search.click();
    await page.waitForTimeout(300);
    expect(calls, "a mouse click in Desktop Mode (a keyboard may be on the desk)").toEqual([]);
    await page.locator("main h1, main h2").first().click();
    await search.tap();
    await expect.poll(() => calls.length).toBe(1);
    // a second tap on the box that has focus opens it again (after it was closed), but not twice at once
    await page.waitForTimeout(1300);
    await search.tap();
    await expect.poll(() => calls.length).toBe(2);
    // buttons and switches never do (one on the page: the first button is Skip to page now, out of sight until the keyboard reaches it)
    await page.locator("main").getByRole("button").first().tap();
    await page.waitForTimeout(300);
    expect(calls.length).toBe(2);
  });

  test("Game Mode: a trackpad click opens it too", async ({ page }) => {
    const calls = keyboardCalls(page);
    await openAt(page, "maps", "?deck&gamemode");
    await page.locator(".maps-search").click();
    await expect.poll(() => calls.length).toBe(1);
  });

  test("Settings › App has its switch; off, a tap does nothing", async ({ page }) => {
    const calls = keyboardCalls(page);
    await openAt(page, "settings", "?deck");
    await settingsPart(page, "app");
    const sw = page.getByRole("switch", { name: "Open Steam's keyboard when you tap a text box" });
    await sw.scrollIntoViewIfNeeded();
    await expect(sw).toHaveAttribute("aria-checked", "true");
    await shot(page, "settings-deck-keyboard");
    const saved = page.waitForRequest((r) => r.url().endsWith("/api/app/deck") && r.method() === "POST" && r.postDataJSON()?.keyboard === false);
    await sw.click();
    await saved;
    await expect(sw).toHaveAttribute("aria-checked", "false");
    await openAt(page, "maps", "?deck");
    await page.locator(".maps-search").tap();
    await page.waitForTimeout(400);
    expect(calls).toEqual([]);
  });
});
