// Map editor: the Terrain tool (K). Create a terrain from the panel's numbers and from a drag,
// see the live budget, sculpt with the brush in the 3D view (one stroke is one undo step), see
// the faces too steep to walk and make them walkable, paint by hand and by slope, import a
// heightmap, see a too-big terrain warned about with what to change, the picked-terrain note,
// and Help > Terrain. Screenshots go to LS_TERRAIN_SHOTS (default test-results/terrain).
// Runs against a Tools dev server (docs/TOOLS-DEV.md).
import { expect, test, type Page } from "@playwright/test";
import * as fs from "node:fs";
import * as path from "node:path";

const SHOTS = process.env.LS_TERRAIN_SHOTS || "test-results/terrain";

const api = (page: Page, p: string, body?: unknown) =>
  page.evaluate(
    async ([u, b]) => (await fetch(u as string, b === undefined ? { headers: { "X-Panel": "1" } } : { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify(b) })).json(),
    [p, body] as const,
  );

async function shot(page: Page, name: string) {
  const w = page.viewportSize()?.width ?? 0;
  fs.mkdirSync(SHOTS, { recursive: true });
  // (a moment for the views to draw what changed)
  await page.waitForTimeout(600);
  await page.screenshot({ path: path.join(SHOTS, `${name}-${w}.png`) });
}

async function open(page: Page) {
  await page.addInitScript(() => {
    localStorage.setItem("ls.editor.nav", JSON.stringify({ preset: "unreal", speed: 3 }));
    localStorage.setItem("ls.editor.navHint", "1");
    localStorage.setItem("ls.editor.tour", JSON.stringify({ offered: true, never: true }));
    localStorage.setItem("ls.terrain.radius", "192");
    localStorage.setItem("ls.terrain.strength", "0.5");
    localStorage.setItem("ls.terrain.falloff", "0.5");
    localStorage.setItem("ls.terrain.cell", "64");
  });
  await page.goto("/editor-dev.html");
  await page.getByRole("button", { name: "New map" }).click();
  const leave = page.getByRole("button", { name: "Leave them" });
  if (await leave.waitFor({ timeout: 1500 }).then(() => true, () => false)) await leave.click();
  await page.locator(".ed-pane").first().waitFor();
}

// WebKit reports a fetch that a reload cuts off as a page error ("Fetch API cannot load ... due to
// access control checks"), even one the page catches (editor-insights.spec.ts, editor-flat.spec.ts):
// those, and only while one of this file's reloads is under way, aren't the page's errors.
let reloading = false;
const pageErrors = (page: Page, errors: string[]) =>
  page.on("pageerror", (e) => {
    if (!(reloading && /due to access control checks/.test(String(e)))) errors.push(String(e));
  });
/** The page reloaded and back on the map. */
async function reloadBack(page: Page) {
  reloading = true;
  try {
    await page.reload();
    const back = page.getByRole("button", { name: /^Back to/ });
    if (await back.waitFor({ timeout: 5000 }).then(() => true, () => false)) await back.click();
    await page.locator(".ed-pane").first().waitFor();
  } finally {
    reloading = false;
  }
}

/** An empty map (the new map's starter room taken out), the page caught up. */
async function emptyMap(page: Page) {
  const doc = await api(page, "/api/tools/editor/doc");
  await api(page, "/api/tools/editor/cmd", { op: "delete", brushes: doc.brushes.map((b: { id: number }) => b.id), entities: doc.entities.map((e: { id: number }) => e.id) });
  await reloadBack(page);
}

const panel = (page: Page) => page.getByTestId("terrain-panel");
const heights = async (page: Page, g: number) => (await api(page, `/api/tools/editor/terrain?group=${g}&heights=1`)).heights as number[];

/** The 3D pane's box. */
async function pane(page: Page) {
  const b = await page.locator(".ed-pane").first().boundingBox();
  if (!b) throw new Error("no 3D pane");
  return b;
}

