// The map's built-in playbook (tools/tactics.rs builtin): its plans by round type, and copying them into the
// person's own (then theirs to change). Nothing here changes the built-in book itself.

import { swapIfNames } from "./plans";
import { cleanName, clone, plainName, type Book, type BookSet, type Builtin, type Doc, type Plan, type Plays, type Side, type Slot } from "./tacticsApi";

export const SLOTS: Slot[] = ["pistol", "won", "lost", "gun", "slump", "last"];

/** The side a plan's or book's side word plays (the brain's TeamWord: a mode's own word too), else none. */
export function sideOf(w: string): Side | null {
  const s = w.toLowerCase();
  if (["t", "hiders", "prisoners"].includes(s)) return "t";
  if (["ct", "defenders", "guards", "seekers", "builders", "humans"].includes(s)) return "ct";
  return null;
}

/**
 * What each side's bots play on the map with these plans, once saved (the brain's ReadFile, a side at a time; the
 * server's `plays` for the saved file): a side with plans or a playbook of one's own plays those; a side with none
 * plays the built-in plans when they'd play (`offers`), unless one's own plans replace both sides.
 */
export function playsOf(d: Pick<Doc, "plans" | "books" | "replace">, b: Builtin): Record<Side, Plays> {
  const any = d.plans.length > 0 || d.books.length > 0;
  const own = (s: Side) => d.plans.some((p) => sideOf(p.side) === s) || d.books.some((x) => sideOf(x.side) === s);
  const one = (s: Side): Plays => (b.plansOff ? "none" : own(s) ? "own" : b.offers?.[s] && !(any && d.replace === "both") ? "builtin" : "none");
  return { t: one("t"), ct: one("ct") };
}

/** A plan's `if` lines' plan names ("if contact at=.. name=B rush"). */
const ifNames = (p: Plan) => p.lines.map((l) => /^if\b.*? name=(.+)$/.exec(l)?.[1].trim()).filter((n): n is string => !!n);
/** The plans a plan can hand over to: its finishes, its "else", its `if` calls. */
export const followUpsOf = (p: Plan) => [...p.finish, p.otherwise, ...ifNames(p)].filter(Boolean);

/** A side's plans by the round types its playbook puts them in (in the book's order, each once a type), then the
 *  ones only called during a round ("more"). */
export function groupsOf(plans: Plan[], book: Book | undefined): { slot: Slot | "more"; plans: Plan[] }[] {
  const byName = (n: string) => plans.find((p) => plainName(p.name) === plainName(n));
  const seen = new Set<Plan>();
  const out: { slot: Slot | "more"; plans: Plan[] }[] = [];
  for (const slot of SLOTS) {
    const list: Plan[] = [];
    for (const l of book?.lines ?? []) {
      const p = l.slot === slot && l.plan ? byName(l.plan) : undefined;
      if (p && !list.includes(p)) list.push(p);
    }
    list.forEach((p) => seen.add(p));
    if (list.length) out.push({ slot, plans: list });
  }
  const more = plans.filter((p) => !seen.has(p));
  if (more.length) out.push({ slot: "more", plans: more });
  return out;
}

/** The round types a plan is in. */
export const slotsOf = (p: Plan, book: Book | undefined) => SLOTS.filter((s) => book?.lines.some((l) => l.slot === s && plainName(l.plan) === plainName(p.name)));

/** A name for a copy no other plan of the side has, `max` bytes at most ("Name 2", "Name 3"...). */
function freeCopyName(taken: (n: string) => boolean, want: string, max: number): string {
  if (!taken(want)) return want;
  for (let k = 2; ; k++) {
    const tail = ` ${k}`;
    const name = cleanName(want, max - tail.length).trim() + tail;
    if (!taken(name)) return name;
  }
}
/** (keys in one order: a plan read back from the file has its settings as the file wrote them) */
const canon = (v: unknown): unknown => (Array.isArray(v) ? v.map(canon) : v && typeof v === "object" ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, canon((v as Record<string, unknown>)[k])])) : v);
const sameBut = (a: Plan, b: Plan) => JSON.stringify(canon({ ...a, name: "" })) === JSON.stringify(canon({ ...b, name: "" }));

export type Copied = {
  doc: Doc;
  /** the own plan the first asked-for one is now (to open) */
  first: string | null;
  added: number;
  /** plans already among one's own, the very same: not added again */
  already: number;
  /** plans or book lines left out: the map's file had no room */
  full: boolean;
};

