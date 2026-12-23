// Bot people › Played with (people/played.rs, Played.tsx): the regulars you've played with, each edited in
// Named bots' editor from who they are now, saved as a named bot with exactly those values plus the change;
// a bot friend goes to their card, a Career player's name says Career keeps its own people, and Edit in
// Bot people from another page opens the editor on that bot. Each row says how sure who they are is (as you
// last played them, or worked out from the name); each field is as played or yours, with its own Reset and a
// Reset all; several at once are kept, reset or unnamed; search, sort and show narrow the list; and a save
// can be undone from its message. Every request faked (extras.config.ts):
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/extras.config.ts bot-played
import { expect, test, type Page } from "@playwright/test";

const STYLES = ["rusher", "roamer", "lurker", "careful", "camper", "awper", "knifer", "nader", "ninja", "objective", "weirdgun"];
type Fixed = { name: string; arch: string; traits: { key: string; value: string }[]; aim: number | null; reflexes: number | null; aggression: number | null; teamwork: number | null; sex?: string; other: string[] };

function status() {
  return {
    game: "Condition Zero",
    people: {
      archetypes: [
        { name: "just_plays", weight: 60, letter: "q", style: "-", fixed: [], group: "; ---- the everyday majority" },
        { name: "lurker_sniper", weight: 8, letter: "w", style: "awper", fixed: [], group: "; ---- styles" },
      ],
      weights: [],
      conflicts: [],
      fixed: [{ name: "Ash", arch: "-", traits: [], aim: 60, reflexes: 50, aggression: null, teamwork: null, other: [] }] as Fixed[],
    },
    problems: [],
    names: ["Sable", "Kettle", "Ash"],
    regulars: [],
    newBeside: false,
    canRestore: false,
    catalog: {
      traits: [["warmth", ["cold", "neutral", "warm"]], ["skill", ["newbie", "average", "good", "pro"]], ["style", STYLES]].map(([key, values]) => ({ key, values })),
      hobbies: [],
      letters: [{ letter: "q", desc: "quiet" }, { letter: "w", desc: "awper" }],
    },
  };
}

const row = (name: string, o: Record<string, unknown> = {}) => {
  const fixed: Fixed = { name, arch: "lurker_sniper", traits: [{ key: "style", value: "lurker" }], aim: 71, reflexes: 66, aggression: 40, teamwork: 22, sex: "", other: [] };
  // (as played: the named bot they'd be from who they are, what Reset puts back)
  const asPlayed = (o.asPlayed as Fixed | undefined) ?? (o.named ? fixed : ((o.fixed as Fixed | undefined) ?? fixed));
  return { name, arch: "lurker_sniper", traits: { style: "lurker", skill: "good" }, hobbies: [], aim: 71, reflexes: 66, aggression: 40, teamwork: 22, from: "game", sure: "played", playedAt: 1_766_000_000, lastSeen: 1_766_000_000, days: 4, games: null, killedYou: 3, youKilled: 5, feeling: 12, nickname: "", lastGame: { kills: 9, deaths: 4 }, named: false, friend: null, career: [], fixed, ...o, asPlayed };
};

function played() {
  return {
    ok: true,
    game: true,
    memoryOn: true,
    lastGame: { map: "de_dust2", mode: "classic", when: 1_766_000_000 },
    room: 439,
    bots: [
      row("Sable"),
      row("Kettle", { from: "name", sure: "name", playedAt: 0, lastSeen: 1_765_000_000, lastGame: null, days: 2, career: ["Kettle (Ascension)"], fixed: { name: "Kettle", arch: "just_plays", traits: [{ key: "style", value: "careful" }], aim: 55, reflexes: 48, aggression: 30, teamwork: 41, sex: "", other: [] }, arch: "just_plays", aim: 55, traits: { style: "careful" } }),
      row("Glacier", { friend: "f1", games: 14, lastGame: null, lastSeen: 1_764_000_000 }),
      row("Ash", { named: true, from: "named", sure: "name", playedAt: 0, lastSeen: 1_763_000_000, aim: 60, fixed: { name: "Ash", arch: "-", traits: [], aim: 60, reflexes: 50, aggression: null, teamwork: null, other: [] } }),
    ],
  };
}

