// The Career Team tab (views/career/Team.tsx, mockup v5 07-team and 08-kick): the five on the
// stage in 3D (the game's own player models from LS_MODEL_API when it's set), the plates, the
// bench and who's looking for a clan, the side card, swapping on purpose (Swap… mode, drag and
// drop, Undo; plain clicks never swap: POST /lineup) and kicking (the preview, then POST /kick).
// Every Career request is faked (career.spec.ts's way).
// LS_SHOTS=<folder>: also takes pictures (1440 large, 1024 small, and the phone).
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { open, shot as picture, careerTab, careerNav, newCareerStep } from "./app-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "fixtures", "career", `${name}.json`), "utf8"));
const shot = async (page: Page, name: string) => {
  await page.mouse.move(2, 2);
  await picture(page, `career-team-${name}`);
};
const tab = (page: Page, name: string) => careerNav(page, name);
/** nothing of the Team tab runs past the window's right edge (the shell's top bar is its own) */
const noSideScroll = async (page: Page) => {
  const wide = await page.evaluate(() => [...document.querySelectorAll(".team-tab *")].filter((e) => !e.closest(".team-dlg") && e.getBoundingClientRect().right > window.innerWidth + 1).slice(0, 6).map((e) => `${e.tagName}.${e.className}`));
  if (wide.length) console.log("WIDE", JSON.stringify(wide));
  return wide.length === 0;
};
const MODELS = !!process.env.LS_MODEL_API;
const ID = "c-20430-1";

// (WebGL in headless Chromium: SwiftShader)
// (Chromium's software WebGL flags, for Chromium only: given to WebKit too they forced a fresh WebKit launch for this file, and late
// in the long WebKit run that launch hung - test 372 of play-wk, install 3)
test.use({ launchOptions: [async ({ browserName }, use) => use(browserName === "chromium" ? { args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] } : {}), { scope: "worker" }] });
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
  v.tryouts = { ...(t.tryouts as object), signed: 5, ready: true, tag: "aSc" };
  return v;
}
const PREVIEW = {
  player: "leek", nights: 2, relieved: [], sub: "ethan", left: 4, need: 4, temper: true, ego: true, sulking: false, clan: "Rampage Gaming", site: "B", plans: ["Rush B", "Split B"],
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
  expect(await men.evaluateAll((b) => b.map((x) => x.getAttribute("aria-label")))).toEqual(["Mara, Support", "Vex, Entry", "You, Anchor", "Sable, AWPer", "Jace, Lurker"]);
  const plates = page.locator(".team-plate");
  await expect(plates).toHaveCount(5);
  await expect(plates.nth(1)).toContainText("Vex");
  await expect(plates.nth(1)).toContainText("Runs in first. Explains later.");
  await expect(plates.nth(2)).toContainText("Your clan");
  // the lines: real feelings, with the + or -
  await expect(page.locator(".team-wl")).toHaveCount(3);
  await expect(page.locator(".team-wl").first()).toContainText(/[+−]\d/);
  await expect(page.locator(".team-bench")).toContainText("Ethan007");
  await expect(page.locator(".team-lfc .team-pers")).toHaveCount(5);
  await expect(page.locator(".team-sheet")).toContainText("Click someone to see them. To change the five, use Swap… on their card or drag one onto another.");
  // (Your role: one line under the stage, the panel behind Change...; CAREER-IA M6)
  await expect(page.locator("#cs-role [data-role-line]")).toContainText("Your role");
  await drawn(page);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "stage");
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(500);
  await drawn(page);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "phone");
});

