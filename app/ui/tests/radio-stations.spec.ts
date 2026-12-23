// The radio's stations (views/Radio.tsx): the Generations stations (2000s rap and R&B, throwback
// R&B) and the 2.0 genre ones (eurodance, Eurobeat, metal, 2000s rock) sit before the chill ones
// with their descriptions, picking one starts its stream and shows its credit, and the pick is kept
// by name. A pick saved by an older version (its place in the list, before these went in at 11)
// still opens on the same station. A player's own station: checked, kept, tagged and removed.
// The streams are cut off here; LS_RADIO_LIVE=1 lets them through and waits for Playing.
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/radio.config.ts   (Chromium at two sizes and WebKit, Vite only)
import { expect, test, type Page } from "@playwright/test";
import { open } from "./app-fakes";

const NEW = [
  { name: "Generations 2000s", desc: "2000s rap and R&B, by Paris hip-hop station Generations", host: "generations-2000.ice.infomaniak.ch", credit: "Generations: 2000s" },
  { name: "Generations R&B Classic", desc: "Throwback R&B from the 90s and 2000s", host: "generations-rnb-gold.ice.infomaniak.ch", credit: "Generations: R&B Classic" },
  { name: "90s90s Eurodance", desc: "90s eurodance and Europop, the big dancefloor hits", host: "streams.90s90s.de", credit: "90s90s: Eurodance" },
  { name: "laut.fm Eurobeat", desc: "Eurobeat, the Super Eurobeat and Initial D sound", host: "eurobeat.stream.laut.fm", credit: "laut.fm: Eurobeat" },
  { name: "SomaFM Metal Detector", desc: "Metal of every kind, from thrash and doom to black metal", host: "ice1.somafm.com", credit: "SomaFM: Metal Detector" },
  { name: "Radio Bob Metal", desc: "Heavy metal, the classics and the new", host: "streams.radiobob.de", credit: "Radio Bob: Metal" },
  { name: "Radio Bob 2000s Rock", desc: "2000s rock, post-grunge and alt rock", host: "streams.radiobob.de", credit: "Radio Bob: 2000s Rock" },
];
// (every station host these use, cut off unless LS_RADIO_LIVE)
const HOSTS = /\.ice\.infomaniak\.ch\/|streams\.90s90s\.de\/|stream\.laut\.fm\/|api\.laut\.fm\/|ice1\.somafm\.com\/|somafm\.com\/songs\/|streams\.radiobob\.de\//;
const live = !!process.env.LS_RADIO_LIVE;

async function stationList(page: Page) {
  if (!live) await page.route(HOSTS, (r) => r.abort());
  await page.locator("#radio-button").click();
  const radio = page.locator("#radio");
  await radio.getByRole("button", { name: "Stations" }).click();
  await expect(radio.locator("#radio-list")).toBeVisible();
  return radio;
}

/** What the page asks the browser to play (the radio's Audio isn't in the page to look at). */
const watchPlays = (page: Page) =>
  page.addInitScript(() => {
    const w = window as unknown as { __played: string[] };
    w.__played = [];
    const play = HTMLMediaElement.prototype.play;
    HTMLMediaElement.prototype.play = function (this: HTMLMediaElement) {
      w.__played.push(this.src || this.currentSrc);
      return play.call(this);
    };
  });
/** Playwright's WebKit on Windows never asks for media (an Audio's play() makes no request at all;
 *  canPlayType still says "probably"): there the stream is seen in what the page plays. */
const mediaRequests = (browser: string) => browser !== "webkit" || process.platform !== "win32";

