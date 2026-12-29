// The radio on Windows over a long listen (views/Radio.tsx feed: the stream read with fetch and fed
// in through Media Source). Opt-in, live, on the Windows PC, headless Edge (radio-live.config.ts):
//   set LS_RADIO_SOAK=30&& set LS_API=http://127.0.0.1:9&& npx playwright test -c tests/radio-live.config.ts radio-soak
// - one station for LS_RADIO_SOAK minutes, then LS_RADIO_CHANGES station changes (default 4), one
//   every LS_RADIO_CHANGE_MIN minutes (default 3), then stopped for a minute:
//   each minute the page's JS heap, the Edge processes' memory, the clock and how much audio is
//   buffered are printed; the buffer must stay bounded and the music must keep going;
// - with LS_RADIO_MP3 (any MP3 file): a station that hangs up every 40 s keeps playing (dialed again).
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import http from "node:http";
import { expect, test, type CDPSession, type Page } from "@playwright/test";
import { open } from "./app-fakes";

const SOAK = Number(process.env.LS_RADIO_SOAK) || 0;
// then this many station changes, CHANGE_MIN minutes apart
const CHANGES = Number(process.env.LS_RADIO_CHANGES ?? 4);
// (the station to listen to first: LS_RADIO_STATION, a name in the list; the first one if not given)
const STATION = process.env.LS_RADIO_STATION;
const CHANGE_MIN = Number(process.env.LS_RADIO_CHANGE_MIN) || 3;
const MP3 = process.env.LS_RADIO_MP3;
test.skip(!SOAK, "LS_RADIO_SOAK=<minutes> runs it");

const media = (page: Page) =>
  page.addInitScript(() => {
    const w = window as unknown as { __media: HTMLMediaElement[] };
    w.__media = [];
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function (this: HTMLMediaElement) {
      if (!w.__media.includes(this)) w.__media.push(this);
      return play.call(this);
    };
  });

/** The headless Edge's processes (this run's profile), their memory by kind, in MB. */
function edgeMemory(): string {
  if (process.platform !== "win32") return "";
  const ps = "Get-CimInstance Win32_Process -Filter \"Name='msedge.exe'\" | Where-Object { $_.CommandLine -match 'playwright' } | ForEach-Object { $t = if ($_.CommandLine -match '--type=(\\S+)') { $matches[1] } else { 'browser' }; if ($_.CommandLine -match 'utility-sub-type=(\\S+)') { $t = $matches[1] }; '{0} {1} {2}' -f $t, $_.WorkingSetSize, ($_.PrivatePageCount) }";
  const lines = execFileSync("powershell", ["-NoProfile", "-Command", ps], { encoding: "utf8", timeout: 30_000 }).trim().split(/\r?\n/);
  const by: Record<string, [number, number]> = {};
  for (const l of lines) {
    const [t, ws, priv] = l.trim().split(" ");
    if (!t) continue;
    const k = t.replace(/^.*\./, "");
    by[k] = [(by[k]?.[0] ?? 0) + Number(ws) / 2 ** 20, (by[k]?.[1] ?? 0) + Number(priv) / 2 ** 20];
  }
  const all = Object.values(by).reduce((s, [w, p]) => [s[0] + w, s[1] + p], [0, 0]);
  return `edge ws/priv MB: all ${all[0].toFixed(0)}/${all[1].toFixed(0)} | ${Object.entries(by).map(([k, [w, p]]) => `${k} ${w.toFixed(0)}/${p.toFixed(0)}`).join(" ")}`;
}

async function sample(page: Page, cdp: CDPSession, label: string) {
  await cdp.send("HeapProfiler.collectGarbage");
  const m = await cdp.send("Performance.getMetrics");
  const heap = (m.metrics.find((x) => x.name === "JSHeapUsedSize")?.value ?? 0) / 2 ** 20;
  const [ct, buf, info, title] = await page.evaluate(() => {
    const a = (window as unknown as { __media: HTMLMediaElement[] }).__media[0];
    const b = a.buffered;
    return [a.currentTime, b.length ? b.end(b.length - 1) - b.start(0) : 0, document.querySelector("#radio .radio-info")?.textContent ?? "", document.querySelector("#radio .radio-title span")?.textContent ?? ""] as [number, number, string, string];
  });
  console.log(`${label} heap ${heap.toFixed(1)} MB | clock ${ct.toFixed(0)} s, buffered ${buf.toFixed(0)} s | ${info} | ${title.slice(0, 60)} | ${edgeMemory()}`);
  return { heap, ct, buf, info };
}

