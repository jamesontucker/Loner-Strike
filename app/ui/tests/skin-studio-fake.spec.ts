// Skin Studio in the app's own page with every request faked (skin-fakes.ts): no Rust side.
//   npx playwright test -c tests/bots.config.ts skin-studio-fake
// The 3D view only loads textures again when the design changes (not on the app's status checks,
// which re-render the page every 2 to 5 seconds); no joke or test controls are left on the page.
// LS_SHOTS=<folder>: also takes pictures (1440 and 1024). LS_TEST_GAME: a real game's models for
// the pictures (else a small made-up rifle).
import { expect, test, type Page } from "@playwright/test";
import { open, shot } from "./app-fakes";
import { offSurface, skinsAnswer } from "./skin-fakes";

type Win = { __texLoads: number };

/** Opens Skin Studio on the AK-47 (the game open: the app checks its state every 2 seconds). */
async function openStudio(page: Page, opts: { noParts?: boolean } = {}) {
  // (each texture the 3D view loads is an <img> that's never put on the page: counted here)
  await page.addInitScript(() => {
    const d = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, "src")!;
    (window as unknown as Win).__texLoads = 0;
    Object.defineProperty(HTMLImageElement.prototype, "src", {
      ...d,
      set(v: string) {
        if (!this.isConnected && typeof v === "string" && v.startsWith("data:image/png")) (window as unknown as Win).__texLoads++;
        d.set!.call(this, v);
      },
    });
    localStorage.setItem("ls.tools.tool", "skins");
  });
  const saved: Record<string, unknown>[] = [];
  const posts: [string, Record<string, unknown>][] = [];
  const r = await open(page, {
    section: "tools",
    game_open: true,
    posts,
    handle: (path, _post, body, query) => {
      const a = skinsAnswer(path, query, body as Record<string, unknown> | null, saved);
      // (an answer without the model's parts)
      if (opts.noParts && path === "/api/tools/skins/model" && a?.json) {
        const { parts: _, ...rest } = a.json as { parts?: unknown; textures: Record<string, unknown>[] };
        return { ...rest, textures: rest.textures.map(({ parts: __, ...t }) => t) };
      }
      return a ? a.bytes ?? a.json : undefined;
    },
  });
  await expect(page.getByRole("heading", { name: "Skin Studio", level: 2 })).toBeVisible({ timeout: 20_000 });
  await expect(page.getByRole("listbox", { name: "Textures" }).getByRole("option").first()).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".sks-view canvas")).toBeVisible({ timeout: 20_000 });
  return { ...r, posts };
}

const loads = (page: Page) => page.evaluate(() => (window as unknown as Win).__texLoads);

test("Skin Studio: the 3D view doesn't reload on the app's status checks, only when the design changes", async ({ page }) => {
  test.setTimeout(60_000);
  const { errors } = await openStudio(page);
  await page.waitForTimeout(1500);
  await shot(page, "skins-opened");
  const settled = await loads(page);
  expect(settled, "the model's textures loaded").toBeGreaterThan(0);

  // several status checks re-render the page: no texture loads again
  await page.waitForTimeout(7000);
  expect(await loads(page), "no texture loaded again without a change").toBe(settled);

  // a change to the picked texture loads that texture again, not the model's others
  await page.locator(".sks-slider").filter({ hasText: "Hue" }).locator("input[type=range]").fill("90");
  await expect.poll(() => loads(page), { timeout: 10_000 }).toBeGreaterThan(settled);
  await page.waitForTimeout(1500);
  const after = await loads(page);
  expect(after - settled, "only the changed texture (live, then 8-bit)").toBeLessThanOrEqual(2);
  await page.waitForTimeout(5000);
  expect(await loads(page), "quiet again after the change").toBe(after);
  await shot(page, "skins-changed");
  expect(errors).toEqual([]);
});

