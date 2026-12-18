// The c13 Windows bench (~/loner-strike-bench/windows-c13/README.md), the map editor's part, against a Tools
// dev server (docs/TOOLS-DEV.md) whose LS_TEST_GAME is a folder with an empty cstrike in it: the editor has
// a document to work on, and the computer has no Counter-Strike (servers::client finds none).
//   B-W2  number fields take a typed minus sign, a cleared field and a number on its way (Terrain's corners)
//   B-W4  Playtest with no game names the game, not the map compiler; the Compile panel says where to get it
//   B-W6  after leaving a map with unsaved changes, coming back says it's still open (no crash wording)
//   B-W8  at 1280×800 (the Steam Deck's size, a maximized window) the 3D view is usable and every tool shows
// Screenshots (LS_SHOTS, default test-results/c13) at 1440×900 and at a maximized 1280×800 window.
import { expect, test, type Page } from "@playwright/test";
import * as fs from "node:fs";
import * as path from "node:path";

const SHOTS = process.env.LS_SHOTS || "test-results/c13";

const api = (page: Page, p: string, body?: unknown) =>
  page.evaluate(
    async ([u, b]) => (await fetch(u as string, b === undefined ? { headers: { "X-Panel": "1" } } : { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify(b) })).json(),
    [p, body] as const,
  );

/** The window sizes: 1440×900, and a maximized window on a 1280×800 screen (Windows: about 727 px inside,
 *  under the title bar and over the taskbar), with the app's 64 px top bar, which tools-dev.html leaves out. */
const SIZES = [
  { name: "1440x900", width: 1440, height: 900, strip: 0 },
  { name: "1280x800max", width: 1280, height: 727, strip: 64 },
];

async function sized(page: Page, s: (typeof SIZES)[number]) {
  await page.setViewportSize({ width: s.width, height: s.height });
  await page.evaluate((strip) => {
    let el = document.getElementById("c13-strip");
    if (!el) {
      el = document.createElement("style");
      el.id = "c13-strip";
      document.head.appendChild(el);
    }
    el.textContent = strip ? `.main::before { content: ""; display: block; flex: none; height: ${strip}px; background: #353c2f; }` : "";
  }, s.strip);
  await page.waitForTimeout(700);
}

async function shots(page: Page, name: string) {
  fs.mkdirSync(SHOTS, { recursive: true });
  for (const s of SIZES) {
    await sized(page, s);
    await page.screenshot({ path: path.join(SHOTS, `c13-${name}-${s.name}.png`) });
  }
  await sized(page, SIZES[0]);
}

async function open(page: Page, clean = true) {
  await page.addInitScript((clean) => {
    localStorage.setItem("ls.editor.nav", JSON.stringify({ preset: "unreal", speed: 3 }));
    localStorage.setItem("ls.editor.navHint", "1");
    localStorage.setItem("ls.editor.tour", JSON.stringify({ offered: true, never: true }));
    localStorage.setItem("ls.tools.focusHintSeen", JSON.stringify(["editor"]));
    // a first open: the editor's own first layout (no dock layout or Focus remembered)
    if (clean && !sessionStorage.getItem("c13.started")) {
      localStorage.removeItem("ls.editor.dock");
      localStorage.removeItem("ls.tools.focus");
      sessionStorage.setItem("c13.started", "1");
    }
  }, clean);
  await page.goto("/tools-dev.html?open=editor");
}

async function newMap(page: Page) {
  await page.getByRole("button", { name: "New map" }).click();
  const leave = page.getByRole("button", { name: "Leave them" });
  if (await leave.waitFor({ timeout: 1500 }).then(() => true, () => false)) await leave.click();
  await page.locator(".ed-pane").first().waitFor();
  // (the question's sheet fades out; while it's there the editor's keys wait, as they should: WebKit
  // still had it up when B-W2 pressed K straight after a "Leave them", run after a spec that left changes)
  await expect(page.locator(".sheet-backdrop")).toHaveCount(0);
}

test.beforeEach(async ({ page }) => {
  test.setTimeout(180_000);
  page.on("console", (m) => m.type() === "error" && console.log("CONSOLE", m.text().slice(0, 200)));
});

test("B-W2: Terrain's numbers take a typed minus sign and a cleared field", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  await open(page);
  await newMap(page);
  await page.keyboard.press("k");
  const panel = page.getByTestId("terrain-panel");
  await expect(panel).toBeVisible();
  await page.locator(".editor-options").getByRole("button", { name: "Create", exact: true }).click();
  const west = panel.getByLabel("West (x)");
  const south = panel.getByLabel("South (y)");
  // typed key by key, as a person does (fill() sets the whole value at once and never showed the bug)
  await west.click();
  await west.pressSequentially("-256");
  await expect(west).toHaveValue("-256");
  // (the area now has its other corners filled in: South holds -512; typed over)
  await south.selectText();
  await south.pressSequentially("-512");
  await expect(south).toHaveValue("-512");
  await west.press("Tab");
  await expect(west).toHaveValue("-256");
  // a field holding a number: cleared and typed again, minus first
  await west.selectText();
  await page.keyboard.press("Backspace");
  await expect(west).toHaveValue("");
  await west.pressSequentially("-1024");
  await expect(west).toHaveValue("-1024");
  // a digit added on the way to a number: not snapped to the limit while typing; fitted when the field is left
  await panel.getByLabel("North (y)").selectText();
  await panel.getByLabel("North (y)").pressSequentially("5120");
  await expect(panel.getByLabel("North (y)")).toHaveValue("5120");
  await panel.getByLabel("North (y)").press("Enter");
  await expect(panel.getByLabel("North (y)")).toHaveValue("4096");
  // the options bar's Height takes a minus too
  const height = page.locator(".editor-options .terrain-num").first();
  await height.selectText();
  await height.pressSequentially("-64");
  await expect(height).toHaveValue("-64");
  await height.press("Tab");
  await expect(height).toHaveValue("-64");
  // the area the panel would make: west -1024 .. east 512, south -512 .. north 4096 (the size estimate shows)
  await expect(panel).toContainText(/cells/);
  await shots(page, "terrain-minus");
  expect(errors).toEqual([]);
});

