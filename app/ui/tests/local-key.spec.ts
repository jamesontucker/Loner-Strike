// 2.0 security review: the app window's key for its local listener (server.rs LOCAL_KEY), in the
// browser engines the app's window uses (WebView2 = Chromium/Edge, the Mac's WebKit).
//   1. LS_KEY=<32 hex> cargo test serve_with_local_key -- --ignored --nocapture   (app/src-tauri)
//   2. LS_KEY=<same> npx playwright test -c tests/local-key.config.ts
import { expect, test } from "@playwright/test";

const key = process.env.LS_KEY ?? "";
const port = Number(process.env.LS_KEY_PORT) || 8047;
const base = `http://127.0.0.1:${port}`;

test("the window's start address keeps the key, and the page's requests carry it", async ({ page }) => {
  expect(key).toMatch(/^[0-9a-f]{32}$/);
  const res = await page.goto(`${base}/ls-signin?k=${key}`);
  // went on to the page itself
  expect(new URL(page.url()).pathname).toBe("/");
  expect(res?.status()).toBe(200);
  const status = await page.evaluate(async () => (await fetch("/api/app", { credentials: "same-origin", headers: { "X-Panel": "1" } })).status);
  expect(status).toBe(200);
  // an <img> of an /api/ address from the page carries it too (same origin)
  const img = await page.evaluate(async () => (await fetch("/api/maps", { headers: { "X-Panel": "1" } })).status);
  expect(img).not.toBe(403);
  // a reload keeps it (the address is "/" by now)
  await page.reload();
  expect(await page.evaluate(async () => (await fetch("/api/app", { headers: { "X-Panel": "1" } })).status)).toBe(200);
});

test("without the key (another program, a wrong key) there's no API", async ({ browser }) => {
  const ctx = await browser.newContext();
  const page = await ctx.newPage();
  await page.goto(`${base}/`);
  expect(await page.evaluate(async () => (await fetch("/api/app", { headers: { "X-Panel": "1" } })).status)).toBe(403);
  const wrong = await page.goto(`${base}/ls-signin?k=${"0".repeat(32)}`);
  expect(wrong?.status()).toBe(403);
  expect(await page.evaluate(async () => (await fetch("/api/app", { headers: { "X-Panel": "1" } })).status)).toBe(403);
  await ctx.close();
});

test("the page refuses to be framed", async ({ page }) => {
  const res = await page.goto(`${base}/ls-signin?k=${key}`);
  expect(res?.headers()["x-frame-options"]).toBe("DENY");
});
