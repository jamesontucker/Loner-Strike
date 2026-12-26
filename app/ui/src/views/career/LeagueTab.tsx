// The League tab (mockup v5 09-league): the next match on the stage, the season road (league,
// playoffs, World Cyber Gathering), the world map and the table; then the World Cyber Gathering LAN, the week's
// matches, the seasons played, the league's settings and news. The era's finale and legacy sit
// on top when they're due.
import { StatsExport } from "./StatsExport";
import { useState } from "react";
import { postJson, useActions } from "../../api";
import { serverText, useT, type T } from "../../i18n";
import { BusyButton, Info, SectionHead, useConfirm, useToast } from "../../ui";
import { Crest } from "./art";
import { Portrait } from "./models";
import type { TabProps } from "./tabProps";
import { failed, type Career as CareerData, type Fail, type Fixture, type Memorial, type Night, type Row, type Sim, type View } from "./types";
import { WORLD } from "./worldmap";
import { clanName, goTo, howLabel, useReplay } from "./weekKit";
import stageArt from "./league-stage.webp";
import "./league.css";
import { ReputationBox, type Reputation } from "./Week";
import "./week.css";
import MoreLinks from "./more/Links";
import { ShareButton } from "../../share/ShareButton";
import { card } from "../../share/cards";
import { FLAGS } from "./more/flags";
import { clanRef, crestImages } from "./shareCards";
import { divName } from "./league/names";
import { CareerLeagueEditor, OwnLeague } from "./league/CareerLeague";
import { GameRow, RegionCaption, RegionalCups, type WorldsMore } from "./league/Regions";
import { WorldBadge } from "./worldBadges";

export default function LeagueTab({ view, setView, openTab }: TabProps) {
  return <League view={view} setView={setView} openTab={openTab} />;
}

// ---- helpers ---------------------------------------------------------------------------------

type ClanLike = { id: string; name: string; tag?: string; colors?: string[]; logo?: unknown };
type Names = { name: (id: string) => string; tag: (id: string) => string; clan: (id: string) => ClanLike };

function names(c: CareerData): Names {
  const clan = (id: string) => (id === c.clan.id ? c.clan : c.others.find((o) => o.id === id) ?? { id, name: id, tag: "" });
  return { clan, name: (id) => clan(id).name, tag: (id) => clan(id).tag ?? "" };
}

/** Up, down or the same, between two divisions */
export function nextWay(from: string, to: string) {
  const order = ["open", "main", "premier", "invite"];
  const d = order.indexOf(to) - order.indexOf(from);
  return d > 0 ? "up" : d < 0 ? "down" : "same";
}

/** Your next match night (a league week, a playoff, a LAN game), if there's one */
function nextMatch(c: CareerData): Night | undefined {
  return c.nights.find((n) => n.state !== "done" && (n.kind === "match" || n.kind === "lan"));
}

// ---- the world map (regions of the app's countries) ------------------------------------------

const RK: Record<string, string> = { n: "na", s: "sa", e: "eu", x: "ee", a: "as", m: "me", o: "oc" };
const REGION_ORDER = ["na", "sa", "eu", "ee", "as", "me", "oc"];
/** where each region's line starts (longitude, latitude) */
const AT: Record<string, [number, number]> = { na: [-95, 40], sa: [-57, -12], eu: [3, 47], ee: [38, 56], as: [104, 32], me: [21, 8], oc: [134, -25] };
/** The World Cyber Gathering's ballroom (Rotterdam) */
const FINALS: [number, number] = [4.5, 52];
/** the app's home countries (gm_people regions) on the map */
export const CONTINENT: Record<string, string> = { us: "na", ca: "na", br: "sa", ar: "sa", cl: "sa", uk: "eu", de: "eu", se: "eu", fi: "eu", fr: "eu", nl: "eu", dk: "eu", es: "eu", pl: "ee", ru: "ee", ua: "ee", kr: "as", cn: "as", jp: "as", za: "me", tr: "me", eg: "me", au: "oc", nz: "oc" };
const mx = (l: [number, number]) => (l[0] + 170) / 2.9;
const my = (l: [number, number]) => (77 - l[1]) / 2.9;
let landCache: Record<string, string> | null = null;
function land() {
  if (landCache) return landCache;
  const o: Record<string, string> = {};
  WORLD.forEach((r, y) => {
    for (let x = 0; x < r.length; x++) if (r[x] !== ".") o[r[x]] = (o[r[x]] ?? "") + `M${x} ${y}h.72v.72h-.72z`;
  });
  return (landCache = o);
}

function WorldMap({ c, home, sel, pick }: { c: CareerData; home: string; sel: string; pick: (r: string) => void }) {
  const { t } = useT("career");
  const w = land();
  const R0: [number, number] = [mx(FINALS), my(FINALS)];
  const H = AT[home] ?? AT.na;
  return (
    <svg className="lg-world" viewBox="0 0 121 45.5" role="img" aria-label={t("league2.mapLabel")}>
      {Object.entries(w).map(([k, d]) => (
        <path key={k} d={d} data-reg={RK[k]} className={RK[k] === home ? "home" : RK[k] === sel ? "sel" : ""} onClick={() => pick(RK[k])}>
          <title>{t(`league2.regions.${RK[k]}.name`)}</title>
        </path>
      ))}
      {REGION_ORDER.filter((k) => k !== "eu").map((k) => {
        const A = [mx(AT[k]), my(AT[k])];
        const h = k === home;
        return <path key={`r${k}`} d={`M${A[0]} ${A[1]}Q${(A[0] + R0[0]) / 2} ${Math.min(A[1], R0[1]) - 9} ${R0[0]} ${R0[1]}`} className={h ? "lg-route home" : "lg-route"} />;
      })}
      <g pointerEvents="none">
        <rect x={R0[0] - 1.3} y={R0[1] - 1.3} width="2.6" height="2.6" fill="#e0785a" stroke="#20251a" strokeWidth=".4" />
        <text x={R0[0]} y={R0[1] - 2.4} className="lg-world-label">{t("league2.worldFinals")}</text>
        <svg x={mx(H) - 4.5} y={my(H) - 4.5} width="9" height="9" viewBox="0 0 100 100" overflow="visible">
          <Crest clan={c.clan} size={100} />
        </svg>
      </g>
    </svg>
  );
}

