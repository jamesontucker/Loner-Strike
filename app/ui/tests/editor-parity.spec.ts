// 2.0 (editor parity with Hammer 3.5 and J.A.C.K.): the nine gaps, in the page.
// Runs like the coverage sweep (docs/notes/EditorCoverage.md): editor-dev.html against a Tools dev
// server over a COPY of the game, with a throwaway LS_APP_DIR that has SDHLT unpacked in it (for
// the compiler's tool textures). LS_PARITY_SHOTS: where the screenshots go (looked at by a
// person: render modes, sprites, decals, the sky, the dialogs). LS_COV_PICK (optional): the dev
// file dialog's pick file, for the custom FGD test.
import { expect, test, type Page } from "@playwright/test";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { cmd, entity, idle, menu, openEditor, select, showPanel, st } from "./editor-coverage.helpers";

const SHOTS = process.env.LS_PARITY_SHOTS ?? "test-results/parity";
const shot = (page: Page, name: string) => page.screenshot({ path: join(SHOTS, `${name}-${page.viewportSize()?.width}.png`) });
const api = (page: Page, path: string, body?: unknown) =>
  page.evaluate(async ([p, b]) => (await fetch(p as string, b === undefined ? { headers: { "X-Panel": "1" } } : { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify(b) })).json(), [path, body] as const);
const parity = (page: Page, body: Record<string, unknown>) =>
  page.evaluate(async (b) => {
    const m = await import(/* @vite-ignore */ "/src/views/tools/editor/parityApi.ts");
    const r = await m.parityCmd(b);
    return { error: r.error ?? null, created: r.created ?? null, reversed: r.reversed ?? null };
  }, body);

/** The 3D camera on a spot, from `size` units away (what View > Frame selection does). */
async function lookAt(page: Page, centre: [number, number, number], size: number) {
  await select(page, {});
  await page.evaluate(async ([c, n]) => (await import(/* @vite-ignore */ "/src/stores/tools.ts")).useTools.getState().look(c as [number, number, number], n as number), [centre, size] as const);
  await idle(page);
  await page.waitForTimeout(800);
}

test.beforeEach(async ({ page }) => {
  await openEditor(page, { nav: "unreal" });
  await menu(page, "View", "Layout: Single");
});

test("1. compiler entities: the FGD, Tie to entity, Make detail, and the tool textures", async ({ page }) => {
  const fgd = await api(page, "/api/tools/editor/fgd");
  const by = new Map((fgd.classes as { name: string; kind: string }[]).map((c) => [c.name, c.kind]));
  for (const n of ["func_detail", "info_hullshape"]) expect(by.get(n), n).toBe("solid");
  for (const n of ["info_texlights", "info_overview_point", "light_shadow", "light_bounce", "info_compile_parameters", "light_surface", "info_portal", "info_sunlight"]) expect(by.get(n), n).toBe("point");
  const box = (await cmd(page, { op: "add_box", min: [0, 0, 0], max: [64, 64, 64], texture: "OUT_WALL5" }))!.brushes[0];
  await select(page, { brushes: [box] });
  await showPanel(page, "Inspect");
  const tie = page.getByLabel("Entity type");
  await expect(tie.locator('option[value="func_detail"]').first()).toHaveCount(1);
  await shot(page, "1-tie-detail");
  await menu(page, "Brush", "Make detail (func_detail)");
  await expect.poll(() => st(page, (s) => s.doc.entities.find((e: { classname: string }) => e.classname === "func_detail")?.brushes ?? [])).toContain(box);
  // (with a detail level: without one the compiler treats it as world brushes)
  expect(await st(page, (s) => Object.fromEntries(s.doc.entities.find((e: { classname: string }) => e.classname === "func_detail").keys).zhlt_detaillevel)).toBe("1");
  // the texture browser: the compiler's tool textures (SDHLT is in the test's app folder)
  await showPanel(page, "Textures");
  const tex = await api(page, "/api/tools/editor/textures");
  const tool = (tex.wads as { name: string; textures: { name: string }[] }[]).find((w) => w.name.toLowerCase() === "sdhlt.wad");
  expect(tool, "sdhlt.wad is listed").toBeTruthy();
  for (const n of ["hint", "skip", "bevel", "solidhint"]) expect(tool!.textures.map((t) => t.name), n).toContain(n);
  await page.getByPlaceholder("Find a texture").fill("hint");
  await expect(page.locator(".editor-tex", { hasText: /^hint$/i }).first()).toBeVisible();
  await shot(page, "1-tool-textures");
});

