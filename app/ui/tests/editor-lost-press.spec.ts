// Map editor: a press that never gets its pointerup (Alt+Tab while holding the button, a touch the
// Deck's system takes over, the view losing the pointer) ends the drag it started
// (common/pointerHold.ts, second 2.0 review S-005 and the same class everywhere in the editor):
// - a face pushed in 3D keeps what it got to as one undo step, then the mouse moves nothing more;
// - in the Top view, a box being drawn makes nothing, a selection box picks nothing, and a picked
//   brush being moved stays where it was (no undo step), each with the camera free again;
// - the 3D Move gizmo's drag is one undo step when let go, and lost it moves nothing and stops
//   following the mouse.
// Runs on editor-dev.html against the tools dev server. LS_SHOTS=<folder>: pictures of each state.
import { expect, test, type Page } from "@playwright/test";

const api = (page: Page, path: string, body?: unknown) =>
  page.evaluate(
    async ([p, b]) => (await fetch(p as string, b === undefined ? { headers: { "X-Panel": "1" } } : { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify(b) })).json(),
    [path, body] as const,
  );

async function shot(page: Page, name: string) {
  const dir = process.env.LS_SHOTS;
  const path = dir ? `${dir}/lost-${name}-${page.viewportSize()!.width}.png` : test.info().outputPath(`${name}.png`);
  await page.waitForTimeout(400);
  await page.screenshot({ path });
}

type Ed = { getState: () => { doc: { brushes: { id: number }[]; revision: number }; sel: { brushes: number[] }; preview: unknown; working: number; select: (s: object) => void } };

/** Pages that are reloading (openWithBox): WebKit reports a fetch the old page had in flight as a page
 *  error ("Fetch API cannot load ... due to access control checks"), the 3D view's models, the long
 *  polls; not the page's error, as in editor-insights.spec.ts. Only then. */
const reloading = new WeakSet<Page>();
const pageErrors = (page: Page) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => {
    if (reloading.has(page) && /due to access control checks/.test(String(e))) return;
    errors.push(String(e));
  });
  return errors;
};

async function openWithBox(page: Page) {
  await page.addInitScript(() => {
    localStorage.setItem("ls.editor.nav", JSON.stringify({ preset: "unreal", speed: 3 }));
    localStorage.setItem("ls.editor.navHint", "1");
    localStorage.setItem("ls.editor.tour", JSON.stringify({ offered: true, never: true }));
  });
  await page.goto("/editor-dev.html");
  await page.getByRole("button", { name: "New map" }).click();
  const leave = page.getByRole("button", { name: "Leave them" });
  if (await leave.waitFor({ timeout: 1500 }).then(() => true, () => false)) await leave.click();
  await page.locator(".ed-pane").first().waitFor();
  const d0 = await api(page, "/api/tools/editor/doc");
  await api(page, "/api/tools/editor/cmd", { op: "delete", brushes: d0.brushes.map((b: { id: number }) => b.id), entities: d0.entities.map((e: { id: number }) => e.id) });
  // (the push spec's box: its corner is on the starting camera's line, its top face under the middle)
  const r = await api(page, "/api/tools/editor/cmd", { op: "add_box", min: [-192, -64, 0], max: [-64, 64, 128], texture: "CRATE01" });
  const id = r.created.brushes[0] as number;
  reloading.add(page);
  await page.reload();
  const back = page.getByRole("button", { name: /^Back to/ });
  if (await back.waitFor({ timeout: 5000 }).then(() => true, () => false)) await back.click();
  await page.locator(".ed-pane").first().waitFor();
  await page.waitForTimeout(2500);
  reloading.delete(page);
  // (the press's pointer, for the events the system would send)
  await page.evaluate(() => window.addEventListener("pointerdown", (e) => ((window as unknown as { __pid: number }).__pid = e.pointerId), true));
  return id;
}

const bounds = async (page: Page, id: number) => {
  const b = (await api(page, "/api/tools/editor/doc")).brushes.find((x: { id: number }) => x.id === id);
  return JSON.stringify([b?.min, b?.max]);
};
/** What the page's editor store says now: its work in hand, the drag preview, the pick. */
const store = (page: Page) =>
  page.evaluate(() => {
    const s = (window as unknown as { __lsEditor: Ed }).__lsEditor.getState();
    return { working: s.working, preview: s.preview != null, picked: s.sel.brushes };
  });
const idle = (page: Page) => expect.poll(async () => (await store(page)).working, { timeout: 30000 }).toBe(0);

/** The press is lost: the system cancels it, the window loses focus, or the view loses the pointer. */
async function lose(page: Page, how: "pointercancel" | "blur" | "lostpointercapture", at: [number, number]) {
  return page.evaluate(
    ([how, x, y]) => {
      const pid = (window as unknown as { __pid: number }).__pid;
      const captured = [...document.querySelectorAll("*")].find((e) => e.hasPointerCapture?.(pid)) ?? null;
      if (how === "blur") window.dispatchEvent(new Event("blur"));
      else if (how === "pointercancel") (document.elementFromPoint(x as number, y as number) ?? window).dispatchEvent(new PointerEvent("pointercancel", { pointerId: pid, bubbles: true }));
      else captured?.releasePointerCapture(pid);
      return !!captured;
    },
    [how, at[0], at[1]] as const,
  );
}

