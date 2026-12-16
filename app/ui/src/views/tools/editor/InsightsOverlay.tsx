// The map editor's insights drawn in the views (3D and the flat ones): Try it with bots' heat map
// (the routes bots used by team, where players died, where fights happened, where bots got
// stuck) and the Timings routes from the spawns. Mounted inside the scene's GoldSrc root group,
// next to <LeakLine />: everything is in GoldSrc units. Nothing here is pickable.

import { useEffect, useMemo } from "react";
import * as THREE from "three";
import { Line } from "./StableLine";
import { InstancedMarkers } from "./EntityBatch";
import { CT_COLOR, T_COLOR, teamColor, useInsights, type Cell } from "./insightsApi";
import { useEditor } from "./store";
import type { Vec3 } from "../viewer/coords";

const T = new THREE.Color(T_COLOR);
const CT = new THREE.Color(CT_COLOR);
const SQUARE = new THREE.PlaneGeometry(1, 1);
const DISC = new THREE.CircleGeometry(1, 24);

/** Cells as flat squares (or discs) lying on the floor, colored by side and as bright as busy:
 *  added light, so quiet cells fade to nothing and busy ones glow (a heat map), in one draw. */
function CellLayer({ cells, size, disc, dim, lift }: { cells: Cell[]; size: number; disc?: boolean; dim: boolean; lift: number }) {
  const mesh = useMemo(() => {
    if (!cells.length) return null;
    const mat = new THREE.MeshBasicMaterial({ transparent: true, blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.DoubleSide, toneMapped: false });
    const m = new THREE.InstancedMesh(disc ? DISC : SQUARE, mat, cells.length);
    // (brightness on a log scale against the busiest cell: one hot corridor doesn't hide the rest)
    const top = Math.max(...cells.map((c) => c[3] + c[4]), 1e-6);
    const k = Math.log1p(top);
    const mx = new THREE.Matrix4();
    const c = new THREE.Color();
    cells.forEach((cell, i) => {
      const [x, y, z, t, ct] = cell;
      const amount = t + ct;
      const a = Math.log1p(amount) / k;
      c.copy(T).multiplyScalar(t / amount).add(CT.clone().multiplyScalar(ct / amount)).multiplyScalar((dim ? 0.35 : 0.85) * (0.15 + 0.85 * a));
      const s = disc ? (size / 2) * (0.35 + 0.65 * Math.sqrt(a)) : size * 0.92;
      mx.makeScale(s, s, 1).setPosition(x, y, z + lift);
      m.setMatrixAt(i, mx);
      m.setColorAt(i, c);
    });
    m.computeBoundingSphere();
    m.renderOrder = 3;
    m.raycast = () => null;
    return m;
  }, [cells, size, disc, dim, lift]);
  useEffect(
    () => () => {
      if (!mesh) return;
      mesh.dispose();
      (mesh.material as THREE.Material).dispose();
    },
    [mesh],
  );
  return mesh ? <primitive object={mesh} /> : null;
}

function Ring({ at, radius, color }: { at: Vec3; radius: number; color: string }) {
  return (
    <mesh position={at} renderOrder={9} raycast={() => null}>
      <torusGeometry args={[radius, Math.max(2, radius / 14), 8, 40]} />
      <meshBasicMaterial color={color} depthTest={false} transparent opacity={0.95} />
    </mesh>
  );
}

const up = (p: Vec3, dz: number): Vec3 => [p[0], p[1], p[2] + dz];

function Heat() {
  const result = useInsights((s) => s.bots?.result ?? null);
  const stale = useInsights((s) => !!s.bots?.stale);
  const layers = useInsights((s) => s.layers);
  const on = useInsights((s) => s.heat);
  const deaths = useMemo(() => (result?.deaths ?? []).map((d) => ({ at: up(d.at, -26) as Vec3, color: d.cause === "enemy" ? teamColor(d.team) : "#c86bff" })), [result]);
  const stuck = useMemo(() => (result?.stuck ?? []).map((s) => ({ at: up(s.at, -20) as Vec3, color: "#ffe14a" })), [result]);
  if (!result || !on) return null;
  return (
    <group>
      {layers.traffic && <CellLayer cells={result.traffic.cells} size={result.traffic.cell} dim={stale} lift={-34} />}
      {layers.fights && <CellLayer cells={result.fightCells.cells} size={result.fightCells.cell} disc dim={stale} lift={-30} />}
      {layers.deaths && <InstancedMarkers items={deaths} shape="octahedron" size={9} renderOrder={5} />}
      {layers.stuck && <InstancedMarkers items={stuck} shape="box" size={6} renderOrder={5} />}
    </group>
  );
}

function Routes() {
  const timings = useInsights((s) => s.timings);
  const routes = useInsights((s) => s.routes);
  const docId = useEditor((s) => s.doc?.docId);
  // (only the open map's: another map's routes would be drawn at its places, here)
  if (!timings?.ok || !routes.on || (timings.docId != null && timings.docId !== docId)) return null;
  const rows = timings.rows.filter((r) => routes.row == null || r.id === routes.row);
  return (
    <group>
      {rows.map((r) => (
        <group key={r.id}>
          {(["t", "ct", "start"] as const).map((side) => {
            const pts = r.routes[side];
            if (!pts || pts.length < 2) return null;
            const color = side === "ct" ? CT_COLOR : side === "t" ? T_COLOR : "#7ee08a";
            // (lifted to a player's waist, so it reads above the floor and through it, faintly)
            const raised = pts.map((p) => up(p, 24));
            return (
              <group key={side}>
                <Line points={raised} color={color} lineWidth={4} depthTest={false} transparent opacity={0.35} renderOrder={6} />
                <Line points={raised} color={color} lineWidth={2.5} renderOrder={7} />
              </group>
            );
          })}
          <mesh position={up(r.at, 24)} renderOrder={8} raycast={() => null}>
            <sphereGeometry args={[9, 14, 10]} />
            <meshBasicMaterial color={r.kind === "mid" ? "#ffffff" : "#ffd84a"} depthTest={false} />
          </mesh>
          {r.meet && (
            <mesh position={up(r.meet.at, 24)} renderOrder={8} raycast={() => null}>
              <octahedronGeometry args={[11]} />
              <meshBasicMaterial color="#ff5ad1" depthTest={false} />
            </mesh>
          )}
        </group>
      ))}
    </group>
  );
}

export function InsightsOverlay() {
  const focus = useInsights((s) => s.focus);
  return (
    <group>
      <Heat />
      <Routes />
      {focus && <Ring at={up(focus, 8)} radius={72} color="#ffffff" />}
    </group>
  );
}
