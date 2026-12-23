// Bot people › Played with (people/played.rs, Played.tsx): the regulars you've played with, each edited in
// Named bots' editor from who they are now, saved as a named bot with exactly those values plus the change;
// a bot friend goes to their card, a Career player's name says Career keeps its own people, and Edit in
// Bot people from another page opens the editor on that bot. Every request faked (extras.config.ts):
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
  return { name, arch: "lurker_sniper", traits: { style: "lurker", skill: "good" }, hobbies: [], aim: 71, reflexes: 66, aggression: 40, teamwork: 22, from: "game", lastSeen: 1_766_000_000, days: 4, games: null, killedYou: 3, youKilled: 5, feeling: 12, nickname: "", lastGame: { kills: 9, deaths: 4 }, named: false, friend: null, career: [], fixed, ...o };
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
      row("Kettle", { from: "name", lastGame: null, days: 2, career: ["Kettle (Ascension)"], fixed: { name: "Kettle", arch: "just_plays", traits: [{ key: "style", value: "careful" }], aim: 55, reflexes: 48, aggression: 30, teamwork: 41, sex: "", other: [] }, arch: "just_plays", aim: 55, traits: { style: "careful" } }),
      row("Glacier", { friend: "f1", games: 14, lastGame: null }),
      row("Ash", { named: true, from: "named", aim: 60, fixed: { name: "Ash", arch: "-", traits: [], aim: 60, reflexes: 50, aggression: null, teamwork: null, other: [] } }),
    ],
  };
}

async function openPlayed(page: Page, posts: [string, unknown][] = [], init?: { edit: string }) {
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
    if (path === "/api/tools/people/save") return r.fulfill({ json: { ok: true, message: "Saved.", status: status() } });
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
  await expect(sable.getByLabel("Plays like")).toHaveValue("lurker");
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