async function stroke(page: Page, from: [number, number], to: [number, number], steps = 12) {
  const b = await pane(page);
  const at = (f: [number, number]) => [b.x + b.width * f[0], b.y + b.height * f[1]] as const;
  const [x0, y0] = at(from);
  const [x1, y1] = at(to);
  await page.mouse.move(x0, y0);
  await page.mouse.down();
  for (let i = 1; i <= steps; i++) await page.mouse.move(x0 + ((x1 - x0) * i) / steps, y0 + ((y1 - y0) * i) / steps);
  await page.mouse.up();
  // (the stroke's last step and the page catching up: the map stops changing)
  await expect.poll(async () => (await api(page, "/api/tools/editor/state")).undo ?? "", { timeout: 15000 }).toMatch(/^(Sculpt|Paint)/);
  await settle(page);
}

/** Waits until the page has caught up with its last edit, undo or redo (its "Working…"). */
async function idle(page: Page) {
  await expect.poll(() => page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { working: number } } }).__lsEditor.getState().working), { timeout: 30000 }).toBe(0);
}

/** Waits until the map's revision has stood still for a second (a stroke's last steps are in). */
async function settle(page: Page) {
  await expect(panel(page)).toHaveAttribute("data-stroking", "0", { timeout: 20000 });
  await idle(page);
  let last = -1;
  for (let i = 0; i < 40; i++) {
    const r = (await api(page, "/api/tools/editor/state")).revision;
    if (r === last) return;
    last = r;
    await page.waitForTimeout(1000);
  }
}

