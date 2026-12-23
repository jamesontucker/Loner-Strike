// UX audit walk (UX-AUDIT-2): a first-time player through Career with every request faked, from
// the fixtures. Pictures of every step at the project's width and on a phone (LS_SHOTS), plus
// the empty and error states, busy feedback, and the keyboard.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, careerTab, careerMenuItem , careerNav, guideOff } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const tab = (page: Page, name: string) => careerNav(page, name);

async function snap(page: Page, name: string, phone = true) {
  if (!process.env.LS_SHOTS) return;
  const w = page.viewportSize()!;
  await page.mouse.move(2, 2);
  await page.setViewportSize({ width: w.width, height: 1650 });
  await page.waitForTimeout(500);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/ux-${name}-${w.width}.png` });
  if (phone && w.width === 1440) {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.waitForTimeout(400);
    await page.screenshot({ path: `${process.env.LS_SHOTS}/ux-${name}-390.png`, fullPage: true });
    const wide = await page.evaluate(() => [...document.querySelectorAll(".career-page *, main *")].filter((e) => e.getBoundingClientRect().right > window.innerWidth + 1 && !e.closest("[style*='overflow'], .wk-fullboard, .wk-rtab-wrap, table")).slice(0, 4).map((e) => `${e.tagName}.${String(e.className).slice(0, 40)}`));
    if (wide.length) console.log(`WIDE ${name}`, JSON.stringify(wide));
  }
  await page.setViewportSize(w);
}

function career(start: string, slowNew = 0) {
  let now = start;
  const views: Record<string, unknown> = {};
  const view = (n: string) => (views[n] ??= fixture(n));
  return {
    set: (n: string) => (now = n),
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (path === "/api/career") return now === "none" ? { careers: [] } : fixture("rooms-list");
      if (path === "/api/career/world") return fixture("world");
      if (path === "/api/career/hall") return fixture("hall");
      if (path === "/api/career/new") return (now = (body as { kind?: string })?.kind === "own" ? "own-new" : "fresh"), view(now);
      if (path.endsWith("/play")) return (now = "playing"), view(now);
      if (path.endsWith("/skip")) return (now = "simulating"), view(now);
      if (path.endsWith("/stop")) return { ok: true };
      return view(now);
    },
  };
}

// (Chromium's software WebGL flags, for Chromium only: given to WebKit too they forced a fresh WebKit launch for this file, and late
// in the long WebKit run that launch hung - test 372 of play-wk, install 3)
test.use({ launchOptions: [async ({ browserName }, use) => use(browserName === "chromium" ? { args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] } : {}), { scope: "worker" }] });
test.beforeEach(async ({ page }) => {
  test.setTimeout(240_000);
  page.on("console", (m) => m.type() === "error" && console.log("CONSOLE", m.text().slice(0, 200)));
});

test("ux walk: first time, quick start, every tab, a night", async ({ page }) => {
  const c = career("none");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await page.waitForTimeout(800);
  await snap(page, "01-first-time");
  await quickStart(page);
  await page.waitForTimeout(800);
  await snap(page, "02-after-quick");
  // every menu item, and Get ready's steps
  for (const [n, name] of [["03", "Home"], ["04", "Team"], ["05", "League"], ["06", "Lineup"], ["07", "Scouting"], ["08", "Practice"], ["09", "Locker room"], ["10", "Browser"], ["11", "Clan"], ["12", "Career settings"]] as const) {
    await careerTab(page, name);
    await page.waitForTimeout(name === "Team" ? 3000 : 600);
    await snap(page, `${n}-${name.replace(" ", "")}`);
  }
  // a night: Home, Play
  await careerTab(page, "Home");
  await page.locator(".wk-day.now").getByRole("button", { name: "Play it", exact: true }).click();
  await page.waitForTimeout(800);
  await snap(page, "13-playing");
  c.set("after-scrim");
  await page.reload();
  await page.waitForTimeout(1200);
  await snap(page, "14-after-scrim");
  c.set("after-match");
  await page.reload();
  await page.waitForTimeout(1200);
  await snap(page, "14b-after-match");
  console.log("ERRORS", JSON.stringify(errors));
});

test("ux: no game installed: Career says it needs the game, and the first career waits for it", async ({ page }) => {
  // (winfix-120 B-W3: with no game, Career's first page says what it needs and offers no start)
  const c = career("none");
  await open(page, { section: "career", handle: c.handle, noGame: true });
  await page.waitForTimeout(800);
  await expect(page.getByTestId("no-game-help").getByRole("heading", { name: "Career needs the game" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Start your first career" })).toHaveCount(0);
  await snap(page, "20-no-game", false);
});

test("ux: the server errors", async ({ page }) => {
  await open(page, { section: "career", handle: (p) => (p.startsWith("/api/career") ? { ok: false, error: "Couldn't read career.json: unexpected end of file" } : undefined) });
  await page.waitForTimeout(1200);
  await snap(page, "22-error", false);
});

test("ux: busy feedback on a slow quick start", async ({ page }) => {
  const c = career("none");
  await open(page, { section: "career", handle: c.handle, slow: { "/api/career/new": 2500 } });
  await page.waitForTimeout(600);
  await quickStart(page);
  await page.waitForTimeout(400);
  await snap(page, "23-busy-quick", false);
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
});

test("ux: keyboard through the week", async ({ page }) => {
  const c = career("fresh");
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  await open(page, { section: "career", handle: c.handle });
  await page.waitForTimeout(800);
  await careerMenuItem(page, "Home").focus();
  const seen: string[] = [];
  for (let i = 0; i < 30; i++) {
    const d = await page.evaluate(() => {
      const e = document.activeElement as HTMLElement;
      const s = getComputedStyle(e);
      return `${e.tagName}|${(e.getAttribute("aria-label") || e.textContent || "").trim().slice(0, 24)}|ring:${s.outlineStyle !== "none" && s.outlineWidth !== "0px" ? s.outlineWidth : s.boxShadow !== "none" ? "shadow" : "NONE"}`;
    });
    seen.push(d);
    if (i === 3) await snap(page, "24-focus-tabs", false);
    await page.keyboard.press(i < 2 ? "ArrowDown" : "Tab");
  }
  console.log("FOCUS", JSON.stringify(seen));
});

test("ux: the tonight card's Locker room button stays inside its day; no place before a match", async ({ page }) => {
  const c = career("after-match");
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  await open(page, { section: "career", handle: c.handle });
  const now = page.locator(".wk-day.now");
  // (careerux: Home's next card says who's waiting; the day just says it comes after the Locker room)
  await expect(now).toContainText("question in the Locker room holds tonight: answer it first.");
  const inside = await now.evaluate((d) => { const r = d.getBoundingClientRect(); return [...d.querySelectorAll("*")].every((e) => e.getBoundingClientRect().right <= r.right + 1); });
  expect(inside).toBe(true);
  await snap(page, "15-after-match-fixed", false);
});

test("ux: arrow keys move through the Career menu; Practice names the Week's scrim day", async ({ page }) => {
  const c = career("fresh");
  await guideOff(page);
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  await open(page, { section: "career", handle: c.handle });
  await expect(page.locator(".career-menu-line")).toContainText("Spring 2004 · week 1 · Open");
  await careerMenuItem(page, "Home").focus();
  await page.keyboard.press("ArrowDown");
  await expect(careerMenuItem(page, "Locker room")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(careerMenuItem(page, "Locker room")).toHaveAttribute("data-open", "true");
  await careerTab(page, "Practice");
  await expect(page.locator(".pr-hdr")).toContainText("Wednesday is a scrim night");
});

test("security: a hostile crest or tag from a file can't put markup in the page", async ({ page }) => {
  const evil = (v: Record<string, any>) => {
    v.career.clan.tag = `x"><img src=x onerror="window.__pwned=1">`;
    v.career.clan.logo = { sh: 1, pat: 2, sym: 17, c1: `#000"/><img src=x onerror="window.__pwned=2"><rect x="`, c2: "#000000", c3: "#ffffff" };
    v.career.clan.name = `Evil <img src=x onerror="window.__pwned=3">`;
    for (const o of v.career.others) o.logo = { sh: `0"/><img src=x onerror="window.__pwned=4">`, pat: 0, sym: 0, c1: "#111111", c2: "#222222", c3: "#333333" };
    v.career.others[0].tag = `<svg onload="window.__pwned=5">`;
    return v;
  };
  const v = evil(fixture("fresh"));
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  await open(page, { section: "career", handle: (p) => (p.startsWith("/api/career") ? (p === "/api/career" ? fixture("rooms-list") : v) : undefined) });
  await expect(page.getByRole("heading", { name: "The week" })).toBeVisible();
  for (const name of ["League", "Clan", "Team"]) {
    await careerTab(page, name);
    await page.waitForTimeout(700);
  }
  expect(await page.evaluate(() => (window as unknown as { __pwned?: number }).__pwned ?? 0)).toBe(0);
  expect(await page.locator(".career-crest img, .clan2-wall img, .clan2-grid img, svg img, .career-crest svg[onload]").count()).toBe(0);
});

