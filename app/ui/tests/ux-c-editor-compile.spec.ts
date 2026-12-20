// UX audit C (2.0): Compile puts the map in the game (or says why not), and Publish compiles a map
// that isn't in the game into it first.
//   npx playwright test -c tests/ux-c.config.ts ux-c-editor-compile
import { expect, test } from "@playwright/test";
import { compileButton, compileTab, editor, shot, started } from "./ux-c-editor-fakes";

test("Compile asks for the map to go into the game too, and writes its .res when it's there", async ({ page }) => {
  const asked = await editor(page);
  await compileTab(page);
  await compileButton(page).click();
  // (a plain compile asks for the game too, when it can; a playtest's spawn isn't added)
  await expect.poll(() => started(asked).length).toBe(1);
  expect(started(asked)[0].body).toMatchObject({ installIfCan: true, install: false });
  await expect.poll(() => asked.some((a) => a.path === "/api/tools/doctor/aim_duel/res")).toBe(true);
  await expect(page.getByText("Compiled aim_duel in 14 sec. It's in your game.")).toBeVisible();
});

test("a compile that can't go into the game doesn't write a .res", async ({ page }) => {
  const asked = await editor(page, { result: { installed: false, notInGame: "aim_duel came from Community." } });
  await compileTab(page);
  await compileButton(page).click();
  await expect(page.getByText("Compiled aim_duel in 14 sec.", { exact: true })).toBeVisible();
  expect(asked.some((a) => a.path.includes("/doctor/"))).toBe(false);
});

test("Publish on a map that isn't in the game compiles it in first, then opens Publish", async ({ page }) => {
  const asked = await editor(page, { inGame: false });
  await page.locator(".ed-menubar, .editor-bar").getByRole("button", { name: "Publish…" }).first().click();
  const dialog = page.getByRole("dialog").or(page.getByRole("alertdialog")).first();
  await expect(dialog).toContainText("isn't in your game yet");
  await shot(page, "publish-asks");
  await dialog.getByRole("button", { name: "Compile and publish" }).click();
  await expect.poll(() => started(asked).length).toBe(1);
  expect(started(asked)[0].body).toMatchObject({ installIfCan: true });
  await expect.poll(() => asked.some((a) => a.path === "/api/tools/community/publish/aim_duel")).toBe(true);
});

test("Publish on a map that's in the game goes straight there", async ({ page }) => {
  const asked = await editor(page, { inGame: true });
  await page.locator(".ed-menubar, .editor-bar").getByRole("button", { name: "Publish…" }).first().click();
  await expect.poll(() => asked.some((a) => a.path === "/api/tools/community/publish/aim_duel")).toBe(true);
  expect(started(asked)).toHaveLength(0);
});
