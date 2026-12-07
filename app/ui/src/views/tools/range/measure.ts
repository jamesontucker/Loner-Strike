// The range's measurements, as lines and words to draw: worked out with the range's own simulation (a
// shot or a power is played through once, unseen), so what's drawn is what happens. stage.ts draws it.

import { sprayClimb } from "../weapons/sprayClimb";
import { AREAS, shotsAPull } from "../weapons/shots";
import { num } from "../weapons/projPath";
import { damageAt, HIT_MULT, more, type Weapon } from "../weapons/weaponsApi";
import type { Layer } from "./layers";
import { parseBehaviors } from "./rules";
import { add, len, RangeSim, sub, type Act, type Actor, type Setup, type V3 } from "./sim";

/** a line through points; `who`: it goes along with that player (points from the feet) */
export type Mark = { pts: V3[]; color: number; faint?: boolean; who?: number };
export type Say = { at: V3; text: string; color: number; who?: number; /** to the left of it */ left?: boolean };
export type Words = (key: string, vars?: Record<string, string | number>) => string;

export const COLORS: Partial<Record<Layer, number>> = { reach: 0xf2efdc, cones: 0xffe08a, flight: 0x86d8ff, areas: 0xffae5c, bodies: 0xff8f7a, forces: 0xa6ec86 };
/** game units, in meters */
export const meters = (u: number) => String(Math.round(u * 0.254) / 10);
const n1 = (v: number) => String(Math.round(v * 10) / 10);
const n2 = (v: number) => String(Math.round(v * 100) / 100);
const ring = (at: V3, r: number): V3[] => Array.from({ length: 49 }, (_, i) => [at[0] + Math.cos((i / 24) * Math.PI) * r, at[1] + Math.sin((i / 24) * Math.PI) * r, at[2]] as V3);

export type Trial = { flights: { w: Weapon; pts: V3[]; secs: number; child: boolean; stopped: boolean }[]; bounces: V3[]; blasts: { at: V3; r: number }[]; me: V3[]; target: V3[] };
/** One thing pressed, played through: where everything went. */
export function trial(setup: Setup, act: Act, secs = 6): Trial {
  // (a single shot of it, with nobody walking about)
  const w = setup.w && { ...setup.w, fire_mode: "semi", clip: Math.max(setup.w.clip, 10) };
  const s = new RangeSim({ ...setup, w, all: setup.all.map((x) => (w && x.name === w.name ? w : x)), target: setup.cls ? setup.target : "still" });
  const out: Trial = { flights: [], bounces: [], blasts: [], me: [[...s.me.pos]], target: [[...s.target.pos]] };
  const seen = new Map<number, { p: RangeSim["projs"][number]; f: Trial["flights"][number]; done: boolean }>();
  const look = () => {
    for (const p of s.projs) if (!seen.has(p.id)) {
      const f = { w: p.w, pts: [[...p.pos]] as V3[], secs: 0, child: p.depth > 0, stopped: false };
      seen.set(p.id, { p, f, done: false });
      out.flights.push(f);
    }
    for (const x of seen.values()) {
      if (x.done) continue;
      x.f.secs = s.t - x.p.born;
      if (x.p.stopped) x.f.stopped = true;
      if (!x.p.stopped || x.p.gone) x.f.pts.push([...x.p.pos]);
      if (x.p.gone) x.done = true;
    }
    for (const e of s.out.splice(0)) {
      if (e.t === "said" && e.key === "bounce") out.bounces.push(e.at);
      else if (e.t === "blast") out.blasts.push({ at: e.at, r: e.r });
    }
  };
  s.act(act);
  for (let t = 0; t < secs; t += 0.02) {
    look();
    // (put back where it started: that's over)
    const was = out.me[out.me.length - 1];
    if (t > 0.4 && len(sub(s.me.pos, was)) > 50 && len(sub(s.me.pos, s.me.home)) < 1) break;
    out.me.push([...s.me.pos]);
    if (s.target.hp > 0) out.target.push([...s.target.pos]);
    if (t > 0.3 && !s.busy && !s.projs.length) break;
    s.advance(0.02);
  }
  look();
  return out;
}

