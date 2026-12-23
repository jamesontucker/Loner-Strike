// The Career page (views/career/Career.tsx) with every request faked (bots.config.ts). The
// answers are fixtures the Rust side wrote from real results of Career nights played on the
// bench (career/mod.rs, career_ui_fixtures), so the page is tested against what the app sends.
// LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerTab, careerNav, newCareerStep, guideOff } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `career-${name}`);
const tab = (page: Page, name: string) => careerNav(page, name);
/** the result page (opened from a night on the week, or when a result comes in) */
// (the first start's asks answered before the reload: WebKit reports one answered while the page reloads
// as a page error, "... due to access control checks", for every one of them; the r65 triage run, :195)
const lastResult = async (page: Page) => {
  await page.evaluate(() => localStorage.setItem("ls.career.tab", "result"));
  await page.waitForLoadState("networkidle");
  await page.reload();
};
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

/** Career's answers: a list, and the open career's view (changed by what the page posts) */
function career(views: Record<string, unknown>, start: string, posts: [string, unknown][] = []) {
  let now = start;
  let listName = "list";
  const list = () => fixture(listName);
  return {
    posts,
    set: (v: string) => (now = v),
    useList: (name: string) => (listName = name),
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      // (crest pictures are written as a career opens: crestFiles.ts, career-clan.spec.ts tests them)
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return now === "none" ? { careers: [] } : list();
      if (path.endsWith("/consequences")) {
        const v = structuredClone(views[now]) as { consequences: { level: string; badgeLost: unknown } };
        if (v.consequences.level === "hardcore") v.consequences.badgeLost = { season: "spring", year: 2004 };
        v.consequences.level = (body as { level: string }).level;
        return (views[now] = v);
      }
      if (path.endsWith("/replay")) return (now = "after-scrim"), views[now];
      if (path.endsWith("/transfer")) return { ok: true, file: { format: "lscareer", transfer: "ab12" }, name: "transfer-ab12.lscareer", path: "/fake/careers/c-20430-1/transfer-ab12.lscareer" };
      if (path.endsWith("/transfer-file/save")) return { ok: true, file: "BH-transfer.lscareer", path: "/fake/BH-transfer.lscareer" };
      if (path.endsWith("/go-on")) return (now = "next-season"), views[now];
      if (path.endsWith("/league")) {
        const v = structuredClone(views[now]) as { career: { league: { paused?: boolean; running: unknown } } };
        const b = body as { paused?: boolean; rivals?: string };
        if (b.paused !== undefined) v.career.league.paused = b.paused;
        if (v.career.league.paused) v.career.league.running = null;
        if (b.rivals) (v as unknown as { rivals: string }).rivals = b.rivals;
        return (views[now] = v);
      }
      if (path.endsWith("/practice")) return views[now];
      if (path.endsWith("/call")) return { ok: true };
      if (path.endsWith("/why")) return { ok: true, round: (body as { round: number }).round, won: false, reasons: [{ key: "why.openedLost", args: { by: "clamp", of: "Vex", t: 12.4, traded: false } }, { key: "why.buys", args: { ours: "force", theirs: "full" } }, { key: "why.ended", args: { why: "defuse", won: false } }], said: null };
      if (path.endsWith("/role")) {
        const v = structuredClone(views[now]) as { role: Record<string, string> };
        Object.assign(v.role, body as object);
        return (views[now] = v);
      }
      if (path.endsWith("/kick")) return (now = "kicked"), { ...(views.kicked as object), kicked: { player: "leek", fate: "revenge" } };
      if (path.endsWith("/pace")) {
        const b = body as { what: string; on?: boolean };
        const v = structuredClone(views[now]) as { career: { nights: { id: string; auto?: boolean }[] }; clock: { pace: string; asked: number; discord?: boolean; lost: unknown } };
        if (b.what === "auto") v.career.nights.find((n) => n.id === "w1")!.auto = b.on;
        if (b.what === "reschedule") v.clock.asked += 1;
        if (b.what === "discord") v.clock.discord = true;
        if (b.what === "own") (v.clock.pace = "own"), (v.clock.lost = { season: "spring", year: 2004 });
        views[now] = v;
        return b.what === "reschedule" ? { ...v, agreed: false } : v;
      }
      if (path === "/api/career/world") return fixture("world");
      if (path === "/api/career/hall") return fixture("hall");
      if (path.endsWith("/finale")) return (now = (body as { what: string }).what === "continue" ? "next-season" : "fresh"), views[now];
      if (path === "/api/career/new") return (now = (body as { kind?: string })?.kind === "own" ? "own-new" : (body as { kind?: string })?.kind === "takeover" ? "takeover" : "fresh"), views[now];
      if (path.endsWith("/play")) return (now = "playing"), views.playing;
      if (path.endsWith("/skip")) return (now = "simulating"), views.simulating;
      if (path.endsWith("/stop")) return { ok: true };
      if (path.endsWith("/decline")) return views[now];
      if (path.endsWith("/tryout")) return (now = "own-tryouts"), views[now];
      if (path.endsWith("/next-season")) return (now = "next-season"), views[now];
      if (path.endsWith("/import")) return { ...(views[now] as object), imported: { candidates: 1 } };
      if (path.endsWith("/roster")) return { format: "lsroster", version: 1, clan: { name: "Midnight Mice", tag: "MM" }, players: [] };
      if (path.endsWith("/say")) {
        const v = structuredClone(views[now]) as { career: { messages: { n: number }[]; events: { answer: number | null; who: string }[]; players: { id: string; name: string; clan: string }[]; clan: { id: string } }; counted?: number | null; reply?: boolean; replies?: string[]; chan?: string; talk?: boolean };
        const b = body as { chan: string; to: string; text: string; event: number | null };
        // (as the app, irc.rs: the line names who it's to; a /msg goes to their query window)
        const msg = /^\/msg\s+(\S+)\s+(.*)$/i.exec(b.text);
        const chan = msg ? v.career.players.find((p) => p.name.toLowerCase() === msg[1].toLowerCase())?.id ?? b.chan : b.chan;
        const text = msg ? msg[2] : b.text;
        const named = chan.startsWith("#") ? v.career.players.filter((p) => p.clan === v.career.clan.id && text.toLowerCase().includes(p.name.toLowerCase())).map((p) => p.id) : [];
        const n = Math.max(999, ...v.career.messages.map((m) => m.n)) + 1;
        v.career.messages.push({ n, chan, who: "you", key: "talk.raw", args: { text, ...(named.length ? { to: named, at: [] } : {}) }, night: "" } as never);
        if (b.event !== null) v.career.events[b.event].answer = 0;
        v.counted = b.event === null ? null : 0;
        // (as the app: talk always gets a reply; an event's answer only the model's extra one)
        v.reply = b.event === null || !!v.talk;
        v.replies = !v.reply ? [] : !chan.startsWith("#") ? [chan] : named.length ? named : [b.to || "leek"];
        v.chan = chan;
        return (views[now] = v);
      }
      if (path.endsWith("/reply")) {
        // their reply: the model's words when it's on, else a written line (talk.w.*); to you when your line named them
        const v = structuredClone(views[now]) as { career: { messages: { n: number; chan: string; who: string; args: { to?: string[] } }[] }; talk?: boolean; how?: string };
        const b = body as { chan: string; to: string };
        const mine = [...v.career.messages].reverse().find((m) => m.chan === b.chan && m.who === "you");
        const to = mine?.args.to?.includes(b.to) ? { to: ["you"] } : {};
        const n = Math.max(1000, ...v.career.messages.map((m) => m.n)) + 1;
        v.career.messages.push((v.talk ? { n, chan: b.chan, who: b.to, key: "talk.raw", args: { text: "lol ya im here", ...to }, night: "" } : { n, chan: b.chan, who: b.to, key: "talk.w.ask.1", args: { ...to }, night: "" }) as never);
        v.how = v.talk ? "ai" : "written";
        return (views[now] = v);
      }
      if (path.endsWith("/query")) {
        const v = structuredClone(views[now]) as { career: { queries?: { open?: string[]; closed?: Record<string, number> } } };
        const b = body as { do: string; who: string };
        const q = v.career.queries ?? {};
        q.open = (q.open ?? []).filter((x) => x !== b.who).concat(b.do === "open" ? [b.who] : []);
        if (b.do === "close") q.closed = { ...(q.closed ?? {}), [b.who]: 99999 };
        v.career.queries = q;
        return (views[now] = v);
      }
      if (path.endsWith("/worlds")) return (now = (body as { what: string }).what === "go" ? "worlds-veto" : now), views[now];
      if (path.endsWith("/level")) {
        const v = structuredClone(views[now]) as { career: { league: { level: string } } };
        v.career.league.level = (body as { level: string }).level;
        return (views[now] = v);
      }
      if (path.endsWith("/answer")) return (now = "answered"), views.answered;
      return views[now];
    },
  };
}
// (inside the open career, as after Continue: the Careers start page has its own tests)
test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  // (the first-week guide has its own test in career-ux.spec.ts)
  await guideOff(page);
});

const VIEWS = () => Object.fromEntries(["fresh", "playing", "simulating", "stopped", "after-scrim", "answered", "after-match", "league", "own-new", "own-tryouts", "season-end", "next-season", "worlds-invited", "worlds-veto", "relaxed-lost", "hardcore-warn", "dead", "realtime", "realtime-open", "realtime-noshow", "kicked", "takeover", "role", "practice", "finale", "calling"].map((n) => [n, fixture(n)]));

test("first time: start a career, then the week", async ({ page }) => {
  const c = career(VIEWS(), "none");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await expect(page.getByRole("heading", { name: "Run a Counter-Strike clan", level: 1 })).toBeVisible();
  await shot(page, "first");
  // New career opens on Quick start
  await page.getByRole("button", { name: "Start your first career" }).click();
  await page.locator("[data-quick-start]").getByRole("button", { name: "Start career" }).click();
  await expect(page.locator(".career-menu-who .career-menu-name b")).toHaveText("Ascension");
  expect(c.posts.map(([p]) => p)).toEqual(["/api/career/new"]);
  // the two nights, the scrim first with Play; tonight's five with their numbers
  const nights = page.locator(".career-night");
  await expect(nights).toHaveCount(2);
  await expect(nights.nth(0)).toContainText("Hiisi");
  await expect(nights.nth(0)).toContainText("12 rounds");
  await expect(nights.nth(1)).toContainText("Rampage Gaming");
  await expect(nights.nth(1)).toContainText("League round 1");
  await expect(nights.nth(0).getByRole("button", { name: "Play it", exact: true })).toBeEnabled();
  await expect(nights.nth(1).getByRole("button")).toHaveText(["Get ready"]);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "week");
  // tonight's five and the bench: the Team tab
  await tab(page, "Team").click();
  await expect(page.locator(".team-plate b")).toHaveText(["Mara", "Vex", "You", "Sable", "Jace"]);
  await expect(page.locator(".team-bench")).toContainText("Ethan007");
  await tab(page, "Week").click();
  expect(errors).toEqual([]);
});

test("playing a night: it starts the game, then shows the live score", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  await open(page, { section: "career", handle: c.handle, game_open: true });
  const play = page.locator(".career-night").first().getByRole("button", { name: "Play it", exact: true });
  await play.click();
  await expect(page.locator(".career-playing")).toContainText("Round 8 of 12: 4 - 3");
  expect(c.posts).toEqual([["/api/career/c-20430-1/play", { night: "scrim1", how: "play", resume: false, lang: expect.any(String) }]]);
  await expect(page.locator(".career-playing")).toContainText("Finish it in the game");
  await shot(page, "playing");
});

