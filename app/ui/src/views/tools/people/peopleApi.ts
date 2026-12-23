// The bot people editor's server side (tools/people.rs): people.ini (kinds of people, how
// common each trait is, what never goes together), the regulars' names and who has which.

import { get, post } from "../common/api";

export type Pair = { key: string; value: string };
export type Arch = { name: string; weight: number; letter: string; style: string; fixed: Pair[]; group: string };
export type Weight = { trait: string; weights: number[] };
export type Conflict = { a: Pair; b: Pair };
/** A named bot ([people]): the same person in every game. null: worked out as for anyone. sex: a man or
 *  a woman chosen for them ("man" / "woman"; "" or absent: automatic). */
export type Fixed = { name: string; arch: string; traits: Pair[]; aim: number | null; reflexes: number | null; aggression: number | null; teamwork: number | null; sex?: string; /** a voice pack id picked for them (voice= on the line), "" automatic */ voice?: string; /** whether they spam the mic (micspam= on the line): "never", "music", "sound", or "" by personality */ micspam?: string; other: string[] };
/** people.ini [sex]: a man or a woman chosen for any bot with that name (Bot people > Names) */
export type NameSex = { name: string; sex: string };
/** A hobby ([hobbies]): its id and how common (0-100, 10 usual). Hobbies are anyone's: they
 *  never decide who is a woman (gm_women and [names] do). */
export type Hobby = { id: string; weight: number; /** how common for some people: "region=uk:10 age=kid:0" (people.ini's third field) */ mods?: string };
/** hobbies: people.ini's [hobbies]; null/absent: the file has none and the game uses Loner-Strike's 16 */
export type People = { archetypes: Arch[]; weights: Weight[]; conflicts: Conflict[]; fixed?: Fixed[]; hobbies?: Hobby[] | null; sexes?: NameSex[] };
/** "man" / "woman" as the file has them <-> SexPick's "m" / "f" ("" automatic) */
export const sexPickOf = (sex?: string) => (sex === "woman" ? "f" : sex === "man" ? "m" : "");
export const sexOfPick = (v: string) => (v === "f" ? "woman" : v === "m" ? "man" : "");
export type Problem = { where: string; text: string; error: boolean };
export type Catalog = { traits: { key: string; values: string[] }[]; hobbies: string[]; builtinHobbies?: Hobby[]; /** every hobby Loner-Strike ships (its chat lines name them: a rename keeps the id) */ shippedHobbies?: string[]; letters: { letter: string; desc: string }[] };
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
  /** what the person calls hobbies in English chat (their botchat-user.ini [_hobby]) */
  hobbyWords?: Record<string, string>;
};

export type NameEdits = { renamed: [string, string][]; removed: string[]; added: string[] };
type Done = { ok?: boolean; message?: string; live?: boolean; status?: Status };
type Loaded = { people?: People; problems?: Problem[]; cancelled?: boolean };

export const peopleStatus = (signal?: AbortSignal) => get<Status>("/api/tools/people", signal);
export const checkPeople = (people: People, names: string[]) => post<{ problems?: Problem[]; who?: Who[] }>("/api/tools/people/check", { people, names });
/** What bots call a hobby in a bot language ("" takes theirs out) */
export type WordChange = { lang: string; hobby: string; word: string };
export type HobbyEdits = { words: WordChange[]; renamedHobbies: [string, string][]; removedHobbies: string[] };
export const NO_HOBBY_EDITS: HobbyEdits = { words: [], renamedHobbies: [], removedHobbies: [] };
/** takeNew: the people are Loner-Strike's, taken over the people.ini.new an update put beside (it goes) */
export const savePeople = (people: People | null, names: NameEdits, forget: string[], hobbies: HobbyEdits = NO_HOBBY_EDITS, takeNew = false) => post<Done>("/api/tools/people/save", { people, names, forget, ...hobbies, takeNew });
/** Loner-Strike's words for the hobbies in a bot language and the person's own */
export type HobbyWords = { lang: string; shipped: Record<string, string>; mine: Record<string, string>; langs: { code: string; shipped: boolean }[] };
export const hobbyWords = (lang: string, signal?: AbortSignal) => get<HobbyWords>(`/api/tools/people/hobby-words?lang=${encodeURIComponent(lang)}`, signal);
/** What names a hobby: kinds, pairs, named bots, chat lines and the person's words for it */
export type HobbyUses = {
  kinds: string[];
  pairs: { index: number; a: Pair; b: Pair }[];
  named: string[];
  chat: { shipped: Record<string, number>; mine: { lang: string; section: string; cond: string; text: string }[]; words: { lang: string; word: string }[] };
  /** Career's people written into it ("Vex (Ascension)") and bot friends' names */
  career?: string[];
  friends?: string[];
  /** one of Loner-Strike's own 16: the game keeps knowing it when it's taken out */
  builtin?: boolean;
};
export const hobbyUses = (id: string, people: People) => post<HobbyUses>("/api/tools/people/hobby-uses", { id, people });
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

// ---- Played with (people/played.rs): the bot regulars you've played with ----
/** A bot regular you've played with, and who they are now. from: "named" (their named bot), "played"
 *  (people_played.txt: as the game last played them), "game" (your last game, from before that file) or
 *  "name" (worked out from the name with people.ini now). sure: "played" (exact, at playedAt) or "name" */
export type PlayedRow = {
  name: string;
  arch: string;
  traits: Record<string, string>;
  hobbies: string[];
  aim: number;
  reflexes: number;
  aggression: number;
  teamwork: number;
  from: "named" | "played" | "game" | "name";
  sure: "played" | "name";
  /** when you last played them as that (unix seconds; 0 for "name") */
  playedAt: number;
  /** unix seconds (0: not known) */
  lastSeen: number;
  days: number;
  /** games together: a bot friend's, else the maps together the game counted */
  games: number | null;
  killedYou: number;
  youKilled: number;
  feeling: number | null;
  nickname: string;
  lastGame: { kills: number; deaths: number } | null;
  named: boolean;
  /** a bot friend's id: who they are is their card (Bot friends) */
  friend: string | null;
  /** Career players with this name: a career keeps its own people */
  career: string[];
  /** the named bot they become (or are), exactly as they are now */
  fixed: Fixed;
  /** the named bot they'd be as played (or as worked out): what Reset to as played puts back */
  asPlayed: Fixed;
};
export type PlayedView = { ok?: boolean; error?: string; game: boolean; memoryOn: boolean; lastGame: { map: string; mode: string; when: number } | null; room: number; bots: PlayedRow[] };
export const playedList = (signal?: AbortSignal) => get<PlayedView>("/api/tools/people/played", signal);
