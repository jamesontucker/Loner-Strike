// 2.0's translation pass, the pictures: the main 2.0 pages in each language of LS_SHOT_LANGS, at
// 1440x900 and 1024x680 (the overlay at its own window's sizes, 440x720 and 320x600), against the whole
// fake Loner-Strike (tests/fake-app; the overlay's Career tab with its ?lsc, a Career night on).
//   LS_SHOTS=<folder> LS_SHOT_LANGS="en de ar" npx playwright test -c tests/i18n-shots.config.ts
// Pictures: <LS_SHOTS>/<lang>-<page>-<width>.png. Text that doesn't fit its box (a button, tab, nav
// item, heading or label that clips or won't wrap) is listed, not failed, in <LS_SHOTS>/overflow.txt
// as "OVERFLOW <lang> <page> <width> <selector-ish> <text>". A page fails on a console error or on
// being wider than the window.
import { expect, test, type Page } from "@playwright/test";
import { appendFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const SHOTS = process.env.LS_SHOTS || join(dirname(fileURLToPath(import.meta.url)), "..", "test-results", "i18n-200-shots");
const LANGS = (process.env.LS_SHOT_LANGS || "en de fi hu ja zh-CN ar he ru").split(/[\s,]+/).filter(Boolean);
/** the fake app's half-season career (fixtures/career/more-full.json) */
const CAREER = "c-20430-m2";

type Shot = {
  id: string;
  /** what the app opens on (localStorage before the first load) */
  saved: Record<string, string>;
  /** the address (default "/") */
  url?: string;
  /** the window, when the page has its own (the overlay window): the large and the small one */
  window?: { large: { width: number; height: number }; small: { width: number; height: number } };
  /** after the load: clicks to the page, and what shows once it's there */
  open?: (page: Page) => Promise<void>;
  ready: string;
};

const inCareer = (tab: string) => ({ "ls.section": "career", "ls.career": CAREER, "ls.career.inside": "1", "ls.career.tab": tab });
const PAGES: Shot[] = [
  { id: "career-home", saved: inCareer("week"), ready: ".career .hm-what, .career .wk-go" },
  { id: "career-team", saved: inCareer("team"), ready: ".career [class*='team']" },
  {
    id: "career-new",
    saved: { "ls.section": "career", "ls.career": CAREER, "ls.career.inside": "" },
    // (Your careers: Import, then New career, in its header)
    open: async (page) => {
      await page.locator(".rooms-hdr .rooms-row > button.btn").nth(1).click();
    },
    ready: ".career.rooms-new",
  },
  { id: "practice", saved: { "ls.section": "practice" }, ready: ".prac" },
  { id: "create", saved: { "ls.section": "tools" }, ready: "main h1, main h2" },
  { id: "bots", saved: { "ls.section": "bots" }, ready: ".bots-view" },
  { id: "settings", saved: { "ls.section": "settings" }, ready: ".app-settings" },
  {
    id: "overlay",
    saved: { "ls.section": "play", "ls.career": "c-20430-1" },
    url: "/?overlay=1&lsc",
    window: { large: { width: 440, height: 720 }, small: { width: 320, height: 600 } },
    ready: ".ovwin .ovp .ovsc",
  },
];

/** text that doesn't fit its box: buttons, tabs, nav items, headings and labels that clip it or
 *  keep it on one line, and anything cut with an ellipsis */
function overflowing(): { sel: string; text: string }[] {
  const LIST = "button, [role=tab], [role=menuitem], [role=option], nav a, nav button, .settings-nav-item, h1, h2, h3, h4, h5, label, th, legend, summary, .tab, [class*='-tab'], [class*='nav-item'], .btn, .bdg";
  const listed = new Set(document.querySelectorAll(LIST));
  const out: { sel: string; text: string }[] = [];
  const seen = new Set<string>();
  for (const el of Array.from(document.querySelectorAll<HTMLElement>("body *"))) {
    if (el.scrollWidth <= el.clientWidth + 1 || !el.clientWidth) continue;
    const s = getComputedStyle(el);
    const ellipsis = s.textOverflow === "ellipsis";
    if (!listed.has(el) && !ellipsis) continue;
    const clips = /hidden|clip/.test(s.overflowX) || ellipsis;
    const oneLine = /nowrap|pre/.test(s.whiteSpace);
    if (!clips && !oneLine) continue;
    if (s.visibility === "hidden" || s.display === "none") continue;
    const b = el.getBoundingClientRect();
    if (!b.width || !b.height) continue;
    const text = (el.innerText || el.textContent || el.getAttribute("aria-label") || "").replace(/\s+/g, " ").trim().slice(0, 80);
    if (!text) continue;
    const cls = Array.from(el.classList).slice(0, 2).map((c) => `.${c}`).join("");
    const up = el.parentElement ? `${el.parentElement.tagName.toLowerCase()}${el.parentElement.classList[0] ? `.${el.parentElement.classList[0]}` : ""} > ` : "";
    const sel = `${up}${el.tagName.toLowerCase()}${cls}[${el.scrollWidth}>${el.clientWidth}]`;
    const key = `${sel}|${text}`;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push({ sel, text });
  }
  return out;
}

/** requests the fake app answers with a 404 on purpose (map thumbnails, the game's player models) */
const MEANT_404 = /\/thumb\/|\/api\/tools\/assets\/model/;

mkdirSync(SHOTS, { recursive: true });

for (const lang of LANGS) {
  for (const p of PAGES) {
    test(`${lang} ${p.id}`, async ({ page }, info) => {
      const size = p.window ? p.window[info.project.name === "small" ? "small" : "large"] : page.viewportSize()!;
      if (p.window) await page.setViewportSize(size);
      const errors: string[] = [];
      page.on("pageerror", (e) => errors.push(`pageerror: ${e.message}`));
      page.on("console", (m) => {
        if (m.type() !== "error") return;
        if (/Failed to load resource/.test(m.text()) && MEANT_404.test(m.location().url)) return;
        errors.push(`console: ${m.text()} (${m.location().url})`);
      });
      await page.addInitScript(
        ([lang, saved]) => {
          if (window.top !== window || sessionStorage.getItem("ls-i18n-shots")) return;
          sessionStorage.setItem("ls-i18n-shots", "1");
          localStorage.setItem("ls.lang", lang);
          localStorage.setItem("ls-seen-version", "2.0.0");
          localStorage.setItem("ls.navMoved", "done");
          localStorage.setItem("ls.careerHint", "1");
          for (const [k, v] of Object.entries(saved)) localStorage.setItem(k, v);
        },
        [lang, p.saved] as const,
      );
      await page.goto(p.url ?? "/");
      if (!p.window) await expect(page.locator(".shell")).toBeVisible({ timeout: 30_000 });
      if (p.open) await p.open(page);
      await expect(page.locator(p.ready).first()).toBeVisible({ timeout: 30_000 });
      // (pictures, fonts and lazy parts settle; no spinner left in the page)
      await page.waitForLoadState("networkidle").catch(() => {});
      await page.locator("main .spinner, .ovwin .spinner").first().waitFor({ state: "hidden", timeout: 5000 }).catch(() => {});
      await page.evaluate(() => document.fonts.ready);
      await page.waitForTimeout(500);
      const name = `${lang}-${p.id}-${size.width}`;
      await page.screenshot({ path: join(SHOTS, `${name}.png`) });

      const over = await page.evaluate(overflowing);
      if (over.length) appendFileSync(join(SHOTS, "overflow.txt"), over.map((o) => `OVERFLOW ${lang} ${p.id} ${size.width} ${o.sel} ${o.text}\n`).join(""));
      const wide = await page.evaluate(() => ({ page: document.documentElement.scrollWidth, body: document.body.scrollWidth, window: window.innerWidth }));
      expect(Math.max(wide.page, wide.body), `${name}: the page is wider than the window`).toBeLessThanOrEqual(wide.window + 1);
      expect(errors, `${name}: console errors`).toEqual([]);
    });
  }
}
