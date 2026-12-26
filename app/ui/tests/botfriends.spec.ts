// Bot friends (views/botfriends, botfriends.rs) with every request faked (bots.config.ts): Play's
// Friends row, the invite limit, who was in your last game, the unfriend note, the People page's
// friends (remove, export, import, make one), and Career's recruits and ringer. The list fixture
// has the shape the Rust side answers with (botfriends.rs, the_ui_fixture_matches_the_view).
// LS_SHOTS=<folder>: also takes a picture of each screen.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { MAPS, open, shot as picture, careerTab } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const read = (dir: string, name: string) => JSON.parse(readFileSync(join(here, "fixtures", dir, `${name}.json`), "utf8"));
const LIST = () => read("botfriends", "list");
const shot = (page: Page, name: string) => picture(page, `botfriends-${name}`);
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

type Friend = { id: string; card: { name: string }; invited: boolean; always: boolean; team: string };
type List = { friends: Friend[]; invited: number; notes: unknown[]; last: { players: { name: string; friend: boolean }[] } | null };

/** The bot friends routes: the list, changed by what the page posts */
function friends(start: List = LIST(), posts: [string, Record<string, unknown>][] = []) {
  const v = start;
  return {
    posts,
    v,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/botfriends")) return undefined;
      const b = (body ?? {}) as Record<string, unknown>;
      if (post) posts.push([path, b]);
      if (path.endsWith("/export")) return { ok: true, file: { format: "lsplayer", version: 1, ...v.friends.find((f) => path.includes(`/${f.id}/`))!.card } };
      if (path.endsWith("/update")) {
        if (b.dismiss) v.notes = [];
        const f = v.friends.find((x) => x.id === b.id);
        if (f && b.invited !== undefined) f.invited = b.invited as boolean;
        if (f && b.always !== undefined) (f.always = b.always as boolean), b.always && (f.invited = true);
        if (f && b.team) f.team = b.team as string;
      }
      if (path.endsWith("/remove")) v.friends = v.friends.filter((f) => f.id !== b.id);
      if (path.endsWith("/add")) {
        const name = (b.from_last as string) ?? (b.card as { name: string }).name;
        v.friends.push({ id: `f${v.friends.length + 10}`, card: { ...(v.friends[0].card as object), name }, kind: b.from_last ? "bot" : b.kind, invited: false, always: false, team: "random", added: 1, history: { games: 1, last: 1, affinity: 3, kills: 0, deaths: 0 } } as Friend);
        v.last?.players.forEach((p) => p.name === name && (p.friend = true));
      }
      if (path.endsWith("/import")) {
        const card = JSON.parse(b.text as string);
        v.friends.push({ id: "f20", card, kind: "made", invited: false, always: false, team: "random", added: 1, history: { games: 0, last: 0, affinity: 0, kills: 0, deaths: 0 } } as Friend);
        return { ...structuredClone(v), invited: v.friends.filter((f) => f.invited).length, done: "f20" };
      }
      return { ...structuredClone(v), invited: v.friends.filter((f) => f.invited).length };
    },
  };
}

const openPlay = (page: Page, f: ReturnType<typeof friends>) => open(page, { section: "play", maps: MAPS, handle: f.handle });

