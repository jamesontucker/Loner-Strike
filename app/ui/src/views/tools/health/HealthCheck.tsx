// The map simulator: pick a map, bots play it on a hidden server for a few minutes, and a
// report says in plain words what went wrong (falls, stuck spots, errors), shows on the map
// where bots went, fought, died and never went, then rounds, sides and the numbers.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { useNav } from "../../../store";
import { useTools } from "../../../stores/tools";
import type { MapInfo } from "../../../types";
import { BusyButton, Info, LoadError, Segmented, Skeleton, SteamProgress, useToast } from "../../../ui";
import { Empty, Loading, Row, Rows } from "../common";
import { MapCombo } from "../common/MapCombo";
import { navBadges } from "./mapBadges";
import type { ToolProps } from "../registry";
import { useReportAddress } from "../common/address";
import { openAddress, useToolCrumbs } from "../common/shell";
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
import { PlanResult } from "./PlanResult";
import { planTest } from "./planTest";
import { loadTactics } from "../tactics/tacticsApi";
import { PerfPanel } from "./PerfPanel";
import "./health.css";
import { fmtDate, fmtNumber, serverText, tr, Trans, type Vars } from "../../../i18n";
import { modeName } from "../../../gameText";
const tx = (k: string, v?: Vars) => tr(k, v, "health");

const MINUTES = ["2", "5", "10", "15"];
/** the server name a run made from the game's own files has (health.rs Source) */
const FROM_GAME_NAME = "your game";
const BOTS = ["6", "12", "20"];
const ROUNDS = ["10", "20", "40"];

/** "4 min", "1 min 20 s", "45 s" */
function duration(secs: number) {
  const s = Math.max(0, Math.round(secs));
  if (s < 60) return tx("secs", { sec: s });
  return s % 60 ? tx("minS", { floor: Math.floor(s / 60), sec: s % 60 }) : tx("min", { min: s / 60 });
}

