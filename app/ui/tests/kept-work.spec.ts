// People's unsaved work isn't lost (1.2): a recovery copy stays until it's answered, isn't
// recovered into another game, the app's question about quitting survives a second ask, and map
// hints that couldn't be read aren't saved over. Every route is faked: no game is needed.
import { expect, test, type Page } from "@playwright/test";
import { fakeModels } from "./range-models";
import { classStatus, fakeStudios, weapon, weaponStatus } from "./studio-fakes";

test.beforeEach(async ({ page }) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
});

type Copy = { id: string; tool: string; name: string; time: number; data: unknown };

/** The app's recovery copies (tools/drafts.rs): one for each page that keeps them. */
async function fakeDrafts(page: Page, start: Copy[] = []) {
  const copies = [...start];
  await page.route("**/api/tools/drafts/**", (r) => {
    const url = new URL(r.request().url());
    const [, tool, gone] = /drafts\/([a-z-]+)(\/discard)?$/.exec(url.pathname)!;
    const drop = (id: string) => {
      const i = copies.findIndex((c) => c.tool === tool && c.id === id);
      if (i >= 0) copies.splice(i, 1);
    };
    if (r.request().method() === "POST") {
      const b = r.request().postDataJSON() as { id?: string; by?: string; name?: string; data?: unknown };
      if (gone) drop(b.id ?? "none");
      else {
        drop(b.by!);
        copies.push({ id: b.by!, tool, name: b.name!, time: 1_796_000_000, data: b.data });
      }
      return r.fulfill({ json: { ok: true } });
    }
    const c = copies.filter((x) => x.tool === tool && x.id !== url.searchParams.get("by")).sort((a, b) => b.time - a.time)[0];
    return r.fulfill({ json: c ? { found: true, ...c } : { found: false } });
  });
  return copies;
}

const banner = (page: Page) => page.locator(".tools-draft");
const old = (game = "Counter-Strike 1.6"): Copy => ({ id: "old1", tool: "weapons", name: "your custom weapons", time: 1_700_000_000, data: { game, list: [weapon("from_before", { display: "From before" })] } });

async function openWeapons(page: Page, copies: Copy[]) {
  await fakeStudios(page, { weapons: weaponStatus(), classes: classStatus() });
  const kept = await fakeDrafts(page, copies);
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=weapons");
  await expect(page.getByRole("button", { name: /^New weapon…/ })).toBeVisible({ timeout: 30_000 });
  return kept;
}

async function makeOne(page: Page, name: string) {
  await page.getByRole("button", { name: /^New weapon…/ }).click();
  await page.locator('[data-starter="rocket_launcher"]').click();
  await page.locator('[data-section="look"]').getByRole("textbox").fill(name);
  await expect(page.getByRole("option", { name: new RegExp(name) })).toBeVisible();
}

test("a recovery copy that isn't answered stays while something else is edited and saved", async ({ page }) => {
  const kept = await openWeapons(page, [old()]);
  await expect(banner(page)).toBeVisible();
  // not answered: new edits have a copy of their own
  await makeOne(page, "Something else");
  await expect(banner(page)).toHaveCount(0);
  await expect.poll(() => kept.length, { timeout: 25_000 }).toBe(2);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  // saved: only their copy goes, and the old one is offered again
  await expect.poll(() => kept.map((c) => c.id)).toEqual(["old1"]);
  await expect(banner(page)).toBeVisible();
  // recovered: kept until what was in it is kept again, then saved
  await banner(page).getByRole("button", { name: "Recover" }).click();
  await expect(page.getByRole("option", { name: /From before/ })).toBeVisible();
  expect(kept.map((c) => c.id)).toEqual(["old1"]);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => kept.length).toBe(0);
});

