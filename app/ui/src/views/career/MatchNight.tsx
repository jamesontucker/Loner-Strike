// Match night (mockup v5 10-match-night) and the match while it's on (11-match), reached from the
// week ("Get ready", "Open the match", "Watch live"). The match itself is played in the real game;
// this page follows it with what the app gets back: the live score and round, the hidden
// server's progress, the rounds as they come in, and (live/) the map with everyone on it, the
// kill feed and each player's kills and deaths. Another clan's match on the hidden server opens
// here too (Week's "Watch live": live/WatchMatch.tsx).
import { useEffect, useState } from "react";
import { getJson, ON_THIS_COMPUTER } from "../../api";
import { useGameState } from "../../queries";
import { tr, useT, type T } from "../../i18n";
import { cvdColor, useCvd } from "../../cvd";
import { BusyButton, Sheet } from "../../ui";
import OverlayTab from "./OverlayTab";
import { Crest } from "./art";
import { Portrait } from "./models";
import { CallBox, gk, rulesLine, slug, until, when } from "./parts";
import type { TabProps } from "./tabProps";
import { holding, type Career as CareerData, type Night, type Player, type Round, type View } from "./types";
import { toHolding, waiter } from "./home";
import { clanName, clanOf, NoGameLine, picked, roundName, useGameReady, useNightActions } from "./weekKit";
import { HalfTimeNotes } from "./coachLive";
import "./week.css";
import { StopNote } from "./stops";
import { kindOf, nextReal, nightKind } from "./more/leagueKit";
import { TrailSwitch } from "../TrailSwitch";
import { KD, LiveMap } from "./live/LiveMap";
import { useLive, useWatchSpeed, warmMapPicture, type LivePlayer } from "./live/useLive";
import WatchMatch, { SpeedPick } from "./live/WatchMatch";
import { recentClan } from "./earlier";
import { CoopTonight } from "./coop/CoopHost";
import { DocsLink } from "../DocsLink";

export default function MatchNightPage({ view, setView, openTab }: TabProps) {
  const c = view.career;
  const [id] = useState(() => picked("night"));
  // (another clan's match on the hidden server: "match:<fixture>:<match id>")
  if (id?.startsWith("match:")) return <WatchMatch which={id} view={view} setView={setView} openTab={openTab} />;
  // (a rest night is passed, never played (rest.rs): Play is for the night after it, also when
  // the page opens with no night picked, as after reopening the app)
  const asked = c.nights.find((x) => x.id === id);
  const n = (asked && kindOf(asked) !== "rest" ? asked : undefined) ?? nextReal(c) ?? [...c.nights].reverse().find((x) => kindOf(x) !== "rest");
  if (!n) return null;
  const on = n.state === "playing" || n.state === "simulating" || n.state === "stopped";
  return on ? <MatchLive n={n} view={view} setView={setView} openTab={openTab} /> : <MatchNight n={n} view={view} setView={setView} openTab={openTab} />;
}

type P = { n: Night; view: View; setView: (v: View) => void; openTab: TabProps["openTab"] };

/** the five of each side for this night: the app's lineup for the next night, else the clans' starters */
function fives(c: CareerData, n: Night, view: View): [Player[], Player[]] {
  const you = { id: "you", name: tr("career:lineup.you"), pos: view.you_pos || "anchor" } as Player;
  const by = (id: string) => c.players.find((p) => p.id === id) ?? (id === "you" ? you : undefined);
  if (view.next && view.next.id === n.id) {
    // (you're one of the five when you play: first, as the mockup has it)
    const home = view.next.you_play !== false && !view.next.home.includes("you") ? ["you", ...view.next.home] : view.next.home;
    return [home.map(by).filter(Boolean) as Player[], view.next.away.map(by).filter(Boolean) as Player[]];
  }
  const start = (clan: string) => c.players.filter((p) => p.clan === clan && !p.bench).slice(0, 5);
  return [start(c.clan.id), start(n.vs)];
}

/** "League match against Rampage Gaming, Sunday 9:00 pm, de_dust2." */
function nightLine(c: CareerData, n: Night, t: T) {
  const round = roundName(c, n);
  const kind = round || nightKind(t, n);
  return t(n.at ? "week2.night.lineAt" : "week2.night.line", { kind, clan: clanName(c, n.vs), map: n.map, when: n.at ? when(n.at) : "" });
}

// ---- 10: match night ----------------------------------------------------------------------

