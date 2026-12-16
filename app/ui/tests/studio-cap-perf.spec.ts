// 2.0: Game Mode Studio at and below its size cap, 1000 and 2000 nodes on one
// Event Graph (graph.rs MAX_NODES / schema.ts MAX_NODES). The final check's 400-node graph
// (scripts/finalcheck/graphs/big.graph.json) is copied side by side until it has that many nodes.
// Open, drag a node at zoom 1 and zoomed out, undo; frame times printed as CAP-PERF {...}.
// The graph's own routes (open, save, the quick check) are answered here, so this measures the
// page, and runs with or without the Rust dev server. Run in WebKit (the Mac app's engine) and in
// Chromium (the Windows app's WebView2):
//   LS_WEBKIT_ALL=1 npx playwright test studio-cap-perf --project webkit
//   npx playwright test studio-cap-perf --project large
// (Chromium in Playwright draws in software, so its frame times are no measure of the app's.)
// CAP_PERF_ASSERT=1 also checks the targets: opens in under 8 s, dragging at zoom 1 under 34 ms a
// frame (p50), undo painted in under 500 ms, no page errors.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const BIG = fileURLToPath(new URL("../../../scripts/finalcheck/graphs/big.graph.json", import.meta.url));
type G = { mode: { id: string }; nodes: { id: string; pos: { x: number; y: number } }[]; edges: { id?: string; from: { node: string }; to: { node: string } }[]; comments?: unknown[] };

/** The 400-node graph copied side by side until it has `n` nodes (wires kept within each copy). */
function scaled(n: number, id: string): G {
  const g = JSON.parse(readFileSync(BIG, "utf8")) as G;
  const xs = g.nodes.map((x) => x.pos.x);
  const ys = g.nodes.map((x) => x.pos.y);
  const w = Math.max(...xs) - Math.min(...xs) + 600;
  const h = Math.max(...ys) - Math.min(...ys) + 600;
  const nodes: G["nodes"] = [];
  const edges: G["edges"] = [];
  for (let c = 0; nodes.length < n; c++) {
    const take = g.nodes.slice(0, n - nodes.length);
    const ids = new Set(take.map((x) => x.id));
    const dx = (c % 3) * w;
    const dy = Math.floor(c / 3) * h;
    const p = (s: string) => (c ? `c${c}_${s}` : s);
    nodes.push(...take.map((x) => ({ ...x, id: p(x.id), pos: { x: x.pos.x + dx, y: x.pos.y + dy } })));
    edges.push(...g.edges.filter((e) => ids.has(e.from.node) && ids.has(e.to.node)).map((e) => ({ ...e, ...(e.id ? { id: p(e.id) } : {}), from: { ...e.from, node: p(e.from.node) }, to: { ...e.to, node: p(e.to.node) } })));
  }
  return { ...g, mode: { ...g.mode, id }, nodes, edges, comments: [] };
}

async function frames(page: Page, work: () => Promise<void>, steps = 40) {
  await page.evaluate(() => {
    const w = window as unknown as { __lsCpF: number[]; __lsCpOn: boolean };
    w.__lsCpF = [];
    w.__lsCpOn = true;
    let last = performance.now();
    const tick = (t: number) => {
      w.__lsCpF.push(t - last);
      last = t;
      if (w.__lsCpOn) requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });
  const t0 = Date.now();
  await work();
  await painted(page);
  const ms = Date.now() - t0;
  const f = await page.evaluate(() => {
    const w = window as unknown as { __lsCpF: number[]; __lsCpOn: boolean };
    w.__lsCpOn = false;
    return w.__lsCpF.slice(2);
  });
  const s = [...f].sort((a, b) => a - b);
  const q = (p: number) => Math.round(s[Math.min(s.length - 1, Math.floor(s.length * p))] ?? 0);
  return { n: s.length, p50: q(0.5), p95: q(0.95), perStep: Math.round(ms / steps) };
}
async function drag(page: Page, from: { x: number; y: number }, by: { x: number; y: number }, steps = 40) {
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  // (a frame after each step, as a hand's moves come: every step is drawn and measured)
  for (let i = 1; i <= steps; i++) {
    await page.mouse.move(from.x + (by.x * i) / steps, from.y + (by.y * i) / steps);
    await page.evaluate(() => new Promise((r) => requestAnimationFrame(r)));
  }
  await page.mouse.up();
}
/** `v` kept 80 px inside [start, start + size] (React Flow pans the view within 40 px of its edge). */
const inside = (v: number, start: number, size: number) => Math.min(Math.max(v, start + 80), start + size - 80);
const painted = (page: Page) => page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));

