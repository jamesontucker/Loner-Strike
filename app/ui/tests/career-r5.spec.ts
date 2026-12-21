// Review 2.0 round 5 (Career as a first-time player): the K-findings the panel shows, each from a
// fixture the Rust side wrote (tests/fixtures/career), changed only where the finding needs it.
// LS_SHOTS=<folder>: also a picture of each.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot, guideOff } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
type V = Record<string, any>; // eslint-disable-line @typescript-eslint/no-explicit-any
const fixture = (name: string): V => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));

/** the career's pages on a fixture, every request faked; posts: what the page sent */
async function visit(page: Page, v: V, tab: string, more: (path: string, post: boolean, body: unknown) => unknown = () => undefined) {
  const posts: [string, unknown][] = [];
  await page.addInitScript(
    ([tab, id]) => {
      localStorage.setItem("ls.career.inside", "1");
      localStorage.setItem("ls.career", id);
      localStorage.setItem("ls.career.tab", tab);
    },
    [tab, v.career.id] as const,
  );
  await guideOff(page, [v.career.id]);
  const r = await open(page, {
    section: "career",
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      const x = more(path, post, body);
      if (x !== undefined) return x;
      if (path === "/api/career") {
        const l = fixture("list");
        l.careers = [{ ...l.careers[0], id: v.career.id, name: v.career.clan.name }, ...l.careers.slice(1)];
        return l;
      }
      if (path === "/api/career/hall") return fixture("hall");
      return structuredClone(v);
    },
  });
  return { ...r, posts };
}

test.describe("Real time week strip", () => {
  // (the fixture's times were written in Pacific time: Wednesday Dec 9, the match Sunday Dec 13 7:30 pm)
  test.use({ timezoneId: "America/Los_Angeles" });

  test("K-08 / K-29: every timed night on its own date, and tonight's scrim is today", async ({ page }) => {
    const v = fixture("realtime");
    const nights = v.career.nights as V[];
    const w1 = nights.findIndex((n) => n.id === "w1");
    // a weekend cup's first round on Saturday at 2 pm, before Sunday's match night
    nights.splice(w1, 0, { ...nights[w1], id: "c3r1", kind: "cup", vs: v.career.others[0].id, at: nights[w1].at - 86400 - 5.5 * 3600, cup: "c3", cupName: "Frag Fest", round: 1 });
    const { errors } = await visit(page, v, "week");
    const day = (text: string) => page.locator(".wk-day").filter({ hasText: text });
    await expect(day("Rampage Gaming")).toContainText("Sun");
    await expect(day(v.career.others[0].name)).toContainText("Sat");
    // (the scrim can be played now: it's on today, Wednesday, and only today is "tonight")
    await expect(page.locator(".wk-day.now")).toContainText("Wed");
    await expect(page.locator(".wk-tonight")).toHaveCount(1);
    await shot(page, "career-r5-k08-strip");
    expect(errors).toEqual([]);
  });
});

test("K-11: Home's Next up says a cup game is a cup game, and a final a playoff", async ({ page }) => {
  const v = fixture("fresh");
  const n = (v.career.nights as V[])[0];
  Object.assign(n, { kind: "cup", cup: "c3", cupName: "Frag Fest", round: 3 });
  const { errors } = await visit(page, v, "week");
  await expect(page.locator(".hm-next")).toContainText("a cup game: win and you go on");
  await expect(page.locator(".hm-next")).not.toContainText("practice that counts a little");
  expect(errors).toEqual([]);
});

test("K-13 / K-38: the fund's ledger names a local sponsor and the clan's looks, never a raw key", async ({ page }) => {
  const v = fixture("more-full");
  const lines = [
    { key: "money.sponsor", amount: 6, who: "pixelCorner" },
    { key: "more.money.looks", amount: -25, item: "serverPack" },
    { key: "more.money.looks", amount: -20, item: "jerseys" },
  ];
  const led = (v.money.ledger ??= []);
  if (led.length) led[led.length - 1].lines.push(...lines);
  else led.push({ week: v.career.week, season: v.career.season, year: v.career.year, lines });
  const { errors } = await visit(page, v, "fund");
  const fund = page.locator(".career-fund-panel");
  await expect(fund).toContainText("Pixel Corner LAN Cafe");
  await expect(fund).toContainText("Server skin pack");
  await expect(fund).not.toContainText("career:");
  await expect(fund).not.toContainText("serverPack");
  expect(errors).toEqual([]);
});

test("K-21: Home's Needs you has the World Cyber Gathering choice, with its cost", async ({ page }) => {
  const { errors } = await visit(page, fixture("regions-invited"), "week");
  const needs = page.locator(".hm-needs");
  await expect(needs).toContainText("You're in the World Cyber Gathering");
  await expect(needs).toContainText("$160");
  await needs.getByRole("button", { name: "Decide" }).click();
  await expect(page.getByText("Go to the LAN").first()).toBeVisible();
  expect(errors).toEqual([]);
});

