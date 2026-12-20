// UX audit C (2.0): the map editor's start card helps someone who only has a compiled map (.bsp).
//   npx playwright test -c tests/ux-c.config.ts ux-c-editor-start
import { expect, test } from "@playwright/test";
import { editor, shot } from "./ux-c-editor-fakes";

test("the start card helps someone who only has a compiled map", async ({ page }) => {
  await editor(page, { open: false });
  const bsp = page.locator(".editor-start-bsp");
  await expect(bsp).toContainText("Fixing a map you already have?");
  await expect(bsp.getByRole("button")).toHaveText(["Missing files", "Where bots walk", "Place names", "Radar", "Look around it"]);
  await shot(page, "start-card");
  await bsp.getByRole("button", { name: "Where bots walk" }).click();
  await expect(page.locator(".tools-head h2")).toHaveText("Nav fixer");
});
