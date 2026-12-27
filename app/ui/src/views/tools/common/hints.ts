// Map hints: marks on a map for the bot brain, "like waypoints" but only hints on top of the
// nav (app/src-tauri/src/tools/hints.rs, the brain's cs_bot_ls_hints.cpp). One file per map,
// maps/<map>.lsh next to the nav. The Nav fixer and the Map editor both edit it through this
// store, so the same file shows the same hints in both. Hints are kept here until Save.

import { create } from "zustand";
import type { Vec3 } from "../viewer/coords";
import { post, tryGet } from "./api";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

export type HintKind = "camp" | "sniper" | "hold" | "use" | "jump" | "duck" | "avoid" | "route" | "base";
export type Hint = { kind: HintKind; pts: Vec3[]; r?: number; yaw?: number; team?: "t" | "ct"; w?: number; l?: number; ent?: string; note?: string };

export type KindInfo = {
  kind: HintKind;
  label: string;
  color: string;
  /** what it does for bots (the help note and tooltips) */
  help: string;
  /** the brain's size when none is set (units) */
  r: number;
  /** it has a size to set */
  sized: boolean;
  /** it has a direction */
  faces: boolean;
};

export const KINDS = (): KindInfo[] => ([
  { kind: "camp", label: tx("campSpot"), color: "#6fc2b0", help: tx("spotHoldCoverBots"), r: 32, sized: false, faces: true },
  { kind: "sniper", label: tx("sniperSpot"), color: "#e2574c", help: tx("botsScopedRifleLike"), r: 32, sized: false, faces: true },
  { kind: "hold", label: tx("holdPoint"), color: "#7fd1ff", help: tx("defendingBotsStandModes"), r: 160, sized: true, faces: true },
  { kind: "use", label: tx("button"), color: "#e8a23c", help: tx("buttonBotsPressPass"), r: 120, sized: true, faces: false },
  { kind: "jump", label: tx("jump"), color: "#d9c75a", help: tx("botsJumpMovingWay"), r: 32, sized: true, faces: true },
  { kind: "duck", label: tx("duck"), color: "#c99bff", help: tx("botsCrouchThroughNav"), r: 40, sized: true, faces: false },
  { kind: "avoid", label: tx("avoidZone"), color: "#ff5fd2", help: tx("botsTakeAnotherWay"), r: 160, sized: true, faces: false },
  { kind: "route", label: tx("preferredRoute"), color: "#fff6b0", help: tx("wayBotsLikePaths"), r: 96, sized: true, faces: false },
  { kind: "base", label: tx("baseSpot"), color: "#7ed957", help: tx("baseSpotHelp"), r: 32, sized: false, faces: true },
]);
export const kindInfo = (k: HintKind) => KINDS().find((x) => x.kind === k) ?? KINDS()[0];

/** A Base spot's plot: its side when only one is set (the bots' own default, gm_botbuild.sma). */
export const PLOT_SIZE = 192;
/** A Base spot's plot as the bots build it, its half sizes along x and y and the way its door
 *  faces (quarter turns; null: the bots choose); null when the spot has no size. */
export function plotOf(h: Hint): { hx: number; hy: number; turn: number | null } | null {
  if (h.kind !== "base" || (h.w == null && h.l == null)) return null;
  const clamp = (v: number | undefined) => Math.min(512, Math.max(128, v ?? PLOT_SIZE));
  const w = clamp(h.w) / 2, l = clamp(h.l) / 2;
  const turn = h.yaw == null ? null : ((Math.round(h.yaw / 90) % 4) + 4) % 4;
  return turn != null && turn % 2 ? { hx: w, hy: l, turn } : { hx: l, hy: w, turn };
}

/** What a waypoint import found (shown before anything is kept). */
export type Imported = {
  format: string; version: number; nodes: number; author: string; map: string; hints: Hint[]; counts: [string, number][]; skipped: string[];
  /** the links marked jump, test-flown by the app as jump links: the ones that land (each with the two points
   *  it was tried from), and why the rest didn't, by reason */
  jumps?: { tried: number; links: { kind: number; from: number; to: number; wins: number; pick: [Vec3, Vec3] }[]; why: Record<string, number>; noNav?: boolean };
};

