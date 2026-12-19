// The result (mockup v5 12-result): Victory or Defeat with the score, the player of the match,
// the coach's notes, what it changed and the scoreboard. Opened when a result comes in, or
// from a night on the week.
import { useState } from "react";
import { ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { fmtList, useT } from "../../i18n";
import { BusyButton, Info, useConfirm, useToast } from "../../ui";
import { Crest } from "./art";
import { Portrait } from "./models";
import { gk, memoryText } from "./parts";
import type { TabProps } from "./tabProps";
import { failed, rating, type Career as CareerData, type Fail, type Line, type Night, type Note, type Outcome, type View } from "./types";
import { clanName, clanOf, goTo, outcomeOf, picked, roundName, useReplay } from "./weekKit";
import "./week.css";
import { ShareButton } from "../../share/ShareButton";
import { card } from "../../share/cards";
import { FLAGS } from "./more/flags";
import { clanRef, crestImages } from "./shareCards";
import { StopHistory } from "./stops";
import { nextReal, nightKind } from "./more/leagueKit";
import AfterMatch from "./feel/AfterMatch";
import { CoachMap, useCoachWords, useNoteText } from "./coachLive";
import type { FeelNight } from "./feel/types";

export default function ResultPage({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  return (
    <>
      <Result view={view} setView={setView} openTab={openTab} />
      {/* (careerux: how many recordings are kept is Career settings › This career's Recording storage; it was here too) */}
      {view.recordings && <p className="wk-sm wk-dim">{t("result.recordingsWhere")} <button type="button" className="link inline" onClick={() => openTab("settings")}>{t("menu.settings")}</button></p>}
    </>
  );
}

export function Result({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const fate = view.consequences;
  const done = c.nights.filter((n) => n.state === "done" && n.result);
  const [pick, setPick] = useState<string | null>(() => picked("result"));
  const n = done.find((d) => d.id === pick) ?? done[done.length - 1];
  if (!n || !n.result) return <p className="panel muted">{t("result.none")}</p>;
  const r = n.result;
  const vs = clanOf(c, n.vs);
  const vsName = clanName(c, n.vs);
  const [us, them] = r.score;
  const how = us > them ? "victory" : us < them ? "defeat" : "draw";
  const all = [...r.teams[0], ...r.teams[1]];
  const potm = [...all].sort((a, b) => rating(b) - rating(a))[0];
  const potmOurs = !!potm && r.teams[0].includes(potm);
  const nameOf = (l: Line) => (l.id === "you" ? t("lineup.you") : l.name);
  const played = r.log.length > 0 || all.length > 0;
  // your caller's record tonight: sent somewhere and went, suggestions, overrules (role.rs)
  const judged = r.log.filter((x) => x.you && x.you[0] >= 0);
  const went = judged.filter((x) => x.you![0] === 1).length;
  const [sug, taken, over] = r.calls ?? [0, 0, 0];
  const callsLine = judged.length || sug || over ? [judged.length ? t("role.went", { went, judged: judged.length }) : "", sug ? t("role.suggested", { count: sug, taken }) : "", over ? t(gk("role.overruledLine", c.players.find((p) => p.id === c.role?.caller)?.g), { count: over }) : ""].filter(Boolean).join(" ") : "";
  // who played in your place on a skipped or watched night: your clan's player who's on the bench
  const standIn = c.players.find((p) => p.clan === c.clan.id && p.bench && r.teams[0].some((l) => l.id === p.id || l.name === p.name));
  // the flavor line: how it felt
  const diff = Math.abs(us - them);
  const worst = [...r.teams[0]].sort((a, b) => rating(a) - rating(b))[0];
  // (a forfeit isn't a loss that was played out: no "they were better", no coach's look at it; K-25)
  const forfeit = r.how === "forfeit";
  const flavor = !played || forfeit ? "" : how === "victory" ? t(diff >= 9 ? "week2.result.flavor.rout" : r.overtime ? "week2.result.flavor.overtime" : diff <= 3 ? "week2.result.flavor.close" : "week2.result.flavor.honest") : how === "defeat" ? t(diff >= 9 ? "week2.result.flavor.routLoss" : diff <= 3 ? "week2.result.flavor.closeLoss" : "week2.result.flavor.better", { name: worst ? nameOf(worst) : "" }) : "";
  const round = roundName(c, n);
  // (a LAN this year in the cabinet: a trophy card for it)
  // (the share card follows the night's game feel setting: Share card, when the night had one)
  const shareOn = ((n as FeelNight).feel?.features.share ?? "on") !== "off";
  const lanLook = (view.more?.looks.unlocks ?? []).find((l) => (l.kind === "lan_gold" || l.kind === "lan_silver") && !l.gone && l.year === c.year) as { kind: string; args?: Record<string, unknown> } | undefined;
  return (
    <div className="wk-page career-result">
      <section className={`wk-stage wk-result career-hero ${how}`}>
        {potm && (
          <div className="wk-result-man" aria-hidden="true">
            <Portrait id={potm.id || potm.name} name={potm.name} game={c.game} size={300} />
          </div>
        )}
        <div className="wk-rs">
          <h1>{t(`result.${how}`)}</h1>
          <p className="wk-fin career-hero-score">{us} : {them}</p>
          {forfeit && <p className="wk-sm wk-dim" data-forfeit-rounds>{t("result.forfeitRounds", { count: r.log.length })}</p>}
          <p className="wk-rs-line">
            {played ? t("week2.result.line", { kind: round || nightKind(t, n), clan: vsName, map: r.map }) : t("result.lineUnplayed", { kind: nightKind(t, n), clan: vsName, map: r.map })} {flavor}
          </p>
          {(r.how === "skip" || r.how === "watch" || r.how === "quick") && (
            <p className="career-standin">
              {t(`result.how.${r.how}`)} {standIn ? t("result.standIn", { name: standIn.name }) : t("result.noStandIn")}
            </p>
          )}
          {r.how === "forfeit" && <p className="career-standin">{t("fate.forfeited")}</p>}
          {r.how === "noshow" && <p className="career-standin">{t("result.how.noshow")}</p>}
          <StopHistory n={n} />
          {callsLine && <p className="career-standin">{callsLine}</p>}
          <div className="wk-row wk-rs-btns">
            {/* (one next step: people waiting in the Locker room come first, as on the Week) */}
            {view.waiting > 0 ? (
              <>
                <button type="button" className="wk-go" onClick={() => openTab("locker")}>
                  {t("result.toLocker")}
                  <span className="wk-cnt">{view.waiting}</span>
                </button>
                <button type="button" className="wk-btn wk-big" onClick={() => openTab("week")}>{t("week2.result.toWeek")}</button>
              </>
            ) : (
              <>
                <button type="button" className="wk-go" onClick={() => openTab("week")}>{t("week2.result.next")}</button>
                <button type="button" className="wk-btn wk-big" onClick={() => openTab("locker")}>{t("result.toLocker")}</button>
              </>
            )}
            {FLAGS.share && played && shareOn && (
              <ShareButton
                className="wk-btn wk-big share-btn"
                card={async () => {
                  const me = r.teams[0].find((l) => l.id === "you");
                  return card(
                    "match",
                    {
                      map: r.map,
                      mode: round || nightKind(t, n),
                      kicker: c.clan.name,
                      teams: [
                        { name: c.clan.name, score: us, players: r.teams[0].map(nameOf) },
                        { name: vsName, score: them, players: r.teams[1].map(nameOf) },
                      ],
                      winner: us > them ? 1 : us < them ? 2 : 0,
                      ...(potm ? { mvp: { name: nameOf(potm), line: t("result.shareMvp", { k: potm.k, d: potm.d }) } } : {}),
                      ...(me ? { you: { kills: me.k, deaths: me.d } } : {}),
                    },
                    { images: await crestImages(c.clan, vs) },
                  );
                }}
              />
            )}
            {FLAGS.share && n.kind === "lan" && lanLook && (
              <ShareButton
                className="wk-btn wk-big share-btn"
                label={t("result.shareLan")}
                card={async () =>
                  card(
                    "lan_trophy",
                    {
                      event: String(lanLook.args?.name ?? t("morePeople.cab.lanName")),
                      clan: clanRef(c.clan),
                      place: t(lanLook.kind === "lan_gold" ? "morePeople.cab.champions" : "morePeople.cab.finalists"),
                      roster: [t("lineup.you"), ...c.players.filter((p) => p.clan === c.clan.id && !p.bench).map((p) => p.name)].slice(0, 6),
                    },
                    { images: await crestImages(c.clan) },
                  )
                }
              />
            )}
            {fate?.replay === n.id && (
              <BusyButton
                className="wk-btn wk-big"
                busy={busy(`career:replay:${c.id}`)}
                label={t("fate.replay")}
                busyLabel={t("night.saving")}
                onClick={async () => {
                  if (!(await ask(t("fate.replayAsk"), { ok: t("fate.replay") }))) return;
                  await run(`career:replay:${c.id}`, async () => {
                    const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/replay`, { night: n.id }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
                    if (failed(v)) return toast(v.error, true);
                    toast(t("fate.replayed"));
                    setView(v);
                    openTab("week");
                  }, t("night.saving"));
                }}
              />
            )}
          </div>
        </div>
        {potm && (
          <div className="wk-mvp career-potm">
            <span className="wk-sig">{t("result.potm")}</span>
            <b>{nameOf(potm)}</b>
            <span>
              {t("result.potmLine", { k: potm.k, d: potm.d })}
              {potm.clutch > 0 && <>, {t("result.potmClutch", { count: potm.clutch })}</>}
              {!potmOurs && vs && <> ({vs.name})</>}
            </span>
          </div>
        )}
      </section>
      <section className="wk-trio">
        {played && !forfeit ? <Coach key={n.id} c={c} n={n} openTab={openTab} talk={!!view.talk} /> : <div className="wk-box" />}
        <Changed view={view} n={n} />
        {played ? <Scoreboard c={c} n={n} /> : <div className="wk-box" />}
      </section>
      {played && <AfterMatch view={view} setView={setView} openTab={openTab} night={n as FeelNight} />}
      {played && <PlanRecord r={r} />}
      {done.length > 1 && (
        <div className="wk-other-results">
          <span className="wk-sm wk-dim">{t("week2.result.others")}</span>
          <div className="chips" role="group">
            {done.map((d) => (
              <button key={d.id} type="button" className="chip" aria-pressed={d.id === n.id} onClick={() => setPick(d.id)}>
                {nightKind(t, d)}: {t("night.vs", { clan: clanName(c, d.vs) })}
              </button>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

/** The coach's three notes (career/coach.rs), each with its rounds and the moment in Replay
 *  when the night was recorded, beside his map of the night (where you died, where they did, a
 *  pin where a note points: halftime.rs); then every round, on its own page. With AI
 *  Conversation on, the notes in his own words (the written ones when the model can't). */
export function Coach({ c, n, openTab, talk }: { c: CareerData; n: Night; openTab: TabProps["openTab"]; talk?: boolean }) {
  const { t } = useT("career");
  const { t: tc } = useT("coachnotes");
  const replay = useReplay();
  const r = n.result!;
  const notes: Note[] = r.coach ?? [];
  const pin = (k: string) => (k === "cost" ? "bad" : k === "keep" ? "ok" : "");
  const [focus, setFocus] = useState<number | null>(null);
  const [said, setSaid] = useState<(string | null)[]>([]);
  const writing = useCoachWords(c.id, n.id, false, notes, !!talk, setSaid);
  const words = useNoteText();
  return (
    <div className="wk-box wk-coach-box">
      <h2>{t("week2.result.coachTitle", { map: r.map })}</h2>
      <div className="wk-coach-split">
        <CoachMap c={c} n={n} focus={focus !== null ? notes[focus]?.rounds : null} />
        <div>
          {notes.length ? (
            <ol className="career-coach wk-coach">
              {notes.map((x, i) => (
                <li key={i} className={`career-note ${x.kind}${focus === i ? " focus" : ""}`} onMouseEnter={() => setFocus(i)} onMouseLeave={() => setFocus(null)} onFocus={() => setFocus(i)} onBlur={() => setFocus(null)}>
                  <span className={`wk-pin ${pin(x.kind)}`}>{i + 1}</span>
                  <div>
                    <span className="career-note-kind wk-sm wk-dim">{t(`result.coachKind.${x.kind}`)}</span>
                    <p>{words(x, said[i])}</p>
                    {(said[i] || x.said) && <p className="wk-sm wk-dim cm-written" title={tc("words.written")}>{t(x.key, x.args as Record<string, string>)}</p>}
                    {x.rounds.length > 0 && <p className="wk-sm wk-dim">{t("result.coachRounds", { rounds: x.rounds.join(", ") })}</p>}
                    {x.replay && ON_THIS_COMPUTER && <BusyButton className="wk-btn wk-small" busy={replay.opening(`n${i}`)} label={t("result.watchReplay")} busyLabel={t("result.opening")} onClick={() => replay.open(`n${i}`, x.replay![0], x.replay![1], t("result.replayNight", { vs: clanName(c, n.vs), map: r.map, us: r.score[0], them: r.score[1] }))} />}
                  </div>
                </li>
              ))}
            </ol>
          ) : (
            <p className="wk-dim">{t("result.coachNone")}</p>
          )}
          {writing && <p className="wk-sm wk-dim cm-none"><span className="spinner" aria-hidden="true" /> {tc("words.writing")}</p>}
        </div>
      </div>
      {!r.recording && <p className="wk-sm wk-dim career-coach-note">{t("result.notRecorded")}</p>}
      <button type="button" className="wk-btn wk-coach-more" onClick={() => goTo(openTab, "why", n.id)}>{t(outcomeOf(r) === "lost" ? "week2.whyLost" : "week2.result.everyRound")}</button>
    </div>
  );
}

/** the night's own result memory, one per player who played (story.rs after_night) */
const NIGHT_KEYS = ["memories.nightScrimWon", "memories.nightScrimLost", "memories.nightScrimTied", "memories.nightMatchWon", "memories.nightMatchLost", "memories.nightMatchTied"];

/** What tonight's people took from it: only tonight's players and tonight's opponents (someone who
 *  left isn't one, C-028), and the same memory shared by several of them as one line (each one's
 *  K-D beside the name for the night's result) */
function changedLines(c: CareerData, n: Night) {
  const r = n.result;
  const played = new Set([...(r?.teams[0] ?? []), ...(r?.teams[1] ?? [])].map((l) => l.id).filter(Boolean));
  const tonight = (p: CareerData["players"][number]) => played.has(p.id) || p.clan === n.vs;
  const groups = new Map<string, { ps: CareerData["players"]; m: CareerData["players"][number]["memories"][number]; kd: string[] }>();
  for (const p of c.players.filter(tonight)) {
    for (const m of p.memories.filter((x) => x.night === n.id)) {
      const shared = NIGHT_KEYS.includes(m.key) ? { ...m.args, k: 0, d: 0 } : m.args;
      const key = `${m.key}|${m.count}|${JSON.stringify(shared)}`;
      const g = groups.get(key) ?? { ps: [], m, kd: [] };
      g.ps.push(p);
      g.kd.push(NIGHT_KEYS.includes(m.key) ? `${p.name} ${String(m.args.k ?? 0)}-${String(m.args.d ?? 0)}` : p.name);
      groups.set(key, g);
    }
  }
  return [...groups.values()].map((g) => ({ ps: g.ps, m: g.m, names: fmtList(g.kd) }));
}

/** What it changed: the table, people's memories of the night, the money, the head-to-head, what's next */
function Changed({ view, n }: { view: View; n: Night }) {
  const { t } = useT("career");
  const c = view.career;
  const vs = clanOf(c, n.vs);
  const table = view.table ?? [];
  const place = table.findIndex((x) => x.clan === c.clan.id);
  const changed = changedLines(c, n);
  const ledger = (view.money?.ledger ?? []).find((l) => l.night === n.id);
  const h2h = c.nights.filter((x) => x.vs === n.vs && x.state === "done" && x.result && x.result.log.length + x.result.teams[0].length > 0 && c.nights.indexOf(x) <= c.nights.indexOf(n));
  const won = h2h.filter((x) => x.result!.score[0] > x.result!.score[1]).length;
  // (next up: the next night that's played, past a rest night)
  const next = nextReal(c);
  const division = c.league?.division || "open";
  return (
    <div className="wk-box">
      <h2>{t("result.changed")}</h2>
      <ul className="wk-cons wk-cons-lg career-changed">
        {place >= 0 && n.kind === "match" && (
          <li><span className="wk-lg"><Crest clan={c.clan} size={36} /></span><span>{t("week2.result.place", { place: t("header.ord", { count: place + 1, ordinal: true, n: place + 1 }), league: c.league?.name || t(`ladder.divisions.${division}`) })}</span></li>
        )}
        {changed.map(({ ps, m, names }, i) => (
          <li key={i} className={m.weight > 0 ? "good" : m.weight < 0 ? "bad" : ""} data-changed={ps.length > 1 ? "many" : "one"}>
            <Portrait id={ps[0].id} name={ps[0].name} game={c.game} size={40} />
            <span className={m.weight > 0 ? "wk-ok" : m.weight < 0 ? "wk-bad" : ""}>
              {ps.length === 1
                ? t("result.remembersLine", { name: ps[0].name, text: memoryText(m) })
                : NIGHT_KEYS.includes(m.key)
                  ? t("result.rememberNight", { names, text: t(`result.night.${m.key.slice("memories.night".length)}`, m.args as Record<string, string>) })
                  : t("result.rememberTogether", { names, text: memoryText(m) })}
            </span>
          </li>
        ))}
        {!changed.length && <li><span className="wk-lg" /><span className="wk-dim">{t("result.nothingChanged")}</span></li>}
        {vs && h2h.length > 0 && <li><span className="wk-lg"><Crest clan={vs} size={36} /></span><span>{t("week2.result.h2h", { won, lost: h2h.length - won, clan: vs.name })}</span></li>}
        {ledger && <li><span className="wk-lg"><Crest clan={c.clan} size={36} /></span><span>{t("week2.result.fund", { fund: ledger.fund < 0 ? `-$${-ledger.fund}` : `$${ledger.fund}` })}</span></li>}
        {next && clanOf(c, next.vs) && <li><span className="wk-lg"><Crest clan={clanOf(c, next.vs)!} size={36} /></span><span>{t("week2.result.nextUp", { clan: clanName(c, next.vs), map: next.map })}</span></li>}
      </ul>
    </div>
  );
}

/** The scoreboard: kills and deaths, yours first (with your tag), then theirs */
function Scoreboard({ c, n }: { c: CareerData; n: Night }) {
  const { t } = useT("career");
  const r = n.result!;
  const tag = (c.clan.tag || "").trim();
  const sort = (ls: Line[]) => [...ls].sort((a, b) => b.k - a.k || a.d - b.d);
  const name = (l: Line) => (l.id === "you" ? t("lineup.you") : l.name);
  return (
    <div className="wk-box">
      <table className="wk-board career-board">
        <thead>
          <tr>
            <th scope="col">{t("result.board")}</th>
            <th scope="col" className="n">{t("result.cols.k")}</th>
            <th scope="col" className="n">{t("result.cols.d")}</th>
          </tr>
        </thead>
        <tbody>
          {sort(r.teams[0]).map((l) => (
            <tr key={`a${l.name}`} className="us">
              <th scope="row">{tag ? `[${tag}]` : ""}{name(l)}</th>
              <td className="n">{l.k}</td>
              <td className="n">{l.d}</td>
            </tr>
          ))}
          {sort(r.teams[1]).map((l) => (
            <tr key={`b${l.name}`}>
              <th scope="row">{name(l)}</th>
              <td className="n">{l.k}</td>
              <td className="n">{l.d}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** The full scoreboard (headshots, damage, openings, clutches), on the round-by-round page */
export function Board({ title, lines, nameOf }: { title: string; lines: Line[]; nameOf: (l: Line) => string }) {
  const { t } = useT("career");
  const pct = (a: number, b: number) => (b ? Math.round((100 * a) / b) : 0);
  return (
    <table className="panel career-board wk-fullboard">
      <caption>{title}</caption>
      <thead>
        <tr>
          <th scope="col">{t("result.cols.name")}</th>
          <th scope="col">{t("result.cols.k")}</th>
          <th scope="col">{t("result.cols.d")}</th>
          <th scope="col">{t("result.cols.hs")}<Info text={t("result.colInfo.hs")} /></th>
          <th scope="col">{t("result.cols.adr")}<Info text={t("result.colInfo.adr")} /></th>
          <th scope="col">{t("result.cols.open")}<Info text={t("result.colInfo.open")} /></th>
          <th scope="col">{t("result.cols.clutch")}</th>
          <th scope="col">{t("result.cols.multi")}<Info text={t("result.colInfo.multi")} /></th>
        </tr>
      </thead>
      <tbody>
        {lines.map((l) => (
          <tr key={l.name} className={l.id === "you" ? "you" : undefined}>
            <th scope="row">{nameOf(l)}</th>
            <td>{l.k}</td>
            <td>{l.d}</td>
            <td>{pct(l.hs, l.k)}%</td>
            <td>{l.rounds ? Math.round(l.dmg / l.rounds) : 0}</td>
            <td>{l.ok}-{l.od}</td>
            <td>{l.clutch}</td>
            <td>{l.k3 + l.k4 + l.k5}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** Tonight per plan of yours: rounds, won, meetings made of all, throws that landed (knows.rs record) */
export function PlanRecord({ r }: { r: Outcome }) {
  const { t } = useT("career");
  const by = new Map<string, number[]>();
  for (const x of r.log) {
    const yoursT = (x.w === 0 && x.side === "T") || (x.w === 1 && x.side === "CT");
    const yoursCT = (x.w === 0 && x.side === "CT") || (x.w === 1 && x.side === "T");
    const plan = (yoursT ? x.plans?.[0] : yoursCT ? x.plans?.[1] : "") || "";
    if (!plan) continue;
    const e = by.get(plan) ?? [0, 0, 0, 0, 0, 0];
    e[0]++;
    e[1] += x.w === 0 ? 1 : 0;
    (x.rec ?? []).forEach((v, i) => (e[2 + i] += v));
    by.set(plan, e);
  }
  if (!by.size) return null;
  return (
    <section className="wk-box wk-plans">
      <h2>{t("practice.recordTitle")}</h2>
      <p className="wk-sm wk-dim">{t("practice.recordNote")}</p>
      <ul className="career-plan-record">
        {[...by.entries()].map(([plan, e]) => (
          <li key={plan} className="panel">
            <b>{plan}</b>
            <span>{t("practice.recordRounds", { rounds: e[0], won: e[1] })}</span>
            {e[2] + e[3] > 0 && <span className={e[3] > e[2] ? "career-warn" : ""}>{t("practice.recordMeets", { met: e[2], meets: e[2] + e[3] })}</span>}
            {/* (the brain's record: throws made and throws called off, never both for one grenade) */}
            {e[4] + e[5] > 0 && <span className={e[5] > e[4] ? "career-warn" : ""}>{t("practice.recordThrows", { good: e[4], thrown: e[4] + e[5] })}</span>}
          </li>
        ))}
      </ul>
    </section>
  );
}
