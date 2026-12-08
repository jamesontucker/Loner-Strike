// Tactics, like a user: plans dragged on the map, templates, undo, saving, drafts, the playbook and
// saved throws. Every route is faked (tactics-fakes.ts), so it runs against any dev server.
// LS_SHOTS=<dir> keeps screenshots.
import { expect, test, type Page } from "@playwright/test";
import { fakeTactics, MAP, type Saved } from "./tactics-fakes";

const open = async (page: Page, more: Parameters<typeof fakeTactics>[1] = {}) => {
  const f = await fakeTactics(page, more);
  await page.goto(`/tools-dev.html?open=tactics:${MAP}`);
  await expect(page.locator(".tc-floor canvas")).toBeVisible({ timeout: 30_000 });
  return f;
};
const shot = async (page: Page, name: string) => {
  const dir = process.env.LS_SHOTS;
  if (dir) await page.screenshot({ path: `${dir}/${test.info().project.name}-${name}.png` });
};
const form = (page: Page) => page.locator(".tc-form");
const save = async (page: Page, sent: Saved[]) => {
  const n = sent.length;
  await page.locator(".tl-actionbar").getByRole("button", { name: "Save", exact: true }).click();
  await expect.poll(() => sent.length).toBe(n + 1);
  return sent[n];
};
/** The text of every stop's place, from the page's settings. */
async function dragStop(page: Page, which: string, dx: number, dy: number) {
  const box = (await page.locator(`[data-stop="${which}"]`).boundingBox())!;
  const x = box.x + box.width / 2, y = box.y + box.height / 2;
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.move(x + dx, y + dy, { steps: 10 });
  await page.mouse.up();
}

test("a stop is dragged, undone and saved; what the app doesn't know is sent back", async ({ page }) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const { file, sent } = await open(page);
  const before = JSON.parse(JSON.stringify(file.plans)) as Saved["plans"];
  await shot(page, "plans");
  await dragStop(page, "0-1", -60, 25);
  await expect(page.locator(".tl-actionbar")).toContainText("Unsaved changes");
  await expect(page.locator('[data-row="0-1"]')).toHaveClass(/on/);
  await page.getByRole("button", { name: "Undo", exact: true }).click();
  await expect(page.locator(".tl-actionbar")).not.toContainText("Unsaved changes");
  await page.getByRole("button", { name: "Redo", exact: true }).click();
  const got = await save(page, sent);
  expect(got.plans[0].groups[0].stops[1].at).not.toEqual(before[0].groups[0].stops[1].at);
  // only that changed
  got.plans[0].groups[0].stops[1].at = before[0].groups[0].stops[1].at;
  expect(got.plans).toEqual(before);
  await expect(page.locator(".tl-actionbar")).not.toContainText("Unsaved changes");
  expect(errors).toEqual([]);
});

test("a new plan from a template: groups, stops, throws, and its own settings", async ({ page }) => {
  const { file, sent } = await open(page);
  const had = file.plans.length;
  await page.getByRole("button", { name: "New plan…" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "B", exact: true }).click();
  await shot(page, "new");
  await page.locator('[data-starter="split@B"]').click();
  await expect(form(page).getByLabel("Plan name")).toHaveValue("Split B");
  await expect(page.locator(".tc-group")).toHaveCount(2);
  await shot(page, "split");
  await form(page).getByLabel("Plan name").fill("Fast B");
  await form(page).getByLabel("How often").selectOption("often");
  const first = page.locator(".tc-group").first();
  await first.getByLabel(/^More in/).click();
  await first.getByLabel(/^Throw at/).first().selectOption("#1");
  // one more stop, on the map
  await first.getByRole("button", { name: "Add a stop" }).click();
  const box = (await page.locator(".tc-floor canvas").boundingBox())!;
  await page.mouse.click(box.x + box.width / 2, box.y + box.height * 0.45);
  await expect(first.locator(".tc-stops li")).toHaveCount(3);
  // folded away: who it's for
  await first.locator(":scope > .tc-more > summary").click();
  await first.getByLabel("Best for").selectOption("entry");
  await first.getByLabel("Walk quietly").check();
  await shot(page, "more");
  const { plans } = await save(page, sent);
  expect(plans).toHaveLength(had + 1);
  const p = plans[had];
  expect(p).toMatchObject({ name: "Fast B", side: "t", opts: { often: "often" } });
  expect(p.groups[0]).toMatchObject({ count: 4, opts: { for: "entry", move: "walk" } });
  expect(p.groups[0].stops).toHaveLength(4);
  expect(p.groups[0].stops[1].opts).toMatchObject({ do: "wait", throw: "#1" });
});

