// Co-op Career (v8 mockups): the host's Co-op panel and ready check, and the friend's side (join
// with an invite, their limited view, make a player, the ready check, host offline), with a fake
// host app and a fake friend app answering every request the way career/coop/ does.
// LS_SHOTS=<folder>: also takes a picture of each state.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerTab } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `coop-${name}`);
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
const INVITE = "LSC1.eyJhIjpbIjIwMy4wLjExMy40MCJdLCJwIjoyNzAzMCwiZiI6ImFhYWEiLCJjIjoiYmJiYiIsIm4iOiJCYXNlbWVudCBIZXJvZXMiLCJnIjoiY3N0cmlrZSIsImgiOiJHaXptbyJ9";

type Body = Record<string, unknown>;

/** The host's app: the career (fresh, co-op on), its Co-op panel changing with what's posted */
function host() {
  const view = fixture("fresh");
  view.career.coop = { on: false };
  const kev = { id: "coop-m1", name: "Kev", clan: "bh", pos: "entry", stats: { aim: 60, reflexes: 55, nerve: 50, teamwork: 50, aggression: 70, utility: 45 }, gun: "ak47", age: 24, region: "uk", feel: 0, morale: 0, bench: false, memories: [], coop: "m1" };
  const hv = {
    on: false, host: "Gizmo",
    settings: { wait: 3, pings: false, balance: true, binding: false, spectators: false, port: 27015, game_address: "" },
    friends: [] as Body[], invites: [] as Body[], max_friends: 4, people: 1, cap: 8,
    reach: { addresses: ["203.0.113.40"], port: 27030 },
    ready: null as Body | null, server: null as Body | null,
    balance: { shift: 0, why: null, expected: null, start_up: false, started_up: false },
    votes: [] as Body[], suggestions: [] as Body[], offnights: [] as Body[], former: [],
  };
  const posts: [string, Body][] = [];
  const friend = (ready: string | null, online = true) => ({ id: "m1", name: "Kev", steam: true, player: { id: "coop-m1", name: "Kev", game_name: "[bH]Kev", pos: "entry", gun: "ak47", age: 24, region: "uk", bench: false, human: true, form: "steady" }, seen: Math.floor(Date.now() / 1000) - (online ? 10 : 3000), online, officer: false, version: "2.0.0", added: "2026-12-10 20:00", ready, measured: null });
  return {
    posts, hv, view,
    /** Kev used the invite and made his player: he's in the five */
    kevJoins: (online = true) => {
      hv.invites = [];
      hv.friends = [friend(null, online)];
      hv.people = 2;
      view.career.players = view.career.players.map((p: Body) => (p.id === "squishy" ? { ...p, bench: true } : p));
      view.career.players.push(kev);
    },
    late: () => hv.ready && Object.assign(hv.ready, { late: true, missing: [{ id: "m1", name: "Kev", player: "coop-m1", cant: false }] }),
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      const b = (body ?? {}) as Body;
      if (path === "/api/career") return fixture("list");
      if (path === "/api/career/hall") return { hall: [], coop: [] };
      if (path === "/api/career/c-test/coop" || path.endsWith("/coop")) {
        if (!post) return hv;
        posts.push([path, b]);
        switch (b.do) {
          case "on": hv.on = !!b.on; view.career.coop.on = hv.on; hv.cap = hv.on ? 10 : 8; return { ok: true };
          // (careerux: an invite turns co-op on, as coop/mod.rs does)
          case "invite": if (!hv.on) ((hv.on = true), (view.career.coop.on = true), (hv.cap = 10));
            hv.invites.push({ id: "i1", expires: Math.floor(Date.now() / 1000) + 86000 }); return { ok: true, id: "i1", invite: INVITE };
          case "cancel-invite": hv.invites = []; return { ok: true };
          case "settings": Object.assign(hv.settings, b); return { ok: true };
          case "check": return { ok: true, results: [{ address: "203.0.113.40", ok: true }] };
          case "ready-start": hv.ready = { night: b.night, since: Math.floor(Date.now() / 1000), due: 0, late: false, missing: [] }; return { ok: true };
          case "ready-wait": if (hv.ready) hv.ready.late = false; return { ok: true };
          case "start-night": hv.server = { night: b.night }; return { ok: true };
          // (the game open outside Steam: it has to be closed first, servers::launch_join)
          case "rejoin": return b.restart ? { ok: true } : { ok: true, need_restart_game: true };
          case "remove": hv.friends = []; return { ok: true };
          case "vote-open": hv.votes.unshift({ id: "v9", kind: "plan", night: "", about: String(b.about), options: b.options as string[], count: [0, 1], picked: null }); return { ok: true, id: "v9" };
          case "vote-close": hv.votes = hv.votes.map((v) => (v.id === b.vote ? { ...v, picked: b.pick } : v)); return { ok: true };
          case "answer-suggestion": hv.suggestions = hv.suggestions.map((s) => (s.id === b.suggestion ? { ...s, taken: b.take, why: b.why } : s)); return { ok: true };
          default: return { ok: true };
        }
      }
      if (path.startsWith("/api/career/c-test") || path.startsWith("/api/career/")) return view;
      return undefined;
    },
  };
}