test("a night with no result back: play it again", async ({ page }) => {
  const c = career(VIEWS(), "playing");
  await open(page, { section: "career", handle: c.handle });
  await expect(page.locator(".career-playing")).toContainText("No result came back");
  await expect(page.getByRole("button", { name: "Play it again" })).toBeEnabled();
});

test("after the scrim: the Locker room waits, the answers go back", async ({ page }) => {
  const views = VIEWS();
  const c = career(views, "after-scrim");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  // the match night waits for the Locker room
  // (careerfix: the night names whose question holds it)
  await expect(page.locator(".career-night").nth(1)).toContainText("Sable's question in the Locker room holds tonight: answer it first.");
  await expect(tab(page, "Locker room")).toContainText(String(views["after-scrim"].waiting));
  await tab(page, "Locker room").click();
  const log = page.getByRole("log");
  await expect(log).toContainText("vs Hiisi");
  // the event's lines, then its numbered answers
  const answers = page.locator(".career-irc-choice");
  await expect(answers.first()).toBeVisible();
  // who's waiting is shown with what they remember
  await expect(page.locator(".career-person h4")).toContainText("remembers");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "locker");
  await answers.first().click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0][0]).toBe("/api/career/c-20430-1/answer");
  expect(c.posts[0][1]).toEqual({ event: expect.any(Number), choice: 0 });
  // all answered: no choices left anywhere, and the match can be played
  await expect(page.locator(".career-irc-choice")).toHaveCount(0);
  await tab(page, "Week").click();
  await expect(page.locator(".career-night").nth(1).getByRole("button", { name: "Play it", exact: true })).toBeEnabled();
  expect(errors).toEqual([]);
});

test("the result: score, player of the match, rounds, scoreboards, what it changed", async ({ page }) => {
  const views = VIEWS();
  const c = career(views, "after-match");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await lastResult(page);
  const match = views["after-match"].career.nights[1].result;
  const [us, them] = match.score;
  await expect(page.locator(".career-hero h1")).toHaveText(us > them ? "Victory" : us < them ? "Defeat" : "Draw");
  await expect(page.locator(".career-hero-score")).toHaveText(`${us} : ${them}`);
  await expect(page.locator(".career-board")).toHaveCount(1);
  await expect(page.locator(".career-board tbody tr")).toHaveCount(match.teams[0].length + match.teams[1].length);
  await expect(page.locator(".career-potm b")).not.toBeEmpty();
  await expect(page.locator(".career-changed")).toContainText("remembers");
  // the scrim's result too
  await page.getByRole("button", { name: /Scrim: vs Hiisi/ }).click();
  await expect(page.locator(".career-hero")).toContainText("Hiisi");
  expect(await noSideScroll(page)).toBe(true);
  await page.getByRole("button", { name: /Match night: vs Rampage Gaming/ }).click();
  await shot(page, "result");
  expect(errors).toEqual([]);
});

test("Play links back to the career", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  await open(page, { section: "play", handle: c.handle });
  await expect(page.locator(".continue-career")).toContainText("Continue your career: Ascension, Spring 2004 week 1");
  await page.locator(".continue-career").getByRole("button", { name: "Open Career" }).click();
  await expect(page.locator(".career-menu-who")).toContainText("Ascension");
});

test("skip: bots play it on a hidden server, with its progress and Stop", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  const night = page.locator(".career-night").first();
  // the three ways, and who plays for you
  await expect(night.getByRole("button", { name: "Play it", exact: true })).toBeVisible();
  await expect(night.getByRole("button", { name: "Watch" })).toBeVisible();
  await expect(night.locator(".career-ways-note")).toContainText("Ethan007 plays for you");
  await night.getByRole("button", { name: "Let bots play", exact: true }).click();
  await expect(night).toContainText("Bots are playing it (3x)");
  await expect(night.locator(".career-live-score")).toHaveText("Round 5 of 12: 2 - 2");
  await expect(night.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "40");
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/skip", { night: "scrim1", resume: false }]);
  // your five without you: the bench plays, and nobody's left on it
  await shot(page, "simulating");
  await tab(page, "Team").click();
  await expect(page.locator(".team-plates")).toContainText("Ethan007");
  await expect(page.locator(".team-plates")).not.toContainText("You");
  await tab(page, "Week").click();
  await night.getByRole("button", { name: "Stop" }).click();
  await expect.poll(() => c.posts.map(([p]) => p)).toContain("/api/career/c-20430-1/stop");
  expect(errors).toEqual([]);
});

test("a stopped night goes on from its last round, or starts over", async ({ page }) => {
  const c = career(VIEWS(), "stopped");
  await open(page, { section: "career", handle: c.handle });
  const night = page.locator(".career-night").first();
  await expect(night).toContainText("Stopped after round 7");
  // (U-062: the pause in Career's words, with the button and the round; never "map simulator")
  await expect(night).toContainText("Paused: you opened Counter-Strike");
  await expect(night).toContainText("press Let bots play: bots go on from round 8");
  await expect(night).not.toContainText("map simulator");
  await shot(page, "stopped");
  await night.getByRole("button", { name: "Go on: play" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/play", { night: "scrim1", how: "play", resume: true, lang: expect.any(String) }]);
});

test("watch: you spectate, the bench plays", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  await open(page, { section: "career", handle: c.handle });
  await page.locator(".career-night").first().getByRole("button", { name: "Watch" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/play", { night: "scrim1", how: "watch", resume: false, lang: expect.any(String) }]);
});

test("the coach's notes on the result", async ({ page }) => {
  const views = VIEWS();
  const c = career(views, "after-match");
  await open(page, { section: "career", handle: c.handle });
  await lastResult(page);
  const notes = views["after-match"].career.nights[1].result.coach;
  expect(notes.length).toBeGreaterThan(0);
  await expect(page.locator(".career-note")).toHaveCount(notes.length);
  await expect(page.locator(".career-note .career-note-kind").first()).toHaveText(/Keep doing this|This cost you|Try this next time/);
  // a night with no recording: said, and no Watch in Replay
  await expect(page.getByRole("button", { name: "Watch in Replay" })).toHaveCount(0);
  await expect(page.locator(".career-coach-note")).toBeVisible();
});

test("during a Career night, Play's quick controls are the night's", async ({ page }) => {
  await open(page, { section: "play", live: true, state: { mode: "match", lsc: 1, nextmap: "cs_havana" } });
  const quick = page.locator(".quick");
  await expect(quick).toContainText("Career night: the map, bots and rounds are the night's.");
  for (const name of ["Map", "Round", "You"]) await expect(quick.getByRole("button", { name, exact: true })).toHaveCount(0);
  await expect(quick.getByRole("group", { name: "Bots" })).toHaveCount(0);
  await expect(page.locator(".strip-next")).toHaveCount(0);
  // an ordinary game keeps them
  await page.unrouteAll({ behavior: "ignoreErrors" });
  await open(page, { section: "play", live: true, state: { mode: "match", nextmap: "cs_havana" } });
  await expect(page.locator(".quick").getByRole("button", { name: "Map", exact: true })).toBeVisible();
});

test("the league: the table, the week's matches and how each was played, the level, the news", async ({ page }) => {
  const c = career(VIEWS(), "league");
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "League").click();
  const rows = page.locator(".career-table tbody tr");
  await expect(rows).toHaveCount(8);
  // the playoff line under 4th, you marked, Rampage Gaming the rival
  await expect(rows.nth(3)).toHaveClass(/cut/);
  await expect(page.locator(".career-table tr.you")).toHaveCount(1);
  await expect(page.locator(".career-table tr", { hasText: "Rampage Gaming" }).locator(".career-rival")).toBeVisible();
  // the week's matches: real ones played by bots, the league report's, one being played now
  await expect(page.locator('.career-fx-how[data-how="quick"]').first()).toHaveText("League report");
  await expect(page.locator(".career-fixture", { hasText: "Round 12 of 30" })).toHaveCount(1);
  // the newest week first: your next night's week, then the one being played, then the last
  const heads = await page.locator(".career-league h2, .career-league h3").allTextContents();
  const weekHeads = heads.filter((h) => /^Week \d+$/.test(h.trim())).map((h) => Number(h.trim().slice(5)));
  expect(weekHeads.length).toBeGreaterThan(1);
  expect([...weekHeads].sort((x, y) => y - x)).toEqual(weekHeads);
  await expect(page.locator(".career-news li").first()).toBeVisible();
  await shot(page, "league");
  // the level (Match simulation, in Career settings): Balanced now; Quick posts and shows
  await expect(page.locator(".lg-settings-link")).toContainText("Match simulation: Balanced.");
  await page.locator(".lg-settings-link").getByRole("button", { name: "Career settings" }).click();
  await expect(page.getByRole("radio", { name: /Balanced/ })).toHaveAttribute("aria-checked", "true");
  await page.getByRole("radio", { name: /Quick/ }).click();
  await expect(page.getByRole("radio", { name: /Quick/ })).toHaveAttribute("aria-checked", "true");
  expect(c.posts.some(([p, b]) => p.endsWith("/level") && (b as { level: string }).level === "quick")).toBe(true);
  expect(await noSideScroll(page)).toBe(true);
});

test("a scrim can be turned down", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  await open(page, { section: "career", handle: c.handle });
  const scrim = page.locator(".career-night").first();
  await expect(scrim.getByRole("button", { name: "Turn it down" })).toBeVisible();
  // a match night can't be
  await expect(page.locator(".career-night").nth(1).getByRole("button", { name: "Turn it down" })).toHaveCount(0);
  await scrim.getByRole("button", { name: "Turn it down" }).click();
  await expect(page.getByText("Scrim turned down.")).toBeVisible();
  expect(c.posts.some(([p, b]) => p.endsWith("/decline") && (b as { night: string }).night === "scrim1")).toBe(true);
});

test("your own clan: make it, then tryouts", async ({ page }) => {
  const c = career(VIEWS(), "none");
  await open(page, { section: "career", handle: c.handle });
  await page.getByRole("button", { name: "Start your first career" }).click();
  await newCareerStep(page, "Your clan");
  await page.getByRole("button", { name: /Build your own/ }).click();
  await shot(page, "first-choice");
  const form = page.locator(".career-own");
  const begin = page.locator(".rooms-ncr").getByRole("button", { name: "Start career" });
  await expect(begin).toBeDisabled();
  await form.getByLabel("Clan name").fill("Midnight Mice");
  await form.getByLabel("Tag", { exact: true }).fill("MM");
  await form.getByLabel("Tag style").selectOption("tag|");
  await form.getByLabel("Home country").selectOption("fi");
  await begin.click();
  const made = c.posts.find(([p]) => p === "/api/career/new");
  expect(made?.[1]).toMatchObject({ kind: "own", name: "Midnight Mice", tag: "MM", style: "tag|", region: "fi" });
  // tryouts first: nobody signed, eight candidates with ranges
  await expect(page.locator(".career").first()).toHaveAttribute("data-tab", "tryouts");
  await expect(page.locator(".career-cand")).toHaveCount(8);
  await expect(page.locator(".career-tryouts .career-warn")).toContainText("Sign 4");
  await expect(page.locator(".career-cand").first().locator(".career-range").first()).toBeVisible();
  // a report, then the view with two signed
  await page.locator(".career-cand").first().getByRole("button", { name: "Read the report" }).click();
  await expect(page.locator(".career-tryouts .career-player")).toHaveCount(2);
  await expect(page.locator(".career-cand")).toHaveCount(6);
  await expect(page.locator(".career-cand", { hasText: "The report says" })).toHaveCount(1);
  await shot(page, "tryouts");
  expect(await noSideScroll(page)).toBe(true);
});

test("the end of a season: how it ended, up the ladder, the next season", async ({ page }) => {
  const c = career(VIEWS(), "season-end");
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "League").click();
  await expect(page.locator(".career-ended")).toContainText("Champions of the CXL Open");
  await expect(page.locator(".career-next-div")).toHaveText("Promoted: next season you play in Main.");
  await shot(page, "season-end");
  await page.getByRole("button", { name: "Start next season" }).click();
  expect(c.posts.some(([p]) => p.endsWith("/next-season"))).toBe(true);
  await expect(page.locator(".career-menu-line")).toContainText("Summer 2004 · week 1");
  await expect(page.getByRole("heading", { name: /CXL Main/i })).toBeVisible();
  // (the season before: League's line, then League › Past seasons; UX-d P6)
  await expect(page.locator("[data-past-line]")).toContainText("finished 1 of 8");
  await careerTab(page, "past seasons");
  await expect(page.locator(".career-history li")).toHaveCount(1);
  await expect(page.locator(".career-history li").first()).toContainText("finished 1 of 8");
  await tab(page, "League").click();
  await shot(page, "next-season");
  expect(await noSideScroll(page)).toBe(true);
});

