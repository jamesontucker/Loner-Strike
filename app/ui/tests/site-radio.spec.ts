// The website's radio (site/index.html): the Generations stations (2000s rap and R&B, throwback
// R&B) and the 2.0 genre ones (eurodance, Eurobeat, metal, 2000s rock) sit before the chill ones,
// play starts their stream and shows their credit, a pick is kept by name, an old saved place
// (before these went in at 11) still finds its station, and the Discord board's ?radio= links reach them.
// The streams are cut off here; LS_RADIO_LIVE=1 lets them through and waits for Playing.
//   npx playwright test -c tests/site.config.ts site-radio
import { expect, test, type Page } from "@playwright/test";

const NEW = [
  { name: "Generations 2000s", slug: "generations-2000s", desc: "2000s rap and R&B, by Paris hip-hop station Generations", host: "generations-2000.ice.infomaniak.ch", credit: "Generations: 2000s" },
  { name: "Generations R&B Classic", slug: "generations-r-b-classic", desc: "Throwback R&B from the 90s and 2000s", host: "generations-rnb-gold.ice.infomaniak.ch", credit: "Generations: R&B Classic" },
  { name: "90s90s Eurodance", slug: "90s90s-eurodance", desc: "90s eurodance and Europop, the big dancefloor hits", host: "streams.90s90s.de", credit: "90s90s: Eurodance" },
  { name: "laut.fm Eurobeat", slug: "laut-fm-eurobeat", desc: "Eurobeat, the Super Eurobeat and Initial D sound", host: "eurobeat.stream.laut.fm", credit: "laut.fm: Eurobeat" },
  { name: "SomaFM Metal Detector", slug: "metal-detector", desc: "Metal of every kind, from thrash and doom to black metal", host: "ice1.somafm.com", credit: "SomaFM: Metal Detector", soma: true },
  { name: "Radio Bob Metal", slug: "radio-bob-metal", desc: "Heavy metal, the classics and the new", host: "streams.radiobob.de", credit: "Radio Bob: Metal" },
  { name: "Radio Bob 2000s Rock", slug: "radio-bob-2000s-rock", desc: "2000s rock, post-grunge and alt rock", host: "streams.radiobob.de", credit: "Radio Bob: 2000s Rock" },
];
// (every station host these use, cut off unless LS_RADIO_LIVE)
const HOSTS = /\.ice\.infomaniak\.ch\/|streams\.90s90s\.de\/|stream\.laut\.fm\/|api\.laut\.fm\/|ice1\.somafm\.com\/|somafm\.com\/songs\/|streams\.radiobob\.de\//;
const live = !!process.env.LS_RADIO_LIVE;

async function stationList(page: Page, url = "/") {
  if (!live) await page.route(HOSTS, (r) => r.abort());
  await page.goto(url);
  const radio = page.locator("#radio");
  await expect(radio).toBeVisible();
  await page.locator("#radio-stations").click();
  await expect(page.locator("#radio-list")).toBeVisible();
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
/** Playwright's WebKit on Windows never asks for media (an Audio's play() makes no request at all):
 *  there the stream is seen in what the page plays. */
const mediaRequests = (browser: string) => browser !== "webkit" || process.platform !== "win32";

test("the new stations are listed and play starts their streams", async ({ page, browserName }) => {
  await watchPlays(page);
  const errors: string[] = [];
  // (WebKit reports the site's own lonerstrike.com calls, refused from 127.0.0.1, as page errors)
  page.on("pageerror", (e) => { if (!/access control checks/.test(e.message)) errors.push(e.message); });
  const radio = await stationList(page);
  const items = radio.locator("#radio-list button");
  await expect(items).toHaveCount(28);
  await expect(items.nth(10)).toContainText("11. Radio Bob Nu Metal");
  for (const [i, s] of NEW.entries()) await expect(items.nth(11 + i)).toContainText(`${12 + i}. ${s.name}`);
  await expect(items.nth(18)).toContainText("19. SomaFM Groove Salad");
  for (const [i, s] of NEW.entries()) {
    const item = radio.locator("#radio-list button").nth(11 + i);
    await expect(item.locator("small")).toHaveText(s.desc);
    await expect(item.locator(".radio-tag")).toHaveCount(0);
    await item.click();
    await expect(page.locator("#radio-site")).toHaveText(s.credit);
    if (s.soma) await expect(page.locator("#radio-support")).toBeVisible();
    else await expect(page.locator("#radio-support")).toBeHidden();
    const asked = mediaRequests(browserName) ? page.waitForRequest((r) => new URL(r.url()).host === s.host) : null;
    await page.locator("#radio-play").click();
    await asked;
    await expect.poll(() => page.evaluate(() => (window as unknown as { __played: string[] }).__played.at(-1) ?? "").then((u) => (u ? new URL(u).host : ""))).toBe(s.host);
    if (live) await expect(page.locator("#radio-state")).toHaveText("Playing", { timeout: 20_000 });
    await page.locator("#radio-stop").click();
  }
  await radio.screenshot({ path: test.info().outputPath("site-radio-stations.png") });
  expect(errors).toEqual([]);
});

test("the pick is kept by name, an old saved place still finds its station, ?radio= reaches them", async ({ page }) => {
  // 11 was SomaFM Groove Salad before the Generations stations went in (once: not again on reload)
  await page.addInitScript(() => {
    if (sessionStorage.getItem("seeded")) return;
    sessionStorage.setItem("seeded", "1");
    localStorage.setItem("ls-radio-station", "11");
  });
  let radio = await stationList(page);
  await expect(radio.locator('#radio-list button[aria-current="true"]')).toContainText("SomaFM Groove Salad");
  await radio.locator("#radio-list button", { hasText: NEW[1].name }).click();
  expect(await page.evaluate(() => [localStorage.getItem("ls-radio-name"), localStorage.getItem("ls-radio-station")])).toEqual([NEW[1].name, null]);
  await page.reload();
  await page.locator("#radio-stations").click();
  await expect(radio.locator('#radio-list button[aria-current="true"]')).toContainText(NEW[1].name);
  radio = await stationList(page, `/?radio=${NEW[0].slug}`);
  await expect(page.locator("#radio-site")).toHaveText(NEW[0].credit);
});
