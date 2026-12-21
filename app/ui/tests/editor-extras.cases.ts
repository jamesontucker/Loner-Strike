// 2.0 editor extras: coverage cases for the new commands (views/tools/editor/extrasCommands.ts),
// run with the others by editor-coverage-commands.spec.ts and editor-coverage-keys.spec.ts. The
// ones that open file dialogs are in editor-extras.spec.ts.
import { expect, type Page } from "@playwright/test";
import { writeFileSync, mkdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { cmd, counts, select, st } from "./editor-coverage.helpers";
import type { Case } from "./editor-coverage.cases";

const poll = <T>(fn: () => Promise<T>, timeout = 10_000) => expect.poll(fn, { timeout });
const view = (p: Page) => p.evaluate(async () => (await fetch("/api/tools/editor/view", { headers: { "X-Panel": "1" } })).json()) as Promise<{ animate: boolean; toggled: boolean; portals: boolean }>;
const setView = (p: Page, v: Record<string, boolean>) => p.evaluate(async (v) => (await fetch("/api/tools/editor/view", { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify(v) })).json(), v);
const invalid = (p: Page) => st(p, (s) => s.doc.brushes.filter((b: { invalid?: boolean }) => b.invalid).length);

/** A view setting flips, and is put back after (it's the app's, shared by every test). */
function flips(key: "animate" | "toggled" | "portals"): Pick<Case, "setup" | "check"> {
  return {
    setup: async (p) => (await view(p))[key],
    check: async (p, m, before) => {
      await poll(async () => (await view(p))[key]).toBe(!before);
      await setView(p, { [key]: before });
    },
  };
}

export const EXTRAS_CASES: Case[] = [
  { id: "edit.triangulate", menu: "Brush" as Case["menu"], label: "Triangulate invalid solids", setup: async (p, m) => {
    // the box's top corner pushed into it, J.A.C.K.'s way: an invalid solid
    await cmd(p, { op: "move_vertices", picks: [[m.a, [64, 64, 64]]], delta: [-24, -24, -40], invalid: true });
    await poll(() => invalid(p)).toBe(1);
    await select(p, { brushes: [m.a] });
    return (await counts(p)).brushes;
  }, check: async (p, m, n) => {
    await poll(() => invalid(p)).toBe(0);
    expect((await counts(p)).brushes).toBeGreaterThan(n);
  }, undo: async (p) => poll(() => invalid(p)).toBe(1) },
  { id: "view.backgrounds", menu: "View", label: "Background pictures…", check: async (p) => {
    await expect(p.getByRole("dialog", { name: "Background pictures" })).toBeVisible();
    await p.keyboard.press("Escape");
    await expect(p.getByRole("dialog", { name: "Background pictures" })).toHaveCount(0);
  } },
  { id: "view.animate", menu: "View", label: "Animate textures on/off", ...flips("animate") },
  { id: "view.toggled", menu: "View", label: "Show toggled textures (+A) on/off", ...flips("toggled") },
  { id: "map.portals", menu: "Map", label: "Show or hide portals", ...flips("portals") },
  // (U-026: once loaded, the item names the file it forgets)
  { id: "map.clearPortals", menu: "Map", label: "Forget the portals", menuLabel: "Forget the portals (cov.prt)", setup: async (p) => {
    const dir = join(tmpdir(), `ls-cov-prt-${process.pid}`);
    mkdirSync(dir, { recursive: true });
    const f = join(dir, "cov.prt");
    writeFileSync(f, "2\n1\n4 0 1 (0 0 0 ) (0 64 0 ) (0 64 64 ) (0 0 64 ) \n");
    await p.evaluate(async (path) => (await fetch("/api/tools/editor/portals/load", { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify({ path }) })).json(), f);
    await p.evaluate(async () => (await import(/* @vite-ignore */ "/src/views/tools/editor/extrasStore.ts")).refreshPortals());
  }, check: async (p) => poll(() => p.evaluate(async () => (await (await fetch("/api/tools/editor/portals", { headers: { "X-Panel": "1" } })).json()).loaded)).toBe(false) },
];