test("2. render modes and real sprites in 3D", async ({ page }) => {
  // (outside the new map's room, so its walls don't hide them)
  const X = 1600;
  const floor = (await cmd(page, { op: "add_box", min: [X - 256, -256, -16], max: [X + 256, 256, 0], texture: "CRETE3_FLR04" }))!.brushes[0];
  const back = (await cmd(page, { op: "add_box", min: [X - 256, 192, 0], max: [X + 256, 208, 192], texture: "OUT_WALL5" }))!.brushes[0];
  const glass = (await cmd(page, { op: "add_box", min: [X - 224, 0, 0], max: [X - 96, 16, 128], texture: "GLASSBLUE1" }))!.brushes[0];
  const add = (await cmd(page, { op: "add_box", min: [X - 64, 0, 0], max: [X + 64, 16, 128], texture: "OUT_WALL5" }))!.brushes[0];
  const fence = (await cmd(page, { op: "add_box", min: [X + 96, 0, 0], max: [X + 224, 4, 128], texture: "{FENCE" }))!.brushes[0];
  const g = (await cmd(page, { op: "tie", brushes: [glass], classname: "func_wall" }))!.entities[0];
  const a = (await cmd(page, { op: "tie", brushes: [add], classname: "func_illusionary" }))!.entities[0];
  const f = (await cmd(page, { op: "tie", brushes: [fence], classname: "func_wall" }))!.entities[0];
  const sprite = (await cmd(page, { op: "add_entity", classname: "env_sprite", origin: [X, 120, 160], keys: [["model", "sprites/glow01.spr"], ["rendermode", "5"], ["renderamt", "255"], ["rendercolor", "255 160 60"], ["scale", "1"]] }))!.entities[0];
  void floor;
  await lookAt(page, [X, 60, 64], 120);
  await shot(page, "2-render-normal");
  await cmd(page, { op: "set_keys", sets: [[g, "rendermode", "2"], [g, "renderamt", "90"], [a, "rendermode", "5"], [a, "renderamt", "200"], [f, "rendermode", "4"], [f, "renderamt", "255"]] });
  await idle(page);
  await page.waitForTimeout(600);
  await shot(page, "2-render-modes");
  // the sprite: the real picture, its box hidden once it's drawn
  await expect.poll(() => page.evaluate(async () => (await import(/* @vite-ignore */ "/src/views/tools/editor/ParityScene.tsx")).useSprites.getState().ok.has("sprites/glow01.spr")), { timeout: 15_000 }).toBe(true);
  expect(await entity(page, sprite)).toBeTruthy();
});

test("3. decals: the browser, the tool, drawn on the wall, moved and deleted", async ({ page }) => {
  const list = await api(page, "/api/tools/editor/decals");
  expect(list.decals.length).toBeGreaterThan(100);
  expect(list.decals.map((d: { name: string }) => d.name)).toContain("{scorch1");
  const X = 1600;
  // (a floor that fills the view's lower half: the tool's click below lands on it)
  const floor = (await cmd(page, { op: "add_box", min: [X - 2048, -2048, -16], max: [X + 2048, 2048, 0], texture: "CRETE3_FLR04" }))!.brushes[0];
  const wall = (await cmd(page, { op: "add_box", min: [X - 256, 128, 0], max: [X + 256, 144, 192], texture: "OUT_WALL5" }))!.brushes[0];
  await menu(page, "Map", "Decals…");
  const d = page.getByRole("dialog", { name: "Decals" });
  await d.getByPlaceholder("Find a decal").fill("scorch");
  await d.locator(".parity-decal", { hasText: "{scorch1" }).click();
  await shot(page, "3-decal-browser");
  await d.getByRole("button", { name: "Use for the Decal tool" }).click();
  await expect.poll(() => st(page, (s) => s.tool)).toBe("decal");
  // placed on the wall's face (the tool's click does the same with the point under the mouse)
  const r = await parity(page, { op: "place_decal", point: [X, 128, 96], decal: "{scorch1" });
  expect(r.error).toBeNull();
  const id = r.created!.entities[0];
  expect((await entity(page, id))!.keys).toMatchObject({ classname: "infodecal", texture: "{scorch1", origin: `${X} 128 96` });
  await parity(page, { op: "place_decal", point: [X - 96, 128, 64], decal: "{bigblood1" });
  await parity(page, { op: "place_decal", point: [X + 96, 128, 120], decal: "{target" });
  // a typo isn't a decal
  expect((await parity(page, { op: "place_decal", point: [X, 128, 96], decal: "{scorch99" })).error).toContain("decals.wad");
  void floor;
  void wall;
  await lookAt(page, [X, 128, 96], 90);
  await shot(page, "3-decal-on-wall");
  // the tool: a click on the floor in the middle of the view
  const before = (await st(page, (s) => s.doc.entities.length)) as number;
  const pane = page.locator(".ed-pane").first();
  const bb = (await pane.boundingBox())!;
  await page.mouse.click(bb.x + bb.width / 2, bb.y + bb.height * 0.75);
  await expect.poll(() => st(page, (s) => s.doc.entities.length)).toBe(before + 1);
  // moved and deleted like any entity
  await cmd(page, { op: "transform", entities: [id], translate: [64, 0, 0] });
  expect((await entity(page, id))!.keys.origin).toBe(`${X + 64} 128 96`);
  await select(page, { entities: [id] });
  await showPanel(page, "Inspect");
  await expect(page.locator(".parity-decal-choice")).toContainText("{scorch1");
  await shot(page, "3-decal-inspect");
  await cmd(page, { op: "delete", entities: [id] });
  expect(await entity(page, id)).toBeNull();
});

