// The studios' 3D views stay put: the angle the user turned them to survives edits, animations, other
// items and tabs, resizing and a lost WebGL context, and losing it never makes view after view.
// (1.2.0 preview: a model switched on Weapon Studio's Model tab made a new 3D view every second.)
import { fakeModels } from "./range-models";
import { expect, test, type Page } from "@playwright/test";
import { classStatus, fakeStudios, weaponStatus, openSections } from "./studio-fakes";

/* eslint-disable */
declare global {
  interface Window {
    made: number;
  }
}

async function open(page: Page, studio: "weapons" | "classes") {
  await page.addInitScript(() => {
    window.made = 0;
    const get = HTMLCanvasElement.prototype.getContext as (this: HTMLCanvasElement, ...a: unknown[]) => unknown;
    const seen = new WeakSet<HTMLCanvasElement>();
    HTMLCanvasElement.prototype.getContext = function (this: HTMLCanvasElement, ...a: unknown[]) {
      if (/webgl/.test(String(a[0])) && !seen.has(this)) {
        seen.add(this);
        window.made++;
      }
      return get.apply(this, a);
    } as never;
  });
  await openSections(page);
  await fakeStudios(page, { weapons: weaponStatus(), classes: classStatus() });
  await fakeModels(page);
  await page.goto(`/tools-dev.html?open=${studio}`);
  // (in a window 1180 wide or less each studio's list is behind the item's own button: .ws-switch, .cl-switch)
  await expect(page.locator("[role=option], .cl-switch, .ws-switch").filter({ visible: true }).first()).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".rg-view canvas")).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".rg-wait")).toHaveCount(0);
}
const made = (page: Page) => page.evaluate(() => window.made);
/** Another weapon: from the list, or (a smaller window) from the sheet the weapon's own button opens. */
async function pickWeapon(page: Page, i: number) {
  // (the weapons' own list: the Model tab's selects have options too)
  const list = page.getByRole("listbox", { name: "Weapons", exact: true });
  if (!(await list.isVisible())) await page.locator(".ws-switch[aria-haspopup=dialog]").click();
  await list.getByRole("option").nth(i).click();
}
const lose = (page: Page, sel: string) => page.evaluate((s) => document.querySelector<HTMLCanvasElement>(s)!.getContext("webgl2")!.getExtension("WEBGL_lose_context")!.loseContext(), sel);
const loseAndRestore = (page: Page, sel: string) =>
  page.evaluate(async (s) => {
    const x = document.querySelector<HTMLCanvasElement>(s)!.getContext("webgl2")!.getExtension("WEBGL_lose_context")!;
    x.loseContext();
    await new Promise((ok) => setTimeout(ok, 300));
    x.restoreContext();
  }, sel);
const seg = (page: Page, name: string) => page.getByRole("radio", { name, exact: true }).or(page.getByRole("button", { name, exact: true })).first();
async function drag(page: Page, sel: string, dx: number) {
  await page.locator(sel).scrollIntoViewIfNeeded();
  const b = (await page.locator(sel).boundingBox())!;
  await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2);
  await page.mouse.down();
  await page.mouse.move(b.x + b.width / 2 + dx, b.y + b.height / 2 + 20, { steps: 8 });
  await page.mouse.up();
  await page.waitForTimeout(700);
}
/** Where the camera is (the 3D views say), and how far two such places are apart for their distance. */
const camera = async (page: Page, sel: string) => {
  const v = (await page.locator(sel).getAttribute("data-cam"))!.split(" ").map(Number);
  expect(v.every(Number.isFinite)).toBe(true);
  return v;
};
const apart = (a: number[], b: number[]) => Math.hypot(...a.map((v, i) => v - b[i])) / Math.hypot(...a);
/** The camera once a drag's glide has stopped (the views ease to a stop: damping, ModelView.tsx;
 *  read at once, a slow frame rate left it still moving, and the angle it settled at was "moved") */
const settled = async (page: Page, sel: string) => {
  let was = await camera(page, sel);
  await expect
    .poll(async () => {
      const now = await camera(page, sel);
      const d = apart(was, now);
      was = now;
      return d;
    }, { intervals: [250], timeout: 10_000 })
    .toBeLessThan(1e-4);
  return was;
};
/** Whether something is drawn (the model views keep their drawing). */
const drawn = (page: Page, sel: string) =>
  page.evaluate((s) => {
    const c = document.createElement("canvas");
    c.width = c.height = 40;
    const x = c.getContext("2d")!;
    x.drawImage(document.querySelector<HTMLCanvasElement>(s)!, 0, 0, 40, 40);
    const d = x.getImageData(0, 0, 40, 40).data;
    return new Set(Array.from({ length: 1600 }, (_, i) => `${d[i * 4]},${d[i * 4 + 1]},${d[i * 4 + 2]}`)).size > 3;
  }, sel);