test("Play: the Bot friends row, folded to its count, ticks who comes, always bring and the team", async ({ page }) => {
  const f = friends();
  const { errors } = await openPlay(page, f);
  const row = page.locator(".bf-row");
  await expect(row).toBeVisible();
  // (named Bot friends: Play with friends is for real people) folded to "2 coming (up to 8) · Change"
  await expect(row.locator("#bf-row-label")).toContainText("Bot friends");
  await expect(row.locator(".bf-count")).toHaveText("2 coming (up to 8)");
  await expect(row.locator(".bf-item")).toHaveCount(0);
  await row.getByRole("button", { name: "Change" }).click();
  await expect(row.getByRole("button", { name: "Hide" })).toHaveAttribute("aria-expanded", "true");
  await expect(row.locator(".bf-item")).toHaveCount(4);
  await expect(row.getByRole("checkbox", { name: "Bring Sable" })).toBeChecked();
  await expect(row.getByRole("checkbox", { name: "Bring Kettle" })).not.toBeChecked();
  await expect(row).toContainText("Bot friends count toward the bot count: 9 bots means 2 friends and 7 others.");
  await shot(page, "play-row");
  await row.getByRole("checkbox", { name: "Bring Kettle" }).click();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botfriends/update", { id: "f3", invited: true }]);
  await expect(row.locator(".bf-count")).toHaveText("3 coming (up to 8)");
  await row.getByRole("combobox", { name: "Team for Kettle" }).selectOption("with");
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botfriends/update", { id: "f3", team: "with" }]);
  await row.locator(".bf-item").nth(3).getByRole("checkbox", { name: "Always bring" }).click();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botfriends/update", { id: "f4", always: true }]);
  // the Play button still starts the game with the bot count
  expect(await noSideScroll(page)).toBe(true);
  expect(errors).toEqual([]);
});

test("Play: at most 8 friends come, with a clear note", async ({ page }) => {
  const list = LIST();
  const base = list.friends[2];
  list.friends = Array.from({ length: 10 }, (_, i) => ({ ...structuredClone(base), id: `f${i + 1}`, card: { ...base.card, name: `Pal${i + 1}` }, invited: i < 8, always: false }));
  list.notes = [];
  const f = friends(list);
  await openPlay(page, f);
  const row = page.locator(".bf-row");
  await expect(row.locator(".bf-count")).toHaveText("8 coming (up to 8)");
  await row.getByRole("button", { name: "Change" }).click();
  await expect(row).toContainText("8 friends can come at once.");
  await row.getByRole("checkbox", { name: "Bring Pal9" }).click();
  await expect(row.getByRole("alert")).toHaveText("8 friends can come at once. Uncheck one to bring another.");
  await expect(row.getByRole("checkbox", { name: "Bring Pal9" })).not.toBeChecked();
  expect(f.posts).toEqual([]);
  // fewer bots than friends: says who comes
  await page.getByRole("group", { name: "Bots" }).getByRole("button", { name: "5", exact: true }).click();
  await expect(row).toContainText("Only 5 bots in this game: the first 5 friends come (always bring first).");
  await shot(page, "play-limit");
  // unticking one makes room
  await row.getByRole("checkbox", { name: "Bring Pal1", exact: true }).click();
  await expect(row.getByRole("checkbox", { name: "Bring Pal1", exact: true })).not.toBeChecked();
  await row.getByRole("checkbox", { name: "Bring Pal9" }).click();
  await expect(row.getByRole("checkbox", { name: "Bring Pal9" })).toBeChecked();
});

