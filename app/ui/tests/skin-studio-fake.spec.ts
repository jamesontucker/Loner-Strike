// Skin Studio in the app's own page with every request faked (skin-fakes.ts): no Rust side.
//   npx playwright test -c tests/bots.config.ts skin-studio-fake
// The 3D view only loads textures again when the design changes (not on the app's status checks,
// which re-render the page every 2 to 5 seconds); no joke or test controls are left on the page.
// LS_SHOTS=<folder>: also takes pictures (1440 and 1024). LS_TEST_GAME: a real game's models for
// the pictures (else a small made-up rifle).
import { expect, test, type Page } from "@playwright/test";
import { open, shot } from "./app-fakes";
import { skinsAnswer } from "./skin-fakes";

type Win = { __texLoads: number };

/** Opens Skin Studio on the AK-47 (the game open: the app checks its state every 2 seconds). */
async function openStudio(page: Page) {
  // (each texture the 3D view loads is an <img> that's never put on the page: counted here)
  await page.addInitScript(() => {
    const d = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, "src")!;
    (window as unknown as Win).__texLoads = 0;
    Object.defineProperty(HTMLImageElement.prototype, "src", {
      ...d,
      set(v: string) {
        if (!this.isConnected && typeof v === "string" && v.startsWith("data:image/png")) (window as unknown as Win).__texLoads++;
        d.set!.call(this, v);
      },
    });
    localStorage.setItem("ls.tools.tool", "skins");
  });
  const saved: Record<string, unknown>[] = [];
  const posts: [string, Record<string, unknown>][] = [];
  const r = await open(page, {
    section: "tools",
    game_open: true,
    posts,
    handle: (path, _post, body, query) => {
      const a = skinsAnswer(path, query, body as Record<string, unknown> | null, saved);
      return a ? a.bytes ?? a.json : undefined;
    },
  });
  await expect(page.getByRole("heading", { name: "Skin Studio", level: 2 })).toBeVisible({ timeout: 20_000 });
  await expect(page.getByRole("listbox", { name: "Textures" }).getByRole("option").first()).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".sks-view canvas")).toBeVisible({ timeout: 20_000 });
  return { ...r, posts };
}

const loads = (page: Page) => page.evaluate(() => (window as unknown as Win).__texLoads);

test("Skin Studio: the 3D view doesn't reload on the app's status checks, only when the design changes", async ({ page }) => {
  test.setTimeout(60_000);
  const { errors } = await openStudio(page);
  await page.waitForTimeout(1500);
  await shot(page, "skins-opened");
  const settled = await loads(page);
  expect(settled, "the model's textures loaded").toBeGreaterThan(0);

  // several status checks re-render the page: no texture loads again
  await page.waitForTimeout(7000);
  expect(await loads(page), "no texture loaded again without a change").toBe(settled);

  // a change to the picked texture loads that texture again, not the model's others
  await page.locator(".sks-slider").filter({ hasText: "Hue" }).locator("input").fill("90");
  await expect.poll(() => loads(page), { timeout: 10_000 }).toBeGreaterThan(settled);
  await page.waitForTimeout(1500);
  const after = await loads(page);
  expect(after - settled, "only the changed texture (live, then 8-bit)").toBeLessThanOrEqual(2);
  await page.waitForTimeout(5000);
  expect(await loads(page), "quiet again after the change").toBe(after);
  await shot(page, "skins-changed");
  expect(errors).toEqual([]);
});