// ---- the stage: your next match ---------------------------------------------------------------

function Stage({ view, openTab, nm }: { view: View; openTab: TabProps["openTab"]; nm: Names }) {
  const { t } = useT("career");
  const c = view.career;
  const s = c.league!;
  const n = nextMatch(c);
  if (!n) return null;
  const table = view.table ?? [];
  // (the season's league weeks: the round robin and the positional week "by the table", drawn
  // only once the round robin is played: length.rs season_weeks)
  const leagueWeeks = Math.max(view.length?.weeks ?? 0, ...s.fixtures.filter((f) => f.stage === "league").map((f) => f.week));
  const fx = s.fixtures.find((f) => !f.score && (f.a === c.clan.id || f.b === c.clan.id) && (f.a === n.vs || f.b === n.vs));
  const where =
    n.kind === "lan"
      ? t("league2.whereLan", { map: n.map })
      : fx && fx.stage !== "league"
        ? t(`league2.where.${fx.stage}`, { map: n.map })
        : t("league2.whereWeek", { week: fx?.week ?? c.week, weeks: leagueWeeks, map: n.map });
  const row = table.find((r) => r.clan === n.vs);
  const them = nm.name(n.vs);
  const rival = n.vs === s.rival || (s.rivals ?? []).includes(n.vs);
  const stakes = !row || n.kind === "lan" ? "" : row.played > 0 && row.lost === 0 ? t("league2.stakes.unbeaten", { clan: them }) : row.played > 0 && row.won === 0 ? t("league2.stakes.winless", { clan: them }) : table[0]?.clan === n.vs ? t("league2.stakes.top", { clan: them }) : rival ? t("league2.stakes.rival", { clan: them }) : "";
  // the five standing: two of yours, two of theirs
  const ours = (view.next?.id === n.id ? view.next.home : c.players.filter((p) => p.clan === c.clan.id && !p.bench).map((p) => p.id)).slice(0, 2);
  const youPlay = view.role?.kind !== "coach";
  const left = (youPlay ? ["you", ...ours] : ours).slice(0, 2);
  const theirs = (view.next?.id === n.id ? view.next.away : c.players.filter((p) => p.clan === n.vs).map((p) => p.id)).slice(0, 2);
  const person = (id: string) => (id === "you" ? { id: "you", name: t("lineup.you") } : c.players.find((p) => p.id === id) ?? { id, name: id });
  return (
    <section className="lg-stage" style={{ backgroundImage: `url(${stageArt})` }} aria-label={t("league2.nextMatch")}>
      <div className="lg-men l" aria-hidden="true">
        {left.map((id) => <Portrait key={id} id={id} name={person(id).name} game={c.game} size={104} className="lg-man" />)}
      </div>
      <div className="lg-men r" aria-hidden="true">
        {theirs.map((id) => <Portrait key={id} id={id} name={person(id).name} game={c.game} size={104} className="lg-man" />)}
      </div>
      <div className="lg-vsbox">
        <div className="lg-vs">
          <div><Crest clan={c.clan} size={56} /><b>{c.clan.name}</b></div>
          <em>{t("league.vs")}</em>
          <div><Crest clan={nm.clan(n.vs)} size={56} /><b>{them}</b></div>
        </div>
        <p>{where}{stakes ? ` ${stakes}` : ""}</p>
        {/* (Get ready means the same everywhere: the night's page) */}
        <button type="button" className="lg-go" onClick={() => goTo(openTab, "night", n.id)}>{t("league2.getReady")}</button>
      </div>
    </section>
  );
}

/** The season over: how it ended, and the next season */
function Ended({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const s = c.league!;
  const nextSeason = () =>
    run(`career:next:${c.id}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/next-season`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("ladder.started"));
    }, t("ladder.starting"));
  // (the trip to decide, the field still being played, or your LAN on: regions.rs, worlds.rs holds_season)
  const holds = view.worlds?.holds ?? null;
  const canGo = view.ladder?.next && !view.era?.finale && !holds;
  return (
    <section className={`lg-stage lg-ended career-ended ${s.ended}`} style={{ backgroundImage: `url(${stageArt})` }}>
      <div className="lg-vsbox">
        <Crest clan={c.clan} size={112} />
        <b className="lg-ended-title">{t(`league2.endedTitle.${s.ended}`)}</b>
        <p>{endedLine(t, view)}</p>
        {FLAGS.share && <SeasonShare view={view} />}
        {holds && !view.worlds?.qualified && <p className="career-next-div" role="status">{holds}</p>}
        {canGo && (
          <>
            <p className="career-next-div">{t(`ladder.next.${nextWay(s.division || "open", view.ladder!.next!)}`, { division: divName(t, c, view.ladder!.next!) })}</p>
            {/* (the fund can't pay where the ladder put you: you start lower, said before the turn; ladder.rs entering) */}
            {view.ladder?.wanted && <p className="career-next-div rooms-warn" role="status" data-cant-enter>{t("ladder.cantEnter", { league: divName(t, c, view.ladder.wanted), entry: view.ladder.wantedEntry ?? 0, fund: view.ladder.fundAtTurn ?? c.fund, division: divName(t, c, view.ladder.next!) })}</p>}
            <BusyButton className="lg-go" busy={busy(`career:next:${c.id}`)} label={t("ladder.start")} busyLabel={t("ladder.starting")} onClick={nextSeason} />
          </>
        )}
      </div>
    </section>
  );
}

