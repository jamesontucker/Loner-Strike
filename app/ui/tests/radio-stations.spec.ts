// The radio's stations (views/Radio.tsx): the two Generations stations (2000s rap and R&B,
// throwback R&B) sit before the chill ones with their descriptions, picking one starts its stream
// and shows its credit, and the pick is kept by name. A pick saved by an older version (its place
// in the list, before these two went in at 11) still opens on the same station.
// The streams are cut off here; LS_RADIO_LIVE=1 lets them through and waits for Playing.
//   LS_API=http://127.0.0.1:9 npx playwright test -c tests/radio.config.ts   (Chromium at two sizes and WebKit, Vite only)
import { expect, test, type Page } from "@playwright/test";
import { open } from "./app-fakes";

const NEW = [
  { name: "Generations 2000s", desc: "2000s rap and R&B, by Paris hip-hop station Generations", host: "generations-2000.ice.infomaniak.ch", credit: "Generations: 2000s" },
  { name: "Generations R&B Classic", desc: "Throwback R&B from the 90s and 2000s", host: "generations-rnb-gold.ice.infomaniak.ch", credit: "Generations: R&B Classic" },
];
const live = !!process.env.LS_RADIO_LIVE;

async function stationList(page: Page) {
  if (!live) await page.route(/\.ice\.infomaniak\.ch\//, (r) => r.abort());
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

test("the Generations stations are listed and start their streams", async ({ page, browserName }) => {
  await watchPlays(page);
  const { errors } = await open(page);
  const radio = await stationList(page);
  const items = radio.locator("#radio-list button");
  await expect(items).toHaveCount(23);
  // after Radio Bob, before the chill ones, whose descriptions still match them
  await expect(items.nth(10)).toContainText("11. Radio Bob Nu Metal");
  await expect(items.nth(11)).toContainText(`12. ${NEW[0].name}`);
  await expect(items.nth(12)).toContainText(`13. ${NEW[1].name}`);
  await expect(items.nth(13)).toContainText("14. SomaFM Groove Salad");
  await expect(items.nth(13)).toContainText("Ambient and downtempo");
  await expect(items.nth(22)).toContainText("Calm video game music");
  for (const [i, s] of NEW.entries()) {
    const item = items.nth(11 + i);
    await expect(item.locator("small")).toHaveText(s.desc);
    await expect(item.locator(".radio-tag")).toHaveCount(0);
    const asked = mediaRequests(browserName) ? page.waitForRequest((r) => new URL(r.url()).host === s.host) : null;
    await item.click();
    await asked;
    await expect.poll(() => page.evaluate(() => (window as unknown as { __played: string[] }).__played.map((u) => new URL(u).host))).toContain(s.host);
    await expect(item).toHaveAttribute("aria-current", "true");
    await expect(radio.locator(".radio-credit a").first()).toHaveText(s.credit);
    if (live) await expect(radio.locator(".radio-info")).toContainText("Playing", { timeout: 20_000 });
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