test("team: plain clicks only show people, they never swap", async ({ page }) => {
  const c = career(team());
  await openTeam(page, c);
  const sheet = page.locator(".team-sheet");
  // a bench player, then one of the five, then two of the five: each just shows who it is
  await page.locator(".team-bench").getByRole("button", { name: "Ethan007", exact: true }).click();
  await expect(sheet).toContainText("Ethan007");
  await page.getByRole("button", { name: "Vex, Entry" }).click();
  await expect(sheet).toContainText("Vex");
  await page.getByRole("button", { name: "Sable, AWPer" }).click();
  await page.getByRole("button", { name: "Mara, Support" }).click();
  await expect(sheet.getByRole("heading", { name: "Mara" })).toBeVisible();
  await page.getByRole("button", { name: "You, Anchor" }).click();
  await expect(sheet.getByRole("heading", { name: "You" })).toBeVisible();
  await page.waitForTimeout(300);
  expect(c.posts.filter((p) => p[0].endsWith("/lineup"))).toEqual([]);
  // the order on the stage is the same as before
  expect(await page.locator(".team-man").evaluateAll((b) => b.map((x) => x.getAttribute("aria-label")))).toEqual(["Mara, Support", "Vex, Entry", "You, Anchor", "Sable, AWPer", "Jace, Lurker"]);
  await expect(sheet).not.toContainText("Now click who to swap with");
});