function MatchNight({ n, view, setView, openTab }: P) {
  const [looks, setLooks] = useState(false);
  const { t } = useT("career");
  const c = view.career;
  const a = useNightActions(c, n, setView);
  const [home, away] = fives(c, n, view);
  const clock = view.clock;
  // (rest nights before it pass by themselves when it starts; in Real time they pass on the clock)
  const isNext = clock?.pace === "realtime" ? c.nights.find((x) => x.state !== "done") === n : nextReal(c) === n;
  const closed = clock?.pace === "realtime" && !!n.at && clock.now + clock.openEarly < n.at;
  const coachRole = view.role?.kind === "coach";
  const gameReady = useGameReady().ready;
  const caller = view.role?.caller ?? c.role?.caller ?? "you";
  const callerP = caller === "you" ? undefined : c.players.find((p) => p.id === caller);
  const vs = clanOf(c, n.vs);
  const scout = view.scout && view.scout.clan === n.vs ? view.scout : null;
  // their recent results in the league (real fixtures)
  const theirs = (c.league?.fixtures ?? []).filter((f) => f.score && (f.a === n.vs || f.b === n.vs));
  const theirWins = theirs.filter((f) => (f.a === n.vs ? f.score![0] > f.score![1] : f.score![1] > f.score![0])).length;
  const bench = c.players.find((p) => p.clan === c.clan.id && p.bench);
  const youPlay = view.next?.id === n.id ? view.next.you_play !== false : !coachRole;
  const coopOn = !!(c as { coop?: { on?: boolean } }).coop?.on;
  // the clan channel's last lines: the server console's chat
  // (a new season's first night: the last lines before it, with their season: earlier.tsx)
  const chat = recentClan(view, t, 4);
  const holds = holding(view).length > 0;
  const steps = [
    // (only a question that holds the night stops it, named; the rest take their default: review item 1)
    { done: !holds, title: t("week2.night.steps.locker"), sub: holds ? t("night.holdsWho", { name: waiter(view) }) : view.waiting ? t("night.defaultsNote", { count: view.waiting }) : t("week2.night.steps.lockerOk") },
    { done: false, title: t("week2.night.steps.game"), sub: t("week2.night.steps.gameSub") },
    { done: false, title: t("week2.night.steps.everyone"), sub: t("week2.night.steps.everyoneSub") },
    ...(n.knife ? [{ done: false, title: t("week2.night.steps.knife"), sub: t("week2.night.steps.knifeSub") }] : []),
    { done: false, title: t("week2.night.steps.live"), sub: n.playall ? t("week2.rulesScrim", { rounds: n.maxrounds }) : t("week2.rulesMatch", { rounds: n.maxrounds, win: n.maxrounds / 2 + 1 }) },
    { done: false, title: t("week2.night.steps.half"), sub: t("week2.night.steps.halfSub") },
  ];
  const nowStep = steps.findIndex((s) => !s.done);
  const short = !!view.tryouts && !view.tryouts.ready && n.kind !== "tryout";
  // (the live page's map picture, drawn now while nothing runs: live/useLive.ts)
  useEffect(() => {
    if (isNext && n.state === "next") warmMapPicture(c.id, n.map);
  }, [c.id, n.map, n.state, isNext]);
  return (
    <div className="wk-page wk-nightpage">
      <section className="wk-stage wk-pre">
        <div className="wk-men" aria-hidden="true">
          <div className="wk-side us">{home.map((p) => <Portrait key={p.id} id={p.id} name={p.name} game={c.game} size={112} />)}</div>
          <div className="wk-side them">{away.map((p) => <Portrait key={p.id} id={p.id} name={p.name} game={c.game} size={112} />)}</div>
        </div>
        <div className={`wk-vsbox${isNext && n.state === "next" ? " has-go" : ""}`}>
          <p className="wk-ritn">{t(n.kind === "match" ? "week2.night.title" : "week2.night.titleOther", { kind: nightKind(t, n) })}</p>
          <p className="wk-vsline">{nightLine(c, n, t)} {rulesLine(n, c)}</p>
          {/* (the night's three ways in the stage, on the first screen: under the server log they were
              a screen or two down, the end of every Get ready; UX-d P1) */}
          {isNext && n.state === "next" && (
            <div className="wk-golive wk-golive-stage" data-night-go>
              {holds ? (
                <>
                  <p className="career-warn wk-sm" data-holds>{t("night.holdsWho", { name: waiter(view) })}</p>
                  <button type="button" className="wk-go" onClick={() => toHolding(view, openTab)}>{t("home.answer", { name: waiter(view) })}</button>
                </>
              ) : closed ? (
                <p className="career-warn wk-sm">{t("clock.opensAt", { time: when(n.at! - clock!.openEarly) })}</p>
              ) : (
                <>
                  {!gameReady && <NoGameLine />}
                  {/* (U-022: your own clan short of four: no night but a tryout plays until they're
                      signed (career/mod.rs ready_to_start), so the way to Tryouts comes first) */}
                  {short && (
                    <>
                      <p className="career-warn wk-sm" data-need-four>{t(view.role?.kind === "coach" ? "night.needFourCoach" : "night.needFour", { count: Math.max(1, view.tryouts!.need - view.tryouts!.signed) })}</p>
                      <button type="button" className="wk-go" onClick={() => openTab("tryouts")}>{t("night.openTryouts")}</button>
                    </>
                  )}
                  {/* (co-op on: the ready check and the co-op night's start lead, as on Home's day card, and
                    the three below play it without your friends, said so and not the main button; UX-d P2) */}
                <CoopTonight view={view} n={n} setView={setView} openTab={openTab} />
                {coopOn && <p className="wk-sm wk-golive-solo" data-solo-ways>{t("night.withoutFriends")}</p>}
                {!(coachRole && n.kind !== "tryout") && <BusyButton className={short || coopOn ? "wk-btn" : "wk-go"} busy={a.starting} label={t("night.playIt")} busyLabel={a.startingLabel ?? t("night.starting")} disabled={!ON_THIS_COMPUTER || !gameReady || short} onClick={() => a.start("play")} />}
                  <button type="button" className="wk-btn" disabled={!ON_THIS_COMPUTER || !gameReady || a.starting || short} onClick={() => a.start("watch")}>{t("night.watch")}</button>
                  <button type="button" className="wk-btn" disabled={!ON_THIS_COMPUTER || !gameReady || a.starting || short} onClick={() => a.start("skip")}>{t("week2.skip")}</button>
                </>
              )}
            </div>
          )}
          {isNext && n.state === "next" && !holds && !closed && !short && <p className="wk-sm wk-golive-note">{t(coachRole ? "night.playNoteCoach" : "night.playNote")} <DocsLink to="career-three-ways" what={t("week2.night.title")} /></p>}
        </div>
        {clock?.pace === "realtime" && n.at && n.state === "next" && <div className="wk-shotc">{n.at > clock.now ? until(n.at, clock.now) : t("clock.onNow")}<small>{when(n.at)}</small></div>}
      </section>
      <ol className="wk-rit" style={{ gridTemplateColumns: `repeat(${steps.length}, minmax(0, 1fr))` }}>
        {steps.map((s, i) => (
          <li key={i} className={s.done ? "done" : i === nowStep && isNext ? "now" : ""}>
            <span className={`wk-pin ${s.done ? "ok" : ""}`}>{s.done ? "✓" : i + 1}</span>
            <span><b>{s.title}</b><small className="wk-dim">{s.sub}</small></span>
          </li>
        ))}
      </ol>
      <section className="wk-three wk-three-night">
        <div className="wk-box">
          <h2>{t("week2.night.server")}</h2>
          <div className="wk-con" role="log">
            <div className="sys">{t("week2.night.conVs", { us: c.clan.name, them: clanName(c, n.vs), map: n.map })}</div>
            <div className="sys">{rulesLine(n, c)}</div>
            {/* (the clan's channel under the server's lines, said as such: not server chat; C-025) */}
            {chat.length > 0 && <div className="sys wk-con-chan">{t("week2.night.conChan", { chan: `#${slug(c.clan.name)}` })}</div>}
            {chat.map((x, i) => x.kind === "season" ? <div key={`s${i}`} className="sys wk-con-season">— {x.name} —</div> : ((m) => (
              <div key={m.n} className="wk-con-irc">&lt;{m.who === "you" ? t("lineup.you") : c.players.find((p) => p.id === m.who)?.name ?? m.who}&gt; {t(gk(m.key, m.args?.g, m.args?.off), { ...(m.args as Record<string, string>), chan: slug(c.clan.name) })}</div>
            ))(x.m))}
            {view.recordings && view.recordings.keep !== 0 && <div className="sys">* {t("week2.night.conRecorded")}</div>}
          </div>
        </div>
        <div className="wk-box">
          <h2>{t("week2.night.caller")}</h2>
          <div className="wk-tt">
            <Portrait id={callerP?.id ?? "you"} name={callerP?.name ?? t("lineup.you")} game={c.game} size={96} />
            <div>
              <p className="wk-quote">{callerP ? <><b className="wk-ok">{callerP.name}</b>: {t("week2.night.callsTonight")}</> : t("week2.night.youCall")}</p>
              <p className="wk-sm wk-dim">{callerP ? t(gk("role.howToCall", callerP.g), { name: callerP.name }) : t("role.callerInfo")}</p>
            </div>
          </div>
          <dl className="wk-sumd">
            <dt>{t("week2.night.yourSpot")}</dt>
            <dd>{youPlay ? t(`lineup.pos.${view.you_pos || "anchor"}`) : !bench ? t("week2.night.fourOfYou") : coachRole ? t("week2.night.coachSpot") : t("week2.night.benchPlays", { name: bench.name })}</dd>
            {view.knows?.plans && view.knows.plans.length > 0 && (
              <>
                <dt>{t("week2.night.book")}</dt>
                <dd>{view.knows.plans.slice(0, 4).join(", ")}</dd>
              </>
            )}
            {scout && (
              <>
                <dt>{t("week2.night.theirHabit")}</dt>
                <dd>{t("week2.night.habit", { site: scout.t_site || "-", plan: scout.t[0]?.plan ?? "-", runs: scout.t[0]?.runs ?? 0 })}</dd>
              </>
            )}
          </dl>
          {/* (you call: no "suggest it to the caller"; F-17) */}
          <p className="wk-sm wk-dim wk-callnote">{t(callerP ? "week2.night.callsOpen" : "week2.night.callsYours")}</p>
        </div>
        <div className="wk-box">
          <h2>{t("week2.night.tonight")}</h2>
          <ul className="wk-cons wk-cons-lg">
            {home.slice(0, 1).map((p) => (
              <li key={p.id}><Portrait id={p.id} name={p.name} game={c.game} size={40} /><span className="wk-ok">{t("week2.night.fivePlay", { names: home.map((x) => (x.id === "you" ? t("lineup.you") : x.name)).join(", ") })}</span></li>
            ))}
            {!youPlay && !coachRole && bench && <li><Portrait id={bench.id} name={bench.name} game={c.game} size={40} /><span>{t("week2.night.benchPlays", { name: bench.name })}</span></li>}
            {view.recordings && <li><span className="wk-lg"><Crest clan={c.clan} size={36} /></span><span>{t(view.recordings.keep !== 0 ? (view.career.league?.level === "quick" ? "week2.night.recordedNotQuick" : "week2.night.recorded") : "week2.night.notRecorded")}</span></li>}
            {vs && theirs.length > 0 && <li><span className="wk-lg"><Crest clan={vs} size={36} /></span><span className={theirWins * 2 > theirs.length ? "wk-bad" : ""}>{t("week2.night.theirForm", { clan: vs.name, won: theirWins, count: theirs.length })}{scout?.t_site ? ` ${t("week2.night.theyStack", { site: scout.t_site })}` : ""}</span></li>}
            {holds ? <li><span className="wk-lg">!</span><span className="career-warn">{t("night.holdsWho", { name: waiter(view) })}</span></li> : view.waiting > 0 && <li><span className="wk-lg">!</span><span className="wk-dim">{t("night.defaultsNote", { count: view.waiting })}</span></li>}
            {n.note && <li><span className="wk-lg">!</span><span className="career-warn">{n.note}</span></li>}
          </ul>
          {youPlay && <TrailTonight careerId={c.id} n={n} />}
          <div className="wk-row wk-tonight-btns">
            <button type="button" className="wk-btn" onClick={() => setLooks(true)}>{t("week2.night.overlay")}</button>
            {/* (careerux: no Overlay page in Career: what it looks like opens over this page) */}
            {looks && (
              <Sheet label={t("week2.night.overlay")} onClose={() => setLooks(false)} className="sheet overlay-looks-sheet">
                <OverlayTab view={view} setView={setView} openTab={openTab} />
              </Sheet>
            )}
            <button type="button" className="wk-btn" onClick={() => openTab("week")}>{t("week2.back")}</button>
          </div>
        </div>
      </section>
    </div>
  );
}

