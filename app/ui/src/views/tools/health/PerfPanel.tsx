// The simulation's performance: frame spikes (p99 and the worst frame, a bar per 10 s) and
// the bot brain's costliest parts, from its ls_perf lines (health/perf.rs).

import { Info } from "../../../ui";
import { fmtNumber, tr, type Vars } from "../../../i18n";
import type { Perf } from "./healthApi";
import { cvdKey, cvdWords, useCvd } from "../../../cvd";
const tx = (k: string, v?: Vars) => tr(k, v, "health");

/** a frame over this many ms is a hitch a player feels (perf.rs SPIKE_MS) */
const SPIKE = 33;
const ms = (v: number, digits = 1) => tx("perfMs", { n: fmtNumber(v, { minimumFractionDigits: digits, maximumFractionDigits: digits }) });

/** "good", "warn" or "bad", as perf.rs level() */
export function perfLevel(p: Perf): "good" | "warn" | "bad" {
  const share = p.over33 / Math.max(1, p.frames);
  if (share > 0.001 || p.p99Typical > SPIKE) return "bad";
  if (p.over33 > 0 || p.p99 > 16) return "warn";
  return "good";
}

export function PerfPanel({ p }: { p: Perf }) {
  const level = perfLevel(p);
  const cvd = useCvd();
  const top = Math.max(SPIKE * 1.5, ...p.windows.map((w) => w.max));
  return (
    <div className="panel perf-panel">
      <h3>
        {tx("perfTitle")} <Info text={tx(cvdKey("perfHelp", cvd), cvdWords(cvd))} />
      </h3>
      <p className={`perf-verdict ${level}`}>{tx(level === "good" ? "perfSmooth" : level === "warn" ? "perfSomeSpikes" : "perfHitches", { p99: ms(p.p99Typical), max: ms(p.max, 0) })}</p>
      <div className="health-stats">
        <Stat label={tx("perfFps")} value={fmtNumber(Math.round(p.fps))} />
        <Stat label={tx("perfP99")} value={ms(p.p99Typical)} note={tx("perfWorst10s", { v: ms(p.p99) })} />
        <Stat label={tx("perfMax")} value={ms(p.max, 0)} note={tx("perfOver33", { count: p.over33 })} />
        <Stat label={tx("perfBots")} value={ms(p.botsMs, 2)} note={tx("perfBotsMax", { v: ms(p.botsMax) })} />
      </div>
      {p.windows.length > 1 && (
        <div className="perf-strip" role="img" aria-label={tx("perfStrip")}>
          {p.windows.map((w, i) => (
            <span key={i} className="perf-bar" title={tx("perfBarTip", { at: i * 10, p99: ms(w.p99), max: ms(w.max, 0) })}>
              <span className={`perf-max${w.max > SPIKE ? " spike" : ""}`} style={{ height: `${Math.min(100, (100 * w.max) / top)}%` }} />
              <span className="perf-p99" style={{ height: `${Math.min(100, (100 * w.p99) / top)}%` }} />
            </span>
          ))}
          <span className="perf-line" style={{ bottom: `${(100 * SPIKE) / top}%` }} aria-hidden="true" />
        </div>
      )}
      {p.sections.length > 0 && (
        <table className="perf-table">
          <caption>{tx("perfSections")}</caption>
          <thead>
            <tr>
              <th>{tx("perfPart")}</th>
              <th>{tx("perfMsFrame")}</th>
              <th>{tx("perfLongest")}</th>
              <th>{tx("perfInSpikes")}</th>
            </tr>
          </thead>
          <tbody>
            {p.sections.map((s) => (
              <tr key={s.name}>
                <td>
                  <code>{s.name}</code>
                </td>
                <td>{fmtNumber(s.ms, { minimumFractionDigits: 3, maximumFractionDigits: 3 })}</td>
                <td>{fmtNumber(s.max, { minimumFractionDigits: 1, maximumFractionDigits: 1 })}</td>
                <td>{s.spikes || "—"}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
}

function Stat({ label, value, note }: { label: string; value: string; note?: string }) {
  return (
    <div className="health-stat">
      <span className="health-stat-label">{label}</span>
      <span className="health-stat-value">{value}</span>
      {note && <span className="health-stat-note">{note}</span>}
    </div>
  );
}
