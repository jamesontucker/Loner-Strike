// P10: the spray composer, Crosshair & config and Demos (docs/TOOLS-NOTES.md, P10).
// Same harness as tools.spec.ts (tools-dev.html against the real game files). Nothing here
// installs a spray or saves a config: designs are saved in the dev server's app folder (a
// temp folder) and deleted again.
import { expect, test, type Page } from "@playwright/test";

const IGNORED = [/status of 404/, /Download the React DevTools/];

function watch(page: Page) {
  const problems: string[] = [];
  page.on("console", (m) => {
    if (m.type() === "error" && !IGNORED.some((r) => r.test(m.text()))) problems.push(`console: ${m.text()}`);
  });
  page.on("pageerror", (e) => problems.push(`crash: ${e.message}`));
  return problems;
}

/** nothing in the content sticks out past the window */
async function fits(page: Page) {
  const wide = await page.evaluate(() => {
    const w = document.documentElement.clientWidth;
    return [...document.querySelectorAll<HTMLElement>(".content *")]
      .filter((el) => el.offsetParent && el.getBoundingClientRect().right > w + 1 && getComputedStyle(el).position !== "fixed")
      .slice(0, 3)
      .map((el) => `${el.tagName.toLowerCase()}.${[...el.classList].join(".")}`);
  });
  expect(wide, "something sticks out past the window").toEqual([]);
}

/** a small PNG made in the page (a red square on clear) */
async function pngFile(page: Page) {
  const b64 = await page.evaluate(() => {
    const c = document.createElement("canvas");
    c.width = c.height = 64;
    const g = c.getContext("2d")!;
    g.fillStyle = "#e02020";
    g.fillRect(8, 8, 48, 48);
    return c.toDataURL("image/png").split(",")[1];
  });
  return { name: "red-square.png", mimeType: "image/png", buffer: Buffer.from(b64, "base64") };
}

test.describe("spray composer", () => {
  test("layers, handles, undo, the game's look, save and open", async ({ page }, info) => {
    const problems = watch(page);
    await page.goto("/tools-dev.html?open=spray");
    const stage = page.locator(".sc-stage svg");
    await expect(stage).toBeVisible({ timeout: 20_000 });

    // starts from the graffiti template: three layers, and the game's look comes back
    const layers = page.getByRole("listbox", { name: "Layers, top first" }).getByRole("option");
    await expect(layers).toHaveCount(3);
    await expect(page.locator(".sc-wall img.spray-img")).toBeVisible({ timeout: 15_000 });
    await expect(page.locator(".sc-facts")).toContainText("96×96 in game");

    // add a sticker and words, pick the words by clicking the canvas
    await page.getByRole("button", { name: "Add a star sticker" }).click();
    await page.getByRole("button", { name: "Words", exact: true }).click();
    await expect(layers).toHaveCount(5);
    await expect(page.getByRole("region", { name: "Words settings" })).toBeVisible();

    // a picture from a file
    await page.locator('.sc-page input[type="file"]').setInputFiles(await pngFile(page));
    await expect(layers).toHaveCount(6);
    await expect(page.getByRole("region", { name: "Picture settings" })).toBeVisible();

    // opacity: 100% shows the layer fully (the default), and the sticker picker is a grid
    // (the slider is in percent since the number boxes, ac52982bc, as the box beside it)
    await expect(page.getByRole("slider", { name: "Opacity" })).toHaveValue("100");
    await expect(page.getByText("See-through", { exact: true })).toHaveCount(0);
    await page.getByRole("button", { name: "Add a heart sticker" }).click();
    const picker = page.getByRole("group", { name: "Sticker shape" });
    const firstRow = await picker.getByRole("button").evaluateAll((els) => {
      const tops = els.map((e) => Math.round(e.getBoundingClientRect().top));
      return tops.filter((t) => t === tops[0]).length;
    });
    expect(firstRow, "stickers per row").toBeGreaterThanOrEqual(6);
    await expect(page.getByRole("group", { name: "Place" })).toBeInViewport();
    await page.keyboard.press("Delete");
    await page.locator(".sc-layer").filter({ hasText: "red-square" }).click();

    // drag it: one undo step, Undo puts it back, Redo again
    await page.locator(".sc-stage").evaluate((el) => el.scrollIntoView({ block: "center" }));
    const before = await page.locator(".sc-box polygon").getAttribute("points");
    const box = (await stage.boundingBox())!;
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width / 2 + 60, box.y + box.height / 2 + 30, { steps: 6 });
    await page.mouse.up();
    const after = await page.locator(".sc-box polygon").getAttribute("points");
    expect(after).not.toEqual(before);
    await page.keyboard.press("ControlOrMeta+z");
    await expect(page.locator(".sc-box polygon")).toHaveAttribute("points", before!);
    await page.keyboard.press("ControlOrMeta+Shift+z");
    await expect(page.locator(".sc-box polygon")).toHaveAttribute("points", after!);

    // turn it with the knob
    const knob = (await page.locator(".sc-knob").boundingBox())!;
    await page.mouse.move(knob.x + knob.width / 2, knob.y + knob.height / 2);
    await page.mouse.down();
    await page.mouse.move(knob.x + 120, knob.y + 80, { steps: 6 });
    await page.mouse.up();
    await expect(page.getByRole("slider", { name: "Turn" })).not.toHaveValue("0");

    // hide, lock, duplicate, delete
    await page.keyboard.press("ControlOrMeta+d");
    await expect(layers).toHaveCount(7);
    await page.keyboard.press("Delete");
    await expect(layers).toHaveCount(6);
    await page.getByRole("button", { name: /^Hide / }).first().click();
    await expect(page.locator(".sc-layer.hidden")).toHaveCount(1);

    // one color: the game's look follows
    await page.getByRole("group", { name: "Colors" }).getByRole("button", { name: "One color" }).click();
    await expect(page.locator(".sc-facts")).toContainText("one color", { timeout: 10_000 });
    await fits(page);
    await page.screenshot({ path: info.outputPath("spray-composer.png"), fullPage: true });

    // save, then it's in Designs & templates and opens again
    const name = `p10 test ${Date.now()}`;
    await page.getByLabel("Design name").fill(name);
    await page.getByRole("region", { name: "Save" }).getByRole("button", { name: "Save design" }).click();
    await expect(page.getByText(`Saved “${name}”.`)).toBeVisible();
    await page.getByRole("button", { name: "Designs & templates…" }).click();
    const sheet = page.getByRole("dialog", { name: "Start a spray" });
    await expect(sheet.getByRole("button", { name: `Open ${name}` })).toBeVisible();
    await page.screenshot({ path: info.outputPath("spray-designs.png") });
    await sheet.getByRole("button", { name: /^Graffiti tag/ }).click();
    await expect(layers).toHaveCount(3);
    await page.getByRole("button", { name: "Designs & templates…" }).click();
    await sheet.getByRole("button", { name: `Open ${name}` }).click();
    await expect(layers).toHaveCount(6);
    await expect(page.getByLabel("Design name")).toHaveValue(name);
    // and delete it again
    await page.getByRole("button", { name: "Designs & templates…" }).click();
    await sheet.getByRole("button", { name: `Delete ${name}` }).click();
    await page.getByRole("button", { name: "Delete", exact: true }).last().click();
    await expect(sheet.getByRole("button", { name: `Open ${name}` })).toHaveCount(0);
    expect(problems).toEqual([]);
  });
});

