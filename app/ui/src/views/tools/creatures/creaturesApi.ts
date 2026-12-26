// Creature Studio's server side (tools/creatures.rs): the game's creatures.ini read the way the
// bot brain reads it, saved back in place; the wave mixes per mode (waves.ini); models and sounds
// with who has them; and "apply to game" on the player's running map.

import { get, post } from "../common/api";
import { f32Fields } from "../common/f32";

export type Vec3 = [number, number, number];

/** One creature type, as the game would use it. Keys are creatures.ini's (see docs/CREATURES.md). */
export type Creature = {
  name: string;
  base: string;
  display: string;
  category: string;
  hp: number;
  speed: number;
  walk_speed: number;
  aggression: number;
  detect_radius: number;
  detect_fov: number;
  hearing: number;
  attack: string;
  damage: number;
  attack_range: number;
  attack_rate: number;
  attack_delay: number;
  spread: number;
  flee_hp: number;
  behaviour: string;
  radius: number;
  target: string;
  hates: string;
  respawn: number;
  corpse_time: number;
  moves: boolean;
  /** on the players' side (a bought turret): attacks creatures only */
  friendly: boolean;
  /** a flee heads back toward where it spawned */
  flee_home: boolean;
  frags: number;
  money: number;
  model: string;
  skin: number;
  body: number;
  scale: number;
  hull_min: Vec3;
  hull_max: Vec3;
  glow: Vec3;
  fallback_glow: Vec3;
  blood: string;
  /** idle, walk, run, attack, flinch, die, roost ("" = by activity) */
  anim: string[];
  /** idle, alert, attack, hit, miss, pain, die, fly: "a.wav b.wav | c.wav" */
  snd: string[];
  /** enraged below this part of its health (0 = never) */
  enrage_below: number;
  enrage_speed: number;
  enrage_damage: number;
  enrage_anim: number;
  /** tiers 2 and 3: skin / body where the model has one (-1 = its own), health times */
  tier2_skin: number;
  tier2_body: number;
  tier2_hp: number;
  tier3_skin: number;
  tier3_body: number;
  tier3_hp: number;
  /** Weapon Studio: what it leaves when killed, "<item> <percent>" pairs (lsw:<name> for a custom one) */
  drops?: string;
  /** damage taken by weapon class, "<class> <times>" pairs (1 = normal, 0 = immune) */
  resist?: string;
  /** "walk" or "fly" (a flier has its own mover in the brain) */
  movement: string;
  /** a flier: how high over the floor it flies (capped by the ceiling) */
  cruise_height: number;
  /** a flier that isn't a biter: [min, max] it keeps from its target ([0, 0] = from its reach) */
  hover_range: [number, number];
  /** a flier: hangs from a ceiling until it notices someone */
  roost: boolean;
  /** a flier: [min, max] a wave brings together */
  flock: [number, number];
  /** a ranged attack fires a visible, slow, dodgeable ball instead of hitting at once */
  projectile: boolean;
  projectile_speed: number;
  /** sprites/<name>.spr ("" = sprites/xspark4.spr) */
  projectile_sprite: string;
  /** shots per ranged attack, 0.2 s apart */
  volley: number;
  /** times damage to the head (0 = the model's own: head ×3) */
  head_damage: number;
};

/** A type kept from before fliers (a draft saved by an older version): the new keys as the game's
 * defaults (LsTypeDefaults: walks, no projectile), and 7 animations / 8 sounds. */
type FlierKey = "movement" | "cruise_height" | "hover_range" | "roost" | "flock" | "projectile" | "projectile_speed" | "projectile_sprite" | "volley" | "head_damage";
const FLIER_DEFAULTS: { [K in FlierKey]: Creature[K] } = {
  movement: "walk",
  cruise_height: 128,
  hover_range: [0, 0],
  roost: false,
  flock: [1, 1],
  projectile: false,
  projectile_speed: 600,
  projectile_sprite: "",
  volley: 1,
  head_damage: 0,
};
export const withFlierKeys = (c: Creature): Creature => ({
  ...FLIER_DEFAULTS,
  ...c,
  anim: Array.from({ length: 7 }, (_, i) => c.anim?.[i] ?? ""),
  snd: Array.from({ length: 8 }, (_, i) => c.snd?.[i] ?? ""),
});

