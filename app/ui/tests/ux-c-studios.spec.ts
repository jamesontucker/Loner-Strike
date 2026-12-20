// UX audit C (2.0): every studio's save bar has the same verbs in the same order (… · Publish… ·
// Send to servers… · More · Save), Cmd/Ctrl+S saves, Publish… saves first and opens the right
// Publish page, Skin Studio keeps a recovery copy like the others, and Class and Weapon Studio say
// how the zombie modes really offer what you make. The app's own page, every request faked.
//   npx playwright test -c tests/ux-c.config.ts ux-c-studios
// LS_SHOTS=<folder>: pictures of each bar at 1440 and 1024.
import { expect, test, type Page, type Request } from "@playwright/test";
import { fakeAll, openTool } from "./walk-fakes";
import { open as openApp } from "./app-fakes";
import { skinsAnswer } from "./skin-fakes";

const VERBS = ["Publish…", "Send to servers…", "More", "Save"];
const bar = (page: Page) => page.locator(".tl-actionbar");
const width = (page: Page) => page.viewportSize()!.width;

async function picture(page: Page, name: string) {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(500);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/${name}-${width(page)}.png` });
}

/** The bar's buttons that are one of the shared verbs, in the order shown */
async function verbs(page: Page): Promise<string[]> {
  const texts = (await bar(page).locator(".tl-ab-actions > button, .tl-ab-actions .menu-wrap > button, .tl-ab-actions button").allInnerTexts()).map((t) => t.replace(/\s+/g, " ").trim());
  return [...new Set(texts.map((t) => VERBS.find((v) => t === v || t.endsWith(v)) ?? "").filter(Boolean))];
}

/** What the Community page asked for (its Publish pages read what they publish by name) */
function community(page: Page) {
  const seen: string[] = [];
  page.on("request", (r) => {
    const p = decodeURIComponent(new URL(r.url()).pathname);
    if (p.startsWith("/api/tools/community/")) seen.push(p);
  });
  return seen;
}

/** POSTs to a path (counted from when it's called) */
function posts(page: Page, path: string) {
  const seen: Request[] = [];
  page.on("request", (r) => r.method() === "POST" && new URL(r.url()).pathname === path && seen.push(r));
  return seen;
}

async function studio(page: Page, tool: string) {
  await openTool(page, tool, false);
  await expect(bar(page)).toBeVisible({ timeout: 45_000 });
  await page.waitForTimeout(1200);
}

/** Game Mode Studio with a blank mode of its own open */
async function blankMode(page: Page) {
  await page.route("**/api/tools/studio/library", (r) => r.fulfill({ json: { items: [] } }));
  await page.route("**/api/tools/requirements/**", (r) => r.fulfill({ json: { id: "aim_duel_rules", defaultMap: null, maps: [], content: [], known: { components: [], creatures: [], brain: false }, warnings: [], missing: [], installedMaps: [] } }));
  await openTool(page, "studio", false);
  await page.getByRole("button", { name: "Blank mode" }).first().click({ timeout: 45_000 });
  await page.getByRole("textbox").last().fill("Aim duel rules");
  await page.getByRole("button", { name: "Create", exact: true }).last().click();
  await expect(bar(page)).toBeVisible({ timeout: 30_000 });
  await page.waitForTimeout(1200);
}

/** Skin Studio on the AK-47; `draft`: a recovery copy waiting */
async function skins(page: Page, draft: object | null = null) {
  await page.addInitScript(() => localStorage.setItem("ls.tools.tool", "skins"));
  const saved: Record<string, unknown>[] = [];
  const sent: [string, Record<string, unknown>][] = [];
  let waiting = draft;
  await openApp(page, {
    section: "tools",
    game_open: true,
    posts: sent,
    handle: (path, post, body, query) => {
      if (path === "/api/tools/drafts/skins") return post ? { ok: true } : waiting ? { found: true, id: "d1", name: "Olive AK", time: 1765400000, data: waiting } : { found: false };
      if (path === "/api/tools/drafts/skins/discard") return (waiting = null), { ok: true };
      // (Publish's check of the skin, as weaponskins.rs readiness answers it: without it the fake app's
      // catch-all reply has no weapon and the page crashed once the check came back first)
      if (path.startsWith("/api/tools/community/publish-skin/") && !post) return { id: decodeURIComponent(path.split("/").pop() ?? ""), name: "Olive AK", weapon: "ak47", label: "AK-47", textures: 2, models: ["models/v_ak47.mdl"], needs: [], blockers: [] };
      const a = skinsAnswer(path, query, body as Record<string, unknown> | null, saved);
      return a ? a.bytes ?? a.json : undefined;
    },
  });
  await expect(page.locator(".sks-view canvas")).toBeVisible({ timeout: 30_000 });
  await expect(bar(page)).toBeVisible();
  return sent;
}

test.describe("the same save bar in every studio", () => {
  for (const tool of ["weapons", "classes", "creatures"]) {
    test(`${tool}: Publish… · Send to servers… · More · Save`, async ({ page }) => {
      await fakeAll(page);
      await studio(page, tool);
      if (tool === "creatures") await page.getByRole("listbox", { name: "Creature types" }).getByRole("option", { name: /Swamp Thing/ }).click();
      expect(await verbs(page)).toEqual(VERBS);
      // (the picture card says what it is, not "Share")
      if (tool !== "classes") await expect(page.getByRole("button", { name: "Picture card" })).toBeVisible();
      await expect(bar(page).getByRole("button", { name: "Share" })).toHaveCount(0);
      // More: no second "Share" in it
      await bar(page).getByRole("button", { name: /More/ }).click();
      await expect(page.getByRole("menuitem", { name: /Share/ })).toHaveCount(0);
      await expect(page.getByRole("menuitem", { name: /^Export/ })).toBeVisible();
      await page.keyboard.press("Escape");
      await picture(page, `bar-${tool}`);
    });
  }

  test("Game Mode Studio: Publish… · Send to servers… (off, says why) · More · Save, after Install", async ({ page }) => {
    await fakeAll(page);
    await blankMode(page);
    expect(await verbs(page)).toEqual(VERBS);
    const send = bar(page).getByRole("button", { name: "Send to servers…" });
    await expect(send).toBeDisabled();
    await expect(send).toHaveAttribute("title", /doesn't send modes to servers/);
    const texts = (await bar(page).locator(".tl-ab-actions button").allInnerTexts()).map((t) => t.trim());
    expect(texts.indexOf("Install")).toBeLessThan(texts.indexOf("Publish…"));
    await picture(page, "bar-studio");
  });

  test("Plugin Studio: Publish… and Send to servers… in their places, off, with the reason", async ({ page }) => {
    await fakeAll(page);
    await studio(page, "plugins");
    expect(await verbs(page)).toEqual(["Publish…", "Send to servers…", "More"]);
    const publish = bar(page).getByRole("button", { name: "Publish…" });
    await expect(publish).toBeDisabled();
    await expect(publish).toHaveAttribute("title", /Community doesn't take plugins/);
    await bar(page).getByRole("button", { name: /More/ }).click();
    await expect(page.getByRole("menuitem", { name: /^Import…/ })).toBeEnabled();
    await page.keyboard.press("Escape");
    await picture(page, "bar-plugins");
  });

  test("Skin Studio: saving is the same bar at the bottom, not a row at the top", async ({ page }) => {
    await skins(page);
    await expect(page.locator(".sks-bar").getByRole("button", { name: "Save", exact: true })).toHaveCount(0);
    await page.getByRole("button", { name: "Olive drab" }).click();
    expect(await verbs(page)).toEqual(VERBS);
    await expect(bar(page).getByRole("button", { name: "Save and put in my game" })).toBeVisible();
    await expect(bar(page)).toContainText("Unsaved changes");
    await expect(bar(page).getByRole("button", { name: "Publish…" })).toHaveAttribute("title", /Saves first\./);
    await picture(page, "bar-skins");
  });
});

test.describe("Cmd/Ctrl+S saves in every studio", () => {
  test("Weapon, Class and Creature Studio", async ({ page }) => {
    await fakeAll(page);
    const w = posts(page, "/api/tools/weapons/save");
    await studio(page, "weapons");
    await page.getByRole("region", { name: "Traits" }).getByRole("textbox", { name: "Name" }).fill("Field rifle two");
    await page.keyboard.press("Control+s");
    await expect.poll(() => w.length).toBe(1);

    const c = posts(page, "/api/tools/classes/save");
    await studio(page, "classes");
    await page.getByRole("textbox", { name: "Name", exact: true }).fill("Scout two");
    await page.keyboard.press("Control+s");
    await expect.poll(() => c.length).toBe(1);

    const t = posts(page, "/api/tools/creatures/save");
    await studio(page, "creatures");
    await page.getByRole("listbox", { name: "Creature types" }).getByRole("option", { name: /Swamp Thing/ }).click();
    await page.getByRole("textbox", { name: "Shown name" }).fill("The Swamp Thing Two");
    await page.keyboard.press("Control+s");
    await expect.poll(() => t.length).toBe(1);
  });

  test("Skin Studio", async ({ page }) => {
    const sent = await skins(page);
    await page.getByRole("button", { name: "Olive drab" }).click();
    await page.getByPlaceholder("My AK-47").fill("Olive AK");
    await page.keyboard.press("Control+s");
    await expect.poll(() => sent.filter(([p]) => p === "/api/tools/skins/save").length).toBe(1);
    await expect(page.locator(".sks-status")).toHaveText("Saved");
  });
});

test.describe("Publish… saves first, then opens that thing's Publish page", () => {
  test("Weapon Studio", async ({ page }) => {
    await fakeAll(page);
    const w = posts(page, "/api/tools/weapons/save");
    const asked = community(page);
    await studio(page, "weapons");
    await page.getByRole("region", { name: "Traits" }).getByRole("textbox", { name: "Name" }).fill("Field rifle two");
    await bar(page).getByRole("button", { name: "Publish…" }).click();
    await expect.poll(() => w.length).toBe(1);
    await expect(page.locator(".tools-head h2")).toHaveText("Community", { timeout: 20_000 });
    await expect.poll(() => asked.some((p) => p === "/api/tools/community/publish-weapon/rifle")).toBe(true);
  });

  test("Game Mode Studio (it had no way to Publish)", async ({ page }) => {
    await fakeAll(page);
    const asked = community(page);
    await blankMode(page);
    // (an edit: the mode's description)
    await page.getByRole("textbox").filter({ hasText: "" }).nth(1).fill("One on one.").catch(() => undefined);
    await bar(page).getByRole("button", { name: "Publish…" }).click();
    await expect(page.locator(".tools-head h2")).toHaveText("Community", { timeout: 20_000 });
    await expect.poll(() => asked.some((p) => p.includes("aim_duel_rules"))).toBe(true);
  });

  test("Creature Studio saves first too (it used to be off until saved)", async ({ page }) => {
    await fakeAll(page);
    const t = posts(page, "/api/tools/creatures/save");
    const asked = community(page);
    await studio(page, "creatures");
    await page.getByRole("listbox", { name: "Creature types" }).getByRole("option", { name: /Swamp Thing/ }).click();
    await page.getByRole("textbox", { name: "Shown name" }).fill("The Swamp Thing Two");
    await expect(bar(page).getByRole("button", { name: "Publish…" })).toBeEnabled();
    await bar(page).getByRole("button", { name: "Publish…" }).click();
    await expect.poll(() => t.length).toBe(1);
    await expect(page.locator(".tools-head h2")).toHaveText("Community", { timeout: 20_000 });
    await expect.poll(() => asked.some((p) => p.includes("swamp_thing_with_a_really_long_name"))).toBe(true);
  });

  test("Skin Studio", async ({ page }) => {
    const asked = community(page);
    const sent = await skins(page);
    await page.getByRole("button", { name: "Olive drab" }).click();
    await page.getByPlaceholder("My AK-47").fill("Olive AK");
    await bar(page).getByRole("button", { name: "Publish…" }).click();
    // (a skin's textures are made into the game's 8-bit pictures before it's saved: slow on a busy computer)
    await expect.poll(() => sent.filter(([p]) => p === "/api/tools/skins/save").length, { timeout: 30_000 }).toBe(1);
    await expect(page.locator(".tools-head h2")).toHaveText("Community", { timeout: 40_000 });
    await expect.poll(() => asked.some((p) => p.startsWith("/api/tools/community/publish-skin/"))).toBe(true);
  });
});

test("a skin file without its weapon or models still opens on Publish, said as it is", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await skins(page);
  // (an old or hand-edited skin file: the check has no weapon or lists, the file no models)
  await page.route("**/api/tools/community/publish-skin/**", (r) => (r.request().method() === "GET" ? r.fulfill({ json: { id: "s1", name: "Olive AK", textures: 1 } }) : r.fallback()));
  await page.route("**/api/tools/skins/get?**", (r) => r.fulfill({ json: { id: "s1", name: "Olive AK", dither: false } }));
  await page.getByRole("button", { name: "Olive drab" }).click();
  await page.getByPlaceholder("My AK-47").fill("Olive AK");
  await bar(page).getByRole("button", { name: "Publish…" }).click();
  await expect(page.locator(".tools-head h2")).toHaveText("Community", { timeout: 40_000 });
  const pub = page.getByTestId("cm-pub-skin");
  await expect(pub).toContainText("Olive AK");
  await expect(pub).toContainText("Couldn't open that model.");
  expect(errors).toEqual([]);
});

test.describe("Skin Studio keeps a recovery copy, like every studio", () => {
  test("unsaved changes are written to it", async ({ page }) => {
    test.setTimeout(60_000);
    const sent = await skins(page);
    await page.getByRole("button", { name: "Olive drab" }).click();
    await page.getByPlaceholder("My AK-47").fill("Olive AK");
    // (written every 15 seconds while there are unsaved changes)
    await expect.poll(() => sent.filter(([p]) => p === "/api/tools/drafts/skins").length, { timeout: 25_000 }).toBeGreaterThan(0);
    const d = sent.find(([p]) => p === "/api/tools/drafts/skins")![1] as { name: string; data: { weaponId: string; name: string; edits: object } };
    expect(d.name).toBe("Olive AK");
    expect(d.data.weaponId).toBe("ak47");
    expect(Object.keys(d.data.edits).length).toBeGreaterThan(0);
  });

  test("a copy left behind comes back with Recover, and Undo changes goes back to the saved skin", async ({ page }) => {
    const sent = await skins(page, { weaponId: "ak47", slot: "v", name: "Olive AK", edits: {}, layers: {}, dither: true, fit: "stretch" });
    await expect(page.locator(".tools-draft")).toContainText("Olive AK");
    await picture(page, "skins-recover");
    await page.getByRole("button", { name: "Recover" }).click();
    await expect(page.getByPlaceholder("My AK-47")).toHaveValue("Olive AK");
    await expect(bar(page)).toContainText("Unsaved changes");
    await expect(page.locator(".tools-draft")).toHaveCount(0);
    await bar(page).getByRole("button", { name: "Undo changes" }).click();
    await expect(page.getByPlaceholder("My AK-47")).toHaveValue("");
    await expect(bar(page)).not.toContainText("Unsaved changes");
    expect(sent.some(([p]) => p === "/api/tools/drafts/skins/discard")).toBe(true);
  });
});

test.describe("the zombie modes say how they really offer it", () => {
  const ZP = { id: "zombie", name: "Zombie Plague", own: true, pick: "menu", when: "spawn", change: "next" };

  test("Class Studio: ZP's own menu, the zombie side shown, and zombies-only isn't a problem", async ({ page }) => {
    await fakeAll(page);
    await page.route("**/api/tools/classes/modes", (r) =>
      r.fulfill({ json: { modes: [{ ...ZP, classes: [{ class: "scout", team: "any" }] }, { id: "classic", name: "Classic", own: false, pick: "menu", when: "spawn", change: "next", classes: [] }], classes: [{ name: "scout", display: "Scout", team: "any" }], picks: ["menu", "team", "random", "forced"], whens: ["spawn", "round"], changes: ["next", "now"] } }),
    );
    await studio(page, "classes");
    // (Zombie Plague 4.3: humans keep /class, ZP picks the zombies)
    await expect(page.getByText(/In Zombie Plague humans pick it from the \/class menu; ZP picks the zombies' classes\./).first()).toBeVisible({ timeout: 20_000 });
    await page.getByRole("tab", { name: "Who can pick it" }).click();
    // (who can be it in a zombie mode: out of More)
    const side = page.getByRole("group", { name: "In zombie modes" }).first();
    await expect(side).toBeVisible();
    await side.getByRole("button", { name: "Zombies" }).click();
    await expect(page.getByText(/zombie class: players pick it in ZP's zombie class menu/).first()).toBeVisible();
    await page.getByText("Someone can't pick it?").click();
    const check = page.locator(".cl-checks li", { hasText: "Only zombies in zombie modes." });
    await expect(check).toHaveClass(/ok/);
    await expect(check.getByRole("button")).toHaveCount(0);
    await picture(page, "zp-class");
  });

  test("Weapon Studio: a ZP extra item, bought with ammo packs", async ({ page }) => {
    await fakeAll(page);
    await page.route("**/api/tools/weapons/modes", (r) =>
      r.fulfill({ json: { modes: [{ id: "zombie", name: "Zombie Plague", own: true, offers: [{ weapon: "rifle", price: null, team: null, give: "buy" }] }], weapons: [{ name: "rifle", display: "Field rifle", cost: 2500, team: "any" }] } }),
    );
    await studio(page, "weapons");
    await expect(page.getByText(/ZP extra item: humans buy it with ammo packs/).first()).toBeVisible({ timeout: 20_000 });
    await expect(page.getByText("say /weapons to buy it")).toHaveCount(0);
    await picture(page, "zp-weapon");
  });
});
