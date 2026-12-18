// 2.0 editor extras (J.A.C.K. and Hammer features): Triangulate, background pictures, animated
// textures, rescale on replace, the portal view, .rmf/.jmf export and .rmf prefab import, in the
// page. Runs like the coverage sweep (docs/notes/EditorCoverage.md): editor-dev.html against a
// Tools dev server over a COPY of the game. LS_EXTRAS_SHOTS: where the screenshots go (looked at
// by a person). The export and prefab test needs LS_COV_SAVE and LS_COV_PICK (the dev server's
// LS_DEV_PICK_SAVE and LS_DEV_PICK); without them it's skipped.
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { cmd, consoleErrors, idle, menu, openEditor, PICK, pickFile, SAVE, select, st } from "./editor-coverage.helpers";

const SHOTS = process.env.LS_EXTRAS_SHOTS ?? "test-results/extras";
const shot = (page: Page, name: string) => page.screenshot({ path: join(SHOTS, `${name}-${page.viewportSize()?.width}-${test.info().project.name}.png`) });
const api = (page: Page, path: string, body?: unknown) =>
  page.evaluate(async ([p, b]) => (await fetch(p as string, b === undefined ? { headers: { "X-Panel": "1" } } : { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify(b) })).json(), [path, body] as const);
const ex = <T,>(page: Page, fn: (s: any) => T) => page.evaluate(`(${fn.toString()})(window.__lsExtras.getState())`) as Promise<T>; // eslint-disable-line @typescript-eslint/no-explicit-any

/** The camera on a spot from `size` units away (what View > Frame selection does). */
async function lookAt(page: Page, centre: [number, number, number], size: number) {
  await select(page, {});
  await page.evaluate(async ([c, n]) => (await import(/* @vite-ignore */ "/src/stores/tools.ts")).useTools.getState().look(c as [number, number, number], n as number), [centre, size] as const);
  await idle(page);
  await page.waitForTimeout(700);
}

test.beforeEach(async ({ page }) => {
  await openEditor(page, { nav: "unreal" });
  await menu(page, "View", "Layout: Single");
  mkdirSync(SHOTS, { recursive: true });
});

test("Triangulate: an invalid solid from the Vertex tool, fixed from Checks and from the tool", async ({ page }) => {
  const errors = consoleErrors(page);
  const X = 2000;
  await cmd(page, { op: "add_box", min: [X - 128, -128, -16], max: [X + 256, 256, 0], texture: "CRETE3_FLR04" });
  const box = (await cmd(page, { op: "add_box", min: [X, 0, 0], max: [X + 128, 128, 128], texture: "OUT_WALL5" }))!.brushes[0];
  // the Vertex tool on it, with "Allow invalid solids"
  await select(page, { brushes: [box] });
  await page.evaluate(() => (window as any).__lsEditor.getState().set({ tool: "vertex" })); // eslint-disable-line @typescript-eslint/no-explicit-any
  const allow = page.getByTestId("allow-invalid");
  await expect(allow).toBeVisible();
  // a dent is refused while it's off
  const refused = await page.evaluate(async ([id, x]) => (await (window as any).__lsEditor.getState().cmd({ op: "move_vertices", picks: [[id, [x + 128, 128, 128]]], delta: [-32, -32, -64], invalid: false }, { quiet: true })).error ?? null, [box, X] as const); // eslint-disable-line @typescript-eslint/no-explicit-any
  expect(refused).toMatch(/dent/);
  await allow.check();
  expect(await ex(page, (s) => s.allowInvalid)).toBe(true);
  await page.evaluate(([id, x]) => (window as any).__lsEditor.getState().set({ grid: 16, verts: [{ brush: id, p: [x + 128, 128, 128] }] }), [box, X] as const); // eslint-disable-line @typescript-eslint/no-explicit-any
  // the arrow keys nudge the picked corner (with the setting on: bent faces are allowed): into
  // the brush, a dent, past where a plain move stops
  for (const k of ["ArrowLeft", "ArrowLeft", "ArrowLeft", "ArrowDown", "ArrowDown", "ArrowDown", "PageDown", "PageDown", "PageDown", "PageDown"]) {
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await page.keyboard.press(k);
    await idle(page);
  }
  await expect.poll(() => page.evaluate((id) => (window as any).__lsEditor.getState().doc.brushes.find((b: { id: number }) => b.id === id)?.invalid ?? false, box)).toBe(true); // eslint-disable-line @typescript-eslint/no-explicit-any
  await lookAt(page, [X + 64, 64, 64], 200);
  await select(page, { brushes: [box] });
  await expect(page.getByTestId("triangulate")).toBeEnabled();
  await shot(page, "tri-1-invalid");
  // Checks: "Invalid solid", fix Triangulate
  await menu(page, "View", "Panel: Checks");
  const row = page.locator('li.editor-issue[data-code="bad-brush"]', { hasText: "Invalid solid" }).first();
  await expect(row).toBeVisible({ timeout: 20_000 });
  await shot(page, "tri-2-checks");
  await row.getByRole("button", { name: "Triangulate" }).first().click();
  await idle(page);
  await expect.poll(() => st(page, (s) => s.doc.brushes.filter((b: { invalid?: boolean }) => b.invalid).length)).toBe(0);
  const pieces = await st(page, (s) => s.doc.brushes.length);
  expect(await st(page, (s) => s.doc.undo)).toBe("Fix a problem");
  await shot(page, "tri-3-fixed");
  // undo: the invalid solid is back; the Vertex tool's own button does it too
  await menu(page, "Edit", "Undo");
  await expect.poll(() => st(page, (s) => s.doc.brushes.filter((b: { invalid?: boolean }) => b.invalid).length)).toBe(1);
  await select(page, { brushes: [box] });
  await page.evaluate(() => (window as any).__lsEditor.getState().set({ tool: "vertex" })); // eslint-disable-line @typescript-eslint/no-explicit-any
  const tri = page.getByTestId("triangulate");
  await expect(tri).toBeEnabled();
  await tri.click();
  await idle(page);
  await expect.poll(() => st(page, (s) => s.doc.undo)).toBe("Triangulate");
  expect(await st(page, (s) => s.doc.brushes.length)).toBe(pieces);
  await allow.uncheck();
  expect(errors).toEqual([]);
});

