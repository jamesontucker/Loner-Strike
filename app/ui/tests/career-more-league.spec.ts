// The Career additions' league pages (mockups v6 05 forum + news, 06 thread, 07 rivals, 08 claim,
// 09 HLTV, 11 rest nights on the Week, 12 weekend cup). The more-full fixture is a real half
// season; the states it doesn't reach (threads, a claim, a bracket, tired players) are built in
// `edit` in the shape the Rust views send. Every request is faked.
import { expect, test, type Page } from "@playwright/test";
import { moreCareer, noSideScroll, openMore, phone, shot } from "./more-fakes";
import { careerTab } from "./app-fakes";

/* eslint-disable @typescript-eslint/no-explicit-any */
const W5 = ((2004 - 2000) * 2) * 40 + 5; // events.rs abs_week, spring 2004 week 5
const when = (week: number) => ({ year: 2004, season: "spring", week });

function forum(v: any) {
  v.more.site.forum = [
    { id: `rumor${W5 - 2}`, title: "more.forum.rumor.0.title", args: { name: "Celery", them: "Night Shift" }, posts: [{ who: "*", key: "more.forum.rumor.0", args: { name: "Celery", them: "Night Shift" }, when: when(3) }] },
    {
      id: `claim${W5}`,
      title: "more.forum.claim.0.title",
      args: { tag: "bH", name: "Nap" },
      posts: [
        { who: "escape", key: "more.forum.claim.0", args: { tag: "bH", name: "Nap" }, when: when(5) },
        { who: "nap", key: "more.forum.claim.1", args: { tag: "bH", name: "Nap" }, when: when(5) },
        { who: "admin", key: "more.forum.verdict.notProven", args: { name: "Nap" }, when: when(5) },
      ],
    },
  ];
  v.more.site.news.push(
    { key: "more.news.claim", args: { tag: "bH", name: "Nap", by: "Ctrl Alt Defeat" }, when: when(5) },
    { key: "more.news.derby", args: { a: "Basement Heroes", b: "Night Shift", us: 11, them: 13, map: "de_nuke" }, when: when(5) },
  );
}

function rivals(v: any) {
  const r = v.more.rivalry.rivals;
  const ns = r.find((x: any) => x.clan === "ns");
  Object.assign(ns, { heat: 84, active: true, label: "grudge", w: 1, l: 3, streak: -2, why: ["more.rivalry.why.assigned", "more.rivalry.why.closeLoss", "more.rivalry.why.claim"], moments: [{ key: "more.rivalry.moment.won", args: { us: 13, them: 11, map: "de_dust2", best: "Leek" }, year: 2003, season: "fall", week: 3 }] });
  Object.assign(r.find((x: any) => x.clan === "cad"), { heat: 45, active: true, label: "derby" });
  Object.assign(r.find((x: any) => x.clan === "pr"), { heat: 8, friendly: true });
  v.career.nights.find((n: any) => n.id === "w5").vs = "ns";
}

function claim(v: any) {
  v.more.accuse = {
    claim: { who: "nap", name: "Nap", by: "cad", night: "w4", week: W5, sent: false, state: "open" },
    hasDemo: true,
    past: [{ who: "leek", name: "Leek", by: "sr", night: "w0", week: 284, sent: true, state: "decided", verdict: "cleared" }],
  };
  // (the view's career.events can come back as the Living world's events settings: the flattened
  // career extra "events" shares the name; reported. The questions list is rebuilt here.)
  if (!Array.isArray(v.career.events)) v.career.events = [];
  v.career.events.push({ id: "claimDemo", who: "celery", chan: "#clan", night: "w4", args: { vs: "Ctrl Alt Defeat", name: "Nap" }, answer: null });
  v.more.open.push({ id: "claimDemo", who: "celery", default: 0, choices: 2 });
  v.career.nights.find((n: any) => n.id === "w4").result.recording = "career-w4.dem";
  forum(v);
}

function hltv(v: any) {
  rivals(v);
  v.more.rep = { rep: 58, word: "respected", seasonAvg: 412, bigCrowd: 1000, localSponsor: null, expected: { night: "w5", viewers: 1284, why: [["base", 120], ["grudge", 360], ["topTwo", 240], ["claim", 180], ["rep", 56]] } };
  [312, 488, 240, 610].forEach((n, i) => (v.career.nights.find((x: any) => x.id === `w${i + 1}`).viewers = n));
}

