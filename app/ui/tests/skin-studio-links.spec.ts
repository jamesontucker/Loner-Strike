// Skin Studio's ways in and out: the Skins & models banner (tools-dev ?page=skins), Weapon Studio's
// "Change look" on a custom weapon (the test game's weapons.ini has one: [pink_rifle], base ak47),
// Publish to Community (the skin kind's Publish page) and the Skins chip in Community's browser.
import { expect, test, type Page } from "@playwright/test";

const IGNORED = [/status of 404/, /Download the React DevTools/, /GPU stall due to ReadPixels/, /WebGL: too many errors/, /status of 502/, /status of 503/];

function watch(page: Page, problems: string[]) {
  page.on("console", (m) => {
    if (m.type() === "error" && !IGNORED.some((r) => r.test(m.text()))) problems.push(`console: ${m.text()}`);
  });
  page.on("pageerror", (e) => problems.push(`crash: ${e.message}`));
  page.on("response", (r) => {
    if (r.status() >= 400 && r.status() !== 404) problems.push(`http ${r.status()}: ${r.request().method()} ${r.url().slice(0, 160)}`);
  });
}

test("Skins & models links to Skin Studio", async ({ page }) => {
  const problems: string[] = [];
  watch(page, problems);
  await page.goto("/tools-dev.html?page=skins");
  const open = page.getByRole("button", { name: "Open Skin Studio" });
  await expect(open).toBeVisible({ timeout: 20_000 });
  await expect(page.getByText(/Make a skin from any picture or color/)).toBeVisible();
  await page.waitForTimeout(500);
  await page.screenshot({ path: test.info().outputPath("skins-models-banner.png") });
  expect(problems).toEqual([]);
});

test("Weapon Studio's Change look opens the weapon in Skin Studio", async ({ page }) => {
  const problems: string[] = [];
  watch(page, problems);
  await page.goto("/tools-dev.html?open=weapons");
  const row = page.getByText("Pink Rifle").first();
  await expect(row).toBeVisible({ timeout: 30_000 });
  await row.click();
  const look = page.getByRole("button", { name: "Change look" });
  await expect(look).toBeVisible({ timeout: 20_000 });
  await page.waitForTimeout(800);
  await page.screenshot({ path: test.info().outputPath("weapon-studio-change-look.png") });
  await look.click();
  await expect(page.getByRole("combobox", { name: "Weapon" })).toHaveValue("custom:pink_rifle", { timeout: 20_000 });
  await expect(page.getByRole("listbox", { name: "Textures" }).getByRole("option").first()).toBeVisible({ timeout: 30_000 });
  await page.waitForTimeout(800);
  await page.screenshot({ path: test.info().outputPath("skin-studio-custom-weapon.png") });
  expect(problems).toEqual([]);
});

test("A skin's Publish page, and Skins in Community's browser", async ({ page, request }) => {
  const problems: string[] = [];
  watch(page, problems);
  // a skin to publish (a pink 8×8 texture would need the real size: take the model's own first texture)
  const m = await (await request.get("/api/tools/skins/model?path=models/v_ak47.mdl")).json();
  const t = m.textures[0];
  const r = await (await request.post("/api/tools/skins/save", { headers: { "X-Panel": "1" }, data: { name: `Publish me ${Date.now() % 100000}`, weapon: "ak47", dither: true, models: [{ slot: "v", path: "models/v_ak47.mdl", textures: [{ index: t.index, name: t.name, width: t.width, height: t.height, masked: t.masked, png: t.png }] }] } })).json();
  expect(r.id, JSON.stringify(r)).toBeTruthy();
  await page.goto(`/tools-dev.html?open=${encodeURIComponent(`community:publish:skin:${r.id}`)}`);
  await expect(page.getByTestId("cm-pub-skin")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByText(/Shared as a skin file/)).toBeVisible();
  await expect(page.locator(".cm-creature-view canvas")).toBeVisible({ timeout: 30_000 });
  await page.waitForTimeout(1200);
  await page.screenshot({ path: test.info().outputPath("publish-skin.png"), fullPage: true });
  await request.post("/api/tools/skins/delete", { headers: { "X-Panel": "1" }, data: { id: r.id } });
  // the browser's kind filter has Skins
  await page.goto("/tools-dev.html?open=community:browse");
  await expect(page.getByRole("button", { name: "Skins", exact: true }).or(page.getByRole("radio", { name: "Skins", exact: true })).or(page.getByRole("option", { name: "Skins", exact: true })).first()).toBeAttached({ timeout: 30_000 });
  expect(problems).toEqual([]);
});