test("Discard forgets one copy, and an older one is offered next", async ({ page }) => {
  const kept = await openWeapons(page, [old(), { ...old(), id: "new2", name: "the newer ones", time: 1_700_000_900 }]);
  await expect(banner(page)).toContainText("the newer ones");
  await banner(page).getByRole("button", { name: "Discard" }).click();
  await expect(banner(page)).toContainText("your custom weapons");
  expect(kept.map((c) => c.id)).toEqual(["old1"]);
});

test("another game's copy isn't recovered, and isn't lost", async ({ page }) => {
  const kept = await openWeapons(page, [old("Condition Zero")]);
  await banner(page).getByRole("button", { name: "Recover" }).click();
  await expect(page.locator(".toast")).toContainText("Condition Zero");
  await expect(banner(page).getByRole("button", { name: "Recover" })).toBeEnabled({ timeout: 5_000 });
  await makeOne(page, "Something else");
  await expect.poll(() => kept.length, { timeout: 25_000 }).toBe(2);
  expect(kept.some((c) => c.id === "old1")).toBe(true);
});

test("Creature Studio: another game's creatures and waves aren't recovered", async ({ page }) => {
  await page.route("**/api/**", (r) => r.fulfill({ json: {} }));
  await page.route("**/api/tools/creatures", (r) => r.fulfill({ json: { game: "Counter-Strike 1.6", file: "creatures.ini", exists: true, types: [], templates: [], problems: [], installed: [], placed: [], limits: { ranges: [], categories: [], behaviours: [], attacks: [], targets: [], maxTypes: 48, maxDisplay: 47, maxName: 31 } } }));
  await page.route("**/api/tools/creatures/waves", (r) => r.fulfill({ json: { file: "waves.ini", exists: false, sets: [], defaults: { laststand: { mode: "laststand", boss: "", boss_every: 0, count_scale: 1, hp_scale: 1, type_hp: false, rows: [{ from: 1, to: null, mix: [["zombie", 10]] }] } }, types: ["zombie"], modes: [{ id: "laststand", name: "Last Stand", reads: true, note: "" }] } }));
  const wave = { mode: "laststand", boss: "", boss_every: 7, count_scale: 1, hp_scale: 1, type_hp: false, rows: [{ from: 1, to: null, mix: [["zombie", 3]] }] };
  const kept = await fakeDrafts(page, [
    { id: "c1", tool: "creatures", name: "your creatures", time: 1_700_000_000, data: { game: "Condition Zero", types: [{ name: "x" }] } },
    { id: "w1", tool: "waves", name: "laststand", time: 1_700_000_000, data: { game: "the server on port 27016", waves: wave } },
  ]);
  await page.goto("/tools-dev.html?open=creatures");
  await banner(page).getByRole("button", { name: "Recover" }).click({ timeout: 30_000 });
  await expect(page.locator(".toast").first()).toContainText("Condition Zero");
  await page.locator(".tl-head").getByRole("button", { name: /Waves/ }).click();
  await banner(page).filter({ hasText: "laststand" }).getByRole("button", { name: "Recover" }).click();
  await expect(page.locator(".toast", { hasText: "port 27016" })).toBeVisible();
  expect(kept.map((c) => c.id).sort()).toEqual(["c1", "w1"]);
});

test("Quit asked twice is one question, and its answer counts", async ({ page }) => {
  await openWeapons(page, []);
  const said: { id: number; answer: string }[] = [];
  await page.route("**/api/app/quit-answer", (r) => {
    said.push(r.request().postDataJSON() as { id: number; answer: string });
    return r.fulfill({ json: { ok: true } });
  });
  const ask = (id: number) => page.evaluate((id) => window.dispatchEvent(new CustomEvent("ls-quit-ask", { detail: { id, why: "quit" } })), id);
  // nothing unsaved: yes at once
  await ask(1);
  await expect.poll(() => said).toEqual([{ id: 1, answer: "yes" }]);
  await makeOne(page, "Unsaved");
  await ask(2);
  await ask(2);
  await expect.poll(() => said.slice(1)).toEqual([{ id: 2, answer: "asking" }, { id: 2, answer: "asking" }]);
  await expect(page.locator(".quit-guard")).toHaveCount(1);
  await page.locator(".quit-guard").getByRole("button", { name: "Cancel" }).click();
  await expect.poll(() => said.at(-1)).toEqual({ id: 2, answer: "no" });
});

