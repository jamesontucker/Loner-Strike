// botpeople2-120 (2.0.0): Bot chat (browse the lines bots say by section, search, turn Loner-Strike's off,
// add your own with conditions from pickers, preview who'd say it) and Bot people › Hobbies (add,
// rename and take out hobbies, what bots call them per language, what taking one out does). Every
// request is faked with what the app answers (fixtures/botchat, botchat.rs
// the_ui_fixtures_are_what_the_app_answers); the posts are checked. LS_SHOTS=<folder>: pictures at the
// project's width and on a phone.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fx = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "botchat", `${name}.json`), "utf8"));
const noSideScroll = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);
/** what sticks out on the right, when something does (for the message) */
const sticksOut = (page: Page) =>
  page.evaluate(() =>
    [...document.querySelectorAll("body *")]
      .filter((e) => e.getBoundingClientRect().right > window.innerWidth + 1 && e.getBoundingClientRect().width > 0)
      .slice(-6)
      .map((e) => `${e.tagName.toLowerCase()}.${[...e.classList].join(".")} ${Math.round(e.getBoundingClientRect().right)}`)
      .join(", "),
  );

async function shots(page: Page, name: string, at?: string) {
  await picture(page, `botchat-${name}`);
  const w = page.viewportSize()!;
  expect(await noSideScroll(page), `${name}: no sideways scroll (${await sticksOut(page)})`).toBe(true);
  if (w.width !== 1440) return;
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(250);
  if (at) await page.evaluate((sel) => document.querySelector(sel)?.scrollIntoView({ block: "start" }), at);
  expect(await noSideScroll(page), `${name} on a phone (${await sticksOut(page)})`).toBe(true);
  await picture(page, `botchat-${name}`);
  await page.setViewportSize(w);
}

type Post = [string, Record<string, unknown>];

async function openChat(page: Page, posts: Post[]) {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const en = fx("status-en");
  const de = fx("status-de");
  const line = fx("check-line");
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const url = new URL(r.request().url());
    const post = r.request().method() === "POST";
    const body = post ? (r.request().postDataJSON() as Record<string, unknown>) : {};
    if (post) posts.push([url.pathname, body]);
    if (url.pathname === "/api/tools/botchat") return r.fulfill({ json: url.searchParams.get("lang") === "de" ? de : en });
    if (url.pathname === "/api/tools/botchat/check") {
      // (the line the fixture checked gets its preview; anything else no problems)
      const l = body.line as { cond: string; text: string } | undefined;
      if (l && l.cond === "hobby=skate phase=dead" && l.text === "brb, {hobby} {time|break}") return r.fulfill({ json: line });
      return r.fulfill({ json: { problems: [] } });
    }
    if (url.pathname === "/api/tools/botchat/save") return r.fulfill({ json: { ok: true, message: "Saved. Used from the next game.", status: { ...en, mine: body.mine } } });
    return r.fulfill({ json: {} });
  });
  await page.goto("/tools-dev.html?open=botchat");
  await expect(page.getByRole("listbox", { name: "Sections" })).toBeVisible();
  return errors;
}

