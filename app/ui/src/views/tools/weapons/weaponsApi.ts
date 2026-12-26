// Weapon Studio's server side (tools/weapons.rs): the game's weapons.ini read the way
// gm_customweapons reads it, saved back in place; which weapons each mode offers
// (<mode>.weapons.ini); and "try it" in the player's running game (lsw_give).

import { get, post } from "../common/api";
import type { ModesDone } from "../common/SendModes";
import { f32Fields } from "../common/f32";

/** One custom weapon, as the game would use it. Keys are weapons.ini's (docs/WEAPONS.md §2). */
export type Weapon = {
  name: string;
  display: string;
  base: string;
  class: string;
  model_v: string;
  model_p: string;
  model_w: string;
  snd_fire: string;
  snd_reload: string;
  damage: number;
  headshot: number;
  range_mod: number;
  range: number;
  clip: number;
  reserve: number;
  rate: number;
  reload: number;
  recoil: number;
  spread: string;
  spread_deg: number;
  pellets: number;
  pattern: string;
  fire_mode: string;
  burst: number;
  projectile: string;
  proj_speed: number;
  proj_gravity: number;
  proj_model: string;
  effect: string;
  effect_radius: number;
  effect_damage: number;
  speed: number;
  zoom: number;
  cost: number;
  ammo_cost: number;
  team: string;
  modes: string;
  hud: string;
  /** the creative layer's keys (effects, physics, hitscan, behaviors, items): weaponlayer.rs */
  more?: Record<string, string>;
};

export type Picked = { base: string; auto: boolean; slot?: number; rate?: number };
export type WeaponRow = Weapon & { picked: Picked; summary: string; from?: string };
export type Base = { name: string; class: string; mode: string; rate: number; clip: number; ammo_max: number; slot: number; speed: number; team: number };
export type Problem = { at: string; field: string; text: string; error: boolean };
export type Limits = {
  ranges: { key: string; min: number; max: number; whole: boolean }[];
  classes: string[];
  fireModes: string[];
  spreads: string[];
  projectiles: string[];
  effects: string[];
  teams: string[];
  maxWeapons: number;
  maxName: number;
  maxDisplay: number;
  layer?: LayerSchema;
};

/** The creative layer's keys, as weaponlayer.rs `schema` sends them. */
export type LayerKey =
  | { key: string; group: string; type: "num"; min: number; max: number; whole: boolean; default: number }
  | { key: string; group: string; type: "choice"; words: string[] }
  | { key: string; group: string; type: "weapon" }
  | { key: string; group: string; type: "file"; dir: string; ext: string }
  | { key: string; group: string; type: "effects" }
  | { key: string; group: string; type: "behaviors" };
export type LayerSchema = {
  keys: LayerKey[];
  fxEvents: string[];
  fxKinds: { kind: string; title: string }[];
  fxKeys: string[];
  triggers: string[];
  behaviors: { behavior: string; keys: string[] }[];
  caps: Record<string, number>;
};

/** "word k=v k=v | word ..." as weaponlayer.rs `entries` reads it (| between: weapons.ini takes ; as a comment). */
export type Entry = { word: string; kv: [string, string][] };
export const entries = (text: string | undefined): Entry[] =>
  (text ?? "")
    .split("|")
    .map((p) => p.trim().split(/\s+/).filter(Boolean))
    .filter((p) => p.length > 0)
    .map(([word, ...rest]) => ({ word: word.toLowerCase(), kv: rest.filter((x) => x.includes("=")).map((x) => [x.slice(0, x.indexOf("=")).toLowerCase(), x.slice(x.indexOf("=") + 1)] as [string, string]) }));
export const joinEntries = (list: Entry[]) => list.map((e) => [e.word, ...e.kv.filter(([, v]) => v !== "").map(([k, v]) => `${k}=${v}`)].join(" ")).join(" | ");
export const getKv = (e: Entry, k: string) => e.kv.find(([x]) => x === k)?.[1] ?? "";
export const setKv = (e: Entry, k: string, v: string): Entry => ({ ...e, kv: e.kv.some(([x]) => x === k) ? e.kv.map(([x, y]) => (x === k ? [x, v] : [x, y])) : [...e.kv, [k, v]] });

/** A creative-layer value ("" = the game's default). */
export const more = (w: Weapon, k: string) => w.more?.[k] ?? "";
export const isItem = (w: Weapon) => more(w, "kind") === "item";
export type Status = { game: string; server?: boolean; file: string; exists: boolean; weapons: WeaponRow[]; installed: WeaponRow[]; templates: WeaponRow[]; bases: Base[]; problems: Problem[]; limits: Limits };
export type Checked = { problems: Problem[]; weapons: { name: string; summary: string; picked: Picked }[] };

export type Offer = { weapon: string; price: number | null; team: string | null; give: string };
export type ModeOffers = { id: string; name: string; own: boolean; offers: Offer[] };
export type ModesStatus = { modes: ModeOffers[]; weapons: { name: string; display: string; cost: number; team: string }[] };

export type Live = { running: boolean; plugin?: boolean; message?: string; weapons?: string[] };

