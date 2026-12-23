// Tactics' Built in list (tacbuiltin-200): the map's built-in playbook, read only, by round type; a built-in
// plan on the map and in the form, not editable; Copy to my plans (with its follow-ups and book lines) and Copy
// all; the notes on which version plays and that one's own plans turn it off, a side at a time or (Your plans
// replace: Both sides, tacside-200) for both. Every route is faked
// (tactics-fakes.ts). LS_SHOTS=<dir> keeps screenshots.
import { expect, test, type Page } from "@playwright/test";
import { fakeTactics, group, MAP, plan, stop, type Saved } from "./tactics-fakes";

const bplan = (side: string, name: string, opts: Record<string, string> = {}, more: Record<string, unknown> = {}) =>
  plan(side, name, [group("Long", 3, [stop(0, -1400), stop(1300, -100, { do: "wait", throw: "flash" }), stop(1100, 1300)]), group("Cat", 2, [stop(-100, -1400), stop(-1100, 1300)])], { opts, ...more });
const line = (slot: string, p: string) => ({ slot, plan: p });
const PRO = {
  plans: [
    bplan("t", "Pistol long A", { when: "pistol", src: "CSS", era: "all" }),
    bplan("t", "Default split", { often: "often", src: "compLexity", deadline: "65" }, { finish: ["Late B"], lines: ["if contact at=1100,1300,0 name=Late B"] }),
    bplan("t", "Late B", { often: "never" }),
    bplan("t", "Eco rush"),
  ],
  books: [{ side: "t", order: false, lines: [line("pistol", "Pistol long A"), line("lost", "Eco rush"), line("gun", "Default split"), line("gun", "Default split"), line("gun", "")] }],
};
const MAIN = { plans: [PRO.plans[0], PRO.plans[3]], books: [{ side: "t", order: false, lines: [line("pistol", "Pistol long A"), line("lost", "Eco rush")] }] };
const builtin = (more: Record<string, unknown> = {}) => ({ map: MAP, kind: "era", style: "2", playing: "main", plansOff: false, own: false, sides: { t: true, ct: false }, versions: { pro: PRO, main: MAIN }, installed: { pro: true, main: true }, offers: { t: true, ct: false }, ...more });

const open = async (page: Page, more: Parameters<typeof fakeTactics>[1] = {}) => {
  const f = await fakeTactics(page, { plans: [], builtin: builtin(), ...more });
  await page.goto(`/tools-dev.html?open=tactics:${MAP}`);
  await expect(page.locator(".tc-floor canvas")).toBeVisible({ timeout: 30_000 });
  return f;
};
const shot = async (page: Page, name: string) => {
  const dir = process.env.LS_SHOTS;
  if (dir) await page.screenshot({ path: `${dir}/${test.info().project.name}-${name}.png` });
};
const list = (page: Page) => page.locator('[data-builtin="t"]');
const save = async (page: Page, sent: Saved[]) => {
  const n = sent.length;
  await page.locator(".tl-actionbar").getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.length).toBe(n + 1);
  return sent[n];
};

