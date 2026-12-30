// extras-120 (2.0.0): Bot people's Named bots and the BotProfile.db import, Career's stats export,
// and what each AI feature needs (C13), with every request faked (extras.config.ts). The previews
// and specs are what the Rust side answers (fixtures written and checked by
// people.rs the_ui_preview_fixtures_are_what_the_app_answers and aispecs.rs
// the_ui_fixtures_are_what_the_app_answers). LS_SHOTS=<folder>: a picture of each screen;
// LS_REAL_PREVIEW=<file>: the preview of a real BotProfile.db (people.rs write_a_real_preview) too.
import { expect, test, type Page } from "@playwright/test";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { ai, careerNav, open, shot as picture, voice, settingsPart, botsTab } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const read = (dir: string, name: string) => JSON.parse(readFileSync(join(here, "fixtures", dir, `${name}.json`), "utf8"));
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
const GIB = 1024 ** 3;

/** a picture at the project's width, and one on a phone */
async function shots(page: Page, name: string, at?: string) {
  await picture(page, `extras-${name}`);
  const w = page.viewportSize()!;
  if (w.width !== 1440) return;
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(250);
  if (at) await page.evaluate((sel) => document.querySelector(sel)?.scrollIntoView({ block: "start" }), at);
  expect(await noSideScroll(page), `${name} on a phone`).toBe(true);
  await picture(page, `extras-${name}`);
  await page.setViewportSize(w);
}

// ---- Bot people › Named bots ----------------------------------------------------------------

const STYLES = ["rusher", "roamer", "lurker", "careful", "camper", "awper", "knifer", "nader", "ninja", "objective", "weirdgun"];
function peopleStatus() {
  return {
    game: "Condition Zero",
    people: {
      archetypes: [
        { name: "just_plays", weight: 60, letter: "q", style: "-", fixed: [{ key: "talk", value: "quiet" }], group: "; ---- the everyday majority" },
        { name: "rager_kid", weight: 12, letter: "k", style: "rusher", fixed: [{ key: "age", value: "kid" }], group: "; ---- the everyday majority" },
        { name: "lurker_sniper", weight: 8, letter: "w", style: "awper", fixed: [], group: "; ---- styles" },
      ],
      weights: [],
      conflicts: [],
      fixed: [
        { name: "Ash", arch: "-", traits: [], aim: 60, reflexes: 50, aggression: null, teamwork: null, other: [] },
        { name: "Minh", arch: "-", traits: [], aim: 62, reflexes: null, aggression: null, teamwork: null, other: [] },
      ],
    },
    problems: [],
    names: ["Alpha", "Blaze", "Crackle"],
    regulars: [],
    newBeside: false,
    canRestore: false,
    catalog: {
      traits: [["warmth", ["cold", "neutral", "warm"]], ["temper", ["chill", "normal", "tilty"]], ["talk", ["silent", "quiet", "normal", "chatty", "spammer"]], ["skill", ["newbie", "average", "good", "pro"]], ["style", STYLES]].map(([key, values]) => ({ key, values })),
      hobbies: [],
      letters: [{ letter: "q", desc: "quiet" }, { letter: "k", desc: "kid" }, { letter: "w", desc: "awper" }],
    },
  };
}

async function openPeople(page: Page, preview: object, posts: [string, unknown][] = [], status = peopleStatus()) {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    const post = r.request().method() === "POST";
    if (post) posts.push([path, r.request().postDataJSON()]);
    if (path === "/api/tools/people") return r.fulfill({ json: status });
    if (path === "/api/tools/people/botprofile/preview") return r.fulfill({ json: preview });
    if (path === "/api/tools/people/check") {
      const b = r.request().postDataJSON() as { names: string[]; people: { fixed?: { name: string }[] } };
      return r.fulfill({ json: { problems: [], who: b.names.map((n) => ({ name: n, arch: "just_plays", archIndex: 0, traits: { skill: "average", style: "careful", talk: "quiet", region: "us" }, named: !!b.people.fixed?.some((f) => f.name === n) })) } });
    }
    if (path === "/api/tools/people/save") return r.fulfill({ json: { ok: true, message: "Saved.", status } });
    return r.fulfill({ json: {} });
  });
  await page.goto("/tools-dev.html?open=people");
  await page.getByRole("button", { name: "Named bots", exact: true }).click();
  await expect(page.getByRole("heading", { name: /^Named bots/ })).toBeVisible();
  return errors;
}