/** The weapon classes a creature can resist (creatures.rs RESIST_CLASSES). */
export const RESIST_CLASSES = ["knife", "pistol", "smg", "shotgun", "rifle", "sniper", "mg", "explosive", "fire", "shock", "cold"] as const;
/** "a 1 b 2" -> [["a","1"],["b","2"]] */
export const pairsOf = (s?: string): [string, string][] => {
  const t = (s ?? "").trim().split(/\s+/).filter(Boolean);
  const out: [string, string][] = [];
  for (let i = 0; i + 1 < t.length; i += 2) out.push([t[i], t[i + 1]]);
  return out;
};

/** How a tier or enraged creature looks, the same on every type (creature.cpp ApplyLook). */
export const LOOKS = {
  tier2: { color: [255, 200, 0] as Vec3, amount: 10, scale: 1 },
  tier3: { color: [255, 70, 10] as Vec3, amount: 14, scale: 1.08 },
  enraged: { color: [255, 0, 0] as Vec3, amount: 20, scale: 1 },
};

export type TypeRow = Creature & { builtin: boolean; inFile: boolean; set: string[]; skipped: boolean; summary: string };
export type Problem = { at: string; field: string; text: string; error: boolean };
export type Limits = { ranges: { key: string; min: number; max: number }[]; categories: string[]; behaviours: string[]; attacks: string[]; targets: string[]; maxTypes: number; maxDisplay: number; maxName: number };
/** A map setting of a placed creature (lonerstrike.fgd's key). */
export type PlacedKey = { name: string; type: string; label: string; default?: string; help?: string; choices?: { value: string; label: string }[] };
/** A creature a mapper places in the map editor (ls_barnacle; turrets as ls_creature) instead of a mode's waves. */
export type Placed = { id: string; entity: string; type: string; title: string; model: string; about: string; how: string; keys: PlacedKey[] };
/** A type a community item installed (its block in creatures.ini): read only in the Studio. */
export type InstalledType = { name: string; label?: string; display: string; base: string; model: string; category: string; from: string[]; summary: string; /** the whole type, for its summary in the app's language (words.ts typeSummary) */ type?: Creature };
export type Status = { game: string; server?: boolean; installed?: InstalledType[]; file: string; exists: boolean; types: TypeRow[]; templates: Creature[]; problems: Problem[]; limits: Limits; placed?: Placed[] };

export type Candidate = { path: string; found: boolean; folder?: string; kind: "game" | "hl" | "custom" | "missing" | "bad"; note: string };
export type ModelReport = { candidates: Candidate[]; picked: number | null; standIn: boolean };
export type SoundReport = { groups: { files: { file: string; found: boolean }[] }[]; used: number | null };
/** a projectile's sprite: whether the game has it (without it the shots hit at once) */
export type SpriteReport = { path: string; found: boolean; folder?: string | null };
export type Checked = { problems: Problem[]; summaries: { name: string; summary: string }[]; models?: ModelReport; sounds?: SoundReport[]; sprite?: SpriteReport };

export type Seq = { index: number; name: string; activity: number; fps: number; frames: number };
export type Pick = { seq: number | null; how: "name" | "activity" | "player" | "none"; missing: boolean };
export type ModelLook = { report: ModelReport; model?: { folder: string; path: string }; sequences?: Seq[]; picks?: Pick[]; noRun?: boolean; modelError?: string };

export type ModelItem = { path: string; folder: string; kind: Candidate["kind"]; note: string; group: string; size: number };
export type SoundItem = { file: string; folder: string };

export type Live = { running: boolean; creatures?: boolean; message?: string; types?: { name: string; precached: boolean; standIn: boolean; flies?: boolean }[]; alive?: number };

// hunt / flee: null = the set's (or the mode's) setting; flee "never" | "own"
export type WaveRow = { from: number; to: number | null; mix: [string, number][]; hunt?: boolean | null; flee?: string | null };
export type WaveSet = { mode: string; boss: string; boss_every: number; count_scale: number; hp_scale: number; type_hp: boolean; own_rounds?: boolean; hunt?: boolean | null; flee?: string | null; rows: WaveRow[] };
export type WavesStatus = { file: string; exists: boolean; sets: WaveSet[]; defaults: Record<string, WaveSet>; types: string[]; modes: { id: string; name: string; reads: boolean; note: string }[] };

