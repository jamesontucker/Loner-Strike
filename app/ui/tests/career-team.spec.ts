// The Career Team tab (views/career/Team.tsx, mockup v5 07-team and 08-kick): the five on the
// stage in 3D (the game's own player models from LS_MODEL_API when it's set), the plates, the
// bench and who's looking for a clan, the side card, swapping (POST /lineup) and kicking (the
// preview, then POST /kick). Every Career request is faked (career.spec.ts's way).
// LS_SHOTS=<folder>: also takes pictures (1440 large, 1024 small, and the phone).
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = async (page: Page, name: string) => {
  await page.mouse.move(2, 2);
  await picture(page, `career-team-${name}`);
};
const tab = (page: Page, name: string) => page.locator(".career-tabs").getByRole("tab", { name });
/** nothing of the Team tab runs past the window's right edge (the shell's top bar is its own) */
const noSideScroll = async (page: Page) => {
  const wide = await page.evaluate(() => [...document.querySelectorAll(".team-tab *")].filter((e) => !e.closest(".team-dlg") && e.getBoundingClientRect().right > window.innerWidth + 1).slice(0, 6).map((e) => `${e.tagName}.${e.className}`));
  if (wide.length) console.log("WIDE", JSON.stringify(wide));
  return wide.length === 0;
};
const MODELS = !!process.env.LS_MODEL_API;
const ID = "c-20430-1";

// (WebGL in headless Chromium: SwiftShader)
test.use({ launchOptions: { args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] } });
test.beforeEach(async ({ page }) => {
  test.setTimeout(120_000);
  page.on("console", (m) => m.type() === "error" && console.log("CONSOLE", m.text().slice(0, 300)));
  await page.addInitScript(() => localStorage.setItem("ls.career.inside", "1"));
});

type V = { career: { players: { id: string; clan: string; bench: boolean; pos: string }[] }; next: { home: string[] }; tryouts: unknown };
/** after the first match, with people looking for a clan (the candidates of a tryouts fixture) */
function team(): V {
  const v = fixture("after-match") as V;
  const t = fixture("own-tryouts") as V;
  v.career.players.push(...t.career.players.filter((p) => p.clan === "trial").slice(0, 5));
  v.tryouts = { ...(t.tryouts as object), signed: 5, ready: true, tag: "bH" };
  return v;
}
const PREVIEW = {
  player: "leek", nights: 2, relieved: [], sub: "ethan", left: 4, need: 4, temper: true, ego: true, sulking: false, clan: "Night Shift", site: "B", plans: ["Rush B", "Split B"],
  dm: { fate: "revenge", mates: [{ id: "squishy", d: -1 }, { id: "nap", d: -1 }] },
  topic: { fate: "revenge", mates: [{ id: "squishy", d: -2 }, { id: "nap", d: -2 }] },
};

function career(start: V, posts: [string, unknown][] = []) {
  let now: unknown = start;
  return {
    posts,
    handle: (path: string, post: boolean, body: unknown) => {
      if (!path.startsWith("/api/career")) return undefined;
      // (crest pictures are written as a career opens: crestFiles.ts, career-clan.spec.ts tests them)
      if (post && !path.endsWith("/crest")) posts.push([path, body]);
      if (path === "/api/career") return fixture("list");
      if (path.endsWith("/kick-preview")) return PREVIEW;
      if (path.endsWith("/kick")) return (now = fixture("kicked")), { ...(now as object), kicked: { player: "leek", fate: "revenge" } };
      if (path.endsWith("/lineup")) {
        const v = structuredClone(now) as V;
        const { a, b } = body as { a: string; b: string };
        const pa = v.career.players.find((p) => p.id === a)!, pb = v.career.players.find((p) => p.id === b)!;
        [pa.bench, pb.bench, pa.pos, pb.pos] = [pb.bench, pa.bench, pb.pos, pa.pos];
        v.next.home = v.next.home.map((id) => (id === a ? b : id === b ? a : id));
        return (now = v);
      }
      if (path.endsWith("/role")) return now;
      return now;
    },
  };
}

