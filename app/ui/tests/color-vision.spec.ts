// Settings › Accessibility › Color vision (cvd.ts, cvd.css): picking a mode puts it on at once,
// saves it in the app's preferences, keeps it after a reload, and adds shapes where color alone
// said something (a trouble dot becomes a triangle, lost rounds are hatched). The palettes' contrast
// and how far apart they stay for each eye: scripts/cvd-check.mjs. Against the whole fake app:
//   LS_VITE_PORT=5300 npm run fake:app   then   LS_FAKE_APP=1 LS_VITE_PORT=5300 npx playwright test -c tests/bots.config.ts color-vision
import { expect, test } from "@playwright/test";
import { settingsPart } from "./app-fakes";

test.skip(!process.env.LS_FAKE_APP, "needs the fake app (tests/fake-app): run with LS_FAKE_APP=1");

test("a color vision mode: on at once, saved, kept after a reload, shapes added; Usual colors takes it off", async ({ page }) => {
  const saved: unknown[] = [];
  await page.route("**/api/app/prefs", async (r) => {
    if (r.request().method() === "POST") saved.push(r.request().postDataJSON());
    return r.fallback();
  });
  await page.addInitScript(() => (localStorage.setItem("ls.navMoved", "done"), localStorage.setItem("ls.section", "settings"), localStorage.setItem("ls-seen-version", "2.0.0")));
  await page.goto("/");
  await settingsPart(page, "accessibility");
  const group = page.getByRole("radiogroup", { name: "Color vision" });
  await group.scrollIntoViewIfNeeded();
  await expect(group.getByRole("radio", { name: /Usual colors/ })).toHaveAttribute("aria-checked", "true");
  await group.getByRole("radio", { name: /deuteranopia/ }).click();
  await expect(page.locator("html")).toHaveAttribute("data-cvd", "deuteranopia");
  await expect.poll(() => saved).toContainEqual({ color_vision: "deuteranopia" });
  // the preview: a trouble dot is a triangle, a lost round hatched
  const warn = page.locator(".cv-preview .side-dot.warn");
  await expect(warn).toHaveCSS("clip-path", /polygon/);
  await expect(page.locator(".cv-preview .cv-r.lost")).toHaveCSS("background-image", /repeating-linear-gradient/);
  // good and bad text: blue and orange for this eye
  const ok = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--ok").trim());
  expect(ok).toBe("#a9d4ff");
  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("data-cvd", "deuteranopia");
  await page.getByRole("radiogroup", { name: "Color vision" }).getByRole("radio", { name: /Usual colors/ }).click();
  await expect(page.locator("html")).not.toHaveAttribute("data-cvd", /./);
  await expect.poll(() => saved).toContainEqual({ color_vision: "normal" });
  await expect(warn).not.toHaveCSS("clip-path", /polygon/);
});