test("Bot chat: browse by section, search, your own lines in plain words, Loner-Strike's turned off", async ({ page }) => {
  const posts: Post[] = [];
  const errors = await openChat(page, posts);
  await expect(page.getByText("Pick a section")).toBeVisible();
  await shots(page, "start");
  // a search finds the section with your line in it
  await page.getByRole("searchbox", { name: "Search the bot chat lines" }).fill("anyone up for");
  const list = page.getByRole("listbox", { name: "Sections" });
  await expect(list.getByRole("option")).toHaveCount(1);
  await list.getByRole("option", { name: /Joining the server/ }).click();
  await expect(page.getByRole("heading", { name: "Joining the server" })).toBeVisible();
  // where it is in the files: only under Advanced
  await expect(page.getByText("In the files: [greet]")).toBeHidden();
  await page.getByText("Advanced: where it is in the files").click();
  await expect(page.getByText("In the files: [greet]")).toBeVisible();
  const mine = page.locator(".bc-line.mine");
  await expect(mine).toHaveCount(1);
  await expect(mine).toContainText("yo, anyone up for {hobby} later");
  await expect(mine).toContainText("is into skateboarding");
  // the shipped "hey" is off (in the file's [_off]); the search shows the lines that match
  await page.getByRole("searchbox", { name: "Search the bot chat lines" }).fill("");
  await list.getByRole("option", { name: /Joining the server/ }).click();
  // (Loner-Strike has "hey" for anyone and for some kinds: the anyone one)
  const shipped = (text: string) => page.locator(".bc-line:not(.mine)").filter({ has: page.locator(".bc-line-text", { hasText: new RegExp(`^${text}$`) }) }).filter({ has: page.locator(".bc-line-when", { hasText: /^anyone/ }) });
  const hey = shipped("hey");
  await expect(hey).toHaveClass(/off/);
  await expect(hey.getByRole("button", { name: "Turn on" })).toBeVisible();
  await shots(page, "section", ".bc-detail");
  // turn "hi" off, and save: posted with the language and the whole file's model
  const hi = shipped("hi");
  await hi.getByRole("button", { name: "Turn off" }).click();
  await expect(hi).toHaveClass(/off/);
  await expect(page.getByText("Unsaved changes", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("Saved. Used from the next game.")).toBeVisible();
  const saved = posts.filter(([p]) => p === "/api/tools/botchat/save").at(-1)![1] as { lang: string; mine: { off: { section: string; line: string }[]; lines: unknown[]; words: unknown[] } };
  expect(saved.lang).toBe("en");
  expect(saved.mine.off).toEqual([{ section: "greet", line: "*|hey" }, { section: "greet", line: "*|hi" }]);
  expect(saved.mine.lines).toHaveLength(2);
  expect(saved.mine.words).toEqual([{ hobby: "skate", word: "skateboarding" }]);
  // the filter: only sections with your lines
  await page.getByRole("button", { name: "With yours", exact: true }).click();
  await expect(list.getByRole("option")).toHaveCount(2);
  expect(errors).toEqual([]);
});

test("Bot chat: a new line built from pickers, previewed with who'd say it, then saved", async ({ page }) => {
  const posts: Post[] = [];
  const errors = await openChat(page, posts);
  const check = fx("check-line");
  await page.getByRole("listbox", { name: "Sections" }).getByRole("option", { name: /Joining the server/ }).click();
  await page.getByRole("button", { name: "Add a line" }).click();
  const ed = page.getByRole("group", { name: "A new line in Joining the server" });
  await expect(ed).toBeVisible();
  await ed.getByRole("textbox", { name: "What the bot types" }).fill("brb,");
  await ed.getByRole("combobox", { name: "Put in a placeholder" }).selectOption("{hobby}");
  await ed.getByRole("textbox", { name: "What the bot types" }).press("End");
  await ed.getByRole("textbox", { name: "What the bot types" }).type(" {time|break}");
  await expect(ed.getByRole("textbox", { name: "What the bot types" })).toHaveValue("brb, {hobby} {time|break}");
  // conditions from pickers, each said in plain words
  await expect(ed.locator(".bc-conds")).toContainText("Anyone, any time");
  const add = ed.locator(".bc-addcond");
  await add.getByRole("combobox", { name: "Add a condition" }).selectOption("hobby");
  await add.getByRole("combobox", { name: "Value" }).selectOption("skate");
  await expect(add).toContainText("is into skateboarding");
  await add.getByRole("button", { name: "Add" }).click();
  await add.getByRole("combobox", { name: "Add a condition" }).selectOption("phase");
  await add.getByRole("combobox", { name: "Value" }).selectOption("dead");
  await add.getByRole("button", { name: "Add" }).click();
  await expect(ed.locator(".bc-cond")).toHaveCount(2);
  await expect(ed.locator(".bc-conds")).toContainText("is into skateboarding");
  await expect(ed.locator(".bc-conds")).toContainText("it's dead");
  // the file's own syntax only under Advanced
  await expect(ed.locator(".bc-raw")).toBeHidden();
  await ed.getByText("Advanced: the line as the file has it").click();
  await expect(ed.locator(".bc-raw")).toContainText("hobby=skate phase=dead|brb, {hobby} {time|break}");
  // the app's preview: who of the sample regulars, what it waits on, how it reads
  const pv = check.line.preview as { of: number; fit: { name: string }[]; examples: { name: string; says: string }[] };
  await expect(ed.locator(".bc-preview")).toContainText(`${pv.fit.length} of the ${pv.of} sample regulars could say it`);
  await expect(ed.locator(".bc-preview")).toContainText("Only when: it's dead");
  await expect(ed.locator(".bc-examples li").first()).toContainText(pv.examples[0].says);
  await shots(page, "editor", ".bc-editor");
  await ed.getByRole("button", { name: "Done" }).click();
  await expect(page.locator(".bc-line.mine")).toHaveCount(2);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("Saved. Used from the next game.")).toBeVisible();
  const saved = posts.filter(([p]) => p === "/api/tools/botchat/save").at(-1)![1] as { mine: { lines: { section: string; cond: string; text: string }[] } };
  expect(saved.mine.lines.at(-1)).toEqual({ section: "greet", cond: "hobby=skate phase=dead", text: "brb, {hobby} {time|break}" });
  expect(errors).toEqual([]);
});

