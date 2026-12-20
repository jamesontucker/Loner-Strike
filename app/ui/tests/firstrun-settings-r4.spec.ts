// Round 4 batch B15 (REVIEW-2.0-r4.md, "First run and Settings"): setup's chooser and modes sheet,
// the no-game screens' Look again, Settings' "new" badges and Jump to's Settings parts, Settings ›
// Overlay's words, Downloads & features' link, and Practice's lineup record.
// Every request is faked (Vite only):   npx playwright test -c tests/r4b15.config.ts
// LS_SHOTS=<folder> also saves pictures.
import { expect, test, type Page } from "@playwright/test";
import { features, open, botsTabOpen } from "./app-fakes";
import { answer, resetFake } from "./fake-app/fake-api";

const CATALOG = [
  { id: "mode-zombie", name: "Zombie Plague", kind: "mode", description: "Zombie Plague 4.3 - humans hold out against an infection", bots: "great" },
  { id: "mode-gungame", name: "Gun Game", kind: "mode", description: "Climb through every weapon by getting kills", bots: "great" },
  { id: "mode-war3", name: "Warcraft 3", kind: "mode", description: "Races, skills, items and ultimates; XP is saved", bots: "great" },
  { id: "mode-hns", name: "Hide and Seek", kind: "mode", description: "Terrorists hide, CTs hunt them with knives", bots: "ok" },
  { id: "addon-hook", name: "Grappling hook", kind: "addon", description: "Bind a key to +hook and swing around the map" },
];
const SCAN = { installs: [{ hl: "/fake/hl", kind: "steam", games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: false, components: [], foreign: false }, { id: "czero", name: "Condition Zero", installed: false, components: [], foreign: false }] }], catalog: CATALOG, native_mac: false };
const NO_SCAN = { installs: [], catalog: [], native_mac: false };

async function shot(page: Page, name: string, part?: ReturnType<Page["locator"]>) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  const path = `${process.env.LS_SHOTS}/r4b15-${name}-${test.info().project.name}.png`;
  if (part) await part.screenshot({ path });
  else await page.screenshot({ path, fullPage: true });
}

/** First run: no game set up yet, so the app opens on setup. */
async function firstRun(page: Page, scan: object = SCAN) {
  const posts: [string, Record<string, unknown>][] = [];
  const r = await open(page, {
    section: "play",
    posts,
    noCore: true,
    answers: {
      "/api/setup/scan": scan,
      "/api/setup/running": { running: false },
      "/api/setup/job": { state: "idle", steps: [], progress: 0 },
      "/api/features": features(),
      "/api/downloads": { items: [], percent: null, all_paused: false, wanted: [] },
    },
  });
  return { ...r, posts };
}

/** Settings' side list: one of its parts (each part is its own view) */
const part = (page: Page, name: string) => page.locator(".settings-nav").getByRole("button", { name: new RegExp(`^${name}`) });

/** The whole fake app (fake-app/fake-api.ts) on a page, with some answers of a test's own. */
async function app(page: Page, section: string, own: Record<string, unknown> = {}) {
  resetFake();
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    const body = post ? (req.postDataJSON() as Record<string, unknown> | null) : null;
    if (!post && url.pathname in own) return r.fulfill({ json: own[url.pathname] });
    const target = (await req.headerValue("x-target")) || null;
    return r.fulfill({ json: answer(url.pathname, post, body, target === "local" ? null : target) ?? {} });
  });
  await page.addInitScript((s) => {
    if (sessionStorage.getItem("ls-test-init")) return;
    sessionStorage.setItem("ls-test-init", "1");
    localStorage.setItem("ls.section", s);
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
  }, section);
  await page.goto("/");
  await expect(page.locator(".shell")).toBeVisible();
  return { errors };
}

// ---- setup -------------------------------------------------------------------------------

