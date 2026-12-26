// Weapon Studio's model picker (2.0.1, a player's report: "it won't detect the model and won't show it
// on lists", "you can't reimport it without renaming it", "you can't remove models"): weapon models
// are listed, the slot's first; the player's own are marked Yours with Remove (asking first, naming
// every file that goes and the weapons using it); importing a name the player added before offers
// Replace it. Every request is faked (studio-fakes.ts).
import { expect, test, type Route } from "@playwright/test";
import { advanced, fakeStudios, openSections } from "./studio-fakes";

const json = (r: Route, body: unknown) => r.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });
const MODELS = [
  { path: "models/custom/p_plasma.mdl", folder: "cstrike", kind: "custom", note: "", slot: "p", yours: true, usedBy: [], size: 1, files: ["models/custom/p_plasma.mdl"] },
  { path: "models/custom/v_plasma.mdl", folder: "cstrike", kind: "custom", note: "", slot: "v", yours: true, usedBy: [{ name: "rifle", display: "Field rifle" }], size: 1, files: ["models/custom/v_plasma.mdl", "models/custom/v_plasmaT.mdl"] },
  { path: "models/maps/w_crate.mdl", folder: "cstrike_downloads", kind: "custom", note: "", slot: "w", yours: false, usedBy: [], size: 1 },
  { path: "models/p_ak47.mdl", folder: "cstrike", kind: "game", note: "", slot: "p", yours: false, usedBy: [], size: 1 },
  { path: "models/v_ak47.mdl", folder: "cstrike", kind: "game", note: "", slot: "v", yours: false, usedBy: [], size: 1 },
  { path: "models/zombie.mdl", folder: "cstrike", kind: "game", note: "", slot: "", yours: false, usedBy: [], size: 1 },
];

test.beforeEach(async ({ page }) => {
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
});

test("weapon models are listed, yours can be removed, and a name you added can be replaced", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await advanced(page);
  await openSections(page);
  await fakeStudios(page);
  const calls: { url: string; body: Record<string, unknown> }[] = [];
  let list = MODELS;
  await page.route("**/api/tools/weapons/models", (r) => json(r, { models: list }));
  await page.route("**/api/tools/assets/**", async (r) => {
    const url = r.request().url();
    const body = r.request().method() === "POST" ? (r.request().postDataJSON() as Record<string, unknown>) : {};
    calls.push({ url, body });
    if (url.includes("/project-files")) return json(r, { files: [] });
    if (url.endsWith("/remove")) {
      list = list.filter((m) => m.path !== body.path);
      return json(r, { ok: true, removed: ["models/custom/v_plasma.mdl", "models/custom/v_plasmaT.mdl"], usedBy: [{ name: "rifle" }], message: "Removed v_plasma.mdl from your game." });
    }
    if (url.endsWith("/import")) {
      if (!body.replace) return json(r, { taken: { name: "v_plasma.mdl", suggestion: "v_plasma_2.mdl", replaceable: true, usedBy: [{ name: "rifle", display: "Field rifle" }], files: ["models/custom/v_plasma.mdl", "models/custom/v_plasmaT.mdl"] } });
      return json(r, { ok: true, replaced: true, path: "models/custom/v_plasma.mdl", files: ["models/custom/v_plasma.mdl"] });
    }
    return json(r, { ok: true });
  });
  await page.goto("/tools-dev.html?open=weapons");
  const files = page.locator('details[data-section="files"]');
  await expect(files).toBeVisible({ timeout: 30_000 });
  const picker = files.locator(".cs-model").first();
  await picker.scrollIntoViewIfNeeded();
  await picker.locator(".cs-model-btn").click();
  const pop = page.getByRole("dialog", { name: "Pick a model" });
  // the first-person slot's models first, weapon models from every folder there
  const rows = pop.locator(".ws-model-row .cs-pick > span:first-child");
  await expect(rows.first()).toHaveText("custom/v_plasma.mdl");
  await expect(rows.nth(1)).toHaveText("v_ak47.mdl");
  await expect(pop).toContainText("maps/w_crate.mdl");
  const mine = pop.locator(".ws-model-row", { hasText: "custom/v_plasma.mdl" });
  await expect(mine.locator(".ws-badge")).toHaveText("Yours");
  await expect(pop.locator(".ws-model-row", { hasText: "v_ak47.mdl" }).getByRole("button", { name: "Remove" })).toHaveCount(0);
  await page.screenshot({ path: info.outputPath("1-picker.png") });

  // Remove: asks first, naming every file that goes and the weapon using it
  await mine.getByRole("button", { name: "Remove" }).click();
  const ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("custom/v_plasma.mdl, custom/v_plasmaT.mdl");
  await expect(ask).toContainText("Field rifle uses it and goes back to its base's own model");
  await page.screenshot({ path: info.outputPath("2-remove-ask.png") });
  await ask.getByRole("button", { name: "Remove" }).click();
  await expect(page.getByText("Removed v_plasma.mdl from your game.")).toBeVisible();
  expect(calls.find((c) => c.url.endsWith("/remove"))!.body).toEqual({ kind: "model", path: "models/custom/v_plasma.mdl" });
  await expect(pop.locator(".ws-model-row", { hasText: "custom/v_plasma.mdl" })).toHaveCount(0);

  // a fixed-up model dropped under the same name: Replace it, naming what changes and who uses it
  const dt = await page.evaluateHandle(() => {
    const d = new DataTransfer();
    d.items.add(new File([new Uint8Array([73, 68, 83, 84, 10, 0, 0, 0])], "v_plasma.mdl"));
    return d;
  });
  await page.dispatchEvent(".cs-model >> nth=0", "dragover", { dataTransfer: dt });
  await page.dispatchEvent(".cs-model >> nth=0", "drop", { dataTransfer: dt });
  await expect(ask).toContainText("You added a custom/v_plasma.mdl, custom/v_plasmaT.mdl before, and Field rifle uses it. Replace it with this one (the weapon gets the new one");
  await expect(ask.getByRole("button", { name: "Replace it" })).toBeVisible();
  await page.screenshot({ path: info.outputPath("3-replace-ask.png") });
  await ask.getByRole("button", { name: "Replace it" }).click();
  await expect(page.getByText("Replaced v_plasma.mdl: everything using it has the new one.")).toBeVisible();
  expect(calls.filter((c) => c.url.endsWith("/import")).at(-1)!.body).toMatchObject({ kind: "model", name: "v_plasma.mdl", replace: true });
  await expect(picker.locator(".cs-model-btn")).toContainText("custom/v_plasma.mdl");
  await page.screenshot({ path: info.outputPath("4-replaced.png") });
  expect(errors).toEqual([]);
});
