// 2.0: the compiled map's portals (the compiler's .prt, J.A.C.K.'s and TrenchBroom's portal view):
// each portal is an opening between two of the leaves VIS works with, so many small portals in
// one place show where the map is cut up finely (detail to tie to func_detail, a spot for HINT
// brushes). Mounted in the scene's GoldSrc root group, in every pane: outlines in the flat views,
// outlines and faint fills in 3D. Nothing here is pickable.

import { useEffect, useMemo } from "react";
import * as THREE from "three";
import { useThree } from "@react-three/fiber";
import { refreshPortals, useExtras } from "./extrasStore";
import { usePaneView } from "./panes";

export function PortalLayer() {
  const shown = useExtras((s) => s.view.portals);
  const portals = useExtras((s) => s.portals);
  const view = usePaneView();
  const invalidate = useThree((s) => s.invalidate);
  useEffect(() => {
    if (shown && !portals) void refreshPortals();
  }, [shown, portals]);
  const geo = useMemo(() => {
    const list = portals?.loaded ? portals.portals ?? [] : [];
    if (!list.length) return null;
    const lines: number[] = [];
    const tris: number[] = [];
    for (const p of list) {
      const n = Math.floor(p.length / 3);
      for (let i = 0; i < n; i++) {
        const j = (i + 1) % n;
        lines.push(p[i * 3], p[i * 3 + 1], p[i * 3 + 2], p[j * 3], p[j * 3 + 1], p[j * 3 + 2]);
      }
      for (let i = 1; i + 1 < n; i++) tris.push(p[0], p[1], p[2], p[i * 3], p[i * 3 + 1], p[i * 3 + 2], p[(i + 1) * 3], p[(i + 1) * 3 + 1], p[(i + 1) * 3 + 2]);
    }
    const l = new THREE.BufferGeometry();
    l.setAttribute("position", new THREE.Float32BufferAttribute(lines, 3));
    const f = new THREE.BufferGeometry();
    f.setAttribute("position", new THREE.Float32BufferAttribute(tris, 3));
    return { l, f };
  }, [portals]);
  useEffect(
    () => () => {
      geo?.l.dispose();
      geo?.f.dispose();
    },
    [geo],
  );
  useEffect(() => invalidate(), [geo, shown, invalidate]);
  if (!shown || !geo) return null;
  return (
    <group userData={{ portals: true }}>
      {/* a faint copy through walls under a brighter one that respects them, as the leak line */}
      <lineSegments geometry={geo.l} renderOrder={5} frustumCulled={false} raycast={() => null}>
        <lineBasicMaterial color="#4fd1ff" transparent opacity={0.28} depthTest={false} />
      </lineSegments>
      <lineSegments geometry={geo.l} renderOrder={6} frustumCulled={false} raycast={() => null}>
        <lineBasicMaterial color="#7fe0ff" />
      </lineSegments>
      {view === "3d" && (
        <mesh geometry={geo.f} renderOrder={4} frustumCulled={false} raycast={() => null}>
          <meshBasicMaterial color="#38b6ff" transparent opacity={0.12} depthWrite={false} side={THREE.DoubleSide} />
        </mesh>
      )}
    </group>
  );
}
