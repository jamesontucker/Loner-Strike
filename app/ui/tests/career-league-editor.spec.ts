// A league of your own (views/career/league/, career/custom.rs; mockup season-mockup/league-editor):
// the pick on New career with Custom world on, the editor page (tiers, clans, players, the map pool),
// the file in and out, and the League tab's editor between seasons. The answers are the Rust side's
// fixtures (tests/fixtures/career/league-*.json: `cargo test career_league_fixtures -- --ignored`);
// the check is faked as the server answers it. LS_SHOTS=<folder>: pictures at the project's width
// and on a phone.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { careerTab, newCareerStep, open, shot } from "./app-fakes";

/* eslint-disable @typescript-eslint/no-explicit-any */
const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth + 1);
const MAPS = ["de_dust2", "de_nuke", "de_train", "de_inferno", "cs_office", "de_cache", "aim_map"].map((name) => ({ name, cat: name.slice(0, 2), nav: name !== "de_cache", thumb: null, by: "", source: "stock" }));

async function phone(page: Page, name: string) {
  const w = page.viewportSize()!;
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(200);
  await shot(page, `${name}-phone`);
  expect(await noSideScroll(page)).toBe(true);
  await page.setViewportSize(w);
}

/** the server's check as custom.rs answers it, close enough for the page: the file back, or why not */
function check(body: any) {
  const lg = typeof body.league === "string" ? JSON.parse(body.league) : body.league;
  if (lg?.format !== "lsleague") return { ok: false, error: "That isn't a Loner-Strike league file." };
  if (lg.maps?.some((m: string) => /[\\/]|\.\./.test(m))) return { ok: false, error: `${lg.maps[0]} isn't a map name (just the name, like de_dust2: no folders).` };
  if (body.fill) for (const c of lg.clans) while (c.players.length < 5) c.players.push({ ...fixture("league-small").league.clans[0].players[c.players.length], name: `made${c.key}${c.players.length}` });
  return { league: lg, notes: [], options: fixture("league-template").options };
}

