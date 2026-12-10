// The share dialog (src/share): preview first, then save, copy, Discord (asked first), post links
// and pictures of a part of the page, with every request faked (share.config.ts).
import { expect, test, type Page, type Route } from "@playwright/test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { open as openApp } from "./app-fakes";

const DOT = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";
type Posted = [string, Record<string, any>];
type Opts = { discord?: boolean; sheet?: boolean; hidden?: number; slow?: number; name?: string | null };

/** A real card picture when LS_SHARE_CARDS has one (for the screenshots), else a dot. */
function picture(c: { template: string; size?: string }) {
  const dir = process.env.LS_SHARE_CARDS;
  const size = c.size && c.size !== "wide" ? `-${c.size}` : "";
  for (const name of [`${c.template}${size}.png`, `${c.template}.png`]) {
    if (dir && existsSync(join(dir, name))) return readFileSync(join(dir, name)).toString("base64");
  }
  return DOT;
}

async function open(page: Page, o: Opts = {}) {
  const posts: Posted[] = [];
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const state = { discord: !!o.discord };
  await page.route((u) => u.pathname.startsWith("/api/"), async (r: Route) => {
    const path = new URL(r.request().url()).pathname;
    const body = r.request().method() === "POST" ? r.request().postDataJSON() : null;
    if (body) posts.push([path, body]);
    if (o.slow && path !== "/api/cards/render" && path !== "/api/cards") await new Promise((d) => setTimeout(d, o.slow));
    switch (path) {
      case "/api/cards":
        return r.fulfill({ json: { templates: [], name: o.name === undefined ? "Viper" : o.name, discord: state.discord, share_sheet: !!o.sheet } });
      case "/api/cards/render": {
        const c = body as { template: string; size?: string };
        return r.fulfill({ json: { png: picture(c), width: 1200, height: 675, hidden: o.hidden ?? 0, file: `loner-strike-${c.template}.png` } });
      }
      case "/api/cards/save":
        return r.fulfill({ json: { ok: true, message: "Saved loner-strike-match-de_dust2.png." } });
      case "/api/cards/copy":
        return r.fulfill({ json: { ok: true, message: "Copied the picture. Paste it into a post or a chat." } });
      case "/api/cards/os-share":
        return r.fulfill({ json: { ok: true } });
      case "/api/cards/discord/hook": {
        const url = String(body?.url ?? "");
        if (url && !url.startsWith("https://discord.com/api/webhooks/")) return r.fulfill({ json: { error: "That isn't a Discord webhook link." } });
        state.discord = !!url;
        return r.fulfill({ json: { ok: true, discord: state.discord, message: url ? "Saved. Cards go to that channel when you press Post to Discord." : "Removed the Discord webhook." } });
      }
      case "/api/cards/discord/post":
        return r.fulfill({ json: { ok: true, message: "Posted to Discord." } });
      case "/api/app/open-url":
        return r.fulfill({ json: { ok: true } });
    }
    return r.fulfill({ json: {} });
  });
  await page.goto("/share-dev.html");
  await expect(page.getByRole("heading", { name: "Share cards" })).toBeVisible();
  return { posts, errors };
}