const when = (unix: number) => fmtDate(unix * 1000, { dateStyle: "medium", timeStyle: "short" });
// a nav place name (map data, not translated) starts with a capital in a list
const capital = (t: string) => t.charAt(0).toUpperCase() + t.slice(1);
const where = (s: { place?: string; at: number[] }) => (s.place ? capital(s.place) : tx("spotAt", { at: s.at.map((v) => Math.round(v)).join(" ") }));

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
  const any = progress.data?.run ?? null;
  // (a balance test uses the same hidden server: shown on its own page, and it keeps this one waiting)
  const run = any && any.kind !== "balance" ? any : null;
  const active = !!progress.data?.active && !!run;
  const otherBusy = !!progress.data?.active && !run;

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

  if (open)
    return (
      <ReportView
        id={open}
        onBack={() => setOpen(null)}
        onStarted={() => {
          void progress.refetch();
          setOpen(null);
        }}
      />
    );

  return (
    <div className="tl-page health-page">
      {active && run ? <Running p={progress.data!} /> : <Setup maps={maps} onStarted={() => progress.refetch()} />}
      {otherBusy && <p className="health-blocked">{tx("balanceRunning")}</p>}
      {!active && run && (run.phase === "failed" || run.phase === "stopped") && (
        <div className={`panel health-ended ${run.phase}`} role="status">
          <strong>{run.phase === "failed" ? tx("simulationDidntFinish", { map: run.map }) : tx("simulationStopped", { map: run.map })}</strong>
          {run.error && <p>{serverText(run)}</p>}
        </div>
      )}
      <div className="panel">
        <h3>{tx("earlierSimulations")}</h3>
        {reports.isPending ? (
          <Skeleton rows={2} />
        ) : reports.isError || reports.data?.error ? (
          <LoadError text={reports.data?.error ?? tx("couldntLoadEarlierSimulations")} onRetry={() => reports.refetch()} />
        ) : (reports.data?.reports ?? []).length === 0 ? (
          <Empty plain text={tx("noneYetRunSimulation")} />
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

function Verdict({ v, failed }: { v: Report["verdict"]; failed?: boolean }) {
  if (failed) return <span className="health-verdict bad">{tx("didntFinish")}</span>;
  const text = v === "good" ? tx("looksFine") : v === "warn" ? tx("worthLook") : tx("problems");
  return <span className={`health-verdict ${v}`}>{text}</span>;
}

/** On each part of a report from a run that didn't finish: what's there is only what was recorded. */
function Partial() {
  return (
    <span className="health-partial" title={tx("partialTitle")}>
      {tx("partial")}
    </span>
  );
}

function SummaryRow({ r, onOpen }: { r: ReportSummary; onOpen: () => void }) {
  return (
    <li>
      <button type="button" className="health-row" onClick={onOpen}>
        <span className="health-row-map">
          <strong>{r.map}</strong>
          <span className="muted">
            <Trans t={tx} k="botsMin" vars={{ mode: modeName({ id: r.mode, name: r.modeName }), count: r.bots, minutes: r.minutes, when: when(r.when) }} />
          </span>
        </span>
        <span className="health-row-head">{r.failed ? serverText(r, "failed") : serverText(r, "headline")}</span>
        <Verdict v={r.verdict} failed={!!r.failed} />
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
  const [mode, setMode] = useState<string | null>(() => (map === picks.map ? picks.mode : null));
  const [minutes, setMinutes] = useState(picks.minutes);
  const [bots, setBots] = useState(picks.bots);
  const [server, setServer] = useState<string | null>(picks.server);
  const [starting, setStarting] = useState(false);
  // the map's plans to test (Tactics): off, or one for each side
  const [test, setTest] = useState<{ map: string; t: string; ct: string } | null>(() => (planTest.ask?.map === map ? planTest.ask : null));
  useEffect(() => void (planTest.ask = null), []);
  const [rounds, setRounds] = useState(ROUNDS[0]);
  const tactics = useQuery({ queryKey: ["tools", "tactics", map], queryFn: () => loadTactics(map), enabled: !!map, retry: false });
  const plansOf = (side: string) => (tactics.data?.plans ?? []).filter((p) => p.side === side).map((p) => p.name);
  const hasPlans = plansOf("t").length + plansOf("ct").length > 0;
  const testing = hasPlans && test?.map === map ? test : null;
  useEffect(() => {
    Object.assign(picks, { map, mode, minutes, bots, server });
  }, [map, mode, minutes, bots, server]);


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
  const blocked = o?.why ? serverText(o, "why") : o?.busy ? serverText(o, "busy") : null;
  // a remembered server that's gone: the map's default
  const pickedServer = server && o?.servers.some((s) => s.id === server) ? server : (o?.server ?? null);

  const go = async () => {
    if (!o) return;
    setStarting(true);
    const r = await startHealth({ map: o.map, mode: pickedMode, minutes: Number(minutes), bots: Number(bots), server: pickedServer ?? o.server, ...(testing ? { plan_t: testing.t, plan_ct: testing.ct, rounds: Number(rounds) } : {}) });
    setStarting(false);
    if (r.error || !r.ok) return toast(serverText(r) || tx("couldntStartSimulation"), true);
    onStarted();
  };

  return (
    <div className="panel health-setup">
      <h3>{tx("simulateMatch")}</h3>
      <p className="muted measure">
        {tx("botsPlayMapHidden")}
      </p>
      <Rows>
        <Row name={tx("map")} wide>
          <MapCombo tool="health" maps={maps} value={map} onPick={setMap} label={tx("map")} placeholder={tx("chooseMap")} badges={navBadges} />
        </Row>
        {map && opts.isPending && <Loading className="health-wait" text={tx("readingMap")} />}
        {map && (opts.isError || opts.data?.error) && <LoadError text={opts.data?.error ?? tx("couldntReadMapsDetails")} onRetry={() => opts.refetch()} />}
        {o && (
          <>
            {o.modes.length > 0 && (
              <Row name={tx("gameMode")} note={tx("mapsOwnModePicked")}>
                <select value={pickedMode} onChange={(e) => setMode(e.target.value)} aria-label={tx("gameMode")}>
                  {o.modes.map((m) => (
                    <option key={m.id} value={m.id}>
                      {modeName(m)}
                    </option>
                  ))}
                </select>
              </Row>
            )}
            {hasPlans && (
              <Row name={tx("plans.test")} note={tx("plans.testNote")}>
                <Segmented label={tx("plans.test")} values="off on" labels={[tx("plans.off"), tx("plans.on")].join("|")} current={testing ? "on" : "off"} onPick={(v) => setTest(v === "on" ? { map, t: plansOf("t")[0] ?? "none", ct: plansOf("t").length ? "none" : plansOf("ct")[0] } : null)} />
              </Row>
            )}
            {testing && (["t", "ct"] as const).map((side) => (
              <Row key={side} name={tx(`plans.side.${side}`)}>
                <select value={testing[side]} aria-label={tx(`plans.side.${side}`)} onChange={(e) => setTest({ ...testing, [side]: e.target.value })}>
                  <option value="none">{tx("plans.none")}</option>
                  <option value="book">{tx("plans.book")}</option>
                  {plansOf(side).map((p) => <option key={p} value={p}>{p}</option>)}
                </select>
              </Row>
            ))}
            {testing ? (
            <Row name={tx("plans.rounds")} note={tx("plans.roundsNote")}>
              <Segmented label={tx("plans.rounds")} values={ROUNDS.join(" ")} labels={ROUNDS.join("|")} current={rounds} onPick={setRounds} />
            </Row>
            ) : (
            <Row name={tx("long")} note={tx("longerRunsFindRarer")}>
              <Segmented label={tx("long")} values={MINUTES.join(" ")} labels={MINUTES.map((m) => tx("minAlt", { m })).join("|")} current={minutes} onPick={setMinutes} />
            </Row>
            )}
            <Row name={tx("bots")}>
              <Segmented label={tx("bots")} values={BOTS.join(" ")} labels={BOTS.join("|")} current={bots} onPick={setBots} />
            </Row>
            {o.servers.length > 1 && (
              <Row name={tx("pluginsModes")} info={tx("simulationRunsHiddenCopy")}>
                <select value={pickedServer ?? ""} onChange={(e) => setServer(e.target.value)} aria-label={tx("serverCopy")}>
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
        <BusyButton className="btn primary" busy={starting} disabled={!o || !!blocked} label={tx("runSimulation")} busyLabel={tx("starting")} onClick={go} />
        {o && !blocked && (
          <span className="muted">
            <Trans t={tx} k="about" vars={{ duration: duration(testing ? Number(rounds) * 90 + 120 : Number(minutes) * 60 + 60), plusSetup: o.fromGame ? tx("plusFewMinutesSet") : "", server: o.fromGame ? serverText(o, "fromGame") : (o.servers.length === 1 ? tx("usesHiddenCopyServer", { name: o.servers[0].name }) : "") }} />
          </span>
        )}
        {!map && <span className="muted">{tx("chooseMapFirst")}</span>}
      </div>
    </div>
  );
}

const PHASE = (): Record<string, string> => ({
  preparing: tx("gettingHiddenServerReady"),
  starting: tx("startingServer"),
  playing: tx("botsPlaying"),
  reading: tx("readingRecording"),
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
      toast(serverText(r), true);
    }
  };
  return (
    <div className="panel health-running" aria-live="polite">
      <SteamProgress
        value={p.fraction ?? 0}
        title={tx("simulating", { map: run.map, modeName: modeName({ id: run.mode, name: run.modeName }) })}
        text={serverText(run, "detail") || PHASE()[run.phase] || tx("working")}
        foot={p.left ? tx("aboutLeft", { duration: duration(p.left) }) : tx("almostDone")}
      />
      <div className="row between health-running-foot">
        <span className="muted">
          <Trans t={tx} k="botsForMinYouCan" vars={{ phase: PHASE()[run.phase] ?? "", count: run.bots, minutes: run.minutes, server: run.server === FROM_GAME_NAME ? tx("hiddenTemporaryServerMade") : tx("hiddenCopy", { server: run.server }) }} />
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
    if (!rid) return toast(tx("recordingIsntRecordingsFolder"), true);
    useNav.getState().go("tools", `replay:${rid}@${Math.max(0, s.t! - 3).toFixed(1)}${s.bot ? `,${s.bot}` : ""}`);
  };
  return <BusyButton className="btn small" busy={opening} label={tx("watchReplay")} busyLabel={tx("opening")} onClick={watch} />;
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
      <span className="health-finding-text">{serverText(f, "text")}</span>
      {f.kind === "engine" && onDismiss && (
        <span className="row health-finding-actions">
          <button type="button" className="btn small" onClick={onDismiss} title={tx("hideNoticeReport")}>
            {tx("fine")}
          </button>
        </span>
      )}
      {f.spot && (
        <span className="row health-finding-actions">
          <WatchButton s={f.spot} recording={recording} />
          <button type="button" className="btn small" onClick={() => openInViewer(map, f.spot!)}>
            {tx("openMapViewer")}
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
            <span className="health-spot-place">{where(s)}</span>
            <span className="muted">{what(s)}</span>
            <WatchButton s={s} recording={recording} />
            <button type="button" className="btn small" onClick={() => openInViewer(map, s)}>
              {tx("openMapViewer")}
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}

const KNOWLEDGE = (): Record<string, string> => ({ loaded: tx("loaded"), rebuilt: tx("didntFit"), none: tx("notLoaded") });
const pct = (v: number | null | undefined) => (v == null ? "—" : fmtNumber(v / 100, { style: "percent", minimumFractionDigits: v < 10 ? 1 : 0, maximumFractionDigits: v < 10 ? 1 : 0 }));

function ReportView({ id, onBack, onStarted }: { id: string; onBack: () => void; onStarted: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "health", "report", id], queryFn: () => healthReport(id) });
  const [replaying, setReplaying] = useState(false);
  const [again, setAgain] = useState(false);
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
  const reportMap = q.data?.report?.map;
  // (coming back to the Map simulator later opens it on this map, not on this old report)
  useReportAddress("health", `health:report:${id}`, reportMap ? `health:${reportMap}` : "health");
  useToolCrumbs("health", reportMap ? [{ label: reportMap, address: `health:${reportMap}`, title: tx("simulateAgain", { reportMap }) }, { label: tx("report") }] : [{ label: tx("report") }]);
  if (q.isPending) return <Skeleton rows={6} />;
  const r = q.data?.report;
  if (q.isError || !r)
    return (
      <div className="tl-page health-page">
        <button type="button" className="btn" onClick={onBack}>
          {tx("back")}
        </button>
        <LoadError text={q.data?.error ?? tx("couldntLoadReport")} onRetry={() => q.refetch()} />
      </div>
    );

  const replay = async () => {
    if (!r.recording) return;
    setReplaying(true);
    const rid = await recordingId(r.recording);
    setReplaying(false);
    if (!rid) return toast(tx("recordingIsntRecordingsFolder"), true);
    useNav.getState().go("tools", `replay:${rid}`);
  };

  const failed = r.failed ? serverText(r, "failed") : null;
  // Run again: the same map, mode, bots and length on the same server (a plans test: its form,
  // with the same plans picked)
  const runAgain = async () => {
    if (r.plans) {
      planTest.ask = { map: r.map, t: r.plans.t, ct: r.plans.ct };
      openAddress(`health:${r.map}`, true);
      return;
    }
    setAgain(true);
    const o = await healthOptions(r.map).catch(() => null);
    const blocked = !o || o.error ? serverText(o) || tx("couldntStartSimulation") : o.why ? serverText(o, "why") : o.busy ? serverText(o, "busy") : null;
    if (!o || blocked) {
      setAgain(false);
      return toast(blocked || tx("couldntStartSimulation"), true);
    }
    const server = r.server === FROM_GAME_NAME ? o.server : (o.servers.find((s) => s.name === r.server)?.id ?? o.server);
    const mode = o.modes.length === 0 || o.modes.some((m) => m.id === r.mode) ? r.mode : o.mode;
    const res = await startHealth({ map: o.map, mode, minutes: r.minutes, bots: r.botsWanted, server });
    setAgain(false);
    if (res.error || !res.ok) return toast(serverText(res) || tx("couldntStartSimulation"), true);
    onStarted();
  };
  // (with a banner saying the run failed, its ended-early and engine lines aren't said twice)
  const findings = failed ? r.findings.filter((f) => f.kind !== "ended" && f.kind !== "engine") : r.findings;

  return (
    <div className="tl-page health-page">
      <div className="panel health-report-head">
        <div className="row between">
          <div>
            <h3>
              {r.map} <Verdict v={r.verdict} failed={!!failed} />
            </h3>
            <p className="muted">
              <Trans t={tx} k="botsRecorded" vars={{ mode: modeName({ id: r.mode, name: r.modeName }), count: r.botsWanted, duration: duration(r.seconds), when: when(r.when), plugins: r.server ? (r.server === FROM_GAME_NAME ? tx("pluginsModesGame") : tx("pluginsModesAlt", { server: r.server })) : "" }} />
            </p>
          </div>
          <div className="row">
            {r.recording && <BusyButton className="btn" busy={replaying} label={tx("watchReplay")} busyLabel={tx("opening")} onClick={replay} />}
            <button type="button" className="btn" onClick={onBack}>
              {tx("back")}
            </button>
          </div>
        </div>
        {failed && (
          <div className="health-failed" role="alert">
            <strong className="health-failed-title">{tx("runDidntFinish")}</strong>
            <p>{failed}</p>
            <p className="muted">{tx("partialNote", { recorded: duration(r.seconds), asked: duration(r.minutes * 60) })}</p>
            <div className="row health-failed-actions">
              <BusyButton className="btn primary" busy={again} label={tx("runAgain")} busyLabel={tx("starting")} onClick={runAgain} />
            </div>
          </div>
        )}
        {failed && findings.length > 0 && <p className="muted health-partial-lead">{tx("fromPartRecorded")}</p>}
        {findings.length > 0 && (
        <ul className="health-findings">
          {findings.map((f, i) =>
            f.kind === "engine" && dismissed.includes(r.id) ? null : (
              <FindingRow key={i} f={f} map={r.map} recording={r.recording} onDismiss={() => dismiss(r.id)} />
            ),
          )}
        </ul>
        )}
      </div>

      {r.plans && <PlanResult map={r.map} r={r.plans} />}

      <div className="panel">
        <h3>
          {tx("mapAlt")} {failed && <Partial />}
        </h3>
        <SimMap r={r} />
      </div>

      <RoundsPanel r={r} partial={!!failed} />
      <FightList r={r} partial={!!failed} />
      {r.perf && <PerfPanel p={r.perf} />}

      <div className="panel">
        <h3>
          {tx("numbers")} {failed && <Partial />}
        </h3>
        <div className="health-stats">
          <Stat label={tx("botsPlayed")} value={tx("of", { botsSeen: r.botsSeen, botsWanted: r.botsWanted })} />
          <Stat label={tx("killsBotMinute")} value={fmtNumber(r.killsPerBotMin, { minimumFractionDigits: 2, maximumFractionDigits: 2 })} note={tx("killsBotMinutes", { kills: r.kills, botMinutes: Math.round(r.botMinutes) })} help={tx("killsMinuteBotAlive")} />
          <Stat label={tx("stuck")} value={pct(r.stuckPct)} note={tx("botTime")} help={tx("tryingMoveWalkingKeys")} />
          <Stat label={tx("standingStill")} value={pct(r.stillPct)} note={tx("noEnemySight")} help={tx("normalHoldingAngleWaiting")} />
          <Stat label={tx("mapUsed")} value={pct(r.coveragePct)} note={r.navAreas ? tx("navAreas", { navAreas: r.navAreas }) : tx("noNav")} help={tx("muchBotsNavWalked")} />
          <Stat label={tx("neverLeftSpawn")} value={tx("ofAlt", { spawnSitters: r.spawnSitters, botRounds: r.botRounds })} note={tx("timesRound")} />
          <Stat label={tx("deathsMap")} value={tx("ofNote", { worldDeaths: r.worldDeaths, deaths: r.deaths })} note={tx("fallsCount", { count: r.falls })} />
          <Stat label={tx("mapKnowledge")} value={KNOWLEDGE()[r.knowledge] ?? r.knowledge} help={tx("botsLearnedAboutMaps")} />
          <Stat label={tx("pluginErrors")} value={String(r.pluginErrors)} />
        </div>
        {r.compared.length > 0 && <p className="muted health-compared"><Trans t={tx} k="comparedWithOtherMapsSimulated" vars={{ mode: modeName({ id: r.mode, name: r.modeName }) }} /></p>}
      </div>

      <SpotList title={tx("botsFell")} recording={r.recording} spots={r.fallSpots} map={r.map} what={(s) => (s.drop > 0 ? tx("fellTimesDrop", { count: s.count, drop: Math.round(s.drop) }) : tx("fellTimes", { count: s.count }))} />
      <SpotList title={tx("botsGotStuck")} recording={r.recording} spots={r.stuckSpots} map={r.map} what={(s) => tx("stuckAll", { duration: duration(s.seconds), count: s.count })} />
      <SpotList title={tx("mapKilledBots")} recording={r.recording} spots={r.hurtSpots} map={r.map} what={(s) => tx("hurtAreasCrushersExplosions", { count: s.count })} />

      {(r.pluginErrorList.length > 0 || r.fatal.length > 0) && (
        <div className="panel">
          <h3>{tx("serversConsole")}</h3>
          <ul className="health-console">
            {r.fatal.map((l, i) => (
              <li key={`f${i}`}>
                <strong>{tx("engine")}</strong> <code>{l}</code>
              </li>
            ))}
            {r.pluginErrorList.map((p) => (
              <li key={p.plugin}>
                <strong>{p.plugin}</strong> {tx("pluginErrorCount", { count: p.count })} <code>{p.first}</code>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

/** Rounds and sides: who won how often, kills by side, how long rounds last. */
function RoundsPanel({ r, partial }: { r: Report; partial?: boolean }) {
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
      <h3>
        {tx("roundsSides")} {partial && <Partial />}
      </h3>
      {decided > 0 ? (
        <div className="sim-sides" role="img" aria-label={tx("terroristsWonRoundsCts", { count: t, ct })}>
          <span className="sim-side t" style={{ flexGrow: Math.max(t, 0.001) }}>
            {t > 0 && `T ${t}`}
          </span>
          <span className="sim-side ct" style={{ flexGrow: Math.max(ct, 0.001) }}>
            {ct > 0 && tx("ct", { ct })}
          </span>
        </div>
      ) : (
        <p className="muted">{rounds.length ? tx("winsNotRecordedOlder") : tx("winsNotRecordedNoRounds")}</p>
      )}
      <div className="health-stats sim-round-stats">
        {decided > 0 && <Stat label={tx("roundsWon")} value={tx("tCt", { t, ct })} note={tx("terrorists", { round: Math.round((100 * t) / decided) })} help={tx("botsBothSidesBig")} />}
        <Stat label={tx("killsSide")} value={tx("tCtAlt", { tk, ctk })} note={tx("enemiesKilled")} />
        {secs.length > 0 && <Stat label={tx("roundLength")} value={duration(mid)} note={tx("middle", { secsCount: secs.length, duration: duration(secs[0]), duration2: duration(max) })} help={tx("endFreezeTimeRounds")} />}
      </div>
      {secs.length > 1 && (
        <div className="sim-round-strip" aria-label={tx("roundsLengthOrder")}>
          {rounds.map((x, i) => (
            <span key={i} className={`sim-round w${x.winner}`} style={{ height: `${Math.max(6, (100 * x.seconds) / Math.max(1, max))}%` }} title={tx(x.winner === 1 ? "roundTWin" : x.winner ? "roundCtWin" : "roundTime", { round: i + 1, duration: duration(x.seconds) })} />
          ))}
        </div>
      )}
    </div>
  );
}

/** Where fights end most: the map's choke points, as the bots play it. */
function FightList({ r, partial }: { r: Report; partial?: boolean }) {
  const spots = r.fightSpots ?? [];
  if (spots.length === 0) return null;
  return (
    <div className="panel">
      <h3>
        {tx("fightsHappen")} <Info text={tx("botsKilledEnemiesPlace")} /> {partial && <Partial />}
      </h3>
      <ul className="health-spots">
        {spots.map((s, i) => (
          <li key={i}>
            <span className="health-spot-place">{where(s)}</span>
            <span className="muted">
              {tx("deathsBySide", { count: s.deaths, t: s.tDeaths, ct: s.ctDeaths })}
            </span>
            <button type="button" className="btn small" onClick={() => openInViewer(r.map, { at: s.at, place: s.place, count: s.deaths, seconds: 0, drop: 0 })}>
              {tx("openMapViewer")}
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
