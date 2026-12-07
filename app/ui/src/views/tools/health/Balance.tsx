// The mode balance tester: bots play any mode (Game Mode Studio modes too) a few times at each
// skill picked, on the map simulator's hidden server, and the rounds each side won say whether
// the mode leans one way ("CT wins 64% at Normal; looks CT-sided").

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTools } from "../../../stores/tools";
import { BusyButton, LoadError, Segmented, Skeleton, SteamProgress, useToast } from "../../../ui";
import { Empty, Loading, Row, Rows } from "../common";
import { matches, searchWords } from "../common/search";
import type { ToolProps } from "../registry";
import { balanceReports, healthOptions, healthProgress, startBalance, stopHealth, type BalanceReport, type Progress, type SkillResult, type WeaponTest } from "./healthApi";
import { useCustomWeapons } from "../common/WeaponPicker";
import "./health.css";
import { fmtDate, fmtNumber, serverText, tr, type Vars } from "../../../i18n";
import { modeName } from "../../../gameText";
const tx = (k: string, v?: Vars) => tr(k, v, "health");

const RUNS = ["1", "3", "5"];
const MINUTES = ["3", "5", "10"];
const BOTS = ["6", "10", "20"];
const SKILLS = [0, 1, 2, 3];
const skillName = (s: number) => tr(`modeSettings:bot_difficulty.options.${s}`);
const pct = (v: number) => fmtNumber(v, { style: "percent", maximumFractionDigits: 0 });
const when = (unix: number) => fmtDate(unix * 1000, { dateStyle: "medium", timeStyle: "short" });

/** "CT wins 64% at Normal; looks CT-sided" */
export function leanText(r: SkillResult, at: string) {
  const decided = r.t + r.ct;
  if (r.lean === "few") return tx("balFew", { count: decided, at });
  const ct = r.ct >= r.t;
  const share = pct(ct ? 1 - r.tShare : r.tShare);
  const side = ct ? "CT" : "T";
  const head = tx("balWins", { side, share, at });
  if (r.lean === "even") return tx("balEven", { head });
  if (r.lean === "unsure") return tx("balUnsure", { head, side });
  return tx("balSided", { head, side });
}

/** picks kept while the app is open (the form unmounts during a run) */
const picks = { map: "", mode: null as string | null, runs: "3", minutes: "5", bots: "10", skills: [1] as number[], weapon: "", against: ["ak47", "m4a1"] as string[] };
/** Stock weapons a custom one can be tested against (balance.rs STOCK, the common ones). */
const STOCK = ["ak47", "m4a1", "famas", "galil", "aug", "sg552", "mp5navy", "p90", "ump45", "m3", "xm1014", "m249", "awp", "scout", "deagle", "usp", "glock18"];
const sec = (v: number | null) => (v == null ? "–" : tx("wtSeconds", { s: fmtNumber(v, { maximumFractionDigits: 2 }) }));