test("ux: no game set up: Play, Watch and Skip wait, with the reason and Set up; one Overlay button", async ({ page }) => {
  const c = career("fresh");
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  await open(page, { section: "career", handle: c.handle, noCore: true });
  const now = page.locator(".wk-day.now");
  await expect(now.locator(".wk-nogame")).toContainText("Set up the game first");
  await expect(now.getByRole("button", { name: "Set up the game" })).toBeVisible();
  for (const b of ["Play it", "Watch", "Let bots play"]) await expect(now.getByRole("button", { name: b, exact: true })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Overlay", exact: true })).toHaveCount(1);
  await snap(page, "25-no-game-fixed", false);
});

test("ux: League settings live in Career settings; the League tab links there", async ({ page }) => {
  const c = career("league");
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "league")));
  await open(page, { section: "career", handle: c.handle });
  await expect(page.getByRole("radiogroup", { name: "Match simulation" })).toHaveCount(0);
  await expect(page.getByRole("radiogroup", { name: "Rival skill" })).toHaveCount(0);
  await snap(page, "26-league-fixed");
  await page.locator(".lg-settings-link").getByRole("button", { name: "Career settings" }).click();
  await expect(page.getByRole("radiogroup", { name: "Match simulation" })).toBeVisible();
  await expect(page.getByRole("radiogroup", { name: "Rival skill" })).toHaveCount(1);
  await expect(page.getByRole("button", { name: /Pause the league's matches|Resume the league's matches/ })).toBeVisible();
  await snap(page, "27-settings-league");
});