/** A small picture made in the page (a grid with a cross, so its place reads in a screenshot). */
async function picture(page: Page): Promise<Buffer> {
  const b64 = await page.evaluate(() => {
    const c = document.createElement("canvas");
    c.width = 256;
    c.height = 128;
    const g = c.getContext("2d")!;
    g.fillStyle = "#d9c9a0";
    g.fillRect(0, 0, 256, 128);
    g.strokeStyle = "#7a2020";
    g.lineWidth = 6;
    g.strokeRect(3, 3, 250, 122);
    g.beginPath();
    g.moveTo(0, 0);
    g.lineTo(256, 128);
    g.moveTo(256, 0);
    g.lineTo(0, 128);
    g.stroke();
    g.fillStyle = "#203070";
    g.font = "bold 28px sans-serif";
    g.fillText("PLAN", 90, 72);
    return c.toDataURL("image/png").split(",")[1];
  });
  return Buffer.from(b64, "base64");
}

/** A PNG of noise (it doesn't compress): about 3 bytes a pixel. */
async function noise(page: Page, w: number, h: number): Promise<Buffer> {
  const b64 = await page.evaluate(([w, h]) => {
    const c = document.createElement("canvas");
    c.width = w;
    c.height = h;
    const g = c.getContext("2d")!;
    const img = g.createImageData(w, h);
    let x = 0x2545f491;
    for (let i = 0; i < img.data.length; i++) {
      x ^= x << 13;
      x ^= x >>> 17;
      x ^= x << 5;
      img.data[i] = (i & 3) === 3 ? 255 : x & 255;
    }
    g.putImageData(img, 0, 0);
    return c.toDataURL("image/png").split(",")[1];
  }, [w, h] as const);
  return Buffer.from(b64, "base64");
}

