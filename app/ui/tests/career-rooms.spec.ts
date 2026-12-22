// The rooms agent's Career screens (mockup v5): the Careers start page (01, 02), New career
// (03, 04), the clan fund dialog (05), the Locker room (16) and Settings (22). Every request is
// faked; the start page is tested without ls.career.inside (career.spec.ts sets it).
// LS_SHOTS=<folder>: also takes a picture of each state, at the project's width and on a phone.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerTab, careerMenuItem , careerNav } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `rooms-${name}`);
const tab = (page: Page, name: string) => careerNav(page, name);
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
/** the same state on a phone (390 x 844), then back */
/** (inside a career, `mine`: only this screen's part; the shell's top bar is the coordinator's) */
const fits = (page: Page, sel: string) => page.locator(sel).first().evaluate((e) => e.getBoundingClientRect().right <= window.innerWidth + 1 && e.scrollWidth <= e.clientWidth + 1);
async function phone(page: Page, name: string, before?: () => Promise<void>, mine?: string) {
  const w = page.viewportSize()!;
  await page.setViewportSize({ width: 390, height: 844 });
  await before?.();
  await shot(page, name);
  expect(mine ? await fits(page, mine) : await noSideScroll(page)).toBe(true);
  await page.setViewportSize(w);
}

function career(start: string, list = "rooms-list") {
  let now = start;
  const views: Record<string, unknown> = {};
  const view = (n: string) => (views[n] ??= fixture(n));
  const posts: [string, unknown][] = [];
  return {
    posts,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      // (crest pictures are written as a career opens: crestFiles.ts, career-clan.spec.ts tests them)
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return now === "none" ? { careers: [] } : fixture(list);
      if (path === "/api/career/world") return fixture("world");
      if (path === "/api/career/hall") return fixture("hall");
      if (path === "/api/career/new") return (now = (body as { kind?: string })?.kind === "own" ? "own-new" : (body as { kind?: string })?.kind === "takeover" ? "takeover" : "fresh"), view(now);
      if (path.endsWith("/consequences")) {
        const v = structuredClone(view(now)) as { consequences: { level: string } };
        v.consequences.level = (body as { level: string }).level;
        return (views[now] = v);
      }
      if (path.endsWith("/recordings")) {
        const v = structuredClone(view(now)) as { recordings: { keep: number; cap_mb: number } };
        Object.assign(v.recordings, body);
        return (views[now] = v);
      }
      if (path.endsWith("/money")) {
        const v = structuredClone(view(now)) as { money: { keep: Record<string, boolean> } };
        const b = body as { what: string; on: boolean };
        v.money.keep[b.what] = b.on;
        return (views[now] = v);
      }
      if (path.endsWith("/delete")) return { ok: true };
      if (path.endsWith("/export")) return { format: "lscareer" };
      return view(now);
    },
  };
}