test("B-W4: Playtest with no game says the game is missing, and where to get it", async ({ page }) => {
  await open(page);
  await newMap(page);
  const status = await api(page, "/api/tools/compile/status");
  expect(status.noGame, "the dev server's game folder isn't a real install").toBe(true);
  await page.getByRole("button", { name: "Playtest", exact: true }).first().click();
  const toast = page.locator(".toast, [role=status]").filter({ hasText: "Compiling and Playtest need Counter-Strike 1.6 or Condition Zero" });
  await expect(toast.first()).toBeVisible({ timeout: 15000 });
  await expect(page.getByText("Compiling maps needs SDHLT, a free GoldSrc map compiler. Download it first.")).toHaveCount(0);
  const help = page.getByTestId("no-game-help");
  await expect(help.getByRole("heading", { name: "Compiling needs the game" })).toBeVisible();
  await expect(help.getByRole("link", { name: "Counter-Strike 1.6" })).toHaveAttribute("href", "https://store.steampowered.com/app/10/");
  await expect(help.getByRole("link", { name: "Condition Zero" })).toHaveAttribute("href", "https://store.steampowered.com/app/80/");
  await shots(page, "testinplay-nogame");
});

test("B-W6: back to the editor after leaving a changed map: it's still open, no crash wording", async ({ page }) => {
  await open(page);
  await newMap(page);
  // made the way the page makes a change (its store, as a tool's button does), so the page knows the map has
  // unsaved changes, as it does for a person (a change made over /api/tools/editor/cmd reaches the page only
  // with its next answer: whether the page knew, and asked below, came down to timing and window size)
  const made = await page.evaluate(async () => {
    const s = (window as unknown as { __lsEditor: { getState: () => { cmd: (b: unknown) => Promise<{ error?: string }> } } }).__lsEditor.getState();
    return (await s.cmd({ op: "add_box", min: [0, 0, 0], max: [64, 64, 64], texture: "CRATE01" })).error ?? null;
  });
  expect(made).toBeNull();
  await expect.poll(() => page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { doc: { dirty: boolean } } } }).__lsEditor.getState().doc.dirty)).toBe(true);
  // the autosave written while it was open (every 3 minutes in the app)
  expect((await api(page, "/api/tools/editor/autosave", {})).saved).toBe(true);
  expect((await api(page, "/api/tools/editor/recovery")).open).toBe(true);
  // away and back: the trail's "Map editor" (the editor's start screen, as Create › Map editor is in the app),
  // the map still open in the app
  await page.getByRole("navigation", { name: "Where you are" }).getByRole("button", { name: "Map editor" }).click();
  // nothing is lost going to the start screen: no "Leave without saving your changes?"
  await expect(page.getByRole("button", { name: /^Back to/ })).toBeVisible({ timeout: 30000 });
  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  await expect(page.getByText(/is still open \(with unsaved changes\)/)).toBeVisible();
  await expect(page.getByText(/was kept/)).toHaveCount(0);
  await expect(page.getByText(/may have closed before it was saved/)).toHaveCount(0);
  await shots(page, "editor-back");
  await page.getByRole("button", { name: /^Back to/ }).click();
  await page.locator(".ed-pane").first().waitFor();
  // and the crumb's Back from the map's start screen, then Forward to the map: still no question
  await page.getByRole("navigation", { name: "Where you are" }).getByRole("button", { name: "Map editor" }).click();
  await expect(page.getByRole("button", { name: /^Back to/ })).toBeVisible();
  await page.goBack();
  await page.locator(".ed-pane").first().waitFor();
  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  await api(page, "/api/tools/editor/discard-recovery", {});
});

test("B-W8: a maximized 1280×800 window: a usable 3D view and every tool on the rail", async ({ page }) => {
  await open(page);
  await sized(page, SIZES[1]);
  await newMap(page);
  const view = page.locator(".tools-canvas").first();
  const rail = page.locator(".editor-tools");
  const measure = async () => ({
    view: (await view.boundingBox())!.height,
    railScrolls: await rail.evaluate((el) => el.scrollHeight > el.clientHeight + 1),
  });
  // the first layout: the bottom panels folded to their tabs
  const first = await measure();
  console.log("1280x800 first open", JSON.stringify(first));
  expect(first.view).toBeGreaterThan(300);
  expect(first.railScrolls, "all 15 tools on the rail").toBe(false);
  await shots(page, "editor-first");
  // Playtest (no game here) opens the Compile panel: the view keeps most of the column
  await sized(page, SIZES[1]);
  await page.getByRole("button", { name: "Playtest", exact: true }).first().click();
  await expect(page.getByTestId("no-game-help")).toBeVisible({ timeout: 15000 });
  await page.waitForTimeout(500);
  const docked = await measure();
  console.log("1280x800 compile open", JSON.stringify(docked));
  expect(docked.view).toBeGreaterThan(200);
  expect(docked.railScrolls).toBe(false);
  await shots(page, "editor-compile-open");
});
