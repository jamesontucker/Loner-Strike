// Skin Studio (2.0): recolor by part. The model's parts in plain words (from its texture names, and
// on one-piece textures from where each spot sits on the gun), picked from the list or with a click
// on the 3D model; a recolor (Tint, Hue, Color) changes that part only; one Undo per change (a
// slider drag that pauses on the way is one step); saved like any skin. Runs against the dev
// server's LS_TEST_GAME (a copy of the game's models), in Chromium and WebKit:
//   npx playwright test skin-recolor-part --project large --project small
//   npx playwright test skin-recolor-part --project webkit
import { expect, test, type Page } from "@playwright/test";

const IGNORED = [/status of 404/, /Download the React DevTools/, /GPU stall due to ReadPixels/, /WebGL: too many errors/];

async function open(page: Page, problems: string[]) {
  page.on("console", (m) => {
    if (m.type() === "error" && !IGNORED.some((r) => r.test(m.text()))) problems.push(`console: ${m.text()}`);
  });
  page.on("pageerror", (e) => problems.push(`crash: ${e.message}`));
  page.on("response", (r) => {
    if (r.status() >= 400 && r.status() !== 404) problems.push(`http ${r.status()}: ${r.request().method()} ${r.url().slice(0, 160)}`);
  });
  await page.goto(`/tools-dev.html?open=skins:ak47`);
  await expect(page.getByRole("listbox", { name: "Textures" }).getByRole("option").first()).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".sks-view canvas")).toBeVisible({ timeout: 30_000 });
}

const partList = (page: Page) => page.getByRole("listbox", { name: "Parts of this model" });
const controls = (page: Page) => page.getByRole("group", { name: /^Recolor: / });
const state = (page: Page) => controls(page).locator(".sks-partctl-head .muted");
const models = (page: Page) => page.getByRole("radiogroup", { name: "Model" }).or(page.getByRole("group", { name: "Model" }));
const shot = (page: Page, n: string) => page.screenshot({ path: test.info().outputPath(`${n}.png`), fullPage: true });

/** The picked texture's thumbnail, averaged (red, green, blue). */
async function pickedColor(page: Page) {
  return page.evaluate(async () => {
    const img = document.querySelector('.sks-tex[aria-selected="true"] img') as HTMLImageElement;
    await img.decode();
    const c = document.createElement("canvas");
    c.width = img.naturalWidth; c.height = img.naturalHeight;
    const x = c.getContext("2d")!;
    x.drawImage(img, 0, 0);
    const d = x.getImageData(0, 0, c.width, c.height).data;
    const s = [0, 0, 0];
    let n = 0;
    for (let i = 0; i < d.length; i += 4) if (d[i + 3] > 0) { s[0] += d[i]; s[1] += d[i + 1]; s[2] += d[i + 2]; n++; }
    return s.map((v) => v / Math.max(1, n));
  });
}

/** Spots on the 3D model where a click lands on a texture (the view in the window, nothing over it). */
async function spotsOnModel(page: Page): Promise<[number, number][]> {
  await page.locator(".sks-view canvas").scrollIntoViewIfNeeded();
  const found = await page.evaluate(() => {
    const pick = (window as unknown as { __lsSkinPick?: { current: ((x: number, y: number) => { texture?: number } | null) | null } }).__lsSkinPick?.current;
    const canvas = document.querySelector(".sks-view canvas")!;
    const c = canvas.getBoundingClientRect();
    const on: [number, number][] = [];
    if (!pick) return on;
    for (let fy = 0.2; fy <= 0.8; fy += 0.03) for (let fx = 0.1; fx <= 0.9; fx += 0.02) {
      const p: [number, number] = [c.left + c.width * fx, c.top + c.height * fy];
      if (p[1] < innerHeight - 2 && p[0] < innerWidth - 2 && document.elementFromPoint(...p) === canvas && pick(...p)?.texture != null) on.push(p);
    }
    return on;
  });
  expect(found.length, "the model is in the view").toBeGreaterThan(8);
  return found;
}

