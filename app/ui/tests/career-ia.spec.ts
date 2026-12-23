// Career's structure for a returning player (CAREER-IA.md, the owner's picks): Home answers "what
// now" (Needs you with who and why, the clan at a glance), the season over leads Home, the New
// season card (F-27), Play it after the first match (F-28), the New notes and Help's What's what
// (F-10), League option A, Your role in one line, the menu's names and groups with the old ids
// still opening, and Web's pages naming their site. Every request is faked.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { careerTab, guideOff, open } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
type V = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
const fixture = (name: string): V => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const subs = (page: Page) => page.locator(".career-menu-subs .career-menu-sub");

/** a career on one of its pages, every request faked; posts: what the page sent */
async function visit(page: Page, v: V, tab: string) {
  const posts: [string, unknown][] = [];
  await page.addInitScript(
    ([tab, id]) => {
      if (sessionStorage.getItem("ia.once")) return;
      sessionStorage.setItem("ia.once", "1");
      localStorage.setItem("ls.career.inside", "1");
      localStorage.setItem("ls.career", id);
      localStorage.setItem("ls.career.tab", tab);
    },
    [tab, v.career.id] as const,
  );
  await guideOff(page, [v.career.id]);
  const r = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post) posts.push([path, body]);
      if (path === "/api/career") {
        const l = fixture("list");
        l.careers = [{ ...l.careers[0], id: v.career.id, name: v.career.clan.name }, ...l.careers.slice(1)];
        return l;
      }
      if (path === "/api/career/hall") return fixture("hall");
      if (path.includes("/coach-map/")) return { ok: false, error: "no map" };
      if (post && path.endsWith("/start")) return { ok: true, ...structuredClone(v) };
      return structuredClone(v);
    },
  });
  await page.locator(".career").first().waitFor();
  return { ...r, posts };
}

test("Home: Needs you lists every decision with who and why, and the clan at a glance", async ({ page }) => {
  const { errors } = await visit(page, fixture("more-full"), "week");
  const needs = page.locator(".hm-needs");
  // (the Locker room row says who waits and that the night waits on them, even with Next up's Answer)
  await expect(page.locator(".hm-next .wk-go")).toContainText(/^Answer /);
  await expect(page.locator(".hm-next")).toContainText("Locker room first, then Get ready");
  // (careerfix: the question that holds the night, whose; the others take their default)
  await expect(needs.locator("[data-need=hold]")).toContainText("Sable's question holds the next night");
  await expect(needs.locator("[data-need=hold]")).toContainText("No night starts until you answer it.");
  await expect(needs.locator("[data-need=hold]")).toHaveClass(/urgent/);
  // (week 5 of a roster lock after week 6: the window, two weeks left)
  await expect(needs.locator("[data-need=window]")).toContainText("Transfer window: 2 weeks left");
  await expect(needs.locator("h2")).toContainText("2");
  // the tiles: the table, form, the fund, the roster
  const tiles = page.locator(".hm-glance");
  await expect(tiles.locator("[data-tile=table]")).toContainText("4th of 8");
  await expect(tiles.locator("[data-tile=table]")).toContainText("2 won, 2 lost · top 4 go to the playoffs");
  await expect(tiles.locator("[data-tile=form] .hm-form i")).toHaveText(["L", "L", "W", "W"]);
  await expect(tiles.locator("[data-tile=fund]")).toContainText("$48");
  await expect(tiles.locator("[data-tile=fund]")).toContainText("+$10 in, -$10 out each match week");
  await expect(tiles.locator("[data-tile=roster]")).toContainText("6 players");
  await tiles.locator("[data-tile=table]").click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "league");
  await page.goBack();
  await needs.locator("[data-need=window]").getByRole("button", { name: "Transfers" }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "m-transfers");
  expect(errors).toEqual([]);
});

test("Home: a quiet week says nothing needs you; no scrim this match week is said", async ({ page }) => {
  const v = fixture("league");
  // (league.json: no scrim between the last match and the next one)
  const { errors } = await visit(page, v, "week");
  const needs = page.locator(".hm-needs");
  const scrim = await needs.locator("[data-need=scrim]").count();
  if (scrim) await expect(needs.locator("[data-need=scrim]")).toContainText("No scrim booked before the match");
  else await expect(needs).toContainText(/Nothing needs you right now|scrim/);
  expect(errors).toEqual([]);
});

