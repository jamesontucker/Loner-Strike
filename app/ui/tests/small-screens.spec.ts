// Small screens (the Steam Deck in desktop mode, and 1280 x 800 laptops): every page of the app at
// 1280 x 800 and at the Deck's maximized window (1280 x 720: its 800 less the taskbar and the title
// bar), at the Deck's desktop scaled to 125% (1024 x 576), at a small laptop window (1024 x 680) and
// on a phone (390 x 844, the phone page). Each page loads without errors, nothing makes the page
// scroll sideways, the sidebar (the phone's menu) and the page's title are in view and Settings
// stays reachable; every menu and popover a page's buttons open fits in the window. Against the whole fake Loner-Strike (tests/fake-app, every page's data):
//   LS_VITE_PORT=5300 npm run fake:app   then   LS_FAKE_APP=1 LS_VITE_PORT=5300 npx playwright test -c tests/bots.config.ts small-screens
// Without LS_FAKE_APP it uses app-fakes.ts, which has no data for a few Host pages and Settings: those
// are skipped then.
// LS_SHOTS=<folder> also saves a picture of each page at each size.
import { expect, test, type Page } from "@playwright/test";
import { open } from "./app-fakes";

const SECTIONS = ["career", "play", "maps", "bots", "match", "fun", "players", "addons", "friends", "browser", "servers", "admins", "moderation", "stats", "extras", "welcome", "more", "mods", "skins", "sounds", "tools", "settings", "yourgame"];
/** pages app-fakes.ts has no answers for (they need tests/fake-app) */
const NEEDS_FAKE_APP = ["moderation", "stats", "extras", "welcome", "sounds", "settings"];
const SIZES = [
  { name: "1280x800", width: 1280, height: 800 },
  { name: "deck", width: 1280, height: 720 },
  { name: "deck125", width: 1024, height: 576 },
  { name: "1024x680", width: 1024, height: 680 },
  { name: "phone", width: 390, height: 844 },
];
/** what a button opens: menus, lists, popovers and panels that float over the page */
const POPOVERS = "[role=menu], [role=listbox], [role=dialog], [role=tooltip], [class*='-pop'], [class*='pop-'], .menu, .ai-pop, .info-pop";

/** Opens each of the page's menu buttons (aria-haspopup, then aria-expanded ones) in turn and
 *  says which opened something that sticks out of the window. */
async function popoversFit(page: Page, size: { width: number; height: number }) {
  const bad: string[] = [];
  const buttons = page.locator("main [aria-haspopup]:visible, .strip [aria-haspopup]:visible, main button[aria-expanded=false]:visible");
  const n = Math.min(await buttons.count(), 12);
  for (let i = 0; i < n; i++) {
    const b = buttons.nth(i);
    // (a button an earlier one's menu replaced is gone by now: on to the next)
    const name = ((await b.getAttribute("aria-label", { timeout: 1000 }).catch(() => null)) || (await b.innerText({ timeout: 1000 }).catch(() => "")) || "").trim().slice(0, 40);
    if (!name || /delete|remove|quit|stop|reset|sign out|leave/i.test(name)) continue;
    if (!(await b.isVisible().catch(() => false)) || !(await b.isEnabled({ timeout: 1000 }).catch(() => false))) continue;
    await b.click({ timeout: 1500 }).catch(() => {});
    await page.waitForTimeout(150);
    const out = await page.evaluate(([sel, w, h]) => {
      const r: string[] = [];
      for (const el of Array.from(document.querySelectorAll<HTMLElement>(sel as string))) {
        const s = getComputedStyle(el);
        if (s.position !== "absolute" && s.position !== "fixed") continue;
        const b = el.getBoundingClientRect();
        if (b.width === 0 || b.height === 0 || s.visibility === "hidden") continue;
        if (b.left < -1 || b.top < -1 || b.right > (w as number) + 1 || b.bottom > (h as number) + 1) r.push(`${el.tagName.toLowerCase()}.${String(el.className).slice(0, 30)} ${Math.round(b.left)},${Math.round(b.top)}-${Math.round(b.right)},${Math.round(b.bottom)}`);
      }
      return r;
    }, [POPOVERS, size.width, size.height] as const);
    for (const o of out) bad.push(`${name}: ${o}`);
    await page.keyboard.press("Escape");
    await page.waitForTimeout(80);
    // a button that opened a page instead of a menu: back to the page under test
    if (await page.locator(".modal-back, .sheet-back").count()) await page.keyboard.press("Escape");
  }
  return bad;
}

