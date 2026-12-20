// Jump to finds single settings (ux-a-120, the UX audit's P2): typed by name ("sensitivity", "push
// to talk", "bhop", "friendly fire"), with where each lives, and opened on its page and part with
// the row in view and lit. Settings › Game says where the game's own settings are.
//   npx playwright test -c tests/bots.config.ts jump-settings      (LS_SHOTS=<folder>: pictures)
import { expect, test, type Page } from "@playwright/test";
import { answer } from "./fake-app/fake-api";
import { app, jump, openPage, shot } from "./ux-a-fakes";

test.beforeEach(() => test.setTimeout(60_000));

let bhopStyle = "1";
/** your game's next-game settings with a few more of the game's own (the fake's are a sample) */
const SAVED = (post: boolean, body: Record<string, unknown> | null, target: string | null) => {
  const a = answer("/api/app/saved-settings", post, body, target) as { settings?: object[] };
  if (post || !a?.settings) return a;
  const set = (cvar: string, name: string, cat: number, values: string, labels: string, value: string, scope = 1) => ({ cvar, name, cat, scope, value, values, labels, visible: 1 });
  // (Pub server bots don't bunny hop: Locked in's do, and the setting shows with them)
  const style = (x: object) => ((x as { cvar: string }).cvar === "gm_botstyle" ? { ...x, value: bhopStyle } : x);
  return { ...a, settings: [...a.settings.map(style), set("gm_hb_bhop", "Bunny hop", 1, "0 1", "Off|On", "0"), set("mp_timelimit", "Time limit", 2, "0 20 30", "None|20|30", "20", 2)] };
};
const open = (page: Page, section = "play") => app(page, section, { idle: true, own: { "/api/app/saved-settings": SAVED } });

/** the row the jump landed on: in the window, and lit */
async function landed(page: Page, row: ReturnType<Page["locator"]>) {
  await expect(row).toBeInViewport();
  await expect(row).toHaveClass(/jump-found/);
}

test("sensitivity: Crosshair & config's Mouse tab, the row in view", async ({ page }) => {
  const { errors } = await open(page);
  const list = await jump(page, "sensitivity");
  const hit = list.filter({ hasText: /^Sensitivity · Crosshair & config › Mouse/ });
  await expect(hit).toHaveCount(1);
  await expect(hit).toContainText("Library");
  await shot(page, "jump-sensitivity");
  await hit.click();
  await expect(page.locator("#pc-tab-mouse")).toHaveAttribute("aria-selected", "true");
  await landed(page, page.locator(".tl-row", { has: page.locator(".tl-row-name", { hasText: /^Sensitivity/ }) }).first());
  await shot(page, "landed-sensitivity");
  expect(errors).toEqual([]);
});

test("push to talk: Bots › Talk to the bots, on the AI & voice tab", async ({ page }) => {
  await open(page);
  const list = await jump(page, "push to talk");
  const hit = list.filter({ hasText: /^Push-to-talk key · Bots › Talk to the bots/ });
  await expect(hit).toHaveCount(1);
  await hit.click();
  await expect(page.locator("[data-bots-tab]")).toHaveAttribute("data-bots-tab", "ai");
  await landed(page, page.locator(".setting-line", { has: page.locator("b", { hasText: /^Push-to-talk key$/ }) }).first());
  await shot(page, "landed-push-to-talk");
});

test("the game's own settings: bhop by its cvar, friendly fire on Rules › Teams", async ({ page }) => {
  // Pub server bots: no bunny hopping on the page, so none in Jump to either
  bhopStyle = "1";
  await open(page);
  let list = await jump(page, "bhop");
  await expect(list.filter({ hasText: /^Pro bots bunnyhop/ })).toHaveCount(0);
  bhopStyle = "5";
  await page.reload();
  await page.locator(".shell").waitFor();
  list = await jump(page, "bhop");
  const bhop = list.filter({ hasText: /^Pro bots bunnyhop · Bots/ });
  await expect(bhop).toHaveCount(1);
  await bhop.click();
  await landed(page, page.locator('[data-cvar="gm_hb_bhop"]'));
  list = await jump(page, "friendly fire");
  const ff = list.filter({ hasText: /^Friendly fire · Rules › Teams/ });
  await expect(ff).toHaveCount(1);
  // (the setting by its name first, the Rules page, found by its description, after it)
  await expect(list.first()).toContainText("Friendly fire");
  await ff.click();
  await expect(page.locator('.rules-nav [data-part="teams"]')).toHaveAttribute("aria-current", "page");
  await landed(page, page.locator('[data-cvar="mp_friendlyfire"]'));
  await shot(page, "landed-friendly-fire");
});

test("Settings' own rows, and a server's (the open one's) with its name", async ({ page }) => {
  await open(page);
  let list = await jump(page, "text size");
  await list.filter({ hasText: /^Text size · Settings › Accessibility/ }).click();
  await expect(page.locator('.settings-nav [data-part="accessibility"]')).toHaveAttribute("aria-current", "page");
  await landed(page, page.locator(".setting-line", { has: page.locator("b", { hasText: /^Text size$/ }) }).first());
  await openPage(page, "servers@s1:overview");
  await expect(page.locator(".server-title")).toContainText("Dust2 only");
  list = await jump(page, "tell me when someone joins");
  const hit = list.filter({ hasText: /Dust2 only ›/ }).first();
  await expect(hit).toBeVisible();
  await expect(hit).toContainText("Host");
  await shot(page, "jump-server-row");
  await hit.click();
  await landed(page, page.locator(".setting", { hasText: /Tell me when someone joins/ }).first());
});

test("nothing typed, or one letter: no settings, only pages", async ({ page }) => {
  await open(page);
  const list = await jump(page, "s");
  await expect(list.filter({ hasText: "Crosshair & config ›" })).toHaveCount(0);
});

test("Settings › Game: where the game's own settings are, each a link", async ({ page }) => {
  const { errors } = await open(page, "settings");
  await page.locator('.settings-nav [data-part="game"]').click();
  const box = page.locator("[data-settings-elsewhere]");
  await expect(box).toContainText("Looking for a setting in the game?");
  await expect(box).toContainText("Jump to");
  await shot(page, "settings-game");
  await box.getByRole("button", { name: "Crosshair & config" }).click();
  await expect(page.locator("#pc-tab-crosshair")).toBeVisible();
  await openPage(page, "settings");
  await page.locator('.settings-nav [data-part="game"]').click();
  await page.locator("[data-settings-elsewhere]").getByRole("button", { name: "Rules" }).click();
  await expect(page.getByRole("heading", { name: "Rules", level: 2 }).first()).toBeVisible();
  expect(errors).toEqual([]);
});