test("the start page: Continue, the other careers with their More menus, the graveyard", async ({ page }) => {
  const c = career("fresh");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  const hero = page.locator(".rooms-hero");
  await expect(page.getByRole("heading", { name: "Career", level: 1 })).toBeVisible();
  await expect(hero.getByRole("heading", { name: "Ascension" })).toBeVisible();
  await expect(hero).toContainText("CS 1.6, CXL Open (USA), Open league. Spring 2004, week 5.");
  await expect(hero.locator(".rooms-bdg")).toHaveText(["Standard", "Own pace"]);
  await expect(hero.locator(".rooms-upn")).toContainText("Up next");
  await expect(hero.locator(".rooms-upn")).toContainText("scrim vs Hiisi");
  await expect(hero.locator(".rooms-upn")).toContainText("league match vs Rampage Gaming");
  await expect(hero.locator(".rooms-cnt")).toHaveText("2");
  await expect(hero.locator(".rooms-cnt")).toHaveAttribute("title", "waiting for your answer");
  await expect(hero.locator(".rooms-mini")).toContainText("3 won, 1 lost, 2nd");
  await expect(hero.locator(".rooms-mini")).toContainText("Captain, Anchor. Mara calls.");
  await expect(hero.locator(".rooms-mini")).toContainText("1.8 GB");
  // the glossary: Open explains itself
  await hero.getByRole("button", { name: "Open", exact: true }).click();
  await expect(page.getByRole("tooltip")).toContainText("Open is the bottom league");
  const rows = page.locator(".rooms-car");
  await expect(rows).toHaveCount(3);
  await expect(rows.nth(0)).toContainText("Rampage Gaming");
  await expect(rows.nth(0).locator(".rooms-bdg")).toHaveText(["Hardcore", "Real time", "The ultimate run"]);
  await expect(rows.nth(0)).toContainText("Took over an existing clan");
  await expect(rows.nth(0).locator(".rooms-warn")).toContainText("clamp, kevin");
  await expect(rows.nth(0)).toContainText("Coach. clamp calls.");
  await expect(rows.nth(2).locator(".rooms-bdg.gone")).toHaveText("Was Hardcore");
  // the graveyard: the hall's entries, a memorial with the five
  const yard = page.locator(".rooms-grave");
  await expect(yard.locator(".rooms-stone")).toHaveCount(2);
  await expect(yard.locator(".rooms-memo")).toContainText("In memory of");
  await expect(yard.locator(".rooms-memo")).toContainText("The five");
  await yard.locator(".rooms-stone").nth(1).click();
  await expect(yard.locator(".rooms-memo")).toContainText("The legacy of");
  await yard.locator(".rooms-stone").nth(0).click();
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "careers");
  await phone(page, "careers");
  // Continue: inside, the week
  await hero.getByRole("button", { name: "Continue" }).click();
  await expect(careerMenuItem(page, "Home")).toHaveAttribute("data-open", "true");
  // and back with All careers
  await page.locator(".career-menu-all").click();
  await expect(page.locator(".rooms-hero")).toBeVisible();
  expect(errors).toEqual([]);
});

test("Up next names a cup night in words, never a raw key (R-012)", async ({ page }) => {
  const c = career("fresh");
  const handle = (path: string, post: boolean, body: unknown) => {
    if (path !== "/api/career") return c.handle(path, post, body);
    const l = fixture("rooms-list") as { careers: { card: { next: unknown[] } }[] };
    l.careers[0].card.next = [{ kind: "cup", vs: "Hiisi", map: "de_parkade", at: null }, { kind: "match", vs: "Rampage Gaming", map: "de_parkade", at: null }];
    return l;
  };
  await open(page, { section: "career", handle });
  const upn = page.locator(".rooms-hero .rooms-upn");
  await expect(upn).toContainText("cup match vs Hiisi");
  await expect(upn).not.toContainText("career:");
});

/** two careers to switch between: Ascension (no night played) and Rampage Gaming (two) */
function twoCareers() {
  const c = career("fresh");
  const ns = () => {
    const v = fixture("after-match") as { career: { id: string; clan: { name: string; tag: string } } };
    v.career.id = "c-20430-2";
    v.career.clan.name = "Rampage Gaming";
    v.career.clan.tag = "rmp";
    return v;
  };
  return (path: string, post: boolean, body: unknown) => (path === "/api/career/c-20430-2" ? ns() : c.handle(path, post, body));
}

test("switching careers opens the page asked for, never the other career's Result (R-042)", async ({ page }) => {
  const { errors } = await open(page, { section: "career", handle: twoCareers() });
  await page.locator(".rooms-hero").getByRole("button", { name: "Continue" }).click();
  await expect(careerMenuItem(page, "Home")).toHaveAttribute("data-open", "true");
  await page.locator(".career-menu-all").click();
  await page.locator(".rooms-car").filter({ hasText: "Rampage Gaming" }).getByRole("button", { name: "Open", exact: true }).click();
  await expect(page.locator(".career-menu-who")).toContainText("Rampage Gaming");
  await expect(careerMenuItem(page, "Home")).toHaveAttribute("data-open", "true");
  expect(errors).toEqual([]);
});

