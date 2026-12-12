// The custom weapon nodes, Open Class Menu and Bot Say on Game Mode Studio's canvas: each is drawn,
// the palette finds it, and a weapon setting picks from this game's custom weapons. Routes faked,
// so it runs with Vite alone.
import { expect, test, type Route } from "@playwright/test";

const json = (r: Route, body: unknown) => r.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });

test("custom weapon nodes, Open Class Menu and Bot Say", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.addInitScript(() => localStorage.setItem("ls.studio.panels", JSON.stringify({ left: true, right: true, minimap: false })));
  // (the canvas opens on a readable part of the graph and draws only the nodes in view: the eight
  // here span 640 units, so the ones below the start view were never in the page. Every node drawn,
  // as studio-perf.spec.ts's STUDIO_ALL does: this spec checks the nodes, not the start view)
  await page.addInitScript(() => ((window as unknown as { __studioAll: boolean }).__studioAll = true));
  const at = (id: string, type: string, x: number, y: number, params = {}) => ({ id, type, pos: { x, y }, params });
  const graph = {
    schema: "loner-strike/graph", version: 4, mode: { id: "guns", uid: "8b0f5c1e-1d2a-4b3c-9d4e-5f6a7b8c9d1f", name: "Guns", description: "" },
    variables: [], comments: [],
    nodes: [
      at("n1", "wpn.on_bought", 0, 0, { name: "" }),
      at("n2", "wpn.take", 320, 0, { weapon: "plasma" }),
      at("n3", "wpn.menu", 0, 640),
      at("n4", "cls.menu", 320, 640),
      at("n5", "bot.say", 0, 420, { text: "nice gun", chat: "all" }),
      at("n6", "wpn.held", 320, 420),
      at("n7", "wpn.is_holding", 0, 220, { weapon: "" }),
      at("n8", "wpn.has", 320, 220, { weapon: "lsw:gone" }),
    ],
    edges: [
      { id: "e1", from: { node: "n1", pin: "then" }, to: { node: "n2", pin: "exec" } },
      { id: "e2", from: { node: "n1", pin: "player" }, to: { node: "n2", pin: "player" } },
    ],
  };
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/weapons/names", (r) => json(r, { weapons: [{ name: "plasma", display: "Plasma rifle" }, { name: "medkit", display: "Medkit", item: true }] }));
  await page.route("**/api/tools/studio/graphs", (r) => json(r, { graphs: [{ id: "guns", name: "Guns", modified: 1, installed: false }] }));
  await page.route("**/api/tools/studio/graph/guns", (r) => json(r, r.request().method() === "POST" ? { ok: true } : { graph }));
  await page.route("**/api/tools/studio/validate", (r) => json(r, { problems: [] }));
  await page.route("**/api/tools/requirements/**", (r) => json(r, { id: "guns", defaultMap: null, maps: [], content: [], known: { components: null, creatures: [], brain: false }, warnings: [], missing: [], installedMaps: [] }));
  await page.goto("/tools-dev.html?open=studio:guns");
  const node = (id: string) => page.locator(`.react-flow__node[data-id="${id}"]`);
  const titles = ["On Custom Weapon Bought", "Take Custom Weapon", "Open Weapons Menu", "Open Class Menu", "Bot Say", "Get Held Custom Weapon", "Is Holding Custom Weapon", "Has Custom Weapon"];
  for (const [i, t] of titles.entries()) await expect(node(`n${i + 1}`)).toContainText(t, { timeout: 20_000 });

  // the weapon pickers (a plain name shows as its weapon; one this game doesn't have stays)
  const picker = page.getByRole("combobox", { name: "Weapon", exact: true });
  await node("n2").click();
  await expect(picker.locator("option")).toHaveText(["Pick a weapon or item…", "Plasma rifle", "Medkit (item)"]);
  await expect(picker).toHaveValue("lsw:plasma");
  await picker.selectOption("lsw:medkit");
  await expect(picker).toHaveValue("lsw:medkit");
  await page.screenshot({ path: info.outputPath("weapon-nodes.png") });
  await node("n7").click();
  await expect(picker.locator("option").first()).toHaveText("Any custom weapon");
  await node("n8").click();
  await expect(picker.locator("option").last()).toHaveText("gone (not in this game)");
  expect(errors).toEqual([]);
});