test("4. compile profiles: switches checked as you type, saved, used by Compile and Playtest", async ({ page }) => {
  const all = await api(page, "/api/tools/compile/profiles");
  expect(all.profiles.map((p: { name: string }) => p.name).slice(0, 3)).toEqual(["Fast", "Normal", "Final"]);
  expect(all.switches.rad.map((s: { name: string }) => s.name)).toEqual(expect.arrayContaining(["-bounce", "-smooth", "-texchop", "-extra"]));
  await api(page, "/api/tools/compile/profiles/delete", { name: "Parity test" });
  // (the dev server has no game install to compile with: the panel is told it can, and what Compile
  // and Playtest send is what's checked; the real compile is cargo's real_compile_editor_parity)
  await page.route("**/api/tools/compile/status", (route) => route.fulfill({ json: { installed: true, version: "1.3.1", bytes: 1, url: "", licence: "", folder: "", canRun: true, cantRun: null, suggestName: "parity_test", cores: 4, threads: 2, busy: false } }));
  await menu(page, "Map", "Compile and play…");
  await page.getByRole("button", { name: "Profiles…" }).click();
  const d = page.getByRole("dialog", { name: "Compile profiles" });
  await d.getByLabel("Name").fill("Parity test");
  await d.getByLabel(/^RAD \(lighting\)/).fill("-bounc 4 -smooth 50");
  await expect(d.getByRole("alert").filter({ hasText: "Did you mean -bounce" })).toBeVisible();
  await expect(d.getByRole("button", { name: "Save profile" })).toBeDisabled();
  await shot(page, "4-profile-typo");
  await d.getByLabel(/^RAD \(lighting\)/).fill("-bounce 4 -smooth 50 -texchop 16");
  await d.getByLabel(/^VIS \(visibility\)/).fill("-full");
  await expect(d.getByRole("alert")).toHaveCount(0);
  await expect(d.locator(".compile-profile-lines")).toContainText("sdHLRAD -low -threads N -bounce 4 -smooth 50 -texchop 16 <map>");
  await shot(page, "4-profile-ok");
  await d.getByRole("button", { name: "Save profile" }).click();
  await expect(d).toHaveCount(0);
  await expect(page.getByLabel("Your compile profiles")).toHaveValue("Parity test");
  // Compile and Playtest send it (the dev server can't compile: the request is what's checked)
  const sent: Record<string, unknown>[] = [];
  await page.route("**/api/tools/compile/start", async (route) => {
    sent.push(JSON.parse(route.request().postData() ?? "{}"));
    await route.fulfill({ json: { error: "test: not compiled" } });
  });
  await page.getByRole("button", { name: /^Compile$/ }).first().click();
  await expect.poll(() => sent.length).toBe(1);
  expect(sent[0].profile).toBe("Parity test");
  await menu(page, "Map", "Test in Play");
  await expect.poll(() => sent.length, { timeout: 15_000 }).toBeGreaterThanOrEqual(2);
  expect(sent[sent.length - 1]).toMatchObject({ profile: "Parity test", install: true });
  await api(page, "/api/tools/compile/profiles/delete", { name: "Parity test" });
});

