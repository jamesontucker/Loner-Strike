// What's drawn over the range besides the game itself: each layer on or off, remembered for each studio
// on this computer. The stage asks before it makes one, so a hidden layer costs nothing.

import { useSyncExternalStore } from "react";
import type { Setup } from "./sim";
import { parseBehaviors } from "./rules";
import { num } from "../weapons/projPath";
import { more } from "../weapons/weaponsApi";

export type Place = "weapon" | "class";
export const LAYERS = ["caption", "numbers", "bars", "hits", "path", "circles", "spread", "wait", "ammo", "inset", "stock", "grid", "labels", "glows"] as const;
/** the measurements: a group of their own, off until asked for */
export const MEASURES = ["readout", "reach", "cones", "flight", "areas", "bodies", "forces"] as const;
export type Layer = (typeof LAYERS)[number] | (typeof MEASURES)[number];

/** Quiet at first: what helps most people understand, without the noisier words. (A class's words say
 *  what's being done to someone: those stay.) */
const FIRST: Record<Place, Set<Layer>> = {
  weapon: new Set<Layer>(LAYERS.filter((l) => l !== "labels")),
  class: new Set<Layer>(LAYERS),
};

const key = (p: Place) => `ls.range.layers.${p}`;
const read = (p: Place): Partial<Record<Layer, boolean>> => {
  try {
    const v = JSON.parse(localStorage.getItem(key(p)) || "{}");
    return v && typeof v === "object" ? v : {};
  } catch {
    return {};
  }
};
const own: Record<Place, Partial<Record<Layer, boolean>>> = { weapon: read("weapon"), class: read("class") };
/** shown for now only (a setting being adjusted) */
let hint: Layer | null = null;
const on = new Set<() => void>();
const changed = (p?: Place) => {
  if (p)
    try {
      localStorage.setItem(key(p), JSON.stringify(own[p]));
    } catch {
      /* not kept */
    }
  version++;
  on.forEach((f) => f());
};
let version = 0;

export const isOn = (p: Place, l: Layer) => (p === "weapon" && hint === l) || (own[p][l] ?? FIRST[p].has(l));
export const layers = {
  set: (p: Place, list: readonly Layer[], v: boolean) => {
    own[p] = { ...own[p], ...Object.fromEntries(list.map((l) => [l, v])) };
    changed(p);
  },
  reset: (p: Place) => {
    own[p] = {};
    changed(p);
  },
  /** a measurement while its setting is adjusted (null: no more) */
  hint: (l: Layer | null) => {
    if (hint === l) return;
    hint = l;
    changed();
  },
};
/** Re-renders when a layer is switched (the number changes each time). */
export const useLayers = () =>
  useSyncExternalStore(
    (f) => {
      on.add(f);
      return () => void on.delete(f);
    },
    () => version,
  );

/** The layers that have something to show for this weapon, item or class. */
export function layersFor(s: Setup): { layers: Layer[]; measures: Layer[] } {
  const lists = s.cls ? [...s.cls.abilities.map((a) => a.behaviors), ...Object.values(s.cls.triggers)] : Object.entries(s.w?.more ?? {}).filter(([k]) => k.startsWith("on_")).map(([, v]) => v);
  const glows = ["freeze", "fire"].includes(s.w?.effect ?? "") || lists.some((l) => parseBehaviors(l).some((b) => ["freeze", "slow", "burn", "poison", "mark", "scream"].includes(b.kind) || (b.kind === "speed" && b.b < 0.99)));
  const o = over(s);
  return glows ? { ...o, layers: [...o.layers, "glows"] } : o;
}
function over(s: Setup): { layers: Layer[]; measures: Layer[] } {
  const w = s.w;
  if (s.cls) {
    const all = [...s.cls.abilities.map((a) => a.behaviors), ...Object.values(s.cls.triggers)].flatMap((b) => parseBehaviors(b));
    const has = (...k: string[]) => all.some((b) => k.includes(b.kind));
    const area = has("aura", "scream", "explode", "damage");
    const force = has("dash", "jetpack", "boost", "knockback", "pull", "grapple", "double_jump", "teleport", "gravity") || s.cls.jump !== 1 || s.cls.gravity !== 1;
    return { layers: ["labels", "numbers", "bars", "hits", ...(force ? (["path"] as Layer[]) : []), ...(area ? (["circles"] as Layer[]) : []), ...(s.alone ? [] : (["stock"] as Layer[])), "grid"], measures: ["readout", "reach", ...(area ? (["areas"] as Layer[]) : []), "bodies", ...(force ? (["forces"] as Layer[]) : [])] };
  }
  if (!w) return { layers: [], measures: [] };
  const acts = Object.entries(w.more ?? {}).filter(([k]) => k.startsWith("on_")).flatMap(([, v]) => parseBehaviors(v));
  const has = (...k: string[]) => acts.some((b) => k.includes(b.kind));
  const area = w.effect === "explode" || has("explode", "damage", "aura", "scream") || num(w, "chain", 0) > 0 || num(w, "proj_mine", 0) > 0 || has("mine");
  const force = has("dash", "jetpack", "boost", "knockback", "pull", "grapple", "double_jump");
  if (more(w, "kind") === "item") return { layers: ["caption", "numbers", "bars", ...(area ? (["circles"] as Layer[]) : []), "grid"], measures: ["reach", ...(area ? (["areas"] as Layer[]) : [])] };
  const proj = w.projectile !== "none", spread = w.spread !== "laser" && w.spread_deg > 0, cone = num(w, "cone_area", 0) > 0;
  return {
    layers: ["caption", "numbers", "bars", "hits", ...(proj ? (["path"] as Layer[]) : []), ...(area ? (["circles"] as Layer[]) : []), ...(spread ? (["spread"] as Layer[]) : []), "wait", "ammo", ...(s.dist >= 400 ? (["inset"] as Layer[]) : []), "grid", ...(proj ? (["labels"] as Layer[]) : [])],
    measures: ["readout", "reach", ...(spread || cone || w.recoil > 0 ? (["cones"] as Layer[]) : []), ...(proj ? (["flight"] as Layer[]) : []), ...(area ? (["areas"] as Layer[]) : []), "bodies", ...(force ? (["forces"] as Layer[]) : [])],
  };
}