/** The measurements that are on. */
export function measure(s: RangeSim, on: (l: Layer) => boolean, tx: Words): { marks: Mark[]; says: Say[] } {
  const marks: Mark[] = [], says: Say[] = [];
  const { setup } = s, w = setup.w, cls = setup.cls, item = !!s.item;
  const draw = (l: Layer, pts: V3[], x: Partial<Mark> = {}) => marks.push({ pts, color: COLORS[l] ?? 0xffffff, ...x });
  const say = (l: Layer, at: V3, text: string, x: Partial<Say> = {}) => says.push({ at, text, color: COLORS[l] ?? 0xffffff, ...x });
  const acts = (w ? Object.entries(w.more ?? {}).filter(([k]) => k.startsWith("on_")).map(([, v]) => v) : [...(cls?.abilities.map((a) => a.behaviors) ?? []), ...Object.values(cls?.triggers ?? {})]).flatMap((l) => parseBehaviors(l));
  const bullets = w && !item && w.projectile === "none" && !(num(w, "cone_area", 0) > 0);
  const shot = w && !item && (on("flight") || on("areas")) && (w.projectile !== "none" || w.effect === "explode" || acts.some((b) => b.kind === "explode" || b.kind === "damage")) ? trial(setup, "fire") : null;

  if (on("reach")) {
    // a ruler on the floor beside the way to the target
    const y = -48, far = item ? 0 : setup.dist, from = item ? s.me.home[0] : 0;
    draw("reach", [[from, y, 1], [far, y, 1]]);
    const step = 39.37 * (Math.abs(far - from) > 900 ? 5 : 1);
    for (let x = from; Math.abs(x - from) <= Math.abs(far - from) + 0.1; x += step) draw("reach", [[x, y - 5, 1], [x, y + 5, 1]], { faint: true });
    draw("reach", [[far, y - 12, 1], [far, y + 12, 1]]);
    const d = Math.abs(far - from);
    say("reach", [far, y - 12, 1], tx("dist", { m: meters(d), u: Math.round(d) }));
    if (w && bullets) {
      say("reach", [far, y, 12], tx("damageHere", { n: Math.round(d > w.range ? 0 : damageAt(w, d)) }));
      // where a bullet has lost a quarter and half of it
      if (w.range_mod < 1) for (const k of [0.75, 0.5]) {
        const x = (500 * Math.log(k)) / Math.log(w.range_mod);
        if (x >= Math.min(far, w.range) - 20 || x < 20) continue;
        draw("reach", [[x, y, 1], [x, y, 40]]);
        say("reach", [x, y, 40], tx("damageBand", { n: Math.round(w.damage * k), m: meters(x) }));
      }
    }
    const reach = w && !item ? (num(w, "cone_area", 0) > 0 ? num(w, "cone_range", 300) : bullets ? w.range : 0) : 0;
    if (reach > 0 && reach < s.wall) {
      draw("reach", [[reach, y, 0], [reach, y, 60]]);
      draw("reach", [[reach, y, 60], [reach, -y, 60], [reach, -y, 0]], { faint: true });
      say("reach", [reach, y, 60], tx("maxReach", { m: meters(reach) }));
    }
  }

  if (on("cones") && w && !item) {
    const eye = s.eye(), to = s.aimAt(), l = len(sub(to, eye)), f = sub(to, eye).map((v) => v / (l || 1)) as V3;
    const h = Math.hypot(f[0], f[1]) || 1, right: V3 = [f[1] / h, -f[0] / h, 0], up: V3 = [-f[2] * (f[0] / h), -f[2] * (f[1] / h), h];
    const cone = (deg: number, far: number, text: string) => {
      const r = Math.tan((Math.min(deg, 80) * Math.PI) / 180) * far, at = add(eye, f, far);
      const round = Array.from({ length: 49 }, (_, i) => add(add(at, right, Math.cos((i / 24) * Math.PI) * r), up, Math.sin((i / 24) * Math.PI) * r));
      draw("cones", round);
      for (const i of [0, 12, 24, 36]) draw("cones", [eye, round[i]], { faint: true });
      say("cones", round[12], text);
    };
    const flame = num(w, "cone_area", 0);
    if (flame > 0) cone(flame, num(w, "cone_range", 300), tx("flame", { deg: n1(flame * 2), m: meters(num(w, "cone_range", 300)) }));
    else if (s.spreadNow() > 0) cone(s.spreadNow(), l, tx("spread", { deg: n2(s.spreadNow()), m: meters(2 * Math.tan((Math.min(s.spreadNow(), 80) * Math.PI) / 180) * l) }));
    const n = shotsAPull(w), climb = sprayClimb(w, 15).climb[Math.min(n, 15) - 1] ?? 0;
    if (w.recoil > 0 && climb > 0.1) {
      const a = Math.asin(f[2]) + (climb * Math.PI) / 180, at = add(eye, [(f[0] / h) * Math.cos(a), (f[1] / h) * Math.cos(a), Math.sin(a)], l);
      draw("cones", [eye, at]);
      say("cones", at, tx(n === 1 ? "kickOne" : "kick", { n, deg: n1(climb) }));
    }
  }

  if (on("flight") && shot) {
    for (const x of shot.flights.slice(0, 16)) draw("flight", x.pts, { faint: x.child });
    const x = shot.flights.find((x) => !x.child);
    if (x) {
      const end = x.pts[x.pts.length - 1], flat = Math.hypot(end[0] - x.pts[0][0], end[1] - x.pts[0][1]);
      const boom = shot.blasts.some((b) => len(sub(b.at, end)) < 40);
      say("flight", end, tx(boom ? "goesOff" : x.stopped ? "rests" : "hits", { secs: n2(x.secs), m: meters(flat) }));
      if (x.pts.length > 4) say("flight", x.pts[Math.floor(x.pts.length / 4)], tx("speed", { n: Math.round(x.w.proj_speed) }));
      if (shot.flights.some((y) => y.child)) say("flight", add(end, [0, 0, 24]), tx("splits", { n: shot.flights.filter((y) => y.child).length }));
    }
    shot.bounces.slice(0, 6).forEach((b, i) => {
      draw("flight", ring(b, 5));
      say("flight", b, tx("bounce", { n: i + 1 }));
    });
  }

  if (on("areas")) {
    const most = !w ? 0 : w.effect === "explode" ? (w.effect_damage > 0 ? w.effect_damage : w.damage) : (acts.find((b) => b.kind === "explode")?.b ?? 0);
    for (const [i, b] of (shot?.blasts.slice(0, 4) ?? []).entries()) {
      const at: V3 = [b.at[0], b.at[1], 2];
      // (the damage falls evenly from the middle to the edge: half of it, halfway)
      draw("areas", ring(at, b.r));
      draw("areas", ring(at, b.r / 2), { faint: true });
      if (i) continue;
      say("areas", at, tx("damage", { n: Math.round(most) }));
      say("areas", [at[0], at[1] - b.r / 2, 2], tx("damage", { n: Math.round(most / 2) }));
      say("areas", [at[0], at[1] - b.r, 2], tx("edge", { m: meters(b.r) }));
    }
    const mine = w ? num(w, "proj_mine", 0) || (acts.find((b) => b.kind === "mine")?.a ?? 0) : 0;
    const rest = shot?.flights.find((x) => x.stopped);
    if (mine > 0 && rest) {
      const p = rest.pts[rest.pts.length - 1];
      draw("areas", ring([p[0], p[1], 3], mine));
      say("areas", [p[0] + mine, p[1], 3], tx("mine", { m: meters(mine) }));
    }
    for (const b of acts) {
      const r = b.kind === "aura" ? b.c : b.kind === "scream" ? b.a : cls && b.kind === "explode" ? b.a : 0;
      if (r <= 0) continue;
      draw("areas", ring([0, 0, 2], r), { who: s.me.id });
      say("areas", [0, -r, 2], tx(`area.${b.kind}`, { m: meters(r) }), { who: s.me.id });
    }
    if (w && num(w, "chain", 0) > 0) {
      const range = num(w, "chain_range", 300), keep = num(w, "chain_keep", 0.7), done = new Set([s.target.id]);
      let last: Actor = s.target;
      for (let i = 1; i <= num(w, "chain", 0); i++) {
        const next = s.actors.filter((a) => a.team === "theirs" && !done.has(a.id)).map((a) => ({ a, d: len(sub(a.pos, last.pos)) })).filter((x) => x.d < range).sort((a, b) => a.d - b.d)[0];
        if (!next) break;
        done.add(next.a.id);
        draw("areas", [add(last.pos, [0, 0, 40]), add(next.a.pos, [0, 0, 40])]);
        say("areas", add(next.a.pos, [0, 0, 40]), tx("chain", { n: i, pct: Math.round(100 * Math.pow(keep, i)) }));
        last = next.a;
      }
      draw("areas", ring(add(s.target.pos, [0, 0, 2]), range), { faint: true });
    }
  }

  if (on("bodies") && !item) {
    const box = (x: number, y: number, z0: number, z1: number, who: number, color: number, faint = false) => {
      const c = (z: number): V3[] => [[x, y, z], [-x, y, z], [-x, -y, z], [x, -y, z], [x, y, z]];
      marks.push({ pts: c(z0), color, who, faint }, { pts: c(z1), color, who, faint });
      for (const i of [0, 1, 2, 3]) marks.push({ pts: [c(z0)[i], c(z1)[i]], color, who, faint });
    };
    const a = cls ? s.me : s.target, tall = s.low(a) ? 0.65 : 1;
    // the box nobody else can walk into
    box(16, 16, 0, s.low(a) ? 36 : 72, a.id, 0xd8d8d0, true);
    const mult = w ? HIT_MULT(w) : null;
    for (const p of AREAS) {
      const k = mult?.[p.part] ?? 1, color = k >= 2 ? 0xff5a4a : k > 1 ? 0xffa04a : k < 1 ? 0x7fb8ff : 0xffe08a;
      const deep = p.part === "arm" ? 5 : Math.min(p.half, 8);
      box(deep, p.half, p.y0 * tall, p.y1 * tall, a.id, color, p.part === "arm");
      // (the ones that aren't just the damage)
      if (mult && k !== 1) says.push({ left: true, at: [0, p.half + 2, ((p.y0 + p.y1) / 2) * tall], text: tx(`part.${p.part}`, { x: n2(k) }), color, who: a.id });
    }
  }

  if (on("forces") && !item) {
    const way = (pts: V3[], key: string) => {
      const top = pts.reduce((m, p) => Math.max(m, p[2] - pts[0][2]), 0);
      const far = pts.reduce((m, p) => (len(sub(p, pts[0])) > len(sub(m, pts[0])) ? p : m), pts[0]);
      const d = Math.hypot(far[0] - pts[0][0], far[1] - pts[0][1]);
      if (top < 4 && d < 8) return;
      draw("forces", pts.map((p) => add(p, [0, 0, 36])));
      say("forces", add(far, [0, 0, 36]), tx(key, { m: meters(d), up: meters(top) }));
    };
    const each: Act[] = cls ? ["jump", ...cls.abilities.flatMap((a, i) => (a.behaviors.trim() ? [`ability${i + 1}` as Act] : []))] : ["fire", ...(more(w!, "on_secondary") ? (["alt"] as Act[]) : [])];
    for (const a of each.slice(0, 6)) {
      const t = trial(setup, a, 3);
      way(t.me, "youMove");
      if (!cls || a !== "jump") way(t.target, "theyMove");
    }
  }
  return { marks, says };
}
