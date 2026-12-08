// The map's nav as the bots walk it: which area a point is in, and the way from one to another
// (A*, through the edges areas share). Quick enough to run while a stop is dragged.

import type { Nav } from "../overlays";
import type { Vec3 } from "../viewer/coords";

export type P2 = [number, number];
export type Route = { pts: P2[]; len: number; /** there's no way: a straight line */ broken: boolean };

const CELL = 256;

export class NavGraph {
  readonly n: number;
  private box: Float64Array; // x0 y0 x1 y1
  private z: Float64Array; // corners: nw ne sw se
  private mid: Float64Array;
  private next: number[][];
  private cells = new Map<number, number[]>();
  private slow: Uint8Array;
  // the search's own arrays, kept between runs
  private cost: Float64Array;
  private px: Float64Array;
  private py: Float64Array;
  private from: Int32Array;
  private seen: Int32Array;
  private shut: Int32Array;
  private run = 0;
  private cache = new Map<string, Route>();

  constructor(nav: Nav) {
    const n = (this.n = nav.areas.length);
    this.box = new Float64Array(n * 4);
    this.z = new Float64Array(n * 4);
    this.mid = new Float64Array(n);
    this.slow = new Uint8Array(n);
    this.cost = new Float64Array(n);
    this.px = new Float64Array(n);
    this.py = new Float64Array(n);
    this.from = new Int32Array(n);
    this.seen = new Int32Array(n);
    this.shut = new Int32Array(n);
    nav.areas.forEach((a, i) => {
      const [x0, x1] = [Math.min(a.nw[0], a.se[0]), Math.max(a.nw[0], a.se[0])];
      const [y0, y1] = [Math.min(a.nw[1], a.se[1]), Math.max(a.nw[1], a.se[1])];
      this.box.set([x0, y0, x1, y1], i * 4);
      this.z.set([a.nw[2], a.neZ, a.swZ, a.se[2]], i * 4);
      this.mid[i] = (a.nw[2] + a.neZ + a.swZ + a.se[2]) / 4;
      this.slow[i] = a.attr & nav.attrBits.crouch ? 1 : 0;
      for (let cx = Math.floor(x0 / CELL); cx <= Math.floor(x1 / CELL); cx++)
        for (let cy = Math.floor(y0 / CELL); cy <= Math.floor(y1 / CELL); cy++) {
          const k = this.key(cx, cy);
          const l = this.cells.get(k);
          if (l) l.push(i);
          else this.cells.set(k, [i]);
        }
    });
    this.next = nav.areas.map((a) => [...new Set(a.conns.flat().map((id) => nav.index.get(id)).filter((i): i is number => i !== undefined))]);
    for (const l of nav.ladders) {
      const b = l.bottomArea == null ? undefined : nav.index.get(l.bottomArea);
      if (b === undefined) continue;
      for (const t of [l.topForward, l.topLeft, l.topRight, l.topBehind]) {
        const i = t == null ? undefined : nav.index.get(t);
        if (i !== undefined) {
          this.next[b].push(i);
          this.next[i].push(b);
        }
      }
    }
  }

  private key = (cx: number, cy: number) => (cx + 512) * 4096 + cy + 512;

  /** How high an area's floor is at a point. */
  floor(i: number, x: number, y: number): number {
    const [x0, y0, x1, y1] = this.box.subarray(i * 4, i * 4 + 4);
    const u = x1 > x0 ? Math.max(0, Math.min(1, (x - x0) / (x1 - x0))) : 0;
    const v = y1 > y0 ? Math.max(0, Math.min(1, (y - y0) / (y1 - y0))) : 0;
    const [nw, ne, sw, se] = this.z.subarray(i * 4, i * 4 + 4);
    return (nw * (1 - u) + ne * u) * (1 - v) + (sw * (1 - u) + se * u) * v;
  }

  /** Every area over a point. */
  areasAt(x: number, y: number): number[] {
    return (this.cells.get(this.key(Math.floor(x / CELL), Math.floor(y / CELL))) ?? []).filter((i) => {
      const b = i * 4;
      return x >= this.box[b] && y >= this.box[b + 1] && x <= this.box[b + 2] && y <= this.box[b + 3];
    });
  }

  /** The area at a point, or the nearest one: on the floor nearest `z`, the top one without it. -1 with no areas. */
  areaAt(x: number, y: number, z?: number): number {
    const here = this.areasAt(x, y);
    let best = -1;
    let bd = Infinity;
    for (const i of here) {
      const f = this.floor(i, x, y);
      const d = z === undefined ? -f : Math.abs(f - z);
      if (d < bd) [bd, best] = [d, i];
    }
    if (best >= 0) return best;
    for (let i = 0; i < this.n; i++) {
      const b = i * 4;
      const dx = Math.max(this.box[b] - x, 0, x - this.box[b + 2]);
      const dy = Math.max(this.box[b + 1] - y, 0, y - this.box[b + 3]);
      const d = dx * dx + dy * dy + (z === undefined ? 0 : Math.abs(this.mid[i] - z) * 0.01);
      if (d < bd) [bd, best] = [d, i];
    }
    return best;
  }

  /** The nearest place to stand: the point itself on its floor, or the closest edge of the map's nav. */
  snap(x: number, y: number, z?: number): Vec3 {
    const i = this.areaAt(x, y, z);
    if (i < 0) return [x, y, z ?? 0];
    const b = i * 4;
    const px = Math.max(this.box[b], Math.min(this.box[b + 2], x));
    const py = Math.max(this.box[b + 1], Math.min(this.box[b + 3], y));
    return [Math.round(px), Math.round(py), Math.round(this.floor(i, px, py))];
  }