test("U-090/U-100: Just play says No AI models, the bot voices are their own line, and Mods is under Library", async ({ page }) => {
  const { errors } = await firstRun(page);
  await expect(page.locator(".setup-pane")).toContainText("Later, you can add or remove any of it under Library › Mods.");
  await page.getByRole("button", { name: "Set it up" }).click();
  await expect(page.locator(".chooser .ch-plain")).toContainText("Add or remove any later under Library › Mods.");
  // Recommended: the AI models' total leaves the voice pack out; the pack has its own line
  const sum = page.locator(".chooser-sum");
  await expect(sum.locator(".sum-voices")).toHaveText(/Bot voices\s*47\sMB/);
  await expect(sum.locator(".sum-total")).toContainText("4.2 GB");
  await expect(sum.locator("li", { hasText: "Game modes and add-ons (5)" })).toContainText("~85 MB");
  await page.getByRole("button", { name: "Just play" }).click();
  await expect(page.locator(".chooser-how")).toContainText("No AI models.");
  await expect(sum.locator(".sum-total")).toHaveText(/AI models\s*No AI models/);
  await expect(sum.locator(".sum-voices")).toHaveText(/Bot voices\s*47\sMB/);
  await expect(sum).toContainText("The bot voices keep downloading after that");
  await expect(sum).not.toContainText("The AI models keep downloading");
  await shot(page, "setup-just-play");
  // no voice pack either: nothing downloads after the game
  await page.getByRole("checkbox", { name: "Bot voices" }).uncheck();
  await expect(sum.locator(".sum-voices")).toHaveCount(0);
  await expect(sum).toContainText("Usually 4 to 8 minutes for the game.");
  await expect(sum).not.toContainText("keep downloading");
  expect(errors).toEqual([]);
});

test("U-098: in Everything a click on a mode turns it off (Let me pick); a picked mode has a check mark", async ({ page }) => {
  const { errors } = await firstRun(page);
  await page.getByRole("button", { name: "Set it up" }).click();
  await page.getByRole("button", { name: "Pick modes…" }).click();
  const sheet = page.getByRole("dialog", { name: "Game modes and add-ons" });
  await expect(sheet.getByRole("button", { name: "Everything (5)" })).toHaveAttribute("aria-pressed", "true");
  const war3 = sheet.locator(".pick", { hasText: "Warcraft 3" });
  await expect(war3).toBeEnabled();
  await expect(war3.locator(".check")).toHaveText("✓");
  await war3.click();
  await expect(sheet.getByRole("button", { name: "Let me pick" })).toHaveAttribute("aria-pressed", "true");
  await expect(sheet).toContainText("4 of 5 selected");
  await expect(war3).toHaveAttribute("aria-pressed", "false");
  await expect(war3.locator(".check")).toHaveText("");
  await expect(sheet.locator(".pick", { hasText: "Gun Game" })).toHaveAttribute("aria-pressed", "true");
  await shot(page, "setup-modes-pick");
  await sheet.getByRole("button", { name: "Done" }).click();
  await expect(page.locator(".ch-card.ch-plain .ch-name")).toHaveText("4 of 5 picked");
  await expect(page.getByRole("button", { name: "Pick", exact: true })).toHaveAttribute("aria-pressed", "true");
  // a picked few: their share of the modes' size
  await expect(page.locator(".chooser-sum li", { hasText: "Game modes and add-ons (4)" })).toContainText("~68 MB");
  // the install asks for the four
  await page.getByRole("button", { name: "Install" }).click();
  expect(errors).toEqual([]);
});

test("U-098: Done with nothing changed keeps Recommended; a change closed with Esc is Pick", async ({ page }) => {
  await firstRun(page);
  await page.getByRole("button", { name: "Set it up" }).click();
  const rec = page.getByRole("button", { name: "Recommended for this computer" });
  await expect(rec).toHaveAttribute("aria-pressed", "true");
  await page.getByRole("button", { name: "Pick modes…" }).click();
  const sheet = page.getByRole("dialog", { name: "Game modes and add-ons" });
  // (Let me pick with every mode ticked is still everything: no change)
  await sheet.getByRole("button", { name: "Let me pick" }).click();
  await sheet.getByRole("button", { name: "Select all" }).click();
  await sheet.getByRole("button", { name: "Done" }).click();
  await expect(rec).toHaveAttribute("aria-pressed", "true");
  await page.getByRole("button", { name: "Pick modes…" }).click();
  await sheet.getByRole("button", { name: "Only the basics" }).click();
  await page.keyboard.press("Escape");
  await expect(sheet).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Pick", exact: true })).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator(".ch-card.ch-plain .ch-name")).toHaveText("Only the basics");
});

