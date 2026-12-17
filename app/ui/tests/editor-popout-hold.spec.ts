// Map editor: a press-and-drag in a panel opened in its own window (Dock's "Open in its own window")
// is heard in that window (common/pointerHold.ts, third 2.0 review T-008):
// - scrubbing Location's X in a popped-out Inspect moves the picked brush, ends on the let-go
//   (one undo step), and the main window's mouse moves afterwards move nothing;
// - dragging a row onto a folder in a popped-out Outline puts it in that folder, and nothing is
//   left following the main window's mouse.
// Runs on editor-dev.html against the tools dev server, in Chromium and WebKit:
//   LS_VITE_PORT=<vite> npx playwright test editor-popout-hold --project=large --project=webkit
import { expect, test, type Page } from "@playwright/test";

const api = (page: Page, path: string, body?: unknown) =>
  page.evaluate(
    async ([p, b]) => (await fetch(p as string, b === undefined ? { headers: { "X-Panel": "1" } } : { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify(b) })).json(),
    [path, body] as const,
  );

async function shot(page: Page, name: string) {
  const dir = process.env.LS_SHOTS;
  const path = dir ? `${dir}/popout-${name}.png` : test.info().outputPath(`${name}.png`);
  await page.waitForTimeout(300);
  await page.screenshot({ path });
}

// (WebKit says "access control checks" for a fetch cut off by a reload or a closing window: not ours, as in
// editor-ramp.spec.ts)
type Brush = { id: number; min: number[]; max: number[]; group?: number | null };

/** A new map with two boxes (the first in a folder "Crates"), the editor read again. */
async function openWithBoxes(page: Page) {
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
  const a = (await api(page, "/api/tools/editor/cmd", { op: "add_box", min: [-192, -64, 0], max: [-64, 64, 128], texture: "CRATE01" })).created.brushes[0] as number;
  const b = (await api(page, "/api/tools/editor/cmd", { op: "add_box", min: [64, -64, 0], max: [192, 64, 128], texture: "CRATE01" })).created.brushes[0] as number;
  await api(page, "/api/tools/editor/cmd", { op: "group", name: "Crates", brushes: [a] });
  await page.reload();
  const back = page.getByRole("button", { name: /^Back to/ });
  if (await back.waitFor({ timeout: 5000 }).then(() => true, () => false)) await back.click();
  await page.locator(".ed-pane").first().waitFor();
  await page.waitForTimeout(1500);
  return { a, b };
}

const brush = async (page: Page, id: number) => ((await api(page, "/api/tools/editor/doc")).brushes as Brush[]).find((x) => x.id === id)!;
const at = async (page: Page, id: number) => JSON.stringify((await brush(page, id)).min);
const idle = (page: Page) => expect.poll(() => page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { working: number } } }).__lsEditor.getState().working), { timeout: 30000 }).toBe(0);

/** Opens panel `title` in a window of its own (the ⋯ of the area its tab is in). */
async function popOut(page: Page, title: string) {
  await page.getByRole("tab", { name: title, exact: true }).first().click();
  const popup = page.waitForEvent("popup", { timeout: 10_000 });
  await page.locator("[data-dock-strip]").filter({ has: page.getByRole("tab", { name: title, exact: true }) }).getByRole("button", { name: "Panel options" }).click();
  await page.getByRole("menu", { name: "Panel options" }).getByRole("menuitem", { name: "Open in its own window" }).click();
  const w = await popup;
  await w.waitForLoadState();
  await w.setViewportSize({ width: 420, height: 720 });
  return w;
}

/** The mouse wandering over the main editor's views, no button down. */
async function wander(page: Page) {
  const r = (await page.locator(".ed-pane").first().boundingBox())!;
  await page.mouse.move(r.x + r.width * 0.3, r.y + r.height * 0.4);
  await page.mouse.move(r.x + r.width * 0.7, r.y + r.height * 0.6, { steps: 12 });
  await page.mouse.move(r.x + r.width * 0.2, r.y + r.height * 0.7, { steps: 12 });
  await page.waitForTimeout(800);
}