/** Your own nights from a season before this one (career/recordings.rs PAST): its big nights kept for
 *  Replay, under that season in the history (K-16: they couldn't be opened anywhere) */
type PastRecording = { id: string; night: string; name: string; always: boolean; season: string; year: number; vs: string; kind: string };
export function PastReplays({ c, season, year }: { c: CareerData; season: string; year: number }) {
  const { t } = useT("career");
  const replay = useReplay();
  const list = ((c as CareerData & { pastRecordings?: PastRecording[] }).pastRecordings ?? []).filter((r) => r.always && !(r as { part?: boolean }).part && r.season === season && r.year === year);
  if (!list.length) return null;
  const what = (r: PastRecording) => (r.night === "semi" || r.night === "final" ? t(`week2.stage.${r.night}`) : r.kind === "lan" ? t("night.lan") : t(`night.${r.kind}`));
  return (
    <span className="career-past-replays">
      {list.map((r) => (
        <button key={r.id} type="button" className="link inline" disabled={replay.opening(r.id)} onClick={() => replay.open(r.id, r.name, undefined, t("ladder.replayTitle", { what: what(r), vs: clanName(c, r.vs) }))}>
          {t("ladder.replayNight", { what: what(r), vs: clanName(c, r.vs) })}
        </button>
      ))}
    </span>
  );
}

/** How the season ended, in a line (the banner and the share cards): "Fifth place is a feeling" only for
 *  fifth; any other place out of the playoffs says which */
function endedLine(t: T, view: View): string {
  const s = view.career.league!;
  const place = (view.table ?? []).findIndex((r) => r.clan === view.career.clan.id) + 1;
  if (s.ended === "missed" && place > 0 && place !== 5) return t("league.ended.missedPlace", { league: s.name, place: t("header.ord", { count: place, ordinal: true, n: place }) });
  return t(`league.ended.${s.ended}`, { league: s.name });
}

/** The season's share cards: the season (place, record) and its story in three panels */
function SeasonShare({ view }: { view: View }) {
  const { t } = useT("career");
  const c = view.career;
  const s = c.league!;
  const table = view.table ?? [];
  const at = table.findIndex((r) => r.clan === c.clan.id);
  const row = at >= 0 ? table[at] : undefined;
  const record = row ? `${row.won}-${row.lost}` : "";
  const diff = row ? row.rounds_for - row.rounds_against : 0;
  const season = `${t(`seasons.${String(c.season).toLowerCase()}`)} ${c.year}`;
  const division = divName(t, c, s.division);
  // the nights of this season: the best win and the top fragger
  const done = c.nights.filter((n) => n.state === "done" && n.result && n.kind !== "tryout");
  const best = [...done].filter((n) => n.result!.score[0] > n.result!.score[1]).sort((a, b) => b.result!.score[0] - b.result!.score[1] - (a.result!.score[0] - a.result!.score[1]))[0];
  const kills = new Map<string, number>();
  for (const n of done) for (const l of n.result!.teams[0]) kills.set(l.id === "you" ? t("lineup.you") : l.name, (kills.get(l.id === "you" ? t("lineup.you") : l.name) ?? 0) + l.k);
  const top = [...kills.entries()].sort((a, b) => b[1] - a[1])[0];
  const vsName = (id: string) => (id === c.clan.id ? c.clan.name : c.others.find((o) => o.id === id)?.name ?? id);
  const stats: [string, string | number][] = [];
  if (row) stats.push([t("careerShare.roundDiff"), diff > 0 ? `+${diff}` : String(diff)]);
  if (top) stats.push([t("careerShare.topFragger"), top[0]]);
  return (
    <div className="wk-row lg-mt8" style={{ justifyContent: "center" }}>
      <ShareButton
        card={async () =>
          card("season", { season, clan: clanRef(c.clan), place: at >= 0 ? `#${at + 1}` : t(`league2.endedTitle.${s.ended}`), division, record, stats, highlights: [endedLine(t, view)] }, { images: await crestImages(c.clan) })
        }
      />
      <ShareButton
        label={t("careerShare.story")}
        card={async () =>
          card(
            "story",
            {
              season,
              clan: clanRef(c.clan),
              sub: division,
              panels: [
                { title: t("careerShare.storySeason"), text: endedLine(t, view), stat: record || undefined },
                ...(best?.result ? [{ title: t("careerShare.storyBest"), text: t("careerShare.storyBestText", { vs: vsName(best.vs), map: best.result.map }), stat: `${best.result.score[0]}-${best.result.score[1]}` }] : []),
                ...(top ? [{ title: t("careerShare.storyTop"), text: t("careerShare.storyTopText", { name: top[0] }), stat: t("careerShare.kills", { n: top[1] }) }] : []),
              ],
            },
            { size: "story", images: await crestImages(c.clan) },
          )
        }
      />
    </div>
  );
}

// ---- the season road --------------------------------------------------------------------------

/** A step of the road. "without": played without you (the winner's crest when there's one, else a
 *  dash, never the "?" of something still to come) */
