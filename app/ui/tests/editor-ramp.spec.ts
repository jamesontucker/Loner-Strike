// Map editor, the Ramp tool (surf ramps, 2.0): click a path in the Top view, see the ramp and its
// numbers live in the Inspector (pieces, exact joints, the real surf angle, the engine-limit
// budget), a setting that can't work says why, Make ramp makes one object (one undo step), and
// picking it later offers Edit ramp, which changes it as one more step. Checks find no seam.
// Runs on editor-dev.html against the tools dev server:
//   LS_VITE_PORT=<vite> LS_SHOTS=<folder> npx playwright test editor-ramp --project=large
import { expect, test, type Page } from "@playwright/test";

const SHOTS = process.env.LS_SHOTS ?? "test-results/ramp-shots";

const api = (page: Page, path: string, body?: unknown) =>
  page.evaluate(
    async ([p, b]) =>
      (
        await fetch(
          p as string,
          b === undefined
            ? { headers: { "X-Panel": "1" } }
            : {
                method: "POST",
                headers: { "Content-Type": "application/json", "X-Panel": "1" },
                body: JSON.stringify(b),
              },
        )
      ).json(),
    [path, body] as const,
  );

async function openFloor(page: Page) {
  const errors: string[] = [];
  page.on("pageerror", (e) => !/access control checks/.test(String(e)) && errors.push(String(e)));
  await page.addInitScript(() => {
    localStorage.setItem("ls.editor.nav", JSON.stringify({ preset: "unreal", speed: 3 }));
    localStorage.setItem("ls.editor.navHint", "1");
    localStorage.setItem("ls.editor.tour", JSON.stringify({ offered: true, never: true }));
    localStorage.setItem("ls.editor.panes", JSON.stringify({ layout: "quad", views: ["3d", "top", "front", "side"] }));
  });
  await page.goto("/editor-dev.html");
  await page.getByRole("button", { name: "New map" }).click();
  const leave = page.getByRole("button", { name: "Leave them" });
  if (
    await leave.waitFor({ timeout: 1500 }).then(
      () => true,
      () => false,
    )
  )
    await leave.click();
  await page.locator(".ed-pane").first().waitFor();
  // a wide floor only, so the Top view is fitted to it
  const d0 = await api(page, "/api/tools/editor/doc");
  await api(page, "/api/tools/editor/cmd", {
    op: "delete",
    brushes: d0.brushes.map((x: { id: number }) => x.id),
    entities: d0.entities.map((x: { id: number }) => x.id),
  });
  await api(page, "/api/tools/editor/cmd", {
    op: "add_box",
    min: [-1536, -1536, -16],
    max: [1536, 1536, 0],
    texture: "CRATE01",
  });
  await page.reload();
  const back = page.getByRole("button", { name: /^Back to/ });
  if (
    await back.waitFor({ timeout: 5000 }).then(
      () => true,
      () => false,
    )
  )
    await back.click();
  await page.locator(".ed-pane").first().waitFor();
  await page.waitForTimeout(1500);
  return errors;
}

async function clickTop(page: Page, f: [number, number]) {
  const top = (await page.locator('.ed-pane[data-pane="1"]').boundingBox())!;
  await page.mouse.click(top.x + top.width * f[0], top.y + top.height * f[1]);
  await page.waitForTimeout(150);
}

const shot = async (page: Page, name: string) => {
  const size = page.viewportSize()!.width >= 1440 ? "1440" : "1024";
  await page.screenshot({ path: `${SHOTS}/${name}-${size}.png` });
};

