// ui-sidenav-120: one list down the left (SideNav.tsx) on the pages with many parts: Settings,
// Bots, Rules, Rotation & extras, Sounds, Bot people and a server's page. Headings are titles (a
// rule beside them, no pointer, more room above than between items); the open item is lit; in a
// narrow window the list is a select with the headings as optgroups. The whole fake app behind
// it (fake-app/fake-api.ts):   npx playwright test -c tests/bots.config.ts side-nav
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { ai, open, voice } from "./app-fakes";
import { answer, resetFake } from "./fake-app/fake-api";

const here = dirname(fileURLToPath(import.meta.url));
const fx = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "botchat", `${name}.json`), "utf8"));

async function app(page: Page, section: string, saved: Record<string, string> = {}) {
  resetFake();
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/thumb/**", (r) => r.fulfill({ status: 404 }));
  await page.route((u) => u.pathname.startsWith("/api/"), async (r) => {
    const req = r.request();
    const url = new URL(req.url());
    const post = req.method() === "POST";
    const body = post ? (req.postDataJSON() as Record<string, unknown> | null) : null;
    const p = url.pathname;
    if (p === "/api/tools/people") return r.fulfill({ json: fx("people-status") });
    if (p === "/api/tools/people/hobby-words") return r.fulfill({ json: fx("hobby-words-en") });
    if (p === "/api/tools/people/hobby-uses") return r.fulfill({ json: fx("hobby-uses-wow") });
    if (p === "/api/tools/people/check") return r.fulfill({ json: { problems: [], who: [] } });
    const target = (await req.headerValue("x-target")) || null;
    return r.fulfill({ json: answer(p, post, body, target === "local" ? null : target) ?? {} });
  });
  await page.addInitScript(([s, saved]) => {
    if (sessionStorage.getItem("ls-test-init")) return;
    sessionStorage.setItem("ls-test-init", "1");
    localStorage.setItem("ls.section", s);
    localStorage.setItem("ls-seen-version", "2.0.0");
    localStorage.setItem("ls.navMoved", "done");
    for (const [k, v] of Object.entries(saved)) localStorage.setItem(k, v);
  }, [section, saved] as const);
  await page.goto("/");
  await expect(page.locator(".shell")).toBeVisible();
  return { errors };
}
const nav = (page: Page, cls: string) => page.locator(`.${cls} .settings-nav`);
const heads = (page: Page, cls: string) => nav(page, cls).locator(".settings-nav-head");
const items = (page: Page, cls: string) => nav(page, cls).locator(".settings-nav-item:not(.settings-nav-sub)");
const on = (page: Page, cls: string) => nav(page, cls).locator('.settings-nav-item[aria-current="page"]');

test("the headings are titles: a rule to the edge, small spaced caps, no pointer, more room above than between items", async ({ page }) => {
  const { errors } = await app(page, "settings");
  const head = heads(page, "app-settings").first();
  await expect(head).toHaveText("General");
  const look = await head.evaluate((h) => {
    const s = getComputedStyle(h);
    const rule = getComputedStyle(h, "::after");
    const box = h.getBoundingClientRect();
    const group = h.parentElement!.getBoundingClientRect();
    return { transform: s.textTransform, spacing: parseFloat(s.letterSpacing), size: parseFloat(s.fontSize), pointer: s.pointerEvents, cursor: s.cursor, rule: rule.content, ruleH: rule.height, wide: box.width / group.width };
  });
  expect(look).toMatchObject({ transform: "uppercase", pointer: "none", cursor: "default", rule: '""', ruleH: "1px" });
  expect(look.spacing).toBeGreaterThan(1);
  expect(look.wide).toBeGreaterThan(0.9);
  const item = await items(page, "app-settings").first().evaluate((b) => parseFloat(getComputedStyle(b).fontSize));
  expect(look.size).toBeLessThan(item);
  // more room above the second group's heading than between two items
  const gap = await nav(page, "app-settings").evaluate((n) => {
    const g = n.querySelectorAll(".settings-nav-group");
    const lastItem = g[0].querySelectorAll("button");
    const a = lastItem[lastItem.length - 1].getBoundingClientRect().bottom;
    const b = g[1].querySelector(".settings-nav-head")!.getBoundingClientRect().top;
    const i = lastItem[1].getBoundingClientRect().top - lastItem[0].getBoundingClientRect().bottom;
    return { above: b - a, between: i };
  });
  expect(gap.above).toBeGreaterThan(gap.between + 8);
  expect(errors).toEqual([]);
});

test("Settings: the same list; a narrow window has the select with its groups", async ({ page }) => {
  const { errors } = await app(page, "settings");
  await items(page, "app-settings").filter({ hasText: "Overlay" }).click();
  await expect(on(page, "app-settings")).toContainText("Overlay");
  await page.setViewportSize({ width: 820, height: 900 });
  const pick = page.locator(".app-settings .settings-nav-select select");
  await expect(nav(page, "app-settings")).toBeHidden();
  await expect(pick.locator("optgroup").first()).toHaveAttribute("label", "General");
  await pick.selectOption("about");
  await expect(pick).toHaveValue("about");
  expect(errors).toEqual([]);
});

test("Bots: its groups, AI & voice's blocks and Memory in one list; a block opens its tab", async ({ page }) => {
  // (Bots' own fakes: AI & voice's answers)
  const { errors } = await open(page, { voice: voice(true), ai: ai(true) });
  // (grouped by who's talking, ux-a-120)
  await expect(heads(page, "bots-nav")).toHaveText(["How they play", "What bots say", "What you say to them", "Who they are"]);
  await expect(on(page, "bots-nav")).toHaveText("Difficulty & style");
  await items(page, "bots-nav").filter({ hasText: /^Bot voices$/ }).click();
  await expect(page.locator("[data-bots-tab]")).toHaveAttribute("data-bots-tab", "ai");
  await expect(on(page, "bots-nav")).toHaveText("Bot voices");
  await expect(page.locator('[data-ai="voices"]')).toBeInViewport();
  await items(page, "bots-nav").filter({ hasText: /^Memory$/ }).click();
  await expect(page.locator("[data-bots-tab]")).toHaveAttribute("data-bots-tab", "memory");
  // a group of the Bots tab, from Memory: back on Bots at that group
  await items(page, "bots-nav").filter({ hasText: /^Talking$/ }).click();
  await expect(page.locator("[data-bots-tab]")).toHaveAttribute("data-bots-tab", "bots");
  await expect(page.locator('.bots-view section[data-group="talking"]')).toBeInViewport();
  expect(errors).toEqual([]);
});

test("Rules: its sections down the left", async ({ page }) => {
  const { errors } = await app(page, "match");
  await expect(items(page, "rules-nav").first()).toHaveAttribute("aria-current", "page");
  await items(page, "rules-nav").filter({ hasText: "Teams" }).click();
  await expect(on(page, "rules-nav")).toHaveText("Teams");
  expect(errors).toEqual([]);
});

test("Rotation & extras: seven parts in three groups", async ({ page }) => {
  const { errors } = await app(page, "extras");
  await expect(heads(page, "extras-nav")).toHaveText(["Maps", "Chat", "Players"]);
  await expect(items(page, "extras-nav")).toHaveText(["Map rotation", "When it empties", "Fast downloads", "Chat messages", "Chat commands", "Away & ping", "Joins & votes"]);
  await items(page, "extras-nav").filter({ hasText: "Chat messages" }).click();
  await expect(on(page, "extras-nav")).toHaveText("Chat messages");
  await page.setViewportSize({ width: 820, height: 900 });
  const pick = page.locator(".extras-nav .settings-nav-select select");
  await expect(pick.locator("optgroup")).toHaveCount(3);
  await pick.selectOption({ label: "Fast downloads" });
  await expect(pick).toHaveValue("downloads");
  expect(errors).toEqual([]);
});

test("Sounds: its four parts", async ({ page }) => {
  const { errors } = await app(page, "sounds");
  await expect(items(page, "sounds-nav")).toHaveText(["Round-end music", "Quake sounds", "Sound packs", "Your sounds"]);
  await items(page, "sounds-nav").filter({ hasText: "Quake sounds" }).click();
  await expect(on(page, "sounds-nav")).toHaveText("Quake sounds");
  expect(errors).toEqual([]);
});

test("Bot people: who they are, then names and friends", async ({ page }) => {
  const { errors } = await app(page, "tools", { "ls.tools.tool": "people" });
  await expect(heads(page, "people-nav")).toHaveText(["Who they are", "Names & friends"], { timeout: 20_000 });
  await items(page, "people-nav").filter({ hasText: "Named bots" }).click();
  await expect(on(page, "people-nav")).toHaveText("Named bots");
  await expect(page.getByRole("heading", { name: /^Named bots/ })).toBeVisible();
  expect(errors).toEqual([]);
});

test("a server's tab with parts of its own shows them under it, not as a second list", async ({ page }) => {
  const { errors } = await app(page, "servers");
  const side = page.locator("aside");
  if (!(await side.locator(".side-server").first().isVisible().catch(() => false))) await side.locator(".hub-head", { hasText: "Host" }).click();
  await side.locator(".side-server", { hasText: "Surf EU" }).click();
  await nav(page, "server-nav").getByRole("button", { name: "Rotation & extras", exact: true }).click();
  // one list on the page
  await expect(page.locator(".settings-nav")).toHaveCount(1);
  const subs = nav(page, "server-nav").locator(".settings-nav-sub");
  await expect(subs).toHaveText(["Map rotation", "When it empties", "Fast downloads", "Chat messages", "Chat commands", "Away & ping", "Joins & votes"]);
  await subs.filter({ hasText: "Joins & votes" }).click();
  await expect(nav(page, "server-nav").locator('.settings-nav-sub[aria-current="page"]')).toHaveText("Joins & votes");
  await expect(nav(page, "server-nav").getByRole("button", { name: "Rotation & extras", exact: true })).toHaveAttribute("aria-current", "location");
  // Sounds and Rules too; another tab: none
  await nav(page, "server-nav").getByRole("button", { name: "Sounds", exact: true }).click();
  await expect(subs).toHaveText(["Round-end music", "Quake sounds", "Sound packs"]);
  await nav(page, "server-nav").getByRole("button", { name: "Modes", exact: true }).click();
  await expect(subs).toHaveCount(0);
  expect(errors).toEqual([]);
});
