// Skin Studio: a sticker dragged over the model is one undo step for the whole press, from the press
// to its let-go, however long it pauses on the way (a pause of over a second mid-drag splits nothing),
// and a press lost mid-drag (Alt+Tab with the button held) ends it there, as one step. Undo puts
// the sticker back where the press found it; Redo where it was let go.
// Runs against the dev server's LS_TEST_GAME (a copy of the game's models), in Chromium and WebKit:
//   npx playwright test skin-sticker-undo --project large
//   LS_WEBKIT_ALL=1 npx playwright test skin-sticker-undo --project webkit
import { expect, test, type Page } from "@playwright/test";

type Pt = [number, number];
const stickerList = (page: Page) => page.getByRole("listbox", { name: "Stickers on this model" }).getByRole("option");

/** Two spots on the model, apart, where a press lands on its surface (the view in the window, the
 *  spot not under anything else). */
async function spotsOnModel(page: Page): Promise<[Pt, Pt]> {
  await page.locator(".sks-view canvas").scrollIntoViewIfNeeded();
  const found = await page.evaluate(() => {
    const pick = (window as unknown as { __lsSkinPick?: { current: ((x: number, y: number) => unknown) | null } }).__lsSkinPick?.current;
    const canvas = document.querySelector(".sks-view canvas")!;
    const c = canvas.getBoundingClientRect();
    const on: [number, number][] = [];
    if (!pick) return on;
    for (let fy = 0.3; fy <= 0.7; fy += 0.04) for (let fx = 0.15; fx <= 0.85; fx += 0.02) {
      const p: [number, number] = [c.left + c.width * fx, c.top + c.height * fy];
      if (p[1] < innerHeight - 2 && p[0] < innerWidth - 2 && document.elementFromPoint(...p) === canvas && pick(...p)) on.push(p);
    }
    return on;
  });
  expect(found.length, "the model is under the view's middle").toBeGreaterThan(4);
  // (the two farthest apart along the gun, both on it)
  const ys = found.map((p) => p[1]).sort((a, b) => a - b);
  const row = found.filter((p) => Math.abs(p[1] - ys[Math.floor(ys.length / 2)]) < 1);
  row.sort((a, b) => a[0] - b[0]);
  const a = row[Math.floor(row.length * 0.2)], b = row[Math.floor(row.length * 0.8)];
  expect(b[0] - a[0], "room on the model to drag").toBeGreaterThan(30);
  return [a, b];
}

test("a sticker drag is one undo step however long it pauses; a lost press ends it as one step", async ({ page }) => {
  test.setTimeout(180_000);
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  // where the sticker is: the last layers the page sent to be drawn on the model
  let at = "";
  page.on("request", (r) => {
    if (!r.url().includes("/api/tools/skins/decals")) return;
    const l = (r.postDataJSON() as { layers?: { point?: number[] }[] } | null)?.layers?.[0]?.point;
    if (l) at = JSON.stringify(l);
  });
  await page.addInitScript(() => window.addEventListener("pointerdown", (e) => ((window as unknown as { __pid: number }).__pid = e.pointerId), true));
  await page.goto("/tools-dev.html?open=skins:ak47");
  await expect(page.getByRole("listbox", { name: "Textures" }).getByRole("option").first()).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".sks-view canvas")).toBeVisible({ timeout: 30_000 });
  await page.getByRole("radiogroup", { name: "Model" }).or(page.getByRole("group", { name: "Model" })).getByText("In hands").click();
  await page.getByRole("tab", { name: /Stickers/ }).click();
  await page.getByRole("combobox", { name: "Add shape…" }).selectOption("star");
  await expect(stickerList(page)).toHaveCount(1);
  await expect.poll(() => at, { timeout: 20_000 }).not.toBe("");
  await page.waitForTimeout(1500);
  const undo = page.getByRole("button", { name: "Undo", exact: true });
  const redo = page.getByRole("button", { name: "Redo", exact: true });
  let [a, b] = await spotsOnModel(page);
  let mid: Pt = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
  const pick = async () => {
    // (a click on the picked one puts it down again)
    if ((await stickerList(page).first().getAttribute("aria-selected")) !== "true") await stickerList(page).first().click();
    await expect(stickerList(page).first()).toHaveAttribute("aria-selected", "true");
  };

  // pressed at a, half way, a pause well over the old 600 ms, the rest of the way to b, let go
  await pick();
  const p0 = at;
  await page.mouse.move(...a);
  await page.mouse.down();
  await page.mouse.move(...mid, { steps: 6 });
  await expect.poll(() => at, { message: "the sticker follows the drag" }).not.toBe(p0);
  await page.waitForTimeout(1400);
  await page.mouse.move(...b, { steps: 6 });
  await page.waitForTimeout(900);
  await page.mouse.up();
  await page.waitForTimeout(1000);
  const p1 = at;
  expect(p1).not.toBe(p0);
  // one Undo takes the whole press back; one Redo brings all of it again
  await undo.click();
  await expect.poll(() => at, { message: "one Undo: where the press found it" }).toBe(p0);
  await expect(stickerList(page)).toHaveCount(1);
  await redo.click();
  await expect.poll(() => at, { message: "one Redo: where it was let go" }).toBe(p1);

  // lost mid-drag (after a pause): ends where it got to, as one step, and follows the mouse no more
  await pick();
  // (found again: in a small window the buttons' clicks can scroll the page)
  [a, b] = await spotsOnModel(page);
  mid = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
  await page.mouse.move(...b);
  await page.mouse.down();
  await page.mouse.move(...mid, { steps: 6 });
  await expect.poll(() => at).not.toBe(p1);
  await page.waitForTimeout(900);
  await page.mouse.move(...a, { steps: 4 });
  await page.waitForTimeout(400);
  await page.evaluate(() => window.dispatchEvent(new Event("blur")));
  await page.waitForTimeout(900);
  const p2 = at;
  await page.mouse.move(...mid, { steps: 6 });
  await page.waitForTimeout(900);
  expect(at, "nothing follows after the press is lost").toBe(p2);
  await page.mouse.up();
  await page.waitForTimeout(600);
  await undo.click();
  await expect.poll(() => at, { message: "one Undo: where the lost press found it" }).toBe(p1);
  await undo.click();
  await expect.poll(() => at).toBe(p0);
  expect(errors, errors.join("\n")).toEqual([]);
});