test("spray: Start a spray sheet (templates grid, focus, keys) and Opacity in game", async ({ page }, info) => {
  const problems = watch(page);
  await page.goto("/tools-dev.html?open=spray");
  await expect(page.locator(".sc-stage svg")).toBeVisible({ timeout: 20_000 });
  await page.getByRole("button", { name: "Designs & templates…" }).click();
  const sheet = page.getByRole("dialog", { name: "Start a spray" });
  await expect(sheet).toBeVisible();
  // the header, a title in it, a Close in the footer
  await expect(sheet.locator(".ed-dlg-head h2")).toHaveText("Start a spray");
  await expect(sheet.locator(".ed-dlg-foot").getByRole("button", { name: "Close" })).toBeVisible();
  const grid = sheet.getByRole("list").last();
  const cards = grid.getByRole("listitem");
  const n = await cards.count();
  expect(n).toBeGreaterThanOrEqual(12);
  // focus starts on a card (the open design or the first template), not on the ×
  await expect(sheet.locator("[data-card]:focus")).toHaveCount(1);
  // every card the same size; full rows (no card alone on the last one)
  const boxes = await cards.evaluateAll((els) => els.map((e) => e.getBoundingClientRect()).map((r) => [Math.round(r.width), Math.round(r.height), Math.round(r.top)]));
  expect(new Set(boxes.map((b) => b[0])).size, "card widths").toBe(1);
  expect(new Set(boxes.map((b) => b[1])).size, "card heights").toBe(1);
  const rows = new Map<number, number>();
  for (const b of boxes) rows.set(b[2], (rows.get(b[2]) ?? 0) + 1);
  const perRow = [...rows.values()];
  expect(perRow[perRow.length - 1], "last row is full").toBe(perRow[0]);
  // every template has its picture
  const pics = await grid.locator("img").evaluateAll((els) => els.map((e) => (e as HTMLImageElement).naturalWidth));
  expect(pics.every((w) => w > 0)).toBe(true);
  // arrow keys move between cards
  await grid.locator("[data-card]").first().focus();
  await page.keyboard.press("ArrowRight");
  await expect(grid.locator("[data-card]").nth(1)).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(grid.locator("[data-card]").nth(1 + perRow[0])).toBeFocused();
  await fits(page);
  await page.screenshot({ path: info.outputPath("spray-start.png") });
  // Esc closes it and focus goes back to the button
  await page.keyboard.press("Escape");
  await expect(sheet).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Designs & templates…" })).toBeFocused();

  // Opacity says what happens in game, for each color mode
  await page.getByRole("option").first().click();
  const slider = page.getByRole("slider", { name: "Opacity" });
  await slider.fill("50");
  await expect(page.locator(".sc-opacity-note")).toContainText("solid where nothing is under it");
  await page.getByRole("group", { name: "Colors" }).getByRole("button", { name: "One color" }).click();
  await expect(page.locator(".sc-opacity-note")).toContainText("see-through");
  // the in-game preview is drawn plainly (no blending into the wall)
  await expect(page.locator(".sc-wall img.spray-img")).toBeVisible({ timeout: 15_000 });
  expect(await page.locator(".sc-wall img.spray-img").evaluate((e) => getComputedStyle(e).mixBlendMode + " " + getComputedStyle(e).opacity)).toBe("normal 1");
  expect(problems).toEqual([]);
});

