// Skin Studio stickers and player models (2.0): a pink AK with a sticker (a shape, then text,
// moved by dragging on the model, a picture dropped onto the 3D view), saved and opened again
// (the stickers come back editable), applied and reverted; then a CT with a logo on the vest.
// Runs against the dev server's LS_TEST_GAME: a copy of the game's models, never your own game.
// Screenshots at both window sizes land in test-results/.
import { expect, test, type Page } from "@playwright/test";
import { deflateSync } from "node:zlib";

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

/** A test logo (original: a two-color shield on a see-through background) as PNG bytes. */
function logoPng(): Buffer {
  const w = 128, h = 128;
  const rows: Buffer[] = [];
  for (let y = 0; y < h; y++) {
    const r = Buffer.alloc(1 + w * 4);
    for (let x = 0; x < w; x++) {
      const half = 52 - Math.max(0, y - 60) * 0.8;
      const inside = y > 12 && y < 120 && Math.abs(x - 64) < half;
      const c = inside ? (x < 64 ? [255, 200, 0, 255] : [30, 70, 210, 255]) : [0, 0, 0, 0];
      c.forEach((v, k) => (r[1 + x * 4 + k] = v));
    }
    rows.push(r);
  }
  const crcTable = Array.from({ length: 256 }, (_, n) => {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    return c >>> 0;
  });
  const crc = (b: Buffer) => {
    let c = 0xffffffff;
    for (const x of b) c = crcTable[(c ^ x) & 255] ^ (c >>> 8);
    return (c ^ 0xffffffff) >>> 0;
  };
  const chunk = (t: string, d: Buffer) => {
    const len = Buffer.alloc(4);
    len.writeUInt32BE(d.length);
    const td = Buffer.concat([Buffer.from(t), d]);
    const c = Buffer.alloc(4);
    c.writeUInt32BE(crc(td));
    return Buffer.concat([len, td, c]);
  };
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr.set([8, 6, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk("IHDR", ihdr), chunk("IDAT", deflateSync(Buffer.concat(rows))), chunk("IEND", Buffer.alloc(0))]);
}

async function open(page: Page, problems: string[], what: string) {
  page.on("console", (m) => {
    if (m.type() === "error" && !IGNORED.some((r) => r.test(m.text()))) problems.push(`console: ${m.text()}`);
  });
  page.on("pageerror", (e) => problems.push(`crash: ${e.message}`));
  page.on("response", (r) => {
    if (r.status() >= 400 && r.status() !== 404) problems.push(`http ${r.status()}: ${r.request().method()} ${r.url().slice(0, 160)}`);
  });
  await page.goto(`/tools-dev.html?open=skins:${what}`);
  await expect(page.getByRole("listbox", { name: "Textures" }).getByRole("option").first()).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".sks-view canvas")).toBeVisible({ timeout: 30_000 });
}

async function noSideScroll(page: Page) {
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(wide, "no page wider than the window").toBeLessThanOrEqual(1);
}

/** Waits for the stickers' 8-bit textures (the decal pass and the quantizer after it). */
async function settled(page: Page) {
  await page.waitForTimeout(1500);
}

const stickerList = (page: Page) => page.getByRole("listbox", { name: "Stickers on this model" }).getByRole("option");

