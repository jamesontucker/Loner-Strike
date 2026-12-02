// The map simulator: pick a map, bots play it on a hidden server for a few minutes, and a
// report says in plain words what went wrong (falls, stuck spots, errors), shows on the map
// where bots went, fought, died and never went, then rounds, sides and the numbers.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useRef, useState } from "react";
import { useNav } from "../../../store";
import { useTools } from "../../../stores/tools";
import type { MapInfo } from "../../../types";
import { BusyButton, Info, LoadError, Segmented, Skeleton, SteamProgress, useToast } from "../../../ui";
import { Empty, Loading, Row, Rows } from "../common";
import { matches, searchWords } from "../common/search";
import type { ToolProps } from "../registry";
import { useReportAddress } from "../common/address";
import { useToolCrumbs } from "../common/shell";
import {
  healthOptions,
  healthProgress,
  healthReport,
  healthReports,
  recordingId,
  startHealth,
  stopHealth,
  type Finding,
  type Progress,
  type Report,
  type ReportSummary,
  type Spot,
} from "./healthApi";
import { SimMap } from "./SimMap";
import "./health.css";
import { tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "health");

const MINUTES = ["2", "5", "10", "15"];
/** the server name a run made from the game's own files has (health.rs Source) */
const FROM_GAME_NAME = "your game";
const BOTS = ["6", "12", "20"];

/** "4 min", "1 min 20 s", "45 s" */
function duration(secs: number) {
  const s = Math.max(0, Math.round(secs));
  if (s < 60) return `${s} s`;
  return s % 60 ? tx("minS", { floor: Math.floor(s / 60), v2: s % 60 }) : tx("min", { v1: s / 60 });
}

const when = (unix: number) => new Date(unix * 1000).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });
const capital = (t: string) => t.charAt(0).toUpperCase() + t.slice(1);
const where = (s: Spot) => s.place || `the spot at ${s.at.map((v) => Math.round(v)).join(" ")}`;

/** Opens the map viewer on the map, looking at a spot. */
function openInViewer(map: string, s: Spot) {
  useNav.getState().go("tools", `map:${map}@${s.at.map((v) => Math.round(v)).join(",")},192`);
}

