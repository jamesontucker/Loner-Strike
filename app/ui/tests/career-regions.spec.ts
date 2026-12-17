// The world in Career (views/career/league/Regions.tsx, LeagueTab.tsx, NewCareer.tsx; career/regions.rs):
// a new clan's home country picks its region and league; the League tab's map with the regions'
// leagues and best clans, the regional cups (yours as a bracket, the others as cards), the wild
// card run, who flies to the World Finals, "Don't wait", the World Finals without you and the
// world's history. Every request faked; the views are the Rust side's (regions_ui_fixtures).
// LS_SHOTS=<folder>: pictures at the project's width and on a phone.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerNav, newCareerStep } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
type V = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any

/** a picture at the project's width, then one on a phone (390 x 844), with nothing wider than it */
async function shots(page: Page, name: string) {
  await picture(page, `regions-${name}`);
  const w = page.viewportSize()!;
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(200);
  const wide = await page.evaluate(() => [...document.querySelectorAll(".lg *, .rooms *")].filter((e) => e.getBoundingClientRect().right > window.innerWidth + 1).slice(0, 6).map((e) => `${e.tagName}.${e.className}`));
  expect(wide).toEqual([]);
  if (w.width === 1440) await picture(page, `regions-${name}`);
  await page.setViewportSize(w);
}

/** a career whose view is `name`, and what the page posts */
function career(name: string, after?: (path: string) => V | undefined) {
  const posts: [string, unknown][] = [];
  const view = fixture(`regions-${name}`);
  return {
    posts,
    view,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") {
        const list = fixture("list");
        list.careers = [{ ...list.careers[0], id: view.career.id, name: view.career.clan.name }];
        return list;
      }
      if (path === "/api/career/hall") return { careers: [] };
      return (post && after?.(path)) || view;
    },
  };
}

const league = async (page: Page) => {
  await careerNav(page, "League").click();
  await expect(page.locator(".career-league")).toBeVisible();
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
});

test("new career: the home country picks the region and its league", async ({ page }) => {
  // (the careers' room, not inside one)
  await page.addInitScript(() => localStorage.removeItem("ls.career.inside"));
  const world = fixture("world");
  const regions = fixture("regions-eu-new").world.regions.map((r: V) => ({ id: r.id, league: r.league, countries: r.countries }));
  const posts: [string, unknown][] = [];
  const { errors } = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post) posts.push([path, body]);
      if (path === "/api/career") return fixture("rooms-list");
      if (path === "/api/career/world") return { ...world, regions };
      if (path === "/api/career/hall") return { careers: [] };
      return fixture("regions-eu-new");
    },
  });
  await page.getByRole("button", { name: "New career" }).click();
  await newCareerStep(page, "Your clan");
  await page.getByRole("group", { name: "Your clan" }).getByRole("button", { name: /Build your own/ }).click();
  const form = page.locator(".career-own");
  const home = form.getByLabel("Home country");
  // the countries grouped by region, seven of them
  await expect(home.locator("optgroup")).toHaveCount(7);
  await expect(home.locator('optgroup[label="Western Europe"] option')).toHaveCount(8);
  await expect(form.locator("[data-region-line]")).toHaveText("You start in the Dial Tone League, North America's league. Its best clans play for the World Finals.");
  await home.selectOption("fi");
  await expect(form.locator("[data-region-line]")).toHaveText("You start in the Night Bus League, Western Europe's league. Its best clans play for the World Finals.");
  await shots(page, "new-country");
  await home.selectOption("kr");
  await expect(form.locator("[data-region-line]")).toContainText("Seat 14 League, Asia's league");
  await form.getByLabel("Clan name").fill("Sauna Snipers");
  await form.getByLabel("Tag", { exact: true }).fill("SS");
  await page.locator(".rooms-ncr").getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/career/new").length).toBe(1);
  expect(posts.find(([p]) => p === "/api/career/new")![1]).toMatchObject({ kind: "own", region: "kr" });
  expect(errors).toEqual([]);
});

