// Map editor: Timings and Try it with bots (editor-insights-120). An L-shaped de_ map built through
// the editor's commands (a long hall, the T spawns at its west end, a CT spawn near the east end,
// bomb site A at the east end and B in a room off the hall's middle):
// - Timings lists both sites and mid with T and CT times at knife and rifle speed and the
//   difference, flies to a site and draws only its routes, times what's picked, and says a site
//   is out of reach once a wall cuts the hall (worked out again after the edit, no compile).
// - Try it with bots: without the compiler it says what's needed; with a result (test builds hand
//   in a recording, as the simulator's hidden server would have made: bots on both teams walking
//   the hall and the room, kills, a stuck bot) the panel counts rounds and each side's wins, lists
//   the layers and hot spots (one flies there), and marks the result out of date after an edit.
// Runs on editor-dev.html against the tools dev server. LS_SHOTS=<folder>: pictures of each state.
import { expect, test, type Page } from "@playwright/test";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const api = (page: Page, p: string, body?: unknown) =>
  page.evaluate(
    async ([u, b]) => (await fetch(u as string, b === undefined ? {} : { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify(b) })).json(),
    [p, body] as const,
  );

const cmd = async (page: Page, body: Record<string, unknown>) => {
  const r = await api(page, "/api/tools/editor/cmd", body);
  expect(r.error ?? null).toBeNull();
  return r;
};

async function shot(page: Page, name: string) {
  const dir = process.env.LS_SHOTS;
  const path = dir ? `${dir}/insights-${name}-${page.viewportSize()!.width}.png` : test.info().outputPath(`${name}.png`);
  await page.screenshot({ path });
}

async function open(page: Page) {
  await page.addInitScript(() => {
    localStorage.setItem("ls.editor.nav", JSON.stringify({ preset: "unreal", speed: 3 }));
    localStorage.setItem("ls.editor.navHint", "1");
    localStorage.setItem("ls.editor.tour", JSON.stringify({ offered: true, never: true }));
    localStorage.removeItem("ls.editor.insightLayers");
  });
  await page.goto("/editor-dev.html");
  await page.getByRole("button", { name: "New map" }).click();
  const leave = page.getByRole("button", { name: "Leave them" });
  if (await leave.waitFor({ timeout: 1500 }).then(() => true, () => false)) await leave.click();
  await page.locator(".ed-pane").first().waitFor();
}

/** the long polls, and the test's own look at the revision */
const quiet = (u: string) => u.startsWith("/api/tools/editor/state?wait=") || u.startsWith("/api/tools/editor/selection?after=") || u === "/api/tools/editor/state";

/** Reloads once the page has caught up with the map: nothing in flight but the two long polls
 *  (`state?wait=` at the map's own revision, `selection?after=`), which nothing will answer now, and
 *  no other ask for 1.5 s (the checks run 1.2 s after a change). WebKit reports a request answered
 *  while the page reloads as a page error ("Fetch API cannot load ... due to access control checks"),
 *  even one the page catches (editorApi.ts waitState does); one cut off still waiting reports nothing. */
async function reloadSettled(page: Page, flying: Set<string>, lastAsk: { at: number }) {
  await expect
    .poll(async () => {
      const rev = (await api(page, "/api/tools/editor/state")).revision;
      const left = [...flying].filter((u) => !quiet(u));
      const polling = [...flying].some((u) => u.startsWith(`/api/tools/editor/state?wait=${rev}&`));
      return !left.length && polling && Date.now() - lastAsk.at > 1500 ? "settled" : `rev ${rev}, in flight: ${[...flying].join(" ")}`;
    }, { timeout: 20000, intervals: [250] })
    .toBe("settled");
  await page.reload();
}

