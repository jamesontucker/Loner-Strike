// The terrain tool's page state: Create / Sculpt / Paint, the brush settings, the terrain being
// worked on (its heights, walkable slopes and budget, read from the app) and the create area.
// The terrain itself lives in the map (Rust: editor/terrain.rs); this only asks and draws.

import { create } from "zustand";
import { serverText } from "../../../i18n";
import type { Vec3 } from "../viewer/coords";
import { useEditor } from "./store";
import { onAnotherMap, openDocId } from "./anotherMap";

const E = "/api/tools/editor";

export type TerrainMode = "create" | "sculpt" | "paint";
export type SculptTool = "raise" | "lower" | "flatten" | "smooth" | "noise" | "walkable";
export type PaintMode = "brush" | "erase" | "slope";
export type SlopeRule = { texture: string; up_to: number };

export type BudgetRow = { id: string; name: string; name_key?: string; terrain: number; rest: number; total: number; max: number; pct: number; status: "green" | "yellow" | "red"; exact: boolean };
export type Budget = { rows: BudgetRow[]; worstPct: number; status: "green" | "yellow" | "red"; basis: string; suggest?: { cell: number; cellPct: number; areaShare: number; area: [number, number]; text: string; text_key?: string; text_args?: Record<string, unknown> } };

export type TerrainInfo = {
  group: number;
  name: string;
  cell: number;
  cols: number;
  rows: number;
  origin: [number, number];
  size: [number, number];
  bottom: number;
  low: number;
  high: number;
  detail: boolean;
  rules: SlopeRule[];
  side: string;
  autoPaint: boolean;
  cliffs: boolean;
  scale: number;
  pieces: number;
  holes: number;
  sloped: number;
  changed: number[];
  steep: { count: number; share: number; brushes: number[]; limitDeg: number; limitNormalZ: number };
  budget: Budget;
  heights?: number[];
  holeTris?: number[];
  note?: string;
};

export type Estimate = { origin: [number, number]; cols: number; rows: number; size: [number, number]; brushes: number; budget: Budget; error?: string };

type Area = { x0: number; y0: number; x1: number; y1: number };

type TerrainState = {
  mode: TerrainMode;
  brush: SculptTool;
  radius: number;
  strength: number;
  falloff: number;
  /** flatten to this height; null: the ground under the first dab */
  flatHeight: number | null;
  paintMode: PaintMode;
  cell: number;
  height: number;
  depth: number;
  detail: boolean;
  area: Area | null;
  showSteep: boolean;
  /** the terrain being worked on */
  group: number | null;
  info: TerrainInfo | null;
  /** what the area will make (only a well-formed answer: never one with an error) */
  estimate: Estimate | null;
  /** why the area can't be made (past the world's edge...), while it can't */
  estimateError: string | null;
  /** where the brush is (GoldSrc), for its ring */
  cursor: Vec3 | null;
  /** a stroke under way (the ring shows it) */
  stroking: boolean;
  /** the last stroke's report, for the status line */
  last: string | null;
  set: (p: Partial<TerrainState>) => void;
  refresh: (group?: number | null) => Promise<void>;
  refreshEstimate: () => void;
};

function saved(key: string, fallback: number) {
  try {
    const n = Number(localStorage.getItem(key));
    return Number.isFinite(n) && n > 0 ? n : fallback;
  } catch {
    return fallback;
  }
}
function keep(key: string, v: number) {
  try {
    localStorage.setItem(key, String(v));
  } catch {
    /* private window */
  }
}

async function getJson<T>(url: string): Promise<T> {
  const r = await fetch(url, { credentials: "same-origin", headers: { "X-Panel": "1" } });
  return (await r.json()) as T;
}