test("terrain: create, sculpt, walkable, paint, heightmap, budget, help", async ({ page }) => {
  test.setTimeout(240_000);
  const errors: string[] = [];
  pageErrors(page, errors);
  await open(page);
  await emptyMap(page);

  // the tool: K, Create, the area typed in
  await page.keyboard.press("k");
  await expect(panel(page)).toBeVisible();
  await page.locator(".editor-options").getByRole("button", { name: "Create", exact: true }).click();
  await expect(panel(page)).toContainText("Drag an area on the ground");
  const fields = panel(page).locator(".terrain-grid2 input");
  for (const [i, v] of [[0, "-768"], [1, "-768"], [2, "768"], [3, "768"]] as const) await fields.nth(i).fill(v);
  await expect(panel(page)).toContainText("24 × 24 cells", { timeout: 10000 });
  await expect(panel(page).locator(".terrain-budget tr")).toHaveCount(6);
  await shot(page, "01-create-area");

  await panel(page).getByRole("button", { name: "Create terrain" }).click();
  await expect(panel(page)).toContainText("Walkable slopes", { timeout: 20000 });
  const list = await api(page, "/api/tools/editor/terrain");
  expect(list.terrains).toHaveLength(1);
  const g = list.terrains[0].group as number;
  expect(list.terrains[0].pieces).toBe(24 * 24 * 2);
  expect(list.terrains[0].detail).toBe(true);
  // framed in the view: picked for a moment, Z, then nothing picked (the tool doesn't need it picked)
  await page.evaluate(async () => {
    const ed = (window as unknown as { __lsEditor: { getState: () => { doc: { brushes: { id: number }[] }; select: (s: object) => void } } }).__lsEditor;
    ed.getState().select({ brushes: ed.getState().doc.brushes.map((b) => b.id), entities: [], face: null });
  });
  await page.keyboard.press("z");
  await page.waitForTimeout(800);
  await page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { select: (s: object) => void } } }).__lsEditor.getState().select({ brushes: [], entities: [], face: null }));
  await shot(page, "02-created");

  // sculpt: a raise stroke across the middle is one undo step
  const flat = await heights(page, g);
  await page.locator(".editor-options").getByRole("button", { name: "Raise", exact: true }).click();
  await stroke(page, [0.3, 0.5], [0.7, 0.5], 16);
  const raised = await heights(page, g);
  expect(Math.max(...raised)).toBeGreaterThan(Math.max(...flat));
  expect(raised.every((z) => Number.isInteger(z))).toBe(true);
  expect((await api(page, "/api/tools/editor/state")).undo).toBe("Sculpt: raise");
  await page.keyboard.press(process.platform === "darwin" ? "Meta+KeyZ" : "Control+KeyZ");
  await expect.poll(async () => (await heights(page, g)).join(","), { timeout: 10000 }).toBe(flat.join(","));
  await idle(page);
  await page.keyboard.press(process.platform === "darwin" ? "Meta+Shift+KeyZ" : "Control+Shift+KeyZ");
  await expect.poll(async () => (await heights(page, g)).join(","), { timeout: 10000 }).toBe(raised.join(","));
  await idle(page);

  // a tall hill held still: too steep in places, shown red
  await page.locator(".editor-options").getByRole("button", { name: "Raise", exact: true }).click();
  const b = await pane(page);
  await page.mouse.move(b.x + b.width * 0.42, b.y + b.height * 0.42);
  await page.mouse.down();
  await page.waitForTimeout(2500);
  await page.mouse.up();
  await settle(page);
  await expect.poll(async () => (await api(page, "/api/tools/editor/terrain?group=" + g)).steep.count, { timeout: 15000 }).toBeGreaterThan(0);
  await page.locator(".editor-options").getByRole("button", { name: "Noise", exact: true }).click();
  await stroke(page, [0.25, 0.65], [0.75, 0.65], 14);
  await page.locator(".editor-options").getByRole("button", { name: "Smooth", exact: true }).click();
  await stroke(page, [0.35, 0.3], [0.6, 0.35], 10);
  await expect(panel(page)).toContainText("too steep");
  await page.mouse.move(b.x + b.width * 0.55, b.y + b.height * 0.45);
  await shot(page, "03-sculpted-steep");

  // make it all walkable: none left
  await panel(page).getByRole("button", { name: "Make it all walkable" }).click();
  await expect(panel(page)).toContainText("players and bots can walk all of it", { timeout: 20000 });
  expect((await api(page, `/api/tools/editor/terrain?group=${g}`)).steep.count).toBe(0);
  await shot(page, "04-walkable");

  // paint by hand with a texture, then by slope with sand and rock
  await page.locator(".editor-options").getByRole("button", { name: "Paint", exact: true }).click();
  await page.locator(".editor-options").getByRole("button", { name: "Brush", exact: true }).click();
  // (the texture the brush paints: the editor's current one)
  await page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { set: (p: object) => void } } }).__lsEditor.getState().set({ texture: "AzGrnd" }));
  await stroke(page, [0.35, 0.55], [0.55, 0.6], 8);
  const rules = panel(page).locator(".terrain-rules input:not([type=number])");
  // (the defaults are natural grass, dirt and rock; swap the dirt for cstrike.wad's)
  await expect(rules.nth(0)).toHaveValue("AzGrass");
  await expect(rules.nth(2)).toHaveValue("-0ikrocka");
  await rules.nth(1).fill("CSTRIKE_FT2DIRT");
  await panel(page).getByRole("button", { name: "Paint by slope" }).click();
  await expect.poll(async () => (await api(page, `/api/tools/editor/terrain?group=${g}`)).rules[1].texture, { timeout: 15000 }).toBe("CSTRIKE_FT2DIRT");
  // the default textures' stock WADs are in the map's list
  expect((await api(page, "/api/tools/editor/doc")).world.wads).toEqual(expect.arrayContaining(["de_aztec.wad", "de_airstrip.wad"]));
  await page.mouse.move(b.x + b.width * 0.5, b.y + b.height * 0.5);
  await shot(page, "05-painted");

  // a heightmap: a dome from a PNG drawn in the page
  const png = await page.evaluate(async () => {
    const c = document.createElement("canvas");
    c.width = c.height = 64;
    const x = c.getContext("2d")!;
    const gr = x.createRadialGradient(32, 32, 2, 32, 32, 32);
    gr.addColorStop(0, "#fff");
    gr.addColorStop(1, "#000");
    x.fillStyle = gr;
    x.fillRect(0, 0, 64, 64);
    return c.toDataURL("image/png").split(",")[1];
  });
  await panel(page).locator("summary", { hasText: "Import a heightmap" }).click();
  await panel(page).locator("input[type=file]").setInputFiles({ name: "dome.png", mimeType: "image/png", buffer: Buffer.from(png, "base64") });
  await expect.poll(async () => (await api(page, "/api/tools/editor/state")).undo, { timeout: 15000 }).toBe("Import heightmap");
  const dome = await heights(page, g);
  expect(dome[12 * 25 + 12]).toBeGreaterThan(dome[0]);
  await shot(page, "06-heightmap");

  // the picked-terrain note with another tool
  await page.keyboard.press("q");
  await page.mouse.click(b.x + b.width * 0.5, b.y + b.height * 0.5);
  await expect(page.locator(".terrain-picked")).toContainText("This is a terrain", { timeout: 10000 });
  await shot(page, "07-picked");

  // a much bigger one: red, with the bigger-cell suggestion
  await page.keyboard.press("k");
  await page.locator(".editor-options").getByRole("button", { name: "Create", exact: true }).click();
  for (const [i, v] of [[0, "-4000"], [1, "-4000"], [2, "4000"], [3, "4000"]] as const) await fields.nth(i).fill(v);
  await panel(page).locator("select").first().selectOption("32");
  await expect(panel(page).locator(".terrain-suggest")).toBeVisible({ timeout: 10000 });
  await expect(panel(page).locator(".terrain-suggest")).toContainText("-unit cells");
  await shot(page, "08-too-big");
  await panel(page).getByRole("button", { name: /^Use \d+-unit cells$/ }).click();
  await expect(panel(page).locator("select").first()).toHaveValue("64");

  // a drag in the 3D view makes an area too
  {
    const p = await pane(page);
    await page.mouse.move(p.x + p.width * 0.3, p.y + p.height * 0.75);
    await page.mouse.down();
    for (let i = 1; i <= 8; i++) await page.mouse.move(p.x + p.width * (0.3 + 0.04 * i), p.y + p.height * (0.75 + 0.01 * i));
    await page.mouse.up();
  }
  await expect.poll(async () => Number(await fields.nth(0).inputValue()), { timeout: 10000 }).not.toBe(-4000);
  await expect(panel(page)).toContainText("cells");
  await shot(page, "09-drag-area");

  // Help > Terrain
  await page.locator(".ed-menubar .ed-menu-title", { hasText: /^Help$/ }).click();
  await page.locator('.ed-menu-list[aria-label="Help"] [role=menuitem]', { hasText: /^Terrain/ }).first().click();
  await expect(page.getByRole("heading", { name: "Terrain" }).first()).toBeVisible();
  await expect(page.locator(".terrain-help")).toContainText("Walkable slopes");
  await shot(page, "10-help");
  await page.keyboard.press("Escape");

  expect(errors, errors.join("\n")).toEqual([]);
});

