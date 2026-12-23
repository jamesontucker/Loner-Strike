// The map a plan is made on: the nav from above (callouts/TopDown.tsx), the groups' routes and
// stops over it (drag one to move it), and the bots walking it when the plan's played.

import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactNode } from "react";
import { TopDown, type Shown } from "../callouts/TopDown";
import type { Area } from "../callouts/calloutsApi";
import type { Nav } from "../overlays";
import type { Vec3 } from "../viewer/coords";
import { tr, type Vars } from "../../../i18n";
import { usePlaying, useTime, type Clock } from "./clock";
import { placeWords } from "./places";
import { botAt, throwKind, type Preview } from "./preview";
import type { NavGraph, P2 } from "./route";
import type { Site } from "./plans";
import { throwsOf, type Group, type Plan, type Throw } from "./tacticsApi";
const tx = (k: string, v?: Vars) => tr(k, v, "tactics");

export const COLORS = ["#e9c98e", "#a9d3f0", "#c3e08f", "#f2b5a0", "#d4b8f0"];
/** A stop of the plan, or a spot for after the plant. */
export type Pick = { group: number; kind: "stops" | "post"; i: number };

const PLAIN = { placeName: placeWords };
const NONE = new Set<number>();
const NO_COLOURS = new Map<string, string>();
const ALL: [number, number] = [-99999, 99999];

/** The map from above, with something drawn over it. */
export function Floor({ map, nav, overlay, onMap, placing }: { map: string; nav: Nav; overlay: (v: Shown) => ReactNode; onMap?: (x: number, y: number) => void; placing?: boolean }) {
  const areas = useMemo<Area[]>(
    () =>
      nav.areas.map((a) => ({
        id: a.id,
        x0: Math.min(a.nw[0], a.se[0]),
        y0: Math.min(a.nw[1], a.se[1]),
        x1: Math.max(a.nw[0], a.se[0]),
        y1: Math.max(a.nw[1], a.se[1]),
        z: (a.nw[2] + a.se[2] + a.neZ + a.swZ) / 4,
        place: a.place ? nav.places[a.place - 1] ?? "" : "",
      })),
    [nav],
  );
  return (
    <div className={`tools-canvas co-stage tc-floor${placing ? " tc-placing" : ""}`}>
      <TopDown areas={areas} colours={NO_COLOURS} selected={NONE} onSelect={() => {}} zRange={ALL} fitKey={map} tool="look" plain={PLAIN} overlay={overlay} onMap={onMap} />
    </div>
  );
}

const world = (v: Shown) => `translate(${v.w / 2 - v.cx * v.scale} ${v.h / 2 + v.cy * v.scale}) scale(${v.scale} ${-v.scale})`;
const at = (v: Shown, p: readonly number[]) => `translate(${(p[0] - v.cx) * v.scale + v.w / 2} ${-(p[1] - v.cy) * v.scale + v.h / 2})`;
const points = (r: P2[]) => r.map((p) => `${p[0].toFixed(0)},${p[1].toFixed(0)}`).join(" ");

