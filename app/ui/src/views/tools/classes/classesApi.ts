// Class Studio's server side (tools/classes.rs, classviz.rs, classsend.rs, classkind.rs): the
// game's classes.ini read the way gm_classes reads it, saved back in place; which classes each
// mode offers (<mode>.classes.ini); the player-model check; the visualizer's numbers; "try it" on
// the player's running game (lsc_set); send to servers; share and remix.

import { get, post } from "../common/api";
import type { ModesDone } from "../common/SendModes";
import type { LayerSchema, Problem } from "../weapons/weaponsApi";
import { f32Fields } from "../common/f32";
export type { Problem } from "../weapons/weaponsApi";

/** One ability slot (ability<n>_* keys). behaviors "" = no ability in this slot. */
export type Ability = { behaviors: string; name: string; key: string; cd: number; uses: number; snd: string; fx: string; bot: string };

/** One class, as the game would use it (docs/CLASSES.md §2). */
export type Class = {
  name: string;
  display: string;
  desc: string;
  model: string;
  model_t: string;
  model_ct: string;
  team: string;
  side: string;
  role: string;
  health: number;
  armor: number;
  helmet: number;
  speed: number;
  gravity: number;
  jump: number;
  knockback: number;
  weapons: string;
  strip: number;
  allow: string;
  forbid: string;
  abilities: Ability[];
  /** the key that opens the ability menu ("": picked by the game) */
  menu_key?: string;
  low_health: number;
  timer: number;
  limit: number;
  bot: string;
  modes: string;
  snd_pick: string;
  /** "on_<trigger>": behaviors, "fx_<trigger>": effects */
  triggers: Record<string, string>;
};
export type ClassRow = Class & { summary: string; from?: string; abilityOn?: string[]; menuOpens?: string };

type Range = { key: string; min: number; max: number; whole: boolean };
export type Limits = {
  ranges: Range[];
  abilityRanges: Range[];
  teams: string[];
  sides: string[];
  roles: string[];
  bots: string[];
  abilityKeys: string[];
  abilityBots: string[];
  slotKeys?: string[];
  triggers: string[];
  weaponClasses: string[];
  stockItems: string[];
  minCd?: number;
  maxClasses: number;
  maxName: number;
  maxDisplay: number;
  maxDesc: number;
  maxWeapons: number;
  maxAbilities?: number;
  /** how many places wait for a class's first abilities */
  shownAbilities?: number;
  /** the keys the ability menu can open with, in the order they're tried (none: no such menu) */
  menuKeys?: string[];
  maxTriggers: number;
  maxList?: number;
  layer?: LayerSchema;
};
export type Status = {
  game: string;
  server?: boolean;
  file: string;
  exists: boolean;
  classes: ClassRow[];
  installed: ClassRow[];
  templates: ClassRow[];
  weapons: { name: string; display: string; item?: boolean; class?: string }[];
  problems: Problem[];
  limits: Limits;
};
export type Checked = { problems: Problem[]; classes: { name: string; summary: string }[] };

export type ModelCheck = { model: string; path?: string; found: boolean; from?: string; hitGroups?: number[]; missingGroups?: string[]; sequences?: number; missingSequences?: string[]; problems: Problem[] };

export type Stats = {
  name: string;
  display: string;
  health: number;
  armor: number;
  helmet: boolean;
  speedKnife: number;
  speedRifle: number;
  ehp: number;
  ehpByWeapon: { weapon: string; pierce: number; ehp: number }[];
  jumpHeight: number;
  airTime: number;
  knockback: number;
  gravity: number;
};
export type Span = { from: number; to: number };
export type TimelineRow = { slot: number; name: string; key: string; passive: boolean; cd?: number; activeTime?: number; limit?: number; uses: number[]; active: Span[]; cooldown: Span[]; count: number };
export type Viz = { stats: Stats; compare: Stats[]; timeline: { secs: number; abilities: TimelineRow[]; timer: number[]; triggers: string[] }; summary: string; error?: string };