test("the World Cyber Gathering: invited, going, the groups and the map veto", async ({ page }) => {
  const c = career(VIEWS(), "worlds-invited");
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "League").click();
  const go = page.getByRole("button", { name: /Go to the LAN/ });
  await expect(go).toBeEnabled();
  await shot(page, "worlds-invited");
  await go.click();
  expect(c.posts.some(([p, b]) => p.endsWith("/worlds") && (b as { what: string }).what === "go")).toBe(true);
  // (the fake answers with the group days already played: the page opens their result, as it does for a
  // player; once it's open, back to the League)
  await expect(page.getByRole("heading", { name: "Victory", level: 1 })).toBeVisible();
  await tab(page, "League").click();
  // the groups: two tables of four; you won yours; the semifinal waits for your strike
  await expect(page.locator(".career-worlds-groups table")).toHaveCount(2);
  await expect(page.locator(".career-worlds-groups tr.you")).toHaveCount(1);
  await expect(page.locator(".career-veto")).toBeVisible();
  await expect(page.locator(".career-veto").getByRole("button", { name: /^Strike / })).toHaveCount(5);
  await shot(page, "worlds-veto");
  await page.locator(".career-veto").getByRole("button", { name: "Strike de_nuke" }).click();
  expect(c.posts.some(([p, b]) => p.endsWith("/worlds") && (b as { what: string; map: string }).map === "de_nuke")).toBe(true);
  expect(await noSideScroll(page)).toBe(true);
});

test("with AI Conversation on: type your own answer in the Locker room", async ({ page }) => {
  const views = VIEWS();
  (views["after-scrim"] as { talk?: boolean }).talk = true;
  const c = career(views, "after-scrim");
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "Locker room").click();
  const input = page.getByRole("textbox", { name: "Or type your own answer" });
  await expect(input).toBeVisible();
  // the written choices are still there beside it
  await expect(page.locator(".career-irc-choice").first()).toBeVisible();
  await input.fill("you're a legend, thanks");
  await page.getByRole("button", { name: "Send" }).click();
  const sent = c.posts.find(([p]) => p.endsWith("/say"));
  expect(sent?.[1]).toMatchObject({ text: "you're a legend, thanks" });
  expect(((sent?.[1] as { labels: string[] }).labels ?? []).length).toBeGreaterThan(1);
  await expect(page.getByText(/^Counted as:/)).toBeVisible();
  await expect(page.locator(".career-irc-line.you").last()).toContainText("you're a legend, thanks");
  // the model's words after the written reply; no hint with it on
  await expect(page.locator(".career-irc-log")).toContainText("lol ya im here", { timeout: 8000 });
  await expect(page.locator(".career-irc-hint")).toHaveCount(0);
  await shot(page, "talk");
});

test("without AI Conversation: typing still gets an answer, a written one in their style, and a hint", async ({ page }) => {
  const c = career(VIEWS(), "after-scrim");
  // (the reply takes a moment: they're shown typing meanwhile)
  await open(page, { section: "career", handle: c.handle, slow: { "/api/career/c-20430-1/reply": 1500 } });
  await tab(page, "Locker room").click();
  // #clan: Sable's question waits there; the written choices stay, and you can type too
  await expect(page.locator(".career-irc-choice").first()).toBeVisible();
  await page.locator(".career-irc-chans").getByRole("button", { name: "#find-a-scrim" }).click();
  const input = page.locator(".career-irc-type input");
  await expect(input).toBeVisible();
  await expect(page.locator(".career-irc-hint")).toContainText("Turn on AI Conversation");
  await input.fill("anyone up for a scrim tonight?");
  await page.getByRole("button", { name: "Send" }).click();
  await expect(page.locator(".career-irc-line.you").last()).toContainText("anyone up for a scrim tonight?");
  await expect(page.locator(".career-irc-typing")).toContainText("is typing…");
  // the written line arrives (career.json talk.w.ask.1), typed their way; then the typing goes
  await expect(page.locator(".career-irc-log")).toContainText(/ya probably/i, { timeout: 8000 });
  await expect(page.locator(".career-irc-typing")).toHaveCount(0);
  const reply = c.posts.find(([p]) => p.endsWith("/reply"));
  expect(reply?.[1]).toMatchObject({ chan: "#find-a-scrim", text: "anyone up for a scrim tonight?", event: null });
  await shot(page, "talk-written");
});

test("Locker room IRC: picking a nick only shows them; @ and Tab complete nicks; who a line is to is in the line", async ({ page }) => {
  const c = career(VIEWS(), "after-scrim");
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "Locker room").click();
  await page.locator(".career-irc-chans").getByRole("button", { name: "#find-a-scrim" }).click();
  // (the owner: a nick picked on the right made every line go to them. Now it only shows who they are)
  await page.locator(".career-irc-nicks").getByRole("button", { name: "Mara" }).click();
  await expect(page.locator(".career-person h3")).toHaveText("Mara");
  const input = page.locator(".career-irc-type input");
  await input.fill("anyone up tonight?");
  await page.getByRole("button", { name: "Send" }).click();
  await expect.poll(() => c.posts.filter(([p]) => p.endsWith("/say")).length).toBe(1);
  expect(c.posts.find(([p]) => p.endsWith("/say"))?.[1]).toMatchObject({ chan: "#find-a-scrim", to: "", text: "anyone up tonight?" });
  // "@" lists who's here as you type; Enter picks
  await input.fill("");
  await input.pressSequentially("@ve");
  const list = page.getByRole("listbox", { name: "Nicks" });
  await expect(list.getByRole("option")).toHaveText(["Vex"]);
  await input.press("Enter");
  await expect(input).toHaveValue("@Vex ");
  // Tab completes a nick you started, "nick: " at the start of the line
  await input.fill("");
  await input.pressSequentially("mar");
  await input.press("Tab");
  await expect(input).toHaveValue("Mara: ");
  await input.pressSequentially("you on?");
  await page.getByRole("button", { name: "Send" }).click();
  // (her reply to a line that named her: the nick highlight)
  await expect(page.locator(".career-irc-line.hl")).toHaveCount(1, { timeout: 8000 });
  expect(c.posts.filter(([p]) => p.endsWith("/reply")).map(([, b]) => (b as { to: string }).to)).toContain("celery");
  await shot(page, "irc-mention");
});

test("Locker room IRC: queries open by double-click or /msg, close with ×; /help and unknown commands answer the IRC way", async ({ page }) => {
  const c = career(VIEWS(), "after-scrim");
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "Locker room").click();
  await page.locator(".career-irc-chans").getByRole("button", { name: "#find-a-scrim" }).click();
  const input = page.locator(".career-irc-type input");
  await input.fill("/dance");
  await page.getByRole("button", { name: "Send" }).click();
  await expect(page.locator(".career-irc-note").last()).toHaveText("* DANCE Unknown command");
  await input.fill("/help");
  await page.getByRole("button", { name: "Send" }).click();
  await expect(page.locator(".career-irc-note").last()).toContainText("/msg");
  await input.fill("/msg nobodyhere hi");
  await page.getByRole("button", { name: "Send" }).click();
  await expect(page.locator(".career-irc-note").last()).toContainText("nobodyhere: No such nick/channel");
  expect(c.posts.filter(([p]) => p.endsWith("/say"))).toHaveLength(0);
  // double-click a nick: their query window, named after them
  await page.locator(".career-irc-nicks").getByRole("button", { name: "Jace" }).dblclick();
  expect(c.posts.find(([p]) => p.endsWith("/query"))?.[1]).toEqual({ do: "open", who: "squishy" });
  // (his window has his question waiting: its "!")
  await expect(page.locator(".career-irc-chan[aria-current]")).toHaveText("Jace!");
  await expect(page.locator(".career-irc-topic b")).toHaveText("Jace");
  // /msg from a channel: the line goes to their window, only they answer
  await page.locator(".career-irc-chans").getByRole("button", { name: "#find-a-scrim" }).click();
  await input.fill("/msg Vex u good?");
  await page.getByRole("button", { name: "Send" }).click();
  await expect(page.locator(".career-irc-chan[aria-current]")).toHaveText("Vex!");
  await expect(page.locator(".career-irc-line.you").last()).toContainText("u good?");
  await expect.poll(() => c.posts.filter(([p]) => p.endsWith("/reply")).length).toBe(1);
  expect(c.posts.find(([p]) => p.endsWith("/reply"))?.[1]).toMatchObject({ chan: "leek", to: "leek" });
  await shot(page, "irc-query");
  // × closes it
  await page.getByRole("button", { name: "Close Vex" }).click();
  await expect(page.locator(".career-irc-chan[aria-current]")).not.toHaveText(/^Vex/);
  expect(c.posts.filter(([p]) => p.endsWith("/query")).at(-1)?.[1]).toEqual({ do: "close", who: "leek" });
});

test("make a player on a budget and bring him to tryouts", async ({ page }) => {
  const c = career(VIEWS(), "own-tryouts");
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "Tryouts").click();
  const make = page.locator(".career-make");
  await make.getByLabel("Name").fill("Sw3de");
  // over the budget: can't bring him
  await make.getByRole("slider", { name: "Aim" }).fill("95");
  await make.getByRole("slider", { name: "Reflexes" }).fill("95");
  await expect(make.getByText(/points? over the budget/)).toBeVisible();
  await expect(make.getByRole("button", { name: "Bring him to tryouts" })).toBeDisabled();
  await make.getByRole("slider", { name: "Reflexes" }).fill("40");
  await expect(make.getByText(/points? left/)).toBeVisible();
  await make.getByRole("button", { name: "Bring him to tryouts" }).click();
  const sent = c.posts.find(([p]) => p.endsWith("/import"));
  expect(sent?.[1]).toMatchObject({ as: "candidates" });
  const file = JSON.parse((sent?.[1] as { text: string }).text);
  expect(file).toMatchObject({ format: "lsplayer", name: "Sw3de" });
  expect(file.stats.aim).toBe(95);
  await expect(page.getByText("1 new in #findclan.")).toBeVisible();
  await shot(page, "make-player");
});

