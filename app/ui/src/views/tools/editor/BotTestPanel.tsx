// The map editor's "Quick bot test" panel (tools/editor/bottest.rs; "Try it with bots" before 2.0's
// UX pass, P8): one button compiles the map,
// teaches bots its layout when it changed and lets them play a few quick rounds on a hidden
// server; the views then show where they went (by team), died, fought and got stuck
// (InsightsOverlay.tsx). Layers switch on and off here, the rounds and each side's wins are
// counted, and a hot spot flies the 3D view there. The last result stays with the map; once the
// map is edited it's marked out of date until the next run.

import { useEffect, useRef, useState } from "react";
import { BusyButton, Info, Switch } from "../../../ui";
import { useTools } from "../../../stores/tools";
import { fmtNumber, serverText, tr } from "../../../i18n";
import { useEditor } from "./store";
import { showPanel } from "./dockState";
import { openDocId } from "./anotherMap";
import { getModes, type Mode } from "./compileApi";
import { madeForOf } from "./kits";
import { modeName } from "../../../gameText";
import { useNav } from "../../../store";
import { cancelBots, CT_COLOR, getBots, startBots, T_COLOR, useInsights, type BotStep, type HeatLayer, type Hotspot } from "./insightsApi";
import "./insights.css";

const tx = (k: string, v?: Record<string, unknown>) => tr(`insights:${k}`, v as never);

const LAYERS: { id: HeatLayer; label: () => string; help: () => string; swatch: string }[] = [
  { id: "traffic", label: () => tx("routesUsed"), help: () => tx("routesUsedHelp"), swatch: "team" },
  { id: "deaths", label: () => tx("deaths"), help: () => tx("deathsHelp"), swatch: "team" },
  { id: "fights", label: () => tx("fights"), help: () => tx("fightsHelp"), swatch: "team" },
  { id: "stuck", label: () => tx("stuck"), help: () => tx("stuckHelp"), swatch: "#ffe14a" },
];

function clock(s: number) {
  const m = Math.floor(s / 60);
  return m ? tx("minSec", { m, s: String(s % 60).padStart(2, "0") }) : tx("secOnly", { s });
}

function ago(when: number) {
  const m = Math.max(0, Math.round((Date.now() / 1000 - when) / 60));
  if (m < 1) return tx("justNow");
  if (m < 60) return tx("minutesAgo", { count: m });
  const h = Math.round(m / 60);
  if (h < 48) return tx("hoursAgo", { count: h });
  return tx("daysAgo", { count: Math.round(h / 24) });
}

function StepRow({ s }: { s: BotStep }) {
  const mark = { waiting: "○", running: "", done: "✓", skipped: "–", failed: "✕", stopped: "■" }[s.state];
  const label = { compile: tx("stepCompile"), teach: tx("stepTeach"), play: tx("stepPlay"), read: tx("stepRead") }[s.id] ?? s.label;
  return (
    <li className={`ins-step ${s.state}`}>
      <span className="ins-step-mark" aria-hidden="true">{s.state === "running" ? <span className="spinner" /> : mark}</span>
      <span className="ins-step-label">{label}</span>
      {s.seconds != null && s.state !== "waiting" && <span className="ins-step-time mono">{clock(s.seconds)}</span>}
      {s.note && <span className="ins-step-note">{serverText(s, "note")}</span>}
    </li>
  );
}

