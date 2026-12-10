// The League tab (mockup v5 09-league): the next match on the stage, the season road (league,
// playoffs, World Finals), the world map and the table; then the World Finals LAN, the week's
// matches, the seasons played, the league's settings and news. The era's finale and legacy sit
// on top when they're due.
import { useState } from "react";
import { postJson, useActions } from "../../api";
import { useT } from "../../i18n";
import { BusyButton, Info, SectionHead, useConfirm, useToast } from "../../ui";
import { Crest } from "./art";
import { Portrait } from "./models";
import { FilePick, RivalPick } from "./parts";
import type { TabProps } from "./tabProps";
import { failed, type Career as CareerData, type Fail, type Fixture, type Memorial, type Night, type Row, type Sim, type View } from "./types";
import { WORLD } from "./worldmap";
import stageArt from "./league-stage.webp";
import "./league.css";
import MoreLinks from "./more/Links";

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
/** The World Finals' ballroom (Rotterdam) */
const FINALS: [number, number] = [4.5, 52];
/** the app's home countries (gm_people regions) on the map */
export const CONTINENT: Record<string, string> = { us: "na", br: "sa", uk: "eu", de: "eu", se: "eu", fi: "eu", fr: "eu", nl: "eu", dk: "eu", pl: "ee", ru: "ee", kr: "as", au: "oc" };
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
  const leagueWeeks = Math.max(0, ...s.fixtures.filter((f) => f.stage === "league").map((f) => f.week));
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
        {left.map((id) => <Portrait key={id} id={id} name={person(id).name} game={c.game} size={176} className="lg-man" />)}
      </div>
      <div className="lg-men r" aria-hidden="true">
        {theirs.map((id) => <Portrait key={id} id={id} name={person(id).name} game={c.game} size={176} className="lg-man" />)}
      </div>
      <div className="lg-vsbox">
        <div className="lg-vs">
          <div><Crest clan={c.clan} size={112} /><b>{c.clan.name}</b></div>
          <em>{t("league.vs")}</em>
          <div><Crest clan={nm.clan(n.vs)} size={112} /><b>{them}</b></div>
        </div>
        <p>{where}{stakes ? ` ${stakes}` : ""}</p>
        <button type="button" className="lg-go" onClick={() => openTab("week")}>{t("league2.getReady")}</button>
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
  const canGo = view.ladder?.next && !view.era?.finale && !view.worlds?.qualified && !(view.worlds?.lan && !view.worlds.lan.w.ended && !view.worlds.lan.w.stayed);
  return (
    <section className={`lg-stage lg-ended career-ended ${s.ended}`} style={{ backgroundImage: `url(${stageArt})` }}>
      <div className="lg-vsbox">
        <Crest clan={c.clan} size={112} />
        <b className="lg-ended-title">{t(`league2.endedTitle.${s.ended}`)}</b>
        <p>{t(`league.ended.${s.ended}`, { league: s.name })}</p>
        {canGo && (
          <>
            <p className="career-next-div">{t(`ladder.next.${nextWay(s.division || "open", view.ladder!.next!)}`, { division: t(`ladder.divisions.${view.ladder!.next}`) })}</p>
            <BusyButton className="lg-go" busy={busy(`career:next:${c.id}`)} label={t("ladder.start")} busyLabel={t("ladder.starting")} onClick={nextSeason} />
          </>
        )}
      </div>
    </section>
  );
}

// ---- the season road --------------------------------------------------------------------------