test("answering in a private message keeps it open; the reply arrives after a typing delay; the jerseys cost $20", async ({ page }) => {
  await page.clock.install();
  const views = VIEWS();
  const c = career(views, "after-scrim");
  const before = (views["after-scrim"] as { career: { fund: number } }).career.fund;
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "Locker room").click();
  await page.locator(".career-irc-chans").getByRole("button", { name: /^Vex/ }).click();
  await expect(page.locator(".career-irc-topic b")).toHaveText("Vex");
  const lastClock = await page.locator(".career-irc-time").last().textContent();
  await page.locator(".career-irc-choice").first().click();
  await expect(page.locator(".career-menu-fund")).toContainText(`$${before - 20}`);
  // not instant: nothing yet; the view stays with Vex
  await expect(page.locator(".career-irc-log")).not.toContainText("ok but i want number 69");
  await page.clock.runFor(12_000);
  await expect(page.locator(".career-irc-topic b")).toHaveText("Vex");
  await expect(page.locator(".career-irc-log")).toContainText("ok but i want number 69");
  // the clock moved on
  const newClock = await page.locator(".career-irc-time").last().textContent();
  expect((newClock ?? "") > (lastClock ?? "")).toBe(true);
});

test("answering in the clan channel keeps it open; a reply elsewhere gets its mark", async ({ page }) => {
  await page.clock.install();
  const c = career(VIEWS(), "after-scrim");
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "Locker room").click();
  await page.locator(".career-irc-chans").getByRole("button", { name: /^#ascension/ }).click();
  await page.locator(".career-irc-choice").first().click();
  await page.clock.runFor(60_000);
  await expect(page.locator(".career-irc-topic b")).toHaveText("#ascension");
});

test("the round boxes have a legend and each round its story", async ({ page }) => {
  const c = career(VIEWS(), "after-match");
  await open(page, { section: "career", handle: c.handle });
  await lastResult(page);
  await page.locator(".wk-coach-box").getByRole("button", { name: "Why you lost" }).click();
  await expect(page.locator(".wk-legend")).toContainText("the coach has a note");
  await expect(page.locator(".career-rounds .career-round").first()).toHaveAttribute("title", /Round 1/);
  await expect(page.locator(".wk-rtab tbody tr").first()).toContainText(/ by .*, 0:\d\d/);
});

test("Consequences: picked at the start, Hardcore warned about", async ({ page }) => {
  const c = career(VIEWS(), "none");
  await open(page, { section: "career", handle: c.handle });
  await page.getByRole("button", { name: "Start your first career" }).click();
  await newCareerStep(page, "How it plays");
  const levels = page.getByRole("radiogroup", { name: "Consequences" });
  await expect(levels.getByRole("radio")).toHaveText([/^Relaxed/, /^Standard/, /^Hardcore/]);
  await expect(levels.getByRole("radio", { name: /^Standard/ })).toHaveAttribute("aria-checked", "true");
  await levels.getByRole("radio", { name: /^Hardcore/ }).click();
  await expect(page.getByText("Hardcore can't be turned on later.")).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "fate-first");
  await page.getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/new", { consequences: "hardcore", pace: "own", women: 10, rivals: "normal", role: "player", pos: "anchor", caller: "bot" }]);
});

test("Relaxed: a lost night can be replayed, and a stopped night start over", async ({ page }) => {
  const c = career(VIEWS(), "relaxed-lost");
  await open(page, { section: "career", handle: c.handle });
  await expect(page.locator(".career-badge")).toHaveText(/^Relaxed/);
  await lastResult(page);
  await expect(page.locator(".career-hero h1")).toHaveText("Defeat");
  await shot(page, "fate-replay");
  await page.getByRole("button", { name: "Replay this night" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Replay this night" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/replay", { night: "w1" }]);
  await expect(careerNav(page, "Home")).toHaveAttribute("data-open", "true");
});

test("Standard: no replay, and a stopped night only goes on", async ({ page }) => {
  const c = career(VIEWS(), "stopped");
  await open(page, { section: "career", handle: c.handle });
  const night = page.locator(".career-night").first();
  await expect(night).toContainText("goes on from where it stopped");
  await expect(night.getByRole("button", { name: "Start it over" })).toHaveCount(0);
  c.set("after-match");
  await page.reload();
  await lastResult(page);
  await expect(page.locator(".career-hero h1")).toHaveText("Defeat");
  await expect(page.getByRole("button", { name: "Replay this night" })).toHaveCount(0);
});

test("Hardcore: the badge, warnings, the last stop, a transfer instead of an export, easing it", async ({ page }) => {
  const c = career(VIEWS(), "hardcore-warn");
  await open(page, { section: "career", handle: c.handle });
  await expect(page.locator(".career-badge")).toHaveText(/^Hardcore/);
  // (S-06, UX-d P3: Hardcore's three ways to die are in Needs you as meters, each with where to act on it)
  const warn = page.locator(".hm-needs");
  await expect(warn.locator("[data-fate=money]")).toContainText("3 of 5 match weeks unpaid this season");
  await expect(warn.locator("[data-fate=money]")).toContainText("Next week's $10 can't be paid from -$12");
  await expect(warn.locator("[data-fate=roster]")).toContainText("1 of 3 starters wants out (Vex)");
  await expect(warn.getByRole("button", { name: "Open the fund" })).toBeVisible();
  await expect(warn.getByRole("button", { name: "See the team" })).toBeVisible();
  await expect(page.locator(".career-warnings")).toHaveCount(0);
  await expect(page.locator(".career-night").first()).toContainText("If you leave it again, it's a forfeit. A crash never counts.");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "fate-hardcore");
  await page.locator(".career-menu-all").click();
  await page.getByRole("button", { name: "More for Ascension" }).click();
  await expect(page.getByRole("menuitem", { name: "Export the whole career (.lscareer)" })).toHaveCount(0);
  await expect(page.getByRole("menuitem", { name: "Settings…" })).toBeVisible();
  await page.getByRole("menuitem", { name: "Move to another computer…" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("the career stops on this computer");
  await page.getByRole("alertdialog").getByRole("button", { name: "Make the transfer file" }).click();
  // (the app keeps the file in the career's folder, then the computer's save dialog: R-006)
  await expect.poll(() => c.posts.length).toBe(2);
  expect(c.posts.map((p) => p[0])).toEqual(["/api/career/c-20430-1/transfer", "/api/career/c-20430-1/transfer-file/save"]);
  await expect(page.getByText("Saved the transfer file as BH-transfer.lscareer.")).toBeVisible();
  // easing it: More's "Settings…" opens the career's own Settings, where the consequences are
  await page.getByRole("button", { name: "More for Ascension" }).click();
  await page.getByRole("menuitem", { name: "Settings…" }).click();
  await expect(page.getByRole("heading", { name: "Career settings" })).toBeVisible();
  await page.locator(".rooms-this").getByRole("button", { name: "Make it Standard" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("The Hardcore badge goes for good");
  await page.getByRole("alertdialog").getByRole("button", { name: "Make it Standard" }).click();
  await expect.poll(() => c.posts.length).toBe(3);
  expect(c.posts[2]).toEqual(["/api/career/c-20430-1/consequences", { level: "standard" }]);
  // (Standard, the default, has no badge inside the career)
  await expect(page.locator(".career-season-line .career-badge")).toHaveText("Was Hardcore");
});

test("S-06: Hardcore's danger in Needs you, on the Fund page, and Standard's Week as it was", async ({ page }) => {
  const views = VIEWS();
  const v = structuredClone(views["hardcore-warn"]) as { consequences: { warnings: { key: string; args: Record<string, unknown> }[]; risk: { roster: { slipping: string[] }; table: { before: boolean; place: number; played: number } } } };
  v.consequences.warnings.push({ key: "billsDue", args: { fund: "-$12", bills: 10 } }, { key: "slipping", args: { names: "Mara, Sable", count: 2 } }, { key: "relegation", args: { place: 7, clans: 8, count: 1 } });
  Object.assign(v.consequences.risk.roster, { slipping: ["Mara", "Sable"] });
  Object.assign(v.consequences.risk.table, { before: true, place: 7, played: 3 });
  views["hardcore-warn"] = v;
  const c = career(views, "hardcore-warn");
  await open(page, { section: "career", handle: c.handle });
  const needs = page.locator(".hm-needs");
  await expect(needs.locator("[data-fate=roster]")).toContainText("Mara, Sable: one bad week from wanting out.");
  await expect(needs.locator("[data-fate=table]")).toContainText("Last in Open last season; 7 of 8 now");
  await expect(needs.locator("[data-fate=table]")).toContainText("Last again and the league drops the clan.");
  await expect(needs.locator("li").first()).toContainText("Hardcore");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "hardcore-needs");
  // the Fund: the unpaid weeks counted, and the ways out (one fund line in Needs you, its one button)
  await expect(needs.getByRole("button", { name: "Open the fund" })).toHaveCount(1);
  await needs.getByRole("button", { name: "Open the fund" }).first().click();
  const fund = page.locator(".career-fund-broke");
  await expect(fund).toContainText("The server or Vent went unpaid 3 match weeks this season (the fund is at -$12). 5 unpaid weeks in one season, still broke when it ends, and the clan is done.");
  await expect(fund).toContainText("Ways out: win");
  await expect(fund).toContainText("The fund can't cover next week's bills. It has -$12, and the server and Vent you keep cost $10 a match week. On Hardcore the bills are paid first, before anyone chips in");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "hardcore-fund");
  // Standard: the same warning keys stay on the Week as before, nothing in Needs you, nothing on the Fund
  const s = structuredClone(views["hardcore-warn"]) as { consequences: { level: string; warnings: { key: string; args: Record<string, unknown> }[] } };
  s.consequences.level = "standard";
  s.consequences.warnings = [{ key: "leaving", args: { names: "Vex", count: 1 } }];
  views["hardcore-warn"] = s;
  await page.evaluate(() => localStorage.setItem("ls.career.tab", "week"));
  await page.reload();
  await expect(page.locator(".career-warnings")).toContainText("Someone wants out.");
  await expect(page.locator(".hm-needs", { hasText: "Someone wants out." })).toHaveCount(0);
});

test("Hardcore transfer: a cancelled save keeps the file, and a moved career saves it again", async ({ page }) => {
  const views = VIEWS();
  const c = career(views, "hardcore-warn");
  let saves = 0;
  const handle = (path: string, post: boolean, body: unknown) => {
    if (path.endsWith("/transfer")) {
      // (as the app: the career is locked as moved once its file is written)
      const v = structuredClone(views["hardcore-warn"]) as { consequences: Record<string, unknown> };
      v.consequences.moved = { at: 5, tid: "ab12" };
      views["hardcore-warn"] = v;
    }
    if (path.endsWith("/transfer-file/save")) {
      c.posts.push([path, body]);
      return ++saves === 1 ? { cancelled: true, kept: "/fake/careers/c-20430-1/transfer-ab12.lscareer" } : { ok: true, file: "BH-transfer.lscareer", path: "/fake/BH-transfer.lscareer" };
    }
    return c.handle(path, post, body);
  };
  await open(page, { section: "career", handle });
  await page.locator(".career-menu-all").click();
  await page.getByRole("button", { name: "More for Ascension" }).click();
  await page.getByRole("menuitem", { name: "Move to another computer…" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Make the transfer file" }).click();
  await expect(page.getByText("The transfer file is kept in this career's folder.")).toBeVisible();
  // the moved career: its file to save again from More (and from its own page, inside it)
  await page.getByRole("button", { name: "More for Ascension" }).click();
  await expect(page.getByRole("menuitem", { name: "Move to another computer…" })).toHaveCount(0);
  await page.getByRole("menuitem", { name: "Save the transfer file again" }).click();
  await expect(page.getByText("Saved the transfer file as BH-transfer.lscareer.")).toBeVisible();
  await page.locator(".rooms-hero").getByRole("button", { name: "Continue" }).click();
  const moved = page.locator(".career-moved");
  await expect(moved).toContainText("This career moved");
  await expect(moved.getByRole("button", { name: "Save the transfer file again" })).toBeVisible();
  expect(c.posts.filter((p) => p[0].endsWith("/transfer-file/save")).length).toBe(2);
});

/** a moved Hardcore career (its transfer file kept here; `onlyHere`: never saved anywhere else), with
 *  its deletes and saves counted: the app refuses a delete that would lose the only file unless the
 *  body says lose_transfer (S-014) */
function movedCareer(onlyHere: boolean, saveAnswers: unknown[]) {
  const views = VIEWS();
  const v = structuredClone(views["hardcore-warn"]) as { consequences: Record<string, unknown> };
  v.consequences.moved = { at: 5, tid: "ab12" };
  v.consequences.transferOnlyHere = onlyHere;
  views["hardcore-warn"] = v;
  const c = career(views, "hardcore-warn");
  const deletes: unknown[] = [];
  let saves = 0;
  const handle = (path: string, post: boolean, body: unknown) => {
    if (path.endsWith("/transfer-file/save")) return saveAnswers[Math.min(saves++, saveAnswers.length - 1)];
    if (path.endsWith("/delete")) {
      deletes.push(body);
      return (body as { lose_transfer?: boolean }).lose_transfer ? { ok: true } : { ok: false, code: "transferOnlyHere", error: "This career's transfer file is only saved here." };
    }
    return c.handle(path, post, body);
  };
  return { handle, deletes, saves: () => saves };
}

test("S-014: a moved career whose transfer file is only here says so, and deleting it asks on its own with Save the transfer file first", async ({ page }) => {
  const m = movedCareer(true, [{ cancelled: true, kept: "/fake/careers/c-20430-1/transfer-ab12.lscareer" }, { ok: true, file: "BH-transfer.lscareer", path: "/fake/BH-transfer.lscareer" }]);
  await open(page, { section: "career", handle: m.handle });
  const moved = page.locator(".career-moved");
  await expect(moved).toContainText("Deleting this career also deletes the transfer file kept here");
  await expect(moved.locator("[data-transfer-only-here]")).toContainText("The transfer file isn't saved anywhere else yet.");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "moved-only-here");
  // the Careers page: More > Delete this career
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "0"));
  await page.reload();
  await page.locator(".rooms-hero").getByRole("button", { name: "More for Ascension" }).click();
  await page.getByRole("menuitem", { name: "Delete this career" }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("This career's transfer file is only saved here. Deleting the career deletes it too, and the career can't be moved anywhere again. Delete Ascension anyway?");
  await expect(ask.getByRole("button", { name: "Delete it and the file" })).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "delete-only-here");
  // the save dialog closed: nothing deleted, the question stays and says why
  await ask.getByRole("button", { name: "Save the transfer file first" }).click();
  await expect(ask).toContainText("The transfer file wasn't saved, so nothing was deleted.");
  expect(m.deletes).toEqual([]);
  await shot(page, "delete-only-here-not-saved");
  // saved: then deleted, the file's loss agreed to (a copy is where the person picked)
  await ask.getByRole("button", { name: "Save the transfer file first" }).click();
  await expect(page.getByText("Career deleted.")).toBeVisible();
  expect(m.saves()).toBe(2);
  expect(m.deletes).toEqual([{ lose_transfer: true }]);
});

