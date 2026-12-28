// Every built-in station, live, in the radio (views/Radio.tsx) on Windows' engine: headless Edge, the
// Chromium WebView2 is. Picked from the list, each must play (its clock past 2 s) within 20 s; what
// failed and why is printed. Edge 159 only starts a plain MP3 stream after ~1 MB of it (~60 s at
// 128 kbps), which made every station "not answering" in 2.0.0 (Radio.tsx FEED).
// On the Windows PC (the streams are real, nothing else is: app-fakes):
//   set LS_API=http://127.0.0.1:9&& npx playwright test -c tests/radio-live.config.ts
import { expect, test } from "@playwright/test";
import { open } from "./app-fakes";

const N = 28;

test("every station plays (its clock moves) in Edge", async ({ page }) => {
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
  page.on("requestfailed", (r) => net.push(`FAILED ${r.url()} ${r.failure()?.errorText}`));
  page.on("response", (r) => { if (r.status() >= 400 && !r.url().includes("127.0.0.1:9")) net.push(`HTTP ${r.status()} ${r.url()}`); });
  page.on("console", (m) => { if (m.type() === "error") net.push(`CONSOLE ${m.text().slice(0, 300)}`); });
  await open(page);
  await page.locator("#radio-button").click();
  const radio = page.locator("#radio");
  await radio.getByRole("button", { name: "Stations" }).click();
  await expect(radio.locator("#radio-list li")).toHaveCount(N);
  const results: string[] = [];
  for (let i = 0; i < N; i++) {
    const item = radio.locator("#radio-list li").nth(i).locator("button").first();
    const name = (await item.locator("span").innerText()).trim();
    net.length = 0;
    const t0 = Date.now();
    await item.click();
    let state = "";
    let ct = 0;
    let err = "";
    // up to 20 s: Playing, and the element's currentTime past 2 s
    for (let k = 0; k < 40; k++) {
      await page.waitForTimeout(500);
      [state, ct, err] = await page.evaluate(() => {
        const w = window as unknown as { __media: HTMLMediaElement[] };
        const a = w.__media[0];
        const info = document.querySelector("#radio .radio-info")?.textContent ?? "";
        return [info, a?.currentTime ?? -1, a?.error ? `${a.error.code} ${a.error.message}` : ""] as [string, number, string];
      });
      if (ct > 2 || err || /Error|error/.test(state)) break;
    }
    // give the now-playing fetch a moment once playing
    if (ct > 2) await page.waitForTimeout(2500);
    const title = await radio.locator(".radio-title span").innerText();
    const ok = ct > 2;
    results.push(`${ok ? "OK  " : "FAIL"} ${name} | ${((Date.now() - t0) / 1000).toFixed(1)}s ct=${ct.toFixed(1)} state="${state}" ${err ? `err=${err}` : ""} title="${title.slice(0, 90)}"${net.length ? `\n      ${net.join("\n      ")}` : ""}`);
    await radio.getByRole("button", { name: "Stop" }).click();
  }
  console.log("\n" + results.join("\n"));
  expect(results.filter((r) => r.startsWith("FAIL"))).toEqual([]);
});
