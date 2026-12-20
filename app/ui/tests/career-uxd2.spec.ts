// Career flow audit D, the owner's picks (loner-strike-bench/ux-sweep/UX-d.md P3-P6): Hardcore's three
// ways to die as meters (consequences.rs risk), Recruit's three ways and whether each is open, the
// career file's plain names and what stays behind, and League › Past seasons, the past's one front
// door. Every request is faked (tests/bots.config.ts: 1440x900 and 1024x680). LS_SHOTS: pictures.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { careerTab, open, shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
type V = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
const fixture = (name: string): V => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `career-uxd2-${name}`);
const MB = 1 << 20;
const SIZE = { ok: true, total: 245 * MB, career: 2 * MB, recordings: 230 * MB, pictures: 9 * MB, site: 4 * MB, files: { recordings: 23, pictures: 14, site: 2 }, max: 24 << 30, fits: true };
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

/** a career's answers (its view `v`, the list naming it), opened on `tab`, the guide off */
async function visit(page: Page, v: V, tab: string, more: (path: string, post: boolean, body: unknown) => unknown = () => undefined) {
  const posts: [string, unknown][] = [];
  await page.addInitScript(
    ([tab, id]) => {
      if (window.top !== window || sessionStorage.getItem("t.init")) return;
      sessionStorage.setItem("t.init", "1");
      localStorage.setItem("ls.career.inside", "1");
      localStorage.setItem("ls.career", id);
      localStorage.setItem("ls.career.tab", tab);
      localStorage.setItem("ls.career.guide.off", JSON.stringify([id]));
    },
    [tab, v.career.id] as const,
  );
  const r = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      const x = more(path, post, body);
      if (x !== undefined) return x;
      if (path === "/api/career") {
        const l = fixture("list");
        l.careers = [{ ...l.careers[0], id: v.career.id, name: v.career.clan.name, consequences: v.consequences?.level ?? "standard" }];
        return l;
      }
      if (path === "/api/career/hall") return fixture("hall");
      if (path === "/api/career/world") return fixture("world");
      return structuredClone(v);
    },
  });
  return { ...r, posts };
}

// ---- P3: Hardcore's three ways to die, as meters ------------------------------------------------

test("P3: Hardcore's three ways to die as meters, with how close each is and the warnings' buttons", async ({ page }) => {
  const v = fixture("hardcore-warn");
  Object.assign(v.consequences.risk.roster, { slipping: ["Celery", "Nap"] });
  Object.assign(v.consequences.risk.table, { before: true, place: 7, played: 3 });
  const { errors } = await visit(page, v, "week");
  const fate = page.locator(".hm-needs [data-need=hardcore]");
  await expect(fate).toContainText("How the clan could die at the season's end");
  const money = fate.locator("[data-fate=money]");
  await expect(money).toContainText("3 of 5 match weeks unpaid this season");
  await expect(money.getByRole("meter")).toHaveAttribute("aria-valuenow", "3");
  await expect(money.getByRole("meter")).toHaveAttribute("aria-valuemax", "5");
  await expect(money).toContainText("Next week's $10 can't be paid from -$12");
  const roster = fate.locator("[data-fate=roster]");
  await expect(roster).toContainText("1 of 3 starters wants out (Leek)");
  await expect(roster).toContainText("Celery, Nap: one bad week from wanting out.");
  await expect(roster.getByRole("meter")).toHaveAttribute("aria-valuenow", "1");
  const table = fate.locator("[data-fate=table]");
  await expect(table).toContainText("Last in Open last season; 7 of 8 now");
  // (the warnings' paragraphs are gone from Needs you: one block, its three buttons)
  await expect(page.locator(".hm-needs")).not.toContainText("The fund can't pay its bills.");
  await expect(fate.getByRole("button", { name: "Open the fund" })).toHaveCount(1);
  await expect(fate.getByRole("button", { name: "See the team" })).toHaveCount(1);
  await expect(fate.getByRole("button", { name: "See the table" })).toHaveCount(1);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "hardcore");
  await fate.getByRole("button", { name: "See the team" }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "team");
  expect(errors).toEqual([]);
});

test("P3: a Hardcore clan in no danger shows the three, quiet, and Needs you has nothing", async ({ page }) => {
  const v = fixture("hardcore-warn");
  v.consequences.warnings = [];
  v.consequences.risk = { money: { unpaid: 0, limit: 5, now: false, billsDue: false, bills: 10, fund: 60 }, roster: { out: 0, limit: 3, names: [], slipping: [] }, table: { open: true, before: false, place: 3, clans: 8, zone: 1, played: 2 } };
  await visit(page, v, "week");
  const needs = page.locator(".hm-needs");
  await expect(needs).toContainText("Nothing needs you right now.");
  await expect(needs.locator("[data-need=hardcore]")).not.toHaveClass(/urgent/);
  await expect(needs.locator("[data-fate=money]")).toContainText("Every bill paid this season");
  await expect(needs.locator("[data-fate=roster]")).toContainText("Nobody in the five wants out");
  await expect(needs.locator("[data-fate=table]")).toContainText("3 of 8 in Open");
  await expect(needs.getByRole("button")).toHaveCount(0);
  await shot(page, "hardcore-quiet");
});