test("draw a surf ramp, see it live, make it, edit it", async ({ page }) => {
  const errors = await openFloor(page);
  await page.locator('.editor-tool[data-cmd="tool.ramp"]').click();
  const panel = page.getByTestId("ramp-panel");
  await expect(panel).toBeVisible();
  await expect(panel).toContainText("No points yet");
  await page.getByLabel("Path Z").fill("768");
  await shot(page, "01-ramp-tool-empty");

  // three points in the Top view: a bend
  await clickTop(page, [0.22, 0.55]);
  await expect(page.locator(".editor-option-note")).toContainText("Click the next point");
  await clickTop(page, [0.5, 0.55]);
  await clickTop(page, [0.72, 0.3]);
  await expect(panel.locator(".ramp-points tbody tr")).toHaveCount(3);
  await expect(panel.locator(".ramp-points tbody tr").first().getByRole("spinbutton").nth(2)).toHaveValue("768");
  // the live result: pieces, exact joints, the surf angle after rounding, the budget
  await expect(panel).toContainText("every corner shared exactly", {
    timeout: 10_000,
  });
  await expect(panel).toContainText("Surf angle");
  await expect(panel.locator(".ramp-bar")).toHaveCount(3);
  await expect(panel).toContainText("Clip nodes");
  await shot(page, "02-ramp-drawn-spline");

  // arcs: straight runs and a round corner (the bend gets a radius)
  await page.getByRole("group", { name: "Path" }).getByRole("button", { name: "Arcs" }).click();
  await expect(panel.getByRole("columnheader", { name: "Radius" })).toBeVisible();
  await expect(panel).toContainText("every corner shared exactly", {
    timeout: 10_000,
  });
  // one-sided at 512 wide the face drops 686 units: taller first
  await page.getByLabel("Height", { exact: true }).fill("768");
  await panel.getByLabel("Surf on").selectOption("left");
  await panel.getByLabel("Flat top", { exact: true }).fill("32");
  // one-sided, the ramp reaches 512 to one side of the path: a wider corner
  await panel.getByLabel("Radius 2").fill("1024");
  await panel.getByLabel("Bank° 2").fill("6");
  await page.waitForTimeout(800); // (the preview is asked for 120 ms after the last change)
  await expect(panel.locator(".ramp-error")).toHaveCount(0);
  await expect(panel).toContainText("every corner shared exactly", {
    timeout: 10_000,
  });
  await shot(page, "03-ramp-arcs-left-lip-bank");

  // a ramp that can't work says why, and can't be made
  await page.getByLabel("Height", { exact: true }).fill("64");
  await expect(panel.locator(".ramp-error")).toContainText("at least that tall", { timeout: 10_000 });
  await expect(page.getByRole("button", { name: "Make ramp" })).toBeDisabled();
  await shot(page, "04-ramp-too-short");
  // (one-sided at 512 wide the face drops 686 units)
  await page.getByLabel("Height", { exact: true }).fill("768");
  await expect(panel.locator(".ramp-error")).toHaveCount(0, {
    timeout: 10_000,
  });

  // make it: one object, one undo step
  const before = (await api(page, "/api/tools/editor/doc")).brushes.length as number;
  await page.getByRole("button", { name: "Make ramp" }).click();
  await expect(page.locator('.editor-tool[data-cmd="tool.select"]')).toHaveAttribute("aria-pressed", "true");
  const doc = await api(page, "/api/tools/editor/doc");
  expect(doc.undo).toBe("Add surf ramp");
  const ramp = doc.groups.find((g: { ramp?: boolean }) => g.ramp);
  expect(ramp).toBeTruthy();
  expect(doc.brushes.length).toBeGreaterThan(before + 3);
  const card = page.getByTestId("ramp-selected");
  await expect(card).toContainText("Surf ramp");
  await shot(page, "05-ramp-made-selected");

  // the checks find no seams on it
  const checks = await api(page, "/api/tools/editor/checks");
  expect(checks.issues.filter((i: { code: string }) => i.code.startsWith("ramp-"))).toEqual([]);
  const list = await api(page, "/api/tools/editor/ramps");
  expect(list.ramps[0].state).toBe("same");
  expect(list.seams).toEqual([]);

  // edit it again: wider, then Apply (one more undo step)
  await card.getByRole("button", { name: "Edit ramp" }).click();
  await expect(panel).toContainText("Editing surf ramp");
  // the ramp as it is now is hidden while it's edited: only the new one is in view
  const hiddenNow = () => page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { hidden: { brushes: Set<number> } } } }).__lsEditor.getState().hidden.brushes.size);
  expect(await hiddenNow()).toBe(list.ramps[0].brushes.length);
  await expect(panel).toContainText("hidden while you edit it");
  await page.getByLabel("Width").fill("640");
  await page.getByLabel("Height", { exact: true }).fill("1024");
  await expect(panel).toContainText("every corner shared exactly", {
    timeout: 10_000,
  });
  await shot(page, "06-ramp-editing");
  await page.getByRole("button", { name: "Apply changes" }).click();
  await expect(page.locator('.editor-tool[data-cmd="tool.select"]')).toHaveAttribute("aria-pressed", "true");
  const after = await api(page, "/api/tools/editor/doc");
  expect(after.undo).toBe("Edit surf ramp");
  expect(await hiddenNow()).toBe(0);
  expect((await api(page, "/api/tools/editor/ramps")).ramps[0].spec.width).toBe(640);
  await shot(page, "07-ramp-edited");
  // editing again and cancelling brings the ramp back as it was
  await page.getByTestId("ramp-selected").getByRole("button", { name: "Edit ramp" }).click();
  await expect(panel).toContainText("Editing surf ramp");
  expect(await hiddenNow()).toBeGreaterThan(0);
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  expect(await hiddenNow()).toBe(0);
  expect(errors).toEqual([]);
});