/** The plan trail tonight (/api/career/:id/trail): your clan's plans and the trail to your part of
 *  them, or plainly why there's none on this map; with its switch, the same as Team > Your role's */
type TrailInfo = { ok: boolean; why?: string; map?: string; t?: string[]; ct?: string[] };
function TrailTonight({ careerId, n }: { careerId: string; n: Night }) {
  const { t } = useT("career");
  const [info, setInfo] = useState<TrailInfo | null>(null);
  useEffect(() => {
    let gone = false;
    getJson<TrailInfo>(`/api/career/${encodeURIComponent(careerId)}/trail?night=${encodeURIComponent(n.id)}`)
      .then((d) => !gone && setInfo(d))
      .catch(() => !gone && setInfo(null));
    return () => {
      gone = true;
    };
  }, [careerId, n.id, n.map]);
  // (a tryout plays as bots do; nothing to say without the game here)
  if (!info || (!info.ok && !["nav", "sites", "map", "brain"].includes(info.why ?? ""))) return null;
  const list = (v?: string[]) => (v ?? []).slice(0, 2).join(", ");
  return (
    <div className="wk-trail" data-testid="trail-tonight">
      {info.ok ? (
        <p className="wk-sm">{info.t?.length && info.ct?.length ? t("week2.night.trailOn", { t: list(info.t), ct: list(info.ct) }) : t("week2.night.trailOnCaller")}</p>
      ) : (
        <>
          <p className="wk-sm career-warn">{t("week2.night.trailNone")}</p>
          <p className="wk-sm wk-dim">{t(`week2.night.trailWhy.${info.why}`, { map: info.map ?? n.map })}</p>
        </>
      )}
      {info.ok && <TrailSwitch career />}
    </div>
  );
}

