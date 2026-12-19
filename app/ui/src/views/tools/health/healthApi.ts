// The map simulator's server side (tools/health.rs): bots play a map on a hidden copy of
// one of your servers for a few minutes, then a report says what went wrong and how the map
// played (rounds, sides, fights, where bots went and didn't).

import { getJson } from "../../../api";
import { post, type Err } from "../common/api";
import type { Vec3 } from "../viewer/coords";


export type Options = Err & {
  map: string;
  game: string;
  hasNav: boolean;
  hasKnowledge: boolean;
  servers: { id: string; name: string }[];
  /** with no server on this computer: the one line saying a temporary one is made from the game */
  fromGame?: string | null;
  server: string | null;
  modes: { id: string; name: string }[];
  mode: string;
  /** the modes a weapon test runs in as picked (others: as Classic) */
  duelModes?: string[];
  bots: number;
  minutes: number;
  limits: { minutes: [number, number]; bots: [number, number] };
  /** why this map can't be checked (no nav, no server to copy) */
  why: string | null;
  /** why nothing can be checked right now (the game or a server is running, setup is busy) */
  busy: string | null;
  running: boolean;
};

export type Phase = "preparing" | "starting" | "playing" | "reading" | "done" | "failed" | "stopped";
export type Run = {
  /** the map simulator or the mode balance tester (they share the hidden server) */
  kind?: "sim" | "balance";
  /** the balance tester: the run now (1-based), of how many, at which skill */
  step?: number;
  steps?: number;
  skill?: number | null;
  id: string;
  map: string;
  mode: string;
  modeName: string;
  minutes: number;
  bots: number;
  server: string;
  phase: Phase;
  detail: string;
  started: number;
  playingSince: number | null;
  error: string | null;
  report: string | null;
};
export type Progress = { run: Run | null; active?: boolean; elapsed?: number; left?: number; fraction?: number };

/** t, bot: the moment to watch in Replay (game time in the report's recording) and who */
export type Spot = { at: Vec3; place: string; count: number; seconds: number; drop: number; t?: number; bot?: number };
export type FightSpot = { at: Vec3; place: string; deaths: number; tDeaths: number; ctDeaths: number };
/** cell (cx, cy) covers x0 + cx*cell .. and y0 + cy*cell .., row-major */
export type HeatGrid = { cell: number; x0: number; y0: number; w: number; h: number; time: number[]; deaths: number[]; kills: number[] };
/** winner: 1 the Terrorists, 2 the CTs, 0 not known */
export type RoundResult = { seconds: number; winner: 0 | 1 | 2 };
export type Finding = { level: "bad" | "warn" | "good"; text: string; spot?: Spot; /** "engine": a crash or engine error line (It's fine puts it away); "ended": the run ended early (shown as the banner) */ kind?: "engine" | "ended" };
export type Report = {
  id: string;
  map: string;
  mode: string;
  modeName: string;
  game: string;
  server: string;
  when: number;
  minutes: number;
  botsWanted: number;
  seconds: number;
  botsSeen: number;
  botMinutes: number;
  kills: number;
  killsPerBotMin: number;
  stuckPct: number;
  stillPct: number;
  coveragePct: number | null;
  navAreas: number | null;
  spawnSitters: number;
  botRounds: number;
  deaths: number;
  worldDeaths: number;
  falls: number;
  fallSpots: Spot[];
  hurtSpots: Spot[];
  stuckSpots: Spot[];
  /** the rest is missing from reports made before the simulator drew maps */
  fightSpots?: FightSpot[];
  tKills?: number;
  ctKills?: number;
  rounds?: RoundResult[];
  heat?: HeatGrid | null;
  /** nav areas nobody walked: x0, y0, x1, y1, z */
  unvisited?: [number, number, number, number, number][];
  unvisitedPlaces?: string[];
  knowledge: "loaded" | "rebuilt" | "none";
  fatal: string[];
  pluginErrors: number;
  pluginErrorList: { plugin: string; count: number; first: string }[];
  endedEarly: string | null;
  compared: string[];
  findings: Finding[];
  verdict: "good" | "warn" | "bad";
  recording: string | null;
  /** frame times and the brain's costliest parts (1.1.1; null with a brain without ls_perf) */
  perf?: Perf | null;
  /** the map's plans tested (Tactics), round by round */
  plans?: PlanReport | null;
  /** why the run didn't finish (the hidden server crashed or closed partway); what's recorded is
   *  partial. With failed_key / failed_args for serverText(r, "failed"). */
  failed?: string;
};
export type PlanSide = { plan: string; finish?: string; sync: number[]; throws: number; missed: number; deaths: number; first_death?: [number, number, number]; first_death_at?: number; drop?: string; drop_at?: number; drop_spot?: [number, number, number]; place: string };
export type PlanReport = { t: string; ct: string; asked: number; rounds: { round: number; winner: string; secs: number; t: PlanSide | null; ct: PlanSide | null }[] };
export type PerfWindow = { fps: number; p50: number; p99: number; max: number; frames: number; over16: number; over33: number; bots: number };
export type PerfSection = { name: string; ms: number; calls: number; max: number; spikes: number };
export type Perf = { windows: PerfWindow[]; frames: number; fps: number; p99: number; p99Typical: number; max: number; over16: number; over33: number; botsMs: number; botsMax: number; sections: PerfSection[]; spikes: number };
export type ReportSummary = { id: string; map: string; mode: string; modeName: string; when: number; minutes: number; bots: number; verdict: Report["verdict"]; headline: string; problems: number; /** why the run didn't finish (serverText(r, "failed")) */ failed?: string };


