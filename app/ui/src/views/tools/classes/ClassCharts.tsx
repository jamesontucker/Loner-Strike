// Class Studio's visualizer, drawn from classviz.rs's numbers (the same the MCP shows): the class
// against a stock player and the other classes (run speed with a knife and a rifle, effective
// health against a rifle, jump height, knockback taken), one small chart per measure (each its
// own scale), and the ability timeline over a minute. Plain SVG in Weapon Studio's chart look
// (weapons.css): the class in the validated categorical blue, the stock player a neutral dashed
// bar, other classes quiet; direct labels, a hover line and a table view.

import { useState } from "react";
import type { Stats, Viz } from "./classesApi";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

type Measure = "speedKnife" | "speedRifle" | "ehp" | "jumpHeight" | "knockback";
const MEASURES: Measure[] = ["speedKnife", "speedRifle", "ehp", "jumpHeight", "knockback"];
const OTHERS = 5;
const fmt = (n: number) => (Math.abs(n) >= 100 ? String(Math.round(n)) : String(Math.round(n * 100) / 100));

function Bars({ m, mine, stock, others, onHover }: { m: Measure; mine: Stats; stock: Stats; others: Stats[]; onHover: (t: string | null) => void }) {
  const rows: { s: Stats; kind: "mine" | "stock" | "other" }[] = [{ s: mine, kind: "mine" }, { s: stock, kind: "stock" }, ...others.map((s) => ({ s, kind: "other" as const }))];
  const max = Math.max(1e-6, ...rows.map((r) => r.s[m])) * 1.05;
  const W = 340, L = 84, R = 40, rowH = 20, T = 2;
  const H = T + rows.length * rowH + 2;
  const x = (v: number) => L + (v / max) * (W - L - R);
  const label = (s: Stats, kind: string) => (kind === "stock" ? tx("viz.stock") : s.display || s.name);
  return (
    <div className="ws-chart">
      <div className="ws-chart-head">
        <h5>{tx(`viz.m.${m}`)}</h5>
        <span className="muted cs-label-note">{tx(`viz.unit.${m}`)}</span>
      </div>
      <svg className="ws-svg" viewBox={`0 0 ${W} ${H}`} role="img" aria-label={tx("viz.barsAria", { what: tx(`viz.m.${m}`), name: label(mine, "mine"), v: fmt(mine[m]), stock: fmt(stock[m]) })} onMouseLeave={() => onHover(null)}>
        <line className="ws-gridline" x1={L} x2={L} y1={T} y2={H - 2} />
        <line className="ws-cross" x1={x(stock[m])} x2={x(stock[m])} y1={T} y2={H - 2} />
        {rows.map(({ s, kind }, i) => {
          const y = T + i * rowH;
          const cls = kind === "mine" ? "cl-bar ws-c1" : kind === "stock" ? "cl-bar cl-bar-stock" : "cl-bar cl-bar-other";
          const text = tx("viz.hover", { name: label(s, kind), what: tx(`viz.m.${m}`), v: fmt(s[m]), stock: fmt(stock[m]) });
          return (
            <g key={kind + s.name + i} onMouseEnter={() => onHover(text)}>
              <rect className="cl-hit" x={0} y={y} width={W} height={rowH} />
              <text className={`ws-label cl-name${kind === "mine" ? " cl-strong" : ""}`} x={L - 6} y={y + rowH / 2 + 3} textAnchor="end">
                {label(s, kind).slice(0, 14)}
              </text>
              <rect className={cls} x={L} y={y + 4} width={Math.max(1, x(s[m]) - L)} height={rowH - 8} rx={2}>
                <title>{text}</title>
              </rect>
              <text className={`ws-label cl-val${kind === "mine" ? " cl-strong" : ""}`} x={x(s[m]) + 4} y={y + rowH / 2 + 3}>
                {fmt(s[m])}
              </text>
            </g>
          );
        })}
      </svg>
    </div>
  );
}

