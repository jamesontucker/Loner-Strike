// The Locker room deck (career/deck.rs, deck.json): a waiting question says what's going on and,
// under every answer, what it does (feelings, morale, money, the rivalry, the reputation) and the
// answer that's picked if you don't reply before the next night; the league's own channel; the
// words for every new event. Every request is faked (bots.config.ts).
// LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { careerTab, open, shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const words = JSON.parse(readFileSync(join(here, "..", "src", "locales", "en", "lockerroom.json"), "utf8"));
const shot = (page: Page, name: string) => picture(page, `locker-deck-${name}`);
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

type Ev = { id: string; who: string; chan: string; night: string; args: Record<string, unknown>; answer: number | null };
type Msg = { n: number; chan: string; who: string; key: string; args: Record<string, unknown>; night: string };

/** after-match (a loss to Last Bullet) plus two of the deck's questions: the LAN money in #clan,
 *  and the league admins' dispute in #league; and the "locker" part of the view as deck.rs writes it */
function career() {
  const v = fixture("after-match") as { career: { events: Ev[]; messages: Msg[]; fund: number }; locker?: unknown; talk?: boolean };
  const c = v.career;
  // (the first slice's questions answered: the deck's are what this tests)
  c.events.forEach((e) => (e.answer = e.answer ?? 0));
  let n = Math.max(...c.messages.map((m) => m.n));
  const say = (chan: string, who: string, key: string, args: Record<string, unknown>) => c.messages.push({ n: ++n, chan, who, key, args, night: "w1" });
  const lan = { name: "Celery", g: "m", cost: 60 };
  ["0", "1", "2"].forEach((i) => say("#clan", "celery", `lockerroom:ev.lanMoney.say.${i}`, lan));
  c.events.push({ id: "lanMoney", who: "celery", chan: "#clan", night: "w1", args: lan, answer: null });
  const dispute = { name: "", g: "m", vs: "Last Bullet", us: 4, them: 16, league: "Dial Tone League", vsId: "lb" };
  ["0", "1"].forEach((i) => say("#league", "*", `lockerroom:ev.disputeFiled.say.${i}`, dispute));
  c.events.push({ id: "disputeFiled", who: "*", chan: "#league", night: "w1", args: dispute, answer: null });
  const at = (id: string) => c.events.findIndex((e) => e.id === id);
  const locker = () => ({
    pending: c.events
      .map((e, i) => ({ e, i }))
      .filter(({ e }) => e.answer === null)
      .map(({ e, i }) =>
        e.id === "lanMoney"
          ? { i, id: e.id, key: "lockerroom:ev.lanMoney", ctx: "lockerroom:ev.lanMoney.context", choices: 3, default: 1, deck: true, fx: [[{ k: "teamUp" }, { k: "fundOut", n: 60 }], [{ k: "feelUp", n: 1 }], [{ k: "teamDown" }]] }
          : { i, id: e.id, key: "lockerroom:ev.disputeFiled", ctx: "lockerroom:ev.disputeFiled.context", choices: 3, default: 0, deck: true, fx: [[{ k: "heatUp" }, { k: "repUp" }], [{ k: "teamUp" }, { k: "heatUp" }, { k: "repDown" }], [{ k: "repDown" }]] },
      ),
  });
  v.locker = locker();
  const posts: [string, unknown][] = [];
  return {
    v,
    posts,
    at,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return fixture("rooms-list");
      if (path.endsWith("/answer")) {
        const b = body as { event: number; choice: number };
        const e = c.events[b.event];
        e.answer = b.choice;
        say(e.chan, "you", `lockerroom:ev.${e.id}.choices.${b.choice}.label`, e.args);
        say(e.chan, e.who, `lockerroom:ev.${e.id}.choices.${b.choice}.reply`, e.args);
        if (e.id === "lanMoney" && b.choice === 0) c.fund -= 60;
        v.locker = locker();
        return structuredClone(v);
      }
      return structuredClone(v);
    },
  };
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
});