// ---- 11: the match, while it's on ---------------------------------------------------------

/** The rounds as they come in, from the live score between polls (kept for the night's try): 0
 *  yours, 1 theirs, -2 a round played before the page saw it (or two at once: their order isn't
 *  known). A stopped night has its rounds. */
const UNKNOWN = -2;
function useRounds(n: Night, view: View) {
  const key = `ls.career.rounds.${n.id}.${n.starts}`;
  type Seen = { rounds: number[]; last: [number, number] | null };
  const read = (): Seen => {
    try {
      return JSON.parse(sessionStorage.getItem(key) ?? "null") ?? { rounds: [], last: null };
    } catch {
      return { rounds: [], last: null };
    }
  };
  const [seen, setSeen] = useState<Seen>(read);
  const live = n.state === "playing" || n.state === "simulating" ? view.live : null;
  useEffect(() => {
    if (!live) return;
    // (open before the rounds began, in warmup or the knife round: every round is seen from 0:0,
    // not "before you opened this page"; C-025)
    if (live.phase !== "live") {
      if (!seen.last) {
        const next = { rounds: [], last: [0, 0] as [number, number] };
        setSeen(next);
        try {
          sessionStorage.setItem(key, JSON.stringify(next));
        } catch {
          /* private window */
        }
      }
      return;
    }
    const [us, them] = live.score;
    const last = seen.last;
    if (last && last[0] === us && last[1] === them) return;
    const du = last ? us - last[0] : -1, dt = last ? them - last[1] : -1;
    let rounds: number[];
    if (!last || du < 0 || dt < 0) rounds = Array(us + them).fill(UNKNOWN);
    else if (du > 0 && dt > 0) rounds = [...seen.rounds, ...Array(du + dt).fill(UNKNOWN)];
    else rounds = [...seen.rounds, ...Array(du + dt).fill(du > 0 ? 0 : 1)];
    const next = { rounds, last: [us, them] as [number, number] };
    setSeen(next);
    try {
      sessionStorage.setItem(key, JSON.stringify(next));
    } catch {
      /* private window */
    }
  }, [live?.score[0], live?.score[1], live?.phase]);
  if (n.state === "stopped" && n.so_far) return n.so_far.log.map((r: Round) => r.w);
  return seen.rounds;
}