/** The L map (as tools/editor/insights.rs's tests build it), named de_insight_test. */
async function build(page: Page) {
  // (what the page has asked for and not had back yet, for the reload at the end)
  const flying = new Set<string>(), lastAsk = { at: Date.now() };
  const path = (u: string) => {
    const x = new URL(u);
    return x.pathname + x.search;
  };
  const asked = (r: { url: () => string }) => {
    const u = path(r.url());
    if (!quiet(u)) lastAsk.at = Date.now();
    flying.add(u);
  };
  const back = (r: { url: () => string }) => void flying.delete(path(r.url()));
  page.on("request", asked);
  page.on("requestfinished", back);
  page.on("requestfailed", back);
  await api(page, "/api/tools/editor/new", {});
  const doc = await api(page, "/api/tools/editor/doc");
  if (doc.brushes?.length || doc.entities?.length) await cmd(page, { op: "delete", brushes: doc.brushes.map((b: { id: number }) => b.id), entities: doc.entities.map((e: { id: number }) => e.id) });
  const box = (min: number[], max: number[], texture = "CRATE01") => cmd(page, { op: "add_box", min, max, texture });
  await box([-16, -16, -16], [3088, 1040, 0]);
  await box([-16, -16, 256], [3088, 1040, 272], "SKY");
  await box([-16, -16, 0], [0, 1040, 256]);
  await box([3072, -16, 0], [3088, 1040, 256]);
  await box([0, -16, 0], [3072, 0, 256]);
  await box([0, 1024, 0], [3072, 1040, 256]);
  await box([0, 256, 0], [1400, 272, 256]);
  await box([1656, 256, 0], [3072, 272, 256]);
  // (Terrorists are info_player_deathmatch, CTs info_player_start: insights.rs since b2a2abdca, as the game has them)
  for (const o of [[100, 128, 36], [100, 200, 36], [180, 160, 36]]) await cmd(page, { op: "add_entity", classname: "info_player_deathmatch", origin: o });
  for (const o of [[2600, 128, 36], [2680, 200, 36]]) await cmd(page, { op: "add_entity", classname: "info_player_start", origin: o });
  const a = await box([2900, 0, 0], [3072, 256, 128], "AAATRIGGER");
  await cmd(page, { op: "tie", brushes: a.created.brushes, classname: "func_bomb_target" });
  const b = await box([1300, 800, 0], [1700, 1024, 128], "AAATRIGGER");
  await cmd(page, { op: "tie", brushes: b.created.brushes, classname: "func_bomb_target" });
  await cmd(page, { op: "add_entity", classname: "light", origin: [1500, 128, 200] });
  await api(page, "/api/tools/editor/settings", { mapName: "de_insight_test" });
  await reloadSettled(page, flying, lastAsk);
  page.off("request", asked);
  page.off("requestfinished", back);
  page.off("requestfailed", back);
  const again = page.getByRole("button", { name: /^Back to/ });
  if (await again.waitFor({ timeout: 5000 }).then(() => true, () => false)) await again.click();
  await page.locator(".ed-pane").first().waitFor();
}

async function menu(page: Page, item: RegExp) {
  await page.getByRole("menuitem", { name: "Map" }).click();
  await page.getByRole("menuitem", { name: item }).click();
}