test("a long listen: memory and buffer stay bounded, station changes included", async ({ page }) => {
  test.setTimeout((SOAK + CHANGES * (CHANGE_MIN + 0.5) + 6) * 60_000);
  await media(page);
  await open(page);
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Performance.enable");
  await page.locator("#radio-button").click();
  const radio = page.locator("#radio");
  if (STATION) {
    await radio.getByRole("button", { name: "Stations" }).click();
    await radio.locator("#radio-list button", { hasText: STATION }).first().click();
    await radio.getByRole("button", { name: "Stations" }).click();
  } else await radio.getByRole("button", { name: "Play" }).click();
  await expect(radio.locator(".radio-info")).toContainText("Playing", { timeout: 20_000 });
  const first = await sample(page, cdp, "start   ");
  let prev = first;
  for (let i = 1; i <= SOAK; i++) {
    await page.waitForTimeout(60_000);
    const s = await sample(page, cdp, `min ${String(i).padStart(3)} `);
    // music kept going (a minute's worth, give or take a reconnect) and the buffer stays bounded
    expect(s.ct - prev.ct).toBeGreaterThan(45);
    expect(s.buf).toBeLessThan(150);
    prev = s;
  }
  // station changes, one every CHANGE_MIN minutes (a station that's down just then is noted, not failed:
  // the next change goes on)
  const net: string[] = [];
  page.on("response", (r) => { if (r.status() >= 400) net.push(`HTTP ${r.status()} ${r.url().slice(0, 70)}`); });
  page.on("requestfailed", (r) => { if (!/meta|status-json|songs|api/.test(r.url())) net.push(`FAILED ${r.url().slice(0, 70)} ${r.failure()?.errorText}`); });
  if (CHANGES) await radio.getByRole("button", { name: "Stations" }).click();
  const order = ["SomaFM Groove Salad", "Radio Bob Metal", "Nightride FM Chillsynth", "Bassdrive"];
  let down = 0;
  for (let n = 0; n < CHANGES; n++) {
    const name = order[n % order.length];
    net.length = 0;
    await radio.locator("#radio-list button", { hasText: name }).first().click();
    const ok = await expect(radio.locator(".radio-info")).toContainText("Playing", { timeout: 20_000 }).then(() => true, () => false);
    if (!ok) {
      down++;
      console.log(`chg ${n + 1}: ${name} didn't play: "${await radio.locator(".radio-title span").innerText()}" ${net.join(" ; ")}`);
      continue;
    }
    await page.waitForTimeout(CHANGE_MIN * 60_000);
    const s = await sample(page, cdp, `chg ${String(n + 1).padStart(2)} `);
    expect(s.buf).toBeLessThan(150);
  }
  expect(down).toBeLessThanOrEqual(1);
  await radio.getByRole("button", { name: "Stop" }).click();
  await page.waitForTimeout(60_000);
  // (stopped: the clock and buffer are the empty element's)
  const end = await sample(page, cdp, "stopped ");
  // (the JS heap: no more than a few MB over the start)
  expect(end.heap - first.heap).toBeLessThan(10);
});

test("a station that hangs up every 40 s keeps playing", async ({ page }) => {
  test.skip(!MP3, "LS_RADIO_MP3=<an MP3 file> runs it");
  test.setTimeout(6 * 60_000);
  const mp3 = readFileSync(MP3!);
  let calls = 0;
  const srv = http.createServer((req, res) => {
    calls++;
    res.writeHead(200, { "content-type": "audio/mpeg", "access-control-allow-origin": "*", "cache-control": "no-cache" });
    let pos = 0;
    const send = (n: number) => {
      while (n > 0) {
        const k = Math.min(n, mp3.length - pos);
        res.write(mp3.subarray(pos, pos + k));
        pos = (pos + k) % mp3.length;
        n -= k;
      }
    };
    // an Icecast-like start: a burst, then real time (128 kbps), and hung up after 40 s
    send(64_000);
    const t = setInterval(() => send(4000), 250);
    const bye = setTimeout(() => { clearInterval(t); res.destroy(); }, 40_000);
    req.on("close", () => { clearInterval(t); clearTimeout(bye); });
  });
  await new Promise<void>((done) => srv.listen(8099, "127.0.0.1", done));
  try {
    await page.addInitScript(() => {
      if (sessionStorage.getItem("seeded")) return;
      sessionStorage.setItem("seeded", "1");
      localStorage.setItem("ls-radio-custom", JSON.stringify([{ name: "Hangs up", stream: "http://127.0.0.1:8099/live" }]));
      localStorage.setItem("ls-radio-name", "Hangs up");
    });
    await media(page);
    await open(page);
    await page.locator("#radio-button").click();
    const radio = page.locator("#radio");
    await radio.getByRole("button", { name: "Play" }).click();
    await expect(radio.locator(".radio-info")).toContainText("Playing", { timeout: 20_000 });
    const t0 = Date.now();
    const ct0 = await page.evaluate(() => (window as unknown as { __media: HTMLMediaElement[] }).__media[0].currentTime);
    await page.waitForTimeout(150_000);
    const [ct1, info] = await page.evaluate(() => [(window as unknown as { __media: HTMLMediaElement[] }).__media[0].currentTime, document.querySelector("#radio .radio-info")?.textContent ?? ""] as [number, string]);
    console.log(`hangs up every 40 s: ${calls} connections, clock ${ct0.toFixed(0)} -> ${ct1.toFixed(0)} s over ${((Date.now() - t0) / 1000).toFixed(0)} s | ${info}`);
    expect(calls).toBeGreaterThanOrEqual(4);
    expect(info).toContain("Playing");
    expect(ct1 - ct0).toBeGreaterThan(130);
  } finally {
    srv.close();
  }
});
