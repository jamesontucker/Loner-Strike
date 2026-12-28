// The Map Viewer's Jumps layer (2.0.1) over a small test game folder: run with LS_TEST_GAME at a
// Half-Life folder whose cstrike/maps has
//   de_dust2 (nav + .jmp), de_aztec (nav, no .jmp), aim_map (a .jmp with no links in it),
//   cs_italy (de_dust2's .jmp: made for another nav), de_cbble (a .jmp whose first line is
//   "# found in game")
// (the jumps201 agent's F:\ls-dev\jumps201\game). Each state is read from real files by the app's own
// route; nothing is faked. Pictures go to test-results (and LS_SHOTS when set).
//   npx playwright test tests/jumps-layer.spec.ts
import { expect, test, type Page } from "@playwright/test";

async function open(page: Page, map: string) {
  await page.addInitScript(() => {
    const was = JSON.parse(localStorage.getItem("ls.tools.layers") ?? "{}");
    localStorage.setItem("ls.tools.layers", JSON.stringify({ ...was, jumps: true, nav: false }));
  });
  await page.goto(`/tools-dev.html?open=${encodeURIComponent(`map:${map}`)}`);
  await page.locator(".tools-canvas canvas").first().waitFor({ timeout: 60_000 });
  await expect(page.locator(".tools-overlay")).toHaveCount(0, { timeout: 60_000 });
  await expect(page.getByRole("switch", { name: "Jump links" })).toHaveAttribute("aria-checked", "true");
  await expect(page.getByText("Reading the jump links…")).toHaveCount(0, { timeout: 30_000 });
}

async function shot(page: Page, name: string) {
  const dir = process.env.LS_SHOTS;
  const file = dir ? `${dir}/${test.info().project.name}-${name}` : test.info().outputPath(name);
  await page.screenshot({ path: file });
}

/** The page's own store (dev only): picks a link the 3D view draws without aiming at its disc. */
const pick = (page: Page, index: number) =>
  page.evaluate((i) => (window as unknown as { __lsTools: { useTools: { getState: () => { select: (s: unknown) => void } } } }).__lsTools.useTools.getState().select({ kind: "jump", index: i }), index);

test("a map's jump links: how many, where from, the legend, and a picked link", async ({ page }) => {
  await open(page, "de_dust2");
  const sub = page.getByTestId("jumps-sub");
  await expect(sub).toContainText(/\d+ jump links\./);
  await expect(sub).toContainText(/From the nav pack|Your own file/);
  const legend = page.getByRole("list", { name: "Jump link colors" });
  for (const k of ["Running jump", "Duck jump", "Long jump", "Count jump", "Miss can kill"]) await expect(legend).toContainText(k);
  await expect(sub).not.toContainText("another version");
  // nothing sticks out past the side panel
  const over = await page.evaluate(() => {
    const side = document.querySelector(".tools-side")!.getBoundingClientRect();
    return [...document.querySelectorAll<HTMLElement>("[data-testid=jumps-sub] *")].filter((el) => el.getBoundingClientRect().right > side.right + 1).length;
  });
  expect(over).toBe(0);
  await page.getByRole("button", { name: "Top" }).click().catch(() => {});
  await page.waitForTimeout(800);
  await shot(page, "jumps-dust2.png");
  await pick(page, 0);
  const panel = page.getByRole("region", { name: "Picked" });
  await expect(panel).toContainText("Reliability");
  await expect(panel).toContainText(/\d+ of 10 test jumps landed/);
  await expect(panel).toContainText("Run-up");
  await expect(panel).toContainText("Nav areas");
  await expect(panel).toContainText("Allowed gravity");
  await panel.getByRole("button", { name: "Look at" }).click();
  await page.waitForTimeout(800);
  await shot(page, "jumps-dust2-picked.png");
  // (the app's toasts on this page: one column, opaque, three at most)
  await page.evaluate(() => {
    for (const t of ["A first note.", "A second, rather longer note that wraps onto another line here.", "A third note.", "The landing isn't on a nav area. End a jump link on an area bots walk."])
      window.dispatchEvent(new CustomEvent("ls-error", { detail: t }));
  });
  const toasts = page.locator(".toasts .toast");
  await expect(toasts).toHaveCount(3);
  const edges = await toasts.evaluateAll((els) => els.map((e) => Math.round(e.getBoundingClientRect().right)));
  expect(new Set(edges).size, `right edges ${edges}`).toBe(1);
  await page.waitForTimeout(400);
  await shot(page, "toasts-viewer.png");
});

test("no jump links for a map yet", async ({ page }) => {
  await open(page, "de_aztec");
  await expect(page.getByTestId("jumps-sub")).toContainText("No jump links for this map yet.");
  await shot(page, "jumps-none.png");
});

test("a file that isn't jump links", async ({ page }) => {
  await open(page, "aim_map");
  await expect(page.getByTestId("jumps-sub")).toContainText("isn't a jump links file");
  await shot(page, "jumps-bad.png");
});

test("links made for another nav", async ({ page }) => {
  await open(page, "cs_italy");
  const sub = page.getByTestId("jumps-sub");
  await expect(sub).toContainText("made for another version of this map's nav");
  await expect(sub).toContainText(/doesn't fit|don't fit/);
  await expect(page.getByRole("list", { name: "Jump link colors" })).toContainText("Doesn't fit the nav");
  await shot(page, "jumps-other-nav.png");
});

