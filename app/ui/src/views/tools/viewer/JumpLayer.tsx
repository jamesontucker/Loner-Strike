// The map's jump links over the map (maps/<map>.jmp): an arc from each takeoff to its landing,
// coloured by the kind of jump, with an arrowhead where it lands. A link where a miss falls far
// enough to kill gets a drop line straight down from the middle of its arc. Links that don't fit
// this map's nav are grey. A disc at each takeoff picks the link (and shows it on hover).

import { useThree, type ThreeEvent } from "@react-three/fiber";
import { useEffect, useMemo } from "react";
import * as THREE from "three";
import { useTools } from "../../../stores/tools";
import type { JumpKind, JumpLink } from "../overlays";
import type { Vec3 } from "./coords";
import { notAPick } from "./Cameras";
import { tr } from "../../../i18n";
import { cvdColor, useCvd, type Cvd } from "../../../cvd";

/** Okabe-Ito colours: told apart by every colour vision */
export const KIND_COLOURS: Record<JumpKind, string> = { 1: "#56b4e9", 2: "#009e73", 3: "#f0e442", 4: "#cc79a7" };
export const MISFIT_COLOUR = "#8a8f80";
export const riskyColour = (cvd?: Cvd) => cvdColor("kill", "#e2574c", cvd);
/** The kind's name (viewer namespace) */
export const kindWord = (k: JumpKind) => tr(`viewer:jumpKind${k}`);

const ARC_STEPS = 12;
/** a jump's rise at its top (pm_shared: 268.3 up at 800 gravity is 45 units) */
const RISE = 45;

/** Feet height of an origin (the file's takeoff is a unit over a standing body: feet + 37) */
const feet = (z: number) => z - 36;

/** `picked`: the link to brighten (the Map Viewer's own pick when left out); `interactive`: the discs
 *  pick and hover by themselves (the Nav Fixer picks through its own clicks); `pending`: a takeoff
 *  picked for a new link (the Nav Fixer); `dim`: drawn faint (the Nav Fixer outside its Jumps mode). */
