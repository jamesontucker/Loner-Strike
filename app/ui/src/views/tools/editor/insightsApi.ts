// The map editor's insights (tools/editor/insights.rs and bottest.rs): Timings, worked out from the
// open map's floors as you build, and Try it with bots, whose heat map the views draw
// (InsightsOverlay.tsx). One store for both panels and the overlay: which layers show, the last
// timings, the bots' run and result, and the spot the views point at.

import { create } from "zustand";
import { getJsonAt, postJsonAt } from "../../../api";
import type { Vec3 } from "../viewer/coords";
import { tr } from "../../../i18n";

export type SideTimes = { knife: number; rifle: number | null; slowest: number; length: number; spawn: Vec3; spawnsReaching: number; spawns: number };
export type TimingRow = {
  id: string;
  label: string;
  kind: "site" | "hostages" | "rescue" | "vip" | "escape" | "mid" | "end" | "builders" | "selection";
  at: Vec3;
  t?: SideTimes | null;
  ct?: SideTimes | null;
  start?: SideTimes | null;
  diff?: number;
  meet?: { at: Vec3; t: number; ct: number };
  routes: Partial<Record<"t" | "ct" | "start", Vec3[]>>;
  note: string | null;
};
export type Side = { id: "t" | "ct" | "start"; label: string; spawns: number; offFloor: number; rifle: { name: string; speed: number } | null };
export type Timings = {
  ok: boolean;
  why: string | null;
  scheme: "teams" | "escape" | "deathrun" | "builder" | "climb" | "surf";
  speeds: { knife: number; ak47: number; m4a1: number };
  sides: Side[];
  rows: TimingRow[];
  notes?: string[];
  grid?: number;
  places?: number;
  ms?: number;
  took?: number;
  revision?: number;
  docId?: number;
  map?: string;
  error?: string;
};

/** [x, y, z, T, CT]: a cell's middle, the height they were at, and the amount by side. */
export type Cell = [number, number, number, number, number];
export type Hotspot = { kind: "fight" | "stuck" | "fall"; at: Vec3; text: string; count: number };
export type BotResult = {
  map: string;
  when: number;
  minutes: number;
  botsAsked: number;
  rounds: number;
  tWins: number;
  ctWins: number;
  otherRounds: number;
  roundSeconds: number;
  tKills: number;
  ctKills: number;
  deaths: { at: Vec3; team: number; cause: "enemy" | "fall" | "world" }[];
  fights: { from: Vec3; to: Vec3; team: number }[];
  traffic: { cell: number; cells: Cell[] };
  fightCells: { cell: number; cells: Cell[] };
  stuck: { at: Vec3; seconds: number; team: number }[];
  hotspots: Hotspot[];
  verdict: string;
  findings: { level: string; text: string }[];
  seconds: number;
  bots: number;
  modeName: string;
  mode: string;
  reportId: string;
  endedEarly: string | null;
};
export type BotStep = { id: "compile" | "teach" | "play" | "read"; label: string; state: "waiting" | "running" | "done" | "skipped" | "failed" | "stopped"; note: string; seconds: number | null };
export type BotRun = { map: string; key: string; minutes: number; bots: number; mode: string; state: "running" | "done" | "failed" | "stopped"; detail: string; fraction: number; steps: BotStep[]; error: string | null; started: number; elapsed: number; mine: boolean };
export type BotStatus = {
  map: string;
  key: string;
  result: BotResult | null;
  stale: boolean | null;
  run: BotRun | null;
  limits: { minutes: [number, number]; bots: [number, number] };
  minutes: number;
  bots: number;
  busy: string | null;
  compiler: boolean;
  error?: string;
};

const E = "/api/tools/editor/insights";
const notReached = () => tr("insights:notReached");
const get = <T,>(path: string) => getJsonAt<T>(path, null).catch(() => ({ error: notReached() }) as T);
const post = <T,>(path: string, body: unknown = {}) => postJsonAt<T>(path, body, null).catch(() => ({ error: notReached() }) as T);

export const getTimings = (at?: Vec3 | null) => get<Timings>(`${E}/timings${at ? `?at=${at.map((v) => Math.round(v)).join(",")}` : ""}`);
export const getBots = () => get<BotStatus>(`${E}/bots`);
export const startBots = (b: { minutes?: number; bots?: number; mode?: string }) => post<{ ok?: boolean; error?: string; map?: string }>(`${E}/bots/start`, b);
export const cancelBots = () => post<{ ok?: boolean; error?: string }>(`${E}/bots/cancel`);

export type HeatLayer = "traffic" | "deaths" | "fights" | "stuck";
const LAYERS_KEY = "ls.editor.insightLayers";
const ROUTES_KEY = "ls.editor.timingRoutes";

function saved<T>(key: string, fallback: T): T {
  try {
    const v = localStorage.getItem(key);
    return v ? { ...fallback, ...JSON.parse(v) } : fallback;
  } catch {
    return fallback;
  }
}
function keep(key: string, v: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(v));
  } catch {
    /* this computer only */
  }
}

type State = {
  /** the heat map's layers, and the whole heat map on or off */
  layers: Record<HeatLayer, boolean>;
  heat: boolean;
  /** timing routes drawn in the views; `row`: only that row's (null: all) */
  routes: { on: boolean; row: string | null };
  timings: Timings | null;
  bots: BotStatus | null;
  /** a spot the views point at (a hot spot or a row looked at) */
  focus: Vec3 | null;
  setLayer: (l: HeatLayer, on: boolean) => void;
  setHeat: (on: boolean) => void;
  setRoutes: (r: Partial<State["routes"]>) => void;
  set: (p: Partial<Pick<State, "timings" | "bots" | "focus">>) => void;
};

export const useInsights = create<State>((set, get) => ({
  layers: saved(LAYERS_KEY, { traffic: true, deaths: true, fights: false, stuck: true }),
  heat: true,
  routes: saved(ROUTES_KEY, { on: true, row: null as string | null }),
  timings: null,
  bots: null,
  focus: null,
  setLayer: (l, on) => {
    const layers = { ...get().layers, [l]: on };
    keep(LAYERS_KEY, layers);
    set({ layers });
  },
  setHeat: (heat) => set({ heat }),
  setRoutes: (r) => {
    const routes = { ...get().routes, ...r };
    keep(ROUTES_KEY, { on: routes.on });
    set({ routes });
  },
  set: (p) => set(p),
}));

/** Team colors: Terrorists orange, CTs blue (as the map simulator and Replay draw them). */
export const T_COLOR = "#ff9a3c";
export const CT_COLOR = "#4aa3ff";
export const teamColor = (team: number) => (team === 1 ? T_COLOR : team === 2 ? CT_COLOR : "#c8c8c8");

/** Seconds as "12.3 s". */
export const secs = (v: number | null | undefined) => (v == null ? "–" : tr("insights:seconds", { n: v.toFixed(1) }));