test("Background pictures: behind the Top view, settings, undo, saved with the project", async ({ page }) => {
  const errors = consoleErrors(page);
  await menu(page, "View", "Layout: Quad");
  await menu(page, "View", "Background pictures…");
  const dlg = page.locator(".ed-dlg");
  await expect(dlg.getByText("Background pictures").first()).toBeVisible();
  await dlg.getByTestId("bg-view-top").click();
  await dlg.getByTestId("bg-file").setInputFiles({ name: "plan.png", mimeType: "image/png", buffer: await picture(page) });
  await expect(dlg.getByTestId("bg-scale")).toBeVisible({ timeout: 20_000 });
  let bg = await st(page, (s) => s.doc.editor.backgrounds[0]);
  expect(bg).toMatchObject({ view: "top", scale: 1, opacity: 0.5, visible: true, name: "plan.png", width: 256, height: 128 });
  // the picture the page fetches is a real image, not sniffed, sandboxed
  const head = await page.evaluate(async (k) => {
    const r = await fetch(`/api/tools/editor/background/${k}`);
    return { type: r.headers.get("content-type"), nosniff: r.headers.get("x-content-type-options"), csp: r.headers.get("content-security-policy") };
  }, bg.picture);
  expect(head.type).toMatch(/^image\/(png|jpeg)$/);
  expect(head.nosniff).toBe("nosniff");
  expect(head.csp).toMatch(/^sandbox/);
  // U-073: the spinner steps by a quarter from 1 (not 1.01, 1.26)
  const scale = dlg.getByTestId("bg-scale");
  await scale.focus();
  await scale.press("ArrowUp");
  await expect(scale).toHaveValue("1.25");
  await scale.press("ArrowUp");
  await expect(scale).toHaveValue("1.5");
  await scale.press("Enter");
  await expect.poll(() => st(page, (s) => s.doc.editor.backgrounds[0].scale)).toBe(1.5);
  // bigger, solid, moved: each an undo step
  await dlg.getByTestId("bg-scale").fill("4");
  await dlg.getByTestId("bg-scale").press("Enter");
  await expect.poll(() => st(page, (s) => s.doc.editor.backgrounds[0].scale)).toBe(4);
  await dlg.getByTestId("bg-x").fill("256");
  await dlg.getByTestId("bg-x").press("Enter");
  await expect.poll(() => st(page, (s) => s.doc.editor.backgrounds[0].offset[0])).toBe(256);
  const slider = dlg.getByTestId("bg-opacity");
  await slider.focus();
  for (let i = 0; i < 5; i++) await slider.press("ArrowRight");
  await expect.poll(() => st(page, (s) => s.doc.editor.backgrounds[0].opacity)).toBeGreaterThan(0.5);
  await shot(page, "bg-1-dialog");
  await dlg.getByRole("button", { name: /^(Close|Cancel)$/ }).first().click();
  await idle(page);
  await page.waitForTimeout(800);
  await shot(page, "bg-2-quad");
  // undo (the settings in a row on one view are one step) and redo
  await menu(page, "Edit", "Undo");
  await expect.poll(() => st(page, (s) => s.doc.editor.backgrounds[0]?.scale)).toBe(1);
  await menu(page, "Edit", "Redo");
  await expect.poll(() => st(page, (s) => s.doc.editor.backgrounds[0]?.scale)).toBe(4);
  // hidden, then removed (and back with undo)
  await menu(page, "View", "Background pictures…");
  // (the box follows the document: set when the app has it)
  await dlg.getByTestId("bg-visible").click();
  await expect.poll(() => st(page, (s) => s.doc.editor.backgrounds[0].visible)).toBe(false);
  await dlg.getByTestId("bg-remove").click();
  await expect.poll(() => st(page, (s) => s.doc.editor.backgrounds.length)).toBe(0);
  await expect(dlg.getByTestId("bg-load")).toBeVisible();
  await dlg.getByRole("button", { name: /^(Close|Cancel)$/ }).first().click();
  await menu(page, "Edit", "Undo");
  await expect.poll(() => st(page, (s) => s.doc.editor.backgrounds.length)).toBe(1);
  // a file that isn't a picture is refused with a message
  await menu(page, "View", "Background pictures…");
  await dlg.getByTestId("bg-view-side").click();
  await dlg.getByTestId("bg-file").setInputFiles({ name: "evil.png", mimeType: "image/png", buffer: Buffer.from("<html><script>alert(1)</script></html>") });
  await expect(dlg.locator(".ed-dlg-error")).toContainText("isn't a picture");
  // U-003: a picture of a few MB (a photo or a big screenshot) loads: the file goes as it is
  const big = await noise(page, 1400, 1000);
  expect(big.length).toBeGreaterThan(3 << 20);
  await dlg.getByTestId("bg-view-front").click();
  await dlg.getByTestId("bg-file").setInputFiles({ name: "photo.png", mimeType: "image/png", buffer: big });
  await expect(dlg.getByTestId("bg-scale")).toBeVisible({ timeout: 30_000 });
  await expect.poll(() => st(page, (s) => s.doc.editor.backgrounds.find((b: { view: string }) => b.view === "front")?.width)).toBe(1400);
  await shot(page, "bg-3-big-picture");
  // over 32 MB: said at once, nothing sent
  await dlg.getByTestId("bg-view-side").click();
  await dlg.getByTestId("bg-file").setInputFiles({ name: "huge.png", mimeType: "image/png", buffer: Buffer.alloc(33 << 20) });
  await expect(dlg.locator(".ed-dlg-error")).toContainText("the most is 32 MB");
  await shot(page, "bg-4-too-big");
  await dlg.getByRole("button", { name: /^(Close|Cancel)$/ }).first().click();
  bg = await st(page, (s) => s.doc.editor.backgrounds);
  expect(bg.length).toBe(2);
  await menu(page, "View", "Layout: Single");
  expect(errors).toEqual([]);
});

