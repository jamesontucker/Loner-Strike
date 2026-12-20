// Bots' list by who's talking (ux-a-120, the UX audit's P4): How they play, What bots say, What
// you say to them, Who they are; Quick play's "Voice: …" and "AI Conversation: …" open their own part.
//   npx playwright test -c tests/bots.config.ts bots-groups      (LS_SHOTS=<folder>: pictures)
import { expect, test, type Page } from "@playwright/test";
import { ai, voice } from "./app-fakes";
import { app, shot } from "./ux-a-fakes";

test.beforeEach(() => test.setTimeout(60_000));

const list = (page: Page) => page.locator(".bots-nav .settings-nav");
const groupItems = (page: Page, head: string) =>
  list(page).locator(".settings-nav-group").filter({ has: page.locator(".settings-nav-head", { hasText: new RegExp(`^${head}$`, "i") }) }).locator(".settings-nav-item");
const open = (page: Page, section = "play") => app(page, section, { idle: true, own: { "/api/smartchat": ai(false), "/api/playvoice": voice(false) } });

test("the list's groups, and what's in each", async ({ page }) => {
  const { errors } = await open(page, "bots");
  await expect(list(page).locator(".settings-nav-head")).toHaveText([/How they play/i, /What bots say/i, /What you say to them/i, /Who they are/i]);
  await expect(groupItems(page, "What bots say")).toHaveText(["Talking", "AI Conversation", "Bot voices", "Mic spammers"]);
  await expect(groupItems(page, "What you say to them")).toHaveText(["Talk to the bots", "What you can tell the bots", "How bots respond"]);
  await expect(groupItems(page, "Who they are")).toHaveText(["Bot people ›", "Bot chat ›", "Memory"]);
  await expect(groupItems(page, "How they play").filter({ hasText: "Talking" })).toHaveCount(0);
  await shot(page, "bots-list");
  // the AI & voice tab's blocks in the list's order: what bots say first
  await list(page).locator('[data-part="ai:chat"]').click();
  const order = await page.locator(".bots-view [data-ai]").evaluateAll((els) => els.map((e) => (e as HTMLElement).dataset.ai));
  expect(order).toEqual(["chat", "voices", "voice", "commands", "respond"]);
  // Who they are: Bot people and Bot chat are their own pages
  await list(page).locator('[data-part="go:tools:people"]').click();
  await expect(page.getByRole("heading", { name: "Bot people" }).first()).toBeVisible();
  expect(errors).toEqual([]);
});

test("Quick play's AI Conversation link opens AI Conversation, and Voice opens Talk to the bots", async ({ page }) => {
  await open(page);
  await page.locator(".content .bot-talk").getByRole("button", { name: /AI Conversation: off/ }).click();
  await expect(list(page).locator('[data-part="ai:chat"]')).toHaveAttribute("aria-current", "page");
  await expect(page.locator('.bots-view [data-ai="chat"]')).toBeInViewport();
  await shot(page, "ai-link-landed");
  await page.locator(".sidebar").getByRole("button", { name: /^\s*Quick play/ }).click();
  await page.locator(".content .bot-talk").getByRole("button", { name: /Voice: off/ }).click();
  await expect(list(page).locator('[data-part="ai:voice"]')).toHaveAttribute("aria-current", "page");
  await page.waitForTimeout(1200);
  const top = await page.locator('.bots-view [data-ai="voice"]').evaluate((e) => e.getBoundingClientRect().top - document.querySelector(".content")!.getBoundingClientRect().top);
  expect(top, "Talk to the bots at the top of the page").toBeLessThan(120);
  await shot(page, "voice-link-landed");
});

test("a bot voices reply without its parts says it couldn't load, and the page stays", async ({ page }) => {
  // (the poll read the reply's parts before the block did: the whole Bots page crashed, r61's U-102)
  const { errors } = await app(page, "bots", { idle: true, own: { "/api/smartchat": ai(false), "/api/playvoice": voice(false), "/api/botvoice": { error: "The app couldn't read that." } } });
  await list(page).locator('[data-part="ai:voices"]').click();
  await expect(page.locator("[data-bots-tab]")).toHaveAttribute("data-bots-tab", "ai");
  await expect(page.locator('.bots-view [data-ai="voices"]')).toContainText("Couldn't");
  await page.waitForTimeout(4500);
  await expect(page.locator("[data-bots-tab]")).toHaveAttribute("data-bots-tab", "ai");
  expect(errors).toEqual([]);
});
