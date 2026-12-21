// Nothing in Weapon Studio or Class Studio sticks out of its panel or makes the page scroll sideways:
// every width from 360 to 1920, every section open, with a scrollbar that takes room (as on Windows,
// or a Mac with a mouse), the app's zoom, and every picker and menu opened. (A browser zoomed in is a
// narrower window, so those widths are in here too.)
import { expect, test, type Page } from "@playwright/test";
import { fakeModels } from "./range-models";
import { fakeStudios } from "./studio-fakes";

test.use({ launchOptions: { ignoreDefaultArgs: ["--hide-scrollbars"] } });

const outside = (page: Page) =>
  page.evaluate(() => {
    const out: string[] = [];
    const de = document.documentElement;
    if (de.scrollWidth > de.clientWidth + 1) out.push(`the page is ${de.scrollWidth - de.clientWidth}px too wide`);
    for (const c of document.querySelectorAll(".content")) if (c.scrollWidth > c.clientWidth + 1) out.push(`.content is ${c.scrollWidth - c.clientWidth}px too wide`);
    for (const panel of document.querySelectorAll<HTMLElement>(".tl-page .panel, .sheet, .tl-actionbar, .tl-head")) {
      const p = panel.getBoundingClientRect();
      if (p.right > window.innerWidth + 1) out.push(`${panel.className} ends past the window`);
      for (const el of panel.querySelectorAll<HTMLElement>("*")) {
        const r = el.getBoundingClientRect();
        if (!r.width || !r.height || (r.right <= p.right + 0.5 && r.left >= p.left - 0.5)) continue;
        if (getComputedStyle(el).visibility !== "visible" || el.closest(".sr-only, svg svg, [hidden]")) continue;
        // (inside something that scrolls or clips on its own)
        let box: HTMLElement | null = el.parentElement, clipped = false;
        for (; box && box !== panel; box = box.parentElement) if (getComputedStyle(box).overflowX !== "visible") clipped = true;
        if (!clipped) out.push(`${el.tagName.toLowerCase()}.${el.className} ("${(el.textContent ?? "").trim().slice(0, 24)}") sticks ${Math.round(Math.max(r.right - p.right, p.left - r.left))}px out of .${panel.className.split(" ").slice(0, 3).join(".")}`);
      }
    }
    for (const pop of document.querySelectorAll<HTMLElement>(".cs-pop, .tl-menu, .info-pop, .ai-pop")) {
      const r = pop.getBoundingClientRect();
      if (r.left < -1 || r.right > window.innerWidth + 1 || r.top < -1 || r.bottom > window.innerHeight + 1) out.push(`popup .${pop.className} leaves the window`);
      if (pop.scrollWidth > pop.clientWidth + 1) out.push(`popup .${pop.className} scrolls sideways`);
    }
    return [...new Set(out)].slice(0, 8);
  });
const unfold = (page: Page) =>
  page.evaluate(() => {
    document.querySelectorAll("details").forEach((d) => (d.open = true));
    document.querySelectorAll<HTMLElement>(".ws-more > button[aria-expanded=false]").forEach((b) => b.click());
  });
async function open(page: Page, studio: string) {
  await fakeStudios(page);
  await fakeModels(page);
  // (Weapon Studio's list is behind the weapon's own button in a window 1180 wide or less
  // (dfd9a73af): open it wide, where the list is, to pick from; the tests then go through every width)
  if (studio === "weapons") await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/tools-dev.html?open=${studio}`);
  await expect(page.locator(studio === "classes" ? ".cl-tabs" : "button.cs-item").first()).toBeVisible({ timeout: 30_000 });
}
/** Class Studio's tabs; the other studios have one long form. */
const parts = (studio: string) => (studio === "classes" ? ["look", "stats", "weapons", "abilities", "where"] : [""]);
async function part(page: Page, name: string) {
  if (!name) return;
  await page.locator(`[data-tab="${name}"]`).click();
  const slot = page.locator(".cl-slot-btn").first();
  if (await slot.count()) await slot.click();
  await page.waitForTimeout(300);
}

for (const studio of ["weapons", "classes"])
  test(`${studio}: nothing sticks out at any width`, async ({ page }) => {
    test.setTimeout(240_000);
    await open(page, studio);
    const bad: Record<string, string[]> = {};
    for (const item of studio === "weapons" ? [0, 2, 4] : [0, 1]) {
      await page.setViewportSize({ width: 1440, height: 900 });
      await page.locator("button.cs-item, .cl-card").nth(item).click();
      for (const name of parts(studio)) {
        await page.setViewportSize({ width: 1440, height: 900 });
        await part(page, name);
        await page.waitForTimeout(400);
        await unfold(page);
        for (let w = 360; w <= 1920; w += studio === "classes" ? 80 : 40) {
          await page.setViewportSize({ width: w, height: 800 });
          await page.waitForTimeout(40);
          const o = await outside(page);
          if (o.length) bad[`item ${item} ${name} at ${w}`] = o;
        }
      }
    }
    // the app's own zoom
    for (const z of [1.25, 1.5]) {
      await page.evaluate((k) => ((document.documentElement.style as unknown as { zoom: string }).zoom = String(k)), z);
      for (const w of [1024, 1280, 1500]) {
        await page.setViewportSize({ width: w, height: 800 });
        await page.waitForTimeout(60);
        const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
        if (wide > 1) bad[`zoom ${z} at ${w}`] = [`the page is ${wide}px too wide`];
      }
    }
    expect(bad).toEqual({});
  });

for (const studio of ["weapons", "classes"])
  test(`${studio}: pickers and menus stay inside the window`, async ({ page }) => {
    test.setTimeout(240_000);
    await open(page, studio);
    const bad: string[] = [];
    if (studio === "weapons") await page.locator("button.cs-item").nth(2).click();
    for (const w of [390, 768, 1024, 1280, 1500, 1920]) {
      await page.setViewportSize({ width: w, height: 800 });
      for (const name of parts(studio)) {
      await part(page, name);
      await unfold(page);
      const openers = page.locator(".cl-panel .cs-model-btn:visible, .cl-panel [aria-haspopup]:visible, .cl-head [aria-haspopup=menu]:visible, .ws-traits [aria-haspopup]:visible, .ws-traits .cs-model-btn:visible, .ws-traits .info-btn:visible, .ws-show .info-btn:visible, .ws-show [aria-haspopup]:visible, .tl-actionbar [aria-haspopup]:visible");
      for (let i = 0; i < (await openers.count()); i++) {
        const b = openers.nth(i);
        await b.evaluate((e) => e.scrollIntoView({ block: "center" }));
        await b.click({ timeout: 3000 }).catch(() => undefined);
        await page.waitForTimeout(120);
        const o = await outside(page);
        if (o.length) bad.push(`${w}, opener ${i}: ${o.join("; ")}`);
        await page.keyboard.press("Escape");
        await page.mouse.click(2, 2);
      }
      }
    }
    expect(bad).toEqual([]);
  });