test("Animated textures play in 3D, and the toggled (+A) set shows when asked", async ({ page }) => {
  const errors = consoleErrors(page);
  // an animated texture the game's WADs have (several frames), and its toggled set when there is one
  const tex = await api(page, "/api/tools/editor/textures");
  const names: string[] = (tex.wads as { textures: { name: string }[] }[]).flatMap((w) => w.textures.map((t) => t.name));
  const sets = await page.evaluate(async (n) => {
    const m = await import(/* @vite-ignore */ "/src/views/tools/editor/textureAnim.ts");
    const s = m.animSets(n);
    return [...s.entries()].map(([base, v]) => ({ base, frames: v.frames, toggled: v.toggled }));
  }, names);
  const anim = sets.find((s) => s.frames.length >= 3) ?? sets.find((s) => s.frames.length >= 2);
  test.skip(!anim, "the game's WADs have no animated textures");
  const X = 2600;
  await cmd(page, { op: "add_box", min: [X - 128, -128, -16], max: [X + 512, 256, 0], texture: "CRETE3_FLR04" });
  const box = (await cmd(page, { op: "add_box", min: [X, 0, 0], max: [X + 128, 128, 128], texture: anim!.frames[0] }))!.brushes[0];
  void box;
  await lookAt(page, [X + 64, 64, 64], 220);
  // on by default: the frame changes ten times a second
  expect(await ex(page, (s) => s.view.animate)).toBe(true);
  const seen = new Set<string>();
  for (let i = 0; i < 12; i++) {
    seen.add(await page.evaluate((n) => (window as unknown as { __lsAnimFrame: (n: string) => string }).__lsAnimFrame(n), anim!.frames[0]));
    await page.waitForTimeout(110);
  }
  expect(seen.size).toBeGreaterThan(1);
  for (const s of seen) expect(anim!.frames.map((f) => f.toLowerCase())).toContain(s.toLowerCase());
  await shot(page, "anim-1-playing");
  // off: the face shows the frame it names
  await menu(page, "View", "Animate textures on/off");
  await expect.poll(() => ex(page, (s) => s.view.animate)).toBe(false);
  expect((await api(page, "/api/tools/editor/view")).animate).toBe(false);
  expect(await page.evaluate((n) => (window as unknown as { __lsAnimFrame: (n: string) => string }).__lsAnimFrame(n), anim!.frames[0])).toBe(anim!.frames[0]);
  // toggled: the +A set (when the texture has one)
  const withAlt = sets.find((s) => s.frames.length && s.toggled.length);
  if (withAlt) {
    await cmd(page, { op: "add_box", min: [X + 200, 0, 0], max: [X + 328, 128, 128], texture: withAlt.frames[0] });
    await menu(page, "View", "Show toggled textures (+A) on/off");
    await expect.poll(() => ex(page, (s) => s.view.toggled)).toBe(true);
    await expect.poll(() => page.evaluate((n) => (window as unknown as { __lsAnimFrame: (n: string) => string }).__lsAnimFrame(n).toLowerCase(), withAlt.frames[0])).toBe(withAlt.toggled[0].toLowerCase());
    await shot(page, "anim-2-toggled");
    await menu(page, "View", "Show toggled textures (+A) on/off");
  }
  // an agent's change (the view route) reaches the page by itself
  await api(page, "/api/tools/editor/view", { animate: true });
  await expect.poll(() => ex(page, (s) => s.view.animate), { timeout: 15_000 }).toBe(true);
  expect(errors).toEqual([]);
});

