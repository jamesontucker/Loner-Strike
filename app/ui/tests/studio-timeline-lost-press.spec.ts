// Game Mode Studio's Timeline: a key being dragged when the press is lost (Alt+Tab with the button
// held, a touch the system takes over) stops where it got to, as one undo step, and the mouse moves
// it no further (common/pointerHold.ts, the second 2.0 review's lost-pointerup class). Runs against
// the Tools dev server, like studio-timeline-layout. LS_SHOTS=<folder>: a picture of it.
import { expect, test } from "@playwright/test";

const H = { "X-Panel": "1" };

test("Timeline: a key drag lost mid-way stops there as one undo step", async ({ page }, info) => {
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  const id = `pw_tl_lost_${info.project.name}`;
  const tpl = await (await page.request.get("/src/views/tools/studio/templates/team-dm.graph.json")).json();
  tpl.mode.id = id;
  tpl.timelines = [
    {
      id: "tl1", name: "Hill Glow", length: 4, loop: true, tick: 0.1,
      tracks: [{ id: "r", name: "Radius", kind: "float", keys: [{ t: 0, v: 160 }, { t: 1, v: 227 }, { t: 4, v: 153 }] }],
    },
  ];
  expect((await (await page.request.post(`/api/tools/studio/graph/${id}`, { data: { graph: tpl }, headers: H })).json()).ok).toBeTruthy();
  await page.goto(`/tools-dev.html?open=studio:${id}/tl1`);
  const key = page.locator("svg.st-tl-lane").first().locator('.st-tl-k[data-key="1"]').first();
  await expect(key).toBeVisible({ timeout: 20_000 });
  await page.evaluate(() => window.addEventListener("pointerdown", (e) => ((window as unknown as { __pid: number }).__pid = e.pointerId), true));
  const cx = async () => Number(await key.getAttribute("cx"));
  const x0 = await cx();
  const b = (await key.boundingBox())!;
  const at = { x: b.x + b.width / 2, y: b.y + b.height / 2 };
  await page.mouse.move(at.x, at.y);
  await page.mouse.down();
  await page.mouse.move(at.x + 60, at.y, { steps: 6 });
  await expect.poll(cx).toBeGreaterThan(x0);
  // the system takes the press away
  await page.evaluate(([x, y]) => {
    const pid = (window as unknown as { __pid: number }).__pid;
    (document.elementFromPoint(x, y) ?? window).dispatchEvent(new PointerEvent("pointercancel", { pointerId: pid, bubbles: true }));
  }, [at.x + 60, at.y] as const);
  const got = await cx();
  // the button still down here: the key goes no further
  await page.mouse.move(at.x + 160, at.y, { steps: 6 });
  await page.waitForTimeout(400);
  expect(await cx()).toBe(got);
  await page.mouse.up();
  const dir = process.env.LS_SHOTS;
  await page.screenshot({ path: dir ? `${dir}/lost-timeline-${page.viewportSize()!.width}.png` : info.outputPath("lost-timeline.png") });
  // one undo step puts it back
  // (a small window folds Undo into More)
  const undo = page.getByRole("button", { name: "Undo", exact: true }).first();
  if (!(await undo.isVisible())) await page.getByTestId("studio-more").click();
  await undo.click();
  await expect.poll(cx).toBe(x0);
  expect(errors, errors.join("\n")).toEqual([]);
});
