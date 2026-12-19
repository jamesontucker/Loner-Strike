// Man or woman (sexpick-120): every place a person is made or edited, with every request faked
// (Vite only), pictured before and after the choice came in. LS_SHOTS=<folder> takes a picture of
// each place (the part of the page with the form); LS_SEXPICK=1 also checks the choice is there and
// what it sends (the branch; the base build has no choice in most of these places).
//   npx playwright test -c tests/sexpick.config.ts
import { expect, test, type Locator, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { MAPS, open, careerNav, newCareerStep } from "./app-fakes";
import { moreCareer, openMore } from "./more-fakes";

/* eslint-disable @typescript-eslint/no-explicit-any */
const here = dirname(fileURLToPath(import.meta.url));
const read = (dir: string, name: string) => JSON.parse(readFileSync(join(here, "fixtures", dir, `${name}.json`), "utf8"));
const after = !!process.env.LS_SEXPICK;
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

async function picture(page: Page, part: Locator, name: string) {
  if (!process.env.LS_SHOTS) return;
  await part.scrollIntoViewIfNeeded();
  await page.waitForTimeout(250);
  await part.screenshot({ path: `${process.env.LS_SHOTS}/${name}-${page.viewportSize()!.width}.png` });
}

/** Bot people's answers (people-status fixture with two named bots) and bot friends */
async function openPeople(page: Page, posts: [string, any][] = []) {
  const status = read("botchat", "people-status");
  status.people.fixed = [
    { name: "Cliffe", arch: "-", traits: [{ key: "style", value: "awper" }], aim: 85, reflexes: 75, aggression: null, teamwork: null, sex: "", other: [] },
    { name: "Anna", arch: "-", traits: [], aim: 60, reflexes: null, aggression: null, teamwork: null, sex: "man", other: [] },
  ];
  status.people.sexes = [{ name: "Moose", sex: "woman" }];
  const friends = read("botfriends", "list");
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    const post = r.request().method() === "POST";
    const body = post ? r.request().postDataJSON() : null;
    if (post) posts.push([path, body]);
    if (path === "/api/tools/people") return r.fulfill({ json: status });
    // (who each name is, as the app answers: the line beside a name)
    if (path === "/api/tools/people/check") return r.fulfill({ json: { problems: [], who: ((body?.names ?? []) as string[]).map((name) => ({ name, arch: "just_plays", archIndex: 0, traits: { skill: "average", style: "roamer", talk: "quiet", region: "us" } })) } });
    if (path === "/api/tools/people/hobby-words") return r.fulfill({ json: read("botchat", "hobby-words-en") });
    if (path.startsWith("/api/botfriends")) {
      if (path.endsWith("/update") && body?.gender !== undefined) friends.friends.find((f: any) => f.id === body.id).card.gender = body.gender;
      return r.fulfill({ json: { ...friends, invited: friends.friends.filter((f: any) => f.invited).length } });
    }
    return r.fulfill({ json: {} });
  });
  await page.goto("/tools-dev.html?open=people");
  return errors;
}

test("Bot people: Named bots, a bot's form", async ({ page }) => {
  const posts: [string, any][] = [];
  const errors = await openPeople(page, posts);
  await page.getByRole("button", { name: "Named bots", exact: true }).click();
  const list = page.locator(".pp-named-list");
  await list.getByRole("button", { name: "Edit" }).first().click();
  const form = page.locator(".pp-named-form");
  await expect(form).toBeVisible();
  if (after) {
    await expect(list).toContainText("Anna");
    await expect(list.locator("li").nth(1)).toContainText("· Man");
    const pick = form.getByRole("combobox", { name: "Man or woman", exact: true });
    await expect(pick).toHaveValue("");
    await pick.selectOption({ label: "Woman" });
    await expect(list.locator("li").first()).toContainText("· Woman");
    await expect(form).toContainText("Voice, chat and AI Conversation follow it.");
  }
  expect(await noSideScroll(page)).toBe(true);
  await picture(page, page.locator(".pp-named > .panel").last(), "people-named");
  if (after) {
    await page.getByRole("button", { name: "Save", exact: true }).click();
    await expect.poll(() => posts.find(([p]) => p.endsWith("/people/save"))?.[1].people.fixed[0].sex).toBe("woman");
  }
  expect(errors).toEqual([]);
});