test("spray: lettering fonts from this computer (picker, search, drawn with the file, missing on open)", async ({ page }, info) => {
  const problems = watch(page);
  await page.goto("/tools-dev.html?open=spray");
  await expect(page.locator(".sc-stage svg")).toBeVisible({ timeout: 20_000 });
  await page.getByRole("button", { name: "Words", exact: true }).click();
  const button = page.getByRole("button", { name: /^Font: / });
  await expect(button).toHaveAccessibleName("Font: Impact");
  await button.click();
  const list = page.getByRole("listbox", { name: "Fonts" });
  await expect(list).toBeVisible();
  // built-in first, then the installed ones (the test machine has some)
  const groups = page.locator(".sc-font-group");
  await expect(groups.first()).toHaveText("Built-in");
  await expect(groups.nth(1)).toHaveText("On this computer", { timeout: 20_000 });
  const options = list.getByRole("option");
  await expect.poll(() => options.count(), { timeout: 20_000 }).toBeGreaterThan(20);
  // search, keys: pick the first installed match with Enter
  // (a family no built-in's name contains: "Arial" also finds the built-in Arial Black)
  const fam = process.platform === "win32" ? "Segoe UI" : "Menlo";
  await page.getByRole("combobox", { name: "Search fonts" }).fill(fam);
  await expect(groups).toHaveCount(1);
  await expect(options.first()).toHaveCSS("font-family", new RegExp(fam));
  await page.screenshot({ path: info.outputPath("spray-fonts.png") });
  await page.keyboard.press("Enter");
  await expect(list).toHaveCount(0);
  await expect(button).toHaveAccessibleName(`Font: ${fam}`);
  // the canvas has the real file: the family is in document.fonts, loaded
  await expect.poll(() => page.evaluate((f) => [...document.fonts].some((x) => x.family.replace(/"/g, "") === f && x.status === "loaded"), fam)).toBe(true);
  // Esc closes only the list
  await button.click();
  await page.keyboard.press("Escape");
  await expect(list).toHaveCount(0);
  await expect(button).toBeFocused();

  // a design made with a font this computer doesn't have: drawn in Impact, with a note
  const name = `p10 font ${Date.now()}`;
  const doc = { v: 2, shape: "square", background: "", layers: [{ kind: "text", name: "Words", text: "HI", font: "Nope Sans 1987", size: 120, x: 256, y: 256, rot: 0, scale: 1, flipX: false, flipY: false, opacity: 1, hidden: false, locked: false, bold: false, italic: false, colour: "#ffffff", outline: 0, outlineColour: "#000000", shadow: false, shadowColour: "#000000" }] };
  const saved = await page.evaluate(async ([n, d]) => (await fetch("/api/tools/spray/design/save", { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify({ name: n, doc: d, thumb: "" }) })).json(), [name, doc] as const);
  expect(saved.ok).toBe(true);
  // (saved behind the page's back: load the page again so the list has it)
  await page.reload();
  await expect(page.locator(".sc-stage svg")).toBeVisible({ timeout: 20_000 });
  await page.getByRole("button", { name: "Designs & templates…" }).click();
  await page.getByRole("dialog", { name: "Start a spray" }).getByRole("button", { name: `Open ${name}` }).click();
  await expect(page.getByText(/“Nope Sans 1987” isn't installed on this computer/).first()).toBeVisible();
  await page.getByRole("option").first().click();
  await expect(page.locator(".sc-font-missing")).toContainText("Impact");
  await expect(page.getByRole("button", { name: /^Font: / })).toHaveAccessibleName("Font: Nope Sans 1987");
  // clean up
  await page.evaluate(async (id) => fetch("/api/tools/spray/design/delete", { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify({ id }) }), saved.id);
  expect(problems).toEqual([]);
});

test("crosshair & config: tabs, preset cards, nothing sticks out", async ({ page }, info) => {
  const problems = watch(page);
  await page.goto("/tools-dev.html?open=playercfg");
  const tabs = page.getByRole("tablist", { name: "Settings" });
  await expect(tabs).toBeVisible({ timeout: 20_000 });
  await expect(page.locator(".pc-canvas")).toBeVisible();
  for (const name of ["Crosshair", "Keys", "Mouse", "Network", "Video & HUD"]) {
    await tabs.getByRole("tab", { name }).click();
    await expect(tabs.getByRole("tab", { name })).toHaveAttribute("aria-selected", "true");
    await expect(page.getByRole("tabpanel").locator(".tl-row").first()).toBeVisible();
    await fits(page);
    await page.screenshot({ path: info.outputPath(`playercfg-${name.replace(/\W+/g, "-").toLowerCase()}.png`) });
  }
  // arrows move between the tabs
  await tabs.getByRole("tab", { name: "Video & HUD" }).press("ArrowRight");
  await expect(tabs.getByRole("tab", { name: "Crosshair" })).toHaveAttribute("aria-selected", "true");
  // a preset card changes things (not saved): Undo changes puts them back
  const cards = page.getByRole("region", { name: "Presets" }).locator(".pc-card");
  await expect(cards).toHaveCount(3);
  const pressed = await cards.evaluateAll((els) => els.map((e) => e.getAttribute("aria-pressed")));
  const off = cards.nth(pressed.indexOf("false"));
  await off.click();
  await expect(off).toHaveAttribute("aria-pressed", "true");
  const bar = page.getByRole("region", { name: "Save" });
  await expect(bar).toContainText("Unsaved changes");
  await bar.getByRole("button", { name: "More" }).click();
  await page.getByRole("menuitem", { name: "Show what gets saved" }).click();
  await expect(page.getByRole("dialog", { name: "What gets saved" })).toBeVisible();
  await page.getByRole("dialog", { name: "What gets saved" }).getByRole("button", { name: "Close" }).click();
  await bar.getByRole("button", { name: "Undo changes" }).click();
  await expect(bar).not.toContainText("Unsaved changes");
  expect(problems).toEqual([]);
});

test("demos: table, full dates, row actions on hover, side panel", async ({ page }, info) => {
  const problems = watch(page);
  await page.goto("/tools-dev.html?open=demos");
  await expect(page.locator(".dm-table, .tl-empty").first()).toBeVisible({ timeout: 20_000 });
  const rows = page.locator(".dm-row");
  test.skip((await rows.count()) === 0, "no demos in this game folder");
  // the date cell carries the full date and time
  await expect(rows.first().locator(".dm-c-when")).toHaveAttribute("title", /\d{4}/);
  // actions show on hover
  const acts = rows.first().locator(".dm-row-acts");
  await rows.first().hover();
  await expect(acts).toHaveCSS("opacity", "1");
  await expect(rows.first().getByRole("button", { name: /^Watch / })).toBeVisible();
  await expect(rows.first().getByRole("button", { name: /^Rename / })).toBeVisible();
  await expect(rows.first().getByRole("button", { name: /^Delete / })).toBeVisible();
  await expect(rows.first().getByRole("button", { name: /^Show .*\.dem in / })).toBeVisible();
  await expect(rows.first().getByRole("button", { name: /^Show my path in Replay/ })).toBeVisible();
  // picking a row opens its panel; Close shuts it
  await rows.first().click();
  const panel = page.locator(".dm-panel");
  await expect(panel).toBeVisible();
  await expect(panel.locator(".dm-facts")).toContainText("Recorded");
  await expect(panel.locator(".dm-facts")).toContainText(/\d{4}/);
  await fits(page);
  await page.screenshot({ path: info.outputPath("demos-panel.png") });
  // ↓ moves the pick
  if ((await rows.count()) > 1) {
    await rows.first().focus();
    await page.keyboard.press("ArrowDown");
    await expect(rows.nth(1)).toHaveClass(/\bon\b/);
  }
  await panel.getByRole("button", { name: "Close" }).click();
  await expect(panel).toHaveCount(0);
  // the filter is a segmented control, the "Looked in" words a tooltip
  await expect(page.getByRole("group", { name: "Which demos" }).getByRole("button")).toHaveCount(3);
  await expect(page.locator(".tl-page > p.small-note")).toHaveCount(0);
  expect(problems).toEqual([]);
});
