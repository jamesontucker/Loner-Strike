// Another clan's match being played by bots on the hidden server, watched live (mockup v5
// 06-week: "Being played by bots", Watch live). The same match page as your own night's: the
// score, both fives with their kills and deaths, the map with everyone on it and the kill feed.
// While you watch it plays at 1x (or the speed you pick), as the approved design says, and goes
// back to 3x when you leave. When it's over: the result, and Replay from its recording.
import { useState } from "react";
import { postJson, useActions } from "../../../api";
import { useT, type T } from "../../../i18n";
import { BusyButton, useToast } from "../../../ui";
import { Crest } from "../art";
import { Portrait } from "../models";
import type { TabProps } from "../tabProps";
import type { Career as CareerData, Player, View } from "../types";
import { clanName, clanOf, useReplay } from "../weekKit";
import { KD, LiveMap } from "./LiveMap";
import { useLive, useWatchSpeed, type LivePlayer } from "./useLive";
import "../week.css";

/** regions.rs queue entries: a regional cup's game from CUP_BASE, a World Cyber Gathering game from LAN_BASE */
const CUP_BASE = 1 << 20;
const LAN_BASE = 1 << 21;

/** A match between two other clans by its queue entry: a league fixture, a regional cup's game or a
 *  World Cyber Gathering game (the world view's), with what the page heads it with */
export type Game = { q: number; a: string; b: string; map: string; score: [number, number] | null; recording?: string | null; keep?: boolean; head: string };
export function gameOf(view: View, q: number, t: T): Game | null {
  const c = view.career;
  if (q < CUP_BASE) {
    const f = c.league?.fixtures[q];
    if (!f) return null;
    const head = f.stage === "league" ? t("week2.feedWeek", { week: f.week }) : t(`week2.stage.${f.stage === "semi" ? "semi" : "final"}`);
    return { q, a: f.a, b: f.b, map: f.map, score: f.score, recording: f.recording, keep: f.keep, head };
  }
  const w = view.world;
  if (q >= LAN_BASE) {
    const g = w?.lanGames.find((x) => x.q === q);
    return g ? { q, a: g.a, b: g.b, map: g.map, score: g.score, recording: g.recording, keep: g.keep, head: t("worlds.title") } : null;
  }
  for (const cup of w?.cups ?? []) {
    const g = cup.games.find((x) => x.q === q);
    if (g) return { q, a: g.a, b: g.b, map: g.map, score: g.score, recording: g.recording, keep: g.keep, head: `${cup.name}, ${g.stage === "semi" ? t("week2.stage.semi") : t(`worldView.${g.stage}`, { n: "" })}` };
  }
  return null;
}

/** a clan's five for a league match (season.rs five): the starters, then the bench */
function five(c: CareerData, clan: string): Player[] {
  const of = (bench: boolean) => c.players.filter((p) => p.clan === clan && !!p.bench === bench);
  return [...of(false), ...of(true)].slice(0, 5);
}

/** The speed buttons for a match on the hidden server: 1x up to its own speed */
export function SpeedPick({ own, value, set }: { own: number; value: number; set: (v: number) => void }) {
  const { t } = useT("career");
  const steps = Array.from({ length: Math.max(1, Math.floor(own)) }, (_, i) => i + 1);
  return (
    <span className="lv-speed" role="group" aria-label={t("live.speed")}>
      <span>{t("live.speed")}</span>
      {steps.map((s) => (
        <button key={s} type="button" className="wk-btn" aria-pressed={value === s} onClick={() => set(s)}>
          {s}x
        </button>
      ))}
    </span>
  );
}

/** "Replay later" (a match being played) or "Kept for Replay": its recording stays past the
 *  career's "keep the last N" (career/live.rs keep, recordings.rs) */
export function KeepButton({ view, setView, fixture, night, kept }: { view: View; setView: (v: View) => void; fixture?: number; night?: string; kept: boolean }) {
  const { t } = useT("career");
  const { run, busy } = useActions();
  const toast = useToast();
  const c = view.career;
  const key = `career:keep:${fixture ?? night}`;
  const flip = () =>
    run(
      key,
      async () => {
        const r = await postJson<{ ok: boolean; error?: string }>(`/api/career/${encodeURIComponent(c.id)}/live/keep`, { ...(fixture !== undefined ? { fixture } : { night }), keep: !kept }).catch(() => ({ ok: false, error: t("errors.unreachable") }));
        if (!r.ok) return toast(r.error ?? t("errors.unreachable"), true);
        // (the page shows it at once; the next look at the career has it too)
        const next: View = structuredClone(view);
        if (fixture !== undefined && fixture < CUP_BASE && next.career.league?.fixtures[fixture]) next.career.league.fixtures[fixture].keep = !kept;
        // (a cup's or the World Cyber Gathering's game: the world view's)
        for (const g of [...(next.world?.lanGames ?? []), ...(next.world?.cups ?? []).flatMap((k) => k.games)]) if (g.q === fixture) g.keep = !kept;
        const nn = night ? next.career.nights.find((n) => n.id === night) : undefined;
        if (nn) (nn as { keepRecording?: boolean }).keepRecording = !kept;
        setView(next);
        toast(t(!kept ? "live.keptToast" : "live.unkeptToast"));
      },
      t("live.keeping"),
    );
  return <BusyButton className={`wk-btn wk-small${kept ? " on" : ""}`} busy={busy(key)} label={kept ? t("live.kept") : t("live.replayLater")} busyLabel={t("live.keeping")} onClick={flip} title={t(kept ? "live.keptTitle" : "live.replayLaterTitle")} />;
}

