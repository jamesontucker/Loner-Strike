// A weapon's logic graph on Game Mode Studio's canvas: the weapon events are nodes like any other
// (On Weapon Fire into an effect), and the graph keeps its weapon. Routes faked; Vite alone.
import { expect, test, type Route } from "@playwright/test";

const json = (r: Route, body: unknown) => r.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });

test("weapon events on the Studio canvas", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const graph = {
    schema: "loner-strike/graph", version: 4, mode: { id: "lsw_chain", uid: "8b0f5c1e-1d2a-4b3c-9d4e-5f6a7b8c9d0e", name: "Chain logic", description: "", weapon: "chain" },
    variables: [], comments: [],
    nodes: [
      { id: "n1", type: "wpn.on_hit", pos: { x: 80, y: 80 }, params: { name: "chain" } },
      { id: "n2", type: "fun.burst", pos: { x: 420, y: 80 }, params: {} },
      { id: "n3", type: "wpn.on_proj_land", pos: { x: 80, y: 320 }, params: {} },
    ],
    edges: [
      { id: "e1", from: { node: "n1", pin: "then" }, to: { node: "n2", pin: "exec" } },
      { id: "e2", from: { node: "n1", pin: "pos" }, to: { node: "n2", pin: "pos" } },
    ],
  };
  await page.route("**/api/tools/studio/graphs", (r) => json(r, { graphs: [{ id: "lsw_chain", name: "Chain logic", modified: 1, installed: false }] }));
  await page.route("**/api/tools/studio/graph/lsw_chain", (r) => json(r, { graph }));
  await page.route("**/api/tools/studio/validate", (r) => json(r, { problems: [] }));
  await page.goto("/tools-dev.html?open=studio:lsw_chain");
  await expect(page.getByText("On Weapon Hit").first()).toBeVisible({ timeout: 20_000 });
  await expect(page.getByText("On Projectile Land").first()).toBeVisible();
  // the details say it's a weapon's logic, without a mode's settings; no playtest
  // (the details panel is folded away at 1024)
  if (info.project.name === "large") {
    await expect(page.getByRole("heading", { name: "This weapon's logic" })).toBeVisible();
    await expect(page.getByText("Game settings")).toHaveCount(0);
  }
  await expect(page.getByTestId("studio-playtest")).toHaveCount(0);
  await expect(page.getByTestId("studio-weapon-logic")).toBeVisible();
  await page.screenshot({ path: info.outputPath("weapons-logic-canvas.png") });
  expect(errors).toEqual([]);
});