test("Play: more friends ticked than bots is said even with the row folded", async ({ page }) => {
  // (a 2.0.0 report: 7 friends invited, fewer came and nothing said why)
  const list = LIST();
  const base = list.friends[2];
  list.friends = Array.from({ length: 7 }, (_, i) => ({ ...structuredClone(base), id: `f${i + 1}`, card: { ...base.card, name: `Pal ${i + 1}` }, invited: true, always: false }));
  list.notes = [];
  const { errors } = await openPlay(page, friends(list));
  const row = page.locator(".bf-row");
  await expect(row.locator(".bf-count")).toHaveText("7 coming (up to 8)");
  await expect(row.getByTestId("bf-over")).toHaveCount(0);
  await page.getByRole("group", { name: "Bots" }).getByRole("button", { name: "5", exact: true }).click();
  await expect(row.locator(".bf-item")).toHaveCount(0);
  await expect(row.getByTestId("bf-over")).toHaveText("Only 5 bots in this game: the first 5 friends come (always bring first).");
  await expect(row.getByTestId("bf-over")).toHaveClass(/bf-warn/);
  await shot(page, "play-over-folded");
  await page.getByRole("group", { name: "Bots" }).getByRole("button", { name: "9", exact: true }).click();
  await expect(row.getByTestId("bf-over")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("Play: who was in your last game, with Add friend", async ({ page }) => {
  const f = friends();
  await openPlay(page, f);
  const last = page.locator(".bf-last");
  await expect(last.getByRole("heading", { name: "Who was in your last game" })).toBeVisible();
  // bots only (not you); a friend is marked
  await expect(last.locator(".bf-last-item")).toHaveCount(3);
  await expect(last.locator(".bf-last-item").nth(0)).toContainText("Friend");
  await expect(last.locator(".bf-last-item").nth(1)).toContainText("8 kills, 11 deaths");
  await expect(last.locator(".bf-last-item").nth(1)).toContainText("Not a fan");
  await shot(page, "last-game");
  await last.locator(".bf-last-item").nth(1).getByRole("button", { name: "Add friend" }).click();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botfriends/add", { from_last: "Gravel" }]);
  await expect(page.getByText("Gravel is your friend now.")).toBeVisible();
  await expect(last.locator(".bf-last-item").nth(1)).toContainText("Friend");
  await expect(page.locator(".bf-row .bf-count")).toHaveText("2 coming (up to 8)");
  await page.locator(".bf-row").getByRole("button", { name: "Change" }).click();
  await expect(page.locator(".bf-row .bf-item")).toHaveCount(5);
});

test("Play: a full list can't add more", async ({ page }) => {
  const list = LIST();
  const base = list.friends[2];
  list.friends = Array.from({ length: 32 }, (_, i) => ({ ...structuredClone(base), id: `f${i + 1}`, card: { ...base.card, name: `Pal${i + 1}` }, invited: false }));
  await openPlay(page, friends(list));
  const last = page.locator(".bf-last");
  await expect(last.getByRole("button", { name: "Add friend" }).first()).toBeDisabled();
  await expect(last).toContainText("Your list is full (32).");
});

test("Play: the unfriend note, dismissed", async ({ page }) => {
  const f = friends();
  await openPlay(page, f);
  const note = page.locator(".bf-unfriend");
  await expect(note).toHaveText(/Toaster unfriended you after too many teamkills\./);
  await shot(page, "unfriend");
  await note.getByRole("button", { name: "OK" }).click();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botfriends/update", { dismiss: true }]);
  await expect(note).toHaveCount(0);
});

test("Play: no friends yet says how to get some", async ({ page }) => {
  const list = LIST();
  list.friends = [];
  list.notes = [];
  list.last = null;
  await openPlay(page, friends(list));
  await expect(page.locator(".bf-row")).toContainText("No bot friends yet.");
  await expect(page.locator(".bf-last")).toHaveCount(0);
});

// ---- People ------------------------------------------------------------------------------

const arch = (name: string) => ({ name, weight: 10, letter: "c", style: "-", fixed: [], group: "" });
const PEOPLE = {
  game: "cstrike",
  people: { archetypes: ["just_plays", "joker", "salty_vet", "polite_regular"].map(arch), weights: [], conflicts: [] },
  problems: [],
  names: ["Sable", "Gravel"],
  regulars: [],
  newBeside: false,
  canRestore: false,
  catalog: {
    traits: [["warmth", ["cold", "neutral", "warm"]], ["temper", ["chill", "normal", "tilty"]], ["talk", ["silent", "quiet", "normal", "chatty", "spammer"]], ["humor", ["none", "dry", "goofy", "troll"]], ["style", ["rusher", "careful"]]].map(([key, values]) => ({ key, values })),
    hobbies: [],
    letters: [],
  },
};

async function openPeople(page: Page, f: ReturnType<typeof friends>) {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    const post = r.request().method() === "POST";
    const own = f.handle(path, post, post ? r.request().postDataJSON() : null);
    if (own !== undefined) return r.fulfill({ json: own });
    if (path === "/api/tools/people") return r.fulfill({ json: PEOPLE });
    if (path === "/api/tools/people/check") return r.fulfill({ json: { problems: [], who: [] } });
    return r.fulfill({ json: {} });
  });
  await page.goto("/tools-dev.html?open=people");
  await page.getByRole("button", { name: "Bot friends", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Your bot friends" })).toBeVisible();
  return errors;
}

test("People: the friends list, remove, export and import", async ({ page }) => {
  const f = friends();
  const errors = await openPeople(page, f);
  const cards = page.locator(".bf-card");
  await expect(cards).toHaveCount(4);
  await expect(cards.nth(0)).toContainText("Met in a game");
  await expect(cards.nth(0)).toContainText("14 games together");
  await expect(cards.nth(1)).toContainText("After a real player");
  await expect(cards.nth(2)).toContainText("No games together yet");
  await expect(page.locator(".bf-people-head")).toContainText("4 of 32 friends.");
  await shot(page, "people");
  // export: the card as a .lsplayer download
  const download = page.waitForEvent("download");
  await cards.nth(0).getByRole("button", { name: "Export" }).click();
  expect((await download).suggestedFilename()).toBe("Sable.lsplayer");
  // remove asks first
  await cards.nth(2).getByRole("button", { name: "Remove" }).click();
  await expect(page.getByText("Remove Kettle from your bot friends?")).toBeVisible();
  await shot(page, "people-remove");
  await page.getByRole("alertdialog").getByRole("button", { name: "Remove" }).click();
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botfriends/remove", { id: "f3" }]);
  await expect(cards).toHaveCount(3);
  // import a .lsplayer
  const file = { format: "lsplayer", version: 1, name: "Visitor", country: "de", age: 30, pos: "anchor", gun: "m4a1", traits: "", bio: "", pitch: 100, stats: { aim: 60, reflexes: 60, nerve: 70, teamwork: 70, utility: 60, aggression: 30 }, gender: "" };
  await page.locator(".bf-people-head input[type=file]").setInputFiles({ name: "Visitor.lsplayer", mimeType: "application/json", buffer: Buffer.from(JSON.stringify(file)) });
  await expect.poll(() => f.posts.at(-1)?.[0]).toBe("/api/botfriends/import");
  expect(JSON.parse(f.posts.at(-1)![1].text as string).name).toBe("Visitor");
  await expect(page.getByText("Visitor is your friend now.")).toBeVisible();
  await expect(cards).toHaveCount(4);
  expect(errors).toEqual([]);
});

test("People: each friend's mic habit shows and can be set", async ({ page }) => {
  const f = friends();
  const errors = await openPeople(page, f);
  const card = page.locator(".bf-card").nth(0);
  const pick = card.locator("[data-mic] select");
  // (automatic: what it works out to, from the card)
  await expect(pick).toHaveValue("auto");
  await expect(pick.locator("option").first()).toHaveText("Automatic (loves talking)");
  await pick.selectOption("rarely");
  await expect.poll(() => f.posts.at(-1)).toEqual(["/api/botfriends/update", { id: "f1", mic: "rarely" }]);
  expect(await noSideScroll(page)).toBe(true);
  expect(errors).toEqual([]);
});

test("People: make a friend on a budget, after a real player", async ({ page }) => {
  const f = friends();
  await openPeople(page, f);
  await page.getByRole("button", { name: "Make a friend" }).click();
  const make = page.getByRole("region", { name: "Make a friend" });
  await expect(make).toBeVisible();
  const add = make.getByRole("button", { name: "Add friend" });
  await expect(add).toBeDisabled();
  await make.getByRole("textbox", { name: "Name", exact: true }).fill("Mirror");
  await expect(add).toBeEnabled();
  await make.getByRole("combobox", { name: "Kind", exact: true }).selectOption("real");
  await expect(make.getByRole("note")).toContainText("chat stays personality-only and never claims anything about the real person");
  await make.getByRole("combobox", { name: "Kind of person" }).selectOption("joker");
  await make.getByRole("combobox", { name: "Humor" }).selectOption("dry");
  await make.getByRole("combobox", { name: "Position" }).selectOption("awp");
  // over the budget: can't add
  await make.getByRole("slider", { name: "Aim" }).fill("95");
  await make.getByRole("slider", { name: "Reflexes" }).fill("95");
  await expect(make).toContainText("points over the budget");
  await expect(add).toBeDisabled();
  await shot(page, "make");
  await make.getByRole("slider", { name: "Reflexes" }).fill("40");
  await expect(make).toContainText("points left");
  await add.click();
  await expect.poll(() => f.posts.at(-1)?.[0]).toBe("/api/botfriends/add");
  const body = f.posts.at(-1)![1] as { kind: string; card: { name: string; arch: string; traits: string; pos: string; gun: string; stats: { aim: number } } };
  expect(body.kind).toBe("real");
  expect(body.card).toMatchObject({ name: "Mirror", arch: "joker", traits: "humor=dry", pos: "awp", gun: "awp", format: "lsplayer" });
  expect(body.card.stats.aim).toBe(95);
  await expect(page.getByText("Mirror is your friend now.")).toBeVisible();
  await expect(make).toHaveCount(0);
});

// ---- Career ------------------------------------------------------------------------------

function career(view: string, posts: [string, unknown][] = []) {
  let now = read("career", view);
  return {
    posts,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (path === "/api/career") return read("career", "list");
      if (path === "/api/career/world") return read("career", "world");
      if (path === "/api/career/hall") return read("career", "hall");
      if (post && path.endsWith("/friends")) {
        posts.push([path, body]);
        const b = body as { what: string; friend: string; sitout?: string };
        now = structuredClone(now);
        const c = now.career;
        const card = LIST().friends.find((f: Friend) => f.id === b.friend)?.card;
        if (b.what === "recruit") c.players.push({ ...c.players.find((p: { clan: string }) => p.clan === "trial"), id: "fr1", name: card.name, known: "seen", friend: b.friend });
        if (b.what === "ringer") {
          const starter = c.players.find((p: { id: string }) => p.id === b.sitout);
          if (starter) starter.bench = true;
          c.players.push({ ...starter, id: "ring1", name: card.name, bench: false, friend: b.friend, ringer: "scrim1", satOut: b.sitout });
          now.next.home = now.next.home.map((id: string) => (id === b.sitout ? "ring1" : id));
        }
        if (b.what === "unring") {
          c.players = c.players.filter((p: { ringer?: string }) => !p.ringer);
          c.players.forEach((p: { id: string; bench: boolean }) => p.id === "leek" && (p.bench = false));
          now.next.home = now.next.home.map((id: string) => (id === "ring1" ? "leek" : id));
        }
      }
      return now;
    },
  };
}

// (inside the career, not its list; the Team tab draws a 3D stage: WebGL in headless Chromium)
async function inCareer(page: Page) {
  test.setTimeout(60_000);
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
}

test("Career: friends come to tryouts as known recruits", async ({ page }) => {
  await inCareer(page);
  const f = friends();
  const c = career("own-tryouts");
  await open(page, { section: "career", handle: (p, post, b) => f.handle(p, post, b) ?? c.handle(p, post, b) });
  await careerTab(page, "Tryouts");
  const rec = page.getByRole("region", { name: "Bot friends at tryouts" });
  await expect(rec.locator("li")).toHaveCount(4);
  await shot(page, "career-recruits");
  await rec.locator("li").nth(0).getByRole("button", { name: "Bring to tryouts" }).click();
  await expect.poll(() => c.posts.at(-1)).toEqual([expect.stringMatching(/\/api\/career\/.+\/friends$/), { what: "recruit", friend: "f1" }]);
  await expect(rec.locator("li").nth(0)).toContainText("In this career");
  // the candidate card is marked
  const cand = page.locator(".career-cand", { hasText: "Sable" });
  await expect(cand.locator(".bf-mark")).toHaveText("Friend");
  expect(await noSideScroll(page)).toBe(true);
});

test("Career: a friend as a ringer for the next night", async ({ page }) => {
  const f = friends();
  const c = career("fresh");
  await inCareer(page);
  await open(page, { section: "career", handle: (p, post, b) => f.handle(p, post, b) ?? c.handle(p, post, b) });
  await careerTab(page, "Team");
  const ringer = page.getByRole("region", { name: "Ringer" });
  await expect(ringer).toContainText("A bot friend stands in for the next night only");
  await ringer.getByRole("combobox", { name: "Friend", exact: true }).selectOption("f2");
  await ringer.getByRole("combobox", { name: "Sits out" }).selectOption("leek");
  await shot(page, "career-ringer");
  await ringer.getByRole("button", { name: "Bring a ringer" }).click();
  await expect.poll(() => c.posts.at(-1)).toEqual([expect.stringMatching(/\/friends$/), { what: "ringer", friend: "f2", sitout: "leek" }]);
  await expect(ringer).toContainText("Mira is your ringer for the next night. Vex sits it out.");
  await expect(page.locator(".team-plate", { hasText: "Mira" }).locator(".bf-mark")).toHaveText("Ringer");
  await shot(page, "career-ringer-set");
  await ringer.getByRole("button", { name: "Send home" }).click();
  await expect.poll(() => c.posts.at(-1)).toEqual([expect.stringMatching(/\/friends$/), { what: "unring" }]);
  await expect(ringer.getByRole("button", { name: "Bring a ringer" })).toBeVisible();
  expect(await noSideScroll(page)).toBe(true);
});

// The cards and the form name each kind of person as Bot people's Kinds tab does (U-053)
test("People: a friend's kind of person by its name", async ({ page }) => {
  const f = friends();
  const errors = await openPeople(page, f);
  const cards = page.locator(".bf-card");
  await expect(cards.nth(0)).toContainText(" · Joker");
  await expect(cards.nth(1)).toContainText(" · Polite regular");
  await page.getByRole("button", { name: "Make a friend" }).click();
  const kinds = page.getByRole("region", { name: "Make a friend" }).getByRole("combobox", { name: "Kind of person" }).locator("option");
  await expect(kinds).toContainText(["Just plays", "Joker", "Salty vet", "Polite regular"]);
  expect(errors).toEqual([]);
});

// Loading says what it reads; an answer without the list says why, and Try again asks again (U-048)
test("People: Bot friends while loading, and an answer without the list", async ({ page }) => {
  const f = friends();
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  let broken = true;
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    if (path === "/api/botfriends") {
      await new Promise((done) => setTimeout(done, 800));
      if (broken) return r.fulfill({ json: { ok: false, error: "Couldn't save your bot friends (the disk is full)." } });
    }
    const post = r.request().method() === "POST";
    const own = f.handle(path, post, post ? r.request().postDataJSON() : null);
    if (own !== undefined) return r.fulfill({ json: own });
    if (path === "/api/tools/people") return r.fulfill({ json: PEOPLE });
    return r.fulfill({ json: {} });
  });
  await page.goto("/tools-dev.html?open=people");
  await page.getByRole("button", { name: "Bot friends", exact: true }).click();
  await expect(page.getByText("Reading your bot friends…")).toBeVisible();
  await shot(page, "people-loading");
  const alert = page.getByRole("alert").filter({ hasText: "the disk is full" });
  await expect(alert).toContainText("Couldn't save your bot friends (the disk is full).");
  await shot(page, "people-error");
  broken = false;
  await alert.getByRole("button", { name: "Try again" }).click();
  await expect(page.getByRole("heading", { name: "Your bot friends" })).toBeVisible();
  await expect(page.locator(".bf-card")).toHaveCount(4);
  expect(errors).toEqual([]);
});
