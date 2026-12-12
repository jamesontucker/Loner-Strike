// The studio/tools walkthrough, part two: the main flows clicked through like a first-time creator
// (new, edit, preview, save), with a picture after each step, and a check that nothing redraws on
// its own while the page sits still (canvases swapped, the page changing, requests repeating).
// Same fakes as walk-studio.spec.ts; pictures and findings in LS_SHOTS.
import { test, type Page } from "@playwright/test";
import { appendFileSync } from "node:fs";
import { fakeAll, openTool } from "./walk-fakes";

const SHOTS = process.env.LS_SHOTS || "../test-results/walk";
const note = (o: object) => appendFileSync(`${SHOTS}/flows.jsonl`, JSON.stringify(o) + "\n");

async function snap(page: Page, name: string, sizes: [number, number][] = [[1440, 900]]) {
  for (const [w, h] of sizes) {
    await page.setViewportSize({ width: w, height: h });
    await page.waitForTimeout(700);
    await page.screenshot({ path: `${SHOTS}/flow-${name}-${w}x${h}.png` });
  }
  await page.setViewportSize({ width: 1440, height: 900 });
}

/** What changes on a page left alone for `ms`: DOM changes, canvases added or removed, requests. */
async function idle(page: Page, name: string, ms = 6000) {
  const reqs: string[] = [];
  const on = (r: { url: () => string }) => reqs.push(new URL(r.url()).pathname);
  page.on("request", on);
  await page.evaluate(() => {
    const w = window as unknown as { __walk: { muts: number; canvases: number; attrs: number } };
    w.__walk = { muts: 0, canvases: 0, attrs: 0 };
    new MutationObserver((list) => {
      for (const m of list) {
        if (m.type === "attributes") w.__walk.attrs++;
        else w.__walk.muts++;
        for (const n of [...m.addedNodes, ...m.removedNodes]) if (n instanceof HTMLCanvasElement || (n instanceof HTMLElement && n.querySelector("canvas"))) w.__walk.canvases++;
      }
    }).observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true });
  });
  await page.waitForTimeout(ms);
  const got = await page.evaluate(() => (window as unknown as { __walk: object }).__walk);
  page.off("request", on);
  const counts: Record<string, number> = {};
  for (const r of reqs) counts[r] = (counts[r] ?? 0) + 1;
  note({ idle: name, ...got, requests: counts });
}

async function step(page: Page, name: string, act: () => Promise<unknown>) {
  try {
    await act();
    await page.waitForTimeout(800);
    await snap(page, name);
  } catch (e) {
    note({ step: name, failed: String(e).slice(0, 300) });
    await snap(page, `${name}-FAILED`);
  }
}

test.beforeEach(async ({ page }) => {
  test.setTimeout(120_000);
  page.on("pageerror", (e) => note({ pageerror: e.message.slice(0, 300) }));
});

test("palette", async ({ page }) => {
  await fakeAll(page);
  await openTool(page, "overview", false);
  await page.waitForTimeout(2500);
  await snap(page, "create-overview", [[1440, 900], [1024, 680]]);
  await step(page, "palette-open", () => page.keyboard.press("Control+k"));
  await step(page, "palette-weapon", () => page.keyboard.type("weapon"));
  await step(page, "palette-none", () => page.keyboard.type("zzqx"));
  await page.keyboard.press("Escape");
});

test("game mode studio", async ({ page }) => {
  await fakeAll(page);
  await openTool(page, "studio", false);
  await page.waitForTimeout(2500);
  await step(page, "studio-blank-name", () => page.getByRole("button", { name: "Blank mode" }).first().click());
  await step(page, "studio-blank", async () => {
    await page.getByRole("textbox").last().fill("My first mode 2");
    await page.getByRole("button", { name: "Create", exact: true }).click();
  });
  await page.waitForTimeout(2000);
  await idle(page, "studio-blank");
  await snap(page, "studio-blank-sizes", [[1280, 800], [1024, 680]]);
  await page.getByRole("button", { name: "Back", exact: true }).first().click({ timeout: 4000 }).catch(() => undefined);
  await page.waitForTimeout(1000);
  await page.getByRole("button", { name: /Leave|Don.t save|Discard/ }).first().click({ timeout: 3000 }).catch(() => undefined);
  await step(page, "studio-example", async () => {
    await page.keyboard.press("Escape");
    await page.waitForTimeout(500);
    await page.getByText("Infection", { exact: true }).first().click();
  });
  await page.waitForTimeout(2000);
  await idle(page, "studio-example");
});