const SLOTS = ["bh", "sr", "56k", "duh", "nsn", "cad", "pr", "lb"];
function cup(v: any, state: "on" | "offer" = "on") {
  const id = `c${W5}`;
  if (state === "offer") {
    v.more.cups.cup = { id, name: "Sunday Frag Cup", state: "offer", entry: 5, prize: 30, offered: W5 };
    return;
  }
  v.more.cups.cup = {
    id, name: "Sunday Frag Cup", state: "on", entry: 5, prize: 30, offered: W5, slots: SLOTS, round: 2, alive: ["bh", "duh", "cad", "pr"],
    games: [{ r: 1, a: "bh", b: "sr", sa: 13, sb: 7 }, { r: 1, a: "56k", b: "duh", sa: 9, sb: 13 }, { r: 1, a: "nsn", b: "cad", sa: 11, sb: 13 }, { r: 1, a: "pr", b: "lb", sa: 13, sb: 5 }],
  };
  v.more.cups.history = [{ name: "Nightshift Open", place: "semi", year: 2003, season: "fall", week: 8 }];
  const at = v.career.nights.findIndex((n: any) => n.id === "w5");
  const base = { knife: false, map: "de_dust2", maxrounds: 24, note: "", overtime: true, playall: false, so_far: null, started: 0, starts: 0, seen: false, cup: id, cupName: "Sunday Frag Cup" };
  v.career.nights.splice(at, 0,
    { ...base, id: `${id}r1`, kind: "cup", vs: "sr", state: "done", how: "play", round: 1, result: { ...v.career.nights.find((n: any) => n.id === "w4").result, score: [13, 7], how: "play" } },
    { ...base, id: `${id}r2`, kind: "cup", vs: "duh", map: "de_cbble", state: "next", round: 2, result: null },
  );
}

/** Tonight is a rest night, and the next one too (the UX audit's case): Fri and Sat off, then the scrim */
function rest(v: any) {
  const ns = v.career.nights;
  const w5 = ns.find((n: any) => n.id === "w5");
  Object.assign(w5, { state: "done", how: "quick", result: { ...ns.find((n: any) => n.id === "w4").result, score: [13, 10] } });
  const r6 = ns.findIndex((n: any) => n.id === "r6");
  ns.splice(r6 + 1, 0, { ...ns[r6], id: "r6b" });
  v.career.week = 6;
  v.more.rest.players = [{ id: "leek", tired: 82, word: "worn" }, { id: "nap", tired: 58, word: "tired" }, { id: "celery", tired: 36, word: "fresh" }, { id: "squishy", tired: 12, word: "fresh" }, { id: "ethan", tired: 24, word: "fresh" }];
  v.more.rest.restHint = ["leek"];
}

async function check(page: Page, name: string, errors: string[]) {
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, name);
  expect(errors).toEqual([]);
}

test("forum and news: threads, fragwire, a thread opens, clan names open their sites", async ({ page }) => {
  const c = moreCareer("more-full", forum);
  const { errors } = await openMore(page, c, "m-forum");
  // (careerux: the forum is a page in the Browser's window)
  await expect(page.locator(".ls-browser")).toHaveAttribute("data-page", "m-forum");
  await expect(page.locator("[data-thread]")).toHaveCount(2);
  await expect(page.locator(".lg-feed li")).toHaveCount(6);
  await expect(page.locator(".lg-feed li.hot").first()).toContainText("Derby");
  await check(page, "forum", errors);
  await page.getByRole("button", { name: "[bH] are cheaters" }).click();
  await expect(page.locator(".ls-browser")).toHaveAttribute("data-page", "m-thread");
  await expect(page.locator("[data-post]")).toHaveCount(3);
  await expect(page.locator('[data-post="3"]')).toContainText("Admin: nothing found against Nap");
  await check(page, "thread", errors);
  // the window's own Back, then a clan's name opens its site in the same window
  await page.locator(".ls-browser .ie-tools").getByRole("button", { name: /Back/ }).click();
  await expect(page.locator(".ls-browser")).toHaveAttribute("data-page", "m-forum");
  // fragwire.net from the Links bar: the news, where a clan's name opens its site
  await page.locator(".ls-browser").getByRole("button", { name: "fragwire.net", exact: true }).click();
  await expect(page.locator(".ls-browser")).toHaveAttribute("data-page", "m-news");
  await page.locator('.lg-feed [data-clan-link="ns"]').first().click();
  await expect(page.locator(".ls-browser")).toHaveAttribute("data-page", "m-rivalsite");
});

