// 2.0: editing speed in Game Mode Studio at its size cap (graph.rs MAX_NODES / schema.ts MAX_NODES =
// 2000 nodes), next to 952 (the biggest graph measured before) and 400 (the old cap). The everyday
// edits a person makes on a big mode, timed from the input to the frame that shows it:
//   select a node (its details show), type into a text field (per key), add a node from the
//   palette (open, search, place), connect a wire, select everything, move everything, delete a
//   box of nodes and paste them back, undo, and the save (the graph's JSON made and sent).
// The graph's own routes are answered here (studio-cap-perf.spec.ts's way), so this measures the
// page. Printed as CAP-EDIT {...}. Run in WebKit (the Mac app's engine), Vite dev or a production
// build (LS_VITE_PORT at a `vite preview` of a build that has tools-dev.html):
//   LS_WEBKIT_ALL=1 npx playwright test studio-cap-edit --project webkit
// CAP_EDIT_ASSERT=1 also checks the targets at every size: a key shows in under 50 ms (p95 of the
// keys), selecting and placing a node under 300 ms, select all and delete under 500 ms, moving
// everything p50 under 34 ms a frame, paste and undo under 500 ms, no page errors.
import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const BIG = fileURLToPath(new URL("../../../scripts/finalcheck/graphs/big.graph.json", import.meta.url));
type N = { id: string; type: string; pos: { x: number; y: number }; params?: Record<string, unknown> };
type G = { mode: { id: string }; nodes: N[]; edges: { id?: string; from: { node: string }; to: { node: string } }[]; comments?: unknown[] };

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