test("ux: the three ways read Play it / Watch / Let bots play; Practice sets up and goes to the night", async ({ page }) => {
  const c = career("fresh");
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  await guideOff(page);
  await open(page, { section: "career", handle: c.handle });
  const now = page.locator(".wk-day.now");
  await expect(now.getByRole("button", { name: "Play it", exact: true })).toBeVisible();
  await expect(now.getByRole("button", { name: "Let bots play", exact: true })).toBeVisible();
  await expect(now.getByRole("button", { name: "Skip", exact: true })).toHaveCount(0);
  await careerTab(page, "Practice");
  await expect(page.getByRole("button", { name: "Set up and go to the night" })).toBeVisible();
  await page.getByRole("button", { name: "Set up and go to the night" }).click();
  await expect(page.locator(".wk-nightpage")).toBeVisible();
  await expect(page.locator(".wk-golive").getByRole("button", { name: "Play it", exact: true })).toBeVisible();
});

/** New career's Quick start (careerux): the first page's button, then Start career on Quick start */
async function quickStart(page: Page) {
  await page.getByRole("button", { name: "Start your first career" }).click();
  await page.locator("[data-quick-start]").getByRole("button", { name: "Start career" }).click();
}

test("the first-week guide: a clanmate walks you through, a step bar on every page, Skip asks", async ({ page }) => {
  const c = career("fresh");
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  const { errors } = await open(page, { section: "career", handle: c.handle });
  const bar = page.locator(".hm-guide");
  // step 1 of 7, in a clanmate's voice (IRC style), and Home's one button is the guide's step
  await expect(bar).toContainText(/step 1 of 7/i);
  await expect(bar.locator(".hm-guide-say b")).toHaveText(/^<.+>$/);
  await expect(page.locator(".hm-next .wk-go")).toHaveText("Open Team");
  await page.locator(".hm-next .wk-go").click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "team");
  // the bar follows you, with Next on the step's own page
  await expect(bar).toBeVisible();
  await bar.getByRole("button", { name: /Next/ }).click();
  await expect(bar).toContainText(/step 2 of 7/i);
  // the later steps are locked until you get there
  await expect(bar.getByRole("button", { name: /Read the result/ })).toBeDisabled();
  // Skip asks first, then the guide is gone (Career settings › Help brings it back)
  await bar.getByRole("button", { name: "Skip the guide" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: /Skip/ }).click();
  await expect(bar).toHaveCount(0);
  expect(errors).toEqual([]);
});
