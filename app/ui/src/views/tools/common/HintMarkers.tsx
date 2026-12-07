// The map hints drawn in a 3D view (Nav fixer and Map editor), in GoldSrc units: put it inside
// the view's map group. A post and a gem per hint in its kind's color, a ring for the ones with
// a size, an arrow for a direction, a line for a route; the picked one in white. Never picked
// by the mouse itself (the page finds the hint nearest a click: common/hints.ts hintAt).

import { useEffect, useMemo } from "react";
import * as THREE from "three";
import type { Vec3 } from "../viewer/coords";
import { kindInfo, plotOf, useHints, type Hint } from "./hints";

const POST = 56;
const noRay = () => null;

function ring(out: number[], c: Vec3, r: number, z: number) {
  const n = Math.max(16, Math.min(48, Math.round(r / 6)));
  for (let i = 0; i < n; i++) {
    const a = (i / n) * Math.PI * 2, b = ((i + 1) / n) * Math.PI * 2;
    out.push(c[0] + Math.cos(a) * r, c[1] + Math.sin(a) * r, c[2] + z, c[0] + Math.cos(b) * r, c[1] + Math.sin(b) * r, c[2] + z);
  }
}

function lines(h: Hint): number[] {
  const out: number[] = [];
  const info = kindInfo(h.kind);
  const p = h.pts[0];
  if (h.kind === "route") {
    for (let i = 0; i + 1 < h.pts.length; i++) out.push(h.pts[i][0], h.pts[i][1], h.pts[i][2] + 8, h.pts[i + 1][0], h.pts[i + 1][1], h.pts[i + 1][2] + 8);
    for (const q of h.pts) out.push(q[0], q[1], q[2], q[0], q[1], q[2] + 24);
    return out;
  }
  out.push(p[0], p[1], p[2], p[0], p[1], p[2] + POST);
  if (info.sized) ring(out, p, h.r ?? info.r, 2);
  const plot = plotOf(h);
  if (plot) {
    // (the walls the bots build: on the ground and at their height)
    const c = [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([x, y]) => [p[0] + x * plot.hx, p[1] + y * plot.hy]);
    c.forEach((q, i) => {
      const n = c[(i + 1) % 4];
      for (const z of [2, 72]) out.push(q[0], q[1], p[2] + z, n[0], n[1], p[2] + z);
      out.push(q[0], q[1], p[2] + 2, q[0], q[1], p[2] + 72);
    });
  }
  // (a plain Base spot's base goes by the walls round it, whichever way it faces)
  if (h.yaw != null && info.faces && (h.kind !== "base" || plot)) {
    const a = plot?.turn != null ? (plot.turn * Math.PI) / 2 : (h.yaw * Math.PI) / 180;
    const len = plot ? (plot.turn! % 2 ? plot.hy : plot.hx) + 64 : 72;
    const tip: Vec3 = [p[0] + Math.cos(a) * len, p[1] + Math.sin(a) * len, p[2] + 40];
    out.push(p[0], p[1], p[2] + 40, ...tip);
    for (const s of [0.5, -0.5]) out.push(...tip, tip[0] - Math.cos(a + s) * 16, tip[1] - Math.sin(a + s) * 16, tip[2]);
  }
  return out;
}

function geo(v: number[]) {
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.Float32BufferAttribute(v, 3));
  return g;
}

const GEM = new THREE.OctahedronGeometry(9);

export function HintMarkers({ dim = false }: { dim?: boolean }) {
  const hints = useHints((s) => s.hints);
  const sel = useHints((s) => s.sel);
  const route = useHints((s) => s.route);
  const parts = useMemo(
    () =>
      hints.map((h, i) => ({
        i,
        color: i === sel ? "#ffffff" : kindInfo(h.kind).color,
        g: geo(lines(h)),
        top: (h.kind === "route" ? h.pts.map((q) => [q[0], q[1], q[2] + 24]) : [[h.pts[0][0], h.pts[0][1], h.pts[0][2] + POST]]) as Vec3[],
      })),
    [hints, sel],
  );
  useEffect(() => () => parts.forEach((p) => p.g.dispose()), [parts]);
  const draft = useMemo(() => {
    if (!route.length) return null;
    const v: number[] = [];
    for (let i = 0; i + 1 < route.length; i++) v.push(route[i][0], route[i][1], route[i][2] + 8, route[i + 1][0], route[i + 1][1], route[i + 1][2] + 8);
    for (const q of route) v.push(q[0], q[1], q[2], q[0], q[1], q[2] + 24);
    return geo(v);
  }, [route]);
  useEffect(() => () => draft?.dispose(), [draft]);
  return (
    <group name="map-hints">
      {parts.map((p) => (
        <group key={p.i}>
          <lineSegments geometry={p.g} renderOrder={10} raycast={noRay}>
            <lineBasicMaterial color={p.color} depthTest={false} transparent opacity={dim ? 0.45 : 1} />
          </lineSegments>
          {p.top.map((t, k) => (
            <mesh key={k} geometry={GEM} position={t} renderOrder={11} raycast={noRay}>
              <meshBasicMaterial color={p.color} depthTest={false} transparent opacity={dim ? 0.45 : 0.95} />
            </mesh>
          ))}
        </group>
      ))}
      {draft && (
        <lineSegments geometry={draft} renderOrder={10} raycast={noRay}>
          <lineBasicMaterial color="#fff6b0" depthTest={false} />
        </lineSegments>
      )}
    </group>
  );
}
