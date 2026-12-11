// Weapon Studio's graduation (2.0): its checks' words come with their keys and show in the app's
// language; the engine limits are said where they're met (Fire rate: shots online a ping late; the
// modes: the buy menu can't list new weapons); and the page fits every window it's used in (1440x900,
// 1024x680, the Steam Deck's 1280x800): nothing cut off, no sideways scrolling.
import { expect, test, type Page } from "@playwright/test";
import { fakeModels } from "./range-models";
import { fakeStudios, openSections, weaponStatus } from "./studio-fakes";

/** No sideways scrolling, and every control in the page's frame. */
async function fits(page: Page) {
  const r = await page.evaluate(() => {
    const doc = document.scrollingElement!;
    const page = document.querySelector(".ws")!.getBoundingClientRect();
    const out: string[] = [];
    if (doc.scrollWidth > doc.clientWidth + 1) out.push(`page scrolls sideways: ${doc.scrollWidth} > ${doc.clientWidth}`);
    for (const el of document.querySelectorAll<HTMLElement>(".ws button, .ws input, .ws select, .ws .cs-label-name")) {
      const b = el.getBoundingClientRect();
      if (!b.width || !b.height || el.closest("details:not([open])")) continue;
      if (b.right > page.right + 1 || b.left < page.left - 1) out.push(`${el.tagName} "${(el.textContent || el.getAttribute("aria-label") || "").trim().slice(0, 30)}" is cut off`);
    }
    return out;
  });
  expect(r).toEqual([]);
}

test("the studio fits, says its limits where they're met, and its checks come in the app's language", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await openSections(page);
  const W = weaponStatus();
  // (a check whose words the app knows by key: shown in the app's language, here the pseudo-locale)
  const keyed = { at: "rifle", field: "rate", text: "That's slow for an automatic: semi or bolt may suit it.", text_key: "tools.weapons.check.slowAuto", text_args: {}, error: false };
  W.problems = [keyed] as never;
  await fakeStudios(page, { weapons: W });
  await fakeModels(page);
  await page.route("**/api/tools/weapons/check", (r) => r.fulfill({ json: { problems: [keyed], weapons: [] } }));
  await page.goto("/tools-dev.html?open=weapons");
  await expect(page.locator(".rg-view canvas, .ws-show")).toBeVisible({ timeout: 30_000 });
  await page.waitForTimeout(500);
  await fits(page);

  // Fire rate: the one cost of a custom weapon online, by the field it's about
  const rate = page.locator(".cs-field").filter({ hasText: "Time between shots" }).first();
  await rate.scrollIntoViewIfNeeded();
  await expect(rate.locator(".info, [aria-label]").first()).toBeVisible();
  const info = rate.getByRole("button").first();
  await info.hover();
  await info.click();
  await expect(page.getByText(/a ping late/).first()).toBeVisible();
  await page.keyboard.press("Escape");

  // the modes: players buy them with /weapons, since the buy menu can't list them
  await page.getByRole("button", { name: "Modes", exact: true }).first().click();
  await page.getByRole("option", { name: /^Deathmatch/ }).click();
  await expect(page.getByText("the game's buy menu can't list new weapons", { exact: false }).first()).toBeVisible();
  await fits(page);
  await page.getByRole("button", { name: /Weapons & items/ }).first().click();
  await page.getByRole("button", { name: "Add to modes…" }).first().click();
  await expect(page.getByRole("dialog").getByText("the game's buy menu can't list new weapons", { exact: false })).toBeVisible();
  await page.keyboard.press("Escape");

  // in another language, the check's words follow it (by its key; an English-only text would stay as it is)
  await page.evaluate(() => localStorage.setItem("ls.lang", "en-XA"));
  await page.reload();
  await expect(page.locator(".ws-show")).toBeVisible({ timeout: 30_000 });
  const said = page.locator(".cs-problems li").first();
  await said.scrollIntoViewIfNeeded();
  await expect(said).toBeVisible();
  const shown = (await said.textContent()) ?? "";
  expect(shown).not.toBe(keyed.text);
  expect(shown).toMatch(/[áéíóúšĝļî]/i);
  await fits(page);
  expect(errors).toEqual([]);
});