export function BotTestPanel() {
  const st = useInsights((s) => s.bots);
  const layers = useInsights((s) => s.layers);
  const heat = useInsights((s) => s.heat);
  const { setLayer, setHeat, setFor, toggleFocus, clearFocus } = useInsights.getState();
  const revision = useEditor((s) => s.doc?.revision);
  const docId = useEditor((s) => s.doc?.docId);
  const [minutes, setMinutes] = useState<number | null>(null);
  const [bots, setBots] = useState<number | null>(null);
  // P8: which mode the bots play: the map's "Made for" modes first (the run's own default too)
  const [mode, setMode] = useState<string | null>(null);
  const [modes, setModes] = useState<Mode[]>([]);
  useEffect(() => {
    void getModes().then((r) => r.modes?.length && setModes([...r.modes].sort((a, b) => modeName(a).localeCompare(modeName(b)))));
  }, []);
  const madeKey = useEditor((s) => madeForOf(s.doc?.world).map((m) => m.id).join(" "));
  const made = madeKey ? madeKey.split(" ").filter((m) => modes.some((x) => x.id === m)) : [];
  const pickedMode = mode ?? made[0] ?? (modes.some((m) => m.id === "classic") ? "classic" : modes[0]?.id ?? "");
  const [starting, setStarting] = useState(false);
  const [stopping, setStopping] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const timer = useRef<number | null>(null);
  const running = st?.run?.state === "running";

  // the status: once edits settle (is the result out of date now?), every second while bots run
  useEffect(() => {
    let live = true;
    const load = async () => {
      const doc = openDocId();
      const r = await getBots();
      if (!live) return;
      if (!r.error) setFor(doc, { bots: r });
      timer.current = window.setTimeout(load, r.run?.state === "running" ? 1000 : 15000);
    };
    const first = window.setTimeout(load, st ? 600 : 0);
    return () => {
      live = false;
      clearTimeout(first);
      if (timer.current) clearTimeout(timer.current);
    };
  }, [revision, docId, running]); // eslint-disable-line react-hooks/exhaustive-deps
  // another map: the last one's message goes; the ring this panel put up goes when it closes
  useEffect(() => setError(null), [docId]);
  useEffect(() => () => clearFocus("bots"), []); // eslint-disable-line react-hooks/exhaustive-deps

  const start = async () => {
    setError(null);
    setStarting(true);
    const doc = openDocId();
    const r = await startBots({ minutes: minutes ?? st?.minutes, bots: bots ?? st?.bots, mode: pickedMode || undefined });
    if (r.error) setError(serverText(r));
    else {
      const s = await getBots();
      if (!s.error) setFor(doc, { bots: s });
    }
    setStarting(false);
  };
  const stop = async () => {
    setStopping(true);
    const doc = openDocId();
    const r = await cancelBots();
    if (r.error) setError(serverText(r));
    const s = await getBots();
    if (!s.error) setFor(doc, { bots: s });
    setStopping(false);
  };
  const look = (h: { at: [number, number, number] }) => {
    // (again: the ring goes)
    if (toggleFocus(h.at, "bots")) useTools.getState().look(h.at, 512);
  };

  if (!st) {
    return (
      <section className="tools-panel ins-panel">
        <p className="small-note muted" role="status">
          <span className="spinner" aria-hidden="true" /> {tx("reading")}
        </p>
      </section>
    );
  }
  const run = st.run;
  const res = st.result;
  const mins = minutes ?? st.minutes;
  const nbots = bots ?? st.bots;
  const showRun = run && (run.state === "running" || (run.mine && run.state !== "done"));
  return (
    <section className="tools-panel ins-panel" aria-label={tx("botTest")}>
      {!res && <p className="small-note">{tx("intro")}</p>}

      {showRun && run && (
        <div className="ins-run" role="status" aria-live="polite">
          <div className="ins-row">
            <strong>{run.state === "running" ? tx("tryingMap", { map: run.map }) : run.state === "stopped" ? tx("stopped") : tx("didntFinish")}</strong>
            <span className="push" />
            {run.state === "running" && <span className="mono muted">{clock(run.elapsed)}</span>}
          </div>
          {run.state === "running" && (
            <div className="ins-bar" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(run.fraction * 100)} aria-label={tx("progress")}>
              <span style={{ width: `${Math.max(2, Math.round(run.fraction * 100))}%` }} />
            </div>
          )}
          <ul className="ins-steps">
            {run.steps.map((s) => <StepRow key={s.id} s={s} />)}
          </ul>
          {run.state === "running" && run.detail && <p className="small-note muted">{serverText(run, "detail")}</p>}
          {run.error && <p className="small-note tools-warn">{serverText(run, "error")}</p>}
          {run.state === "running" && <BusyButton className="btn small" busy={stopping} label={tx("stop")} busyLabel={tx("stopping")} onClick={stop} />}
        </div>
      )}

      {res && (
        <div className={`ins-result${st.stale ? " stale" : ""}`}>
          {st.stale && (
            <p className="ins-stale" role="status">
              {tx("staleNote")}
            </p>
          )}
          <div className="ins-row">
            <strong>{tx("roundsPlayed", { count: res.rounds })}</strong>
            <span className="push" />
            <span className="small-note muted">{ago(res.when)}</span>
          </div>
          {res.rounds > 0 ? (
            <>
              <div className="ins-wins" role="img" aria-label={tx("winsLabel", { t: res.tWins, ct: res.ctWins, rounds: res.rounds })}>
                <span className="t" style={{ flexGrow: res.tWins || 0.0001 }} />
                <span className="ct" style={{ flexGrow: res.ctWins || 0.0001 }} />
                {res.otherRounds > 0 && <span className="other" style={{ flexGrow: res.otherRounds }} />}
              </div>
              <p className="small-note">
                <span className="ins-dot" style={{ background: T_COLOR }} /> {tx("tWon", { count: res.tWins, pct: Math.round((100 * res.tWins) / res.rounds) })}
                {"  "}
                <span className="ins-dot" style={{ background: CT_COLOR }} /> {tx("ctWon", { count: res.ctWins, pct: Math.round((100 * res.ctWins) / res.rounds) })}
                <Info text={tx("winsHelp")} />
              </p>
            </>
          ) : (
            <p className="small-note muted">{tx("noRounds")}</p>
          )}
          <p className="small-note muted">
            {tx("madeFrom", { minutes: res.minutes, bots: res.bots || res.botsAsked, mode: res.modeName || res.mode, kills: fmtNumber(res.tKills + res.ctKills) })}
          </p>
          {res.endedEarly && <p className="small-note tools-warn">{tx("endedEarly", { why: res.endedEarly })}</p>}
          {res.reportId && (
            <p className="small-note">
              <button type="button" className="link inline" title={tx("fullReportTitle")} onClick={() => useNav.getState().go("tools", `health:report:${res.reportId}`)}>
                {tx("fullReport")}
              </button>
            </p>
          )}

          <div className="ins-row ins-layers-head">
            <strong>{tx("onTheMap")}</strong>
            <span className="push" />
            <Switch on={heat} label={tx("showHeat")} onChange={setHeat} />
          </div>
          <ul className="ins-layers">
            {LAYERS.map((l) => (
              <li key={l.id}>
                <label>
                  <input type="checkbox" checked={layers[l.id]} disabled={!heat} onChange={(e) => setLayer(l.id, e.target.checked)} />
                  {l.swatch === "team" ? (
                    <span className="ins-swatch two" aria-hidden="true">
                      <span style={{ background: T_COLOR }} />
                      <span style={{ background: CT_COLOR }} />
                    </span>
                  ) : (
                    <span className="ins-swatch" aria-hidden="true" style={{ background: l.swatch }} />
                  )}
                  {l.label()}
                  <span className="muted ins-count">{l.id === "deaths" ? fmtNumber(res.deaths.length) : l.id === "stuck" ? fmtNumber(res.stuck.length) : ""}</span>
                </label>
                <Info text={l.help()} />
              </li>
            ))}
          </ul>
          <p className="small-note muted">{tx("legend")}</p>

          {res.hotspots.length > 0 && (
            <>
              <strong className="ins-sub">{tx("hotSpots")}</strong>
              <ul className="ins-hot">
                {res.hotspots.map((h: Hotspot, i) => (
                  <li key={i}>
                    <button type="button" className={`ins-hot-item ${h.kind}`} onClick={() => look(h)} title={tx("flyThere")}>
                      <span className="ins-hot-kind">{tx(`kind_${h.kind}`)}</span>
                      <span>{serverText(h, "text")}</span>
                    </button>
                  </li>
                ))}
              </ul>
            </>
          )}
          {res.findings.length > 0 && (
            <details className="ins-findings">
              <summary>{tx("whatTheSimSaid")}</summary>
              <ul>
                {res.findings.map((f, i) => (
                  <li key={i} className={`small-note ${f.level === "bad" ? "tools-warn" : ""}`}>{serverText(f, "text")}</li>
                ))}
              </ul>
            </details>
          )}
        </div>
      )}
      {!running && (
        <div className="ins-start">
          {!st.compiler && (
            <div className="ins-need">
              <p className="small-note">{tx("needsCompiler")}</p>
              <button type="button" className="btn small" onClick={() => showPanel("compile")}>{tx("openCompile")}</button>
            </div>
          )}
          {st.compiler && <div className="ins-row">
            <label className="tools-field ins-small">
              <span>{tx("howLong")}</span>
              <select value={mins} onChange={(e) => setMinutes(Number(e.target.value))} aria-label={tx("howLong")}>
                {[2, 3, 4, 6, 8, 10].filter((m) => m >= st.limits.minutes[0] && m <= st.limits.minutes[1]).map((m) => (
                  <option key={m} value={m}>{tx("minutesOfPlay", { count: m })}</option>
                ))}
              </select>
            </label>
            {modes.length > 0 && (
              <label className="tools-field ins-small">
                <span>{tx("mode")}</span>
                <select value={pickedMode} onChange={(e) => setMode(e.target.value)} aria-label={tx("mode")}>
                  {made.length > 0 && (
                    <optgroup label={tx("modeMadeFor")}>
                      {made.map((id) => <option key={id} value={id}>{modeName(modes.find((m) => m.id === id)!)}</option>)}
                    </optgroup>
                  )}
                  <optgroup label={made.length ? tx("modeOthers") : tx("mode")}>
                    {modes.filter((m) => !made.includes(m.id)).map((m) => <option key={m.id} value={m.id}>{modeName(m)}</option>)}
                  </optgroup>
                </select>
              </label>
            )}
            <label className="tools-field ins-small">
              <span>{tx("howMany")}</span>
              <select value={nbots} onChange={(e) => setBots(Number(e.target.value))} aria-label={tx("howMany")}>
                {[4, 6, 8, 10, 12, 16, 20].filter((b) => b >= st.limits.bots[0] && b <= st.limits.bots[1]).map((b) => (
                  <option key={b} value={b}>{tx("botsCount", { count: b, side: b / 2 })}</option>
                ))}
              </select>
            </label>
          </div>}
          {st.compiler && (
            <>
              <BusyButton className="btn primary ins-go" busy={starting} disabled={!!st.busy} label={res ? tx("tryAgain") : tx("tryIt")} busyLabel={tx("starting")} onClick={start} title={st.busy ?? tx("tryItTitle", { count: mins })} />
              <p className="small-note muted">{tx("takes", { count: mins })}</p>
              {st.busy && <p className="small-note tools-warn" role="status">{st.busy}</p>}
            </>
          )}
        </div>
      )}
      {error && <p className="small-note tools-warn" role="alert">{error}</p>}

      {!res && !showRun && <p className="small-note muted">{tx("noResultYet")}</p>}
    </section>
  );
}