test("Recolor a part: pick it in the list, Tint, Color and Strength, one Undo per change", async ({ page }) => {
  test.setTimeout(150_000);
  const problems: string[] = [];
  await open(page, problems);
  await expect(models(page).getByText("First person")).toBeVisible();
  // the AK-47's first-person parts, in plain words (the hands too)
  for (const n of ["Barrel", "Magazine", "Handguard", "Gloves"]) await expect(partList(page).getByRole("option", { name: n })).toBeVisible({ timeout: 20_000 });
  await expect(partList(page).getByRole("option", { name: /^Part \d/ })).toHaveCount(0);
  const changed = page.locator(".sks-tex .sks-changed");
  await expect(changed).toHaveCount(0);
  await page.waitForTimeout(800);
  await shot(page, "1-parts");

  // the magazine: its texture comes up in the tools, then Gold tints it (only it)
  await partList(page).getByRole("option", { name: "Magazine" }).click();
  await expect(partList(page).getByRole("option", { name: "Magazine" })).toHaveAttribute("aria-selected", "true");
  await expect(controls(page)).toHaveAttribute("aria-label", "Recolor: Magazine");
  await expect(page.locator(".sks-tex-head h3")).toHaveText(/magazine/i);
  await expect(state(page)).toHaveText("Its own color");
  const plain = await pickedColor(page);
  await controls(page).getByRole("button", { name: "Gold" }).click();
  await expect(state(page)).toHaveText("Tinted");
  await expect(changed).toHaveCount(1);
  await expect(partList(page).getByRole("option", { name: /Magazine/ })).toContainText("(recolored)");
  await expect.poll(async () => { const c = await pickedColor(page); return c[0] - c[2]; }, { timeout: 15_000, message: "gold: more red than blue" }).toBeGreaterThan(plain[0] - plain[2] + 15);
  await page.waitForTimeout(600);
  await shot(page, "2-gold-magazine");

  // Color: the color itself (a step of its own), black keeps the detail
  await controls(page).getByRole("group", { name: "How" }).getByRole("button", { name: "Color", exact: true }).click();
  await expect(state(page)).toHaveText("Recolored");
  await controls(page).getByLabel("Color for Magazine").fill("#151515");
  await expect.poll(async () => (await pickedColor(page))[0], { timeout: 15_000, message: "black" }).toBeLessThan(70);

  // Strength: a slider drag that pauses on the way is one step
  const amount = controls(page).locator("label", { hasText: "Strength" });
  const slider = amount.locator('input[type="range"]');
  const out = amount.locator(".nsl-input");
  await expect(out).toHaveValue("100");
  // (the save bar is pinned at the window's bottom: at 1440x900 the slider sits under it until the page
  // scrolls, as a person scrolls to it; then the drag starts on the slider itself)
  await slider.evaluate((e) => e.scrollIntoView({ block: "center" }));
  const b = (await slider.boundingBox())!;
  expect(await page.evaluate(([x, y]) => document.elementFromPoint(x, y)?.matches('input[type="range"]') ?? false, [b.x + b.width - 3, b.y + b.height / 2]), "nothing over the slider").toBe(true);
  await page.mouse.move(b.x + b.width - 3, b.y + b.height / 2);
  await page.mouse.down();
  await page.mouse.move(b.x + b.width * 0.6, b.y + b.height / 2, { steps: 5 });
  await page.waitForTimeout(1200);
  await page.mouse.move(b.x + b.width * 0.3, b.y + b.height / 2, { steps: 5 });
  await page.mouse.up();
  await expect(out).not.toHaveValue("100");

  // one Undo each: the drag, the black, Color, Gold
  const undo = page.getByRole("button", { name: "Undo", exact: true });
  const redo = page.getByRole("button", { name: "Redo", exact: true });
  await undo.click();
  await expect(out).toHaveValue("100");
  await expect(state(page)).toHaveText("Recolored");
  await undo.click();
  await expect(controls(page).getByLabel("Color for Magazine")).not.toHaveValue("#151515");
  await undo.click();
  await expect(state(page)).toHaveText("Tinted");
  // (Ctrl+Z the same as the button)
  await page.locator(".sks-tex-head h3").click();
  await page.keyboard.press("Control+z");
  await expect(state(page)).toHaveText("Its own color");
  await expect(changed).toHaveCount(0);
  await redo.click();
  await expect(state(page)).toHaveText("Tinted");
  await expect(changed).toHaveCount(1);

  // Clear takes the recolor off (one step); Hue turns the colors
  await controls(page).getByRole("button", { name: "Take the recolor off Magazine" }).click();
  await expect(state(page)).toHaveText("Its own color");
  await undo.click();
  await expect(state(page)).toHaveText("Tinted");
  await controls(page).getByRole("group", { name: "How" }).getByRole("button", { name: "Hue", exact: true }).click();
  await expect(controls(page).locator("label", { hasText: "Hue turn" })).toBeVisible();
  await expect(state(page)).toHaveText(/^Hue [+-]?\d+°$/);
  await page.waitForTimeout(600);
  await shot(page, "3-hue");

  // changes right after each other, with no pause at all, are still one step each
  await partList(page).getByRole("option", { name: "Barrel" }).click();
  await expect(controls(page)).toHaveAttribute("aria-label", "Recolor: Barrel");
  const how = controls(page).getByRole("group", { name: "How" });
  // (a new part starts from the last recolor's settings: Hue here, so Tint first)
  await how.getByRole("button", { name: "Tint", exact: true }).click({ delay: 0 });
  await how.getByRole("button", { name: "Color", exact: true }).click({ delay: 0 });
  await controls(page).getByLabel("Color for Barrel").fill("#203040");
  await how.getByRole("button", { name: "Hue", exact: true }).click({ delay: 0 });
  await expect(state(page)).toHaveText(/^Hue/);
  await undo.click();
  await expect(state(page)).toHaveText("Recolored");
  await expect(controls(page).getByLabel("Color for Barrel")).toHaveValue("#203040");
  await undo.click();
  await expect(controls(page).getByLabel("Color for Barrel")).not.toHaveValue("#203040");
  await expect(state(page)).toHaveText("Recolored");
  await undo.click();
  await expect(state(page)).toHaveText("Tinted");
  await undo.click();
  await expect(state(page)).toHaveText("Its own color");
  expect(problems).toEqual([]);
});

