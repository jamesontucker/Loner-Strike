// Settings › Game › Maps: "Make radars for maps that don't have one" (tools/autoradar.rs), on by
// default; the switch saves auto_radar; while one is made the line says which map; a radar made
// shows a quiet note. Against the whole fake app:
//   LS_VITE_PORT=5300 npm run fake:app   then   LS_FAKE_APP=1 LS_VITE_PORT=5300 npx playwright test -c tests/bots.config.ts auto-radar
import { expect, test } from "@playwright/test";
import { settingsPart, shot } from "./app-fakes";

test.skip(!process.env.LS_FAKE_APP, "needs the fake app (tests/fake-app): run with LS_FAKE_APP=1");

const open = async (page: import("@playwright/test").Page, q = "") => {
  await page.addInitScript(() => (localStorage.setItem("ls.navMoved", "done"), localStorage.setItem("ls.section", "settings"), localStorage.setItem("ls-seen-version", "2.0.0")));
  await page.goto(`/${q}`);
  await settingsPart(page, "game");
};

test("the switch: on by default, saved when turned off, with its help", async ({ page }) => {
  const saved: unknown[] = [];
  await page.route("**/api/app/prefs", async (r) => {
    if (r.request().method() === "POST") saved.push(r.request().postDataJSON());
    return r.fallback();
  });
  await open(page);
  const sw = page.getByRole("switch", { name: "Make radars for maps that don't have one" });
  await sw.scrollIntoViewIfNeeded();
  await expect(sw).toHaveAttribute("aria-checked", "true");
  await expect(page.getByText("One that's already there is never replaced.", { exact: false })).toBeVisible();
  await shot(page, "auto-radar-setting");
  await sw.click();
  await expect.poll(() => saved).toContainEqual({ auto_radar: false });
  await expect(sw).toHaveAttribute("aria-checked", "false");
  await sw.click();
  await expect.poll(() => saved).toContainEqual({ auto_radar: true });
});

test("making one: the map it's on, then a quiet note when it's made", async ({ page }) => {
  // (the page asks every 20 s while nothing is being made)
  test.setTimeout(60_000);
  await open(page, "?radar=working");
  await expect(page.getByRole("status").filter({ hasText: "Making a radar for ze_dustwood_lb" })).toBeVisible();
  await shot(page, "auto-radar-working");
  // (at first: nothing made since the window opened; a few seconds on, one made)
  const t0 = Date.now();
  await page.route("**/api/tools/radar-auto", (r) => r.fulfill({ json: Date.now() - t0 < 3000 ? { on: true, working: null, queued: 0, seq: 4, made: [] } : { on: true, working: null, queued: 0, seq: 5, made: [{ seq: 5, map: "ze_dustwood_lb", at: 1765318000 }] } }));
  await page.goto("/?radar=made");
  await settingsPart(page, "game");
  await expect(page.getByText("Made a radar for ze_dustwood_lb")).toBeVisible({ timeout: 30_000 });
  await shot(page, "auto-radar-made-note");
});