test("Default makes the plans it can end with too; two plans can't have one name", async ({ page }) => {
  const { sent } = await open(page);
  await page.getByRole("button", { name: "New plan…" }).click();
  await page.locator('[data-starter="default@A"]').click();
  await expect(page.locator(".tc-plan")).toHaveCount(5);
  await form(page).getByLabel("Plan name").fill("Split A");
  await expect(page.locator(".tl-actionbar")).toContainText("thing to fix");
  await form(page).getByLabel("Plan name").fill("Slow start");
  const got = await save(page, sent);
  const made = got.plans.find((p) => p.name === "Slow start") as unknown as { finish: string[] };
  expect(made.finish).toEqual(["Split A", "Rush A"]);
});

test("Play plan: the bots walk it, and a flash at a meeting goes when everyone's there", async ({ page }) => {
  await open(page);
  await expect(page.locator(".tc-bots circle")).toHaveCount(0);
  await page.getByRole("button", { name: "Play plan" }).click();
  await expect(page.locator(".tc-bots circle")).toHaveCount(5);
  await expect(page.locator(".tc-say")).toContainText("Everyone's ready. Going in.", { timeout: 20_000 });
  await shot(page, "playing");
  await expect(page.locator(".tc-say")).toContainText("flash out", { timeout: 5_000 });
  await page.getByRole("button", { name: "Pause" }).click();
  await page.getByLabel("Time in the round").press("Home");
  await expect(page.locator(".tc-clock")).toHaveText("0:00");
});