// ---- second review, batch B5 (REVIEW-2.0-r2.md S-004, S-005, S-022, S-023) ----------------

/** Terrains made through the app (as an agent would), then the page reloaded onto them. */
async function withTerrains(page: Page, specs: { min: [number, number]; max: [number, number]; height: number }[]) {
  const groups: number[] = [];
  for (const s of specs) {
    const r = await api(page, "/api/tools/editor/cmd", { op: "terrain_create", min: s.min, max: s.max, cell: 64, height: s.height, depth: 128, detail: true });
    expect(r.error ?? null).toBeNull();
    groups.push(r.terrain.group as number);
  }
  await reloadBack(page);
  return groups;
}

/** Picks the terrain's first brush (the panel follows the pick), or nothing. */
async function pickTerrain(page: Page, group: number | null) {
  await page.evaluate((g) => {
    const ed = (window as unknown as { __lsEditor: { getState: () => { doc: { brushes: { id: number; group: number | null }[] }; select: (s: object) => void } } }).__lsEditor;
    const b = g == null ? [] : [ed.getState().doc.brushes.find((x) => x.group === g)!.id];
    ed.getState().select({ brushes: b, entities: [], face: null });
  }, group);
}

/** The 3D view framed on everything, then nothing picked. */
async function frameAll(page: Page) {
  await page.evaluate(() => {
    const ed = (window as unknown as { __lsEditor: { getState: () => { doc: { brushes: { id: number }[] }; select: (s: object) => void } } }).__lsEditor;
    ed.getState().select({ brushes: ed.getState().doc.brushes.map((b) => b.id), entities: [], face: null });
  });
  await page.keyboard.press("z");
  await page.waitForTimeout(800);
  await pickTerrain(page, null);
}

