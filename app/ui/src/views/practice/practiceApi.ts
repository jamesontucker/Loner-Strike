// Play > Practice: the page's data (app/src-tauri/src/practice). Practice is always your own game
// (the routes use the local game), so every request goes to this app, never an open server.

import { getJsonAt, postJsonAt } from "../../api";

export type Kind = "grenades" | "aim" | "targets" | "dm" | "prefire" | "retake" | "execute" | "custom";
export const KIND_ORDER: Kind[] = ["grenades", "aim", "targets", "dm", "prefire", "retake", "execute", "custom"];

export type DrillCard = {
  id: string; name: string; description: string; kind: Kind; map: string; builtin: boolean; source: string; author: string; spots: number; spawns: number;
  /** installed from Community: its library key and GameBanana page (Remove uninstalls it) */
  community?: { key: string; model: "Mod" | "Spray"; id: number; url: string } | null;
  /** published before (it has a permanent id): publishing again is an update */
  published?: boolean;
};
export type MapCount = { map: string; library: number; drills: number; routes?: number };
export type HostCareer = { id: string; clan: string; left: number; form: number[]; utility: number };
export type CareerInfo = { host: HostCareer | null; joined: { id: string; clan: string; host: string }[]; per_week: number; min_active_minutes: number };
export type Overview = { kinds: Kind[]; drills: DrillCard[]; maps: MapCount[]; last: Summary | null; running: boolean; career: CareerInfo };

export type Summary = {
  id: string;
  drill: string;
  name?: string;
  kind: Kind;
  map: string;
  player: string;
  started: number;
  ended: number;
  minutes: number;
  active_minutes: number;
  offnight_ok: boolean;
  throws: number;
  landed: number;
  kills: number;
  hs_pct: number;
  hit_pct: number;
  stopped_pct: number;
  taps: number;
  bursts: number;
  score: number;
  rounds: number;
  won: number;
  lost: number;
  steps: number;
  react_ms: number | null;
  ttd_ms: number | null;
  best_run_ms: number | null;
  kpm?: number;
  wallbangs: number;
  /** the session ended (false: still being written, every 30 s) */
  final?: boolean | null;
  /** already counted as an off-night: {career, kind, at} */
  counted?: { career: string; kind: string; at: number } | null;
};

export type Mistake =
  | { type: "lineup"; map: string; id: number; tries: number; landed: number }
  | { type: "spot"; map: string; drill: string; name: string; deaths: number; best_ms: number }
  | { type: "retake_time"; lost: number; median_secs_left: number | null }
  | { type: "moving_shots"; pct: number; shots: number }
  | { type: "headshots"; pct: number; kills: number; era_pct: number }
  | { type: "spraying"; taps: number; bursts: number };

export type Trend = { week: number; active_minutes: number; kills: number; hs_pct: number; throws: number; landed_pct: number; sessions: number };
export type Sessions = { sessions: Summary[]; mistakes: Mistake[]; trends: Trend[]; career: CareerInfo };

export type Lineup = {
  id: number;
  map: string;
  kind: "smoke" | "flash" | "he";
  how: "stand" | "duck" | "jump" | "run" | string;
  name: string;
  tip: string;
  at: [number, number, number];
  view: [number, number];
  land: [number, number, number];
  r: number;
  n: number;
  from: string;
  to: string;
  side: "t" | "ct" | "";
  source: "era" | "book" | "mine" | "community" | string;
  exact: boolean;
  used_by: string[];
  record: { tries: number; landed: number; best: number };
  /** a short label shown as a chip ("needs the vent grate broken") */
  tag?: string;
  /** breakables the throw needs broken first (*12 or a targetname); a grenades drill breaks them */
  breaks?: string[];
  /** doors the throw needs open (from the T or CT side) or shut; a grenades drill sets them as you go to it */
  doors?: { what: string; state: "open" | "shut"; side: "t" | "ct" | "" }[];
};
/** The Grenades page's Throw filter (lineups.rs throw_group): stand and duck are Standing */
export type ThrowGroup = "standing" | "running" | "jump";
export const THROW_GROUPS: ThrowGroup[] = ["standing", "running", "jump"];
export const throwGroup = (how: string): ThrowGroup => (how === "run" ? "running" : how === "jump" ? "jump" : "standing");
export type Lineups = { map: string; lineups: Lineup[]; mistakes: Mistake[] };

