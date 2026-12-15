// A mode's player-facing text in other languages (2.0): which node settings are text players
// read, the languages the game can show, and the texts a graph has. The app's side is
// tools/studio/texts.rs (TRANSLATABLE, LANGS); a test there keeps these lists the same.

import { nodeDef } from "./registry";
import { LANGUAGES } from "../../../i18n";
import type { Graph } from "./schema";

/** node type -> its text settings with the most characters each takes */
export const TRANSLATABLE: Record<string, [string, number][]> = {
  "msg.broadcast": [["text", 100]],
  "msg.hud": [["text", 100]],
  "msg.chat": [["text", 120]],
  "msg.team_chat": [["text", 100]],
  "msg.big_hud": [["text", 100]],
  "msg.color_chat": [["tag", 24], ["text", 120]],
  "msg.menu": [["title", 40], ["o1", 40], ["o2", 40], ["o3", 40], ["o4", 40]],
  "msg.info_window": [["title", 40], ["text", 900]],
  "timer.countdown": [["text", 60]],
  "npc.say": [["speaker", 31], ["text", 120]],
  "npc.choose": [["speaker", 31], ["text", 120], ["o1", 40], ["o2", 40], ["o3", 40], ["o4", 40], ["o5", 40], ["o6", 40]],
  "game.start_vote": [["question", 60], ["o1", 30], ["o2", 30], ["o3", 30], ["o4", 30], ["o5", 30], ["o6", 30], ["o7", 30], ["o8", 30]],
  "player.kick": [["reason", 60]],
};

/** R-062: node type -> the most bytes (UTF-8) each text setting can show in the game, as the
 *  plugin's buffers count them (texts.rs BYTES has why each is what it is). A letter of Russian
 *  takes 2 bytes, of Chinese 3, so those fit fewer letters than English. */
export const BYTES: Record<string, [string, number][]> = {
  "msg.broadcast": [["text", 127]],
  "msg.hud": [["text", 127]],
  "msg.chat": [["text", 170]],
  "msg.team_chat": [["text", 170]],
  "msg.big_hud": [["text", 127]],
  "msg.color_chat": [["tag", 47], ["text", 140]],
  "msg.menu": [["title", 100], ["o1", 100], ["o2", 100], ["o3", 100], ["o4", 100]],
  "msg.info_window": [["title", 63], ["text", 1023]],
  "timer.countdown": [["text", 470]],
  "npc.say": [["speaker", 31], ["text", 150]],
  "npc.choose": [["speaker", 31], ["text", 150], ["o1", 41], ["o2", 41], ["o3", 41], ["o4", 41], ["o5", 41], ["o6", 41]],
  "game.start_vote": [["question", 120], ["o1", 40], ["o2", 40], ["o3", 40], ["o4", 40], ["o5", 40], ["o6", 40], ["o7", 40], ["o8", 40]],
  "player.kick": [["reason", 180]],
};

/** The languages the game can show, as AMX Mod X codes (the Server language list, without English). */
export const GAME_LANGS = ["ru", "ua", "pl", "de", "es", "bp", "tr", "lv", "cn", "ro", "bg", "sr", "hr", "cz", "sk", "hu", "lt", "fr", "it", "pt", "kz", "az", "uz", "vi", "id", "mn", "gr", "nl", "sv", "fi", "et", "be", "tl", "ms", "tw", "jp", "ko"];

export type Translations = Record<string, Record<string, string>>;

/** One text players read: the English, the most letters and bytes it can be (the smallest of
 *  the places it shows), and the nodes and settings that show it. */
export type TextUse = { text: string; max: number; bytes: number; where: { node: string; param: string }[] };

/** The graph's texts players read (each English text once), in graph order. Inputs with a wire
 *  into them show what's wired, so they're left out. */
export function textsIn(g: Graph): TextUse[] {
  const out: TextUse[] = [];
  // (every graph's nodes are in g.nodes: event graphs, Functions and Macros name theirs)
  for (const n of g.nodes) {
    const params = TRANSLATABLE[n.type];
    if (!params) continue;
    const def = nodeDef(n.type);
    for (const [p, max] of params) {
      if (g.edges.some((e) => e.to.node === n.id && e.to.pin === p)) continue;
      const v = n.params[p] ?? def?.params.find((d) => d.id === p)?.default;
      const text = typeof v === "string" ? v : "";
      if (!text.trim()) continue;
      const bytes = BYTES[n.type]?.find(([b]) => b === p)?.[1] ?? max;
      const had = out.find((u) => u.text === text);
      if (had) {
        had.where.push({ node: n.id, param: p });
        had.max = Math.min(had.max, max);
        had.bytes = Math.min(had.bytes, bytes);
      } else out.push({ text, max, bytes, where: [{ node: n.id, param: p }] });
    }
  }
  return out;
}

/** A language's name for the picker, by its AMX Mod X code ("de" -> "Deutsch (German)"). */
export function langName(code: string): string {
  for (const [app, meta] of Object.entries(LANGUAGES)) {
    if ((meta.amxx ?? app.split("-")[0]).toLowerCase() === code) return meta.name === meta.english ? meta.name : `${meta.name} (${meta.english})`;
  }
  return code;
}

/** UTF-8 bytes of a text, as the game's buffers count them. */
export const utf8Bytes = (s: string) => new TextEncoder().encode(s).length;

/** A translation as it can play: one line, no quotes, carets or backslashes, at most `max`
 *  letters and `bytes` bytes, cut at a whole letter (R-062: the game cuts in bytes). */
export const cleanTranslation = (s: string, max: number, bytes = Infinity) => {
  let used = 0;
  const out: string[] = [];
  for (const c of Array.from(s.replace(/[\u0000-\u001f\u007f"^\\]/g, "")).slice(0, max)) {
    used += utf8Bytes(c);
    if (used > bytes) break;
    out.push(c);
  }
  return out.join("");
};
