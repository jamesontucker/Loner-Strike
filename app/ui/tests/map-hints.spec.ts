// Map hints: the Hints layer in the Nav fixer and the Map editor (common/HintsPanel.tsx), the
// same file in both. The hints routes are answered here (a hints file in memory), so nothing on
// disk changes and it runs against any dev server:
//   npx playwright test tests/map-hints.spec.ts --project large
// Screenshots land in test-results (and LS_SHOTS when set).
import { expect, test, type Page } from "@playwright/test";

const MAP = process.env.LS_TOOLS_NAV_MAP || "de_dust2";

type Hint = { kind: string; pts: [number, number, number][]; r?: number; yaw?: number; team?: string; w?: number; l?: number };

/** A hints "file" kept per test: what the page saved, and the waypoint import's answer. */
async function fakeHints(page: Page, start: Hint[] = []) {
  const file = { hints: start, saves: 0 };
  await page.route(/\/api\/tools\/hints\/[^/]+(\/(save|import))?$/, async (route) => {
    const url = route.request().url();
    if (url.endsWith("/save")) {
      const body = route.request().postDataJSON() as { hints: Hint[] };
      file.hints = body.hints;
      file.saves++;
      await new Promise((r) => setTimeout(r, 400)); // (long enough to see "Saving…")
      return route.fulfill({ json: { file: `/game/cstrike/maps/${MAP}.lsh`, exists: true, hints: body.hints, skipped: [], saved: true, message: `Saved ${body.hints.length} hints for ${MAP}.` } });
    }
    if (url.endsWith("/import")) {
      return route.fulfill({
        json: {
          format: "YaPB graph",
          version: 2,
          nodes: 1238,
          author: "someone",
          map: "",
          hints: [
            { kind: "camp", pts: [[-1360, 1872, -18]], yaw: 45 },
            { kind: "sniper", pts: [[-1200, 2200, 64]], yaw: 270 },
            { kind: "duck", pts: [[-600, 1700, 0]], r: 40 },
          ],
          counts: [["camp", 1], ["sniper", 1], ["duck", 1]],
          skipped: ["1238 waypoints and their paths: the nav still decides where bots walk.", "4 × ladder (the nav has the ladders)"],
        },
      });
    }
    return route.fulfill({ json: { file: `/game/cstrike/maps/${MAP}.lsh`, exists: file.hints.length > 0, hints: file.hints, skipped: [], version: 1 } });
  });
  return file;
}

async function shot(page: Page, name: string) {
  const dir = process.env.LS_SHOTS;
  await page.screenshot({ path: dir ? `${dir}/${test.info().project.name}-${name}` : test.info().outputPath(name) });
}

async function openFixer(page: Page) {
  await page.addInitScript(() => localStorage.setItem("ls.navfix.layout", "top"));
  await page.goto(`/tools-dev.html?open=navfix:${MAP}`);
  await page.locator(".navfix-view canvas").first().waitFor({ timeout: 60_000 });
  await expect(page.locator(".tools-overlay")).toHaveCount(0, { timeout: 60_000 });
  await page.waitForTimeout(1200);
}

test("Nav fixer: the Hints layer places, picks, edits and saves hints", async ({ page }) => {
  const file = await fakeHints(page, [{ kind: "avoid", pts: [[0, 0, 0]], r: 200 }]);
  await openFixer(page);
  await page.getByRole("button", { name: /^Hints/ }).click();
  const panel = page.locator(".hints-panel");
  await expect(panel).toBeVisible();
  await expect(panel).toContainText("Like waypoints");
  await expect(panel).toContainText("1 avoid zone");
  // a camp spot where the mouse meets the map (the middle of the top-down view)
  await panel.getByRole("button", { name: "Camp spot" }).click();
  const r = (await page.locator(".navfix-view").first().boundingBox())!;
  let placed = false;
  for (const [fx, fy] of [[0.5, 0.5], [0.45, 0.55], [0.55, 0.45], [0.4, 0.4], [0.6, 0.6]]) {
    await page.mouse.click(r.x + r.width * fx, r.y + r.height * fy);
    await page.waitForTimeout(150);
    if (await page.locator(".hints-picked").isVisible()) {
      placed = true;
      break;
    }
  }
  expect(placed, "a click on the map placed a hint").toBe(true);
  await expect(panel).toContainText("1 camp spot");
  await page.locator(".hints-picked").getByLabel("Facing").fill("90");
  await page.locator(".hints-picked").getByLabel("Team").selectOption("ct");
  await shot(page, "hints-navfix.png");
  // saving shows its spinner, then the file has both
  const save = panel.getByRole("button", { name: "Save hints" });
  await save.click();
  await expect(panel.getByRole("button", { name: "Saving…" })).toBeVisible();
  await expect(panel.getByRole("button", { name: "Save hints" })).toBeDisabled({ timeout: 5000 });
  expect(file.saves).toBe(1);
  expect(file.hints.map((h) => h.kind)).toEqual(["avoid", "camp"]);
  expect(file.hints[1].yaw).toBe(90);
  expect(file.hints[1].team).toBe("ct");
  // Del deletes the picked one; Undo brings it back
  await page.locator(".navfix-view canvas").first().hover();
  await page.keyboard.press("Delete");
  await expect(panel).not.toContainText("1 camp spot");
  await panel.getByRole("button", { name: "Undo" }).click();
  await expect(panel).toContainText("1 camp spot");
});