async function openTeam(page: Page, c: ReturnType<typeof career>) {
  await open(page, { section: "career", handle: c.handle });
  // (the wall and crates: the player's Half-Life textures from the same tools server)
  await page.route((u) => u.pathname.startsWith("/api/tools/assets/wad/"), async (r) => {
    const api = process.env.LS_MODEL_API;
    const u = new URL(r.request().url());
    const res = api ? await r.fetch({ url: api + u.pathname + u.search }).catch(() => null) : null;
    return res ? r.fulfill({ response: res }) : r.fulfill({ status: 404, body: "" });
  });
  await tab(page, "Team").click();
}

/** waits for the 3D stage and the portraits to be drawn (with the game's models) */
async function drawn(page: Page) {
  if (!MODELS) return;
  await expect(page.locator(".team-stage.drawn")).toBeVisible({ timeout: 90_000 });
  await expect.poll(() => page.locator(".team-under .career-portrait[data-drawn]").count(), { timeout: 90_000 }).toBeGreaterThan(5);
  await page.waitForTimeout(800);
}

test("team: the five on the stage, their plates, the lines between them, the bench and who's looking", async ({ page }) => {
  const c = career(team());
  await openTeam(page, c);
  const men = page.locator(".team-man");
  await expect(men).toHaveCount(5);
  // the mockup's order: support, entry, you (anchor) in the middle, AWPer, lurker
  expect(await men.evaluateAll((b) => b.map((x) => x.getAttribute("aria-label")))).toEqual(["Celery, Support", "Leek, Entry", "You, Anchor", "Nap, AWPer", "Squishy, Lurker"]);
  const plates = page.locator(".team-plate");
  await expect(plates).toHaveCount(5);
  await expect(plates.nth(1)).toContainText("Leek");
  await expect(plates.nth(1)).toContainText("Runs in first. Explains later.");
  await expect(plates.nth(2)).toContainText("Your clan");
  // the lines: real feelings, with the + or -
  await expect(page.locator(".team-wl")).toHaveCount(3);
  await expect(page.locator(".team-wl").first()).toContainText(/[+−]\d/);
  await expect(page.locator(".team-bench")).toContainText("Ethan007");
  await expect(page.locator(".team-lfc .team-pers")).toHaveCount(5);
  await expect(page.locator(".team-sheet")).toContainText("Click someone to see them, swap them, or kick them.");
  await expect(page.getByRole("heading", { name: "Your role" })).toBeVisible();
  await drawn(page);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "stage");
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(500);
  await drawn(page);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "phone");
});

test("team: click someone, then who to swap with: it posts /lineup and the bench comes in", async ({ page }) => {
  const c = career(team());
  await openTeam(page, c);
  await page.locator(".team-bench").getByRole("button", { name: /Ethan007/ }).click();
  const sheet = page.locator(".team-sheet");
  await expect(sheet).toContainText("Ethan007");
  await expect(sheet).toContainText("Now click who to swap with.");
  await page.getByRole("button", { name: "Leek, Entry" }).click();
  await expect.poll(() => c.posts.length).toBe(1);
  expect(c.posts[0]).toEqual([`/api/career/${ID}/lineup`, { a: "ethan", b: "leek" }]);
  await expect(page.getByText("Ethan007 is in for Leek.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Ethan007, Entry" })).toBeVisible();
  await expect(page.locator(".team-bench")).toContainText("Leek");
  // two of the five trade positions
  await page.getByRole("button", { name: "Nap, AWPer" }).click();
  await page.getByRole("button", { name: "Celery, Support" }).click();
  await expect.poll(() => c.posts.length).toBe(2);
  expect(c.posts[1]).toEqual([`/api/career/${ID}/lineup`, { a: "nap", b: "celery" }]);
  await expect(page.getByText("Nap and Celery swapped positions.")).toBeVisible();
  // a candidate opens their card with the tryout actions, no swap
  await page.locator(".team-lfc .team-pers").first().click();
  await expect(sheet.getByRole("button", { name: /Sign/ })).toBeVisible();
  expect(c.posts.length).toBe(2);
});

