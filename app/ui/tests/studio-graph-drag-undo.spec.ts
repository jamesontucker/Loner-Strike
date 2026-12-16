// Game Mode Studio's Event Graph: moving nodes is one undo step, in Chromium (the Windows app's
// WebView2) and WebKit (the Mac app) alike:
// - a node dragged, and two picked nodes dragged together, light Undo; Undo puts them back and Redo
//   moves them again;
// - a drag that runs into the canvas's edge pans the view under it; Undo still puts the node back;
// - a press lost mid-drag (Alt+Tab with the button held, a touch the system takes over) keeps where
//   the node got to as one undo step, and the mouse moves it, or the view, no further; a wire being
//   dragged then makes nothing and a box being drawn picks nothing (common/pointerHold.ts, the
//   second 2.0 review's lost-pointerup class: React Flow's own drags only end on a mouseup).
// The graph's routes are answered here (studio-cap-perf.spec.ts's way), so it runs with or without
// the Rust dev server:
//   npx playwright test studio-graph-drag-undo --project large
//   LS_WEBKIT_ALL=1 npx playwright test studio-graph-drag-undo --project webkit
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const BIG = fileURLToPath(new URL("../../../scripts/finalcheck/graphs/big.graph.json", import.meta.url));

async function open(page: Page, id: string) {
  const g = JSON.parse(readFileSync(BIG, "utf8"));
  g.mode = { ...g.mode, id };
  await page.addInitScript(() => {
    localStorage.setItem("ls.studio.panels", JSON.stringify({ left: true, right: true, minimap: false }));
    // (every node drawn, in view or not: where a node is can be read after the view moved)
    (window as unknown as { __studioAll: boolean }).__studioAll = true;
    window.addEventListener("pointerdown", (e) => ((window as unknown as { __pid: number }).__pid = e.pointerId), true);
  });
  await page.route(`**/api/tools/studio/graph/${id}`, (r) => (r.request().method() === "POST" ? r.fulfill({ json: { ok: true } }) : r.fulfill({ json: { graph: g } })));
  await page.route("**/api/tools/studio/graphs", (r) => r.fulfill({ json: { graphs: [{ id, name: id, nodes: g.nodes.length, modified: 1, installed: false }] } }));
  await page.route("**/api/tools/studio/validate", (r) => r.fulfill({ json: { problems: [] } }));
  await page.route("**/api/tools/drafts/**", (r) => r.fulfill({ json: { found: false, ok: true } }));
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/tools-dev.html?open=studio:${id}`);
  await expect(page.getByRole("tablist", { name: "Graphs" })).toBeVisible({ timeout: 120_000 });
  await page.locator(".react-flow__node-logic").first().waitFor({ timeout: 120_000 });
  const pane = (await page.locator(".react-flow__pane").boundingBox())!;
  await zoomTo(page, pane, 1);
  return { g, pane };
}

/** The first node in the middle at zoom `z` (again, until the opening's own framing has had its go). */
async function zoomTo(page: Page, pane: { x: number; y: number; width: number; height: number }, z: number) {
  await expect
    .poll(
      async () => {
        await page.evaluate((z) => (window as unknown as { __studioZoom: (z: number) => void }).__studioZoom(z), z);
        await page.waitForTimeout(300);
        return page.evaluate(({ pane, z }) => {
          const m = /scale\(([\d.]+)\)/.exec(document.querySelector<HTMLElement>(".react-flow__viewport")?.style.transform ?? "");
          const n = document.querySelector<HTMLElement>(".react-flow__node-logic .st-node-title")?.getBoundingClientRect();
          return !!m && Math.abs(Number(m[1]) - z) < 0.01 && !!n && Math.abs(n.y - (pane.y + pane.height / 2)) < pane.height / 3;
        }, { pane, z });
      },
      { message: `the view at zoom ${z}`, timeout: 20_000 },
    )
    .toBe(true);
}

/** The node nearest the canvas's middle with its title in view: its id and where to grab it. */
async function middleNode(page: Page, pane: { x: number; y: number; width: number; height: number }, not: string[] = [], margin = 70) {
  const id = await page.evaluate(
    ({ pane, not, m }) => {
      const x = pane.x + pane.width / 2, y = pane.y + pane.height / 2;
      let id = "", d = 1e9;
      for (const el of document.querySelectorAll<HTMLElement>(".react-flow__node-logic")) {
        const t = el.querySelector(".st-node-title")?.getBoundingClientRect();
        if (!t || not.includes(el.dataset.id ?? "") || t.width < 20 || t.y < pane.y + m || t.bottom > pane.y + pane.height - m || t.x < pane.x + m || t.right > pane.x + pane.width - m) continue;
        const dd = Math.hypot(t.x + t.width / 2 - x, t.y + t.height / 2 - y);
        if (dd < d) ((d = dd), (id = el.dataset.id ?? ""));
      }
      return id;
    },
    { pane, not, m: margin },
  );
  expect(id, "a node in the middle").not.toBe("");
  const t = (await page.locator(`.react-flow__node[data-id="${id}"] .st-node-title`).first().boundingBox())!;
  return { id, at: { x: t.x + Math.min(t.width / 2, 30), y: t.y + t.height / 2 } };
}

/** Where a node is on the graph (React Flow's transform is in graph units, whatever the view). */
const where = (page: Page, id: string) => page.locator(`.react-flow__node[data-id="${id}"]`).evaluate((el) => (el as HTMLElement).style.transform);
const view = (page: Page) => page.locator(".react-flow__viewport").evaluate((el) => (el as HTMLElement).style.transform);
const undoBtn = (page: Page) => page.getByRole("button", { name: "Undo", exact: true }).first();
const redoBtn = (page: Page) => page.getByRole("button", { name: "Redo", exact: true }).first();
const frame = (page: Page) => page.evaluate(() => new Promise((r) => requestAnimationFrame(() => r(null))));

async function drag(page: Page, from: { x: number; y: number }, by: { x: number; y: number }, steps = 12) {
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  for (let i = 1; i <= steps; i++) {
    await page.mouse.move(from.x + (by.x * i) / steps, from.y + (by.y * i) / steps);
    await frame(page);
  }
}

/** The press is lost: the system cancels it or the window loses focus (Alt+Tab). */
async function lose(page: Page, how: "pointercancel" | "blur", at: { x: number; y: number }) {
  await page.evaluate(
    ([how, x, y]) => {
      const pid = (window as unknown as { __pid: number }).__pid;
      if (how === "blur") window.dispatchEvent(new Event("blur"));
      else (document.elementFromPoint(x as number, y as number) ?? window).dispatchEvent(new PointerEvent("pointercancel", { pointerId: pid, bubbles: true }));
    },
    [how, at.x, at.y] as const,
  );
}

test("a node drag is one undo step; two picked nodes move as one; Redo moves them again", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  const { pane } = await open(page, `pw_dragundo_a_${info.project.name}`);
  await expect(undoBtn(page)).toBeDisabled();
  const a = await middleNode(page, pane);
  const a0 = await where(page, a.id);
  await drag(page, a.at, { x: 90, y: 60 });
  await page.mouse.up();
  const a1 = await where(page, a.id);
  expect(a1, "the node moved").not.toBe(a0);
  await expect(undoBtn(page), "the drag is an undo step").toBeEnabled();
  await undoBtn(page).click();
  await expect.poll(() => where(page, a.id)).toBe(a0);
  await expect(undoBtn(page)).toBeDisabled();
  await redoBtn(page).click();
  await expect.poll(() => where(page, a.id)).toBe(a1);
  // (the keys work on the canvas: a click on empty space there first)
  await page.mouse.click(pane.x + 12, pane.y + pane.height - 12);
  await page.keyboard.press("ControlOrMeta+z");
  await expect.poll(() => where(page, a.id)).toBe(a0);

  // two picked (Shift-click the second), dragged together: one step for both (zoomed out,
  // for two nodes in view)
  await zoomTo(page, pane, 0.4);
  const c = await middleNode(page, pane);
  const d = await middleNode(page, pane, [c.id], 16);
  const c0 = await where(page, c.id);
  const d0 = await where(page, d.id);
  await page.mouse.click(c.at.x, c.at.y);
  await page.keyboard.down("Shift");
  await page.mouse.click(d.at.x, d.at.y);
  await page.keyboard.up("Shift");
  // (dragged by the one in the middle: the other may be near the edge)
  await drag(page, c.at, { x: -50, y: 35 });
  await page.mouse.up();
  expect(await where(page, c.id)).not.toBe(c0);
  expect(await where(page, d.id), "the other picked node came along").not.toBe(d0);
  await expect(undoBtn(page)).toBeEnabled();
  await undoBtn(page).click();
  await expect.poll(() => where(page, c.id)).toBe(c0);
  await expect.poll(() => where(page, d.id)).toBe(d0);
  await expect(undoBtn(page), "both came back in one step").toBeDisabled();
  expect(errors, errors.join("\n")).toEqual([]);
});

test("a drag into the canvas's edge pans the view; Undo still puts the node back", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  const { pane } = await open(page, `pw_dragundo_b_${info.project.name}`);
  const a = await middleNode(page, pane);
  const a0 = await where(page, a.id);
  const v0 = await view(page);
  // past the canvas's top edge, held there a moment
  await drag(page, a.at, { x: -60, y: pane.y - a.at.y - 30 });
  for (let i = 0; i < 20; i++) await frame(page);
  await page.mouse.up();
  expect(await view(page), "the view panned").not.toBe(v0);
  expect(await where(page, a.id)).not.toBe(a0);
  await expect(undoBtn(page)).toBeEnabled();
  await page.keyboard.press("ControlOrMeta+z");
  await expect.poll(() => where(page, a.id)).toBe(a0);
  await expect(undoBtn(page)).toBeDisabled();
  expect(errors, errors.join("\n")).toEqual([]);
});

test("a press lost mid-drag keeps where the node got to as one undo step and moves nothing more", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  const { pane } = await open(page, `pw_dragundo_c_${info.project.name}`);
  for (const how of ["blur", "pointercancel"] as const) {
    const a = await middleNode(page, pane);
    const a0 = await where(page, a.id);
    await drag(page, a.at, { x: 60, y: 40 });
    const end = { x: a.at.x + 60, y: a.at.y + 40 };
    await expect.poll(() => where(page, a.id)).not.toBe(a0);
    await lose(page, how, end);
    await frame(page);
    const got = await where(page, a.id);
    expect(got, how).not.toBe(a0);
    await expect(undoBtn(page), `${how}: what it got to is an undo step`).toBeEnabled();
    // the button still down here: the node goes no further, and the view stays put
    const v = await view(page);
    for (let i = 1; i <= 8; i++) {
      await page.mouse.move(end.x + i * 15, end.y + i * 10);
      await frame(page);
    }
    await page.mouse.up();
    await page.waitForTimeout(200);
    expect(await where(page, a.id), how).toBe(got);
    expect(await view(page), how).toBe(v);
    await undoBtn(page).click();
    await expect.poll(() => where(page, a.id), { message: how }).toBe(a0);
    await expect(undoBtn(page), `${how}: one step`).toBeDisabled();
  }

  // a view being panned (left button on empty canvas) stops panning
  {
    const v0 = await view(page);
    const from = { x: pane.x + 12, y: pane.y + pane.height - 12 };
    await drag(page, from, { x: 60, y: -40 }, 6);
    await expect.poll(() => view(page)).not.toBe(v0);
    await lose(page, "blur", { x: from.x + 60, y: from.y - 40 });
    const v = await view(page);
    for (let i = 1; i <= 6; i++) {
      await page.mouse.move(from.x + 60 + i * 15, from.y - 40 - i * 10);
      await frame(page);
    }
    await page.mouse.up();
    expect(await view(page), "the view stays where the lost pan left it").toBe(v);
    await expect(undoBtn(page)).toBeDisabled();
  }

  // a box being drawn (Shift+drag on empty canvas) over a node picks nothing, and stops following
  {
    await zoomTo(page, pane, 1);
    await page.mouse.click(pane.x + 12, pane.y + 12);
    await expect(page.locator(".react-flow__node.selected")).toHaveCount(0);
    const from = { x: pane.x + 12, y: pane.y + 12 };
    // (past the middle node: a box picks the nodes wholly inside it)
    const to = { x: pane.x + pane.width / 2 + 180, y: pane.y + pane.height / 2 + 120 };
    await page.keyboard.down("Shift");
    await drag(page, from, { x: to.x - from.x, y: to.y - from.y }, 8);
    await expect(page.locator(".react-flow__selection")).toHaveCount(1);
    await expect.poll(() => page.locator(".react-flow__node.selected").count(), { message: "the box picks while drawn" }).toBeGreaterThan(0);
    await lose(page, "blur", to);
    await expect(page.locator(".react-flow__selection")).toHaveCount(0);
    await page.mouse.move(to.x + 80, to.y + 40, { steps: 4 });
    await page.mouse.up();
    await page.keyboard.up("Shift");
    await expect(page.locator(".react-flow__node.selected"), "a lost box picks nothing").toHaveCount(0);
    await expect(page.locator(".react-flow__selection")).toHaveCount(0);
  }

  // a wire being dragged out of a pin makes nothing: no wire, no node menu
  {
    const a = await middleNode(page, pane);
    const pin = page.locator(`.react-flow__node[data-id="${a.id}"] .react-flow__handle.source`).first();
    const p = (await pin.boundingBox())!;
    const edges = await page.locator(".react-flow__edge").count();
    await drag(page, { x: p.x + p.width / 2, y: p.y + p.height / 2 }, { x: 140, y: 90 }, 8);
    await expect(page.locator(".react-flow__connectionline")).toHaveCount(1);
    await lose(page, "blur", { x: p.x + 140, y: p.y + 90 });
    await expect(page.locator(".react-flow__connectionline")).toHaveCount(0);
    await page.mouse.move(p.x + 200, p.y + 120, { steps: 4 });
    await page.mouse.up();
    await page.waitForTimeout(300);
    await expect(page.locator(".st-palette")).toHaveCount(0);
    expect(await page.locator(".react-flow__edge").count()).toBe(edges);
    await expect(undoBtn(page)).toBeDisabled();
  }
  // and a drag after it all works as before
  const a = await middleNode(page, pane);
  const a0 = await where(page, a.id);
  await drag(page, a.at, { x: 50, y: 30 });
  await page.mouse.up();
  expect(await where(page, a.id)).not.toBe(a0);
  await expect(undoBtn(page)).toBeEnabled();
  const dir = process.env.LS_SHOTS;
  await page.screenshot({ path: dir ? `${dir}/studio-drag-undo-${info.project.name}.png` : info.outputPath("after.png") });
  expect(errors, errors.join("\n")).toEqual([]);
});
