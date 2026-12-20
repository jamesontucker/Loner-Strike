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

// (SEC-L4) the map pictures need the key too, and carry it from every window of the app: the main page's
// <img> and fetch, and the overlay (overlay.rs: the same page with ?overlay=1, same origin, the main
// webview's cookie store - a second page in the same context here). Another program gets 403. The
// game's MOTD window (no cookie) still opens a match report by its 32-character token.
const TOKEN = "abcdefghijkmnpqrstuvwxyz23456789";

test("map pictures: the page's <img> and fetch carry the key (404 for a map with no picture, never 403)", async ({ page }) => {
  await page.goto(`${base}/ls-signin?k=${key}`);
  const fetched = await page.evaluate(async () => (await fetch("/thumb/de_nopicture.png", { credentials: "same-origin" })).status);
  expect(fetched).not.toBe(403);
  const [res] = await Promise.all([
    page.waitForResponse((r) => r.url().includes("/thumb/de_nopicture_img.png")),
    page.evaluate(() => { const i = document.createElement("img"); i.src = "/thumb/de_nopicture_img.png?v=shot"; document.body.appendChild(i); }),
  ]);
  expect(res.status()).not.toBe(403);
});

test("the overlay window (same page, ?overlay=1, same cookie store) gets the API and the map pictures", async ({ context, page }) => {
  await page.goto(`${base}/ls-signin?k=${key}`);
  const overlay = await context.newPage();
  await overlay.goto(`${base}/?overlay=1`);
  expect(await overlay.evaluate(async () => (await fetch("/api/app", { headers: { "X-Panel": "1" } })).status)).toBe(200);
  expect(await overlay.evaluate(async () => (await fetch("/thumb/de_nopicture.png")).status)).not.toBe(403);
});

test("without the key: no map pictures and no report list; the MOTD's report token still opens", async ({ browser }) => {
  const ctx = await browser.newContext();
  const page = await ctx.newPage();
  await page.goto(`${base}/`);
  expect(await page.evaluate(async () => (await fetch("/thumb/de_dust2.png")).status)).toBe(403);
  expect(await page.evaluate(async () => (await fetch("/career-report/short")).status)).toBe(403);
  expect(await page.evaluate(async (t) => (await fetch(`/career-report/${t}`, { method: "POST" })).status, TOKEN)).toBe(403);
  // the game's MOTD browser: a plain GET of a token's shape is let through (an unknown token: not 403)
  const motd = await page.goto(`${base}/career-report/${TOKEN}`);
  expect(motd?.status()).not.toBe(403);
  await ctx.close();
});
