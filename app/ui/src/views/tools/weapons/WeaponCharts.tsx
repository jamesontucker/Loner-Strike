// Weapon Studio's visualizer: how a weapon works, live as its traits change, against a stock
// weapon ("vs AK-47"). Damage over distance by hit area with shots to kill, a timeline of shots,
// bursts, reload and draw, a held trigger's climb and recovery, a projectile's arc and blast, and
// the money side. Plain SVG; the hit areas wear the validated categorical palette (weapons.css
// --ws-c1..4, direct labels on every line and a table view, since they sit under 3:1 on the
// olive surface), the stock weapon a neutral dashed line.

import { useMemo, useState, type MouseEvent } from "react";
import { HIT_MULT, more, pelletsFired, type Weapon } from "./weaponsApi";
import { projPath } from "./projPath";
import { KILL_REWARD, throughArmor, type Stock } from "./stock";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

const M = 0.0254; // meters a unit
const PART_KEYS = ["head", "chest", "stomach", "leg"] as const;
const RANGES = [200, 600, 1200, 2000]; // 5, 15, 30, 50 m

/** The custom weapon's numbers in the stock table's shape (its base's armor penetration). */
export function asStock(w: Weapon, base: Stock): Stock {
  return { ...base, id: w.name, label: w.display || w.name, dmg: w.damage, pellets: pelletsFired(w), rmod: w.range_mod, rate: w.rate, clip: w.clip, reserve: w.reserve, reload: w.reload, price: w.cost, spread: w.spread === "laser" ? 0 : w.spread_deg };
}

/** Hits to kill 100 health at a range, every pellet landing on that area (∞: none reach). */
function toKill(s: Stock, mult: number, range: number, armor: boolean, reach: number) {
  if (range > reach) return Infinity;
  const per = s.dmg * Math.pow(s.rmod, range / 500) * mult;
  const hp = (armor ? throughArmor(per, s.pen) : per) * s.pellets;
  return hp > 0 ? Math.ceil(100 / hp) : Infinity;
}

/** Labels moved apart (at least `gap` between centers) within [top, bottom], order kept. */
function spread<T extends { y: number }>(list: T[], gap: number, top: number, bottom: number): T[] {
  const out = list.map((l) => ({ ...l })).sort((a, b) => a.y - b.y);
  for (let i = 1; i < out.length; i++) if (out[i].y - out[i - 1].y < gap) out[i].y = out[i - 1].y + gap;
  const over = out.length ? out[out.length - 1].y - bottom : 0;
  if (over > 0) for (const l of out) l.y -= over;
  for (let i = 0; i < out.length; i++) out[i].y = Math.max(out[i].y, top + i * gap);
  return out;
}

// ---- damage over distance ------------------------------------------------------------------------

