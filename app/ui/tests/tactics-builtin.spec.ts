// Tactics' Built in list (tacbuiltin-200): the map's built-in playbook, read only, by round type; a built-in
// plan on the map and in the form, not editable; Copy to my plans (with its follow-ups and book lines) and Copy
// all; the notes on which version plays and that one's own plans turn it off. Every route is faked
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
const builtin = (more: Record<string, unknown> = {}) => ({ map: MAP, kind: "era", style: "2", playing: "main", plansOff: false, own: false, sides: { t: true, ct: false }, versions: { pro: PRO, main: MAIN }, installed: { pro: true, main: true }, ...more });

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
  await expect(page.locator('[data-note="builtin-own"]')).toContainText("for either side");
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

test("with plans of one's own saved for the map, the built-in book says it's off", async ({ page }) => {
  await open(page, { plans: [plan("ct", "Hold", [group("A", 2, [stop(0, 1300), stop(1100, 1300, { do: "hold" })])])], builtin: builtin({ own: true, playing: "pro", style: "7" }) });
  // (its own plans are CT's: it opens on CT, where no built-in book ships)
  await expect(page.locator('[data-builtin="none"]')).toBeVisible();
  await page.getByRole("group", { name: "Team" }).getByRole("button", { name: "T", exact: true }).click();
  await expect(list(page).getByRole("button", { name: "Pro", exact: true })).toHaveAttribute("aria-pressed", "true");
  await expect(list(page).locator('[data-note="builtin-status"]')).toHaveText("Off on this map: your own plans play.");
  await expect(page.locator('[data-note="builtin-own"]')).toContainText("Remove them all");
  await expect(page.locator('[data-note="builtin-plays"]')).toContainText("Gods");
  await shot(page, "builtin-off");
});