test("the ramp panel at a small window", async ({ page }) => {
  await page.setViewportSize({ width: 1024, height: 680 });
  const errors = await openFloor(page);
  await page.locator('.editor-tool[data-cmd="tool.ramp"]').click();
  await page.getByLabel("Path Z").fill("768");
  await clickTop(page, [0.3, 0.6]);
  await clickTop(page, [0.7, 0.6]);
  const panel = page.getByTestId("ramp-panel");
  await expect(panel).toContainText("One piece: no joints", {
    timeout: 10_000,
  });
  await shot(page, "08-ramp-small-window");
  // nothing wider than the window
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(wide).toBeLessThanOrEqual(0);
  expect(errors).toEqual([]);
});

// ---- second review, batch B5 (REVIEW-2.0-r2.md S-020, S-021, S-005) -----------------------

const pathZ = (page: Page) => page.getByLabel("Path Z");
const pointZ = (page: Page, n: number) => page.getByTestId("ramp-panel").getByLabel(`Z ${n}`, { exact: true });

async function pane(page: Page, i: number) {
  return (await page.locator(`.ed-pane[data-pane="${i}"]`).boundingBox())!;
}

test("Path Z is where every new point goes, and follows the last point (S-020)", async ({ page }) => {
  const errors = await openFloor(page);
  await page.locator('.editor-tool[data-cmd="tool.ramp"]').click();
  await pathZ(page).fill("768");
  await clickTop(page, [0.22, 0.55]);
  await clickTop(page, [0.5, 0.55]);
  await expect(pointZ(page, 2)).toHaveValue("768");
  // a new height typed once points exist: the next point takes it
  await pathZ(page).fill("1024");
  await pathZ(page).press("Tab");
  await clickTop(page, [0.72, 0.3]);
  await expect(pointZ(page, 3)).toHaveValue("1024");
  await expect(pointZ(page, 1)).toHaveValue("768");
  // the last point's height changed in the table: Path Z follows it
  await pointZ(page, 3).fill("896");
  await pointZ(page, 3).press("Tab");
  await expect(pathZ(page)).toHaveValue("896");
  // (another row's doesn't move it)
  await pointZ(page, 1).fill("800");
  await pointZ(page, 1).press("Tab");
  await expect(pathZ(page)).toHaveValue("896");
  await clickTop(page, [0.8, 0.2]);
  await expect(pointZ(page, 4)).toHaveValue("896");
  await shot(page, "09-ramp-path-z");

  // the last point dragged up in the Front view: Path Z follows it
  const front = await pane(page, 2);
  const at = { x: front.x + front.width * 0.62, y: front.y + front.height * 0.35 };
  await page.mouse.click(at.x, at.y);
  await page.waitForTimeout(200);
  await expect(page.getByTestId("ramp-panel").locator(".ramp-points tbody tr")).toHaveCount(5);
  const z5 = Number(await pointZ(page, 5).inputValue());
  await expect(pathZ(page)).toHaveValue(String(z5));
  await page.mouse.move(at.x, at.y);
  await page.mouse.down();
  await page.mouse.move(at.x, at.y - 60, { steps: 6 });
  await page.mouse.up();
  await expect.poll(async () => Number(await pointZ(page, 5).inputValue())).toBeGreaterThan(z5);
  await expect(pathZ(page)).toHaveValue(await pointZ(page, 5).inputValue());
  await shot(page, "10-ramp-path-z-drag");
  expect(errors).toEqual([]);
});

