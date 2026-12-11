// The studio/tools walkthrough: each studio and tool opened in the app's own page the way a
// first-time creator gets there, with every request faked (walk.config.ts). Pictures land in
// LS_SHOTS; what each page asked for and any page errors go in LS_SHOTS/requests.json.
import { test, type Page } from "@playwright/test";
import { appendFileSync, mkdirSync } from "node:fs";
import { fakeAll, openTool, type Walk } from "./walk-fakes";

const SHOTS = process.env.LS_SHOTS || "../test-results/walk";
mkdirSync(SHOTS, { recursive: true });
const SIZES: [number, number][] = [[1440, 900], [1280, 800], [1024, 680]];
const TOOLS = (process.env.LS_WALK_TOOLS || "editor studio weapons classes creatures plugins tactics doctor navfix callouts demos replay map health balance").split(" ");

export async function shots(page: Page, name: string, sizes = SIZES) {
  for (const [w, h] of sizes) {
    await page.setViewportSize({ width: w, height: h });
    await page.waitForTimeout(900);
    await page.screenshot({ path: `${SHOTS}/${name}-${w}x${h}.png` });
  }
  await page.setViewportSize({ width: 1440, height: 900 });
}

const KINDS = (process.env.LS_WALK_KINDS || "normal empty error loading").split(" ");
for (const kind of KINDS)
  for (const tool of TOOLS)
    test(`${kind} ${tool}`, async ({ page }) => {
      const errors: string[] = [];
      page.on("pageerror", (e) => errors.push(e.message));
      page.on("console", (m) => m.type() === "error" && !/Failed to load resource/.test(m.text()) && errors.push(`console: ${m.text().slice(0, 200)}`));
      const asked = await fakeAll(page, kind === "loading" ? { slow: 60_000 } : { kind: kind as Walk["kind"] });
      await openTool(page, tool, kind === "empty");
      await page.waitForTimeout(kind === "loading" ? 1500 : 4000);
      await shots(page, `${kind}-${tool}`, kind === "loading" ? [[1440, 900]] : SIZES);
      appendFileSync(`${SHOTS}/requests.jsonl`, JSON.stringify({ kind, tool, unanswered: [...((asked as Set<string> & { unanswered?: Set<string> }).unanswered ?? [])], errors: errors.slice(0, 20) }) + "\n");
    });