test("the built-in plans show read only, by round type, in the version bots play now", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await open(page);
  // Matchmaking plays the Main version: shown first, said so
  await expect(list(page).getByRole("button", { name: "Main", exact: true })).toHaveAttribute("aria-pressed", "true");
  await expect(list(page).locator('[data-note="builtin-status"]')).toHaveText("Bots play this version now.");
  await expect(list(page).locator("[data-slot]")).toHaveCount(2);
  // with none of one's own, the first is on the map and in the form, read only
  await expect(page.locator(".tc-builtin-card")).toContainText("Built-in plan: read only");
  await expect(page.locator(".tc-builtin-card")).toContainText("Pistol round");
  await expect(page.locator('[data-note="builtin-plays"]')).toContainText("Matchmaking");
  await expect(page.locator('[data-note="builtin-own"]')).toContainText("only on that side");
  await expect(page.locator('.tc-replace [data-note="builtin-sides"]')).toHaveText("T: built-in plays · CT: no plans");
  await expect(page.locator(".tc-form").getByLabel("Plan name")).toBeDisabled();
  await expect(page.locator(".tc-form").getByRole("button", { name: "Remove plan" })).toHaveCount(0);
  await expect(page.locator(".tc-over.locked [data-stop]").first()).toBeVisible();
  await shot(page, "builtin-main");
  // a stop can't be dragged
  const box = (await page.locator('[data-stop="0-1"]').boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x + 80, box.y + 40, { steps: 8 });
  await page.mouse.up();
  await expect(page.locator(".tl-actionbar")).not.toContainText("Unsaved changes");
  // the pro version: every round type, and the follow-ups called during a round
  await list(page).getByRole("button", { name: "Pro", exact: true }).click();
  await expect(list(page).locator('[data-note="builtin-status"]')).toContainText("Main version");
  await expect(list(page).locator("[data-slot]")).toHaveCount(4);
  await expect(list(page).locator('[data-slot="more"]')).toContainText("Late B");
  await list(page).getByRole("button", { name: /Default split/ }).click();
  await expect(page.locator(".tc-builtin-card")).toContainText("Gun rounds");
  await shot(page, "builtin-pro");
  // CT: no built-in book ships, so CT bots play without plans
  await page.getByRole("group", { name: "Team" }).getByRole("button", { name: "CT", exact: true }).click();
  await expect(page.locator('[data-builtin="none"]')).toContainText("No built-in CT plans ship");
  expect(errors).toEqual([]);
});

test("Copy to my plans brings its follow-ups and book lines, every setting kept; again, nothing twice", async ({ page }) => {
  const { sent } = await open(page);
  await list(page).getByRole("button", { name: "Pro", exact: true }).click();
  await list(page).getByRole("button", { name: /Default split/ }).click();
  await page.locator(".tc-builtin-card").getByRole("button", { name: "Copy to my plans" }).click();
  // the copy is one's own now, open and editable
  await expect(page.locator(".tc-form").getByLabel("Plan name")).toHaveValue("Default split");
  await expect(page.locator(".tc-form").getByLabel("Plan name")).toBeEnabled();
  await expect(page.locator(".tl-actionbar")).toContainText("Unsaved changes");
  const got = await save(page, sent);
  expect(got.plans.map((p) => p.name)).toEqual(["Default split", "Late B"]);
  expect(got.plans[0]).toEqual(PRO.plans[1]);
  expect(got.plans[1]).toEqual(PRO.plans[2]);
  // (no plans of its own on the side yet: the book's lines for it come too)
  expect(got.books).toEqual([{ side: "t", order: false, lines: [line("gun", "Default split"), line("gun", "Default split")] }]);
  // copied again: already there
  await list(page).getByRole("button", { name: /Default split/ }).click();
  await page.locator(".tc-builtin-card").getByRole("button", { name: "Copy to my plans" }).click();
  await expect(page.locator(".toasts")).toContainText("in your plans already");
  await expect(page.locator(".tl-actionbar")).not.toContainText("Unsaved changes");
});

test("a name one's own has gets a number, its follow-ups follow; Copy all takes the side's whole book", async ({ page }) => {
  const mine = plan("t", "Late B", [group("All", 5, [stop(0, -1400), stop(-1100, 1300)])]);
  const { sent } = await open(page, { plans: [mine], books: [{ side: "t", order: false, lines: [line("pistol", "Late B")] }] });
  await list(page).getByRole("button", { name: "Pro", exact: true }).click();
  await list(page).getByRole("button", { name: "Copy all for this side" }).click();
  await expect(page.locator(".toasts")).toContainText("Copied to your plans");
  const got = await save(page, sent);
  expect(got.plans.map((p) => p.name)).toEqual(["Late B", "Pistol long A", "Default split", "Late B 2", "Eco rush"]);
  const split = got.plans.find((p) => p.name === "Default split")!;
  expect((split as { finish: string[] }).finish).toEqual(["Late B 2"]);
  expect((split as { lines: string[] }).lines).toEqual(["if contact at=1100,1300,0 name=Late B 2"]);
  // (its playbook was in use: the built-in lines join it, in the slots' order)
  expect(got.books[0].lines).toEqual([line("pistol", "Late B"), line("pistol", "Pistol long A"), line("lost", "Eco rush"), line("gun", "Default split"), line("gun", "Default split"), line("gun", "")]);
});

