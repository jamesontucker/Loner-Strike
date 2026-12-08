// A weapon's logic graph, opened from Weapon Studio: a new one is made only where there's none. A server
// error, a damaged file or another weapon's logic is said, and nothing is written over it. In Game Mode
// Studio it's this weapon's logic, with a way back to the weapon.
import { expect, test, type Page, type Route } from "@playwright/test";
import { fakeModels } from "./range-models";
import { fakeStudios } from "./studio-fakes";

const graph = (weapon: string) => ({ schema: "loner-strike/graph", version: 4, mode: { id: "lsw_rifle", uid: "8b0f5c1e-1d2a-4b3c-9d4e-5f6a7b8c9d0e", name: "Rifle logic", description: "", weapon }, variables: [], comments: [], nodes: [{ id: "n1", type: "wpn.on_hit", pos: { x: 80, y: 80 }, params: { name: weapon } }], edges: [] });

async function open(page: Page, answer: (r: Route) => Promise<unknown>) {
  const saved: unknown[] = [];
  await fakeStudios(page);
  await fakeModels(page);
  await page.route("**/api/tools/studio/validate", (r) => r.fulfill({ json: { problems: [] } }));
  await page.route("**/api/tools/studio/graphs", (r) => r.fulfill({ json: { graphs: [] } }));
  await page.route("**/api/tools/studio/graph/lsw_rifle", (r) => (r.request().method() === "POST" ? (saved.push(r.request().postDataJSON()), r.fulfill({ json: { ok: true } })) : saved.length ? r.fulfill({ json: { graph: (saved[0] as { graph: unknown }).graph } }) : answer(r)));
  await page.goto("/tools-dev.html?open=weapons");
  await page.getByRole("button", { name: "Advanced", exact: true }).click();
  await page.locator('[data-section="logic"] summary').click();
  await page.getByRole("button", { name: "Edit in Game Mode Studio" }).click();
  return saved;
}
const inStudio = (page: Page) => expect(page.getByText("Logic for rifle")).toBeVisible({ timeout: 20_000 });

for (const [what, answer] of [
  ["a 404", (r: Route) => r.fulfill({ status: 404, json: {} })],
  ["the app's own words", (r: Route) => r.fulfill({ json: { error: "That graph isn't there any more.", error_key: "tools.studio.graphIsntThereAny" } })],
] as const)
  test(`no logic yet (${what}): one is made, and Back returns to the weapon`, async ({ page }) => {
    const saved = await open(page, answer);
    await inStudio(page);
    expect(saved).toHaveLength(1);
    expect((saved[0] as { graph: { mode: object } }).graph.mode).toMatchObject({ id: "lsw_rifle", weapon: "rifle" });
    await expect(page.getByTestId("studio-playtest")).toHaveCount(0);
    await page.getByRole("button", { name: "Back to Weapon Studio" }).click();
    await expect(page.locator(".sk-head h3")).toHaveText("Field rifle");
  });

test("logic that's there is opened, not made again", async ({ page }) => {
  const saved = await open(page, (r) => r.fulfill({ json: { graph: graph("rifle") } }));
  await inStudio(page);
  expect(saved).toHaveLength(0);
});

for (const [what, answer, says] of [
  ["a server error", (r: Route) => r.fulfill({ status: 500, body: "oops" }), /wrong/i],
  ["an error in words", (r: Route) => r.fulfill({ json: { error: "Couldn't read that graph (disk)." } }), /Couldn't read that graph/],
  ["a damaged graph", (r: Route) => r.fulfill({ json: { graph: { nope: 1 } } }), /damaged/],
  ["an answer that isn't one", (r: Route) => r.fulfill({ json: {} }), /damaged/],
  ["another weapon's logic", (r: Route) => r.fulfill({ json: { graph: graph("rifle_two") } }), /rifle_two's logic already has this name/],
] as const)
  test(`${what}: said, and nothing is written over it`, async ({ page }) => {
    const saved = await open(page, answer);
    await expect(page.locator(".toast")).toContainText(says);
    await page.waitForTimeout(400);
    expect(saved).toHaveLength(0);
    await expect(page.locator(".sk-head h3")).toHaveText("Field rifle");
  });