test("5. the sky box: picked from pictures, drawn in the 3D view", async ({ page }) => {
  const skies = await api(page, "/api/tools/editor/skies");
  expect(skies.skies.find((s: { name: string }) => s.name === "backalley")).toMatchObject({ from: "game", complete: true });
  await cmd(page, { op: "add_box", min: [-256, -256, -16], max: [256, 256, 0], texture: "CRETE3_FLR04" });
  await menu(page, "Map", "Sky box…");
  const d = page.getByRole("dialog", { name: "Sky box" });
  await d.getByPlaceholder("Find a sky").fill("backalley");
  await d.locator(".parity-sky", { hasText: "backalley" }).click();
  await expect(d.locator(".parity-sky-strip img")).toHaveCount(6);
  await shot(page, "5-sky-picker");
  await d.getByRole("button", { name: "Use this sky" }).click();
  await expect.poll(() => st(page, (s) => s.doc.world.keys.find(([k]: [string, string]) => k === "skyname")?.[1])).toBe("backalley");
  await expect.poll(() => page.evaluate(async () => (await import(/* @vite-ignore */ "/src/views/tools/editor/ParityScene.tsx")).useSkyBox.getState().name), { timeout: 15_000 }).toBe("backalley");
  await page.waitForTimeout(800);
  await shot(page, "5-sky-in-3d");
});

test("5b. the sky box fills the 3D view looking down toward a corner of it (no triangle cut out)", async ({ page }) => {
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
  await shot(page, "5b-sky-corner");
  // (the sky's own picture or its color there: never the empty, near-black background)
  for (const p of px) expect(p[0] + p[1] + p[2], JSON.stringify(px)).toBeGreaterThan(40);
});

test("6. the texture browser's Used in this map filter", async ({ page }) => {
  await cmd(page, { op: "add_box", min: [0, 0, 0], max: [64, 64, 64], texture: "OUT_WALL5" });
  await showPanel(page, "Textures");
  const tiles = page.locator(".editor-textures .editor-tex-grid .editor-tex");
  await expect.poll(() => tiles.count()).toBeGreaterThan(20);
  await page.getByLabel(/Only the \d+ textures? used in this map/).check();
  await expect.poll(async () => (await tiles.allTextContents()).map((t) => t.toLowerCase())).toContain("out_wall5");
  // (every tile is one the map uses; a texture in two WADs shows once per WAD)
  const used = (await st(page, (s) => [...new Set([...s.brushes.values()].flatMap((b: { textures: string[] }) => b.textures.map((t) => t.toLowerCase())))])) as string[];
  const shown = [...new Set((await tiles.allTextContents()).map((t) => t.toLowerCase()))];
  expect(shown.every((t) => used.includes(t)), `${shown} vs ${used}`).toBe(true);
  await shot(page, "6-used-filter");
  await page.getByLabel(/Only the \d+ textures? used in this map/).uncheck();
});

test("7. FGD studio(), sprite() and iconsprite() show the model or sprite", async ({ page }) => {
  test.skip(!process.env.LS_COV_PICK, "needs LS_COV_PICK (the dev file dialog's pick file)");
  writeFileSync(process.env.LS_COV_PICK!, `@PointClass size(-16 -16 0, 16 16 32) studio("models/w_ak47.mdl") = mod_rifle : "A mod's rifle" []\n@PointClass size(-8 -8 -8, 8 8 8) sprite("sprites/glow01.spr") = mod_glow : "A mod's glow" []\n@PointClass base(mod_rifle) = mod_rifle2 : "Inherits the model" []\n`);
  await menu(page, "Map", "Map properties…");
  const d = page.getByRole("dialog", { name: "Map properties" });
  await d.getByRole("button", { name: /Add your own FGD/ }).click();
  await expect.poll(async () => (await api(page, "/api/tools/editor/fgd")).classes.some((c: { name: string; studio?: string }) => c.name === "mod_rifle" && c.studio === "models/w_ak47.mdl"), { timeout: 15_000 }).toBe(true);
  await page.keyboard.press("Escape");
  const floor = (await cmd(page, { op: "add_box", min: [-128, -128, -16], max: [128, 128, 0], texture: "CRETE3_FLR04" }))!.brushes[0];
  await cmd(page, { op: "add_entity", classname: "mod_rifle", origin: [-48, 0, 8] });
  await cmd(page, { op: "add_entity", classname: "mod_rifle2", origin: [0, 0, 8] });
  await cmd(page, { op: "add_entity", classname: "mod_glow", origin: [48, 0, 48] });
  void floor;
  await lookAt(page, [0, 0, 24], 70);
  await expect.poll(() => page.evaluate(async () => (await import(/* @vite-ignore */ "/src/views/tools/editor/ParityScene.tsx")).useSprites.getState().ok.has("sprites/glow01.spr")), { timeout: 15_000 }).toBe(true);
  await shot(page, "7-fgd-helpers");
});

