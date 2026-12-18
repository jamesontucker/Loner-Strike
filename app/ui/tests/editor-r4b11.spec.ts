// Round 4 review, batch B11 (REVIEW-2.0-r4.md): brushes, prefabs and native dialogs.
//   U-023  Ramp tool: "lose the hand edits?" is asked in the app (window.confirm's answer was
//          always yes under Tauri's dialog plugin), and No keeps them
//   U-068  Map viewer: a saved view's Rename asks in the app (window.prompt does nothing on Mac)
//   U-025  Copy / Cut / Save as prefab: invalid solids go as Triangulate's valid brushes, said
//   U-069  Prefabs > Add from a file: a file with nothing usable says so
//   U-070  Gameplay > Components: the Map field follows Save As, the Project's map name and
//          another map, until you type your own
//   guard  no window.confirm / alert / prompt anywhere in the app's code
// Runs on editor-dev.html / tools-dev.html against a Tools dev server over a COPY of the game
// (editor-coverage.helpers.ts). LS_B11_SHOTS: where the screenshots go (looked at by a person).
// Save As needs LS_COV_SAVE (the dev server's LS_DEV_PICK_SAVE) named "My Outpost.lsmap"; the
// map viewer test needs de_dust2 in the game copy.
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync, readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { cmd, consoleErrors, idle, menu, openEditor, SAVE, select, showPanel, st, undo } from "./editor-coverage.helpers";

const SHOTS = process.env.LS_B11_SHOTS ?? "test-results/b11";
const shot = (page: Page, name: string) => page.screenshot({ path: join(SHOTS, `${name}-${page.viewportSize()?.width}-${test.info().project.name}.png`) });
const api = (page: Page, path: string, body?: unknown) =>
  page.evaluate(async ([p, b]) => (await fetch(p as string, b === undefined ? { headers: { "X-Panel": "1" } } : { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify(b) })).json(), [path, body] as const);
const toast = (page: Page, text: RegExp) => page.locator(".toast").filter({ hasText: text }).first();
const here = dirname(fileURLToPath(import.meta.url));

test.beforeAll(() => mkdirSync(SHOTS, { recursive: true }));

