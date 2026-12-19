// The map simulator's report for a run that didn't finish, and coming back to the simulator
// later (mapsim-fix-120, the owner's 2026-12-18 screenshot: a Nov 15 report that said "The
// server crashed" opened by itself when they went to Create > Map simulator).
// Its two reports are fixtures, tests/fixtures/health (the Tools dev server copies them into its
// app folder as it starts: devserve.rs seed_health_reports):
//   1794812899013  a 2-minute run whose console had a retried start's "Unable to initialize Steam"
//                  (the owner's Nov 15 report, nothing of their computer in it)
//   1797659000000  a 5-minute run whose hidden server crashed after 2 min (endedEarly + Host_Error)
//   npx playwright test tests/sim-failed.spec.ts --project large --project small --project webkit
// LS_SHOTS: a folder for the screenshots.
import { expect, test, type Page } from "@playwright/test";

const OLD = "1794812899013";
const CRASHED = "1797659000000";

/** The fixture report is on the dev server (a dev server older than the seeding: restart it). */
async function seeded(page: Page, id: string) {
  const r = await page.request.get(`/api/tools/health/report/${id}`);
  expect((await r.json()).report, `report ${id} from tests/fixtures/health isn't on the dev server: restart it`).toBeTruthy();
}
const shot = (page: Page, name: string, info: { project: { name: string }; outputPath: (s: string) => string }) =>
  page.screenshot({ path: `${process.env.LS_SHOTS ?? info.outputPath("")}/${name}-${info.project.name}.png`, fullPage: true });

test("a run whose server crashed says plainly that it failed, why, and offers Run again", async ({ page }, info) => {
  await seeded(page, CRASHED);
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await page.goto(`/tools-dev.html?open=health:report:${CRASHED}`);
  await expect(page.getByRole("heading", { name: "The map", exact: false })).toBeVisible();
  await page.waitForTimeout(1500);
  await shot(page, "sim-crashed-report", info);
  const banner = page.getByRole("alert");
  await expect(banner).toContainText("This run didn't finish");
  await expect(banner).toContainText("The hidden server crashed after 2 min 1 s of play");
  await expect(banner).toContainText("only 2 min 1 s of the 5 min run was recorded");
  await expect(page.locator(".health-report-head .health-verdict")).toHaveText("Didn't finish");
  // the banner says it once: not again as findings
  await expect(page.locator(".health-finding", { hasText: "The check ended early" })).toHaveCount(0);
  await expect(page.locator(".health-finding", { hasText: "engine error" })).toHaveCount(0);
  // every part from the recording is marked partial
  for (const h of ["The map", "The numbers"]) await expect(page.getByRole("heading", { name: h }).locator(".health-partial")).toBeVisible();
  // Run again: the same map, mode, bots and length
  let asked: Record<string, unknown> | null = null;
  await page.route("**/api/tools/health/start", async (route) => {
    asked = route.request().postDataJSON();
    await route.fulfill({ json: { ok: true, id: "1" } });
  });
  await banner.getByRole("button", { name: "Run again" }).click();
  await expect.poll(() => asked).not.toBeNull();
  expect(asked).toMatchObject({ map: "de_dust2", mode: "classic", minutes: 5, bots: 12 });
  // the list says it didn't finish too
  await page.goto("/tools-dev.html?open=health:de_dust2");
  const row = page.locator(".health-row", { hasText: "crashed after" });
  await expect(row).toBeVisible();
  await expect(row.locator(".health-verdict")).toHaveText("Didn't finish");
  await shot(page, "sim-list", info);
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(wide).toBeLessThanOrEqual(1);
  expect(errors).toEqual([]);
});

test("an old report whose retried start couldn't reach Steam isn't called a crash", async ({ page }, info) => {
  await seeded(page, OLD);
  await page.goto(`/tools-dev.html?open=health:report:${OLD}`);
  await expect(page.getByRole("heading", { name: "The map", exact: false })).toBeVisible();
  await page.waitForTimeout(1500);
  await shot(page, "sim-old-steam-report", info);
  await expect(page.locator(".health-report-head")).not.toContainText("crashed");
  await expect(page.locator(".health-report-head")).not.toContainText("Unable to initialize Steam");
  await expect(page.getByRole("alert")).toHaveCount(0);
});

test("going back to the Map simulator later opens it, not the report left open last time", async ({ page }, info) => {
  await seeded(page, OLD);
  // as the owner's app had it: the last place in the simulator was that report
  await page.goto("/tools-dev.html?open=overview");
  await page.evaluate((id) => localStorage.setItem("ls.tools.last.health", `health:report:${id}`), OLD);
  await page.goto("/tools-dev.html?open=health");
  await page.waitForTimeout(1500);
  await shot(page, "sim-come-back", info);
  await expect(page.getByRole("heading", { name: "Simulate a match" })).toBeVisible();
  await expect(page.locator(".health-report-head")).toHaveCount(0);
  // a report seen now: next time the simulator opens on its map
  await page.goto(`/tools-dev.html?open=health:report:${OLD}`);
  await expect(page.locator(".health-report-head")).toBeVisible();
  await expect.poll(() => page.evaluate(() => localStorage.getItem("ls.tools.last.health"))).toBe("health:de_dust2");
});