test("Timings: sites and mid from both spawns, routes, what's picked, and a cut-off site", async ({ page }) => {
  await open(page);
  await build(page);
  await menu(page, /^Timings/);
  const panel = page.getByRole("region", { name: "Timings" });
  await expect(panel).toBeVisible();
  const table = panel.locator("table.ins-table");
  await expect(table).toBeVisible({ timeout: 20000 });
  const rowA = table.locator("tbody tr.ins-main", { hasText: "Bomb site A" });
  const rowB = table.locator("tbody tr.ins-main", { hasText: "Bomb site B" });
  await expect(rowA).toBeVisible();
  await expect(rowB).toBeVisible();
  await expect(table.locator("tbody tr.ins-main", { hasText: "Mid" })).toBeVisible();
  // T: about 2700 units down the hall to A, 10.9 s with a knife; CTs a second or so; the difference in words
  const tA = parseFloat((await rowA.locator("td").nth(0).locator(".ins-knife").innerText()).replace(/[^\d.]/g, ""));
  expect(tA).toBeGreaterThan(10);
  expect(tA).toBeLessThan(12);
  await expect(rowA.locator(".ins-diff")).toContainText(/CTs \d+\.\d s sooner/);
  await expect(rowA.locator(".ins-rifle").first()).toBeVisible();
  // the second number is the rifle's, and says so; the meet line has a row of its own
  await expect(rowA.locator(".ins-rifle").first()).toContainText("AK-47");
  await expect(rowA.locator(".ins-knife").first()).toContainText("knife");
  await expect(panel.locator("thead")).toContainText("knife / M4A1");
  const meet = panel.locator("tr.ins-more", { hasText: "CTs can meet them" }).first();
  await expect(meet).toBeVisible();
  expect((await meet.locator("td").getAttribute("colspan")) ?? "").toBe("4");
  await expect(panel).toContainText("AK-47 221");
  await shot(page, "timings");
  // a site: fly there, only its routes
  await rowA.getByRole("button", { name: "Bomb site A" }).click();
  await expect(rowA).toHaveClass(/on/);
  await expect(panel.getByRole("button", { name: "Show all routes" })).toBeVisible();
  await shot(page, "timings-site-a");
  await panel.getByRole("button", { name: "Show all routes" }).click();
  // what's picked is timed too
  const doc = await api(page, "/api/tools/editor/doc");
  const light = doc.entities.find((e: { classname: string }) => e.classname === "light");
  await page.evaluate((id) => (window as any).__lsEditor.getState().select({ brushes: [], entities: [id], face: null }), light.id); // eslint-disable-line @typescript-eslint/no-explicit-any
  await expect(panel.locator("tbody tr.ins-main", { hasText: "What's picked" })).toBeVisible({ timeout: 20000 });
  await expect(panel.locator("tbody tr.ins-main", { hasText: "What's picked" }).locator(".ins-knife").first()).toContainText(" s");
  await shot(page, "timings-picked");
  // a wall across the hall: A can't be reached from the T spawns any more (worked out again, no compile)
  await cmd(page, { op: "add_box", min: [2000, 0, 0], max: [2016, 256, 256], texture: "CRATE01" });
  const cut = page.getByRole("region", { name: "Timings" }).locator("tbody tr.ins-main", { hasText: "Bomb site A" });
  await expect(cut).toContainText("Can't get there", { timeout: 20000 });
  await expect(page.getByRole("region", { name: "Timings" }).locator("tr.ins-more .ins-note").first()).toContainText("can't be reached on foot from the Terrorist spawns");
  await shot(page, "timings-cut-off");
});

/** A recording as gm_simrec writes it, on the L map: two rounds, bots of both teams in the hall and
 *  the B room, kills by the doorway and at A, and a bot stuck against the room's wall. */
