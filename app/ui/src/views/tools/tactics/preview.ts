// A plan worked out in time, as the bots carry it out (docs/notes/Tactics.md, and the brain's
// Meetings and WaitOver): walks, meetings, holds, and throws. A flash or HE at a meeting goes when
// everyone's there; any other throw on arrival.

import { along, type NavGraph, type P2, type Route } from "./route";
import { isMeeting, throwsOf, type Plan, type Stop, type Throw } from "./tacticsApi";

const RUN = 230;
const KNIFE = 250;
const WALK = 120;
/** seconds between two bots of a group */
const APART = 0.4;

type Leg = { r: Route; from: number; to: number; speed: number };
export type Fx = { kind: "flash" | "smoke" | "he"; from: P2; to: P2; t: number; group: number };
export type Mark = { t: number; kind: "ready" | "flash" | "smoke" | "he" | "hold"; group: number; stop: number };
export type Preview = { legs: Leg[][]; fx: Fx[]; marks: Mark[]; end: number };

const vec = (s: string | undefined) => (s ?? "").split(",").map(Number);
export const throwKind = (token: string, saved: Throw[]): Fx["kind"] | null => {
  const k = token.startsWith("#") ? saved.find((t) => t.opts.id === token.slice(1))?.opts.kind : token;
  return k === "flash" || k === "smoke" || k === "he" ? k : null;
};

