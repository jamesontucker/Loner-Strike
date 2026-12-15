// 2.0 (editor parity): brush entities drawn with their render mode in the editor's views, the way
// J.A.C.K. previews transparency: Texture (glass), Additive and Glow, Color, and Solid (cut-out
// { fences), with the See-through amount and Tint color. The shared brush buffers keep one pool
// per texture and render mode (brushBuffers.ts); this names them.

import { NORMAL_RENDER, renderOf, type RenderMode } from "../viewer/gameLook";
import type { DocEntity } from "./editorApi";

const SEP = "\u0001";

/** A brush entity's render mode as a short key ("" for Normal, the common case). */
export function entityRenderKey(e: DocEntity | undefined): string {
  if (!e || !e.keys.some(([k]) => k === "rendermode")) return "";
  const r = renderOf(Object.fromEntries(e.keys));
  return r.mode === 0 ? "" : `${r.mode},${r.amt},${r.colour.join(",")}`;
}

/** The pool for a texture drawn with a render mode. */
export const poolKey = (texture: string, render: string) => (render ? `${texture}${SEP}${render}` : texture);

/** A pool's texture and render mode. */
export function splitPoolKey(key: string): { texture: string; render: RenderMode } {
  const i = key.indexOf(SEP);
  if (i < 0) return { texture: key, render: NORMAL_RENDER };
  const [mode, amt, r, g, b] = key.slice(i + 1).split(",").map(Number);
  return { texture: key.slice(0, i), render: { mode, amt, colour: [r, g, b] } };
}

/** Render keys of every brush entity that has a render mode, by entity id. */
export function renderKeys(ents: DocEntity[] | undefined): Map<number, string> {
  const m = new Map<number, string>();
  for (const e of ents ?? []) {
    if (!e.brushes.length) continue;
    const k = entityRenderKey(e);
    if (k) m.set(e.id, k);
  }
  return m;
}
