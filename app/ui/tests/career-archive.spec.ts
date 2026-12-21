// Past seasons beside the career (soak S-02/S-03, archive.rs): the Career's replies carry this
// season's Locker room only, and the logs read the seasons before when asked, newest first, with
// a line where each season starts; a private message from back then shows as its channel once read.
// Every request is faked (bots.config.ts). LS_SHOTS=<folder>: also takes pictures.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { careerTab, open } from "./app-fakes";
import { moreCareer, openMore } from "./more-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = async (page: Page, name: string) => {
  if (process.env.LS_SHOTS) await page.screenshot({ path: `${process.env.LS_SHOTS}/archive-${name}.png` });
};

type Msg = { n: number; chan: string; who: string; key: string; args: Record<string, unknown>; night: string };

/** after-match a season later (summer 2004), with spring 2004 and winter 2003 moved out */
function career() {
  const v = fixture("after-match") as { career: { id: string; season: string; messages: Msg[] }; archive?: unknown };
  const c = v.career;
  c.season = "summer";
  // (this season's lines number on past the moved ones)
  c.messages = c.messages.map((m) => ({ ...m, n: m.n + 500 }));
  v.archive = [
    { key: "2003-winter", season: "winter", year: 2003, earlier: true, messages: 1, events: 0 },
    { key: "2004-spring", season: "spring", year: 2004, earlier: false, messages: 3, events: 1 },
  ];
  const seasons: Record<string, unknown> = {
    "2004-spring": {
      key: "2004-spring", season: "spring", year: 2004, earlier: false,
      messages: [
        { n: 401, chan: "#clan", who: "leek", key: "irc.matchWon", args: { us: 16, them: 3, vs: "Old Rivals", map: "de_nuke" }, night: "w7" },
        { n: 402, chan: "#clan", who: "celery", key: "irc.matchWon", args: { us: 16, them: 4, vs: "Old Rivals", map: "de_nuke" }, night: "w7" },
        { n: 403, chan: "nap", who: "nap", key: "kick.irc.tellHim", args: {}, night: "w7" },
      ],
      events: [{ id: "afterWin", who: "leek", chan: "#clan", night: "w7", args: {}, answer: 0 }],
    },
    "2003-winter": {
      key: "2003-winter", season: "winter", year: 2003, earlier: true,
      messages: [{ n: 12, chan: "#clan", who: "leek", key: "irc.matchWon", args: { us: 16, them: 1, vs: "Ancient Foes", map: "de_dust" }, night: "w2" }],
      events: [],
    },
  };
  const asked: string[] = [];
  return {
    v,
    asked,
    handle: (path: string) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (path === "/api/career") return fixture("rooms-list");
      const m = /\/api\/career\/[^/]+\/archive\/([^/]+)$/.exec(path);
      if (m) {
        asked.push(decodeURIComponent(m[1]));
        return seasons[decodeURIComponent(m[1])] ?? { ok: false, error: "That season's Locker room isn't on this computer." };
      }
      return structuredClone(v);
    },
  };
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
});