test("Recolor a part: pick it on the 3D model, recolor, save, reopen", async ({ page }) => {
  test.setTimeout(150_000);
  const problems: string[] = [];
  const NAME = `Test part ${Date.now() % 100000}`;
  await open(page, problems);
  // the in-hands model: one texture for the whole gun, its parts from where each spot sits
  await models(page).getByText("In hands").click();
  await expect(partList(page).getByRole("option", { name: "Stock" })).toBeVisible({ timeout: 20_000 });
  await expect(partList(page).getByRole("option", { name: "Barrel" })).toBeVisible();
  await page.waitForTimeout(1200);
  const spots = await spotsOnModel(page);
  // clicks across the gun pick parts (the one picked lights up in the list and the controls)
  const picked = new Set<string>();
  // (its ends, its lowest spot and its middle: the stock, the barrel, the grip or magazine)
  const by = (f: (p: [number, number]) => number) => [...spots].sort((a, b) => f(a) - f(b))[0];
  const row = [...spots].sort((a, b) => a[0] - b[0]);
  const at = [by((p) => p[0]), by((p) => -p[0]), by((p) => -p[1]), row[Math.floor(row.length / 2)], by((p) => p[1])];
  for (const p of at) {
    await page.mouse.click(p[0], p[1]);
    await expect(controls(page)).toBeVisible();
    const name = (await controls(page).getAttribute("aria-label"))!.replace(/^Recolor: /, "");
    await expect(partList(page).getByRole("option", { name: new RegExp(`^${name}`) })).toHaveAttribute("aria-selected", "true");
    picked.add(name);
  }
  expect(picked.size, `parts picked along the gun: ${[...picked].join(", ")}`).toBeGreaterThan(1);
  // (a drag turns the view and picks nothing)
  const before = await controls(page).getAttribute("aria-label");
  const p0 = row[Math.floor(row.length / 2)];
  await page.mouse.move(p0[0], p0[1]);
  await page.mouse.down();
  await page.mouse.move(p0[0] + 60, p0[1] + 10, { steps: 6 });
  await page.mouse.up();
  await expect(controls(page)).toHaveAttribute("aria-label", before!);

  // recolor the stock pink; only it is recolored
  await partList(page).getByRole("option", { name: "Stock" }).click();
  await controls(page).getByRole("button", { name: "Pink" }).click();
  await expect(state(page)).toHaveText("Tinted");
  await expect(partList(page).getByRole("option", { name: /\(recolored\)/ })).toHaveCount(1);
  await page.waitForTimeout(800);
  await shot(page, "4-pink-stock-in-hands");

  // save; the saved skin has the in-hands model's texture
  await page.getByLabel("Name").fill(NAME);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.locator(".sks-status")).toHaveText("Saved", { timeout: 30_000 });
  const skin = await page.evaluate(async (name) => {
    const list = await (await fetch("/api/tools/skins/list")).json();
    const s = list.skins.find((x: { name: string }) => x.name === name);
    return s ? await (await fetch(`/api/tools/skins/get?id=${encodeURIComponent(s.id)}`)).json() : null;
  }, NAME);
  expect(skin?.weapon).toBe("ak47");
  expect(skin.models.map((m: { slot: string }) => m.slot)).toEqual(["p"]);
  expect(skin.models[0].textures.length).toBeGreaterThan(0);

  // reopen it from Your skins, then delete it
  const b = page.getByRole("button", { name: /^Your skins/ });
  if ((await b.getAttribute("aria-expanded")) !== "true") await b.click();
  const saved = page.getByRole("list", { name: "Saved skins" }).getByRole("listitem").filter({ hasText: NAME });
  await saved.locator(".sks-saved-open").click();
  await expect(page.getByLabel("Name")).toHaveValue(NAME);
  await expect(page.getByRole("button", { name: /^Your skins/ })).toHaveAttribute("aria-expanded", "false", { timeout: 20_000 });
  if ((await b.getAttribute("aria-expanded")) !== "true") await b.click();
  await page.getByRole("button", { name: `More for ${NAME}` }).click();
  await page.getByRole("menuitem", { name: "Delete" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete" }).click();
  await expect(saved).toHaveCount(0, { timeout: 20_000 });
  expect(problems).toEqual([]);
});
