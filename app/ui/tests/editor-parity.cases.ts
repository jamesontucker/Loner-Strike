// 2.0 (editor parity with Hammer 3.5 and J.A.C.K.): coverage cases for the new commands
// (views/tools/editor/ParityPanels.tsx parityCommands), run with the others by
// editor-coverage-commands.spec.ts and editor-coverage-keys.spec.ts.
import { expect, type Page } from "@playwright/test";
import { cmd, counts, entity, select, st } from "./editor-coverage.helpers";
import type { Case } from "./editor-coverage.cases";

const poll = <T>(fn: () => Promise<T>, timeout = 10_000) => expect.poll(fn, { timeout });
const nEnts = async (p: Page) => (await counts(p)).entities;
const ls = (p: Page, k: string) => p.evaluate((k) => localStorage.getItem(k), k);
async function corners(p: Page, linked: boolean) {
  const a = (await cmd(p, { op: "add_entity", classname: "path_corner", origin: [0, 0, 32], keys: [["targetname", "p1"], ...(linked ? [["target", "p2"]] : [])] }))!.entities[0];
  const b = linked ? (await cmd(p, { op: "add_entity", classname: "path_corner", origin: [128, 0, 32], keys: [["targetname", "p2"]] }))!.entities[0] : null;
  await select(p, { entities: [a] });
  return { a, b, n: await nEnts(p) };
}
async function closeDialog(p: Page, name: string) {
  await expect(p.getByRole("dialog", { name })).toBeVisible();
  await p.keyboard.press("Escape");
  await expect(p.getByRole("dialog", { name })).toHaveCount(0);
}

export const PARITY_CASES: Case[] = [
  { id: "edit.tieDetail", menu: "Brush" as Case["menu"], label: "Make detail (func_detail)", setup: async (p, m) => (await select(p, { brushes: [m.a] }), nEnts(p)), check: async (p, m, n) => {
    await poll(() => nEnts(p)).toBe(n + 1);
    const e = await st(p, (s) => s.doc.entities.find((x: { classname: string }) => x.classname === "func_detail"));
    expect(e.brushes).toContain(m.a);
  }, undo: async (p) => poll(() => st(p, (s) => s.doc.entities.some((x: { classname: string }) => x.classname === "func_detail"))).toBe(false) },
  { id: "path.addNext", menu: "Edit", label: "Add next corner", setup: async (p) => corners(p, false), check: async (p, m, c) => {
    await poll(() => nEnts(p)).toBe(c.n + 1);
    expect((await entity(p, c.a))!.keys.target).toBe("p2");
    const next = await st(p, (s) => s.doc.entities.find((x: { keys: [string, string][] }) => x.keys.some(([k, v]) => k === "targetname" && v === "p2")));
    expect(Object.fromEntries(next.keys).origin).toBe("64 0 32");
  }, undo: async (p, m, c) => poll(() => nEnts(p)).toBe(c.n) },
  { id: "path.insert", menu: "Edit", label: "Insert corner after", setup: async (p) => corners(p, true), check: async (p, m, c) => {
    await poll(() => nEnts(p)).toBe(c.n + 1);
    const t = (await entity(p, c.a))!.keys.target;
    expect(t).not.toBe("p2");
    const mid = await st(p, (s) => s.doc.entities.find((x: { keys: [string, string][] }) => x.keys.some(([k, v]) => k === "targetname" && v === "p3")));
    expect(Object.fromEntries(mid.keys)).toMatchObject({ target: "p2", origin: "64 0 32" });
  }, undo: async (p, m, c) => poll(async () => (await entity(p, c.a))!.keys.target).toBe("p2") },
  { id: "path.reverse", menu: "Edit", label: "Reverse path", setup: async (p) => corners(p, true), check: async (p, m, c) => {
    await poll(async () => (await entity(p, c.b))!.keys.target).toBe("p1");
    expect((await entity(p, c.a))!.keys.target).toBeUndefined();
  }, undo: async (p, m, c) => poll(async () => (await entity(p, c.a))!.keys.target).toBe("p2") },
  { id: "view.skyBox", menu: "View", label: "Sky box in the 3D view on/off", setup: async (p) => ls(p, "ls.editor.skyView"), check: async (p, m, b) => poll(() => ls(p, "ls.editor.skyView")).toBe(b === "0" ? "1" : "0") },
  { id: "map.sky", menu: "Map", label: "Sky box…", check: async (p) => closeDialog(p, "Sky box") },
  { id: "map.texlights", menu: "Map", label: "Texture lights…", check: async (p) => closeDialog(p, "Texture lights") },
  { id: "map.decals", menu: "Map", label: "Decals…", check: async (p) => closeDialog(p, "Decals") },
];