export default function Balance({ maps }: ToolProps) {
  const qc = useQueryClient();
  const progress = useQuery({ queryKey: ["tools", "health", "progress"], queryFn: healthProgress, refetchInterval: (q) => ((q.state.data as Progress | undefined)?.active ? 1000 : false) });
  const reports = useQuery({ queryKey: ["tools", "balance", "reports"], queryFn: balanceReports });
  const [open, setOpen] = useState<string | null>(null);
  const any = progress.data?.run ?? null;
  const run = any?.kind === "balance" ? any : null;
  const active = !!progress.data?.active && !!run;
  const otherBusy = !!progress.data?.active && !run;

  const watching = useRef<string | null>(null);
  useEffect(() => {
    if (!run) return;
    if (active) {
      watching.current = run.id;
      return;
    }
    if (watching.current !== run.id) return;
    watching.current = null;
    qc.invalidateQueries({ queryKey: ["tools", "balance", "reports"] });
    if (run.phase === "done" && run.report) setOpen(run.report);
  }, [run, active, qc]);

  const list = reports.data?.reports ?? [];
  const shown = open ? list.find((r) => r.id === open) : null;
  if (shown) return <ReportView r={shown} onBack={() => setOpen(null)} />;

  return (
    <div className="tl-page health-page">
      {active && run ? <Running p={progress.data!} /> : <Setup maps={maps} blocked={otherBusy ? tx("simRunning") : null} onStarted={() => progress.refetch()} />}
      {!active && run && (run.phase === "failed" || run.phase === "stopped") && (
        <div className={`panel health-ended ${run.phase}`} role="status">
          <strong>{run.phase === "failed" ? tx("balDidntFinish", { map: run.map }) : tx("balStopped", { map: run.map })}</strong>
          {run.error && <p>{serverText(run)}</p>}
        </div>
      )}
      <div className="panel">
        <h3>{tx("balEarlier")}</h3>
        {reports.isPending ? (
          <Skeleton rows={2} />
        ) : reports.isError || reports.data?.error ? (
          <LoadError text={reports.data?.error ?? tx("balCouldntLoad")} onRetry={() => reports.refetch()} />
        ) : list.length === 0 ? (
          <Empty plain text={tx("balNoneYet")} />
        ) : (
          <ul className="health-list">
            {list.map((r) => (
              <li key={r.id}>
                <button type="button" className="health-row" onClick={() => setOpen(r.id)}>
                  <span className="health-row-map">
                    <strong>{modeName({ id: r.mode, name: r.modeName })}</strong>
                    <span className="muted">{tx("balRowSub", { map: r.map, count: r.runs, when: when(r.when) })}</span>
                  </span>
                  <span className="health-row-head">{leanText(r.overall, r.skills.length === 1 ? skillName(r.skills[0].skill) : tx("balAllSkills"))}</span>
                  <span className={`health-verdict ${r.overall.lean === "t" || r.overall.lean === "ct" ? "warn" : r.overall.lean === "even" ? "good" : "none"}`}>{tx(`balLean_${r.overall.lean}`)}</span>
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}

function Setup({ maps, blocked: other, onStarted }: { maps: ToolProps["maps"]; blocked: string | null; onStarted: () => void }) {
  const toast = useToast();
  const [map, setMap] = useState<string>(() => picks.map || useTools.getState().map || "");
  const [filter, setFilter] = useState("");
  const [mode, setMode] = useState<string | null>(picks.mode);
  const [runs, setRuns] = useState(picks.runs);
  const [minutes, setMinutes] = useState(picks.minutes);
  const [bots, setBots] = useState(picks.bots);
  const [skills, setSkills] = useState<number[]>(picks.skills);
  // the weapon balance test: a custom weapon ("" = test the mode, not a weapon) and the stock ones
  const [weapon, setWeapon] = useState(picks.weapon);
  const [against, setAgainst] = useState<string[]>(picks.against);
  const custom = useCustomWeapons().filter((w) => !w.item);
  const [starting, setStarting] = useState(false);
  useEffect(() => {
    Object.assign(picks, { map, mode, runs, minutes, bots, skills, weapon, against });
  }, [map, mode, runs, minutes, bots, skills, weapon, against]);
  const flip = (w: string) => setAgainst((v) => (v.includes(w) ? (v.length > 1 ? v.filter((x) => x !== w) : v) : v.length < 4 ? [...v, w] : v));
  const list = useMemo(() => {
    const w = searchWords(filter);
    return maps.filter((m) => !m.hidden && matches(w, m.name, m.title)).sort((a, b) => a.name.localeCompare(b.name));
  }, [maps, filter]);
  const opts = useQuery({ queryKey: ["tools", "health", "options", map], queryFn: () => healthOptions(map), enabled: !!map });
  const o = opts.data && !opts.data.error ? opts.data : null;
  const pickedMode = (mode && o?.modes.some((m) => m.id === mode) ? mode : null) ?? o?.mode ?? "classic";
  const blocked = o?.why ?? o?.busy ?? other;
  const total = Number(runs) * skills.length;
  const toggle = (s: number) => setSkills((v) => (v.includes(s) ? (v.length > 1 ? v.filter((x) => x !== s) : v) : [...v, s].sort()));

  // a weapon test runs on a mode with rounds, two teams and buying: another pick moves to Classic
  const duelModes = o?.duelModes ?? ["classic"];
  useEffect(() => {
    if (weapon && o && !duelModes.includes(pickedMode)) setMode("classic");
  }, [weapon, o, pickedMode]); // eslint-disable-line react-hooks/exhaustive-deps
  const go = async () => {
    if (!o) return;
    setStarting(true);
    const duelMode = weapon && !(o.duelModes ?? ["classic"]).includes(pickedMode) ? "classic" : pickedMode;
    const r = await startBalance({ map: o.map, mode: duelMode, minutes: Number(minutes), bots: Number(bots), server: o.server, runs: Number(runs), skills, ...(weapon ? { weapon, against } : {}) });
    setStarting(false);
    if (r.error || !r.ok) return toast(serverText(r) || tx("balCouldntStart"), true);
    onStarted();
  };

  return (
    <div className="panel health-setup">
      <h3>{tx("balTitle")}</h3>
      <p className="muted measure">{tx("balIntro")}</p>
      <Rows>
        <Row name={tx("map")} wide>
          <input className="search" type="search" placeholder={tx("findMap")} value={filter} onChange={(e) => setFilter(e.target.value)} aria-label={tx("findMap")} />
          <select value={map} onChange={(e) => setMap(e.target.value)} aria-label={tx("map")}>
            <option value="" disabled>
              {tx("chooseMap")}
            </option>
            {list.map((m) => (
              <option key={m.name} value={m.name}>
                {m.name}
                {m.nav ? "" : tx("botsDontKnowYet")}
              </option>
            ))}
          </select>
        </Row>
        {map && opts.isPending && <Loading className="health-wait" text={tx("readingMap")} />}
        {map && (opts.isError || opts.data?.error) && <LoadError text={opts.data?.error ?? tx("couldntReadMapsDetails")} onRetry={() => opts.refetch()} />}
        {o && (
          <>
            <Row name={tx("gameMode")} note={weapon ? tx("wtModeNote") : undefined}>
              <select value={pickedMode} onChange={(e) => setMode(e.target.value)} aria-label={tx("gameMode")} data-testid="bal-mode">
                {o.modes.map((m) => (
                  <option key={m.id} value={m.id} disabled={!!weapon && !(o.duelModes ?? ["classic"]).includes(m.id)}>
                    {modeName(m)}
                  </option>
                ))}
              </select>
            </Row>
            <Row name={tx("wtWeapon")} note={tx("wtWeaponNote")}>
              <select value={weapon} onChange={(e) => setWeapon(e.target.value)} aria-label={tx("wtWeapon")} data-testid="bal-weapon">
                <option value="">{tx("wtNoWeapon")}</option>
                {custom.map((w) => (
                  <option key={w.name} value={w.name}>
                    {w.display || w.name}
                  </option>
                ))}
              </select>
            </Row>
            {weapon && (
              <Row name={tx("wtAgainst")} note={tx("wtAgainstNote")}>
                <span className="bal-skills" role="group" aria-label={tx("wtAgainst")}>
                  {STOCK.map((w) => (
                    <button key={w} type="button" className="chip" aria-pressed={against.includes(w)} onClick={() => flip(w)}>
                      {w}
                    </button>
                  ))}
                </span>
              </Row>
            )}
            <Row name={tx("balSkills")} note={tx("balSkillsNote")}>
              <span className="bal-skills" role="group" aria-label={tx("balSkills")}>
                {SKILLS.map((s) => (
                  <button key={s} type="button" className="chip" aria-pressed={skills.includes(s)} onClick={() => toggle(s)}>
                    {skillName(s)}
                  </button>
                ))}
              </span>
            </Row>
            <Row name={tx("balRuns")} note={tx("balRunsNote")}>
              <Segmented label={tx("balRuns")} values={RUNS.join(" ")} labels={RUNS.join("|")} current={runs} onPick={setRuns} />
            </Row>
            <Row name={tx("balEach")}>
              <Segmented label={tx("balEach")} values={MINUTES.join(" ")} labels={MINUTES.map((m) => tx("minAlt", { m })).join("|")} current={minutes} onPick={setMinutes} />
            </Row>
            <Row name={tx("bots")}>
              <Segmented label={tx("bots")} values={BOTS.join(" ")} labels={BOTS.join("|")} current={bots} onPick={setBots} />
            </Row>
          </>
        )}
      </Rows>
      {blocked && <p className="health-blocked">{blocked}</p>}
      <div className="row health-actions">
        <BusyButton className="btn primary" busy={starting} disabled={!o || !!blocked} label={tx("balRun")} busyLabel={tx("starting")} onClick={go} />
        {o && !blocked && <span className="muted">{tx("balAbout", { count: total, min: total * (Number(minutes) + 1) })}</span>}
        {!map && <span className="muted">{tx("chooseMapFirst")}</span>}
      </div>
    </div>
  );
}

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
  const left = p.left ? Math.max(1, Math.round(p.left / 60)) : 0;
  return (
    <div className="panel health-running" aria-live="polite">
      <SteamProgress
        value={p.fraction ?? 0}
        title={tx("balTesting", { mode: modeName({ id: run.mode, name: run.modeName }), map: run.map })}
        text={tx("balStep", { step: run.step ?? 1, steps: run.steps ?? 1, skill: skillName(run.skill ?? 1) })}
        foot={left ? tx("balLeft", { min: left }) : tx("almostDone")}
      />
      <div className="row between health-running-foot">
        <span className="muted">{tx("balLeave")}</span>
        <BusyButton className="btn" busy={stopping} label={tx("stop")} busyLabel={tx("stopping")} onClick={stop} />
      </div>
    </div>
  );
}

function SideBar({ r }: { r: SkillResult }) {
  if (r.t + r.ct === 0) return null;
  return (
    <div className="sim-sides" role="img" aria-label={tx("terroristsWonRoundsCts", { count: r.t, ct: r.ct })}>
      <span className="sim-side t" style={{ flexGrow: Math.max(r.t, 0.001) }}>
        {r.t > 0 && `T ${r.t}`}
      </span>
      <span className="sim-side ct" style={{ flexGrow: Math.max(r.ct, 0.001) }}>
        {r.ct > 0 && `CT ${r.ct}`}
      </span>
    </div>
  );
}

function ReportView({ r, onBack }: { r: BalanceReport; onBack: () => void }) {
  const lines = r.skills.length > 1 ? [...r.skills, r.overall] : r.skills;
  const label = (s: SkillResult) => (s.skill === 255 ? tx("balAllSkills") : skillName(s.skill));
  return (
    <div className="tl-page health-page">
      <div className="panel health-report-head">
        <div className="row between">
          <div>
            <h3>{modeName({ id: r.mode, name: r.modeName })}</h3>
            <p className="muted">{tx("balReportSub", { map: r.map, runs: r.runs, min: r.minutes, bots: r.bots, when: when(r.when) })}</p>
          </div>
          <button type="button" className="btn" onClick={onBack}>
            {tx("back")}
          </button>
        </div>
        {r.endedEarly && <p className="health-blocked">{tx("balEndedEarly", { why: r.endedEarly === "stopped" ? tx("balStoppedWhy") : r.endedEarly })}</p>}
        <ul className="bal-lines">
          {lines.map((s) => (
            <li key={s.skill} className="bal-line">
              <span className={`bal-head${s.lean === "t" || s.lean === "ct" ? " lean" : ""}`}>{leanText(s, label(s))}</span>
              <SideBar r={s} />
              {s.lean !== "few" && <span className="bal-sub">{tx("balLineSub", { runs: s.runs, rounds: s.t + s.ct + s.other, low: pct(1 - s.high), high: pct(1 - s.low) })}</span>}
            </li>
          ))}
        </ul>
      </div>
      {r.weapons && <WeaponTable w={r.weapons} />}
      <div className="panel">
        <h3>{tx("numbers")}</h3>
        <table className="bal-table">
          <thead>
            <tr>
              <th>{tx("balSkill")}</th>
              <th>{tx("balRunsDone")}</th>
              <th>{tx("balTWon")}</th>
              <th>{tx("balCtWon")}</th>
              <th>{tx("balUndecided")}</th>
              <th>{tx("killsSide")}</th>
            </tr>
          </thead>
          <tbody>
            {lines.map((s) => (
              <tr key={s.skill}>
                <td>{label(s)}</td>
                <td>{s.runs}</td>
                <td>{s.t}</td>
                <td>{s.ct}</td>
                <td>{s.other}</td>
                <td>{tx("tCtAlt", { tk: s.tKills, ctk: s.ctKills })}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}

/** "Plasma rifle wins 71% of its rounds: looks stronger" and the numbers per weapon. */
function WeaponTable({ w }: { w: WeaponTest }) {
  const first = w.weapons[0];
  const head = first ? tx(`wtLean_${first.lean}`, { weapon: first.weapon, share: pct(first.winShare), count: first.wins + first.losses }) : "";
  return (
    <div className="panel" data-testid="bal-weapons">
      <h3>{tx("wtTitle", { weapon: w.custom })}</h3>
      <p className={`bal-head${first && (first.lean === "stronger" || first.lean === "weaker") ? " lean" : ""}`}>{head}</p>
      <table className="bal-table">
        <thead>
          <tr>
            <th>{tx("wtCol")}</th>
            <th>{tx("wtRounds")}</th>
            <th>{tx("wtKills")}</th>
            <th>{tx("wtDeaths")}</th>
            <th>{tx("wtKd")}</th>
            <th>{tx("wtTtk")}</th>
            <th>{tx("wtWinShare")}</th>
            <th>{tx("wtVs")}</th>
          </tr>
        </thead>
        <tbody>
          {w.weapons.map((s, i) => (
            <tr key={s.weapon}>
              <td>{i === 0 ? <strong>{s.weapon}</strong> : s.weapon}</td>
              <td>{s.rounds}</td>
              <td>{s.kills}</td>
              <td>{s.deaths}</td>
              <td>{fmtNumber(s.kd, { maximumFractionDigits: 2 })}</td>
              <td title={tx("wtTtkN", { count: s.ttkN })}>{sec(s.ttk)}</td>
              <td>{s.wins + s.losses ? tx("wtShare", { share: pct(s.winShare), low: pct(s.low), high: pct(s.high) }) : "–"}</td>
              <td>{i === 0 ? tx("wtVsAll") : tx(`wtVs_${s.lean}`, { weapon: w.custom })}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <p className="muted small-note">{tx("wtNote", { other: w.otherKills })}</p>
    </div>
  );
}