function Step({ clan, label, state, score, title }: { clan?: ClanLike; label: string; state: "past" | "now" | "future" | "without"; score?: "won" | "lost" | ""; title?: string }) {
  return (
    <li className={`lg-step ${state}`} title={title ?? clan?.name}>
      <span className="lg-step-lg">{clan ? <Crest clan={clan} size={34} /> : <span className="lg-q">{state === "without" ? "\u2013" : "?"}</span>}</span>
      <span className={score ? `lg-step-score ${score}` : ""}>{label}{score && <span className="cvd-only" aria-hidden="true">{score === "won" ? " \u2713" : " \u2715"}</span>}</span>
    </li>
  );
}

function Road({ view, nm }: { view: View; nm: Names }) {
  const { t } = useT("career");
  const c = view.career;
  const s = c.league!;
  const me = c.clan.id;
  const mine = s.fixtures.filter((f) => f.a === me || f.b === me);
  const leagueFx = mine.filter((f) => f.stage === "league").sort((a, b) => a.week - b.week);
  const firstOpen = leagueFx.find((f) => !f.score);
  const lan = view.worlds?.lan;
  const sf = lan?.w.series.find((x) => x.id.startsWith("sf") && (x.a === me || x.b === me));
  const wfin = lan?.w.series.find((x) => x.id === "final" && (x.a === me || x.b === me));
  const lanOn = !!lan && !lan.w.stayed && !lan.w.away;
  const side = (f: Fixture) => (f.a === me ? [f.score![0], f.score![1], f.b] as const : [f.score![1], f.score![0], f.a] as const);
  const step = (f: Fixture | undefined, label: string) => {
    if (!f) return <Step key={label} label={label} state="future" />;
    const other = f.a === me ? f.b : f.a;
    if (f.score) {
      const [us, them] = side(f);
      return <Step key={label} clan={nm.clan(other)} label={`${us} : ${them}`} state="past" score={us > them ? "won" : "lost"} />;
    }
    return <Step key={label} clan={nm.clan(other)} label={label} state={!lanOn && (f === firstOpen || (!firstOpen && f === mine.find((x) => !x.score))) ? "now" : "future"} />;
  };
  const semi = mine.find((f) => f.stage === "semi");
  const fin = mine.find((f) => f.stage === "final");
  const inPlayoffs = !!(semi || fin) && s.fixtures.every((f) => f.stage !== "league" || !!f.score);
  // (a stage played without you: its winner, or a dash; C-027)
  const played = (stage: string) => {
    const fx = s.fixtures.filter((f) => f.stage === stage);
    return fx.length > 0 && fx.every((f) => !!f.score);
  };
  const winnerOf = (f: Fixture) => (f.score![0] >= f.score![1] ? f.a : f.b);
  const without = (label: string, winner?: string) => {
    const clan = winner ? nm.clan(winner) : undefined;
    return <Step key={label} clan={clan} label={clan ? t("league2.wonIt", { stage: label, clan: clan.tag || clan.name }) : label} state="without" title={clan ? t("league2.withoutYouWon", { clan: clan.name }) : t("league2.withoutYou")} />;
  };
  const leagueFinal = s.fixtures.find((f) => f.stage === "final" && !!f.score);
  const playoff = (f: Fixture | undefined, stage: "semi" | "final", label: string) =>
    f ? step(f, label) : played(stage) ? without(label, stage === "final" && leagueFinal ? winnerOf(leagueFinal) : undefined) : step(undefined, label);
  const lanWithout = !!lan && (!!lan.w.away || !!lan.w.stayed);
  const lanOver = !!lan && (!!lan.w.ended || !!lan.w.championId);
  const series = (x: typeof sf, label: string) =>
    x ? <Step key={label} clan={nm.clan(x.a === me ? x.b : x.a)} label={x.wins[0] + x.wins[1] > 0 ? `${x.a === me ? x.wins[0] : x.wins[1]} : ${x.a === me ? x.wins[1] : x.wins[0]}` : label} state={x.wins[0] + x.wins[1] > 0 ? "past" : "now"} score={x.wins[0] + x.wins[1] > 0 ? ((x.a === me ? x.wins[0] > x.wins[1] : x.wins[1] > x.wins[0]) ? "won" : "lost") : ""} /> : <Step key={label} label={label} state="future" />;
  const clans = s.clans.length || 8;
  // (the weeks not drawn yet: the positional week, first against second, from the table)
  const drawn = Math.max(0, ...leagueFx.map((f) => f.week));
  const toDraw = Array.from({ length: Math.max(0, (view.length?.weeks ?? drawn) - drawn) }, (_, i) => drawn + i + 1);
  return (
    <div className="lg-road">
      <section className={`lg-leg${!inPlayoffs && !lanOn ? " on" : ""}`} aria-label={s.name}>
        <header><b>{s.name}</b><span>{t("league2.topFour", { n: clans })}</span></header>
        <ol className="lg-steps">
          {leagueFx.map((f) => step(f, t("league.week", { week: f.week })))}
          {toDraw.map((w) => <Step key={`w${w}`} label={t("league2.weekByTable", { week: w })} state="future" />)}
        </ol>
      </section>
      <section className={`lg-leg${inPlayoffs && !lanOn ? " on" : ""}`} aria-label={t("league2.playoffs")}>
        <header><b>{t("league2.playoffs")}</b><span>{t(s.division === "invite" ? "league2.flyOut" : "league2.titleDecided")}</span></header>
        <ol className="lg-steps">
          {playoff(semi, "semi", t("league2.semi"))}
          {playoff(fin, "final", t("league2.final"))}
        </ol>
      </section>
      <section className={`lg-leg${lanOn ? " on" : ""}`} aria-label={t("league2.worldFinals")}>
        <header><b><WorldBadge name={t("league2.worldFinals")} size={20} />{t("league2.worldFinals")}</b><span>{t("league2.ballroom")}</span></header>
        <ol className="lg-steps">
          {lanWithout && lanOver ? (
            <>
              {without(t("league2.groups"))}
              {without(t("league2.semi"))}
              {without(t("league2.grandFinal"), lan?.w.championId)}
            </>
          ) : (
            <>
              <Step label={t("league2.groups")} state={lanOn && lan ? (lan.w.series.length ? "past" : "now") : "future"} />
              {series(sf, t("league2.semi"))}
              {series(wfin, t("league2.grandFinal"))}
            </>
          )}
        </ol>
      </section>
    </div>
  );
}