// (400: the old cap, a baseline measured under the same conditions)
for (const n of [400, 1000, 2000]) {
  test(`${n}-node Event Graph: open, drag, undo`, async ({ page }) => {
    test.setTimeout(600_000);
    const id = `pw_cap${n}`;
    const g = scaled(n, id);
    expect(g.nodes.length).toBe(n);
    const errors: string[] = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.addInitScript(() => localStorage.setItem("ls.studio.panels", JSON.stringify({ left: true, right: true, minimap: false })));
    await page.route(`**/api/tools/studio/graph/${id}`, (r) => (r.request().method() === "POST" ? r.fulfill({ json: { ok: true } }) : r.fulfill({ json: { graph: g } })));
    await page.route("**/api/tools/studio/graphs", (r) => r.fulfill({ json: { graphs: [{ id, name: id, nodes: n, modified: 1, installed: false }] } }));
    await page.route("**/api/tools/studio/validate", (r) => r.fulfill({ json: { problems: [] } }));
    await page.route("**/api/tools/drafts/**", (r) => r.fulfill({ json: { found: false, ok: true } }));
    await page.setViewportSize({ width: 1440, height: 900 });
    const t0 = Date.now();
    await page.goto(`/tools-dev.html?open=studio:${id}`);
    await expect(page.getByRole("tablist", { name: "Graphs" })).toBeVisible({ timeout: 120_000 });
    await page.locator(".react-flow__node-logic").first().waitFor({ timeout: 120_000 });
    await painted(page);
    const openMs = Date.now() - t0;
    const pane = page.locator(".react-flow__pane");
    const box = (await pane.boundingBox())!;
    const mid = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    const out: Record<string, unknown> = { nodes: g.nodes.length, edges: g.edges.length, openMs };
    const undoMs: number[] = [];
    for (const [zoom, label] of [[1, "zoom 1"], [0.25, "zoomed out"]] as const) {
      await pane.click({ position: { x: 5, y: 5 } });
      await page.evaluate((z) => (window as unknown as { __studioZoom: (z: number) => void }).__studioZoom(z), zoom);
      await page.waitForTimeout(500);
      out[`pan, ${label}`] = await frames(page, () => drag(page, { x: box.x + 8, y: box.y + box.height - 8 }, { x: 240, y: -140 }));
      const nodeId = await page.evaluate(({ x, y, pane }) => {
        let id = "", d = 1e9;
        for (const el of document.querySelectorAll<HTMLElement>(".react-flow__node-logic")) {
          const r = el.getBoundingClientRect();
          if (r.y < pane.y + 4 || r.y > pane.y + pane.height - 40 || r.x < pane.x + 4 || r.x + 40 > pane.x + pane.width || r.width < 4) continue;
          const dd = Math.hypot(r.x + r.width / 2 - x, r.y + 10 - y);
          if (dd < d) ((d = dd), (id = el.dataset.id ?? ""));
        }
        return id;
      }, { ...mid, pane: box });
      expect(nodeId, `a node in view (${label})`).not.toBe("");
      const tb = (await page.locator(`.react-flow__node[data-id="${nodeId}"] .st-node-title`).first().boundingBox())!;
      const head = { x: tb.x + Math.min(tb.width / 2, 30), y: tb.y + tb.height / 2 };
      const where = () => page.locator(`.react-flow__node[data-id="${nodeId}"]`).evaluateAll((els) => (els[0] as HTMLElement | undefined)?.style.transform ?? "out of view");
      const before = await where();
      // (up and left, ending well inside the canvas: a drag into its edge pans the view under it, for
      // as many frames as the mouse stays there, and the node's old place could then be out of view)
      const by = { x: inside(head.x - 160, box.x, box.width) - head.x, y: inside(head.y - 90, box.y, box.height) - head.y };
      out[`drag node, ${label}`] = await frames(page, () => drag(page, head, by));
      const after = await where();
      expect(after, `the node moved (${label})`).not.toBe(before);
      expect(after, `the node is still in view (${label})`).not.toBe("out of view");
      await expect(page.getByRole("button", { name: "Undo", exact: true }).first(), `the drag is an undo step (${label})`).toBeEnabled();
      const u0 = Date.now();
      await page.keyboard.press("ControlOrMeta+z");
      // (checked every frame: expect.poll's waits would be most of what's measured)
      await page.waitForFunction(({ id, before }) => (document.querySelector<HTMLElement>(`.react-flow__node[data-id="${id}"]`)?.style.transform ?? "out of view") === before, { id: nodeId, before }, { polling: "raf", timeout: 30_000 });
      await painted(page);
      undoMs.push(Date.now() - u0);
    }
    out.undoMs = undoMs;
    out.pageErrors = errors;
    console.log("CAP-PERF " + JSON.stringify(out));
    if (process.env.CAP_PERF_ASSERT) {
      expect(openMs).toBeLessThan(8000);
      expect((out["drag node, zoom 1"] as { p50: number }).p50).toBeLessThan(34);
      expect(Math.max(...undoMs)).toBeLessThan(500);
      expect(errors).toEqual([]);
    }
  });
}
