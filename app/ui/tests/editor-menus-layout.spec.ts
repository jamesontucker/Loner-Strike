// Map editor menus, layout and wording (2.0 review round 4, batch B12), on tools-dev.html (the app's
// layout: the side bar, plus the app's 64 px top bar, which tools-dev.html leaves out) against the Tools
// dev server (docs/TOOLS-DEV.md):
//   U-028  a menu is as tall as the room under it: View's and Map's last items can be reached (normal, Focus)
//   U-029  disabled menu items look dimmed next to enabled ones, and say why they're off
//   U-030  at the 820x600 smallest window the 3D view shows: the side panels fold to tabs that open over it
//   U-076  Grid and snapping: each checkbox sits beside its own words
//   U-077  the command is "Playtest" everywhere in the editor: the bar, the menus (F5)
//   U-078  Map properties: a sun is optional; without one, a note and Add a day sun / Add moonlight
//          (each one undo step); Save never adds one
// Screenshots (LS_SHOTS, default test-results/b12) for a person to look at.
import { expect, test, type Page } from "@playwright/test";
import * as fs from "node:fs";
import * as path from "node:path";

const SHOTS = process.env.LS_SHOTS || "test-results/b12";
const STRIP = 64;

async function size(page: Page, width: number, height: number) {
  await page.setViewportSize({ width, height });
  await page.evaluate((strip) => {
    let el = document.getElementById("b12-strip");
    if (!el) {
      el = document.createElement("style");
      el.id = "b12-strip";
      document.head.appendChild(el);
    }
    el.textContent = `.main::before { content: ""; display: block; flex: none; height: ${strip}px; background: #353c2f; }`;
  }, STRIP);
  await page.waitForTimeout(600);
}

async function shot(page: Page, name: string) {
  fs.mkdirSync(SHOTS, { recursive: true });
  const vp = page.viewportSize()!;
  await page.screenshot({ path: path.join(SHOTS, `b12-${name}-${vp.width}x${vp.height}.png`) });
}

async function open(page: Page, width = 1440, height = 900) {
  await page.addInitScript(() => {
    localStorage.setItem("ls.editor.nav", JSON.stringify({ preset: "unreal", speed: 3 }));
    localStorage.setItem("ls.editor.navHint", "1");
    localStorage.setItem("ls.editor.tour", JSON.stringify({ offered: true, never: true }));
    localStorage.setItem("ls.tools.focusHintSeen", JSON.stringify(["editor"]));
    // the editor's own first layout (no dock layout or Focus remembered)
    if (!sessionStorage.getItem("b12.started")) {
      localStorage.removeItem("ls.editor.dock");
      localStorage.removeItem("ls.tools.focus");
      sessionStorage.setItem("b12.started", "1");
    }
  });
  await page.setViewportSize({ width, height });
  await page.goto("/tools-dev.html?open=editor");
  await size(page, width, height);
  await page.getByRole("button", { name: "New map" }).click();
  const leave = page.getByRole("button", { name: "Leave them" });
  if (await leave.waitFor({ timeout: 1500 }).then(() => true, () => false)) await leave.click();
  await page.locator(".ed-pane").first().waitFor();
  await page.waitForTimeout(800);
}

async function openMenu(page: Page, name: string) {
  await page.locator(".ed-menu-title", { hasText: new RegExp(`^${name}$`) }).click();
  const list = page.locator(`.ed-menu-list[aria-label="${name}"]`);
  await expect(list).toBeVisible();
  return list;
}

/** The menu fits the window, and its last item can be scrolled to and clicked (nothing else on top of it). */
async function lastItemReachable(page: Page, name: string) {
  const list = await openMenu(page, name);
  const vh = page.viewportSize()!.height;
  const box = (await list.boundingBox())!;
  expect(box.y + box.height, `${name}: the menu ends inside the window`).toBeLessThanOrEqual(vh);
  const last = list.locator("li > button").last();
  await last.scrollIntoViewIfNeeded();
  const b = (await last.boundingBox())!;
  expect(b.y + b.height, `${name}: the last item is inside the window`).toBeLessThanOrEqual(vh);
  const hit = await last.evaluate((el) => {
    const r = el.getBoundingClientRect();
    const at = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
    return !!at && el.contains(at);
  });
  expect(hit, `${name}: the last item is on top where it shows`).toBe(true);
  return list;
}

test.beforeEach(async ({ page }) => {
  test.setTimeout(180_000);
  page.on("console", (m) => m.type() === "error" && console.log("CONSOLE", m.text().slice(0, 200)));
});

