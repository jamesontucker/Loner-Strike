// A projectile's path in a side view, worked out with the plugin's own physics (gm_customweapons
// proj_think): gravity, drag, speed-up, bounces with bounciness and friction, sticking, fuse and
// lifetime, and splits into child projectiles with their own settings (3 levels deep). The room
// is a floor and one wall; homing, return and orbit need targets and a shooter that moves, so
// they're named, not drawn. tools/weaponviz.rs works the same path out for MCP.

import { more, type Weapon } from "./weaponsApi";

export type PathEvent = { kind: "bounce" | "stick" | "split" | "expire" | "impact"; x: number; y: number; depth: number };
export type PathLine = { points: [number, number][]; depth: number; name: string };
export type PathResult = { lines: PathLine[]; events: PathEvent[]; capped: boolean };

/** A creative-layer number, or the plugin's default. */
export const num = (w: Weapon, k: string, d: number) => {
  const v = Number(more(w, k));
  return more(w, k) === "" || !Number.isFinite(v) ? d : v;
};

/** proj_think's own step, and sv_gravity */
export const DT = 0.02;
export const GRAVITY = 800;

/** One think of flight (in place; `up` is the vertical axis): gravity, drag, speed-up. */
export function flyStep(v: number[], up: number, p: { grav: number; drag: number; accel: number }, dt = DT) {
  v[up] -= p.grav * dt;
  if (p.drag > 0) {
    const k = Math.max(0, 1 - p.drag * dt);
    for (let i = 0; i < v.length; i++) v[i] *= k;
  }
  if (p.accel !== 0) {
    const sp = Math.hypot(...v);
    if (sp > 1) {
      const ns = Math.max(0, Math.min(6000, sp + p.accel * dt));
      for (let i = 0; i < v.length; i++) v[i] = (v[i] / sp) * ns;
    }
  }
}

/** A bounce off a surface (in place): bounciness along the normal, friction along the surface. */
export function bounceOff(v: number[], n: number[], elastic: number, friction: number) {
  const dn = v.reduce((s, x, i) => s + x * n[i], 0);
  for (let i = 0; i < v.length; i++) {
    const vn = dn * n[i];
    v[i] = (v[i] - vn) * (1 - friction) - vn * elastic;
  }
}

/** The path of one shot fired at `pitch` degrees (up is positive) from eye height, with a wall `wall` units ahead. */
export function projPath(w: Weapon, all: Weapon[], pitch = 5, wall = 1500): PathResult {
  const out: PathResult = { lines: [], events: [], capped: false };
  let budget = 64; // projectiles drawn at most (the plugin's caps are higher; this keeps the picture readable)
  const fly = (p: Weapon, x: number, y: number, vx: number, vy: number, depth: number) => {
    if (budget-- <= 0) {
      out.capped = true;
      return;
    }
    const grav = p.proj_gravity * GRAVITY;
    const drag = num(p, "proj_drag", 0);
    const accel = num(p, "proj_accel", 0);
    const bounces = num(p, "proj_bounces", 0);
    const elastic = num(p, "proj_elastic", 0.6);
    const friction = num(p, "proj_friction", 0.2);
    const sticky = more(p, "proj_sticky") || "none";
    const life = num(p, "proj_life", 8);
    const fuse = num(p, "proj_fuse", 0);
    const remote = more(p, "proj_remote") === "1";
    const mine = num(p, "proj_mine", 0);
    const split = all.find((c) => c.name === more(p, "proj_split") && c.name !== p.name);
    const splitOn = more(p, "proj_split_on") || "impact";
    const splitTime = num(p, "proj_split_time", 1);
    const line: PathLine = { points: [[x, y]], depth, name: p.name };
    out.lines.push(line);
    let bounced = 0;
    let split_done = false;
    const doSplit = (sx: number, sy: number, nx: number, ny: number) => {
      if (!split || split_done || depth >= 3) return;
      split_done = true;
      out.events.push({ kind: "split", x: sx, y: sy, depth });
      const n = Math.max(1, Math.min(8, Math.trunc(num(p, "proj_split_count", 4))));
      const spread = num(p, "proj_split_spread", 30);
      const base = Math.atan2(ny, nx);
      for (let k = 0; k < n; k++) {
        const a = base + (((k + 0.5) / n - 0.5) * spread * Math.PI) / 180;
        const s = Math.max(100, split.proj_speed);
        fly(split, sx + nx * 4, sy + ny * 4, Math.cos(a) * s, Math.sin(a) * s, depth + 1);
      }
    };
    for (let t = 0; t < Math.min(life, 30); t += DT) {
      if (fuse > 0 && t >= fuse) {
        out.events.push({ kind: "impact", x, y, depth });
        doSplit(x, y, 0, 1);
        return;
      }
      if (splitOn === "timer" && t >= splitTime && split) {
        doSplit(x, y, vx >= 0 ? 1 : -1, 0);
        return;
      }
      const v = [vx, vy];
      flyStep(v, 1, { grav, drag, accel });
      [vx, vy] = v;
      const nx = x + vx * DT;
      const ny = y + vy * DT;
      // the floor (y 0) and the wall (x = wall): the first one crossed
      let hit: { x: number; y: number; nx: number; ny: number } | null = null;
      if (ny <= 0) hit = { x: x + (vx * DT * (y / Math.max(y - ny, 1e-6))), y: 0, nx: 0, ny: 1 };
      if (nx >= wall && (!hit || x + (wall - x) <= hit.x)) hit = { x: wall, y: y + (vy * DT * ((wall - x) / Math.max(nx - x, 1e-6))), nx: -1, ny: 0 };
      if (nx <= -200 && !hit) hit = { x: -200, y: ny, nx: 1, ny: 0 };
      if (hit) {
        const sp = Math.hypot(vx, vy);
        if (bounced < bounces && sp > 40) {
          bounced++;
          const b = [vx, vy];
          bounceOff(b, [hit.nx, hit.ny], elastic, friction);
          [vx, vy] = b;
          x = hit.x + hit.nx * 2;
          y = hit.y + hit.ny * 2;
          line.points.push([x, y]);
          out.events.push({ kind: "bounce", x, y, depth });
          if (splitOn === "bounce") doSplit(x, y, hit.nx, hit.ny);
          continue;
        }
        line.points.push([hit.x, hit.y]);
        if (sticky === "world" || sticky === "both" || remote || mine > 0 || (bounces > 0 && fuse > 0)) {
          out.events.push({ kind: "stick", x: hit.x, y: hit.y, depth });
          // (it waits there: the fuse or a remote sets it off)
          if (fuse > 0) {
            out.events.push({ kind: "impact", x: hit.x, y: hit.y, depth });
            doSplit(hit.x, hit.y, hit.nx, hit.ny);
          }
          return;
        }
        out.events.push({ kind: "impact", x: hit.x, y: hit.y, depth });
        if (splitOn === "impact" || splitOn === "expire") doSplit(hit.x, hit.y, hit.nx, hit.ny);
        return;
      }
      x = nx;
      y = ny;
      line.points.push([x, y]);
    }
    out.events.push({ kind: "expire", x, y, depth });
    if (splitOn === "expire") doSplit(x, y, 0, 1);
  };
  const s = Math.max(100, w.proj_speed);
  const a = (pitch * Math.PI) / 180;
  fly(w, 0, 64, Math.cos(a) * s, Math.sin(a) * s, 0);
  return out;
}
