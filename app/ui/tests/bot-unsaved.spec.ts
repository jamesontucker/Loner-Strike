// Review 4 batch 1 (U-001, U-004, U-006, U-010, U-011, U-047, U-050, U-080): Bot chat, Bot people and
// Crosshair & config keep unsaved work. In the app's own page (every request faked, Vite only), so the
// app's real query settings apply: a window that comes back after a minute doesn't read the files
// again over the edits, leaving (a crumb, the pages' own links) asks first with Save and leave, a save
// in Bot people reads the hobby words and Bot chat's copy again, and Done edits the line it opened
// even when another of your lines goes. Pictures (LS_SHOTS) at 1440 and 820.
//   npx playwright test -c tests/bots.config.ts bot-unsaved      (and -c tests/bots-webkit.config.ts)
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fx = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "botchat", `${name}.json`), "utf8"));
type Post = [string, Record<string, unknown>];

/** Opens Tools on `tool` with the bot chat and bot people answers; counts every request. */
async function openTool(page: Page, tool: string, o: { status?: object; uses?: object; playercfg?: object } = {}) {
  const posts: Post[] = [];
  const gets: string[] = [];
  // (a spec can change what's on disk: `files.chat`)
  const files = { chat: o.status ?? fx("status-en") };
  await page.addInitScript((tool) => localStorage.setItem("ls.tools.tool", tool), tool);
  await page.clock.install();
  const r = await open(page, {
    section: "tools",
    posts,
    handle: (path, post, body, query) => {
      if (!post) gets.push(path + (query.get("lang") ? `?${query.get("lang")}` : ""));
      const b = (body ?? {}) as Record<string, unknown>;
      if (path === "/api/tools/botchat") return query.get("lang") === "de" ? fx("status-de") : files.chat;
      if (path === "/api/tools/botchat/check") return { problems: [] };
      if (path === "/api/tools/botchat/save") return { ok: true, message: "Saved. Used from the next game.", status: { ...files.chat, mine: b.mine } };
      if (path === "/api/tools/people") return fx("people-status");
      if (path === "/api/tools/people/hobby-words") return fx(query.get("lang") === "de" ? "hobby-words-de" : "hobby-words-en");
      if (path === "/api/tools/people/hobby-uses") return o.uses ?? fx("hobby-uses-wow");
      if (path === "/api/tools/people/check") return { problems: [], who: [] };
      if (path === "/api/tools/people/save") return { ok: true, message: "Saved. Used from the next game.", status: fx("people-status") };
      if (path === "/api/tools/playercfg") return o.playercfg ?? { games: [], running: false };
      if (path === "/api/tools/spray") return { games: [], picked: null };
      if (path === "/api/tools/spray/designs") return { designs: [] };
      return undefined;
    },
  });
  return { ...r, posts, gets, files };
}

/** Something else saves (another page, a tool through MCP): the app's own query client reads `key`
 *  again, the way an invalidation from elsewhere does. */
async function readAgain(page: Page, key: string[]) {
  await page.evaluate((key) => {
    type Fiber = { memoizedProps?: { client?: { invalidateQueries: (o: object) => Promise<void> } }; child: Fiber | null; sibling: Fiber | null };
    const root = document.getElementById("root") as unknown as Record<string, { stateNode?: unknown; current?: Fiber }>;
    const k = Object.keys(root).find((x) => x.startsWith("__reactContainer$"))!;
    const seen: Fiber[] = [root[k] as unknown as Fiber];
    while (seen.length) {
      const f = seen.pop()!;
      const c = f.memoizedProps?.client;
      if (c && typeof c.invalidateQueries === "function") return void c.invalidateQueries({ queryKey: key });
      if (f.sibling) seen.push(f.sibling);
      if (f.child) seen.push(f.child);
    }
    throw new Error("no query client");
  }, key);
  await page.waitForTimeout(600);
}

/** The window goes to the back and comes to the front again a minute later. */
async function awayAMinute(page: Page) {
  await page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", { value: "hidden", configurable: true });
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await page.clock.fastForward("01:05");
  await page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", { value: "visible", configurable: true });
    document.dispatchEvent(new Event("visibilitychange"));
    window.dispatchEvent(new Event("focus"));
  });
  await page.waitForTimeout(600);
}