test("dragging stays smooth", async ({ page }) => {
  await open(page);
  await page.evaluate(() => {
    const w = window as unknown as { gaps: number[]; on: boolean };
    w.gaps = [];
    w.on = true;
    let last = performance.now();
    const f = (t: number) => {
      w.gaps.push(t - last);
      last = t;
      if (w.on) requestAnimationFrame(f);
    };
    requestAnimationFrame(f);
  });
  const box = (await page.locator('[data-stop="0-2"]').boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  for (let i = 0; i < 90; i++) await page.mouse.move(box.x + 60 * Math.sin(i / 9), box.y + 10 + 40 * Math.cos(i / 7));
  await page.mouse.up();
  const gaps = await page.evaluate(() => ((window as unknown as { on: boolean }).on = false, (window as unknown as { gaps: number[] }).gaps));
  gaps.sort((a, b) => a - b);
  const p95 = gaps[Math.floor(gaps.length * 0.95)];
  console.log(`drag: ${gaps.length} frames, p95 ${p95.toFixed(1)} ms, worst ${gaps[gaps.length - 1].toFixed(1)} ms`);
  expect(p95).toBeLessThan(50);
});

test("the playbook: plans by round, following a plan's new name", async ({ page }) => {
  const { file, sent } = await open(page);
  const name = (file.plans[0] as { name: string }).name;
  await page.getByRole("button", { name: "Playbook" }).click();
  await page.locator('[data-slot="pistol"]').getByRole("button", { name: "Choose a plan" }).click();
  const gun = page.locator('[data-slot="gun"]');
  await gun.getByRole("button", { name: "Choose a plan" }).click();
  await gun.getByRole("button", { name: "Add another" }).click();
  await gun.getByRole("button", { name: "In order" }).click();
  await gun.getByRole("button", { name: "Move plan 2 up" }).click();
  await shot(page, "playbook");
  await page.getByRole("button", { name: "Plans", exact: true }).click();
  await form(page).getByLabel("Plan name").fill("Renamed");
  const got = await save(page, sent);
  const second = (file.plans[1] as { name: string }).name;
  expect(got.books).toEqual([{ side: "t", order: true, lines: [{ slot: "pistol", plan: "Renamed" }, { slot: "gun", plan: second }, { slot: "gun", plan: "Renamed" }] }]);
  expect(name).not.toBe("Renamed");
});

test("saved throws: where they go, and removing one takes it out of plans", async ({ page }) => {
  const { sent } = await open(page);
  await page.locator(".tc-group").first().getByLabel(/^Throw at/).first().selectOption("#1");
  await page.getByRole("button", { name: "Saved throws" }).click();
  await page.locator(".tc-throw").first().click();
  await shot(page, "throws");
  await page.locator(".tc-throws li").first().getByRole("button", { name: /^Remove/ }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Remove" }).click();
  await expect(page.locator(".tc-throws li")).toHaveCount(1);
  const got = await save(page, sent);
  expect(got.delete_throws).toEqual(["1"]);
  expect(got.plans[0].groups[0].stops[1].opts.throw).toBeUndefined();
});

test("unsaved plans are asked about, kept after a crash, and saved with the keyboard", async ({ page }) => {
  const { drafts, sent } = await open(page);
  await form(page).getByLabel("Plan name").fill("Keep me");
  await page.getByRole("button", { name: "Other map" }).click();
  await page.getByRole("alertdialog").getByRole("button", { name: /Cancel|Stay/ }).click();
  await expect(form(page).getByLabel("Plan name")).toHaveValue("Keep me");
  await expect.poll(() => drafts.tactics, { timeout: 25_000 }).toBeTruthy();
  await page.goto(`/tools-dev.html?open=tactics:${MAP}`);
  await page.locator(".tools-draft").getByRole("button", { name: "Recover" }).click();
  await expect(form(page).getByLabel("Plan name")).toHaveValue("Keep me");
  await page.keyboard.press("ControlOrMeta+s");
  await expect.poll(() => sent[0]?.plans[0].name).toBe("Keep me");
});

test("the first plan on a map, and nothing wider than the window", async ({ page }) => {
  const { sent } = await open(page, { plans: [], throws: [] });
  await expect(page.getByText("No T plans yet")).toBeVisible();
  await shot(page, "empty");
  await page.locator(".tc-start").getByRole("button", { name: "New plan…" }).click();
  await page.locator('[data-starter="blank"]').click();
  for (const part of ["Playbook", "Saved throws", "Plans"]) {
    await page.getByRole("button", { name: part, exact: true }).click();
    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
  }
  expect((await save(page, sent)).plans).toHaveLength(1);
});

test("a saved throw is renamed, and only with the Save", async ({ page }) => {
  const { sent } = await open(page);
  await page.getByRole("button", { name: "Saved throws" }).click();
  await page.locator(".tc-throws li").first().getByRole("button", { name: /^Rename/ }).click();
  await page.getByRole("alertdialog").getByRole("textbox").fill("Xbox smoke");
  await page.getByRole("alertdialog").getByRole("button", { name: "Rename" }).click();
  await expect(page.locator(".tc-throw").first()).toContainText("Xbox smoke");
  expect((await save(page, sent)).rename_throws).toEqual({ "1": "Xbox smoke" });
  await expect(page.locator(".tc-throw").first()).toContainText("Xbox smoke");
  await expect(page.locator(".tl-actionbar")).not.toContainText("Unsaved changes");
});

test("Test: the open plan goes to the simulator, and its report says how it did and where it broke", async ({ page }) => {
  const { file, started } = await open(page);
  const name = (file.plans[0] as { name: string }).name;
  await page.locator(".tl-actionbar").getByRole("button", { name: "Test…" }).click();
  await expect(page.getByLabel("T plan", { exact: true })).toHaveValue(name);
  await page.getByRole("group", { name: "Rounds" }).getByRole("button", { name: "20" }).click();
  await shot(page, "sim");
  await page.getByRole("button", { name: "Run the simulation" }).click();
  await expect.poll(() => started[0]).toMatchObject({ map: MAP, plan_t: name, plan_ct: "none", rounds: 20 });
  await page.goto("/tools-dev.html?open=health:report:7");
  const box = page.locator(".plan-result");
  await expect(box.locator('[data-side="t"]')).toContainText("Won 4 of 6 rounds (67%)");
  await expect(box.locator('[data-side="t"]')).toContainText("Given up in 2 of 6 rounds (half the team died: 2)");
  await expect(box.locator(".plan-spot")).toHaveCount(2);
  await box.scrollIntoViewIfNeeded();
  await shot(page, "sim-report");
});

test("plans that came with the map wait to be added", async ({ page }) => {
  await open(page, { plans: [], shared: [{ side: "t", name: "B rush" }] });
  const banner = page.locator(".banner", { hasText: "This map came with 1 plan: B rush" });
  await shot(page, "shared");
  await expect(page.locator(".tc-plan")).toHaveCount(0);
  await banner.getByRole("button", { name: "Add to my plans" }).click();
  await expect(page.locator(".tc-plan")).toHaveCount(1);
  await expect(banner).toHaveCount(0);
  await expect(page.locator(".tl-actionbar")).not.toContainText("Unsaved changes");
});

test("publishing a map takes your plans along only when asked", async ({ page }) => {
  const { published } = await fakeTactics(page);
  await page.goto(`/tools-dev.html?open=${encodeURIComponent(`community:publish:${MAP}`)}`);
  await page.getByRole("textbox", { name: "Made by" }).fill("qa");
  const make = page.getByRole("button", { name: "Make the package" });
  await make.click();
  await expect.poll(() => published[0]).toMatchObject({ tactics: false });
  await page.getByLabel("Include my 3 plans for the bots").check();
  await make.click();
  await expect.poll(() => published[1]).toMatchObject({ tactics: true });
});
