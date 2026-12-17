// The website's radio (site/index.html): the two Generations stations (2000s rap and R&B,
// throwback R&B) sit before the chill ones, play starts their stream and shows their credit, a
// pick is kept by name, an old saved place (before these two went in at 11) still finds its
// station, and the Discord board's ?radio= links reach them.
// The streams are cut off here; LS_RADIO_LIVE=1 lets them through and waits for Playing.
//   npx playwright test -c tests/site.config.ts site-radio
import { expect, test, type Page } from "@playwright/test";

const NEW = [
  { name: "Generations 2000s", slug: "generations-2000s", desc: "2000s rap and R&B, by Paris hip-hop station Generations", host: "generations-2000.ice.infomaniak.ch", credit: "Generations: 2000s" },
  { name: "Generations R&B Classic", slug: "generations-r-b-classic", desc: "Throwback R&B from the 90s and 2000s", host: "generations-rnb-gold.ice.infomaniak.ch", credit: "Generations: R&B Classic" },
];
const live = !!process.env.LS_RADIO_LIVE;

async function stationList(page: Page, url = "/") {
  if (!live) await page.route(/\.ice\.infomaniak\.ch\//, (r) => r.abort());
  await page.goto(url);
  const radio = page.locator("#radio");
  await expect(radio).toBeVisible();
  await page.locator("#radio-stations").click();
  await expect(page.locator("#radio-list")).toBeVisible();
  return radio;
}

test("the Generations stations are listed and play starts their streams", async ({ page }) => {
  const errors: string[] = [];
  // (WebKit reports the site's own lonerstrike.com calls, refused from 127.0.0.1, as page errors)
  page.on("pageerror", (e) => { if (!/access control checks/.test(e.message)) errors.push(e.message); });
  const radio = await stationList(page);
  const items = radio.locator("#radio-list button");
  await expect(items).toHaveCount(23);
  await expect(items.nth(10)).toContainText("11. Radio Bob Nu Metal");
  await expect(items.nth(11)).toContainText(`12. ${NEW[0].name}`);
  await expect(items.nth(12)).toContainText(`13. ${NEW[1].name}`);
  await expect(items.nth(13)).toContainText("14. SomaFM Groove Salad");
  for (const [i, s] of NEW.entries()) {
    const item = radio.locator("#radio-list button").nth(11 + i);
    await expect(item.locator("small")).toHaveText(s.desc);
    await expect(item.locator(".radio-tag")).toHaveCount(0);
    await item.click();
    await expect(page.locator("#radio-site")).toHaveText(s.credit);
    await expect(page.locator("#radio-support")).toBeHidden();
    const asked = page.waitForRequest((r) => new URL(r.url()).host === s.host);
    await page.locator("#radio-play").click();
    await asked;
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
