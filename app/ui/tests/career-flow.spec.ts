// Career flow (careerflow-120): what a full-season walkthrough found, as a new player meets it.
// - The first-week guide runs once a career: a new season's empty calendar doesn't bring it back
//   (the view's firstWeekDone, career/calendar.rs), Career settings › Help still does.
// - Your own clan with nobody signed: the guide's first step is Tryouts; the Locker room step
//   doesn't say someone's waiting when nobody is.
// - A rest night is never offered as a match: Get ready › Play opens the night after it.
// - A league match the hidden server couldn't start shows why, with a way on (Settle it now).
// Every request is faked (bots.config.ts; WebKit: bots-webkit.config.ts).
// LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `flow-${name}`);
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

type Night = { id: string; kind: string; state: string; map: string; vs: string; maxrounds?: number };
type V = { firstWeekDone?: boolean; next: { id: string } | null; career: { id: string; nights: Night[]; league: Record<string, unknown> & { fixtures: { a: string; b: string }[] }; clan: { id: string } } };

function fake(v: V) {
  const posts: [string, unknown][] = [];
  let view = v;
  return {
    posts,
    set: (n: V) => (view = n),
    handle: (path: string, post: boolean, body: unknown) => {
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return fixture("list");
      if (path.startsWith("/api/career/")) return view;
      return undefined;
    },
  };
}

async function inside(page: Page, tab: string, extra: Record<string, string> = {}) {
  await page.addInitScript(
    ([tab, extra]) => {
      localStorage.setItem("ls.career.inside", "1");
      localStorage.setItem("ls.career.tab", tab);
      for (const [k, val] of Object.entries(extra)) localStorage.setItem(k, val);
    },
    [tab, extra] as const,
  );
}

test("the first-week guide runs once a career: not again when season 2's calendar starts", async ({ page }) => {
  // (season 2: a fresh calendar, nothing played in it; the career's first week long behind it)
  const v = fixture("fresh") as V;
  v.firstWeekDone = true;
  const f = fake(v);
  await inside(page, "week");
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await expect(page.locator(".hm-next")).toBeVisible();
  await expect(page.locator(".hm-guide")).toHaveCount(0);
  await expect(page.locator(".hm-next .wk-go")).not.toHaveText("Open Team");
  await shot(page, "season2-home");
  expect(errors).toEqual([]);
});

test("a new career still gets the guide, and Help brings it back in a later season", async ({ page }) => {
  const first = fixture("fresh") as V;
  const f = fake(first);
  await inside(page, "week");
  await open(page, { section: "career", handle: f.handle });
  await expect(page.locator(".hm-guide")).toContainText(/step 1 of 7/i);
  // season 2, with the guide asked for again from Career settings › Help: it runs on its Next buttons
  const later = fixture("fresh") as V;
  later.firstWeekDone = true;
  f.set(later);
  await page.evaluate((id) => localStorage.setItem("ls.career.guide.again", JSON.stringify([id])), first.career.id);
  await page.reload();
  await expect(page.locator(".hm-guide")).toContainText(/step 1 of 7/i);
});

test("your own clan with nobody signed: the guide starts at Tryouts; a quiet Locker room says so", async ({ page }) => {
  const v = fixture("own-new") as V;
  const f = fake(v);
  await inside(page, "week");
  const { errors } = await open(page, { section: "career", handle: f.handle });
  const bar = page.locator(".hm-guide");
  await expect(bar).toContainText("Sign your clan");
  await expect(bar).toContainText("tryouts are open, go sign 4 players");
  await expect(bar).not.toContainText("these are the guys");
  await expect(page.locator(".hm-next .wk-go")).toHaveText("Open Tryouts");
  // the locked step after it doesn't promise someone's waiting: nobody is
  await expect(bar.getByRole("button", { name: /Look round the Locker room/ })).toBeDisabled();
  // (answering is its own later step, after the first night's result: UX-d P8)
  await expect(bar.locator(".hm-guide-steps li").nth(1)).toHaveText("🔒 Look round the Locker room");
  await expect(bar.locator(".hm-guide-steps li").nth(5)).toHaveText("🔒 Answer the Locker room");
  await shot(page, "own-guide");
  expect(errors).toEqual([]);
});

