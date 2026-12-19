// The other clan's best after a match (story.rs rival_word: rivalTaunt when they won, rivalSalty
// when they lost) said the same lines every time, for every rival, and the same answers came back
// (r5 V-007). Their words come in more than one version (career.json events.<id>.v1, .v2 …, each
// with the same two answers: a rematch, or a dig), picked per exchange by who and which night it
// was, and never the same as one of the last few in that channel. Saves from before the clan
// argument (it names your clan) get your clan's name, not a raw {{clan}}.
import { hasOwnText } from "../../i18n";
import type { Event, Message, View } from "./types";

const IDS = ["rivalTaunt", "rivalSalty"];
// (with its version already picked, too: a page that hands the view back keeps it)
const KEY = /^events\.(rivalTaunt|rivalSalty)\.(?:v(\d)\.)?(say\.\d+|choices\.\d+\.(?:label|reply))$/;

const hash = (s: string) => {
  let h = 2166136261;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 16777619);
  return h >>> 0;
};

/** A taunt from a clan that lost (saves from before rivalSalty, U-021: "8-13. bring a pillow" from
 *  the losers) reads as the salt it is now. */
const saltyOf = (id: string, args: Record<string, unknown> | undefined) => (id === "rivalTaunt" && args?.result === "lost" ? "rivalSalty" : id);

/** How many versions an event's words have in the current language (the first is events.<id> itself). */
function versions(id: string): number {
  let n = 1;
  while (n < 10 && hasOwnText(`career:events.${id}.v${n}.say.0`)) n++;
  return n;
}

/** The career with each rival exchange's words picked (and {{clan}} filled in old saves). */
export function rivalWords(view: View): View {
  const c = view.career;
  const clan = c.clan.name.toLowerCase();
  const counts = Object.fromEntries(IDS.map((id) => [id, versions(id)]));
  // each exchange (who, night, event) in message order, per channel: its version
  const picked = new Map<string, number>();
  const recent = new Map<string, number[]>();
  const pick = (id: string, chan: string, who: string, night: string, already?: number) => {
    const at = `${id}|${who}|${night}`;
    const had = picked.get(at);
    if (had !== undefined) return had;
    if (already !== undefined) {
      picked.set(at, already);
      recent.set(`${chan}|${id}`, [...(recent.get(`${chan}|${id}`) ?? []), already]);
      return already;
    }
    const n = counts[id] ?? 1;
    const last = recent.get(`${chan}|${id}`) ?? [];
    let v = hash(`${who}|${night}`) % n;
    for (let i = 0; i < n && last.slice(-(n - 1)).includes(v); i++) v = (v + 1) % n;
    picked.set(at, v);
    recent.set(`${chan}|${id}`, [...last, v]);
    return v;
  };
  const askerOf = new Map<string, string>(); // (the rival who asked, for the lines "you" said back)
  let changed = false;
  const messages = c.messages.map((m): Message => {
    const k = KEY.exec(m.key);
    if (!k) return m;
    const [, asked, had, rest] = k;
    const id = saltyOf(asked, m.args);
    if (m.who !== "you") askerOf.set(`${id}|${m.chan}|${m.night}`, m.who);
    const who = m.who === "you" ? askerOf.get(`${id}|${m.chan}|${m.night}`) ?? m.who : m.who;
    const v = pick(id, m.chan, who, m.night, had === undefined ? undefined : Number(had));
    const args = m.args?.clan === undefined ? { ...m.args, clan } : m.args;
    const key = v > 0 && hasOwnText(`career:events.${id}.v${v}.${rest}`) ? `events.${id}.v${v}.${rest}` : `events.${id}.${rest}`;
    if (key === m.key && args === m.args) return m;
    changed = true;
    return { ...m, key, args };
  });
  const events = c.events.map((e): Event => {
    if (!IDS.includes(e.id)) return e;
    const id = saltyOf(e.id, e.args);
    const v = pick(id, e.chan, e.who, e.night);
    const args = e.args?.clan === undefined ? { ...e.args, clan } : e.args;
    const textKey = v > 0 ? `events.${id}.v${v}` : id !== e.id ? `events.${id}` : undefined;
    if (!textKey && args === e.args) return e;
    changed = true;
    return { ...e, args, textKey };
  });
  return changed ? { ...view, career: { ...c, messages, events } } : view;
}