test("U-099: setup's No game found answers Look again when there's still none", async ({ page }) => {
  const { errors } = await firstRun(page, NO_SCAN);
  await expect(page.getByRole("heading", { name: "No game found" })).toBeVisible();
  await page.getByRole("button", { name: "Look again" }).click();
  await expect(page.getByRole("status").filter({ hasText: "Still no Counter-Strike 1.6 or Condition Zero found." })).toContainText("choose its Half-Life folder");
  await expect(page.getByRole("button", { name: "Choose the game folder" })).toBeFocused();
  await shot(page, "setup-nogame-still");
  expect(errors).toEqual([]);
});

test("U-099: a page's No game yet answers Look again when there's still none", async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem("ls.setupLater", "1"));
  const { errors } = await open(page, { noGame: true, section: "play", answers: { "/api/setup/scan": NO_SCAN } });
  const help = page.getByTestId("no-game-help");
  await expect(help.getByRole("button", { name: "Look again" })).toBeVisible();
  await expect(help.getByRole("status")).toHaveCount(0);
  await help.getByRole("button", { name: "Look again" }).click();
  await expect(help.getByRole("status")).toContainText("Still no Counter-Strike 1.6 or Condition Zero found.");
  await expect(help.getByRole("button", { name: "Choose the game folder" })).toBeFocused();
  await shot(page, "play-nogame-still");
  expect(errors).toEqual([]);
});

// ---- Settings ----------------------------------------------------------------------------