test("Bot people: Names, each with Man or woman", async ({ page }) => {
  const posts: [string, any][] = [];
  const errors = await openPeople(page, posts);
  await page.getByRole("button", { name: "Regulars' names", exact: true }).click();
  const panel = page.locator(".pp-names-grid > .panel").first();
  await expect(panel.locator(".pp-name-row").first()).toBeVisible();
  if (after) {
    await expect(panel).toContainText("Man or woman: Automatic goes by the name and the Men and women slider");
    await expect(panel.getByRole("combobox", { name: "Man or woman for Moose", exact: true })).toHaveValue("f");
    await panel.getByRole("combobox", { name: "Man or woman for Crackle", exact: true }).selectOption({ label: "Man" });
    await page.getByRole("button", { name: "Save", exact: true }).click();
    await expect.poll(() => posts.find(([p]) => p.endsWith("/people/save"))?.[1].people.sexes).toEqual([{ name: "Moose", sex: "woman" }, { name: "Crackle", sex: "man" }]);
  }
  expect(await noSideScroll(page)).toBe(true);
  await page.evaluate(() => document.querySelector(".pp-names")?.scrollTo(0, 0));
  // (each row on one line: the name, its Man or woman and Rename / Remove side by side)
  const oneLine = () => panel.locator(".pp-name-row").first().evaluate((row) => {
    const top = (sel: string) => Math.round(row.querySelector(sel)!.getBoundingClientRect().top);
    return Math.abs(top(".pp-name-text") - top(".pp-name-actions")) < 12 && Math.abs(top(".pp-sex") - top(".pp-name-actions")) < 12;
  });
  if (after) expect(await oneLine()).toBe(true);
  await picture(page, panel, "people-names");
  if (page.viewportSize()!.width === 1440) {
    await page.setViewportSize({ width: 820, height: 900 });
    await page.waitForTimeout(200);
    if (after) expect(await oneLine()).toBe(true);
    expect(await noSideScroll(page)).toBe(true);
    await picture(page, panel, "people-names");
  }
  expect(errors).toEqual([]);
});

test("Bot friends: a friend's card and Make a friend", async ({ page }) => {
  const posts: [string, any][] = [];
  const errors = await openPeople(page, posts);
  await page.getByRole("button", { name: "Bot friends", exact: true }).click();
  const card = page.locator(".bf-card").first();
  await expect(card).toBeVisible();
  if (after) {
    await card.getByRole("combobox", { name: "Man or woman", exact: true }).selectOption({ label: "Woman" });
    await expect.poll(() => posts.find(([p, b]) => p.endsWith("/update") && b.gender !== undefined)?.[1].gender).toBe("f");
  }
  await picture(page, card, "friends-card");
  await page.getByRole("button", { name: "Make a friend" }).click();
  const make = page.getByRole("region", { name: "Make a friend" });
  await expect(make).toBeVisible();
  await make.getByRole("textbox", { name: "Name", exact: true }).fill("Mirror");
  if (after) await make.getByRole("combobox", { name: "Man or woman", exact: true }).selectOption({ label: "Woman" });
  expect(await noSideScroll(page)).toBe(true);
  await picture(page, make, "friends-make");
  if (after) {
    await make.getByRole("button", { name: "Add friend" }).click();
    await expect.poll(() => posts.find(([p]) => p.endsWith("/add"))?.[1].card.gender).toBe("f");
  }
  expect(errors).toEqual([]);
});

test("Career: Tryouts, Make a player", async ({ page }) => {
  const posts: [string, any][] = [];
  const view = read("career", "own-tryouts");
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  const { errors } = await open(page, {
    section: "career",
    handle: (path, post, body) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post) posts.push([path, body]);
      if (path === "/api/career") return read("career", "list");
      if (path.endsWith("/import")) return { ...view, done: { candidates: 1 } };
      return view;
    },
  });
  await careerNav(page, "Tryouts").click();
  const make = page.locator(".career-make");
  await make.getByLabel("Name").fill("Sw3de");
  if (after) {
    await make.getByRole("combobox", { name: "Man or woman", exact: true }).selectOption({ label: "Woman" });
    await expect(make.getByRole("button", { name: "Bring her to tryouts" })).toBeVisible();
    await expect(make).toContainText("Automatic goes by the career's mix of men and women.");
  }
  expect(await noSideScroll(page)).toBe(true);
  await picture(page, make, "career-tryouts-make");
  if (after) {
    await make.getByRole("button", { name: "Bring her to tryouts" }).click();
    await expect.poll(() => JSON.parse(posts.find(([p]) => p.endsWith("/import"))?.[1].text ?? "{}").gender).toBe("f");
  }
  expect(errors).toEqual([]);
});

test("Career: More > Make a player", async ({ page }) => {
  const c = moreCareer("more-full", (v) => {
    if (!Array.isArray(v.career.events)) v.career.events = [];
  });
  const { errors } = await openMore(page, c, "m-make");
  await page.locator('[data-make="name"]').fill("Doorstop");
  if (after) await page.getByRole("combobox", { name: "Man or woman", exact: true }).selectOption({ label: "Man" });
  expect(await noSideScroll(page)).toBe(true);
  await picture(page, page.locator(".mp-box").first(), "career-more-make");
  expect(errors).toEqual([]);
});