const dialog = (page: Page) => page.getByRole("dialog");
const renders = (posts: Posted[]) => posts.filter(([p]) => p === "/api/cards/render").map(([, b]) => b);
const shot = async (page: Page, name: string) => {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/share-${name}-${page.viewportSize()!.width}.png` });
};

async function openCard(page: Page, name: string) {
  await page.getByRole("button", { name: `Share ${name}`, exact: true }).click();
  await expect(dialog(page).getByRole("img", { name: "Preview of the card" })).toBeVisible();
}

test("a card is previewed before anything else, with the privacy note", async ({ page }) => {
  const { posts, errors } = await open(page, { hidden: 2 });
  await openCard(page, "match");
  const first = renders(posts)[0];
  expect(first).toMatchObject({ template: "match", size: "wide", show_name: true });
  expect(first.data.map).toBe("de_dust2");
  await expect(dialog(page)).toContainText("Only what's on the card is shared. Nothing is posted until you press a button.");
  await expect(dialog(page)).toContainText("2 private details were left out");
  // nothing went anywhere just by opening it
  expect(posts.map(([p]) => p).filter((p) => p !== "/api/cards/render")).toEqual([]);
  await shot(page, "dialog-match");
  expect(errors).toEqual([]);
});

test("size, caption and the name switch change the preview", async ({ page }) => {
  const { posts } = await open(page);
  await openCard(page, "season");
  await dialog(page).getByRole("button", { name: "Square" }).click();
  await expect.poll(() => renders(posts).at(-1)?.size).toBe("square");
  await dialog(page).getByLabel("Caption").fill("Champions!");
  await expect.poll(() => renders(posts).at(-1)?.caption).toBe("Champions!");
  const sw = dialog(page).getByRole("switch", { name: "Show my in-game name (Viper)" });
  await expect(sw).toHaveAttribute("aria-checked", "true");
  await sw.click();
  await expect.poll(() => renders(posts).at(-1)?.show_name).toBe(false);
  expect(await page.evaluate(() => localStorage.getItem("ls-share-show-name"))).toBe("0");
  await shot(page, "dialog-season-square");
  // remembered next time
  await dialog(page).getByRole("button", { name: "Close" }).last().click();
  await openCard(page, "skin");
  await expect(dialog(page).getByRole("switch")).toHaveAttribute("aria-checked", "false");
  expect(renders(posts).at(-1)?.show_name).toBe(false);
});

test("save and copy send the card, with busy labels", async ({ page }) => {
  const { posts } = await open(page, { slow: 600 });
  await openCard(page, "match");
  await dialog(page).getByRole("button", { name: "Save picture" }).click();
  await expect(dialog(page).getByRole("button", { name: "Saving…" })).toBeVisible();
  await expect(page.getByText("Saved loner-strike-match-de_dust2.png.")).toBeVisible();
  const saved = posts.find(([p]) => p === "/api/cards/save")![1];
  expect(saved).toMatchObject({ template: "match", size: "wide" });
  await dialog(page).getByRole("button", { name: "Copy picture" }).click();
  await expect(dialog(page).getByRole("button", { name: "Copying…" })).toBeVisible();
  await expect(page.getByText("Copied the picture.")).toBeVisible();
  expect(posts.some(([p, b]) => p === "/api/cards/copy" && b.template === "match")).toBe(true);
});

test("Discord: set the webhook, then post only after saying yes", async ({ page }) => {
  const { posts } = await open(page);
  await openCard(page, "forum");
  await dialog(page).getByRole("button", { name: "Post to Discord" }).click();
  const field = dialog(page).getByLabel("Discord webhook");
  await field.fill("https://example.com/nope");
  await dialog(page).getByRole("button", { name: "Save webhook" }).click();
  await expect(dialog(page)).toContainText("That isn't a Discord webhook link.");
  await field.fill("https://discord.com/api/webhooks/123/abcdefghijklmnopqrstuvwxyz");
  await dialog(page).getByRole("button", { name: "Save webhook" }).click();
  await expect(page.getByText("Saved. Cards go to that channel")).toBeVisible();
  await shot(page, "dialog-forum-discord-ready");
  // no: nothing posted
  await dialog(page).getByRole("button", { name: "Post to Discord" }).click();
  const ask = page.getByRole("alertdialog").or(page.getByRole("dialog").filter({ hasText: "Post this card to your Discord channel?" })).last();
  await expect(ask).toContainText("Post this card to your Discord channel?");
  await shot(page, "dialog-discord-ask");
  await ask.getByRole("button", { name: /cancel|no/i }).click();
  expect(posts.some(([p]) => p === "/api/cards/discord/post")).toBe(false);
  // yes, with a message
  await dialog(page).first().getByRole("button", { name: "Post to Discord" }).click();
  const ask2 = page.getByRole("alertdialog").or(page.getByRole("dialog").filter({ hasText: "Post this card to your Discord channel?" })).last();
  await ask2.getByRole("textbox").fill("look at this thread lol");
  await ask2.getByRole("button", { name: "Post", exact: true }).click();
  await expect(page.getByText("Posted to Discord.")).toBeVisible();
  const post = posts.find(([p]) => p === "/api/cards/discord/post")![1];
  expect(post.message).toBe("look at this thread lol");
  expect(post.card).toMatchObject({ template: "forum" });
});

test("post links copy the picture, then open the site with the caption", async ({ page }) => {
  const { posts } = await open(page);
  await openCard(page, "highlight");
  await dialog(page).getByLabel("Caption").fill("ACE on inferno");
  for (const [site, host] of [["X", "https://x.com/intent/tweet?text=ACE%20on%20inferno&hashtags=LonerStrike%2CCounterStrike"], ["Reddit", "https://www.reddit.com/submit?type=IMAGE&title=ACE%20on%20inferno%20%23LonerStrike%20%23CounterStrike"], ["Bluesky", "https://bsky.app/intent/compose?text=ACE%20on%20inferno%20%23LonerStrike%20%23CounterStrike"]]) {
    const before = posts.length;
    await dialog(page).getByRole("button", { name: site, exact: true }).click();
    await expect.poll(() => posts.slice(before).map(([p]) => p)).toEqual(expect.arrayContaining(["/api/cards/copy", "/api/app/open-url"]));
    const opened = posts.slice(before).find(([p]) => p === "/api/app/open-url")![1];
    expect(opened.url).toBe(host);
  }
  await expect(page.getByText("The picture is on your clipboard: paste it into the post.").first()).toBeVisible();
});

test("the share sheet only where the system has one", async ({ page }) => {
  let r = await open(page, { sheet: false });
  await openCard(page, "squad");
  await expect(dialog(page).getByRole("button", { name: "Share…" })).toHaveCount(0);
  await page.close();
  const p2 = await page.context().newPage();
  r = await open(p2, { sheet: true });
  await openCard(p2, "squad");
  await p2.getByRole("dialog").getByRole("button", { name: "Share…" }).click();
  await expect.poll(() => r.posts.find(([p]) => p === "/api/cards/os-share")?.[1]?.card?.template).toBe("squad");
});

test("a picture of a panel, and of a whole scrolling clan site", async ({ page }) => {
  const { posts, errors } = await open(page);
  await page.getByRole("button", { name: "Share panel" }).click();
  await expect(dialog(page).getByRole("img", { name: "Preview of the card" })).toBeVisible();
  const panel = renders(posts).at(-1)!;
  expect(panel.template).toBe("screenshot");
  expect(Buffer.from(panel.images.main, "base64").subarray(0, 4).toString("hex")).toBe("89504e47");
  await dialog(page).getByRole("button", { name: "Close" }).last().click();
  await page.getByRole("button", { name: "Share clan site" }).click();
  await expect(dialog(page).getByRole("img", { name: "Preview of the card" })).toBeVisible();
  const site = renders(posts).at(-1)!;
  expect(site).toMatchObject({ template: "clan_site", size: "tall" });
  expect(site.data).toMatchObject({ url: "www.badhabits-clan.net", mode: "full" });
  // all of it, not just the 240 px that shows
  const png = Buffer.from(site.images.main, "base64");
  expect(png.readUInt32BE(20)).toBeGreaterThan(240 * 3);
  await expect(dialog(page).getByRole("button", { name: "Whole page" })).toHaveAttribute("aria-pressed", "true");
  expect(errors).toEqual([]);
});

test("every template opens", async ({ page }) => {
  const { posts, errors } = await open(page);
  const names = await page.locator("[data-card]").evaluateAll((els) => els.map((e) => e.getAttribute("data-card")!));
  expect(names.length).toBeGreaterThanOrEqual(25);
  for (const name of names) {
    await openCard(page, name);
    expect(renders(posts).at(-1)?.template).toBeTruthy();
    if (["clan_site", "irc", "news", "story", "trophy_cabinet", "verdict"].includes(name)) await shot(page, `dialog-${name}`);
    await dialog(page).getByRole("button", { name: "Close" }).last().click();
    await expect(dialog(page)).toHaveCount(0);
  }
  expect(errors).toEqual([]);
});

// ---- the app's own pages ----------------------------------------------------------------------

const row = (rank: number, name: string, k: number, auth: string) => ({ pos: rank, rank, name, auth, steam: true, k, d: 100, kd: k / 100, hs: 40, hs_pct: 33, acc: 21, shots: 900, hits: 200, dmg: 9000, tk: 0, time: 7200, body: { head: 40, chest: 90, stomach: 30, arms: 20, legs: 20 }, bomb: { planted: 1, exploded: 0, defused: 1, defusing: 2 } });

test("Stats: the ranks card is made from the table's rows, never a picture with Steam IDs", async ({ page }) => {
  const posts: [string, Record<string, unknown>][] = [];
  const stats = { players: [row(1, "Viper", 812, "STEAM_0:1:111"), row(2, "Moose", 540, "STEAM_0:0:222")], bots_hidden: 0, updated: 0, reset_pending: false, csx: false, rank_by: 1, online: true, has_file: true };
  const { errors } = await openApp(page, {
    section: "stats",
    posts,
    answers: {
      "/api/community": { settings: { filter: "off", words: [], chatlog: true, reports: true, stats_bots: false }, gags: [], now: 0, open_reports: 0, plugin: true, dedicated: false },
      "/api/community/stats": stats,
      "/api/cards": { templates: [], name: "Viper", discord: false, share_sheet: false },
      "/api/cards/render": { png: DOT, width: 1200, height: 675, hidden: 0, file: "loner-strike-stats.png" },
    },
  });
  await page.getByRole("button", { name: "Share a card of this" }).first().click();
  await expect(page.getByRole("dialog").getByRole("img", { name: "Preview of the card" })).toBeVisible();
  const card = posts.find(([p]) => p === "/api/cards/render")![1] as { template: string; images?: object; data: { rows: { label: string; value: string }[] } };
  expect(card.template).toBe("stats");
  expect(card.images).toBeUndefined();
  expect(card.data.rows.map((r) => r.label)).toEqual(["#1  Viper", "#2  Moose"]);
  expect(JSON.stringify(card)).not.toContain("STEAM_");
  await shot(page, "stats-ranks");
  expect(errors).toEqual([]);
});

test("a picture of a page says it isn't filtered (no claim about left-out details)", async ({ page }) => {
  await open(page, { hidden: 3 });
  await page.getByRole("button", { name: "Share panel" }).click();
  await expect(dialog(page).getByRole("img", { name: "Preview of the card" })).toBeVisible();
  await expect(dialog(page)).toContainText("private details in a picture of a page aren't filtered");
  await expect(dialog(page)).not.toContainText("were left out");
  await dialog(page).getByRole("button", { name: "Close" }).last().click();
  // a card made of data says what was left out
  await openCard(page, "match");
  await expect(dialog(page)).toContainText("3 private details were left out");
  await expect(dialog(page)).not.toContainText("aren't filtered");
});
