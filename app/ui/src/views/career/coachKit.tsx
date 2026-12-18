// The coach's pieces, shared by Career's "Why you lost" page (WhyLost.tsx) and Play's match
// reviews (views/coach/Reviews.tsx): the three notes with their Replay moments, the round strip,
// and the coach's answer to "why?" for a round (career/coach.rs why). One look for both.
import { ON_THIS_COMPUTER } from "../../api";
import { useT } from "../../i18n";
import { BusyButton } from "../../ui";
import type { Note, Round } from "./types";
import { useReplay } from "./weekKit";
import "./week.css";

export type WhyReason = { key: string; args: Record<string, unknown> };
export type Why = { round: number; won: boolean; reasons: WhyReason[]; said: string | null };

const pinKind = (k: string) => (k === "cost" ? "bad" : k === "keep" ? "ok" : "tip");

/** The notes in the order a player wants them: what cost you, what to try, what to keep */
export const sortNotes = (notes: Note[]) => [...notes].sort((a, b) => ["cost", "try", "keep"].indexOf(a.kind) - ["cost", "try", "keep"].indexOf(b.kind));

/** Each round's first note (1-based round -> its text and kind), for the strip and the table */
export function notedRounds(notes: Note[], t: (k: string, v?: Record<string, string>) => string) {
  const noted = new Map<number, { text: string; kind: string; n: number }>();
  notes.forEach((x, i) => {
    for (const rn of x.rounds) if (!noted.has(rn)) noted.set(rn, { text: t(x.key, x.args as Record<string, string>), kind: x.kind, n: i + 1 });
  });
  return noted;
}

/** The coach's three notes: keep doing this, this cost you, try next time; each with its rounds
 *  and, when the game was recorded, a button to watch them in Replay */
export function CoachNotes({ notes, words, numbered }: { notes: Note[]; words?: (n: Note) => string; /** "Note 1"...: the round table points at them (Why you lost) */ numbered?: boolean }) {
  const { t } = useT("career");
  const replay = useReplay();
  return (
    <section className="wk-whyn">
      {notes.map((x, i) => (
        <div key={i} className={`wk-box wk-wn ${pinKind(x.kind)}`}>
          <h3>{numbered ? <span className="wk-wn-n">{t("week2.why.noteN", { n: i + 1 })}</span> : null}{t(`week2.why.kind.${x.kind}`)}</h3>
          <p>{words ? words(x) : t(x.key, x.args as Record<string, string>)}</p>
          {x.replay && ON_THIS_COMPUTER ? (
            <BusyButton className="wk-btn wk-small" busy={replay.opening(`w${i}`)} label={x.rounds.length ? t("week2.why.watchRounds", { count: x.rounds.length, rounds: x.rounds.join(", ") }) : t("result.watchReplay")} busyLabel={t("result.opening")} onClick={() => replay.open(`w${i}`, x.replay![0], x.replay![1])} />
          ) : (
            x.rounds.length > 0 && <p className="wk-sm wk-dim">{t("result.coachRounds", { rounds: x.rounds.join(", ") })}</p>
          )}
        </div>
      ))}
    </section>
  );
}

/** Every round as a strip: won, lost, a draw; underlined where the coach has a note. `half`: the
 *  round the sides swapped at (none in a Play game) */
export function RoundStrip({ log, noted, half, onPick, legend }: { log: Round[]; noted: Map<number, unknown>; half?: number; onPick?: (i: number) => void; /** what the underline means (Career: the coach has a note) */ legend?: string }) {
  const { t } = useT("career");
  return (
    <>
      <ol className="wk-rstrip career-rounds" style={{ gridTemplateColumns: `repeat(${log.length}, minmax(0, 1fr))` }}>
        {log.map((x, i) => {
          const label = t(x.w === 0 ? "week2.why.stripWon" : x.w === 1 ? "week2.why.stripLost" : "week2.why.stripDraw", { n: i + 1 }) + (noted.has(i + 1) ? t("week2.why.stripNote") : "");
          const cls = `career-round ${x.w === 0 ? "w us" : x.w === 1 ? "l them" : "d draw"}${noted.has(i + 1) ? " c" : ""}${half !== undefined && i === half ? " second-half" : ""}`;
          return (
            <li key={i} className={cls} title={label} aria-label={label}>
              {onPick ? <button type="button" className="wk-strip-btn" aria-label={label} onClick={() => onPick(i)}>{i + 1}</button> : i + 1}
            </li>
          );
        })}
      </ol>
      <p className="wk-sm wk-dim wk-legend">
        <i className="wk-lgd w" /> {t("week2.why.legendWon")} <i className="wk-lgd l" /> {t("week2.why.legendLost")} <span className="wk-u">{t("week2.why.legendUnder")}</span>{legend ?? t("week2.why.legendNote")}
      </p>
    </>
  );
}

/** One of the coach's reasons in words (why.* keys), "you" said as the page says it */
export function useWhyWords() {
  const { t } = useT("career");
  return (w: WhyReason) => {
    const a = { ...w.args } as Record<string, string | number | boolean>;
    if (w.key === "why.ended") a.why = t(`result.why.${String(w.args.why ?? "")}`);
    // (seconds as people say them, not a float's last digits)
    if (typeof a.t === "number") a.t = Math.round(a.t * 10) / 10;
    // (who opens a line is "You"; inside one, "you")
    for (const k of ["by", "of", "who"]) if (typeof a[k] === "string" && a[k] === "you") a[k] = t(k === "of" ? "lineup.youMid" : "lineup.you");
    return t(w.key, a as Record<string, string | number>);
  };
}

/** The coach's answer to "why?" for a round: the reasons, and AI Conversation's words when it's up */
export function WhyAnswer({ ans }: { ans: Why }) {
  const { t } = useT("career");
  const words = useWhyWords();
  return (
    <div className="career-why-answer" aria-live="polite">
      <b>{t(ans.won ? "why.titleWon" : "why.titleLost", { n: ans.round + 1 })}</b>
      {ans.said && <span className="career-why-said"> &ldquo;{ans.said}&rdquo;</span>}
      <ul>{ans.reasons.map((w, k) => <li key={k}>{words(w)}</li>)}</ul>
    </div>
  );
}
