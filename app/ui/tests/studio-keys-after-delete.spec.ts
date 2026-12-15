// Game Mode Studio: the canvas keeps the keys after the node that had them goes. Deleting a
// selected node (Delete) took the page's focus with it, so Undo, Paste and Select all did nothing
// until the canvas was clicked again (found measuring editing at the 2000-node cap, 2.0).
// Routes answered here; runs on Vite alone (LS_API anywhere).
import { expect, test } from "@playwright/test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const BIG = fileURLToPath(new URL("../../../scripts/finalcheck/graphs/big.graph.json", import.meta.url));
const ID = "pw_keys_after_delete";

test("Delete, then Undo, Paste and Select all work without a click", async ({ page }) => {
  const g = JSON.parse(readFileSync(BIG, "utf8"));
  g.mode.id = ID;
  await page.addInitScript(() => localStorage.setItem("ls.studio.panels", JSON.stringify({ left: true, right: true, minimap: false })));
  await page.route(`**/api/tools/studio/graph/${ID}`, (r) => r.fulfill({ json: r.request().method() === "POST" ? { ok: true } : { graph: g } }));
  await page.route("**/api/tools/studio/graphs", (r) => r.fulfill({ json: { graphs: [{ id: ID, name: ID, nodes: g.nodes.length, modified: 1, installed: false }] } }));
  await page.route("**/api/tools/studio/validate", (r) => r.fulfill({ json: { problems: [] } }));
  await page.route("**/api/tools/drafts/**", (r) => r.fulfill({ json: { found: false, ok: true } }));
  await page.goto(`/tools-dev.html?open=studio:${ID}`);
  const nodes = page.locator(".react-flow__node");
  await page.locator(".react-flow__node-logic").first().waitFor({ timeout: 60_000 });
  await page.waitForTimeout(800);
  const n0 = await nodes.count();
  await page.locator(".react-flow__node-logic .st-node-title").first().click();
  await page.keyboard.press("ControlOrMeta+c");
  await page.keyboard.press("Delete");
  await expect(nodes).toHaveCount(n0 - 1);
  // the canvas has the keys again, not the page
  await expect.poll(() => page.evaluate(() => document.activeElement?.classList.contains("st-canvas") ?? false)).toBe(true);
  await page.keyboard.press("ControlOrMeta+z");
  await expect(nodes).toHaveCount(n0);
  const pane = (await page.locator(".react-flow__pane").boundingBox())!;
  await page.mouse.move(pane.x + pane.width / 2, pane.y + pane.height / 2);
  await page.keyboard.press("ControlOrMeta+v");
  await expect(nodes).toHaveCount(n0 + 1);
  await page.keyboard.press("ControlOrMeta+a");
  await expect(page.locator(".react-flow__node.selected")).toHaveCount(n0 + 1);
});