export function JumpLayer({ jumps, picked: pickedProp, interactive = true, pending = null, dim = false }: { jumps: { links: JumpLink[] }; picked?: number | null; interactive?: boolean; pending?: Vec3 | null; dim?: boolean }) {
  const cvd = useCvd();
  const sel = useTools((s) => s.selection);
  const invalidate = useThree((s) => s.invalidate);
  const picked = pickedProp !== undefined ? pickedProp ?? -1 : sel?.kind === "jump" ? sel.index : -1;

  const geo = useMemo(() => {
    const arc: number[] = [], arcCol: number[] = [], drop: number[] = [];
    const c = new THREE.Color();
    const risky = new THREE.Color(riskyColour(cvd));
    jumps.links.forEach((l, i) => {
      c.set(l.misfit ? MISFIT_COLOUR : KIND_COLOURS[l.kind]);
      if (i === picked) c.lerp(new THREE.Color("#ffffff"), 0.6);
      const [x0, y0] = l.takeoff, [x1, y1] = l.landing;
      const z0 = feet(l.takeoff[2]) + 8, z1 = feet(l.landing[2] + (l.duck ? 18 : 0)) + 8;
      let px = x0, py = y0, pz = z0;
      for (let k = 1; k <= ARC_STEPS; k++) {
        const t = k / ARC_STEPS;
        const x = x0 + (x1 - x0) * t, y = y0 + (y1 - y0) * t, z = z0 + (z1 - z0) * t + RISE * 4 * t * (1 - t);
        arc.push(px, py, pz, x, y, z);
        arcCol.push(c.r, c.g, c.b, c.r, c.g, c.b);
        px = x; py = y; pz = z;
      }
      // arrowhead at the landing: two strokes back along the line
      const dx = x1 - x0, dy = y1 - y0, len = Math.hypot(dx, dy) || 1, ux = dx / len, uy = dy / len, s = Math.min(18, len / 3);
      for (const side of [1, -1]) {
        arc.push(x1, y1, z1, x1 - ux * s - uy * s * 0.6 * side, y1 - uy * s + ux * s * 0.6 * side, z1 + 4);
        arcCol.push(c.r, c.g, c.b, c.r, c.g, c.b);
      }
      // a miss that kills: a drop line from the top of the arc, as far down as the fall (capped)
      if (l.risky) {
        const mx = (x0 + x1) / 2, my = (y0 + y1) / 2, mz = (z0 + z1) / 2 + RISE;
        drop.push(mx, my, mz, mx, my, mz - Math.min(l.miss >= 9999 ? 200 : l.miss, 600));
      }
    });
    const ag = new THREE.BufferGeometry();
    ag.setAttribute("position", new THREE.Float32BufferAttribute(arc, 3));
    ag.setAttribute("color", new THREE.Float32BufferAttribute(arcCol, 3));
    const dg = new THREE.BufferGeometry();
    dg.setAttribute("position", new THREE.Float32BufferAttribute(drop, 3));
    return { ag, dg, risky };
  }, [jumps, cvd, picked]);
  useEffect(() => () => {
    geo.ag.dispose();
    geo.dg.dispose();
  }, [geo]);

  // a disc at each takeoff, one instance a link: what the mouse picks
  const discs = useMemo(() => {
    const g = new THREE.CylinderGeometry(12, 12, 2, 16);
    g.rotateX(Math.PI / 2);
    const m = new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.85, depthWrite: false });
    const mesh = new THREE.InstancedMesh(g, m, Math.max(1, jumps.links.length));
    mesh.count = jumps.links.length;
    const mat = new THREE.Matrix4(), c = new THREE.Color();
    jumps.links.forEach((l, i) => {
      mat.makeTranslation(l.takeoff[0], l.takeoff[1], feet(l.takeoff[2]) + 4);
      mesh.setMatrixAt(i, mat);
      mesh.setColorAt(i, c.set(l.misfit ? MISFIT_COLOUR : KIND_COLOURS[l.kind]));
    });
    mesh.instanceMatrix.needsUpdate = true;
    if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
    mesh.computeBoundingSphere();
    return mesh;
  }, [jumps]);
  useEffect(() => () => {
    discs.geometry.dispose();
    (discs.material as THREE.Material).dispose();
  }, [discs]);
  useEffect(() => invalidate(), [geo, discs, invalidate, pending, dim]);

  const pick = (e: ThreeEvent<MouseEvent>) => {
    if (notAPick(e) || e.instanceId == null) return;
    e.stopPropagation();
    useTools.getState().select({ kind: "jump", index: e.instanceId });
  };
  const hover = (e: ThreeEvent<PointerEvent>) => {
    if (e.instanceId == null) return;
    const l = jumps.links[e.instanceId];
    if (!l) return;
    e.stopPropagation();
    useTools.getState().setHover(tr("viewer:jumpHover", { kind: kindWord(l.kind), wins: l.wins, from: l.from, to: l.to }) + (l.risky ? ` · ${tr("viewer:jumpRisky")}` : ""), l.takeoff);
  };

  return (
    <group>
      <lineSegments geometry={geo.ag} renderOrder={5} raycast={() => null}>
        <lineBasicMaterial vertexColors transparent opacity={dim ? 0.35 : 0.95} depthTest={false} />
      </lineSegments>
      <lineSegments geometry={geo.dg} renderOrder={5} raycast={() => null}>
        <lineBasicMaterial color={geo.risky} transparent opacity={dim ? 0.3 : 0.9} depthTest={false} />
      </lineSegments>
      {interactive ? (
        <primitive object={discs} onClick={pick} onPointerMove={hover} onPointerOut={() => useTools.getState().setHover(null)} renderOrder={6} />
      ) : (
        <primitive object={discs} renderOrder={6} />
      )}
      {pending && (
        <mesh position={[pending[0], pending[1], pending[2] + 6]} renderOrder={7} raycast={() => null}>
          <sphereGeometry args={[7, 12, 8]} />
          <meshBasicMaterial color="#ffffff" depthTest={false} />
        </mesh>
      )}
    </group>
  );
}