const threeDStopped = (page: Page) => page.getByText("The 3D view stopped");

test("terrain: an area past the world's edge says why in red, and the views keep drawing (S-004)", async ({ page }) => {
  test.setTimeout(120_000);
  const errors: string[] = [];
  pageErrors(page, errors);
  await open(page);
  await emptyMap(page);
  // (a thin wall at the world's east edge, for the Top view to frame there later)
  await api(page, "/api/tools/editor/cmd", { op: "add_box", min: [4064, -512, -16], max: [4096, 512, 0], texture: "CRATE01" });
  await withTerrains(page, []);
  await page.keyboard.press("k");
  await page.locator(".editor-options").getByRole("button", { name: "Create", exact: true }).click();
  const fields = panel(page).locator(".terrain-grid2 input");
  // a good area first: the grid and the budget
  for (const [i, v] of [[0, "2048"], [1, "-512"], [2, "3072"], [3, "512"]] as const) await fields.nth(i).fill(v);
  await expect(panel(page)).toContainText("16 × 16 cells", { timeout: 10000 });
  // one cell wide at the world's east edge: rounded to a whole 64-unit cell it reaches past 4096
  await fields.nth(0).fill("4064");
  await fields.nth(2).fill("4096");
  // (the views keep drawing: no "The 3D view stopped", nothing thrown)
  await page.waitForTimeout(1500);
  await expect(threeDStopped(page)).toHaveCount(0);
  expect(errors, errors.join("\n")).toEqual([]);
  await expect(panel(page).getByTestId("terrain-estimate-error")).toContainText("past the edge of the world", { timeout: 10000 });
  await expect(panel(page).getByRole("button", { name: "Create terrain" })).toBeDisabled();
  // the area is drawn as typed, in red, its label saying why; the 3D view keeps drawing
  await expect(page.getByTestId("terrain-area-label").first()).toContainText("past the edge of the world");
  await expect(page.getByTestId("terrain-area-label").first()).toHaveClass(/terrain-area-bad/);
  await page.waitForTimeout(1500);
  await expect(threeDStopped(page)).toHaveCount(0);
  await shot(page, "11-past-the-edge");
  // (the Top view, zoomed out to the world's edge: the red area and its label)
  await page.getByRole("button", { name: "Top", exact: true }).first().click();
  await page.waitForTimeout(500);
  await frameAll(page);
  await expect(threeDStopped(page)).toHaveCount(0);
  await shot(page, "11b-past-the-edge-top");
  await page.getByRole("button", { name: "3D", exact: true }).first().click();
  // back inside: the error goes, the grid comes back, Create works again
  await fields.nth(0).fill("3584");
  await expect(panel(page).getByTestId("terrain-estimate-error")).toHaveCount(0, { timeout: 10000 });
  await expect(panel(page)).toContainText("8 × 16 cells");
  await expect(panel(page).getByRole("button", { name: "Create terrain" })).toBeEnabled();
  await expect(threeDStopped(page)).toHaveCount(0);
  await shot(page, "12-back-inside");
  expect(errors, errors.join("\n")).toEqual([]);
});