test("Nav fixer: waypoint import shows what it found before anything is kept", async ({ page }) => {
  const file = await fakeHints(page);
  await openFixer(page);
  await page.getByRole("button", { name: /^Hints/ }).click();
  const panel = page.locator(".hints-panel");
  await panel.locator('input[type="file"]').setInputFiles({ name: `${MAP}.graph`, mimeType: "application/octet-stream", buffer: Buffer.from("BPAY fake bytes") });
  const sheet = page.getByRole("dialog", { name: "Import waypoints" });
  await expect(sheet).toBeVisible();
  await expect(sheet).toContainText("YaPB graph");
  await expect(sheet).toContainText("1238 waypoints");
  await sheet.getByText("Left out").click();
  await expect(sheet).toContainText("the nav still decides");
  await shot(page, "hints-import.png");
  await sheet.getByRole("button", { name: "Add 3 hints" }).click();
  await expect(panel).toContainText("1 sniper spot");
  // (added, not saved)
  expect(file.saves).toBe(0);
  await expect(panel.getByRole("button", { name: "Save hints" })).toBeEnabled();
  await shot(page, "hints-imported.png");
});

test("Map editor: the Hint tool and its panel use the same file", async ({ page }) => {
  await fakeHints(page, [
    { kind: "hold", pts: [[0, 0, 0]], r: 160, yaw: 0 },
    { kind: "route", pts: [[-256, -256, 0], [0, -256, 0], [256, 0, 0]] },
  ]);
  await page.goto("/editor-dev.html");
  await page.getByRole("button", { name: "New map" }).click();
  const leave = page.getByRole("button", { name: "Leave them" });
  if (await leave.waitFor({ timeout: 1500 }).then(() => true, () => false)) await leave.click();
  await page.locator(".ed-pane").first().waitFor();
  await page.waitForTimeout(1500);
  await page.locator('.editor-tool[data-cmd="tool.hint"]').click();
  const panel = page.locator(".hints-panel");
  await expect(panel).toBeVisible({ timeout: 10_000 });
  await expect(panel).toContainText("1 hold point");
  await expect(panel).toContainText("1 preferred route");
  await expect(page.locator(".editor-option-note")).toContainText("like waypoints");
  // a click on the room's floor in the 3D view places the kind picked (a sniper spot)
  await panel.getByRole("button", { name: "Sniper spot" }).click();
  const pane = (await page.locator(".ed-pane").first().boundingBox())!;
  await page.mouse.click(pane.x + pane.width * 0.5, pane.y + pane.height * 0.72);
  await expect(panel).toContainText("1 sniper spot");
  await expect(page.locator(".hints-picked")).toContainText("Sniper spot");
  await shot(page, "hints-editor.png");
});

test("Nav fixer: a Base spot takes a box's size and a note, and saves", async ({ page }) => {
  const file = await fakeHints(page, [{ kind: "base", pts: [[0, 0, 0]] }]);
  await openFixer(page);
  await page.getByRole("button", { name: /^Hints/ }).click();
  const panel = page.locator(".hints-panel");
  await expect(panel).toContainText("1 base spot");
  await panel.getByRole("button", { name: "Base spot" }).click();
  await expect(panel.locator(".hints-help")).toContainText("Base Builder");
  const r = (await page.locator(".navfix-view").first().boundingBox())!;
  for (const [fx, fy] of [[0.5, 0.5], [0.45, 0.55], [0.55, 0.45], [0.4, 0.4], [0.6, 0.6]]) {
    await page.mouse.click(r.x + r.width * fx, r.y + r.height * fy);
    await page.waitForTimeout(150);
    if (await panel.getByText("2 base spots").isVisible()) break;
  }
  await expect(panel).toContainText("2 base spots");
  const picked = page.locator(".hints-picked");
  await expect(picked).toContainText("Base spot");
  for (const label of ["Size", "Team"]) await expect(picked.getByLabel(label)).toHaveCount(0);
  await picked.getByLabel("Width").fill("192");
  await picked.getByLabel("Length").fill("256");
  await picked.getByLabel("Door faces").fill("90");
  await picked.getByLabel("Note").fill("the plaza");
  await shot(page, "hints-base.png");
  await panel.getByRole("button", { name: "Save hints" }).click();
  await expect(panel.getByRole("button", { name: "Save hints" })).toBeDisabled({ timeout: 5000 });
  expect(file.hints.map((h) => h.kind)).toEqual(["base", "base"]);
  expect(file.hints[1]).toMatchObject({ w: 192, l: 256, yaw: 90 });
});