/** Bot people on one of its parts */
async function peoplePart(page: Page, name: string) {
  // (its list down the left; a narrow window has it as a select)
  const list = page.getByRole("navigation", { name: "Part" });
  const pick = page.locator(".people-nav .settings-nav-select select");
  await expect(list.or(pick).first()).toBeVisible({ timeout: 20_000 });
  if (await list.isVisible()) await list.getByRole("button", { name, exact: true }).click();
  else await pick.selectOption({ label: name });
}

const leaveAsked = (page: Page) => page.getByRole("alertdialog").filter({ hasText: "Leave without saving" });
const unsaved = (page: Page) => expect(page.getByText("Unsaved changes", { exact: true })).toBeVisible();

async function openChatSection(page: Page, name: RegExp) {
  await expect(page.getByRole("listbox", { name: "Sections" })).toBeVisible({ timeout: 20_000 });
  await page.getByRole("listbox", { name: "Sections" }).getByRole("option", { name }).click();
}

test("Bot chat: a line half written and one turned off are still there after a minute away", async ({ page }) => {
  const { errors, gets } = await openTool(page, "botchat");
  await openChatSection(page, /Joining the server/);
  await page.locator(".bc-line:not(.mine)").first().getByRole("button", { name: "Turn off" }).click();
  await page.getByRole("button", { name: "Add a line" }).click();
  await page.getByLabel("What the bot types").fill("brb grabbing a drink");
  await unsaved(page);
  const reads = gets.filter((g) => g.startsWith("/api/tools/botchat")).length;
  await awayAMinute(page);
  expect(gets.filter((g) => g.startsWith("/api/tools/botchat")).length, "the file isn't read again").toBe(reads);
  await expect(page.getByLabel("What the bot types")).toHaveValue("brb grabbing a drink");
  await expect(page.locator(".bc-line:not(.mine)").first().getByRole("button", { name: "Turn on" })).toBeVisible();
  await unsaved(page);
  expect(errors).toEqual([]);
});

test("Bot chat: lines saved elsewhere while you edit wait behind a note: keep yours, or load theirs", async ({ page }) => {
  const { errors, posts, files } = await openTool(page, "botchat");
  await openChatSection(page, /Joining the server/);
  await page.locator(".bc-line:not(.mine)").first().getByRole("button", { name: "Turn off" }).click();
  await unsaved(page);
  // the file changes on disk (another page saved a line)
  const theirs = fx("status-en");
  theirs.mine.lines.push({ section: "greet", cond: "*", text: "sup nerds" });
  files.chat = theirs;
  await readAgain(page, ["tools", "botchat"]);
  const note = page.locator(".banner").filter({ hasText: "changed since this page loaded them" });
  await expect(note).toBeVisible();
  await expect(page.locator(".bc-line:not(.mine)").first().getByRole("button", { name: "Turn on" })).toBeVisible();
  await expect(page.locator(".bc-line.mine")).toHaveCount(1);
  await shot(page, "r4b1-botchat-ondisk");
  // Keep my edits: still unsaved, and Save writes them
  await note.getByRole("button", { name: "Keep my edits" }).click();
  await expect(note).toHaveCount(0);
  await unsaved(page);
  // again, then Load the new lines: their line shows and the turned-off one is back on
  files.chat = { ...theirs, mine: { ...theirs.mine, lines: [...theirs.mine.lines, { section: "greet", cond: "*", text: "evening lads" }] } };
  await readAgain(page, ["tools", "botchat"]);
  await expect(note).toBeVisible();
  await note.getByRole("button", { name: "Load the new lines" }).click();
  await expect(note).toHaveCount(0);
  await expect(page.locator(".bc-line.mine")).toHaveCount(3);
  await expect(page.getByText("No unsaved changes", { exact: true })).toBeVisible();
  expect(posts.filter(([p]) => p === "/api/tools/botchat/save")).toHaveLength(0);
  expect(errors).toEqual([]);
});