test("the way back to the careers list: the trail's Careers, All careers, the Career item; the clan's name is its Home", async ({ page }) => {
  const { errors } = await open(page, { section: "career", handle: twoCareers() });
  const list = page.locator(".rooms-hero");
  const continueIn = async () => {
    await list.getByRole("button", { name: "Continue" }).click();
    await expect(careerMenuItem(page, "Home")).toHaveAttribute("data-open", "true");
  };
  // the trail starts at the list
  await continueIn();
  await careerMenuItem(page, "Team").click();
  await expect(page.locator(".career-crumb")).toHaveText(/^Careers\s*›\s*Ascension\s*›\s*Team/);
  await page.locator(".career-crumb").getByRole("button", { name: "Careers" }).click();
  await expect(list).toBeVisible();
  // All careers: a row of its own, at the menu's text size
  await continueIn();
  const all = page.locator(".career-menu").getByRole("button", { name: "All careers" });
  const size = (l: typeof all) => l.evaluate((e) => parseFloat(getComputedStyle(e).fontSize));
  expect(await size(all)).toBe(await size(careerMenuItem(page, "Team")));
  await all.click();
  await expect(list).toBeVisible();
  // the sidebar's Career, from inside a career: the list (from elsewhere it opens the career again)
  await continueIn();
  await page.locator('[data-hub="career"] > .hub-head').click();
  await expect(list).toBeVisible();
  await continueIn();
  await careerMenuItem(page, "Team").click();
  await page.locator('[data-hub="play"] > .hub-head').click();
  await page.locator('[data-hub="career"] > .hub-head').click();
  await expect(page.locator(".career-crumb")).toContainText("Team");
  // the clan's name and tag: its Home
  await page.locator(".career-menu-who").click();
  await expect(page.locator(".career-crumb")).toHaveText(/^Careers\s*›\s*Ascension\s*›\s*Home$/);
  // a phone: the Career tab does the same, and the trail is there
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(page.locator(".career-crumb").getByRole("button", { name: "Careers" })).toBeVisible();
  await page.locator(".tabbar").getByRole("button", { name: "Career" }).click();
  await expect(list).toBeVisible();
  expect(errors).toEqual([]);
});

test("a slow reply for the career left behind never shows over the one opened (R-043)", async ({ page }) => {
  await open(page, { section: "career", handle: twoCareers(), slow: { "/api/career/c-20430-1": 2500 } });
  await page.locator(".rooms-car").filter({ hasText: "Rampage Gaming" }).getByRole("button", { name: "Open", exact: true }).click();
  await expect(page.locator(".career-menu-who")).toContainText("Rampage Gaming");
  // (past the left career's reply: still the one opened)
  await page.waitForTimeout(3000);
  await expect(page.locator(".career-menu-who")).toContainText("Rampage Gaming");
});

