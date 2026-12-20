// UX audit C (2.0): the map editor for the ux-c-editor*.spec.ts flows, with every request faked
// (walk-fakes.ts + the compile, save, map list and Publish routes here).
import type { Page } from "@playwright/test";
import { mkdirSync } from "node:fs";
import { editorMeshes, fakeAll, openTool, toolAnswer } from "./walk-fakes";

const SHOTS = process.env.LS_SHOTS;
if (SHOTS) mkdirSync(SHOTS, { recursive: true });
export const shot = async (page: Page, name: string) => {
  if (!SHOTS) return;
  await page.waitForTimeout(400);
  await page.screenshot({ path: `${SHOTS}/ux-c-editor-${name}-${page.viewportSize()!.width}.png` });
};

type Doc = Record<string, unknown>;
const STATUS = { installed: true, version: "v34", bytes: 5.2e6, url: "", licence: "", folder: "/fake/sdhlt", canRun: true, cantRun: null, suggestName: "aim_duel", busy: false, cores: 8, threads: 6 };
const job = (result: Record<string, unknown>) => ({
  id: 7, kind: "compile", running: false, stage: "done", label: "", fraction: 1, seconds: 14, problems: [], leak: null, error: null, stopped: false,
  result: { map: "aim_duel", bsp: "/fake/compile/aim_duel.bsp", bytes: 412_000, preset: "normal", installed: true, nav: { state: "none" }, ...result },
  stages: [],
});

type Opts = { doc?: Partial<Doc>; result?: Record<string, unknown>; inGame?: boolean; start?: (body: Record<string, unknown>) => unknown };
/** The editor with aim_duel open (or the start card with `start` off) and the compile routes; the requests made, in order */
export async function editor(page: Page, o: Opts & { open?: boolean } = {}) {
  await fakeAll(page, { kind: o.open === false ? "empty" : "normal" });
  const asked: { path: string; body: Record<string, unknown> | null }[] = [];
  let started = false;
  await page.route(
    (u) => /\/api\/(tools\/(editor\/(doc|meshes|recent|save|budget)|compile\/(status|progress|logs|start)|doctor\/[^/]+\/res|community\/publish\/)|maps$)/.test(u.pathname),
    async (r) => {
      const path = new URL(r.request().url()).pathname;
      const body = r.request().method() === "POST" ? ((r.request().postDataJSON() ?? null) as Record<string, unknown> | null) : null;
      asked.push({ path, body });
      if (path.endsWith("/editor/doc")) {
        if (o.open === false) return r.fulfill({ json: { error: "No map is open in the editor. Start a new map or open one." } });
        const d = structuredClone(toolAnswer("normal", path, false) as Doc);
        return r.fulfill({ json: { ...d, name: "aim_duel", ...o.doc } });
      }
      if (path.endsWith("/editor/meshes")) return r.fulfill({ status: 200, contentType: "application/octet-stream", body: editorMeshes() });
      if (path.endsWith("/editor/recent")) return r.fulfill({ json: { files: [] } });
      // (the engine-limits check before Publish and Playtest: nothing near a limit)
      if (path.endsWith("/editor/budget")) return r.fulfill({ json: { error: "(test: no budget)" } });
      if (path.endsWith("/editor/save")) return r.fulfill({ json: { saved: true, file: "aim_duel.lsmap", state: { docId: 1, revision: 4, name: "aim_duel", saved: true, dirty: false, undo: null, redo: null } } });
      if (path.endsWith("/compile/status")) return r.fulfill({ json: STATUS });
      if (path.endsWith("/compile/start")) {
        started = true;
        return r.fulfill({ json: o.start ? o.start(body ?? {}) : { ok: true, map: "aim_duel" } });
      }
      if (path.endsWith("/compile/progress")) return r.fulfill({ json: started ? { job: job(o.result ?? {}), lines: [], next: 0 } : { job: null } });
      if (path.endsWith("/compile/logs")) return r.fulfill({ json: { compile: null, playtest: null } });
      if (path.includes("/doctor/")) return r.fulfill({ json: { ok: true } });
      if (path.includes("/community/publish/")) return r.fulfill({ json: { error: "(test: the publish page's checks)" } });
      if (path === "/api/maps") return r.fulfill({ json: ["de_dust2", ...(o.inGame ? ["aim_duel"] : [])].map((name) => ({ name, cat: "de", nav: true, thumb: null, by: "", source: name === "aim_duel" ? "added" : "stock", fav: false, hidden: false, recent: 0 })) });
      return r.fallback();
    },
  );
  await openTool(page, "editor", false);
  if (o.open !== false) {
    // (the map open in the app: the start card's "Back to aim_duel", or the editor at once)
    const back = page.getByRole("button", { name: /^Back to aim_duel/ });
    await back.or(page.locator(".ed-pane").first()).first().waitFor({ timeout: 45_000 });
    if (await back.isVisible().catch(() => false)) await back.click();
    await page.locator(".ed-pane").first().waitFor({ timeout: 30_000 });
    for (const b of ["Not now", "Got it"]) await page.getByRole("button", { name: b, exact: true }).first().click({ timeout: 800 }).catch(() => undefined);
  }
  await page.waitForTimeout(1500);
  return asked;
}
export const compileTab = (page: Page) => page.getByRole("tab", { name: "Compile", exact: true }).first().click();
export const compileButton = (page: Page) => page.locator(".compile-panel").getByRole("button", { name: "Compile", exact: true });
export const started = (asked: { path: string }[]) => asked.filter((a) => a.path.endsWith("/compile/start"));