function Step({ clan, label, state, score }: { clan?: ClanLike; label: string; state: "past" | "now" | "future"; score?: "won" | "lost" | "" }) {
  return (
    <li className={`lg-step ${state}`} title={clan?.name}>
      <span className="lg-step-lg">{clan ? <Crest clan={clan} size={34} /> : <span className="lg-q">?</span>}</span>
      <span className={score ? `lg-step-score ${score}` : ""}>{label}</span>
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
  const lanOn = !!lan && !lan.w.stayed;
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
  const series = (x: typeof sf, label: string) =>
    x ? <Step key={label} clan={nm.clan(x.a === me ? x.b : x.a)} label={x.wins[0] + x.wins[1] > 0 ? `${x.a === me ? x.wins[0] : x.wins[1]} : ${x.a === me ? x.wins[1] : x.wins[0]}` : label} state={x.wins[0] + x.wins[1] > 0 ? "past" : "now"} score={x.wins[0] + x.wins[1] > 0 ? ((x.a === me ? x.wins[0] > x.wins[1] : x.wins[1] > x.wins[0]) ? "won" : "lost") : ""} /> : <Step key={label} label={label} state="future" />;
  const clans = s.clans.length || 8;
  return (
    <div className="lg-road">
      <section className={`lg-leg${!inPlayoffs && !lanOn ? " on" : ""}`} aria-label={s.name}>
        <header><b>{s.name}</b><span>{t("league2.topFour", { n: clans })}</span></header>
        <ol className="lg-steps">{leagueFx.map((f) => step(f, t("league.week", { week: f.week })))}</ol>
      </section>
      <section className={`lg-leg${inPlayoffs && !lanOn ? " on" : ""}`} aria-label={t("league2.playoffs")}>
        <header><b>{t("league2.playoffs")}</b><span>{t(s.division === "invite" ? "league2.flyOut" : "league2.titleDecided")}</span></header>
        <ol className="lg-steps">
          {step(semi, t("league2.semi"))}
          {step(fin, t("league2.final"))}
        </ol>
      </section>
      <section className={`lg-leg${lanOn ? " on" : ""}`} aria-label={t("league2.worldFinals")}>
        <header><b>{t("league2.worldFinals")}</b><span>{t("league2.ballroom")}</span></header>
        <ol className="lg-steps">
          <Step label={t("league2.groups")} state={lanOn && lan ? (lan.w.series.length ? "past" : "now") : "future"} />
          {series(sf, t("league2.semi"))}
          {series(wfin, t("league2.grandFinal"))}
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
      <h2 className="lg-h2">{s.name}</h2>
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
                {(r.clan === s.rival || (s.rivals ?? []).includes(r.clan)) && <span className="career-rival">{t("league.rival")}</span>}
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
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const s = c.league;
  const home = CONTINENT[c.clan.region] ?? "na";
  const [sel, setSel] = useState(home);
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
  const setLevel = (level: string) =>
    run(`career:level:${c.id}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/level`, { level }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("league.levelSaved", { level: t(`league.levels.${level}.name`) }));
    }, t("league.saving"));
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
      <div className="lg-top">
        {s.ended ? <Ended view={view} setView={setView} /> : <Stage view={view} openTab={openTab} nm={nm} />}
        <Road view={view} nm={nm} />
      </div>
      {view.worlds && (view.worlds.qualified || (view.worlds.lan && !view.worlds.lan.w.stayed)) && <WorldFinals view={view} setView={setView} name={nm.name} tag={nm.tag} />}
      <div className="lg-two">
        <section className="lg-box lg-mapbox">
          <div className="lg-world-wrap">
            <WorldMap c={c} home={home} sel={sel} pick={setSel} />
          </div>
          <div className="lg-regions" role="group" aria-label={t("league2.regionsLabel")}>
            {REGION_ORDER.map((r) => (
              <button key={r} type="button" aria-pressed={r === sel} onClick={() => setSel(r)}>{t(`league2.regions.${r}.name`)}</button>
            ))}
          </div>
          <div className="lg-wcap">
            <p>
              <b className="lg-sig">{sel === home ? s.name : t(`league2.regions.${sel}.name`)}.</b> {t(`league2.regions.${sel}.note`)}
              {there.length > 0 && <> {t("league2.fromThere", { clans: there.map((o) => o.name).join(", ") })}</>}
            </p>
            {sel === home && <span className="lg-dim">{t("league2.home")}</span>}
          </div>
        </section>
        <Table view={view} nm={nm} />
      </div>
      {shown.map((w) => {
        const [stage, week] = w.split(":");
        const fx = s.fixtures.map((f, i) => ({ f, i })).filter(({ f }) => f.stage === stage && String(f.week) === week);
        return (
          <section key={w}>
            <SectionHead title={stage === "league" ? t("league.week", { week }) : t(`league.stage.${stage}`)} />
            <ul className="career-fixtures lg-fixtures">
              {fx.map(({ f, i }) => (
                <FixtureRow key={i} f={f} i={i} s={s} you={c.clan.id} nm={nm} sim={s.running && s.running[0] === i ? view.league_sim ?? null : null} />
              ))}
            </ul>
          </section>
        );
      })}
      {(view.ladder?.history ?? []).length > 0 && (
        <section>
          <SectionHead title={t("ladder.history")} />
          <ul className="panel career-history">
            {view.ladder!.history.map((h, i) => (
              <li key={i}>{t("ladder.line", { season: t(`seasons.${h.season}`), year: h.year, league: h.league, place: h.place, won: h.won, lost: h.lost, ended: t(`ladder.ended.${h.ended || "missed"}`) })}</li>
            ))}
          </ul>
        </section>
      )}
      <section>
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
      </section>
      <section>
        <SectionHead title={t("league.levelTitle")} note={t("league.levelNote")} />
        <div className="career-levels" role="radiogroup" aria-label={t("league.levelTitle")}>
          {(view.levels ?? ["quick", "light", "balanced", "full"]).map((l) => (
            <button key={l} type="button" role="radio" aria-checked={s.level === l} className="panel career-level" disabled={busy(`career:level:${c.id}`)} onClick={() => s.level !== l && setLevel(l)}>
              <b>{t(`league.levels.${l}.name`)}</b>
              <span>{t(`league.levels.${l}.text`)}</span>
            </button>
          ))}
        </div>
        {busy(`career:level:${c.id}`) && (
          <p className="muted" role="status">
            <span className="spinner" aria-hidden="true" /> {t("league.saving")}
          </p>
        )}
        <p className="muted">{t("league.levelAlways")}</p>
        <SectionHead title={t("rivals.title")} note={t("rivals.later")} />
        <RivalPick
          value={view.rivals ?? "normal"}
          disabled={busy(`career:rivals:${c.id}`)}
          set={(r) => run(`career:rivals:${c.id}`, async () => {
            const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/league`, { rivals: r }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
            if (failed(v)) return toast(v.error, true);
            setView(v);
            toast(t("rivals.changed", { name: t(`rivals.${r}.name`) }));
          }, t("league.saving"))}
        />
        {busy(`career:rivals:${c.id}`) && <p className="muted" role="status"><span className="spinner" aria-hidden="true" /> {t("league.saving")}</p>}
        {s.level !== "quick" && (
          <div className="row career-league-pause">
            <BusyButton
              className="btn"
              busy={busy(`career:league:${c.id}`)}
              label={s.paused ? t("league.resume") : t("league.pause")}
              busyLabel={t("league.saving")}
              onClick={() => run(`career:league:${c.id}`, async () => {
                const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/league`, { paused: !s.paused }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
                if (failed(v)) return toast(v.error, true);
                setView(v);
                toast(s.paused ? t("league.resumed") : t("league.paused"));
              }, t("league.saving"))}
            />
            <span className="muted">{s.paused ? t("league.pausedNote") : t("league.pauseNote")}</span>
          </div>
        )}
      </section>
      <section>
        <SectionHead title={t("make.rivalTitle")} note={t("make.rivalNote")} />
        <FilePick label={t("make.importRival")} accept=".lsroster,.json" disabled={busy(`career:rival:${c.id}`)} onText={(text) => run(`career:rival:${c.id}`, async () => {
          const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/import`, { as: "rival", text }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
          if (failed(r)) return toast(r.error, true);
          setView(r);
          toast(t("make.rivalAdded"));
        }, t("night.saving"))} />
      </section>
    </div>
  );
}

export function FixtureRow({ f, i, s, you, nm, sim }: { f: Fixture; i: number; s: NonNullable<CareerData["league"]>; you: string; nm: Names; sim: Sim | null }) {
  const { t } = useT("career");
  const mine = f.a === you || f.b === you;
  const how = f.score
    ? t(`league.how.${f.how || "quick"}`)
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
      <span className="career-fx-how" data-how={f.score ? f.how || "quick" : "open"}>{how}</span>
      {f.note && !f.score && <span className="career-warn career-fx-note">{t("league.admins", { why: f.note })}</span>}
      <span className="muted career-fx-map">{f.map}</span>
    </li>
  );
}

// ---- the World Finals LAN ---------------------------------------------------------------------

export function WorldFinals({ view, setView, name, tag }: { view: View; setView: (v: View) => void; name: (id: string) => string; tag: (id: string) => string }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const wf = view.worlds!;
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
    return (
      <section className="lg-box career-worlds-go">
        <h2 className="lg-h2">{t(last ? "worlds.titleLast" : "worlds.title")}</h2>
        <p>{t("worlds.invited", { cost: wf.cost })}</p>
        <div className="row">
          <BusyButton className="lg-go" busy={working} label={t("worlds.go", { cost: wf.cost })} busyLabel={t("night.saving")} disabled={c.fund < wf.cost} onClick={() => post("go")} />
          <button type="button" className="btn" disabled={working} onClick={() => post("stay")}>{t("worlds.stay")}</button>
        </div>
        {c.fund < wf.cost && <p className="career-warn">{t("worlds.short", { fund: c.fund, cost: wf.cost })}</p>}
      </section>
    );
  }
  const lan = wf.lan!;
  const me = c.clan.id;
  return (
    <section className="lg-box career-worlds">
      <h2 className="lg-h2">{t(last ? "worlds.titleLast" : "worlds.title")}</h2>
      <p className="lg-small lg-dim">{t("worlds.note")}</p>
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
