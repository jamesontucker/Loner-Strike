// After the night with the coach (mockup v5 13-coach-after): why you lost (or how you won),
// the coach's three notes with their rounds, then every round: side, score, how it ended, the
// first death, the coach's note, and the coach's answer to "why?" for any round.
import { Fragment, useEffect, useState } from "react";
import { postJson, useActions } from "../../api";
import { fmtDate, useT } from "../../i18n";
import { BusyButton, useToast } from "../../ui";
import { CoachNotes, notedRounds, RoundStrip, sortNotes, WhyAnswer, type Why } from "./coachKit";
import { gk } from "./parts";
import { Board } from "./ResultPage";
import type { TabProps } from "./tabProps";
import { failed, type Career as CareerData, type Night, type Outcome } from "./types";
import { clanName, outcomeOf, picked, roundName } from "./weekKit";
import "./week.css";
import { useCareerMenu } from "./careerMenu";
import { nightKind } from "./more/leagueKit";

export default function WhyLost({ view, openTab }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const done = c.nights.filter((n) => n.state === "done" && n.result && n.result.log.length > 0);
  const [id] = useState(() => picked("why"));
  const n = done.find((d) => d.id === id) ?? [...done].reverse().find((d) => outcomeOf(d.result!) === "lost") ?? done[done.length - 1];
  const [filter, setFilter] = useState<"all" | "cost" | "calls">("all");
  // (the breadcrumb follows the result: How you won, Why you lost, How it went)
  const shownOutcome = n?.result ? outcomeOf(n.result) : undefined;
  useEffect(() => useCareerMenu.getState().set({ whyOutcome: shownOutcome }), [shownOutcome]);
  if (!n || !n.result) return <p className="panel muted">{t("result.none")}</p>;
  const r = n.result;
  const vs = clanName(c, n.vs);
  const out = outcomeOf(r);
  const notes = sortNotes(r.coach ?? []);
  const noted = notedRounds(notes, t);
  const name = (id: string) => (id === "you" ? t("lineup.you") : c.players.find((p) => p.id === id)?.name ?? id);
  const ourSide = (i: number) => {
    const x = r.log[i];
    return (x.w === 0 && x.side === "T") || (x.w === 1 && x.side === "CT") ? "T" : (x.w === 0 && x.side === "CT") || (x.w === 1 && x.side === "T") ? "CT" : "";
  };
  const first = (i: number) => (r.kills ?? []).filter((k) => k.round === i).sort((a, b) => a.t - b.t)[0];
  const clock = (s: number) => `${Math.floor(s / 60)}:${String(Math.round(s % 60)).padStart(2, "0")}`;
  const ignored = r.log.map((x, i) => (x.you && x.you[0] === 0 ? i : -1)).filter((i) => i >= 0);
  const judged = r.log.filter((x) => x.you && x.you[0] >= 0).length;
  const rows = r.log.map((_, i) => i).filter((i) => filter === "all" || (filter === "cost" && r.log[i].w === 1) || (filter === "calls" && ignored.includes(i)));
  const caller = c.players.find((p) => p.id === (view.role?.caller ?? c.role?.caller));
  const day = n.at ? fmtDate(n.at * 1000, { weekday: "long" }) : "";
  const sub = [day, roundName(c, n) || nightKind(t, n), r.map].filter(Boolean).join(", ");
  const half = n.maxrounds / 2;
  return (
    <div className="wk-page wk-why">
      <section className="wk-hdr">
        <div>
          <h2>{t(out === "lost" ? "week2.why.titleLost" : out === "won" ? "week2.why.titleWon" : "week2.why.titleTied", { us: r.score[0], them: r.score[1], clan: vs })}</h2>
          <p className="wk-dim">{sub}. {t("week2.why.fromLog")}</p>
        </div>
        <div className="wk-row">
          <button type="button" className="wk-btn" onClick={() => openTab("week")}>{t("result.back")}</button>
        </div>
      </section>
      {notes.length > 0 ? (
        <CoachNotes notes={notes} numbered />
      ) : (
        <p className="panel muted">{t("result.coachNone")}</p>
      )}
      <section className="wk-box wk-rbr">
        <div className="wk-rbh">
          <h2>{t("result.rounds")}</h2>
          <div className="wk-seg" role="group" aria-label={t("result.rounds")}>
            <button type="button" aria-pressed={filter === "all"} onClick={() => setFilter("all")}>{t("week2.why.all")}</button>
            <button type="button" aria-pressed={filter === "cost"} onClick={() => setFilter("cost")}>{t("week2.why.cost")}</button>
            {judged > 0 && <button type="button" aria-pressed={filter === "calls"} onClick={() => setFilter("calls")}>{t("week2.why.calls")}</button>}
          </div>
        </div>
        <RoundStrip log={r.log} noted={noted} half={half} />
        <div className="wk-rtab-wrap">
          <table className="wk-rtab">
            <thead>
              <tr>
                <th scope="col">{t("week2.why.cols.round")}</th>
                <th scope="col">{t("week2.why.cols.side")}</th>
                <th scope="col">{t("week2.why.cols.score")}</th>
                <th scope="col">{t("week2.why.cols.how")}</th>
                <th scope="col">{t("week2.why.cols.first")}</th>
                <th scope="col">{t("week2.why.cols.coach")}</th>
                <th scope="col"><span className="sr-only">{t("week2.why.ask")}</span></th>
              </tr>
            </thead>
            <tbody>
              {rows.map((i) => (
                <RoundRow key={`${n.id}${i}`} c={c} n={n} r={r} i={i} side={ourSide(i)} first={first(i)} note={noted.get(i + 1)} name={name} clock={clock} />
              ))}
            </tbody>
          </table>
        </div>
        {judged > 0 && (
          <p className="wk-sm wk-dim wk-calls-line">
            {t(gk("week2.why.callsLine", caller?.g), { name: caller?.name ?? t("lineup.you"), judged, followed: judged - ignored.length })}
            {ignored.length > 0 && ` ${t("week2.why.callsIgnored", { count: ignored.length, rounds: ignored.map((i) => i + 1).join(", ") })}`}
          </p>
        )}
      </section>
      <section className="wk-boards career-boards">
        <Board title={c.clan.name} lines={r.teams[0]} nameOf={(l) => (l.id === "you" ? t("lineup.you") : l.name)} />
        <Board title={vs} lines={r.teams[1]} nameOf={(l) => l.name} />
      </section>
    </div>
  );
}