test("a face push lost mid-drag keeps what it got to as one undo step, then moves nothing", async ({ page }) => {
  const errors = pageErrors(page);
  const id = await openWithBox(page);
  await page.locator(".ed-layouts button").nth(0).click(); // Single
  for (const how of ["pointercancel", "lostpointercapture", "blur"] as const) {
    const r = (await page.locator(".ed-pane").first().boundingBox())!;
    const mid: [number, number] = [r.x + r.width / 2, r.y + r.height / 2];
    await page.mouse.click(...mid);
    await expect(page.locator(".ed-selsize")).toContainText("1 picked");
    const before = await bounds(page, id);
    await page.mouse.move(...mid);
    await page.mouse.down();
    await page.mouse.move(mid[0], mid[1] - 35, { steps: 5 });
    await page.mouse.move(mid[0], mid[1] - 60, { steps: 6 });
    await expect.poll(() => bounds(page, id), { timeout: 10000 }).not.toBe(before);
    const captured = await lose(page, how, [mid[0], mid[1] - 60]);
    await idle(page);
    const got = await bounds(page, id);
    // the button still down here: the face goes no further, and doesn't come back either
    await page.mouse.move(mid[0], mid[1] - 140, { steps: 8 });
    await page.mouse.move(mid[0], mid[1] + 10, { steps: 8 });
    await page.waitForTimeout(800);
    expect(await bounds(page, id), how).toBe(got);
    expect((await api(page, "/api/tools/editor/state")).undo, how).toBe("Move face");
    // (the push had the pointer: its moves came over the panels too)
    if (how !== "blur") expect(captured, how).toBe(true);
    await page.mouse.up();
    if (how === "pointercancel") await shot(page, "push");
    // one undo step takes all of it back
    await page.keyboard.press(process.platform === "darwin" ? "Meta+KeyZ" : "Control+KeyZ");
    await expect.poll(() => bounds(page, id), { timeout: 10000 }).toBe(before);
    await idle(page);
  }
  // and a push after it all works as before
  const r = (await page.locator(".ed-pane").first().boundingBox())!;
  const mid: [number, number] = [r.x + r.width / 2, r.y + r.height / 2];
  const before = await bounds(page, id);
  await page.mouse.move(...mid);
  await page.mouse.down();
  await page.mouse.move(mid[0], mid[1] - 60, { steps: 8 });
  await page.mouse.up();
  await expect.poll(() => bounds(page, id), { timeout: 10000 }).not.toBe(before);
  expect(errors, errors.join("\n")).toEqual([]);
});

test("in the Top view a lost press draws no box, picks nothing and moves nothing", async ({ page }) => {
  const errors = pageErrors(page);
  const id = await openWithBox(page);
  await page.locator(".ed-layouts button").nth(0).click(); // Single
  await page.getByRole("button", { name: "Top", exact: true }).first().click();
  // the box framed in the middle, picked
  await page.evaluate((b) => (window as unknown as { __lsEditor: Ed }).__lsEditor.getState().select({ brushes: [b], entities: [], face: null }), id);
  await page.keyboard.press("z");
  await page.waitForTimeout(800);
  const r = (await page.locator(".ed-pane").first().boundingBox())!;
  const at = (fx: number, fy: number): [number, number] => [r.x + r.width * fx, r.y + r.height * fy];
  const count = async () => (await api(page, "/api/tools/editor/doc")).brushes.length as number;

  // a picked brush dragged in the view, lost: it stays where it was, nothing to undo
  const before = await bounds(page, id);
  const rev = (await api(page, "/api/tools/editor/state")).revision;
  const c = at(0.5, 0.5);
  await page.mouse.move(...c);
  await page.mouse.down();
  await page.mouse.move(c[0] + 80, c[1] + 40, { steps: 8 });
  expect((await store(page)).preview).toBe(true);
  await lose(page, "pointercancel", [c[0] + 80, c[1] + 40]);
  await expect.poll(async () => (await store(page)).preview).toBe(false);
  await page.mouse.move(c[0] + 160, c[1] + 80, { steps: 6 });
  await page.mouse.up();
  await page.waitForTimeout(600);
  expect(await bounds(page, id)).toBe(before);
  expect((await api(page, "/api/tools/editor/state")).revision).toBe(rev);
  await shot(page, "flat-move");

  // a selection box from empty space, lost: no box left on screen, the pick unchanged
  const a = at(0.06, 0.1);
  await page.mouse.move(...a);
  await page.mouse.down();
  await page.mouse.move(a[0] + 120, a[1] + 90, { steps: 8 });
  await expect(page.locator(".editor-screen-rect")).toHaveCount(1);
  await lose(page, "blur", [a[0] + 120, a[1] + 90]);
  await expect(page.locator(".editor-screen-rect")).toHaveCount(0);
  await page.mouse.move(a[0] + 200, a[1] + 150, { steps: 4 });
  await page.mouse.up();
  expect((await store(page)).picked).toEqual([id]);
  await shot(page, "marquee");

  // a box being drawn, lost: nothing made, no ghost
  await page.keyboard.press("b");
  const n0 = await count();
  await page.mouse.move(...a);
  await page.mouse.down();
  await page.mouse.move(a[0] + 120, a[1] + 90, { steps: 8 });
  await lose(page, "pointercancel", [a[0] + 120, a[1] + 90]);
  await page.mouse.move(a[0] + 200, a[1] + 150, { steps: 4 });
  await page.mouse.up();
  await page.waitForTimeout(800);
  expect(await count()).toBe(n0);
  await shot(page, "box");
  // a box drawn after it all is made as before (the view's controls are free again)
  await page.mouse.move(...a);
  await page.mouse.down();
  await page.mouse.move(a[0] + 120, a[1] + 90, { steps: 8 });
  await page.mouse.up();
  await expect.poll(count, { timeout: 10000 }).toBe(n0 + 1);
  expect(errors, errors.join("\n")).toEqual([]);
});