export type Loadout = { primary: string; secondary: string; flash: number; he: number; smoke: number; armor: number; helmet: boolean; money: number; infammo: boolean; infnades: boolean; knife: boolean };
export type Rules = {
  timer: number; score: string; goal: number; reset: string; order: string; pick: number; respawn: number; rounds: number; hs_only: boolean;
  bot_armor: number; bot_helmet: boolean; bot_weapon: string; bot_skill: number; react_ms: number; swap: number; pistol_every: number; bots: number;
  humans: string; phase_aim: number; phase_dm: number; skip_after: number; ct: number; t: number; dmg_bots: number; dmg_you: number; refill: boolean;
  challenge: number; move: string; speed: number; fight: number; noreload: boolean; row: string; dryrun: boolean;
};
export type Bot = { x: number; y: number; z: number; yaw: number; pitch: number; stance: string; move: string; fight: boolean; react_ms: number; team: string; weapon: string; order: number; name: string; site: string; width: number; armor: number; helmet: number };
export type Spawn = { x: number; y: number; z: number; yaw: number; team: string; site: string; level: number };
export type Plant = { site: string; x: number; y: number; z: number };
export type Drill = {
  schema?: string; version?: number; id: string; name: string; description: string; kind: Kind; map: string; author: string; builtin: boolean; source: string;
  tools: string[]; loadout: Loadout; rules: Rules; bots: Bot[]; spawns: Spawn[]; plants: Plant[]; site: string; plan: { name: string; side: string }; lineups: number[];
  /** its permanent id once published */
  uid?: string;
};
export type Placed = { bots: (Pick<Bot, "x" | "y" | "z" | "yaw" | "pitch" | "stance" | "team"> & { map: string })[]; spawns: (Pick<Spawn, "x" | "y" | "z" | "yaw" | "team"> & { map: string })[]; plants: (Plant & { map: string })[] };

export type Reply = { ok?: boolean; error?: string; [k: string]: unknown };

/** GET /api/practice/plans/:map: the plans an execute can run (your Tactics plans per side) and the sparring styles */
export type Plans = { t: string[]; ct: string[]; styles: string[] };
/** GET /api/practice/sessions/:id: the card's numbers and the whole session file */
export type SessionDetail = { summary: Summary; session: Record<string, unknown> };
/** POST /api/practice/start: what a drill can start with (see StartReq in mod.rs) */
export type StartOpts = { map?: string; lineup?: number; plan?: string; side?: "t" | "ct"; style?: string; dryrun?: boolean; site?: "a" | "b" };

export const TOOLS = ["rethrow", "back", "lineups", "preview", "trail", "flashcheck", "noclip", "god", "clear", "save", "show"];
/** What /api/practice/do takes while a practice game runs (mod.rs ACTIONS) */
export const ACTIONS = [
  "rethrow", "back", "next", "prev", "lineup", "save", "clear", "show", "preview", "trail", "flashcheck", "noclip", "god", "reset", "skip",
  "weapon", "bots_more", "bots_less", "move", "speed", "pattern", "jump", "crouch", "look", "armor", "hs", "fight", "respawn_fast", "regen",
  "refill", "range", "oneside", "level", "light", "metronome", "challenge", "tap", "nospread", "pen", "reload", "dmg_bots", "dmg_you",
  "targets", "stop", "end",
] as const;
export type Action = (typeof ACTIONS)[number];

const get = <T>(path: string) => getJsonAt<T>(path, null);
const post = <T = Reply>(path: string, body: unknown) => postJsonAt<T & Reply>(path, body, null);
const m = encodeURIComponent;

export const loadOverview = () => get<Overview & Reply>("/api/practice");
export const loadLineups = (map: string) => get<Lineups & Reply>(`/api/practice/lineups/${m(map)}`);
export const loadDrill = (id: string) => get<Drill & Reply>(`/api/practice/drills/${m(id)}`);
export const loadSessions = (map?: string) => get<Sessions & Reply>(`/api/practice/sessions${map ? `?map=${m(map)}` : ""}`);
export const loadPlaced = (map: string) => get<Placed & Reply>(`/api/practice/placed?map=${m(map)}`);
export const loadDrills = () => get<{ drills: Drill[]; kinds: Kind[]; tools: string[] } & Reply>("/api/practice/drills");
export const loadSession = (id: string) => get<SessionDetail & Reply>(`/api/practice/sessions/${m(id)}`);
/** a map's prefire routes (its prefire drills) */
export const loadRoutes = (map: string) => get<{ map: string; routes: Drill[] } & Reply>(`/api/practice/routes/${m(map)}`);
export const loadPlans = (map: string) => get<Plans & Reply>(`/api/practice/plans/${m(map)}`);

