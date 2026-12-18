// Bot chat's server side (tools/botchat.rs): the lines bots say (Loner-Strike's, read only) and the
// person's own (botchat-user.ini, one per language: lines, shipped lines turned off, hobby words).

import { get, post } from "../common/api";

export type ShippedLine = { cond: string; text: string; file: string; n: number };
export type Section = { name: string; group: string; note: string; lines: ShippedLine[]; english: number };
export type MyLine = { section: string; cond: string; text: string };
/** a shipped line turned off ("cond|text"), or "" for every shipped line of the section */
export type Off = { section: string; line: string };
export type Word = { hobby: string; word: string };
export type Mine = { lines: MyLine[]; off: Off[]; words: Word[] };
export type Problem = { where: string; text: string; error: boolean };
export type Fact = { key: string; group: "who" | "moment" | "other"; type: "trait" | "words" | "number" | "kind" | "hobby" | "text" | "mode" | "lang"; values: string[] };
export type Token = { kind: "any" | "letters" | "fact" | "option" | "bad"; key: string; op: string; value: string; group: string; letters: string; moods: string };

export type Status = {
  game: string;
  lang: string;
  langs: { code: string; shipped: boolean; mine: boolean }[];
  sections: Section[];
  mine: Mine;
  problems: Problem[];
  hobbies: string[];
  hobbyWords: Record<string, string>;
  kinds: { name: string; letter: string }[];
  letters: { letter: string; desc: string }[];
  /** modes.ini: each mode's id and its menu name */
  modes: { id: string; name: string }[];
  facts: Fact[];
  placeholders: string[];
  samples: number;
  canRestore: boolean;
  limits: { cond: number; line: number; text: number; sections: number; candidates: number };
};

export type Preview = {
  of: number;
  fit: { name: string; arch: string; hobbies: string[]; woman: boolean }[];
  waits: Token[];
  examples: { name: string; arch: string; says: string }[];
  team: boolean;
  reply: string | null;
  choices: boolean;
};
export type Checked = { problems?: Problem[]; line?: { problems: Problem[]; tokens: Token[]; preview: Preview }; error?: string };
type Done = { ok?: boolean; message?: string; live?: boolean; status?: Status };

export const chatStatus = (lang: string, signal?: AbortSignal) => get<Status>(`/api/tools/botchat?lang=${encodeURIComponent(lang)}`, signal);
export const checkChat = (lang: string, mine: Mine, line?: MyLine) => post<Checked>("/api/tools/botchat/check", { lang, mine, line });
export const saveChat = (lang: string, mine: Mine) => post<Done>("/api/tools/botchat/save", { lang, mine });
export const restoreChat = (lang: string) => post<Done>("/api/tools/botchat/restore", { lang });

/** A condition word as the game reads it (botchat.rs tokens) */
export function tokens(cond: string): Token[] {
  return cond
    .split(/\s+/)
    .filter(Boolean)
    .map((t) => {
      const tok: Token = { kind: "bad", key: "", op: "", value: "", group: "", letters: "", moods: "" };
      if (t.startsWith("!")) {
        const [k, ...v] = t.slice(1).split("=");
        return { ...tok, kind: "option", key: k, op: "=", value: v.join("=") };
      }
      if (t === "*") return { ...tok, kind: "any" };
      const m = /^(.+?)(>=|<=|!=|=|<|>)(.*)$/.exec(t);
      if (m && m[1].length > 0) return { ...tok, kind: "fact", key: m[1], op: m[2], value: m[3] };
      return { ...tok, kind: "letters", letters: [...t].filter((c) => !"-+^=".includes(c)).join(""), moods: [...t].filter((c) => "-+^=".includes(c)).join("") };
    });
}

/** A token as the line's conditions write it */
export function tokenText(t: Token): string {
  if (t.kind === "any") return "*";
  if (t.kind === "option") return `!${t.key}=${t.value}`;
  if (t.kind === "fact") return `${t.key}${t.op}${t.value}`;
  return `${t.letters}${t.moods}`;
}