test("Bot chat: leaving with unsaved lines asks first, from the sidebar and from the Bot people link; Save and leave saves", async ({ page }) => {
  const { errors, posts } = await openTool(page, "botchat");
  await openChatSection(page, /Joining the server/);
  await page.locator(".bc-line:not(.mine)").first().getByRole("button", { name: "Turn off" }).click();
  await unsaved(page);
  // another page in the sidebar (Bot chat is in Play, beside Bots, since ux-a-120): Cancel stays, the edit with it
  await page.getByRole("navigation", { name: "Sections" }).getByRole("button", { name: "Rules", exact: true }).click();
  await expect(leaveAsked(page)).toBeVisible();
  await shot(page, "r4b1-botchat-leave-asks");
  await leaveAsked(page).getByRole("button", { name: "Cancel" }).click();
  await expect(leaveAsked(page)).toHaveCount(0);
  await unsaved(page);
  // the page's own link to Bot people asks too; Save and leave saves, then goes
  await page.getByRole("button", { name: /^Who the bots are/ }).click();
  await expect(leaveAsked(page)).toBeVisible();
  await leaveAsked(page).getByRole("button", { name: "Save and leave" }).click();
  await expect(page.getByRole("button", { name: "Hobbies", exact: true })).toBeVisible({ timeout: 10_000 });
  const saved = posts.filter(([p]) => p === "/api/tools/botchat/save");
  expect(saved.length, "saved once").toBe(1);
  expect((saved[0][1].mine as { off: { section: string }[] }).off.filter((o) => o.section === "greet").length).toBe(2);
  expect(errors).toEqual([]);
});

test("Bot chat: while one of your lines is being edited the others wait, and Done changes that line", async ({ page }) => {
  const en = fx("status-en");
  en.mine.lines.push({ section: "greet", cond: "*", text: "evening all" }, { section: "greet", cond: "*", text: "who's up for a 1v1" });
  const { errors, posts } = await openTool(page, "botchat", { status: en });
  await openChatSection(page, /Joining the server/);
  const mine = page.locator(".bc-line.mine");
  await expect(mine).toHaveCount(3);
  await mine.filter({ hasText: "who's up for a 1v1" }).getByRole("button", { name: "Edit" }).click();
  await expect(mine).toHaveCount(2);
  for (const b of ["Edit", "Remove"]) for (const l of await mine.all()) await expect(l.getByRole("button", { name: b })).toBeDisabled();
  await page.getByLabel("What the bot types").fill("who's up for a 1v1 on aim map");
  await page.getByRole("button", { name: "Done" }).click();
  await expect(mine).toHaveCount(3);
  // now another of them can go; the edited one stays as edited
  await mine.filter({ hasText: "evening all" }).getByRole("button", { name: "Remove" }).click();
  await expect(mine).toHaveCount(2);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("Saved. Used from the next game.").first()).toBeVisible();
  const lines = (posts.filter(([p]) => p === "/api/tools/botchat/save").at(-1)![1].mine as { lines: { section: string; text: string }[] }).lines;
  expect(lines.map((l) => l.text)).toEqual(["yo, anyone up for {hobby} later", "{nice|sick} one, {hobby} power", "who's up for a 1v1 on aim map"]);
  expect(errors).toEqual([]);
});

test("Bot chat: a long section says how many it shows and offers them all", async ({ page }) => {
  const { errors } = await openTool(page, "botchat");
  await openChatSection(page, /Freeze time, now and then/);
  // (the section's lines as the app answers them: the fixture, which the app's tests write; 586 in 2.0.0, 615 in 2.0.1)
  const n = (fx("status-en").sections as { name: string; lines: unknown[] }[]).find((s) => s.name === "idle")!.lines.length;
  expect(n).toBeGreaterThan(150);
  await expect(page.getByText(`Showing 150 of ${n} lines.`)).toBeVisible();
  await page.getByRole("button", { name: `Show all ${n} lines` }).click();
  await expect(page.locator(".bc-line:not(.mine)")).toHaveCount(n);
  expect(errors).toEqual([]);
});