export function PlanOverlay({ v, plan, nav, pv, clock, sites, saved, picked, onPick, onMove, onRemove, readOnly }: {
  v: Shown;
  plan: Plan;
  nav: NavGraph;
  pv: Preview;
  clock: Clock;
  sites: Site[];
  saved: Throw[];
  picked: Pick | null;
  onPick: (p: Pick | null) => void;
  onMove: (p: Pick, to: Vec3) => void;
  onRemove: (p: Pick) => void;
  /** a built-in plan: its stops are shown and picked, never moved or removed */
  readOnly?: boolean;
}) {
  const svg = useRef<SVGSVGElement>(null);
  // the stop being dragged, where it is now
  const [drag, setDrag] = useState<{ pick: Pick; to: Vec3 } | null>(null);
  const where = (g: number, kind: Pick["kind"], i: number): Vec3 => (drag && drag.pick.group === g && drag.pick.kind === kind && drag.pick.i === i ? drag.to : plan.groups[g][kind][i].at);

  const grab = (e: PointerEvent<SVGGElement>, pick: Pick) => {
    if (e.button !== 0) return;
    e.stopPropagation();
    clock.pause();
    if (readOnly) return onPick(pick);
    const el = e.currentTarget;
    el.setPointerCapture(e.pointerId);
    const from = { x: e.clientX, y: e.clientY };
    let to = plan.groups[pick.group][pick.kind][pick.i].at;
    let moved = false;
    let frame = 0;
    const move = (m: globalThis.PointerEvent) => {
      if (!moved && Math.hypot(m.clientX - from.x, m.clientY - from.y) < 4) return;
      moved = true;
      const box = svg.current?.getBoundingClientRect();
      if (!box) return;
      const k = v.w / box.width;
      const x = ((m.clientX - box.left) * k - v.w / 2) / v.scale + v.cx;
      const y = -(((m.clientY - box.top) * k - v.h / 2) / v.scale) + v.cy;
      to = nav.snap(x, y, to[2]);
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => setDrag({ pick, to }));
    };
    const end = (u: globalThis.PointerEvent) => {
      cancelAnimationFrame(frame);
      el.removeEventListener("pointermove", move);
      el.removeEventListener("pointerup", end);
      el.removeEventListener("pointercancel", end);
      setDrag(null);
      if (moved && u.type === "pointerup") onMove(pick, to);
      onPick(pick);
    };
    el.addEventListener("pointermove", move);
    el.addEventListener("pointerup", end);
    el.addEventListener("pointercancel", end);
  };
  const key = (e: KeyboardEvent, pick: Pick) => {
    const d = readOnly ? undefined : { ArrowLeft: [-32, 0], ArrowRight: [32, 0], ArrowUp: [0, 32], ArrowDown: [0, -32] }[e.key];
    if (d) {
      e.preventDefault();
      const p = plan.groups[pick.group][pick.kind][pick.i].at;
      onMove(pick, nav.snap(p[0] + d[0], p[1] + d[1], p[2]));
    } else if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      onPick(pick);
    } else if (!readOnly && (e.key === "Delete" || e.key === "Backspace")) {
      e.preventDefault();
      onRemove(pick);
    }
  };

  const isPicked = (g: number, kind: Pick["kind"], i: number) => picked?.group === g && picked.kind === kind && picked.i === i;
  return (
    <svg ref={svg} className={`tc-over${readOnly ? " locked" : ""}`} width={v.w} height={v.h} viewBox={`0 0 ${v.w} ${v.h}`}>
      <g transform={world(v)}>
        {plan.groups.map((g, gi) => (
          <GroupLines key={gi} g={g} gi={gi} nav={nav} drag={drag?.pick.group === gi && drag.pick.kind === "stops" ? { i: drag.pick.i, to: drag.to } : null} />
        ))}
        <Effects pv={pv} clock={clock} />
      </g>
      {sites.map((s) => s.id && (
        <g key={s.id} className="tc-site" transform={at(v, s.at)} aria-hidden="true">
          <rect x={-11} y={-11} width={22} height={22} rx={3} />
          <text y={6}>{s.id}</text>
        </g>
      ))}
      {plan.groups.map((g, gi) => (
        <g key={gi} style={{ color: COLORS[gi % COLORS.length] }}>
          {g.post.map((_, i) => {
            const pick: Pick = { group: gi, kind: "post", i };
            return (
              <g key={`p${i}`} className="tc-stop" data-post={`${gi}-${i}`} transform={at(v, where(gi, "post", i))} tabIndex={0} role="button" aria-label={tx("postSpotOf", { n: i + 1, group: g.name })} aria-pressed={isPicked(gi, "post", i)} onPointerDown={(e) => grab(e, pick)} onKeyDown={(e) => key(e, pick)}>
                <rect className="tc-dot" x={-8} y={-8} width={16} height={16} transform="rotate(45)" />
                <text y={4.5} fontSize={12}>{i + 1}</text>
              </g>
            );
          })}
          {g.stops.map((s, i) => {
            const pick: Pick = { group: gi, kind: "stops", i };
            const kinds = throwsOf(s).map((t) => throwKind(t, saved));
            return (
              <g key={i} className="tc-stop" data-stop={`${gi}-${i}`} transform={at(v, where(gi, "stops", i))} tabIndex={0} role="button" aria-label={i ? tx("stopOf", { n: i, group: g.name }) : tx("startOf", { group: g.name })} aria-pressed={isPicked(gi, "stops", i)} onPointerDown={(e) => grab(e, pick)} onKeyDown={(e) => key(e, pick)}>
                {i > 0 && s.opts.do === "wait" && <circle className="tc-wait" r={16} />}
                {i > 0 && s.opts.do === "hold" && <rect className="tc-hold" x={-15} y={-15} width={30} height={30} rx={3} />}
                <circle className="tc-dot" r={i ? 11 : 9} />
                <text y={i ? 5 : 4.5} fontSize={i ? 14 : 11}>{i ? i : "S"}</text>
                {kinds.map((k, n) => k && <circle key={n} className={`tc-nade ${k}`} cx={11 + n * 9} cy={-11} r={4.5} />)}
              </g>
            );
          })}
        </g>
      ))}
      <Bots v={v} plan={plan} pv={pv} clock={clock} />
    </svg>
  );
}