test("plans of one's own for a side replace the built-in book there only; Both sides turns it off for both", async ({ page }) => {
  const hold = plan("ct", "Hold", [group("A", 2, [stop(0, 1300), stop(1100, 1300, { do: "hold" })])]);
  const { sent } = await open(page, { plans: [hold], builtin: builtin({ own: true, playing: "pro", style: "7", offers: { t: true, ct: true }, sides: { t: true, ct: true } }) });
  // CT has plans of its own: CT plays them, T keeps the built-in book
  await expect(page.locator('.tc-replace [data-note="builtin-sides"]')).toHaveText("T: built-in plays · CT: your plans play");
  await expect(page.locator(".tc-replace select")).toHaveValue("sides");
  await expect(page.locator('[data-builtin="ct"] [data-note="builtin-status"]')).toHaveText("Off for CT: your own CT plans play.");
  await page.getByRole("group", { name: "Team" }).getByRole("button", { name: "T", exact: true }).click();
  await expect(list(page).getByRole("button", { name: "Pro", exact: true })).toHaveAttribute("aria-pressed", "true");
  await expect(list(page).locator('[data-note="builtin-status"]')).toHaveText("Bots play this version now.");
  await expect(page.locator('[data-note="builtin-plays"]')).toContainText("Gods");
  await shot(page, "builtin-sides");
  // Both sides: T loses the built-in book, said before Save; saved into the file
  await page.locator(".tc-replace select").selectOption("both");
  await expect(page.locator('.tc-replace [data-note="builtin-sides"]')).toHaveText("T: no plans · CT: your plans play");
  await expect(list(page).locator('[data-note="builtin-status"]')).toHaveText("Off on this map: your plans replace both sides.");
  await expect(page.locator('[data-note="builtin-own"]')).toContainText("Remove them all");
  await expect(page.locator(".tl-actionbar")).toContainText("Unsaved changes");
  const got = await save(page, sent);
  expect(got.replace).toBe("both");
  expect(got.plans).toEqual([hold]);
  await shot(page, "builtin-both");
  // and back: just the sides
  await page.locator(".tc-replace select").selectOption("sides");
  expect((await save(page, sent)).replace).toBe("sides");
  await expect(list(page).locator('[data-note="builtin-status"]')).toHaveText("Bots play this version now.");
});

test("a file that says replace both opens with Both sides; a copy then warns the other side's built-in plans stop", async ({ page }) => {
  const both = builtin({ sides: { t: true, ct: true }, offers: { t: true, ct: true } });
  await open(page, { replace: "both", builtin: both });
  await expect(page.locator(".tc-replace select")).toHaveValue("both");
  // nothing of one's own yet: both sides play the built-in book
  await expect(page.locator('.tc-replace [data-note="builtin-sides"]')).toHaveText("T: built-in plays · CT: built-in plays");
  await expect(page.locator('[data-note="builtin-own"]')).toContainText("for either side");
  await list(page).getByRole("button", { name: /Pistol long A/ }).click();
  await page.locator(".tc-builtin-card").getByRole("button", { name: "Copy to my plans" }).click();
  await expect(page.locator(".toasts")).toContainText("built-in CT plans stop too");
  await expect(page.locator('.tc-replace [data-note="builtin-sides"]')).toHaveText("T: your plans play · CT: no plans");
});