test("Bot chat at 820 px: the section list scrolls away instead of covering the line editor", async ({ page }) => {
  await page.setViewportSize({ width: 820, height: 600 });
  const { errors } = await openTool(page, "botchat");
  await openChatSection(page, /Joining the server/);
  await page.getByRole("button", { name: "Add a line" }).click();
  const text = page.getByLabel("What the bot types");
  await text.scrollIntoViewIfNeeded();
  await text.fill("gl hf");
  await page.screenshot({ path: process.env.LS_SHOTS ? `${process.env.LS_SHOTS}/r4b1-botchat-editor-820x600.png` : undefined });
  expect(await page.locator(".bc-list").evaluate((e) => getComputedStyle(e).position)).toBe("static");
  const list = (await page.locator(".bc-list").boundingBox())!;
  const field = (await text.boundingBox())!;
  expect(list.y + list.height, `the list (${Math.round(list.y)}+${Math.round(list.height)}) isn't over the field (${Math.round(field.y)})`).toBeLessThanOrEqual(field.y + 1);
  expect(errors).toEqual([]);
});

test("Hobbies: an added hobby stays after a minute away, the Bot chat link asks first, and Save and leave saves it", async ({ page }) => {
  const { errors, posts, gets } = await openTool(page, "people");
  await peoplePart(page, "Hobbies");
  const box = page.getByLabel(/^Add a hobby \(.*like skateboarding\)$/);
  await expect(box).toBeVisible({ timeout: 20_000 });
  await box.fill("knitting");
  await page.locator(".pp-hobbies .pp-add").getByRole("button", { name: "Add", exact: true }).click();
  await expect(page.locator(".pp-hob-row").filter({ hasText: "knitting" })).toHaveCount(1);
  await unsaved(page);
  const reads = gets.filter((g) => g.startsWith("/api/tools/people")).length;
  await awayAMinute(page);
  expect(gets.filter((g) => g.startsWith("/api/tools/people")).length, "people.ini and the words aren't read again").toBe(reads);
  await expect(page.locator(".pp-hob-row").filter({ hasText: "knitting" })).toHaveCount(1);
  await unsaved(page);
  await shot(page, "r4b1-hobbies-added");
  // the link to Bot chat: Cancel keeps the hobby; Save and leave saves it and reads the words again
  const link = page.getByRole("button", { name: "What bots say about them: Bot chat" });
  await link.click();
  await expect(leaveAsked(page)).toBeVisible();
  await leaveAsked(page).getByRole("button", { name: "Cancel" }).click();
  await expect(page.locator(".pp-hob-row").filter({ hasText: "knitting" })).toHaveCount(1);
  const wordsBefore = gets.filter((g) => g.startsWith("/api/tools/people/hobby-words")).length;
  await link.click();
  await leaveAsked(page).getByRole("button", { name: "Save and leave" }).click();
  await expect(page.getByRole("listbox", { name: "Sections" })).toBeVisible({ timeout: 10_000 });
  const saved = posts.filter(([p]) => p === "/api/tools/people/save");
  expect(saved.length).toBe(1);
  expect(((saved[0][1].people as { hobbies: { id: string }[] }).hobbies.map((h) => h.id))).toContain("knitting");
  expect(gets.filter((g) => g.startsWith("/api/tools/people/hobby-words")).length, "the hobby words are read again after the save").toBeGreaterThan(wordsBefore);
  expect(errors).toEqual([]);
});

test("Hobbies: taking one out names your lines' sections in plain words", async ({ page }) => {
  const uses = { ...fx("hobby-uses-wow"), chat: { mine: [{ lang: "en", section: "greet", text: "anyone grinding wow tonight" }], shipped: { en: 10 }, words: [] } };
  const { errors } = await openTool(page, "people", { uses });
  await peoplePart(page, "Hobbies");
  const row = page.locator(".pp-hob-row").filter({ hasText: /World of Warcraft|wow/i }).first();
  await expect(row).toBeVisible({ timeout: 20_000 });
  await row.getByRole("button", { name: "Remove" }).first().click();
  await expect(page.locator(".pp-hob-mine")).toContainText("(English, Joining the server)");
  await expect(page.locator(".pp-hob-mine")).not.toContainText("[greet]");
  await shot(page, "r4b1-hobbies-remove");
  expect(errors).toEqual([]);
});

