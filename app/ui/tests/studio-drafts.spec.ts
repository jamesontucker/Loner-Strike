// Weapon Studio and Class Studio: unsaved work survives the app closing (common/drafts.tsx), however it
// was made: a start card, a preset, the Modes parts. Recover brings it back unsaved, saving forgets
// the copy. What's changed in the modes is kept with the rest.
import { fakeModels } from "./range-models";
import { expect, test, type Page } from "@playwright/test";
import { classStatus, fakeStudios, weaponStatus } from "./studio-fakes";

test.beforeEach(async ({ page }) => {
  // (the weapons' list is on the page in a window this wide)
  if (page.viewportSize()!.width < 1240) await page.setViewportSize({ width: 1240, height: 760 });
});

type Kept = { name: string; data: { game?: string; mode?: string; list?: unknown } };
async function open(page: Page, studio: string) {
  const sent = await fakeStudios(page, { weapons: weaponStatus(), classes: classStatus() });
  const kept: Record<string, Kept> = {};
  await page.route("**/api/tools/drafts/**", (r) => {
    const [, tool, gone] = /drafts\/([a-z-]+)(\/discard)?$/.exec(new URL(r.request().url()).pathname)!;
    if (gone) delete kept[tool];
    else if (r.request().method() === "POST") kept[tool] = r.request().postDataJSON() as Kept;
    else return r.fulfill({ json: kept[tool] ? { found: true, time: 1_796_000_000, ...kept[tool] } : { found: false } });
    return r.fulfill({ json: { ok: true } });
  });
  await fakeModels(page);
  await start(page, studio);
  return { sent, kept };
}
const start = async (page: Page, studio: string) => {
  await page.goto(`/tools-dev.html?open=${studio}`);
  // (opened again, it's on the tab it was on)
  await expect(page.locator(studio === "classes" ? ".cl-tabs, .ws-modes" : ".cs-new, .ws-modes").first()).toBeVisible({ timeout: 30_000 });
};
const recover = (page: Page) => page.locator(".tools-draft").getByRole("button", { name: "Recover" });

{
  const s = { studio: "weapons", starter: "rocket_launcher" };
  test(`${s.studio}: a new one from a card comes back after a crash`, async ({ page }) => {
    const { sent, kept } = await open(page, s.studio);
    await page.getByRole("button", { name: /^New (class|weapon)…/ }).click();
    await page.locator(`[data-starter="${s.starter}"]`).click();
    await page.locator('[data-section="look"]').getByRole("textbox").fill("Keep me");
    await expect(page.getByRole("option", { name: /Keep me/ })).toBeVisible();
    await expect.poll(() => kept[s.studio]?.data.list, { timeout: 25_000 }).toContainEqual(expect.objectContaining({ name: "keep_me" }));
    // (closed without saving)
    await start(page, s.studio);
    await expect(page.getByRole("option", { name: /Keep me/ })).toHaveCount(0);
    await recover(page).click();
    await expect(page.getByRole("option", { name: /Keep me/ })).toBeVisible();
    await page.getByRole("button", { name: "Save", exact: true }).click();
    await expect.poll(() => (sent[s.studio][0]?.[s.studio] as { name: string }[])?.some((x) => x.name === "keep_me")).toBe(true);
    await expect.poll(() => kept[s.studio]).toBeUndefined();
  });

}

test("weapons: what's changed in the modes waits for Save, comes back after a crash, and Undo takes it back", async ({ page }) => {
  const { sent, kept } = await open(page, "weapons");
  const tab = (name: string) => page.locator(".tl-head").getByRole("button", { name, exact: true }).click();
  const rows = page.locator(".ws-offers tbody tr"), sheet = page.getByRole("dialog", { name: /^Weapons in/ });
  const add = async () => {
    await page.getByRole("button", { name: "Add weapons…" }).click();
    await sheet.getByRole("checkbox").first().check();
    await sheet.getByRole("button", { name: "Done" }).click();
    await expect(rows).toHaveCount(1);
  };
  await tab("Modes");
  await expect(rows).toHaveCount(0);
  await add();
  // another mode and the other tab keep it
  await page.getByRole("option", { name: /^Deathmatch/ }).click();
  await tab("Weapons & items");
  await tab("Modes");
  await expect(rows).toHaveCount(1);
  await expect.poll(() => kept.weapons?.data, { timeout: 25_000 }).toMatchObject({ game: "Counter-Strike 1.6", modes: { classic: [{ give: "buy" }] } });
  expect(sent.weaponModes).toEqual([]);
  // closed without saving
  await start(page, "weapons");
  await tab("Modes");
  await expect(rows).toHaveCount(0);
  await recover(page).click();
  await expect(rows).toHaveCount(1);
  await page.getByRole("button", { name: "Undo changes" }).click();
  await expect(rows).toHaveCount(0);
  await add();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.weaponModes[0]).toMatchObject({ mode: "classic", offers: [{ give: "buy" }] });
  // (only the mode's list changed)
  expect(sent.weapons).toEqual([]);
  await expect.poll(() => kept.weapons).toBeUndefined();
});