test("Bot chat: every section, list and reply in plain words; modes by their names", async ({ page }) => {
  const posts: Post[] = [];
  const errors = await openChat(page, posts);
  const list = page.getByRole("listbox", { name: "Sections" });
  // (round 4 U-009) no made-up "Answer: ..." labels, ids or file notes in the list
  const names = await list.locator(".bc-item-name").allTextContents();
  expect(names.length).toBeGreaterThan(100);
  expect(names.filter((n) => /^Answer:|^In a thread:|_/.test(n))).toEqual([]);
  const heads = await list.locator(".pp-group").allTextContents();
  expect(heads.filter((h) => /tag\)|gm_|\{other\}|\[r_|run 9/.test(h))).toEqual([]);
  expect(heads).toContain("Bots answering bots");
  // a line's ">tag" said as the reply it asks for
  await list.locator(".pp-item", { has: page.locator(".bc-item-name", { hasText: /^It died$/ }) }).click();
  await expect(page.locator(".bc-line-text", { hasText: /^ns \{other\}/ }).first()).toHaveText('ns {other} (asks for a reply: Someone says "ns" after its kill)');
  await list.getByRole("option", { name: /Someone asks what the map is/ }).click();
  await expect(page.getByRole("heading", { name: "Someone asks what the map is" })).toBeVisible();
  // the editor: its title and the reply picker in plain words
  await page.getByRole("button", { name: "Add a line" }).click();
  const ed = page.getByRole("group", { name: "A new line in Someone asks what the map is" });
  await expect(ed.getByRole("heading", { name: "A new line in Someone asks what the map is" })).toBeVisible();
  const replies = await ed.getByRole("combobox", { name: "Ask for a reply" }).locator("option").allTextContents();
  expect(replies).toContain("Someone asks what the map is");
  expect(replies.filter((r) => /_|^[a-z]/.test(r))).toEqual([]);
  await ed.getByRole("combobox", { name: "Ask for a reply" }).selectOption({ label: "Someone says gg" });
  await expect(ed.getByRole("combobox", { name: "Ask for a reply" })).toHaveValue("gg");
  // (U-044) a game mode by its menu name
  const add = ed.locator(".bc-addcond");
  await add.getByRole("combobox", { name: "Add a condition" }).selectOption("mode");
  const modes = await add.getByRole("combobox", { name: "Value" }).locator("option").allTextContents();
  expect(modes).toContain("Deathmatch");
  expect(modes).not.toContain("csdm");
  await add.getByRole("combobox", { name: "Value" }).selectOption("csdm");
  await expect(add).toContainText("in the Deathmatch mode");
  await shots(page, "plain-words", ".bc-editor");
  expect(errors).toEqual([]);
});