test("Home: the season over leads, with the fund's warning in Needs you", async ({ page }) => {
  const { errors } = await visit(page, fixture("league-career"), "week");
  const lead = page.locator("[data-season-over]");
  await expect(lead).toContainText("season over");
  await expect(lead.locator(".hm-what")).toHaveText("Champions");
  // (it comes first on the page, before the week)
  const leadY = (await lead.boundingBox())!.y;
  const weekY = (await page.locator(".hm-weekhead").boundingBox())!.y;
  expect(leadY).toBeLessThan(weekY);
  await expect(page.locator(".hm-needs [data-need=fund]")).toContainText("The clan fund can't pay for a match week");
  await expect(page.locator(".hm-needs [data-need=fund]")).toContainText("If the fund can't pay, you lose them.");
  await expect(page.locator(".hm-glance [data-tile=fund]")).toHaveClass(/bad/);
  await lead.getByRole("button", { name: "See the season's end" }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "league");
  expect(errors).toEqual([]);
});

test("F-27: a new season's first Home says what changed, once", async ({ page }) => {
  const v = fixture("next-season");
  const { errors, posts } = await visit(page, v, "week");
  const card = page.locator("[data-new-season]");
  await expect(card).toContainText("New season: Summer 2004");
  await expect(card).toContainText("Moved up from Open to Main.");
  await expect(card).toContainText("Last season: 1st of 8, 8 won, 0 lost.");
  await expect(card).toContainText("$100 prize money went into the fund. It's at $160 now.");
  await expect(card).toContainText("In your league this season:");
  await expect(card).toContainText("Over the off-season");
  await card.getByRole("button", { name: "Got it" }).click();
  await expect(card).toHaveCount(0);
  // (every clan's crest picture written before the reload, crestFiles.ts: WebKit reports a request
  // answered while the page reloads as a page error, even one the page catches; drawing 16 of them
  // took over 5 s on a busy test machine, so this waits up to 30)
  await expect.poll(() => posts.filter(([p]) => p.endsWith("/crest")).length, { timeout: 30_000 }).toBe(1 + v.career.others.length);
  await page.reload();
  await page.locator(".career").first().waitFor();
  await expect(page.locator("[data-new-season]")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("F-28: after the first match night, Play it is Home's main button and Get ready the second", async ({ page }) => {
  const { errors } = await visit(page, fixture("league"), "week");
  const go = page.locator(".hm-next [data-play-first]");
  await expect(go.locator(".wk-go")).toHaveText("Play it");
  await go.getByRole("button", { name: "Get ready first" }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "lineup");
  expect(errors).toEqual([]);
});

test("F-28: before the first match night, Get ready still leads", async ({ page }) => {
  const v = fixture("fresh");
  const { errors } = await visit(page, v, "week");
  await expect(page.locator(".hm-next [data-play-first]")).toHaveCount(0);
  await expect(page.locator(".hm-next .wk-go")).toContainText(/^Get ready for /);
  expect(errors).toEqual([]);
});

test("F-10: a New note the first time a system shows up, put away with Got it; Help's What's what", async ({ page }) => {
  const { errors } = await visit(page, fixture("more-full"), "week");
  const note = page.locator("[data-new-note]");
  await expect(note).toHaveAttribute("data-new-note", "fund");
  await expect(note).toContainText("The clan fund moves every match week");
  await note.getByRole("button", { name: "Got it" }).click();
  // (the next one waits for its turn)
  await expect(note).not.toHaveAttribute("data-new-note", "fund");
  await careerTab(page, "Help");
  const what = page.locator("[data-whats-what]");
  await expect(what).toContainText("What's what");
  await expect(what).toContainText("League report: a result bots played by the numbers");
  await what.locator("li", { hasText: "Rival:" }).getByRole("button", { name: "Open" }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "m-rivals");
  expect(errors).toEqual([]);
});

test("League option A: a slim hero, the season strip, then the table beside the map", async ({ page }) => {
  // (the wide layout at 1440x900 first, whatever the project's window: at 1024 with the side nav the page is narrow already)
  await page.setViewportSize({ width: 1440, height: 900 });
  const { errors } = await visit(page, fixture("more-full"), "league");
  const hero = page.locator(".lg-stage");
  await expect(hero).toBeVisible();
  const h = (await hero.boundingBox())!;
  expect(h.height).toBeLessThan(240);
  const road = (await page.locator(".lg-head-road").boundingBox())!;
  const table = (await page.locator(".lg-tablebox").boundingBox())!;
  const map = (await page.locator(".lg-mapbox").boundingBox())!;
  expect(road.y).toBeGreaterThan(h.y);
  expect(table.y).toBeGreaterThan(road.y);
  // (beside it, table on the left, about half each)
  expect(Math.abs(table.y - map.y)).toBeLessThan(4);
  expect(table.x).toBeLessThan(map.x);
  expect(Math.abs(table.width - map.width)).toBeLessThan(40);
  // (the whole table on the first screen at 1440x900)
  expect(table.y + table.height).toBeLessThan(900);
  // narrow: hero, table, map, strip
  await page.setViewportSize({ width: 820, height: 900 });
  await page.waitForTimeout(300);
  const t2 = (await page.locator(".lg-tablebox").boundingBox())!;
  const m2 = (await page.locator(".lg-mapbox").boundingBox())!;
  const r2 = (await page.locator(".lg-head-road").boundingBox())!;
  expect(t2.y).toBeLessThan(m2.y);
  expect(m2.y).toBeLessThan(r2.y);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  expect(errors).toEqual([]);
});

test("Your role in one line on Team and Lineup; Change... opens the panel in place; the stats file is League's", async ({ page }) => {
  const { errors, posts } = await visit(page, fixture("more-full"), "team");
  const line = page.locator("#cs-role [data-role-line]");
  await expect(line).toContainText("Captain");
  await expect(line).toContainText("Anchor");
  await expect(line).toContainText("You call");
  await expect(line.locator(".career-levels")).toHaveCount(0);
  await expect(page.getByRole("button", { name: /Save for a spreadsheet/ })).toHaveCount(0);
  await line.getByRole("button", { name: "Change..." }).click();
  await expect(line.locator(".career-levels")).toBeVisible();
  await line.getByLabel("Starting position").selectOption("lurk");
  await expect.poll(() => posts.some(([p, b]) => p.endsWith("/role") && (b as V).pos === "lurk")).toBe(true);
  await line.getByRole("button", { name: "Done" }).click();
  await expect(line.locator(".career-levels")).toHaveCount(0);
  await careerTab(page, "lineup");
  const ll = page.locator(".lu-page [data-role-line]");
  await expect(ll).toContainText("You call");
  await ll.getByRole("button", { name: "Change..." }).click();
  // (Lineup's panel: your spot and who calls; the Captain/Coach switch stays on Team, F-14)
  await expect(ll.getByLabel("Who calls")).toBeVisible();
  await expect(ll.locator(".career-levels")).toHaveCount(0);
  await careerTab(page, "League");
  await expect(page.getByRole("button", { name: /Save for a spreadsheet/ })).toBeVisible();
  expect(errors).toEqual([]);
});

test("the menu: its names and groups, Clan opens on the fund, Help on its own row", async ({ page }) => {
  const { errors } = await visit(page, fixture("more-full"), "week");
  const items = page.locator(".career-menu .career-menu-item .hub-page-name");
  await expect(items).toHaveText(["Home", "Locker room", "Team", "League", "Web", "Clan", "Career settings", "Help", "How to play"]);
  await careerTab(page, "Team");
  await expect(subs(page)).toHaveText(["Roster", "Recruit", "Transfers", "Away", "Friends & co-op"]);
  await careerTab(page, "Clan");
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "fund");
  await expect(subs(page)).toHaveText(["Fund", "Gear", "Crest & tag", "Trophies", "Scoreboards"]);
  await careerTab(page, "Career settings");
  await expect(subs(page)).toHaveText(["This career", "Living world", "Notifications", "Storage", "Advanced"]);
  await careerTab(page, "Web");
  await expect(subs(page).first()).toHaveText("Our site");
  await careerTab(page, "Help");
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "help");
  await expect(page.locator(".career-crumb")).toContainText("Help");
  expect(errors).toEqual([]);
});

test("old ids still open: Career settings › Co-op, Your role, Locker room memory", async ({ page }) => {
  const { errors } = await visit(page, fixture("more-full"), "coop-rules");
  // (the co-op rules are Friends & co-op now, under Team)
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "coop");
  await expect(page.locator(".coop-page h2")).toHaveText("Friends & co-op");
  await expect(page.locator(".career-menu-item[data-open]")).toContainText("Team");
  await careerTab(page, "team#role");
  await expect(page.locator("#cs-role [data-role-line]")).toBeInViewport();
  await careerTab(page, "settings#memory");
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "settings");
  await expect(page.locator("#cs-memory")).toBeInViewport();
  expect(errors).toEqual([]);
});

test("Web: each page's heading names the site, and the 2004 window stays", async ({ page }) => {
  const { errors } = await visit(page, fixture("more-full"), "m-site");
  const head = page.locator(".ls-browser-head h2");
  await expect(head).toHaveText("Our site");
  await expect(page.locator(".ie-title")).toContainText("Microsoft Internet Explorer");
  await expect(page.locator(".career-crumb")).toContainText("Web › Our site");
  await subs(page).filter({ hasText: "Forums" }).click();
  await expect(head).toHaveText("Forums");
  await subs(page).filter({ hasText: "fragwire.net" }).click();
  await expect(head).toHaveText("fragwire.net");
  await expect(page.locator(".ls-browser-head p")).toContainText("The scene's news site");
  expect(errors).toEqual([]);
});