test.describe("the host", () => {
  test.beforeEach(async ({ page }) => {
    await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  });

  test("Invite a friend turns co-op on, the app checks it's reachable, he joins, the night's rules", async ({ page }) => {
    const h = host();
    const { errors } = await open(page, { section: "career", handle: h.handle });
    await careerTab(page, "Team");
    await page.locator(".career-menu-subs .career-menu-sub").filter({ hasText: "Friends" }).click();
    const panel = page.locator("[data-coop-host]");
    await expect(panel).toContainText("Friends play on your clan as themselves");
    await panel.getByRole("button", { name: "Invite a friend" }).click();
    await expect(panel.getByRole("button", { name: "Turn co-op off" })).toBeVisible();
    await expect(panel).toContainText("Roster cap with co-op: 10");
    await expect(panel.locator("[data-coop-code]")).toContainText("LSC1.");
    await expect(panel.locator("[data-coop-friends]")).toContainText("Invite not used");
    await shot(page, "host-invite");
    // (with co-op on the app checks by itself: reachable, so the network help stays folded)
    await expect(panel.locator("[data-coop-reachable]")).toContainText("Friends can reach you at 203.0.113.40");
    expect(h.posts.filter(([, b]) => b.do === "on")).toHaveLength(0);
    // the night's rules are in Career settings › Co-op (careerux)
    await careerTab(page, "Career settings");
    await page.locator(".career-menu-subs .career-menu-sub").filter({ hasText: "Co-op" }).click();
    // (the box follows the saved setting: it changes once the host's app has it)
    await panel.getByLabel(/Show "BOT" on the scoreboard/).click();
    await expect.poll(() => h.posts.some(([, b]) => b.do === "settings" && b.pings === true)).toBe(true);
    // Kev used it (Team › Friends)
    h.kevJoins();
    await careerTab(page, "Team");
    await page.locator(".career-menu-subs .career-menu-sub").filter({ hasText: "Friends" }).click();
    await expect(panel.locator("[data-friend=m1]")).toContainText("Online", { timeout: 8000 });
    await expect(panel.locator("[data-friend=m1]")).toContainText("Entry");
    await shot(page, "host-friends");
    expect(await noSideScroll(page)).toBe(true);
    expect(errors).toEqual([]);
  });

  test("the co-op panel that can't load says why, with Try again, never a spinner forever (U-065)", async ({ page }) => {
    const h = host();
    let broken = true;
    const handle = (path: string, post: boolean, body: unknown) => (broken && !post && path.endsWith("/coop") ? { ok: false, error: "The co-op panel couldn't be read." } : h.handle(path, post, body));
    const { errors } = await open(page, { section: "career", handle });
    await careerTab(page, "Team");
    await page.locator(".career-menu-subs .career-menu-sub").filter({ hasText: "Friends" }).click();
    const panel = page.locator("[data-coop-host]");
    await expect(panel.getByTestId("coop-host-error")).toHaveText("The co-op panel couldn't be read.");
    await expect(panel.locator(".spinner")).toHaveCount(0);
    await shot(page, "host-error");
    broken = false;
    await panel.getByRole("button", { name: "Try again" }).click();
    await expect(panel).toContainText("Friends play on your clan as themselves");
    await expect(panel.getByTestId("coop-host-error")).toHaveCount(0);
    expect(errors).toEqual([]);
  });

  test("the ready check: friends answer, a late one gets the swap prompt, then the co-op night starts", async ({ page }) => {
    const h = host();
    h.hv.on = true;
    h.view.career.coop.on = true;
    h.kevJoins(false);
    await open(page, { section: "career", handle: h.handle, game_open: true });
    const card = page.locator("[data-coop-tonight]").first();
    await expect(card).toContainText("1 friend is in the five tonight");
    await card.getByRole("button", { name: "Start the ready check" }).click();
    await expect(card.locator("[data-coop-ready]")).toContainText("Gizmo");
    await expect(card.locator("[data-coop-ready]")).toContainText("app offline since");
    h.late();
    await expect(card.locator("[data-coop-prompt]")).toContainText("Kev isn't here. Swap someone in?", { timeout: 8000 });
    await shot(page, "host-ready");
    await card.getByRole("button", { name: "Wait 5 more minutes" }).click();
    await expect.poll(() => h.posts.some(([, b]) => b.do === "ready-wait")).toBe(true);
    await card.getByRole("button", { name: /Start the co-op night/ }).click();
    await expect.poll(() => h.posts.find(([, b]) => b.do === "start-night")?.[1].night).toBe("scrim1");
    await expect(card).toContainText("The co-op night is on", { timeout: 8000 });
    // R-007: his game crashed: Join the night again (closing the game open outside Steam, in the same action)
    await card.locator("[data-coop-rejoin]").getByRole("button", { name: "Join the night" }).click();
    await page.getByRole("alertdialog").getByRole("button", { name: "Close and join" }).click();
    await expect.poll(() => h.posts.filter(([, b]) => b.do === "rejoin").map(([, b]) => !!b.restart)).toEqual([false, true]);
  });

  test("a solo night the bots play never polls the co-op panel (S-034)", async ({ page }) => {
    const view = fixture("simulating");
    let coopReads = 0;
    const handle = (path: string, post: boolean) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (path === "/api/career") return fixture("list");
      if (path.endsWith("/coop")) return post ? { ok: true } : (coopReads++, { on: false });
      return view;
    };
    await open(page, { section: "career", handle });
    await expect(page.locator(".career-playing").first()).toBeVisible();
    // (past the rejoin row's 4 s poll: nothing asked for the co-op panel, a whole career load)
    await page.waitForTimeout(5000);
    expect(coopReads).toBe(0);
  });
});