test("scrubbing Location in a popped-out Inspect moves the pick, and ends there", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => !/access control checks/.test(String(e)) && errors.push(String(e)));
  const { b } = await openWithBoxes(page);
  await page.evaluate((id) => (window as unknown as { __lsEditor: { getState: () => { select: (s: object) => void } } }).__lsEditor.getState().select({ brushes: [id], entities: [], face: null }), b);
  const w = await popOut(page, "Inspect");
  w.on("pageerror", (e) => !/access control checks/.test(String(e)) && errors.push(String(e)));
  const x = w.locator(".p5-xf-row", { hasText: "Location" }).locator(".p5-xf-axis").first();
  await x.waitFor();
  const before = await at(page, b);
  const r = (await x.boundingBox())!;
  const from = { x: r.x + r.width / 2, y: r.y + r.height / 2 };
  await w.mouse.move(from.x, from.y);
  await w.mouse.down();
  await w.mouse.move(from.x + 30, from.y, { steps: 5 });
  await w.mouse.move(from.x + 90, from.y, { steps: 8 });
  await expect(w.locator(".p5-xf-field.scrubbing")).toHaveCount(1);
  await expect.poll(() => at(page, b), { timeout: 10000 }).not.toBe(before);
  await w.mouse.up();
  await expect(w.locator(".p5-xf-field.scrubbing")).toHaveCount(0);
  await idle(page);
  const moved = await brush(page, b);
  expect(moved.min[0]).toBeGreaterThan(64);
  expect(moved.min.slice(1)).toEqual([-64, 0]);
  await shot(w, "inspect-scrubbed");
  // the main window's mouse afterwards: nothing follows it
  await wander(page);
  await idle(page);
  expect(await at(page, b)).toBe(JSON.stringify(moved.min));
  // one undo step takes the scrub back
  await page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { undo: () => void } } }).__lsEditor.getState().undo());
  await expect.poll(() => at(page, b), { timeout: 10000 }).toBe(before);
  // a press in the popped-out window lost to the system (its window loses focus): it ends too
  await w.mouse.move(from.x, from.y);
  await w.mouse.down();
  await w.mouse.move(from.x + 40, from.y, { steps: 5 });
  await expect(w.locator(".p5-xf-field.scrubbing")).toHaveCount(1);
  await w.evaluate(() => window.dispatchEvent(new Event("blur")));
  await expect(w.locator(".p5-xf-field.scrubbing")).toHaveCount(0);
  await idle(page);
  const kept = await at(page, b);
  await w.mouse.move(from.x + 120, from.y, { steps: 6 });
  await w.mouse.up();
  await wander(page);
  await idle(page);
  expect(await at(page, b), "a lost scrub keeps what it got to, and goes no further").toBe(kept);
  expect(errors, errors.join("\n")).toEqual([]);
});

test("dragging a row onto a folder in a popped-out Outline puts it there", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => !/access control checks/.test(String(e)) && errors.push(String(e)));
  const { b } = await openWithBoxes(page);
  const w = await popOut(page, "Outline");
  w.on("pageerror", (e) => !/access control checks/.test(String(e)) && errors.push(String(e)));
  const folder = w.locator(".ed-ol-row.ed-ol-group", { hasText: "Crates" });
  await folder.waitFor();
  // (the world's brushes are folded at first)
  await w.locator(".ed-ol-head").filter({ hasText: "World brushes" }).getByRole("button", { name: /^Unfold/ }).click();
  const row = w.locator(`.ed-ol-row[data-key="b${b}"]`);
  await row.scrollIntoViewIfNeeded();
  expect((await brush(page, b)).group ?? null).toBeNull();
  const r = (await row.boundingBox())!;
  const f = (await folder.boundingBox())!;
  await w.mouse.move(r.x + 30, r.y + r.height / 2);
  await w.mouse.down();
  await w.mouse.move(r.x + 30, r.y + r.height / 2 + 12, { steps: 3 });
  await w.mouse.move(f.x + 30, f.y + f.height / 2, { steps: 8 });
  await expect(folder).toHaveClass(/drop/);
  await shot(w, "outline-dragging");
  await w.mouse.up();
  await expect.poll(async () => (await brush(page, b)).group ?? null, { timeout: 10000 }).not.toBeNull();
  await expect(w.locator(".ed-ol-row.drop")).toHaveCount(0);
  // nothing left following the main window's mouse
  const doc = JSON.stringify((await api(page, "/api/tools/editor/doc")).brushes);
  await wander(page);
  await idle(page);
  expect(JSON.stringify((await api(page, "/api/tools/editor/doc")).brushes)).toBe(doc);
  expect(errors, errors.join("\n")).toEqual([]);
});