test("Skin Studio: no joke or test controls; quick tints are ordinary colors", async ({ page }) => {
  await openStudio(page);
  // (pink is one quick tint among the others, not a button of its own or the page's theme)
  await expect(page.getByRole("button", { name: /make it pink/i })).toHaveCount(0);
  await expect(page.locator(".tools-head")).not.toContainText(/pink/i);
  await expect(page.getByPlaceholder(/pink/i)).toHaveCount(0);
  await expect(page.getByPlaceholder("My AK-47")).toBeVisible();
  const quick = page.getByRole("group", { name: "Quick tint" }).getByRole("button");
  await expect(quick).toHaveCount(8);
  // a quick tint changes the texture and shows as picked; the tint's color picker follows it
  await page.getByRole("button", { name: "Olive drab" }).click();
  await expect(page.locator(".sks-tex .sks-changed")).toHaveCount(1);
  await expect(page.getByRole("button", { name: "Olive drab" })).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByLabel("Tint color")).toHaveValue("#6b7a3a");
  // a new text sticker doesn't say the app's name
  await page.getByRole("button", { name: "Add text" }).click();
  await expect(page.getByRole("textbox", { name: "Text" })).toHaveValue("YOUR TEXT");
  await shot(page, "skins-quick-tint");
});

test("Skin Studio: another weapon starts a new skin (never saves over the open one); a weapon opens on its own texture, not the gloves", async ({ page }) => {
  const { posts } = await openStudio(page);
  // the AK's first-person model opens on the gun, not the hands
  await expect(page.locator(".sks-tex-head h3")).not.toHaveText(/glove|finger|hand|skin/i);
  await page.getByRole("button", { name: "Olive drab" }).click();
  await page.getByPlaceholder("My AK-47").fill("Olive AK");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/tools/skins/save").length).toBe(1);
  await expect(page.getByRole("list", { name: "Saved skins" })).toContainText("Olive AK");

  // a player model: a new skin, empty name, nothing changed yet
  await page.getByRole("combobox", { name: "Weapon or model" }).selectOption("player:gign");
  await expect(page.getByPlaceholder(/GIGN/)).toHaveValue("");
  await expect(page.locator(".sks-save")).toContainText("0 textures changed");
  await page.getByRole("button", { name: "Navy" }).click();
  await page.getByPlaceholder(/GIGN/).fill("Navy GIGN");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => posts.filter(([p]) => p === "/api/tools/skins/save").length).toBe(2);
  const second = posts.filter(([p]) => p === "/api/tools/skins/save")[1][1];
  expect(second.id, "a new skin, not the AK's id").toBeUndefined();
  expect(second.weapon).toBe("player:gign");

  // unsaved changes: switching asks first, and No keeps them
  await page.getByRole("button", { name: "Black" }).click();
  await page.getByRole("combobox", { name: "Weapon or model" }).selectOption("hands");
  await expect(page.getByRole("alertdialog")).toContainText("aren't saved");
  await page.getByRole("alertdialog").getByRole("button", { name: "Cancel" }).click();
  await expect(page.getByRole("combobox", { name: "Weapon or model" })).toHaveValue("player:gign");
  await expect(page.getByPlaceholder(/GIGN/)).toHaveValue("Navy GIGN");
});

// The first-time walkthrough in pictures (LS_SHOTS only): open, pick, design, stickers, save, the
// saved skin's actions, a player model and the hands.
test("Skin Studio walkthrough pictures", async ({ page }) => {
  test.skip(!process.env.LS_SHOTS, "pictures only");
  test.setTimeout(90_000);
  await openStudio(page);
  await page.waitForTimeout(1200);
  await shot(page, "walk-1-open");
  await page.locator(".sks-big").click({ position: { x: 30, y: 20 } });
  await page.getByRole("button", { name: "Desert tan" }).click();
  await page.waitForTimeout(800);
  await shot(page, "walk-2-tint-and-part");
  await page.getByRole("button", { name: "Add text" }).click();
  await page.waitForTimeout(800);
  await shot(page, "walk-3-sticker");
  await page.getByPlaceholder("My AK-47").fill("Desert AK");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await page.waitForTimeout(800);
  await shot(page, "walk-4-saved");
  await page.getByRole("button", { name: "Servers" }).first().click();
  await page.waitForTimeout(400);
  await shot(page, "walk-5-servers");
  await page.getByRole("combobox", { name: "Weapon or model" }).selectOption("player:gign");
  await page.waitForTimeout(1500);
  await shot(page, "walk-6-player");
  await page.getByRole("combobox", { name: "Weapon or model" }).selectOption("hands");
  await page.waitForTimeout(1500);
  await shot(page, "walk-7-hands");
});