test("S-014: when the page didn't know the file is only here, the app's answer asks about it before anything goes", async ({ page }) => {
  const m = movedCareer(false, [{ ok: true, file: "BH-transfer.lscareer", path: "/fake/BH-transfer.lscareer" }]);
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "0"));
  await open(page, { section: "career", handle: m.handle });
  await page.locator(".rooms-hero").getByRole("button", { name: "More for Ascension" }).click();
  await page.getByRole("menuitem", { name: "Delete this career" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete it" }).click();
  // refused (code transferOnlyHere): the separate question, then cancelled: nothing more sent
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("This career's transfer file is only saved here.");
  await ask.getByRole("button", { name: "Cancel" }).click();
  expect(m.deletes).toEqual([{}]);
  await expect(page.getByText("Career deleted.")).toHaveCount(0);
  // again, agreeing to lose the file this time
  await page.locator(".rooms-hero").getByRole("button", { name: "More for Ascension" }).click();
  await page.getByRole("menuitem", { name: "Delete this career" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete it" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete it and the file" }).click();
  await expect(page.getByText("Career deleted.")).toBeVisible();
  expect(m.deletes).toEqual([{}, {}, { lose_transfer: true }]);
});

// ---- third review, batch 4 (REVIEW-2.0-r3.md T-018) ----------------------------------------

const TID = "ab12cd34ab12cd34";
const TRANSFER_FILE = JSON.stringify({ format: "lscareer", version: 1, transfer: TID, clan: { name: "Ascension" } });

/** a zip as career/bundle.rs writes one: its entries stored, career.json first (K-27) */
function crc32(b: Buffer) {
  let crc = 0xffffffff;
  for (const x of b) {
    let c = (crc ^ x) & 0xff;
    for (let k = 0; k < 8; k++) c = c & 1 ? (c >>> 1) ^ 0xedb88320 : c >>> 1;
    crc = (crc >>> 8) ^ c;
  }
  return (crc ^ 0xffffffff) >>> 0;
}
function storedZip(entries: [string, Buffer][]): Buffer {
  const locals: Buffer[] = [];
  const central: Buffer[] = [];
  let off = 0;
  for (const [name, data] of entries) {
    const n = Buffer.from(name);
    const crc = crc32(data);
    const lh = Buffer.alloc(30);
    lh.writeUInt32LE(0x04034b50, 0);
    lh.writeUInt16LE(20, 4);
    lh.writeUInt32LE(crc, 14);
    lh.writeUInt32LE(data.length, 18);
    lh.writeUInt32LE(data.length, 22);
    lh.writeUInt16LE(n.length, 26);
    locals.push(lh, n, data);
    const ch = Buffer.alloc(46);
    ch.writeUInt32LE(0x02014b50, 0);
    ch.writeUInt16LE(20, 4);
    ch.writeUInt16LE(20, 6);
    ch.writeUInt32LE(crc, 16);
    ch.writeUInt32LE(data.length, 20);
    ch.writeUInt32LE(data.length, 24);
    ch.writeUInt16LE(n.length, 28);
    ch.writeUInt32LE(off, 42);
    central.push(ch, n);
    off += 30 + n.length + data.length;
  }
  const cd = Buffer.concat(central);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(entries.length, 8);
  end.writeUInt16LE(entries.length, 10);
  end.writeUInt32LE(cd.length, 12);
  end.writeUInt32LE(off, 16);
  return Buffer.concat([...locals, cd, end]);
}
const TRANSFER_ZIP = storedZip([["career.json", Buffer.from(TRANSFER_FILE)], ["recordings/career-c_20430_1_w1_1.csv", Buffer.from("t,x\n0,1\n")]]);

/** a moved career seen from a phone (or tablet): its transfer file downloads, `/transfer-file/
 *  downloaded` notes it, and a checked one counts as a copy (the delete is then an ordinary one) */
function phoneMoved(opts: { downloaded?: number } = {}) {
  const views = VIEWS();
  const v = structuredClone(views["hardcore-warn"]) as { consequences: Record<string, unknown> };
  v.consequences.moved = { at: 5, tid: TID, ...(opts.downloaded ? { downloaded: opts.downloaded } : {}) };
  v.consequences.transferOnlyHere = true;
  views["hardcore-warn"] = v;
  const c = career(views, "hardcore-warn");
  const deletes: unknown[] = [];
  const notes: unknown[] = [];
  let saved = false;
  const handle = (path: string, post: boolean, body: unknown) => {
    if (path.endsWith("/transfer-file") && !post) return JSON.parse(TRANSFER_FILE);
    // (the file itself, recordings and all, in parts: K-27)
    if (path.includes("/transfer-file/part/")) return path.endsWith("/0") ? { __raw: TRANSFER_ZIP, headers: { "X-Total-Size": String(TRANSFER_ZIP.length) } } : undefined;
    if (path.endsWith("/transfer-file/downloaded")) {
      notes.push(body);
      const b = body as { transfer?: string; checked?: boolean };
      if (b.transfer !== TID) return { ok: false, error: "That isn't this career's transfer file." };
      if (b.checked) saved = true;
      return { ok: true, saved: !!b.checked };
    }
    if (path.endsWith("/delete")) {
      deletes.push(body);
      return saved || (body as { lose_transfer?: boolean }).lose_transfer ? { ok: true } : { ok: false, code: "transferOnlyHere", error: "This career's transfer file is only saved here." };
    }
    return c.handle(path, post, body);
  };
  return { handle, deletes, notes };
}

/** into the career from the Careers page, and back with the app's Back, without loading the page
 *  again (what the page knows stays) */
async function intoCareer(page: Page) {
  await page.locator(".rooms-hero").getByRole("button", { name: "Continue" }).click();
  await expect(page.locator(".career-moved")).toBeVisible();
}
async function backToCareers(page: Page) {
  await page.goBack();
  await expect(page.locator(".rooms-hero")).toBeVisible();
}

/** the same page from a phone's address (not this computer: api.ts ON_THIS_COMPUTER) */
async function asPhone(page: Page, share?: "done" | "cancel") {
  await page.addInitScript((how) => {
    const n = navigator as unknown as Record<string, unknown>;
    if (!how) {
      // (a plain-http phone page has no share sheet)
      Object.defineProperty(navigator, "canShare", { value: undefined, configurable: true });
      Object.defineProperty(navigator, "share", { value: undefined, configurable: true });
      return;
    }
    n.__shared = 0;
    Object.defineProperty(navigator, "canShare", { value: () => true, configurable: true });
    Object.defineProperty(navigator, "share", {
      value: async () => {
        n.__shared = (n.__shared as number) + 1;
        if (how === "cancel") throw new DOMException("closed", "AbortError");
      },
      configurable: true,
    });
  }, share);
  const url = new URL(page.url());
  await page.goto(`${url.protocol}//phone.localhost:${url.port}/`);
}

test("T-018: on a phone, a download nothing said finished is said as that; a checked one makes the delete a plain one", async ({ page }) => {
  const m = phoneMoved();
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "0"));
  await open(page, { section: "career", handle: m.handle });
  await asPhone(page);
  await intoCareer(page);
  const moved = page.locator(".career-moved");
  await expect(moved.locator("[data-transfer-only-here]")).toBeVisible();
  // the download: the app is told it started, and the panel says it can't tell whether it finished
  const download = page.waitForEvent("download");
  await moved.getByRole("button", { name: "Save the transfer file again" }).click();
  expect((await download).suggestedFilename()).toMatch(/-transfer\.lscareer$/);
  await expect(page.getByText("The transfer file is downloading to this device.")).toBeVisible();
  await expect.poll(() => m.notes).toEqual([{ transfer: TID, checked: false }]);
  await expect(moved.locator("[data-transfer-downloaded]")).toContainText("You downloaded the transfer file, but a browser doesn't tell the app whether a download finished.");
  await expect(moved.locator("[data-transfer-only-here]")).toHaveCount(0);
  await shot(page, "moved-phone-downloaded");
  // checked: the downloaded file picked and read back whole
  const chooser = page.waitForEvent("filechooser");
  await moved.getByRole("button", { name: "Check the download" }).click();
  await (await chooser).setFiles({ name: "BH-transfer.lscareer", mimeType: "application/json", buffer: Buffer.from(TRANSFER_FILE) });
  await expect(page.getByText("The downloaded transfer file is whole.")).toBeVisible();
  await expect.poll(() => m.notes).toEqual([{ transfer: TID, checked: false }, { transfer: TID, checked: true }]);
  await expect(moved.locator("[data-transfer-downloaded], [data-transfer-only-here]")).toHaveCount(0);
  // the Careers page (the same page load: the check is seen by its More menu): one plain question
  await backToCareers(page);
  await page.locator(".rooms-hero").getByRole("button", { name: "More for Ascension" }).click();
  await expect(page.getByRole("menuitem", { name: "Check the download" })).toHaveCount(0);
  await page.getByRole("menuitem", { name: "Delete this career" }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("Delete Ascension and everything saved in it? This can't be undone.");
  await expect(ask).not.toContainText("transfer file");
  await ask.getByRole("button", { name: "Delete it", exact: true }).click();
  await expect(page.getByText("Career deleted.")).toBeVisible();
  expect(m.deletes).toEqual([{}]);
});

