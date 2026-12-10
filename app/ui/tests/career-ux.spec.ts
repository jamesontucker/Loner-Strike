// UX audit walk (UX-AUDIT-2): a first-time player through Career with every request faked, from
// the fixtures. Pictures of every step at the project's width and on a phone (LS_SHOTS), plus
// the empty and error states, busy feedback, and the keyboard.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const tab = (page: Page, name: string) => page.locator(".career-tabs").getByRole("tab", { name, exact: true });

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

test.use({ launchOptions: { args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] } });
test.beforeEach(async ({ page }) => {
  test.setTimeout(240_000);
  page.on("console", (m) => m.type() === "error" && console.log("CONSOLE", m.text().slice(0, 200)));
});

test("ux walk: first time, quick start, every tab, a night", async ({ page }) => {
  const c = career("none");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await page.waitForTimeout(800);
  await snap(page, "01-first-time");
  await page.locator(".rooms-quick").click();
  await page.waitForTimeout(800);
  await snap(page, "02-after-quick");
  for (const [n, name] of [["03", "Week"], ["04", "Team"], ["05", "League"], ["06", "Practice"], ["07", "Scouting"], ["08", "Locker room"], ["09", "Clan"]] as const) {
    const t = tab(page, name);
    if (!(await t.count())) { console.log("NO TAB", name); continue; }
    await t.click();
    await page.waitForTimeout(name === "Team" ? 3000 : 600);
    await snap(page, `${n}-${name.replace(" ", "")}`);
  }
  for (const [n, name] of [["10", "Settings"], ["11", "Overlay"]] as const) {
    const b = page.locator(".career-page, main").getByRole("button", { name, exact: true }).last();
    if (await b.count()) { await b.click(); await page.waitForTimeout(600); await snap(page, `${n}-${name}`); await page.keyboard.press("Escape"); }
  }
  // a night: Week, Play
  await tab(page, "Week").click();
  await page.locator(".wk-day.now").getByRole("button", { name: "Play", exact: true }).click();
  await page.waitForTimeout(800);
  await snap(page, "12-playing");
  c.set("after-scrim");
  await page.reload();
  await page.waitForTimeout(1200);
  await snap(page, "13-after-scrim");
  c.set("after-match");
  await page.reload();
  await page.waitForTimeout(1200);
  await snap(page, "14-after-match");
  console.log("ERRORS", JSON.stringify(errors));
});

test("ux: no game installed, a server error, a slow start", async ({ page }) => {
  const c = career("none");
  await open(page, { section: "career", handle: c.handle, noGame: true });
  await page.waitForTimeout(800);
  await snap(page, "20-no-game", false);
  await page.locator(".rooms-quick").click();
  await page.waitForTimeout(800);
  await snap(page, "21-no-game-week", false);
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
  await page.locator(".rooms-quick").click();
  await page.waitForTimeout(400);
  await snap(page, "23-busy-quick", false);
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
});

test("ux: keyboard through the week", async ({ page }) => {
  const c = career("fresh");
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  await open(page, { section: "career", handle: c.handle });
  await page.waitForTimeout(800);
  await page.locator(".career-tabs").getByRole("tab").first().focus();
  const seen: string[] = [];
  for (let i = 0; i < 30; i++) {
    const d = await page.evaluate(() => {
      const e = document.activeElement as HTMLElement;
      const s = getComputedStyle(e);
      return `${e.tagName}|${(e.getAttribute("aria-label") || e.textContent || "").trim().slice(0, 24)}|ring:${s.outlineStyle !== "none" && s.outlineWidth !== "0px" ? s.outlineWidth : s.boxShadow !== "none" ? "shadow" : "NONE"}`;
    });
    seen.push(d);
    if (i === 3) await snap(page, "24-focus-tabs", false);
    await page.keyboard.press(i < 2 ? "ArrowRight" : "Tab");
  }
  console.log("FOCUS", JSON.stringify(seen));
});

test("ux: the tonight card's Locker room button stays inside its day; no place before a match", async ({ page }) => {
  const c = career("after-match");
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  await open(page, { section: "career", handle: c.handle });
  const now = page.locator(".wk-day.now");
  await expect(now.getByRole("button", { name: "Open the Locker room" })).toBeVisible();
  const inside = await now.evaluate((d) => { const r = d.getBoundingClientRect(); return [...d.querySelectorAll("*")].every((e) => e.getBoundingClientRect().right <= r.right + 1); });
  expect(inside).toBe(true);
  await snap(page, "15-after-match-fixed", false);
});

test("ux: arrow keys move between the tabs; Practice names the Week's scrim day", async ({ page }) => {
  const c = career("fresh");
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  await open(page, { section: "career", handle: c.handle });
  await expect(page.locator(".career-season-line")).toContainText("8 clans in Open");
  await page.locator(".career-tabs").getByRole("tab", { name: "Week" }).focus();
  await page.keyboard.press("ArrowRight");
  await expect(page.locator(".career-tabs").getByRole("tab", { name: "Team" })).toBeFocused();
  await expect(page.locator(".career-tabs").getByRole("tab", { name: "Team" })).toHaveAttribute("aria-selected", "true");
  await page.keyboard.press("End");
  await expect(page.locator(".career-tabs").getByRole("tab", { name: "Clan" })).toBeFocused();
  await page.locator(".career-tabs").getByRole("tab", { name: "Practice" }).click();
  await expect(page.locator(".pr-hdr")).toContainText("Wednesday is a scrim night");
});