test("links the bots found in the game", async ({ page }) => {
  await open(page, "de_cbble");
  await expect(page.getByTestId("jumps-sub")).toContainText("Found in the game by the bots");
});

// ---- the Nav Fixer's Jumps mode (nothing saved: every change is undone) ----------------------

type Fix = { useFix: { getState: () => { jumpClick: ((p: number[], r: number) => void) | null }; setState: (s: Record<string, unknown>) => void } };

test("nav fixer: pick a jump link, delete it, undo, and add one by takeoff and landing", async ({ page }) => {
  await page.goto(`/tools-dev.html?open=${encodeURIComponent("navfix:de_dust2")}`);
  await page.locator(".navfix-view canvas").first().waitFor({ timeout: 60_000 });
  await expect(page.locator(".tools-overlay")).toHaveCount(0, { timeout: 60_000 });
  await page.waitForTimeout(1000);
  await page.keyboard.press("j");
  const panel = page.getByTestId("navfix-jumps");
  await expect(panel).toContainText(/\d+ jump links\./);
  const count = async () => Number((await panel.textContent())!.match(/(\d+) jump links?\./)![1]);
  const before = await count();
  await page.evaluate(() => (window as unknown as { __lsNavfix: Fix }).__lsNavfix.useFix.setState({ jumpSel: 0 }));
  await expect(panel).toContainText("Reliability");
  await shot(page, "navfix-jumps-picked.png");
  // (the picked link's two ends, to add it again after deleting it)
  const st = await page.evaluate(async () => {
    const r = await fetch("/api/tools/navfix/de_dust2");
    const j = await r.json();
    return j.jumps.links[0] as { takeoff: number[]; landing: number[]; duck: boolean };
  });
  await panel.getByRole("button", { name: "Delete this link" }).click();
  await expect.poll(count).toBe(before - 1);
  await page.keyboard.press("Control+z");
  await expect.poll(count).toBe(before);
  // a link by its takeoff and landing: deleted, then made again by the app's test flight
  await page.evaluate(() => (window as unknown as { __lsNavfix: Fix }).__lsNavfix.useFix.setState({ jumpSel: 0 }));
  await panel.getByRole("button", { name: "Delete this link" }).click();
  await expect.poll(count).toBe(before - 1);
  const takeoff = [st.takeoff[0], st.takeoff[1], st.takeoff[2] - 37];
  const landing = [st.landing[0], st.landing[1], st.landing[2] - (st.duck ? 18 : 36)];
  await page.evaluate(([t]) => (window as unknown as { __lsNavfix: Fix }).__lsNavfix.useFix.getState().jumpClick!(t, 1), [takeoff]);
  await expect(panel).toContainText("Now click where it lands");
  await shot(page, "navfix-jumps-takeoff.png");
  await page.evaluate(([l]) => (window as unknown as { __lsNavfix: Fix }).__lsNavfix.useFix.getState().jumpClick!(l, 1), [landing]);
  await expect.poll(count, { timeout: 15_000 }).toBe(before);
  await expect(page.getByText(/Added a .* \(\d+ of 10 test jumps landed\)/)).toBeVisible();
  // one that can't land says why
  await page.evaluate(([t]) => (window as unknown as { __lsNavfix: Fix }).__lsNavfix.useFix.getState().jumpClick!(t, 1), [[takeoff[0] + 1, takeoff[1] + 1, takeoff[2]]]);
  await page.evaluate(([t]) => (window as unknown as { __lsNavfix: Fix }).__lsNavfix.useFix.getState().jumpClick!(t, 1), [[takeoff[0] + 3000, takeoff[1], takeoff[2]]]);
  await expect(page.locator(".toast, [role=alert], [role=status]").filter({ hasText: /landing isn't on a nav area|Too far|nothing to land|comes down/ }).first()).toBeVisible({ timeout: 15_000 });
  await shot(page, "navfix-jumps-why.png");
  // back to how it was
  await page.keyboard.press("Control+z");
  await page.keyboard.press("Control+z");
  await expect(page.getByText("No unsaved changes")).toBeVisible({ timeout: 15_000 });
});

test("nav fixer: Find jumps for this map runs as a job and comes in as one Undo step", async ({ page }) => {
  test.setTimeout(600_000);
  await page.goto(`/tools-dev.html?open=${encodeURIComponent("navfix:de_dust2")}`);
  await page.locator(".navfix-view canvas").first().waitFor({ timeout: 60_000 });
  await expect(page.locator(".tools-overlay")).toHaveCount(0, { timeout: 60_000 });
  await page.waitForTimeout(1000);
  await page.keyboard.press("j");
  const panel = page.getByTestId("navfix-jumps");
  await panel.getByRole("button", { name: "Find jumps for this map" }).click();
  await shot(page, "navfix-find-running.png");
  await expect(panel.getByTestId("last-find")).toContainText(/Find jumps: \d+ new links/, { timeout: 540_000 });
  await shot(page, "navfix-find-done.png");
  await expect(page.getByText(/Unsaved changes/).first()).toBeVisible();
  await page.keyboard.press("Control+z");
  await expect(page.getByText("No unsaved changes")).toBeVisible({ timeout: 15_000 });
});