test("the model view: another weapon doesn't start a reload loop, and the angle stays", async ({ page }) => {
  await open(page, "weapons");
  await seg(page, "Model").click();
  const view = ".ws-preview-view canvas";
  await expect(page.locator(view)).toBeVisible();
  await page.waitForTimeout(800);
  const first = await camera(page, view);
  await drag(page, view, 130);
  const turned = await settled(page, view);
  expect(apart(first, turned)).toBeGreaterThan(0.1);
  const n = await made(page);
  // another weapon and back, animations, an edit: the same view
  await pickWeapon(page, 1);
  await page.waitForTimeout(800);
  await pickWeapon(page, 0);
  for (const m of ["Reload", "Draw", "Idle"]) await page.locator(".cs-moves").getByRole("button", { name: m, exact: true }).click();
  await page.getByRole("textbox", { name: "Name", exact: true }).fill("Renamed");
  await page.waitForTimeout(4000);
  expect(await made(page)).toBe(n);
  expect(apart(turned, await camera(page, view))).toBeLessThan(0.01);
  // another tab and back: a new view, at the same angle
  await seg(page, "Damage").click();
  await seg(page, "Model").click();
  await expect(page.locator(view)).toBeVisible();
  await page.waitForTimeout(3000);
  expect(await made(page)).toBe(n + 1);
  expect(apart(turned, await camera(page, view))).toBeLessThan(0.01);
  await page.getByRole("button", { name: "Reset view" }).last().click();
  await page.waitForTimeout(500);
  expect(apart(first, await camera(page, view))).toBeLessThan(0.01);
});

test("the model view: a lost context comes back at the same angle, and one that keeps going stops cleanly", async ({ page }) => {
  await open(page, "weapons");
  await seg(page, "Model").click();
  const view = ".ws-preview-view canvas";
  await expect(page.locator(view)).toBeVisible();
  await drag(page, view, 130);
  const turned = await settled(page, view);
  const n = await made(page);
  // the browser gives it back: the same canvas goes on
  await loseAndRestore(page, view);
  await page.waitForTimeout(2500);
  expect(await drawn(page, view)).toBe(true);
  expect(await made(page)).toBe(n);
  expect(apart(turned, await camera(page, view))).toBeLessThan(0.01);
  // it doesn't: one new canvas, and only one
  await lose(page, view);
  await page.waitForTimeout(5000);
  expect(await made(page)).toBe(n + 1);
  expect(apart(turned, await camera(page, view))).toBeLessThan(0.01);
  // again and again: it says so and stops
  await lose(page, view);
  await page.waitForTimeout(2500);
  await lose(page, view);
  await expect(page.locator(".ws-preview-view")).toContainText("keeps stopping");
  const end = await made(page);
  await page.waitForTimeout(3500);
  expect(await made(page)).toBe(end);
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(page.locator(view)).toBeVisible();
  await page.waitForTimeout(3000);
  expect(await made(page)).toBe(end + 1);
});

for (const studio of ["weapons", "classes"] as const)
  test(`the test range (${studio}): the angle stays through edits, resizing and a lost context`, async ({ page }) => {
    await open(page, studio);
    const view = ".rg-view", canvas = ".rg-view canvas";
    if (studio === "weapons") await seg(page, "Side view").click();
    else await page.getByRole("tab", { name: "Stats" }).click();
    // (the models' little pictures are drawn by then)
    await page.waitForTimeout(studio === "weapons" ? 800 : 4000);
    const first = await camera(page, view);
    await drag(page, canvas, 140);
    const turned = await settled(page, view);
    expect(apart(first, turned)).toBeGreaterThan(0.1);
    const n = await made(page);
    const same = async (what: string) => expect(apart(turned, await camera(page, view)), what).toBeLessThan(0.02);
    const num = page.getByRole("spinbutton", { name: studio === "weapons" ? "Damage (number)" : "Health (number)", exact: true }).first();
    await num.fill("77");
    // (the range plays the edit, then it's still again)
    await page.waitForTimeout(900);
    await page.locator(canvas).scrollIntoViewIfNeeded();
    await expect(page.locator(view)).toHaveAttribute("data-state", "idle", { timeout: 20_000 });
    await page.locator(canvas).scrollIntoViewIfNeeded();
    await same("an edit");
    const vp = page.viewportSize()!;
    await page.setViewportSize({ width: vp.width - 120, height: vp.height });
    await page.waitForTimeout(400);
    await page.setViewportSize(vp);
    await page.waitForTimeout(600);
    await same("resizing");
    await loseAndRestore(page, canvas);
    await page.waitForTimeout(1500);
    await same("a context given back");
    expect(await made(page)).toBe(n);
    await lose(page, canvas);
    await page.waitForTimeout(4500);
    expect(await made(page)).toBe(n + 1);
    await same("a context lost for good");
    await lose(page, canvas);
    await page.waitForTimeout(2500);
    await lose(page, canvas);
    await expect(page.locator(".rg-view")).toContainText("keeps stopping");
    const end = await made(page);
    await page.waitForTimeout(3000);
    expect(await made(page)).toBe(end);
    await page.getByRole("button", { name: "Try again" }).click();
    await expect(page.locator(canvas)).toBeVisible();
    await page.waitForTimeout(1500);
    await same("tried again");
  });