export type ModeClasses = { id: string; name: string; own: boolean; pick: string; when: string; change: string; classes: { class: string; team: string }[] };
/** What a mode's class list has in it. */
export type ModeLists = Pick<ModeClasses, "pick" | "when" | "change" | "classes">;
export const listsOf = (m: ModeLists): ModeLists => ({ pick: m.pick, when: m.when, change: m.change, classes: m.classes.map(({ class: c, team }) => ({ class: c, team })) });
export type ModesStatus = { modes: ModeClasses[]; classes: { name: string; display: string; team: string }[]; picks: string[]; whens: string[]; changes: string[] };
export type Live = { running: boolean; plugin?: boolean; message?: string; classes?: string[] };

type Done<S> = { ok?: boolean; changed?: boolean; message?: string; error?: string; status?: S };

export const classStatus = (signal?: AbortSignal) => get<Status>("/api/tools/classes", signal);
export const checkClasses = (classes: Class[]) => post<Checked>("/api/tools/classes/check", { classes });
export const saveClasses = (classes: Class[]) => post<Done<Status>>("/api/tools/classes/save", { classes });
export const vizClass = (c: Class) => post<Viz>("/api/tools/classes/viz", { class: c });
export const modelCheck = (model: string) => post<ModelCheck>("/api/tools/classes/model-check", { model });
export const modesStatus = (signal?: AbortSignal) => get<ModesStatus>("/api/tools/classes/modes", signal);
export const saveModeClasses = (m: { mode: string; pick: string; when: string; change: string; classes: { class: string; team: string }[] }, reset = false) => post<Done<ModesStatus>>("/api/tools/classes/modes/save", { ...m, reset });
export const liveStatus = (signal?: AbortSignal) => get<Live>("/api/tools/classes/live", signal);
export const tryInGame = (name: string) => post<{ ok?: boolean; reply?: string; message?: string }>("/api/tools/classes/try", { name });

export type ServerClasses = { id: string; name: string; remote: boolean; game: string; sameGame: boolean; classes: { name: string; state: "current" | "changed" | "missing" | "theirs" | "gone" }[] };
export type SendResult = { ok?: boolean; error?: string; message?: string; results: ({ id: string; name?: string; ok: boolean; error?: string; types?: string[]; sent?: string[]; skipped?: string[]; kept?: string[]; weapons?: string[] } & ModesDone)[] };
export const classServers = (signal?: AbortSignal) => get<{ servers: ServerClasses[]; error?: string }>("/api/tools/classes/servers", signal);
/** `modes`: turned on there too, in the modes they're on in here; `plans`: what was said it would do (SendModes). */
export const sendClasses = (servers: string[], classes: string[], remove: string[], modes: boolean, plans: Record<string, string>) => post<SendResult>("/api/tools/classes/send", { servers, classes, remove, modes, plans });

/** An installed (community) class copied into your own (credited); `to` "" picks a free name. */
export const remixClass = (name: string, to = "") => post<{ ok?: boolean; name?: string; message?: string }>("/api/tools/community/remix-class", { name, to });

/** The fields a Class has (what's saved), from a row that also has summary/from. */
export const plain = (r: ClassRow | Class): Class => {
  const { summary: _s, from: _f, abilityOn: _a, menuOpens: _m, ...c } = r as ClassRow;
  // (the numbers as typed, not as the app's 32-bit floats arrive: common/f32.ts)
  return f32Fields(c);
};

/** A player model's name from a picked file (models/player/<m>/<m>.mdl → m); other paths stay
 *  as they are, so the server's check says what's wrong with them. */
export function modelName(path: string): string {
  const m = /^models\/player\/([^/]+)\/([^/]+)\.mdl$/i.exec(path.trim());
  return m && m[1].toLowerCase() === m[2].toLowerCase() ? m[1] : path.trim();
}
export const modelPath = (name: string) => (!name ? "" : name.includes("/") ? name : `models/player/${name}/${name}.mdl`);

/** The stock player models the game gives each team (team variants on show without a model). */
export const STOCK_T = "terror";
export const STOCK_CT = "gign";
