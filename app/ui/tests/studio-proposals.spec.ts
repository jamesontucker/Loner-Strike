// The approved walkthrough proposals (walk-studio, c10): Creature Studio's one line beside the tabs
// and "New type…" on top of the list (the Weapon/Class Studio "Start from…" sheet), the type's own
// Duplicate / Remove beside its name, and one map picker in the map simulator and Mode balance.
// Every request is faked (walk-fakes.ts), so it runs on a Vite server with LS_API at a closed port:
//   LS_VITE_PORT=5317 npx playwright test studio-proposals --project large
// LS_SHOTS=<dir> also saves pictures at 1440x900, 1280x800 and 1024x680.
import { expect, test, type Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { fakeAll, openTool } from "./walk-fakes";

const SHOTS = process.env.LS_SHOTS;
if (SHOTS) mkdirSync(SHOTS, { recursive: true });
const SIZES: [number, number][] = [[1440, 900], [1280, 800], [1024, 680]];
async function shots(page: Page, name: string, keep?: () => Promise<void>) {
  if (!SHOTS) return;
  for (const [w, h] of SIZES) {
    await page.setViewportSize({ width: w, height: h });
    await page.waitForTimeout(500);
    if (keep) await keep();
    await page.screenshot({ path: `${SHOTS}/${name}-${w}x${h}.png` });
  }
  await page.setViewportSize({ width: 1440, height: 900 });
}
const noSideways = async (page: Page) => expect(await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)).toBeLessThanOrEqual(1);

async function open(page: Page, tool: string, problems: string[]) {
  page.on("pageerror", (e) => problems.push(e.message));
  await fakeAll(page, { kind: "normal" });
  await openTool(page, tool, false);
}

test("Creature Studio: one line beside the tabs, New type… opens Start from…, the type's actions beside its name", async ({ page }) => {
  const problems: string[] = [];
  await open(page, "creatures", problems);
  const list = page.getByRole("listbox", { name: "Creature types" });
  await expect(list).toBeVisible({ timeout: 30_000 });

  // the tabs and the line share a row; the line is one line at 1440 and 1280
  const row = page.locator(".cs-head-row");
  await expect(row.getByRole("button", { name: "Creature types" })).toBeVisible();
  await expect(row.locator(".cs-target")).toHaveText("Your creatures for Counter-Strike 1.6, on this computer. Playtest applies them. How it works ↗");
  for (const [w, h] of [[1440, 900], [1280, 800]]) {
    await page.setViewportSize({ width: w, height: h });
    const box = await row.boundingBox();
    expect(box!.height, `one row at ${w}`).toBeLessThan(48);
  }
  await page.setViewportSize({ width: 1440, height: 900 });
  // New type… is the list's first thing; the old dropdown is gone; the NPC pointer is under the list
  const aside = page.locator(".cs-list");
  await expect(aside.locator(":scope > *").first()).toHaveText("New type…");
  await expect(page.getByRole("combobox", { name: "New from a template" })).toHaveCount(0);
  await expect(aside.locator(".cs-npc-hint")).toContainText("Making a talking character");
  await noSideways(page);
  await shots(page, "creatures-normal");

  // the type's own actions beside its name: a built-in that's unchanged has nothing to put back
  await list.getByRole("option", { name: /^Zombie/ }).click();
  const own = page.locator(".cs-main .sk-own");
  await expect(own.getByRole("button", { name: "Duplicate Zombie" })).toBeEnabled();
  await expect(own.getByRole("button", { name: "Put back" })).toBeDisabled();
  await expect(page.locator(".cs-main .sk-item").getByRole("button", { name: "Picture card" })).toBeVisible();
  // a type of your own: Remove ‹name›, red; Publish… and Send to servers… in the bar, Export in More
  await list.getByRole("option", { name: /Swamp Thing/ }).click();
  await expect(own.getByRole("button", { name: /^Remove The Swamp Thing/ })).toHaveClass(/danger/);
  const bar = page.locator(".tl-actionbar");
  await expect(bar.getByRole("button", { name: "Send to servers…" })).toBeEnabled();
  await bar.getByRole("button", { name: /More/ }).click();
  await expect(bar.getByRole("button", { name: "Publish…" })).toBeEnabled();
  await expect(page.getByRole("menuitem", { name: /Export/ })).toBeVisible();
  await page.keyboard.press("Escape");

  // New type…: the same sheet as Weapon and Class Studio, the game's types as cards and a blank one
  await page.getByRole("button", { name: "New type…" }).click();
  const sheet = page.getByRole("dialog", { name: "Start from…" });
  await expect(sheet.locator(".sk-card")).toHaveText([/^Zombie/, /^Runner/, /^Brute/, /^Spitter/, /^Hound/, /^A blank creature/]);
  await expect(sheet.locator('[data-starter="runner"]')).toContainText("Runner");
  await shots(page, "creatures-new-sheet");
  await sheet.locator('[data-starter="runner"]').click();
  await expect(sheet).toHaveCount(0);
  // then the name, as before (Duplicate's dialog)
  let ask = page.getByRole("alertdialog");
  await expect(ask).toContainText("it starts as a copy of Runner");
  await ask.getByRole("button", { name: "Make it" }).click();
  await expect(page.locator(".cs-main h3")).toHaveText("Runner (copy)");
  await expect(list.getByRole("option", { selected: true })).toContainText("my_runner_2");
  // a blank one: an average zombie under a name of its own
  await page.getByRole("button", { name: "New type…" }).click();
  await page.getByRole("dialog", { name: "Start from…" }).locator(".sk-card", { hasText: "A blank creature" }).click();
  ask = page.getByRole("alertdialog");
  await expect(ask.getByRole("textbox", { name: "Type name" })).toHaveAttribute("placeholder", "my_creature_2");
  await ask.getByRole("button", { name: "Make it" }).click();
  await expect(page.locator(".cs-main h3")).toHaveText("My creature");
  // Cancel closes the sheet without a new type
  const count = await list.getByRole("option").count();
  await page.getByRole("button", { name: "New type…" }).click();
  await page.getByRole("dialog", { name: "Start from…" }).getByRole("button", { name: "Cancel" }).click();
  await expect(page.getByRole("dialog", { name: "Start from…" })).toHaveCount(0);
  await expect(list.getByRole("option")).toHaveCount(count);
  await page.getByRole("button", { name: "Undo changes" }).click();
  expect(problems).toEqual([]);
});