test("the Locker room reads the seasons before when asked, newest first", async ({ page }) => {
  const f = career();
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await careerTab(page, "Locker room");
  await page.locator(".career-irc-chan").filter({ hasText: /#/ }).first().click();
  const log = page.locator(".career-irc-log");
  // nothing of the past read until asked; no private message from back then yet
  expect(f.asked).toEqual([]);
  await expect(page.locator(".career-irc-chan").filter({ hasText: /^Sable$/ })).toHaveCount(0);
  const more = log.locator(".career-irc-earlier button");
  await expect(more).toHaveText("Show Spring 2004");
  await more.click();
  await expect(log.locator(".career-irc-season").first()).toHaveText("— Spring 2004 —");
  await expect(log.locator(".career-irc-season").nth(1)).toHaveText("— Summer 2004 —");
  await expect(log).toContainText("Old Rivals");
  expect(f.asked).toEqual(["2004-spring"]);
  // the private message from spring is a channel now
  await expect(page.locator(".career-irc-chan").filter({ hasText: /^Sable$/ })).toHaveCount(1);
  await shot(page, "locker-spring");
  // an older save's season: "and before"
  await expect(more).toHaveText("Show Winter 2003 and before");
  await more.click();
  await expect(log.locator(".career-irc-season").first()).toHaveText("— Winter 2003 and before —");
  await expect(log).toContainText("Ancient Foes");
  await expect(more).toHaveCount(0);
  expect(f.asked).toEqual(["2004-spring", "2003-winter"]);
  // the lines in order: winter, spring, then this season's
  const text = await log.innerText();
  expect(text.indexOf("Ancient Foes")).toBeLessThan(text.indexOf("Old Rivals"));
  expect(text.indexOf("Old Rivals")).toBeLessThan(text.indexOf("— Summer 2004 —"));
  await shot(page, "locker-all");
  expect(errors).toEqual([]);
});

test("a career with no past seasons shows no button, and a season that can't be read says so", async ({ page }) => {
  const f = career();
  (f.v as { archive?: unknown[] }).archive = [{ key: "2002-fall", season: "fall", year: 2002, earlier: false, messages: 1, events: 0 }];
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await careerTab(page, "Locker room");
  const more = page.locator(".career-irc-log .career-irc-earlier button");
  await more.click();
  await expect(page.getByText("That season's Locker room isn't on this computer.")).toBeVisible();
  await expect(page.locator(".career-irc-season")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("a new season's shoutbox keeps the last lines before it, under their season's name", async ({ page }) => {
  // (summer's first days: nobody in #clan yet this season, spring's last lines in the view's recent)
  const c = moreCareer("more-full", (v) => {
    v.career.season = "summer";
    v.more.site.shouts = [];
    v.more.site.custom.blocks = [{ id: "shoutbox", on: true }];
    v.career.messages = v.career.messages.filter((m: Msg) => m.chan !== "#clan");
    v.recent = [
      { n: 90, chan: "#clan", who: "leek", key: "irc.matchWon", args: { us: 16, them: 2, vs: "Old Rivals", map: "de_nuke" }, night: "w7", season: "spring", year: 2004 },
      { n: 91, chan: "#clan", who: "celery", key: "irc.matchWon", args: { us: 16, them: 5, vs: "Old Rivals", map: "de_nuke" }, night: "w7", season: "spring", year: 2004 },
    ];
  });
  const { errors } = await openMore(page, c, "m-site");
  const box = page.locator('[data-more="ClanSite"] .ms-shout');
  await expect(box.locator("[data-season]")).toHaveText("— Spring 2004 —");
  await expect(box).toContainText("Old Rivals");
  await shot(page, "shoutbox-new-season");
  expect(errors).toEqual([]);
});

test("STAB-C4: a season whose file won't read doesn't block the seasons before it", async ({ page }) => {
  // (spring 2004's file is gone, a career folder copied without archive/; winter 2003's is fine)
  const f = career();
  const handle = f.handle;
  f.handle = (path: string) => (path.endsWith("/archive/2004-spring") ? (f.asked.push("2004-spring"), { ok: false, error: "That season's Locker room isn't on this computer." }) : handle(path));
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await careerTab(page, "Locker room");
  await page.locator(".career-irc-chan").filter({ hasText: /#/ }).first().click();
  const log = page.locator(".career-irc-log");
  const more = log.locator(".career-irc-earlier button");
  await expect(more).toHaveText("Show Spring 2004");
  await more.click();
  await expect(page.getByText("That season's Locker room isn't on this computer.")).toBeVisible();
  // the one before it opens
  await expect(more).toHaveText("Show Winter 2003 and before");
  await more.click();
  await expect(log.locator(".career-irc-season").first()).toHaveText("— Winter 2003 and before —");
  await expect(log).toContainText("Ancient Foes");
  await expect(more).toHaveCount(0);
  expect(f.asked).toEqual(["2004-spring", "2003-winter"]);
  expect(errors).toEqual([]);
});

test("STAB-C5: a career that gets a deleted one's id never shows that one's past seasons", async ({ page }) => {
  // (c-20430-1's spring 2004 read; then it's deleted and a new career started the same day gets the id
  // again, fresh_id, and plays into its own summer, all in the same app session)
  const f = career();
  let second = false;
  const handle = f.handle;
  f.handle = (path: string) => {
    if (second && path.endsWith("/archive/2004-spring")) {
      f.asked.push("2004-spring (new)");
      return { key: "2004-spring", season: "spring", year: 2004, earlier: false, messages: [{ n: 7, chan: "#clan", who: "leek", key: "irc.matchWon", args: { us: 16, them: 9, vs: "Brand New Foes", map: "de_inferno" }, night: "w3" }], events: [] };
    }
    return handle(path);
  };
  // (the page's own clock, so its 20 s reload can be run on)
  await page.clock.install();
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await careerTab(page, "Locker room");
  await page.locator(".career-irc-chan").filter({ hasText: /#/ }).first().click();
  const log = page.locator(".career-irc-log");
  await log.locator(".career-irc-earlier button").click();
  await expect(log).toContainText("Old Rivals");
  // the new career: the same id, started later; the page's next reload brings it
  second = true;
  (f.v as { career: { created: number } }).career.created += 86_000;
  await page.clock.runFor(21_000);
  await expect(log.locator(".career-irc-earlier button")).toHaveText("Show Spring 2004");
  await expect(log).not.toContainText("Old Rivals");
  await log.locator(".career-irc-earlier button").click();
  await expect(log).toContainText("Brand New Foes");
  await expect(log).not.toContainText("Old Rivals");
  expect(errors).toEqual([]);
});
