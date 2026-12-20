// UX audit C (2.0): after a compile, one quiet row at the top of the Compile panel says where the
// map is (in the game or not, and why), whether the bots know it, and what's next.
//   npx playwright test -c tests/ux-c.config.ts ux-c-editor-next
import { expect, test } from "@playwright/test";
import { compileButton, compileTab, editor, shot, started } from "./ux-c-editor-fakes";

test("Compile puts the map in the game, and one quiet row says where it is and what's next", async ({ page }) => {
  const asked = await editor(page);
  await compileTab(page);
  await compileButton(page).click();
  const row = page.locator(".compile-next");
  await expect(row).toBeVisible();
  // (a plain compile asks for the game too, when it can; a playtest's spawn isn't added)
  expect(started(asked)[0].body).toMatchObject({ installIfCan: true, install: false });
  await expect(row).toContainText("Compiled aim_duel");
  await expect(row).toContainText("In your game");
  await expect(row).toContainText("Bots haven't learned it yet");
  await expect(row.getByRole("button")).toHaveText(["Play it with a friend", "Host it on a server", "Publish…"]);
  // (in the game, its .res too, as a playtest writes it)
  await expect.poll(() => asked.some((a) => a.path === "/api/tools/doctor/aim_duel/res")).toBe(true);
  // the row is the first thing in the panel, above the form; one line at 1440
  const box = (await row.boundingBox())!;
  const head = (await page.locator(".compile-panel .compile-head").boundingBox())!;
  expect(box.y).toBeLessThan(head.y);
  if (page.viewportSize()!.width >= 1440) expect(box.height).toBeLessThan(30);
  await shot(page, "compiled-in-game");
  // Play it with a friend: Play › Play with friends
  await row.getByRole("button", { name: "Play it with a friend" }).click();
  await expect(page.locator(".content h2").first()).toHaveText(/Play with friends/i);
});

test("a compile that can't go into the game still compiles and says why", async ({ page }) => {
  await editor(page, { result: { installed: false, notInGame: "aim_duel came from Community." } });
  await compileTab(page);
  await compileButton(page).click();
  const row = page.locator(".compile-next");
  await expect(row).toContainText("Not in your game: aim_duel came from Community.");
  await expect(row.getByRole("button")).toHaveCount(0);
  await shot(page, "compiled-not-in-game");
});
