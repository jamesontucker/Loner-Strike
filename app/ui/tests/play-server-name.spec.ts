// Play's Server name (2.0.1, Discord: "Is there a way to change your host name from HALF LIFE"):
// the own game's name in the scoreboard and friends' server list. The Friends tab's one saved name
// (/api/share {action: "server"}), sent without the join password so that stays; empty, the
// placeholder is the default the game starts under ("<in-game name>'s game", sharing.rs).
// Every request faked (bots.config.ts). LS_SHOTS=<folder>: also takes pictures.
import { expect, test, type Page } from "@playwright/test";
import { MAPS, open, SHARE_OFF, type Fake } from "./app-fakes";

const shot = async (page: Page, name: string) => {
  if (!process.env.LS_SHOTS) return;
  await page.waitForTimeout(300);
  await page.screenshot({ path: `${process.env.LS_SHOTS}/playname-${name}-${page.viewportSize()!.width}.png` });
};

/** Play with a share answer that keeps what's saved, like the app (a name alone keeps the password). */
async function start(page: Page, o: Fake = {}, saved = { name: "", password: "alpha-123" }) {
  await page.addInitScript(() => localStorage.setItem("ls.careerHint", "1"));
  const posts: [string, Record<string, unknown>][] = [];
  const share = () => ({ ...SHARE_OFF, ...saved });
  const r = await open(page, {
    section: "play",
    maps: MAPS,
    posts,
    slow: { "/api/share": 400 },
    handle: (path, post, body) => {
      // (the rest of the real Play page around it: the coach's switch and Bot friends' row)
      if (path === "/api/coach") return { on: false, keep: 10, cap_mb: 2000, modes: ["classic"], recording: false, disk_mb: 0, reviews: [] };
      if (path === "/api/botfriends") return { friends: [], max: 40, maxInvited: 8, invited: 0, last: null, notes: [], game: true };
      if (path !== "/api/share") return undefined;
      if (post) {
        const b = body as { name: string; password?: string };
        saved = { name: b.name.replace(/["\\;]/g, "").trim(), password: b.password ?? saved.password };
        return { ...share(), ok: true };
      }
      return share();
    },
    ...o,
  });
  const sent = () => posts.filter(([p]) => p === "/api/share").map(([, b]) => b);
  return { ...r, sent, saved: () => saved };
}
const field = (page: Page) => page.locator(".start-grid .server-name");
const input = (page: Page) => field(page).getByRole("textbox", { name: "Server name" });

test("empty: the default as the placeholder, beside the coach's switch (no taller page), two columns", async ({ page }) => {
  const { errors } = await start(page);
  await expect(input(page)).toHaveValue("");
  await expect(input(page)).toHaveAttribute("placeholder", "Player's game");
  await expect(field(page).getByRole("button", { name: "Save" })).toBeDisabled();
  await expect(field(page).locator(".same-as")).toHaveText("Same as Play with friends · set a join password there");
  // (it takes the empty cell beside Coach: the same row, no lower than Coach, so Play doesn't move)
  const coach = (await page.locator(".start-grid > .coach-switch").boundingBox())!;
  const mine = (await field(page).boundingBox())!;
  expect(Math.abs(mine.y - coach.y)).toBeLessThan(2);
  expect(mine.x).toBeGreaterThan(coach.x + coach.width);
  expect(mine.y + mine.height).toBeLessThanOrEqual(coach.y + coach.height + 1);
  const x = await page.locator(".start-grid > *").evaluateAll((els) => [...new Set(els.map((e) => Math.round(e.getBoundingClientRect().left)))]);
  expect(x).toHaveLength(2);
  const wide = await page.evaluate(() => document.documentElement.scrollWidth > document.documentElement.clientWidth);
  expect(wide).toBe(false);
  await shot(page, "empty");
  expect(errors).toEqual([]);
});

test("a name is saved alone (the join password stays), with Saving… while it goes", async ({ page }) => {
  const { sent, saved, errors } = await start(page);
  await input(page).fill("Friday night frags");
  const save = field(page).getByRole("button", { name: "Save" });
  await expect(save).toBeEnabled();
  await input(page).press("Enter");
  await expect(field(page).getByRole("button", { name: "Saving…" })).toBeVisible();
  await expect(page.getByText("Saved. It applies when you start a game.")).toBeVisible();
  expect(sent()).toEqual([{ action: "server", name: "Friday night frags" }]);
  expect(saved()).toEqual({ name: "Friday night frags", password: "alpha-123" });
  await expect(input(page)).toHaveValue("Friday night frags");
  await expect(save).toBeDisabled();
  await shot(page, "saved");
  // cleared: back to the default, the placeholder showing it
  await input(page).fill("");
  await save.click();
  await expect.poll(() => sent().length).toBe(2);
  expect(sent()[1]).toEqual({ action: "server", name: "" });
  await expect(input(page)).toHaveValue("");
  await expect(input(page)).toHaveAttribute("placeholder", "Player's game");
  expect(errors).toEqual([]);
});

test("63 bytes, cut between characters, with n left; what the app tidied shows after", async ({ page }) => {
  await start(page);
  await input(page).fill("é".repeat(40));
  await expect(input(page)).toHaveValue("é".repeat(31));
  await expect(field(page).locator(".name-left")).toHaveText("1 byte left");
  // quotes and ; are the app's to take out (sharing::clean_name): the saved name comes back without
  await input(page).fill('Pub"; quit');
  await field(page).getByRole("button", { name: "Save" }).click();
  await expect(input(page)).toHaveValue("Pub quit");
});

test("a saved name shows; the link opens Play with friends", async ({ page }) => {
  await start(page, {}, { name: "Dave's LAN", password: "" });
  await expect(input(page)).toHaveValue("Dave's LAN");
  await field(page).getByRole("button", { name: "Play with friends" }).click();
  await expect(page.locator(".section-head h2").first()).toHaveText("Play with friends");
});

test("no default_name (not the own game): no field", async ({ page }) => {
  const { errors } = await start(page, { handle: (path) => (path === "/api/share" ? { ...SHARE_OFF, default_name: undefined } : undefined) });
  await expect(page.locator(".btn.launch")).toBeVisible();
  await expect(field(page)).toHaveCount(0);
  expect(errors).toEqual([]);
});