function recording(): string {
  const out: string[] = [];
  const ids = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
  for (const id of ids) out.push(`P,${id},${id <= 5 ? "T" : "CT"}bot${id},1`);
  const S = (t: number, id: number, team: number, p: number[], v: number[], hp: number, keys = 8) =>
    out.push(`S,${t.toFixed(1)},${id},${team},${p[0].toFixed(0)},${p[1].toFixed(0)},${p[2]},${v[0]},${v[1]},0,0,0,0,1,28,30,${keys},${hp},0,99999,99999`);
  const dead = new Map<number, number>();
  // round 1 (0..30): everyone in the hall; Ts run east, CTs west; fights near x 2100, CTs win
  out.push("R,0.0,start");
  for (let k = 0; k <= 300; k++) {
    const t = k / 10;
    for (const id of ids) {
      const T = id <= 5;
      const lane = 60 + ((id - 1) % 5) * 35;
      const x = T ? Math.min(100 + 150 * t, 2050) : Math.max(2600 - 150 * t, 2150);
      const hp = (dead.get(id) ?? 99) <= t ? 0 : 100;
      S(t, id, T ? 1 : 2, [x, lane, 36], [hp && x !== 2050 && x !== 2150 ? (T ? 150 : -150) : 0, 0], hp);
    }
    if (k === 140) for (const [killer, victim] of [[6, 1], [7, 2], [1, 8], [8, 3], [9, 4], [10, 5]]) {
      out.push(`K,14.0,${killer},${victim},0,${killer > 5 ? "m4a1" : "ak47"}`);
      dead.set(victim, 14.05);
    }
  }
  out.push("R,30.0,end,2");
  dead.clear();
  // round 2 (32..62): Ts take the doorway into B; CTs come round; one T stuck on the room's wall; Ts win
  out.push("R,32.0,start");
  for (let k = 0; k <= 300; k++) {
    const t = 32 + k / 10;
    const s = k / 10;
    for (const id of ids) {
      const T = id <= 5;
      let p: number[];
      if (id === 5) p = [1350, 240, 36]; // pressing into the hall's north wall, going nowhere
      else if (T) p = s < 9 ? [100 + 150 * s, 128 + id * 10, 36] : [1450 + id * 20, Math.min(128 + 150 * (s - 9), 900), 36];
      else p = s < 5 ? [2600 - 150 * s, 128 + id * 10, 36] : [Math.max(1850 - 150 * (s - 5), 1600 + id * 10), Math.min(200 + 150 * (s - 5), 850), 36];
      const hp = (dead.get(id) ?? 999) <= t ? 0 : 100;
      S(t, id, T ? 1 : 2, p, [id === 5 ? 0 : 150, 0], hp, 8);
    }
    if (k === 160) for (const [killer, victim] of [[1, 6], [2, 7], [3, 8], [9, 2], [4, 9], [1, 10]]) {
      out.push(`K,48.0,${killer},${victim},0,${killer > 5 ? "m4a1" : "ak47"}`);
      dead.set(victim, 48.05);
    }
  }
  out.push("R,62.0,end,1");
  return out.join("\n") + "\n";
}

test("Try it with bots: what it needs, then the heat map from a result, hot spots and out of date", async ({ page }) => {
  await open(page);
  await build(page);
  await menu(page, /^Quick bot test/);
  const panel = page.getByRole("region", { name: "Quick bot test" });
  await expect(panel).toBeVisible();
  // (P8: one name, and how it differs from the Map simulator and Playtest)
  await expect(panel).toContainText("A quick bot test: bots play a few quick rounds on your map, out of sight.");
  // without SDHLT it says what's needed and where; with it (the sweep's app folder has it) it offers the run
  const compiler = await page.evaluate(async () => !!(await (await fetch("/api/tools/compile/status", { headers: { "X-Panel": "1" } })).json()).installed);
  if (compiler) await expect(panel.getByRole("button", { name: "Start the quick bot test" })).toBeVisible({ timeout: 15000 });
  else await expect(panel.getByRole("button", { name: "Open the Compile panel" })).toBeVisible({ timeout: 15000 });
  await expect(panel.getByRole("button", { name: compiler ? "Open the Compile panel" : "Start the quick bot test" })).toHaveCount(0);
  await expect(panel).toContainText("No quick bot test on this map yet.");
  await shot(page, "bots-first");
  // a result, as a run keeps it
  const dir = mkdtempSync(join(tmpdir(), "ls-insights-"));
  const rec = join(dir, "de_insight_test_1.csv");
  writeFileSync(rec, recording());
  const r = await api(page, "/api/tools/editor/insights/bots/fixture", { recording: rec });
  expect(r.ok, JSON.stringify(r)).toBe(true);
  expect(r.rounds).toBe(2);
  await page.reload();
  const back = page.getByRole("button", { name: /^Back to/ });
  if (await back.waitFor({ timeout: 5000 }).then(() => true, () => false)) await back.click();
  await page.locator(".ed-pane").first().waitFor();
  await menu(page, /^Quick bot test/);
  const p2 = page.getByRole("region", { name: "Quick bot test" });
  await expect(p2).toContainText("2 rounds played", { timeout: 15000 });
  await expect(p2).toContainText("Terrorists won 1 (50%)");
  await expect(p2).toContainText("CTs won 1 (50%)");
  for (const l of ["Routes used", "Deaths", "Fights", "Stuck spots"]) await expect(p2.locator(".ins-layers label", { hasText: l })).toBeVisible();
  await expect(p2.locator(".ins-hot-item").first()).toBeVisible();
  await expect(p2.locator(".ins-hot-item.stuck").first()).toContainText("Bots got stuck here");
  await expect(p2.locator(".ins-stale")).toHaveCount(0);
  // the panel has the whole right column (Inspect folds to its tabs), so the hot spots show at 1440 without scrolling
  await expect(page.locator('[data-dock-body="right2"]')).toHaveCount(0);
  if (page.viewportSize()!.width >= 1400) await expect(p2.locator(".ins-hot-item").first()).toBeInViewport();
  await shot(page, "bots-result");
  await p2.locator(".ins-hot").scrollIntoViewIfNeeded();
  await shot(page, "bots-result-lower");
  // layers switch; a hot spot flies there
  await p2.locator(".ins-layers label", { hasText: "Fights" }).click();
  await p2.locator(".ins-hot-item.fight").first().click();
  await shot(page, "bots-hotspot");
  // an edit: the result is out of date
  await cmd(page, { op: "add_box", min: [600, 300, 0], max: [664, 364, 64], texture: "CRATE01" });
  await expect(p2.locator(".ins-stale")).toContainText("You've changed the map", { timeout: 20000 });
  await shot(page, "bots-stale");
  // a click on Inspect gives the column back as the person had it
  await page.getByRole("tab", { name: "Inspect", exact: true }).click();
  await expect(page.locator('[data-dock-body="right2"]')).toBeVisible();
  await expect(page.getByRole("region", { name: "Quick bot test" })).toBeVisible();
});

