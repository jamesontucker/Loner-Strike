// 2.0 (J.A.C.K.'s texture animation): animated textures play in the editor as in the game.
// GoldSrc's rules: a texture named +0name ... +9name is one frame of an animation that plays at
// ten frames a second, from +0 up to the first missing frame, whichever frame a face names; the
// +aname ... +jname set is what a brush entity shows once it's toggled (a func_button pressed, a
// func_wall or func_door triggered). View > Animate textures plays them; View > Show toggled
// textures (+A) shows the other set (a face named +a shows the +0 set, and back).

import { useEffect, useState } from "react";
import * as api from "./editorApi";
import { useExtras } from "./extrasStore";
import { useEditor } from "./store";
import type { MapMaterials } from "../viewer/materials";

export type AnimSets = Map<string, { frames: string[]; toggled: string[] }>;

/** An animated texture name's frame (0-9, or 10-19 for +a-+j) and base name (lower case). */
export function animFrame(name: string): { n: number; base: string } | null {
  const m = /^\+([0-9a-j])(.+)$/i.exec(name);
  if (!m) return null;
  const c = m[1].toLowerCase();
  const n = c >= "0" && c <= "9" ? c.charCodeAt(0) - 48 : 10 + c.charCodeAt(0) - 97;
  return { n, base: m[2].toLowerCase() };
}

/** Each base name's frames in order, as the engine plays them (up to the first gap). */
export function animSets(names: string[]): AnimSets {
  const have = new Map<string, Map<number, string>>();
  for (const t of names) {
    const f = animFrame(t);
    if (!f) continue;
    if (!have.has(f.base)) have.set(f.base, new Map());
    have.get(f.base)!.set(f.n, t);
  }
  const out: AnimSets = new Map();
  for (const [base, m] of have) {
    const run = (from: number) => {
      const r: string[] = [];
      for (let k = from; k < from + 10 && m.has(k); k++) r.push(m.get(k)!);
      return r;
    };
    out.set(base, { frames: run(0), toggled: run(10) });
  }
  return out;
}

/** The frame a face naming `name` shows at `time` (seconds). */
export function frameAt(sets: AnimSets, name: string, time: number, animate: boolean, toggled: boolean): string {
  const f = animFrame(name);
  if (!f) return name;
  const s = sets.get(f.base);
  if (!s) return name;
  const own = f.n >= 10 ? s.toggled : s.frames;
  const other = f.n >= 10 ? s.frames : s.toggled;
  // toggled: the other set, when there is one (else the engine keeps the face's own)
  const list = toggled && other.length ? other : own;
  if (!list.length) return name;
  if (!animate) return list === own ? name : list[0];
  return list[Math.floor(time * 10) % list.length];
}

/** Plays the open map's animated textures in the editor's views (while View > Animate textures
 *  is on), and shows the toggled set when asked. */
export function useTextureAnimation(mats: MapMaterials) {
  const docId = useEditor((s) => s.doc?.docId ?? null);
  const wads = useEditor((s) => s.doc?.world.wads.join(";") ?? "");
  const animate = useExtras((s) => s.view.animate);
  const toggled = useExtras((s) => s.view.toggled);
  const [sets, setSets] = useState<AnimSets>(new Map());
  // the frames the map's WADs have
  useEffect(() => {
    if (docId == null) return;
    let dead = false;
    void api.getTextures().then((r) => {
      if (dead || r.error) return;
      setSets(animSets(r.wads.flatMap((w) => w.textures.map((t) => t.name))));
    });
    return () => {
      dead = true;
    };
  }, [docId, wads]);
  useEffect(() => {
    const anyAnimated = [...sets.values()].some((s) => s.frames.length > 1 || s.toggled.length > 1 || (toggled && s.frames.length && s.toggled.length));
    if (!anyAnimated) {
      if (import.meta.env.DEV) (window as unknown as { __lsAnimFrame?: (n: string) => string }).__lsAnimFrame = (n) => n;
      mats.setFrames(null);
      return;
    }
    const t0 = performance.now();
    const frameOf = (name: string) => frameAt(sets, name, (performance.now() - t0) / 1000, animate, toggled);
    // (the browser tests ask which frame a texture shows now)
    if (import.meta.env.DEV) (window as unknown as { __lsAnimFrame?: (n: string) => string }).__lsAnimFrame = frameOf;
    const tick = () => mats.setFrames(frameOf);
    tick();
    if (!animate) return () => mats.setFrames(null);
    const id = window.setInterval(tick, 100);
    return () => {
      window.clearInterval(id);
      mats.setFrames(null);
    };
  }, [mats, sets, animate, toggled]);
}