test("weapons: a mode's list kept by an earlier version can still be recovered", async ({ page }) => {
  const { sent, kept } = await open(page, "weapons");
  kept["weapon-modes"] = { name: "Classic", data: { game: "Counter-Strike 1.6", mode: "classic", list: [{ weapon: "rifle", price: 500, team: null, give: "buy" }] } };
  await start(page, "weapons");
  await recover(page).click();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.weaponModes[0]).toMatchObject({ mode: "classic", offers: [{ weapon: "rifle", price: 500 }] });
});

test("classes: a new one from a card (and its presets) comes back after a crash", async ({ page }) => {
  const { sent, kept } = await open(page, "classes");
  const make = page.getByRole("button", { name: "+ New class" });
  if (!(await make.isVisible())) await page.locator(".cl-switch").click();
  await make.click();
  await page.locator('[data-starter="medic"]').click();
  await page.keyboard.type("Keep me");
  await page.getByRole("tab", { name: "Stats" }).click();
  await page.getByRole("button", { name: "Tough" }).click();
  await expect.poll(() => kept.classes?.data.list, { timeout: 25_000 }).toContainEqual(expect.objectContaining({ name: "keep_me", display: "Keep me", health: 200 }));
  // (closed without saving)
  await start(page, "classes");
  await expect(page.locator(".cl-card", { hasText: "Keep me" })).toHaveCount(0);
  await recover(page).click();
  await expect(page.locator(".tl-actionbar")).toContainText("Unsaved changes");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => (sent.classes[0]?.classes as { name: string }[])?.some((x) => x.name === "keep_me")).toBe(true);
  await expect.poll(() => kept.classes).toBeUndefined();
});

test("classes: what's changed in the modes waits for Save, comes back after a crash, and Undo takes it back", async ({ page }) => {
  const { sent, kept } = await open(page, "classes");
  const sheet = page.getByRole("dialog");
  const look = async () => {
    await page.getByRole("tab", { name: "Who" }).click();
    await page.getByRole("button", { name: "Add to modes…" }).first().click();
  };
  await look();
  await sheet.getByRole("checkbox", { name: "Classic" }).check();
  await sheet.getByRole("button", { name: "Done" }).click();
  await expect.poll(() => kept.classes?.data, { timeout: 25_000 }).toMatchObject({ game: "Counter-Strike 1.6", modes: { classic: { classes: [{ class: "scout", team: "any" }] } } });
  expect(sent.classModes).toEqual([]);
  // closed without saving
  await start(page, "classes");
  await page.getByRole("tab", { name: "Who" }).click();
  await expect(page.getByText("Nobody can pick it yet")).toBeVisible();
  await recover(page).click();
  await expect(page.getByText(/Everyone can pick it in Classic/)).toBeVisible();
  await page.getByRole("button", { name: "Undo changes" }).click();
  await expect(page.getByText("Nobody can pick it yet")).toBeVisible();
  await look();
  await sheet.getByRole("checkbox", { name: "Classic" }).check();
  await sheet.getByRole("button", { name: "Done" }).click();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.classModes[0]).toMatchObject({ mode: "classic" });
  await expect.poll(() => kept.classes).toBeUndefined();
});

test("classes: a mode's list kept by an earlier version can still be recovered", async ({ page }) => {
  const { sent, kept } = await open(page, "classes");
  kept["class-modes"] = { name: "Classic", data: { game: "Counter-Strike 1.6", mode: "classic", list: { pick: "random", when: "spawn", change: "next", classes: [{ class: "tank", team: "ct" }] } } };
  await start(page, "classes");
  await recover(page).click();
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.classModes[0]).toMatchObject({ mode: "classic", pick: "random", classes: [{ class: "tank", team: "ct" }] });
});