test("U-028: View and Map menus fit the window: the last items can be reached", async ({ page }) => {
  await open(page);
  for (const [w, h] of [[1440, 900], [820, 600]] as const) {
    await size(page, w, h);
    for (const m of ["View", "Map"]) {
      const list = await lastItemReachable(page, m);
      await list.evaluate((el) => (el.scrollTop = 0));
      await shot(page, `menu-${m.toLowerCase()}`);
      await page.keyboard.press("Escape");
    }
    // the portal items (the last of Map) and Background pictures… (View) are there
    const map = await openMenu(page, "Map");
    await expect(map.getByRole("menuitem", { name: /portals/i }).first()).toBeAttached();
    await page.keyboard.press("Escape");
    const view = await openMenu(page, "View");
    await expect(view.getByRole("menuitem", { name: /Background pictures/ })).toBeAttached();
    await page.keyboard.press("Escape");
    // Focus gives the editor the whole window: the menus fit there too
    await page.getByRole("button", { name: "Focus", exact: true }).click();
    await page.waitForTimeout(500);
    await lastItemReachable(page, "View");
    await shot(page, "menu-view-focus");
    await page.keyboard.press("Escape");
    await lastItemReachable(page, "Map");
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: /Exit focus/ }).first().click();
    await expect(page.getByRole("button", { name: "Focus", exact: true })).toBeVisible();
  }
});

test("U-029: with nothing picked, Cut and Copy look dimmed next to enabled items and say why", async ({ page }) => {
  await open(page);
  const list = await openMenu(page, "Edit");
  const cut = list.getByRole("menuitem", { name: /^Cut/ });
  const copy = list.getByRole("menuitem", { name: /^Copy(?! (properties|transform))/ });
  await expect(cut).toBeDisabled();
  await expect(copy).toBeDisabled();
  const on = list.locator("li > button:not(:disabled)").first();
  await expect(on).toBeEnabled();
  const opacity = (l: typeof on) => l.evaluate((el) => Number(getComputedStyle(el).opacity));
  expect(await opacity(cut)).toBeLessThan(0.6);
  expect(await opacity(on)).toBe(1);
  await expect(cut).toHaveAttribute("title", /Pick something/);
  await shot(page, "menu-edit-nothing-picked");
  await page.keyboard.press("Escape");
  // the Recent files heading isn't an item: it stays as it was
});

test("U-030: at 820x600 and 1024x680 the map shows: the side panels fold to tabs and open over the view", async ({ page }) => {
  await open(page, 820, 600);
  const canvas = page.locator(".editor-page .tools-canvas");
  let c = (await canvas.boundingBox())!;
  expect(c.width, "the view's width at 820x600").toBeGreaterThanOrEqual(360);
  expect(c.height, "the view's height at 820x600").toBeGreaterThanOrEqual(200);
  const strip = page.locator(".ed-dock-folded .ed-dock-strip");
  await expect(strip).toBeVisible();
  await shot(page, "new-map");
  // a folded tab opens its panel over the view; a click in the view closes it; Esc too
  const inspect = strip.getByRole("tab", { name: "Inspect" });
  await inspect.click();
  const peek = page.locator(".ed-dock-peek");
  await expect(peek).toBeVisible();
  await expect(peek).toContainText("Map properties");
  await shot(page, "new-map-inspect-open");
  await inspect.click();
  await expect(peek).toHaveCount(0);
  await strip.getByRole("tab", { name: "Outline" }).click();
  await expect(peek).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(peek).toHaveCount(0);
  // a panel asked for elsewhere (View > Panel: Inspect) opens over the view too
  const view = await openMenu(page, "View");
  await view.getByRole("menuitem", { name: "Panel: Inspect" }).click();
  await expect(peek).toBeVisible();
  await expect(peek).toContainText("Map properties");
  c = (await canvas.boundingBox())!;
  await page.mouse.click(c.x + 40, c.y + c.height / 2);
  await expect(peek).toHaveCount(0);
  // a wider window: the panels are back beside the view
  await size(page, 1024, 680);
  await expect(strip).toHaveCount(0);
  c = (await canvas.boundingBox())!;
  expect(c.width, "the view's width at 1024x680").toBeGreaterThanOrEqual(360);
  expect(c.height, "the view's height at 1024x680").toBeGreaterThanOrEqual(240);
  await shot(page, "new-map");
  await size(page, 1440, 900);
  await expect(strip).toHaveCount(0);
});

test("U-076: Grid and snapping puts each checkbox beside its own words", async ({ page }) => {
  await open(page);
  const view = await openMenu(page, "View");
  await view.getByRole("menuitem", { name: /Grid and snapping/ }).click();
  const dialog = page.getByRole("dialog");
  const boxes = dialog.locator(".ed-form > label.editor-check");
  expect(await boxes.count()).toBeGreaterThan(0);
  for (const l of await boxes.all()) {
    const same = await l.evaluate((el) => {
      const box = el.querySelector("input")!.getBoundingClientRect();
      const r = document.createRange();
      r.selectNodeContents(el);
      const text = [...r.getClientRects()].filter((x) => x.left >= box.right - 1);
      const mid = box.top + box.height / 2;
      return text.some((t) => t.top <= mid && t.bottom >= mid);
    });
    expect(same, `${await l.innerText()}: the box is on its words' line`).toBe(true);
  }
  await shot(page, "dialog-grid");
  await page.keyboard.press("Escape");
});