  /** The floors one can stand on at a point, low to high (stairs' neighbours count once). */
  floors(x: number, y: number): number[] {
    const out: number[] = [];
    for (const f of this.areasAt(x, y).map((i) => Math.round(this.floor(i, x, y))).sort((a, b) => a - b)) if (!out.length || f - out[out.length - 1] > 60) out.push(f);
    return out;
  }

  /** The areas the last route went through get dearer, for another way round (`avoid`). */
  route(a: Vec3, b: Vec3, avoid?: Map<number, number>, keep = true): Route {
    const key = avoid ? "" : `${a.join()};${b.join()}`;
    const hit = key && this.cache.get(key);
    if (hit) return hit;
    const r = this.search(a, b, avoid);
    if (key && keep) {
      if (this.cache.size > 400) this.cache.clear();
      this.cache.set(key, r);
    }
    return r;
  }

  private search(a: Vec3, b: Vec3, avoid?: Map<number, number>): Route {
    const s = this.areaAt(a[0], a[1], a[2]);
    const e = this.areaAt(b[0], b[1], b[2]);
    const line = (broken: boolean): Route => ({ pts: [[a[0], a[1]], [b[0], b[1]]], len: Math.hypot(a[0] - b[0], a[1] - b[1]), broken });
    if (s < 0 || e < 0) return line(true);
    if (s === e) return line(false);
    const run = ++this.run;
    const { cost, px, py, from, seen, shut, box, mid } = this;
    const open = new Heap();
    const guess = (i: number) => Math.hypot(px[i] - b[0], py[i] - b[1]);
    cost[s] = 0;
    px[s] = a[0];
    py[s] = a[1];
    from[s] = -1;
    seen[s] = run;
    open.push(s, guess(s));
    let found = false;
    while (open.size) {
      const u = open.pop();
      if (shut[u] === run) continue;
      shut[u] = run;
      if (u === e) {
        found = true;
        break;
      }
      const ub = u * 4;
      for (const v of this.next[u]) {
        if (shut[v] === run) continue;
        const vb = v * 4;
        // through the edge they share, as near to straight as it lets
        const x = clampEdge(Math.max(box[ub], box[vb]), Math.min(box[ub + 2], box[vb + 2]), px[u]);
        const y = clampEdge(Math.max(box[ub + 1], box[vb + 1]), Math.min(box[ub + 3], box[vb + 3]), py[u]);
        const step = Math.hypot(x - px[u], y - py[u]) + Math.max(0, mid[v] - mid[u]) * 0.5;
        const d = cost[u] + step * (this.slow[v] ? 2 : 1) * (avoid?.get(v) ?? 1);
        if (seen[v] === run && d >= cost[v]) continue;
        seen[v] = run;
        cost[v] = d;
        px[v] = x;
        py[v] = y;
        from[v] = u;
        open.push(v, d + guess(v));
      }
    }
    if (!found) return line(true);
    const pts: P2[] = [[b[0], b[1]]];
    for (let i = e; i !== s; i = from[i]) pts.push([px[i], py[i]]);
    pts.push([a[0], a[1]]);
    pts.reverse();
    return { pts, len: length(pts), broken: false };
  }

  /** Another way between two points: not through the middle part of the first one. */
  otherWay(a: Vec3, b: Vec3, first: Route): Route {
    const avoid = new Map<number, number>();
    const step = 40;
    for (let d = first.len * 0.25; d < first.len - 250; d += step) {
      const [x, y] = along(first.pts, d);
      for (const i of this.areasAt(x, y)) {
        avoid.set(i, 6);
        for (const j of this.next[i]) avoid.set(j, Math.max(avoid.get(j) ?? 0, 4));
      }
    }
    return this.route(a, b, avoid);
  }
}

function clampEdge(lo: number, hi: number, want: number) {
  if (lo > hi) return (lo + hi) / 2;
  const pad = Math.min(16, (hi - lo) / 2);
  return Math.max(lo + pad, Math.min(hi - pad, want));
}

export const length = (r: P2[]) => {
  let s = 0;
  for (let i = 1; i < r.length; i++) s += Math.hypot(r[i][0] - r[i - 1][0], r[i][1] - r[i - 1][1]);
  return s;
};
/** The point `d` units along a line. */
export function along(r: P2[], d: number): P2 {
  for (let i = 1; i < r.length; i++) {
    const l = Math.hypot(r[i][0] - r[i - 1][0], r[i][1] - r[i - 1][1]);
    if (d <= l) {
      const k = l ? Math.max(0, d) / l : 0;
      return [r[i - 1][0] + (r[i][0] - r[i - 1][0]) * k, r[i - 1][1] + (r[i][1] - r[i - 1][1]) * k];
    }
    d -= l;
  }
  return r[r.length - 1];
}

/** A binary heap of area numbers, the least first. */
class Heap {
  private at: number[] = [];
  private by: number[] = [];
  get size() {
    return this.at.length;
  }
  push(v: number, k: number) {
    const { at, by } = this;
    let i = at.length;
    at.push(v);
    by.push(k);
    while (i > 0) {
      const p = (i - 1) >> 1;
      if (by[p] <= k) break;
      at[i] = at[p];
      by[i] = by[p];
      i = p;
    }
    at[i] = v;
    by[i] = k;
  }
  pop(): number {
    const { at, by } = this;
    const top = at[0];
    const v = at.pop()!;
    const k = by.pop()!;
    const n = at.length;
    if (!n) return top;
    let i = 0;
    for (;;) {
      let c = i * 2 + 1;
      if (c >= n) break;
      if (c + 1 < n && by[c + 1] < by[c]) c++;
      if (by[c] >= k) break;
      at[i] = at[c];
      by[i] = by[c];
      i = c;
    }
    at[i] = v;
    by[i] = k;
    return top;
  }
}