test("Skin Studio: no joke or test controls; quick tints are ordinary colors", async ({ page }) => {
  await openStudio(page);
  // (pink is one quick tint among the others, not a button of its own or the page's theme)
  await expect(page.getByRole("button", { name: /make it pink/i })).toHaveCount(0);
  await expect(page.locator(".tools-head")).not.toContainText(/pink/i);
  await expect(page.getByPlaceholder(/pink/i)).toHaveCount(0);
  await expect(page.getByPlaceholder("My AK-47")).toBeVisible();
  const quick = page.getByRole("group", { name: "Quick tint" }).getByRole("button");
  await expect(quick).toHaveCount(8);
  // a quick tint changes the texture and shows as picked; the tint's color picker follows it
  await page.getByRole("button", { name: "Olive drab" }).click();
  await expect(page.locator(".sks-tex .sks-changed")).toHaveCount(1);
  await expect(page.getByRole("button", { name: "Olive drab" })).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByLabel("Tint color")).toHaveValue("#6b7a3a");
  // a new text sticker doesn't say the app's name
  await page.getByRole("tab", { name: /Stickers/ }).click();
  await page.getByRole("button", { name: "Add text" }).click();
  await expect(page.getByRole("textbox", { name: "Text" })).toHaveValue("YOUR TEXT");
  await shot(page, "skins-quick-tint");
});

test("Skin Studio: another weapon starts a new skin (never saves over the open one); a weapon opens on its own texture, not the gloves", async ({ page }) => {
  const { posts } = await openStudio(page);
  // the AK's first-person model opens on the gun, not the hands
  await expect(page.locator(".sks-tex-head h3")).not.toHaveText(/glove|finger|hand|skin/i);
  await page.getByRole("button", { name: "Olive drab" }).click();
  await page.getByPlaceholder("My AK-47").fill("Olive AK");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/tools/skins/save").length).toBe(1);
  await expect(page.locator(".sks-status")).toHaveText("Saved");
  await page.getByRole("button", { name: /^Your skins \(1\)/ }).click();
  await expect(page.getByRole("list", { name: "Saved skins" })).toContainText("Olive AK");

  // a player model: a new skin, empty name, nothing changed yet
  await page.getByRole("group", { name: "Skin for" }).getByRole("button", { name: "Player models" }).click();
  await expect(page.getByRole("combobox", { name: "Weapon or model" })).toHaveValue("player:gign");
  await expect(page.getByPlaceholder(/GIGN/)).toHaveValue("");
  await expect(page.locator(".sks-tools")).toContainText("0 textures changed");
  await page.getByRole("button", { name: "Navy" }).click();
  await page.getByPlaceholder(/GIGN/).fill("Navy GIGN");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/tools/skins/save").length).toBe(2);
  const second = posts.filter(([p]) => p === "/api/tools/skins/save")[1][1];
  expect(second.id, "a new skin, not the AK's id").toBeUndefined();
  expect(second.weapon).toBe("player:gign");

  // unsaved changes: switching asks first, and No keeps them
  await page.getByRole("button", { name: "Black" }).click();
  await page.getByRole("group", { name: "Skin for" }).getByRole("button", { name: "Hands" }).click();
  await expect(page.getByRole("alertdialog")).toContainText("aren't saved");
  await page.getByRole("alertdialog").getByRole("button", { name: "Cancel" }).click();
  await expect(page.getByRole("combobox", { name: "Weapon or model" })).toHaveValue("player:gign");
  await expect(page.getByPlaceholder(/GIGN/)).toHaveValue("Navy GIGN");
});

test("Skin Studio: In game (first person) and 360 views", async ({ page }) => {
  await openStudio(page);
  const views = page.getByRole("group", { name: "View" });
  // a view model opens as in the game: the window's shape and the crosshair
  await expect(views.getByRole("button", { name: "In game (first person)" })).toHaveAttribute("aria-pressed", "true");
  await expect(page.locator(".sks-view.sks-fp .sks-crosshair")).toBeVisible();
  await expect(page.locator(".sks-view canvas")).toBeVisible();
  const box = await page.locator(".sks-view").boundingBox();
  expect(Math.abs(box!.width / box!.height - 16 / 9)).toBeLessThan(0.03);
  // 360: turn round it, no crosshair
  await views.getByRole("button", { name: "360 view" }).click();
  await expect(page.locator(".sks-crosshair")).toHaveCount(0);
  await expect(page.getByText("Drag to turn, right-drag to move, scroll to zoom.")).toBeVisible();
  // other models only turn round (and the choice stays for the session)
  await page.getByRole("group", { name: "Model" }).getByRole("button", { name: "On the ground" }).click();
  await expect(views).toHaveCount(0);
  await expect(page.locator(".sks-view canvas")).toBeVisible();
  await page.getByRole("group", { name: "Model" }).getByRole("button", { name: "First person" }).click();
  await expect(views.getByRole("button", { name: "360 view" })).toHaveAttribute("aria-pressed", "true");
});

