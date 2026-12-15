// Career's MVP reward as a gold trim (tools/skintrim.rs), looked at in Skin Studio's 3D view: run
// against a tools dev server whose LS_APP_DIR has the trim skins the ignored Rust test
// skintrim::tests::write_trim_skins made (the same function Career calls), on a copy of the game.
//   LS_SHOTS=<folder> LS_TRIM_TAG=cs npx playwright test skins2-trim --project large
// Pictures: each MVP skin first person, in hands and on the ground, plus the list with its Earned tag.
import { expect, test, type Page } from "@playwright/test";

const IGNORED = [/status of 404/, /Download the React DevTools/, /GPU stall due to ReadPixels/, /WebGL: too many errors/];
const TAG = process.env.LS_TRIM_TAG || "cs";

async function settle(page: Page) {
  await page.waitForTimeout(1500);
  await page.waitForFunction(() => !document.querySelector(".sks-show .spinner"), null, { timeout: 30_000 }).catch(() => undefined);
  await page.waitForTimeout(800);
}

test("MVP gold trim skins in the 3D view", async ({ page, request }) => {
  test.setTimeout(600_000);
  const problems: string[] = [];
  page.on("console", (m) => {
    if (m.type() === "error" && !IGNORED.some((r) => r.test(m.text()))) problems.push(`console: ${m.text()}`);
  });
  page.on("pageerror", (e) => problems.push(`crash: ${e.message}`));
  const list = (await (await request.get("/api/tools/skins/list")).json()) as { skins: { id: string; name: string; weapon: string; earned?: { label?: string } | null }[] };
  const trims = list.skins.filter((s) => s.name.startsWith("MVP gold trim"));
  expect(trims.length, "trim skins made by write_trim_skins").toBeGreaterThan(0);
  await page.goto(`/tools-dev.html?open=skins:${trims[0].weapon}`);
  await expect(page.locator(".sks-view canvas")).toBeVisible({ timeout: 30_000 });
  const yours = page.getByRole("button", { name: /^Your skins/ });
  for (const s of trims) {
    if ((await yours.getAttribute("aria-expanded")) !== "true") await yours.click();
    const row = page.getByRole("list", { name: "Saved skins" }).locator("li", { hasText: s.name });
    await expect(row.locator(".cs-tag")).toHaveText("Earned");
    if (s === trims[0] && process.env.LS_SHOTS) await page.screenshot({ path: `${process.env.LS_SHOTS}/trim-${TAG}-list-${page.viewportSize()!.width}.png` });
    await row.locator(".sks-saved-open").click();
    await expect(page.getByRole("textbox", { name: "Name" })).toHaveValue(s.name);
    if ((await yours.getAttribute("aria-expanded")) === "true") await yours.click();
    for (const slot of ["First person", "In hands", "On the ground"]) {
      const b = page.getByRole("radiogroup", { name: "Model" }).or(page.getByRole("group", { name: "Model" })).getByText(slot, { exact: true });
      if (!(await b.count())) continue;
      await b.first().click();
      await settle(page);
      if (process.env.LS_SHOTS) await page.locator(".sks-show").screenshot({ path: `${process.env.LS_SHOTS}/trim-${TAG}-${s.weapon}-${slot.replace(/ /g, "-").toLowerCase()}.png` });
    }
  }
  expect(problems).toEqual([]);
});