test("More menus: what the old career menu did, for each career", async ({ page }) => {
  const c = career("fresh");
  await open(page, { section: "career", handle: c.handle });
  // a Hardcore career: easing it, the transfer instead of an export
  const ns = page.locator(".rooms-car").filter({ hasText: "Rampage Gaming" });
  await ns.getByRole("button", { name: "More for Rampage Gaming" }).click();
  await expect(page.getByRole("menuitem", { name: "Export the whole career (.lscareer)" })).toHaveCount(0);
  await expect(page.getByRole("menuitem", { name: "Move to another computer…" })).toBeVisible();
  // (consequences and pace are in the career's own Settings: More has "Settings…", not copies of them)
  await expect(page.getByRole("menuitem", { name: "Switch to your own pace" })).toHaveCount(0);
  await expect(page.getByRole("menuitem", { name: "Make it Standard" })).toHaveCount(0);
  await expect(page.getByRole("menuitem", { name: "Settings…" })).toBeVisible();
  await expect(page.getByRole("menuitem", { name: "Copy world code (c-20430-2)" })).toBeVisible();
  await shot(page, "more");
  await page.keyboard.press("Escape");
  // the current career's: export and delete
  await page.locator(".rooms-hero").getByRole("button", { name: "More for Ascension" }).click();
  await expect(page.getByRole("menuitem", { name: "Export the whole career (.lscareer)" })).toBeVisible();
  await expect(page.getByRole("menuitem", { name: "Save the roster only (.lsroster)" })).toBeVisible();
  await page.getByRole("menuitem", { name: "Delete this career" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete it" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0][0]).toBe("/api/career/c-20430-1/delete");
});

test("the first time: the hero, Quick start with the recommended settings", async ({ page }) => {
  const c = career("none");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  const first = page.locator(".rooms-first");
  await expect(first.getByRole("heading", { name: "Run a Counter-Strike clan" })).toBeVisible();
  // (careerux: a first-timer gets no "No careers yet" box)
  await expect(page.locator(".rooms-empty")).toHaveCount(0);
  // (F-23: words the first page uses)
  await first.getByRole("button", { name: "scrim" }).first().click();
  await expect(page.getByRole("tooltip")).toContainText("practice against another clan");
  await page.keyboard.press("Escape");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "first");
  await phone(page, "first");
  // New career opens on Quick start: every choice in plain words, each with Change
  await first.getByRole("button", { name: "Start your first career" }).click();
  const quick = page.locator("[data-quick-start]");
  await expect(quick).toContainText("Ascension");
  await expect(quick.locator('[data-quick="world"]')).toContainText("Lively");
  await expect(quick.locator('[data-quick="you"]')).toContainText("Captain, Anchor");
  await expect(quick.locator('[data-quick="results"]')).toContainText("Standard");
  // (U-066: the same name as the setting on How it plays)
  await expect(quick.locator('[data-quick="results"] .rooms-lab')).toHaveText("Consequences");
  await expect(quick.getByRole("button", { name: "Change" })).toHaveCount(7);
  await shot(page, "quick-start");
  await phone(page, "quick-start");
  await quick.getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/new", { consequences: "standard", pace: "own", women: 10, rivals: "normal", role: "player", pos: "anchor", caller: "bot" }]);
  await expect(careerMenuItem(page, "Home")).toHaveAttribute("data-open", "true");
  expect(errors).toEqual([]);
});

test("New career: six choices, take over a clan, the summary starts it", async ({ page }) => {
  const c = career("none");
  await open(page, { section: "career", handle: c.handle });
  await page.getByRole("button", { name: "Start your first career" }).click();
  await expect(page.getByRole("heading", { name: "New career", level: 1 })).toBeVisible();
  // Set it up yourself: 4 steps, the summary beside them; How it plays has Rival skill
  await page.getByRole("button", { name: "Set it up yourself" }).click();
  const steps = page.getByRole("navigation", { name: "New career steps" });
  const sum = page.locator(".rooms-ncr");
  await expect(sum).toContainText("Ascension");
  // (K-42: the rivals' real range, from the takeover list's strengths)
  await expect(sum).toContainText("Normal, 52–68 rising");
  await steps.getByRole("button", { name: "3. How it plays" }).click();
  // (U-066: a step of several sections numbers none of them: no row of "3"s)
  await expect(page.locator(".rooms-ncs h2", { hasText: "Consequences" })).toBeVisible();
  await expect(page.locator(".rooms-ncs h2 .rooms-pin")).toHaveCount(0);
  await shot(page, "new-how-it-plays");
  // Rival skill moves the range
  await page.getByRole("radiogroup", { name: "Rival skill" }).getByRole("radio", { name: /^Steep/ }).click();
  await expect(sum).toContainText("Steep, 54–70 rising");
  await expect(page.locator(".rooms-rc svg")).toHaveAttribute("aria-label", /Invite, 2007/);
  await page.getByRole("radiogroup", { name: "Rival skill" }).getByRole("radio", { name: /^Normal/ }).click();
  // positions as cards, who calls (step 2: You)
  await steps.getByRole("button", { name: "2. You" }).click();
  await page.getByRole("radiogroup", { name: "Starting position" }).getByRole("radio", { name: /^AWPer/ }).click();
  await expect(sum).toContainText("Captain, AWPer");
  await expect(sum).toContainText("A bot teammate");
  // the clans: the story clan first, then the league's (step 1: Your clan)
  await steps.getByRole("button", { name: "1. Your clan" }).click();
  const list = page.getByRole("radiogroup", { name: "Take over a clan" });
  await expect(list.getByRole("radio")).toHaveCount(8);
  await list.getByRole("radio", { name: /Rampage Gaming/ }).click();
  await expect(page.locator(".rooms-tdet")).toContainText("Middle of the table.");
  await expect(sum).toContainText("Rampage Gaming");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "new");
  await phone(page, "new", async () => {
    await expect(page.locator(".rooms-stick").getByRole("button", { name: "Start career" })).toBeVisible();
  });
  await sum.getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/new", { kind: "takeover", clan: "ns", consequences: "standard", pace: "own", women: 10, rivals: "normal", role: "player", pos: "awp", caller: "bot" }]);
});