for (const width of [820, 1440]) {
  test(`Never together at ${width} px: each Remove sits on its own ruled row`, async ({ page }) => {
    await page.setViewportSize({ width, height: width === 820 ? 600 : 900 });
    const { errors } = await openTool(page, "people");
    await peoplePart(page, "Never together");
    const rows = page.locator(".pp-never-row");
    await expect(rows.first()).toBeVisible();
    // each row's Remove is inside the row's own box, level with the row (not wrapped under the next pair)
    for (const r of (await rows.all()).slice(0, 4)) {
      const box = (await r.boundingBox())!;
      const btn = (await r.getByRole("button", { name: "Remove" }).boundingBox())!;
      expect(btn.y >= box.y && btn.y + btn.height <= box.y + box.height + 1).toBe(true);
      expect(await r.evaluate((e) => getComputedStyle(e).borderBottomStyle)).toBe("solid");
    }
    await page.screenshot({ path: process.env.LS_SHOTS ? `${process.env.LS_SHOTS}/r4b1-never-${width}.png` : undefined, fullPage: true });
    expect(errors).toEqual([]);
  });
}

test("Crosshair & config: a new crosshair color stays when the window comes back, and leaving asks first", async ({ page }) => {
  const current = { crosshair: "1", cl_crosshair_color: "50 250 50", cl_crosshair_size: "auto", cl_crosshair_translucent: "1", cl_dynamiccrosshair: "1", cl_observercrosshair: "1", sensitivity: "2.5", zoom_sensitivity_ratio: "1.2", m_rawinput: "1", m_filter: "0", volume: "0.6", voice_enable: "1", voice_scale: "1" };
  const cs = { game: "cstrike", label: "Counter-Strike 1.6", exists: true, current, binds: {}, ours: { settings: {}, binds: [] }, hasBlock: false, ownLines: 0, overridden: [], canRestore: false };
  const { errors, gets } = await openTool(page, "playercfg", { playercfg: { games: [cs], running: false } });
  await page.getByRole("button", { name: "Red", exact: true }).click({ timeout: 20_000 });
  await unsaved(page);
  await awayAMinute(page);
  expect(gets.filter((g) => g === "/api/tools/playercfg").length, "read again when the window came back").toBeGreaterThan(1);
  await expect(page.getByRole("button", { name: "Red", exact: true })).toHaveAttribute("aria-pressed", "true");
  await unsaved(page);
  await page.getByRole("navigation", { name: "Sections" }).getByRole("button", { name: "Maps", exact: true }).click();
  await expect(leaveAsked(page)).toBeVisible();
  await expect(leaveAsked(page).getByRole("button", { name: "Save and leave" })).toBeVisible();
  await leaveAsked(page).getByRole("button", { name: "Cancel" }).click();
  await expect(page.getByRole("button", { name: "Red", exact: true })).toHaveAttribute("aria-pressed", "true");
  expect(errors).toEqual([]);
});

test("Crosshair & config with no game found: says where to get it, with Look again and Choose the game folder", async ({ page }) => {
  const { errors, gets } = await openTool(page, "playercfg");
  await expect(page.getByTestId("no-game-help")).toBeVisible({ timeout: 20_000 });
  await expect(page.getByRole("link", { name: "Counter-Strike 1.6" })).toBeVisible();
  const reads = gets.filter((g) => g === "/api/tools/playercfg").length;
  await page.getByRole("button", { name: "Look again" }).click();
  await expect.poll(() => gets.filter((g) => g === "/api/tools/playercfg").length, { message: "Look again reads it again" }).toBeGreaterThan(reads);
  await expect(page.getByRole("button", { name: "Choose the game folder" })).toBeVisible();
  await shot(page, "r4b1-playercfg-nogame");
  expect(errors).toEqual([]);
});

test("Spray maker with no game found: the same help, not a dead end", async ({ page }) => {
  const { errors } = await openTool(page, "spray");
  await expect(page.getByTestId("no-game-help")).toBeVisible({ timeout: 20_000 });
  await expect(page.getByRole("button", { name: "Look again" })).toBeVisible();
  expect(errors).toEqual([]);
});
