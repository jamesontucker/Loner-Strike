// Weapon Studio with numbers half typed: every number field empty, 0, negative, huge and not a number,
// with each chart and the range open. Nothing crashes, no NaN is shown, and a preview that fails takes
// neither the form nor its unsaved edits with it.
import { expect, test } from "@playwright/test";
import { fakeModels } from "./range-models";
import { fakeStudios } from "./studio-fakes";

test.beforeEach(async ({ page }) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
});

test("a half-typed number never breaks the page", async ({ page }) => {
  test.setTimeout(240_000);
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await fakeStudios(page);
  await fakeModels(page);
  await page.goto("/tools-dev.html?open=weapons");
  for (const gun of [0, 2]) {
    await page.locator("button.cs-item").nth(gun).click();
    const tabs = page.locator(".ws-show").getByRole("group", { name: "Show" }).getByRole("button");
    await expect(tabs.first()).toBeVisible({ timeout: 30_000 });
    for (let t = 0; t < (await tabs.count()); t++) {
      await tabs.nth(t).click();
      await page.evaluate(() => document.querySelectorAll("details").forEach((d) => (d.open = true)));
      const bad = await page.evaluate(async () => {
        const out: string[] = [];
        const set = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
        const list = () => [...document.querySelectorAll<HTMLInputElement>(".ws-traits input[type=number]")];
        const tick = () => new Promise((ok) => requestAnimationFrame(() => setTimeout(ok, 0)));
        for (let i = 0; i < list().length; i++) {
          const was = list()[i].value, label = list()[i].getAttribute("aria-label");
          for (const v of ["", "0", "-5", "99999999", "1e", ".5"]) {
            const el = list()[i];
            if (!el) break;
            set.call(el, v);
            el.dispatchEvent(new Event("input", { bubbles: true }));
            await tick();
            const text = document.querySelector(".ws")?.textContent ?? "(the page is gone)";
            if (/NaN|Infinity|undefined|the page is gone/.test(text) || document.querySelector(".sk-failed") || /NaN/.test(document.querySelector(".ws-show")?.innerHTML ?? "")) out.push(`${label} = "${v}"`);
          }
          const el = list()[i];
          if (el) {
            set.call(el, was);
            el.dispatchEvent(new Event("input", { bubbles: true }));
          }
        }
        return out;
      });
      expect(bad, `${gun}: ${await tabs.nth(t).textContent()}`).toEqual([]);
    }
  }
  expect(errors).toEqual([]);
});

test("a preview that fails leaves the form and its edits", async ({ page }) => {
  await fakeStudios(page);
  await fakeModels(page);
  // (a chart that throws, as a bug would)
  await page.route("**/weapons/WeaponCharts.tsx*", async (r) => {
    const a = await r.fetch();
    return r.fulfill({ response: a, body: (await a.text()).replace(/export function SprayChart\([^)]*\)\s*\{/, (m) => `${m} throw new Error("a bug");`) });
  });
  await page.goto("/tools-dev.html?open=weapons");
  await expect(page.locator(".rg-view canvas")).toBeVisible({ timeout: 30_000 });
  const name = page.getByRole("textbox", { name: "Name", exact: true });
  await name.fill("Half done");
  await page.getByRole("button", { name: "Recoil", exact: true }).click();
  await expect(page.locator(".sk-failed")).toContainText("Your changes are safe");
  await expect(name).toHaveValue("Half done");
  await expect(page.getByRole("button", { name: "Save", exact: true })).toBeEnabled();
});