export const healthOptions = (map: string) => getJson<Options>(`/api/tools/health/options?map=${encodeURIComponent(map)}`);
export const healthProgress = () => getJson<Progress>("/api/tools/health/progress");
export const healthReports = () => getJson<Err & { reports?: ReportSummary[] }>("/api/tools/health/reports");
export const healthReport = (id: string) => getJson<Err & { report?: Report }>(`/api/tools/health/report/${encodeURIComponent(id)}`);
export const startHealth = (req: { map: string; mode: string; minutes: number; bots: number; server: string | null; plan_t?: string; plan_ct?: string; rounds?: number }) => post<{ ok?: boolean; id?: string }>("/api/tools/health/start", req);
export const stopHealth = () => post<{ ok?: boolean }>("/api/tools/health/cancel");

/** The Replay tool's id for a recording file (from agent C's list), or null. */
export async function recordingId(file: string): Promise<string | null> {
  const r = await getJson<{ recordings?: { id: string; file: string }[] }>("/api/tools/recordings").catch(() => null);
  return r?.recordings?.find((x) => x.file === file || x.file.endsWith(`/${file}`) || x.file.endsWith(`\\${file}`))?.id ?? null;
}

/** The mode balance tester (health/balance.rs). lean: "t"/"ct" that side looks favored, "even",
 * "unsure" (leans, can't tell yet), "few" (too few rounds). */
export type SkillResult = { skill: number; runs: number; t: number; ct: number; other: number; tKills: number; ctKills: number; tShare: number; low: number; high: number; lean: "t" | "ct" | "even" | "unsure" | "few" };
/** The weapon balance test (balance.rs WeaponReport): the custom weapon's row first, then each
 * stock weapon's. lean, for the custom weapon (on a stock row: against that one). */
export type WeaponStat = { weapon: string; rounds: number; kills: number; deaths: number; kd: number; ttk: number | null; ttkN: number; wins: number; losses: number; winShare: number; low: number; high: number; lean: "stronger" | "weaker" | "even" | "unsure" | "few" };
export type WeaponTest = { custom: string; against: string[]; weapons: WeaponStat[]; otherKills: number; rounds: number };
export type BalanceReport = { id: string; map: string; mode: string; modeName: string; game: string; server: string; when: number; minutes: number; bots: number; runs: number; skills: SkillResult[]; overall: SkillResult; endedEarly: string | null; weapons?: WeaponTest | null };
export const balanceReports = () => getJson<Err & { reports?: BalanceReport[] }>("/api/tools/balance/reports");
export const startBalance = (req: { map: string; mode: string; minutes: number; bots: number; server: string | null; runs: number; skills: number[]; weapon?: string; against?: string[] }) => post<{ ok?: boolean; id?: string }>("/api/tools/balance/start", req);
