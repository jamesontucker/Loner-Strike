// The map's saved throws: grenades people threw in a game and kept with /savethrow, for plans to use.

import { useState } from "react";
import { Empty } from "../common";
import type { Shown } from "../callouts/TopDown";
import type { Nav } from "../overlays";
import type { Vec3 } from "../viewer/coords";
import { tr, type Vars } from "../../../i18n";
import { Floor } from "./PlanMap";
import { throwsOf, type Plan, type Throw } from "./tacticsApi";
const tx = (k: string, v?: Vars) => tr(k, v, "tactics");

const COLOR: Record<string, string> = { flash: "#f6f3d2", smoke: "#c3cbd2", he: "#f0a24e" };
const point = (s: string | undefined): Vec3 | null => {
  const n = (s ?? "").split(",").map(Number);
  return n.length === 3 && n.every(Number.isFinite) ? [n[0], n[1], n[2]] : null;
};

export function Throws({ map, nav, throws, plans, placeOf, onRemove, onRename }: { map: string; nav: Nav; throws: Throw[]; plans: Plan[]; placeOf: (at: Vec3) => string; onRemove: (t: Throw, used: number) => void; onRename: (t: Throw) => void }) {
  const [sel, setSel] = useState<string | null>(null);
  const uses = (id: string) => plans.filter((p) => p.groups.some((g) => [...g.stops, ...g.post].some((s) => throwsOf(s).includes(`#${id}`)))).length;
  const overlay = (v: Shown) => {
    const x = (p: Vec3) => (p[0] - v.cx) * v.scale + v.w / 2;
    const y = (p: Vec3) => -(p[1] - v.cy) * v.scale + v.h / 2;
    // (the picked one on top)
    const list = [...throws].sort((a, b) => Number(a.opts.id === sel) - Number(b.opts.id === sel));
    return (
      <svg className="tc-over" width={v.w} height={v.h} viewBox={`0 0 ${v.w} ${v.h}`}>
        {list.map((t) => {
          const a = point(t.opts.at);
          const b = point(t.opts.land);
          if (!a) return null;
          const on = sel === t.opts.id;
          const c = COLOR[t.opts.kind] ?? "#fff";
          return (
            <g key={t.opts.id} className={`tc-thrown${on ? " on" : ""}`} opacity={sel && !on ? 0.4 : 1} onClick={() => setSel(on ? null : t.opts.id)}>
              {b && <path d={`M${x(a)} ${y(a)} Q${(x(a) + x(b)) / 2} ${Math.min(y(a), y(b)) - 30} ${x(b)} ${y(b)}`} fill="none" stroke={c} strokeWidth={on ? 3 : 2} strokeDasharray="6 5" />}
              {b && <circle cx={x(b)} cy={y(b)} r={t.opts.kind === "smoke" ? Math.max(9, 145 * v.scale) : 9} fill={c} fillOpacity={0.45} stroke={c} />}
              <circle cx={x(a)} cy={y(a)} r={6} fill="#2b3126" stroke={c} strokeWidth={3} />
              {on && <text x={x(a)} y={y(a) - 12}>{t.name}</text>}
            </g>
          );
        })}
      </svg>
    );
  };
  return (
    <div className="tools-viewer">
      <div className="tools-stage">
        <Floor map={map} nav={nav} overlay={overlay} />
      </div>
      <aside className="tools-side">
        <section className="tools-panel">
          <h3>{tx("savedThrows")} <span className="muted small-note">{throws.length || ""}</span></h3>
          {throws.length === 0 && <Empty plain text={tx("throws.none")} />}
          <ul className="tc-throws">
            {throws.map((t) => {
              const a = point(t.opts.at);
              const b = point(t.opts.land);
              const used = uses(t.opts.id);
              const how = t.opts.how && t.opts.how !== "stand" ? tx(`throws.how.${t.opts.how}`) : "";
              return (
                <li key={t.opts.id} className={sel === t.opts.id ? "on" : ""}>
                  <button type="button" className="tc-throw" aria-pressed={sel === t.opts.id} onClick={() => setSel(sel === t.opts.id ? null : t.opts.id)}>
                    <i className="tc-nade-dot" style={{ background: COLOR[t.opts.kind] }} aria-hidden="true" />
                    <span>
                      <strong>{t.name}</strong>
                      <span className="muted">{[tx(`nades.${t.opts.kind}`), a && b ? tx("throws.fromTo", { from: placeOf(a), to: placeOf(b) }) : "", how, used ? tx("throws.used", { count: used }) : ""].filter(Boolean).join(" · ")}</span>
                    </span>
                  </button>
                  <button type="button" className="btn small" aria-label={tx("throws.renameOne", { name: t.name })} onClick={() => onRename(t)}>{tx("throws.rename")}</button>
                  <button type="button" className="btn small" aria-label={tx("throws.removeOne", { name: t.name })} onClick={() => onRemove(t, used)}>{tx("remove")}</button>
                </li>
              );
            })}
          </ul>
        </section>
        <section className="tools-panel">
          <h3>{tx("throws.howTo")}</h3>
          <ol className="tc-how">
            <li>{tx("throws.step1", { map })}</li>
            <li>{tx("throws.step2")}</li>
            <li>{tx("throws.step3")}</li>
          </ol>
        </section>
      </aside>
    </div>
  );
}