export function DamageChart({ w, stock, base }: { w: Weapon; stock: Stock; base: Stock }) {
  const [table, setTable] = useState(false);
  const [hover, setHover] = useState<number | null>(null);
  const me = asStock(w, base);
  const mult = HIT_MULT(w);
  const maxD = 3000;
  const maxY = Math.max(10, me.dmg * me.pellets * mult.head, stock.dmg * stock.pellets * 4) * 1.08;
  const W = 340, H = 180, L = 34, B = 22, T = 8, R = 64;
  const x = (d: number) => L + (d / maxD) * (W - L - R);
  const y = (v: number) => T + (1 - v / maxY) * (H - T - B);
  const curve = (dmg: number, rmod: number, k: number, reach: number) =>
    Array.from({ length: 31 }, (_, i) => (i / 30) * maxD)
      .map((d) => `${x(d).toFixed(1)},${y(d > reach ? 0 : dmg * Math.pow(rmod, d / 500) * k).toFixed(1)}`)
      .join(" ");
  const shot = (k: number) => me.dmg * me.pellets * k;
  const at = (d: number, k: number) => (d > w.range ? 0 : shot(k) * Math.pow(me.rmod, d / 500));
  const move = (e: MouseEvent<SVGSVGElement>) => {
    const r = e.currentTarget.getBoundingClientRect();
    const px = ((e.clientX - r.left) / r.width) * W;
    setHover(Math.max(0, Math.min(maxD, ((px - L) / (W - L - R)) * maxD)));
  };
  const yTicks = [0, 0.5, 1].map((f) => Math.round(maxY * f));
  return (
    <div className="ws-chart">
      <div className="ws-chart-head">
        <h5>{tx("viz.damageTitle")}</h5>
        <button type="button" className="link inline" onClick={() => setTable(!table)}>
          {table ? tx("viz.showChart") : tx("viz.showTable")}
        </button>
      </div>
      {table ? (
        <table className="ws-viz-table">
          <thead>
            <tr>
              <th>{tx("viz.range")}</th>
              {PART_KEYS.map((p) => (
                <th key={p}>{tx(`viz.part.${p}`)}</th>
              ))}
              <th>{tx("viz.vsChest", { name: stock.label })}</th>
            </tr>
          </thead>
          <tbody>
            {RANGES.map((d) => (
              <tr key={d}>
                <td>{tx("meters", { n: Math.round(d * M) })}</td>
                {PART_KEYS.map((p) => (
                  <td key={p}>{Math.round(at(d, mult[p]))}</td>
                ))}
                <td>{Math.round(stock.dmg * stock.pellets * Math.pow(stock.rmod, d / 500))}</td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : (
        <svg className="ws-svg" viewBox={`0 0 ${W} ${H}`} role="img" aria-label={tx("viz.damageAria", { head: Math.round(shot(mult.head)), chest: Math.round(shot(1)) })} onMouseMove={move} onMouseLeave={() => setHover(null)}>
          {yTicks.map((v) => (
            <g key={v}>
              <line className="ws-grid" x1={L} x2={W - R} y1={y(v)} y2={y(v)} />
              <text className="ws-axis" x={L - 4} y={y(v) + 3} textAnchor="end">
                {v}
              </text>
            </g>
          ))}
          {[0, 1000, 2000, 3000].map((d) => (
            <text key={d} className="ws-axis" x={x(d)} y={H - 6} textAnchor="middle">
              {tx("meters", { n: Math.round(d * M) })}
            </text>
          ))}
          <polyline className="ws-line ws-stock" points={curve(stock.dmg * stock.pellets, stock.rmod, 1, 8192)} />
          {PART_KEYS.map((p, i) => (
            <polyline key={p} className={`ws-line ws-c${i + 1}`} points={curve(shot(1), me.rmod, mult[p], w.range)} />
          ))}
          {/* direct labels at the right end, spread apart so none overlap */}
          {spread([...PART_KEYS.map((p, i) => ({ key: p, y: y(at(maxD, mult[p])), cls: `ws-c${i + 1}`, text: tx(`viz.part.${p}`) })), { key: "stock", y: y(stock.dmg * stock.pellets * Math.pow(stock.rmod, maxD / 500)), cls: "", text: stock.label }], 12, T + 4, H - B).map((l) => (
            <text key={l.key} className={`ws-label${l.cls ? "" : " ws-muted"}`} x={W - R + 4} y={l.y + 3}>
              {l.cls && <tspan className={`ws-dot ${l.cls}`}>● </tspan>}
              {l.text}
            </text>
          ))}
          {hover != null && (
            <g>
              <line className="ws-cross" x1={x(hover)} x2={x(hover)} y1={T} y2={H - B} />
              {PART_KEYS.map((p, i) => (
                <circle key={p} className={`ws-mark ws-c${i + 1}`} cx={x(hover)} cy={y(at(hover, mult[p]))} r={4} />
              ))}
            </g>
          )}
        </svg>
      )}
      {hover != null && !table && (
        <p className="ws-tip" role="status">
          {tx("viz.tip", { m: Math.round(hover * M), head: Math.round(at(hover, mult.head)), chest: Math.round(at(hover, 1)), stomach: Math.round(at(hover, mult.stomach)), leg: Math.round(at(hover, mult.leg)) })}
        </p>
      )}
      <table className="ws-viz-table ws-stk">
        <caption>{tx("viz.stkCaption")}</caption>
        <thead>
          <tr>
            <th />
            {RANGES.map((d) => (
              <th key={d}>{tx("meters", { n: Math.round(d * M) })}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {(
            [
              [tx("viz.stkHead"), mult.head, true],
              [tx("viz.stkChest"), 1, false],
              [tx("viz.stkChestArmor"), 1, true],
            ] as [string, number, boolean][]
          ).map(([label, k, armor]) => (
            <tr key={label}>
              <td>{label}</td>
              {RANGES.map((d) => {
                const mine = toKill(me, k, d, armor, w.range);
                const theirs = toKill(stock, k === 1 ? 1 : 4, d, armor, 8192);
                return (
                  <td key={d} title={tx("viz.vsStock", { name: stock.label, n: Number.isFinite(theirs) ? theirs : "–" })}>
                    {Number.isFinite(mine) ? mine : "–"} <span className="ws-muted">/ {Number.isFinite(theirs) ? theirs : "–"}</span>
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
      <p className="cs-note muted">{tx("viz.stkNote", { name: stock.label })}</p>
    </div>
  );
}

// ---- the timeline: shots, bursts, reload, draw ----------------------------------------------------


/** What a held trigger (or the fastest clicking) does over `secs`: the draw first, a clip's
 *  shots at the weapon's pace (bursts with their pause), a reload, more shots. */
function events(rate: number, clip: number, reload: number, draw: number, mode: string, burst: number, secs: number): { shots: number[]; spans: { from: number; to: number; kind: "reload" | "draw" }[] } {
  const shots: number[] = [];
  const spans: { from: number; to: number; kind: "reload" | "draw" }[] = [{ from: 0, to: draw, kind: "draw" }];
  let t = draw, left = clip, inBurst = 0;
  while (t < secs && shots.length < 400) {
    if (left <= 0) {
      spans.push({ from: t, to: t + reload, kind: "reload" });
      t += reload;
      left = clip;
      inBurst = 0;
      continue;
    }
    shots.push(t);
    left--;
    if (mode === "burst") {
      inBurst++;
      if (inBurst >= burst) {
        inBurst = 0;
        t += Math.max(rate * 3, 0.25);
        continue;
      }
    }
    t += rate;
  }
  return { shots, spans };
}

export function Timeline({ w, stock, base }: { w: Weapon; stock: Stock; base: Stock }) {
  const secs = 6;
  const mine = events(w.rate, Math.max(1, w.clip), w.reload, base.draw, w.fire_mode, w.burst, secs);
  const theirs = events(stock.rate, stock.clip, stock.reload, stock.draw, stock.mode, 3, secs);
  const W = 340, L = 70, R = 8, rowH = 26;
  const x = (t: number) => L + (t / secs) * (W - L - R);
  const row = (label: string, ev: ReturnType<typeof events>, y: number, cls: string) => (
    <g>
      <text className="ws-label" x={4} y={y + 15}>
        {label}
      </text>
      {ev.spans.map((s, i) => (
        <rect key={i} className={`ws-span ws-span-${s.kind}`} x={x(s.from)} y={y + 4} width={Math.max(1, x(Math.min(s.to, secs)) - x(s.from))} height={rowH - 8} rx={3}>
          <title>{tx(`viz.span.${s.kind}`, { s: (s.to - s.from).toFixed(2) })}</title>
        </rect>
      ))}
      {ev.shots.map((t, i) => (
        <line key={i} className={`ws-tick ${cls}`} x1={x(t)} x2={x(t)} y1={y + 3} y2={y + rowH - 3}>
          <title>{tx("viz.shotAt", { n: i + 1, t: t.toFixed(2) })}</title>
        </line>
      ))}
    </g>
  );
  const dps = (s: Stock) => (s.dmg * s.pellets) / s.rate;
  return (
    <div className="ws-chart">
      <div className="ws-chart-head">
        <h5>{tx("viz.timelineTitle", { secs })}</h5>
      </div>
      <svg className="ws-svg" viewBox={`0 0 ${W} ${rowH * 2 + 22}`} role="img" aria-label={tx("viz.timelineAria", { mine: mine.shots.length, theirs: theirs.shots.length, name: stock.label, secs })}>
        {row(w.display || w.name, mine, 0, "ws-c1")}
        {row(stock.label, theirs, rowH, "ws-stock")}
        {[0, 2, 4, 6].map((t) => (
          <text key={t} className="ws-axis" x={x(t)} y={rowH * 2 + 16} textAnchor="middle">
            {t} s
          </text>
        ))}
      </svg>
      <dl className="ws-stats ws-stats-4">
        <div>
          <dt>{tx("viz.shotsIn", { secs })}</dt>
          <dd>
            {mine.shots.length} <span className="ws-muted">/ {theirs.shots.length}</span>
          </dd>
        </div>
        <div>
          <dt>{tx("viz.rpm")}</dt>
          <dd>
            {Math.round(60 / w.rate)} <span className="ws-muted">/ {Math.round(60 / stock.rate)}</span>
          </dd>
        </div>
        <div>
          <dt>{tx("viz.dps")}</dt>
          <dd>
            {Math.round((w.damage * pelletsFired(w)) / w.rate)} <span className="ws-muted">/ {Math.round(dps(stock))}</span>
          </dd>
        </div>
        <div>
          <dt>{tx("viz.reloadDraw")}</dt>
          <dd>
            {w.reload.toFixed(1)} · {base.draw.toFixed(2)} <span className="ws-muted">/ {stock.reload.toFixed(1)} · {stock.draw.toFixed(2)}</span>
          </dd>
        </div>
      </dl>
      <p className="cs-note muted">{tx("viz.timelineNote", { name: stock.label })}</p>
    </div>
  );
}

// ---- a held trigger: the climb and the recovery --------------------------------------------------

/** About how the aim climbs over a spray (the base's kick times the weapon's recoil) and comes
 *  back after the trigger is let go (the game's punch angle settles at about 10° a second). */
export function sprayClimb(w: Weapon, shots: number) {
  const kick = w.class === "sniper" ? 2.0 : w.class === "shotgun" ? 2.5 : w.class === "pistol" ? 1.2 : 0.7;
  const out: number[] = [];
  let up = 0;
  for (let i = 0; i < shots; i++) {
    out.push(up);
    up = Math.min(up + kick * w.recoil * (i < 3 ? 0.6 : 1), 12);
  }
  return { climb: out, recover: up / 10 };
}

export function SprayChart({ w, stock }: { w: Weapon; stock: Stock }) {
  const n = w.fire_mode === "auto" ? Math.min(15, Math.max(2, w.clip)) : w.fire_mode === "burst" ? Math.min(w.burst, w.clip) : Math.min(5, w.clip);
  const mine = sprayClimb(w, n);
  const theirs = sprayClimb({ ...w, class: stock.cls, recoil: 1 } as Weapon, n);
  const W = 340, H = 140, L = 34, B = 20, T = 8, R = 8;
  const maxY = Math.max(2, ...mine.climb, ...theirs.climb) * 1.15;
  const x = (i: number) => L + (i / Math.max(1, n - 1)) * (W - L - R);
  const y = (v: number) => T + (1 - v / maxY) * (H - T - B);
  const pts = (c: number[]) => c.map((v, i) => `${x(i).toFixed(1)},${y(v).toFixed(1)}`).join(" ");
  return (
    <div className="ws-chart">
      <div className="ws-chart-head">
        <h5>{tx("viz.sprayTitle", { n })}</h5>
      </div>
      <svg className="ws-svg" viewBox={`0 0 ${W} ${H}`} role="img" aria-label={tx("viz.sprayAria", { up: mine.climb[n - 1].toFixed(1), secs: mine.recover.toFixed(1) })}>
        {[0, maxY / 2, maxY].map((v) => (
          <g key={v}>
            <line className="ws-grid" x1={L} x2={W - R} y1={y(v)} y2={y(v)} />
            <text className="ws-axis" x={L - 4} y={y(v) + 3} textAnchor="end">
              {v.toFixed(0)}°
            </text>
          </g>
        ))}
        <polyline className="ws-line ws-stock" points={pts(theirs.climb)} />
        <polyline className="ws-line ws-c1" points={pts(mine.climb)} />
        {mine.climb.map((v, i) => (
          <circle key={i} className="ws-mark ws-c1" cx={x(i)} cy={y(v)} r={3}>
            <title>{tx("viz.shotClimb", { n: i + 1, deg: v.toFixed(1) })}</title>
          </circle>
        ))}
        <text className="ws-axis" x={L} y={H - 5}>
          {tx("viz.shot1")}
        </text>
        <text className="ws-axis" x={W - R} y={H - 5} textAnchor="end">
          {tx("viz.shotN", { n })}
        </text>
      </svg>
      <p className="cs-note">{tx("viz.sprayNote", { up: mine.climb[n - 1].toFixed(1), secs: mine.recover.toFixed(1), name: stock.label, theirs: theirs.climb[n - 1].toFixed(1) })}</p>
    </div>
  );
}

// ---- a projectile's flight -------------------------------------------------------------------------

export function ArcChart({ w }: { w: Weapon }) {
  const [at, setAt] = useState(1200);
  const g = 800 * w.proj_gravity;
  const v = Math.max(100, w.proj_speed);
  const maxD = 3000;
  // aimed level from 64 units up (eye height): the drop over distance
  const drop = (d: number) => 0.5 * g * Math.pow(d / v, 2);
  const floorAt = g > 0 ? v * Math.sqrt((2 * 64) / g) : Infinity;
  const W = 340, H = 150, L = 8, R = 8, T = 10;
  const groundY = H - 24;
  const eye = 64;
  const scaleY = (groundY - T) / 160;
  const x = (d: number) => L + (d / maxD) * (W - L - R);
  const y = (h: number) => groundY - h * scaleY;
  const path = useMemo(() => Array.from({ length: 41 }, (_, i) => (i / 40) * maxD).filter((d) => d <= floorAt + 1).map((d) => `${x(d).toFixed(1)},${y(Math.max(0, eye - drop(d))).toFixed(1)}`).join(" "), [w.proj_speed, w.proj_gravity]); // eslint-disable-line react-hooks/exhaustive-deps
  const land = Math.min(at, floorAt);
  const r = w.effect === "explode" ? w.effect_radius : 0;
  return (
    <div className="ws-chart">
      <div className="ws-chart-head">
        <h5>{tx("viz.arcTitle")}</h5>
      </div>
      <svg className="ws-svg" viewBox={`0 0 ${W} ${H}`} role="img" aria-label={tx("viz.arcAria", { speed: Math.round(v), secs: (land / v).toFixed(2), m: Math.round(land * M) })}>
        <line className="ws-floor" x1={L} x2={W - R} y1={groundY} y2={groundY} />
        <polyline className="ws-line ws-c2" points={path} />
        {/* the blast in true proportion (the height above is stretched to show the drop) */}
        {r > 0 && <circle className="ws-blast" cx={x(land)} cy={y(Math.max(0, eye - drop(land)))} r={Math.max(3, (r / maxD) * (W - L - R))} />}
        <circle className="ws-mark ws-c2" cx={x(land)} cy={y(Math.max(0, eye - drop(land)))} r={4} />
        {[0, 1000, 2000, 3000].map((d) => (
          <text key={d} className="ws-axis" x={x(d)} y={H - 6} textAnchor="middle">
            {tx("meters", { n: Math.round(d * M) })}
          </text>
        ))}
      </svg>
      <label className="ws-slider">
        {tx("viz.target")}
        <input type="range" min={100} max={maxD} step={50} value={at} onChange={(e) => setAt(Number(e.target.value))} aria-label={tx("viz.target")} />
        <span className="muted">{tx("meters", { n: Math.round(at * M) })}</span>
      </label>
      <dl className="ws-stats">
        <div>
          <dt>{tx("viz.flight")}</dt>
          <dd>{(land / v).toFixed(2)} s</dd>
        </div>
        <div>
          <dt>{tx("viz.drop")}</dt>
          <dd>{g > 0 ? tx("viz.dropValue", { u: Math.round(drop(land)) }) : tx("viz.noDrop")}</dd>
        </div>
        <div>
          <dt>{tx("viz.blast")}</dt>
          <dd>{r > 0 ? tx("viz.blastValue", { m: (r * M).toFixed(1), dmg: Math.round(w.effect_damage || w.damage) }) : "—"}</dd>
        </div>
      </dl>
      {Number.isFinite(floorAt) && <p className="cs-note muted">{tx("viz.landsAt", { m: Math.round(floorAt * M) })}</p>}
    </div>
  );
}

// ---- a projectile's path: bounces, sticks and splits -----------------------------------------------

const DEPTH_CLASS = ["ws-c2", "ws-c3", "ws-c4", "ws-c1"];

export function PathChart({ w, all }: { w: Weapon; all: Weapon[] }) {
  const [pitch, setPitch] = useState(10);
  const [wall, setWall] = useState(1200);
  const r = useMemo(() => projPath(w, all, pitch, wall), [w, all, pitch, wall]);
  const W = 340, H = 170, L = 8, R = 8, T = 8, B = 22;
  const maxX = wall + 60, minX = -200;
  const maxY = Math.max(200, ...r.lines.flatMap((l) => l.points.map((p) => p[1]))) * 1.05;
  const sx = (W - L - R) / (maxX - minX);
  const sy = (H - T - B) / maxY;
  const x = (u: number) => L + (u - minX) * sx;
  const y = (u: number) => H - B - u * sy;
  const count = (k: string) => r.events.filter((e) => e.kind === k).length;
  const named = ["proj_homing", "proj_return", "proj_orbit"].filter((k) => more(w, k) !== "");
  return (
    <div className="ws-chart">
      <div className="ws-chart-head">
        <h5>{tx("viz.pathTitle")}</h5>
      </div>
      <svg className="ws-svg" viewBox={`0 0 ${W} ${H}`} role="img" aria-label={tx("viz.pathAria", { bounces: count("bounce"), splits: count("split"), lines: r.lines.length })}>
        <line className="ws-floor" x1={L} x2={W - R} y1={y(0)} y2={y(0)} />
        <line className="ws-floor" x1={x(wall)} x2={x(wall)} y1={T} y2={y(0)} />
        <circle className="ws-mark ws-c1" cx={x(0)} cy={y(64)} r={3} />
        {r.lines.map((l, i) => (
          <polyline key={i} className={`ws-line ${DEPTH_CLASS[Math.min(l.depth, 3)]}`} points={l.points.map(([a, b]) => `${x(a).toFixed(1)},${y(b).toFixed(1)}`).join(" ")} />
        ))}
        {r.events.map((e, i) => (
          <circle key={i} className={`ws-ev ws-ev-${e.kind}`} cx={x(e.x)} cy={y(e.y)} r={e.kind === "split" || e.kind === "impact" ? 3.2 : 2.2}>
            <title>{tx(`viz.ev.${e.kind}`)}</title>
          </circle>
        ))}
        <text className="ws-axis" x={x(wall)} y={H - 6} textAnchor="middle">
          {tx("meters", { n: Math.round(wall * M) })}
        </text>
      </svg>
      <label className="ws-slider">
        {tx("viz.aimUp")}
        <input type="range" min={-30} max={60} step={1} value={pitch} onChange={(e) => setPitch(Number(e.target.value))} aria-label={tx("viz.aimUp")} />
        <span className="muted">{pitch}°</span>
      </label>
      <label className="ws-slider">
        {tx("viz.wallAt")}
        <input type="range" min={200} max={3000} step={50} value={wall} onChange={(e) => setWall(Number(e.target.value))} aria-label={tx("viz.wallAt")} />
        <span className="muted">{tx("meters", { n: Math.round(wall * M) })}</span>
      </label>
      <dl className="ws-stats">
        <div>
          <dt>{tx("viz.ev.bounce")}</dt>
          <dd>{count("bounce")}</dd>
        </div>
        <div>
          <dt>{tx("viz.ev.split")}</dt>
          <dd>{count("split")}</dd>
        </div>
        <div>
          <dt>{tx("viz.projectiles")}</dt>
          <dd>{r.lines.length}</dd>
        </div>
      </dl>
      <p className="cs-note muted">
        {tx("viz.pathLegend")}
        {r.capped && ` ${tx("viz.pathCapped")}`}
        {named.length > 0 && ` ${tx("viz.pathNotDrawn", { what: named.map((k) => tx(`layer.key.${k}`)).join(", ") })}`}
      </p>
    </div>
  );
}

// ---- ammo and money ----------------------------------------------------------------------------------

export function Economy({ w, stock }: { w: Weapon; stock: Stock }) {
  const clips = w.clip > 0 ? Math.ceil(w.reserve / w.clip) : 0;
  const tiles: [string, string, string][] = [
    [tx("viz.clipReserve"), `${w.clip} / ${w.reserve}`, `${stock.clip} / ${stock.reserve}`],
    [tx("viz.price"), `$${w.cost}`, `$${stock.price}`],
    [tx("viz.ammoFull"), `$${w.ammo_cost * clips}`, "—"],
    [tx("viz.killsToPay"), String(Math.ceil(w.cost / KILL_REWARD)), String(Math.ceil(stock.price / KILL_REWARD))],
  ];
  return (
    <div className="ws-chart">
      <div className="ws-chart-head">
        <h5>{tx("viz.econTitle")}</h5>
      </div>
      <dl className="ws-tiles">
        {tiles.map(([k, a, b]) => (
          <div key={k} className="ws-tile">
            <dt>{k}</dt>
            <dd>{a}</dd>
            <dd className="ws-muted">{tx("viz.vsName", { name: stock.label, v: b })}</dd>
          </div>
        ))}
      </dl>
      <p className="cs-note muted">{tx("viz.econNote", { reward: KILL_REWARD })}</p>
    </div>
  );
}