test("terrain: a press lost to another window or the system ends the stroke and frees the camera (S-005)", async ({ page, browserName }) => {
  test.setTimeout(240_000);
  const errors: string[] = [];
  pageErrors(page, errors);
  await open(page);
  await emptyMap(page);
  const [g] = await withTerrains(page, [{ min: [-768, -768], max: [768, 768], height: 0 }]);
  await page.keyboard.press("k");
  await expect(panel(page)).toContainText("Walkable slopes", { timeout: 20000 });
  await frameAll(page);
  await page.locator(".editor-options").getByRole("button", { name: "Raise", exact: true }).click();
  // (the press's pointer, for the events the system would send)
  await page.evaluate(() => window.addEventListener("pointerdown", (e) => ((window as unknown as { __pid: number }).__pid = e.pointerId), true));
  const b = await pane(page);
  const cx = b.x + b.width * 0.5;
  const cy = b.y + b.height * 0.5;
  for (const how of ["pointercancel", "blur", "lostpointercapture", "hidden"] as const) {
    // (framed again: the camera is free once the stroke ends, and the button still down may move it)
    await frameAll(page);
    const before = (await api(page, "/api/tools/editor/state")).revision as number;
    await page.mouse.move(cx, cy);
    await page.mouse.down();
    await page.mouse.move(cx + 30, cy + 10, { steps: 4 });
    await expect(panel(page)).toHaveAttribute("data-stroking", "1");
    await page.waitForTimeout(400);
    const lost = await page.evaluate(
      ([how, x, y]) => {
        const pid = (window as unknown as { __pid: number }).__pid;
        const captured = [...document.querySelectorAll("*")].find((e) => e.hasPointerCapture?.(pid)) ?? null;
        if (how === "blur") window.dispatchEvent(new Event("blur"));
        else if (how === "pointercancel") (document.elementFromPoint(x as number, y as number) ?? window).dispatchEvent(new PointerEvent("pointercancel", { pointerId: pid, bubbles: true }));
        else if (how === "lostpointercapture") captured?.releasePointerCapture(pid);
        else {
          Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "hidden" });
          document.dispatchEvent(new Event("visibilitychange"));
          delete (document as unknown as { visibilityState?: string }).visibilityState;
        }
        return { captured: !!captured };
      },
      [how, cx, cy] as const,
    );
    // (WebKit fires lostpointercapture when it next handles a pointer event, as the spec has it,
    // not at the release: the next move ends the stroke there, before the move itself is handled)
    if (how === "lostpointercapture" && browserName === "webkit") await page.mouse.move(cx + 31, cy + 10);
    await expect(panel(page)).toHaveAttribute("data-stroking", "0", { timeout: 20000 });
    await idle(page);
    // the button is still down here, but nothing sculpts any more: not held still, not moved
    const h1 = (await heights(page, g)).join(",");
    await page.mouse.move(cx - 40, cy - 20, { steps: 4 });
    await page.waitForTimeout(1500);
    expect((await heights(page, g)).join(","), how).toBe(h1);
    const st = await api(page, "/api/tools/editor/state");
    expect(st.undo, how).toBe("Sculpt: raise");
    expect(st.revision, how).toBeGreaterThan(before);
    // (the stroke had the pointer: the press keeps its moves over the panels too)
    expect(lost.captured, how).toBe(true);
    await page.mouse.up();
  }
  await shot(page, "13-lost-press-ended");
  // one stroke after it all works as before, as one undo step
  const flat = (await heights(page, g)).join(",");
  await stroke(page, [0.4, 0.4], [0.6, 0.45], 10);
  expect((await heights(page, g)).join(",")).not.toBe(flat);

  // Create: a drag lost to another window keeps the area drawn so far, and later moves leave it
  await page.locator(".editor-options").getByRole("button", { name: "Create", exact: true }).click();
  const fields = panel(page).locator(".terrain-grid2 input");
  const p = await pane(page);
  await page.mouse.move(p.x + p.width * 0.3, p.y + p.height * 0.75);
  await page.mouse.down();
  await page.mouse.move(p.x + p.width * 0.45, p.y + p.height * 0.8, { steps: 6 });
  await expect.poll(async () => (await fields.nth(0).inputValue()) !== "", { timeout: 10000 }).toBe(true);
  await page.evaluate(() => window.dispatchEvent(new Event("blur")));
  const area = await Promise.all([0, 1, 2, 3].map((i) => fields.nth(i).inputValue()));
  await page.mouse.move(p.x + p.width * 0.7, p.y + p.height * 0.9, { steps: 6 });
  await page.waitForTimeout(500);
  expect(await Promise.all([0, 1, 2, 3].map((i) => fields.nth(i).inputValue()))).toEqual(area);
  await page.mouse.up();
  await shot(page, "14-lost-create-drag");
  expect(errors, errors.join("\n")).toEqual([]);
});

