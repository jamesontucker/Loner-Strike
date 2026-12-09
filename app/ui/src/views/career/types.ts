// What the app sends for Career (app/src-tauri/src/career/save.rs and mod.rs).

export type Stats = { aim: number; reflexes: number; nerve: number; teamwork: number; aggression: number; utility: number };
export type Memory = { week: number; night: string; key: string; args: Record<string, unknown>; weight: number; count: number };
export type Player = {
  id: string;
  name: string;
  clan: string;
  pos: string;
  stats: Stats;
  gun: string;
  age: number;
  region: string;
  feel: number;
  morale: number;
  bench: boolean;
  memories: Memory[];
};
export type Clan = { id: string; name: string; tag: string; region: string };
export type Line = { name: string; id: string; bot: number; k: number; d: number; hs: number; dmg: number; ok: number; od: number; clutch: number; k3: number; k4: number; k5: number; plant: number; defuse: number; tk: number; rounds: number };
export type Round = { w: number; side: string; why: string; clutch: string; vs: number };
export type Outcome = { score: [number, number]; rounds: number; overtime: boolean; map: string; date: string; teams: [Line[], Line[]]; log: Round[] };
export type Night = { id: string; kind: "scrim" | "match"; vs: string; map: string; maxrounds: number; playall: boolean; knife: boolean; overtime: boolean; state: "next" | "playing" | "done"; starts: number; result: Outcome | null };
export type Message = { n: number; chan: string; who: string; key: string; args: Record<string, unknown>; night: string };
export type Event = { id: string; who: string; chan: string; night: string; args: Record<string, unknown>; answer: number | null };
export type Career = {
  id: string;
  name: string;
  game: string;
  year: number;
  season: string;
  week: number;
  fund: number;
  clan: Clan;
  others: Clan[];
  players: Player[];
  nights: Night[];
  messages: Message[];
  events: Event[];
};
export type Live = { id: string; phase: string; round: number; maxrounds: number; half: number; score: [number, number] };
export type View = { career: Career; you_pos: string; waiting: number; next: { id: string; home: string[]; away: string[] } | null; live: Live | null };
export type Summary = { id: string; name: string; clan: string; tag: string; game: string; year: number; season: string; week: number; played: number; nights: number; wins: number; losses: number };
export type Fail = { ok: false; error: string };
export const failed = (r: unknown): r is Fail => !!r && typeof r === "object" && "error" in r && !!(r as Fail).error;

/** How many choices each event has (story.rs choices()) */
export const CHOICES: Record<string, number> = { scrimStar: 2, scrimWorst: 3, move: 2, poach: 2, afterWin: 2, afterLoss: 3, rivalTaunt: 2 };

/** The five numbers that are real bot settings today (night.rs): utility has no lever yet, so it isn't shown */
export const STATS = ["aim", "reflexes", "nerve", "teamwork", "aggression"] as const;

/** A line's worth, as story.rs rates it: kills and opening kills count, deaths cost */
export const rating = (l: Line) => l.k * 2 + l.ok - l.d * 2 - l.od + l.clutch * 2;