/** A round of the table, with the coach's answer to "why?" under it when asked (career/coach.rs why) */
function RoundRow({ c, n, r, i, side, first, note, name, clock }: { c: CareerData; n: Night; r: Outcome; i: number; side: string; first?: { by: string; of: string; t: number }; note?: { text: string; kind: string; n: number }; name: (id: string) => string; clock: (s: number) => string }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const [ans, setAns] = useState<Why | null>(null);
  useEffect(() => setAns(null), [n.id]);
  const x = r.log[i];
  const us = r.log.slice(0, i + 1).filter((y) => y.w === 0).length;
  const them = r.log.slice(0, i + 1).filter((y) => y.w === 1).length;
  const key = `career:why:${c.id}:${i}`;
  const ask = () =>
    run(key, async () => {
      const v = await postJson<({ ok: true } & Why) | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/why`, { night: n.id, round: i }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setAns(v as Why);
    }, t("why.asking"));
  return (
    <Fragment>
      <tr className={note ? (note.kind === "keep" ? "nok" : "nbad") : ""}>
        <td className="n">{i + 1}</td>
        <td className={side}>{side || "-"}</td>
        <td className="nw"><b className={x.w === 0 ? "wk-ok" : x.w === 1 ? "wk-bad" : ""}>{t(x.w === 0 ? "week2.why.won" : x.w === 1 ? "week2.why.lost" : "week2.why.draw")}</b> <span className="wk-dim">{us} : {them}</span></td>
        <td>{t(`week2.why.ended.${x.why || "elim"}`)}{x.clutch ? <span className="wk-dim">. {t("result.roundClutch", { name: x.clutch, vs: x.vs })}</span> : null}</td>
        <td className="wk-dim">{first ? t("week2.why.firstDeath", { of: name(first.of), by: name(first.by), t: clock(first.t) }) : "-"}</td>
        <td>{note ? <span className={`wk-note-ref ${note.kind}`} title={note.text}>{t("week2.why.noteRef", { n: note.n, kind: t(`week2.why.kind.${note.kind}`) })}</span> : ""}</td>
        <td><BusyButton className="wk-btn wk-small" busy={busy(key)} label={t("week2.why.ask")} busyLabel={t("why.asking")} onClick={ask} /></td>
      </tr>
      {ans && (
        <tr className="wk-why-answer">
          <td />
          <td colSpan={6}>
            <WhyAnswer ans={ans} />
          </td>
        </tr>
      )}
    </Fragment>
  );
}