test("P3: Standard has no Hardcore block", async ({ page }) => {
  await visit(page, fixture("after-match"), "week");
  await expect(page.locator(".hm-needs")).toBeVisible();
  await expect(page.locator("[data-need=hardcore]")).toHaveCount(0);
});

// ---- P4: Recruit's three ways ---------------------------------------------------------------

test("P4: Recruit on a clan you took over: Tryouts closed, Transfers open till the lock, Make a player below", async ({ page }) => {
  const v = fixture("more-full");
  const { errors } = await visit(page, v, "m-make");
  const ways = page.locator("[data-join-ways]");
  await expect(ways.getByRole("heading", { name: "Recruit" })).toBeVisible();
  await expect(ways.locator("[data-join=tryouts]")).toContainText("Closed now.");
  await expect(ways.locator("[data-join=transfers]")).toContainText("Open: 2 weeks until the roster lock.");
  await expect(ways.locator("[data-join=make]")).toContainText("Below.");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "recruit");
  await ways.getByRole("button", { name: "Open Transfers ›" }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "m-transfers");
  expect(errors).toEqual([]);
});

test("P4: Recruit in a Lively world says Transfers are part of the Full one", async ({ page }) => {
  const v = fixture("more-full");
  v.more.world.features = v.more.world.features.map((f: V) => (f.id === "transfers" ? { ...f, on: false } : f));
  await visit(page, v, "m-make");
  const tf = page.locator("[data-join-ways] [data-join=transfers]");
  await expect(tf).toContainText("Off in this career: Transfers are part of the Full living world.");
  await expect(tf.getByRole("button", { name: "Living world ›" })).toBeVisible();
  await shot(page, "recruit-lively");
});

test("P4: Tryouts open, the clan full: the three ways sit over Tryouts, Tryouts open with its candidates", async ({ page }) => {
  const v = fixture("league-career");
  await visit(page, v, "tryouts");
  const ways = page.locator("[data-join-ways]");
  await expect(ways.locator("[data-join=tryouts]")).toContainText(/Open: \d+ candidates? waiting/);
  await expect(ways.locator("[data-join=make]").getByRole("button", { name: "Make a player ›" })).toBeVisible();
});

// ---- P5: the career file ----------------------------------------------------------------------