test("new career: take over a clan in another region", async ({ page }) => {
  await page.addInitScript(() => localStorage.removeItem("ls.career.inside"));
  const world = fixture("world");
  const regions = fixture("regions-eu-new").world.regions.map((r: V) => ({ id: r.id, league: r.league, countries: r.countries }));
  const posts: [string, unknown][] = [];
  const asked: string[] = [];
  const { errors } = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: unknown, q?: URLSearchParams) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post) posts.push([path, body]);
      if (path === "/api/career") return fixture("rooms-list");
      if (path === "/api/career/world") {
        const r = q?.get("region") ?? "";
        asked.push(r);
        return r === "eu" ? fixture("regions-takeover-eu") : { ...world, regions };
      }
      if (path === "/api/career/hall") return { careers: [] };
      return fixture("regions-eu-new");
    },
  });
  await page.getByRole("button", { name: "New career" }).click();
  await newCareerStep(page, "Your clan");
  const picker = page.getByRole("group", { name: "The region to take over a clan in" });
  await expect(picker.getByRole("button")).toHaveCount(7);
  await expect(picker.getByRole("button", { name: "North America" })).toHaveAttribute("aria-pressed", "true");
  // North America: the Dial Tone League with the story clan
  const list = page.locator(".rooms-tlist");
  await expect(list).toContainText("Basement Heroes");
  await expect(page.locator("[data-take-region]")).toContainText("The Dial Tone League, North America.");
  // Western Europe: its seven, the strongest first, what each expects
  await picker.getByRole("button", { name: "Western Europe" }).click();
  await expect(page.locator("[data-take-region]")).toHaveText("The Night Bus League, Western Europe. Nine languages on one vent server. All of them are swearing. Pick a clan.");
  await expect(list.getByRole("radio")).toHaveCount(7);
  await expect(list).not.toContainText("Basement Heroes");
  await expect(list.getByRole("radio").first()).toContainText("Last Bus Home");
  await expect(list.getByRole("radio").first()).toContainText("Top team");
  expect(asked).toContain("eu");
  const pick = list.getByRole("radio").nth(6);
  await pick.click();
  await expect(pick).toHaveAttribute("aria-checked", "true");
  await expect(page.locator(".rooms-tdet")).toContainText("Struggling");
  await shots(page, "takeover-eu");
  await page.locator(".rooms-ncr").getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/career/new").length).toBe(1);
  const sent = posts.find(([p]) => p === "/api/career/new")![1] as V;
  expect(sent).toMatchObject({ kind: "takeover", takeover_region: "eu" });
  expect(String(sent.clan)).toMatch(/^euo\d$/);
  expect(errors).toEqual([]);
});

test("league: your region on the map, the others' best clans, the cups on the hidden server", async ({ page }) => {
  const c = career("watch");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await league(page);
  // the map: North America is home; Western Europe's best clans, and the team to beat
  const map = page.locator(".lg-mapbox");
  await expect(map.locator(".rg-cap")).toHaveAttribute("data-region", "na");
  await expect(map.locator(".rg-cap")).toContainText("Dial Tone League.");
  await map.getByRole("group", { name: "Regions" }).getByRole("button", { name: "Western Europe" }).click();
  const cap = map.locator(".rg-cap");
  await expect(cap).toHaveAttribute("data-region", "eu");
  await expect(cap).toContainText("Night Bus League.");
  await expect(cap).toContainText("Team to beat:");
  await expect(cap.locator(".rg-clan")).toHaveCount(4);
  await expect(cap).toContainText("Night Bus Cup:");
  // the cups: yours from Open is the Invite's four best; the path for where you stand
  const cups = page.locator("[data-regional-cups]");
  await expect(cups).toHaveAttribute("data-regional-cups", "drawn");
  await expect(cups).toContainText("Your region's best play the Dial Tone Cup");
  const mine = cups.locator(".rg-home");
  await expect(mine.getByRole("heading", { name: "Dial Tone Cup" })).toBeVisible();
  await expect(mine.locator(".rg-clan .rg-how")).toHaveText(["Best on paper", "Best on paper", "Best on paper", "Best on paper"]);
  await expect(mine.locator(".rg-game")).toHaveCount(2);
  // six other cups; some games played, one on the hidden server now, the rest waiting in line
  await expect(cups.locator(".rg-other")).toHaveCount(6);
  await expect(cups.locator('.rg-game-how[data-how="running"]')).toHaveCount(1);
  await expect(cups.locator('.rg-game-how[data-how="running"]')).toHaveText("Being played by bots now");
  expect(await cups.locator('.rg-game-how[data-how="queued"]').count()).toBeGreaterThan(0);
  expect(await cups.locator('.rg-game-how[data-how="skip"]').count()).toBeGreaterThan(0);
  await expect(cups.locator("[data-field]")).toContainText("Set once every regional cup is over");
  await shots(page, "watch");
  expect(errors).toEqual([]);
});

