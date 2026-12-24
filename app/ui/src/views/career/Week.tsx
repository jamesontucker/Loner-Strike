// The Week tab (mockup v5 06-week): the week's seven days with tonight's night, how the week
// goes, the league's results coming in, what bots are playing now, and your scrim reputation.
import { ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { fmtDate, useT } from "../../i18n";
import { useGameState } from "../../queries";
import { BusyButton, useToast } from "../../ui";
import { CoopRejoin, CoopTonight } from "./coop/CoopHost";
import { Crest } from "./art";
import { ClockControls, rulesLine, until, when } from "./parts";
import type { TabProps } from "./tabProps";
import { failed, oldWaiting, type Fail, type Career as CareerData, type Clock, type Fate, type Night, type RoleView, type View } from "./types";
import { clanName, clanOf, feed, goTo, pick, howLine, minuteTime, monFirst, outcomeOf, roundName, rulesShort, timeOf, useNightActions, useReplay, weekDays, nightOf, NoGameLine, HiddenServerOffer, useGameReady, type Day, type DayItem } from "./weekKit";
import "./week.css";
import MoreLinks from "./more/Links";
import { kindOf, nightKind } from "./more/leagueKit";
import { dayKind, MoreNightLine, RestNight, RestPanels, RestUpNext } from "./more/WeekMore";
import { noteText, StopHistory, StopNote } from "./stops";
import CareerReminders from "../notify/CareerReminders";
import { GuideHandoff, HARD_GO, NeedsYou, readyStart, stepKey, toHolding, useGuide, waiter } from "./home";
import { Glance, NewNote, NewSeason } from "./homeStatus";
import { startReady } from "./nav";
import { gameOf, KeepButton } from "./live/WatchMatch";

export type Reputation = { level: string; score: number; lines: { good: boolean; key: string; args: Record<string, string | number> }[] };

export default function Week({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const { days, tonight } = weekDays(c, view.clock);
  // (Hardcore's own warnings are in Needs you, each with where to act; the rest stay here)
  const hard = view.consequences?.level === "hardcore";
  const warnings = (view.consequences?.warnings ?? []).filter((w) => !(hard && HARD_GO[w.key]));
  const tonightDay = days.find((d) => d.items.some((x) => nightOf(x) === tonight));
  const dayName = (d: Day | undefined) => (d?.date ? fmtDate(d.date, { weekday: "long" }) : "");
  const realtime = view.clock?.pace === "realtime";
  const guide = useGuide(view);
  // (free days in a row: one narrow card for the run of them, so the week strip is about the nights)
  const shown = stripOf(days);
  const cols = shown.map((x) => (x.kind === "free" ? "minmax(0, .5fr)" : x.d.items[0]?.kind === "night" ? "minmax(0, 1fr)" : "minmax(0, .42fr)")).join(" ");
  return (
    <div className="wk-page wk-week">
      <MoreLinks view={view} openTab={openTab} tab="week" />
      {/* the phone: the computer's notifications for this career, and its next night */}
      {!ON_THIS_COMPUTER && <CareerReminders career={c.id} />}
      {/* Home (careerux): the one next thing first, then what waits for you, then the week */}
      <section className="hm-top">
        {tonight && kindOf(tonight) === "rest" && (
          <div className="hm-next wk-box">
            <div className="hm-next-text">
              <span className="hm-lbl">{t("home.nextUp", { day: dayName(tonightDay) })}</span>
              <b className="hm-what">{t("home.restNight")}</b>
            </div>
            <RestUpNext view={view} setView={setView} openTab={openTab} tonight={tonight} />
          </div>
        )}
        {tonight && kindOf(tonight) !== "rest" && (
          <div className="hm-next wk-box">
            {clanOf(c, tonight.vs) && <Crest clan={clanOf(c, tonight.vs)!} size={64} />}
            <div className="hm-next-text">
              <span className="hm-lbl">{t("home.nextUp", { day: dayName(tonightDay) })} · {nightKind(t, tonight)}</span>
              <b className="hm-what">{t("night.vs", { clan: clanName(c, tonight.vs) })}</b>
              <span className="wk-dim">{tonight.map} · {t(nextLine(tonight))}</span>
            </div>
            {/* (one next step: the guide's while it runs; else, when a question in the Locker room holds the
                night, answering it comes first, opened on it; the deck's and the Career additions' questions
                never block: they take their default) */}
            {guide.cur ? (
              <span className="hm-go">
                <button type="button" className="wk-go" onClick={() => (guide.cur!.id === "ready" || guide.cur!.id === "match" ? (startReady(), pick("night", tonight.id), openTab(readyStart(tonight))) : openTab(guide.cur!.page))}>{t(`guide.steps.${stepKey(guide.cur)}.go`)}</button>
                <small className="wk-dim">{t("home.guideStep", { n: guide.at + 1 })}</small>
              </span>
            ) : view.tryouts && !view.tryouts.ready && tonight.kind !== "tryout" && tonight.state === "next" ? (
              /* (your own clan short of four: no night starts until they're signed, so that's the next thing) */
              <span className="hm-go">
                <button type="button" className="wk-go" onClick={() => openTab("tryouts")}>{t("home.signFirst", { count: Math.max(1, view.tryouts.need - view.tryouts.signed) })}</button>
                <small className="wk-dim">{t(view.role?.kind === "coach" ? "home.signFirstNoteCoach" : "home.signFirstNote", { day: dayName(tonightDay) })}</small>
              </span>
            ) : oldWaiting(c) && tonight.state === "next" ? (
              <span className="hm-go">
                <button type="button" className="wk-go" onClick={() => toHolding(view, openTab)}>{t("home.answer", { name: waiter(view) })}</button>
                <small className="wk-dim">{t("home.lockerThenReady")}</small>
              </span>
            ) : tonight.state === "next" ? (
              // (F-28: after the first match night, Play it is the main button and Get ready the
              // second; before it, and whenever it can't start from here, Get ready leads)
              <NextUpGo view={view} n={tonight} setView={setView} openTab={openTab} day={dayName(tonightDay)} />
            ) : (
              <button type="button" className="wk-go" onClick={() => goTo(openTab, "night", tonight.id)}>{t("home.toTonight")}</button>
            )}
          </div>
        )}
        {/* (CAREER-IA M2: the season over leads Home: how it ended, and what's wrong) */}
        {!tonight && (
          <div className="hm-next wk-box hm-ended" data-season-over>
            <div className="hm-next-text">
              <span className="hm-lbl">{t("home.seasonOver", { season: t(`seasons.${c.season || "spring"}`), year: c.year })}</span>
              <b className="hm-what">{c.league?.ended ? t(`league2.endedTitle.${c.league.ended}`) : t("night.allDone")}</b>
              <span className="wk-dim">{c.league ? t("home.seasonOverLine") : t("night.allDone")}</span>
              {warnings.map((w) => (
                <span key={w.key} className={w.key === "leaving" ? "wk-sm" : "wk-sm career-warn"}>
                  <b>{t(`warnings.${w.key}.title`)}</b> {t(`warnings.${w.key}.text`, w.args as Record<string, string | number>)}
                </span>
              ))}
            </div>
            {c.league && <button type="button" className="wk-go" onClick={() => openTab("league")}>{t("week2.toSeasonEnd")}</button>}
          </div>
        )}
        <NeedsYou view={view} openTab={openTab} />
      </section>
      {!guide.cur && <GuideHandoff view={view} />}
      <NewSeason view={view} openTab={openTab} />
      <NewNote view={view} openTab={openTab} guide={!!guide.cur} />
      <Glance view={view} openTab={openTab} />
      <section className="wk-hdr hm-weekhead">
        <div>
          <h2>{t("week2.title")}</h2>
          <p className="wk-dim">
            {t("header.when", { season: t(`seasons.${c.season || "spring"}`), year: c.year, week: c.week })}. {realtime ? t("week2.paceRealtime") : t("week2.paceOwn")}
          </p>
        </div>
      </section>
      {warnings.length > 0 && !!tonight && (
        <section className="panel career-warnings" role="status">
          {warnings.map((w) => (
            <p key={w.key} className={w.key === "leaving" ? "" : "career-warn"}>
              <b>{t(`warnings.${w.key}.title`)}</b> {t(`warnings.${w.key}.text`, w.args as Record<string, string | number>)}
            </p>
          ))}
        </section>
      )}
      <ol className="wk-days hm-days" style={{ ["--wk-cols" as string]: cols }} aria-label={t("week2.daysLabel")}>
        {shown.map((x) => (x.kind === "free" ? <FreeDays key={x.days[0].dow} days={x.days} /> : <DayCard key={x.d.dow} d={x.d} view={view} tonight={tonight} setView={setView} openTab={openTab} />))}
      </ol>
      {/* (careerux: the rhythm line only for Real time, where it says your match nights; on your own
          pace the days above already show it) */}
      {realtime && <Rhythm days={days} clock={view.clock} />}
      <RestPanels view={view} />
      {realtime && tonight?.at && tonight.state === "next" && view.clock && (
        <div className="wk-tonight-clock">
          <ClockControls c={c} n={tonight} clock={view.clock} setView={setView} />
        </div>
      )}
      {/* (careerux: only what has something in it: no empty boxes in week 1) */}
      <section className="wk-three">
        {feed(c).length > 0 && <ResultsFeed c={c} openTab={openTab} />}
        {c.league?.simProblem && <SimProblemBox view={view} setView={setView} />}
        {(c.nights.some((n) => n.state === "simulating") || !!c.league?.running) && <BotsPlaying view={view} setView={setView} openTab={openTab} />}
        {/* (scrim reputation: League's page now) */}
      </section>
      {/* (Real time's settings live in Career settings: one line here; F-11) */}
      {realtime && view.clock && (
        <p className="wk-sm wk-dim" data-realtime-line>
          {t("week2.realtimeLine")} <button type="button" className="link inline" onClick={() => openTab("settings")}>{t("week2.realtimeSettings")}</button>
        </p>
      )}
    </div>
  );
}

/** "Scrims on Wed, matches on Sun [Suggested rhythm] Your match nights: Wed and Sun, 7:30 pm" */
function Rhythm({ days, clock }: { days: Day[]; clock?: Clock }) {
  const { t } = useT("career");
  const short = (d: Day) => (d.date ? fmtDate(d.date, { weekday: "short" }) : "");
  const list = (xs: string[]) => (xs.length > 1 ? t("week2.and", { list: xs.slice(0, -1).join(", "), last: xs[xs.length - 1] }) : xs[0] ?? "");
  const of = (kind: string) => days.filter((d) => d.items.some((x) => nightOf(x)?.kind === kind)).map(short);
  const scrims = of("scrim"), matches = of("match");
  const mine = clock ? [...clock.days].map(monFirst).sort((a, b) => a - b).map((i) => short(days[i])) : [];
  const moved = clock && (clock.minute !== 19 * 60 + 30 || [...clock.days].sort().join() !== "0,3");
  return (
    <p className="wk-sm wk-dim wk-rhythm">
      {scrims.length > 0 && <>{t("week2.scrimsOn", { days: list(scrims) })}{matches.length > 0 ? ", " : " "}</>}
      {matches.length > 0 && <>{t("week2.matchesOn", { days: list(matches) })} </>}
      <span className="wk-idea">{t("week2.suggested")}</span>{" "}
      {clock && (clock.pace === "realtime" ? t("week2.yourNights", { days: list(mine), time: minuteTime(clock.minute) }) : t("week2.ownNights"))}
      {clock?.pace === "realtime" && moved && <> {t("week2.movedDefault", { time: minuteTime(19 * 60 + 30) })}</>}
    </p>
  );
}

/** The strip's cards: each day with something on it, and each run of plain free days as one */
type Shown = { kind: "day"; d: Day } | { kind: "free"; days: Day[] };
function stripOf(days: Day[]): Shown[] {
  const out: Shown[] = [];
  for (const d of days) {
    const free = d.items.length === 1 && d.items[0].kind === "rest" && !d.items[0].text;
    const last = out[out.length - 1];
    if (free && last?.kind === "free") last.days.push(d);
    else out.push(free ? { kind: "free", days: [d] } : { kind: "day", d });
  }
  return out;
}

/** A run of free days ("Mon - Tue, Feb 16 - 17: free days, nothing on") */
function FreeDays({ days }: { days: Day[] }) {
  const { t } = useT("career");
  const first = days[0], last = days[days.length - 1];
  const wd = (d: Day) => (d.date ? fmtDate(d.date, { weekday: "short" }) : "");
  const md = (d: Day) => (d.date ? fmtDate(d.date, { month: "short", day: "numeric" }) : "");
  const many = days.length > 1;
  return (
    <li className="wk-day rest wk-free" data-days={days.length}>
      <header>
        <b>{many ? t("week2.dayRange", { from: wd(first), to: wd(last) }) : wd(first)}</b>
        <span className="wk-dim">{many ? t("week2.dayRange", { from: md(first), to: md(last) }) : md(first)}</span>
      </header>
      <span className="wk-kind">{t("week2.freeDays", { count: days.length })}</span>
      <p className="wk-sm wk-dim">{t("week2.freeText")}</p>
    </li>
  );
}

/** One day of the week: its night (or rest), with what you can do about it */
function DayCard({ d, view, tonight, setView, openTab }: { d: Day; view: View; tonight: Night | undefined; setView: (v: View) => void; openTab: TabProps["openTab"] }) {
  const { t } = useT("career");
  // (Real time: "tonight" only on today's date, not on a night days away; K-29)
  const clock = view.clock;
  const today = clock?.pace === "realtime" && clock.now ? new Date(clock.now * 1000).toDateString() : null;
  const head = (now: boolean) => (
    <header>
      <b>
        {d.date ? fmtDate(d.date, { weekday: "short" }) : ""}
        {now && (!today || d.date?.toDateString() === today) && <small className="wk-tonight">{t("week2.tonight")}</small>}
      </b>
      <span className="wk-dim">{d.date ? fmtDate(d.date, { month: "short", day: "numeric" }) : ""}</span>
    </header>
  );
  const first = d.items[0];
  if (first.kind === "night") {
    const isNow = d.items.some((x) => nightOf(x) === tonight);
    return (
      <li className={`wk-day ${d.items.map((x) => (x.kind === "night" ? dayKind(x.n) : x.kind === "other" ? x.type : x.kind)).join(" ")}${isNow ? " now" : ""}`}>
        {head(isNow)}
        {d.items.map((x, i) => (x.kind === "night" && kindOf(x.n) === "rest" ? <RestNight key={x.n.id} n={x.n} view={view} setView={setView} isNow={x.n === tonight} /> : x.kind === "night" ? <NightBlock key={x.n.id} n={x.n} view={view} isNext={x.n === tonight} setView={setView} openTab={openTab} /> : <OtherBlock key={i} x={x} />))}
      </li>
    );
  }
  return (
    <li className={`wk-day ${first.kind === "other" ? first.type : first.kind}`}>
      {head(false)}
      {d.items.map((x, i) => <OtherBlock key={i} x={x} />)}
    </li>
  );
}

/** A day with no night of yours: rest, or another kind of day (a cup night, a LAN day...) */
function OtherBlock({ x }: { x: DayItem }) {
  const { t } = useT("career");
  if (x.kind === "rest") {
    return (
      <>
        <span className="wk-kind">{t("week2.rest")}</span>
        <div className="wk-dop rest"><span className="wk-zz" aria-hidden="true">zz</span></div>
        <p className="wk-sm wk-dim">{x.text ?? t("week2.restText")}</p>
      </>
    );
  }
  if (x.kind !== "other") return null;
  return (
    <>
      <span className={`wk-kind ${x.tone ?? ""}`}>{x.title}</span>
      {x.text && <p className="wk-sm wk-dim">{x.text}</p>}
    </>
  );
}

/** A night on its day: the opponent, the map and time; the result, or tonight's ways to play it */
function NightBlock({ n, view, isNext, setView, openTab }: { n: Night; view: View; isNext: boolean; setView: (v: View) => void; openTab: TabProps["openTab"] }) {
  const { t } = useT("career");
  const c = view.career;
  const clock = view.clock;
  const vs = clanOf(c, n.vs);
  const r = n.result;
  const replay = useReplay();
  const round = roundName(c, n);
  const timeText = n.at ? timeOf(n.at) : "";
  return (
    <div className={`career-night wk-night ${n.state}${isNext ? " next" : ""}`} aria-label={`${nightKind(t, n)} ${t("night.vs", { clan: vs?.name ?? n.vs })}`}>
      <span className={`wk-kind ${n.kind}`}>{n.practice ? t(n.kind === "dryrun" ? "night.dryrun" : "week2.practiceMatch") : nightKind(t, n)}</span>
      <div className="wk-dop">
        {vs && <Crest clan={vs} size={40} />}
        <span>
          <b>{vs?.name ?? n.vs}</b>
          <small className="wk-dim">{timeText ? t("week2.mapAt", { map: n.map, time: timeText }) : n.map}</small>
          {typeof n.map_was === "string" && n.map_was && <small className="wk-dim">{t("night.mapWas", { was: n.map_was })}</small>}
        </span>
      </div>
      <MoreNightLine n={n} view={view} setView={setView} />
      {n.state === "done" && r && (
        <>
          <button type="button" className={`wk-res ${outcomeOf(r) === "won" ? "ok" : outcomeOf(r) === "lost" ? "bad" : ""}`} title={t("night.seeResult")} onClick={() => goTo(openTab, "result", n.id)}>
            {t(`week2.${outcomeOf(r)}`, { us: r.score[0], them: r.score[1] })}
          </button>
          <p className="wk-sm wk-dim">{round ? `${round}. ` : ""}{howLine(n)}</p>
          <StopHistory n={n} compact />
          {outcomeOf(r) === "lost" && r.log.length > 0 ? (
            <button type="button" className="wk-btn wk-small" onClick={() => goTo(openTab, "why", n.id)}>{t("week2.whyLost")}</button>
          ) : r.recording && ON_THIS_COMPUTER ? (
            <BusyButton className="wk-btn wk-small" busy={replay.opening(n.id)} label={t("week2.replay")} busyLabel={t("result.opening")} onClick={() => replay.open(n.id, r.recording!, undefined, t("result.replayNight", { vs: clanName(c, n.vs), map: r.map, us: r.score[0], them: r.score[1] }))} />
          ) : (
            <button type="button" className="wk-btn wk-small" onClick={() => goTo(openTab, "result", n.id)}>{t("night.seeResult")}</button>
          )}
        </>
      )}
      {n.state === "done" && !r && <p className="wk-sm wk-dim">{howLine(n)}</p>}
      {n.state !== "done" && (isNext || n.state !== "next") && <Tonight n={n} view={view} setView={setView} openTab={openTab} />}
      {n.state === "next" && !isNext && (
        <>
          {round && <p className="wk-sm">{round}</p>}
          {clock?.pace === "realtime" && n.at && <p className="wk-sm wk-dim career-at">{until(n.at, clock.now)}{n.moved ? ` ${t("clock.moved")}` : ""}</p>}
          {n.kind === "match" && <button type="button" className="wk-btn wk-small" onClick={() => goTo(openTab, "night", n.id)}>{t("week2.getReady")}</button>}
        </>
      )}
    </div>
  );
}

/** Tonight's night on its card: play, watch or skip it; being played; stopped */
function Tonight({ n, view, setView, openTab }: { n: Night; view: View; setView: (v: View) => void; openTab: TabProps["openTab"] }) {
  const { t } = useT("career");
  const c = view.career;
  const fate: Fate | undefined = view.consequences;
  const clock = view.clock;
  const role: RoleView | undefined = view.role;
  const a = useNightActions(c, n, setView);
  const { state } = useGameState();
  const game = n.state === "playing" ? view.game ?? null : null;
  const live = n.state === "playing" || n.state === "simulating" ? view.live : null;
  const sim = n.state === "simulating" ? view.sim ?? null : null;
  const speed = view.speed ?? 3;
  // the game itself, as the app sees it (hl.exe: CrossOver's launcher exits at once while the
  // game boots); "closed" only once it was seen and is gone, or nothing came up within five minutes
  const gameOpen = !!game?.running || (!!state && (state.online || !!state.game_open));
  const booting = !gameOpen && !game?.seen && (game?.since ?? Infinity) < 300;
  const bench = c.players.find((p) => p.clan === c.clan.id && p.bench);
  const so = n.so_far;
  const soScore = so ? so.log.reduce((s, x) => (x.w === 0 ? [s[0] + 1, s[1]] : x.w === 1 ? [s[0], s[1] + 1] : s), [0, 0]) : null;
  const coachRole = role?.kind === "coach";
  const gameReady = useGameReady().ready;
  // Real time: a match night opens 15 minutes before its time
  const closed = clock?.pace === "realtime" && !!n.at && clock.now + clock.openEarly < n.at;
  // (U-022: your own clan short of four: only a tryout night plays until they're signed, as the
  // server says (career/mod.rs ready_to_start); the buttons say why instead of erroring)
  const short = !!view.tryouts && !view.tryouts.ready && n.kind !== "tryout";
  const ways = (resume: boolean) => (
    <>
      {!gameReady && <NoGameLine />}
      {short && (
        <p className="career-warn wk-sm" data-need-four>
          {t(view.role?.kind === "coach" ? "night.needFourCoach" : "night.needFour", { count: Math.max(1, view.tryouts!.need - view.tryouts!.signed) })}{" "}
          <button type="button" className="link inline" onClick={() => openTab("tryouts")}>{t("night.openTryouts")}</button>
        </p>
      )}
      <CoopTonight view={view} n={n} setView={setView} openTab={openTab} />
      {/* (with co-op on, these three play the night without your friends; K-40) */}
      {(view.career as { coop?: { on?: boolean } }).coop?.on && <p className="wk-sm wk-dim" data-solo-ways>{t("night.withoutFriends")}</p>}
      <div className="wk-row wk-dact career-ways">
        {!(coachRole && n.kind !== "tryout") && <BusyButton className="wk-go" busy={a.starting} label={resume ? t("night.goOnPlay") : t("week2.play")} busyLabel={a.startingLabel ?? t("night.starting")} disabled={!ON_THIS_COMPUTER || !gameReady || short} onClick={() => a.start("play", resume)} />}
        <button type="button" className="wk-btn" disabled={!ON_THIS_COMPUTER || !gameReady || a.starting || short} onClick={() => a.start("watch", resume)}>{t("night.watch")}</button>
        <button type="button" className="wk-btn" disabled={!ON_THIS_COMPUTER || !gameReady || a.starting || short} onClick={() => a.start("skip", resume)}>{t("week2.skip")}</button>
      </div>
      {gameReady && <HiddenServerOffer game={c.game} quick={c.league?.level === "quick"} />}
    </>
  );
  const liveLine = live && live.phase === "live" ? <p className="career-live-score wk-live-score">{t("night.liveScore", { round: live.round + 1, max: live.maxrounds, us: live.score[0], them: live.score[1] })}</p> : null;
  return (
    <div className="wk-tonight-box">
      {n.state === "next" && <p className="wk-sm career-rules">{n.practice || n.kind === "dryrun" ? rulesLine(n, c) : rulesShort(n)}</p>}
      {clock?.pace === "realtime" && n.at && n.state !== "done" && (
        <p className="wk-sm career-at">
          <b>{when(n.at)}</b> <span className="wk-dim">{n.at > clock.now ? until(n.at, clock.now) : t("clock.onNow")}</span>
          {n.moved && <span className="wk-dim"> {t("clock.moved")}</span>}
        </p>
      )}
      {clock?.pace === "realtime" && n.kind === "scrim" && n.state === "next" && <p className="wk-sm wk-dim">{t("clock.scrimAnyTime")}</p>}
      {n.state === "playing" && (
        <div className="career-playing" aria-live="polite">
          <p className="career-live-tag">{n.how === "watch" ? t("night.watching") : t("night.playing")}</p>
          {liveLine ?? (live ? <p className="wk-sm">{t("night.liveWarmup")}</p> : null)}
          {game?.missed ? (
            <p className="career-warn wk-sm" role="alert">{t("night.missed")}</p>
          ) : gameOpen ? (
            <p className="wk-sm wk-dim">{n.how === "watch" ? t("night.watchInGame") : t("night.playInGame")}</p>
          ) : booting ? (
            <p className="wk-sm wk-dim" aria-busy="true"><span className="spinner" aria-hidden="true" /> {t("night.gameStarting")}</p>
          ) : (
            <>
              <p className="career-warn wk-sm">{t("night.noResult")}</p>
              {!live && <p className="wk-sm wk-dim">{t("night.playAgainNote")}</p>}
              <BusyButton className="wk-go" busy={a.starting} label={t("night.playAgain")} busyLabel={a.startingLabel ?? t("night.starting")} disabled={!ON_THIS_COMPUTER} onClick={() => a.start(n.how === "watch" ? "watch" : "play")} />
            </>
          )}
          <button type="button" className="wk-btn wk-small" onClick={() => goTo(openTab, "night", n.id)}>{t("week2.openMatch")}</button>
        </div>
      )}
      {n.state === "simulating" && (
        <div className="career-playing" aria-live="polite">
          <p className="career-live-tag">{t("night.simulating", { speed })}</p>
          {liveLine ?? <p className="wk-sm">{sim?.run.detail || t("night.simPreparing")}</p>}
          {sim && sim.active && (
            <div className="wk-prog" role="progressbar" aria-label={t("night.simulating", { speed })} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round((sim.fraction ?? 0) * 100)}>
              <i style={{ width: `${Math.round((sim.fraction ?? 0) * 100)}%` }} />
            </div>
          )}
          <p className="wk-sm wk-dim">{t("night.simNote")}</p>
          <CoopRejoin view={view} n={n} />
          <div className="wk-row wk-dact">
            <button type="button" className="wk-btn" onClick={() => goTo(openTab, "night", n.id)}>{t("week2.watchLive")}</button>
            <BusyButton className="wk-btn" busy={a.stopping} label={t("night.stop")} busyLabel={t("night.stopping")} onClick={a.stop} />
          </div>
        </div>
      )}
      {n.state === "stopped" && so && soScore && (
        <div className="career-play">
          <p className="career-warn wk-sm">{t("night.stoppedAt", { round: so.log.length, us: soScore[0], them: soScore[1] })}</p>
          <StopNote n={n} hard={fate?.level === "hardcore"} />
          <p className="wk-sm wk-dim">{t("night.goOnNote")}</p>
          {fate?.level === "hardcore" && (n.how === "play" || n.how === "watch") && (fate.stops ?? 0) >= 1 && <p className="career-warn wk-sm">{t("fate.lastStop")}</p>}
          {ways(true)}
          {(fate?.startOver ?? true) ? <button type="button" className="link inline wk-sm" disabled={a.starting} onClick={a.startOver}>{t("night.startOver")}</button> : <p className="wk-sm wk-dim">{t("fate.noStartOver")}</p>}
        </div>
      )}
      {n.state === "next" && (
        <div className="career-play">
          {oldWaiting(view.career) ? (
            <>
              {/* (careerux: Home's Next up and Needs you say who waits; the tile says whose question
                  holds the night, and opens on it: review item 1) */}
              <p className="career-warn wk-sm">{t("night.holdsWho", { name: waiter(view) })} <button type="button" className="link inline" onClick={() => toHolding(view, openTab)}>{t("home.answer", { name: waiter(view) })}</button></p>
            </>
          ) : (
            <>
              {n.note && <p className="career-warn wk-sm">{noteText(t, n, fate?.level === "hardcore")}</p>}
              {closed ? <p className="career-warn wk-sm">{t("clock.opensAt", { time: when(n.at! - clock!.openEarly) })}</p> : ways(false)}
              {/* (Match simulation Quick: Let bots play is the league report's numbers at once, no hidden server) */}
              <p className="wk-sm wk-dim career-ways-note">{t(coachRole && n.kind !== "tryout" ? `week2.waysNoteCoach${view.career.league?.level === "quick" ? "Quick" : ""}` : `week2.waysNote${view.career.league?.level === "quick" ? "Quick" : ""}${bench ? "" : "NoBench"}`, { speed, bench: bench?.name })}</p>
              {(n.kind === "scrim" || n.kind === "dryrun") && <BusyButton className="wk-btn wk-small" busy={a.declining} label={n.practice ? t("practice.callOff") : t("night.decline")} busyLabel={t("night.saving")} disabled={a.starting} onClick={a.decline} />}
              {/* (turning a scrim down costs a little scrim reputation: said where you choose; F-26) */}
              {n.kind === "scrim" && !n.practice && <p className="wk-sm wk-dim" data-decline-cost>{t("night.declineCost")}</p>}
            </>
          )}
        </div>
      )}
    </div>
  );
}

/** Results coming in: the league's results and news, newest first */
function ResultsFeed({ c, openTab }: { c: CareerData; openTab?: TabProps["openTab"] }) {
  const { t } = useT("career");
  const all = feed(c);
  const items = all.slice(0, 3);
  return (
    <div className="wk-box">
      <h2>{t("week2.feedTitle")}</h2>
      {items.length ? (
        <ol className="wk-tl wk-feed">
          {items.map((x) => (
            <li key={x.key} className={x.tone}>
              <small>{x.when}</small>
              <b>{x.title}</b>
              {x.text && <small>{x.text}</small>}
            </li>
          ))}
        </ol>
      ) : (
        <p className="wk-sm wk-dim">{t("week2.feedNone")}</p>
      )}
      {all.length > items.length && openTab && <button type="button" className="link wk-sm" onClick={() => openTab("league")}>{t("home.allResults")}</button>}
    </div>
  );
}

/** A league match the hidden server couldn't start (career/mod.rs start_failed): why, and the
 *  ways on: settle it now by the league report, or play the league by the quick model from now on.
 *  Left alone it's settled by itself after its tries, so the week never waits on it. */
function SimProblemBox({ view, setView }: { view: View; setView?: TabProps["setView"] }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const p = c.league?.simProblem;
  if (!p) return null;
  const f = gameOf(view, p.fixture, t);
  const post = (path: string, body: Record<string, unknown>, key: string, label: string) =>
    run(
      key,
      async () => {
        const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/${path}`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
        if (failed(r)) return toast(r.error);
        setView?.(r);
      },
      label,
    );
  return (
    <div className="wk-box wk-simproblem" role="alert">
      <h2>{t("week2.simProblem.title")}</h2>
      <p>{t("week2.simProblem.text", { match: f ? t("week2.fixtureVs", { a: clanName(c, f.a), b: clanName(c, f.b) }) : t("week2.simProblem.aMatch"), why: p.error })}</p>
      <p className="wk-sm wk-dim">{t("week2.simProblem.tries", { tries: p.tries, max: p.max })}</p>
      {setView && (
        <div className="wk-row">
          <BusyButton className="wk-go" busy={busy("sim:settle")} label={t("week2.simProblem.settle")} busyLabel={t("week2.simProblem.settling")} onClick={() => post("league", { settle: true }, "sim:settle", t("week2.simProblem.settling"))} />
          <BusyButton className="wk-btn" busy={busy("sim:quick")} label={t("week2.simProblem.quick")} busyLabel={t("week2.simProblem.saving")} onClick={() => post("level", { level: "quick" }, "sim:quick", t("week2.simProblem.saving"))} />
        </div>
      )}
    </div>
  );
}

/** What bots are playing now on the hidden server: the league's match, or your skipped night;
 *  what's waiting after it */
function BotsPlaying({ view, setView, openTab }: { view: View; setView?: TabProps["setView"]; openTab: TabProps["openTab"] }) {
  const { t } = useT("career");
  const c = view.career;
  const s = c.league;
  const speed = view.speed ?? 3;
  const cards: { key: string; head: string; a: string; b: string; score: [number, number] | null; detail: string; fraction: number; round: number | null; left: number; mine?: Night; fixture?: number; mid?: string }[] = [];
  const parse = (d: string) => {
    const m = /(\d+)\D+(\d+)\D+?(\d+)\s*[-:]\s*(\d+)/.exec(d);
    return m ? { round: Number(m[1]), score: [Number(m[3]), Number(m[4])] as [number, number] } : null;
  };
  // your own night, skipped: bots play it now
  const mine = c.nights.find((n) => n.state === "simulating");
  if (mine) {
    const live = view.live;
    const p = live?.phase === "live" ? { round: live.round + 1, score: live.score as [number, number] } : parse(view.sim?.run.detail ?? "");
    cards.push({ key: mine.id, head: `${nightKind(t, mine)}, ${mine.map}`, a: c.clan.id, b: mine.vs, score: p?.score ?? null, detail: view.sim?.run.detail ?? "", fraction: view.sim?.fraction ?? 0, round: p?.round ?? null, left: view.sim?.left ?? 0, mine });
  }
  // the league's match being played
  if (s?.running) {
    // (a league fixture, a regional cup's or a World Cyber Gathering game: live/WatchMatch.tsx gameOf)
    const f = gameOf(view, s.running[0], t);
    const ls = view.league_sim;
    const p = parse(ls?.run.detail ?? "");
    if (f) cards.push({ key: `f${s.running[0]}`, head: `${f.head}, ${f.map}`, a: f.a, b: f.b, score: p?.score ?? null, detail: ls?.run.detail ?? "", fraction: ls?.fraction ?? 0, round: p?.round ?? null, left: ls?.left ?? 0, fixture: s.running[0], mid: s.running[1] });
  }
  const waiting = (s?.queue ?? []).filter((i) => !s?.running || i !== s.running[0]).map((i) => gameOf(view, i, t)).filter((g): g is NonNullable<typeof g> => !!g);
  const named = waiting.slice(0, 2).map((f) => t("week2.fixtureVs", { a: clanName(c, f.a), b: clanName(c, f.b) }));
  return (
    <div className="wk-box">
      <h2>{t("week2.botsTitle")}</h2>
      <p className="wk-sm wk-dim wk-bots-note">{t("week2.botsNote", { speed })}</p>
      <ul className="wk-bgq">
        {cards.map((x) => (
          <li key={x.key} className="wk-well">
            <div className="wk-bgh">
              <span className="wk-sm wk-dim">{x.head}</span>
              <span className="wk-live">{t("week2.live")}</span>
            </div>
            <div className="wk-bgs">
              {clanOf(c, x.a) && <Crest clan={clanOf(c, x.a)!} size={30} />}
              <b>{clanName(c, x.a)}</b>
              <em>{x.score ? `${x.score[0]} : ${x.score[1]}` : "-"}</em>
              <b>{clanName(c, x.b)}</b>
              {clanOf(c, x.b) && <Crest clan={clanOf(c, x.b)!} size={30} />}
            </div>
            <div className="wk-prog" role="progressbar" aria-label={x.head} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(x.fraction * 100)}>
              <i style={{ width: `${Math.round(x.fraction * 100)}%` }} />
            </div>
            <div className="wk-bgf">
              <span className="wk-sm wk-dim">
                {x.round ? t("week2.roundLeft", { round: x.round, count: Math.max(1, Math.round(x.left / 60)) }) : x.detail || t("night.simPreparing")}
              </span>
              {/* (Watch live: the match page with the map; Replay later: its recording kept for Replay) */}
              <span className="wk-row wk-bgbtns">
                {x.mine && <button type="button" className="wk-btn wk-small" onClick={() => goTo(openTab, "night", x.mine!.id)}>{t("week2.watchLive")}</button>}
                {x.fixture !== undefined && x.mid && <button type="button" className="wk-btn wk-small" onClick={() => goTo(openTab, "night", `match:${x.fixture}:${x.mid}`)}>{t("week2.watchLive")}</button>}
                {setView && x.mine && <KeepButton view={view} setView={setView} night={x.mine.id} kept={!!x.mine.keepRecording} />}
                {setView && x.fixture !== undefined && <KeepButton view={view} setView={setView} fixture={x.fixture} kept={!!gameOf(view, x.fixture, t)?.keep} />}
              </span>
            </div>
          </li>
        ))}
        {!cards.length && <li className="wk-sm wk-dim">{s?.paused ? t("league.pausedQueued") : t("week2.botsNone")}</li>}
        {waiting.length > 0 && (
          <li className="wk-wait">
            <span className="wk-dim">{t("week2.waiting")}</span>
            <span>{waiting.length > 2 ? t("week2.waitingMore", { list: named.join(", "), count: waiting.length - 2 }) : named.join(", ")}</span>
          </li>
        )}
      </ul>
      <p className="wk-sm wk-dim wk-bots-foot">{t("week2.botsFoot")}</p>
    </div>
  );
}

/** Next up's buttons for a night that's next (F-28): once the first match night is played, Play it
 *  (Watch for a coach) starts the night from Home and Get ready is the second way; before that, or
 *  when it can't start from here (no game, short of five, Real time not open yet, co-op), Get ready
 *  leads with To tonight beside it. */
function NextUpGo({ view, n, setView, openTab, day }: { view: View; n: Night; setView: (v: View) => void; openTab: TabProps["openTab"]; day: string }) {
  const { t } = useT("career");
  const c = view.career;
  const a = useNightActions(c, n, setView);
  const gameReady = useGameReady().ready;
  const clock = view.clock;
  const pastFirst = !!view.firstWeekDone || c.nights.some((x) => x.state === "done" && x.kind === "match");
  const closed = clock?.pace === "realtime" && !!n.at && clock.now + clock.openEarly < n.at;
  const short = !!view.tryouts && !view.tryouts.ready && n.kind !== "tryout";
  const coop = !!(c as { coop?: { on?: boolean } }).coop?.on;
  const coach = view.role?.kind === "coach" && n.kind !== "tryout";
  const ready = () => (startReady(), pick("night", n.id), openTab(readyStart(n)));
  if (!pastFirst || !ON_THIS_COMPUTER || !gameReady || closed || short || coop) {
    return (
      <span className="hm-go">
        <button type="button" className="wk-go" onClick={ready}>{t("week2.getReadyFor", { day })}</button>
        <button type="button" className="link" onClick={() => goTo(openTab, "night", n.id)}>{t("home.playNow")}</button>
      </span>
    );
  }
  return (
    <span className="hm-go" data-play-first>
      <BusyButton className="wk-go" busy={a.starting} label={coach ? t("night.watch") : t("week2.play")} busyLabel={a.startingLabel ?? t("night.starting")} onClick={() => a.start(coach ? "watch" : "play")} />
      <button type="button" className="link" onClick={ready}>{t("home.getReadyFirst")}</button>
    </span>
  );
}

/** Home's Next up: what kind of night it is, in a line (K-11: cup, World Cyber Gathering and tryout nights read
 *  "a scrim: practice that counts a little", playoffs "a league match") */
function nextLine(n: Night): string {
  if (n.kind === "match") return n.id === "semi" || n.id === "final" ? "home.playoffLine" : "home.matchLine";
  if (n.practice || n.kind === "dryrun") return "home.practiceLine";
  if (kindOf(n) === "cup") return "home.cupLine";
  if (n.kind === "lan") return "home.lanLine";
  if (n.kind === "tryout") return "home.tryoutLine";
  return "home.scrimLine";
}

/** Scrim reputation (career/reputation.rs): from the season's real scrims */
export function ReputationBox({ rep }: { rep?: Reputation }) {
  const { t } = useT("career");
  if (!rep) return <div className="wk-box" />;
  const pos = Math.round(Math.max(0, Math.min(1, rep.score)) * 100);
  return (
    <div className="wk-box wk-rep-box">
      <h2>{t("week2.repTitle")}</h2>
      <div className="wk-rep">
        <b className={`wk-mt ${rep.level}`}>{t(`week2.rep.levels.${rep.level}`)}</b>
        <div className="wk-rbar" role="meter" aria-label={t("week2.repTitle")} aria-valuemin={0} aria-valuemax={100} aria-valuenow={pos} aria-valuetext={t(`week2.rep.levels.${rep.level}`)}>
          <i style={{ width: `${pos}%` }} />
        </div>
        <div className="wk-rlab wk-sm wk-dim">
          {["noshow", "flaky", "reliable", "wanted"].map((l) => <span key={l}>{t(`week2.rep.levels.${l}`)}</span>)}
        </div>
      </div>
      {rep.lines.length > 0 ? (
        <ul className="wk-cons">
          {rep.lines.map((l, i) => (
            <li key={i}>
              <span className={`wk-pin ${l.good ? "ok" : "bad"}`} aria-label={l.good ? "+" : "-"}>{l.good ? "+" : "−"}</span>
              <span>{t(`week2.rep.${l.key}`, l.args)}</span>
            </li>
          ))}
        </ul>
      ) : (
        <p className="wk-sm">{t("week2.rep.none")}</p>
      )}
      <p className="wk-sm wk-dim wk-rep-foot">{t("week2.rep.foot")}</p>
    </div>
  );
}