test("New career: a league of your own, edited, goes with the request", async ({ page }) => {
  const posts: [string, any][] = [];
  const { errors } = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: any) => {
      if (path === "/api/maps") return MAPS;
      if (!path.startsWith("/api/career")) return undefined;
      if (post) posts.push([path, body]);
      if (path === "/api/career") return fixture("rooms-list");
      if (path === "/api/career/world") return fixture("world");
      if (path === "/api/career/hall") return { careers: [] };
      if (path === "/api/career/league-template") return fixture("league-template");
      if (path === "/api/career/league-check") return check(body);
      return fixture("league-career");
    },
  });
  await page.getByRole("button", { name: "New career" }).click();
  // (careerux: Custom world and the league pick are in step 4, More options; the clans in step 1)
  await newCareerStep(page, "More options");
  await expect(page.locator("[data-league-pick]")).toHaveCount(0);
  await page.locator("[data-custom-toggle]").click();
  const pick = page.locator("[data-league-pick]");
  await expect(pick.getByRole("radio", { name: /^The CXL\b/ })).toHaveAttribute("aria-checked", "true");
  await pick.getByRole("radio", { name: /A league of your own/ }).click();
  await expect(pick).toContainText("4 tiers, ");
  // (K-23: taking over a clan of the league, you start in its tier: the list's first, an Invite clan)
  await expect(pick).toContainText("Your clan starts in Invite.");
  await shot(page, "league-pick");
  // the take-over list is the league's clans, tier names on them
  await newCareerStep(page, "Your clan");
  await expect(page.locator(".rooms-tlist")).toContainText("Rampage Gaming");
  await expect(page.locator(".rooms-tlist")).toContainText("· Open");
  await newCareerStep(page, "More options");
  // the editor
  await pick.locator("[data-league-edit]").click();
  const ed = page.locator("[data-league-editor]");
  await expect(page.getByRole("heading", { name: "Your league" })).toBeVisible();
  await expect(ed.locator(".lge-tier")).toHaveCount(4 + 1);
  await expect(ed.locator(".lge-tier").first()).toHaveAttribute("data-tier", "3");
  await page.locator("[data-league-name]").fill("Basement LAN League");
  await ed.locator('[data-tier="0"] header input').fill("Division 2");
  // maps: mine only (de_ and cs_), the one without a nav marked
  const pool = ed.locator("[data-map-pool]");
  await expect(pool.getByRole("button", { name: "aim_map" })).toHaveCount(0);
  await expect(pool.getByRole("button", { name: "de_cache" })).toHaveClass(/nonav/);
  await pool.getByRole("button", { name: "de_nuke" }).click();
  await pool.getByRole("button", { name: "cs_office" }).click();
  await expect(pool.getByRole("button", { name: "The era's maps" })).toHaveAttribute("aria-pressed", "false");
  // a new clan in the bottom tier, named, with a player of mine
  await ed.locator('[data-add-clan="0"]').click();
  const clan = ed.locator("[data-clan-editor]");
  await clan.locator("[data-clan-name]").fill("Old Crew");
  await expect(ed.locator('[data-tier="0"]')).toContainText("Old Crew");
  await clan.locator("[data-add-player]").click();
  const pl = clan.locator("[data-player-editor]");
  await pl.locator("[data-player-name]").fill("rAzOr");
  await pl.getByLabel("Real name").fill("Pete K.");
  await pl.getByRole("slider", { name: "Aim", exact: true }).fill("91");
  await pl.getByLabel("Talk").selectOption("chatty");
  await expect(clan.locator(".lge-tbl")).toContainText("rAzOr");
  await expect(clan.locator(".lge-tbl")).toContainText("Pete K.");
  // fewer than five: the server makes the rest
  await clan.getByRole("button", { name: "Make players up to five" }).click();
  await expect(clan.locator(".lge-tbl tbody tr")).toHaveCount(5);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "league-editor");
  await phone(page, "league-editor");
  await page.getByRole("button", { name: "Use this league" }).click();
  await expect(page.locator("[data-league-page]")).toHaveCount(0);
  await expect(pick).toContainText("Basement LAN League");
  await expect(page.locator("[data-league-badge]")).toHaveText("Basement LAN League");
  // build your own clan into it
  await newCareerStep(page, "Your clan");
  await page.getByRole("button", { name: /^Build your own/ }).click();
  await expect(page.locator(".rooms-bn-note")).toContainText("Your clan joins Division 2");
  await page.locator(".rooms-bn-name input").fill("Old Crew 2");
  await page.locator(".rooms-bn-tag input").fill("OC2");
  await page.locator(".rooms-ncr").getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/career/new")?.[1]).toMatchObject({ kind: "own", custom_world: true });
  const sent = posts.find(([p]) => p === "/api/career/new")![1];
  expect(sent.league.name).toBe("Basement LAN League");
  expect(sent.league.tiers[0].name).toBe("Division 2");
  expect(sent.league.maps).toEqual(["de_nuke", "cs_office"]);
  const mine = sent.league.clans.find((c: any) => c.name === "Old Crew");
  expect(sent.league.tiers[0].clans).toContain(mine.key);
  expect(mine.players[0]).toMatchObject({ name: "rAzOr", real: "Pete K.", traits: "talk=chatty" });
  expect(mine.players[0].stats.aim).toBe(91);
  expect(errors).toEqual([]);
});