test("U-077: Map › Playtest (F5), the same name as the bar's button", async ({ page }) => {
  await open(page);
  const map = await openMenu(page, "Map");
  const item = map.getByRole("menuitem", { name: /^Playtest/ });
  await expect(item).toBeVisible();
  await expect(item.locator("kbd")).toHaveText("F5");
  await expect(map).not.toContainText("Test in Play");
  await shot(page, "menu-map-playtest");
  await page.keyboard.press("Escape");
  const bar = page.locator(".ed-bar-actions");
  await expect(bar.getByRole("button", { name: "Playtest", exact: true })).toBeVisible();
  await expect(bar).not.toContainText("Test in Play");
  await shot(page, "bar-playtest");
});

test("U-078: a sun is optional: Map properties offers a day sun or moonlight, each one undo step; Save never adds one", async ({ page }) => {
  await open(page);
  type Sun = { id: number; light: string; pitch: string; angle: string };
  const suns = () =>
    page.evaluate(async () => {
      const d = await (await fetch("/api/tools/editor/doc", { headers: { "X-Panel": "1" } })).json();
      const key = (e: { keys: [string, string][] }, k: string) => e.keys.find(([x]) => x === k)?.[1] ?? "";
      return (d.entities as { id: number; classname: string; keys: [string, string][] }[])
        .filter((e) => e.classname === "light_environment")
        .map((e) => ({ id: e.id, light: key(e, "_light"), pitch: key(e, "pitch"), angle: key(e, "angle") }));
    }) as Promise<Sun[]>;
  const post = (url: string, body?: unknown) =>
    page.evaluate(
      async ([u, b]) => (await fetch(u as string, { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: b === undefined ? undefined : JSON.stringify(b) })).json(),
      [url, body] as const,
    );
  // the starter map has a sun: take it out, as a map made elsewhere may not have one (the page follows)
  const had = await suns();
  expect(had.length).toBe(1);
  const r = await post("/api/tools/editor/cmd", { op: "delete", entities: had.map((x) => x.id) });
  expect(r.error ?? null).toBeNull();
  await expect.poll(async () => (await suns()).length).toBe(0);
  await expect(page.locator(".editor-page .tools-status")).toContainText("4 entities", { timeout: 10_000 });
  const props = async () => {
    const map = await openMenu(page, "Map");
    await map.getByRole("menuitem", { name: /^Map properties/ }).click();
    const d = page.getByRole("dialog");
    await expect(d).toBeVisible();
    return d;
  };
  let dialog = await props();
  await expect(dialog.locator("h3", { hasText: /^Sun$/ })).toBeVisible();
  await expect(dialog).toContainText("No sun: the sky won't light anything. Fine for a dark map.");
  await expect(dialog.getByRole("button", { name: "Add a day sun" })).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Add moonlight" })).toBeVisible();
  // no sun fields to change while there's no sun (Save wouldn't keep them)
  await expect(dialog.getByLabel("Brightness", { exact: true })).toHaveCount(0);
  await shot(page, "dialog-map-properties-no-sun");
  // Save never adds a sun on its own
  await dialog.getByRole("button", { name: "Save properties" }).click();
  await expect(dialog).toHaveCount(0);
  await page.waitForTimeout(500);
  expect(await suns()).toEqual([]);
  // Add moonlight: dim, cool blue, one undo step; the fields then show it
  dialog = await props();
  await dialog.getByRole("button", { name: "Add moonlight" }).click();
  await expect.poll(async () => (await suns()).map(({ light, pitch, angle }) => ({ light, pitch, angle }))).toEqual([{ light: "150 170 220 60", pitch: "-45", angle: "45" }]);
  await expect(dialog).not.toContainText("No sun");
  await expect(dialog.getByLabel("Brightness", { exact: true })).toHaveValue("60");
  await shot(page, "dialog-map-properties-moonlight");
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await post("/api/tools/editor/undo");
  await expect.poll(async () => (await suns()).length).toBe(0);
  await expect(page.locator(".editor-page .tools-status")).toContainText("4 entities", { timeout: 10_000 });
  // Add a day sun: the usual one, one undo step too
  dialog = await props();
  await expect(dialog).toContainText("No sun");
  await dialog.getByRole("button", { name: "Add a day sun" }).click();
  await expect.poll(async () => (await suns()).map(({ light, pitch, angle }) => ({ light, pitch, angle }))).toEqual([{ light: "255 255 128 200", pitch: "-60", angle: "45" }]);
  await expect(dialog.getByLabel("Brightness", { exact: true })).toHaveValue("200");
  await shot(page, "dialog-map-properties-day-sun");
  // with a sun, Save keeps it as the fields say
  await dialog.getByRole("button", { name: "Save properties" }).click();
  await expect(dialog).toHaveCount(0);
  expect((await suns()).length).toBe(1);
});