test("a point drag lost to another window or the system stops dragging (S-005)", async ({ page }) => {
  const errors = await openFloor(page);
  await page.locator('.editor-tool[data-cmd="tool.ramp"]').click();
  await pathZ(page).fill("768");
  await clickTop(page, [0.3, 0.6]);
  await clickTop(page, [0.7, 0.6]);
  await page.evaluate(() => window.addEventListener("pointerdown", (e) => ((window as unknown as { __pid: number }).__pid = e.pointerId), true));
  const top = await pane(page, 1);
  const y = (n: number) => page.getByTestId("ramp-panel").getByLabel(`Y ${n}`, { exact: true });
  for (const how of ["pointercancel", "blur"] as const) {
    // (the second point's handle: where it was clicked; each round puts it back)
    const at = { x: top.x + top.width * 0.7, y: top.y + top.height * 0.6 };
    const y0 = await y(2).inputValue();
    // (the handle sits on the grid point nearest the click: a pixel or two off at a small window;
    // a press that misses it drags nothing and adds no point, so try round it)
    let held = false;
    for (const [dx, dy] of [[0, 0], [2, 0], [-2, 0], [0, 2], [0, -2], [3, 3], [-3, -3], [3, -3], [-3, 3]]) {
      await page.mouse.move(at.x + dx, at.y + dy);
      await page.mouse.down();
      await page.mouse.move(at.x + dx, at.y + dy + 40, { steps: 5 });
      await page.waitForTimeout(150);
      if ((await y(2).inputValue()) !== y0) {
        at.x += dx;
        at.y += dy;
        held = true;
        break;
      }
      await page.mouse.up();
    }
    expect(held, "a press on the second point's handle drags it").toBe(true);
    const y1 = await y(2).inputValue();
    await page.evaluate(
      ([how, px, py]) => {
        const pid = (window as unknown as { __pid: number }).__pid;
        if (how === "blur") window.dispatchEvent(new Event("blur"));
        else (document.elementFromPoint(px as number, py as number) ?? window).dispatchEvent(new PointerEvent("pointercancel", { pointerId: pid, bubbles: true }));
      },
      [how, at.x, at.y + 40] as const,
    );
    // the button still down: moving no longer drags the point
    await page.mouse.move(at.x, at.y + 120, { steps: 5 });
    await page.waitForTimeout(300);
    await expect(y(2), how).toHaveValue(y1);
    await page.mouse.up();
    await y(2).fill(y0);
    await y(2).press("Tab");
    await expect(y(2)).toHaveValue(y0);
  }
  await shot(page, "11-ramp-lost-drag");
  expect(errors).toEqual([]);
});