/** Starts the game on the drill, or switches a running practice game to it */
export const startDrill = (drill: string, o: StartOpts = {}) => {
  const body: Record<string, unknown> = { drill };
  for (const [k, v] of Object.entries(o)) if (v !== undefined && v !== "") body[k] = v;
  return post<{ live?: boolean; map?: string; kind?: string }>("/api/practice/start", body);
};
export const doAction = (action: Action, arg = "") => post<{ reply?: string[] }>("/api/practice/do", { action, arg });
/** a prefire route (saved as a prefire drill on that map) */
export const saveRoute = (map: string, d: Drill) => post<{ drill?: Drill }>(`/api/practice/routes/${m(map)}`, d);
export const saveDrill = (d: Drill) => post<{ drill?: Drill }>("/api/practice/drills/save", d);
export const deleteDrill = (id: string) => post(`/api/practice/drills/${m(id)}/delete`, {});
export const editLineup = (map: string, body: { op: "rename" | "tip"; id: number; name?: string; tip?: string }) => post(`/api/practice/lineups/${m(map)}/save`, body);
export const deleteLineup = (map: string, id: number) => post(`/api/practice/lineups/${m(map)}/delete`, { id });
export const countOffnight = (session: string, joined?: string) => post<{ kind?: string; career?: string; clan?: string; minutes?: number }>("/api/practice/offnight", { session, ...(joined ? { joined } : {}) });
export const setJumpThrow = (key: string) => post<{ key?: string }>("/api/practice/jumpthrow", { key });
export const clearPlaced = () => post("/api/practice/placed/clear", {});

/** A new drill's defaults (the Rust side's Default plus what the game reads as "unset") */
export function blankDrill(kind: Kind, map: string): Drill {
  return {
    id: "",
    name: "",
    description: "",
    kind,
    map,
    author: "",
    builtin: false,
    source: "mine",
    tools: [],
    loadout: { primary: "ak47", secondary: "deagle", flash: kind === "grenades" ? 2 : 0, he: kind === "grenades" ? 1 : 0, smoke: kind === "grenades" ? 1 : 0, armor: 100, helmet: true, money: 16000, infammo: true, infnades: kind === "grenades", knife: true },
    rules: {
      timer: 0, score: kind === "grenades" ? "landed" : kind === "prefire" ? "reaction" : kind === "retake" || kind === "execute" ? "rounds" : "kills", goal: 0, reset: "key", order: kind === "prefire" ? "one" : "all", pick: 0,
      respawn: 0.6, rounds: 0, hs_only: false, bot_armor: 100, bot_helmet: true, bot_weapon: "", bot_skill: 0.5, react_ms: 0, swap: 0, pistol_every: 0, bots: -1, humans: "t",
      phase_aim: 0, phase_dm: 0, skip_after: 3, ct: 3, t: 2, dmg_bots: 100, dmg_you: 100, refill: false, challenge: 0, move: "", speed: 0, fight: -1, noreload: false, row: "", dryrun: false,
    },
    bots: [],
    spawns: [],
    plants: [],
    site: "",
    plan: { name: "", side: "" },
    lineups: [],
  };
}

/** A drill id from its name: letters, digits, _ and - (48 at most), not one already taken */
export function idFor(name: string, taken: Set<string>) {
  const base = (name.toLowerCase().replace(/[^a-z0-9]+/g, "_").replace(/^_+|_+$/g, "") || "drill").slice(0, 40);
  let id = `my_${base}`.slice(0, 44);
  for (let n = 2; taken.has(id); n++) id = `my_${base}`.slice(0, 44) + `_${n}`;
  return id;
}

/** The Monday a trend week starts on (sessions.rs: weeks are (days since the epoch + 3) / 7) */
export const weekStart = (week: number) => new Date((week * 7 - 3) * 86400 * 1000);

/** Spots placed in game (F3 > Build a drill here) as a drill's bots, spawns and plants */
export function placedToDrill(p: Placed): Pick<Drill, "bots" | "spawns" | "plants"> {
  return {
    bots: p.bots.map((b, i) => ({ x: b.x, y: b.y, z: b.z, yaw: b.yaw, pitch: b.pitch, stance: b.stance, team: b.team, move: "", fight: false, react_ms: 0, weapon: "", order: i, name: "", site: "", width: 0, armor: -1, helmet: -1 })),
    spawns: p.spawns.map((s) => ({ x: s.x, y: s.y, z: s.z, yaw: s.yaw, team: s.team, site: "", level: 0 })),
    plants: p.plants.map((pl) => ({ site: pl.site, x: pl.x, y: pl.y, z: pl.z })),
  };
}