test("New career: taking over a clan of your league, and a bad file refused with why", async ({ page }) => {
  const posts: [string, any][] = [];
  const { errors } = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: any) => {
      if (path === "/api/maps") return MAPS;
      if (!path.startsWith("/api/career")) return undefined;
      if (post) posts.push([path, body]);
      if (path === "/api/career") return fixture("rooms-list");
      if (path === "/api/career/world") return fixture("world");
      if (path === "/api/career/hall") return { careers: [] };
      if (path === "/api/career/league-template") return fixture("league-template");
      if (path === "/api/career/league-check") return check(body);
      return fixture("league-career");
    },
  });
  await page.getByRole("button", { name: "New career" }).click();
  await newCareerStep(page, "More options");
  await page.locator("[data-custom-toggle]").click();
  await page.locator("[data-league-own]").click();
  // a file with a path for a map: refused, the league stays as it was
  const bad = { format: "lsleague", version: 1, name: "Bad", maps: ["../../maps/de_x"], tiers: [], clans: [] };
  const chooser = page.waitForEvent("filechooser");
  await page.locator("[data-league-pick]").getByRole("button", { name: "Import .lsleague" }).click();
  await (await chooser).setFiles({ name: "bad.lsleague", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(bad)) });
  await expect(page.getByText("isn't a map name (just the name, like de_dust2: no folders).")).toBeVisible();
  await expect(page.locator("[data-league-pick]")).toContainText(fixture("league-template").league.name);
  // take over the strongest clan of the top tier
  const top = fixture("league-template").options.filter((o: any) => o.tier === 3).sort((a: any, b: any) => a.rank - b.rank)[0];
  await newCareerStep(page, "Your clan");
  await page.getByRole("button", { name: /^Take over a clan/ }).click();
  await page.locator(".rooms-tlist").getByRole("radio", { name: new RegExp(top.name) }).click();
  await expect(page.locator(".rooms-tdet h3")).toHaveText(top.name);
  await page.locator(".rooms-ncr").getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/career/new")?.[1]).toMatchObject({ kind: "takeover", clan: top.id, custom_world: true });
  expect(errors).toEqual([]);
});

test("League tab: a Custom world's league changed between seasons, and exported", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  const view = fixture("league-career");
  const file = fixture("league-file");
  const posts: [string, any][] = [];
  const { errors } = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: any) => {
      if (path === "/api/maps") return MAPS;
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return fixture("league-list");
      if (path === "/api/career/hall") return { careers: [] };
      if (path.endsWith("/league-file")) return post ? { ...view, notes: ["Your own clan is changed on the Team and Clan pages: the file's copy of it was left out."] } : file;
      if (path === "/api/career/league-check") return check(body);
      return view;
    },
  });
  await careerTab(page, "League");
  const box = page.locator("[data-own-league]");
  await expect(box).toContainText("Basement LAN League");
  await expect(box).toContainText("Division 2 · Division 1");
  // the division's name is the tier's in the header
  await expect(page.locator(".career").first()).toContainText(/in (Division 2|Division 1)/);
  // export: the career's league as a .lsleague file
  const download = page.waitForEvent("download");
  await box.getByRole("button", { name: "Export the league" }).click();
  expect((await download).suggestedFilename()).toBe("Basement_LAN_League.lsleague");
  // change it: your own clan is shown, not edited
  await box.locator("[data-league-change]").click();
  const ed = page.locator("[data-league-editor]");
  await expect(page.getByRole("heading", { name: "Change the league" })).toBeVisible();
  await expect(ed.locator(".lge-cl.you")).toHaveCount(1);
  await ed.locator(".lge-cl.you").click();
  await expect(ed.locator("[data-clan-editor]")).toContainText("Your own clan: change it on the Team and Clan pages.");
  await expect(ed.locator("[data-league-start]")).toHaveCount(0);
  // a rival renamed and set to a strength
  await ed.locator(".lge-cl", { hasText: "Lan Rats" }).click();
  await ed.locator("[data-clan-name]").fill("Lan Rats Reborn");
  await expect(ed.locator(".lge-cl", { hasText: "Lan Rats Reborn" })).toHaveCount(1);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "league-between");
  await phone(page, "league-between");
  await page.getByRole("button", { name: "Save the league" }).click();
  await expect.poll(() => posts.find(([p]) => p.endsWith("/league-file"))?.[1]?.league?.clans?.some((c: any) => c.name === "Lan Rats Reborn")).toBe(true);
  await expect(page.locator("[data-league-page]")).toHaveCount(0);
  await expect(page.getByText(/League saved\./)).toBeVisible();
  expect(errors).toEqual([]);
});