test("forum: empty states on a fresh career", async ({ page }) => {
  const c = moreCareer("more-fresh", (v) => ((v.more.site.forum = []), (v.more.site.news = [])));
  const { errors } = await openMore(page, c, "m-forum");
  await expect(page.locator(".lg-none")).toBeVisible();
  await check(page, "forum-empty", errors);
});

test("rivals: the hottest rival, its heat and how it got here, the list", async ({ page }) => {
  const c = moreCareer("more-full", rivals);
  const { errors } = await openMore(page, c, "m-rivals");
  await expect(page.locator("[data-focus]")).toHaveAttribute("data-focus", "ns");
  await expect(page.locator("[data-focus] .lg-tag").first()).toContainText("GRUDGE");
  await expect(page.locator('[data-rival="pr"]')).toContainText("Friendly: scrim partners");
  await expect(page.locator("[data-focus] .lg-deltas li")).toHaveCount(5);
  await check(page, "rivals", errors);
  await page.locator('[data-rival="cad"] button').click();
  await expect(page.locator("[data-focus]")).toHaveAttribute("data-focus", "cad");
});

test("rivals: a calm empty state", async ({ page }) => {
  const c = moreCareer("more-fresh", (v) => (v.more.rivalry.rivals = []));
  const { errors } = await openMore(page, c, "m-rivals");
  await expect(page.locator('[data-empty="rivals"]')).toBeVisible();
  await check(page, "rivals-empty", errors);
});

test("claim: the case, the demo answered here, claiming them asks first and says it backfires", async ({ page }) => {
  const c = moreCareer("more-full", claim);
  const { errors } = await openMore(page, c, "m-claim");
  await expect(page.locator(".ls-browser")).toHaveAttribute("data-page", "m-claim");
  await expect(page.locator(".ls-browser")).toContainText("Nap");
  // (careerux: the admins' page is in the window; answering and claiming are the app's, in a sheet)
  await page.getByRole("button", { name: "Answer the claim or file one…" }).click();
  const sheet = page.locator(".ls-browser-sheet");
  await expect(sheet.locator('[data-step="answer"]')).toHaveClass(/now/);
  await expect(sheet.locator('[data-question="claimDemo"]')).toBeVisible();
  await expect(sheet.locator("[data-claim-them] li")).toHaveCount(2);
  await check(page, "claim", errors);
  await sheet.locator('[data-question="claimDemo"] .ec button').first().click();
  await expect.poll(() => c.posts.filter(([p]) => p.endsWith("/answer")).map(([, b]) => b)).toEqual([{ event: c.view.career.events.length - 1, choice: 0 }]);
  await sheet.locator("[data-claim-them] li").first().getByRole("button", { name: "Claim they cheat" }).click();
  const dlg = page.getByRole("alertdialog");
  await expect(dlg).toContainText("you lose 6 reputation");
  await dlg.getByRole("button", { name: "Post the claim" }).click();
  await expect.poll(() => c.morePosts()).toEqual([{ do: "claimThem", clan: "ns" }]);
});

test("claim: no claim is a calm page", async ({ page }) => {
  const c = moreCareer("more-full");
  const { errors } = await openMore(page, c, "m-claim");
  await expect(page.locator('[data-empty="claim"]')).toBeVisible();
  await check(page, "claim-none", errors);
});

