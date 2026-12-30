// A slider's number, typed (numberSlider.tsx, 2.0.1; asked on Discord: "anything with numbers should
// be editable with keyboard/numpad too, not just sliders"). The Bots page's boxes with every request
// faked (bots.config.ts, Vite only): typing, the numpad, paste, clamping to the ends and the step,
// Escape, the arrows (Shift: ten steps), bad input going back, and one save for a typed number, not
// one per key.
//   npx playwright test -c tests/bots.config.ts number-slider
import { expect, test, type Page } from "@playwright/test";
import { botsTab, MODES, open, SETTINGS, shot } from "./app-fakes";

const set = (cvar: string, name: string, value: string) => ({ cvar, name, cat: 1, scope: 1, value, values: "", labels: "", visible: 1 });
const SAVED = {
  mode: "classic", map: "de_dust2", bots: 9, modes: MODES, addons: [], addonsets: [], foundation: true,
  settings: [...SETTINGS, set("gm_personality", "Personality", "100"), set("gm_women", "Men and women", "10")],
};

type Post = [string, Record<string, unknown>];
async function openBots(page: Page) {
  const posts: Post[] = [];
  // (the saved bot count follows what's sent, as the app's own answer does)
  let bots = 9;
  const handle = (path: string, post: boolean, body: unknown) => {
    if (path === "/api/app/saved-settings/bots" && post) return (bots = (body as { bots: number }).bots), { ok: true };
    if (path === "/api/app/saved-settings" && !post) return { ...SAVED, bots };
    return undefined;
  };
  const { errors } = await open(page, { posts, handle });
  return { posts, errors };
}
const sends = (posts: Post[], cvar: string) => posts.filter(([p, b]) => p === "/api/app/saved-settings" && b?.cvar === cvar).map(([, b]) => b.value);
const counts = (posts: Post[]) => posts.filter(([p]) => p === "/api/app/saved-settings/bots").map(([, b]) => b.bots);

test("Bots: the personality number is typed, saved once on Enter, clamped and snapped to the step", async ({ page }) => {
  const { posts, errors } = await openBots(page);
  const box = page.getByRole("spinbutton", { name: "Personality", exact: true });
  await expect(box).toHaveValue("100");
  // (the slider keeps its own role and label)
  await expect(page.locator("#botPersonality")).toHaveValue("100");

  // typing: nothing is sent per key, one save on Enter
  await box.click();
  await box.press("Control+a");
  await page.keyboard.type("150", { delay: 60 });
  await page.waitForTimeout(900);
  expect(sends(posts, "gm_personality")).toEqual([]);
  await box.press("Enter");
  await expect.poll(() => sends(posts, "gm_personality")).toEqual(["150"]);
  await expect(page.locator("#botPersonality")).toHaveValue("150");

  // the numpad, and past the top: fitted to 200
  await box.fill("");
  for (const k of ["Numpad9", "Numpad9", "Numpad9"]) await box.press(k);
  await box.press("Enter");
  await expect(box).toHaveValue("200");
  await expect.poll(() => sends(posts, "gm_personality")).toEqual(["150", "200"]);

  // off the step (10): onto it; a paste with its unit reads as the number
  await box.fill("47");
  await box.press("Tab");
  await expect(box).toHaveValue("50");
  await box.selectText();
  // (text put in at once, as a paste does)
  await page.keyboard.insertText("120 %");
  await box.press("Enter");
  await expect(box).toHaveValue("120");

  // Escape puts the value back, nothing sent
  const before = sends(posts, "gm_personality").length;
  await box.fill("30");
  await box.press("Escape");
  await expect(box).toHaveValue("120");
  await box.press("Tab");
  expect(sends(posts, "gm_personality").length).toBe(before);

  // what isn't a number goes back to the last good value (never NaN), nothing sent
  await box.fill("abc");
  await box.press("Enter");
  await expect(box).toHaveValue("120");
  await box.fill("");
  await box.press("Tab");
  await expect(box).toHaveValue("120");
  expect(sends(posts, "gm_personality").length).toBe(before);
  // below the bottom: 0
  await box.fill("-40");
  await box.press("Enter");
  await expect(box).toHaveValue("0");
  expect(errors).toEqual([]);
});

test("Bots: arrows step the number (Shift: ten steps) and save after a quiet moment, as the slider does", async ({ page }) => {
  const { posts, errors } = await openBots(page);
  const box = page.getByRole("spinbutton", { name: "Personality", exact: true });
  await box.focus();
  await box.press("ArrowUp");
  await box.press("ArrowUp");
  await expect(box).toHaveValue("120");
  await expect(page.locator("#botPersonality")).toHaveValue("120");
  // (held arrows: one save after they stop, not one per press)
  await expect.poll(() => sends(posts, "gm_personality"), { timeout: 3000 }).toEqual(["120"]);
  await box.press("Shift+ArrowDown");
  await expect(box).toHaveValue("20");
  await box.press("Shift+ArrowDown");
  await expect(box).toHaveValue("0");
  await expect.poll(() => sends(posts, "gm_personality"), { timeout: 3000 }).toEqual(["120", "0"]);

  // the bot count: typed past the most bots (31 of 32 players) is fitted, sent once
  const count = page.getByRole("spinbutton", { name: "Bots", exact: true });
  await expect(count).toHaveValue("9");
  await count.fill("40");
  await count.press("Enter");
  await expect(count).toHaveValue("31");
  await expect.poll(() => counts(posts)).toEqual([31]);
  await count.press("ArrowDown");
  await expect(count).toHaveValue("30");
  await expect.poll(() => counts(posts), { timeout: 3000 }).toEqual([31, 30]);

  // Men and women: a box beside the words, a share of women
  const women = page.getByRole("spinbutton", { name: "Men and women", exact: true });
  await expect(women).toHaveValue("10");
  await women.fill("35");
  await women.press("Enter");
  await expect.poll(() => sends(posts, "gm_women")).toEqual(["35"]);
  await expect(page.locator("#botWomen")).toHaveValue("35");
  expect(errors).toEqual([]);
});

// A slider with words at both ends (Men / Women, Type / Talk) and a number box: the status beside it ("90% men, 10%
// women", "60% said on the mic, 40% typed") is on its own line, one line of text, not crushed to a word a line in a
// fourth column at desktop widths (ac52982bc's boxes widened the row). LS_SHOTS: pictures of both rows.
test("Bots: the words beside Men and women and Talk vs type stay on one line", async ({ page }) => {
  const { errors } = await openBots(page);
  const oneLine = async (row: ReturnType<Page["locator"]>) => {
    const status = row.locator(":scope > .muted[aria-live]");
    await expect(status).toBeVisible();
    const box = (await status.boundingBox())!;
    const lineHeight = await status.evaluate((e) => parseFloat(getComputedStyle(e).lineHeight) || 20);
    expect(box.height, await status.innerText()).toBeLessThan(lineHeight * 1.6);
    // (it starts at the row's left edge: the label's column, its own line)
    expect(Math.abs(box.x - (await row.boundingBox())!.x)).toBeLessThan(2);
  };
  const women = page.locator(".slider-row").filter({ has: page.locator("#botWomen") });
  await women.scrollIntoViewIfNeeded();
  await expect(women.locator(":scope > .muted[aria-live]")).toHaveText("90% men, 10% women");
  await oneLine(women);
  await shot(page, "bots-women-row");
  await botsTab(page, "AI & voice").click();
  const talk = page.locator("[data-talk]");
  await talk.scrollIntoViewIfNeeded();
  await oneLine(talk);
  await shot(page, "bots-talk-row");
  expect(errors).toEqual([]);
});