/** The friend's app: the clans they play in, one clan's view through the host's app */
function friendApp() {
  const state = { joined: [] as Body[], online: true, made: false, ready: null as Body | null, server: false, said: [] as string[], officer: false, talked: [] as { id: number; who: string; kind: string; state: string; text: string }[], steam: true, gameOpen: false };
  const card = { id: "coop-m1", name: "Kev", game_name: "[bH]Kev", pos: "entry", gun: "ak47", age: 24, region: "uk", bench: false, human: true, form: "steady", mark: "+", stats: { aim: 58, reflexes: 55, nerve: 50, teamwork: 52, aggression: 70, utility: 45 }, morale: 0, bio: null, drift: { aim: 1 }, memories: [] };
  const roster = () => [
    { id: "leek", name: "Leek", game_name: "[bH]Leek", pos: "support", gun: "m4a1", age: 22, region: "us", bench: false, human: false, form: "steady", mark: "" },
    { id: "nap", name: "Nap", game_name: "[bH]Nap", pos: "awp", gun: "awp", age: 25, region: "se", bench: false, human: false, form: "hot", mark: "" },
    ...(state.made ? [card] : []),
    { id: "ethan", name: "Ethan007", game_name: "[bH]Ethan007", pos: "lurk", gun: "ak47", age: 16, region: "us", bench: true, human: false, form: "cold", mark: "" },
  ];
  const view = () => ({
    career: { id: "c-1", clan: "Basement Heroes", tag: "bH", game: "cstrike", year: 2004, season: "spring", week: 6, consequences: "standard", pace: "own" },
    host: "Gizmo",
    me: { id: "m1", name: "Kev", officer: state.officer, made: state.made, steam: state.steam, player: state.made ? card : null, talked: state.talked },
    roster: roster(), people: state.made ? 2 : 1,
    next: { id: "w6", kind: "match", vs: "Night Shift", map: "de_dust2", at: null, state: "next", how: "", in_five: state.made },
    table: { name: "Dial Tone League", division: "open", rows: [{ clan: "Night Shift", ours: false, played: 5, won: 4, lost: 1, drawn: 0, diff: 30 }, { clan: "Basement Heroes", ours: true, played: 5, won: 3, lost: 2, drawn: 0, diff: 12 }] },
    results: [{ night: "w5", kind: "match", vs: "Sauna Rush", map: "de_inferno", score: [16, 11], how: "coop", mine: { k: 21, d: 14, hs: 9, adr: 82, mvp: true } }],
    clan: [{ n: 1, who: "you", name: "Gizmo", key: "talk.raw", args: { text: "ok we run long A first half" } }, { n: 2, who: "nap", name: "Nap", key: "talk.raw", args: { text: "long is mine. dont peek it kev" } }, ...state.said.map((s, i) => ({ n: 10 + i, who: "coop-m1", name: "Kev", key: "talk.raw", args: { text: s } }))],
    ready: state.ready, server: state.server ? { up: true, night: "w6", in: true } : null,
    budget: { cap: 260, min: 20, max: 95, positions: ["entry", "awp", "support", "lurk", "anchor"], guns: ["ak47", "m4a1", "awp"], full: false },
    avail: null, votes: [{ id: "v1", kind: "plan", night: "w6", about: "T opening on de_dust2", options: ["Long", "Mid"], mine: null, count: [1, 0], bots: [{ name: "Nap", pick: 0 }], picked: null, binding: false }],
    suggestions: [], offnights: { left: 2 }, version: "2.0.0",
    scrapbook: [{ night: "w5", kind: "match", vs: "Sauna Rush", map: "de_inferno", score: [16, 11], mine: { k: 21, d: 14, hs: 9, adr: 82, clutch: 1, rating: 1.24, mvp: true }, lines: [] }],
  });
  const joined = { id: "cj-1", clan: "Basement Heroes", tag: "bH", game: "cstrike", host: "Gizmo", added: "2026-12-10", cache: { next: { id: "w6", kind: "match", vs: "Night Shift", map: "de_dust2", at: 1765400000, state: "next", how: "", in_five: true }, card, as_of: 1765390000 } };
  const posts: [string, Body][] = [];
  return {
    state, posts,
    handle: (path: string, post: boolean, body: unknown) => {
      const b = (body ?? {}) as Body;
      if (path === "/api/career") return fixture("rooms-list");
      if (path === "/api/career/hall") return { hall: [], coop: [] };
      if (path === "/api/career/world") return fixture("world");
      // (the friend's own solo career, behind the Careers page)
      if (path.startsWith("/api/career/")) return fixture("fresh");
      if (!path.startsWith("/api/coop")) return undefined;
      if (post) posts.push([path, b]);
      if (path === "/api/coop/joined") return { joined: state.joined, hall: [] };
      if (path === "/api/coop/joined/accept") {
        if (b.peek) return { clan: "Basement Heroes", host: "Gizmo", game: "cstrike" };
        state.joined = [joined];
        return { ok: true, joined };
      }
      if (path === "/api/coop/joined/cj-1") return state.online ? { online: true, joined, view: view() } : { online: false, offline: true, why: "Host offline: Gizmo's Loner-Strike isn't reachable right now.", joined, cache: joined.cache };
      if (path === "/api/coop/joined/cj-1/act") {
        if (b.do === "player") state.made = true;
        if (b.do === "ready") state.ready = { night: "w6", since: 0, wait: 3, mine: b.answer, answers: [{ name: "Kev", answer: b.answer }] };
        if (b.do === "say") state.said.push(String(b.text));
        if (b.do === "forget") state.talked = state.talked.filter((m) => b.id !== undefined && m.id !== b.id);
        if (b.do === "steam") state.steam = true;
        return { ok: true };
      }
      if (path === "/api/coop/joined/cj-1/play") return state.gameOpen && !b.restart ? { ok: true, need_restart_game: true } : { ok: true };
      return { ok: true };
    },
  };
}