test("Bot chat: a check that fails says why, can be tried again, and Done waits for a fresh check", async ({ page }) => {
  const posts: Post[] = [];
  const errors = await openChat(page, posts);
  let fail = true;
  let unknown = false;
  await page.route("**/api/tools/botchat/check", async (r) => {
    if (fail) return r.fulfill({ json: { error: "The app is busy." } });
    const l = (r.request().postDataJSON() as { line?: { text: string } }).line;
    if (unknown && l?.text.includes("{nope}")) return r.fulfill({ json: { problems: [], line: { problems: [{ where: "line", text: "{nope} isn't a placeholder the game knows.", error: true }], tokens: [], preview: { of: 10, fit: [], waits: [], examples: [], team: false, reply: null, choices: false } } } });
    return r.fulfill({ json: { problems: [] } });
  });
  await page.getByRole("listbox", { name: "Sections" }).getByRole("option", { name: /Joining the server/ }).click();
  await page.getByRole("button", { name: "Add a line" }).click();
  const ed = page.getByRole("group", { name: "A new line in Joining the server" });
  await ed.getByRole("textbox", { name: "What the bot types" }).fill("hey all");
  await expect(ed.locator(".bc-checkerr")).toContainText("Couldn't check this line: The app is busy.");
  await expect(ed.getByRole("button", { name: "Done" })).toBeEnabled();
  fail = false;
  await ed.getByRole("button", { name: "Try again" }).click();
  await expect(ed.locator(".bc-checkerr")).toHaveCount(0);
  // a problem typed just before Done: Done waits for the check, then is blocked by what it found
  unknown = true;
  await ed.getByRole("textbox", { name: "What the bot types" }).fill("hey {nope}");
  await expect(ed.locator(".pp-problems")).toContainText("{nope} isn't a placeholder");
  await expect(ed.getByRole("button", { name: "Done" })).toBeDisabled();
  expect(errors).toEqual([]);
});

test("Bot chat: Edit a copy turns the shipped line off and starts yours; another language has its own lines", async ({ page }) => {
  const posts: Post[] = [];
  const errors = await openChat(page, posts);
  await page.getByRole("listbox", { name: "Sections" }).getByRole("option", { name: /Joining the server/ }).click();
  const yo = page.locator(".bc-line:not(.mine)").filter({ has: page.locator(".bc-line-text", { hasText: /^yo$/ }) }).filter({ has: page.locator(".bc-line-when", { hasText: /^anyone/ }) });
  await yo.getByRole("button", { name: "Edit a copy" }).click();
  const ed = page.getByRole("group", { name: "A new line in Joining the server" });
  await expect(ed.getByRole("textbox", { name: "What the bot types" })).toHaveValue("yo");
  await ed.getByRole("textbox", { name: "What the bot types" }).fill("yo yo");
  await ed.getByRole("button", { name: "Done" }).click();
  await expect(yo).toHaveClass(/off/);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("Saved. Used from the next game.")).toBeVisible();
  const saved = posts.filter(([p]) => p === "/api/tools/botchat/save").at(-1)![1] as { mine: { off: { line: string }[]; lines: { text: string }[] } };
  expect(saved.mine.off.map((o) => o.line)).toContain("*|yo");
  expect(saved.mine.lines.map((l) => l.text)).toContain("yo yo");
  // German: its own lines
  await page.getByRole("combobox", { name: "Lines in" }).selectOption("de");
  await expect(page.getByRole("combobox", { name: "Lines in" })).toHaveValue("de");
  await page.getByRole("listbox", { name: "Sections" }).getByRole("option", { name: /Joining the server/ }).click();
  await expect(page.locator(".bc-line:not(.mine)").first()).toBeVisible();
  await shots(page, "german", ".bc-detail");
  expect(errors).toEqual([]);
});

// ---- Bot people › Hobbies ----------------------------------------------------------------------

async function openHobbies(page: Page, posts: Post[], uses = fx("hobby-uses-wow")) {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const status = fx("people-status");
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const url = new URL(r.request().url());
    const post = r.request().method() === "POST";
    const body = post ? (r.request().postDataJSON() as Record<string, unknown>) : {};
    if (post) posts.push([url.pathname, body]);
    if (url.pathname === "/api/tools/people") return r.fulfill({ json: status });
    if (url.pathname === "/api/tools/people/hobby-words") return r.fulfill({ json: fx(url.searchParams.get("lang") === "de" ? "hobby-words-de" : "hobby-words-en") });
    if (url.pathname === "/api/tools/people/hobby-uses") return r.fulfill({ json: uses });
    if (url.pathname === "/api/tools/people/check") return r.fulfill({ json: { problems: [], who: [] } });
    if (url.pathname === "/api/tools/people/save") return r.fulfill({ json: { ok: true, message: "Saved. Used from the next game.", status } });
    return r.fulfill({ json: {} });
  });
  await page.goto("/tools-dev.html?open=people");
  await page.getByRole("button", { name: "Hobbies", exact: true }).click();
  await expect(page.getByRole("list", { name: "Hobbies" })).toBeVisible();
  return errors;
}