test("T-018: deleting on a phone: download first, then check it, in the one question; a file cut short deletes nothing", async ({ page }) => {
  const m = phoneMoved();
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "0"));
  await open(page, { section: "career", handle: m.handle });
  await asPhone(page);
  const more = () => page.locator(".rooms-hero").getByRole("button", { name: "More for Ascension" }).click();
  await more();
  await page.getByRole("menuitem", { name: "Delete this career" }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("This career's transfer file is only saved here.");
  // the download: nothing deleted, and the third way is the check now
  const download = page.waitForEvent("download");
  await ask.getByRole("button", { name: "Download the transfer file first" }).click();
  await download;
  await expect(ask).toContainText("The transfer file is downloading, so nothing was deleted.");
  expect(m.deletes).toEqual([]);
  await shot(page, "delete-phone-downloading");
  // a file cut short (a download that didn't finish): not counted, nothing deleted
  let chooser = page.waitForEvent("filechooser");
  await ask.getByRole("button", { name: "Check the download" }).click();
  await (await chooser).setFiles({ name: "BH-transfer.lscareer", mimeType: "application/json", buffer: Buffer.from(TRANSFER_FILE.slice(0, 30)) });
  await expect(ask).toContainText("That file isn't whole (the download may not have finished). Save the transfer file again. Nothing was deleted.");
  // another career's file: the app says so
  chooser = page.waitForEvent("filechooser");
  await ask.getByRole("button", { name: "Check the download" }).click();
  await (await chooser).setFiles({ name: "other.lscareer", mimeType: "application/json", buffer: Buffer.from(JSON.stringify({ format: "lscareer", transfer: "ffffffffffffffff" })) });
  await expect(ask).toContainText("That isn't this career's transfer file.");
  expect(m.deletes).toEqual([]);
  // the whole file: checked, then deleted
  chooser = page.waitForEvent("filechooser");
  await ask.getByRole("button", { name: "Check the download" }).click();
  await (await chooser).setFiles({ name: "BH-transfer.lscareer", mimeType: "application/json", buffer: Buffer.from(TRANSFER_FILE) });
  await expect(page.getByText("Career deleted.")).toBeVisible();
  expect(m.notes).toEqual([{ transfer: TID, checked: false }, { transfer: "ffffffffffffffff", checked: true }, { transfer: TID, checked: true }]);
  expect(m.deletes.length).toBe(1);
});

test("K-27: on a phone the transfer file is the whole career file, and a downloaded one reads back whole; a cut one doesn't", async ({ page }) => {
  const m = phoneMoved();
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "0"));
  await open(page, { section: "career", handle: m.handle });
  await asPhone(page);
  await intoCareer(page);
  const moved = page.locator(".career-moved");
  const download = page.waitForEvent("download");
  await moved.getByRole("button", { name: "Save the transfer file again" }).click();
  const got = await download;
  const { readFileSync } = await import("node:fs");
  expect(readFileSync((await got.path())!).equals(TRANSFER_ZIP)).toBe(true);
  // cut short: not whole
  let chooser = page.waitForEvent("filechooser");
  await moved.getByRole("button", { name: "Check the download" }).click();
  await (await chooser).setFiles({ name: "BH-transfer.lscareer", mimeType: "application/zip", buffer: TRANSFER_ZIP.subarray(0, TRANSFER_ZIP.length - 30) });
  await expect(page.getByText("That file isn't whole")).toBeVisible();
  // whole: its career part read from the zip's start
  chooser = page.waitForEvent("filechooser");
  await moved.getByRole("button", { name: "Check the download" }).click();
  await (await chooser).setFiles({ name: "BH-transfer.lscareer", mimeType: "application/zip", buffer: TRANSFER_ZIP });
  await expect(page.getByText("The downloaded transfer file is whole.")).toBeVisible();
  await expect.poll(() => m.notes).toEqual([{ transfer: TID, checked: false }, { transfer: TID, checked: true }]);
});

test("T-018: a download the app was told of earlier is said as that, on the phone and on the computer", async ({ page }) => {
  const m = phoneMoved({ downloaded: 1_700_000_000 });
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "0"));
  await open(page, { section: "career", handle: m.handle });
  await intoCareer(page);
  // the computer: the phone's download is said, and the file can be saved here
  const moved = page.locator(".career-moved");
  await expect(moved.locator("[data-transfer-downloaded]")).toContainText("The transfer file was downloaded to a phone or tablet, but the app can't tell whether that download finished");
  await expect(moved.getByRole("button", { name: "Check the download" })).toHaveCount(0);
  await shot(page, "moved-computer-downloaded");
  await backToCareers(page);
  await page.locator(".rooms-hero").getByRole("button", { name: "More for Ascension" }).click();
  await page.getByRole("menuitem", { name: "Delete this career" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("This career's transfer file was downloaded to a phone or tablet, but the app can't tell whether that download finished");
  await expect(page.getByRole("alertdialog").getByRole("button", { name: "Save the transfer file first" })).toBeVisible();
  await page.getByRole("alertdialog").getByRole("button", { name: "Cancel" }).click();
  // the phone: its own words, with the check as the third way
  await asPhone(page);
  await page.locator(".rooms-hero").getByRole("button", { name: "More for Ascension" }).click();
  await page.getByRole("menuitem", { name: "Delete this career" }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("You downloaded this career's transfer file, but the app can't tell whether the download finished. If it didn't, deleting Ascension deletes the only copy");
  await expect(ask.getByRole("button", { name: "Check the download" })).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "delete-phone-downloaded");
  await ask.getByRole("button", { name: "Delete it and the file" }).click();
  await expect(page.getByText("Career deleted.")).toBeVisible();
  expect(m.deletes).toEqual([{ lose_transfer: true }]);
});

test("T-018: a phone's share sheet says when the file is saved: that counts at once; closed, nothing is noted", async ({ page }) => {
  const m = phoneMoved();
  await open(page, { section: "career", handle: m.handle });
  await asPhone(page, "cancel");
  const moved = page.locator(".career-moved");
  await moved.getByRole("button", { name: "Save the transfer file again" }).click();
  await expect(page.getByText("The transfer file is kept in this career's folder.")).toBeVisible();
  expect(m.notes).toEqual([]);
  await asPhone(page, "done");
  await moved.getByRole("button", { name: "Save the transfer file again" }).click();
  await expect(page.getByText("Transfer file saved.")).toBeVisible();
  await expect.poll(() => m.notes).toEqual([{ transfer: TID, checked: true }]);
  await expect(moved.locator("[data-transfer-downloaded], [data-transfer-only-here]")).toHaveCount(0);
  expect(await page.evaluate(() => (navigator as unknown as { __shared: number }).__shared)).toBe(1);
});

test("a Hardcore clan that died: its memorial, the Graveyard, going on as Standard", async ({ page }) => {
  const c = career(VIEWS(), "dead");
  await open(page, { section: "career", handle: c.handle });
  const m = page.locator(".career-memorial");
  await expect(m.locator("h1")).toHaveText("Ascension");
  await expect(m).toContainText("Three of the four who played with you left in one off-season.");
  // (S-06: the numbers that ended it, on the screen that tells it)
  await expect(m.locator(".career-memorial-why")).toHaveText("Who left: Vex, Sable, Mara.");
  await expect(m.locator(".career-memorial-record")).toContainText("Seasons");
  // (U-067: the Hall of Fame's look: the crest greyed, the five with portraits, numbered moments)
  await expect(m.locator(".career-memorial-hero .rooms-gs")).toHaveCount(1);
  // (K-34: the five: you and four)
  await expect(m.locator(".rooms-five li")).toHaveCount(5);
  await expect(m.locator(".rooms-moments")).toContainText("16 - 14 against Dial-Up Demons on de_inferno");
  await expect(m.locator(".rooms-moments .rooms-pin").first()).toHaveText("1");
  await expect(page.locator(".career-menu")).toHaveCount(0);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "fate-memorial");
  await m.getByRole("button", { name: "Go on as Standard" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Go on as Standard" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0][0]).toBe("/api/career/c-20430-5/go-on");
  await expect(page.locator(".career-menu")).toBeVisible();
});

test("the Graveyard on the first page", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  c.useList("list-fallen");
  await open(page, { section: "career", handle: c.handle });
  await page.locator(".career-menu-all").click();
  const yard = page.locator(".career-graveyard");
  await expect(yard).toContainText("graveyard");
  await expect(yard.locator(".career-grave").filter({ hasText: /the roster walked out/ })).toHaveCount(1);
  await shot(page, "fate-graveyard");
});

test("Real time: picked at the start with your nights and time", async ({ page }) => {
  const c = career(VIEWS(), "none");
  await open(page, { section: "career", handle: c.handle });
  await page.getByRole("button", { name: "Start your first career" }).click();
  await newCareerStep(page, "How it plays");
  const pace = page.getByRole("radiogroup", { name: "Pace" });
  await pace.getByRole("radio", { name: /^Real time/ }).click();
  const nights = page.getByRole("group", { name: "Match nights" });
  await expect(nights.getByRole("button", { name: "Sunday" })).toHaveAttribute("aria-pressed", "true");
  await expect(nights.getByRole("button", { name: "Wednesday" })).toHaveAttribute("aria-pressed", "true");
  await nights.getByRole("button", { name: "Friday" }).click();
  await expect(nights.getByRole("button", { name: "Monday" })).toBeDisabled();
  await page.getByLabel("At", { exact: true }).fill("20:00");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "clock-first");
  await page.getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/new", { consequences: "standard", pace: "realtime", nights: [0, 3, 5], minute: 1200, women: 10, rivals: "normal", role: "player", pos: "anchor", caller: "bot" }]);
});

test("Real time: a match night days away is closed; the scrim any time; the panel", async ({ page }) => {
  const c = career(VIEWS(), "realtime");
  await open(page, { section: "career", handle: c.handle });
  await expect(page.locator(".career-badge.fate-clock")).toHaveText(/^Real time/);
  const [scrim, match] = [page.locator(".career-night").nth(0), page.locator(".career-night").nth(1)];
  await expect(scrim).toContainText("play it any time before the match night");
  await expect(match.locator(".career-at")).toContainText(/in \d+ d \d+ h/);
  // (F-11: the pace, vacation and reminders are in Career settings; Home has one line to them)
  await page.locator("[data-realtime-line]").getByRole("button", { name: "Change them" }).click();
  const rt = page.locator("#cs-realtime");
  await expect(rt.getByText("Your nights: Sunday, Wednesday at 7:30")).toBeVisible();
  await rt.getByLabel("Discord webhook link").fill("https://discord.com/api/webhooks/1/abc");
  await rt.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-6/pace", { what: "discord", url: "https://discord.com/api/webhooks/1/abc" }]);
  await expect(page.getByText("Reminders also go to a Discord channel.")).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "clock-week");
});