// ---- second review, batch B5 (REVIEW-2.0-r2.md S-006) ---------------------------------------

type Ins = { focus: number[] | null; focusBy: string | null; routes: { on: boolean; row: string | null }; timings: { docId?: number; rows: unknown[] } | null; bots: { result: unknown } | null };
const ins = (page: Page) => page.evaluate(() => {
  const s = (window as unknown as { __lsInsights: { getState: () => Ins } }).__lsInsights.getState();
  return { focus: s.focus, focusBy: s.focusBy, routes: s.routes, timings: s.timings ? { docId: s.timings.docId, rows: s.timings.rows.length } : null, bots: s.bots ? { result: !!s.bots.result } : null };
});
const docIdNow = (page: Page) => page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { doc: { docId: number } | null } } }).__lsEditor.getState().doc?.docId ?? null);

/** Another map, as File > New or an agent opens one; the page follows it. */
async function anotherMap(page: Page) {
  const before = await docIdNow(page);
  await api(page, "/api/tools/editor/new", {});
  await expect.poll(() => docIdNow(page), { timeout: 20000 }).not.toBe(before);
  return (await docIdNow(page)) as number;
}

test("Timings: the ring lets go on a second look, a failed refresh says so, another map starts clean (S-006)", async ({ page }) => {
  test.setTimeout(150_000);
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  await open(page);
  await build(page);
  await menu(page, /^Timings/);
  const panel = page.getByRole("region", { name: "Timings" });
  const rowA = panel.locator("tbody tr.ins-main", { hasText: "Bomb site A" });
  await expect(rowA).toBeVisible({ timeout: 20000 });
  // a site looked at: the ring and only its routes; looked at again: neither
  await rowA.getByRole("button", { name: "Bomb site A" }).click();
  await expect.poll(async () => (await ins(page)).focus).not.toBeNull();
  expect((await ins(page)).routes.row).not.toBeNull();
  await rowA.getByRole("button", { name: "Bomb site A" }).click();
  await expect.poll(async () => (await ins(page)).focus).toBeNull();
  expect((await ins(page)).routes.row).toBeNull();
  await expect(rowA).not.toHaveClass(/ on/);
  // the meeting point too
  const meet = panel.locator(".ins-meet").first();
  await meet.click();
  await expect.poll(async () => (await ins(page)).focus).not.toBeNull();
  await meet.click();
  await expect.poll(async () => (await ins(page)).focus).toBeNull();
  // and Show all routes takes the ring with it
  await rowA.getByRole("button", { name: "Bomb site A" }).click();
  await panel.getByRole("button", { name: "Show all routes" }).click();
  await expect.poll(async () => (await ins(page)).focus).toBeNull();

  // a refresh that fails says so above the last answer
  await rowA.getByRole("button", { name: "Bomb site A" }).click();
  await page.route("**/api/tools/editor/insights/timings**", (r) => r.abort());
  await cmd(page, { op: "add_box", min: [600, 300, 0], max: [664, 364, 64], texture: "CRATE01" });
  await expect(panel.getByTestId("timings-error")).toContainText("didn't answer", { timeout: 20000 });
  await expect(panel.locator("table.ins-table")).toBeVisible();
  await shot(page, "timings-refresh-failed");
  await page.unroute("**/api/tools/editor/insights/timings**");
  await cmd(page, { op: "add_box", min: [700, 300, 0], max: [764, 364, 64], texture: "CRATE01" });
  await expect(panel.getByTestId("timings-error")).toHaveCount(0, { timeout: 20000 });

  // another map: the last map's routes, ring and picked row are gone; its own timings come in
  expect((await ins(page)).focus).not.toBeNull();
  const doc = await anotherMap(page);
  const now = await ins(page);
  expect(now.focus).toBeNull();
  expect(now.routes.row).toBeNull();
  expect(now.timings == null || now.timings.docId === doc).toBe(true);
  await expect.poll(async () => (await ins(page)).timings?.docId ?? null, { timeout: 20000 }).toBe(doc);
  await expect(page.getByRole("region", { name: "Timings" }).locator("tbody tr.ins-main", { hasText: "Bomb site A" })).toHaveCount(0);
  await shot(page, "timings-another-map");
  expect(errors, errors.join("\n")).toEqual([]);
});

