// The Career Clan tab (views/career/ClanTab.tsx, mockup v5 17-clan): the crest on the wall, the
// editor, the tag on the names, the logo on your players. Every request is faked.
// LS_SHOTS=<folder>: also takes pictures (1440, 1024 and the phone).
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerMenuItem } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = (page: Page, name: string) => picture(page, `career-clan-${name}`);
const clanOverflow = (page: Page) => page.evaluate(() => [...document.querySelectorAll(".clan2 *")].filter((e) => e.getBoundingClientRect().right > window.innerWidth + 1 && !e.closest(".clan2-wall")).map((e) => String(e.className || e.tagName)).slice(0, 6));

/** the mockup's crest: the lamp on a blue shield */
const LAMP = { sh: 0, pat: 1, sym: 0, c1: "#24395c", c2: "#1a2740", c3: "#d9cf8d" };

/** Career's answers for one open career: /clan merges what it's sent, /crest keeps the clan */
function career(logo: unknown = LAMP) {
  const v = fixture("fresh");
  v.career.clan.logo = logo;
  v.crests = [];
  const posts: [string, Record<string, unknown>][] = [];
  return {
    posts,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      if (post) posts.push([path, body as Record<string, unknown>]);
      if (path === "/api/career") return fixture("list");
      if (path.endsWith("/clan")) {
        Object.assign(v.career.clan, body as object);
        if ((body as { name?: string }).name) v.career.name = (body as { name: string }).name;
        return structuredClone(v);
      }
      if (path.endsWith("/crest")) {
        v.crests = [...new Set([...v.crests, (body as { clan: string }).clan])];
        return { ok: true, crests: v.crests };
      }
      return structuredClone(v);
    },
  };
}

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => (localStorage.setItem("ls.career.inside", "1"), localStorage.setItem("ls.career.tab", "clan")));
});

const clanPosts = (c: ReturnType<typeof career>) => c.posts.filter(([p]) => p.endsWith("/clan")).map(([, b]) => b);
const crestPosts = (c: ReturnType<typeof career>) => c.posts.filter(([p]) => p.endsWith("/crest")).map(([, b]) => b);

test("the Clan tab: the wall, the editor, the pictures", async ({ page }) => {
  const c = career();
  const { errors } = await open(page, { section: "career", handle: c.handle });
  const tab = page.locator(".clan2");
  await expect(tab).toBeVisible();
  await expect(careerMenuItem(page, "Clan")).toHaveAttribute("data-open", "true");
  await expect(tab.getByLabel("Clan name")).toHaveValue("Basement Heroes");
  await expect(tab.getByLabel("Tag", { exact: true })).toHaveValue("bH");
  await expect(tab.getByRole("group", { name: "Symbol", exact: true }).getByRole("button")).toHaveCount(18);
  await expect(tab.getByRole("group", { name: "Shape" }).getByRole("button")).toHaveCount(8);
  await expect(tab.getByRole("group", { name: "Pattern" }).getByRole("button")).toHaveCount(8);
  await expect(tab.getByRole("group", { name: "Main color" }).getByRole("button")).toHaveCount(12);
  await expect(tab.getByRole("group", { name: "Symbol", exact: true }).getByRole("button", { name: "lamp" })).toHaveAttribute("aria-pressed", "true");
  await expect(tab.getByRole("group", { name: "Main color" }).getByRole("button", { name: "#24395c" })).toHaveAttribute("aria-pressed", "true");
  // the scoreboard: you and your four, tagged the way you wear it
  await expect(tab.locator(".clan2-board > div:not(.clan2-h) > span:first-child")).toHaveText(["[bH]You", "[bH]Leek", "[bH]Nap", "[bH]Celery", "[bH]Squishy"]);
  // (a scoreboard at the start of a match: no made-up scores; no roadmap box; the logo switch is there, off)
  await expect(tab.locator(".clan2-board > div:not(.clan2-h) > span:last-child")).toHaveText(["0", "0", "0", "0", "0"]);
  await expect(tab).not.toContainText("Logo editor");
  await expect(tab.getByRole("switch", { name: "Logo on your players" })).toHaveAttribute("aria-checked", "false");
  await expect(tab.getByRole("group", { name: "How you wear the tag" }).getByRole("button")).toHaveText(["[bH]Leek", "bH|Leek", "-=bH=-Leek", "bH.Leek", "{bH}Leek", "~bH~Leek"]);
  // every clan's crest picture is written once (none were there)
  await expect.poll(() => crestPosts(c).length).toBe(1 + fixture("fresh").career.others.length);
  const png = String(crestPosts(c)[0].png);
  expect(Buffer.from(png, "base64").subarray(1, 4).toString()).toBe("PNG");
  expect(Buffer.from(png, "base64").readUInt32BE(16)).toBe(512);
  expect(await clanOverflow(page)).toEqual([]);
  await page.waitForTimeout(300);
  await shot(page, "tab");
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(tab.locator(".clan2-wall")).toBeVisible();
  await page.waitForTimeout(300);
  await shot(page, "tab");
  // (nothing of the tab's past the window's edge; the shell's top bar is the shell's)
  expect(await clanOverflow(page)).toEqual([]);
  expect(errors).toEqual([]);
});