// ---- the table --------------------------------------------------------------------------------

function Table({ view, nm }: { view: View; nm: Names }) {
  const { t } = useT("career");
  const c = view.career;
  const s = c.league!;
  const table: Row[] = view.table ?? [];
  return (
    <section className="lg-box lg-tablebox">
      <h2 className="lg-h2"><WorldBadge name={s.name} />{s.name}</h2>
      <table className="career-table lg-table">
        <thead>
          <tr>
            <th scope="col">{t("league.cols.clan")}</th>
            <th scope="col" className="n">{t("league.cols.won")}</th>
            <th scope="col" className="n">{t("league.cols.lost")}</th>
            <th scope="col" className="n">{t("league.cols.rounds")}<Info text={t("league.cols.roundsInfo")} /></th>
          </tr>
        </thead>
        <tbody>
          {table.map((r, i) => (
            <tr key={r.clan} className={`${r.clan === c.clan.id ? "you" : ""}${i === 3 ? " cut" : ""}`}>
              <th scope="row">
                <span className="lg-row-crest"><Crest clan={nm.clan(r.clan)} size={22} /></span>
                {nm.name(r.clan)}
                {(r.clan === s.rival || (s.rivals ?? []).includes(r.clan)) && <span className="career-rival" title={t("league.rivalInfo")}>{t("league.rival")}</span>}
              </th>
              <td className="n">{r.won}</td>
              <td className="n">{r.lost}</td>
              <td className="n">{r.rounds_for - r.rounds_against > 0 ? "+" : ""}{r.rounds_for - r.rounds_against}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <p className="lg-small lg-dim career-cut-note">{t("league2.cutNote")}</p>
    </section>
  );
}

// ---- the page ---------------------------------------------------------------------------------

export function League({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const s = c.league;
  // (your region: regions.rs; the clan's country is only a guess for a view without it)
  const home = view.world?.home ?? CONTINENT[c.clan.region] ?? "na";
  const [sel, setSel] = useState(home);
  // (a Custom world's league editor, between seasons: custom.rs)
  const [editing, setEditing] = useState(false);
  if (editing) return <CareerLeagueEditor view={view} setView={setView} close={() => setEditing(false)} />;
  if (!s) return <p className="panel muted">{t("league.none")}</p>;
  const nm = names(c);
  const weeks = [...new Set(s.fixtures.map((f) => `${f.stage}:${f.week}`))];
  // the week being played (the first with something unplayed), and the one before it
  const open = weeks.find((w) => s.fixtures.some((f) => `${f.stage}:${f.week}` === w && !f.score)) ?? weeks[weeks.length - 1];
  // the week of your next night, the first one still being played and the one before it: the
  // newest first
  const mine = s.fixtures.find((f) => (f.a === c.clan.id || f.b === c.clan.id) && !f.score);
  const upTo = Math.max(weeks.indexOf(open), mine ? weeks.indexOf(`${mine.stage}:${mine.week}`) : -1);
  const shown = weeks.slice(Math.max(0, weeks.indexOf(open) - 1), upTo + 1).reverse();
  const latest = Math.max(0, ...s.news.map((n) => n.week));
  // the region picked on the map: yours, or another (and who from there you know)
  const there = [...c.others].filter((o) => (CONTINENT[o.region] ?? "") === sel && sel !== home);
  return (
    <div className="stack career-league lg">
      <MoreLinks view={view} openTab={openTab} tab="league" />
      {view.era?.finale && <Finale view={view} setView={setView} />}
      {view.era?.legacy && <Legacy l={view.era.legacy} />}
      {view.takeover?.goal && (
        <section className="panel career-expect">
          <p><b>{t("takeover.expects")}</b> {t(`takeover.goals.${view.takeover.goal}.label`)} {t(`takeover.goals.${view.takeover.goal}.text`)}</p>
          {(view.takeover.judged ?? []).map((j) => (
            <p key={j.season} className="muted">{t(j.met ? "takeover.judgedMet" : "takeover.judgedMissed", { season: t(`seasons.${j.season.split("-")[0]}`), year: j.season.split("-")[1], goal: t(`takeover.goals.${j.goal}.label`) })}</p>
          ))}
        </section>
      )}
      {/* (CAREER-IA option A: a slimmer next-match hero, the season strip, then the table at half the
          width with the map beside it; narrow, they stack hero, table, map, strip: league.css .lg-head) */}
      <div className="lg-head">
        <div className="lg-top">{s.ended ? <Ended view={view} setView={setView} /> : <Stage view={view} openTab={openTab} nm={nm} />}</div>
        <div className="lg-head-road"><Road view={view} nm={nm} /></div>
        {((view.worlds && (view.worlds.qualified || view.worlds.lan)) || c.customWorld) && (
          <div className="lg-head-extra">
            {view.worlds && (view.worlds.qualified || view.worlds.lan) && <WorldFinals view={view} setView={setView} name={nm.name} tag={nm.tag} openTab={openTab} />}
            {c.customWorld && <OwnLeague view={view} open={() => setEditing(true)} />}
          </div>
        )}
        <div className="lg-two">
          <Table view={view} nm={nm} />
          <section className="lg-box lg-mapbox">
            <div className="lg-world-wrap">
              <WorldMap c={c} home={home} sel={sel} pick={setSel} />
            </div>
            <div className="lg-regions" role="group" aria-label={t("league2.regionsLabel")}>
              {REGION_ORDER.map((r) => (
                <button key={r} type="button" aria-pressed={r === sel} onClick={() => setSel(r)}>{t(`league2.regions.${r}.name`)}</button>
              ))}
            </div>
            {view.world ? (
              <RegionCaption view={view} sel={sel} />
            ) : (
              <div className="lg-wcap">
                <p>
                  <b className="lg-sig">{sel === home ? s.name : t(`league2.regions.${sel}.name`)}.</b> {!(sel === home && c.customLeague) && t(`league2.regions.${sel}.note`)}
                  {there.length > 0 && <> {t("league2.fromThere", { clans: there.map((o) => o.name).join(", ") })}</>}
                </p>
                {sel === home && <span className="lg-dim">{t("league2.home")}</span>}
              </div>
            )}
          </section>
        </div>
      </div>
      <RegionalCups view={view} setView={setView} openTab={openTab} />
      {shown.map((w) => {
        const [stage, week] = w.split(":");
        const fx = s.fixtures.map((f, i) => ({ f, i })).filter(({ f }) => f.stage === stage && String(f.week) === week);
        return (
          <section key={w}>
            <SectionHead title={stage === "league" ? t("league.week", { week }) : t(`league.stage.${stage}`)} />
            <ul className="career-fixtures lg-fixtures">
              {fx.map(({ f, i }) => (
                <FixtureRow key={i} f={f} i={i} s={s} you={c.clan.id} nm={nm} sim={s.running && s.running[0] === i ? view.league_sim ?? null : null} openTab={openTab} />
              ))}
            </ul>
          </section>
        );
      })}
      {/* (the seasons before this one, the league's champions and the World Cyber Gathering: League › Past
          seasons, the past's one front door; here the last season in a line; UX-d P6) */}
      <PastLine view={view} openTab={openTab} />
      <StatsExport c={c} />
      {/* (careerux: scrim reputation lives with the league now, not on Home) */}
      {/* (once there's something to say: a scrim played, or a line about how you've treated other clans) */}
      {(view as View & { reputation?: Reputation }).reputation && (c.nights.some((n) => n.state === "done" && n.kind === "scrim") || ((view as View & { reputation?: Reputation }).reputation?.lines.length ?? 0) > 0) && (
        <section className="wk-three"><ReputationBox rep={(view as View & { reputation?: Reputation }).reputation} /></section>
      )}
      {/* (careerux: no news yet, no box) */}
      {s.news.some((n) => n.week === latest && n.key !== "news.week") && <section>
        <SectionHead title={t("league.news")} />
        {s.news.length ? (
          <ul className="panel career-news">
            {[...s.news].filter((n) => n.week === latest && n.key !== "news.week").map((n, i) => (
              <li key={i}>
                {t(n.key, n.args as Record<string, string>)}
                {n.args.quick === true && <span className="muted"> {t("league.fromReport")}</span>}
              </li>
            ))}
          </ul>
        ) : (
          <p className="panel muted">{t("league.noNews")}</p>
        )}
      </section>}
      <p className="lg-dim lg-small lg-settings-link">
        {t("league2.simNow", { level: t(`league.levels.${s.level}.name`) })}{s.paused ? ` ${t("league.pausedNote")}` : ""}{" "}
        <button type="button" className="link inline" onClick={() => openTab("settings")}>{t("league2.toSettings")}</button>
      </p>
    </div>
  );
}

export function FixtureRow({ f, i, s, you, nm, sim, openTab }: { f: Fixture; i: number; s: NonNullable<CareerData["league"]>; you: string; nm: Names; sim: Sim | null; /** the live match page (career/live/) */ openTab?: TabProps["openTab"] }) {
  const { t } = useT("career");
  const replay = useReplay();
  const mine = f.a === you || f.b === you;
  const how = f.score
    ? howLabel(f.how)
    : sim
      ? sim.run.detail || t("league.playingNow")
      : s.queue.includes(i)
        ? f.so_far && f.so_far.length > 0
          ? t("league.goesOn", { round: f.so_far.length })
          : s.paused
            ? t("league.pausedQueued")
            : t("league.queued")
        : f.note
          ? t("league.waiting")
          : mine
            ? t("league.yours")
            : t("league.toPlay");
  return (
    <li className={`panel career-fixture${mine ? " mine" : ""}${f.score ? "" : " open"}`}>
      <span className="career-fx-team a"><Crest clan={nm.clan(f.a)} size={26} /> {nm.name(f.a)}</span>
      <b className="career-fx-score">{f.score ? `${f.score[0]} : ${f.score[1]}` : t("league.vs")}</b>
      <span className="career-fx-team b">{nm.name(f.b)} <Crest clan={nm.clan(f.b)} size={26} /></span>
      <span className="career-fx-how" data-how={f.score ? f.how || "quick" : "open"}>
        {how}
        {/* (another clan's match on the hidden server: watch it live; once played, its recording in Replay) */}
        {openTab && sim && s.running && s.running[0] === i && <button type="button" className="wk-btn wk-small lg-fx-act" onClick={() => goTo(openTab, "night", `match:${i}:${s.running![1]}`)}>{t("week2.watchLive")}</button>}
        {f.score && f.recording && <BusyButton className="wk-btn wk-small lg-fx-act" busy={replay.opening(`f${i}`)} label={t("week2.replay")} busyLabel={t("result.opening")} onClick={() => replay.open(`f${i}`, f.recording!)} />}
      </span>
      {f.note && !f.score && <span className="career-warn career-fx-note">{t("league.admins", { why: serverText(f, "note") })}</span>}
      {f.score && f.how === "quick" && (f.tries ?? 0) >= 4 && <span className="muted career-fx-note">{t("league.settled")}</span>}
      <span className="muted career-fx-map">{f.map}</span>
    </li>
  );
}

// ---- the World Cyber Gathering LAN ---------------------------------------------------------------------

/** The invite card's words by how you got into the field (regions.rs Entry.how) */
const INVITED: Record<string, string> = { champion: "worlds.invitedChampion", cup: "worlds.invitedCup", cupRunnerUp: "worlds.invitedCupRunnerUp", runnerUp: "worlds.invitedRunnerUp" };

export function WorldFinals({ view, setView, name, tag, openTab }: { view: View; setView: (v: View) => void; name: (id: string) => string; tag: (id: string) => string; /** the live match page (career/live/) */ openTab?: TabProps["openTab"] }) {
  const { t } = useT("career");
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const c = view.career;
  const wf = view.worlds! as NonNullable<View["worlds"]> & WorldsMore;
  const clan = names(c).clan;
  void tag;
  const post = (what: string, map = "") =>
    run(`career:worlds:${c.id}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/worlds`, { what, map }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t(`worlds.done.${what}`, { map }));
    }, t("night.saving"));
  const working = busy(`career:worlds:${c.id}`);
  const last = view.career.year === (view.era?.lastYear ?? 2007);
  if (wf.qualified) {
    // (worded from how you got into the field; the Invite final only for a career without regions)
    const how = view.world?.drawn ? (wf.how && INVITED[wf.how]) || "worlds.invitedField" : "";
    const invited = how ? `${t(how, { top: wf.top ?? "", cup: wf.cup ?? "" })} ${t("worlds.invitedCost", { cost: wf.cost })}` : t("worlds.invited", { cost: wf.cost });
    // (staying home gives your place away for good: asked first, naming who goes instead)
    const stay = async () => {
      const q = wf.instead ? t("worlds.stayAskInstead", { clan: wf.instead }) : t("worlds.stayAsk");
      if (await ask(q, { ok: t("worlds.stayOk"), danger: true })) post("stay");
    };
    return (
      <section className="lg-box career-worlds-go">
        <h2 className="lg-h2"><WorldBadge name={t("worlds.title")} />{t(last ? "worlds.titleLast" : "worlds.title")}</h2>
        <p>{invited}</p>
        <div className="row">
          <BusyButton className="lg-go" busy={working} label={t("worlds.go", { cost: wf.cost })} busyLabel={t("night.saving")} disabled={c.fund < wf.cost} onClick={() => post("go")} />
          <button type="button" className="btn" disabled={working} onClick={stay}>{t("worlds.stay")}</button>
        </div>
        <p className="muted lg-small">{wf.instead ? t("worlds.stayNoteInstead", { clan: wf.instead }) : t("worlds.stayNote")}</p>
        {c.fund < wf.cost && <p className="career-warn">{t("worlds.short", { fund: c.fund, cost: wf.cost })}</p>}
      </section>
    );
  }
  const lan = wf.lan!;
  const me = c.clan.id;
  // (played without you: you didn't qualify, or stayed home; regions.rs)
  const away = !!lan.w.away;
  return (
    <section className="lg-box career-worlds" data-lan={away ? "away" : "you"}>
      <h2 className="lg-h2"><WorldBadge name={t("worlds.title")} />{t(last ? "worlds.titleLast" : "worlds.title")}</h2>
      <p className="lg-small lg-dim">{away ? t(lan.w.stayed ? "worldView.lanStayed" : "worldView.lanAway") : t("worlds.note")}</p>
      {away && lan.w.champion && <p className="panel">{t("worldView.lanChampion", { clan: lan.w.champion })}</p>}
      {lan.w.ended && <p className={`panel career-ended ${lan.w.ended}`}>{t(`worlds.ended.${lan.w.ended}`, { champion: lan.w.champion ?? "", prize: lan.w.paid ?? 0 })}</p>}
      {lan.veto && (
        <div className="panel career-veto">
          <h3>{t("worlds.vetoTitle", { clan: name(lan.veto.a === me ? lan.veto.b : lan.veto.a) })}</h3>
          <p className="muted">{t("worlds.vetoNote")}</p>
          {lan.veto.bans.length > 0 && (
            <ul className="career-bans">
              {lan.veto.bans.map(([who, m]) => <li key={m}>{t("worlds.struck", { clan: name(who), map: m })}</li>)}
            </ul>
          )}
          <div className="row" role="group" aria-label={t("worlds.vetoTitle", { clan: "" })}>
            {wf.pool.filter((m) => !lan.veto!.bans.some(([, b]) => b === m)).map((m) => (
              <button key={m} type="button" className="btn" disabled={working} onClick={() => post("strike", m)}>{t("worlds.strike", { map: m })}</button>
            ))}
          </div>
          {working && <p className="muted" role="status"><span className="spinner" aria-hidden="true" /> {t("night.saving")}</p>}
        </div>
      )}
      <div className="career-worlds-groups">
        {lan.tables.map((rows, g) => (
          <table key={g} className="career-table lg-table">
            <caption>{t("worlds.group", { g: g === 0 ? "A" : "B" })}</caption>
            <thead>
              <tr><th scope="col">{t("league.cols.clan")}</th><th scope="col" className="n">{t("league.cols.won")}</th><th scope="col" className="n">{t("league.cols.lost")}</th><th scope="col" className="n">{t("league.cols.rounds")}</th></tr>
            </thead>
            <tbody>
              {rows.map((r, i) => (
                <tr key={r.clan} className={`${r.clan === me ? "you" : ""}${i === 1 ? " cut" : ""}`}>
                  <th scope="row"><span className="lg-row-crest"><Crest clan={clan(r.clan)} size={20} /></span>{name(r.clan)}</th>
                  <td className="n">{r.won}</td><td className="n">{r.lost}</td><td className="n">{r.rounds_for - r.rounds_against}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ))}
      </div>
      {/* (the other clans' games on the hidden server: watch one live, or its recording once played) */}
      {openTab && (view.world?.lanGames ?? []).some((g) => (g.running && g.match) || (g.score && g.recording)) && (
        <ol className="rg-games compact lv-lan-games" aria-label={t("live.lanGames")}>
          {(view.world?.lanGames ?? []).filter((g) => (g.running && g.match) || (g.score && g.recording)).map((g) => (
            <GameRow key={g.q} c={c} g={g} label={g.stage === "group" ? t("worlds.group", { g: lan.w.groups[0].includes(g.a) ? "A" : "B" }) : t(`worlds.stage.${g.stage.startsWith("sf") ? "semi" : "final"}`)} openTab={openTab} />
          ))}
        </ol>
      )}
      {lan.w.series.length > 0 && (
        <ul className="career-fixtures lg-fixtures">
          {lan.w.series.map((s) => (
            <li key={s.id} className={`panel career-fixture${s.a === me || s.b === me ? " mine" : ""}`}>
              <span className="career-fx-team a"><Crest clan={clan(s.a)} size={26} /> {name(s.a)}</span>
              <b className="career-fx-score">{s.wins[0]} : {s.wins[1]}</b>
              <span className="career-fx-team b">{name(s.b)} <Crest clan={clan(s.b)} size={26} /></span>
              <span className="career-fx-how">{t(`worlds.stage.${s.id.startsWith("sf") ? "semi" : "final"}`)}{s.maps.length ? `: ${s.maps.map((m, i) => (s.games[i] ? `${m} ${s.games[i][0]}-${s.games[i][1]}` : m)).join(", ")}` : ""}</span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

// ---- the era's end ----------------------------------------------------------------------------

export function Finale({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const key = `career:finale:${c.id}`;
  const go = async (what: "continue" | "new") => {
    if (!(await ask(t(what === "continue" ? "era.continueAsk" : "era.newAsk"), { ok: t(what === "continue" ? "era.continue" : "era.new") }))) return;
    await run(key, async () => {
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/finale`, { what }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      toast(t(what === "continue" ? "era.continued" : "era.newStarted"));
      setView(v);
      if (what === "new") window.dispatchEvent(new CustomEvent("career-open", { detail: v.career.id }));
    }, t("night.saving"));
  };
  return (
    <section className="lg-box career-finale">
      <p className="career-sub">{t("era.finaleKicker", { year: view.era?.lastYear ?? 2007 })}</p>
      <h2 className="lg-h2">{t("era.finaleTitle")}</h2>
      <p>{t("era.finaleText", { clan: c.clan.name })}</p>
      <div className="row">
        <BusyButton className="lg-go" busy={busy(key)} label={t("era.continue")} busyLabel={t("night.saving")} onClick={() => go("continue")} />
        <button type="button" className="btn" disabled={busy(key)} onClick={() => go("new")}>{t("era.new")}</button>
      </div>
      <p className="muted">{t("era.newNote")}</p>
    </section>
  );
}

/** The career's legacy, once the era's over */
export function Legacy({ l }: { l: Memorial & { clan?: string } }) {
  const { t } = useT("career");
  return (
    <section className="lg-box career-legacy">
      <h3>{t("era.legacy")}</h3>
      <p>{t("era.legacyLine", { seasons: l.seasons, won: l.won, lost: l.lost, titles: l.titles, best: l.best ? t("fate.bestLine", { division: t(`ladder.divisions.${l.best.division}`), place: l.best.place }) : "-" })}</p>
    </section>
  );
}

/** League's line to Past seasons: the last season in a line, or what the page holds */
function PastLine({ view, openTab }: Pick<TabProps, "view" | "openTab">) {
  const { t } = useT("career");
  const last = (view.ladder?.history ?? []).slice(-1)[0];
  return (
    <section className="panel lg-pastline" data-past-line>
      <b>{t("pastSeasons.title")}</b>
      <span className="wk-dim">{last ? t("pastSeasons.last", { line: t("ladder.line", { season: t(`seasons.${last.season}`), year: last.year, league: last.league, place: last.place, won: last.won, lost: last.lost, ended: t(`ladder.ended.${last.ended || "missed"}`) }) }) : t("pastSeasons.lineNone")}</span>
      <button type="button" className="link inline" onClick={() => openTab("past")}>{t("pastSeasons.open")}</button>
    </section>
  );
}