test("P5: the More menu names each file, and Export says what goes and what stays", async ({ page }) => {
  const v = fixture("after-match");
  const { posts } = await visit(page, v, "week", (path) => (path.endsWith("/export/size") ? SIZE : undefined));
  await page.locator(".career-menu-all").click();
  await page.locator(".rooms-hero").getByRole("button", { name: `More for ${v.career.clan.name}` }).click();
  await expect(page.getByRole("menuitem", { name: "Save the roster only (.lsroster)" })).toBeVisible();
  await expect(page.getByRole("menuitem", { name: "Export the whole career (.lscareer)" })).toBeVisible();
  await expect(page.getByRole("menuitem", { name: /^Export your clan/ })).toHaveCount(0);
  await shot(page, "more-menu");
  await page.getByRole("menuitem", { name: "Export the whole career (.lscareer)" }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("Goes with it: the career and its past seasons, people's photos, its recordings, the Scoreboards pictures and your clan site's banner and music.");
  await expect(ask).toContainText("Stays here: Skin Studio skins picked in Looks (those people go back to their base model) and co-op friends' links (invite them again from the new computer).");
  await shot(page, "export-ask");
  expect(posts.filter(([p]) => !p.endsWith("/export/size"))).toEqual([]);
});

test("P5: the Hardcore transfer says what stays too", async ({ page }) => {
  const v = fixture("hardcore-warn");
  await visit(page, v, "week", (path) => (path.endsWith("/export/size") ? SIZE : undefined));
  await page.locator(".career-menu-all").click();
  await page.locator(".rooms-hero").getByRole("button", { name: `More for ${v.career.clan.name}` }).click();
  await page.getByRole("menuitem", { name: "Move to another computer…" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("Stays here: Skin Studio skins picked in Looks");
});

test("P5: New career's Bring a roster has one job; a career file goes on from the Careers page", async ({ page }) => {
  await page.addInitScript(() => window.top === window && localStorage.removeItem("ls.career.inside"));
  await open(page, { section: "career", handle: (path: string) => (path === "/api/career" ? { careers: [] } : path === "/api/career/hall" ? { hall: [] } : path === "/api/career/world" ? fixture("world") : path.startsWith("/api/career") ? fixture("fresh") : undefined) });
  await page.getByRole("button", { name: "Start your first career" }).click();
  await page.getByRole("button", { name: "Set it up yourself" }).click();
  await page.getByRole("radio", { name: /^Bring a roster/ }).or(page.getByRole("button", { name: /^Bring a roster/ })).first().click();
  const door = page.locator(".rooms-file");
  await expect(door.getByRole("button", { name: "Start with a roster file" })).toBeVisible();
  await expect(door.getByRole("button", { name: "Import a career file" })).toHaveCount(0);
  await expect(door.locator("[data-career-import-aside]")).toContainText("import its .lscareer file on the Careers page");
  // (the player editor folded away: it makes a file for someone else's clan)
  await expect(door.locator("[data-make-fold]")).not.toHaveAttribute("open", "");
  await expect(door.getByLabel("Name", { exact: true })).toBeHidden();
  await shot(page, "newcareer-file");
  await door.locator("[data-career-import-aside]").getByRole("button", { name: "‹ Back to Careers" }).click();
  await expect(page.getByRole("heading", { name: "Run a Counter-Strike clan", level: 1 })).toBeVisible();
});

// ---- P6: League › Past seasons ----------------------------------------------------------------

/** a career a season and a half in: last season in the history, its Locker room and an older one archived */
function laterCareer() {
  const v = fixture("next-season");
  v.archive = [
    { key: "2003-winter", season: "winter", year: 2003, earlier: true, messages: 1, events: 0 },
    { key: "2004-spring", season: "spring", year: 2004, earlier: false, messages: 2, events: 0 },
  ];
  const seasons: Record<string, unknown> = {
    "2004-spring": { key: "2004-spring", season: "spring", year: 2004, earlier: false, messages: [{ n: 401, chan: "#clan", who: "leek", key: "irc.matchWon", args: { us: 16, them: 3, vs: "Old Rivals", map: "de_nuke" }, night: "w7" }], events: [] },
    "2003-winter": { key: "2003-winter", season: "winter", year: 2003, earlier: true, messages: [{ n: 12, chan: "#clan", who: "leek", key: "irc.matchWon", args: { us: 16, them: 1, vs: "Ancient Foes", map: "de_dust" }, night: "w2" }], events: [] },
  };
  const asked: string[] = [];
  const more = (path: string) => {
    const m = /\/archive\/([^/]+)$/.exec(path);
    if (!m) return undefined;
    asked.push(decodeURIComponent(m[1]));
    return seasons[decodeURIComponent(m[1])];
  };
  return { v, more, asked };
}

test("P6: League › Past seasons: your seasons with their Locker room, the league's history, the rest of the past", async ({ page }) => {
  const l = laterCareer();
  const { errors } = await visit(page, l.v, "league", l.more);
  // League says the last season in a line, and leads to the page
  const line = page.locator("[data-past-line]");
  await expect(line).toContainText("Last season: Spring 2004");
  await line.getByRole("button", { name: "All past seasons ›" }).click();
  const pastPage = page.locator("[data-past-seasons]");
  await expect(pastPage.getByRole("heading", { name: "Past seasons", level: 2 })).toBeVisible();
  await expect(page.locator(".career-menu-subs .career-menu-sub[aria-current=page]")).toHaveText("Past seasons");
  await expect(page.locator("nav.career-crumb")).toContainText("League › Past seasons");
  await expect(pastPage.locator("[data-your-seasons] li").first()).toContainText("Spring 2004");
  await expect(pastPage.locator("[data-past-links] [data-past-link]")).toHaveCount(5);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "past");
  // a season's Locker room: read back to it, the log at its start
  await pastPage.locator("[data-your-seasons] li").first().getByRole("button", { name: /Its Locker room/ }).click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "locker");
  await expect(page.locator(".career-irc-season").filter({ hasText: "Spring 2004" })).toBeVisible();
  expect(l.asked).toEqual(["2004-spring"]);
  expect(errors).toEqual([]);
});

test("P6: Past seasons' links: Scoreboards, and the Hall of Fame on the Careers page", async ({ page }) => {
  const l = laterCareer();
  await visit(page, l.v, "league", l.more);
  await careerTab(page, "past seasons");
  await page.locator("[data-past-link=scoreboards]").click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "m-scrapbook");
  await careerTab(page, "past seasons");
  await page.locator("[data-past-link=hall]").click();
  await expect(page.locator(".career-graveyard")).toBeInViewport();
});

test("P6: a first season: Past seasons says what it will hold", async ({ page }) => {
  await visit(page, fixture("after-match"), "past");
  await expect(page.locator("[data-no-seasons]")).toContainText("Your first season isn't over yet.");
  await expect(page.locator("[data-past-links] [data-past-link]")).toHaveCount(5);
});
