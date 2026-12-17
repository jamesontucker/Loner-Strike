// Plain words for Bot chat: what a section is for, and what each condition of a line means
// (docs/bot-chat-style.md "The format"; botchat.rs FACTS).

import { fmtLanguage, fmtList, hasText, tr, type Vars } from "../../../i18n";
import { archLabel, hobbyLabel, TRAIT_WORDS, word } from "../people/words";
import type { Token } from "./botchatApi";
export const tc = (k: string, v?: Vars) => tr(k, v, "chatlines");

const firstUp = (s: string) => (s ? s[0].toUpperCase() + s.slice(1) : s);

/** A section's name on the page: Loner-Strike's words for the common ones, else its name made
 *  readable ("r_money_rich" -> "Answer: money rich") */
export function sectionLabel(name: string): string {
  if (hasText(`chatlines:section.${name}`)) return tc(`section.${name}`);
  const m = /^(r|t)_(.+)$/.exec(name);
  if (m) return tc(`sectionPrefix.${m[1]}`, { rest: m[2].replace(/_/g, " ") });
  return firstUp(name.replace(/_/g, " "));
}

/** The list a section goes under: its file heading ("kills"), else by its name */
export function sectionGroup(name: string, group: string): string {
  if (group) return firstUp(group);
  if (/^r_/.test(name)) return tc("group.r");
  if (/^t_/.test(name)) return tc("group.t");
  if (/^jbw?_/.test(name)) return tc("group.jb");
  if (/^locker_/.test(name)) return tc("group.locker");
  if (/^memory_/.test(name)) return tc("group.memory");
  if (/^friend_/.test(name)) return tc("group.friend");
  return tc("group.other");
}

const valueWord = (v: string) => (hasText(`chatlines:value.${v}`) ? tc(`value.${v}`) : word(v));
export const factLabel = (key: string) => (hasText(`chatlines:fact.${key}`) ? tc(`fact.${key}`) : key);

export type Ctx = { letters: { letter: string; desc: string }[]; hobbyWords?: Record<string, string> };

/** One condition in plain words */
export function explain(t: Token, ctx: Ctx): string {
  const neg = t.op === "!=";
  switch (t.kind) {
    case "any":
      return tc("say.any");
    case "option":
      if (t.key === "odds" || t.key === "cd") return tc(`say.${t.key}`, { value: t.value });
      if (t.key === "once" && (t.value === "map" || t.value === "session")) return tc(`say.once_${t.value}`);
      if (t.key === "set") {
        const [name, secs] = t.value.split("/");
        return tc("say.set", { name, secs: secs || "120" });
      }
      return tc("say.bad", { value: `!${t.key}=${t.value}` });
    case "letters": {
      const parts: string[] = [];
      if (t.letters) {
        const list = [...t.letters].map((l) => ctx.letters.find((x) => x.letter === l)?.desc ?? l);
        parts.push(tc("say.letters", { list: fmtList(list, "unit") }));
      }
      for (const m of t.moods) parts.push(tc(`say.mood_${m}`));
      return parts.join("; ");
    }
    case "fact": {
      const k = t.key;
      if (TRAIT_WORDS()[k]) return tc("say.trait", { what: TRAIT_WORDS()[k].label, op: tc(`op.${t.op}`), value: word(t.value) });
      if (k === "arch") return tc(neg ? "say.archNot" : "say.arch", { value: archLabel(t.value) });
      if (k === "hobby") return tc(neg ? "say.hobbyNot" : "say.hobby", { value: hobbyLabel(t.value, ctx.hobbyWords) });
      if (k === "sex") return tc(`say.sex${neg ? "Not" : ""}${t.value === "woman" ? "Woman" : "Man"}`);
      if (k === "lang") return tc(neg ? "say.langNot" : "say.lang", { value: fmtLanguage(t.value) });
      if (k === "phase") return neg ? tc("say.phaseNot", { value: valueWord(t.value) }) : hasText(`chatlines:say.phase_${t.value}`) ? tc(`say.phase_${t.value}`) : tc("say.bad", { value: `${k}=${t.value}` });
      if (k === "map" || k === "mode" || k === "flag") return tc(`say.${k}${neg ? "Not" : ""}`, { value: t.value });
      if (["round", "team", "time", "other", "mkind"].includes(k)) return tc(neg ? "say.wordsNot" : "say.words", { what: factLabel(k), value: valueWord(t.value) });
      if (hasText(`chatlines:fact.${k}`)) return tc("say.number", { what: factLabel(k), op: tc(`numOp.${t.op}`), value: t.value });
      return tc("say.bad", { value: `${k}${t.op}${t.value}` });
    }
    default:
      return tc("say.bad", { value: t.value || t.letters });
  }
}

/** Every condition of a line, in plain words ("anyone" for none) */
export function explainAll(tokens: Token[], ctx: Ctx): string[] {
  const out = tokens.map((t) => explain(t, ctx)).filter(Boolean);
  return out.length ? out : [tc("say.any")];
}