test("U-097: new parts are badged until opened (Privacy too); About is in the list", async ({ page }) => {
  const { errors } = await app(page, "settings");
  const chip = (name: string) => part(page, name);
  for (const name of ["Overlay", "Accessibility", "Privacy", "Downloads & features"]) await expect(chip(name).locator(".chip-new")).toHaveText("new");
  for (const name of ["Updates", "Notifications", "Game", "About"]) await expect(chip(name).locator(".chip-new")).toHaveCount(0);
  await shot(page, "settings-chips-new");
  await chip("Privacy").click();
  await expect(chip("Privacy")).toHaveAttribute("aria-current", "page");
  await expect(page.locator("#settings-privacy")).toBeVisible();
  await expect(chip("Privacy").locator(".chip-new")).toHaveCount(0);
  await expect(chip("Overlay").locator(".chip-new")).toHaveText("new");
  expect(await page.evaluate(() => localStorage.getItem("ls.settings.seenNew"))).toBe('["privacy"]');
  // (seen stays seen)
  await page.reload();
  await expect(chip("Overlay").locator(".chip-new")).toHaveText("new");
  await expect(chip("Privacy").locator(".chip-new")).toHaveCount(0);
  await chip("About").click();
  await expect(page.locator("#settings-about")).toBeVisible();
  await expect(page.locator("#settings-privacy")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("U-095: Jump to finds Settings' parts by name and by the words people use", async ({ page }) => {
  const { errors } = await app(page, "play");
  const jump = async (q: string) => {
    await page.locator(".jump-btn").click();
    const sheet = page.locator(".jump-palette");
    await sheet.getByRole("combobox").fill(q);
    return sheet;
  };
  const first = (sheet: ReturnType<Page["locator"]>) => sheet.getByRole("option").first();
  for (const [q, part] of [["text size", "Accessibility"], ["color", "Accessibility"], ["backup", "Backup & restore"], ["phone", "Use on your phone"], ["storage", "Storage"], ["overlay", "Overlay"]] as const) {
    const sheet = await jump(q);
    await expect(sheet).not.toContainText("Nothing matches");
    await expect(sheet.getByRole("option", { name: new RegExp(`^${part.replace(/[&]/g, "\\$&")} · Settings`) })).toHaveCount(1);
    await page.keyboard.press("Escape");
    await expect(sheet).toHaveCount(0);
  }
  // a part found only by its other words comes after the pages ("forget": Bots › Memory first)
  let sheet = await jump("forget");
  await expect(first(sheet)).toContainText("Bot memory");
  await expect(sheet.getByRole("option", { name: /^Privacy · Settings/ })).toHaveCount(1);
  await page.keyboard.press("Escape");
  // downloads: Settings' Downloads & features, first
  sheet = await jump("downloads");
  await expect(first(sheet)).toContainText("Downloads & features · Settings");
  await shot(page, "jump-downloads");
  await page.keyboard.press("Escape");
  // a setting by its own name comes first, with its part (ux-a-120: Jump to finds single settings)
  sheet = await jump("text size");
  await expect(first(sheet)).toContainText("Text size · Settings › Accessibility");
  await page.keyboard.press("Escape");
  // Enter on one opens Settings on that part
  sheet = await jump("accessibility");
  await expect(first(sheet)).toContainText("Accessibility · Settings");
  await page.keyboard.press("Enter");
  await expect(page.locator(".settings-lit")).toContainText("Accessibility");
  await expect(part(page, "Accessibility").locator(".chip-new")).toHaveCount(0);
  await expect(part(page, "Accessibility")).toHaveAttribute("aria-current", "page");
  expect(errors).toEqual([]);
});

test("U-092/U-093: Settings › Overlay without a career, and the in-game menu says it takes the key's place", async ({ page }) => {
  const { errors } = await app(page, "settings", { "/api/career": { careers: [] } });
  await part(page, "Overlay").click();
  const ov = page.locator("#settings-overlay");
  await expect(ov.getByRole("heading", { name: "Overlay" })).toBeVisible();
  await expect(ov).not.toContainText("What it looks like");
  await expect(ov).toContainText("Open the overlay on your phone: turn on phone access in Use on your phone, then scan its QR code.");
  const menu = ov.getByRole("switch", { name: "Open the in-game menu instead of the overlay" });
  await expect(menu).toHaveAttribute("aria-checked", "true");
  await expect(ov).toContainText(/For true fullscreen, where the overlay window can't show\. When this is on, the overlay key \(F9\) and \/overlay open Loner-.?Strike's numbered menu in the game, not the overlay window\./);
  await expect(ov.locator(".overlay-key-menu")).toHaveText("The in-game menu is on, so this key opens the menu.");
  await shot(page, "settings-overlay-nocareer", ov);
  await menu.click();
  await expect(menu).toHaveAttribute("aria-checked", "false");
  await expect(ov.locator(".overlay-key-menu")).toHaveCount(0);
  await ov.getByRole("button", { name: "Use on your phone →" }).click();
  await expect(page.locator(".settings-lit")).toContainText("Use on your phone");
  await expect(part(page, "Use on your phone")).toHaveAttribute("aria-current", "page");
  await expect(ov).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("U-092: with a career, What it looks like and its note are there", async ({ page }) => {
  await app(page, "settings");
  await part(page, "Overlay").click();
  const ov = page.locator("#settings-overlay");
  await expect(ov.getByRole("button", { name: "What it looks like →" })).toBeVisible();
  await expect(ov).toContainText("What it looks like shows these over a picture of the game");
});

test("U-102: Downloads & features names the place once, as a link to it", async ({ page }) => {
  const { errors } = await app(page, "settings", { "/api/features": features() });
  await part(page, "Downloads & features").click();
  const sec = page.locator("#settings-downloads");
  await expect(sec).toContainText("Switch them on or off and change their settings in Play › Bots › AI & voice.");
  await expect(sec).not.toContainText("AI & voice. Bots › AI & voice");
  await sec.getByRole("button", { name: "Play › Bots › AI & voice" }).scrollIntoViewIfNeeded();
  await shot(page, "settings-downloads");
  await sec.getByRole("button", { name: "Play › Bots › AI & voice" }).click();
  // (the Bots page's chunk: slow the first time a cold Vite serves it)
  await expect(botsTabOpen(page)).toHaveAttribute("data-bots-tab", "ai", { timeout: 15_000 });
  expect(errors).toEqual([]);
});

// ---- Practice ----------------------------------------------------------------------------

test("U-101: a lineup's record says how close in units, and which way is better", async ({ page }) => {
  const { errors } = await app(page, "practice");
  const rec = page.locator(".prac-best").first();
  await expect(rec).toHaveText("3 of 5 landed · closest 18 units off");
  await expect(rec).toHaveAttribute("title", /lower is better; about 40 units is one player width/);
  await shot(page, "practice-lineups");
  expect(errors).toEqual([]);
});
