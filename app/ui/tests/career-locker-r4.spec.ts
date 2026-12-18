// The Locker room, round 4 (B6): the chat stays usable from 761 to 1200 px wide (U-002), a
// division in the words by its name (U-013), an answer the clan fund can't pay greyed out with why
// (U-014). Every request is faked (bots.config.ts). LS_SHOTS=<folder>: also takes pictures.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { careerTab, open } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
/** a picture at the window's real size (the layout under test depends on it) */
const shot = async (page: Page, name: string) => {
  if (process.env.LS_SHOTS) await page.screenshot({ path: `${process.env.LS_SHOTS}/locker-r4-${name}.png` });
};
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

type Ev = { id: string; who: string; chan: string; night: string; args: Record<string, unknown>; answer: number | null };
type Msg = { n: number; chan: string; who: string; key: string; args: Record<string, unknown>; night: string };

/** after-match plus the deck's promotion race in #clan (in Main, $12 in the fund: the pizza's $20
 *  can't be paid), with the "locker" part of the view as deck.rs writes it */
function career() {
  const v = fixture("after-match") as { career: { events: Ev[]; messages: Msg[]; fund: number }; locker?: unknown };
  const c = v.career;
  c.events.forEach((e) => (e.answer = e.answer ?? 0));
  c.fund = 12;
  let n = Math.max(...c.messages.map((m) => m.n));
  const say = (chan: string, who: string, key: string, args: Record<string, unknown>) => c.messages.push({ n: ++n, chan, who, key, args, night: "w1" });
  // (a busy channel: the log has lines to show)
  for (let i = 0; i < 6; i++) say("#clan", i % 2 ? "leek" : "celery", "irc.matchWon", { us: 16, them: 9 + i, vs: "Last Bullet", map: "de_dust2" });
  const race = { name: "Leek", g: "m", division: "main" };
  ["0", "1", "2"].forEach((i) => say("#clan", "leek", `lockerroom:ev.promotionRace.say.${i}`, race));
  c.events.push({ id: "promotionRace", who: "leek", chan: "#clan", night: "w1", args: race, answer: null });
  const i = c.events.length - 1;
  v.locker = { pending: [{ i, id: "promotionRace", key: "lockerroom:ev.promotionRace", ctx: "lockerroom:ev.promotionRace.context", choices: 3, default: 0, deck: true, fx: [[{ k: "teamUp" }], [{ k: "fundOut", n: 20 }, { k: "teamUp" }], []], affordable: [true, false, true] }] };
  return {
    v,
    handle: (path: string) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (path === "/api/career") return fixture("rooms-list");
      return structuredClone(v);
    },
  };
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
});

test("the division by its name, and an answer the fund can't pay greyed out with why", async ({ page }) => {
  const f = career();
  const { errors } = await open(page, { section: "career", handle: f.handle });
  await careerTab(page, "Locker room");
  await page.locator(".career-irc-chan").filter({ hasText: /#/ }).first().click();
  const box = page.locator(".career-irc-answer[data-event='promotionRace']");
  await expect(box.locator(".lk-ctx")).toContainText("move you up out of Main.");
  await expect(box.locator(".lk-ctx")).not.toContainText("out of main");
  const choices = box.locator(".lk-choice");
  await expect(choices).toHaveCount(3);
  await expect(choices.nth(0)).toBeEnabled();
  await expect(choices.nth(1)).toBeDisabled();
  await expect(choices.nth(1)).toContainText("The clan fund has $12: not enough for this one.");
  await expect(choices.nth(2)).toBeEnabled();
  expect(errors).toEqual([]);
});

for (const [w, h] of [[820, 600], [1024, 640], [1180, 800]]) {
  test(`${w}x${h}: the chat keeps its lines and the profile shows whole under it`, async ({ page }) => {
    await page.setViewportSize({ width: w, height: h });
    const f = career();
    const { errors } = await open(page, { section: "career", handle: f.handle });
    await careerTab(page, "Locker room");
    await page.locator(".career-irc-chan").filter({ hasText: /#/ }).first().click();
    await expect(page.locator(".career-irc-answer[data-event='promotionRace']")).toBeVisible();
    await page.locator(".career-irc-nick").first().click();
    const m = await page.evaluate(() => {
      const r = (s: string) => document.querySelector(s)!.getBoundingClientRect();
      const log = document.querySelector(".career-irc-log") as HTMLElement;
      const line = parseFloat(getComputedStyle(log).lineHeight) || 22;
      const person = document.querySelector(".career-person") as HTMLElement;
      return { lines: log.clientHeight / line, mainBottom: r(".career-irc-main").bottom, sideTop: r(".career-irc-side").top, mainW: r(".career-irc-main").width, boxW: r(".career-irc").width, cut: person.scrollHeight - person.clientHeight };
    });
    expect(m.lines, "lines the log shows").toBeGreaterThanOrEqual(6);
    expect(m.sideTop, "nicks and the profile under the chat").toBeGreaterThanOrEqual(m.mainBottom - 1);
    expect(m.mainW, "the chat gets the width").toBeGreaterThan(m.boxW * 0.6);
    expect(m.cut, "the profile isn't cut off").toBeLessThanOrEqual(1);
    expect(await noSideScroll(page)).toBe(true);
    await page.locator(".career-irc-main").evaluate((e) => e.scrollIntoView({ block: "start" }));
    await shot(page, `${w}x${h}`);
    await page.locator(".career-irc-side").scrollIntoViewIfNeeded();
    await shot(page, `${w}x${h}-profile`);
    expect(errors).toEqual([]);
  });
}