/**
 * Built-in plans into one's own: `names` (null: the side's every plan and its whole playbook) with what they hand
 * over to (finishes, "else", `if` calls), every setting and line as the book has them. A name one's own already has
 * gets a number, and the copies' follow-ups and book lines follow it; the very same plan copied before isn't added
 * again. The book lines that name them come too when the side's playbook is in use, or the side has no plans of its
 * own yet (then it starts out as the built-in one); a side whose own plans go without a playbook keeps it so (a
 * playbook would leave those plans out of the rounds it fills).
 */
export function copyIn(d: Doc, from: BookSet, side: Side, names: string[] | null, limits: { plans: number; book: number; name: number }): Copied {
  const src = from.plans.filter((p) => p.side === side);
  const find = (n: string) => src.find((p) => plainName(p.name) === plainName(n));
  // what to copy: the asked-for ones and everything they can hand over to
  const want = new Set<Plan>();
  const queue = (names ?? src.map((p) => p.name)).map(find).filter((p): p is Plan => !!p);
  while (queue.length) {
    const p = queue.shift()!;
    if (want.has(p)) continue;
    want.add(p);
    followUpsOf(p).forEach((n) => {
      const q = find(n);
      if (q && !want.has(q)) queue.push(q);
    });
  }
  const mine = d.plans.filter((p) => p.side === side);
  const hadOwn = mine.length > 0;
  const added: Plan[] = [];
  const to = new Map<string, string>();
  let already = 0;
  let full = false;
  for (const p of src.filter((x) => want.has(x))) {
    const same = mine.find((q) => plainName(q.name) === plainName(p.name));
    if (same && sameBut(same, p)) {
      to.set(plainName(p.name), same.name);
      already++;
      continue;
    }
    if (d.plans.length + added.length >= limits.plans) {
      full = true;
      continue;
    }
    const taken = (n: string) => [...mine, ...added].some((q) => plainName(q.name) === plainName(n));
    const name = freeCopyName(taken, p.name, limits.name);
    to.set(plainName(p.name), name);
    added.push({ ...clone(p), name });
  }
  const swap = (n: string) => to.get(plainName(n)) ?? n;
  const copies = added.map((p) => ({ ...p, finish: p.finish.map(swap), otherwise: swap(p.otherwise), lines: swapIfNames(p.lines, swap) }));
  // the playbook's lines that name them (all of it, normal-play rounds too, for the whole side)
  let books = d.books;
  const book = from.books.find((b) => b.side === side);
  const own = d.books.find((b) => b.side === side);
  if (book && ((own && own.lines.length > 0) || !hadOwn)) {
    const asked = new Set((names ?? []).map(find).filter(Boolean));
    const lines = book.lines.filter((l) => (names === null ? !l.plan || to.has(plainName(l.plan)) : asked.has(find(l.plan)) && to.has(plainName(l.plan))));
    const have = own?.lines ?? [];
    // (less the lines one's own book has already, each once: copied again, nothing comes twice)
    const used = new Set<number>();
    const fresh = lines
      .map((l) => ({ slot: l.slot, plan: l.plan ? swap(l.plan) : "" }))
      .filter((l) => {
        const i = have.findIndex((h, j) => !used.has(j) && h.slot === l.slot && plainName(h.plan) === plainName(l.plan));
        if (i < 0) return true;
        used.add(i);
        return false;
      });
    const room = Math.max(0, limits.book - have.length);
    if (fresh.length > room) full = true;
    if (fresh.length && room) {
      const all = [...have, ...fresh.slice(0, room)];
      // (in the slots' order, a slot's lines as they were: gun rounds "in order" keep theirs)
      const sorted = all.map((l, i) => ({ l, i })).sort((a, b) => SLOTS.indexOf(a.l.slot) - SLOTS.indexOf(b.l.slot) || a.i - b.i).map((x) => x.l);
      books = [...d.books.filter((b) => b.side !== side), { side, order: have.length ? own!.order : book.order, lines: sorted }];
    }
  }
  const head = names?.[0] ?? src.find((p) => want.has(p))?.name;
  return { doc: { ...d, plans: [...d.plans, ...copies], books }, first: head && to.has(plainName(head)) ? to.get(plainName(head))! : null, added: copies.length, already, full };
}