export default function HealthCheck({ maps }: ToolProps) {
  const qc = useQueryClient();
  const progress = useQuery({
    queryKey: ["tools", "health", "progress"],
    queryFn: healthProgress,
    refetchInterval: (q) => ((q.state.data as Progress | undefined)?.active ? 1000 : false),
  });
  const reports = useQuery({ queryKey: ["tools", "health", "reports"], queryFn: healthReports });
  // a report is its own page: "health:report:<id>" (so Back and the crumbs step out of it)
  const [open, setOpen] = useState<string | null>(() => useTools.getState().arg?.match(/^report:(.+)$/)?.[1] ?? null);
  const run = progress.data?.run ?? null;
  const active = !!progress.data?.active;

  // a run watched here that just finished opens its report
  const watching = useRef<string | null>(null);
  useEffect(() => {
    if (!run) return;
    if (active) {
      watching.current = run.id;
      return;
    }
    if (watching.current !== run.id) return;
    watching.current = null;
    qc.invalidateQueries({ queryKey: ["tools", "health", "reports"] });
    if (run.phase === "done" && run.report) setOpen(run.report);
  }, [run, active, qc]);

  if (open) return <ReportView id={open} onBack={() => setOpen(null)} />;

  return (
    <div className="tl-page health-page">
      {active && run ? <Running p={progress.data!} /> : <Setup maps={maps} onStarted={() => progress.refetch()} />}
      {!active && run && (run.phase === "failed" || run.phase === "stopped") && (
        <div className={`panel health-ended ${run.phase}`} role="status">
          <strong>{run.phase === "failed" ? tx("theSimulationOfDidnT", { map: run.map }) : tx("theSimulationOfWasStopped", { map: run.map })}</strong>
          {run.error && <p>{run.error}</p>}
        </div>
      )}
      <div className="panel">
        <h3>{tx("earlierSimulations")}</h3>
        {reports.isPending ? (
          <Skeleton rows={2} />
        ) : reports.isError || reports.data?.error ? (
          <LoadError text={reports.data?.error ?? tx("couldnTLoadTheEarlier")} onRetry={() => reports.refetch()} />
        ) : (reports.data?.reports ?? []).length === 0 ? (
          <Empty plain text={tx("noneYetRunASimulation")} />
        ) : (
          <ul className="health-list">
            {(reports.data?.reports ?? []).map((r) => (
              <SummaryRow key={r.id} r={r} onOpen={() => setOpen(r.id)} />
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}

function Verdict({ v }: { v: Report["verdict"] }) {
  const text = v === "good" ? tx("looksFine") : v === "warn" ? tx("worthALook") : "Problems";
  return <span className={`health-verdict ${v}`}>{text}</span>;
}

function SummaryRow({ r, onOpen }: { r: ReportSummary; onOpen: () => void }) {
  return (
    <li>
      <button type="button" className="health-row" onClick={onOpen}>
        <span className="health-row-map">
          <strong>{r.map}</strong>
          <span className="muted">
            <Trans t={tx} k="botsMin" vars={{ v1: r.modeName || r.mode, bots: r.bots, minutes: r.minutes, when: when(r.when) }} />
          </span>
        </span>
        <span className="health-row-head">{r.headline}</span>
        <Verdict v={r.verdict} />
      </button>
    </li>
  );
}

/** The last picks, kept while the app is open: the form unmounts during a run, and comes back
 * after Stop or when you leave and return with what you chose (QA4 M5). */
const picks: { map: string; mode: string | null; minutes: string; bots: string; server: string | null } = { map: "", mode: null, minutes: "5", bots: "12", server: null };

function Setup({ maps, onStarted }: { maps: MapInfo[]; onStarted: () => void }) {
  const toast = useToast();
  const [map, setMap] = useState<string>(() => (useTools.getState().arg?.startsWith("report:") ? null : useTools.getState().arg) || picks.map || useTools.getState().map || "");
  useReportAddress("health", map ? `health:${map}` : null);
  const [filter, setFilter] = useState("");
  const [mode, setMode] = useState<string | null>(() => (map === picks.map ? picks.mode : null));
  const [minutes, setMinutes] = useState(picks.minutes);
  const [bots, setBots] = useState(picks.bots);
  const [server, setServer] = useState<string | null>(picks.server);
  const [starting, setStarting] = useState(false);
  useEffect(() => {
    Object.assign(picks, { map, mode, minutes, bots, server });
  }, [map, mode, minutes, bots, server]);

  const list = useMemo(() => {
    const w = searchWords(filter);
    return maps
      .filter((m) => !m.hidden && matches(w, m.name, m.title))
      .sort((a, b) => a.name.localeCompare(b.name));
  }, [maps, filter]);

  const opts = useQuery({ queryKey: ["tools", "health", "options", map], queryFn: () => healthOptions(map), enabled: !!map });
  const o = opts.data && !opts.data.error ? opts.data : null;
  // the map's own mode (map presets) until one is picked
  const shownMap = useRef(map);
  useEffect(() => {
    if (shownMap.current === map) return;
    shownMap.current = map;
    setMode(null);
  }, [map]);
  const pickedMode = (mode && (!o || o.modes.length === 0 || o.modes.some((m) => m.id === mode)) ? mode : null) ?? o?.mode ?? "classic";
  const blocked = o?.why ?? o?.busy ?? null;
  // a remembered server that's gone: the map's default
  const pickedServer = server && o?.servers.some((s) => s.id === server) ? server : (o?.server ?? null);

  const go = async () => {
    if (!o) return;
    setStarting(true);
    const r = await startHealth({ map: o.map, mode: pickedMode, minutes: Number(minutes), bots: Number(bots), server: pickedServer ?? o.server });
    setStarting(false);
    if (r.error || !r.ok) return toast(r.error || tx("couldnTStartTheSimulation"), true);
    onStarted();
  };

  return (
    <div className="panel health-setup">
      <h3>{tx("simulateAMatch")}</h3>
      <p className="muted measure">
        {tx("botsPlayTheMapOn")}
      </p>
      <Rows>
        <Row name={tx("map")} wide>
          <input className="search" type="search" placeholder={tx("findAMap")} value={filter} onChange={(e) => setFilter(e.target.value)} aria-label={tx("findAMap")} />
          <select value={map} onChange={(e) => setMap(e.target.value)} aria-label={tx("map")}>
              <option value="" disabled>
                {tx("chooseAMap")}
              </option>
              {list.map((m) => (
                <option key={m.name} value={m.name}>
                  {m.name}
                  {m.nav ? "" : tx("botsDonTKnowIt")}
                </option>
              ))}
          </select>
        </Row>
        {map && opts.isPending && <Loading className="health-wait" text={tx("readingTheMap")} />}
        {map && (opts.isError || opts.data?.error) && <LoadError text={opts.data?.error ?? tx("couldnTReadThatMap")} onRetry={() => opts.refetch()} />}
        {o && (
          <>
            {o.modes.length > 0 && (
              <Row name={tx("gameMode")} note={tx("theMapSOwnMode")}>
                <select value={pickedMode} onChange={(e) => setMode(e.target.value)} aria-label={tx("gameMode")}>
                  {o.modes.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.name}
                    </option>
                  ))}
                </select>
              </Row>
            )}
            <Row name={tx("howLong")} note={tx("longerRunsFindRarerProblems")}>
              <Segmented label={tx("howLong")} values={MINUTES.join(" ")} labels={MINUTES.map((m) => tx("min2", { m })).join("|")} current={minutes} onPick={setMinutes} />
            </Row>
            <Row name={tx("bots")}>
              <Segmented label={tx("bots")} values={BOTS.join(" ")} labels={BOTS.join("|")} current={bots} onPick={setBots} />
            </Row>
            {o.servers.length > 1 && (
              <Row name={tx("pluginsAndModesFrom")} info={tx("theSimulationRunsOnA")}>
                <select value={pickedServer ?? ""} onChange={(e) => setServer(e.target.value)} aria-label={tx("serverToCopy")}>
                  {o.servers.map((s) => (
                    <option key={s.id} value={s.id}>
                      {s.name}
                    </option>
                  ))}
                </select>
              </Row>
            )}
          </>
        )}
      </Rows>
      {blocked && <p className="health-blocked">{blocked}</p>}
      <div className="row health-actions">
        <BusyButton className="btn primary" busy={starting} disabled={!o || !!blocked} label={tx("runTheSimulation")} busyLabel={tx("starting")} onClick={go} />
        {o && !blocked && (
          <span className="muted">
            <Trans t={tx} k="about" vars={{ duration: duration(Number(minutes) * 60 + 60), v2: o.fromGame ? tx("plusAFewMinutesTo") : "", v3: o.fromGame ?? (o.servers.length === 1 ? tx("usesAHiddenCopyOf", { name: o.servers[0].name }) : "") }} />
          </span>
        )}
        {!map && <span className="muted">{tx("chooseAMapFirst")}</span>}
      </div>
    </div>
  );
}

const PHASE = (): Record<string, string> => ({
  preparing: tx("gettingTheHiddenServerReady"),
  starting: tx("startingTheServer"),
  playing: tx("botsArePlaying"),
  reading: tx("readingTheRecording"),
});

function Running({ p }: { p: Progress }) {
  const toast = useToast();
  const [stopping, setStopping] = useState(false);
  const run = p.run!;
  const stop = async () => {
    setStopping(true);
    const r = await stopHealth();
    if (r.error) {
      setStopping(false);
      toast(r.error, true);
    }
  };
  return (
    <div className="panel health-running" aria-live="polite">
      <SteamProgress
        value={p.fraction ?? 0}
        title={tx("simulating", { map: run.map, v2: run.modeName || run.mode })}
        text={run.detail || PHASE()[run.phase] || tx("working")}
        foot={p.left ? tx("aboutLeft", { duration: duration(p.left) }) : tx("almostDone")}
      />
      <div className="row between health-running-foot">
        <span className="muted">
          <Trans t={tx} k="botsForMinYouCan" vars={{ v1: PHASE()[run.phase] ?? "", bots: run.bots, minutes: run.minutes, v4: run.server === FROM_GAME_NAME ? tx("onAHiddenTemporaryServer") : tx("onAHiddenCopyOf", { server: run.server }) }} />
        </span>
        <BusyButton className="btn" busy={stopping} label={tx("stop")} busyLabel={tx("stopping")} onClick={stop} />
      </div>
    </div>
  );
}

/** "Watch in Replay" at the moment a spot's worst case began (a little before), following that bot. */
function WatchButton({ s, recording }: { s: Spot; recording: string | null }) {
  const toast = useToast();
  const [opening, setOpening] = useState(false);
  if (s.t == null || !recording) return null;
  const watch = async () => {
    setOpening(true);
    const rid = await recordingId(recording);
    setOpening(false);
    if (!rid) return toast(tx("thatRecordingIsnTIn"), true);
    useNav.getState().go("tools", `replay:${rid}@${Math.max(0, s.t! - 3).toFixed(1)}${s.bot ? `,${s.bot}` : ""}`);
  };
  return <BusyButton className="btn small" busy={opening} label={tx("watchInReplay")} busyLabel={tx("opening")} onClick={watch} />;
}

// engine-error notices put away with "It's fine", per report (this computer only)
const DISMISSED = "ls.health.dismissed";
function dismissedIds(): string[] {
  try {
    const v = JSON.parse(localStorage.getItem(DISMISSED) ?? "[]");
    return Array.isArray(v) ? v.filter((x) => typeof x === "string") : [];
  } catch {
    return [];
  }
}

function FindingRow({ f, map, recording, onDismiss }: { f: Finding; map: string; recording: string | null; onDismiss?: () => void }) {
  return (
    <li className={`health-finding ${f.level}`}>
      <span className="health-dot" aria-hidden="true" />
      <span className="health-finding-text">{f.text}</span>
      {f.kind === "engine" && onDismiss && (
        <span className="row health-finding-actions">
          <button type="button" className="btn small" onClick={onDismiss} title={tx("hideThisNoticeForThis")}>
            {tx("itSFine")}
          </button>
        </span>
      )}
      {f.spot && (
        <span className="row health-finding-actions">
          <WatchButton s={f.spot} recording={recording} />
          <button type="button" className="btn small" onClick={() => openInViewer(map, f.spot!)}>
            {tx("openInMapViewer")}
          </button>
        </span>
      )}
    </li>
  );
}

function Stat({ label, value, note, help }: { label: string; value: string; note?: string; help?: string }) {
  return (
    <div className="health-stat">
      <span className="health-stat-label">
        {label}
        {help && <Info text={help} />}
      </span>
      <span className="health-stat-value">{value}</span>
      {note && <span className="health-stat-note">{note}</span>}
    </div>
  );
}

function SpotList({ title, spots, map, what, recording }: { title: string; spots: Spot[]; map: string; what: (s: Spot) => string; recording: string | null }) {
  if (spots.length === 0) return null;
  return (
    <div className="panel">
      <h3>{title}</h3>
      <ul className="health-spots">
        {spots.map((s, i) => (
          <li key={i}>
            <span className="health-spot-place">{capital(where(s))}</span>
            <span className="muted">{what(s)}</span>
            <WatchButton s={s} recording={recording} />
            <button type="button" className="btn small" onClick={() => openInViewer(map, s)}>
              {tx("openInMapViewer")}
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}

const KNOWLEDGE = (): Record<string, string> => ({ loaded: "Loaded", rebuilt: tx("didnTFit"), none: tx("notLoaded") });
const pct = (v: number | null | undefined) => (v == null ? "—" : `${v.toFixed(v < 10 ? 1 : 0)}%`);

function ReportView({ id, onBack }: { id: string; onBack: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "health", "report", id], queryFn: () => healthReport(id) });
  const [replaying, setReplaying] = useState(false);
  const [dismissed, setDismissed] = useState<string[]>(dismissedIds);
  const dismiss = (rid: string) => {
    const next = [...dismissed.filter((x) => x !== rid), rid].slice(-200);
    setDismissed(next);
    try {
      localStorage.setItem(DISMISSED, JSON.stringify(next));
    } catch {
      /* (private window: hidden for now only) */
    }
  };
  useReportAddress("health", `health:report:${id}`);
  const reportMap = q.data?.report?.map;
  useToolCrumbs("health", reportMap ? [{ label: reportMap, address: `health:${reportMap}`, title: tx("simulateAgain", { reportMap }) }, { label: tx("report") }] : [{ label: tx("report") }]);
  if (q.isPending) return <Skeleton rows={6} />;
  const r = q.data?.report;
  if (q.isError || !r)
    return (
      <div className="tl-page health-page">
        <button type="button" className="btn" onClick={onBack}>
          {tx("back")}
        </button>
        <LoadError text={q.data?.error ?? tx("couldnTLoadThatReport")} onRetry={() => q.refetch()} />
      </div>
    );

  const replay = async () => {
    if (!r.recording) return;
    setReplaying(true);
    const rid = await recordingId(r.recording);
    setReplaying(false);
    if (!rid) return toast(tx("thatRecordingIsnTIn"), true);
    useNav.getState().go("tools", `replay:${rid}`);
  };

  return (
    <div className="tl-page health-page">
      <div className="panel health-report-head">
        <div className="row between">
          <div>
            <h3>
              {r.map} <Verdict v={r.verdict} />
            </h3>
            <p className="muted">
              <Trans t={tx} k="botsRecorded" vars={{ v1: r.modeName || r.mode, botsWanted: r.botsWanted, duration: duration(r.seconds), when: when(r.when), v5: r.server ? (r.server === FROM_GAME_NAME ? tx("pluginsAndModesFromYour") : tx("pluginsAndModesFrom2", { server: r.server })) : "" }} />
            </p>
          </div>
          <div className="row">
            {r.recording && <BusyButton className="btn" busy={replaying} label={tx("watchInReplay")} busyLabel={tx("opening")} onClick={replay} />}
            <button type="button" className="btn" onClick={onBack}>
              {tx("back")}
            </button>
          </div>
        </div>
        <ul className="health-findings">
          {r.findings.map((f, i) =>
            f.kind === "engine" && dismissed.includes(r.id) ? null : (
              <FindingRow key={i} f={f} map={r.map} recording={r.recording} onDismiss={() => dismiss(r.id)} />
            ),
          )}
        </ul>
      </div>

      <div className="panel">
        <h3>{tx("theMap")}</h3>
        <SimMap r={r} />
      </div>

      <RoundsPanel r={r} />
      <FightList r={r} />

      <div className="panel">
        <h3>{tx("theNumbers")}</h3>
        <div className="health-stats">
          <Stat label={tx("botsThatPlayed")} value={tx("of", { botsSeen: r.botsSeen, botsWanted: r.botsWanted })} />
          <Stat label={tx("killsABotMinute")} value={r.killsPerBotMin.toFixed(2)} note={tx("killsBotMinutes", { kills: r.kills, round: Math.round(r.botMinutes) })} help={tx("killsForEveryMinuteA")} />
          <Stat label={tx("stuck")} value={pct(r.stuckPct)} note={tx("ofBotTime")} help={tx("tryingToMoveWalkingKeys")} />
          <Stat label={tx("standingStill")} value={pct(r.stillPct)} note={tx("withNoEnemyInSight")} help={tx("someIsNormalHoldingAn")} />
          <Stat label={tx("mapUsed")} value={pct(r.coveragePct)} note={r.navAreas ? tx("navAreas", { navAreas: r.navAreas }) : tx("noNav")} help={tx("howMuchOfTheBots")} />
          <Stat label={tx("neverLeftSpawn")} value={tx("of2", { spawnSitters: r.spawnSitters, botRounds: r.botRounds })} note={tx("timesInARound")} />
          <Stat label={tx("deathsToTheMap")} value={tx("of3", { worldDeaths: r.worldDeaths, deaths: r.deaths })} note={`${r.falls} ${r.falls === 1 ? "fall" : "falls"}`} />
          <Stat label={tx("mapKnowledge")} value={KNOWLEDGE()[r.knowledge] ?? r.knowledge} help={tx("whatTheBotsLearnedAbout")} />
          <Stat label={tx("pluginErrors")} value={String(r.pluginErrors)} />
        </div>
        {r.compared.length > 0 && <p className="muted health-compared"><Trans t={tx} k="comparedWithOtherMapsSimulated" vars={{ v1: r.modeName || r.mode }} /></p>}
      </div>

      <SpotList title={tx("whereBotsFell")} recording={r.recording} spots={r.fallSpots} map={r.map} what={(s) => `${s.count} ${s.count === 1 ? "time" : "times"}${s.drop > 0 ? ` · drops of up to ${Math.round(s.drop)} units` : ""}`} />
      <SpotList title={tx("whereBotsGotStuck")} recording={r.recording} spots={r.stuckSpots} map={r.map} what={(s) => tx("inAll", { duration: duration(s.seconds), count: s.count, v3: s.count === 1 ? "time" : "times" })} />
      <SpotList title={tx("whereTheMapKilledBots")} recording={r.recording} spots={r.hurtSpots} map={r.map} what={(s) => tx("hurtAreasCrushersExplosions", { count: s.count, v2: s.count === 1 ? "time" : "times" })} />

      {(r.pluginErrorList.length > 0 || r.fatal.length > 0) && (
        <div className="panel">
          <h3>{tx("fromTheServerSConsole")}</h3>
          <ul className="health-console">
            {r.fatal.map((l, i) => (
              <li key={`f${i}`}>
                <strong>{tx("engine")}</strong> <code>{l}</code>
              </li>
            ))}
            {r.pluginErrorList.map((p) => (
              <li key={p.plugin}>
                <strong>{p.plugin}</strong> ({p.count} {p.count === 1 ? "error" : "errors"}): <code>{p.first}</code>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

/** Rounds and sides: who won how often, kills by side, how long rounds last. */
function RoundsPanel({ r }: { r: Report }) {
  const rounds = r.rounds ?? [];
  const t = rounds.filter((x) => x.winner === 1).length;
  const ct = rounds.filter((x) => x.winner === 2).length;
  const decided = t + ct;
  const tk = r.tKills ?? 0, ctk = r.ctKills ?? 0;
  if (rounds.length === 0 && tk + ctk === 0) return null;
  const secs = rounds.map((x) => x.seconds).sort((a, b) => a - b);
  const mid = secs.length ? secs[Math.floor(secs.length / 2)] : 0;
  const max = secs.length ? secs[secs.length - 1] : 0;
  return (
    <div className="panel">
      <h3>{tx("roundsAndSides")}</h3>
      {decided > 0 ? (
        <div className="sim-sides" role="img" aria-label={tx("terroristsWonRoundsCtsWon", { t, ct })}>
          <span className="sim-side t" style={{ flexGrow: Math.max(t, 0.001) }}>
            {t > 0 && `T ${t}`}
          </span>
          <span className="sim-side ct" style={{ flexGrow: Math.max(ct, 0.001) }}>
            {ct > 0 && tx("ct", { ct })}
          </span>
        </div>
      ) : (
        <p className="muted"><Trans t={tx} k="whoWonEachRoundWasn" vars={{ v1: rounds.length ? "" : tx("noRoundFinished"), v2: rounds.length ? tx("reportsFromBeforeThisVersion") : "" }} /></p>
      )}
      <div className="health-stats sim-round-stats">
        {decided > 0 && <Stat label={tx("roundsWon")} value={tx("tCt", { t, ct })} note={tx("toTheTerrorists", { round: Math.round((100 * t) / decided) })} help={tx("withBotsOnBothSides")} />}
        <Stat label={tx("killsBySide")} value={tx("tCt2", { tk, ctk })} note={tx("enemiesKilled")} />
        {secs.length > 0 && <Stat label={tx("roundLength")} value={duration(mid)} note={tx("middle", { secsCount: secs.length, duration: duration(secs[0]), duration2: duration(max) })} help={tx("fromTheEndOfThe")} />}
      </div>
      {secs.length > 1 && (
        <div className="sim-round-strip" aria-label={tx("eachRoundSLengthIn")}>
          {rounds.map((x, i) => (
            <span key={i} className={`sim-round w${x.winner}`} style={{ height: `${Math.max(6, (100 * x.seconds) / Math.max(1, max))}%` }} title={tx("round", { value: i + 1, duration: duration(x.seconds), part: x.winner ? tx("tWin", { count: x.winner }) : "" })} />
          ))}
        </div>
      )}
    </div>
  );
}

/** Where fights end most: the map's choke points, as the bots play it. */
function FightList({ r }: { r: Report }) {
  const spots = r.fightSpots ?? [];
  if (spots.length === 0) return null;
  return (
    <div className="panel">
      <h3>
        {tx("whereFightsHappen")} <Info text={tx("whereBotsWereKilledBy")} />
      </h3>
      <ul className="health-spots">
        {spots.map((s, i) => (
          <li key={i}>
            <span className="health-spot-place">{capital(s.place || `the spot at ${s.at.map((v) => Math.round(v)).join(" ")}`)}</span>
            <span className="muted">
              {s.deaths} {s.deaths === 1 ? "death" : "deaths"} · {s.tDeaths} T, {s.ctDeaths} CT
            </span>
            <button type="button" className="btn small" onClick={() => openInViewer(r.map, { at: s.at, place: s.place, count: s.deaths, seconds: 0, drop: 0 })}>
              {tx("openInMapViewer")}
            </button>
          </li>
        ))}
      </ul>
      {(r.unvisitedPlaces ?? []).length > 0 && r.seconds >= 240 && (
        <p className="muted sim-never">
          <Trans t={tx} k="nobodyWentTo" vars={{ join: r.unvisitedPlaces!.join(", ") }} />
        </p>
      )}
    </div>
  );
}