test("New career: build your own, Real time's nights, Hardcore", async ({ page }) => {
  const c = career("fresh");
  await open(page, { section: "career", handle: c.handle });
  await page.getByRole("button", { name: "New career" }).click();
  await page.getByRole("button", { name: "Set it up yourself" }).click();
  const steps = page.getByRole("navigation", { name: "New career steps" });
  await steps.getByRole("button", { name: "3. How it plays" }).click();
  await page.getByRole("radiogroup", { name: "Consequences" }).getByRole("radio", { name: /^Hardcore/ }).click();
  await expect(page.getByText("Hardcore can't be turned on later.")).toBeVisible();
  await page.getByRole("radiogroup", { name: "Pace" }).getByRole("radio", { name: /^Real time/ }).click();
  const nights = page.getByRole("group", { name: "Match nights" });
  await nights.getByRole("button", { name: "Friday" }).click();
  await page.getByRole("group", { name: "Match time" }).getByRole("button", { name: /9:00/ }).click();
  await expect(page.locator(".rooms-ncr .rooms-bdg.ultimate")).toHaveText("The ultimate run");
  await steps.getByRole("button", { name: "1. Your clan" }).click();
  await page.getByRole("group", { name: "Your clan" }).getByRole("button", { name: /Build your own/ }).click();
  const sum = page.locator(".rooms-ncr");
  await expect(sum.getByRole("button", { name: "Start career" })).toBeDisabled();
  await expect(sum).toContainText("Your clan");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "new-build");
  await phone(page, "new-build");
  const form = page.locator(".career-own");
  await form.getByLabel("Clan name").fill("Midnight Mice");
  await form.getByLabel("Tag", { exact: true }).fill("MM");
  await expect(sum).toContainText("Midnight Mice");
  await sum.getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0][1]).toMatchObject({ kind: "own", name: "Midnight Mice", tag: "MM", consequences: "hardcore", pace: "realtime", nights: [0, 3, 5], minute: 1260 });
});

test("the clan fund: the ledger, what it pays for, keeping Vent", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  const c = career("role");
  await open(page, { section: "career", handle: c.handle });
  // (careerux: the fund is a page, opened from the menu's fund line)
  await page.locator(".career-menu-fund").click();
  const fund = page.locator(".career");
  await expect(fund.getByRole("heading", { name: "Clan fund: $43" })).toBeVisible();
  const led = fund.locator(".rooms-led");
  await expect(led.locator("tr")).toHaveCount(5);
  await expect(led.locator("tr").first()).toContainText("In");
  await expect(led.locator("tr").first()).toContainText("+$8");
  // (the fund moves by itself, +$2 to +$5 a week, its own line: money.rs drift, C-024)
  await expect(led.locator("tr").nth(3)).toContainText("Spare change and small donations");
  await expect(led.locator("tr").nth(3)).toContainText("+$5");
  await expect(led.locator("tr.tot")).toContainText("$43");
  await expect(fund).toContainText("At this rate it grows every week.");
  await expect(fund.locator(".rooms-dots")).toContainText("Your server ($8 a week)");
  await shot(page, "fund");
  await phone(page, "fund", undefined, ".rooms-fund");
  await fund.getByRole("checkbox", { name: /Vent/ }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/money", { what: "vent", on: false }]);
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "fund");
});