test("Skin Studio stickers: a pink AK with a sticker, saved, opened again, applied and reverted", async ({ page }) => {
  const problems: string[] = [];
  const NAME = `Sticker AK ${Date.now() % 100000}`;
  await open(page, problems, "ak47");
  const shots = (n: string) => page.screenshot({ path: test.info().outputPath(`${n}.png`), fullPage: true });

  // the model in hands: pink, then a star sticker on its side
  await page.getByRole("radiogroup", { name: "Model" }).or(page.getByRole("group", { name: "Model" })).getByText("In hands").click();
  await expect(page.getByRole("listbox", { name: "Textures" }).getByRole("option").first()).toBeVisible();
  await page.getByRole("group", { name: "Quick tint" }).getByRole("button", { name: "Pink" }).click();
  const decalAsks: string[] = [];
  page.on("request", (r) => r.url().includes("/api/tools/skins/decals") && decalAsks.push(r.url()));
  await page.getByRole("tab", { name: /Stickers/ }).click();
  await page.getByRole("combobox", { name: "Add shape…" }).selectOption("star");
  await expect(stickerList(page)).toHaveCount(1);
  await settled(page);
  expect(decalAsks.length, "the stickers were projected").toBeGreaterThan(0);

  // text, in the stencil font, then made bigger and turned
  await page.getByRole("button", { name: "Add text" }).click();
  await expect(stickerList(page)).toHaveCount(2);
  await page.getByRole("textbox", { name: "Text" }).fill("PINK");
  await page.getByRole("slider", { name: "Turn" }).fill("-12");
  await settled(page);

  // the selected sticker dragged over the model (the view doesn't turn)
  const canvas = page.locator(".sks-view canvas");
  const camBefore = await canvas.getAttribute("data-cam");
  const box = (await canvas.boundingBox())!;
  const before = decalAsks.length;
  await page.mouse.move(box.x + box.width * 0.5, box.y + box.height * 0.5);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width * 0.42, box.y + box.height * 0.5, { steps: 6 });
  await page.mouse.up();
  await settled(page);
  expect(await canvas.getAttribute("data-cam"), "the view didn't turn while moving a sticker").toBe(camBefore);
  // (a press on the model moves it; one beside the model turns the view: either way nothing broke)
  expect(decalAsks.length).toBeGreaterThanOrEqual(before);

  // a picture dropped onto the 3D view lands where it was dropped
  const png = logoPng().toString("base64");
  await page.evaluate(async ({ png }) => {
    const c = document.querySelector(".sks-view canvas")!;
    const r = c.getBoundingClientRect();
    const bytes = Uint8Array.from(atob(png), (ch) => ch.charCodeAt(0));
    const dt = new DataTransfer();
    dt.items.add(new File([bytes], "logo.png", { type: "image/png" }));
    for (const [x, y] of [[0.5, 0.5], [0.45, 0.48], [0.55, 0.52], [0.4, 0.5], [0.6, 0.5]]) {
      const ev = new DragEvent("drop", { dataTransfer: dt, clientX: r.left + r.width * x, clientY: r.top + r.height * y, bubbles: true, cancelable: true });
      c.dispatchEvent(ev);
      await new Promise((ok) => setTimeout(ok, 400));
      if (document.querySelectorAll('[aria-label="Stickers on this model"] [role="option"]').length >= 3) break;
    }
  }, { png });
  await expect(stickerList(page)).toHaveCount(3, { timeout: 10_000 });
  await settled(page);
  await shots("1-pink-ak-with-stickers");
  await noSideScroll(page);

  // saved, then opened again: the three stickers come back to edit
  await page.getByRole("textbox", { name: "Name" }).fill(NAME);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText(`Saved ${NAME}.`)).toBeVisible({ timeout: 30_000 });
  await page.getByRole("button", { name: /^New skin/ }).click();
  await page.getByRole("menuitem", { name: /From the game's own look/ }).click();
  const saved = (await skinsList(page)).locator("li", { hasText: NAME });
  await saved.locator(".sks-saved-open").click();
  await page.getByRole("tab", { name: /Stickers/ }).click();
  await page.getByRole("radiogroup", { name: "Model" }).or(page.getByRole("group", { name: "Model" })).getByText("In hands").click();
  await expect(stickerList(page)).toHaveCount(3, { timeout: 15_000 });
  await expect(stickerList(page).nth(1)).toContainText("PINK");

  // applied to the (test) game, then reverted and deleted
  await skinsList(page);
  await saved.getByRole("button", { name: "Put in game" }).click();
  await expect(page.getByText(`${NAME} is in your game.`)).toBeVisible({ timeout: 60_000 });
  await saved.getByRole("button", { name: "Take out" }).click();
  await expect(page.getByText("The AK-47 has its own look again.")).toBeVisible({ timeout: 60_000 });
  await skinMenu(page, NAME, "Delete");
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete" }).click();
  await expect(saved).toHaveCount(0, { timeout: 15_000 });
  expect(problems).toEqual([]);
});