test("team: Swap… asks who with (Esc and Cancel leave), the next pick swaps, and Undo swaps back", async ({ page }) => {
  const c = career(team());
  await openTeam(page, c);
  const sheet = page.locator(".team-sheet");
  const bar = page.locator(".team-modebar");
  const lineups = () => c.posts.filter((p) => p[0].endsWith("/lineup"));
  await page.getByRole("button", { name: "Mara, Support" }).click();
  await sheet.getByRole("button", { name: "Swap Mara with someone" }).click();
  await expect(bar).toContainText("Pick who to swap Mara with");
  // the eligible lit, the rest dimmed: the four other starters and the bench can be picked
  await expect(page.locator(".team-man.is-pick")).toHaveCount(4);
  await expect(page.locator(".team-man.is-from")).toHaveCount(1);
  await expect(page.locator(".team-bench .team-pers.is-pick")).toHaveCount(await page.locator(".team-bench .team-pers").count());
  await expect(page.locator(".team-lfc-box.is-dim")).toHaveCount(1);
  await expect(page.getByRole("button", { name: "Sable, AWPer: Swap with Sable" })).toBeVisible();
  await page.mouse.move(2, 2);
  await shot(page, "swap-mode");
  // Esc leaves, nothing posted
  await page.keyboard.press("Escape");
  await expect(bar).toHaveCount(0);
  await expect(page.locator(".team-man.is-pick")).toHaveCount(0);
  // so does Cancel
  await sheet.getByRole("button", { name: "Swap Mara with someone" }).click();
  await bar.getByRole("button", { name: "Cancel" }).click();
  await expect(bar).toHaveCount(0);
  // and clicking Mara again
  await sheet.getByRole("button", { name: "Swap Mara with someone" }).click();
  await page.getByRole("button", { name: /^Mara, Support: Cancel the swap$/ }).click();
  await expect(bar).toHaveCount(0);
  expect(lineups()).toEqual([]);
  // the real one: Mara with Sable
  await sheet.getByRole("button", { name: "Swap Mara with someone" }).click();
  await page.getByRole("button", { name: /^Sable, AWPer: Swap with Sable$/ }).click();
  await expect.poll(() => lineups().length).toBe(1);
  expect(lineups()[0]).toEqual([`/api/career/${ID}/lineup`, { a: "celery", b: "nap" }]);
  const toastEl = page.locator(".toast", { hasText: "Mara and Sable swapped positions." });
  await expect(toastEl).toBeVisible();
  await expect(bar).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Mara, AWPer" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Sable, Support" })).toBeVisible();
  // Undo: the same swap again puts them back
  await toastEl.getByRole("button", { name: "Undo" }).click();
  await expect.poll(() => lineups().length).toBe(2);
  expect(lineups()[1]).toEqual([`/api/career/${ID}/lineup`, { a: "celery", b: "nap" }]);
  await expect(page.getByText("Swapped back.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Mara, Support" })).toBeVisible();
  // the bench: Put in lineup… asks who he comes in for (only the five, not you)
  await page.locator(".team-bench").getByRole("button", { name: "Put Ethan007 in the lineup: pick who goes to the bench" }).click();
  await expect(bar).toContainText("Pick who Ethan007 comes in for");
  await expect(page.locator(".team-man.is-pick")).toHaveCount(4);
  await expect(page.getByRole("button", { name: /^You, Anchor, can't swap$/ })).toHaveAttribute("aria-disabled", "true");
  // (a click on someone who can't be picked does nothing)
  await page.getByRole("button", { name: /^You, Anchor, can't swap$/ }).click({ force: true });
  await expect(bar).toContainText("Pick who Ethan007 comes in for");
  await page.getByRole("button", { name: /^Vex, Entry: Bench Vex$/ }).click();
  await expect.poll(() => lineups().length).toBe(3);
  expect(lineups()[2]).toEqual([`/api/career/${ID}/lineup`, { a: "ethan", b: "leek" }]);
  await expect(page.getByText("Ethan007 is in for Vex.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Ethan007, Entry" })).toBeVisible();
  await expect(page.locator(".team-bench")).toContainText("Vex");
  // a candidate opens their card with the tryout actions, no swap buttons
  await page.locator(".team-lfc .team-pers").first().click();
  await expect(sheet.getByRole("button", { name: /Sign/ })).toBeVisible();
  await expect(sheet.getByRole("button", { name: /Swap/ })).toHaveCount(0);
  expect(lineups().length).toBe(3);
});

test("team: Swapping… shows while it saves", async ({ page }) => {
  const c = career(team());
  await open(page, { section: "career", handle: c.handle, slow: { [`/api/career/${ID}/lineup`]: 1500 } });
  await tab(page, "Team").click();
  await page.getByRole("button", { name: "Mara, Support" }).click();
  await page.locator(".team-sheet").getByRole("button", { name: "Swap Mara with someone" }).click();
  await page.getByRole("button", { name: /^Sable, AWPer: Swap with Sable$/ }).click();
  await expect(page.locator(".team-modebar")).toContainText("Swapping…");
  await expect(page.locator(".team-modebar .spinner")).toBeVisible();
  await expect(page.getByText("Mara and Sable swapped positions.")).toBeVisible();
  await expect(page.locator(".team-modebar")).toHaveCount(0);
});

test("team: drag one onto another: the drop says what happens, then it swaps", async ({ page }) => {
  const c = career(team());
  await openTeam(page, c);
  const lineups = () => c.posts.filter((p) => p[0].endsWith("/lineup"));
  // two of the five, by hand: Sable held over Vex
  const nap = page.getByRole("button", { name: "Sable, AWPer" });
  const leek = page.getByRole("button", { name: "Vex, Entry" });
  await nap.hover();
  await page.mouse.down();
  const lb = (await leek.boundingBox())!;
  await page.mouse.move(lb.x + lb.width / 2, lb.y + lb.height / 2, { steps: 8 });
  await page.mouse.move(lb.x + lb.width / 2 + 2, lb.y + lb.height / 2 + 2, { steps: 2 });
  // the drop targets lit (the other three and the bench), and the drop's words under the pointer
  await expect(page.locator(".team-man.is-pick")).toHaveCount(4);
  await expect(page.locator(".team-man.is-from")).toHaveCount(1);
  await expect(page.locator(".team-bench .team-pers.is-pick")).toHaveCount(1);
  await expect(page.locator(".team-man.is-over .team-chip")).toHaveText("Swap with Vex");
  // (not shot(): that moves the mouse away, which would end the drag)
  await picture(page, "career-team-drag");
  await page.mouse.up();
  await expect.poll(() => lineups().length).toBe(1);
  expect(lineups()[0]).toEqual([`/api/career/${ID}/lineup`, { a: "nap", b: "leek" }]);
  await expect(page.getByText("Sable and Vex swapped positions.")).toBeVisible();
  await expect(page.locator(".team-man.is-pick")).toHaveCount(0);
  // the bench onto one of the five: he comes in (a window tall enough to show both: dragTo
  // scrolls to the bench first, and the stage's place moves under it on a short one)
  await page.setViewportSize({ width: page.viewportSize()!.width, height: 1300 });
  await page.locator(".team-bench").getByRole("button", { name: "Ethan007", exact: true }).dragTo(page.getByRole("button", { name: "Vex, AWPer" }));
  await expect.poll(() => lineups().length).toBe(2);
  expect(lineups()[1]).toEqual([`/api/career/${ID}/lineup`, { a: "ethan", b: "leek" }]);
  await expect(page.getByText("Ethan007 is in for Vex.")).toBeVisible();
});

test("team: the keyboard: arrows show people, Enter on Swap… picks, Esc cancels", async ({ page }) => {
  const c = career(team());
  await openTeam(page, c);
  const sheet = page.locator(".team-sheet");
  await page.getByRole("button", { name: "Mara, Support" }).focus();
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("button", { name: "Vex, Entry" })).toBeFocused();
  await expect(sheet.getByRole("heading", { name: "Vex" })).toBeVisible();
  await page.keyboard.press("End");
  await expect(sheet.getByRole("heading", { name: "Jace" })).toBeVisible();
  await page.keyboard.press("Home");
  await expect(sheet.getByRole("heading", { name: "Mara" })).toBeVisible();
  // Enter on Swap…: swap mode, focus on the first one to pick
  await sheet.getByRole("button", { name: "Swap Mara with someone" }).focus();
  await page.keyboard.press("Enter");
  await expect(page.locator(".team-modebar")).toContainText("Pick who to swap Mara with");
  await expect(page.getByRole("button", { name: /^Vex, Entry: Swap with Vex$/ })).toBeFocused();
  // arrows only move while picking; Esc cancels and focus goes back to Swap…
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("button", { name: /^You, Anchor: Swap with You$/ })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.locator(".team-modebar")).toHaveCount(0);
  await expect(sheet.getByRole("button", { name: "Swap Mara with someone" })).toBeFocused();
  expect(c.posts.filter((p) => p[0].endsWith("/lineup"))).toEqual([]);
  // and Enter picks
  await page.keyboard.press("Enter");
  await expect(page.getByRole("button", { name: /^Vex, Entry: Swap with Vex$/ })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect.poll(() => c.posts.filter((p) => p[0].endsWith("/lineup")).length).toBe(1);
  expect(c.posts.find((p) => p[0].endsWith("/lineup"))).toEqual([`/api/career/${ID}/lineup`, { a: "celery", b: "leek" }]);
});

test("team: kicking from the card: how you tell him, what happens, then he's gone", async ({ page }) => {
  const c = career(team());
  await openTeam(page, c);
  await drawn(page);
  await page.getByRole("button", { name: "Vex, Entry" }).click();
  await expect(page.locator(".team-sheet")).toContainText("Burns a warmup CD");
  await page.waitForTimeout(500);
  await shot(page, "card");
  await page.getByRole("button", { name: "Kick Vex from the clan…" }).click();
  const dlg = page.getByRole("dialog", { name: "Kick Vex from Ascension?" });
  await expect(dlg).toBeVisible();
  await expect.poll(() => c.posts.some((p) => p[0].endsWith("/kick-preview"))).toBe(true);
  await expect(dlg).toContainText("Jace −1 (his duo partner)");
  await expect(dlg).toContainText("Ethan007 comes off the bench");
  await expect(dlg).toContainText("likely back for revenge.");
  await expect(dlg).toContainText("Rampage Gaming would take him.");
  await expect(dlg).toContainText("Rush B, Split B");
  await expect(dlg.getByRole("radio", { name: /A DM/ })).toHaveAttribute("aria-checked", "true");
  if (MODELS) await expect(dlg.locator(".career-portrait[data-drawn]")).toBeVisible({ timeout: 60_000 });
  await shot(page, "kick");
  await dlg.getByRole("radio", { name: /Change the topic/ }).click();
  await expect(dlg).toContainText("Jace −2 (his duo partner)");
  await expect(dlg).toContainText("kicked by topic");
  await page.setViewportSize({ width: 390, height: 844 });
  await shot(page, "kick-phone");
  await page.setViewportSize({ width: 1440, height: 900 });
  await dlg.getByRole("button", { name: "Kick Vex" }).click();
  await expect.poll(() => c.posts.filter((p) => p[0].endsWith("/kick")).length).toBe(1);
  expect(c.posts.find((p) => p[0].endsWith("/kick"))).toEqual([`/api/career/${ID}/kick`, { player: "leek", told: false }]);
  await expect(page.getByText("Vex is gone. And already talking in #find-a-scrim.")).toBeVisible();
  await expect(dlg).toHaveCount(0);
  await expect(page.getByRole("button", { name: /^Vex,/ })).toHaveCount(0);
  // Keep him closes it without a kick
  await page.locator(".team-man").first().click();
  await page.getByRole("button", { name: /Kick .* from the clan…/ }).click();
  await page.getByRole("button", { name: /^Keep (him|her)$/ }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  expect(c.posts.filter((p) => p[0].endsWith("/kick")).length).toBe(1);
});

test("team: a player's mic habit on his card: yours can be set, another clan's only shows", async ({ page }) => {
  const v = team() as V & { career: { players: Record<string, unknown>[] } };
  for (const p of v.career.players) Object.assign(p, { micHabit: "sometimes", micAuto: "sometimes", micSet: false });
  Object.assign(v.career.players.find((p) => p.id === "leek")!, { micHabit: "loves", micAuto: "loves" });
  const c = career(v);
  await openTeam(page, c);
  await page.getByRole("button", { name: "Vex, Entry" }).click();
  const sheet = page.locator(".team-sheet");
  const pick = sheet.locator("[data-mic] select");
  await expect(pick).toHaveValue("auto");
  await expect(pick.locator("option").first()).toHaveText("Automatic (loves talking)");
  await pick.selectOption("rarely");
  await expect.poll(() => c.posts.find((p) => p[0].endsWith("/more"))).toEqual([`/api/career/${ID}/more`, { do: "mic", player: "leek", habit: "rarely" }]);
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "card-mic");
});

test("team: the caller's read, how long each has played with the clan, and a new player's chemistry", async ({ page }) => {
  // (together.rs: role.reads from the same fn as the night file's numbers; together's seasons per player)
  const v = team() as V & { role: Record<string, unknown>; together: unknown };
  v.role = { ...v.role, caller: "celery", reads: { celery: { read: "sharp", style: "careful" }, leek: { read: "raw", style: "aggressive" } } };
  v.together = { leek: { seasons: 3, chem: 74 }, nap: { seasons: 0, chem: 12 }, celery: { seasons: 3, chem: 74 } };
  const c = career(v);
  await openTeam(page, c);
  const line = page.locator("#cs-role [data-role-line]");
  await line.getByRole("button", { name: "Change..." }).click();
  await expect(line.locator("[data-calling-read]")).toContainText("Reads the game: sharp · Style: careful");
  await page.getByRole("button", { name: "Vex, Entry" }).click();
  const sheet = page.locator(".team-sheet");
  await expect(sheet.locator("[data-together]")).toContainText("Played together: 3 seasons");
  await page.getByRole("button", { name: "Sable, AWPer" }).click();
  await expect(sheet.locator("[data-together]")).toContainText("Played together: first season");
  await page.locator(".team-lfc .team-pers").first().click();
  await expect(sheet.locator("[data-no-chem]")).toHaveText("A new player starts with no chemistry with your team. It builds over the nights you play together.");
  expect(await noSideScroll(page)).toBe(true);
  await shot(page, "card-together");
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
  await expect(page.locator(".team-paint")).toHaveText("Ascension");
  // the lines still go between the stand-ins
  await expect(page.locator(".team-wl")).toHaveCount(3);
  await shot(page, "no-models");
});