test("Skin Studio: a sticker dragged in the In game view lands on the model's own surface", async ({ page }) => {
  const { posts } = await openStudio(page);
  await page.getByRole("tab", { name: /Stickers/ }).click();
  await page.getByRole("button", { name: "Add text" }).click();
  await expect(page.getByRole("textbox", { name: "Text" })).toBeVisible();
  // drag over the gun in the mirrored, posed first-person view (the lower right of the view)
  await page.locator(".sks-view").scrollIntoViewIfNeeded();
  const box = (await page.locator(".sks-view canvas").boundingBox())!;
  const hits: [number, number, number][] = [];
  for (const [fx, fy] of [[0.72, 0.8], [0.8, 0.75], [0.62, 0.9], [0.4, 0.9]]) {
    const before = posts.filter(([p]) => p === "/api/tools/skins/decals").length;
    await page.mouse.move(box.x + box.width * fx, box.y + box.height * fy);
    await page.mouse.down();
    await page.mouse.up();
    const sent = await expect.poll(() => posts.filter(([p]) => p === "/api/tools/skins/decals").length, { timeout: 3000 }).toBeGreaterThan(before).then(() => true, () => false);
    if (!sent) continue;
    const last = posts.filter(([p]) => p === "/api/tools/skins/decals").at(-1)![1] as { path: string; layers: { point: [number, number, number] }[] };
    hits.push(last.layers.at(-1)!.point);
    expect(offSurface(last.path, last.layers.at(-1)!.point), "on the model as made, not where the posed view shows it").toBeLessThan(0.6);
  }
  expect(hits.length, "some drags landed on the gun").toBeGreaterThan(0);
});

// A model whose parts aren't known (an older app answer, a model nothing could be named on): the
// texture picture still shows, and the parts box says so.
test("Skin Studio: the texture picture shows without parts", async ({ page }) => {
  await openStudio(page, { noParts: true });
  await expect(page.locator(".sks-big img")).toBeVisible();
  await expect(page.locator(".sks-big-plain")).toHaveCount(1);
  await expect(page.getByText(/couldn.t find this model.s parts/)).toBeVisible();
  await page.locator(".sks-big").click({ position: { x: 20, y: 10 } });
  await expect(page.getByRole("group", { name: /^Recolor: / })).toHaveCount(0);
});