type Gizmo = { axis: string | null; dragging: boolean; camera: unknown; worldPosition: { clone: () => { project: (c: unknown) => { x: number; y: number } } }; domElement: HTMLElement };
/** A spot on the 3D gizmo the mouse grabs (one of its arrows or planes, read from its hover). */
async function gizmoSpot(page: Page): Promise<[number, number]> {
  const c = await page.evaluate(() => {
    const g = (window as unknown as { __lsGizmo?: Gizmo }).__lsGizmo;
    if (!g) return null;
    const v = g.worldPosition.clone().project(g.camera);
    const r = g.domElement.getBoundingClientRect();
    return [r.left + ((v.x + 1) / 2) * r.width, r.top + ((1 - v.y) / 2) * r.height] as [number, number];
  });
  expect(c, "the gizmo is up").not.toBeNull();
  for (const rad of [36, 48, 60, 24, 72, 90, 110])
    for (let k = 0; k < 12; k++) {
      const p: [number, number] = [c![0] + rad * Math.cos((k * Math.PI) / 6), c![1] + rad * Math.sin((k * Math.PI) / 6)];
      await page.mouse.move(...p);
      if (await page.evaluate(() => (window as unknown as { __lsGizmo?: Gizmo }).__lsGizmo?.axis ?? null)) return p;
    }
  throw new Error("no gizmo handle found around its middle");
}

test("a 3D gizmo move is one undo step; lost mid-drag it moves nothing and stops following", async ({ page }) => {
  const errors = pageErrors(page);
  const id = await openWithBox(page);
  await page.locator(".ed-layouts button").nth(0).click(); // Single
  await page.evaluate((b) => (window as unknown as { __lsEditor: Ed }).__lsEditor.getState().select({ brushes: [b], entities: [], face: null }), id);
  await page.locator('[data-cmd="tool.move"]').first().click();
  await page.waitForTimeout(800);
  const gizmo = () => page.evaluate(() => (window as unknown as { __lsGizmo?: Gizmo }).__lsGizmo?.dragging ?? null);
  const before = await bounds(page, id);

  // dragged and let go: moved, one undo step, Undo puts it back
  {
    const g = await gizmoSpot(page);
    await page.mouse.down();
    await page.mouse.move(g[0] + 70, g[1] + 30, { steps: 8 });
    expect((await store(page)).preview).toBe(true);
    await page.mouse.up();
    await expect.poll(() => bounds(page, id), { timeout: 10000 }).not.toBe(before);
    await idle(page);
    expect((await api(page, "/api/tools/editor/state")).undo).toBeTruthy();
    await page.keyboard.press(process.platform === "darwin" ? "Meta+KeyZ" : "Control+KeyZ");
    await expect.poll(() => bounds(page, id), { timeout: 10000 }).toBe(before);
    await idle(page);
  }

  // lost mid-drag (the system cancels it, or Alt+Tab): it ends, nothing moves or is sent
  for (const how of ["pointercancel", "blur"] as const) {
    const rev = (await api(page, "/api/tools/editor/state")).revision;
    const g = await gizmoSpot(page);
    await page.mouse.down();
    await page.mouse.move(g[0] + 70, g[1] + 30, { steps: 8 });
    expect((await store(page)).preview, how).toBe(true);
    expect(await gizmo(), how).toBe(true);
    await lose(page, how, [g[0] + 70, g[1] + 30]);
    expect(await gizmo(), `${how}: the gizmo let go`).toBe(false);
    expect((await store(page)).preview, how).toBe(false);
    // the button still down here: nothing follows the mouse
    await page.mouse.move(g[0] + 160, g[1] + 60, { steps: 8 });
    await page.waitForTimeout(400);
    expect((await store(page)).preview, how).toBe(false);
    await page.mouse.up();
    await page.waitForTimeout(600);
    expect(await bounds(page, id), how).toBe(before);
    expect((await api(page, "/api/tools/editor/state")).revision, how).toBe(rev);
    if (how === "blur") await shot(page, "gizmo");
  }
  expect(errors, errors.join("\n")).toEqual([]);
});
