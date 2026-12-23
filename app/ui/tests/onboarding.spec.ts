// 2.0 onboarding with every request faked (onboarding.config.ts): the first-run welcome and its
// Skip for now, the chooser (what's always installed, the real mode picker, the AI features with
// how well each runs here, the space check, Install), the download icon and its panel, and
// Settings › Downloads & features.
// LS_SHOTS=<folder>: also takes a picture of each screen, at each project's width.
import { expect, test, type Page } from "@playwright/test";
import { features, open, type Fake, settingsPart } from "./app-fakes";

const CATALOG = [
  { id: "mode-zombie", name: "Zombie Plague", kind: "mode", description: "Zombie Plague 4.3 - humans hold out against an infection", bots: "great" },
  { id: "mode-gungame", name: "Gun Game", kind: "mode", description: "Climb through every weapon by getting kills", bots: "great" },
  { id: "mode-war3", name: "Warcraft 3", kind: "mode", description: "Races, skills, items and ultimates; XP is saved", bots: "great" },
  { id: "mode-hns", name: "Hide and Seek", kind: "mode", description: "Terrorists hide, CTs hunt them with knives", bots: "ok" },
  { id: "addon-hook", name: "Grappling hook", kind: "addon", description: "Bind a key to +hook and swing around the map" },
];
const SCAN = { installs: [{ hl: "/fake/hl", kind: "steam", games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: false, components: [], foreign: false }, { id: "czero", name: "Condition Zero", installed: false, components: [], foreign: false }] }], catalog: CATALOG, native_mac: false };

const DOWNLOADING = {
  items: [
    { id: "loner-chatty-full-v6.gguf", label: "Loner-Strike Conversation Full", got: 900e6, total: 1.323e9, percent: 68, wait: null },
    { id: "ggml-small-q5_1.bin", label: "the speech model", got: 0, total: 190e6, percent: 0, wait: { kind: "paused" } },
    { id: "live", label: "the live lines voice model", got: 0, total: 2.334e9, percent: 0, wait: { kind: "space", need: 3.1e9, free: 1.1e9, place: "C:" }, key: "live", cancel: true },
  ],
  percent: 26, all_paused: false, wanted: ["ai:loner-chatty-full-v6", "speech", "live"],
};

/** What the rest of the Settings page needs answered */
const SETTINGS_PAGE = { "/api/backup/auto": { on: true, dir: "", servers: [] }, "/api/app/prefs": { game_folders: [], auto_update: true, auto_backups: true } };

/** First run: no game set up yet, so the app opens on setup. */
async function firstRun(page: Page, o: Partial<Fake> & { feat?: object } = {}) {
  const posts: [string, Record<string, unknown>][] = o.posts ?? [];
  const r = await open(page, {
    section: "play",
    posts,
    noCore: true,
    ...o,
    answers: {
      "/api/setup/scan": SCAN,
      "/api/setup/running": { running: false },
      "/api/setup/job": { state: "idle", steps: [], progress: 0 },
      "/api/features": o.feat ?? features(),
      "/api/downloads": { items: [], percent: null, all_paused: false, wanted: [] },
      "/api/setup/install": { ok: true, job: "j1" },
      "/api/features/get": features(),
      "/api/features/prefs": { ok: true },
      ...(o.answers ?? {}),
    },
  });
  return { ...r, posts };
}