test("a deck question: what's going on, what each answer does, and the answer it takes if you don't reply", async ({ page }) => {
  const f = career();
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await careerTab(page, "Locker room");
  await page.locator(".career-irc-chan").filter({ hasText: /#/ }).first().click();
  const box = page.locator(".career-irc-answer[data-event='lanMoney']");
  await expect(box).toBeVisible();
  // the lines Celery said, then the context for a new player
  const log = page.locator(".career-irc-log");
  await expect(log).toContainText(words.ev.lanMoney.say["0"].replace("$60", "$60"));
  await expect(box.locator(".lk-ctx")).toContainText("What's going on");
  await expect(box.locator(".lk-ctx")).toContainText("teams paid their own way to LANs");
  // every answer with what it does
  const choices = box.locator(".lk-choice");
  await expect(choices).toHaveCount(3);
  await expect(choices.nth(0).locator(".lk-label")).toHaveText("the fund pays the entry ($60)");
  await expect(choices.nth(0).locator(".lk-chip")).toHaveText(["The whole clan's morale goes up", "$60 out of the clan fund"]);
  await expect(choices.nth(0).locator(".lk-chip").nth(1)).toHaveClass(/bad/);
  await expect(choices.nth(0).locator(".lk-chip").nth(0)).toHaveClass(/good/);
  await expect(choices.nth(1).locator(".lk-chip")).toHaveText(["Celery likes you more"]);
  await expect(choices.nth(2).locator(".lk-chip")).toHaveText(["The whole clan's morale goes down"]);
  await expect(box.locator(".lk-default")).toHaveText("If you don't answer before the next night starts, answer 2 is picked for you.");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "question");
  // answering: the right one goes, and the reply comes in
  await choices.nth(0).click();
  await expect.poll(() => f.posts.find(([p]) => p.endsWith("/answer"))?.[1]).toEqual({ event: f.at("lanMoney"), choice: 0 });
  await expect(log).toContainText(words.ev.lanMoney.choices["0"].reply.slice(0, 30), { timeout: 8000 });
  await expect(page.locator(".career-irc-answer[data-event='lanMoney']")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("the league's channel: the admins' dispute, with what each answer does to the rivalry and your name", async ({ page }) => {
  const f = career();
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await careerTab(page, "Locker room");
  const league = page.locator(".career-irc-chan").filter({ hasText: "#league" });
  await expect(league).toBeVisible();
  await expect(league.locator(".career-irc-bang")).toBeVisible();
  await league.click();
  // (the server's lines: no nick, no double star)
  const line = page.locator(".career-irc-line.system").filter({ hasText: "filed a dispute" });
  await expect(line).toContainText("[Dial Tone League] Last Bullet has filed a dispute on your match (4-16)");
  await expect(line).not.toContainText("* *");
  const box = page.locator(".career-irc-answer[data-event='disputeFiled']");
  await expect(box.locator("p").first()).toHaveText("Waiting for your answer");
  await expect(box.locator(".lk-ctx")).toContainText("filed a dispute with the Dial Tone League admins");
  await expect(box.locator(".lk-choice").nth(1).locator(".lk-chip")).toHaveText(["The whole clan's morale goes up", "The rivalry heats up", "Your clan's reputation goes down"]);
  await expect(box.locator(".lk-default")).toContainText("answer 1 is picked");
  await shot(page, "league");
  expect(errors).toEqual([]);
});

test("small screens: the question, its context and chips fit", async ({ page }) => {
  const f = career();
  await open(page, { section: "career", handle: f.handle });
  await careerTab(page, "Locker room");
  await page.locator(".career-irc-chan").filter({ hasText: /#/ }).first().click();
  // (a phone's width, once the Locker room is open)
  await page.setViewportSize({ width: 390, height: 844 });
  const box = page.locator(".career-irc-answer[data-event='lanMoney']");
  await expect(box.locator(".lk-chip").first()).toBeVisible();
  const fits = await box.evaluate((e) => [...e.querySelectorAll("*")].every((x) => x.getBoundingClientRect().right <= window.innerWidth + 1));
  expect(fits).toBe(true);
  await shot(page, "phone");
});

test("every new event has its context, lines and answers in the words file", () => {
  const ev = words.ev as Record<string, { context: string; say: Record<string, string>; choices: Record<string, { label: string; reply: string }> }>;
  expect(Object.keys(ev).length).toBeGreaterThanOrEqual(150);
  for (const [id, e] of Object.entries(ev)) {
    expect(e.context.length, id).toBeGreaterThan(30);
    expect(Object.keys(e.say).length, id).toBeGreaterThan(0);
    for (const ch of Object.values(e.choices)) expect(ch.label && ch.reply, id).toBeTruthy();
  }
  for (const id of ["ringerNeeded", "disputeFiled", "flashBug", "rosterLock", "pingComplaint", "newConfig", "cafeClosing", "lanMoney"]) expect(ev[id], id).toBeTruthy();
});