test("Named bots: a shared BotProfile.db's preview says what carries over, what doesn't and what it noticed", async ({ page }) => {
  const posts: [string, unknown][] = [];
  const errors = await openPeople(page, read("people", "botprofile-shared"), posts);
  await expect(page.locator(".pp-named-list .pp-name-row")).toHaveCount(2);
  await shots(page, "named-list");
  await page.getByRole("button", { name: "Bring in a BotProfile.db…" }).click();
  const pv = page.locator(".pp-bp");
  await expect(pv.getByRole("heading", { name: "shared-BotProfile.db: 6 bots" })).toBeVisible();
  // asked with the editor's model and names, no text (the person picks the file)
  const asked = posts.find(([p]) => p.endsWith("/botprofile/preview"))![1] as { names: string[]; text?: string };
  expect(asked.names).toEqual(["Alpha", "Blaze", "Crackle"]);
  expect(asked.text).toBeUndefined();
  // new ones ticked, the rest not; a bad name can't be ticked
  const row = (name: string) => pv.locator("tbody tr", { hasText: name }).first();
  await expect(row("Cliffe").getByRole("checkbox")).toBeChecked();
  await expect(row("Cliffe")).toContainText(/pro:/i);
  await expect(row("Cliffe")).toContainText("aim 85, reflexes 75");
  await expect(row("Yogi")).toContainText(/AWPer/i);
  await pv.getByText("How their numbers carry over, and what doesn't").click();
  await expect(pv).toContainText("Skill becomes aim");
  await expect(pv).toContainText("Difficulty");
  await pv.getByText(/What we noticed in the file/).click();
  await expect(pv).toContainText("no spaces around the =");
  await expect(pv).toContainText("Global Offensive");
  await shots(page, "preview-shared", ".pp-bp");
  // bring them in: into the editor (Save then)
  await pv.getByRole("button", { name: /^Bring in \d+ bots$/ }).click();
  await expect(page.locator(".pp-named-list .pp-name-row")).toHaveCount(2 + 6);
  await page.locator(".pp-named-list .pp-name-row", { hasText: "Cliffe" }).getByRole("button", { name: "Edit" }).click();
  await expect(page.locator(".pp-named-form")).toBeVisible();
  await shots(page, "named-edit", ".pp-named-form");
  await page.getByRole("button", { name: "Regulars' names", exact: true }).click();
  await expect(page.locator(".pp-names .pp-name-row", { hasText: "Cliffe" })).toBeVisible();
  await expect(page.locator(".pp-names .pp-name-row", { hasText: "Cliffe" }).locator(".pp-named-tag")).toBeVisible();
  await shots(page, "names-tagged");
  expect(errors).toEqual([]);
});

test("Named bots: an existing named bot is only replaced when ticked; a friend's name never", async ({ page }) => {
  const own = read("people", "botprofile-own");
  const errors = await openPeople(page, own);
  await page.getByRole("button", { name: "Bring in a BotProfile.db…" }).click();
  const pv = page.locator(".pp-bp");
  await expect(pv.getByRole("heading", { name: new RegExp(`BotProfile.db: ${own.bots.length} bots`) })).toBeVisible();
  const ash = pv.locator("tbody tr", { hasText: /^Ash/ }).first();
  await expect(ash.getByRole("checkbox")).not.toBeChecked();
  await expect(ash).toContainText("Yours now: aim 60");
  const bolt = pv.locator("tbody tr", { hasText: /^Bolt/ }).first();
  await expect(bolt.getByRole("checkbox")).toBeDisabled();
  await expect(bolt).toContainText("A bot friend's name");
  await ash.getByRole("checkbox").check();
  await expect(pv.getByRole("button", { name: /^Bring in \d+, replace 1$/ })).toBeVisible();
  // only these names asks first
  await pv.getByRole("radio", { name: /Use only these names/ }).check();
  await shots(page, "preview-own", ".pp-bp");
  await pv.getByRole("button", { name: /^Bring in \d+, replace 1$/ }).click();
  await expect(page.getByText(/Use only these names for the regulars\?/)).toBeVisible();
  expect(errors).toEqual([]);
});

test("Named bots: the stock Condition Zero file (when its preview is on this computer)", async ({ page }) => {
  const file = process.env.LS_REAL_PREVIEW;
  test.skip(!file || !existsSync(file), "LS_REAL_PREVIEW not set");
  const errors = await openPeople(page, JSON.parse(readFileSync(file!, "utf8")));
  await page.getByRole("button", { name: "Bring in a BotProfile.db…" }).click();
  await expect(page.locator(".pp-bp tbody tr").first()).toBeVisible();
  await shots(page, "preview-stock-cz", ".pp-bp");
  expect(errors).toEqual([]);
});

// ---- Career stats export --------------------------------------------------------------------