export function StatCompare({ viz }: { viz: Viz }) {
  const [table, setTable] = useState(false);
  const [all, setAll] = useState(false);
  const [hover, setHover] = useState<string | null>(null);
  const mine = viz.stats;
  const stock = viz.compare[0];
  const rest = viz.compare.slice(1);
  const others = all ? rest : rest.slice(0, OTHERS);
  if (!stock) return null;
  return (
    <div className="ws-chart cl-compare">
      <div className="ws-chart-head">
        <h5>{tx("viz.compareTitle")}</h5>
        <span className="row">
          {rest.length > OTHERS && (
            <button type="button" className="link inline" onClick={() => setAll(!all)}>
              {all ? tx("viz.fewer") : tx("viz.allClasses", { count: rest.length })}
            </button>
          )}
          <button type="button" className="link inline" onClick={() => setTable(!table)}>
            {table ? tx("viz.showChart") : tx("viz.showTable")}
          </button>
        </span>
      </div>
      <p className="cs-note">{serverText(viz, "summary")}</p>
      {table ? (
        <div className="ws-offers-wrap">
          <table className="ws-viz-table">
            <thead>
              <tr>
                <th>{tx("viz.class")}</th>
                {MEASURES.map((m) => (
                  <th key={m}>{tx(`viz.m.${m}`)}</th>
                ))}
                <th>{tx("viz.airTime")}</th>
              </tr>
            </thead>
            <tbody>
              {[mine, stock, ...others].map((s, i) => (
                <tr key={s.name + i}>
                  <td>{i === 1 ? tx("viz.stock") : s.display || s.name}</td>
                  {MEASURES.map((m) => (
                    <td key={m}>{fmt(s[m])}</td>
                  ))}
                  <td>{s.airTime.toFixed(2)} s</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : (
        <div className="cl-bars">
          {MEASURES.map((m) => (
            <Bars key={m} m={m} mine={mine} stock={stock} others={others} onHover={setHover} />
          ))}
        </div>
      )}
      {!table && (
        <p className="ws-tip" role="status">
          {hover ?? tx("viz.hoverHint")}
        </p>
      )}
      <div className="cl-ehp" tabIndex={0} role="group" aria-label={tx("viz.ehpCaption")}>
        <table className="ws-viz-table">
          <caption>{tx("viz.ehpCaption")}</caption>
          <thead>
            <tr>
              {mine.ehpByWeapon.map((w) => (
                <th key={w.weapon}>{w.weapon}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            <tr>
              {mine.ehpByWeapon.map((w, i) => (
                <td key={w.weapon}>
                  {Math.round(w.ehp)} <span className="ws-muted">/ {Math.round(stock.ehpByWeapon[i]?.ehp ?? 0)}</span>
                </td>
              ))}
            </tr>
          </tbody>
        </table>
      </div>
      <p className="cs-note muted">{tx("viz.ehpNote")}</p>
    </div>
  );
}

export function AbilityTimeline({ viz }: { viz: Viz }) {
  const t = viz.timeline;
  const [hover, setHover] = useState<string | null>(null);
  const secs = t.secs || 60;
  const W = 340, L = 64, R = 10, rowH = 26;
  const rows = t.abilities.length + (t.timer.length ? 1 : 0);
  const H = Math.max(1, rows) * rowH + 20;
  const x = (s: number) => L + (s / secs) * (W - L - R);
  if (!t.abilities.length && !t.timer.length)
    return (
      <div className="ws-chart">
        <div className="ws-chart-head">
          <h5>{tx("viz.timelineTitle", { secs })}</h5>
        </div>
        <p className="muted">{tx("viz.noAbilities")}</p>
      </div>
    );
  return (
    <div className="ws-chart">
      <div className="ws-chart-head">
        <h5>{tx("viz.timelineTitle", { secs })}</h5>
      </div>
      <svg className="ws-svg" viewBox={`0 0 ${W} ${H}`} role="img" aria-label={tx("viz.timelineAria", { list: t.abilities.map((a) => tx("viz.usesIn", { name: a.name, count: a.count })).join(", "), secs })} onMouseLeave={() => setHover(null)}>
        {[0, 15, 30, 45, 60].filter((s) => s <= secs).map((s) => (
          <g key={s}>
            <line className="ws-gridline" x1={x(s)} x2={x(s)} y1={0} y2={rows * rowH} />
            <text className="ws-axis" x={x(s)} y={rows * rowH + 14} textAnchor="middle">
              {s} s
            </text>
          </g>
        ))}
        {t.abilities.map((a, i) => {
          const y = i * rowH;
          const c = `ws-c${Math.min(3, Math.max(1, a.slot))}`;
          const line = a.passive ? tx("viz.passiveRow", { name: a.name }) : tx("viz.row", { name: a.name, count: a.count, cd: fmt(a.cd ?? 0), active: fmt(a.activeTime ?? 0) });
          return (
            <g key={a.slot} onMouseEnter={() => setHover(line)}>
              <rect className="cl-hit" x={0} y={y} width={W} height={rowH} />
              <text className="ws-label cl-name" x={4} y={y + 17}>
                {a.name.slice(0, 10)}
              </text>
              {a.cooldown.map((s, k) => (
                <rect key={"c" + k} className={`cl-cool ${c}`} x={x(s.from)} y={y + 9} width={Math.max(1, x(s.to) - x(s.from) - 2)} height={rowH - 18} rx={2}>
                  <title>{tx("viz.coolSpan", { from: fmt(s.from), to: fmt(s.to) })}</title>
                </rect>
              ))}
              {a.active.map((s, k) => (
                <rect key={"a" + k} className={`cl-active ${c}`} x={x(s.from)} y={y + 5} width={Math.max(2, x(s.to) - x(s.from))} height={rowH - 10} rx={3}>
                  <title>{tx("viz.activeSpan", { from: fmt(s.from), to: fmt(s.to) })}</title>
                </rect>
              ))}
              {a.uses.map((u, k) => (
                <line key={"u" + k} className={`ws-tick ${c}`} x1={x(u)} x2={x(u)} y1={y + 3} y2={y + rowH - 3}>
                  <title>{tx("viz.useAt", { n: k + 1, t: fmt(u) })}</title>
                </line>
              ))}
            </g>
          );
        })}
        {t.timer.length > 0 && (
          <g onMouseEnter={() => setHover(tx("viz.timerRow", { count: t.timer.length }))}>
            <rect className="cl-hit" x={0} y={t.abilities.length * rowH} width={W} height={rowH} />
            <text className="ws-label cl-name" x={4} y={t.abilities.length * rowH + 17}>
              {tx("viz.timer")}
            </text>
            {t.timer.map((u, k) => (
              <circle key={k} className="ws-mark ws-c4" cx={x(u)} cy={t.abilities.length * rowH + rowH / 2} r={4}>
                <title>{tx("viz.timerAt", { t: fmt(u) })}</title>
              </circle>
            ))}
          </g>
        )}
      </svg>
      <p className="ws-tip" role="status">
        {hover ?? tx("viz.timelineHint")}
      </p>
      <dl className="ws-stats">
        {t.abilities.map((a) => (
          <div key={a.slot}>
            <dt>{a.name}</dt>
            <dd>{a.passive ? tx("viz.alwaysOn") : tx("viz.usesShort", { count: a.count })}</dd>
          </div>
        ))}
      </dl>
      {t.triggers.length > 0 && <p className="cs-note muted">{tx("viz.triggersNote", { list: t.triggers.map((x) => tx(`trg.${x}`)).join(", ") })}</p>}
    </div>
  );
}