test("K-18: Relaxed: Home offers the replay of the night you lost", async ({ page }) => {
  const v = fixture("relaxed-lost");
  const lost = (v.career.nights as V[]).filter((n) => n.state === "done").pop()!;
  v.consequences = { ...v.consequences, replay: lost.id };
  const { errors } = await visit(page, v, "week");
  await expect(page.locator(".hm-needs")).toContainText("you can replay the night against");
  expect(errors).toEqual([]);
});

test("K-41: no Play now on the Get ready rail while the bots play the night", async ({ page }) => {
  const { errors } = await visit(page, fixture("simulating"), "night");
  await expect(page.locator(".hm-rail")).toBeVisible();
  await expect(page.locator(".hm-rail-play")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("K-19: a custom league's map nothing can download says so, not 'can't be downloaded right now'", async ({ page }) => {
  const v = fixture("fresh");
  const missing = { ok: false, error: "Tonight is on de_mycity, which isn't on this computer, and Loner-Strike can't download it.", missingMap: { map: "de_mycity", night: "scrim1", fetch: false, size: null, instead: "de_dust2" } };
  const { errors, posts } = await visit(page, v, "week", (path) => (path.endsWith("/play") ? missing : undefined));
  await page.locator(".wk-day.now").getByRole("button", { name: "Play it", exact: true }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("can't download it: it isn't one of the maps");
  await expect(ask).not.toContainText("right now");
  expect(posts.map((p) => p[0].split("/").pop())).not.toContain("get-map");
  expect(errors).toEqual([]);
});

test("K-20: the match page says the game closed with no result, and has the way on, as Home does", async ({ page }) => {
  const v = fixture("playing");
  v.game = { running: false, seen: true, since: 900, missed: false };
  const { errors } = await visit(page, v, "night");
  const closed = page.getByTestId("night-closed");
  await expect(closed).toContainText("No result came back");
  await expect(closed.getByRole("button", { name: "Play it again" })).toBeVisible();
  await expect(page.getByText("Finish it in the game.")).toHaveCount(0);
  await shot(page, "career-r5-k20-closed");
  expect(errors).toEqual([]);
});

test("K-24: a regional cup's third-place game isn't called the cup final", async ({ page }) => {
  const v = fixture("fresh");
  Object.assign((v.career.nights as V[])[0], { kind: "cup", rcup: "na", cupName: "CXL Cup", round: 3, stage: "third" });
  const { errors } = await visit(page, v, "week");
  await expect(page.locator(".wk-day.now")).toContainText("Cup third-place game");
  await expect(page.locator(".wk-day.now")).not.toContainText("Cup final");
  expect(errors).toEqual([]);
});

test("K-25: a Hardcore forfeit's result isn't read as a match played out", async ({ page }) => {
  const v = fixture("after-match");
  const n = (v.career.nights as V[]).filter((x) => x.state === "done" && x.result).pop()!;
  n.result.how = "forfeit";
  n.result.score = [5, 13];
  const { errors } = await visit(page, v, "result");
  await expect(page.locator("[data-forfeit-rounds]")).toContainText("A forfeit after");
  await expect(page.locator(".wk-coach-box")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Why you lost" })).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("K-32: the fragwire.net breadcrumb is the site's name, not a raw key", async ({ page }) => {
  const { errors } = await visit(page, fixture("more-full"), "m-news");
  await expect(page.getByText("fragwire.net").first()).toBeVisible();
  await expect(page.getByText("career:fragwire.net")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("K-33: Real time: no 'Ask to move it' inside the three days, it says why", async ({ page }) => {
  const { errors } = await visit(page, fixture("realtime-open"), "week");
  const clock = page.locator(".career-clock").first();
  await expect(clock.locator("[data-move-late]")).toContainText("at least three days ahead");
  await expect(clock.getByRole("button", { name: /Ask to move it/ })).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("K-43: a league of your own has no story region's note under it", async ({ page }) => {
  const { errors } = await visit(page, fixture("league-career"), "league");
  await expect(page.getByText("Every clan has a Kevin")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("K-45: your own clan with nobody signed has no 'Aim 0' bars", async ({ page }) => {
  const { errors } = await visit(page, fixture("own-new"), "team");
  await expect(page.locator("[data-no-strength]")).toContainText("Sign players in Tryouts");
  expect(errors).toEqual([]);
});

test("K-33: days ahead, 'Ask to move it' is still offered", async ({ page }) => {
  const v = fixture("realtime");
  const w1 = (v.career.nights as V[]).find((n) => n.id === "w1")!;
  w1.at = v.clock.now + 5 * 86400;
  // (the scrim turned down: the match night is tonight's, with its clock under the strip)
  Object.assign((v.career.nights as V[]).find((n) => n.id === "scrim1")!, { state: "done", how: "declined" });
  const { errors } = await visit(page, v, "week");
  await expect(page.locator(".career-clock").first().getByRole("button", { name: /Ask to move it/ })).toBeVisible();
  expect(errors).toEqual([]);
});