const careerFixture = () => read("career", "more-full");
function careerFake(posts: [string, unknown][]) {
  const view = careerFixture();
  return (path: string, post: boolean, body: unknown) => {
    if (path === "/api/career") return { careers: [{ id: view.career.id, name: "Ascension", clan: view.career.clan.name, tag: view.career.clan.tag, season: view.career.season, year: view.career.year, week: view.career.week, wins: 3, losses: 1, played: 1, consequences: "standard" }] };
    if (path.endsWith("/stats/export")) {
      posts.push([path, body]);
      return (body as { format: string }).format === "csv" ? { ok: true, folder: "Ascension - Career stats", path: "C:\\Users\\you\\Documents\\Ascension - Career stats" } : { ok: true, file: "Ascension - Career stats.json", path: "C:\\x.json" };
    }
    if (path.startsWith("/api/career/")) return view;
    return undefined;
  };
}

test("Career: stats save for a spreadsheet from the League page (the Team page has none: Career IA, the stats file is League's)", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
  const posts: [string, unknown][] = [];
  const { errors } = await open(page, { section: "career", handle: careerFake(posts) });
  await careerNav(page, "League").click();
  const box = page.getByRole("region", { name: "Your stats" });
  await box.scrollIntoViewIfNeeded();
  await expect(box).toContainText(/\d+ matches so far/);
  await expect(box.getByRole("button", { name: "Save for a spreadsheet (CSV)…" })).toBeVisible();
  await box.getByRole("button", { name: "Save for a spreadsheet (CSV)…" }).click();
  await expect(page.getByText('Saved in the folder "Ascension - Career stats"')).toBeVisible();
  expect(posts.at(-1)![1]).toEqual({ format: "csv" });
  await box.getByRole("button", { name: "Save as JSON…" }).click();
  await expect(page.getByText("Saved as Ascension - Career stats.json.")).toBeVisible();
  // the (i) says what's in them
  await box.locator("button.info, [aria-label*='More about'], .info-btn").first().click().catch(() => undefined);
  await page.waitForTimeout(200);
  await page.evaluate(() => document.querySelector(".career-stats-export")?.scrollIntoView({ block: "center" }));
  await shots(page, "career-league-stats", ".career-stats-export");
  await careerNav(page, "Team").click();
  await expect(page.getByRole("region", { name: "Your stats" })).toHaveCount(0);
  expect(errors).toEqual([]);
});

// ---- what each AI feature needs --------------------------------------------------------------

function features(m: "pc" | "laptop") {
  const pc = m === "pc";
  return {
    machine: { cores: pc ? 32 : 8, ram: (pc ? 64 : 16) * GIB, gpu: pc ? { name: "NVIDIA GeForce RTX 2080 Ti", vram: 11 * GIB, apple: false } : { name: "Intel(R) Iris(R) Xe Graphics", vram: 128 * 1024 ** 2, apple: false } },
    auto_on: true,
    space: { models: { free: 400e9, place: "C:" }, game: null },
    ai: { enabled: false, supported: true, model: "loner-chatty-light-11", download: null, choice: { current: pc ? "full" : "light", tiers: [
      { tier: "light", model: "loner-chatty-light-11", name: "Loner-Strike Conversation Light", size: 547e6, downloaded: false, recommended: !pc, slow: false },
      { tier: "full", model: "loner-chatty-full-12b", name: "Loner-Strike Conversation Full", size: 1.323e9, downloaded: false, recommended: pc, slow: !pc },
    ] } },
    orders: { shown: true, current: "small", sizes: [{ size: "small", bytes: 397e6, downloaded: true, recommended: true, slow: false }], downloaded: true, local: false, size: 397e6, percent: null },
    speech: { supported: true, installed: false, installing: false, progress: 0, error: null, on: false, choice: { size: pc ? "small" : "base", sizes: [{ size: "base", bytes: 148e6, downloaded: false, recommended: !pc, slow: false }, { size: "small", bytes: 190e6, downloaded: false, recommended: pc, slow: !pc }] } },
    voices: { on: true, built: true, pack: { here: true, offered: true, voices: 245, bytes: 53e6, percent: null, error: null }, live: { on: false, downloaded: false, local: false, bytes: 2.334e9, percent: null, error: null, device: "auto", runsOn: null, state: "off", reason: null, ms: null, page: "", fit: pc ? "rec" : "slow", fit_why: pc ? "measured" : "small-card" } },
    wanted: [],
    downloads: { items: [], percent: null, all_paused: false, wanted: [] },
    specs: read("specs", m),
  };
}
const SETTINGS_PAGE = { "/api/backup/auto": { on: true, dir: "", servers: [] }, "/api/app/prefs": { game_folders: [], auto_update: true, auto_backups: true }, "/api/app/storage": { downloads: 312e6, pictures: 20e6, folder: "/fake" } };