test("Career co-op: a friend makes their player", async ({ page }) => {
  const INVITE = "LSC1.eyJhIjpbIjIwMy4wLjExMy40MCJdLCJwIjoyNzAzMCwiZiI6ImFhYWEiLCJjIjoiYmJiYiIsIm4iOiJCYXNlbWVudCBIZXJvZXMiLCJnIjoiY3N0cmlrZSIsImgiOiJHaXptbyJ9";
  const state = { joined: [] as any[] };
  const fixture = (n: string) => read("career", n);
  const view = () => ({
    career: { id: "c-1", clan: "Basement Heroes", tag: "bH", game: "cstrike", year: 2004, season: "spring", week: 6, consequences: "standard", pace: "own" },
    host: "Gizmo",
    me: { id: "m1", name: "Kev", officer: false, made: false, steam: true, player: null, talked: [] },
    roster: [{ id: "leek", name: "Leek", game_name: "[bH]Leek", pos: "support", gun: "m4a1", age: 22, region: "us", bench: false, human: false, form: "steady", mark: "" }],
    people: 1,
    next: { id: "w6", kind: "match", vs: "Night Shift", map: "de_dust2", at: null, state: "next", how: "", in_five: false },
    table: { name: "Dial Tone League", division: "open", rows: [] },
    results: [], clan: [], ready: null, server: null,
    budget: { cap: 260, min: 20, max: 95, positions: ["entry", "awp", "support", "lurk", "anchor"], guns: ["ak47", "m4a1", "awp"], full: false },
    avail: null, votes: [], suggestions: [], offnights: { left: 2 }, version: "2.0.0", scrapbook: [],
  });
  const joined = { id: "cj-1", clan: "Basement Heroes", tag: "bH", game: "cstrike", host: "Gizmo", added: "2026-12-10", cache: null };
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "0"));
  const { errors } = await open(page, {
    section: "career",
    handle: (path, post, body: any) => {
      if (path === "/api/career") return fixture("rooms-list");
      if (path === "/api/career/hall") return { hall: [], coop: [] };
      if (path === "/api/career/world") return fixture("world");
      if (path.startsWith("/api/career/")) return fixture("fresh");
      if (!path.startsWith("/api/coop")) return undefined;
      if (path === "/api/coop/joined") return { joined: state.joined, hall: [] };
      if (path === "/api/coop/joined/accept") {
        if (body?.peek) return { clan: "Basement Heroes", host: "Gizmo", game: "cstrike" };
        state.joined = [joined];
        return { ok: true, joined };
      }
      if (path === "/api/coop/joined/cj-1") return { online: true, joined, view: view() };
      return { ok: true };
    },
  });
  await page.locator("button[data-coop-joined]").click();
  const box = page.locator("section[data-coop-joined]");
  await box.getByLabel(/paste their invite/).fill(INVITE);
  await box.getByRole("button", { name: "Join the clan" }).click();
  const make = page.locator("[data-coop-make]");
  await expect(make).toBeVisible();
  await make.getByLabel("Name").fill("Kev");
  if (after) await make.getByRole("combobox", { name: "Man or woman", exact: true }).selectOption({ label: "Woman" });
  expect(await noSideScroll(page)).toBe(true);
  await picture(page, make, "coop-make");
  expect(errors).toEqual([]);
});

test("Career: the custom league editor's player", async ({ page }) => {
  const fixture = (n: string) => read("career", n);
  const { errors } = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: any) => {
      if (path === "/api/maps") return MAPS;
      if (!path.startsWith("/api/career")) return undefined;
      if (path === "/api/career") return fixture("rooms-list");
      if (path === "/api/career/world") return fixture("world");
      if (path === "/api/career/hall") return { careers: [] };
      if (path === "/api/career/league-template") return fixture("league-template");
      if (path === "/api/career/league-check") {
        const lg = typeof body.league === "string" ? JSON.parse(body.league) : body.league;
        return { league: lg, notes: [], options: fixture("league-template").options };
      }
      return fixture("league-career");
    },
  });
  await page.getByRole("button", { name: "New career" }).click();
  await newCareerStep(page, "More options");
  await page.locator("[data-custom-toggle]").click();
  const pick = page.locator("[data-league-pick]");
  await pick.getByRole("radio", { name: /A league of your own/ }).click();
  await pick.locator("[data-league-edit]").click();
  const ed = page.locator("[data-league-editor]");
  await ed.locator('[data-add-clan="0"]').click();
  const clan = ed.locator("[data-clan-editor]");
  await clan.locator("[data-clan-name]").fill("Old Crew");
  await clan.locator("[data-add-player]").click();
  const pl = clan.locator("[data-player-editor]");
  await pl.locator("[data-player-name]").fill("rAzOr");
  if (after) await pl.getByRole("combobox", { name: "Man or woman", exact: true }).selectOption({ label: "Woman" });
  expect(await noSideScroll(page)).toBe(true);
  await picture(page, pl, "league-player");
  expect(errors).toEqual([]);
});