test("hltv: the expected crowd and why, crowds so far, and the Week's day card", async ({ page }) => {
  const c = moreCareer("more-full", hltv);
  const { errors } = await openMore(page, c, "m-hltv");
  await expect(page.locator(".lg-tv b")).toHaveText("1,284");
  await expect(page.locator("[data-why]")).toHaveCount(5);
  await expect(page.locator(".lg-spark")).toBeVisible();
  await check(page, "hltv", errors);
  await careerTab(page, "Week");
  await expect(page.locator('.wk-days [data-hltv="w5"]')).toContainText("HLTV crowd: about 1,300 viewers expected");
});

test("cup: the bracket with your round on the Week", async ({ page }) => {
  const c = moreCareer("more-full", (v) => cup(v));
  const { errors } = await openMore(page, c, "m-cup");
  await expect(page.locator("[data-game]")).toHaveCount(7);
  await expect(page.locator('[data-round="2"] .lg-mt2').first()).toContainText("Your night");
  await check(page, "cup", errors);
  await careerTab(page, "Week");
  await expect(page.locator(`.wk-day.lg-cup:has([aria-label^="Cup semifinal"])`)).toContainText("Sunday Frag Cup");
  await check(page, "cup-week", errors);
});

test("cup: an offer to join or let go", async ({ page }) => {
  const c = moreCareer("more-full", (v) => cup(v, "offer"));
  const { errors } = await openMore(page, c, "m-cup");
  await check(page, "cup-offer", errors);
  await page.getByRole("button", { name: "Sign up, $5" }).click();
  await expect.poll(() => c.morePosts()).toEqual([{ do: "cupJoin", cup: `c${W5}` }]);
  await page.getByRole("button", { name: "Let it go" }).click();
  await expect.poll(() => c.morePosts().length).toBe(2);
});

test("week: rest nights, one click names the next real night and rests both", async ({ page }) => {
  const c = moreCareer("more-full", rest);
  const { errors } = await openMore(page, c, "week");
  await expect(page.locator('[data-rest="r6"]')).toContainText("Everyone rests");
  await expect(page.locator('[data-rest="r6b"]')).toContainText("Passes when you start");
  const cta = page.locator("[data-rest-cta] button");
  await expect(cta).toHaveText(/^Rest and go on to \w+day$/);
  await expect(page.locator('[data-tired="leek"]')).toContainText("Worn out");
  await expect(page.locator('[data-rest-instead="s6"]')).toContainText("Leek is worn out");
  await check(page, "week-rest", errors);
  await cta.click();
  await expect.poll(() => c.morePosts()).toEqual([{ do: "rest" }, { do: "rest" }]);
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "night");
});

test("week: the Rest button on the rest night's card", async ({ page }) => {
  const c = moreCareer("more-full", rest);
  await openMore(page, c, "week");
  await page.locator('[data-rest="r6"]').getByRole("button", { name: "Rest" }).click();
  await expect.poll(() => c.morePosts()).toEqual([{ do: "rest" }]);
});

test("week: Real time has no Rest button", async ({ page }) => {
  const c = moreCareer("more-full", (v) => (rest(v), (v.clock.pace = "realtime"), (v.more.rest.clock = true), (v.career.nights.find((n: any) => n.id === "w6").at = v.clock.now + 2 * 86400)));
  const { errors } = await openMore(page, c, "week");
  await expect(page.locator('[data-rest="r6"]')).toContainText("passes on the clock");
  await expect(page.locator('[data-rest="r6"] button')).toHaveCount(0);
  expect(errors).toEqual([]);
});

test.describe("phone", () => {
  const pages: [string, string, (v: any) => void][] = [
    ["forum", "m-forum", forum],
    ["thread", "m-thread", forum],
    ["rivals", "m-rivals", rivals],
    ["claim", "m-claim", claim],
    ["hltv", "m-hltv", hltv],
    ["cup", "m-cup", (v) => cup(v)],
    ["week-rest", "week", rest],
  ];
  for (const [name, tab, edit] of pages) {
    test(`${name} on a phone`, async ({ page }) => {
      await phone(page);
      const c = moreCareer("more-full", edit);
      const { errors } = await openMore(page, c, tab, tab === "m-thread" ? `claim${W5}` : "");
      await expect(page.locator(".lgm, .wk-week").first()).toBeVisible();
      await check(page, `${name}-phone`, errors);
    });
  }
});
