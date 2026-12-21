// Class Studio in Game Mode Studio: the mode panel's Classes list (add from this game's classes,
// how players get one, who may pick each, remove), and the class nodes on the canvas (On Class
// Chosen into Set Class, with the class picker). Routes faked (tools/classes.rs /names, the
// Studio's graph routes), so it runs with Vite alone. Screenshots at both window sizes.
import { expect, test, type Route } from "@playwright/test";

const json = (r: Route, body: unknown) => r.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });

const NAMES = [
  { name: "medic", display: "Medic", team: "any", side: "any", role: "any" },
  { name: "tank", display: "Tank", team: "ct", side: "any", role: "any" },
  { name: "gb42_ninja", display: "Ninja", team: "any", side: "any", role: "any" },
];

test("the mode's Classes list and the class nodes", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  // both side panels shown (a small window starts with Details folded)
  await page.addInitScript(() => localStorage.setItem("ls.studio.panels", JSON.stringify({ left: true, right: true, minimap: false })));
  // (between both panels at 1024 the graph opens on its first part, readable, and only nodes on
  // screen are drawn: draw them all, as the other Studio specs do, so Set Class is there to see)
  await page.addInitScript(() => ((window as unknown as { __studioAll: boolean }).__studioAll = true));
  const graph = {
    schema: "loner-strike/graph", version: 4, mode: { id: "medics", uid: "8b0f5c1e-1d2a-4b3c-9d4e-5f6a7b8c9d0f", name: "Medics", description: "" },
    variables: [], comments: [],
    classes: { pick: "menu", when: "spawn", change: "next", classes: [{ class: "medic", team: "any" }] },
    nodes: [
      { id: "n1", type: "cls.on_chosen", pos: { x: 80, y: 80 }, params: { name: "medic" } },
      { id: "n2", type: "cls.set", pos: { x: 420, y: 80 }, params: { class: "tank" } },
      { id: "n3", type: "cls.on_ability", pos: { x: 80, y: 320 }, params: {} },
      { id: "n4", type: "cls.reset_cooldown", pos: { x: 420, y: 320 }, params: { slot: "0" } },
    ],
    edges: [
      { id: "e1", from: { node: "n1", pin: "then" }, to: { node: "n2", pin: "exec" } },
      { id: "e2", from: { node: "n1", pin: "player" }, to: { node: "n2", pin: "player" } },
      { id: "e3", from: { node: "n3", pin: "then" }, to: { node: "n4", pin: "exec" } },
      { id: "e4", from: { node: "n3", pin: "player" }, to: { node: "n4", pin: "player" } },
    ],
  };
  let saved: { classes?: { pick: string; classes: { class: string; team: string }[] } } | null = null;
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/classes/names", (r) => json(r, { classes: NAMES }));
  await page.route("**/api/tools/studio/graphs", (r) => json(r, { graphs: [{ id: "medics", name: "Medics", modified: 1, installed: false }] }));
  await page.route("**/api/tools/studio/graph/medics", async (r) => {
    if (r.request().method() === "POST") {
      saved = (r.request().postDataJSON() as { graph: typeof saved }).graph;
      return json(r, { ok: true });
    }
    return json(r, { graph });
  });
  await page.route("**/api/tools/studio/validate", (r) => json(r, { problems: [] }));
  await page.route("**/api/tools/requirements/**", (r) => json(r, { id: "medics", defaultMap: null, maps: [], content: [], known: { components: null, creatures: [], brain: false }, warnings: [], missing: [], installedMaps: [] }));
  await page.goto("/tools-dev.html?open=studio:medics");
  await expect(page.getByText("On Class Chosen").first()).toBeVisible({ timeout: 20_000 });
  await expect(page.getByText("Set Class").first()).toBeVisible();
  await expect(page.getByText("On Ability Used").first()).toBeVisible();
  await expect(page.getByText("Reset Ability Cooldown").first()).toBeVisible();

  // the mode panel: Classes, with the one listed and how players get one
  const side = page.locator("aside").filter({ has: page.getByRole("heading", { name: "Classes", exact: true }) });
  await expect(side.getByRole("heading", { name: "Classes", exact: true })).toBeVisible();
  await side.getByRole("heading", { name: "Classes", exact: true }).scrollIntoViewIfNeeded();
  await expect(side.getByText("Each player picks from a menu")).toBeVisible();
  await expect(side.getByRole("combobox", { name: "Who may pick Medic" })).toHaveValue("any");
  // add Tank: it comes in on its own side (ct)
  await side.getByRole("combobox", { name: "Add a class…" }).selectOption("tank");
  await expect(side.getByRole("combobox", { name: "Who may pick Tank" })).toHaveValue("ct");
  // handed out by the mode: the team word changes
  await side.locator("label").filter({ hasText: "How players get one" }).locator("select").selectOption("forced");
  await expect(side.getByText("Nobody picks: the mode's Set Class nodes hand them out.")).toBeVisible();
  await expect(side.getByRole("combobox", { name: "Who gets Tank" })).toBeVisible();
  await side.getByRole("combobox", { name: "Who gets Tank" }).scrollIntoViewIfNeeded();
  await page.screenshot({ path: info.outputPath("studio-classes-panel.png") });
  const box = await side.boundingBox();
  expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(1);
  // (nothing in the list spills out of the panel)
  for (const sel of await side.locator(".st-class-how select, .st-vars-list select").all()) {
    const b = (await sel.boundingBox())!;
    expect(b.x + b.width).toBeLessThanOrEqual(box!.x + box!.width + 1);
  }

  // a class node's setting picks from this game's classes (On Class Chosen: any, or one)
  await page.locator('.react-flow__node[data-id="n1"]').click();
  const picker = page.getByRole("combobox", { name: "Class name", exact: true });
  await expect(picker).toHaveValue("medic");
  await expect(picker.locator("option")).toHaveText(["Any class", "Medic (medic)", "Tank (tank)", "Ninja (gb42_ninja)"]);
  await picker.selectOption("gb42_ninja");
  await page.screenshot({ path: info.outputPath("studio-classes-node.png") });

  // removing them all takes the list away (no classes: no key in the graph)
  await page.keyboard.press("Escape");
  const side2 = page.locator("aside").filter({ has: page.getByRole("heading", { name: "Classes", exact: true }) });
  for (let i = 0; i < 2; i++) await side2.locator(".st-vars-list .st-var").filter({ hasText: /Medic|Tank/ }).first().getByRole("button", { name: "Remove" }).click();
  await expect(side2.getByText("Add classes made in Class Studio for this mode to offer.")).toBeVisible();
  await page.keyboard.press("Control+s");
  await page.keyboard.press("Meta+s");
  await expect.poll(() => saved !== null, { timeout: 10_000 }).toBeTruthy();
  expect(saved!.classes).toBeUndefined();
  expect(errors).toEqual([]);
});