test("weapon studio", async ({ page }) => {
  await fakeAll(page);
  await openTool(page, "weapons", false);
  await page.waitForTimeout(3000);
  await idle(page, "weapons");
  await step(page, "weapons-new", () => page.getByRole("button", { name: /New weapon/ }).first().click());
  await page.keyboard.press("Escape");
  await step(page, "weapons-addmodes", () => page.getByRole("button", { name: /Add to modes/ }).first().click());
  await page.keyboard.press("Escape");
  await step(page, "weapons-modes-tab", () => page.getByRole("button", { name: "Modes", exact: true }).first().click());
  await step(page, "weapons-back", () => page.getByRole("button", { name: /Weapons & items/ }).first().click());
  await step(page, "weapons-edit", async () => {
    const name = page.locator("input").filter({ hasNot: page.locator("[type=search]") }).nth(0);
    await name.fill("Field rifle with a very long name");
  });
  await step(page, "weapons-save", () => page.getByRole("button", { name: "Save", exact: true }).last().click());
  await step(page, "weapons-rocket", () => page.getByText("Rocket launcher").first().click());
  await snap(page, "weapons-rocket-sizes", [[1280, 800], [1024, 680]]);
});

test("class studio", async ({ page }) => {
  await fakeAll(page);
  await openTool(page, "classes", false);
  await page.waitForTimeout(3000);
  await idle(page, "classes");
  for (const tab of ["stats", "weapons", "abilities", "where"]) await step(page, `classes-${tab}`, () => page.locator(`[data-tab="${tab}"]`).first().click());
  await step(page, "classes-new", () => page.getByRole("button", { name: /New class/ }).first().click());
  await page.keyboard.press("Escape");
  await step(page, "classes-modes", () => page.getByRole("button", { name: "Modes", exact: true }).first().click());
});

test("creature studio", async ({ page }) => {
  await fakeAll(page);
  await openTool(page, "creatures", false);
  await page.waitForTimeout(3000);
  await idle(page, "creatures");
  await step(page, "creatures-long", () => page.getByText("The Swamp Thing", { exact: false }).first().click());
  await step(page, "creatures-scroll", () => page.locator(".content, main").first().evaluate((e) => e.scrollBy(0, 700)));
  await step(page, "creatures-template", async () => {
    const sel = page.locator("select").filter({ hasText: /template/i }).first();
    await sel.selectOption({ index: 1 });
  });
  await page.keyboard.press("Escape");
  await step(page, "creatures-waves", () => page.getByRole("button", { name: /Waves/ }).first().click());
  await snap(page, "creatures-waves-sizes", [[1024, 680]]);
});

test("plugin studio", async ({ page }) => {
  await fakeAll(page, { own: { "/api/tools/plugins/file": { name: "welcome_message.sma", folder: "mine", text: '#include <amxmodx>\n\npublic plugin_init()\n{\n    register_plugin("Welcome", "1.0", "me");\n}\n\npublic client_putinserver(id)\n{\n    client_print(id, print_chat, "Welcome!");\n}\n', encoding: "utf-8", readOnly: null, reset: null, resetHint: null, history: "h1" } } });
  await openTool(page, "plugins", false);
  await page.waitForTimeout(3000);
  await step(page, "plugins-open", () => page.getByText("welcome_message.sma").first().click());
  await page.waitForTimeout(2000);
  await idle(page, "plugins-open");
  await step(page, "plugins-new", () => page.getByRole("button", { name: "New plugin" }).first().click());
  await page.keyboard.press("Escape");
  await step(page, "plugins-more", () => page.getByRole("button", { name: /More/ }).last().click());
  await page.keyboard.press("Escape");
  await snap(page, "plugins-open-sizes", [[1280, 800], [1024, 680]]);
});