export const getTerrain = (group: number, heights = true) => getJson<TerrainInfo & { error?: string }>(`${E}/terrain?group=${group}&heights=${heights ? 1 : 0}`);
export const getTerrains = () => getJson<{ terrains: TerrainInfo[]; walkLimitDeg: number; defaults: { rules: SlopeRule[]; side: string; depth: number }; error?: string }>(`${E}/terrain`);
export const getEstimate = (a: Area, cell: number, detail: boolean) =>
  getJson<Estimate>(`${E}/terrain/estimate?x0=${a.x0}&y0=${a.y0}&x1=${a.x1}&y1=${a.y1}&cell=${cell}&detail=${detail ? 1 : 0}`);

/** The terrain a selection or a brush belongs to (its group, when that group is a terrain). */
export function terrainOfBrush(id: number): number | null {
  const s = useEditor.getState();
  const b = s.doc?.brushes.find((x) => x.id === id);
  if (!b || b.group == null) return null;
  const g = s.doc?.groups.find((x) => x.id === b.group) as { terrain?: boolean } | undefined;
  return g?.terrain ? b.group : null;
}

/** The terrain picked now: the selection's, else the only one in the map. */
export function pickedTerrain(): number | null {
  const s = useEditor.getState();
  for (const id of s.sel.brushes) {
    const g = terrainOfBrush(id);
    if (g != null) return g;
  }
  const all = (s.doc?.groups ?? []).filter((g) => (g as { terrain?: boolean }).terrain);
  return all.length === 1 ? all[0].id : null;
}

let estTimer: ReturnType<typeof setTimeout> | null = null;
let estSeq = 0;

/** An estimate the views can draw from (the app's answer to a sane area). */
function wellFormed(e: Estimate) {
  return Array.isArray(e.origin) && e.origin.length === 2 && Number.isFinite(e.cols) && Number.isFinite(e.rows) && Array.isArray(e.size) && !!e.budget && Array.isArray(e.budget.rows);
}
let busy = false;
let again = false;
let pending: number | null | undefined;

export const useTerrain = create<TerrainState>((set, get) => ({
  mode: "sculpt",
  brush: "raise",
  radius: saved("ls.terrain.radius", 192),
  strength: saved("ls.terrain.strength", 0.5),
  falloff: saved("ls.terrain.falloff", 0.5),
  flatHeight: null,
  paintMode: "brush",
  cell: saved("ls.terrain.cell", 64),
  height: 0,
  depth: 128,
  detail: true,
  area: null,
  showSteep: true,
  group: null,
  info: null,
  estimate: null,
  estimateError: null,
  cursor: null,
  stroking: false,
  last: null,
  set: (p) => {
    if (p.radius != null) keep("ls.terrain.radius", p.radius);
    if (p.strength != null) keep("ls.terrain.strength", p.strength);
    if (p.falloff != null) keep("ls.terrain.falloff", p.falloff);
    if (p.cell != null) keep("ls.terrain.cell", p.cell);
    set(p);
    if (p.area !== undefined || p.cell != null || p.detail != null) get().refreshEstimate();
  },
  refresh: async (group) => {
    // one read at a time; asks while one runs are kept (the newest group asked for) and run after it
    if (busy) {
      again = true;
      if (group !== undefined) pending = group;
      return;
    }
    busy = true;
    try {
      const g = group === undefined ? get().group ?? pickedTerrain() : group;
      if (g == null) {
        set({ group: null, info: null });
        return;
      }
      const doc = openDocId();
      const t = await getTerrain(g, true);
      // (another map opened meanwhile: this answer is the last one's)
      if (openDocId() !== doc) return;
      if (t.error) set({ group: null, info: null });
      else set({ group: g, info: t });
    } catch {
      /* the app is busy or gone; the next edit asks again */
    } finally {
      busy = false;
      if (again) {
        again = false;
        const p = pending;
        pending = undefined;
        void get().refresh(p);
      }
    }
  },
  refreshEstimate: () => {
    if (estTimer) clearTimeout(estTimer);
    const seq = ++estSeq;
    estTimer = setTimeout(async () => {
      const { area, cell, detail } = get();
      if (!area) return set({ estimate: null, estimateError: null });
      try {
        const e = await getEstimate(area, cell, detail);
        // (the newest ask wins: an older answer is for an area that's no longer drawn)
        if (seq !== estSeq) return;
        if (e && !e.error && wellFormed(e)) set({ estimate: e, estimateError: null });
        else set({ estimate: null, estimateError: e?.error ? serverText(e) : null });
      } catch {
        if (seq === estSeq) set({ estimate: null, estimateError: null });
      }
    }, 150);
  },
}));