for (const tool of ["health", "balance"])
  test(`${tool}: one map picker, type to narrow, badges, keys`, async ({ page }) => {
    const problems: string[] = [];
    await open(page, tool, problems);
    const box = page.getByRole("combobox", { name: "Map" });
    await expect(box).toBeVisible({ timeout: 30_000 });
    // one control for the map (the old search box and dropdown are gone)
    await expect(page.getByRole("searchbox", { name: "Find a map" })).toHaveCount(0);
    await expect(page.locator(".health-setup select[aria-label='Map']")).toHaveCount(0);
    await noSideways(page);
    await shots(page, `${tool}-picker`);

    // open: every map with the badges the map tools show (no nav: says so; missing textures: says so)
    await box.click();
    const listbox = page.getByRole("listbox", { name: "Map" });
    await expect(listbox.getByRole("option")).toHaveCount(6);
    await expect(listbox.getByRole("option", { name: /surf_ski_2/ })).toContainText("No bot nav: bots don't know it yet");
    await expect(listbox.getByRole("option", { name: /de_aztec/ })).toContainText("1 texture file missing");
    await expect(listbox.getByRole("option", { name: /de_dust2/ })).toContainText("Has bot nav");
    // type to narrow; the first match is on; arrow keys and Enter pick
    await box.fill("de_");
    await expect(listbox.getByRole("option")).toHaveCount(4);
    await shots(page, `${tool}-picker-open`, async () => {
      if (!(await listbox.isVisible())) {
        await box.click();
        await box.fill("de_");
      }
    });
    await box.press("ArrowDown");
    await box.press("Enter");
    await expect(listbox).toHaveCount(0);
    await expect(box).toHaveValue("de_dust2"); // (sorted: de_aztec, de_dust2, ...)
    // the map's details load as before
    await expect(page.getByRole("combobox", { name: "Game mode" })).toBeVisible();
    if (tool === "health") await expect(page.getByRole("button", { name: "Run the simulation" })).toBeEnabled();
    await shots(page, `${tool}-picked`);
    // Escape puts the picked map back; a click on an option picks it
    await box.click();
    await box.fill("zzz");
    await expect(listbox).toContainText("No maps match “zzz”.");
    await box.press("Escape");
    await expect(box).toHaveValue("de_dust2");
    await box.click();
    await listbox.getByRole("option", { name: /de_nuke/ }).click();
    await expect(box).toHaveValue("de_nuke");
    // then the recent maps come first
    await box.click();
    await expect(listbox.locator(".tl-mc-group").first()).toHaveText("Recently used");
    await expect(listbox.getByRole("option").first()).toContainText("de_nuke");
    await page.keyboard.press("Escape");
    expect(problems).toEqual([]);
  });
