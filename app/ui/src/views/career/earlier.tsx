// Past seasons' Locker room (archive.rs, soak S-02/S-03): the Career's replies carry this season's
// lines only, and a log reads the seasons before when asked, newest first, one at a time. What's
// read stays for as long as the app is open, so every log of that career shows it.
import { useState } from "react";
import { getJson } from "../../api";
import { useT, type T } from "../../i18n";
import { BusyButton, useToast } from "../../ui";
import { rivalWords } from "./rivalWords";
import { failed, type ArchiveLine, type Fail, type Message, type View } from "./types";

/** a line from a past season, with the season it's from */
export type Older = Message & { from: string };

type Season = { key: string; season: string; year: number; earlier: boolean; messages: Message[] };

const read = new Map<string, Season>();
/** seasons whose file isn't there or doesn't read (the app said so): passed over, so the older ones
 *  still open (STAB-C4) */
const missing = new Set<string>();
/** a career and one of its seasons: by its id and its start too, since an id comes back once its
 *  career is deleted (fresh_id), and another career's Locker room must never show (STAB-C5) */
const at = (c: { id: string; created?: number }, key: string) => `${c.id}|${c.created ?? 0}|${key}`;

/** The season's name as the page writes it: "Fall 2005" (or "Fall 2005 and before", an older save's) */
export function seasonName(t: T, s: { season: string; year: number; earlier?: boolean }) {
  const name = `${t(`seasons.${s.season.toLowerCase()}`)} ${s.year}`;
  return s.earlier ? t("locker.andBefore", { season: name }) : name;
}

/** The past seasons read so far and the next one to read (the newest not read yet) */
export function useEarlier(view: View) {
  const { t } = useT("career");
  const toast = useToast();
  const c = view.career;
  const index: ArchiveLine[] = view.archive ?? [];
  const [, setTick] = useState(0);
  const [busy, setBusy] = useState(false);
  const me = c as { id: string; created?: number };
  const got = index.map((x) => read.get(at(me, x.key))).filter((s): s is Season => !!s);
  const next = [...index].reverse().find((x) => !read.has(at(me, x.key)) && !missing.has(at(me, x.key)));
  // oldest first, each line with its season's name; a rival's words picked as they are this season
  const older: Older[] = got.flatMap((s) => {
    const words = rivalWords({ ...view, career: { ...c, messages: s.messages, events: [] } }).career.messages;
    return words.map((m) => ({ ...m, from: seasonName(t, s) }));
  });
  const load = async () => {
    if (!next || busy) return;
    setBusy(true);
    try {
      let reached = true;
      const r = await getJson<Season | Fail>(`/api/career/${encodeURIComponent(c.id)}/archive/${encodeURIComponent(next.key)}`).catch(() => {
        reached = false;
        return { ok: false as const, error: t("errors.unreachable") };
      });
      if (failed(r)) {
        // (the app answered: that season's file isn't there, said once; the button goes on to the one before)
        if (reached) {
          missing.add(at(me, next.key));
          setTick((x) => x + 1);
        }
        return toast(r.error, true);
      }
      read.set(at(me, next.key), r);
      setTick((x) => x + 1);
    } finally {
      setBusy(false);
    }
  };
  /** that season read in (or known missing): Past seasons' link stops reading there */
  const has = (key: string) => read.has(at(me, key)) || missing.has(at(me, key));
  return { older, next, load, busy, has };
}

/** The button at the top of a log: the season before the ones shown */
export function EarlierButton({ e }: { e: ReturnType<typeof useEarlier> }) {
  const { t } = useT("career");
  if (!e.next) return null;
  return (
    <p className="career-irc-earlier">
      <BusyButton className="link inline" busy={e.busy} label={t("locker.earlier", { season: seasonName(t, e.next) })} busyLabel={t("locker.loading")} onClick={() => void e.load()} />
    </p>
  );
}

/** A log's lines for one channel: the past seasons read (with a line where each starts), then this
 *  season's */
export function withEarlier<M extends Message>(older: Older[], chan: string, now: M[], thisSeason: string): ({ kind: "line"; m: M | Older } | { kind: "season"; name: string })[] {
  const out: ({ kind: "line"; m: M | Older } | { kind: "season"; name: string })[] = [];
  let was = "";
  for (const m of older.filter((x) => x.chan === chan)) {
    if (m.from !== was) out.push({ kind: "season", name: (was = m.from) });
    out.push({ kind: "line", m });
  }
  if (was && now.length) out.push({ kind: "season", name: thisSeason });
  for (const m of now) out.push({ kind: "line", m });
  return out;
}

/** A small view's last #clan lines (match night's console, the Week's chat): this season's, and
 *  at a season's start the ones before it (archive.rs recent), with a line where each season
 *  starts, so a new season doesn't open on an empty channel. `count` lines at most. */
export function recentClan(view: View, t: T, count: number, keep: (m: Message) => boolean = () => true): ({ kind: "line"; m: Message } | { kind: "season"; name: string })[] {
  const c = view.career;
  const now = c.messages.filter((m) => m.chan === "#clan" && keep(m)).slice(-count);
  const before = now.length < count ? (view.recent ?? []).filter((m) => m.chan === "#clan" && keep(m)).slice(-(count - now.length)) : [];
  const out: ({ kind: "line"; m: Message } | { kind: "season"; name: string })[] = [];
  let was = "";
  for (const m of before) {
    const name = seasonName(t, m);
    if (name !== was) out.push({ kind: "season", name: (was = name) });
    out.push({ kind: "line", m });
  }
  if (before.length && now.length) out.push({ kind: "season", name: seasonName(t, { season: c.season, year: c.year }) });
  for (const m of now) out.push({ kind: "line", m });
  return out;
}
