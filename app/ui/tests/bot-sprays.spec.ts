// Bots > Habits: the spray pool (BotSprays.tsx), every request faked (bots.config.ts).
// LS_SHOTS=<folder>: also takes a picture.
import { expect, test } from "@playwright/test";
import { open, shot } from "./app-fakes";

// an 8x8 red dot
const PNG = "iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAYAAADED76LAAAAK0lEQVR4nGNgIAAYYYxnGjb/kSWkbhwByzFhk0QWAyvAB6ikAOYgbI4kCABFWAwMc3sO+wAAAABJRU5ErkJggg==";
const PREVIEW = `data:image/png;base64,${PNG}`;

test("the spray pool: what's in use, turning one off, adding a picture", async ({ page }) => {
  const { errors } = await open(page);
  const posts: [string, Record<string, unknown>][] = [];
  let items = [
    { file: "sprites/lonerstrike/spray.spr", name: "Loner-Strike logo", sample: true, on: true, preview: PREVIEW },
    { file: "sprites/lonerstrike/sprays/u_0a1b2c3d4e.spr", name: "My old clan logo", sample: false, on: true, preview: PREVIEW },
    { file: "sprites/lonerstrike/sprays/u_99aa88bb77.spr", name: "Retro tag", sample: false, on: false, preview: PREVIEW },
  ];
  await page.route((u) => u.pathname.startsWith("/api/botsprays"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    if (r.request().method() === "POST") {
      const body = r.request().postDataJSON();
      posts.push([path, body]);
      if (path.endsWith("/set")) items = items.map((i) => (i.file === body.file ? { ...i, on: body.on } : i));
      if (path.endsWith("/add")) items = [...items, { file: "sprites/lonerstrike/sprays/u_ffff000011.spr", name: body.name, sample: false, on: true, preview: PREVIEW }];
      return r.fulfill({ json: { ok: true, on: true } });
    }
    return r.fulfill({ json: { items, max: 12, maxOwn: 48, side: 64, server: false } });
  });
  await page.reload();
  const pool = page.locator(".bot-sprays");
  await expect(pool.getByRole("heading", { name: "Spray pool" })).toBeVisible();
  await expect(pool.locator(".bot-spray-name")).toHaveText([/Loner-\W?Strike logo/, "My old clan logo", "Retro tag"]);
  await expect(pool).toContainText("2 of 12 in use");
  // samples can't be removed, only turned off; your own can
  await expect(pool.locator(".bot-spray").nth(0).getByRole("button", { name: "Remove" })).toHaveCount(0);
  await expect(pool.locator(".bot-spray").nth(1).getByRole("button", { name: "Remove" })).toBeVisible();
  await pool.locator(".bot-spray").nth(1).getByRole("button", { name: "Turn off" }).click();
  await expect(pool).toContainText("1 of 12 in use");
  expect(posts[0]).toEqual(["/api/botsprays/set", { file: "sprites/lonerstrike/sprays/u_0a1b2c3d4e.spr", on: false }]);
  await pool.locator("input[type=file]").setInputFiles({ name: "smiley.png", mimeType: "image/png", buffer: Buffer.from(PNG, "base64") });
  await expect(pool).toContainText("Added 1 spray. Bots use it from the next map.");
  const [path, body] = posts[1];
  expect(path).toBe("/api/botsprays/add");
  expect(body.name).toBe("smiley");
  expect(String(body.image)).toMatch(/^data:image\/png;base64,/);
  await expect(pool.locator(".bot-spray-name")).toHaveText([/Loner-\W?Strike logo/, "My old clan logo", "Retro tag", "smiley"]);
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await pool.scrollIntoViewIfNeeded();
  await shot(page, "bot-sprays");
  if (process.env.LS_SHOTS) await pool.screenshot({ path: `${process.env.LS_SHOTS}/bot-sprays-pool-${page.viewportSize()!.width}.png` });
  expect(errors).toEqual([]);
});

// Remove deletes the converted picture: asked first, Cancel keeps it (U-051)
test("the spray pool: Remove asks first", async ({ page }) => {
  const { errors } = await open(page);
  const posts: [string, Record<string, unknown>][] = [];
  let items = [
    { file: "sprites/lonerstrike/spray.spr", name: "Loner-Strike logo", sample: true, on: true, preview: PREVIEW },
    { file: "sprites/lonerstrike/sprays/u_0a1b2c3d4e.spr", name: "My old clan logo", sample: false, on: true, preview: PREVIEW },
  ];
  await page.route((u) => u.pathname.startsWith("/api/botsprays"), async (r) => {
    const path = new URL(r.request().url()).pathname;
    if (r.request().method() === "POST") {
      const body = r.request().postDataJSON();
      posts.push([path, body]);
      if (path.endsWith("/remove")) items = items.filter((i) => i.file !== body.file);
      return r.fulfill({ json: { ok: true } });
    }
    return r.fulfill({ json: { items, max: 12, maxOwn: 48, side: 64, server: false } });
  });
  await page.reload();
  const pool = page.locator(".bot-sprays");
  const mine = pool.locator(".bot-spray").nth(1);
  await mine.getByRole("button", { name: "Remove" }).click();
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toContainText("Remove My old clan logo from the spray pool? Bots stop spraying it from the next map, and you'd need to add the picture again to get it back.");
  await shot(page, "bot-sprays-remove-ask");
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(dialog).toHaveCount(0);
  expect(posts).toEqual([]);
  await expect(pool.locator(".bot-spray-name")).toHaveText([/Loner-\W?Strike logo/, "My old clan logo"]);
  await mine.getByRole("button", { name: "Remove" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Remove" }).click();
  await expect.poll(() => posts).toEqual([["/api/botsprays/remove", { file: "sprites/lonerstrike/sprays/u_0a1b2c3d4e.spr" }]]);
  await expect(pool.locator(".bot-spray-name")).toHaveText([/Loner-\W?Strike logo/]);
  expect(errors).toEqual([]);
});