test("Rescale on replace keeps a texture's size on the face", async ({ page }) => {
  const tex = await api(page, "/api/tools/editor/textures");
  const all: { name: string; width: number; height: number }[] = (tex.wads as { textures: { name: string; width: number; height: number }[] }[]).flatMap((w) => w.textures);
  // (plain wall textures: not animated, see-through, water or random tiles)
  const plain = (t: { name: string }) => /^[a-z0-9]/i.test(t.name);
  const a = all.find((t) => t.width === 64 && t.height === 64 && plain(t));
  const b = all.find((t) => t.width === 128 && t.height === 128 && plain(t));
  test.skip(!a || !b, "no 64 and 128 textures in the game's WADs");
  const box = (await cmd(page, { op: "add_box", min: [3200, 0, 0], max: [3328, 128, 128], texture: a!.name }))!.brushes[0];
  await select(page, { brushes: [box] });
  const scaleOf = () => st(page, (s) => s.brushes.get(s.sel.brushes[0])?.faces[0]?.align?.[9]);
  expect(await scaleOf()).toBe(1);
  await menu(page, "Edit", "Find and replace…");
  const dlg = page.locator(".sheet").filter({ hasText: "Find and replace" }).first();
  await expect(dlg.locator("input").nth(0)).toHaveValue(a!.name, { ignoreCase: true });
  await dlg.locator("input").nth(0).fill(a!.name);
  await dlg.locator("input").nth(1).fill(b!.name);
  await expect(dlg.locator("input").nth(1)).toHaveValue(b!.name);
  await dlg.getByTestId("replace-rescale").check();
  await shot(page, "rescale-1-dialog");
  const replace = dlg.getByRole("button", { name: /^Replace (all|\d+)/ }).last();
  await expect(replace).toBeEnabled();
  await replace.click();
  await idle(page);
  await expect.poll(() => st(page, (s) => s.brushes.get(s.sel.brushes[0])?.faces[0]?.texture?.toLowerCase()), { timeout: 15_000 }).toBe(b!.name.toLowerCase());
  expect(await scaleOf()).toBe(0.5);
  // (the setting is remembered; undo puts both back)
  await dlg.getByRole("button", { name: "Close" }).click();
  await menu(page, "Edit", "Undo");
  await expect.poll(scaleOf).toBe(1);
});

test("Portals: a compile's portal file in the 3D and flat views", async ({ page }) => {
  const errors = consoleErrors(page);
  // a small portal file as SDHLT writes it (a room cut in two leaves and a corridor)
  const prt = ["4", "3", "4 0 1 (4000 0 0 ) (4000 256 0 ) (4000 256 128 ) (4000 0 128 ) ", "4 1 2 (4256 0 0 ) (4256 128 0 ) (4256 128 128 ) (4256 0 128 ) ", "4 2 3 (4384 64 0 ) (4384 64 96 ) (4384 192 96 ) (4384 192 0 ) "].join("\n");
  const dir = join(tmpdir(), `ls-extras-${process.pid}`);
  mkdirSync(dir, { recursive: true });
  const file = join(dir, "extras_test.prt");
  writeFileSync(file, prt);
  const r = await api(page, "/api/tools/editor/portals/load", { path: file });
  expect(r.count).toBe(3);
  expect(r.map).toBe("extras_test");
  await page.evaluate(async () => (await import(/* @vite-ignore */ "/src/views/tools/editor/extrasStore.ts")).refreshPortals());
  await expect.poll(() => ex(page, (s) => s.portals?.count ?? 0)).toBe(3);
  expect(await ex(page, (s) => s.view.portals)).toBe(true);
  await cmd(page, { op: "add_box", min: [3990, -16, -16], max: [4400, 272, 0], texture: "OUT_WALL5" });
  await lookAt(page, [4200, 128, 64], 320);
  await shot(page, "prt-1-3d");
  await menu(page, "View", "Layout: Quad");
  await idle(page);
  await page.waitForTimeout(600);
  await shot(page, "prt-2-quad");
  // hide and show from the Map menu (the app keeps it, so agents see the same)
  await menu(page, "Map", "Show or hide portals");
  await expect.poll(() => ex(page, (s) => s.view.portals)).toBe(false);
  expect((await api(page, "/api/tools/editor/view")).portals).toBe(false);
  await menu(page, "Map", "Show or hide portals");
  await expect.poll(() => ex(page, (s) => s.view.portals)).toBe(true);
  await menu(page, "Map", "Forget the portals (extras_test.prt)");
  await expect.poll(() => ex(page, (s) => s.portals?.loaded)).toBe(false);
  // U-026: they're one map's: another map opened doesn't show them
  await api(page, "/api/tools/editor/portals/load", { path: file });
  await page.evaluate(async () => (await import(/* @vite-ignore */ "/src/views/tools/editor/extrasStore.ts")).refreshPortals());
  await expect.poll(() => ex(page, (s) => s.portals?.count ?? 0)).toBe(3);
  const before = await st(page, (s) => s.doc.docId);
  await api(page, "/api/tools/editor/new", {});
  await expect.poll(() => st(page, (s) => s.doc.docId)).not.toBe(before);
  await expect.poll(() => ex(page, (s) => s.portals?.loaded ?? null)).toBe(false);
  expect((await api(page, "/api/tools/editor/portals")).loaded).toBe(false);
  await idle(page);
  await shot(page, "prt-3-new-map");
  await menu(page, "View", "Layout: Single");
  expect(errors).toEqual([]);
});