test("the new stations are listed and start their streams", async ({ page, browserName }) => {
  await watchPlays(page);
  const { errors } = await open(page);
  const radio = await stationList(page);
  const items = radio.locator("#radio-list button");
  await expect(items).toHaveCount(28);
  // after Radio Bob, before the chill ones, whose descriptions still match them
  await expect(items.nth(10)).toContainText("11. Radio Bob Nu Metal");
  for (const [i, s] of NEW.entries()) await expect(items.nth(11 + i)).toContainText(`${12 + i}. ${s.name}`);
  await expect(items.nth(18)).toContainText("19. SomaFM Groove Salad");
  await expect(items.nth(18)).toContainText("Ambient and downtempo");
  await expect(items.nth(27)).toContainText("Calm video game music");
  for (const [i, s] of NEW.entries()) {
    const item = items.nth(11 + i);
    await expect(item.locator("small")).toHaveText(s.desc);
    await expect(item.locator(".radio-tag")).toHaveCount(0);
    const asked = mediaRequests(browserName) ? page.waitForRequest((r) => new URL(r.url()).host === s.host) : null;
    await item.click();
    await asked;
    await expect.poll(() => page.evaluate(() => (window as unknown as { __played: string[] }).__played.at(-1) ?? "").then((u) => (u ? new URL(u).host : ""))).toBe(s.host);
    await expect(item).toHaveAttribute("aria-current", "true");
    await expect(radio.locator(".radio-credit a").first()).toHaveText(s.credit);
    if (live) await expect(radio.locator(".radio-info")).toContainText("Playing", { timeout: 20_000 });
    await radio.getByRole("button", { name: "Stop" }).click();
  }
  await page.screenshot({ path: test.info().outputPath("radio-stations.png") });
  expect(errors).toEqual([]);
});

test("the pick is kept by name, and an old saved place still finds its station", async ({ page }) => {
  // 11 was SomaFM Groove Salad before the Generations stations went in (once: not again on reload)
  await page.addInitScript(() => {
    if (sessionStorage.getItem("seeded")) return;
    sessionStorage.setItem("seeded", "1");
    localStorage.setItem("ls-radio-station", "11");
  });
  await open(page);
  let radio = await stationList(page);
  await expect(radio.locator('#radio-list button[aria-current="true"]')).toContainText("SomaFM Groove Salad");
  await radio.locator("#radio-list button", { hasText: NEW[1].name }).click();
  expect(await page.evaluate(() => [localStorage.getItem("ls-radio-name"), localStorage.getItem("ls-radio-station")])).toEqual([NEW[1].name, null]);
  await page.reload();
  radio = await stationList(page);
  await expect(radio.locator('#radio-list button[aria-current="true"]')).toContainText(NEW[1].name);
});

/** A few seconds of silence as a WAV file: something every browser plays. */
function wav(seconds = 3): Buffer {
  const rate = 8000;
  const n = rate * seconds;
  const b = Buffer.alloc(44 + n);
  b.write("RIFF", 0);
  b.writeUInt32LE(36 + n, 4);
  b.write("WAVEfmt ", 8);
  b.writeUInt32LE(16, 16);
  b.writeUInt16LE(1, 20); // PCM
  b.writeUInt16LE(1, 22); // mono
  b.writeUInt32LE(rate, 24);
  b.writeUInt32LE(rate, 28);
  b.writeUInt16LE(1, 32);
  b.writeUInt16LE(8, 34);
  b.write("data", 36);
  b.writeUInt32LE(n, 40);
  b.fill(128, 44);
  return b;
}