test("no native dialogs in the app's code (window.confirm / alert / prompt)", () => {
  // window.confirm is async under Tauri's dialog plugin (its Promise is always "yes"), and
  // WKWebView on the Mac has no prompt at all: the app asks with ui.tsx's useConfirm / useAskText
  const found: string[] = [];
  const walk = (d: string) => {
    for (const f of readdirSync(d, { withFileTypes: true })) {
      const p = join(d, f.name);
      if (f.isDirectory()) walk(p);
      else if (/\.(ts|tsx)$/.test(f.name)) {
        // (comments aside: they may name what not to use)
        const code = readFileSync(p, "utf8").replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|[^:"'`\\])\/\/.*$/gm, "$1");
        for (const m of code.matchAll(/\b(?:window|globalThis|self)\s*\.\s*(confirm|alert|prompt)\b/g)) found.push(`${basename(p)}: window.${m[1]}`);
        // a bare call is the browser's unless the file has its own (const confirm = useConfirm())
        for (const m of code.matchAll(/(?<![\w.$])(confirm|alert|prompt)\s*\(/g)) {
          if (!new RegExp(`(?:const|let|var|function)\\s+${m[1]}\\b|[{,]\\s*${m[1]}\\s*[,}]`).test(code)) found.push(`${basename(p)}: ${m[1]}()`);
        }
      }
    }
  };
  walk(join(here, "..", "src"));
  expect(found).toEqual([]);
});

test.describe("map editor", () => {
  test.beforeEach(async ({ page }) => {
    await openEditor(page, { nav: "unreal" });
  });

  test("Ramp tool: changed by hand, Apply asks in the app; No keeps the hand edits, Make it again replaces them (U-023)", async ({ page }) => {
    const errors = consoleErrors(page);
    // (a browser's own confirm would be answered "no" here: it must never be the one asking)
    const native: string[] = [];
    page.on("dialog", (d) => {
      native.push(d.message());
      void d.dismiss();
    });
    await cmd(page, { op: "add_box", min: [-1536, -1536, -16], max: [1536, 1536, 0], texture: "CRATE01" });
    const spec = { points: [{ at: [-512, 0, 512], bank: 0, radius: 0 }, { at: [512, 0, 512], bank: 0, radius: 0 }], curve: "spline", angle: 55, width: 512, height: 768, lip: 0, sides: "both", segments: 4, grid: 1, clip: false, clip_lift: 1, cap: "none", cap_length: 0, textures: { surf: "CRATE01", lip: "CRATE01", under: "CRATE01", ends: "CRATE01" } };
    const made = await page.evaluate(async (spec) => (await import(/* @vite-ignore */ "/src/views/tools/editor/RampTool.tsx")).rampCmd({ op: "add", spec }), spec);
    expect(made.error ?? null).toBeNull();
    const ramp = (await api(page, "/api/tools/editor/ramps")).ramps[0] as { group: number; brushes: number[] };
    // a hand edit: one piece's texture
    await cmd(page, { op: "set_texture", faces: [[ramp.brushes[0], null]], texture: "OUT_WALL5" });
    const handUndo = await st(page, (s) => s.doc.undo);
    await select(page, { brushes: ramp.brushes });
    await page.getByTestId("ramp-selected").getByRole("button", { name: "Edit ramp" }).click();
    const panel = page.getByTestId("ramp-panel");
    await expect(panel).toContainText("Editing surf ramp");
    await page.getByLabel("Width").fill("640");
    await page.waitForTimeout(600);
    await page.getByRole("button", { name: "Apply changes" }).click();
    const q = page.getByRole("alertdialog");
    await expect(q).toContainText("changed by hand since it was made");
    await expect(q.getByRole("button", { name: "Make it again" })).toBeVisible();
    // the question asks; no red error under it
    await expect(toast(page, /changed by hand/)).toHaveCount(0);
    // nothing is saving while it asks: the Apply button isn't busy behind the question
    const rampBusy = () => page.evaluate(async () => (await import(/* @vite-ignore */ "/src/views/tools/editor/RampTool.tsx")).useRamp.getState().busy);
    const applyBtn = page.locator(".editor-options button.btn.primary, button.btn.primary").filter({ hasText: /^(Apply changes|Saving…)$/ });
    expect(await rampBusy()).toBe(false);
    await expect(applyBtn).toHaveText("Apply changes");
    await expect(page.getByText("Saving…")).toHaveCount(0);
    await shot(page, "u023-1-ask");
    // No: nothing changed, the hand edit stays, still editing
    await q.getByRole("button", { name: "Cancel" }).click();
    // Cancel: the button is back as it was at once
    await expect(applyBtn).toHaveText("Apply changes");
    await expect(applyBtn).toBeEnabled();
    expect(await rampBusy()).toBe(false);
    await expect(q).toHaveCount(0);
    await idle(page);
    expect(await st(page, (s) => s.doc.undo)).toBe(handUndo);
    expect((await api(page, "/api/tools/editor/ramps")).ramps[0].spec.width).toBe(512);
    await expect(panel).toContainText("Editing surf ramp");
    // Esc while asking is the question's (it used to be the Ramp tool's too: the edit was dropped)
    await page.getByRole("button", { name: "Apply changes" }).click();
    await expect(q).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(q).toHaveCount(0);
    await expect(panel).toContainText("Editing surf ramp");
    await page.getByRole("button", { name: "Apply changes" }).click();
    await expect(q).toBeVisible();
    expect(await rampBusy()).toBe(false);
    await expect(applyBtn).toHaveText("Apply changes");
    await shot(page, "u023-2-ask-again");
    await q.getByRole("button", { name: "Make it again" }).click();
    await idle(page);
    await expect.poll(() => st(page, (s) => s.doc.undo)).toBe("Edit surf ramp");
    expect((await api(page, "/api/tools/editor/ramps")).ramps[0].spec.width).toBe(640);
    await expect(page.locator('.editor-tool[data-cmd="tool.select"]')).toHaveAttribute("aria-pressed", "true");
    await shot(page, "u023-3-made-again");
    expect(native).toEqual([]);
    expect(errors).toEqual([]);
  });

  test("Copy, Cut and Save as prefab keep an invalid solid's shape, and say so (U-025)", async ({ page }) => {
    const errors = consoleErrors(page);
    await menu(page, "View", "Layout: Single");
    const X = 3000;
    await cmd(page, { op: "add_box", min: [X - 128, -128, -16], max: [X + 256, 256, 0], texture: "CRETE3_FLR04" });
    const box = (await cmd(page, { op: "add_box", min: [X, 0, 0], max: [X + 128, 128, 128], texture: "OUT_WALL5" }))!.brushes[0];
    // a dent, as "Allow invalid solids" leaves it
    await cmd(page, { op: "move_vertices", picks: [[box, [X + 128, 128, 128]]], delta: [-48, -48, -64], invalid: true });
    await expect.poll(() => page.evaluate((id) => (window as unknown as { __lsEditor: { getState: () => { doc: { brushes: { id: number; invalid?: boolean }[] } } } }).__lsEditor.getState().doc.brushes.find((b) => b.id === id)?.invalid ?? false, box)).toBe(true);
    await select(page, { brushes: [box] });

    // Copy: what goes on the clipboard is valid brushes; the toast says so
    await menu(page, "Edit", "Copy");
    await expect(toast(page, /1 invalid solid went as valid brushes \(triangulated\)/)).toBeVisible();
    const clip = await st(page, (s) => s.clip as string);
    const made = (await cmd(page, { op: "paste", text: clip, offset: [0, 512, 0] }))!.brushes;
    expect(made.length).toBeGreaterThan(1);
    await idle(page);
    expect(await page.evaluate((ids) => (window as unknown as { __lsEditor: { getState: () => { doc: { brushes: { id: number; invalid?: boolean }[] } } } }).__lsEditor.getState().doc.brushes.filter((b) => ids.includes(b.id) && !b.invalid).length, made)).toBe(made.length);
    await shot(page, "u025-1-copied");
    await undo(page);

    // Save as prefab: the dialog says what happens to it before saving; the toast after
    await select(page, { brushes: [box] });
    await menu(page, "View", "Content browser");
    const cb = page.getByRole("region", { name: "Content browser" });
    await cb.getByRole("tablist", { name: "Content" }).getByRole("tab", { name: "Prefabs" }).click();
    await cb.getByRole("button", { name: "Save what's picked…" }).click();
    const dlg = page.getByRole("dialog", { name: /Save as a prefab/ });
    await expect(dlg).toContainText("1 picked brush is an invalid solid");
    await dlg.getByLabel("Name", { exact: true }).fill(`Dent ${Date.now() % 100000}`);
    await shot(page, "u025-2-save-dialog");
    await dlg.getByRole("button", { name: "Save prefab" }).click();
    await expect(toast(page, /1 invalid solid was saved as valid brushes/)).toBeVisible({ timeout: 20_000 });
    await shot(page, "u025-3-saved");

    // Cut: one that can't be made valid (faked: the shapes for that can't be drawn here) keeps the originals
    await page.route("**/api/tools/editor/copy", (r) => r.fulfill({ json: { text: "{\n\"classname\" \"worldspawn\"\n}\n", brushes: 0, entities: 0, triangulated: 0, dropped: 1 } }));
    await select(page, { brushes: [box] });
    const before = await st(page, (s) => s.doc.brushes.length);
    await menu(page, "Edit", "Cut");
    await expect(toast(page, /Nothing was cut: 1 picked invalid solid couldn't be made into valid brushes/)).toBeVisible();
    await idle(page);
    expect(await st(page, (s) => s.doc.brushes.length)).toBe(before);
    expect(await st(page, (s) => s.sel.brushes)).toEqual([box]);
    // Copy of the same: the rest is copied, the one left out is said (as a warning)
    await page.unroute("**/api/tools/editor/copy");
    await page.route("**/api/tools/editor/copy", (r) => r.fulfill({ json: { text: "{\n\"classname\" \"worldspawn\"\n}\n", brushes: 2, entities: 0, triangulated: 0, dropped: 1 } }));
    await menu(page, "Edit", "Copy");
    await expect(toast(page, /Copied 2 brushes\..*1 invalid solid couldn't be made into valid brushes and was left out/)).toBeVisible();
    await shot(page, "u025-4-cut-refused");
    await page.unroute("**/api/tools/editor/copy");
    expect(errors).toEqual([]);
  });

  test("Add from a file with nothing usable in it says so; the busy label is the button's (U-069)", async ({ page }) => {
    const errors = consoleErrors(page);
    await menu(page, "View", "Content browser");
    const cb = page.getByRole("region", { name: "Content browser" });
    await cb.getByRole("tablist", { name: "Content" }).getByRole("tab", { name: "Prefabs" }).click();
    let release: () => void = () => {};
    const held = new Promise<void>((r) => (release = r));
    await page.route("**/api/tools/editor/prefabs/import", async (r) => {
      await held;
      await r.fulfill({ json: { ok: true, prefabs: [], ids: [], wads: [], skipped: [], waiting: [], copies: [], notes: [] } });
    });
    await cb.getByRole("button", { name: "Add from a file…" }).click();
    // busy: on the button, in the panel's language; no status line with a stray "Adding…"
    await expect(cb.getByRole("button", { name: /Adding…/ })).toBeVisible();
    await expect(cb.locator(".p4-prefabs > p[role=status]")).toHaveCount(0);
    await shot(page, "u069-1-adding");
    release();
    await expect(toast(page, /Nothing in that file could be added as a prefab\./)).toBeVisible();
    await expect(cb.getByRole("button", { name: "Add from a file…" })).toBeEnabled();
    await shot(page, "u069-2-nothing-added");
    // the server's own answer for an empty library reads as a sentence too
    await page.unroute("**/api/tools/editor/prefabs/import");
    await page.route("**/api/tools/editor/prefabs/import", (r) => r.fulfill({ json: { error: "There's no prefab (.map) in it the editor can use (office: this library has no prefabs)." } }));
    await cb.getByRole("button", { name: "Add from a file…" }).click();
    await expect(toast(page, /this library has no prefabs/)).toBeVisible();
    await page.unroute("**/api/tools/editor/prefabs/import");
    expect(errors).toEqual([]);
  });

  test("Components: the Map field follows the map (Save As, Project map name, another map) until you type (U-070)", async ({ page }) => {
    const errors = consoleErrors(page);
    await showPanel(page, "Gameplay");
    const field = page.locator(".p4-pack").getByLabel("Map", { exact: true });
    await expect(field).toHaveValue("ls_newmap");
    // the Project's map name
    const set = async (mapName: string) => {
      await page.evaluate(async (n) => {
        const api = await import(/* @vite-ignore */ "/src/views/tools/editor/editorApi.ts");
        const r = await api.saveSettings({ mapName: n });
        // (as the Project panel does: the document takes the answer)
        const s = (window as unknown as { __lsEditor: { getState: () => { doc: object }; setState: (x: object) => void } }).__lsEditor;
        s.setState({ doc: { ...s.getState().doc, ...r } });
      }, mapName);
    };
    await set("de_outpost");
    await expect(field).toHaveValue("de_outpost");
    await field.scrollIntoViewIfNeeded();
    await shot(page, "u070-1-project-name");
    await set("");
    await expect(field).toHaveValue("ls_newmap");
    // Save As (the dev server's save pick is "My Outpost.lsmap")
    if (SAVE && /My Outpost\.lsmap$/.test(SAVE)) {
      await menu(page, "File", "Save as…");
      await idle(page);
      await expect.poll(() => st(page, (s) => s.doc.name)).toBe("My Outpost");
      await expect(field).toHaveValue("my_outpost");
      await field.scrollIntoViewIfNeeded();
      await shot(page, "u070-2-save-as");
    }
    // typed: kept through a name change
    await field.fill("de_mine");
    await set("de_other");
    await expect(field).toHaveValue("de_mine");
    // another map opened: its name again (yours was for the last map)
    const docA = await st(page, (s) => s.doc.docId);
    await api(page, "/api/tools/editor/new", {});
    await expect.poll(() => st(page, (s) => s.doc?.docId ?? null), { timeout: 20_000 }).not.toBe(docA);
    await expect(field).toHaveValue("ls_newmap");
    await field.scrollIntoViewIfNeeded();
    await shot(page, "u070-3-another-map");
    expect(errors).toEqual([]);
  });
});

test("Map viewer: Rename a saved view asks in the app; empty keeps the name (U-068)", async ({ page }) => {
  const errors = consoleErrors(page);
  const native: string[] = [];
  page.on("dialog", (d) => {
    native.push(d.message());
    void d.dismiss();
  });
  await page.addInitScript(() => {
    if (sessionStorage.getItem("b11.init")) return;
    sessionStorage.setItem("b11.init", "1");
    localStorage.setItem("ls.tools.bookmarks.de_dust2", JSON.stringify([{ name: "Spot 1", pos: [0, 0, 128], target: [100, 0, 64] }]));
  });
  await page.goto("/tools-dev.html?open=map:de_dust2");
  const list = page.locator(".tools-bookmarks");
  await expect(list).toContainText("Spot 1", { timeout: 30_000 });
  await list.getByRole("button", { name: "Rename Spot 1" }).click();
  const q = page.getByRole("alertdialog");
  await expect(q).toContainText("Rename Spot 1");
  const box = q.getByLabel("Name this view");
  await expect(box).toHaveValue("Spot 1");
  await box.fill("B site from long");
  await shot(page, "u068-1-rename");
  await q.getByRole("button", { name: "Rename" }).click();
  await expect(list).toContainText("B site from long");
  // an empty answer keeps the name
  await list.getByRole("button", { name: "Rename B site from long" }).click();
  await q.getByLabel("Name this view").fill("");
  await q.getByRole("button", { name: "Rename" }).click();
  await expect(list).toContainText("B site from long");
  expect(JSON.parse((await page.evaluate(() => localStorage.getItem("ls.tools.bookmarks.de_dust2"))) ?? "[]")[0].name).toBe("B site from long");
  await shot(page, "u068-2-renamed");
  expect(native).toEqual([]);
  expect(errors.filter((e) => !/WebGL|THREE/.test(e))).toEqual([]);
});