for (const m of ["pc", "laptop"] as const) {
  test(`Downloads & features: what each feature needs and what this ${m} gets`, async ({ page }) => {
    const { errors } = await open(page, { section: "settings", answers: { "/api/features": features(m), ...SETTINGS_PAGE } });
    await settingsPart(page, "downloads");
    const sec = page.locator("#settings-downloads");
    await sec.scrollIntoViewIfNeeded();
    const ai = sec.locator(".dl-row", { hasText: "AI Conversation" }).first().locator(".ai-specs");
    await expect(ai).toContainText("What it needs:");
    // (the PC's card takes AI Conversation: aispecs.rs ai_card)
    if (m === "pc") await expect(ai).toContainText("Runs well on this computer: it runs on the graphics card (NVIDIA GeForce RTX 2080 Ti (11 GB)).");
    else await expect(ai).toContainText("Runs well on this computer: 8 threads and 16 GB of memory.");
    const live = sec.locator(".dl-row", { hasText: "Live lines" }).locator(".ai-specs");
    await expect(live).toContainText(m === "pc" ? "Runs well on this computer: a line made here came in time." : /Slow on this computer: Intel\(R\) Iris\(R\) Xe Graphics \(128.MB\) has too little memory/);
    await live.getByText("Minimum, recommended and slower computers").click();
    await expect(live).toContainText("On the processor a line takes about 5 s");
    await expect(live).toContainText("RTX 2080 Ti (Vulkan): 0.5 s a line");
    // the voice pack's disk is the pinned pack's own size (specs' disk), not a number in the text: pack 2g's 250 MB (2f: 195)
    const pack = sec.locator('.ai-specs[aria-label$="Bot voices (the voice pack)"]');
    await pack.getByText("Minimum, recommended and slower computers").click();
    await expect(pack).toContainText("Any computer; 250 MB of disk.");
    await sec.locator(".dl-row", { hasText: "AI Conversation" }).first().getByText("Minimum, recommended and slower computers").click();
    await page.evaluate(() => document.querySelector("#settings-downloads")?.scrollIntoView());
    await shots(page, `downloads-${m}`, "#settings-downloads");
    expect(errors).toEqual([]);
  });
}

test("Bots › AI & voice: each feature says what it needs where it's turned on", async ({ page }) => {
  const orders = { shown: true, downloaded: true, local: false, size: 397e6, current: "small", sizes: [], percent: null, place: "ai", runsOn: "gpu: NVIDIA GeForce RTX 2080 Ti", ask: false };
  const { errors } = await open(page, { voice: voice(true), ai: ai(true), answers: { "/api/features": features("laptop"), "/api/orders": orders } });
  await botsTab(page, "AI & voice").click();
  const conv = page.getByRole("region", { name: "AI Conversation", exact: true });
  await expect(conv.locator(".ai-specs").first()).toContainText("What it needs:");
  const talk = page.getByRole("region", { name: "Talk to the bots", exact: true });
  await expect(talk.locator(".ai-specs").first()).toContainText("AVX2");
  await shots(page, "bots-ai");
  expect(errors).toEqual([]);
});

test("Setup's chooser: each AI feature says what it needs and what this computer gets", async ({ page }) => {
  const scan = { installs: [{ hl: "/fake/hl", kind: "steam", games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: false, components: [], foreign: false }] }], catalog: [], native_mac: false };
  const { errors } = await open(page, { section: "play", noCore: true, answers: { "/api/setup/scan": scan, "/api/setup/running": { running: false }, "/api/setup/job": { state: "idle", steps: [], progress: 0 }, "/api/features": features("laptop"), "/api/downloads": { items: [], percent: null, all_paused: false, wanted: [] } } });
  await page.getByRole("button", { name: "Set it up" }).click();
  await expect(page.getByRole("heading", { name: "Choose what you want" })).toBeVisible();
  await expect(page.locator(".ch-card .ai-specs").first()).toContainText("What it needs:");
  await expect(page.locator(".ch-card", { hasText: "AI Conversation" }).locator(".ai-specs")).toContainText("Runs well on this computer");
  await picture(page, "extras-setup-chooser");
  await page.locator(".ch-card", { hasText: "Bot voices" }).scrollIntoViewIfNeeded();
  await picture(page, "extras-setup-chooser-voices");
  expect(errors).toEqual([]);
});