test("8. path_corner tools: add next, insert, reverse, and Duplicate links the copy", async ({ page }) => {
  const a = (await cmd(page, { op: "add_entity", classname: "path_corner", origin: [0, 0, 64], keys: [["targetname", "track1"]] }))!.entities[0];
  await select(page, { entities: [a] });
  await showPanel(page, "Inspect");
  await page.getByRole("button", { name: "Add next corner" }).click();
  await expect.poll(async () => (await entity(page, a))!.keys.target).toBe("track2");
  const b = (await st(page, (s) => s.sel.entities[0])) as number;
  expect((await entity(page, b))!.keys).toMatchObject({ targetname: "track2", origin: "64 0 64" });
  await page.getByRole("button", { name: "Add next corner" }).click();
  await expect.poll(async () => (await entity(page, b))!.keys.target).toBe("track3");
  const c = (await st(page, (s) => s.sel.entities[0])) as number;
  expect((await entity(page, c))!.keys.origin).toBe("128 0 64");
  // insert between the first two
  await select(page, { entities: [a] });
  await page.getByRole("button", { name: "Insert corner after" }).click();
  await expect.poll(async () => (await entity(page, a))!.keys.target).toBe("track4");
  const m = (await st(page, (s) => s.sel.entities[0])) as number;
  expect((await entity(page, m))!.keys).toMatchObject({ target: "track2", origin: "32 0 64" });
  await shot(page, "8-path-inspect");
  // reverse the whole chain from its middle
  await select(page, { entities: [b] });
  await page.getByRole("button", { name: "Reverse path" }).click();
  await expect.poll(async () => (await entity(page, c))!.keys.target).toBe("track2");
  expect((await entity(page, b))!.keys.target).toBe("track4");
  expect((await entity(page, a))!.keys.target).toBeUndefined();
  // Duplicate one corner: the copy goes in after it (Hammer's Shift-drag)
  await select(page, { entities: [c] });
  await menu(page, "Edit", "Duplicate");
  await expect.poll(() => st(page, (s) => s.sel.entities[0])).not.toBe(c);
  const copy = (await st(page, (s) => s.sel.entities[0])) as number;
  const cn = (await entity(page, copy))!.keys;
  expect(cn.targetname).toBe("track5");
  expect(cn.target).toBe("track2");
  expect((await entity(page, c))!.keys.target).toBe("track5");
});

test("9. per-map texture lights", async ({ page }) => {
  await cmd(page, { op: "add_box", min: [-64, -64, 0], max: [64, 64, 8], texture: "+0~LIGHT3A" });
  await menu(page, "Map", "Texture lights…");
  const d = page.getByRole("dialog", { name: "Texture lights" });
  await expect(d.getByRole("button", { name: "+ +0~LIGHT3A" })).toBeVisible();
  await d.getByRole("button", { name: "+ +0~LIGHT3A" }).click();
  await d.getByLabel("Brightness").fill("abc");
  await expect(d.getByRole("button", { name: "Save texture lights" })).toBeDisabled();
  await d.getByLabel("Brightness").fill("8000");
  await shot(page, "9-texlights");
  await d.getByRole("button", { name: "Save texture lights" }).click();
  await expect(d).toHaveCount(0);
  const tl = await api(page, "/api/tools/editor/texlights");
  expect(tl.lights).toEqual([{ texture: "+0~LIGHT3A", value: "8000", ok: true }]);
  const e = (await st(page, (s) => s.doc.entities.find((x: { classname: string }) => x.classname === "info_texlights"))) as { keys: [string, string][] };
  expect(Object.fromEntries(e.keys)["+0~LIGHT3A"]).toBe("8000");
  // the compiler reads it: the compile sends the map as it is (checked by the real compile test)
});

test("10. the compiled test maps in the app's own viewer: texture lights and the sky", async ({ page }) => {
  // (the maps cargo's real_compile_editor_parity made, put in the dev server's game copy)
  test.skip(!process.env.LS_PARITY_MAPS, "needs LS_PARITY_MAPS (the compiled ls_parity_* maps in the game copy's maps folder)");
  const view = async (map: string, fly = false) => {
    await page.goto(`/tools-dev.html?open=map:${map}`);
    await page.locator("canvas").first().waitFor({ timeout: 30_000 });
    if (fly) await page.evaluate(async () => (await import(/* @vite-ignore */ "/src/stores/tools.ts")).useTools.getState().setCamera("fly"));
    await page.waitForTimeout(4000);
    await shot(page, `10-viewer-${map}${fly ? "-fly" : ""}`);
  };
  await view("ls_parity_dark");
  await view("ls_parity_texlights");
});