async function sideways(page: Page) {
  return page.evaluate(() => {
    const over = document.documentElement.scrollWidth - window.innerWidth;
    // anything visible that sticks out past the window's right edge (not inside something that scrolls)
    const out: string[] = [];
    for (const el of Array.from(document.querySelectorAll<HTMLElement>("main *, .shell > *"))) {
      const r = el.getBoundingClientRect();
      if (r.width === 0 || r.height === 0 || r.right <= window.innerWidth + 1) continue;
      let clipped = false;
      for (let p = el.parentElement; p; p = p.parentElement) {
        const s = getComputedStyle(p);
        if (/(auto|scroll|hidden|clip)/.test(s.overflowX)) {
          clipped = p.getBoundingClientRect().right <= window.innerWidth + 1;
          if (clipped) break;
        }
      }
      if (!clipped && getComputedStyle(el).position !== "fixed") out.push(`${el.tagName.toLowerCase()}.${String(el.className).slice(0, 40)}`);
    }
    return { over, out: out.slice(0, 5) };
  });
}

for (const size of SIZES) {
  test.describe(size.name, () => {
    test.use({ viewport: { width: size.width, height: size.height } });
    for (const section of SECTIONS) {
      test(`${section} fits`, async ({ page }) => {
        test.skip(!process.env.LS_FAKE_APP && NEEDS_FAKE_APP.includes(section), "app-fakes.ts has no data for this page: run with LS_FAKE_APP=1");
        const errors: string[] = [];
        page.on("pageerror", (e) => errors.push(e.message));
        await page.addInitScript(() => localStorage.setItem("ls.navMoved", "done"));
        if (process.env.LS_FAKE_APP) {
          await page.addInitScript((s) => (localStorage.setItem("ls.section", s), localStorage.setItem("ls-seen-version", "2.0.0")), section);
          await page.goto("/");
        } else await open(page, { section });
        await expect(page.locator(".shell")).toBeVisible();
        await page.waitForTimeout(400);
        const s = await sideways(page);
        expect(s.over, `the page scrolls sideways by ${s.over}px`).toBeLessThanOrEqual(1);
        expect(s.out, "things past the window's right edge").toEqual([]);
        // the sidebar and its Settings are in reach (the sidebar scrolls when it doesn't fit; the
        // phone has its menu button instead)
        if (size.width > 760) {
          const settings = page.locator(".nav-pinned").getByRole("button", { name: "Settings" });
          await expect(settings).toBeVisible();
          const box = await settings.boundingBox();
          expect(box && box.y + box.height <= size.height + 1, "Settings is below the window").toBeTruthy();
        }
        // the page's own title starts inside the window
        const h = page.locator("main h1, main h2, main .section-head").first();
        if (await h.count()) {
          const hb = await h.boundingBox();
          if (hb) expect(hb.x).toBeGreaterThanOrEqual(0), expect(hb.x).toBeLessThan(size.width);
        }
        if (process.env.LS_SHOTS) await page.screenshot({ path: `${process.env.LS_SHOTS}/${size.name}-${section}.png` });
        expect(await popoversFit(page, size), "menus and popovers past the window's edge").toEqual([]);
        const after = await sideways(page);
        expect(after.over, `the page scrolls sideways by ${after.over}px after opening its menus`).toBeLessThanOrEqual(1);
        expect(errors).toEqual([]);
      });
    }
  });
}