type Done<S> = { ok?: boolean; changed?: boolean; message?: string; status?: S };

// (the numbers as typed, not as the app's 32-bit floats arrive: common/f32.ts; a delay of 0.4 read
// 0.4000000059604645 in its box)
const clean = (s: Status): Status => ({ ...s, types: s.types.map((t) => f32Fields(t)), ...(Array.isArray(s.templates) ? { templates: s.templates.map((t) => f32Fields(t)) } : {}) });
export const creatureStatus = (signal?: AbortSignal) => get<Status>("/api/tools/creatures", signal).then(clean);
export const checkTypes = (types: Creature[], look?: string) => post<Checked>("/api/tools/creatures/check", { types, look });
export const saveTypes = (types: Creature[]) => post<Done<Status>>("/api/tools/creatures/save", { types }).then((r) => (r.status ? { ...r, status: clean(r.status) } : r));
export const listModels = (signal?: AbortSignal) => get<{ models: ModelItem[] }>("/api/tools/creatures/models", signal);
export const lookModel = (models: string, anims: string[], ranged: boolean, signal?: AbortSignal) =>
  get<ModelLook>(`/api/tools/creatures/model?models=${encodeURIComponent(models)}&anims=${encodeURIComponent(anims.join(","))}&ranged=${ranged}`, signal);
export const listSounds = (signal?: AbortSignal) => get<{ sounds: SoundItem[] }>("/api/tools/creatures/sounds", signal);
export const liveStatus = (signal?: AbortSignal) => get<Live>("/api/tools/creatures/live", signal);
export const applyLive = () => post<{ ok?: boolean; message?: string; reply?: string }>("/api/tools/creatures/reload");
export const spawnOne = (type: string, calm: boolean) => post<{ ok?: boolean; message?: string; reply?: string }>("/api/tools/creatures/spawn", { type, calm });
export const wavesStatus = (signal?: AbortSignal) => get<WavesStatus>("/api/tools/creatures/waves", signal);
export const saveWaves = (w: WaveSet) => post<Done<WavesStatus>>("/api/tools/creatures/waves/save", w);
export const resetWaves = (mode: string) => post<Done<WavesStatus>>("/api/tools/creatures/waves/reset", { mode });
/** a sound under sound/ (the map editor's player route: game folders only) */
export const soundUrl = (file: string) => `/api/tools/editor/sound?path=${encodeURIComponent(file)}`;

/** Shared creatures: which of your maps, modes and waves use each type (base chains included). */
export type TypeUser = { kind: "map" | "mode" | "waves" | "weapon"; name: string; id: string };
/** "Send my creatures to…": your servers, and which of your types each has */
/** limits: the server's modes that load only the creature types they list (waves or a precache list) */
export type LimitMode = { id: string; name: string; how: "waves" | "precache"; types: string[] };
export type ServerCreatures = { id: string; name: string; remote: boolean; game: string; sameGame: boolean; limits?: LimitMode[]; types: { name: string; state: "current" | "changed" | "missing" | "theirs" | "gone" }[] };
export type SendResult = { ok?: boolean; error?: string; message?: string; results: { id: string; name?: string; ok: boolean; error?: string; types?: unknown[]; sent?: string[]; skipped?: string[]; kept?: string[] }[] };
export const creatureServers = (signal?: AbortSignal) => get<{ servers: ServerCreatures[]; error?: string }>("/api/tools/creatures/servers", signal);
export const sendCreatures = (servers: string[], types: string[], remove: string[]) => post<SendResult>("/api/tools/creatures/send", { servers, types, remove });
export const addToServerModes = (servers: string[], modes: string[], types: string[]) => post<SendResult>("/api/tools/creatures/send-modes", { servers, modes, types });
export const usedBy = (signal?: AbortSignal) => get<{ usedBy: Record<string, TypeUser[]> }>("/api/tools/creatures/used-by", signal);