test("Try it with bots: a hot spot looked at again lets the ring go; another map drops the heat map (S-006)", async ({ page }) => {
  test.setTimeout(150_000);
  const errors: string[] = [];
  let reloading = false;
  page.on("pageerror", (e) => {
    // (WebKit says "... due to access control checks" for a fetch the reload cuts off, here the light's sprite
    // the 3D view was still asking for, as in editor-popout-hold.spec.ts: not the page's error. Only then.)
    if (reloading && /due to access control checks/.test(String(e))) return;
    errors.push(String(e));
  });
  await open(page);
  await build(page);
  const dir = mkdtempSync(join(tmpdir(), "ls-insights-"));
  const rec = join(dir, "de_insight_test_1.csv");
  writeFileSync(rec, recording());
  const r = await api(page, "/api/tools/editor/insights/bots/fixture", { recording: rec });
  expect(r.ok, JSON.stringify(r)).toBe(true);
  reloading = true;
  await page.reload();
  reloading = false;
  const back = page.getByRole("button", { name: /^Back to/ });
  if (await back.waitFor({ timeout: 5000 }).then(() => true, () => false)) await back.click();
  await page.locator(".ed-pane").first().waitFor();
  await menu(page, /^Quick bot test/);
  const panel = page.getByRole("region", { name: "Quick bot test" });
  await expect(panel).toContainText("2 rounds played", { timeout: 15000 });
  const hot = panel.locator(".ins-hot-item").first();
  await hot.click();
  await expect.poll(async () => (await ins(page)).focus).not.toBeNull();
  await hot.click();
  await expect.poll(async () => (await ins(page)).focus).toBeNull();
  await hot.click();
  await expect.poll(async () => (await ins(page)).focus).not.toBeNull();
  await shot(page, "bots-ring-on");
  // another map: no heat map, no ring, the panel asks again for this one
  await anotherMap(page);
  const now = await ins(page);
  expect(now.focus).toBeNull();
  expect(now.bots == null || now.bots.result === false).toBe(true);
  await expect(page.getByRole("region", { name: "Quick bot test" })).toContainText("No quick bot test on this map yet.", { timeout: 20000 });
  expect((await ins(page)).bots?.result ?? false).toBe(false);
  await shot(page, "bots-another-map");
  expect(errors, errors.join("\n")).toEqual([]);
});