function MatchLive({ n, view, setView, openTab }: P) {
  const [looks, setLooks] = useState(false);
  // color vision (Settings › Accessibility): its won/lost colors, and lost rounds hatched
  const cvd = useCvd();
  const { t } = useT("career");
  const c = view.career;
  const a = useNightActions(c, n, setView);
  const coachRole = view.role?.kind === "coach";
  // (the game itself, as Home's card judges it: closed before the match went live, there's no result
  // coming and the page says so, with the way on; K-20)
  const { state: gs } = useGameState();
  const game = n.state === "playing" ? view.game ?? null : null;
  const gameOpen = !!game?.running || (!!gs && (gs.online || !!gs.game_open));
  const booting = !gameOpen && !game?.seen && (game?.since ?? Infinity) < 300;
  const closedNoResult = n.state === "playing" && n.how !== "coop" && !game?.missed && !gameOpen && !booting;
  const [home, away] = fives(c, n, view);
  const live = n.state === "playing" || n.state === "simulating" ? view.live : null;
  const sim = n.state === "simulating" ? view.sim ?? null : null;
  const so = n.so_far;
  const rounds = useRounds(n, view);
  const score: [number, number] = live?.phase === "live" ? live.score : so ? [so.log.filter((r) => r.w === 0).length, so.log.filter((r) => r.w === 1).length] : [rounds.filter((w) => w === 0).length, rounds.filter((w) => w === 1).length];
  const round = live?.phase === "live" ? live.round + 1 : rounds.length + 1;
  const half = live ? live.half : 0;
  const speed = view.speed ?? 3;
  const vs = clanOf(c, n.vs);
  const posName = (p: Player) => (p.pos ? t(`lineup.pos.${p.pos}`) : "");
  // the map, the kill feed, kills and deaths (live/): while the night is on
  const on = n.state === "playing" || n.state === "simulating";
  const which = { night: n.id };
  const { feed, kills } = useLive(c.id, which, on);
  // (bots playing it on the hidden server: slower while you watch, 1x unless you pick more; not a co-op night, played in real time)
  const hidden = n.state === "simulating" && n.how !== "coop";
  const [watchAt, setWatchAt] = useState(1);
  useWatchSpeed(c.id, which, hidden, watchAt);
  const mapOn = !!feed?.on && !!feed.recording;
  const fp = (p: Player, us: boolean): LivePlayer | undefined => feed?.players?.find((x) => x.clan === (us ? 0 : 1) && (x.id === p.id || (p.id === "you" && x.id === "you")));
  // each clan's side now, from the game (the score boxes take their colors)
  const sides = feed?.sides && feed.sides[0] ? feed.sides : (["T", "CT"] as const);
  const nowSpeed = feed?.speed?.now ?? speed;
  const phase =
    n.state === "stopped"
      ? t("night.stoppedAt", { round: so?.log.length ?? 0, us: score[0], them: score[1] })
      : live?.phase === "live"
        ? n.state === "simulating"
          ? hidden && feed?.speed && feed.speed.now < feed.speed.own
            ? t("live.watchingAt", { speed: nowSpeed })
            : t("night.simulating", { speed })
          : n.how === "watch"
            ? t("night.watching")
            : t("night.playing")
        : live
          ? t("night.liveWarmup")
          : sim?.run.detail || (n.state === "simulating" ? t("night.simPreparing") : t("night.gameStarting"));
  // the lead, round by round, for the line over the boxes: from the last round the page didn't
  // see (its lead is the score's, less the rounds seen after it)
  const total = Math.max(n.maxrounds, rounds.length);
  const from = rounds.lastIndexOf(UNKNOWN) + 1;
  const tail = rounds.slice(from);
  let d = score[0] - score[1] - tail.reduce((s2, w) => s2 + (w === 0 ? 1 : w === 1 ? -1 : 0), 0);
  const lead = [d, ...tail.map((w) => (d += w === 0 ? 1 : w === 1 ? -1 : 0))];
  const maxd = Math.max(6, ...lead.map(Math.abs));
  const cw = 900 / total;
  const pts = lead.map((v, i) => `${from === 0 && i === 0 ? 0 : (from + i - 0.5) * cw},${52 - (v / maxd) * 38}`).join(" ");
  const lastPt = [(from + lead.length - 1.5) * cw, 52 - (lead[lead.length - 1] / maxd) * 38];
  const firstX = from === 0 ? 0 : (from - 0.5) * cw;
  const said = rounds
    .map((w, i) => ({ w, i }))
    .filter((x) => x.w === 0 || x.w === 1)
    .slice(-4)
    .map(({ w, i }) => t("week2.match.roundTo", { n: i + 1, clan: w === 0 ? c.clan.name : clanName(c, n.vs) }));
  const before = from > 0 ? t("week2.match.before", { count: from }) : "";
  const side = (p: Player, us: boolean) => {
    const lp = fp(p, us);
    return (
      <div key={p.id} className={`wk-pl ${us ? "us" : "them"}${mapOn && lp && !lp.alive ? " dead" : ""}${lp?.side ? ` s${lp.side}` : ""}`} data-testid="live-player">
        <Portrait id={p.id} name={p.name} game={c.game} size={52} />
        <span className="wk-nm"><b>{p.id === "you" ? t("lineup.you") : p.name}</b><span className="wk-sm wk-dim">{posName(p)}</span></span>
        <KD p={lp} />
      </div>
    );
  };
  // what the page says under the map, or in the middle without it
  const parts = (
    <>
      {sim && sim.active && (
        <>
          <div className="wk-prog wk-prog-big" role="progressbar" aria-label={t("night.simulating", { speed })} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round((sim.fraction ?? 0) * 100)}>
            <i style={{ width: `${Math.round((sim.fraction ?? 0) * 100)}%` }} />
          </div>
          <p className="wk-sm wk-dim">{t("week2.match.left", { count: Math.max(1, Math.round(sim.left / 60)) })}</p>
        </>
      )}
      {n.state === "playing" && game?.missed && <p className="career-warn wk-sm" role="alert">{t("night.missed")}</p>}
      {n.state === "playing" && !closedNoResult && !game?.missed && <p className="wk-sm wk-dim">{n.how === "watch" ? t("night.watchInGame") : t("night.playInGame")}</p>}
      {closedNoResult && (
        <div data-testid="night-closed">
          <p className="career-warn wk-sm">{t("night.noResult")}</p>
          {/* (only when nothing went live: a live night whose game closed is a stopped one, from its round) */}
          {!live && <p className="wk-sm wk-dim">{t("night.playAgainNote")}</p>}
          <BusyButton className="wk-go" busy={a.starting} label={t("night.playAgain")} busyLabel={a.startingLabel ?? t("night.starting")} disabled={!ON_THIS_COMPUTER} onClick={() => a.start(n.how === "watch" ? "watch" : "play")} />
        </div>
      )}
      {n.state === "playing" && (n.how === "play" || n.how === "watch") && live?.phase === "live" && <CallBox c={c} plans={view.knows?.plans ?? []} night={n.id} side={live?.side} caller={view.role?.caller ?? "you"} down={!!feed?.players?.some((p) => p.id === view.role?.caller && p.id !== "you" && !p.alive)} />}
      {(n.state === "playing" || n.state === "simulating") && <HalfTimeNotes c={c} n={n} talk={!!view.talk} />}
    </>
  );
  return (
    <div className="wk-page wk-matchpage">
      <section className="wk-bc" aria-live="polite">
        <div className="wk-sb">
          <div className="wk-cl">
            <Crest clan={c.clan} size={62} />
            <div><b>{c.clan.name}</b><span className="wk-T">{t(half >= 2 ? "week2.match.second" : "week2.match.first")}</span></div>
          </div>
          <div className="wk-mid">
            <div className={`wk-sc ${sides[0] || "T"}`} data-testid="score-us">{score[0]}</div>
            <div className="wk-ck"><b>{t("week2.match.round", { n: Math.min(round, total) })}</b><span className="wk-dim">{n.map}</span></div>
            <div className={`wk-sc ${sides[1] || "CT"}`} data-testid="score-them">{score[1]}</div>
          </div>
          <div className="wk-cl r">
            {vs && <Crest clan={vs} size={62} />}
            <div><b>{clanName(c, n.vs)}</b><span className="wk-CT">{roundName(c, n) || nightKind(t, n)}</span></div>
          </div>
        </div>
        <div className="wk-arena">
          <div className="wk-ros">{home.map((p) => side(p, true))}</div>
          <div className={`wk-view${mapOn ? " lv-on" : ""}`}>
            {mapOn && feed ? (
              <div className="lv-col">
                <LiveMap career={c.id} feed={feed} kills={kills} label={phase} />
                <div className="lv-under">{parts}</div>
              </div>
            ) : (
            <>
            <div className="wk-hltv">{phase}</div>
            <div className="wk-view-body">
              <p className="wk-view-score">{score[0]} : {score[1]}</p>
              {live?.phase === "live" && <p className="career-live-score wk-dim">{t("night.liveScore", { round: live.round + 1, max: live.maxrounds, us: live.score[0], them: live.score[1] })}</p>}
              {parts}
              {on && feed?.why === "norecorder" && <p className="wk-sm career-warn" data-testid="live-norecorder">{t("live.noRecorder")}</p>}
              {n.state === "stopped" && (
                <>
                  <StopNote n={n} hard={view.consequences?.level === "hardcore"} />
                  <p className="wk-sm wk-dim">{t("night.goOnNote")}</p>
                  <div className="wk-row wk-dact">
                    {/* (the Coach doesn't play: going on is watching it) */}
                    {coachRole && n.kind !== "tryout" ? (
                      <BusyButton className="wk-go" busy={a.starting} label={t("night.goOnWatch")} busyLabel={a.startingLabel ?? t("night.starting")} disabled={!ON_THIS_COMPUTER} onClick={() => a.start("watch", true)} />
                    ) : (
                      <>
                        <BusyButton className="wk-go" busy={a.starting} label={t("night.goOnPlay")} busyLabel={a.startingLabel ?? t("night.starting")} disabled={!ON_THIS_COMPUTER} onClick={() => a.start("play", true)} />
                        <button type="button" className="wk-btn" disabled={!ON_THIS_COMPUTER || a.starting} onClick={() => a.start("watch", true)}>{t("night.watch")}</button>
                      </>
                    )}
                    <button type="button" className="wk-btn" disabled={!ON_THIS_COMPUTER || a.starting} onClick={() => a.start("skip", true)}>{t("week2.skip")}</button>
                  </div>
                </>
              )}
            </div>
            </>
            )}
          </div>
          <div className="wk-ros r">{away.map((p) => side(p, false))}</div>
        </div>
        <div className="wk-strip">
          <div className="wk-rounds">
            <svg viewBox="0 0 900 120" preserveAspectRatio="none" role="img" aria-label={t("week2.match.leadLabel")}>
              <path d="M0 52H900" stroke="#59634e" strokeWidth="1.5" />
              <path d={`M${(total / 2) * cw} 4V102`} stroke="#59634e" strokeWidth="1.5" strokeDasharray="4 4" />
              {lead.length > 1 && <polygon points={`${firstX},52 ${pts} ${lastPt[0]},52`} fill="rgba(217,207,141,.2)" />}
              {lead.length > 1 && <polyline points={pts} fill="none" stroke="#d9cf8d" strokeWidth="3" />}
              {rounds.length > 0 && <rect x={Math.max(0, lastPt[0] - 5)} y={lastPt[1] - 5} width="10" height="10" fill="#fff6c4" />}
              {Array.from({ length: total }, (_, i) => (
                <rect key={i} x={i * cw + 3} y="106" width={Math.max(1, cw - 6)} height="12" fill={i < rounds.length ? (rounds[i] === 0 ? cvdColor("win", "#c3d49b", cvd) : rounds[i] === 1 ? cvdColor("loss", "#e0785a", cvd) : "#6a745d") : "#3b4435"} />
              ))}
              {cvd !== "normal" && (
                <>
                  <defs>
                    <pattern id="mn-lost" width="6" height="6" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
                      <rect width="2.5" height="6" fill="rgba(0,0,0,.4)" />
                    </pattern>
                  </defs>
                  {rounds.map((r, i) => r === 1 && <rect key={`h${i}`} x={i * cw + 3} y="106" width={Math.max(1, cw - 6)} height="12" fill="url(#mn-lost)" />)}
                </>
              )}
            </svg>
          </div>
          <div className="wk-say" aria-live="off">
            {before && <div>{before}</div>}
            {said.map((s2, i) => <div key={i}>{s2}</div>)}
            {!said.length && <div>{t("week2.match.noRounds")}</div>}
          </div>
        </div>
        <div className="wk-ctl">
          {n.state === "simulating" && <BusyButton className="wk-btn" busy={a.stopping} label={t("night.stop")} busyLabel={t("night.stopping")} onClick={a.stop} />}
          {hidden && feed?.speed && <SpeedPick own={feed.speed.own} value={watchAt} set={setWatchAt} />}
          {/* (careerux: during a night too, what the overlay looks like over the game) */}
          <button type="button" className="wk-btn" onClick={() => setLooks(true)}>{t("week2.night.overlay")}</button>
          {looks && (
            <Sheet label={t("week2.night.overlay")} onClose={() => setLooks(false)} className="sheet overlay-looks-sheet">
              <OverlayTab view={view} setView={setView} openTab={openTab} />
            </Sheet>
          )}
          <button type="button" className="wk-btn" onClick={() => openTab("week")}>{t("week2.back")}</button>
          <span>{n.playall ? t("week2.rulesScrim", { rounds: n.maxrounds }) : t("week2.match.firstTo", { win: n.maxrounds / 2 + 1 })}</span>
        </div>
      </section>
    </div>
  );
}