test("the editor changes the crest everywhere, Surprise me, and it saves with the logo", async ({ page }) => {
  const c = career();
  await open(page, { section: "career", handle: c.handle });
  const tab = page.locator(".clan2");
  const banner = tab.locator(".clan2-banner");
  const before = await banner.innerHTML();
  await tab.getByRole("group", { name: "Shape" }).getByRole("button", { name: "Shape 2" }).click();
  await expect(tab.getByRole("group", { name: "Shape" }).getByRole("button", { name: "Shape 2" })).toHaveAttribute("aria-pressed", "true");
  await tab.getByRole("group", { name: "Main color" }).getByRole("button", { name: "#c2452d" }).click();
  // the spray, the banner, the jersey and the small crest all show it
  for (const part of [".clan2-spray", ".clan2-banner", ".clan2-patch", ".clan2-now"]) expect(await tab.locator(part).innerHTML()).toContain("#c2452d");
  expect(await banner.innerHTML()).not.toBe(before);
  // (the pattern buttons show the new main color too)
  expect(await tab.getByRole("group", { name: "Pattern" }).innerHTML()).toContain("#c2452d");
  await expect.poll(() => clanPosts(c).length).toBe(1);
  expect(clanPosts(c)[0]).toEqual({ logo: { ...LAMP, sh: 1, c1: "#c2452d" } });
  // your crest picture goes with the save
  await expect.poll(() => crestPosts(c).filter((b) => b.clan === "bh").length).toBeGreaterThanOrEqual(2);
  await expect(tab.getByRole("status")).toHaveText("Saved");
  // Surprise me: a new crest, saved
  const was = await tab.locator(".clan2-spray").innerHTML();
  let changed = false;
  for (let i = 0; i < 5 && !changed; i++) {
    await tab.getByRole("button", { name: "Surprise me" }).click();
    changed = (await tab.locator(".clan2-spray").innerHTML()) !== was;
  }
  expect(changed).toBe(true);
  await expect.poll(() => clanPosts(c).length).toBe(2);
  const logo = clanPosts(c)[1].logo as Record<string, unknown>;
  expect(Object.keys(logo).sort()).toEqual(["c1", "c2", "c3", "pat", "sh", "sym"]);
});

test("a crest change made just before leaving the tab is still saved (R-045)", async ({ page }) => {
  const c = career();
  await open(page, { section: "career", handle: c.handle });
  const tab = page.locator(".clan2");
  await tab.getByRole("group", { name: "Shape" }).getByRole("button", { name: "Shape 2" }).click();
  // (away at once, inside the editor's half-second wait)
  await careerMenuItem(page, "Home").click();
  await expect(tab).toHaveCount(0);
  await expect.poll(() => clanPosts(c).length).toBe(1);
  expect(clanPosts(c)[0]).toEqual({ logo: { ...LAMP, sh: 1 } });
});