test("Hobbies: add, set how common, name it in German, then save", async ({ page }) => {
  const posts: Post[] = [];
  const errors = await openHobbies(page, posts);
  const rows = page.locator(".pp-hob-row");
  await expect(rows).toHaveCount(124);
  await expect(rows.filter({ hasText: "skateboarding" })).toContainText("bots type “skateboarding”");
  await shots(page, "hobbies");
  // a new one: its id from the name, what bots type the name
  await page.getByRole("textbox", { name: "Add a hobby (its English name, like skateboarding)" }).fill("magic cards");
  await page.getByRole("button", { name: "Add", exact: true }).click();
  await expect(rows).toHaveCount(125);
  const magic = rows.filter({ hasText: "magic cards" });
  await magic.getByRole("spinbutton", { name: "How common magic cards is, as a number" }).fill("25");
  // (hobbies are anyone's: no "Who's into it" choice, U-038)
  await expect(page.getByRole("combobox", { name: /Who's into/ })).toHaveCount(0);
  // German words
  await page.getByRole("combobox", { name: "What bots call them in" }).selectOption("de");
  await expect(rows.filter({ hasText: "skateboarding" }).getByRole("textbox", { name: /in German/ })).toHaveValue("skaten");
  await magic.getByRole("textbox", { name: /What bots call magic cards in German/ }).fill("Magic-Karten");
  await shots(page, "hobbies-de");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("Saved. Used from the next game.")).toBeVisible();
  const saved = posts.filter(([p]) => p === "/api/tools/people/save").at(-1)![1] as { people: { hobbies: { id: string; weight: number }[] }; words: { lang: string; hobby: string; word: string }[] };
  expect(saved.people.hobbies.at(-1)).toEqual({ id: "magic_cards", weight: 25 });
  expect(saved.words).toContainEqual({ lang: "en", hobby: "magic_cards", word: "magic cards" });
  expect(saved.words).toContainEqual({ lang: "de", hobby: "magic_cards", word: "Magic-Karten" });
  expect(errors).toEqual([]);
});

test("Hobbies: taking one out says what names it first; renaming Loner-Strike's keeps its id", async ({ page }) => {
  const posts: Post[] = [];
  const errors = await openHobbies(page, posts);
  const uses = fx("hobby-uses-wow");
  const wow = page.locator(".pp-hob-row").filter({ hasText: "bots type “wow”" });
  await wow.getByRole("button", { name: "Remove" }).click();
  const sheet = page.getByRole("group", { name: /Taking out World of Warcraft/ });
  await expect(sheet).toBeVisible();
  await expect(sheet).toContainText(`${uses.kinds.length} kind`);
  await expect(sheet).toContainText("Loner-Strike's chat lines about it");
  await shots(page, "hobby-remove", ".pp-hob-remove");
  await sheet.getByRole("button", { name: /^Take out/ }).click();
  await expect(page.locator(".pp-hob-row").filter({ hasText: "bots type “wow”" })).toHaveCount(0);
  // a built-in one renamed: what bots type changes, its id stays
  const wc3 = page.locator(".pp-hob-row").filter({ hasText: "bots type “wc3”" });
  await wc3.getByRole("button", { name: "Rename" }).click();
  await expect(page.getByText("Loner-Strike's own lines know this one as wc3")).toBeVisible();
  await page.getByRole("textbox", { name: /New name for/ }).fill("warcraft");
  await page.getByRole("button", { name: "Rename", exact: true }).first().click();
  await expect(page.locator(".pp-hob-row").filter({ hasText: "bots type “warcraft”" })).toHaveCount(1);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("Saved. Used from the next game.")).toBeVisible();
  const saved = posts.filter(([p]) => p === "/api/tools/people/save").at(-1)![1] as {
    people: { hobbies: { id: string }[]; archetypes: { name: string; fixed: { key: string; value: string }[] }[] };
    words: { lang: string; hobby: string; word: string }[];
    removedHobbies: string[];
  };
  expect(saved.people.hobbies.map((h) => h.id)).not.toContain("wow");
  expect(saved.people.hobbies.map((h) => h.id)).toContain("wc3");
  for (const k of uses.kinds as string[]) expect(saved.people.archetypes.find((a) => a.name === k)!.fixed.some((f) => f.key === "hobby" && f.value === "wow")).toBe(false);
  expect(saved.removedHobbies).toEqual(["wow"]);
  expect(saved.words).toContainEqual({ lang: "en", hobby: "wc3", word: "warcraft" });
  expect(errors).toEqual([]);
});

// review r4 B2: a hobby renamed twice before a save is one rename from the id in the file (U-007); the add
// box is the English name and other languages' words are checked as they're typed, Save off while one is
// wrong (U-005); taking out one Career players and bot friends are into says so (U-042)
test("Hobbies: renamed twice is one rename; words checked as typed; Career players and bot friends named", async ({ page }) => {
  const posts: Post[] = [];
  const uses = { ...fx("hobby-uses-wow"), kinds: [], pairs: [], named: [], chat: { shipped: { en: 3 }, mine: [], words: [] }, career: ["Celery (Basement Heroes)", "Nap (Basement Heroes)", "Ethan007 (Basement Heroes)"], friends: ["Pip"], builtin: true };
  const errors = await openHobbies(page, posts, uses);
  const rows = page.locator(".pp-hob-row");
  // skate (its own word "skateboarding") -> skating -> boarding
  for (const [from, to] of [["skateboarding", "skating"], ["skating", "boarding"]]) {
    await rows.filter({ hasText: `bots type “${from}”` }).getByRole("button", { name: "Rename" }).click();
    await page.getByRole("textbox", { name: /New name for/ }).fill(to);
    await page.getByRole("textbox", { name: /New name for/ }).press("Enter");
    await expect(rows.filter({ hasText: `bots type “${to}”` })).toHaveCount(1);
  }
  // German: the add box takes the English name only; a word too long for the game is caught as it's typed
  await page.getByRole("combobox", { name: "What bots call them in" }).selectOption("de");
  await expect(page.getByText("New hobbies get their English name here.")).toBeVisible();
  const add = page.getByRole("textbox", { name: "Add a hobby (its English name, like skateboarding)" });
  await add.fill("Fußball");
  await expect(page.getByText("Type its English name here, in plain letters (A to Z).")).toBeVisible();
  await expect(page.getByRole("button", { name: "Add", exact: true })).toBeDisabled();
  await add.fill("");
  const box = rows.filter({ hasText: "bots type “boarding”" }).getByRole("textbox", { name: /in German/ });
  await box.fill("Ü".repeat(21));
  await expect(rows.filter({ hasText: "bots type “boarding”" }).locator(".pp-hob-wordwarn")).toContainText("Too long: 42 bytes, the game keeps 40");
  await expect(box).toHaveAttribute("aria-invalid", "true");
  await expect(page.getByRole("button", { name: "Save", exact: true })).toBeDisabled();
  await shots(page, "hobbies-word-too-long", ".pp-hob-wordwarn");
  await box.fill("Ü".repeat(20));
  await expect(page.getByRole("button", { name: "Save", exact: true })).toBeEnabled();
  // taking out work: Career's players and a bot friend into it keep it (one of Loner-Strike's own)
  await rows.filter({ hasText: "bots type “work”" }).getByRole("button", { name: "Remove" }).click();
  const sheet = page.getByRole("group", { name: /Taking out/ });
  await expect(sheet).toContainText("3 Career players are into it (Celery (Basement Heroes), Nap (Basement Heroes), and Ethan007 (Basement Heroes))");
  await expect(sheet).toContainText("1 bot friend is into it (Pip)");
  await expect(sheet).toContainText("They keep it: the game always knows Loner-Strike's own hobbies.");
  await expect(sheet).not.toContainText("Nothing names it");
  await shots(page, "hobby-remove-career", ".pp-hob-remove");
  await sheet.getByRole("button", { name: "Keep it" }).click();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("Saved. Used from the next game.")).toBeVisible();
  const saved = posts.filter(([p]) => p === "/api/tools/people/save").at(-1)![1] as { renamedHobbies: [string, string][]; words: { lang: string; hobby: string; word: string }[]; people: { hobbies: { id: string }[] } };
  expect(saved.renamedHobbies).toEqual([["skate", "boarding"]]);
  expect(saved.people.hobbies.map((h) => h.id)).toContain("boarding");
  expect(saved.words).toContainEqual({ lang: "de", hobby: "boarding", word: "Ü".repeat(20) });
  expect(errors).toEqual([]);
});