export function preview(plan: Plan, nav: NavGraph, saved: Throw[]): Preview {
  const fx: Fx[] = [];
  const marks: Mark[] = [];
  const gs = plan.groups.map((g, gi) => {
    const speed = g.opts.move === "walk" ? WALK : g.opts.knife === "1" ? KNIFE : RUN;
    let m = 0;
    // (the last stop's wait is none)
    const meet = g.stops.map((s, i) => (i > 0 && i < g.stops.length - 1 && isMeeting(s) ? m++ : -1));
    return { g, gi, speed, meet, legs: [] as Leg[], t: 0, i: 1, at: -1, forGroup: -1, done: false, pending: [] as Fx[] };
  });
  type G = (typeof gs)[number];

  const throwsAt = (o: G, s: Stop, k: number, meeting: boolean) => {
    if (s.opts.on === "contact") return;
    let late = 0;
    for (const token of throwsOf(s)) {
      const kind = throwKind(token, saved);
      if (!kind) continue;
      const own = token.startsWith("#") ? saved.find((t) => t.opts.id === token.slice(1)) : undefined;
      const at = vec(own?.opts.at);
      const land = vec(own?.opts.land);
      const ok = own && at.length === 3 && land.length === 3 && [...at, ...land].every(Number.isFinite);
      const f: Fx = { kind, from: ok ? [at[0], at[1]] : [s.at[0], s.at[1]], to: ok ? [land[0], land[1]] : aim(o, k), t: o.t + 0.5 + late * 0.6, group: o.gi };
      late++;
      if (meeting && kind !== "smoke") o.pending.push(f);
      else {
        fx.push(f);
        marks.push({ t: f.t, kind, group: o.gi, stop: k });
        o.t = Math.max(o.t, f.t + 0.8);
      }
    }
  };
  // a plain grenade goes the way they're headed
  const aim = (o: G, k: number): P2 => {
    const { stops } = o.g;
    if (k + 1 < stops.length) {
      const r = nav.route(stops[k].at, stops[k + 1].at);
      return along(r.pts, Math.min(r.len * 0.55, 850));
    }
    const yaw = Number(stops[k].opts.yaw);
    let a = (yaw * Math.PI) / 180;
    if (stops[k].opts.yaw === undefined || !Number.isFinite(yaw)) {
      const r = k > 0 ? nav.route(stops[k - 1].at, stops[k].at).pts : [];
      const p = r[r.length - 2] ?? [stops[k].at[0] - 1, stops[k].at[1]];
      a = Math.atan2(stops[k].at[1] - p[1], stops[k].at[0] - p[0]);
    }
    const to = nav.snap(stops[k].at[0] + Math.cos(a) * 600, stops[k].at[1] + Math.sin(a) * 600);
    return [to[0], to[1]];
  };

  // as far as a group gets on its own: to a meeting, a wait for another group, or the end
  const go = (o: G) => {
    const { stops } = o.g;
    while (o.i < stops.length) {
      const k = o.i++;
      const s = stops[k];
      const r = nav.route(stops[k - 1].at, s.at);
      o.legs.push({ r, from: o.t, to: o.t + r.len / o.speed, speed: o.speed });
      o.t += r.len / o.speed;
      throwsAt(o, s, k, o.meet[k] >= 0);
      if (k === stops.length - 1) {
        if (s.opts.do === "hold") marks.push({ t: o.t, kind: "hold", group: o.gi, stop: k });
        break;
      }
      if (o.meet[k] >= 0) {
        o.at = k;
        return;
      }
      const secs = Number(s.opts.for) || 0;
      const until = Number(s.opts.until) || 0;
      if (s.opts.do === "wait") {
        if (secs > 0 || until > 0) o.t = Math.min(secs > 0 ? o.t + secs : Infinity, until > 0 ? Math.max(o.t, until) : Infinity);
        else if (s.opts.group) {
          const other = Number(s.opts.group) - 1;
          if (other !== o.gi && gs[other]) {
            o.forGroup = other;
            return;
          }
        }
      } else if (s.opts.do === "hold") {
        marks.push({ t: o.t, kind: "hold", group: o.gi, stop: k });
        // (as long as it says, 15 s, or till its time in the round, whichever comes first)
        o.t = Math.min(o.t + (secs > 0 ? secs : 15), until > 0 ? Math.max(o.t, until) : Infinity);
      }
    }
    o.done = true;
  };

  gs.forEach(go);
  let met = 0;
  for (let guard = 0; guard < 64 && gs.some((o) => !o.done); guard++) {
    // a wait for one group ends when that one's at rest (25 s at most)
    const w = gs.find((o) => o.forGroup >= 0 && gs[o.forGroup].forGroup < 0) ?? (gs.every((o) => o.done || o.forGroup >= 0) ? gs.find((o) => o.forGroup >= 0) : undefined);
    if (w) {
      const other = gs[w.forGroup];
      w.t += other.forGroup >= 0 ? 25 : Math.min(25, Math.max(0, other.t - w.t));
      w.forGroup = -1;
      go(w);
      continue;
    }
    const here = gs.filter((o) => !o.done && o.at >= 0 && o.meet[o.at] <= met);
    if (!here.length) {
      met++;
      continue;
    }
    // everyone, or after the furthest one's walk and five seconds
    const tail = (o: G) => o.t + Math.min(4, o.g.count - 1) * APART;
    const first = Math.min(...here.map((o) => o.t));
    const last = Math.max(...here.map(tail));
    const far = Math.max(0, ...here.map((o) => (o.t - first) * o.speed * 0.8));
    const ready = Math.min(last, first + Math.max(6, Math.min(30, (far * 1.5) / 220 + 5)));
    if (here.length > 1 || here.some((o) => o.pending.length)) marks.push({ t: ready, kind: "ready", group: here[0].gi, stop: here[0].at });
    for (const o of here) {
      o.t = Math.max(o.t, ready);
      const k = o.at;
      o.at = -1;
      for (const f of o.pending.splice(0)) {
        f.t = o.t + 0.4;
        o.t = f.t + 0.9;
        fx.push(f);
        marks.push({ t: f.t, kind: f.kind, group: o.gi, stop: k });
      }
      go(o);
    }
    met++;
  }
  marks.sort((a, b) => a.t - b.t);
  const lastFx = fx.reduce((m, f) => Math.max(m, f.t + 3), 0);
  return { legs: gs.map((o) => o.legs), fx, marks, end: Math.max(6, lastFx, ...gs.map((o) => o.t + o.g.count * APART)) + 2 };
}

const RING: P2[] = [[0, 0], [52, 22], [-44, 40], [30, -56], [-52, -34], [78, -30], [-8, 74], [-84, 10]];

/** Where bot `j` of a group is at a time. */
export function botAt(pv: Preview, plan: Plan, gi: number, j: number, t: number): P2 {
  const legs = pv.legs[gi];
  const tt = t - j * APART;
  let p: P2 = [plan.groups[gi].stops[0].at[0], plan.groups[gi].stops[0].at[1]];
  for (const l of legs ?? []) {
    if (tt < l.from) break;
    p = along(l.r.pts, Math.min(l.r.len, (tt - l.from) * l.speed));
  }
  const o = RING[j % RING.length];
  return [p[0] + o[0], p[1] + o[1]];
}
