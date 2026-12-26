// Skin Studio (review 4, U-027 and U-082) in the app's own page with every request faked (skin-fakes.ts):
//   npx playwright test -c tests/creator-tools.config.ts skin-reopen-look
// - a saved skin keeps each texture's look (its colors and part recolors) in the file, so it opens
//   again with them changeable: Clear takes a part's recolor off, and the same slider again doesn't
//   go on top of the baked colors;
// - an older skin without looks opens as before, with a note saying its colors are baked in;
// - a part that isn't recolored shows nothing as picked (no mode, a plain "Custom…", Strength "–").
// LS_SHOTS=<folder>: also saves pictures.
import { expect, test, type Page } from "@playwright/test";
import { open } from "./app-fakes";
import { modelTextures, pngUrl, skinsAnswer } from "./skin-fakes";

type Body = Record<string, unknown>;

async function openStudio(page: Page, files: Record<string, Body>) {
  await page.addInitScript(() => localStorage.setItem("ls.tools.tool", "skins"));
  // (the skins already saved, as the list shows them)
  const saved: Body[] = Object.entries(files).map(([id, f]) => ({ id, name: f.name, weapon: f.weapon, created: 1, applied: false, textures: 1 }));
  const posts: [string, Body][] = [];
  const r = await open(page, {
    section: "tools",
    game_open: true,
    posts,
    handle: (path, _post, body, query) => {
      // (the skin file as saved, read back as the app does)
      if (path === "/api/tools/skins/get") return files[query.get("id") ?? ""] ?? { error: "no such skin" };
      const a = skinsAnswer(path, query, body as Body | null, saved);
      if (path === "/api/tools/skins/save" && a?.json) files[(a.json as { id: string }).id] = { ...(body as Body), id: (a.json as { id: string }).id };
      return a ? a.bytes ?? a.json : undefined;
    },
  });
  await expect(page.getByRole("heading", { name: "Skin Studio", level: 2 })).toBeVisible({ timeout: 20_000 });
  await expect(page.getByRole("listbox", { name: "Textures" }).getByRole("option").first()).toBeVisible({ timeout: 20_000 });
  return { ...r, posts, saved };
}