test("team: kicking from the card: how you tell him, what happens, then he's gone", async ({ page }) => {
  const c = career(team());
  await openTeam(page, c);
  await drawn(page);
  await page.getByRole("button", { name: "Leek, Entry" }).click();
  await expect(page.locator(".team-sheet")).toContainText("Burns a warmup CD");
  await page.waitForTimeout(500);
  await shot(page, "card");
  await page.getByRole("button", { name: "Kick Leek from the clan…" }).click();
  const dlg = page.getByRole("dialog", { name: "Kick Leek from Basement Heroes?" });
  await expect(dlg).toBeVisible();
  await expect.poll(() => c.posts.some((p) => p[0].endsWith("/kick-preview"))).toBe(true);
  await expect(dlg).toContainText("Squishy −1 (his duo partner)");
  await expect(dlg).toContainText("Ethan007 comes off the bench");
  await expect(dlg).toContainText("likely back for revenge.");
  await expect(dlg).toContainText("Night Shift would take him.");
  await expect(dlg).toContainText("Rush B, Split B");
  await expect(dlg.getByRole("radio", { name: /A DM/ })).toHaveAttribute("aria-checked", "true");
  if (MODELS) await expect(dlg.locator(".career-portrait[data-drawn]")).toBeVisible({ timeout: 60_000 });
  await shot(page, "kick");
  await dlg.getByRole("radio", { name: /Change the topic/ }).click();
  await expect(dlg).toContainText("Squishy −2 (his duo partner)");
  await expect(dlg).toContainText("kicked by topic");
  await page.setViewportSize({ width: 390, height: 844 });
  await shot(page, "kick-phone");
  await page.setViewportSize({ width: 1440, height: 900 });
  await dlg.getByRole("button", { name: "Kick Leek" }).click();
  await expect.poll(() => c.posts.filter((p) => p[0].endsWith("/kick")).length).toBe(1);
  expect(c.posts.find((p) => p[0].endsWith("/kick"))).toEqual([`/api/career/${ID}/kick`, { player: "leek", told: false }]);
  await expect(page.getByText("Leek is gone. And already talking in #find-a-scrim.")).toBeVisible();
  await expect(dlg).toHaveCount(0);
  await expect(page.getByRole("button", { name: /^Leek,/ })).toHaveCount(0);
  // Keep him closes it without a kick
  await page.locator(".team-man").first().click();
  await page.getByRole("button", { name: /Kick .* from the clan…/ }).click();
  await page.getByRole("button", { name: /^Keep (him|her)$/ }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(c.posts.filter((p) => p[0].endsWith("/kick")).length).toBe(1);
});

test("team: without the game's models the portraits and stage keep their stand-ins", async ({ page }) => {
  const c = career(team());
  await open(page, { section: "career", handle: c.handle });
  await page.route((u) => u.pathname.startsWith("/api/tools/assets/"), (r) => r.fulfill({ status: 404, body: "" }));
  await tab(page, "Team").click();
  await expect(page.locator(".team-man")).toHaveCount(5);
  await expect(page.locator(".team-man svg")).toHaveCount(5);
  const portraits = page.locator(".team-under .career-portrait");
  await expect(portraits).toHaveCount(6);
  await page.waitForTimeout(3000);
  await expect(page.locator(".team-stage.drawn")).toHaveCount(0);
  await expect(page.locator(".career-portrait[data-drawn]")).toHaveCount(0);
  await expect(portraits.first().locator("svg")).toBeVisible();
  await expect(page.locator(".team-paint")).toHaveText("Basement Heroes");
  // the lines still go between the stand-ins
  await expect(page.locator(".team-wl")).toHaveCount(3);
  await shot(page, "no-models");
});