async function openPlayed(page: Page, posts: [string, unknown][] = [], init?: { edit: string }, undo?: string) {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  if (init) await page.addInitScript((n) => (sessionStorage.setItem("ls.people.tab", "played"), sessionStorage.setItem("ls.people.edit", n)), init.edit);
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    const post = r.request().method() === "POST";
    if (post) posts.push([path, r.request().postDataJSON()]);
    if (path === "/api/tools/people") return r.fulfill({ json: status() });
    if (path === "/api/tools/people/played") return r.fulfill({ json: played() });
    if (path === "/api/tools/people/check") return r.fulfill({ json: { problems: [], who: [] } });
    if (path === "/api/tools/people/save") return r.fulfill({ json: { ok: true, message: "Saved.", status: status() }, headers: undo ? { "x-ls-undo": undo } : {} });
    if (path === "/api/safety/undo") return r.fulfill({ json: { ok: true, message: "Put back the previous people.ini." } });
    if (path === "/api/botfriends") return r.fulfill({ json: { friends: [], max: 32, maxInvited: 8, invited: 0, last: null, notes: [], game: true } });
    return r.fulfill({ json: {} });
  });
  await page.goto("/tools-dev.html?open=people");
  if (!init) await page.getByRole("button", { name: "Played with", exact: true }).click();
  await expect(page.getByRole("heading", { name: /^Bots you've played with/ })).toBeVisible();
  return errors;
}

const FRIENDS_TAB = "Bot friends";
const rowOf = (page: Page, name: string) => page.locator(".pp-played-row", { has: page.locator(".pp-name-text", { hasText: new RegExp(`^${name}$`) }) });

test("Played with: who you've played with, newest first, with who they are and your games together", async ({ page }) => {
  const errors = await openPlayed(page);
  await expect(page.locator(".pp-played-row")).toHaveCount(4);
  const sable = rowOf(page, "Sable");
  await expect(sable).toContainText("Aim 71 (Good)");
  await expect(sable).toContainText("Days together: 4");
  await expect(sable).toContainText("Last game: 9/4");
  await expect(rowOf(page, "Glacier")).toContainText("Games together: 14");
  await expect(rowOf(page, "Glacier")).toContainText("Bot friend");
  await expect(rowOf(page, "Ash")).toContainText("Named bot");
  await expect(rowOf(page, "Kettle")).toContainText("Career");
  // search
  await page.getByRole("searchbox", { name: "Search bots you've played with" }).fill("ket");
  await expect(page.locator(".pp-played-row")).toHaveCount(1);
  expect(errors).toEqual([]);
});

test("Played with: Keep them as they are saves them as a named bot with exactly who they are now", async ({ page }) => {
  const posts: [string, unknown][] = [];
  const errors = await openPlayed(page, posts);
  const sable = rowOf(page, "Sable");
  await sable.getByRole("button", { name: "Edit Sable" }).click();
  await expect(sable).toContainText("This is Sable as your last game played them.");
  // the editor is filled in with who they are now
  await expect(sable.getByLabel("Kind of person")).toHaveValue("lurker_sniper");
  await expect(sable.getByLabel("Plays like", { exact: true })).toHaveValue("lurker");
  await expect(sable.getByRole("slider", { name: "Aim" })).toHaveValue("71");
  await expect(sable.getByRole("slider", { name: "Teamwork" })).toHaveValue("22");
  await sable.getByRole("button", { name: "Keep them as they are" }).click();
  await expect(sable).toContainText("Named bot");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/tools/people/save").length).toBe(1);
  const saved = posts.find(([p]) => p === "/api/tools/people/save")![1] as { people: { fixed: Fixed[] } };
  const s = saved.people.fixed.find((f) => f.name === "Sable")!;
  expect(s).toEqual({ name: "Sable", arch: "lurker_sniper", traits: [{ key: "style", value: "lurker" }], aim: 71, reflexes: 66, aggression: 40, teamwork: 22, sex: "", other: [] });
  // (the named bot already there stays as it was)
  expect(saved.people.fixed.find((f) => f.name === "Ash")).toMatchObject({ aim: 60, reflexes: 50 });
  expect(errors).toEqual([]);
});

test("Played with: a change makes them a named bot with that change and everything else as they are", async ({ page }) => {
  const posts: [string, unknown][] = [];
  const errors = await openPlayed(page, posts);
  const kettle = rowOf(page, "Kettle");
  await kettle.getByRole("button", { name: "Edit Kettle" }).click();
  // a Career player's name: Career keeps its own people
  await expect(kettle.getByRole("note")).toContainText("Career keeps its own people: Kettle (Ascension)");
  await kettle.getByRole("slider", { name: "Aim" }).fill("85");
  await kettle.getByLabel("Known as").selectOption("good");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/tools/people/save").length).toBe(1);
  const saved = posts.find(([p]) => p === "/api/tools/people/save")![1] as { people: { fixed: Fixed[] } };
  const k = saved.people.fixed.find((f) => f.name === "Kettle")!;
  expect(k).toMatchObject({ arch: "just_plays", aim: 85, reflexes: 48, aggression: 30, teamwork: 41 });
  expect(k.traits).toEqual(expect.arrayContaining([{ key: "style", value: "careful" }, { key: "skill", value: "good" }]));
  expect(errors).toEqual([]);
});

test("Played with: a bot friend is changed on their card, not here", async ({ page }) => {
  const errors = await openPlayed(page);
  const glacier = rowOf(page, "Glacier");
  await expect(glacier.getByRole("button", { name: "Edit Glacier" })).toHaveCount(0);
  await glacier.getByRole("button", { name: "Edit their card" }).click();
  await expect(page.locator(".people-nav [aria-current]", { hasText: FRIENDS_TAB })).toBeVisible();
  expect(errors).toEqual([]);
});

test("Edit in Bot people from another page opens Played with on that bot, its editor open", async ({ page }) => {
  const errors = await openPlayed(page, [], { edit: "Sable" });
  const sable = rowOf(page, "Sable");
  await expect(sable.getByRole("slider", { name: "Aim" })).toHaveValue("71");
  await expect(sable.getByRole("button", { name: "Edit Sable" })).toHaveAttribute("aria-expanded", "true");
  expect(errors).toEqual([]);
});

const savedFixed = (posts: [string, unknown][]) => (posts.filter(([p]) => p === "/api/tools/people/save").pop()![1] as { people: { fixed: Fixed[] } }).people.fixed;

test("Played with: each row says how sure who they are is", async ({ page }) => {
  const errors = await openPlayed(page);
  await expect(rowOf(page, "Sable").locator("[data-sure]")).toHaveText(/^As you last played them, Dec \d+, 2025$/);
  await expect(rowOf(page, "Kettle").locator("[data-sure]")).toHaveText("Worked out from their name: play a game with them to see them exactly");
  await expect(page.locator("[data-exact]")).toHaveText("2 of 4 are exactly as you last played them. The rest are worked out from their names until you play a game with them.");
  // the editor says it too
  await rowOf(page, "Sable").getByRole("button", { name: "Edit Sable" }).click();
  await expect(rowOf(page, "Sable")).toContainText("Everything as you last played them");
  await expect(rowOf(page, "Sable").locator('[data-asplayed="aim"]')).toHaveText("As played");
  await rowOf(page, "Kettle").getByRole("button", { name: "Edit Kettle" }).click();
  await expect(rowOf(page, "Kettle").locator('[data-asplayed="aim"]')).toHaveText("As worked out");
  expect(errors).toEqual([]);
});

test("Played with: a field set by you says what it was as played, and Reset puts it back, one or all", async ({ page }) => {
  const posts: [string, unknown][] = [];
  const errors = await openPlayed(page, posts);
  const sable = rowOf(page, "Sable");
  await sable.getByRole("button", { name: "Edit Sable" }).click();
  await sable.getByRole("slider", { name: "Aim" }).fill("90");
  await sable.getByLabel("Plays like", { exact: true }).selectOption("rusher");
  await expect(sable.locator('[data-asplayed="aim"]')).toContainText("Set by you. As played: 71");
  await expect(sable.locator('[data-asplayed="style"]')).toContainText("Set by you. As played: ");
  await expect(sable).toContainText("Set by you: 2");
  // one field back
  await sable.getByRole("button", { name: "Reset Aim to as played" }).click();
  await expect(sable.getByRole("slider", { name: "Aim" })).toHaveValue("71");
  await expect(sable.locator('[data-asplayed="aim"]')).toHaveText("As played");
  await expect(sable.getByLabel("Plays like", { exact: true })).toHaveValue("rusher");
  // then everything
  await sable.getByRole("slider", { name: "Teamwork" }).fill("80");
  await sable.getByRole("button", { name: "Reset all to as played" }).click();
  await expect(sable.getByLabel("Plays like", { exact: true })).toHaveValue("lurker");
  await expect(sable.getByRole("slider", { name: "Teamwork" })).toHaveValue("22");
  await expect(sable).toContainText("Everything as you last played them");
  // (still a named bot, exactly as played)
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/tools/people/save").length).toBe(1);
  expect(savedFixed(posts).find((f) => f.name === "Sable")).toEqual({ name: "Sable", arch: "lurker_sniper", traits: [{ key: "style", value: "lurker" }], aim: 71, reflexes: 66, aggression: 40, teamwork: 22, sex: "", other: [] });
  expect(errors).toEqual([]);
});

test("Played with: several at once are kept as they are, said before Save, and saved with Save now", async ({ page }) => {
  const posts: [string, unknown][] = [];
  const errors = await openPlayed(page, posts);
  // a bot friend can't be picked: their card is who they are
  await expect(rowOf(page, "Glacier").getByRole("checkbox", { name: "Pick Glacier" })).toBeDisabled();
  await rowOf(page, "Sable").getByRole("checkbox", { name: "Pick Sable" }).check();
  await rowOf(page, "Kettle").getByRole("checkbox", { name: "Pick Kettle" }).check();
  const bulk = page.getByRole("toolbar", { name: "Change several at once" });
  await expect(bulk).toContainText("Picked: 2");
  await expect(bulk.getByRole("button", { name: "Stop naming them (0)" })).toBeDisabled();
  await bulk.getByRole("button", { name: "Keep them as they are (2)" }).click();
  await expect(rowOf(page, "Sable")).toContainText("Named bot");
  await expect(rowOf(page, "Kettle")).toContainText("Named bot");
  // what Save changes, said before it
  const pending = page.locator(".pp-played-pending");
  await expect(pending).toContainText("Not saved yet:");
  await expect(pending).toContainText("Sable becomes a named bot");
  await expect(pending).toContainText("Kettle becomes a named bot");
  await expect(pending).toContainText("Save changes who they are in every game from the next map. Career keeps its own people.");
  await pending.getByRole("button", { name: "Save now" }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/tools/people/save").length).toBe(1);
  const fixed = savedFixed(posts);
  expect(fixed.find((f) => f.name === "Kettle")).toEqual({ name: "Kettle", arch: "just_plays", traits: [{ key: "style", value: "careful" }], aim: 55, reflexes: 48, aggression: 30, teamwork: 41, sex: "", other: [] });
  expect(fixed.find((f) => f.name === "Sable")).toMatchObject({ aim: 71, teamwork: 22 });
  expect(errors).toEqual([]);
});

test("Played with: a named bot picked is put back as played or stops being named", async ({ page }) => {
  const posts: [string, unknown][] = [];
  const errors = await openPlayed(page, posts);
  await rowOf(page, "Ash").getByRole("checkbox", { name: "Pick Ash" }).check();
  const bulk = page.getByRole("toolbar", { name: "Change several at once" });
  await expect(bulk.getByRole("button", { name: "Keep them as they are (0)" })).toBeDisabled();
  await bulk.getByRole("button", { name: "Stop naming them (1)" }).click();
  await expect(rowOf(page, "Ash")).not.toContainText("Named bot");
  await expect(page.locator(".pp-played-pending")).toContainText("Ash stops being a named bot");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/tools/people/save").length).toBe(1);
  expect(savedFixed(posts).some((f) => f.name === "Ash")).toBe(false);
  expect(errors).toEqual([]);
});

test("Played with: a save says Undo, and Undo puts the file back", async ({ page }) => {
  const posts: [string, unknown][] = [];
  const errors = await openPlayed(page, posts, undefined, "7-8");
  await rowOf(page, "Sable").getByRole("button", { name: "Edit Sable" }).click();
  await rowOf(page, "Sable").getByRole("button", { name: "Keep them as they are" }).click();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  const toast = page.locator(".toast", { has: page.getByRole("button", { name: "Undo" }) });
  await expect(toast).toBeVisible();
  await toast.getByRole("button", { name: "Undo" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/safety/undo")?.[1]).toEqual({ from: 7, to: 8 });
  expect(errors).toEqual([]);
});

test("Played with: search, sort and show narrow the list, with words for an empty one", async ({ page }) => {
  const errors = await openPlayed(page);
  const names = () => page.locator(".pp-played-row .pp-name-text").allTextContents();
  // newest first by default; then by aim (ties by name), by name
  expect(await names()).toEqual(["Sable", "Kettle", "Glacier", "Ash"]);
  await page.getByLabel("Sort by").selectOption("aim");
  expect(await names()).toEqual(["Glacier", "Sable", "Ash", "Kettle"]);
  await page.getByLabel("Sort by").selectOption("name");
  expect(await names()).toEqual(["Ash", "Glacier", "Kettle", "Sable"]);
  const show = page.getByLabel("Show", { exact: true });
  await show.selectOption("name");
  expect(await names()).toEqual(["Ash", "Kettle"]);
  await show.selectOption("named");
  expect(await names()).toEqual(["Ash"]);
  await show.selectOption("friends");
  expect(await names()).toEqual(["Glacier"]);
  await show.selectOption("career");
  expect(await names()).toEqual(["Kettle"]);
  await page.getByRole("searchbox", { name: "Search bots you've played with" }).fill("zzz");
  await expect(page.getByText("No bot you've played with matches.")).toBeVisible();
  expect(errors).toEqual([]);
});

test("Played with: nobody yet says how they get here", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    if (path === "/api/tools/people") return r.fulfill({ json: status() });
    if (path === "/api/tools/people/played") return r.fulfill({ json: { ...played(), bots: [] } });
    if (path === "/api/tools/people/check") return r.fulfill({ json: { problems: [], who: [] } });
    return r.fulfill({ json: {} });
  });
  await page.goto("/tools-dev.html?open=people");
  await page.getByRole("button", { name: "Played with", exact: true }).click();
  await expect(page.getByText("Play a game: the regulars you meet show up here, exactly as the game played them.")).toBeVisible();
  expect(errors).toEqual([]);
});