test.describe("stage 2", () => {
  test.beforeEach(async ({ page }) => {
    await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  });

  test("the host opens a vote, picks, and answers a friend's suggestion with why", async ({ page }) => {
    const h = host();
    h.hv.on = true;
    h.view.career.coop.on = true;
    h.kevJoins();
    h.hv.suggestions = [{ id: "s1", from: "m1", name: "Kev", kind: "sign", text: "sign the awper from #pickup", taken: null, why: "", at: 0, week: 6 }];
    await open(page, { section: "career", handle: h.handle });
    await careerTab(page, "coop-rules");
    const s2 = page.locator("[data-coop-stage2]");
    await s2.getByLabel("Vote on").fill("T opening on de_dust2");
    await s2.getByLabel(/Choices/).fill("Long, Mid");
    await s2.getByRole("button", { name: "Open the vote" }).click();
    await expect(s2.locator("[data-vote=v9]")).toContainText("Long 0 · Mid 1", { timeout: 8000 });
    await s2.locator("[data-vote=v9]").getByRole("button", { name: "Pick Mid" }).click();
    await expect(s2.locator("[data-vote=v9]")).toContainText("Picked: Mid", { timeout: 8000 });
    const sug = s2.locator("[data-suggestion=s1]");
    await sug.getByPlaceholder(/Why/).fill("no money this week");
    await sug.getByRole("button", { name: "Not now" }).click();
    await expect.poll(() => h.posts.find(([, b]) => b.do === "answer-suggestion")?.[1]).toMatchObject({ take: false, why: "no money this week" });
    await expect(sug).toContainText("not taken: no money this week", { timeout: 8000 });
    await shot(page, "host-stage2");
  });
});