const shot = async (page: Page, name: string) => {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(500);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/${test.info().project.name}-${name}.png`, fullPage: true });
};
const partList = (page: Page) => page.getByRole("listbox", { name: "Parts of this model" });
const controls = (page: Page) => page.getByRole("group", { name: /^Recolor: / });
const state = (page: Page) => controls(page).locator(".sks-partctl-head .muted");
const slider = (page: Page, name: string) => page.locator(".sks-tools .sks-slider").filter({ hasText: new RegExp(`^${name}`) });

/** The magazine texture's thumbnail, averaged (red, green, blue). */
async function magazineColor(page: Page) {
  return page.evaluate(async () => {
    const img = [...document.querySelectorAll(".sks-tex")].find((b) => /magazine/.test(b.textContent ?? ""))!.querySelector("img")!;
    await img.decode();
    const c = document.createElement("canvas");
    c.width = img.naturalWidth;
    c.height = img.naturalHeight;
    const x = c.getContext("2d")!;
    x.drawImage(img, 0, 0);
    const d = x.getImageData(0, 0, c.width, c.height).data;
    const s = [0, 0, 0];
    for (let i = 0; i < d.length; i += 4) (s[0] += d[i]), (s[1] += d[i + 1]), (s[2] += d[i + 2]);
    return s.map((v) => v / (d.length / 4));
  });
}
const near = (a: number[], b: number[], by = 4) => a.every((v, i) => Math.abs(v - b[i]) <= by);

async function openSaved(page: Page, name: string) {
  const b = page.getByRole("button", { name: /^Your skins/ });
  if ((await b.getAttribute("aria-expanded")) !== "true") await b.click();
  await page.getByRole("list", { name: "Saved skins" }).getByRole("listitem").filter({ hasText: name }).locator(".sks-saved-open").click();
  await expect(page.getByLabel("Name")).toHaveValue(name);
}

test("a part not recolored yet shows nothing picked; a color starts it", async ({ page }) => {
  const { errors } = await openStudio(page, {});
  await partList(page).getByRole("option", { name: "Magazine" }).click();
  await expect(state(page)).toHaveText("Its own color");
  // no mode, no color, no strength looks applied
  await expect(controls(page).getByRole("group", { name: "How" }).locator('button[aria-pressed="true"]')).toHaveCount(0);
  await expect(controls(page).locator('.sks-swatch[aria-pressed="true"]')).toHaveCount(0);
  await expect(controls(page).getByText("Custom…")).toBeVisible();
  const strength = controls(page).locator("label", { hasText: "Strength" });
  await expect(strength.locator('input[type="range"]')).toBeDisabled();
  await expect(strength.locator(".nsl-input")).toHaveValue("");
  await expect(controls(page)).toContainText("Pick a color or mode to recolor this part.");
  await shot(page, "part-unrecolored");
  // a color picked: tinted at full strength (Save has something to save)
  await controls(page).getByRole("button", { name: "Olive drab" }).click();
  await expect(state(page)).toHaveText("Tinted");
  await expect(controls(page).getByRole("group", { name: "How" }).getByRole("button", { name: "Tint", exact: true })).toHaveAttribute("aria-pressed", "true");
  await expect(strength.locator('input[type="range"]')).toBeEnabled();
  await expect(strength.locator(".nsl-input")).toHaveValue("100");
  await expect(controls(page).getByText("Custom…")).toHaveCount(0);
  await expect(controls(page).getByLabel("Color for Magazine")).toHaveValue("#6b7a3a");
  await shot(page, "part-tinted");
  // Clear: back to nothing picked
  await controls(page).getByRole("button", { name: "Take the recolor off Magazine" }).click();
  await expect(controls(page).getByText("Custom…")).toBeVisible();
  // the Custom… picker starts a recolor too (a Hue last used doesn't apply: it takes no color)
  await controls(page).getByRole("group", { name: "How" }).getByRole("button", { name: "Hue", exact: true }).click();
  await expect(state(page)).toHaveText(/^Hue/);
  await controls(page).getByRole("button", { name: "Take the recolor off Magazine" }).click();
  // (the same picker stays when the recolor starts: one a player has open isn't closed under them)
  await controls(page).getByLabel("Color for Magazine").evaluate((e) => ((e as HTMLInputElement).dataset.kept = "1"));
  await controls(page).getByLabel("Color for Magazine").fill("#b3202a");
  await expect(state(page)).toHaveText("Tinted");
  await expect(controls(page).getByLabel("Color for Magazine")).toHaveAttribute("data-kept", "1");
  expect(errors).toEqual([]);
});

test("a saved skin opens again with its recolors changeable, not baked in", async ({ page }) => {
  test.setTimeout(60_000);
  const files: Record<string, Body> = {};
  const { errors, posts } = await openStudio(page, files);
  const plain = await magazineColor(page);
  // the magazine tinted pink (a part recolor), and the texture brighter
  await partList(page).getByRole("option", { name: "Magazine" }).click();
  await controls(page).getByRole("button", { name: "Pink" }).click();
  await expect(state(page)).toHaveText("Tinted");
  await slider(page, "Brightness").locator("input[type=range]").fill("40");
  await expect.poll(async () => near(await magazineColor(page), plain), { timeout: 10_000 }).toBe(false);
  await page.waitForTimeout(600);
  const made = await magazineColor(page);
  await page.getByLabel("Name").fill("Pink mag");
  // (once saved, the page forgets its recovery copy; that answer is in before the reload below,
  // which WebKit would otherwise report as a page error, "... discard due to access control checks")
  const discarded = page.waitForResponse((r) => new URL(r.url()).pathname === "/api/tools/drafts/skins/discard");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.locator(".sks-status")).toHaveText("Saved");
  // the file keeps the look: the part by its id, the texture's own sliders
  const sent = posts.filter(([p]) => p === "/api/tools/skins/save").pop()![1] as { models: { textures: { name: string; look?: { brightness: number; fills: { part: string; mode: string }[] } }[] }[] };
  const mag = sent.models[0].textures.find((t) => t.name === "magazine.bmp")!;
  expect(mag.look?.brightness).toBe(40);
  expect(mag.look?.fills.map((f) => [f.part, f.mode])).toEqual([["magazine", "tint"]]);

  // opened again in a new session, the recovery copy gone
  expect((await discarded).ok()).toBe(true);
  await page.reload();
  await expect(page.getByRole("listbox", { name: "Textures" }).getByRole("option").first()).toBeVisible({ timeout: 20_000 });
  await openSaved(page, "Pink mag");
  await partList(page).getByRole("option", { name: /Magazine/ }).click();
  await expect(state(page)).toHaveText("Tinted");
  await expect(partList(page).getByRole("option", { name: /Magazine/ })).toContainText("(recolored)");
  await expect(slider(page, "Brightness").locator(".nsl-input")).toHaveValue("40");
  await expect(page.locator(".sks-baked")).toHaveCount(0);
  await expect.poll(async () => near(await magazineColor(page), made), { timeout: 10_000 }).toBe(true);
  await shot(page, "reopened");
  // the same brightness set again: the same texture, not brighter on top of the baked one
  await slider(page, "Brightness").locator("input[type=range]").fill("39");
  await slider(page, "Brightness").locator("input[type=range]").fill("40");
  await page.waitForTimeout(800);
  expect(near(await magazineColor(page), made), "no stacking").toBe(true);
  // Clear and Brightness 0: the game's own texture again
  await controls(page).getByRole("button", { name: "Take the recolor off Magazine" }).click();
  await expect(state(page)).toHaveText("Its own color");
  await slider(page, "Brightness").locator("input[type=range]").fill("0");
  await expect.poll(async () => near(await magazineColor(page), plain), { timeout: 10_000 }).toBe(true);
  await expect(page.locator(".sks-tex .sks-changed")).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("a skin saved before looks were kept opens as before, with a note", async ({ page }) => {
  // (a 1.x / early 2.0 file: the textures' PNGs only; the magazine's index and size as the model
  // answered has them: the made-up one, or the game's own v_ak47.mdl when LS_TEST_GAME is set)
  const mag = modelTextures("models/v_ak47.mdl").textures.find((t) => /^magazine/i.test(t.name))!;
  const png = pngUrl(mag.width, mag.height, new Uint8Array(mag.width * mag.height * 4).map((_, i) => (i % 4 === 3 ? 255 : i % 4 === 0 ? 200 : 60)));
  const files: Record<string, Body> = {
    old1: { id: "old1", name: "Old red mag", weapon: "ak47", dither: true, models: [{ slot: "v", path: "models/v_ak47.mdl", textures: [{ index: mag.index, name: mag.name, width: mag.width, height: mag.height, masked: false, png }], layers: [] }] },
  };
  const { errors } = await openStudio(page, files);
  await openSaved(page, "Old red mag");
  await partList(page).getByRole("option", { name: "Magazine" }).click();
  await expect(page.locator(".sks-baked")).toHaveText("This skin was saved before recolors could be edited. Its colors are baked in; use Reset this texture to start this texture over.");
  await expect(state(page)).toHaveText("Its own color");
  await shot(page, "old-skin-note");
  // Reset this texture: the game's own look, and the note goes with it
  await page.getByRole("button", { name: "Reset this texture" }).click();
  await expect(page.locator(".sks-baked")).toHaveCount(0);
  expect(errors).toEqual([]);
});
