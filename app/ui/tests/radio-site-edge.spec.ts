// Every station of the website's radio (site/index.html), live, in headless Edge: picked from the
// list, each must play (its clock past 2 s) within 20 s; what failed and why is printed.
//   npx playwright test -c tests/radio-site-edge.config.ts
import { expect, test } from "@playwright/test";

const N = 28;

test("every website station plays (its clock moves) in Edge", async ({ page }) => {
  test.setTimeout(N * 40_000);
  await page.addInitScript(() => {
    const w = window as unknown as { __media: HTMLMediaElement[] };
    w.__media = [];
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function (this: HTMLMediaElement) {
      if (!w.__media.includes(this)) w.__media.push(this);
      return play.call(this);
    };
  });
  const net: string[] = [];
  page.on("requestfailed", (r) => { if (!/lonerstrike\.com|nanoshrine/.test(r.url())) net.push(`FAILED ${r.url()} ${r.failure()?.errorText}`); });
  page.on("response", (r) => { if (r.status() >= 400) net.push(`HTTP ${r.status()} ${r.url()}`); });
  await page.goto("/");
  const radio = page.locator("#radio");
  await expect(radio).toBeVisible();
  await page.locator("#radio-stations").click();
  const items = page.locator("#radio-list button");
  await expect(items).toHaveCount(N);
  const results: string[] = [];
  for (let i = 0; i < N; i++) {
    const item = items.nth(i);
    const name = (await item.locator("span").first().innerText()).trim();
    net.length = 0;
    const t0 = Date.now();
    await item.click();
    await page.locator("#radio-play").click();
    let ct = 0;
    let state = "";
    for (let k = 0; k < 40; k++) {
      await page.waitForTimeout(500);
      [ct, state] = await page.evaluate(() => [(window as unknown as { __media: HTMLMediaElement[] }).__media[0]?.currentTime ?? -1, document.getElementById("radio-state")?.textContent ?? ""] as [number, string]);
      if (ct > 2) break;
    }
    const title = await page.locator("#radio-title span").first().innerText();
    results.push(`${ct > 2 ? "OK  " : "FAIL"} ${name} | ${((Date.now() - t0) / 1000).toFixed(1)}s ct=${ct.toFixed(1)} ${state} "${title.slice(0, 80)}"${net.length ? `\n      ${net.join("\n      ")}` : ""}`);
    await page.locator("#radio-stop").click();
  }
  console.log("\n" + results.join("\n"));
  expect(results.filter((r) => r.startsWith("FAIL"))).toEqual([]);
});
