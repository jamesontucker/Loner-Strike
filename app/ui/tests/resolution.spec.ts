// Video & HUD › Resolution (2.0.1, asked on Discord: "how can I change the resolution to 800x600"):
// the game's own resolution in Crosshair & config, shared by CS and CZ, with one line on how it goes
// with Settings › Overlay's borderless window; and that switch saying it keeps the player's size.
// The whole fake app behind the page (ux-a-fakes), the resolution's answers the spec's own.
//   npx playwright test -c tests/bots.config.ts resolution        (LS_SHOTS=<folder> for pictures)
import { expect, test, type Page } from "@playwright/test";
import { shot } from "./app-fakes";
import { app, VIDEO } from "./ux-a-fakes";

type Video = typeof VIDEO & Record<string, unknown>;

/** Crosshair & config on its Video & HUD tab, with `v` as the game's resolution; POSTs saved into it */
async function openVideo(page: Page, v: Partial<Video> = {}) {
  const video: Record<string, unknown> = { ...structuredClone(VIDEO), ...v };
  const sets: Record<string, unknown>[] = [];
  const r = await app(page, "tools", {
    saved: { "ls.tools.tool": "playercfg", "ls-tools-playercfg-tab": "video" },
    own: {
      "/api/tools/playercfg/video": (post: boolean, body: Record<string, unknown> | null) => {
        if (!post) return video;
        sets.push(body ?? {});
        video.current = { ...(body as object) };
        return { ...video, ok: true, message: "Saved. The game starts at 800 × 600 next time." };
      },
    },
  });
  await expect(page.getByRole("tab", { name: "Video & HUD" })).toHaveAttribute("aria-selected", "true", { timeout: 20_000 });
  return { ...r, sets, video };
}

const notes = (page: Page) => page.getByTestId("res-notes");
const sizeBox = (page: Page) => page.getByRole("combobox", { name: "Screen size" });

test("Resolution shows the game's size, offers 800 × 600, and saves it with the page's Save", async ({ page }) => {
  const { errors, posts, sets } = await openVideo(page);
  await expect(page.getByTestId("res-now")).toHaveText("Now: 1920 × 1080, Fullscreen");
  await expect(sizeBox(page)).toHaveValue("1920x1080");
  const options = await sizeBox(page).locator("option").allTextContents();
  expect(options).toContain("800 × 600  (4:3)");
  expect(options).toContain("640 × 480  (4:3)");
  expect(options).toContain("1920 × 1080  (16:9) (your screen)");
  expect(options.some((o) => o.startsWith("2560")), "nothing bigger than the screen").toBe(false);
  // at the screen's size: borderless, with the way to its setting
  await expect(notes(page)).toContainText("At your screen's size, Play starts the game as a borderless window");
  await expect(notes(page).getByRole("button", { name: "Settings › Overlay" })).toBeVisible();
  await shot(page, "res-row-screen");

  // 800 × 600 fullscreen: as set, what that means for the overlay, and black bars
  await sizeBox(page).selectOption("800x600");
  await expect(notes(page)).toContainText("At this size the game starts in fullscreen, exactly as set here");
  await expect(notes(page)).toContainText("black bars depends on your graphics card's scaling setting");
  await shot(page, "res-row-800");
  await page.getByRole("group", { name: "Display mode" }).getByRole("button", { name: "Windowed" }).click();
  await expect(notes(page)).toContainText("starts in a window, exactly as set here");
  await expect(notes(page)).not.toContainText("black bars");
  await page.getByRole("group", { name: "Display mode" }).getByRole("button", { name: "Fullscreen" }).click();

  // the page's Save writes it (and only it: the config wasn't changed)
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sets.length).toBe(1);
  expect(sets[0]).toEqual({ w: 800, h: 600, windowed: false });
  expect(posts.some(([p]) => p === "/api/tools/playercfg/save"), "userconfig.cfg not written for a resolution").toBe(false);
  await expect(page.getByText("Saved. The game starts at 800 × 600 next time.")).toBeVisible();
  await expect(page.getByTestId("res-now")).toHaveText("Now: 800 × 600, Fullscreen");
  expect(errors).toEqual([]);
});

test("Resolution: Steam launch options win and say so, the game open waits for its next start, an odd size stays", async ({ page }) => {
  const { errors } = await openVideo(page, { running: true, current: { w: 1366, h: 768, windowed: true }, steam: [{ game: "Counter-Strike", switches: "-w 1280 -h 720" }] });
  await expect(sizeBox(page)).toHaveValue("1366x768");
  await expect(page.getByTestId("res-now")).toHaveText("Now: 1366 × 768, Windowed");
  await expect(notes(page)).toContainText("Your Steam launch options for Counter-Strike set the window (-w 1280 -h 720)");
  await expect(notes(page)).toContainText("The game is open: a change here applies the next time it starts.");
  await shot(page, "res-row-steam");
  expect(errors).toEqual([]);
});

test("Resolution on a Mac: shown, changed in the game", async ({ page }) => {
  const { errors } = await openVideo(page, { store: "bottle", can_set: false, current: null, borderless: false, borderless_used: false, screen: [1512, 982] });
  await expect(page.getByTestId("res-now")).toHaveText("Not picked yet: the game uses its default");
  await expect(sizeBox(page)).toBeDisabled();
  await expect(notes(page)).toContainText("On a Mac, change the resolution in the game's Options › Video.");
  await expect(page.getByRole("group", { name: "Display mode" })).toHaveCount(0);
  expect(errors).toEqual([]);
});

test("Settings › Overlay: borderless keeps your resolution, and says so at another size with the way to change it", async ({ page }) => {
  const settings = { borderless: true, menu: false, key_on: true, key: "f9", keys: ["f8", "f9", "ins"], conflict: null as string | null, fullscreen: false, told_fullscreen: false, borderless_used: true, game_size: [1920, 1080] };
  const { errors } = await app(page, "settings", { saved: { "ls.settings.part": "overlay" }, own: { "/api/app/overlay/settings": () => settings, "/api/tools/playercfg/video": VIDEO } });
  await page.evaluate(() => import("/src/store.ts").then((m) => m.useNav.getState().go("settings", "overlay")));
  const line = page.locator(".overlay-settings .setting-line", { hasText: "Start the game as a borderless window" });
  await expect(line).toContainText("Your resolution is kept: at any other size the game starts the way you set it.", { timeout: 20_000 });
  await shot(page, "res-settings-overlay");
  settings.borderless_used = false;
  settings.game_size = [800, 600];
  await page.reload();
  await page.evaluate(() => import("/src/store.ts").then((m) => m.useNav.getState().go("settings", "overlay")));
  await expect(line).toContainText("Your game is set to 800 × 600, so Play starts it the way you set it, not borderless.", { timeout: 20_000 });
  await shot(page, "res-settings-overlay-800");
  await line.getByRole("button", { name: "Crosshair & config › Video & HUD" }).click();
  await expect(page.getByRole("tab", { name: "Video & HUD" })).toHaveAttribute("aria-selected", "true", { timeout: 20_000 });
  await expect(page.getByRole("combobox", { name: "Screen size" })).toBeVisible();
  expect(errors).toEqual([]);
});