test("map editor", async ({ page }) => {
  await fakeAll(page);
  await openTool(page, "editor", false);
  await page.waitForTimeout(3000);
  await step(page, "editor-backto", () => page.getByRole("button", { name: /Back to/ }).first().click());
  await page.waitForTimeout(3000);
  await idle(page, "editor-open");
  await snap(page, "editor-open-sizes", [[1280, 800], [1024, 680]]);
  await step(page, "editor-file-menu", () => page.getByRole("button", { name: "File", exact: true }).first().click());
  await page.keyboard.press("Escape");
  await step(page, "editor-palette", () => page.keyboard.press("Control+k"));
  await step(page, "editor-palette-type", () => page.keyboard.type("box"));
  await page.keyboard.press("Escape");
});

test("editor first run", async ({ page }) => {
  await fakeAll(page, { kind: "empty" });
  await openTool(page, "editor", true);
  await page.waitForTimeout(3000);
  await step(page, "editor-new", () => page.getByRole("button", { name: "New map" }).first().click());
});

for (const tool of ["doctor", "navfix", "callouts", "tactics", "map"])
  test(`map tool ${tool}`, async ({ page }) => {
    await fakeAll(page);
    await openTool(page, tool, false);
    await page.waitForTimeout(3000);
    await step(page, `${tool}-dust2`, () => page.getByText("de_dust2", { exact: true }).last().click());
    await page.waitForTimeout(3000);
    await snap(page, `${tool}-dust2-later`);
    await idle(page, `${tool}-dust2`);
  });

test("demos and replay", async ({ page }) => {
  await fakeAll(page, { own: { "/api/tools/demos/detail": { map: "de_dust2", game: "cstrike", protocol: 48, seconds: 312, parts: [{ title: "Playback", seconds: 312, frames: 9000 }], names: ["You", "Fudge", "Kevin"], server: "Dust2 only", maxPlayers: 16, frames: 9000, problem: null, canReplay: true } } });
  await openTool(page, "demos", false);
  await page.waitForTimeout(3000);
  await step(page, "demos-detail", () => page.getByText("ace_on_dust2").first().click());
  await step(page, "demos-unsafe", () => page.getByText("my clutch").first().click());
  await openTool(page, "health", false);
  await page.waitForTimeout(2500);
  note({ healthHead: await page.locator(".tools-head > p").first().evaluate((p) => ({ w: p.getBoundingClientRect().width, html: p.outerHTML.slice(0, 300), cls: [...document.querySelectorAll(".tools-head")].map((x) => x.className), max: getComputedStyle(p).maxWidth, head: getComputedStyle(p.parentElement!).display })) });
  await step(page, "health-pick", () => page.locator("select").first().selectOption("de_dust2"));
  await snap(page, "health-pick-sizes", [[1024, 680]]);
});

test("idle probe", async ({ page }) => {
  for (const tool of ["weapons", "classes"]) {
    await fakeAll(page);
    await openTool(page, tool, false);
    await page.waitForTimeout(4000);
    const what = await page.evaluate(async () => {
      const seen: Record<string, number> = {};
      const mo = new MutationObserver((list) => {
        for (const m of list) {
          const el = m.target as HTMLElement;
          const k = `${el.tagName?.toLowerCase()}.${String(el.className).slice(0, 40)} [${m.attributeName}] ${m.attributeName === "style" ? el.getAttribute("style")?.slice(0, 60) : ""}`;
          seen[k] = (seen[k] ?? 0) + 1;
        }
      });
      mo.observe(document.body, { subtree: true, attributes: true });
      await new Promise((r) => setTimeout(r, 4000));
      mo.disconnect();
      return Object.entries(seen).sort((a, b) => b[1] - a[1]).slice(0, 8);
    });
    note({ probe: tool, what });
  }
});