type Loaded = { file: string; exists: boolean; hints: Hint[]; skipped: string[]; saved?: boolean; message?: string };

const base = (map: string) => `/api/tools/hints/${encodeURIComponent(map)}`;

export async function loadHints(map: string): Promise<Loaded> {
  const r = await tryGet<Loaded>(base(map));
  if (r.error) throw new Error(r.error);
  return r;
}

export async function saveHints(map: string, hints: Hint[]): Promise<Loaded> {
  const r = await post<Loaded>(`${base(map)}/save`, { hints });
  if (r.error) throw new Error(r.error);
  return r;
}

export async function importWaypoints(map: string, file: File): Promise<Imported> {
  // (as the app reads them: hints.rs MAX_WAYPOINT_FILE; the largest real ones are under 2 MB)
  if (file.size > 2 << 20) throw new Error(tx("fileTooBigWaypoint"));
  const buf = new Uint8Array(await file.arrayBuffer());
  let bin = "";
  for (let i = 0; i < buf.length; i += 0x8000) bin += String.fromCharCode(...buf.subarray(i, i + 0x8000));
  const r = await post<Imported>(`${base(map)}/import`, { name: file.name, data: btoa(bin) });
  if (r.error) throw new Error(r.error);
  return r;
}

/** What a click in the Hints layer does next: place or pick, move the picked one there, or
 *  turn it to face there. */
export type Armed = null | "move" | "face";

type HintsState = {
  map: string | null;
  file: string | null;
  hints: Hint[];
  /** the hints as last loaded or saved (dirty: they differ) */
  savedJson: string;
  sel: number | null;
  kind: HintKind;
  armed: Armed;
  /** a route being clicked out */
  route: Vec3[];
  past: Hint[][];
  future: Hint[][];
  busy: string | null;
  error: string | null;
  /** the map's hints couldn't be read: none can be placed or saved (they'd take the place of the
   *  ones in the file) until a load works */
  failed: boolean;
  load: (map: string, force?: boolean) => Promise<void>;
  set: (p: Partial<HintsState>) => void;
  /** a change you can undo */
  change: (next: Hint[], sel?: number | null) => void;
  /** a click on the map at a point (GoldSrc units) */
  click: (p: Vec3, pickRange?: number) => void;
  update: (i: number, patch: Partial<Hint>) => void;
  remove: (i: number) => void;
  finishRoute: () => void;
  undo: () => void;
  redo: () => void;
  save: () => Promise<string>;
  /** imported hints into the layer (not saved yet) */
  take: (got: Hint[], replace: boolean) => void;
};

export const isDirty = (s: Pick<HintsState, "hints" | "savedJson">) => JSON.stringify(s.hints) !== s.savedJson;

/** Whether the map's hints are here to edit: read, and nothing on its way. */
export const canEdit = (s: Pick<HintsState, "busy" | "failed">) => !s.busy && !s.failed;

const round = (p: Vec3): Vec3 => [Math.round(p[0]), Math.round(p[1]), Math.round(p[2])];
const yawTo = (from: Vec3, to: Vec3) => ((Math.round((Math.atan2(to[1] - from[1], to[0] - from[0]) * 180) / Math.PI) % 360) + 360) % 360;

/** The hint nearest a point (a route: any of its points), within `range` units across. */
export function hintAt(hints: Hint[], p: Vec3, range = 40): number | null {
  let best: number | null = null;
  let bestD = range;
  hints.forEach((h, i) => {
    for (const q of h.pts) {
      const d = Math.hypot(q[0] - p[0], q[1] - p[1]);
      if (d < bestD && Math.abs(q[2] - p[2]) < 96) {
        bestD = d;
        best = i;
      }
    }
  });
  return best;
}

