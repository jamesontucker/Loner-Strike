// UX audit C (2.0, ux-c.config.ts): P8 the editor's Quick bot test (one name, a mode picker, the full report in Map
// simulator) and the Radar maker's "See it in game".
// The whole app's page with every request faked (walk-fakes.ts, ux-c-maps-fakes.ts), at 1440 and 1024.
import { expect, test, type Page } from "@playwright/test";
import { editorMeshes, fakeAll, openTool, toolAnswer } from "./walk-fakes";
import { json, readyFakes, shot } from "./ux-c-maps-fakes";

// ---- the map editor's Quick bot test ----------------------------------------------------------
const BOTS = (result: boolean) => ({
  map: "aim_duel", key: "map-aim_duel", stale: false, run: null, limits: { minutes: [2, 10], bots: [4, 20] }, minutes: 4, bots: 10, busy: null, compiler: true,
  result: result
    ? { map: "aim_duel", when: 1765400000, rounds: 6, tWins: 3, ctWins: 3, otherRounds: 0, roundSeconds: 60, tKills: 20, ctKills: 22, deaths: [], fights: [], traffic: { cell: 64, cells: [] }, fightCells: { cell: 64, cells: [] }, stuck: [], hotspots: [], verdict: "good", findings: [], seconds: 240, bots: 10, botsAsked: 10, minutes: 4, modeName: "Deathmatch", mode: "csdm", reportId: "r42", endedEarly: null }
    : null,
});
async function editorWithMap(page: Page, o: { result: boolean; started: Record<string, unknown>[] }) {
  await fakeAll(page, { kind: "empty" });
  let made = false;
  await page.route((u) => /\/api\/tools\/editor\/(new|doc|meshes|checks|recent|insights\/bots(\/start)?)$/.test(u.pathname) || u.pathname === "/api/app/start-options", async (r) => {
    const path = new URL(r.request().url()).pathname;
    if (path === "/api/app/start-options") return json(r, { mode: "classic", modes: [{ id: "classic", name: "Classic" }, { id: "csdm", name: "Deathmatch" }, { id: "zombie", name: "Zombie Plague" }] });
    if (path.endsWith("/editor/new")) return ((made = true), json(r, { ok: true }));
    if (path.endsWith("/editor/recent")) return json(r, { files: [] });
    if (path.endsWith("/insights/bots/start")) return (o.started.push(r.request().postDataJSON()), json(r, { ok: true, map: "aim_duel" }));
    if (path.endsWith("/insights/bots")) return json(r, BOTS(o.result));
    if (!made) return r.fulfill({ status: 404, contentType: "application/json", body: JSON.stringify({ error: "No map is open in the editor." }) });
    if (path.endsWith("/editor/meshes")) return r.fulfill({ status: 200, contentType: "application/octet-stream", body: editorMeshes() });
    if (path.endsWith("/editor/checks")) return json(r, toolAnswer("normal", path, false));
    // the doc: aim_duel, made for Deathmatch (the worldspawn's ls_modes)
    const d = structuredClone(toolAnswer("normal", "/api/tools/editor/doc", false) as { name: string; world: { keys: [string, string][] } });
    d.name = "aim_duel";
    d.world.keys.push(["ls_modes", "csdm"]);
    return json(r, d);
  });
  await openTool(page, "editor", false);
  await page.getByRole("button", { name: "New map" }).click();
  await page.locator(".ed-menubar").waitFor({ timeout: 30_000 });
  for (const b of ["Not now", "Leave them"]) await page.getByRole("button", { name: b, exact: true }).first().click({ timeout: 1500 }).catch(() => undefined);
}

test("P8: the Map menu, the panel and its button all say Quick bot test; it plays the mode picked, Made for first", async ({ page }) => {
  const started: Record<string, unknown>[] = [];
  await editorWithMap(page, { result: false, started });
  await page.locator(".ed-menubar .ed-menu-title", { hasText: /^Map$/ }).click();
  await page.locator('.ed-menu-list[aria-label="Map"] button[role=menuitem]').filter({ hasText: "Quick bot test…" }).click();
  const panel = page.locator('section[aria-label="Quick bot test"]');
  await expect(panel).toBeVisible({ timeout: 15_000 });
  const mode = panel.getByRole("combobox", { name: "Mode" });
  await expect(mode).toHaveValue("csdm");
  await expect(mode.locator('optgroup[label="Made for this map"] option')).toHaveText(["Deathmatch"]);
  await shot(page, "quick-bot-test");
  await mode.selectOption("zombie");
  await panel.getByRole("button", { name: "Start the quick bot test" }).click();
  await expect.poll(() => started.length).toBe(1);
  expect(started[0]).toMatchObject({ mode: "zombie" });
});

test("P8: a Quick bot test result opens its full report in Map simulator", async ({ page }) => {
  await editorWithMap(page, { result: true, started: [] });
  await page.locator(".ed-menubar .ed-menu-title", { hasText: /^Map$/ }).click();
  await page.locator('.ed-menu-list[aria-label="Map"] button[role=menuitem]').filter({ hasText: "Quick bot test…" }).click();
  const panel = page.locator('section[aria-label="Quick bot test"]');
  await expect(panel.getByRole("button", { name: "Run the quick bot test again" })).toBeVisible({ timeout: 15_000 });
  await shot(page, "quick-bot-test-result");
  await panel.getByRole("button", { name: "Open the full report in Map simulator" }).click();
  await expect(page.locator(".tools-head h2")).toHaveText("Map simulator");
});

// ---- the Radar maker ----------------------------------------------------------------------------
test("P8: the Radar maker says radar, and after installing, See it in game starts the map", async ({ page }) => {
  const launched: Record<string, unknown>[] = [];
  await fakeAll(page);
  await readyFakes(page);
  const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYGD4DwABBAEAwS2OUAAAAABJRU5ErkJggg==", "base64");
  await page.route("**/api/tools/overview/de_dust2/preview.png*", (r) => r.fulfill({ status: 200, contentType: "image/png", body: png }));
  await page.route("**/api/tools/overview/de_dust2/install", (r) => json(r, { ok: true, message: "Wrote overviews/de_dust2.txt and overviews/de_dust2.bmp." }));
  await page.route("**/api/state", (r) => json(r, { online: false, game_open: false }));
  await page.route("**/api/app/launch", (r) => (launched.push(r.request().postDataJSON()), json(r, { ok: true })));
  await openTool(page, "radar", false);
  await expect(page.getByText("Pick a map to make its radar (overview)")).toBeVisible({ timeout: 20_000 });
  await page.getByText("de_dust2", { exact: true }).last().click();
  await page.getByRole("button", { name: "Install the radar" }).click();
  const see = page.getByRole("button", { name: "See it in game" });
  await expect(see).toBeVisible();
  await expect(page.locator(".ov-done")).toContainText("join as a spectator");
  await shot(page, "radar-installed");
  await see.click();
  await expect.poll(() => launched.length).toBe(1);
  expect(launched[0]).toMatchObject({ map: "de_dust2", restart: false });
  await expect(page.getByText("Join as a spectator and press the overview key").first()).toBeVisible();
});
