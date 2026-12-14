// The bot people editor's server side (tools/people.rs): people.ini (kinds of people, how
// common each trait is, what never goes together), the regulars' names and who has which.

import { get, post } from "../common/api";

export type Pair = { key: string; value: string };
export type Arch = { name: string; weight: number; letter: string; style: string; fixed: Pair[]; group: string };
export type Weight = { trait: string; weights: number[] };
export type Conflict = { a: Pair; b: Pair };
/** A named bot ([people]): the same person in every game. null: worked out as for anyone. */
export type Fixed = { name: string; arch: string; traits: Pair[]; aim: number | null; reflexes: number | null; aggression: number | null; teamwork: number | null; other: string[] };
export type People = { archetypes: Arch[]; weights: Weight[]; conflicts: Conflict[]; fixed?: Fixed[] };
export type Problem = { where: string; text: string; error: boolean };
export type Catalog = { traits: { key: string; values: string[] }[]; hobbies: string[]; letters: { letter: string; desc: string }[] };
export type Regular = { profile: string; name: string };
export type Who = { name: string; arch?: string; archIndex?: number; traits?: Record<string, string>; hobbies?: string[]; hacker?: { level: string; cheats: string[] }; named?: boolean };

export type Status = {
  game: string;
  people: People;
  problems: Problem[];
  names: string[];
  regulars: Regular[];
  newBeside: boolean;
  canRestore: boolean;
  catalog: Catalog;
};

export type NameEdits = { renamed: [string, string][]; removed: string[]; added: string[] };
type Done = { ok?: boolean; message?: string; live?: boolean; status?: Status };
type Loaded = { people?: People; problems?: Problem[]; cancelled?: boolean };

export const peopleStatus = (signal?: AbortSignal) => get<Status>("/api/tools/people", signal);
export const checkPeople = (people: People, names: string[]) => post<{ problems?: Problem[]; who?: Who[] }>("/api/tools/people/check", { people, names });
export const savePeople = (people: People | null, names: NameEdits, forget: string[]) => post<Done>("/api/tools/people/save", { people, names, forget });
export const restorePeople = () => post<Done>("/api/tools/people/restore");
export const shippedPeople = () => post<Loaded>("/api/tools/people/shipped");
export const exportPeople = (people: People) => post<{ ok?: boolean; message?: string; cancelled?: boolean }>("/api/tools/people/export", { people });
export const importPeople = () => post<Loaded>("/api/tools/people/import");

// ---- a BotProfile.db as named bots (people.rs bp_preview / bp_import, botprofile_db.rs) ----
/** A bot as the game works it out from the file (Default, its templates, its own lines) */
export type GameBot = { skill: number; aggression: number; reaction: number; attack_delay: number; teamwork: number; weapons: string[]; cost: number; difficulty: string[]; pitch: number; skin: string; team: string; aggression_given: boolean; teamwork_given: boolean; unknown: string[] };
export type BpStatus = "new" | "named" | "friend" | "bad";
export type BpBot = { name: string; line: number; templates: string[]; game: GameBot; fixed: Fixed; level: string; status: BpStatus; why: string | null; was: Fixed | null; inNames: boolean };
export type BpNote = { line: number; text: string; strict: boolean };
export type BpPreview = {
  cancelled?: boolean;
  error?: string;
  file: string;
  text: string;
  bots: BpBot[];
  templates: { name: string; sets: string }[];
  default: string;
  notes: BpNote[];
  unused: { field: string; why: string }[];
  counts: Record<BpStatus, number>;
  /** how many more named bots there's room for, how many there are, how many regulars' names */
  room: number;
  named: number;
  names: number;
};
/** Reads a BotProfile.db (the person picks it; nothing changes), compared with the editor's model */
export const previewBotProfile = (people: People, names: string[], text?: string) => post<BpPreview>("/api/tools/people/botprofile/preview", { people, names, text });