// Another map opened: the terrain at hand, the create area and the brush's place were the last
// map's (its group ids mean other things here, or nothing).
onAnotherMap(() => {
  if (estTimer) clearTimeout(estTimer);
  estSeq++;
  useTerrain.setState({ group: null, info: null, area: null, estimate: null, estimateError: null, cursor: null, last: null });
});

/** The ground height at (x, y) from the terrain's heights (null off the grid), as the
 *  triangles have it (cells split along alternating diagonals, as the brushes are). */
export function groundAt(t: TerrainInfo, x: number, y: number): number | null {
  const h = t.heights;
  if (!h) return null;
  const fx = (x - t.origin[0]) / t.cell;
  const fy = (y - t.origin[1]) / t.cell;
  if (fx < 0 || fy < 0 || fx > t.cols || fy > t.rows) return null;
  const c = Math.min(t.cols - 1, Math.floor(fx));
  const r = Math.min(t.rows - 1, Math.floor(fy));
  const u = fx - c;
  const v = fy - r;
  const w = t.cols + 1;
  const a = h[r * w + c];
  const b = h[r * w + c + 1];
  const cc = h[(r + 1) * w + c + 1];
  const d = h[(r + 1) * w + c];
  if ((c + r) % 2 === 0) {
    // diagonal a-cc: lower-right triangle (a, b, cc) when u >= v
    return u >= v ? a + (b - a) * u + (cc - b) * v : a + (cc - d) * u + (d - a) * v;
  }
  // diagonal b-d: (a, b, d) when u + v <= 1
  return u + v <= 1 ? a + (b - a) * u + (d - a) * v : cc + (d - cc) * (1 - u) + (b - cc) * (1 - v);
}

/** Where a mouse ray meets the terrain's ground (marching, then halving the last step). */
export function rayGround(t: TerrainInfo, o: Vec3, d: Vec3): Vec3 | null {
  if (!t.heights) return null;
  const x0 = t.origin[0];
  const y0 = t.origin[1];
  const x1 = x0 + t.size[0];
  const y1 = y0 + t.size[1];
  // the ray's stretch over the grid's box
  let tmin = 0;
  let tmax = 1e7;
  for (const [lo, hi, oi, di] of [
    [x0, x1, o[0], d[0]],
    [y0, y1, o[1], d[1]],
    [t.bottom, Math.max(t.high, t.low) + 1, o[2], d[2]],
  ]) {
    if (Math.abs(di) < 1e-9) {
      if (oi < lo || oi > hi) return null;
      continue;
    }
    let a = (lo - oi) / di;
    let b = (hi - oi) / di;
    if (a > b) [a, b] = [b, a];
    tmin = Math.max(tmin, a);
    tmax = Math.min(tmax, b);
  }
  if (tmin > tmax) return null;
  const at = (s: number): Vec3 => [o[0] + d[0] * s, o[1] + d[1] * s, o[2] + d[2] * s];
  const above = (s: number) => {
    const p = at(s);
    const g = groundAt(t, p[0], p[1]);
    return g == null ? true : p[2] > g;
  };
  const len = Math.hypot(d[0], d[1], d[2]) || 1;
  const step = Math.max(1, t.cell / 4) / len;
  let prev = tmin;
  if (!above(prev)) return at(prev);
  for (let s = tmin + step; s <= tmax + step; s += step) {
    const cur = Math.min(s, tmax);
    if (!above(cur)) {
      let lo = prev;
      let hi = cur;
      for (let i = 0; i < 20; i++) {
        const m = (lo + hi) / 2;
        if (above(m)) lo = m;
        else hi = m;
      }
      return at(hi);
    }
    prev = cur;
    if (cur >= tmax) break;
  }
  return null;
}