test("terrain: a heightmap picked again imports again; another terrain brings its own heights; unpainted slope rules survive refreshes (S-022, S-023)", async ({ page }) => {
  test.setTimeout(240_000);
  const errors: string[] = [];
  pageErrors(page, errors);
  await open(page);
  await emptyMap(page);
  const [g1, g2] = await withTerrains(page, [
    { min: [-1536, -1536], max: [-256, -256], height: 0 },
    { min: [256, 256], max: [1536, 1536], height: 256 },
  ]);
  await page.keyboard.press("k");
  await frameAll(page);
  await pickTerrain(page, g1);
  await expect(panel(page)).toContainText("Walkable slopes", { timeout: 20000 });
  await expect(panel(page)).toContainText("Ground from 0 to 0");

  // S-022: a dome from a PNG, then the same file again after a higher White: it imports again
  const png = await page.evaluate(async () => {
    const c = document.createElement("canvas");
    c.width = c.height = 32;
    const x = c.getContext("2d")!;
    const gr = x.createRadialGradient(16, 16, 1, 16, 16, 16);
    gr.addColorStop(0, "#fff");
    gr.addColorStop(1, "#000");
    x.fillStyle = gr;
    x.fillRect(0, 0, 32, 32);
    return c.toDataURL("image/png").split(",")[1];
  });
  const file = { name: "dome.png", mimeType: "image/png", buffer: Buffer.from(png, "base64") };
  await panel(page).locator("summary", { hasText: "Import a heightmap" }).click();
  const hm = panel(page).locator("details", { has: page.locator("summary", { hasText: "Import a heightmap" }) });
  const black = hm.locator(".terrain-grid2 input").nth(0);
  const white = hm.locator(".terrain-grid2 input").nth(1);
  await expect(black).toHaveValue("0");
  await expect(white).toHaveValue("512");
  const input = panel(page).getByTestId("terrain-heightmap-file");
  let rev = (await api(page, "/api/tools/editor/state")).revision as number;
  await input.setInputFiles(file);
  await expect.poll(async () => (await api(page, "/api/tools/editor/state")).revision, { timeout: 15000 }).toBeGreaterThan(rev);
  await expect(hm.locator(".terrain-file")).toHaveAttribute("aria-busy", "false", { timeout: 15000 });
  const top1 = Math.max(...(await heights(page, g1)));
  expect(top1).toBeGreaterThan(300);
  expect(top1).toBeLessThanOrEqual(512);
  // (emptied after the pick: the browser fires again for the same file)
  expect(await input.inputValue()).toBe("");
  await white.fill("1024");
  await white.press("Tab");
  rev = (await api(page, "/api/tools/editor/state")).revision as number;
  await input.setInputFiles(file);
  await expect.poll(async () => (await api(page, "/api/tools/editor/state")).revision, { timeout: 15000 }).toBeGreaterThan(rev);
  await expect(hm.locator(".terrain-file")).toHaveAttribute("aria-busy", "false", { timeout: 15000 });
  expect(Math.max(...(await heights(page, g1)))).toBeGreaterThan(top1 + 200);
  expect((await api(page, "/api/tools/editor/state")).undo).toBe("Import heightmap");
  await shot(page, "15-heightmap-again");
  // another terrain: its own Black and White (it sits at 256)
  await black.fill("-64");
  await black.press("Tab");
  await pickTerrain(page, g2);
  await expect(panel(page)).toContainText("Ground from 256 to 256", { timeout: 15000 });
  await panel(page).locator("summary", { hasText: "Import a heightmap" }).click();
  await expect(hm.locator(".terrain-grid2 input").nth(0)).toHaveValue("256");
  await expect(hm.locator(".terrain-grid2 input").nth(1)).toHaveValue("768");
  await shot(page, "16-heightmap-other-terrain");

  // S-023: a rule typed but not painted stays through refreshes: a setting toggled here, an agent's edit
  const rules = panel(page).locator(".terrain-rules input:not([type=number])");
  await expect(rules.nth(1)).not.toHaveValue("CSTRIKE_FT2DIRT");
  await rules.nth(1).fill("CSTRIKE_FT2DIRT");
  const angle = panel(page).locator(".terrain-rules input[type=number]").first();
  await angle.fill("33");
  await angle.press("Tab");
  await panel(page).locator("summary", { hasText: /^Settings$/ }).click();
  rev = (await api(page, "/api/tools/editor/state")).revision as number;
  await panel(page).getByLabel("Textures follow the slope").click();
  await expect.poll(async () => (await api(page, "/api/tools/editor/state")).revision, { timeout: 15000 }).toBeGreaterThan(rev);
  await idle(page);
  rev = (await api(page, "/api/tools/editor/state")).revision as number;
  await api(page, "/api/tools/editor/cmd", { op: "add_box", min: [2048, 2048, 0], max: [2112, 2112, 64], texture: "CRATE01" });
  await expect.poll(() => page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { doc: { revision: number } } } }).__lsEditor.getState().doc.revision), { timeout: 15000 }).toBeGreaterThan(rev);
  await page.waitForTimeout(1200);
  await expect(rules.nth(1)).toHaveValue("CSTRIKE_FT2DIRT");
  await expect(angle).toHaveValue("33");
  await panel(page).locator(".terrain-rules").scrollIntoViewIfNeeded();
  await shot(page, "17-rules-kept");
  // painted, they're the terrain's; a change from elsewhere to a table with no edits comes in
  await panel(page).getByRole("button", { name: "Paint by slope" }).click();
  await expect.poll(async () => (await api(page, `/api/tools/editor/terrain?group=${g2}`)).rules[1].texture, { timeout: 15000 }).toBe("CSTRIKE_FT2DIRT");
  const saved = (await api(page, `/api/tools/editor/terrain?group=${g2}`)).rules as { texture: string; up_to: number }[];
  const theirs = saved.map((r, i) => (i === 0 ? { ...r, texture: "CRATE01" } : r));
  expect((await api(page, "/api/tools/editor/cmd", { op: "terrain_paint", group: g2, mode: "slope", rules: theirs })).error ?? null).toBeNull();
  await expect(rules.nth(0)).toHaveValue("CRATE01", { timeout: 15000 });
  await expect(rules.nth(1)).toHaveValue("CSTRIKE_FT2DIRT");
  expect(errors, errors.join("\n")).toEqual([]);
});