test("the Locker room: IRC modes, nick colors, the person with an away message and memories", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  const c = career("role");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await tab(page, "Locker room").click();
  // the waiting mark explains itself
  await expect(page.locator(".career-irc-bang").first()).toHaveAttribute("title", "waiting for your answer");
  // @ for the caller, + for the bench
  const nicks = page.locator(".career-irc-nick");
  await expect(nicks.filter({ hasText: "@Mara" })).toHaveCount(1);
  await expect(nicks.filter({ hasText: "+Ethan007" })).toHaveCount(1);
  // each person's color, the same every time
  const leek = page.locator(".career-irc-log .career-irc-who", { hasText: "<Vex>" }).first();
  const color = await leek.evaluate((e) => getComputedStyle(e).color);
  expect(await page.locator(".career-irc-log .career-irc-who", { hasText: "<Vex>" }).last().evaluate((e) => getComputedStyle(e).color)).toBe(color);
  expect(color).not.toBe(await page.locator(".career-irc-log .career-irc-who", { hasText: "<Jace>" }).first().evaluate((e) => getComputedStyle(e).color));
  // the topic
  await page.locator(".career-irc-chans").getByRole("button", { name: /^#ascension/ }).click();
  await expect(page.locator(".career-irc-topic span")).toContainText("BE ON TIME");
  // (this week's clans from the save, never written-in ones: winfix r65 saw "vs sauna rush ... vs night shift")
  await expect(page.locator(".career-irc-topic span")).toContainText("scrim this week vs hiisi. match sunday vs rampage gaming. BE ON TIME (sable)");
  await expect(page.locator(".career-irc-log")).toContainText("Sable has joined");
  await expect(page.locator(".career-irc-log")).toContainText("do we have a plan for rampage gaming");
  await expect(page.locator(".career-irc-log")).not.toContainText("{{");
  // the person: picture, mood, away message, the memory timeline
  await nicks.filter({ hasText: "Jace" }).click();
  const who = page.locator(".career-person");
  await expect(who.locator(".career-portrait")).toBeVisible();
  await expect(who.locator(".rooms-awy")).toContainText("roommate needs the phone");
  await expect(who.locator("h4")).toContainText("remembers");
  expect(await fits(page, ".career-irc")).toBe(true);
  await shot(page, "locker");
  await phone(page, "locker", undefined, ".career-irc");
  await nicks.filter({ hasText: "Mara" }).click();
  await expect(who.locator(".rooms-awy")).toContainText("not now");
  expect(errors).toEqual([]);
});

test("Settings: this career's recordings, every career's size, its own settings", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  const c = career("hardcore-warn");
  await open(page, { section: "career", handle: c.handle });
  await careerTab(page, "Career settings");
  await expect(page.getByRole("heading", { name: "Career settings", level: 1 })).toBeVisible();
  const store = page.locator(".rooms-storage");
  await expect(store.getByRole("radio", { name: /The last 10 matches/ })).toHaveAttribute("aria-checked", "true");
  await store.getByRole("button", { name: "More" }).click();
  await expect(store.getByRole("radio", { name: /The last 15 matches/ })).toBeVisible();
  const sizes = page.locator(".rooms-sizes tbody tr");
  await expect(sizes).toHaveCount(5);
  await expect(page.locator(".rooms-sizes")).toContainText("Rampage Gaming");
  await expect(page.locator(".rooms-this")).toContainText("Hardcore");
  expect(await fits(page, ".rooms-settings")).toBe(true);
  await shot(page, "settings");
  await phone(page, "settings", undefined, ".rooms-settings");
  await store.getByRole("button", { name: "Save" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/recordings", { keep: 15, cap_mb: 500 }]);
  await page.locator(".rooms-this").getByRole("button", { name: "Make it Standard" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Make it Standard" }).click();
  await expect.poll(() => c.posts.length).toBe(2);
  expect(c.posts[1]).toEqual(["/api/career/c-20430-1/consequences", { level: "standard" }]);
  // (careerux: no Overlay page in Career; the overlay's settings are the app's, in Settings › Overlay)
});