test.describe("the friend", () => {
  // R-011: the game open outside Steam: Close and join sends the restart (the busy lock dropped it before);
  // R-041: no SteamID at join: a plain note and Send my SteamID
  test("Close and join restarts the game; a missing SteamID is said and can be sent", async ({ page }) => {
    const f = friendApp();
    f.state.joined = [{ id: "cj-1", clan: "Basement Heroes", tag: "bH", game: "cstrike", host: "Gizmo", added: "2026-12-10", cache: { next: null, card: null, as_of: 0 } }];
    f.state.made = true;
    f.state.steam = false;
    f.state.server = true;
    f.state.gameOpen = true;
    const { errors } = await open(page, { section: "career", handle: f.handle });
    await page.locator("section[data-coop-joined]").getByRole("button", { name: "Open" }).click();
    const clan = page.locator("[data-coop-friend]");
    const note = clan.locator("[data-coop-nosteam]");
    await expect(note).toContainText("doesn't know your SteamID", { timeout: 9000 });
    await note.getByRole("button", { name: "Send my SteamID" }).click();
    await expect.poll(() => f.posts.some(([, b]) => b.do === "steam")).toBe(true);
    await expect(note).toHaveCount(0, { timeout: 9000 });
    await clan.locator("[data-coop-join]").getByRole("button", { name: "Join the night" }).click();
    await page.getByRole("alertdialog").getByRole("button", { name: "Close and join" }).click();
    await expect.poll(() => f.posts.filter(([p]) => p.endsWith("/play")).map(([, b]) => !!b.restart)).toEqual([false, true]);
    expect(errors).toEqual([]);
  });

  test("joins with an invite, makes a player, answers the ready check, joins the night, talks in #clan", async ({ page }) => {
    test.setTimeout(40_000);
    const f = friendApp();
    const { errors } = await open(page, { section: "career", handle: f.handle });
    // (careerux: with no clan joined yet it's one link, "Join a friend's clan ›")
    await page.locator("button[data-coop-joined]").click();
    const box = page.locator("section[data-coop-joined]");
    await expect(box).toContainText("Clans you play in");
    // (your name in their clan comes from Steam where there is one)
    await box.getByLabel(/paste their invite/).fill(INVITE);
    await expect(box.locator("[data-coop-peek]")).toContainText("Basement Heroes, Gizmo's career");
    await box.getByRole("button", { name: "Join the clan" }).click();
    const clan = page.locator("[data-coop-friend]");
    await expect(clan.locator("[data-coop-status]")).toContainText("Connected to Gizmo's app");
    // make the player: the budget is the host's (260 in Open)
    const make = clan.locator("[data-coop-make]");
    await expect(make).toContainText("Points left: 0 (cap 260)");
    await make.getByLabel("Name").fill("Kev");
    await make.getByRole("button", { name: "Make my player" }).click();
    await expect.poll(() => f.posts.find(([, b]) => b.do === "player")?.[1].name).toBe("Kev");
    await expect(clan.locator("[data-plate=coop-m1]")).toContainText("That's you", { timeout: 9000 });
    await shot(page, "friend-team");
    // the ready check
    f.state.ready = { night: "w6", since: 0, wait: 3, mine: null, answers: [{ name: "Kev", answer: "" }] };
    await expect(clan.locator("[data-coop-readycheck]")).toContainText("Ready check: vs Night Shift on de_dust2", { timeout: 9000 });
    await clan.locator("[data-coop-readycheck]").getByRole("button", { name: "Ready", exact: true }).click();
    await expect.poll(() => f.posts.find(([, b]) => b.do === "ready")?.[1].answer).toBe("ready");
    await shot(page, "friend-ready");
    f.state.server = true;
    await clan.locator("[data-coop-join]").getByRole("button", { name: "Join the night" }).click({ timeout: 9000 });
    await expect.poll(() => f.posts.some(([p]) => p.endsWith("/play"))).toBe(true);
    // the Locker room: a friend's line is text; the captain is @, people +
    await clan.getByRole("button", { name: "Locker room" }).click();
    const irc = clan.locator("[data-coop-locker]");
    await expect(irc).toContainText("<@Gizmo> ok we run long A first half");
    await irc.getByPlaceholder(/Say something/).fill("<b>i peek what i want</b>");
    await irc.getByRole("button", { name: "Send" }).click();
    await expect(irc).toContainText("<+Kev> <b>i peek what i want</b>", { timeout: 9000 });
    await shot(page, "friend-locker");
    // my player: real numbers and the stat points with the drift arrow
    await clan.getByRole("button", { name: "My player" }).click();
    await expect(clan.locator("[data-coop-card]")).toContainText("When bots play a night without you");
    await expect(clan.locator("[data-coop-card]")).toContainText("58 ▲");
    await expect(clan.locator("[data-coop-stage2f]")).toContainText("T opening on de_dust2");
    // the scrapbook: the card from the host's app, with Kev's own numbers
    await clan.getByRole("button", { name: "Scrapbook" }).click();
    const scrap = clan.locator("[data-scrap=w5]");
    await expect(scrap.locator("img")).toHaveAttribute("src", "/api/coop/joined/cj-1/card/w5");
    await expect(scrap).toContainText("you 21-14, 82 damage a round, rating 1.24 · MVP");
    expect(await noSideScroll(page)).toBe(true);
    expect(errors).toEqual([]);
  });

  test("an officer starts the ready check and swaps two of the clan; votes on a plan pick", async ({ page }) => {
    const f = friendApp();
    f.state.joined = [{ id: "cj-1", clan: "Basement Heroes", tag: "bH", game: "cstrike", host: "Gizmo", added: "2026-12-10", cache: { next: null, card: null, as_of: 0 } }];
    f.state.made = true;
    f.state.officer = true;
    await open(page, { section: "career", handle: f.handle });
    await page.locator("[data-coop-joined]").getByRole("button", { name: "Open" }).click();
    const clan = page.locator("[data-coop-friend]");
    await clan.getByRole("button", { name: "My player" }).click();
    const off = clan.locator("[data-coop-officer]");
    await off.getByRole("button", { name: "Start the ready check" }).click();
    await expect.poll(() => f.posts.find(([, b]) => b.do === "officer")?.[1]).toMatchObject({ do2: "ready-start", night: "w6" });
    await off.getByLabel("One of the five").selectOption("nap");
    await off.getByLabel("Swap with").selectOption("ethan");
    await off.getByRole("button", { name: "Swap" }).click();
    await expect.poll(() => f.posts.filter(([, b]) => b.do === "officer").pop()?.[1]).toMatchObject({ do2: "lineup", a: "nap", b: "ethan" });
    await clan.locator("[data-coop-stage2f] [data-vote=v1]").getByRole("button", { name: "Mid (0)" }).click();
    await expect.poll(() => f.posts.find(([, b]) => b.do === "vote")?.[1]).toMatchObject({ vote: "v1", pick: 1 });
  });

  test("what the bots remember from what Kev said: his own list, forget one, forget all", async ({ page }) => {
    const f = friendApp();
    f.state.joined = [{ id: "cj-1", clan: "Basement Heroes", tag: "bH", game: "cstrike", host: "Gizmo", added: "2026-12-10", cache: { next: null, card: null, as_of: 0 } }];
    f.state.made = true;
    f.state.talked = [
      { id: 4, who: "Nap", kind: "promise", state: "", text: "you promised in irc to hold b on inferno" },
      { id: 5, who: "Leek", kind: "argument", state: "", text: "you called him trash in irc" },
    ];
    await open(page, { section: "career", handle: f.handle });
    await page.locator("[data-coop-joined]").getByRole("button", { name: "Open" }).click();
    const clan = page.locator("[data-coop-friend]");
    await clan.getByRole("button", { name: "My player" }).click();
    const box = clan.locator("[data-coop-talked]");
    await expect(box).toContainText("What the bots remember from what you said");
    await expect(box).toContainText("Nap: you promised in irc to hold b on inferno");
    await shot(page, "friend-talked");
    await box.locator(".coop-talked").first().getByRole("button", { name: "Forget" }).click();
    await expect.poll(() => f.posts.find(([, b]) => b.do === "forget")?.[1]).toEqual({ do: "forget", id: 4 });
    await expect(box.locator(".coop-talked")).toHaveCount(1, { timeout: 9000 });
    await box.getByRole("button", { name: "Forget all of it" }).click();
    await expect.poll(() => f.posts.filter(([, b]) => b.do === "forget").pop()?.[1]).toEqual({ do: "forget" });
    await expect(box).toHaveCount(0, { timeout: 9000 });
  });

  test("host offline: the next night's time and their own card, nothing else", async ({ page }) => {
    const f = friendApp();
    f.state.joined = [{ id: "cj-1", clan: "Basement Heroes", tag: "bH", game: "cstrike", host: "Gizmo", added: "2026-12-10", cache: { next: null, card: null, as_of: 0 } }];
    f.state.online = false;
    await open(page, { section: "career", handle: f.handle });
    await page.locator("[data-coop-joined]").getByRole("button", { name: "Open" }).click();
    const off = page.locator("[data-coop-offline]");
    await expect(off.locator("[data-coop-status]")).toHaveText("Host offline");
    await expect(off).toContainText("Next: vs Night Shift on de_dust2");
    await expect(off.locator("[data-coop-card]")).toContainText("Kev");
    await expect(off.locator(".coop-tabs")).toHaveCount(0);
    await shot(page, "friend-offline");
  });
});