const painted = (page: Page) => page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
/** Frame times while `work` runs (p50 / p95 / worst, ms). */
async function frames(page: Page, work: () => Promise<void>) {
  await page.evaluate(() => {
    const w = window as unknown as { __lsCeF: number[]; __lsCeOn: boolean };
    w.__lsCeF = [];
    w.__lsCeOn = true;
    let last = performance.now();
    const tick = (t: number) => {
      w.__lsCeF.push(t - last);
      last = t;
      if (w.__lsCeOn) requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });
  const t0 = Date.now();
  await work();
  await painted(page);
  const ms = Date.now() - t0;
  const f = await page.evaluate(() => {
    const w = window as unknown as { __lsCeF: number[]; __lsCeOn: boolean };
    w.__lsCeOn = false;
    return w.__lsCeF.slice(2);
  });
  const s = [...f].sort((a, b) => a - b);
  const q = (p: number) => Math.round(s[Math.min(s.length - 1, Math.floor(s.length * p))] ?? 0);
  return { ms, frames: s.length, p50: q(0.5), p95: q(0.95), worst: Math.round(s[s.length - 1] ?? 0) };
}
async function drag(page: Page, from: { x: number; y: number }, by: { x: number; y: number }, steps = 30) {
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  for (let i = 1; i <= steps; i++) {
    await page.mouse.move(from.x + (by.x * i) / steps, from.y + (by.y * i) / steps);
    await page.evaluate(() => new Promise((r) => requestAnimationFrame(r)));
  }
  await page.mouse.up();
}
/** ms from now until `done` is true, checked every frame, then painted. */
async function until(page: Page, start: number, done: () => Promise<unknown>) {
  await done();
  await painted(page);
  return Date.now() - start;
}

for (const n of [400, 952, 2000]) {
  test(`${n}-node Event Graph: everyday edits`, async ({ page }) => {
    test.setTimeout(900_000);
    const id = `pw_edit${n}`;
    // (one short of n: the node placed from the palette makes n, so the save at the end is at the cap)
    const g = scaled(n - 1, id);
    expect(g.nodes.length).toBe(n - 1);
    const errors: string[] = [];
    page.on("pageerror", (e) => errors.push(e.message));
    const saves: { at: number; nodes: number; bytes: number }[] = [];
    await page.addInitScript(() => localStorage.setItem("ls.studio.panels", JSON.stringify({ left: true, right: true, minimap: false })));
    await page.route(`**/api/tools/studio/graph/${id}`, (r) => {
      if (r.request().method() === "POST") {
        const body = r.request().postData() ?? "";
        let nodes = -1;
        try {
          nodes = (JSON.parse(body).graph?.nodes ?? []).length;
        } catch {}
        saves.push({ at: Date.now(), nodes, bytes: body.length });
        return r.fulfill({ json: { ok: true } });
      }
      return r.fulfill({ json: { graph: g } });
    });
    await page.route("**/api/tools/studio/graphs", (r) => r.fulfill({ json: { graphs: [{ id, name: id, nodes: n - 1, modified: 1, installed: false }] } }));
    await page.route("**/api/tools/studio/validate", (r) => r.fulfill({ json: { problems: [] } }));
    await page.route("**/api/tools/drafts/**", (r) => r.fulfill({ json: { found: false, ok: true } }));
    await page.setViewportSize({ width: 1440, height: 900 });
    const out: Record<string, unknown> = { nodes: g.nodes.length, edges: g.edges.length };

    let t0 = Date.now();
    await page.goto(`/tools-dev.html?open=studio:${id}`);
    await expect(page.getByRole("tablist", { name: "Graphs" })).toBeVisible({ timeout: 120_000 });
    await page.locator(".react-flow__node-logic").first().waitFor({ timeout: 120_000 });
    await painted(page);
    out.openMs = Date.now() - t0;
    const pane = page.locator(".react-flow__pane");
    const box = (await pane.boundingBox())!;
    // (zoomed to 0.6, a working zoom on a big graph: more of it in view; studio-cap-perf.spec.ts measures zoom 1)
    await page.evaluate(() => (window as unknown as { __studioZoom: (z: number) => void }).__studioZoom(0.6));
    await page.waitForTimeout(800);

    // a Print node in view, by its title
    const inView = (type: string) =>
      page.evaluate(({ pane, type }) => {
        for (const el of document.querySelectorAll<HTMLElement>(".react-flow__node-logic")) {
          const r = el.getBoundingClientRect();
          if (r.y < pane.y + 30 || r.y > pane.y + pane.height - 80 || r.x < pane.x + 30 || r.x + 120 > pane.x + pane.width || r.width < 4) continue;
          if (type && !el.textContent?.toLowerCase().includes(type)) continue;
          return el.dataset.id ?? "";
        }
        return "";
      }, { pane: box, type });
    let printId = await inView("print string");
    // (panned toward the graph's middle until one is in view)
    for (let k = 0; !printId && k < 8; k++) {
      await drag(page, { x: box.x + box.width - 20, y: box.y + box.height - 20 }, { x: -box.width / 2, y: -box.height / 3 }, 8);
      await page.waitForTimeout(400);
      printId = await inView("print string");
    }
    expect(printId, "a Print node in view").not.toBe("");
    const title = page.locator(`.react-flow__node[data-id="${printId}"] .st-node-title`).first();
    const details = page.locator("aside.st-side input.st-field").first();

    // 1. select it: its details show
    t0 = Date.now();
    await title.click();
    out.selectMs = await until(page, t0, () => details.waitFor({ timeout: 30_000 }));

    // 2. type into its text: each key until the field shows it
    await details.click();
    await page.keyboard.press("ControlOrMeta+a");
    const words = "round over, next map";
    const keys: number[] = [];
    // LS_CAP_PROFILE=<file>: a CPU profile of the typing (Chromium only), for finding what a key costs
    const prof = process.env.LS_CAP_PROFILE && n >= 2000 ? await page.context().newCDPSession(page).catch(() => null) : null;
    if (prof) {
      await prof.send("Profiler.enable");
      await prof.send("Profiler.setSamplingInterval", { interval: 200 });
      await prof.send("Profiler.start");
    }
    const typing = await frames(page, async () => {
      for (const ch of words) {
        const k0 = Date.now();
        await page.keyboard.type(ch);
        await page.evaluate(() => new Promise((r) => requestAnimationFrame(r)));
        keys.push(Date.now() - k0);
      }
    });
    if (prof) {
      const { profile } = await prof.send("Profiler.stop");
      (await import("node:fs")).writeFileSync(process.env.LS_CAP_PROFILE!, JSON.stringify(profile));
    }
    await expect(details).toHaveValue(words);
    const ks = [...keys].sort((a, b) => a - b);
    out.typeKey = { p50: ks[Math.floor(ks.length / 2)], p95: ks[Math.min(ks.length - 1, Math.floor(ks.length * 0.95))], worst: ks[ks.length - 1], frameP95: typing.p95 };

    // 3. add a node from the palette: right-click empty canvas, search, Enter
    await pane.click({ position: { x: 5, y: 5 } });
    const spot = await page.evaluate((b) => {
      const free = (x: number, y: number) => [[0, 0], [-80, -40], [80, -40], [-80, 40], [80, 40], [0, -40], [0, 40]].every(([dx, dy]) => document.elementFromPoint(b.x + x + dx, b.y + y + dy)?.classList.contains("react-flow__pane"));
      for (let y = 60; y < b.height - 60; y += 40) for (let x = b.width - 140; x > 100; x -= 50) if (free(x, y)) return { x, y };
      return null;
    }, box);
    expect(spot, "empty canvas for a new node").not.toBeNull();
    const pal = page.getByRole("dialog", { name: "Add a node" });
    const before = await page.locator(".react-flow__node").count();
    t0 = Date.now();
    await pane.click({ button: "right", position: spot! });
    out.paletteOpenMs = await until(page, t0, () => pal.getByRole("textbox").waitFor());
    t0 = Date.now();
    await pal.getByRole("textbox").fill("print");
    out.paletteSearchMs = await until(page, t0, () => expect(pal.locator(".st-palette-item").first()).toContainText(/print/i));
    t0 = Date.now();
    await page.keyboard.press("Enter");
    out.placeMs = await until(page, t0, () => expect(page.locator(".react-flow__node")).toHaveCount(before + 1, { timeout: 30_000 }));

    // 4. connect a wire: an exec output to an empty exec input, both in view
    const pair = await page.evaluate(() => {
      // (on the canvas, not under the side panels around it: a drop on the My mode list is no wire)
      const pane = document.querySelector(".react-flow__pane")!.getBoundingClientRect();
      const vis = (el: Element) => {
        const r = el.getBoundingClientRect();
        return r.width > 0 && r.y > pane.y + 50 && r.y < pane.bottom - 50 && r.x > pane.x + 50 && r.x < pane.right - 50 ? r : null;
      };
      const src = [...document.querySelectorAll(".react-flow__handle.source")].map((e) => [e, vis(e)] as const).find(([, r]) => r);
      if (!src) return null;
      const from = src[0].closest<HTMLElement>(".react-flow__node")?.dataset.id;
      const tgt = [...document.querySelectorAll(".react-flow__handle.target")].map((e) => [e, vis(e)] as const).find(([e, r]) => r && e.closest<HTMLElement>(".react-flow__node")?.dataset.id !== from && !e.classList.contains("connected"));
      if (!tgt) return null;
      const c = (r: DOMRect) => ({ x: r.x + r.width / 2, y: r.y + r.height / 2 });
      return { a: c(src[1]!), b: c(tgt[1]!) };
    });
    if (pair) {
      const e0 = await page.locator(".react-flow__edge").count();
      out.connect = await frames(page, () => drag(page, pair.a, { x: pair.b.x - pair.a.x, y: pair.b.y - pair.a.y }, 20));
      out.connected = (await page.locator(".react-flow__edge").count()) > e0;
      if (!out.connected) await page.keyboard.press("Escape");
    }

    // 5. select everything, then move everything by dragging one node
    await pane.click({ position: { x: 5, y: 5 } });
    t0 = Date.now();
    await page.keyboard.press("ControlOrMeta+a");
    out.selectAllMs = await until(page, t0, () => expect(page.locator(".react-flow__node.selected").first()).toBeAttached());
    const anyId = await inView("");
    const head = (await page.locator(`.react-flow__node[data-id="${anyId}"] .st-node-title`).first().boundingBox())!;
    // (ending well inside the canvas: a node in view can sit 30 px from its top, and a drag past an
    // edge pans the view under it for as long as the mouse stays there, the whole graph out of view)
    const from = { x: head.x + 20, y: head.y + head.height / 2 };
    const now = (await pane.boundingBox())!;
    const to = { x: Math.min(Math.max(from.x - 120, now.x + 80), now.x + now.width - 80), y: Math.min(Math.max(from.y - 60, now.y + 80), now.y + now.height - 80) };
    out.moveAll = await frames(page, () => drag(page, from, { x: to.x - from.x, y: to.y - from.y }));
    t0 = Date.now();
    await page.keyboard.press("ControlOrMeta+z");
    out.undoMoveAllMs = await until(page, t0, () => page.waitForTimeout(0));

    // 6. copy a node, delete it and paste it back (where the mouse is)
    await pane.click({ position: { x: 5, y: 5 } });
    await page.keyboard.press("Escape");
    const oneId = await inView("");
    await page.locator(`.react-flow__node[data-id="${oneId}"] .st-node-title`).first().click();
    const picked = await page.locator(".react-flow__node.selected").count();
    out.picked = picked;
    if (picked > 0) {
      t0 = Date.now();
      await page.keyboard.press("ControlOrMeta+c");
      out.copyMs = await until(page, t0, () => page.waitForTimeout(0));
      const c0 = await page.locator(".react-flow__node").count();
      t0 = Date.now();
      await page.keyboard.press("Delete");
      out.deleteMs = await until(page, t0, () => expect.poll(() => page.locator(".react-flow__node").count(), { timeout: 30_000, intervals: [16] }).toBeLessThan(c0));
      const d0 = await page.locator(".react-flow__node").count();
      out.deleted = c0 - d0;
      // (pasted where the mouse is: on the canvas)
      await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
      t0 = Date.now();
      await page.keyboard.press("ControlOrMeta+v");
      // (headless WebKit can leave the system clipboard's read waiting: then it's measured in Chromium)
      out.pasteMs = await until(page, t0, () => expect.poll(() => page.locator(".react-flow__node").count(), { timeout: 8_000, intervals: [16] }).toBeGreaterThan(d0)).catch(async () => `not measured: ${(await page.locator("[role=status], .toast").allTextContents()).join(" | ").slice(0, 200) || "nothing came"}`);
    }

    // 6b. everything: select all, cut, paste back (moving a whole mode's graph about)
    await pane.click({ position: { x: 5, y: 5 } });
    await page.keyboard.press("ControlOrMeta+a");
    await expect(page.locator(".react-flow__node.selected").first()).toBeAttached();
    t0 = Date.now();
    await page.keyboard.press("ControlOrMeta+x");
    out.cutAllMs = await until(page, t0, () => expect(page.locator(".react-flow__node")).toHaveCount(0, { timeout: 30_000 }));
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    t0 = Date.now();
    await page.keyboard.press("ControlOrMeta+v");
    out.pasteAllMs = await until(page, t0, () => expect.poll(() => page.locator(".react-flow__node").count(), { timeout: 30_000, intervals: [16] }).toBeGreaterThan(0)).catch(() => "nothing came in 30 s");

    // 7. save (Mod+S): the graph's JSON made and sent
    const s0 = saves.length;
    t0 = Date.now();
    await page.keyboard.press("ControlOrMeta+s");
    await expect.poll(() => saves.length, { timeout: 60_000, intervals: [16] }).toBeGreaterThan(s0);
    out.saveMs = saves[saves.length - 1].at - t0;
    out.savedNodes = saves[saves.length - 1].nodes;
    out.savedKB = Math.round(saves[saves.length - 1].bytes / 1024);
    out.pageErrors = errors;
    console.log("CAP-EDIT " + JSON.stringify(out));
    if (process.env.CAP_EDIT_ASSERT) {
      expect((out.typeKey as { p95: number }).p95).toBeLessThan(50);
      expect(out.selectMs as number).toBeLessThan(300);
      expect(out.placeMs as number).toBeLessThan(300);
      expect(out.selectAllMs as number).toBeLessThan(500);
      expect((out.moveAll as { p50: number }).p50).toBeLessThan(34);
      if (out.deleteMs !== undefined) expect(out.deleteMs as number).toBeLessThan(500);
      if (out.pasteMs !== undefined) expect(out.pasteMs as number).toBeLessThan(500);
      expect(out.undoMoveAllMs as number).toBeLessThan(500);
      expect(errors).toEqual([]);
    }
  });
}