async function shot(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  const w = page.viewportSize()!;
  await page.waitForTimeout(250);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/${name}-${w.width}.png`, fullPage: true });
}
const fits = (page: Page) => page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth);

test("welcome keeps its words, and Skip for now is one click to the app", async ({ page }) => {
  const { errors } = await firstRun(page);
  await expect(page.getByRole("heading", { name: /^Loner-.?Strike$/, level: 1 })).toBeVisible();
  await expect(page.getByText("Setup adds bots that play like people and 34 game modes, from community classics to Last Stand and Battle Royale. This app also makes maps, game modes, weapons and classes. Everything it changes is backed up and can be removed again.")).toBeVisible();
  await expect(page.locator(".setup-pane").getByText(/\bnew\b/i)).toHaveCount(0);
  expect(await fits(page)).toBe(true);
  await shot(page, "onboarding-welcome");
  await page.getByRole("button", { name: "Skip for now" }).click();
  await expect(page.locator(".setup")).toHaveCount(0);
  expect(await page.evaluate(() => localStorage.getItem("ls.setupLater"))).toBe("1");
  expect(errors).toEqual([]);
});

test("the chooser: one Steam skips the game step; recommended for this computer, with sizes and tags", async ({ page }) => {
  const { errors } = await firstRun(page);
  await page.getByRole("button", { name: "Set it up" }).click();
  await expect(page.getByRole("heading", { name: "Choose what you want" })).toBeVisible();
  await expect(page.locator(".chooser .found")).toContainText("Found Counter-Strike 1.6 and Condition Zero in Steam");
  await expect(page.locator(".chooser-hw")).toHaveText("This computer: 16 threads · 32 GB memory · NVIDIA GeForce RTX 3070 (8 GB)");
  await expect(page.getByRole("button", { name: "Recommended for this computer" })).toHaveAttribute("aria-pressed", "true");
  // AI Conversation: Full, recommended here; the speech model Small; live lines recommended (the card)
  await expect(page.getByRole("radio", { name: /Full/ })).toBeChecked();
  await expect(page.locator(".ch-tier.on").first()).toContainText("Recommended for this computer");
  await expect(page.getByRole("checkbox", { name: "Live lines" })).toBeChecked();
  await expect(page.locator(".ch-sub")).toContainText("Best with a graphics card");
  // no "what this means", no hosting section, no "only the essentials hold up the app"
  await expect(page.getByText("What this means")).toHaveCount(0);
  await expect(page.getByText(/Hosting and studios/)).toHaveCount(0);
  // (Full 1.32 GB + Small 190 MB + the order model 397 MB + live lines 2.33 GB; the voice pack is its own line)
  await expect(page.locator(".sum-total")).toContainText("4.2 GB");
  expect(await fits(page)).toBe(true);
  await shot(page, "onboarding-choose");
  // Just play: no AI models (U-090: the bot voice pack is its own line, not an AI model)
  await page.getByRole("button", { name: "Just play" }).click();
  await expect(page.getByRole("checkbox", { name: "AI Conversation" })).not.toBeChecked();
  await expect(page.locator(".sum-total")).toHaveText(/AI models\s*No AI models/);
  await expect(page.locator(".sum-voices")).toHaveText(/Bot voices\s*47\sMB/);
  expect(errors).toEqual([]);
});

test("Pick modes… opens the real mode picker", async ({ page }) => {
  await firstRun(page);
  await page.getByRole("button", { name: "Set it up" }).click();
  await page.getByRole("button", { name: "Pick modes…" }).click();
  const sheet = page.getByRole("dialog", { name: "Game modes and add-ons" });
  await expect(sheet.getByRole("button", { name: "Everything (5)" })).toHaveAttribute("aria-pressed", "true");
  await sheet.getByRole("button", { name: "Let me pick" }).click();
  await sheet.locator(".pick", { hasText: "Warcraft 3" }).click();
  await sheet.locator(".pick", { hasText: "Gun Game" }).click();
  await expect(sheet).toContainText("2 of 5 selected");
  await expect(sheet.locator(".pick", { hasText: "Hide and Seek" })).toContainText("Bots are so-so");
  await shot(page, "onboarding-modes");
  await sheet.getByRole("button", { name: "Done" }).click();
  await expect(page.locator(".ch-card.ch-plain .ch-name")).toHaveText("2 of 5 picked");
  await expect(page.getByRole("button", { name: "Pick", exact: true })).toHaveAttribute("aria-pressed", "true");
});

test("low on space: Install waits, and Untick the biggest makes it fit", async ({ page }) => {
  await firstRun(page, { feat: features("laptop") });
  await page.getByRole("button", { name: "Set it up" }).click();
  await expect(page.locator(".chooser-hw")).toContainText("no graphics card it can use");
  await expect(page.getByRole("checkbox", { name: "Live lines" })).not.toBeChecked();
  await expect(page.locator(".ch-sub")).toContainText("Slow on this computer");
  // (recommended here: Light 547 MB + Base 148 MB + the order model 397 MB + the pack 47 MB, 1.1 GB, and a spare GiB: 2.2 GB of 2.4)
  await page.getByRole("checkbox", { name: "Live lines" }).check();
  await expect(page.getByRole("alert")).toContainText("Not enough space.");
  await expect(page.getByRole("button", { name: "Install" })).toBeDisabled();
  await shot(page, "onboarding-low-space");
  await page.getByRole("button", { name: "Uncheck the biggest to fit" }).click();
  await expect(page.getByRole("checkbox", { name: "Live lines" })).not.toBeChecked();
  await expect(page.getByRole("button", { name: "Install" })).toBeEnabled();
});

test("Install sets the game up and asks for the AI features picked", async ({ page }) => {
  const { posts, errors } = await firstRun(page);
  await page.getByRole("button", { name: "Set it up" }).click();
  await page.getByRole("checkbox", { name: "Turn features on when they finish" }).uncheck();
  await page.getByRole("button", { name: "Install" }).click();
  await expect.poll(() => posts.map(([p]) => p)).toEqual(expect.arrayContaining(["/api/setup/install", "/api/features/prefs", "/api/features/get"]));
  expect(posts.find(([p]) => p === "/api/setup/install")![1]).toMatchObject({ hl: "/fake/hl", games: ["cstrike", "czero"], components: CATALOG.map((c) => c.id) });
  expect(posts.find(([p]) => p === "/api/features/prefs")![1]).toEqual({ auto_on: false });
  expect(posts.find(([p]) => p === "/api/features/get")![1]).toEqual({ ai: "full", speech: "small", voices: true, live: true });
  const order = posts.map(([p]) => p).filter((p) => p.startsWith("/api/setup/install") || p.startsWith("/api/features"));
  expect(order[0]).toBe("/api/setup/install");
  expect(errors).toEqual([]);
});

test("the download icon: progress, the panel, Pause, and why one waits", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  await open(page, { section: "play", posts, answers: { "/api/downloads": DOWNLOADING, "/api/downloads/pause": DOWNLOADING, "/api/features": features("pc", { downloads: DOWNLOADING }), ...SETTINGS_PAGE } });
  const icon = page.getByRole("button", { name: /^Downloads: 3 going, 26%/ });
  await expect(icon).toBeVisible();
  await expect(icon.locator(".dl-badge")).toHaveText("3");
  await icon.click();
  const panel = page.getByRole("dialog", { name: "Downloads" });
  await expect(panel).toContainText("Paused: low on space. This needs 3.1 GB free on C:, there's 1.1 GB.");
  await expect(panel.locator(".dl-item").nth(0)).toContainText("68% of 1.3 GB");
  await expect(panel.locator(".dl-item").nth(1)).toContainText("Paused");
  await expect(panel.locator(".dl-item").nth(1).getByRole("button", { name: "Resume" })).toBeVisible();
  expect(await fits(page)).toBe(true);
  await shot(page, "onboarding-downloads");
  await panel.locator(".dl-item").nth(0).getByRole("button", { name: "Pause" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/downloads/pause")?.[1]).toEqual({ id: "loner-chatty-full-v6.gguf" });
  await panel.getByRole("button", { name: "Downloads & features" }).click();
  await expect(page.locator("#settings-downloads")).toBeVisible();
});

/** B4 (c12 Linux build): the live lines voice model's download had three names and two sizes, its
 *  pause didn't show on the pages, and it couldn't be cancelled. */
test("the live lines voice model: one name and size everywhere, paused shows, Cancel asks", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const item = { id: "live", label: "the live lines voice model", got: 163e6, total: 2.334e9, percent: 7, wait: { kind: "paused" }, key: "live", cancel: true };
  const going = { items: [item], percent: 7, all_paused: false, wanted: ["live"] };
  const f = features("pc", { downloads: going });
  f.voices.pack.here = true;
  Object.assign(f.voices.live, { on: true, percent: 7, wait: { kind: "paused" }, state: "downloading" });
  await open(page, { section: "settings", posts, answers: { "/api/downloads": going, "/api/downloads/cancel": { items: [], percent: null, all_paused: false, wanted: [] }, "/api/downloads/resume": going, "/api/features": f, ...SETTINGS_PAGE } });
  await settingsPart(page, "downloads");
  // the panel: the pages' name and the whole model's size, paused, with Cancel
  await page.getByRole("button", { name: /^Downloads: 1 going, 7%/ }).click();
  const panel = page.getByRole("dialog", { name: "Downloads" });
  const row = panel.locator(".dl-item");
  await expect(row.locator("b")).toHaveText("Live lines voice model");
  await expect(row).toContainText(/2\.3\sGB/);
  await expect(row).toContainText("Paused");
  await expect(row.getByRole("button", { name: "Resume" })).toBeVisible();
  // Settings › Downloads & features: the same name, paused, with Resume and Cancel
  const live = page.locator("#settings-downloads .dl-row", { hasText: "Live lines voice model" });
  await expect(live).toContainText("Paused at 7%");
  await expect(live).toContainText(/2\.3\sGB/);
  await expect(live.getByRole("button", { name: "Resume" })).toBeVisible();
  // Cancel asks first, then cancels the whole download
  await row.getByRole("button", { name: "Cancel download" }).click();
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toContainText(/Live lines voice model: cancel the download\? What it has so far \(163\sMB of 2\.3\sGB\) is deleted/);
  await dialog.getByRole("button", { name: "Cancel download" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/downloads/cancel")?.[1]).toEqual({ id: "live" });
  await live.getByRole("button", { name: "Resume" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/downloads/resume")?.[1]).toEqual({ id: "live" });
});

test("no downloads, no icon", async ({ page }) => {
  await open(page, { section: "play", answers: { "/api/downloads": { items: [], percent: null, all_paused: false, wanted: [] } } });
  await expect(page.locator(".strip .dl-icon")).toHaveCount(0);
});

test("Settings › Downloads & features: each model, its size and how it runs here, Remove asks", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const f = features();
  f.ai.choice.tiers[1].downloaded = true;
  f.voices.pack.here = true;
  const { errors } = await open(page, { section: "settings", posts, answers: { "/api/features": f, "/api/app/storage": { downloads: 312e6, pictures: 20e6, folder: "/fake" }, ...SETTINGS_PAGE } });
  await settingsPart(page, "downloads");
  const sec = page.locator("#settings-downloads");
  await page.waitForTimeout(1500);
  expect(errors).toEqual([]);
  await expect(sec.getByRole("heading", { name: "Downloads & features" })).toBeVisible();
  await expect(sec).toContainText("This computer: 16 threads · 32 GB memory · NVIDIA GeForce RTX 3070 (8 GB)");
  await expect(sec.locator(".dl-row").first()).toContainText("Downloaded");
  await expect(sec.locator(".dl-row", { hasText: "Live lines voice model" })).toContainText("Recommended for this computer");
  await expect(sec).toContainText("Mods and maps kept for reinstalling");
  expect(await fits(page)).toBe(true);
  await sec.scrollIntoViewIfNeeded();
  await shot(page, "onboarding-settings");
  await sec.locator(".dl-row").first().getByRole("button", { name: "Remove" }).click();
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toContainText(/Remove AI Conversation Full \(1\.3\sGB\) from this computer\?/);
  await dialog.getByRole("button", { name: "Remove" }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/smartchat/remove")?.[1]).toEqual({ id: "loner-chatty-full-v6" });
  await sec.locator(".dl-row", { hasText: "Live lines voice model" }).getByRole("button", { name: /Download/ }).click();
  await expect.poll(() => posts.find(([p]) => p === "/api/features/get")?.[1]).toEqual({ live: true });
});