test("a clan edit saved as the tab closes never shows over the career opened next (S-033)", async ({ page }) => {
  const c = career();
  const ns = () => {
    const v = fixture("after-match");
    v.career.id = "c-20430-2";
    v.career.clan.name = "Night Shift";
    v.career.clan.tag = "NS";
    return v;
  };
  const handle = (path: string, post: boolean, body: unknown) => (path === "/api/career" ? fixture("rooms-list") : path === "/api/career/c-20430-2" ? ns() : c.handle(path, post, body));
  // (the clan save answers late: after the other career is open)
  await open(page, { section: "career", handle, slow: { "/api/career/c-20430-1/clan": 1500 } });
  const tab = page.locator(".clan2");
  await tab.getByRole("group", { name: "Shape" }).getByRole("button", { name: "Shape 2" }).click();
  // (to another career at once, inside the editor's half-second wait: saved as the tab closes)
  await page.locator(".career-menu-who").click();
  await page.locator(".rooms-car").filter({ hasText: "Night Shift" }).getByRole("button", { name: "Open", exact: true }).click();
  await expect(page.locator(".career-menu-who")).toContainText("Night Shift");
  await expect.poll(() => clanPosts(c).length).toBe(1);
  // (past the save's reply: still the career opened)
  await page.waitForTimeout(2000);
  await expect(page.locator(".career-menu-who")).toContainText("Night Shift");
});

test("how you wear the tag: the names show it, and it saves", async ({ page }) => {
  const c = career();
  await open(page, { section: "career", handle: c.handle });
  const tab = page.locator(".clan2");
  await tab.getByRole("button", { name: "-=bH=-Leek" }).click();
  await expect(tab.getByRole("button", { name: "-=bH=-Leek" })).toHaveAttribute("aria-pressed", "true");
  await expect(tab.locator(".clan2-board > div:not(.clan2-h) > span:first-child").first()).toHaveText("-=bH=-You");
  await expect.poll(() => clanPosts(c)).toEqual([{ tagStyle: "-=tag=-" }]);
  // a new tag: everywhere on the wall, saved, and the crest picture again
  await tab.getByLabel("Tag", { exact: true }).fill("BH2");
  await expect(tab.locator(".clan2-board")).toContainText("-=BH2=-Leek");
  await expect(tab.locator(".clan2-banner text")).toHaveText("BH2");
  await tab.getByLabel("Tag", { exact: true }).press("Enter");
  await expect.poll(() => clanPosts(c)[1]).toEqual({ name: "Basement Heroes", tag: "BH2" });
  await expect(page.locator(".career-top, .career").first()).toContainText("Basement Heroes");
});

test("the logo on your players: the vest shows it, and it saves", async ({ page }) => {
  const c = career();
  await open(page, { section: "career", handle: c.handle });
  const tab = page.locator(".clan2");
  const sw = tab.getByRole("switch", { name: "Logo on your players" });
  await expect(sw).toHaveAttribute("aria-checked", "false");
  expect(await tab.locator(".clan2-vest").innerHTML()).not.toContain("clipPath");
  await expect(tab.locator(".clan2-wearlogo")).toContainText("game's own models");
  await sw.click();
  await expect(sw).toHaveAttribute("aria-checked", "true");
  expect(await tab.locator(".clan2-vest").innerHTML()).toContain("clipPath");
  await expect(tab.locator(".clan2-wearlogo")).toContainText("wear the crest");
  await expect.poll(() => clanPosts(c)).toEqual([{ logoOnPlayers: true }]);
  // (no jerseys yet: the tab says so; the night only patches the models with them)
  await expect(tab.locator('[data-needs="jerseys"]')).toContainText("Needs jerseys");
});

test("the logo on your players: no jerseys note once the clan wears jerseys", async ({ page }) => {
  const c = career();
  const v = fixture("more-custom");
  const handle = (path: string, post: boolean, body: unknown) => {
    const r = c.handle(path, post, body) as Record<string, unknown> | undefined;
    // (a Custom world: jerseys are free)
    return r && typeof r === "object" && "career" in r ? { ...r, more: v.more } : r;
  };
  await open(page, { section: "career", handle });
  const tab = page.locator(".clan2");
  await tab.getByRole("switch", { name: "Logo on your players" }).click();
  await expect(tab.locator(".clan2-wearlogo")).toContainText("wear the crest");
  await expect(tab.locator('[data-needs="jerseys"]')).toHaveCount(0);
});

test("the Clan tab links to Skin Studio", async ({ page }) => {
  const c = career();
  await open(page, { section: "career", handle: c.handle });
  const link = page.locator("[data-skin-studio-link]");
  await expect(link).toContainText("Skin Studio");
  await link.getByRole("button", { name: "Open Skin Studio" }).click();
  await expect.poll(() => page.evaluate(() => localStorage.getItem("ls.section"))).toContain("tools");
});