test("Real time: open minutes before, the bots at the time, asking to move it, own pace for good", async ({ page }) => {
  const c = career(VIEWS(), "realtime-open");
  await open(page, { section: "career", handle: c.handle });
  await expect(page.locator(".career-night").first()).toContainText("It fell through");
  const match = page.locator(".career-night").filter({ hasText: "Rampage Gaming" });
  await expect(match).toContainText("in 5 min");
  await expect(match.getByRole("button", { name: "Play it", exact: true })).toBeEnabled();
  // (asking to move it and the bots at the time: under the week's strip)
  const auto = page.getByRole("checkbox", { name: /Let the bots play it/ });
  await expect(auto).toBeChecked();
  // (it changes when the app has saved it)
  await auto.click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-6/pace", { what: "auto", night: "w1", on: false }]);
  await expect(auto).not.toBeChecked();
  await expect(page.getByText("You're playing it yourself.")).toBeVisible();
  // (K-33: five minutes before, a move can't be asked: it says why instead of offering it)
  await expect(page.getByRole("button", { name: /Ask to move it/ })).toHaveCount(0);
  await expect(page.locator("[data-move-late]").first()).toBeVisible();
  await shot(page, "clock-open");
  await careerTab(page, "Career settings");
  await page.getByRole("button", { name: "Switch to your own pace" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Switch to your own pace" }).click();
  await expect.poll(() => c.posts.length).toBe(2);
  expect(c.posts[1]).toEqual(["/api/career/c-20430-6/pace", { what: "own" }]);
  await expect(page.locator(".career-badge.lost")).toHaveText("Was Real time");
});

test("Real time: a no-show is a forfeit", async ({ page }) => {
  const c = career(VIEWS(), "realtime-noshow");
  await open(page, { section: "career", handle: c.handle });
  // (the no-show was last week's: the week's strip has moved on; the result says it)
  await lastResult(page);
  await expect(page.locator(".career-hero h1")).toHaveText("Defeat");
  await expect(page.locator(".career-hero")).toContainText("0 : 13");
  await expect(page.locator(".career-hero")).toContainText("No-show");
  await expect(page.locator(".career-hero")).toContainText("never played");
  await expect(page.getByRole("heading", { name: "Scoreboard" })).toHaveCount(0);
  await shot(page, "clock-noshow");
  // the Locker room says it was a no-show and that the team took a small knock (story.rs knock),
  // and doesn't talk about a 0:13 as if it was played
  await tab(page, "Locker room").click();
  const log = page.locator(".career-irc-log");
  await expect(log).toContainText("waited 15 minutes on the server. forfeit.");
  await expect(log).toContainText("the team took a small knock: everyone's a bit down, and the clan's name slipped a little in the league");
  await expect(log).not.toContainText("close enough to hurt");
  await expect(log).not.toContainText("its ok we all have nights");
  await shot(page, "locker-noshow");
});

test("kicking a clan member from the Locker room: how he finds out, then he's back in another clan", async ({ page }) => {
  // (from the same night as the fixture he's kicked in: no new result to switch tabs for)
  const c = career(VIEWS(), "after-match");
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "Locker room").click();
  await page.locator(".career-irc-nicks").getByRole("button", { name: "Vex" }).click();
  await page.getByRole("button", { name: "Kick Vex from the clan…" }).click();
  const how = page.getByRole("group", { name: "Kick Vex from the clan…" });
  await expect(how).toContainText("How does Vex find out?");
  await shot(page, "kick-ask");
  await how.getByRole("button", { name: "Just change the topic" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/kick", { player: "leek", told: false }]);
  await expect(page.getByText("Vex is gone. And already talking in #find-a-scrim.")).toBeVisible();
  const former = page.locator(".career-irc-nick.former");
  await expect(former).toHaveText(["Vex"]);
  await former.click();
  await expect(page.locator(".career-person")).toContainText("Plays for Rampage Gaming now.");
  await expect(page.getByRole("button", { name: /Kick Vex/ })).toHaveCount(0);
  await page.locator(".career-irc-chans").getByRole("button", { name: /find-a-scrim/ }).click();
  // (new lines come in at chat speed, one after another)
  await expect(page.locator(".career-irc-log")).toContainText("i know how you play", { timeout: 20000 });
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "kick-revenge");
});

test("take over a clan: the league's clans with what they expect, then Rampage Gaming is yours", async ({ page }) => {
  const c = career(VIEWS(), "none");
  await open(page, { section: "career", handle: c.handle });
  await page.getByRole("button", { name: "Start your first career" }).click();
  await newCareerStep(page, "Your clan");
  const cards = page.locator(".career-take");
  await expect(cards).toHaveCount(8);
  await cards.filter({ hasText: "Rampage Gaming" }).click();
  await expect(page.locator(".rooms-tdet")).toContainText("Expectations:");
  await expect(page.locator(".rooms-tdet .rooms-stars li")).not.toHaveCount(0);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "takeover-pick");
  await page.getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/new", { kind: "takeover", clan: "ns", consequences: "standard", pace: "own", women: 10, rivals: "normal", role: "player", pos: "anchor", caller: "bot" }]);
  await expect(page.locator(".career-menu-who .career-menu-name b")).toHaveText("Rampage Gaming");
  await tab(page, "League").click();
  await expect(page.locator(".career-expect")).toContainText("This season the clan expects:");
  await tab(page, "Locker room").click();
  await expect(page.locator(".career-irc-log")).toContainText("you are now the captain of Rampage Gaming");
  await shot(page, "takeover-locker");
});

test("the Men to Women slider goes with the new career", async ({ page }) => {
  const c = career(VIEWS(), "none");
  await open(page, { section: "career", handle: c.handle });
  await page.getByRole("button", { name: "Start your first career" }).click();
  await newCareerStep(page, "More options");
  const slider = page.getByRole("slider", { name: "Men to women" });
  await expect(page.locator(".career-slider output")).toHaveText("10% women, 90% men");
  await slider.fill("50");
  await expect(page.locator(".career-slider output")).toHaveText("50% women, 50% men");
  await shot(page, "people-slider");
  await page.getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/new", { consequences: "standard", pace: "own", women: 50, rivals: "normal", role: "player", pos: "anchor", caller: "bot" }]);
});

test("the league's matches can be paused and resumed", async ({ page }) => {
  const c = career(VIEWS(), "league");
  await open(page, { section: "career", handle: c.handle });
  await careerTab(page, "Career settings");
  await page.getByRole("button", { name: "Pause the league's matches" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/league", { paused: true }]);
  await expect(page.getByText("Paused: the table waits for them.")).toBeVisible();
  await shot(page, "league-paused");
  await page.getByRole("button", { name: "Resume the league's matches" }).click();
  await expect.poll(() => c.posts.length).toBe(2);
  expect(c.posts[1]).toEqual(["/api/career/c-20430-1/league", { paused: false }]);
});

test("Rival skill: picked at the start, changed later in Career settings", async ({ page }) => {
  const c = career(VIEWS(), "none");
  await open(page, { section: "career", handle: c.handle });
  await page.getByRole("button", { name: "Start your first career" }).click();
  await newCareerStep(page, "How it plays");
  const pick = page.getByRole("radiogroup", { name: "Rival skill" });
  await expect(pick.getByRole("radio", { name: /^Normal/ })).toHaveAttribute("aria-checked", "true");
  await pick.getByRole("radio", { name: /^Steep/ }).click();
  await page.getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0][1]).toMatchObject({ rivals: "steep" });
  c.set("league");
  await page.reload();
  await careerTab(page, "Career settings");
  await page.getByRole("radiogroup", { name: "Rival skill" }).getByRole("radio", { name: /^Gentle/ }).click();
  await expect.poll(() => c.posts.length).toBe(2);
  expect(c.posts[1]).toEqual(["/api/career/c-20430-1/league", { rivals: "gentle" }]);
  await expect(page.getByRole("radiogroup", { name: "Rival skill" }).getByRole("radio", { name: /^Gentle/ })).toHaveAttribute("aria-checked", "true");
  await shot(page, "rivals-league");
});

/** Team's Your role: one line now (CAREER-IA M6), the panel opening in place under Change... */
async function rolePanel(page: import("@playwright/test").Page) {
  const line = page.locator("#cs-role [data-role-line]");
  if (!(await line.getAttribute("class"))?.includes("open")) await line.getByRole("button", { name: "Change..." }).click();
  return line;
}

test("your role: who calls and your spot, the calls on the result, the coach watches", async ({ page }) => {
  const c = career(VIEWS(), "role");
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "Team").click();
  const panel = await rolePanel(page);
  await expect(panel.getByRole("combobox", { name: "Who calls" })).toHaveValue("celery");
  await expect(panel.getByRole("combobox", { name: "Starting position" })).toHaveValue("awp");
  await expect(panel).toContainText("Mara calls.");
  await shot(page, "role-week");
  await panel.getByRole("combobox", { name: "Who calls" }).selectOption("you");
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/role", { caller: "you" }]);
  await lastResult(page);
  await expect(page.locator(".career-hero")).toContainText(/You went where your caller sent you in \d+ of \d+ rounds/);
  await expect(page.locator(".career-hero")).toContainText("2 suggestions, 1 taken.");
  await expect(page.locator(".career-hero")).toContainText("You overruled him once.");
  await tab(page, "Team").click();
  await rolePanel(page);
  await panel.getByRole("radio", { name: /^Coach/ }).click();
  await expect.poll(() => c.posts.length).toBe(2);
  expect(c.posts[1]).toEqual(["/api/career/c-20430-1/role", { kind: "coach" }]);
  await expect(page.locator(".career-night.next").first().getByRole("button", { name: "Play it", exact: true })).toHaveCount(0);
  await expect(panel.getByRole("combobox", { name: "Starting position" })).toHaveCount(0);
});

