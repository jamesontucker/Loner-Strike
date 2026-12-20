// UX audit C (2.0), maps and publishing: what ux-c-maps-*.spec.ts share (pictures, answers).
import { test, type Page, type Route } from "@playwright/test";
import { mkdirSync } from "node:fs";

const SHOTS = process.env.LS_SHOTS || "";
if (SHOTS) mkdirSync(SHOTS, { recursive: true });
/** A picture for the screenshot check (LS_SHOTS), named for the project (large 1440, small 1024). */
export async function shot(page: Page, name: string) {
  if (!SHOTS) return;
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${SHOTS}/${name}-${test.info().project.name}.png` });
}
export const json = (r: Route, body: unknown) => r.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(body) });

export const READY = (o: Record<string, unknown> = {}) => ({
  map: "de_dust2", nav: { ok: true, areas: 1240, problem: null }, places: 0, knowledge: "partial", radar: false, tactics: 0, sim: null, ...o,
});
export const REPORT = {
  name: "de_dust2", game: "cstrike", title: "Dust II", size: 1.2e6, bsp: { ok: true, error: null },
  textures: { total: 40, embedded: 0, missing: [], fixable: 0, wads: [] }, files: [],
  res: { stockMap: true, exists: false, listed: 0, missing: [], broken: [], wanted: 0 },
  nav: { exists: true, file: "de_dust2.nav", version: 9, areas: 1240, places: 20, namedAreas: 0, matchesMap: true },
  lsv: { exists: true, stage: "angles", done: false, fits: true }, looksIn: ["cstrike"], problems: 0, gamebanana: null, inUse: false,
};

export async function readyFakes(page: Page, ready = READY()) {
  await page.route("**/api/tools/doctor/de_dust2/bots", (r) => json(r, ready));
  await page.route("**/api/tools/doctor/de_dust2", (r) => json(r, REPORT));
  await page.route("**/api/tools/overview/de_dust2", (r) => json(r, { name: "de_dust2", game: "cstrike", current: null, hasNav: true, heights: { low: 0, high: 512, cut: 400 }, frame: { zoom: 1, origin: [0, 0, 0], rotated: false }, marks: { bomb: 2, buy: 2, rescue: 0, vip: 0, spawns: 20, hostages: 0 }, stock: true, backups: false, inUse: false }));
}
