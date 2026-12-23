// Tactics' server side (tools/tactics.rs; the file is docs/notes/Tactics.md) and its settings as
// the page edits them: `opts` holds every setting as text, ones this app doesn't know too.

import { get, post } from "../common/api";
import type { Vec3 } from "../viewer/coords";

export type Opts = Record<string, string>;
export type Stop = { at: Vec3; opts: Opts };
export type Group = { name: string; count: number; opts: Opts; who: string; stops: Stop[]; post: Stop[]; lines: string[] };
export type Plan = { name: string; side: string; opts: Opts; groups: Group[]; finish: string[]; otherwise: string; lines: string[] };
export type Slot = "pistol" | "won" | "lost" | "gun" | "slump" | "last";
export type Book = { side: string; order: boolean; lines: { slot: Slot; plan: string }[] };
export type Throw = { name: string; opts: Opts };
export type Side = "t" | "ct";
/** What a map's own plans replace of the built-in playbook: only the sides they're for, or both sides (the file's
 *  `replace both` line; tactics/format.rs replace_of) */
export type Replace = "sides" | "both";
/** What a side's bots play on a map: one's own plans, the built-in ones, or none (plain bots) */
export type Plays = "own" | "builtin" | "none";

type Spot = string | ({ to: string } & Record<string, string>);
export type Template = {
  id: string;
  side: Side;
  name: string;
  opts: Opts;
  finish?: string[];
  groups: { name: string; count: number; opts: Opts; stops: Spot[]; post?: Spot[] }[];
};

export type TacticsFile = {
  file: string;
  exists: boolean;
  plans: Plan[];
  books: Book[];
  throws: Throw[];
  skipped: string[];
  /** made by a newer Loner-Strike (what this one doesn't know is kept as it is) */
  newer?: boolean;
  /** (book: an older app's answer has none) */
  limits: { plans: number; groups: number; stops: number; finish: number; book?: number; name: number };
  templates: Template[];
  /** (an older app's answer has none: sides) */
  replace?: Replace;
};
/** A zone or spawn of the map (tools/overview.rs find_marks). */
export type Mark = { kind: string; lo: Vec3; hi: Vec3; label: string | null };

/** What the page edits; nothing is kept until Save. */
export type Doc = { plans: Plan[]; books: Book[]; /** ids of saved throws to remove */ gone: string[]; /** their new names, by id */ names: Record<string, string>; replace: Replace };
export type Result = { side: Side; plan: string; runs: number; won: number };

const base = (map: string) => `/api/tools/tactics/${encodeURIComponent(map)}`;
export const loadTactics = (map: string) => get<TacticsFile>(base(map));
export const saveTactics = (map: string, d: Doc) => post<TacticsFile & { saved?: boolean }>(`${base(map)}/save`, { plans: d.plans, books: d.books, delete_throws: d.gone, rename_throws: d.names, replace: d.replace });
/** What came with the map and isn't among your own yet (none when it can't be read). */
export type SharedPlans = { plans: { side: Side; name: string }[]; throws: number };
export const loadShared = (map: string) => get<SharedPlans>(`${base(map)}/shared`).then((r) => (Array.isArray(r.plans) ? r : { plans: [], throws: 0 })).catch((): SharedPlans => ({ plans: [], throws: 0 }));
export const addShared = (map: string) => post<{ ok?: boolean; added?: number; /** left out: the map had no room */ full?: number }>(`${base(map)}/shared/add`);
/** A built-in playbook's plans and books (tools/tactics.rs builtin). */
export type BookSet = { plans: Plan[]; books: Book[] };
/** The map's built-in playbook, read-only: the era playbook (versions pro and main, only its shipped sides) or a
 *  mode plan book; which plays now by the Bot style (gm_botstyle) the next game starts with, and `own`: the map's own
 *  file has a plan or playbook line. Own plans replace the book a side at a time (`ownSides`), or on both sides when
 *  the file says so (`replace`); `offers`: a side's built-in plans would play with none of one's own; `plays`: what
 *  each side plays now, as saved (an older app's answer has none of these). */
export type Builtin = {
  map: string;
  kind: "era" | "mode" | "none";
  style: string;
  playing: "pro" | "main" | "none" | "mode";
  plansOff: boolean;
  own: boolean;
  /** a Condition Zero map's 1.6 map, whose book it plays */
  of?: string | null;
  sides?: Record<Side, boolean>;
  versions?: Partial<Record<"pro" | "main", BookSet>>;
  installed?: Record<string, boolean>;
  mode?: BookSet;
  ownSides?: Record<Side, boolean>;
  replace?: Replace;
  offers?: Record<Side, boolean>;
  plays?: Record<Side, Plays>;
};
const NO_BUILTIN: Builtin = { map: "", kind: "none", style: "1", playing: "none", plansOff: false, own: false };
/** (none when it can't be read: an older app's answer, or no game) */
export const loadBuiltin = (map: string) => get<Builtin>(`${base(map)}/builtin`).then((r) => (r && typeof r.kind === "string" ? r : NO_BUILTIN)).catch(() => NO_BUILTIN);
/** How the map's plans did in games ([] when there are none yet). */
export const loadResults = (map: string) => get<{ results: Result[] }>(`${base(map)}/results`).then((r) => r.results ?? []).catch(() => [] as Result[]);
/** The map's bomb sites and spawns ([] when they can't be read: the page works without). */
export const loadMarks = (map: string) => get<{ marks: Mark[] }>(`${base(map)}/marks`).then((r) => r.marks ?? []).catch(() => [] as Mark[]);

/** How names are compared (the brain's Plain): letters and digits, lowercase, single spaces. */
export const plainName = (s: string) =>
  s
    .replace(/'/g, "")
    .replace(/[\x00-\x7f]/g, (c) => (/[a-z0-9]/i.test(c) ? c.toLowerCase() : " "))
    .replace(/ +/g, " ")
    .trim();

/** A name the file takes: no quotes and the like, `max` bytes at most. */
export function cleanName(s: string, max: number): string {
  let out = s.replace(/["\\;%\x00-\x1f\x7f]/g, "");
  while (new TextEncoder().encode(out).length > max) out = [...out].slice(0, -1).join("");
  return out;
}

/** `opts` with one setting changed ("" or undefined: without it). */
export function withOpt(o: Opts, key: string, v: string | undefined): Opts {
  const next = { ...o };
  if (v) next[key] = v;
  else delete next[key];
  return next;
}

export const throwsOf = (s: Stop) => (s.opts.throw ?? "").split(",").filter(Boolean);
/** A wait for everyone (the group's n-th is one meeting with every group's n-th). */
export const isMeeting = (s: Stop) => s.opts.do === "wait" && !(Number(s.opts.for) > 0) && !(Number(s.opts.until) > 0) && !s.opts.group;

export const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));
export const headCount = (p: Plan) => p.groups.reduce((n, g) => n + g.count, 0);