test("your role: the plan trail's switch, on by default in Career (off elsewhere), saved for the next game", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const c = career(VIEWS(), "role");
  await open(page, { section: "career", handle: c.handle, posts });
  await tab(page, "Team").click();
  const panel = await rolePanel(page);
  const trail = panel.getByRole("group", { name: "Plan trail" });
  await expect(trail.getByRole("button", { name: "On" })).toHaveAttribute("aria-pressed", "true");
  await shot(page, "role-trail");
  await trail.getByRole("button", { name: "Off" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/app/saved-settings")?.[1]).toEqual({ cvar: "gm_trail", value: "0" });
  await expect(trail.getByRole("button", { name: "Off" })).toHaveAttribute("aria-pressed", "true");
  // the coach doesn't play: no trail to show
  await panel.getByRole("radio", { name: /^Coach/ }).click();
  await expect(panel.getByRole("group", { name: "Plan trail" })).toHaveCount(0);
});

test("your role: someone's own choice of the plan trail (saved Off) wins over Career's default", async ({ page }) => {
  const c = career(VIEWS(), "role");
  const off = { settings: [{ cvar: "gm_trail", name: "Plan trail", cat: 1, scope: 1, value: "0", values: "0 1", labels: "Off|On", visible: 1, own: true }] };
  const handle = (path: string, post: boolean, body: unknown) => (path === "/api/app/saved-settings" && !post ? off : c.handle(path, post, body));
  await open(page, { section: "career", handle });
  await tab(page, "Team").click();
  const trail = (await rolePanel(page)).getByRole("group", { name: "Plan trail" });
  await expect(trail.getByRole("button", { name: "Off" })).toHaveAttribute("aria-pressed", "true");
});

test("the plan trail's switch: a save that fails says so and stays as it was (R-066)", async ({ page }) => {
  const c = career(VIEWS(), "role");
  const handle = (path: string, post: boolean, body: unknown) => (path === "/api/app/saved-settings" && post ? { ok: false, error: "Couldn't save the setting (the disk is full)." } : c.handle(path, post, body));
  await open(page, { section: "career", handle });
  await tab(page, "Team").click();
  const trail = (await rolePanel(page)).getByRole("group", { name: "Plan trail" });
  await trail.getByRole("button", { name: "Off" }).click();
  await expect(page.getByText("Couldn't save the setting (the disk is full).")).toBeVisible();
  await expect(trail.getByRole("button", { name: "On" })).toHaveAttribute("aria-pressed", "true");
});

test("match night: tonight's plan and the trail on the ground, or plainly no trail on a map the bots don't know", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  const asked: string[] = [];
  let trail: Record<string, unknown> = { ok: true, map: "de_dust2", t: ["Split B", "Rush A", "Mid to B"], ct: ["3-1-1 A", "2-2-1 B"] };
  const handle = (path: string, post: boolean, body: unknown) => {
    if (/^\/api\/career\/[^/]+\/trail/.test(path)) return asked.push(path), trail;
    return c.handle(path, post, body);
  };
  const urls: string[] = [];
  page.on("request", (r) => r.url().includes("/trail") && urls.push(r.url()));
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "week")));
  const { errors } = await open(page, { section: "career", handle });
  // (WebKit reports the old page's requests still in flight at a reload as errors: reload once it's quiet)
  const reload = async () => {
    await page.waitForLoadState("networkidle");
    await page.reload();
  };
  const toNight = async () => {
    await careerTab(page, "Practice");
    await page.getByRole("button", { name: "Set up and go to the night" }).click();
    await expect(page.locator(".wk-nightpage")).toBeVisible();
  };
  await toNight();
  const line = page.getByTestId("trail-tonight");
  await expect(line).toContainText("Tonight's plan: Split B, Rush A on T, 3-1-1 A, 2-2-1 B on CT. Follow the trail on the ground to your part of it.");
  // its switch is right there, the same setting as Your role's
  await expect(line.getByRole("group", { name: "Plan trail" }).getByRole("button", { name: "On" })).toHaveAttribute("aria-pressed", "true");
  expect(asked[0]).toMatch(/^\/api\/career\/[^/]+\/trail$/);
  expect(urls.some((u) => /\/trail\?night=[\w-]+/.test(u))).toBe(true);
  await shot(page, "night-trail");
  // a map without a bot nav: said plainly, with why, and no switch
  trail = { ok: false, why: "nav", map: "de_cpl_fire" };
  await reload();
  await toNight();
  await expect(line).toContainText("No tactic trail on this map: bots don't know it yet.");
  await expect(line).toContainText("There's no bot nav for de_cpl_fire yet.");
  await expect(line.getByRole("group", { name: "Plan trail" })).toHaveCount(0);
  await shot(page, "night-no-trail");
  // a game whose bot brain is from before the trail: said too, not silent
  trail = { ok: false, why: "brain", map: "de_dust2" };
  await reload();
  await toNight();
  await expect(line).toContainText("No tactic trail on this map: bots don't know it yet.");
  await expect(line).toContainText("Your game's bot brain is older than the trail");
  // a tryout (a 2v2 as bots play it): nothing said
  trail = { ok: false, why: "tryout", map: "de_dust2" };
  await reload();
  await toNight();
  await expect(page.locator(".wk-nightpage")).toBeVisible();
  await expect(line).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("practice: what they know, a practice match on, the plans on the result", async ({ page }) => {
  const c = career(VIEWS(), "practice");
  await open(page, { section: "career", handle: c.handle });
  const night = page.locator(".career-night.next").first();
  // (U-063: a sentence that names who you play and how they play)
  await expect(night).toContainText("12 rounds, all played: Hiisi playing like your rival, Rampage Gaming.");
  await expect(night.getByRole("button", { name: "Call it off" })).toBeVisible();
  await tab(page, "Practice").click();
  const table = page.getByRole("table", { name: "How well they know each plan" });
  await expect(table).toBeVisible();
  await expect(table.locator("tbody tr")).not.toHaveCount(0);
  await page.getByRole("radio", { name: /^Dry run/ }).click();
  await expect(page.getByRole("button", { name: "Set up and go to the night" })).toBeDisabled();
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "practice-week");
  await lastResult(page);
  const rec = page.locator(".career-plan-record li");
  await expect(rec.first()).toContainText(/\d+ of \d+ rounds won/);
  await expect(rec.first()).toContainText(/met up \d+ of \d+ times/);
  await shot(page, "practice-result");
});

test("practice: put on a dry run", async ({ page }) => {
  const c = career(VIEWS(), "after-match");
  await open(page, { section: "career", handle: c.handle });
  await tab(page, "Practice").click();
  await page.getByRole("radio", { name: /^Dry run/ }).click();
  await page.getByRole("button", { name: "Set up and go to the night" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/practice", { what: "dryrun", style: "", drill: [] }]);
  // (it goes on to the night once the app has it)
  await expect(page.locator(".career").first()).not.toHaveAttribute("data-tab", "practice");
  await tab(page, "Practice").click();
  await page.getByRole("radio", { name: /^Sparring team/ }).click();
  await page.getByRole("radiogroup", { name: "They play like" }).getByRole("radio", { name: "Rushers" }).click();
  await page.getByRole("button", { name: "Set up and go to the night" }).click();
  await expect.poll(() => c.posts.length).toBe(2);
  expect(c.posts[1]).toEqual(["/api/career/c-20430-1/practice", { what: "spar", style: "rush", drill: [] }]);
});

test("the era's finale: the legacy, then keep going", async ({ page }) => {
  const c = career(VIEWS(), "finale");
  const { errors } = await open(page, { section: "career", handle: c.handle });
  await tab(page, "League").click();
  const fin = page.locator(".career-finale");
  await expect(fin).toContainText("The finale");
  // (the next season waits for the finale: the server refuses it until then)
  await expect(page.getByRole("button", { name: "Start next season" })).toHaveCount(0);
  await shot(page, "era-finale");
  await fin.getByRole("button", { name: "Keep going" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Keep going" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-8/finale", { what: "continue" }]);
});

test("the Hall of Fame and world codes on the first page", async ({ page }) => {
  const c = career(VIEWS(), "none");
  await open(page, { section: "career", handle: c.handle });
  const hall = page.locator(".career-graveyard");
  await expect(hall.locator(".career-grave")).toHaveCount(2);
  await hall.locator(".career-grave.legacy").click();
  await expect(hall).toContainText("Reached the finale");
  await shot(page, "era-hall");
  await page.getByRole("button", { name: "Start your first career" }).click();
  await newCareerStep(page, "More options");
  await page.getByText("World seed").click();
  await page.getByRole("textbox", { name: "World code (optional)" }).fill("c-20430-1");
  await page.getByRole("button", { name: "Start career" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0][1]).toMatchObject({ seed: "c-20430-1" });
});

test("the overlay: the app over the game, opened from the top bar, closed from its own bar", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const c = career(VIEWS(), "fresh");
  // (outside Career: inside it, Career's own Overlay button opens its Overlay page instead)
  await open(page, { section: "bots", handle: (p, post, b) => (p === "/api/app/overlay" ? { ok: true, open: true } : c.handle(p, post, b)), posts });
  await page.getByRole("button", { name: "Overlay", exact: true }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/app/overlay").length).toBe(1);
  await expect(page.getByText("The overlay is open.")).toBeVisible();
});

test("in the overlay window: its own bar, the compact app, Career's next night", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const c = career(VIEWS(), "fresh");
  await page.setViewportSize({ width: 440, height: 720 });
  await open(page, { section: "career", handle: (p, post, b) => (p === "/api/app/overlay" ? { ok: true, open: false } : c.handle(p, post, b)), posts, query: "overlay=1" });
  const bar = page.locator(".overlay-bar");
  await expect(bar).toBeVisible();
  // (the overlay's panel first: career-overlay.spec.ts; the whole app is a click away)
  await bar.getByRole("button", { name: "Full app" }).click();
  // (no top bar button to open it: the Career page's own Overlay page button stays)
  await expect(page.locator("button.qb").filter({ hasText: /^Overlay$/ })).toBeHidden();
  await expect(page.locator(".career-menu-who")).toContainText("Ascension");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "overlay");
  await bar.getByRole("button", { name: "Back to game" }).click();
  // (the page also tells the window its size: {fit, bar}, App.tsx useOverlayFit)
  await expect.poll(() => posts.find(([p, b]) => p === "/api/app/overlay" && b && "on" in b)?.[1]).toEqual({ on: false });
});

test("in the overlay over a game: the plan trail's switch in its bar changes the game's", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const c = career(VIEWS(), "playing");
  await page.setViewportSize({ width: 440, height: 720 });
  await open(page, { section: "career", live: true, handle: (p, post, b) => (p === "/api/cmd" ? { ok: true, output: [] } : c.handle(p, post, b)), posts, query: "overlay=1" });
  const bar = page.locator(".overlay-bar");
  const trail = bar.getByRole("group", { name: "Plan trail" });
  // (the game's own value: this fake game has it off, as Quick play does by default)
  await expect(trail.getByRole("button", { name: "Off" })).toHaveAttribute("aria-pressed", "true");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "overlay-trail");
  await trail.getByRole("button", { name: "On" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/cmd")?.[1]).toEqual({ cmd: "gm_set", args: ["gm_trail", "1"] });
  await expect(trail.getByRole("button", { name: "On" })).toHaveAttribute("aria-pressed", "true");
});

test("in the overlay with no game: no trail switch", async ({ page }) => {
  const c = career(VIEWS(), "fresh");
  await page.setViewportSize({ width: 440, height: 720 });
  await open(page, { section: "career", handle: c.handle, query: "overlay=1" });
  await expect(page.locator(".overlay-bar")).toBeVisible();
  await expect(page.locator(".overlay-bar").getByRole("group", { name: "Plan trail" })).toHaveCount(0);
});

test("calls during your night: suggest a plan to your caller, or overrule", async ({ page }) => {
  const c = career(VIEWS(), "calling");
  await open(page, { section: "career", handle: c.handle });
  // (the calls are on the match page, opened from tonight's night)
  await page.locator(".career-night.next").getByRole("button", { name: "Open the match" }).click();
  const box = page.locator(".career-calls");
  await box.getByRole("combobox", { name: "Plan" }).fill("Rush B");
  await box.getByRole("button", { name: "Suggest it to Mara" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/call", { how: "suggest", plan: "Rush B" }]);
  await expect(page.getByText("Suggested Rush B to Mara.")).toBeVisible();
  await box.getByRole("button", { name: "Overrule: run it" }).click();
  await expect.poll(() => c.posts.length).toBe(2);
  expect(c.posts[1]).toEqual(["/api/career/c-20430-1/call", { how: "call", plan: "Rush B" }]);
  await shot(page, "calls");
});

test("ask the coach why a round was lost", async ({ page }) => {
  const c = career(VIEWS(), "after-match");
  await open(page, { section: "career", handle: c.handle });
  await lastResult(page);
  await page.locator(".wk-coach-box").getByRole("button", { name: "Why you lost" }).click();
  await page.locator(".wk-rtab tbody tr").first().getByRole("button", { name: "Why?" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual(["/api/career/c-20430-1/why", { night: "w1", round: 0 }]);
  const ans = page.locator(".career-why-answer");
  await expect(ans).toContainText("Why we lost round 1");
  await expect(ans).toContainText("clamp got the first kill on Vex at 12.4 s, and nobody traded it.");
  await expect(ans).toContainText("We were on a force buy, they were on a full buy.");
  await expect(ans).toContainText("It ended: defused.");
  await shot(page, "why");
});