/** A group's way through its stops. Only the legs beside a stop being dragged are worked out again. */
function GroupLines({ g, gi, nav, drag }: { g: Group; gi: number; nav: NavGraph; drag: { i: number; to: Vec3 } | null }) {
  const out: ReactNode[] = [];
  for (let k = 1; k < g.stops.length; k++) {
    const moving = drag && (drag.i === k || drag.i === k - 1);
    const a = drag?.i === k - 1 ? drag.to : g.stops[k - 1].at;
    const b = drag?.i === k ? drag.to : g.stops[k].at;
    const r = nav.route(a, b, undefined, !moving);
    out.push(<polyline key={k} points={points(r.pts)} className={`tc-line${r.broken ? " broken" : ""}${gi ? " other" : ""}`} stroke={r.broken ? undefined : COLORS[gi % COLORS.length]} vectorEffect="non-scaling-stroke" />);
  }
  return <>{out}</>;
}

const SMOKE = 18;
function Effects({ pv, clock }: { pv: Preview; clock: Clock }) {
  const t = useTime(clock);
  return (
    <>
      {pv.fx.map((f, i) => {
        const d = t - f.t;
        if (d < 0) return null;
        if (d < 1) return <circle key={i} cx={f.from[0] + (f.to[0] - f.from[0]) * d} cy={f.from[1] + (f.to[1] - f.from[1]) * d + Math.sin(d * Math.PI) * 200} r={38} fill="#fff" />;
        if (f.kind === "smoke") return d < SMOKE ? <circle key={i} cx={f.to[0]} cy={f.to[1]} r={190} fill="#e4e7e1" opacity={0.62} /> : null;
        if (d > 1.9) return null;
        return <circle key={i} cx={f.to[0]} cy={f.to[1]} r={f.kind === "he" ? 210 : 240} fill={f.kind === "he" ? "#f0a24e" : "#fff"} opacity={(0.85 * (1.9 - d)) / 0.9} />;
      })}
    </>
  );
}

function Bots({ v, plan, pv, clock }: { v: Shown; plan: Plan; pv: Preview; clock: Clock }) {
  const t = useTime(clock);
  // (before it's played, the stops are what there is to see)
  if (t <= 0 && !clock.playing) return null;
  const r = Math.max(5, Math.min(11, 46 * v.scale));
  return (
    <g className="tc-bots" aria-hidden="true">
      {plan.groups.flatMap((g, gi) =>
        pv.legs[gi] ? Array.from({ length: Math.min(16, g.count) }, (_, j) => <circle key={`${gi}-${j}`} transform={at(v, botAt(pv, plan, gi, j, t))} r={r} fill={COLORS[gi % COLORS.length]} />) : [],
      )}
    </g>
  );
}

const time = (t: number) => `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2, "0")}`;

/** Play, the timeline (what happens when), and what the bots are up to. */
export function PlayBar({ plan, pv, clock }: { plan: Plan; pv: Preview; clock: Clock }) {
  const t = useTime(clock);
  const playing = usePlaying(clock);
  useEffect(() => {
    clock.end = pv.end;
    if (clock.t > pv.end) clock.seek(pv.end);
  }, [pv, clock]);
  const say = (m: Preview["marks"][number]) => tx(`log.${m.kind}`, { group: plan.groups[m.group]?.name || tx("groupN", { n: m.group + 1 }) });
  const marks = pv.marks.filter((m) => m.t <= t);
  // (the last thing, and the one right before it: "Everyone's ready" and the flash come together)
  const now = marks.slice(-2).filter((m, _, l) => l[l.length - 1].t - m.t < 3);
  const words = t <= 0 ? tx("mapHint") : now.length ? now.map(say).join("  ·  ") : tx("log.running", { plan: plan.name });
  return (
    <div className="tc-play">
      <button type="button" className="btn primary" onClick={() => (playing ? clock.pause() : clock.play())}>
        {playing ? tx("pause") : t > 0 && t < pv.end - 0.2 ? tx("keepPlaying") : t > 0 ? tx("playAgain") : tx("playPlan")}
      </button>
      <div className="tools-scrub">
        <div className="tools-ticks" aria-hidden="true">
          {pv.marks.map((m, i) => (
            <i key={i} className={`tc-tick ${m.kind}`} style={{ left: `${(m.t / pv.end) * 100}%` }} title={say(m)} />
          ))}
        </div>
        <input type="range" min={0} max={pv.end} step={0.1} value={t} aria-label={tx("timeline")} aria-valuetext={time(t)} onChange={(e) => clock.seek(Number(e.target.value))} />
      </div>
      <span className="tc-clock">{time(t)}</span>
      <span className="tc-say" aria-live="polite">{words}</span>
    </div>
  );
}
