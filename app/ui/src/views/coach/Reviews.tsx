// Play > Match reviews (2.0): the coach for Play games (playcoach.rs). The coach is turned on in
// Quick play (CoachSwitch); each Classic game it recorded gets a review here after the map ends:
// Career's coach notes and its "why?" for each round (career/coach.rs, the same look: coachKit),
// plus the rounds that turned it, tips for the person, and every round's deaths, trades,
// grenades and buys, with Replay a click away while the recording is kept.
import { Fragment, useEffect, useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { getJson, ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { fmtDate, useT } from "../../i18n";
import { useNav } from "../../store";
import { BusyButton, useConfirm, useToast } from "../../ui";
import { CoachSwitch, failed, useCoach, type Brief, type CoachOverview } from "./CoachSwitch";
import { CoachNotes, RoundStrip, sortNotes, useWhyWords, WhyAnswer, type Why, type WhyReason } from "../career/coachKit";
import { Board } from "../career/ResultPage";
import type { Note, Outcome } from "../career/types";
import { useReplay } from "../career/weekKit";
import "../career/career.css";
import "../career/week.css";
import "./coach.css";
import { DocsLink } from "../DocsLink";

type Death = { t: number; of: string; by: string; gun: string; hs: boolean; place: string; ours: boolean; traded: boolean; odd: string };
type Side = { he: number; flash: number; smoke: number; he_dmg: number; value: number; money: number; buy: number; alive: number; traded: number; plan: string };
type RoundMore = { start: number; secs: number; side: string; deaths: Death[]; sides: [Side, Side]; k: number; dmg: number; died: boolean; died_at: string; why: WhyReason[] };
type Keyed = { key: string; args: Record<string, unknown> };
type Swing = Keyed & { round: number; score: number };
type Tip = Keyed & { rounds: number[] };
export type Review = { id: string; at: number; map: string; mode: string; you: string; team: number; bots: number; people: number; minutes: number; recording: string | null; places: boolean; outcome: Outcome; more: RoundMore[]; swings: Swing[]; tips: Tip[] };

export default function Reviews() {
  const { t } = useT("coach");
  const q = useCoach();
  const focus = useNav((s) => s.focus);
  const [open, setOpen] = useState<string | null>(focus && focus.startsWith("m") ? focus : null);
  useEffect(() => {
    if (focus && focus.startsWith("m")) {
      setOpen(focus);
      useNav.getState().clearFocus();
    }
  }, [focus]);
  if (open) return <ReviewPage id={open} back={() => setOpen(null)} />;
  const v = q.data;
  return (
    <div className="wk-page coach-page">
      <section className="wk-hdr">
        <div>
          <h2>{t("page.title")}</h2>
          <p className="wk-dim">{t("page.intro")}</p>
        </div>
        <DocsLink to="coach" what={t("page.title")} small={false} />
      </section>
      {q.isError && !v ? (
        <p className="panel">{t("page.loadFailed")} <button type="button" className="link inline" onClick={() => void q.refetch()}>{t("page.retry")}</button></p>
      ) : !v ? (
        <p className="panel muted" aria-live="polite"><span className="spinner" aria-hidden="true" />{t("page.loading")}</p>
      ) : (
        <>
          <div className="wk-box coach-settings">
            <CoachSwitch mode="classic" here />
            <KeepSettings v={v} />
          </div>
          {v.recording && <div className="wk-box coach-rec" role="status"><span className="coach-dot" aria-hidden="true" /> {t("page.recording")}</div>}
          {v.reviews.length === 0 ? (
            <div className="wk-box coach-empty">
              <p>{t("page.empty")}</p>
              <button type="button" className="wk-btn" onClick={() => useNav.getState().go("play")}>{t("page.toQuickPlay")}</button>
            </div>
          ) : (
            <ul className="coach-list">
              {v.reviews.map((r) => <ReviewCard key={r.id} r={r} onOpen={() => setOpen(r.id)} />)}
            </ul>
          )}
        </>
      )}
    </div>
  );
}

function KeepSettings({ v }: { v: CoachOverview }) {
  const { t } = useT("coach");
  const qc = useQueryClient();
  const toast = useToast();
  const { run, busy } = useActions();
  const save = (body: Record<string, number>) =>
    run("coach:keep", async () => {
      const r = await postJson<CoachOverview | { ok: false; error: string }>("/api/coach/settings", body).catch(() => ({ ok: false as const, error: t("common:errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      qc.setQueryData(["coach"], r);
    }, t("switch.saving"));
  return (
    <div className="coach-keep">
      <label className="field">
        <span>{t("page.keep")}</span>
        <select value={v.keep} disabled={busy("coach:keep")} onChange={(e) => save({ keep: Number(e.target.value) })}>
          {[...new Set([5, 10, 15, 25, 50, v.keep])].sort((a, b) => a - b).map((n) => <option key={n} value={n}>{n}</option>)}
        </select>
      </label>
      <label className="field">
        <span>{t("page.cap")}</span>
        <select value={v.cap_mb} disabled={busy("coach:keep")} onChange={(e) => save({ cap_mb: Number(e.target.value) })}>
          {[...new Set([100, 300, 500, 1000, v.cap_mb])].sort((a, b) => a - b).map((n) => <option key={n} value={n}>{t("page.mb", { n })}</option>)}
        </select>
      </label>
      <p className="wk-sm wk-dim coach-keep-line">
        {busy("coach:keep") ? <><span className="spinner" aria-hidden="true" /> {t("switch.saving")}</> : t("page.disk", { count: v.reviews.length, mb: v.disk_mb, cap: v.cap_mb })}
      </p>
    </div>
  );
}

function ReviewCard({ r, onOpen }: { r: Brief; onOpen: () => void }) {
  const { t } = useT("coach");
  const tc = useT("career").t;
  const out = r.score[0] > r.score[1] ? "won" : r.score[0] < r.score[1] ? "lost" : "tied";
  const when = fmtDate(r.at * 1000, { weekday: "short", month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
  return (
    <li>
      <button type="button" className={`wk-box coach-card ${out}`} onClick={onOpen} aria-label={`${t("page.open")}: ${t("page.card", { map: r.map, when })}`}>
        <span className="coach-card-score">
          <b>{r.score[0]} : {r.score[1]}</b>
          <span className={out === "lost" ? "wk-bad" : out === "won" ? "wk-ok" : ""}>{t(`page.${out}`)}</span>
        </span>
        <span className="coach-card-main">
          <b>{r.map}</b>
          <span className="wk-dim wk-sm">{when} · {t("page.minutes", { n: r.minutes })}{r.you ? ` · ${t("page.kd", { k: r.you.k, d: r.you.d })}` : ""}</span>
          {r.note && <span className="wk-sm coach-card-note">{tc(r.note.key, r.note.args as Record<string, string>)}</span>}
        </span>
      </button>
    </li>
  );
}

function ReviewPage({ id, back }: { id: string; back: () => void }) {
  const { t } = useT("coach");
  const tc = useT("career").t;
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const { run, busy } = useActions();
  const replay = useReplay();
  const [shown, setShown] = useState<number | null>(null);
  const q = useQuery({ queryKey: ["coachReview", id], queryFn: () => getJson<{ ok: true; review: Review } | { ok: false; error: string }>(`/api/coach/reviews/${encodeURIComponent(id)}`) });
  const head = (
    <div className="wk-row">
      <button type="button" className="wk-btn" onClick={back}>{t("review.back")}</button>
    </div>
  );
  if (!q.data && q.isError) return <div className="wk-page coach-page"><section className="wk-hdr"><div />{head}</section><p className="panel">{t("review.loadFailed")} <button type="button" className="link inline" onClick={() => void q.refetch()}>{t("page.retry")}</button></p></div>;
  if (!q.data) return <div className="wk-page coach-page"><section className="wk-hdr"><div />{head}</section><p className="panel muted" aria-live="polite"><span className="spinner" aria-hidden="true" />{t("review.loading")}</p></div>;
  if (failed(q.data)) return <div className="wk-page coach-page"><section className="wk-hdr"><div />{head}</section><p className="panel">{t("review.notFound")}</p></div>;
  const rv = q.data.review;
  const r = rv.outcome;
  const out = r.score[0] > r.score[1] ? "won" : r.score[0] < r.score[1] ? "lost" : "tied";
  const notes = sortNotes(r.coach ?? []);
  // (the strip marks the rounds that turned it; each round's own note is in its row)
  const noted = new Map(rv.swings.map((s) => [s.round, true]));
  const when = fmtDate(rv.at * 1000, { weekday: "long", month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
  const name = (pid: string) => (pid === "you" ? tc("lineup.you") : pid);
  // (the person in a note: "You", not their game name)
  const noteWords = (n: Note) => tc(n.key, { ...(n.args as Record<string, string>), ...(n.args.id === "you" ? { name: tc("lineup.you") } : {}) });
  const ourSide = rv.team === 2 ? "CT" : "T";
  const del = async () => {
    if (!(await ask(t("review.deleteAsk"), { ok: t("review.delete"), danger: true }))) return;
    await run(`coach:del:${id}`, async () => {
      const v = await postJson<CoachOverview | { ok: false; error: string }>(`/api/coach/reviews/${encodeURIComponent(id)}/delete`, {}).catch(() => ({ ok: false as const, error: t("common:errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      qc.setQueryData(["coach"], v);
      toast(t("review.deleted"));
      back();
    }, t("review.deleting"));
  };
  const watchAt = (key: string, at: number) => rv.recording && replay.open(key, rv.recording, Math.max(0, at - 3));
  return (
    <div className="wk-page wk-why coach-page">
      <section className="wk-hdr">
        <div>
          <h2>{t(out === "lost" ? "review.titleLost" : out === "won" ? "review.titleWon" : "review.titleTied", { us: r.score[0], them: r.score[1] })}</h2>
          <p className="wk-dim">{t("review.sub", { map: rv.map, when, minutes: rv.minutes, bots: rv.bots })} {t("review.fromLog")}</p>
        </div>
        <div className="wk-row coach-actions">
          {head}
          {rv.recording && ON_THIS_COMPUTER && <BusyButton className="wk-btn" busy={replay.opening("all")} label={t("review.watch")} busyLabel={tc("result.opening")} onClick={() => watchAt("all", rv.more[0]?.start ?? 0)} />}
          <BusyButton className="wk-btn" busy={busy(`coach:del:${id}`)} label={t("review.delete")} busyLabel={t("review.deleting")} onClick={() => void del()} />
        </div>
      </section>
      {!rv.recording && <p className="wk-sm wk-dim coach-noreplay">{t("review.noReplay")}</p>}
      {notes.length > 0 ? <CoachNotes notes={notes} words={noteWords} /> : <p className="panel muted">{tc("result.coachNone")}</p>}
      <div className="coach-two">
        <section className="wk-box coach-swings">
          <h2>{t("review.swings")}</h2>
          {rv.swings.length === 0 ? (
            <p className="wk-dim">{t("review.swingsNone")}</p>
          ) : (
            <ol>
              {rv.swings.map((s) => (
                <li key={s.round} className={`coach-swing ${r.log[s.round - 1]?.w === 0 ? "won" : "lost"}`}>
                  <button type="button" className="coach-swing-round" onClick={() => setShown(s.round - 1)}>{t("review.round", { n: s.round })}</button>
                  <p>{t(s.key, swingArgs(s, tc))}</p>
                  {rv.recording && ON_THIS_COMPUTER && <BusyButton className="wk-btn wk-small" busy={replay.opening(`s${s.round}`)} label={t("review.watchRound", { n: s.round })} busyLabel={tc("result.opening")} onClick={() => watchAt(`s${s.round}`, rv.more[s.round - 1]?.start ?? 0)} />}
                </li>
              ))}
            </ol>
          )}
        </section>
        <section className="wk-box coach-tips">
          <h2>{t("review.tips")}</h2>
          <ul>
            {rv.tips.map((x, i) => (
              <li key={i}>
                <p>{t(x.key, x.args as Record<string, string>)}</p>
                {x.rounds.length > 0 && <p className="wk-sm wk-dim">{t("tip.rounds", { count: x.rounds.length, rounds: x.rounds.join(", ") })}</p>}
              </li>
            ))}
          </ul>
        </section>
      </div>
      <section className="wk-box wk-rbr">
        <div className="wk-rbh">
          <h2>{t("review.rounds")}</h2>
        </div>
        <RoundStrip log={r.log} noted={noted} onPick={(i) => setShown(i)} legend={t("review.legend")} />
        <div className="wk-rtab-wrap">
          <table className="wk-rtab coach-rtab">
            <thead>
              <tr>
                <th scope="col">{t("review.cols.round")}</th>
                <th scope="col">{t("review.cols.side")}</th>
                <th scope="col">{t("review.cols.score")}</th>
                <th scope="col">{t("review.cols.how")}</th>
                <th scope="col">{t("review.cols.first")}</th>
                <th scope="col">{t("review.cols.buy")}</th>
                <th scope="col">{t("review.cols.coach")}</th>
                <th scope="col"><span className="sr-only">{t("review.ask")}</span></th>
              </tr>
            </thead>
            <tbody>
              {r.log.map((_, i) => (
                <ReviewRound key={`${rv.id}${i}`} rv={rv} i={i} note={roundNote(rv, i, t, tc, name)} open={shown === i} toggle={() => setShown(shown === i ? null : i)} name={name} watch={rv.recording ? () => watchAt(`r${i}`, rv.more[i]?.start ?? 0) : null} opening={replay.opening(`r${i}`)} />
              ))}
            </tbody>
          </table>
        </div>
      </section>
      <section className="wk-boards career-boards">
        <Board title={t("review.yourTeam", { side: ourSide })} lines={r.teams[0]} nameOf={(l) => (l.id === "you" ? tc("lineup.you") : l.name)} />
        <Board title={t("review.theirTeam", { side: ourSide === "T" ? "CT" : "T" })} lines={r.teams[1]} nameOf={(l) => l.name} />
      </section>
    </div>
  );
}

/** The game's weapon names as people say them */
const GUNS: Record<string, string> = { ak47: "AK-47", m4a1: "M4A1", awp: "AWP", deagle: "Desert Eagle", usp: "USP", glock18: "Glock", p228: "P228", elite: "Dual Berettas", fiveseven: "Five-SeveN", scout: "Scout", sg552: "SG 552", aug: "AUG", famas: "FAMAS", galil: "Galil", mp5navy: "MP5", tmp: "TMP", mac10: "MAC-10", ump45: "UMP45", p90: "P90", m3: "M3", xm1014: "XM1014", m249: "M249", g3sg1: "G3SG1", sg550: "SG 550", grenade: "HE grenade", hegrenade: "HE grenade", knife: "knife" };
const gunName = (g: string) => GUNS[g.toLowerCase()] ?? g;

/** A round's own note for its row: why it turned the game, a clutch, a gear gap, a first death
 *  nobody traded, the plans the bots ran; empty when there's nothing to say about that round */
type Tfn = (k: string, v?: Record<string, string | number | boolean | null | undefined>) => string;
function roundNote(rv: Review, i: number, t: Tfn, tc: (k: string) => string, name: (id: string) => string): { text: string; kind: string } | undefined {
  const x = rv.outcome.log[i];
  const m = rv.more[i];
  const won = x.w === 0;
  const s = rv.swings.find((y) => y.round === i + 1);
  if (s) return { text: t(s.key, swingArgs(s, tc)), kind: won ? "keep" : "cost" };
  if (!m) return undefined;
  if (x.clutch) return { text: t("review.noteClutch", { who: name(x.clutch), vs: x.vs }), kind: won ? "keep" : "cost" };
  const [ours, theirs] = [m.sides[0].value, m.sides[1].value];
  if (Math.abs(ours - theirs) >= 1500) return { text: t("review.noteGear", { ours, theirs }), kind: "" };
  const first = m.deaths.find((d) => !d.odd);
  if (first?.ours && !first.traded) {
    const a = { of: first.of === "you" ? tc("lineup.youMid") : first.of, place: first.place, traded: t("review.notTraded") };
    return { text: t(first.place ? "review.noteFirst" : "review.noteFirstNoPlace", a), kind: "" };
  }
  if (m.sides[0].plan && m.sides[1].plan) return { text: t("review.notePlan", { ours: m.sides[0].plan, theirs: m.sides[1].plan }), kind: "" };
  return undefined;
}

function swingArgs(s: Swing, tc: (k: string) => string) {
  const a = { ...s.args } as Record<string, string>;
  if (a.who === "you") a.who = tc("lineup.you");
  return a;
}

/** A round of the table, and under it when opened: the coach's why, every death, trades, grenades, buys */
function ReviewRound({ rv, i, note, open, toggle, name, watch, opening }: { rv: Review; i: number; note?: { text: string; kind: string }; open: boolean; toggle: () => void; name: (id: string) => string; watch: (() => void) | null; opening: boolean }) {
  const { t } = useT("coach");
  const tc = useT("career").t;
  const words = useWhyWords();
  const [ans, setAns] = useState<Why | null>(null);
  const x = rv.outcome.log[i];
  const m = rv.more[i];
  const us = rv.outcome.log.slice(0, i + 1).filter((y) => y.w === 0).length;
  const them = rv.outcome.log.slice(0, i + 1).filter((y) => y.w === 1).length;
  const first = m?.deaths.find((d) => !d.odd);
  const clock = (s: number) => `${Math.floor(s / 60)}:${String(Math.round(s % 60)).padStart(2, "0")}`;
  // (AI Conversation's words for the why, when its model is up: asked once the round is opened)
  useEffect(() => {
    if (!open || ans) return;
    let gone = false;
    getJson<({ ok: true } & Why) | { ok: false; error: string }>(`/api/coach/reviews/${encodeURIComponent(rv.id)}/why/${i}`)
      .then((v) => !gone && !failed(v) && setAns(v as Why))
      .catch(() => {});
    return () => {
      gone = true;
    };
  }, [open]);
  // (the first round of a map: everyone on a pistol, not a "save")
  const pistol = i === 0 && m?.sides.every((s) => s.buy === 1);
  const buy = (b: number) => t(`review.buy.${pistol ? "pistol" : b}`);
  const death = (d: Death) => {
    const a = { of: d.of === "you" ? (d.odd ? tc("lineup.you") : tc("lineup.youMid")) : d.of, by: name(d.by), gun: gunName(d.gun), hs: d.hs ? t("review.hs") : "", place: d.place, t: clock(d.t) };
    return d.odd ? t(`review.deathOdd.${d.odd}`, a) : t(d.place ? "review.deathPlace" : "review.death", a);
  };
  return (
    <Fragment>
      <tr className={note?.kind === "keep" ? "nok" : note?.kind === "cost" ? "nbad" : ""}>
        <td className="n">{i + 1}</td>
        <td className={m?.side ?? ""}>{m?.side || "-"}</td>
        <td className="nw"><b className={x.w === 0 ? "wk-ok" : x.w === 1 ? "wk-bad" : ""}>{tc(x.w === 0 ? "week2.why.won" : x.w === 1 ? "week2.why.lost" : "week2.why.draw")}</b> <span className="wk-dim">{us} : {them}</span></td>
        <td>{tc(`week2.why.ended.${x.why || "elim"}`)}{x.clutch ? <span className="wk-dim">. {tc("result.roundClutch", { name: name(x.clutch), vs: x.vs })}</span> : null}</td>
        <td className="wk-dim">{first ? tc("week2.why.firstDeath", { of: name(first.of), by: first.by === "you" ? tc("lineup.youMid") : first.by, t: clock(first.t) }) : "-"}</td>
        <td className="nw">{m ? t("review.buyVs", { ours: buy(m.sides[0].buy), theirs: buy(m.sides[1].buy) }) : "-"}</td>
        <td>{note?.text ?? ""}</td>
        <td><button type="button" className="wk-btn wk-small" aria-expanded={open} onClick={toggle}>{open ? t("review.hide") : t("review.ask")}</button></td>
      </tr>
      {open && m && (
        <tr className="wk-why-answer coach-round-open">
          <td />
          <td colSpan={7}>
            <div className="coach-round">
              {ans ? <WhyAnswer ans={ans} /> : (
                <div className="career-why-answer">
                  <b>{tc(x.w === 0 ? "why.titleWon" : "why.titleLost", { n: i + 1 })}</b>
                  <ul>{m.why.map((w, k) => <li key={k}>{words(w)}</li>)}</ul>
                </div>
              )}
              <div className="coach-round-grid">
                <div>
                  <h3>{t("review.deaths")}</h3>
                  <ul className="coach-deaths">
                    {m.deaths.map((d, k) => (
                      <li key={k} className={d.ours ? "ours" : "theirs"}>
                        {death(d)}
                        {!d.odd && d.ours && <span className={`coach-trade ${d.traded ? "yes" : "no"}`}> · {t(d.traded ? "review.traded" : "review.notTraded")}</span>}
                        {!d.odd && !d.ours && d.traded && <span className="coach-trade yes"> · {t("review.theyTraded")}</span>}
                      </li>
                    ))}
                  </ul>
                  <p className="wk-sm wk-dim">{t("review.trades", { ours: m.sides[0].traded, theirs: m.sides[1].traded })}</p>
                </div>
                <div>
                  <h3>{t("review.economy")}</h3>
                  <p className="wk-sm"><b>{t("review.you")}</b> {t("review.econLine", { buy: buy(m.sides[0].buy), value: m.sides[0].value, money: m.sides[0].money })}</p>
                  <p className="wk-sm"><b>{t("review.them")}</b> {t("review.econLine", { buy: buy(m.sides[1].buy), value: m.sides[1].value, money: m.sides[1].money })}</p>
                  <h3>{t("review.utility")}</h3>
                  <p className="wk-sm"><b>{t("review.you")}</b> {t("review.utilityLine", m.sides[0])}{m.sides[0].he_dmg > 0 ? `, ${t("review.heDmg", { n: m.sides[0].he_dmg })}` : ""}</p>
                  <p className="wk-sm"><b>{t("review.them")}</b> {t("review.utilityLine", m.sides[1])}{m.sides[1].he_dmg > 0 ? `, ${t("review.heDmg", { n: m.sides[1].he_dmg })}` : ""}</p>
                  {(m.sides[0].plan || m.sides[1].plan) && (
                    <>
                      <h3>{t("review.plans")}</h3>
                      <p className="wk-sm">{t("review.planLine", { ours: m.sides[0].plan || t("review.planNone"), theirs: m.sides[1].plan || t("review.planNone") })}</p>
                    </>
                  )}
                  <p className="wk-sm coach-yours">{m.died ? (m.died_at ? t("review.yourRoundDied", { k: m.k, dmg: m.dmg, place: m.died_at }) : t("review.yourRoundDiedNoPlace", { k: m.k, dmg: m.dmg })) : t("review.yourRound", { k: m.k, dmg: m.dmg })}</p>
                  {watch && ON_THIS_COMPUTER && <BusyButton className="wk-btn wk-small" busy={opening} label={t("review.watchRound", { n: i + 1 })} busyLabel={tc("result.opening")} onClick={watch} />}
                </div>
              </div>
            </div>
          </td>
        </tr>
      )}
    </Fragment>
  );
}