test("your own clan with nobody signed, guide skipped: Home's next thing is signing, not Play it", async ({ page }) => {
  const v = fixture("own-new") as V;
  const f = fake(v);
  await inside(page, "week", { "ls.career.guide.off": JSON.stringify([v.career.id]) });
  const { errors } = await open(page, { section: "career", handle: f.handle });
  const go = page.locator(".hm-next .wk-go");
  await expect(go).toHaveText("Sign 4 players first");
  await expect(page.locator(".hm-next")).toContainText("A clan needs five: you and four.");
  await go.click();
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "tryouts");
  expect(errors).toEqual([]);
});

test("a rest night is never offered as a match: Play opens the night after it", async ({ page }) => {
  const v = fixture("fresh") as V;
  // (week 2's rest night before its scrim, as after reopening the app: nothing picked)
  const nights = v.career.nights;
  for (const n of nights.slice(0, 2)) n.state = "done";
  const at = nights.findIndex((n) => n.id === "s2");
  nights.splice(at, 0, { id: "r2", kind: "rest", state: "next", map: "", vs: "" } as Night);
  v.next = { ...(v.next as { id: string }), id: "s2" };
  const f = fake(v);
  await inside(page, "night");
  const { errors } = await open(page, { section: "career", handle: f.handle });
  const stage = page.locator(".wk-vsbox");
  await expect(stage).toBeVisible();
  await expect(stage).not.toContainText("Rest night");
  await expect(stage).not.toContainText("of 0 rounds");
  await expect(stage).toContainText("de_inferno");
  await shot(page, "rest-play");
  // Let bots play asks for the scrim, never the rest night
  await page.getByRole("button", { name: "Let bots play", exact: true }).first().click();
  await expect.poll(() => f.posts.find(([p]) => p.endsWith("/skip"))?.[1]).toMatchObject({ night: "s2" });
  expect(f.posts.some(([, b]) => (b as { night?: string })?.night === "r2")).toBe(false);
  expect(errors).toEqual([]);
});

test("a league match that couldn't start says why, with a way on", async ({ page }) => {
  const v = fixture("fresh") as V;
  const me = v.career.clan.id;
  const i = v.career.league.fixtures.findIndex((x) => x.a !== me && x.b !== me);
  (v.career.league.queue as number[]).push(i);
  v.career.league.simProblem = { fixture: i, error: "Set up the game on this computer first.", at: 1, tries: 1, max: 4 };
  const settled = structuredClone(v);
  delete settled.career.league.simProblem;
  const f = fake(v);
  await inside(page, "week");
  const { errors } = await open(page, { section: "career", handle: (p, post, b) => {
    if (post && p.endsWith("/league")) {
      f.posts.push([p, b]);
      f.set(settled);
      return settled;
    }
    return f.handle(p, post, b);
  }, slow: { [`/api/career/${v.career.id}/league`]: 1500 } });
  const box = page.locator(".wk-simproblem");
  await expect(box).toBeVisible();
  await expect(box).toHaveAttribute("role", "alert");
  await expect(box).toContainText("couldn't start on the hidden server: Set up the game on this computer first.");
  await expect(box).toContainText("Tried 1 of 4 times");
  await expect(box.getByRole("button", { name: "Use Quick for the league" })).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "sim-problem");
  await box.getByRole("button", { name: "Settle it now" }).click();
  // slow: a spinner and what's happening
  await expect(box.getByRole("button", { name: /Settling…/ })).toBeVisible();
  await expect(box).toHaveCount(0, { timeout: 8000 });
  expect(f.posts.find(([p]) => p.endsWith("/league"))?.[1]).toEqual({ settle: true });
  expect(errors).toEqual([]);
});
