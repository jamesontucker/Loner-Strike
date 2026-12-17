// Skin Studio (2.0): pick a weapon and model, recolor a texture (the Pink quick tint), recolor a part,
// use a picture, save and apply it to the (test) game, revert, then delete. Runs against the dev
// server's LS_TEST_GAME: use a copy of the game's models, never your own game (applying writes
// model files there). Screenshots at both window sizes land in test-results/.
import { expect, test, type Page } from "@playwright/test";

/** The saved skins (the top bar's Your skins opens them). */
async function skinsList(page: Page) {
  const b = page.getByRole("button", { name: /^Your skins/ });
  if ((await b.getAttribute("aria-expanded")) !== "true") await b.click();
  return page.getByRole("list", { name: "Saved skins" });
}
/** An action in a saved skin's ⋯ menu. */
async function skinMenu(page: Page, name: string, item: string | RegExp) {
  await page.getByRole("button", { name: `More for ${name}` }).click();
  await page.getByRole("menuitem", { name: item }).click();
}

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

async function noSideScroll(page: Page) {
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(wide, "no page wider than the window").toBeLessThanOrEqual(1);
}

test("Skin Studio: recolor, part fill, picture, save, apply and revert", async ({ page }) => {
  const problems: string[] = [];
  const NAME = `Test pink AK ${Date.now() % 100000}`;
  await open(page, problems);
  const shots = (n: string) => page.screenshot({ path: test.info().outputPath(`${n}.png`), fullPage: true });
  await page.waitForTimeout(800);
  await shots("1-opened");
  await noSideScroll(page);

  // the three models of the AK-47
  const models = page.getByRole("radiogroup", { name: "Model" }).or(page.getByRole("group", { name: "Model" }));
  await expect(models.getByText("First person")).toBeVisible();
  await expect(models.getByText("On the ground")).toBeVisible();

  // the Pink quick tint: the texture is marked changed and the preview gets the 8-bit result
  const big = page.locator(".sks-big img");
  const before = await big.getAttribute("src");
  await page.getByRole("group", { name: "Quick tint" }).getByRole("button", { name: "Pink" }).click();
  await expect(page.locator(".sks-tex .sks-changed")).toHaveCount(1);
  await expect.poll(async () => (await big.getAttribute("src")) !== before, { timeout: 15_000 }).toBe(true);
  await expect(page.locator(".sks-tex-head")).toContainText(/colors?/, { timeout: 15_000 });
  // the color really is pinker: red and blue above green on average
  const avg = await page.evaluate(async () => {
    const img = document.querySelector(".sks-big img") as HTMLImageElement;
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
  expect(avg[0]).toBeGreaterThan(avg[1]);
  expect(avg[2]).toBeGreaterThan(avg[1]);
  await page.waitForTimeout(600);
  await shots("2-pink");

  // recolor a part: click the big texture until a part is picked there, then Gold on it
  await page.locator(".sks-big").scrollIntoViewIfNeeded();
  const box = (await page.locator(".sks-big").boundingBox())!;
  const partControls = page.getByRole("group", { name: /^Recolor: / });
  for (const [fx, fy] of [[0.5, 0.5], [0.3, 0.4], [0.7, 0.6], [0.2, 0.2], [0.8, 0.8]]) {
    await page.mouse.click(box.x + box.width * fx, box.y + box.height * fy);
    if (await partControls.isVisible()) break;
  }
  await expect(partControls).toBeVisible();
  await partControls.getByRole("button", { name: "Gold" }).click();
  await expect(page.getByRole("listbox", { name: "Parts of this model" }).getByRole("option", { name: /\(recolored\)/ })).toHaveCount(1);

  // a picture, fitted to the texture
  const png = await page.evaluate(() => {
    const c = document.createElement("canvas");
    c.width = 300; c.height = 200;
    const x = c.getContext("2d")!;
    const g = x.createLinearGradient(0, 0, 300, 200);
    g.addColorStop(0, "#ff4fa8"); g.addColorStop(1, "#7a2cff");
    x.fillStyle = g;
    x.fillRect(0, 0, 300, 200);
    return c.toDataURL("image/png").split(",")[1];
  });
  await page.getByRole("tab", { name: "Picture" }).click();
  await page.locator('.sks-tools input[type="file"][aria-label="Use a picture…"]').setInputFiles({ name: "pink.png", mimeType: "image/png", buffer: Buffer.from(png, "base64") });
  await expect(page.getByRole("button", { name: "Back to the game's texture" })).toBeVisible();

  // same colors on all three models
  await page.getByRole("button", { name: "Same colors on In hands and On the ground" }).click();
  await expect(page.getByText(/Done: the same colors/)).toBeVisible({ timeout: 30_000 });
  await models.getByText("On the ground").click();
  await expect(page.locator(".sks-tex .sks-changed").first()).toBeVisible({ timeout: 15_000 });
  await models.getByText("First person").click();

  // save and apply to the game, then revert
  await page.getByLabel("Name").fill(NAME);
  await page.getByRole("button", { name: "Save and put in my game" }).click();
  await expect(page.getByText(new RegExp(`${NAME} is in your game|Applied, except`))).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".sks-status")).toHaveText("In your game");
  const saved = (await skinsList(page)).getByRole("listitem").filter({ hasText: NAME });
  await expect(saved.getByText(/\u00b7 In game$/)).toBeVisible();
  await page.waitForTimeout(400);
  await shots("3-applied");
  await noSideScroll(page);
  await saved.getByRole("button", { name: "Take out" }).click();
  await expect(page.getByText(/has its own look again/)).toBeVisible({ timeout: 20_000 });
  await expect(saved.getByText(/\u00b7 In game$/)).toHaveCount(0);

  // apply it from the list, open it to edit, then delete it
  await saved.getByRole("button", { name: "Put in game" }).click();
  await expect(saved.getByText(/\u00b7 In game$/)).toBeVisible({ timeout: 20_000 });
  await saved.locator(".sks-saved-open").click();
  await expect(page.getByLabel("Name")).toHaveValue(NAME);
  // (opening a skin closes Your skins once its pictures are read: after the name shows, against the real backend a moment later)
  await expect(page.getByRole("button", { name: /^Your skins/ })).toHaveAttribute("aria-expanded", "false", { timeout: 20_000 });
  await skinsList(page);
  await skinMenu(page, NAME, "Delete");
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete" }).click();
  await expect(saved).toHaveCount(0, { timeout: 20_000 });
  expect(problems).toEqual([]);
});

test("Skin Studio: Share makes a skin card with the 3D view's picture", async ({ page }) => {
  const problems: string[] = [];
  await open(page, problems);
  const posted: { template?: string; data?: Record<string, unknown>; images?: Record<string, string> }[] = [];
  page.on("request", (r) => {
    if (r.url().includes("/api/cards/render") && r.method() === "POST") posted.push(r.postDataJSON());
  });
  await page.waitForTimeout(800);
  await page.locator(".sks-share").getByRole("button", { name: "Share a card of this" }).click();
  await expect.poll(() => posted.length).toBeGreaterThan(0);
  const c = posted[0];
  expect(c.template).toBe("skin");
  expect(String(c.data?.kind)).toContain("skin");
  expect(c.data?.facts).toHaveLength(2);
  expect(Object.keys(c.data ?? {}).filter((k) => /^(ip|steamid|email|token|webhook|port)$/i.test(k))).toEqual([]);
  expect((c.images?.main ?? "").length).toBeGreaterThan(200);
  await expect(page.locator(".share-sheet")).toBeVisible();
  expect(problems).toEqual([]);
});