type Done<S> = { ok?: boolean; changed?: boolean; message?: string; error?: string; status?: S };

export const weaponStatus = (signal?: AbortSignal) => get<Status>("/api/tools/weapons", signal);
export const checkWeapons = (weapons: Weapon[]) => post<Checked & { error?: string }>("/api/tools/weapons/check", { weapons });
export const saveWeapons = (weapons: Weapon[]) => post<Done<Status>>("/api/tools/weapons/save", { weapons });
export const modesStatus = (signal?: AbortSignal) => get<ModesStatus>("/api/tools/weapons/modes", signal);
export const saveModeOffers = (mode: string, offers: Offer[], reset = false) => post<Done<ModesStatus>>("/api/tools/weapons/modes/save", { mode, offers, reset });
export const liveStatus = (signal?: AbortSignal) => get<Live>("/api/tools/weapons/live", signal);
export const giveInGame = (name: string) => post<{ ok?: boolean; message?: string; error?: string }>("/api/tools/weapons/give", { name });
export const weaponNames = (signal?: AbortSignal) => get<{ weapons: { name: string; display: string }[] }>("/api/tools/weapons/names", signal);

/** The fields a Weapon has (what's saved), from a row that also has picked/summary/from. */
export const plain = (r: WeaponRow | Weapon): Weapon => {
  const { picked: _p, summary: _s, from: _f, logic: _l, ...w } = r as WeaponRow & { logic?: unknown };
  // (the numbers as typed, not as the app's 32-bit floats arrive: common/f32.ts)
  return f32Fields(w);
};

/** The pattern's points as the plugin reads them: "yaw pitch, yaw pitch" (12 at most). */
export function patternPoints(p: string): [number, number][] {
  return p
    .split(",")
    .map((x) => x.trim().split(/\s+/).map(Number))
    .filter((v) => v.length >= 1 && Number.isFinite(v[0]))
    .map((v) => [Math.max(-45, Math.min(45, v[0])), Math.max(-45, Math.min(45, Number.isFinite(v[1]) ? v[1] : 0))] as [number, number])
    .slice(0, 12);
}

/** Bullets per shot, as the plugin fires them. */
export const pelletsFired = (w: Weapon) => (w.spread === "pattern" ? Math.max(patternPoints(w.pattern).length, 1) : Math.max(1, Math.trunc(w.pellets)));

/** The game's hit areas: head, chest, stomach, arms, legs (gm_customweapons hit_mult). */
export const HIT_MULT = (w: Weapon) => ({ head: w.headshot, chest: 1, stomach: 1.25, arm: 1, leg: 0.75 });

/** Damage of one bullet at a distance (units), before the hit area. */
export const damageAt = (w: Weapon, dist: number) => w.damage * Math.pow(w.range_mod, dist / 500);

/** "Send my weapons to…": your servers, and which of your weapons each has. */
export type ServerWeapons = { id: string; name: string; remote: boolean; game: string; sameGame: boolean; weapons: { name: string; state: "current" | "changed" | "missing" | "theirs" | "gone" }[] };
export type SendResult = { ok?: boolean; error?: string; message?: string; results: (ModesDone & { id: string; name?: string; ok: boolean; error?: string; types?: string[]; sent?: string[]; removed?: string[]; skipped?: string[]; kept?: string[]; /** files the app had put there that were replaced here since: written over */ updated?: string[] })[] };
export const weaponServers = (signal?: AbortSignal) => get<{ servers: ServerWeapons[]; error?: string }>("/api/tools/weapons/servers", signal);
/** `modes`: also turn them on there, in the modes they're on in here; `plans`: what was said it would do
 *  to each server's modes (common/SendModes.tsx). */
export const sendWeapons = (servers: string[], weapons: string[], remove: string[], modes: boolean, plans: Record<string, string>) => post<SendResult>("/api/tools/weapons/send", { servers, weapons, remove, modes, plans });

/** A file a weapon names, checked (weaponassets.rs): there, header, a v_ model's actions, size. */
export type AssetCheck = { ok: boolean; path: string; custom?: boolean; size?: number; problems: string[]; sequences?: string[] };
export const checkAsset = (path: string, slot: string, weapon: string) => post<AssetCheck>("/api/tools/weapons/asset-check", { path, slot, weapon });

/** One model the picker offers (weaponassets.rs weapon_models): `slot` is the one its name is for
 *  (v_, p_, w_), `yours` a model the player added (it can be replaced and removed), `usedBy` the
 *  weapons naming it. */
export type WeaponModel = { path: string; folder: string; kind: "game" | "hl" | "custom"; note: string; slot: "v" | "p" | "w" | ""; yours: boolean; usedBy: { name: string; display: string }[]; size: number; /** yours: every file Remove takes away (its own textures and sequence files too) */ files?: string[] };
export const weaponModels = (signal?: AbortSignal) => get<{ models: WeaponModel[] }>("/api/tools/weapons/models", signal);
/** Removes a model the player added (tools/assetimport.rs remove_from_game), with its textures file. */
export const removeModel = (path: string) => post<{ ok?: boolean; removed?: string[]; message?: string; error?: string }>("/api/tools/assets/remove", { kind: "model", path });