test("league: the wild card from Premier, your semifinal next", async ({ page }) => {
  const c = career("wildcard");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await league(page);
  const cups = page.locator("[data-regional-cups]");
  await expect(cups).toContainText("Lead Premier after week 4 and you're the Night Bus Cup's wild card");
  const mine = cups.locator(".rg-home");
  await expect(mine.getByRole("heading", { name: /Night Bus Cup/ })).toContainText("You're in");
  await expect(mine.locator(".rg-clan.you .rg-how")).toHaveText("Wild card");
  await expect(mine.locator(".rg-game.mine .rg-game-how")).toHaveText("Your night");
  await expect(mine.locator(".rg-game")).toHaveCount(2);
  await shots(page, "wildcard");
  expect(errors).toEqual([]);
});

test("league: through to the World Finals, the draw waiting on the cups, and Don't wait", async ({ page }) => {
  const invited = fixture("regions-invited");
  const c = career("waiting", (path) => (path.endsWith("/regions") ? invited : undefined));
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await league(page);
  // the season's over: it can't turn yet, and why
  await expect(page.locator(".lg-ended")).toContainText("The World Finals' field waits on the regional cups still being played.");
  await expect(page.locator(".lg-ended").getByRole("button", { name: "Start next season" })).toHaveCount(0);
  const field = page.locator("[data-field]");
  await expect(field).toContainText(/You're going, but the draw waits on \d+ regional cup games? still being played\./);
  const settle = field.getByRole("button", { name: /Don't wait: settle \d+ games? from the report/ });
  await shots(page, "waiting");
  await settle.click();
  await expect.poll(() => c.posts.find(([p]) => p.endsWith("/regions"))?.[1]).toEqual({ do: "settle" });
  // settled: the eight, how each got there; the trip to decide
  await expect(page.locator("[data-field]")).toHaveAttribute("data-field", "8");
  await expect(page.locator("[data-field] .rg-clan")).toHaveCount(8);
  await expect(page.locator("[data-field] .rg-clan.you .rg-how")).toHaveText("Dial Tone Invite champion");
  await expect(page.locator("[data-field]")).toContainText("Dial Tone Invite runner-up");
  await expect(page.locator(".career-worlds-go")).toBeVisible();
  await shots(page, "invited");
  expect(errors).toEqual([]);
});

test("league: the World Finals without you, and the world's history", async ({ page }) => {
  const c = career("away");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await league(page);
  const lan = page.locator('.career-worlds[data-lan="away"]');
  await expect(lan).toBeVisible();
  await expect(lan).toContainText("Played without you, a group day a league week.");
  await expect(lan.locator(".career-veto")).toHaveCount(0);
  await expect(lan.locator("table")).toHaveCount(2);
  const hist = page.locator("[data-world-history]");
  await expect(hist).toHaveAttribute("data-world-history", "2");
  await expect(hist.locator("li")).toHaveCount(2);
  await expect(hist.locator("li").first()).toContainText("world champions");
  await expect(hist.locator("li").first()).toContainText("Cups: Dial Tone Cup:");
  await shots(page, "away");
  expect(errors).toEqual([]);
});