// The first-time walkthrough in pictures (LS_SHOTS only): open, pick, design, stickers, save, the
// saved skin's actions, a player model and the hands.
test("Skin Studio walkthrough pictures", async ({ page }) => {
  test.skip(!process.env.LS_SHOTS, "pictures only");
  test.setTimeout(90_000);
  await openStudio(page);
  await page.waitForTimeout(1200);
  await shot(page, "walk-1-open");
  const view = (n: string) => page.locator(".sks-view").screenshot({ path: `${process.env.LS_SHOTS}/${n}-${page.viewportSize()!.width}.png` });
  await view("view-fp");
  // the two views: as in the game (first person), and 360 (any side, any model)
  await page.getByRole("group", { name: "View" }).getByRole("button", { name: "360 view" }).click();
  await page.waitForTimeout(800);
  await shot(page, "walk-1b-360");
  await view("view-360-v");
  await page.getByRole("group", { name: "Model" }).getByRole("button", { name: "On the ground" }).click();
  await page.waitForTimeout(1200);
  await shot(page, "walk-1c-ground-360");
  await view("view-360-w");
  await page.getByRole("group", { name: "Model" }).getByRole("button", { name: "First person" }).click();
  await page.getByRole("group", { name: "View" }).getByRole("button", { name: "In game (first person)" }).click();
  await page.waitForTimeout(1200);
  // a tint on the texture, then a part picked on the texture picture and recolored
  await page.getByRole("group", { name: "Quick tint" }).getByRole("button", { name: "Desert tan" }).click();
  await expect(page.locator(".sks-big img")).toBeVisible();
  await page.locator(".sks-big").click({ position: { x: 30, y: 20 } });
  const part = page.getByRole("group", { name: /^Recolor: / });
  await expect(part).toBeVisible();
  await part.getByRole("button", { name: "Olive drab" }).click();
  await expect(part.locator(".sks-partctl-head .muted")).toHaveText("Tinted");
  await page.waitForTimeout(800);
  await shot(page, "walk-2-tint-and-part");
  await page.getByRole("tab", { name: "Picture" }).click();
  await page.waitForTimeout(300);
  await shot(page, "walk-2b-picture-tab");
  await page.getByRole("tab", { name: /Stickers/ }).click();
  await page.getByRole("button", { name: "Add text" }).click();
  await page.waitForTimeout(800);
  await shot(page, "walk-3-sticker");
  await page.getByPlaceholder("My AK-47").fill("Desert AK");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await page.waitForTimeout(800);
  await shot(page, "walk-4-saved");
  await page.getByRole("button", { name: /^Your skins/ }).click();
  await page.waitForTimeout(300);
  await shot(page, "walk-4b-your-skins");
  await page.getByRole("button", { name: "More for Desert AK" }).click();
  await page.waitForTimeout(200);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/walk-4c-skin-menu-${page.viewportSize()!.width}.png` });
  await page.getByRole("menuitem", { name: /Send to my server/ }).click();
  await page.waitForTimeout(400);
  await shot(page, "walk-5-servers");
  await page.getByRole("group", { name: "Skin for" }).getByRole("button", { name: "Player models" }).click();
  await page.waitForTimeout(1500);
  await shot(page, "walk-6-player");
  await page.getByRole("group", { name: "Skin for" }).getByRole("button", { name: "Hands" }).click();
  await page.waitForTimeout(1500);
  await shot(page, "walk-7-hands");
});

// The layout at the window sizes people use (LS_SHOTS only): what fits on the first screen.
test("Skin Studio layout pictures", async ({ page }) => {
  test.skip(!process.env.LS_SHOTS || test.info().project.name !== "large", "pictures only");
  test.setTimeout(120_000);
  await openStudio(page);
  // a saved skin, so the list has one
  await page.getByRole("button", { name: "Desert tan" }).click();
  await page.getByPlaceholder("My AK-47").fill("Desert AK");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.locator(".sks-status")).toHaveText("Saved");
  await page.getByRole("button", { name: "Olive drab" }).click();
  const sizes: [string, number, number][] = [["1440", 1440, 900], ["1280", 1280, 720], ["1024", 1024, 680], ["deck", 1280, 800]];
  for (const [n, w, h] of sizes) {
    await page.setViewportSize({ width: w, height: h });
    await page.waitForTimeout(900);
    await page.evaluate(() => document.querySelectorAll("*").forEach((e) => e.scrollTop && (e.scrollTop = 0)));
    await page.screenshot({ path: `${process.env.LS_SHOTS}/lay-${n}-a-open.png` });
    await page.getByRole("button", { name: /^Your skins/ }).click();
    await page.waitForTimeout(300);
    await page.getByRole("button", { name: "More for Desert AK" }).click();
    await page.waitForTimeout(200);
    await page.screenshot({ path: `${process.env.LS_SHOTS}/lay-${n}-b-skins.png` });
    await page.keyboard.press("Escape");
    await page.getByRole("button", { name: /^Your skins/ }).click();
    await page.getByRole("tab", { name: /Stickers/ }).click();
    if (n === "1440") await page.getByRole("button", { name: "Add text" }).click();
    await page.waitForTimeout(500);
    await page.screenshot({ path: `${process.env.LS_SHOTS}/lay-${n}-c-stickers.png`, fullPage: false });
    await page.getByRole("tab", { name: "Picture" }).click();
    await page.getByRole("group", { name: "View" }).getByRole("button", { name: "360 view" }).click();
    await page.waitForTimeout(700);
    await page.screenshot({ path: `${process.env.LS_SHOTS}/lay-${n}-d-picture-360.png` });
    await page.getByRole("tab", { name: "Color" }).click();
    await page.getByRole("group", { name: "View" }).getByRole("button", { name: "In game (first person)" }).click();
    await page.setViewportSize({ width: w, height: 1700 });
    await page.waitForTimeout(500);
    await page.screenshot({ path: `${process.env.LS_SHOTS}/lay-${n}-e-tall.png` });
  }
});