export const useHints = create<HintsState>((set, get) => ({
  map: null,
  file: null,
  hints: [],
  savedJson: "[]",
  sel: null,
  kind: "camp",
  armed: null,
  route: [],
  past: [],
  future: [],
  busy: null,
  error: null,
  failed: false,
  load: async (map, force) => {
    if (!force && get().map === map && !get().failed) return;
    set({ map, file: null, hints: [], savedJson: "[]", sel: null, armed: null, route: [], past: [], future: [], busy: tx("readingHints"), error: null, failed: false });
    try {
      const r = await loadHints(map);
      if (get().map !== map) return;
      set({ file: r.file, hints: r.hints, savedJson: JSON.stringify(r.hints), busy: null });
    } catch (e) {
      if (get().map === map) set({ busy: null, failed: true, error: e instanceof Error ? e.message : String(e) });
    }
  },
  set: (p) => set(p),
  change: (next, sel) => {
    const s = get();
    if (s.failed) return;
    set({ hints: next, past: [...s.past.slice(-99), s.hints], future: [], sel: sel === undefined ? s.sel : sel });
  },
  click: (p, pickRange = 40) => {
    const s = get();
    if (!canEdit(s)) return;
    const at = round(p);
    if (s.armed && s.sel != null && s.hints[s.sel]) {
      const h = s.hints[s.sel];
      if (s.armed === "move") {
        const dx = at[0] - h.pts[0][0], dy = at[1] - h.pts[0][1], dz = at[2] - h.pts[0][2];
        s.change(s.hints.map((x, i) => (i === s.sel ? { ...x, pts: x.pts.map((q) => [q[0] + dx, q[1] + dy, q[2] + dz] as Vec3) } : x)));
      } else s.change(s.hints.map((x, i) => (i === s.sel ? { ...x, yaw: yawTo(x.pts[0], at) } : x)));
      set({ armed: null });
      return;
    }
    if (s.kind === "route" && s.route.length) {
      set({ route: [...s.route, at] });
      return;
    }
    const near = hintAt(s.hints, at, pickRange);
    if (near !== null) {
      set({ sel: near, armed: null });
      return;
    }
    if (s.kind === "route") {
      set({ route: [at], sel: null });
      return;
    }
    s.change([...s.hints, { kind: s.kind, pts: [at] }], s.hints.length);
  },
  update: (i, patch) => {
    const s = get();
    if (!s.hints[i]) return;
    s.change(s.hints.map((h, k) => (k === i ? { ...h, ...patch } : h)));
  },
  remove: (i) => {
    const s = get();
    if (!s.hints[i]) return;
    s.change(s.hints.filter((_, k) => k !== i), null);
  },
  finishRoute: () => {
    const s = get();
    if (s.route.length >= 2) s.change([...s.hints, { kind: "route", pts: s.route }], s.hints.length);
    set({ route: [] });
  },
  undo: () => {
    const s = get();
    if (!s.past.length) return;
    set({ hints: s.past[s.past.length - 1], past: s.past.slice(0, -1), future: [s.hints, ...s.future], sel: null, armed: null });
  },
  redo: () => {
    const s = get();
    if (!s.future.length) return;
    set({ hints: s.future[0], future: s.future.slice(1), past: [...s.past, s.hints], sel: null, armed: null });
  },
  save: async () => {
    const s = get();
    if (s.failed) throw new Error(s.error ?? "");
    if (!s.map || s.busy) return "";
    const map = s.map;
    const hints = s.hints;
    set({ busy: tx("saving") });
    try {
      const r = await saveHints(map, hints);
      if (get().map === map) set({ file: r.file, savedJson: JSON.stringify(hints), busy: null });
      return serverText(r, "message") || tx("savedAlt");
    } catch (e) {
      set({ busy: null });
      throw e;
    }
  },
  take: (got, replace) => {
    const s = get();
    s.change(replace ? got : [...s.hints, ...got], null);
  },
}));
