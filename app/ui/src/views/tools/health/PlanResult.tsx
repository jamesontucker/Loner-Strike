// The simulation report's plans part (Tactics): who won, whether the plans came together, and where
// they fell apart, on the map.

import type { Shown } from "../callouts/TopDown";
import { Floor } from "../tactics/PlanMap";
import { placeWords } from "../tactics/places";
import { useNavData } from "../toolsApi";
import type { PlanReport, PlanSide } from "./healthApi";
import { tally } from "./planTest";
import "../callouts/callouts.css";
import "../tactics/tactics.css";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "health");
const name = (p: string) => (p === "none" ? tx("plans.none") : p === "book" ? tx("plans.book") : p);
const REASONS = ["half down", "bomb dropped", "time short", "deadline"];
const reason = (d: string) => (REASONS.includes(d) ? tx(`plans.why.${d.replace(" ", "_")}`) : d);

export function PlanResult({ map, r }: { map: string; r: PlanReport }) {
  const n = r.rounds.length;
  const t = r.rounds.filter((x) => x.winner === "t").length;
  const ct = r.rounds.filter((x) => x.winner === "ct").length;
  const sides = (["t", "ct"] as const).map((side) => ({ side, plan: r[side], ...tally(r, side) }));
  const spots = sides.flatMap((s) => s.spots.map((x) => ({ side: s.side, x }))).filter((s): s is { side: "t" | "ct"; x: PlanSide & { drop_spot: [number, number, number] } } => !!s.x.drop_spot);
  return (
    <div className="panel plan-result">
      <h3>{tx("plans.title")}</h3>
      {n === 0 ? (
        <p className="muted">{tx("plans.noRounds")}</p>
      ) : (
        <>
          <div className="sim-sides" role="img" aria-label={tx("terroristsWonRoundsCts", { count: t, ct })}>
            <span className="sim-side t" style={{ flexGrow: Math.max(t, 0.001) }}>{t > 0 && `T ${t}`}</span>
            <span className="sim-side ct" style={{ flexGrow: Math.max(ct, 0.001) }}>{ct > 0 && `CT ${ct}`}</span>
          </div>
          {n < r.asked && <p className="muted">{tx("plans.fewer", { count: n, asked: r.asked })}</p>}
          <div className="plan-sides">
            {sides.map((s) => (
              <section key={s.side} data-side={s.side}>
                <h4>{`${s.side.toUpperCase()}: ${name(s.plan)}`}</h4>
                <ul>
                  <li>{tx("plans.won", { won: s.side === "t" ? t : ct, count: n, pct: Math.round((100 * (s.side === "t" ? t : ct)) / n) })}</li>
                  {s.plan !== "none" && s.played < n && <li>{tx("plans.ran", { ran: s.played, count: n })}</li>}
                  {s.played > 0 && s.synced > 0 && <li>{tx("plans.synced", { synced: s.synced, count: s.played })}</li>}
                  {s.throws + s.missed > 0 && <li>{tx("plans.throws", { done: s.throws, count: s.throws + s.missed })}</li>}
                  {s.played > 0 && <li>{s.broke ? tx("plans.broke", { broke: s.broke, count: s.played, why: s.why.map(([w, k]) => `${reason(w)} ${k}`).join(", ") }) : tx("plans.held")}</li>}
                </ul>
              </section>
            ))}
          </div>
          {spots.length > 0 && <Where map={map} spots={spots} />}
        </>
      )}
    </div>
  );
}

function Where({ map, spots }: { map: string; spots: { side: "t" | "ct"; x: PlanSide & { drop_spot: [number, number, number] } }[] }) {
  const nav = useNavData(map, true);
  const places = new Map<string, number>();
  for (const s of spots) if (s.x.place) places.set(s.x.place, (places.get(s.x.place) ?? 0) + 1);
  const overlay = (v: Shown) => (
    <svg className="tc-over" width={v.w} height={v.h} viewBox={`0 0 ${v.w} ${v.h}`}>
      {spots.map((s, i) => (
        <circle key={i} className={`plan-spot ${s.side}`} cx={(s.x.drop_spot[0] - v.cx) * v.scale + v.w / 2} cy={-(s.x.drop_spot[1] - v.cy) * v.scale + v.h / 2} r={9}>
          <title>{[s.x.plan, reason(s.x.drop ?? "")].join(": ")}</title>
        </circle>
      ))}
    </svg>
  );
  return (
    <>
      <h4>{tx("plans.where")}</h4>
      {places.size > 0 && <p className="muted">{[...places].sort((a, b) => b[1] - a[1]).slice(0, 5).map(([p, k]) => `${placeWords(p)} (${k})`).join(", ")}</p>}
      {nav.data && <div className="plan-map"><Floor map={map} nav={nav.data} overlay={overlay} /></div>}
    </>
  );
}