test("a station of your own: checked, kept on this computer, tagged and removed", async ({ page, browserName }) => {
  test.skip(!mediaRequests(browserName), "Playwright's WebKit on Windows plays no media at all");
  const sound = wav();
  const cors = { "access-control-allow-origin": "*" };
  await page.route("https://radio.example.test/**", (r) => {
    const path = new URL(r.request().url()).pathname;
    if (path === "/live") return r.fulfill({ body: sound, contentType: "audio/wav", headers: cors });
    if (path === "/list.pls") return r.fulfill({ body: "[playlist]\nNumberOfEntries=1\nFile1=https://radio.example.test/live\nTitle1=Test\n", contentType: "audio/x-scpls", headers: cors });
    if (path === "/empty.m3u") return r.fulfill({ body: "#EXTM3U\n#EXTINF:-1,Nothing\n", contentType: "audio/x-mpegurl", headers: cors });
    return r.abort();
  });
  const { errors } = await open(page);
  const radio = await stationList(page);
  await radio.getByRole("button", { name: "Add a station" }).click();
  const form = radio.locator("form.radio-add");
  const name = form.getByLabel("Name", { exact: true });
  const link = form.getByLabel("Stream link", { exact: true });
  const add = form.getByRole("button", { name: "Add", exact: true });
  const alert = form.getByRole("alert");
  await expect(name).toBeFocused();
  // the new stations and the form, for the record
  await radio.locator("#radio-list li").nth(15).scrollIntoViewIfNeeded();
  await radio.screenshot({ path: test.info().outputPath("radio-add-form.png") });

  // what can't be added says why, in plain words
  await add.click();
  await expect(alert).toHaveText("Give the station a name.");
  await name.fill("bassdrive");
  await link.fill("https://radio.example.test/live");
  await add.click();
  await expect(alert).toHaveText("There's already a station called bassdrive.");
  await name.fill("My Eurodance");
  for (const [bad, said] of [
    ["radio.example.test/live", "That isn't a stream link. Paste one that starts with http:// or https://."],
    ["ftp://radio.example.test/live", "That isn't a stream link. Paste one that starts with http:// or https://."],
    ["https://radio.example.test/hls/live.m3u8", "That's an HLS stream (.m3u8), which the radio can't play. Look for the station's MP3 or AAC link."],
    ["https://radio.example.test/empty.m3u", "That playlist has no stream link in it."],
    ["https://radio.example.test/gone.pls", "Couldn't read that playlist. Open it in a text editor and paste the stream link from inside it."],
    ["https://radio.example.test/dead", "That link didn't play. Check that it's a direct MP3 or AAC stream, not the station's web page, and that the station is on air."],
  ]) {
    await link.fill(bad);
    await add.click();
    await expect(alert).toHaveText(said, { timeout: 15_000 });
  }
  await expect(radio.locator("#radio-list li.radio-mine")).toHaveCount(0);

  // a .pls playlist: its stream is heard once (muted), then kept, tagged, picked and played
  await link.fill("https://radio.example.test/list.pls");
  await add.click();
  const mine = radio.locator("#radio-list li.radio-mine");
  await expect(mine).toHaveCount(1, { timeout: 15_000 });
  await expect(form).toHaveCount(0);
  const item = mine.locator("button").first();
  await expect(item).toContainText("29. My Eurodance");
  await expect(mine.locator(".radio-tag")).toHaveText("Yours");
  await expect(mine.locator("small")).toHaveText("radio.example.test");
  await expect(item).toHaveAttribute("aria-current", "true");
  await expect(radio.locator(".radio-credit")).toContainText("radio.example.test");
  await expect(radio.locator(".radio-info")).toContainText("Playing", { timeout: 15_000 });
  expect(JSON.parse(await page.evaluate(() => localStorage.getItem("ls-radio-custom") ?? "[]"))).toEqual([{ name: "My Eurodance", stream: "https://radio.example.test/live" }]);
  await mine.scrollIntoViewIfNeeded();
  await radio.screenshot({ path: test.info().outputPath("radio-own-station.png") });

  // kept across a restart, and still the pick; removing it goes back to the first station
  await page.reload();
  const again = await stationList(page);
  await expect(again.locator('#radio-list button[aria-current="true"]')).toContainText("My Eurodance");
  await again.getByRole("button", { name: "Remove My Eurodance" }).click();
  await expect(again.locator("#radio-list li.radio-mine")).toHaveCount(0);
  await expect(again.locator("#radio-list > li")).toHaveCount(28);
  await expect(again.locator('#radio-list button[aria-current="true"]')).toContainText("1. Bassdrive");
  expect(await page.evaluate(() => [localStorage.getItem("ls-radio-custom"), localStorage.getItem("ls-radio-name")])).toEqual(["[]", "Bassdrive"]);
  expect(errors).toEqual([]);
});