export default function WatchMatch({ which, view, setView, openTab }: { which: string } & TabProps) {
  const { t } = useT("career");
  const c = view.career;
  // "match:<queue entry>:<match id>" (a league fixture's index, a cup's or the World Cyber Gathering's code)
  const [, idx, mid] = which.split(":");
  const i = Number(idx);
  const s = c.league;
  const f = gameOf(view, i, t);
  const running = !!s?.running && s.running[0] === i && s.running[1] === mid;
  const { feed, kills } = useLive(c.id, { match: mid }, running);
  const [watchAt, setWatchAt] = useState(1);
  useWatchSpeed(c.id, { match: mid }, running, watchAt);
  const replay = useReplay();
  if (!f) return null;
  const clans = [f.a, f.b];
  const fives = clans.map((k) => five(c, k));
  const done = !!f.score && !running;
  const score: [number, number] = feed?.score ?? f.score ?? [0, 0];
  const sides = feed?.sides && feed.sides[0] ? feed.sides : (["T", "CT"] as const);
  const mapOn = running && !!feed?.on && !!feed.recording;
  const fp = (p: Player, k: number): LivePlayer | undefined => feed?.players?.find((x) => x.clan === k && x.id === p.id);
  const head = f.head;
  const now = feed?.speed?.now ?? 3;
  const label = !running
    ? done
      ? t("live.over")
      : t("live.notOn")
    : feed?.phase === "live"
      ? feed.speed && feed.speed.now < feed.speed.own
        ? t("live.watchingAt", { speed: now })
        : t("night.simulating", { speed: now })
      : // (another clan's match, bots only: nobody types /ready; they warm up and knife by themselves)
        t("live.botsWarmup");
  const side = (p: Player, k: number) => {
    const lp = fp(p, k);
    return (
      <div key={p.id} className={`wk-pl ${k === 0 ? "us" : "them"}${mapOn && lp && !lp.alive ? " dead" : ""}${lp?.side ? ` s${lp.side}` : ""}`} data-testid="live-player">
        <Portrait id={p.id} name={p.name} game={c.game} size={52} />
        <span className="wk-nm"><b>{p.name}</b><span className="wk-sm wk-dim">{p.pos ? t(`lineup.pos.${p.pos}`) : ""}</span></span>
        <KD p={lp} />
      </div>
    );
  };
  const crest = (k: string) => clanOf(c, k);
  return (
    <div className="wk-page wk-matchpage lv-watch" data-testid="watch-match">
      <section className="wk-bc" aria-live="polite">
        <div className="wk-sb">
          <div className="wk-cl">
            {crest(f.a) && <Crest clan={crest(f.a)!} size={62} />}
            <div><b>{clanName(c, f.a)}</b><span className="wk-T">{head}</span></div>
          </div>
          <div className="wk-mid">
            <div className={`wk-sc ${sides[0] || "T"}`}>{score[0]}</div>
            <div className="wk-ck"><b>{feed?.round ? t("week2.match.round", { n: feed.round }) : head}</b><span className="wk-dim">{f.map}</span></div>
            <div className={`wk-sc ${sides[1] || "CT"}`}>{score[1]}</div>
          </div>
          <div className="wk-cl r">
            {crest(f.b) && <Crest clan={crest(f.b)!} size={62} />}
            <div><b>{clanName(c, f.b)}</b><span className="wk-CT">{t("live.botsPlay")}</span></div>
          </div>
        </div>
        <div className="wk-arena">
          <div className="wk-ros">{fives[0].map((p) => side(p, 0))}</div>
          <div className={`wk-view${mapOn ? " lv-on" : ""}`}>
            {mapOn && feed ? (
              <div className="lv-col">
                <LiveMap career={c.id} feed={feed} kills={kills} label={label} />
              </div>
            ) : (
              <>
                <div className="wk-hltv">{label}</div>
                <div className="wk-view-body">
                  <p className="wk-view-score">{score[0]} : {score[1]}</p>
                  {running && <p className="wk-sm wk-dim">{t("live.waiting")}</p>}
                  {done && <p className="wk-sm">{t("live.overLine", { a: clanName(c, f.a), b: clanName(c, f.b), sa: f.score![0], sb: f.score![1] })}</p>}
                  {done && f.recording && <BusyButton className="wk-go" busy={replay.opening(`f${i}`)} label={t("week2.replay")} busyLabel={t("result.opening")} onClick={() => replay.open(`f${i}`, f.recording!)} />}
                  {done && !f.recording && <p className="wk-sm wk-dim">{t("live.noReplay")}</p>}
                  {!running && !done && <p className="wk-sm wk-dim">{t("live.notOnLine")}</p>}
                </div>
              </>
            )}
          </div>
          <div className="wk-ros r">{fives[1].map((p) => side(p, 1))}</div>
        </div>
        <div className="wk-ctl">
          {running && feed?.speed && <SpeedPick own={feed.speed.own} value={watchAt} set={setWatchAt} />}
          {(running || (done && f.recording)) && <KeepButton view={view} setView={setView} fixture={i} kept={!!f.keep} />}
          <button type="button" className="wk-btn" onClick={() => openTab("week")}>{t("week2.back")}</button>
          <span>{running ? t("live.speedNote", { speed: feed?.speed?.own ?? 3 }) : ""}</span>
        </div>
      </section>
    </div>
  );
}