test("Export for Hammer and J.A.C.K., and an .rmf back in as a prefab", async ({ page }) => {
  test.skip(!SAVE || !PICK, "needs LS_COV_SAVE and LS_COV_PICK (the dev server's file dialogs)");
  await cmd(page, { op: "add_box", min: [5000, 0, 0], max: [5064, 64, 64], texture: "OUT_WALL5" });
  for (const [label, magic] of [["Export for J.A.C.K. (.jmf)…", "JHMF"], ["Export for Hammer (.rmf)…", "RMF"]] as const) {
    await menu(page, "File", label);
    await idle(page);
    await expect.poll(() => readFileSync(SAVE).subarray(0, 8).toString("latin1")).toContain(magic);
  }
  // the .rmf the export wrote, added to the prefab library (Prefabs > Add from a file…)
  const rmf = join(tmpdir(), `ls-extras-${process.pid}`, "hammer_bits.rmf");
  mkdirSync(join(tmpdir(), `ls-extras-${process.pid}`), { recursive: true });
  writeFileSync(rmf, readFileSync(SAVE));
  pickFile(rmf);
  await menu(page, "View", "Content browser");
  const cb = page.getByRole("region", { name: "Content browser" });
  await cb.getByRole("tablist", { name: "Content" }).getByRole("tab", { name: "Prefabs" }).click();
  await cb.getByRole("button", { name: "Add from a file…" }).click();
  await expect.poll(async () => ((await api(page, "/api/tools/editor/prefabs")).prefabs as { name: string }[]).some((p) => p.name === "hammer_bits"), { timeout: 20_000 }).toBe(true);
  await shot(page, "export-1-prefab");
});

test("The sky box fills the 3D view looking down toward a corner of it (no triangle cut out)", async ({ page }) => {
  // the usual three-quarter look down at open ground: the view faces a corner of the sky box, which
  // used to reach past the far plane (a black triangle in the middle of the view)
  await select(page, {});
  await page.evaluate(async () => (await import(/* @vite-ignore */ "/src/stores/tools.ts")).useTools.getState().look([2000, 0, 64], 800));
  await idle(page);
  await page.waitForTimeout(1200);
  const px = await page.evaluate(() => {
    const c = [...document.querySelectorAll("canvas")].sort((a, b) => b.width * b.height - a.width * a.height)[0] as HTMLCanvasElement;
    const r = c.getBoundingClientRect();
    const pr = (document.querySelector(".ed-pane") as HTMLElement).getBoundingClientRect();
    const t = document.createElement("canvas");
    t.width = c.width;
    t.height = c.height;
    const g = t.getContext("2d")!;
    g.drawImage(c, 0, 0);
    const at = (fx: number, fy: number) => [...g.getImageData(Math.round((pr.left - r.left + pr.width * fx) * (c.width / r.width)), Math.round((pr.top - r.top + pr.height * fy) * (c.height / r.height)), 1, 1).data].slice(0, 3);
    return [at(0.5, 0.5), at(0.5, 0.6), at(0.45, 0.55), at(0.55, 0.55)];
  });
  await shot(page, "sky-corner");
  // (the sky's own picture or its color there: never the empty, near-black background)
  for (const p of px) expect(p[0] + p[1] + p[2], JSON.stringify(px)).toBeGreaterThan(40);
});

