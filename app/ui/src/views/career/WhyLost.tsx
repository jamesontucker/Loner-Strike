// After the night with the coach (mockup v5 13-coach-after): why you lost (or how you won),
// the coach's three notes with their rounds, then every round: side, score, how it ended, the
// first death, the coach's note, and the coach's answer to "why?" for any round.
import { Fragment, useEffect, useState } from "react";
import { ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { fmtDate, useT } from "../../i18n";
import { BusyButton, useToast } from "../../ui";
import { gk } from "./parts";
import { Board } from "./ResultPage";
import type { TabProps } from "./tabProps";
import { failed, type Career as CareerData, type Night, type Outcome } from "./types";
import { clanName, outcomeOf, picked, roundName, useReplay } from "./weekKit";
import "./week.css";
import { useCareerMenu } from "./careerMenu";

type Why = { round: number; won: boolean; reasons: { key: string; args: Record<string, unknown> }[]; said: string | null };

export default function WhyLost({ view, openTab }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const done = c.nights.filter((n) => n.state === "done" && n.result && n.result.log.length > 0);
  const [id] = useState(() => picked("why"));
  const n = done.find((d) => d.id === id) ?? [...done].reverse().find((d) => outcomeOf(d.result!) === "lost") ?? done[done.length - 1];
  const [filter, setFilter] = useState<"all" | "cost" | "calls">("all");
  const replay = useReplay();
  // (the breadcrumb follows the result: How you won, Why you lost, How it went)
  const shownOutcome = n?.result ? outcomeOf(n.result) : undefined;
  useEffect(() => useCareerMenu.getState().set({ whyOutcome: shownOutcome }), [shownOutcome]);
  if (!n || !n.result) return <p className="panel muted">{t("result.none")}</p>;
  const r = n.result;
  const vs = clanName(c, n.vs);
  const out = outcomeOf(r);
  const notes = [...(r.coach ?? [])].sort((a, b) => ["cost", "try", "keep"].indexOf(a.kind) - ["cost", "try", "keep"].indexOf(b.kind));
  const noted = new Map<number, { text: string; kind: string }>();
  for (const x of notes) for (const rn of x.rounds) if (!noted.has(rn)) noted.set(rn, { text: t(x.key, x.args as Record<string, string>), kind: x.kind });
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
  const sub = [day, roundName(c, n) || t(`night.${n.kind}`), r.map].filter(Boolean).join(", ");
  const half = n.maxrounds / 2;
  const pinKind = (k: string) => (k === "cost" ? "bad" : k === "keep" ? "ok" : "tip");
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
        <section className="wk-whyn">
          {notes.map((x, i) => (
            <div key={i} className={`wk-box wk-wn ${pinKind(x.kind)}`}>
              <h3>{t(`week2.why.kind.${x.kind}`)}</h3>
              <p>{t(x.key, x.args as Record<string, string>)}</p>
              {x.replay && ON_THIS_COMPUTER ? (
                <BusyButton className="wk-btn wk-small" busy={replay.opening(`w${i}`)} label={x.rounds.length ? t("week2.why.watchRounds", { count: x.rounds.length, rounds: x.rounds.join(", ") }) : t("result.watchReplay")} busyLabel={t("result.opening")} onClick={() => replay.open(`w${i}`, x.replay![0], x.replay![1])} />
              ) : (
                x.rounds.length > 0 && <p className="wk-sm wk-dim">{t("result.coachRounds", { rounds: x.rounds.join(", ") })}</p>
              )}
            </div>
          ))}
        </section>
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
        <ol className="wk-rstrip career-rounds" style={{ gridTemplateColumns: `repeat(${r.log.length}, minmax(0, 1fr))` }}>
          {r.log.map((x, i) => {
            const label = t(x.w === 0 ? "week2.why.stripWon" : x.w === 1 ? "week2.why.stripLost" : "week2.why.stripDraw", { n: i + 1 }) + (noted.has(i + 1) ? t("week2.why.stripNote") : "");
            return (
              <li key={i} className={`career-round ${x.w === 0 ? "w us" : x.w === 1 ? "l them" : "d draw"}${noted.has(i + 1) ? " c" : ""}${i === half ? " second-half" : ""}`} title={label} aria-label={label}>{i + 1}</li>
            );
          })}
        </ol>
        <p className="wk-sm wk-dim wk-legend">
          <i className="wk-lgd w" /> {t("week2.why.legendWon")} <i className="wk-lgd l" /> {t("week2.why.legendLost")} <span className="wk-u">{t("week2.why.legendUnder")}</span>{t("week2.why.legendNote")}
        </p>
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
function RoundRow({ c, n, r, i, side, first, note, name, clock }: { c: CareerData; n: Night; r: Outcome; i: number; side: string; first?: { by: string; of: string; t: number }; note?: { text: string; kind: string }; name: (id: string) => string; clock: (s: number) => string }) {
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
  const words = (w: { key: string; args: Record<string, unknown> }) => {
    const a = { ...w.args } as Record<string, string | number | boolean>;
    if (w.key === "why.ended") a.why = t(`result.why.${String(w.args.why ?? "")}`);
    if (typeof a.by === "string" && a.by === "you") a.by = t("lineup.you");
    if (typeof a.of === "string" && a.of === "you") a.of = t("lineup.you");
    return t(w.key, a as Record<string, string | number>);
  };
  return (
    <Fragment>
      <tr className={note ? (note.kind === "keep" ? "nok" : "nbad") : ""}>
        <td className="n">{i + 1}</td>
        <td className={side}>{side || "-"}</td>
        <td className="nw"><b className={x.w === 0 ? "wk-ok" : x.w === 1 ? "wk-bad" : ""}>{t(x.w === 0 ? "week2.why.won" : x.w === 1 ? "week2.why.lost" : "week2.why.draw")}</b> <span className="wk-dim">{us} : {them}</span></td>
        <td>{t(`week2.why.ended.${x.why || "elim"}`)}{x.clutch ? <span className="wk-dim">. {t("result.roundClutch", { name: x.clutch, vs: x.vs })}</span> : null}</td>
        <td className="wk-dim">{first ? t("week2.why.firstDeath", { of: name(first.of), by: name(first.by), t: clock(first.t) }) : "-"}</td>
        <td>{note?.text ?? ""}</td>
        <td><BusyButton className="wk-btn wk-small" busy={busy(key)} label={t("week2.why.ask")} busyLabel={t("why.asking")} onClick={ask} /></td>
      </tr>
      {ans && (
        <tr className="wk-why-answer">
          <td />
          <td colSpan={6}>
            <div className="career-why-answer" aria-live="polite">
              <b>{t(ans.won ? "why.titleWon" : "why.titleLost", { n: ans.round + 1 })}</b>
              {ans.said && <span className="career-why-said"> &ldquo;{ans.said}&rdquo;</span>}
              <ul>{ans.reasons.map((w, k) => <li key={k}>{words(w)}</li>)}</ul>
            </div>
          </td>
        </tr>
      )}
    </Fragment>
  );
}