test("a mode using a shared class asks before Get fetches it; Installed filters classes", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.route("**/api/**", (r) => json(r, {}));
  await page.route("**/api/tools/community/library", (r) =>
    json(r, { items: [{ key: "mod-42", kind: "class", model: "Mod", gb: 42, name: "Ninja", author: "alice", installed: 1, file: 1, maps: [], mode: "", prefabs: [] }], maps: [], modes: [], prefabs: [], pages: [], updates: 0, waiting: 0 }),
  );
  const item = {
    kind: "mode", model: "Mod", gb: 701, file: 1, md5: "", name: "Medics", author: "jam", summary: "Medics and a ninja.", games: [], map: null,
    mode: { id: "medics", plugins: [], review: "none", maps: [] }, health: null, screenshots: [], tags: [], featured: false, added: 0, updated: 0, status: "listed",
    classes: [{ name: "gb9_medic", model: false, abilities: 1, weapons: 0 }], needsClasses: ["gb42_ninja"],
  };
  await page.route("**/api/tools/community/item/mod/701", (r) =>
    json(r, {
      model: "Mod", id: 701, kind: "mode", name: "Medics", author: "jam", category: "", text: "", images: [], files: [], url: "https://gamebanana.com/mods/701",
      tagged: true, likes: 0, downloads: 0, item, trust: { level: "data", id: "settingsOnly", label: "Settings only", allowed: true, confirm: null, note: "" }, canTry: true, why: null, have: false, installed: null,
    }),
  );
  const tries: Record<string, unknown>[] = [];
  await page.route("**/api/tools/community/try", async (r) => {
    const b = r.request().postDataJSON() as Record<string, unknown>;
    tries.push(b);
    if (b.withWeapons === undefined)
      return json(r, { ok: false, askWeapons: [{ name: "gb42_ninja", kind: "class", item: { model: "Mod", id: 42, name: "Ninja", author: "alice" }, note: null }], question: "It uses classes this game doesn't have." });
    return json(r, { ok: true, kind: "mode", mode: "medics", name: "Medics", message: "Installed. Brings the classes gb9_medic. Also added from Community: gb42_ninja.", weaponsAdded: ["gb42_ninja"] });
  });
  await page.goto("/tools-dev.html?open=community:mod:701");
  await page.getByRole("button", { name: "Try it", exact: true }).click({ timeout: 20_000 });
  const ask = page.getByTestId("cm-ask-weapons");
  await expect(ask).toContainText("It uses player classes this game doesn't have.");
  await expect(ask).toContainText("gb42_ninja");
  await page.screenshot({ path: info.outputPath("ask-classes.png"), fullPage: true });
  await ask.getByRole("button", { name: "Get them too" }).click();
  await expect(page.getByTestId("cm-done-note")).toContainText("Also added from Community: gb42_ninja");
  expect(tries.map((t) => t.withWeapons)).toEqual([undefined, true]);
  // the Installed tab's filter has Classes
  await page.goto("/tools-dev.html?open=community");
  await page.getByRole("tab", { name: /Installed/ }).or(page.getByRole("button", { name: /^Installed/ })).first().click();
  await page.getByRole("radio", { name: "Classes" }).or(page.getByRole("button", { name: "Classes", exact: true })).first().click();
  await expect(page.getByText("Ninja").first()).toBeVisible();
  await page.screenshot({ path: info.outputPath("installed-classes.png"), fullPage: true });
  expect(errors).toEqual([]);
});