test("a ramp being edited is let go when another map opens; Apply never touches the new map (S-021)", async ({ page }) => {
  const errors = await openFloor(page);
  await page.locator('.editor-tool[data-cmd="tool.ramp"]').click();
  await pathZ(page).fill("768");
  await clickTop(page, [0.3, 0.6]);
  await clickTop(page, [0.7, 0.6]);
  await page.getByRole("button", { name: "Make ramp" }).click();
  await expect(page.locator('.editor-tool[data-cmd="tool.select"]')).toHaveAttribute("aria-pressed", "true");
  await page.getByTestId("ramp-selected").getByRole("button", { name: "Edit ramp" }).click();
  const panel = page.getByTestId("ramp-panel");
  await expect(panel).toContainText("Editing surf ramp");
  const hidden = () => page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { hidden: { brushes: Set<number> } } } }).__lsEditor.getState().hidden.brushes.size);
  expect(await hidden()).toBeGreaterThan(0);
  const docA = await page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { doc: { docId: number } } } }).__lsEditor.getState().doc.docId);

  // another map (as File > New or an agent opens one), with a ramp of its own: the same group number
  await api(page, "/api/tools/editor/new", {});
  const d0 = await api(page, "/api/tools/editor/doc");
  await api(page, "/api/tools/editor/cmd", { op: "delete", brushes: d0.brushes.map((b: { id: number }) => b.id), entities: d0.entities.map((e: { id: number }) => e.id) });
  await api(page, "/api/tools/editor/cmd", { op: "add_box", min: [-1536, -1536, -16], max: [1536, 1536, 0], texture: "CRATE01" });
  const spec = { points: [{ at: [-512, 0, 512], bank: 0, radius: 0 }, { at: [512, 0, 512], bank: 0, radius: 0 }], curve: "spline", angle: 55, width: 512, height: 384, lip: 0, sides: "both", segments: 4, grid: 1, clip: false, clip_lift: 1, cap: "none", cap_length: 0, textures: { surf: "CRATE01", lip: "CRATE01", under: "CRATE01", ends: "CRATE01" } };
  const made = await api(page, "/api/tools/editor/ramp", { op: "add", spec });
  expect(made.error ?? null).toBeNull();
  await expect.poll(() => page.evaluate(() => (window as unknown as { __lsEditor: { getState: () => { doc: { docId: number } | null } } }).__lsEditor.getState().doc?.docId ?? null), { timeout: 20000 }).not.toBe(docA);
  // the edit is gone: no Apply, no "Editing", nothing of the last map's hidden here
  await expect(panel).not.toContainText("Editing surf ramp", { timeout: 10000 });
  await expect(panel).toContainText("No points yet");
  await expect(page.getByRole("button", { name: "Apply changes" })).toHaveCount(0);
  expect(await hidden()).toBe(0);
  await page.keyboard.press("Enter");
  await page.waitForTimeout(500);
  const ramps = (await api(page, "/api/tools/editor/ramps")).ramps as { spec: { width: number; points: unknown[] } }[];
  expect(ramps).toHaveLength(1);
  expect(ramps[0].spec.width).toBe(512);
  expect(ramps[0].spec.points).toHaveLength(2);
  expect((await api(page, "/api/tools/editor/state")).undo).toBe("Add surf ramp");
  await shot(page, "12-ramp-other-map");
  expect(errors).toEqual([]);
});

// ---- third review, batch 5 (REVIEW-2.0-r3.md T-017) ----------------------------------------

test("taking away the last point puts Path Z back at the new last point; a middle one or a typed height stays (T-017)", async ({ page }) => {
  const errors = await openFloor(page);
  await page.locator('.editor-tool[data-cmd="tool.ramp"]').click();
  const rows = page.getByTestId("ramp-panel").locator(".ramp-points tbody tr");
  const noFocus = () => page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  // A in the air at 512, B on top of a crate at 1200
  await pathZ(page).fill("512");
  await pathZ(page).press("Tab");
  await clickTop(page, [0.22, 0.55]);
  await pathZ(page).fill("1200");
  await pathZ(page).press("Tab");
  await clickTop(page, [0.45, 0.55]);
  await expect(pointZ(page, 2)).toHaveValue("1200");
  // B was wrong: Backspace takes it away, and the next point carries on from A
  await noFocus();
  await page.keyboard.press("Backspace");
  await expect(rows).toHaveCount(1);
  await expect(pathZ(page)).toHaveValue("512");
  await clickTop(page, [0.5, 0.55]);
  await expect(pointZ(page, 2)).toHaveValue("512");
  // the table's remove button on the last row: the same
  await pathZ(page).fill("900");
  await pathZ(page).press("Tab");
  await clickTop(page, [0.7, 0.4]);
  await expect(pointZ(page, 3)).toHaveValue("900");
  await rows.nth(2).getByRole("button", { name: "Remove this point" }).click();
  await expect(rows).toHaveCount(2);
  await expect(pathZ(page)).toHaveValue("512");
  await shot(page, "13-ramp-remove-last");
  // a middle point (the first here): a height typed for the next point stays
  await pathZ(page).fill("700");
  await pathZ(page).press("Tab");
  await rows.nth(0).getByRole("button", { name: "Remove this point" }).click();
  await expect(rows).toHaveCount(1);
  await expect(pathZ(page)).toHaveValue("700");
  // the only point: nothing to go back to, so it stays as well
  await noFocus();
  await page.keyboard.press("Backspace");
  await expect(rows).toHaveCount(0);
  await expect(pathZ(page)).toHaveValue("700");
  expect(errors).toEqual([]);
});
