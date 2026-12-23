// What the bots remember from the Locker room (career/lockermem.rs): the person panel's list with how
// each went and a forget per moment and per bot, the Settings box with Clear all, the toast when a
// typed line is remembered, and a co-op friend's own list. Every request is faked (bots.config.ts).
// LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { careerTab, open, shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `lockermem-${name}`);
const fits = (page: Page, sel: string) => page.locator(sel).first().evaluate((e) => e.getBoundingClientRect().right <= window.innerWidth + 1 && e.scrollWidth <= e.clientWidth + 1);

type Talked = Record<string, unknown> & { id: number; who: string };
const base = { person: "you", map: "", note: "", key: "", args: {}, week: 2, weight: 1, state: "", outcome: {}, until: 8, src: "typed", nights: 0 };
/** what the Locker room left: Sable's promise (broken in the game: held 1 of 4), his AWP (kept), a plan for
 *  inferno, an argument with Jace, Vex's ask, a written choice's promise to Ethan */
const TALKED: Talked[] = [
  { ...base, id: 1, who: "nap", kind: "promise", act: "hold", what: "b", map: "de_inferno", state: "broken", weight: -1, outcome: { night: "w1", held: 1, of: 4 } },
  { ...base, id: 2, who: "nap", kind: "promise", act: "drop", what: "awp", state: "kept", outcome: { night: "w1", dropped: 1 } },
  { ...base, id: 3, who: "nap", kind: "plan", act: "plan", what: "rush b", map: "de_inferno", note: "rush b" },
  { ...base, id: 4, who: "squishy", kind: "argument", act: "", what: "", note: "called him trash", weight: -2, until: 5 },
  { ...base, id: 5, who: "leek", kind: "ask", act: "calm", what: "", note: "stop rushing", weight: -1, state: "agreed" },
  { ...base, id: 6, who: "ethan", kind: "promise", act: "start", what: "", key: "lockermem.choice.bench.0", src: "choice", weight: 2 },
];

function career() {
  const v = fixture("role") as { talk?: boolean; career: { talked?: Talked[]; messages: unknown[] } };
  v.talk = true;
  v.career.talked = structuredClone(TALKED);
  const posts: [string, unknown][] = [];
  return {
    posts,
    view: v,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return fixture("rooms-list");
      if (path.endsWith("/talked/forget")) {
        const b = body as { id?: number; who?: string };
        const before = v.career.talked!.length;
        v.career.talked = v.career.talked!.filter((m) => !((b.id === undefined || m.id === b.id) && (b.who === undefined || m.who === b.who)));
        return { ...structuredClone(v), forgot: before - v.career.talked.length };
      }
      if (path.endsWith("/say")) {
        const b = body as { chan: string; text: string };
        v.career.messages.push({ n: 999, chan: b.chan, who: "you", key: "talk.raw", args: { text: b.text }, night: "" });
        v.career.talked!.push({ ...base, id: 7, who: "celery", kind: "promise", act: "hold", what: "a", map: "", week: 2 });
        return { ...structuredClone(v), counted: null, remembered: 1, rememberedBy: ["celery"], replies: [] };
      }
      return structuredClone(v);
    },
  };
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
});

test("the Locker room: what each bot remembers from it, how it went, and forgetting it", async ({ page }) => {
  const c = career();
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await careerTab(page, "Locker room");
  const nicks = page.locator(".career-irc-nick");
  await nicks.filter({ hasText: "Sable" }).click();
  const box = page.locator(".career-talked");
  await expect(box.locator("h4")).toHaveText("From the Locker room");
  const items = box.locator("li");
  await expect(items).toHaveCount(3);
  // newest first; how each went, as the game judged it
  await expect(items.nth(0)).toContainText("You agreed on a plan: rush b on inferno");
  await expect(items.nth(1)).toContainText("You promised to drop them your AWP");
  await expect(items.nth(1)).toContainText("(kept)");
  await expect(items.nth(2)).toContainText("You promised to hold B on inferno");
  await expect(items.nth(2)).toContainText("(broken: held it 1 of 4 rounds)");
  await expect(items.nth(2)).toHaveClass(/bad/);
  await expect(items.nth(1)).toHaveClass(/good/);
  await expect(items.nth(0).locator("small")).toContainText("Plan");
  expect(await fits(page, ".career-irc")).toBe(true);
  await shot(page, "person");
  // forget one: only that one goes
  await items.nth(1).getByRole("button", { name: "Forget this" }).click();
  await expect(items).toHaveCount(2);
  expect(c.posts.at(-1)).toEqual(["/api/career/c-20430-1/talked/forget", { id: 2 }]);
  await expect(page.locator(".toast, [role=status]").filter({ hasText: "Forgotten." }).first()).toBeVisible();
  // forget all of Sable's
  await box.getByRole("button", { name: "Forget what Sable remembers from here" }).click();
  await expect(box).toHaveCount(0);
  expect(c.posts.at(-1)).toEqual(["/api/career/c-20430-1/talked/forget", { who: "nap" }]);
  // a written choice's moment reads in the page's words; an argument, an ask
  await nicks.filter({ hasText: "Ethan007" }).click();
  await expect(box.locator("li")).toContainText(["You promised a start next match"]);
  await nicks.filter({ hasText: "Jace" }).click();
  await expect(box.locator("li")).toContainText(["You argued: “called him trash”"]);
  await nicks.filter({ hasText: "Vex" }).click();
  await expect(box.locator("li").first()).toContainText("You asked them to slow down");
  await expect(box.locator("li").first()).toContainText("(agreed)");
  expect(errors).toEqual([]);
});

test("typing in the Locker room: a remembered line says so", async ({ page }) => {
  const c = career();
  await open(page, { section: "career", handle: c.handle });
  await careerTab(page, "Locker room");
  // (picking her nick only shows who she is; the line says who it's to, IRC style)
  await page.locator(".career-irc-nick").filter({ hasText: "Mara" }).click();
  const input = page.locator(".career-irc-type input");
  await input.fill("Mara: ill hold a tonight, promise");
  await page.locator(".career-irc-type").getByRole("button", { name: "Send" }).click();
  await expect(page.locator(".toast, [role=status]").filter({ hasText: /will remember that/ }).first()).toBeVisible();
  await expect(page.locator(".career-talked li").first()).toContainText("You promised to hold A");
});

test("Settings: how much the bots remember from the Locker room, and Clear all", async ({ page }) => {
  const c = career();
  await open(page, { section: "career", handle: c.handle });
  await careerTab(page, "Career settings");
  const box = page.locator(".career-lockermem");
  await expect(box.locator("h2")).toHaveText("Locker room memory");
  await expect(box).toContainText("6 things remembered");
  await expect(box).toContainText("Bad ones fade faster");
  // (Play's bots keep their own memories: the way to that page)
  await expect(box.locator(".bm-link-line").getByRole("button", { name: "What bots remember" })).toBeVisible();
  await shot(page, "settings");
  await box.getByRole("button", { name: "Clear all" }).click();
  // (asked first)
  await page.getByRole("alertdialog").getByRole("button", { name: "Clear all" }).click();
  await expect(box).toContainText("Nothing remembered yet.");
  expect(c.posts.at(-1)).toEqual(["/api/career/c-20430-1/talked/forget", {}]);
  await expect(box.getByRole("button", { name: "Clear all" })).toHaveCount(0);
});