test("map hints that couldn't be read aren't saved over", async ({ page }) => {
  await openWeapons(page, []);
  let broken = true;
  const saves: unknown[] = [];
  await page.route(/\/api\/tools\/hints\/[^/]+(\/save)?$/, (r) => {
    if (r.request().url().endsWith("/save")) saves.push(r.request().postDataJSON());
    return r.fulfill({ json: broken ? { error: "That map's hints file is too big to read." } : { file: "de_x.lsh", exists: true, hints: [{ kind: "camp", pts: [[1, 2, 3]] }], skipped: [] } });
  });
  const step = (what: string) =>
    page.evaluate(async (what) => {
      const path = "/src/views/tools/common/hints.ts";
      const { useHints, isDirty } = (await import(/* @vite-ignore */ path)) as typeof import("../src/views/tools/common/hints");
      const s = useHints.getState();
      let error = "";
      if (what === "load") await s.load("de_x");
      if (what === "edit") {
        s.click([500, 500, 0]);
        s.take([{ kind: "jump", pts: [[9, 9, 9]] }], true);
        await s.save().catch((e: Error) => (error = e.message));
      }
      const n = useHints.getState();
      return { hints: n.hints.length, failed: n.failed, dirty: isDirty(n), error };
    }, what);
  expect(await step("load")).toMatchObject({ hints: 0, failed: true });
  expect(await step("edit")).toEqual({ hints: 0, failed: true, dirty: false, error: "That map's hints file is too big to read." });
  expect(saves).toEqual([]);
  // it loads the next time: editing works again
  broken = false;
  expect(await step("load")).toMatchObject({ hints: 1, failed: false });
  expect(await step("edit")).toMatchObject({ hints: 1, failed: false, error: "" });
  expect(saves).toEqual([{ hints: [{ kind: "jump", pts: [[9, 9, 9]] }] }]);
});

test("after a restore: modes to build again, one click where that's safe", async ({ page }) => {
  await openWeapons(page, []);
  const built: unknown[] = [];
  await page.route("**/api/tools/studio/graph/*", (r) => r.fulfill({ json: { graph: { mode: { id: r.request().url().split("/").at(-1) } } } }));
  await page.route("**/api/tools/studio/compile", (r) => (built.push(r.request().postDataJSON()), r.fulfill({ json: { ok: true } })));
  await page.evaluate(async () => {
    const at = (p: string) => import(/* @vite-ignore */ p);
    const { createElement: h } = (await at("/@id/react")).default;
    const { createRoot } = (await at("/@id/react-dom/client")).default;
    const { ToastProvider } = await at("/src/ui.tsx");
    const { ModesToBuild } = await at("/src/views/Backup.tsx");
    const box = document.createElement("div");
    document.body.replaceChildren(box);
    const modes = [{ id: "arena", name: "Arena", how: "build" }, { id: "risky", name: "Risky", how: "studio" }, { id: "lava", name: "Lava", how: "community" }];
    createRoot(box).render(h(ToastProvider, null, h(ModesToBuild, { modes, onLeave: () => (document.title = "left") })));
  });
  const row = (name: string) => page.getByRole("listitem").filter({ hasText: name });
  await expect(page.getByRole("button", { name: "Build" })).toHaveCount(1);
  await expect(row("Lava").getByRole("button", { name: "Open Community" })).toBeVisible();
  await row("Arena").getByRole("button", { name: "Build" }).click();
  await expect(row("Arena")).toContainText("Built");
  expect(built).toEqual([{ graph: { mode: { id: "arena" } } }]);
  await row("Risky").getByRole("button", { name: "Open in Game Mode Studio" }).click();
  await expect.poll(() => page.title()).toBe("left");
  expect(built.length).toBe(1);
});