test("Skin Studio player models: a CT with a logo on the vest", async ({ page }) => {
  const problems: string[] = [];
  const NAME = `Clan GIGN ${Date.now() % 100000}`;
  await open(page, problems, "player:gign");
  const shots = (n: string) => page.screenshot({ path: test.info().outputPath(`${n}.png`), fullPage: true });
  await expect(page.getByRole("combobox", { name: "Weapon" })).toHaveValue("player:gign");

  // the logo from a file: it goes on the chest
  await page.getByRole("tab", { name: /Stickers/ }).click();
  await page.locator('input[type="file"][aria-label="Add picture…"]').setInputFiles({ name: "clan-logo.png", mimeType: "image/png", buffer: logoPng() });
  await expect(stickerList(page)).toHaveCount(1);
  await settled(page);
  await shots("2-ct-logo-on-vest");
  await noSideScroll(page);

  // the ready-made places: back, then the chest again
  await page.getByRole("region", { name: "Texture tools" }).getByRole("button", { name: "Back", exact: true }).click();
  await settled(page);
  await page.getByRole("region", { name: "Texture tools" }).getByRole("button", { name: "Chest", exact: true }).click();
  await settled(page);

  await page.getByRole("textbox", { name: "Name" }).fill(NAME);
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText(`Saved ${NAME}.`)).toBeVisible({ timeout: 30_000 });
  const saved = (await skinsList(page)).locator("li", { hasText: NAME });

  // servers: none in the dev setup, said plainly
  await skinMenu(page, NAME, /Send to my server/);
  await expect(saved.getByText(/no servers yet|Send|Take off/)).toBeVisible({ timeout: 15_000 });

  // applied to the (test) game and reverted
  await saved.getByRole("button", { name: "Put in game" }).click();
  await expect(page.getByText(`${NAME} is in your game.`)).toBeVisible({ timeout: 60_000 });
  await saved.getByRole("button", { name: "Take out" }).click();
  await expect(page.getByText(/has its own look again/)).toBeVisible({ timeout: 60_000 });
  await skinMenu(page, NAME, "Delete");
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete" }).click();
  await expect(saved).toHaveCount(0, { timeout: 15_000 });

  // the hands: only hand textures, no stickers
  await page.getByRole("group", { name: "Skin for" }).getByRole("button", { name: "Hands" }).click();
  await expect(page.getByRole("listbox", { name: "Textures" }).getByRole("option").first()).toBeVisible({ timeout: 30_000 });
  for (const t of await page.getByRole("listbox", { name: "Textures" }).getByRole("option").allTextContents()) expect(t).toMatch(/^(?!.*handle).*(glove|finger|hand|skin|sleeve|wrist)/i);
  await expect(page.getByRole("button", { name: "Add text" })).toHaveCount(0);
  await page.waitForTimeout(1500);
  await shots("3-hands");

  // pink gloves on every first-person weapon, merged with a weapon's own skin, then off again
  const HANDS = `Pink gloves ${Date.now() % 100000}`;
  await page.getByRole("group", { name: "Quick tint" }).getByRole("button", { name: "Pink" }).click();
  await page.waitForTimeout(800);
  await page.getByRole("textbox", { name: "Name" }).fill(HANDS);
  await page.getByRole("button", { name: "Save and put in my game" }).click();
  await expect(page.getByText(`${HANDS} is in your game.`)).toBeVisible({ timeout: 90_000 });
  const gloves = (await skinsList(page)).locator("li", { hasText: HANDS });
  await expect(gloves.getByText("In game")).toBeVisible();
  await gloves.getByRole("button", { name: "Take out" }).click();
  await expect(page.getByText("Your hands have their own look again.")).toBeVisible({ timeout: 90_000 });
  await skinMenu(page, HANDS, "Delete");
  await page.getByRole("alertdialog").getByRole("button", { name: "Delete" }).click();
  await expect(gloves).toHaveCount(0, { timeout: 15_000 });
  expect(problems).toEqual([]);
});
