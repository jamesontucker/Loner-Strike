// The Ramp tool: draw a surf ramp's path (click points in any view; drag them; numbers in the
// Inspector), see the ramp live as it will be made (the core builds the preview: tools/editor/
// ramps.rs, editor/ramp.rs), then make it as one object. A ramp made here can be edited again
// later (select it, Edit ramp), after a save and reopen too.

import { useEffect, useMemo, useRef, type ReactNode } from "react";
import { create } from "zustand";
import * as THREE from "three";
import { useFrame, type ThreeEvent, type RootState } from "@react-three/fiber";
import { postJsonAt } from "../../../api";
import { BusyButton, sheetOpen, useConfirm } from "../../../ui";
import { NumInput } from "../../../numInput";
import type { Vec3 } from "../viewer/coords";
import { tr, serverText } from "../../../i18n";
import { mergeState, snap, useEditor, type ViewId } from "./store";
import type { DocState, DocChanges } from "./editorApi";
import "./ramp.css";
import { redrawAll } from "./paneRedraw";
import { holdPointer } from "../common/pointerHold";
import { onAnotherMap, openDocId } from "./anotherMap";

// ---- settings ------------------------------------------------------------------------

export type RampPoint = { at: Vec3; bank: number; radius: number };
export type RampTextures = {
  surf: string;
  lip: string;
  under: string;
  ends: string;
};
export type RampSpec = {
  points: RampPoint[];
  curve: "spline" | "arcs";
  angle: number;
  width: number;
  height: number;
  lip: number;
  sides: "both" | "left" | "right";
  segments: number;
  grid: number;
  clip: boolean;
  clip_lift: number;
  cap: "none" | "start" | "end" | "both";
  cap_length: number;
  textures: RampTextures;
};

type Face = {
  role: "surf" | "lip" | "under" | "ends" | "joint" | "clip";
  texture: string;
  points: Vec3[];
};
type Bar = {
  name: "brushes" | "faces" | "clipnodes";
  ramp: number;
  map: number;
  max: number;
  percent: number;
  status: "green" | "yellow" | "red";
};
export type Preview = {
  pieces: { kind: "ramp" | "clip" | "cap"; faces: Face[] }[];
  joints: number;
  angle: [number, number];
  walkable: boolean;
  rounding: number;
  notes: string[];
  path: Vec3[];
  length: number;
  cost: {
    brushes: number;
    faces: number;
    drawn_faces: number;
    clipnodes: number;
    planes: number;
  };
  budget: { bars: Bar[]; tips: string[]; basis: string };
  error?: string;
};

const DEFAULTS: Omit<RampSpec, "points" | "textures"> = {
  curve: "spline",
  angle: 55,
  width: 512,
  height: 384,
  lip: 0,
  sides: "both",
  segments: 8,
  grid: 1,
  clip: false,
  clip_lift: 1,
  cap: "none",
  cap_length: 0,
};

type RampState = Omit<RampSpec, "textures"> & {
  textures: RampTextures | null;
  /** the ramp being edited (its group), or null for a new one */
  editing: number | null;
  /** the map (document) the edited ramp is in: Apply only ever changes that map */
  editingDoc: number | null;
  editingName: string;
  /** where a new point goes when nothing's under the mouse (the ramp's top) */
  z: number;
  picked: number | null;
  preview: Preview | null;
  error: string | null;
  busy: boolean;
  set: (p: Partial<RampState>) => void;
};

export const useRamp = create<RampState>((set) => ({
  ...DEFAULTS,
  points: [],
  textures: null,
  editing: null,
  editingDoc: null,
  editingName: "",
  z: 512,
  picked: null,
  preview: null,
  error: null,
  busy: false,
  set: (p) => set(p),
}));

/** The settings as the core takes them (textures default to the current one). */
export function rampSpec(s: RampState = useRamp.getState()): RampSpec {
  const tex = useEditor.getState().texture;
  return {
    points: s.points,
    curve: s.curve,
    angle: s.angle,
    width: s.width,
    height: s.height,
    lip: s.lip,
    sides: s.sides,
    segments: s.segments,
    grid: s.grid,
    clip: s.clip,
    clip_lift: s.clip_lift,
    cap: s.cap,
    cap_length: s.cap_length,
    textures: s.textures ?? { surf: tex, lip: tex, under: tex, ends: tex },
  };
}

// ---- talking to the core -------------------------------------------------------------

const E = "/api/tools/editor";

async function getJson<T>(path: string): Promise<T & { error?: string }> {
  try {
    const r = await fetch(path, {
      credentials: "same-origin",
      headers: { "X-Panel": "1" },
    });
    return (await r.json()) as T & { error?: string };
  } catch {
    return { error: tr("common:errors.unreachable") } as T & { error?: string };
  }
}

export type RampInfo = {
  group: number;
  name: string;
  spec: RampSpec;
  state: "same" | "moved" | "changed";
  brushes: number[];
  notes: string[];
  seams: unknown[];
};
export const getRamps = () => getJson<{ ramps: RampInfo[] }>(`${E}/ramps`);

type RampResult = {
  error?: string;
  group?: number;
  created?: { brushes: number[] };
  changed?: boolean;
  docChanged?: boolean;
  state?: DocState;
  changes?: DocChanges | null;
};

/** Make, edit or keep a ramp as brushes; the view catches up like after any edit. */
export async function rampCmd(body: Record<string, unknown>, quietIf?: RegExp): Promise<RampResult> {
  const s = useEditor.getState();
  s.set({ working: s.working + 1 });
  try {
    let r: RampResult;
    try {
      r = await postJsonAt<RampResult>(`${E}/ramp`, body, null);
    } catch {
      r = { error: tr("common:errors.unreachable") };
    }
    if (r.state) mergeState(r.state);
    if (r.error) {
      // (quietIf: an error the caller asks about instead, e.g. "changed by hand")
      if (!quietIf?.test(r.error)) s.notify(serverText(r as { error: string }), true);
      return r;
    }
    if (r.changed) await useEditor.getState().syncMeshes();
    if (!useEditor.getState().applyChanges(r.changes)) await useEditor.getState().catchUp();
    useEditor.getState().refreshChecks();
    return r;
  } finally {
    useEditor.setState((x) => ({ working: x.working - 1 }));
  }
}

let previewSeq = 0;
let previewTimer: ReturnType<typeof setTimeout> | null = null;

/** Ask the core for the preview, a moment after the last change (the newest answer wins). */
export function refreshPreview(now = false) {
  if (previewTimer) clearTimeout(previewTimer);
  const go = async () => {
    const st = useRamp.getState();
    if (st.points.length < 2) {
      useRamp.setState({ preview: null, error: null });
      return;
    }
    const seq = ++previewSeq;
    const q = `spec=${encodeURIComponent(JSON.stringify(rampSpec(st)))}${st.editing != null ? `&group=${st.editing}` : ""}`;
    const r = await getJson<Preview>(`${E}/ramp/preview?${q}`);
    if (seq !== previewSeq) return;
    if (r.error)
      useRamp.setState({
        preview: null,
        error: serverText(r as { error: string }),
      });
    else useRamp.setState({ preview: r, error: null });
    useEditor.getState().set({});
  };
  if (now) void go();
  else previewTimer = setTimeout(() => void go(), 120);
}

// every change to the settings or the points asks for a new preview
const SPEC_KEYS = ["points", "curve", "angle", "width", "height", "lip", "sides", "segments", "grid", "clip", "clip_lift", "cap", "cap_length", "textures", "editing"] as const;
useRamp.subscribe((s, p) => {
  if (SPEC_KEYS.some((k) => s[k] !== p[k])) refreshPreview();
});
// every pane shows the ramp: the flat views only redraw when told (paneRedraw.ts), so once React
// has the new preview in, they're all told
useRamp.subscribe((s, p) => {
  if (s.preview !== p.preview || s.points !== p.points || s.picked !== p.picked) setTimeout(redrawAll, 20);
});

// While a ramp is edited its own brushes are hidden (this page only), so the preview is the only
// ramp in view; they come back when the edit ends (applied, cancelled, or another tool picked).
let hiddenForEdit: number[] = [];

function hideForEdit(brushes: number[]) {
  const s = useEditor.getState();
  const mine = brushes.filter((b) => !s.hidden.brushes.has(b));
  hiddenForEdit = mine;
  if (!mine.length) return;
  useEditor.setState({ hidden: { ...s.hidden, brushes: new Set([...s.hidden.brushes, ...mine]) }, sel: { brushes: [], entities: [], face: null, faces: [] } });
  setTimeout(redrawAll, 20);
}

function showAfterEdit() {
  if (!hiddenForEdit.length) return;
  const s = useEditor.getState();
  const back = new Set(s.hidden.brushes);
  hiddenForEdit.forEach((b) => back.delete(b));
  hiddenForEdit = [];
  useEditor.setState({ hidden: { ...s.hidden, brushes: back } });
  setTimeout(redrawAll, 20);
}

// picking another tool ends an edit (its brushes come back as they were)
useEditor.subscribe((s, p) => {
  if (s.tool !== p.tool && p.tool === "ramp" && useRamp.getState().editing != null && !useRamp.getState().busy) clearRamp();
});

// Another map opened: the path and the ramp being edited were the last map's (a group with the
// same id here is something else). The brushes hidden for the edit were the last map's too: the
// new map's own hidden ones are left as they are.
onAnotherMap(() => {
  hiddenForEdit = [];
  previewSeq++;
  if (previewTimer) clearTimeout(previewTimer);
  useRamp.setState({ points: [], editing: null, editingDoc: null, editingName: "", picked: null, preview: null, error: null });
});

export function clearRamp() {
  showAfterEdit();
  useRamp.setState({
    points: [],
    editing: null,
    editingDoc: null,
    editingName: "",
    picked: null,
    preview: null,
    error: null,
  });
}

/** Takes point `i` off the path. Path Z is where the next point goes: with the last point taken
 *  away it goes back to the new last point's height (the next point carries on from there, not
 *  from the one removed); a middle point, or the only one, leaves it as it is (a typed height is
 *  kept). T-017 */
export function removeRampPoint(i: number) {
  const st = useRamp.getState();
  if (i < 0 || i >= st.points.length) return;
  const points = st.points.filter((_, k) => k !== i);
  const last = i === st.points.length - 1 ? points[points.length - 1] : undefined;
  useRamp.setState(last ? { points, picked: null, z: last.at[2] } : { points, picked: null });
}

/** The app's own question (ui.tsx useConfirm): never window.confirm, which Tauri's dialog plugin
 *  makes async, so its answer was always "yes" (r4 U-023). */
export type RampAsk = ReturnType<typeof useConfirm>;

/** Make the ramp (or apply the changes to the one being edited). A ramp changed by hand since it
 *  was made is made again only after `ask` gets a yes (the hand edits are lost). */
export async function finishRamp(ask: RampAsk) {
  const st = useRamp.getState();
  if (st.points.length < 2 || st.busy) return;
  if (st.editing != null && st.editingDoc !== openDocId()) {
    // (another map is open now: its ramp with the same number is another ramp)
    useEditor.getState().notify(tr("editor:rampTool.otherMap"), true);
    clearRamp();
    return;
  }
  useRamp.setState({ busy: true });
  try {
    const spec = rampSpec(st);
    const byHand = /by hand/;
    let r = await rampCmd(st.editing != null ? { op: "edit", group: st.editing, spec } : { op: "add", spec }, st.editing != null ? byHand : undefined);
    if (r.error && st.editing != null && byHand.test(r.error)) {
      // nothing is saving while the question waits: the button isn't busy then (a second Apply
      // can't start meanwhile: the question is modal and the Ramp keys leave it alone); it's busy
      // again only once Make it again is picked
      useRamp.setState({ busy: false });
      const yes = await ask(tr("editor:rampTool.replaceHandEdits"), { ok: tr("editor:rampTool.replace"), danger: true });
      if (!yes || openDocId() !== st.editingDoc) return;
      useRamp.setState({ busy: true });
      r = await rampCmd({
        op: "edit",
        group: st.editing,
        spec,
        replace_hand_edits: true,
      });
    }
    if (r.error) return;
    clearRamp();
    if (r.created) useEditor.getState().select({ brushes: r.created.brushes, entities: [], face: null });
    useEditor.getState().set({ tool: "select" });
  } finally {
    useRamp.setState({ busy: false });
  }
}

/** Start editing a ramp on the map: its settings into the tool. */
export async function editRamp(group: number) {
  const doc = openDocId();
  const r = await getRamps();
  // (another map opened while asking: the group number was the last map's)
  if (openDocId() !== doc) return;
  const it = r.ramps?.find((x) => x.group === group);
  if (!it) return useEditor.getState().notify(tr("editor:rampTool.notARamp"), true);
  const { points, textures, ...rest } = it.spec;
  hideForEdit(it.brushes);
  useRamp.setState({
    ...rest,
    points,
    textures,
    editing: group,
    editingDoc: doc,
    editingName: it.name,
    picked: null,
    z: points[points.length - 1]?.at[2] ?? 512,
  });
  useEditor.getState().set({ tool: "ramp" });
  refreshPreview(true);
  if (it.state === "changed") useEditor.getState().notify(tr("editor:rampTool.changedByHand"));
}

// ---- the views: clicks, drags, the preview -------------------------------------------

const sub = (a: Vec3, b: Vec3): Vec3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const add = (a: Vec3, b: Vec3): Vec3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const mul = (a: Vec3, k: number): Vec3 => [a[0] * k, a[1] * k, a[2] * k];
const dot = (a: Vec3, b: Vec3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

function onPlaneN(ray: { o: Vec3; d: Vec3 }, p0: Vec3, n: Vec3): Vec3 | null {
  const den = dot(ray.d, n);
  if (Math.abs(den) < 1e-6) return null;
  return add(ray.o, mul(ray.d, dot(sub(p0, ray.o), n) / den));
}

const snapP = (p: Vec3): Vec3 => [snap(p[0]), snap(p[1]), snap(p[2])];

type Hit = { kind: string; point: Vec3; normal: Vec3 } | null;

/** The point handle under the mouse, if any. */
function pointUnder(e: ThreeEvent<PointerEvent>): number | null {
  for (const i of e.intersections) {
    const ud = i.object.userData as { kind?: string; index?: number };
    if (ud.kind === "ramp-pt" && ud.index != null) return ud.index;
  }
  return null;
}

/** A press with the Ramp tool: on a point, pick it and drag it; elsewhere, a click adds a point
 *  (a drag still turns or pans the view). */
export function rampPointerDown(
  e: ThreeEvent<PointerEvent>,
  hit: Hit,
  view: ViewId,
  axis: number,
  state: RootState,
  ray: (ev: PointerEvent) => { o: Vec3; d: Vec3 },
  controlsOff: (off: boolean) => void,
) {
  const ev = e.nativeEvent;
  const start = { x: ev.clientX, y: ev.clientY };
  const st = useRamp.getState();
  const idx = pointUnder(e);
  void state;
  if (idx != null) {
    // drag a point: in the view's plane (the 3D view: level, Shift: up and down)
    controlsOff(true);
    useRamp.setState({ picked: idx });
    const p0 = st.points[idx].at;
    const n: Vec3 = view === "3d" ? (ev.shiftKey ? norm(sub([0, 0, 0], [ray(ev).d[0], ray(ev).d[1], 0])) : [0, 0, 1]) : axisN(axis);
    const from = onPlaneN(ray(ev), p0, n);
    const move = (m: PointerEvent) => {
      const q = onPlaneN(ray(m), p0, n);
      if (!q || !from) return;
      let to = add(p0, sub(q, from));
      if (view === "3d" && ev.shiftKey) to = [p0[0], p0[1], to[2]];
      to = snapP(to);
      const pts = useRamp.getState().points.slice();
      if (!pts[idx]) return;
      pts[idx] = { ...pts[idx], at: to };
      // (the last point's height is where the next one goes: Path Z follows it)
      useRamp.setState(idx === pts.length - 1 ? { points: pts, z: to[2] } : { points: pts });
      useEditor.getState().set({});
    };
    // (ends however the press does: let go, or lost to another window or the system)
    holdPointer(ev, { move, end: () => controlsOff(false) });
    return;
  }
  // a click adds a point; a press that's lost (no pointerup here) adds nothing (not captured: a
  // drag here turns or pans the view, whose controls take the pointer)
  holdPointer(ev, {
    capture: false,
    end: (u) => {
      if (!u || Math.hypot(u.clientX - start.x, u.clientY - start.y) > 5) return;
      const cur = useRamp.getState();
      const last = cur.points[cur.points.length - 1]?.at;
      let p: Vec3 | null;
      if (view === "3d") {
        if (hit && hit.kind === "brush") {
          // on something: the ramp stands on it
          p = [hit.point[0], hit.point[1], hit.point[2] + cur.height];
        } else {
          // in the air: at the path's height (Path Z: the last point's, or what was typed there)
          p = onPlaneN(ray(u), [0, 0, cur.z], [0, 0, 1]);
        }
      } else {
        const q = onPlaneN(ray(u), [0, 0, 0], axisN(axis));
        p = q;
        if (q) {
          // the coordinate the view looks along: the path's height in the Top view, else the last point's
          p = [...q] as Vec3;
          p[axis] = axis === 2 ? cur.z : (last?.[axis] ?? 0);
        }
      }
      if (!p) return;
      const pt: RampPoint = {
        at: snapP(p),
        bank: 0,
        radius: cur.curve === "arcs" ? Math.max(512, Math.round(cur.width * 1.5)) : 0,
      };
      useRamp.setState({
        points: [...cur.points, pt],
        picked: cur.points.length,
        z: pt.at[2],
      });
      useEditor.getState().set({});
    },
  });
}

const axisN = (axis: number): Vec3 => [axis === 0 ? 1 : 0, axis === 1 ? 1 : 0, axis === 2 ? 1 : 0];
const norm = (a: Vec3): Vec3 => {
  const l = Math.hypot(...a) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};

const ROLE_COLOR: Record<Face["role"], string> = {
  surf: "#ffcf4a",
  lip: "#9fe07a",
  under: "#8a8f98",
  ends: "#c99a6b",
  joint: "#8a8f98",
  clip: "#4ad6ff",
};

/** The ramp as it will be made (faces by what they are), its path and its points. */
export function RampPreview() {
  const preview = useRamp((s) => s.preview);
  const points = useRamp((s) => s.points);
  const picked = useRamp((s) => s.picked);
  const geo = useMemo(() => {
    if (!preview) return null;
    const by: Record<string, number[]> = {};
    const lines: number[] = [];
    for (const piece of preview.pieces) {
      for (const f of piece.faces) {
        if (f.role === "joint") continue;
        const key = f.role;
        const arr = (by[key] ??= []);
        for (let i = 1; i + 1 < f.points.length; i++) arr.push(...f.points[0], ...f.points[i], ...f.points[i + 1]);
      }
      // the outline: edges between faces that really turn (rounding to the grid splits a curved
      // ramp's faces into very flat folds: drawn, they'd hide the shape in diagonals)
      const edges = new Map<string, { a: Vec3; b: Vec3; n: Vec3[] }>();
      for (const f of piece.faces) {
        const n = faceNormal(f.points);
        for (let i = 0; i < f.points.length; i++) {
          const a = f.points[i];
          const b = f.points[(i + 1) % f.points.length];
          const k = [a.join(","), b.join(",")].sort().join("|");
          const e = edges.get(k) ?? { a, b, n: [] };
          e.n.push(n);
          edges.set(k, e);
        }
      }
      for (const e of edges.values()) {
        if (e.n.length === 2 && dot(e.n[0], e.n[1]) > Math.cos((3 * Math.PI) / 180)) continue;
        lines.push(...e.a, ...e.b);
      }
    }
    const meshes = Object.entries(by).map(([role, a]) => {
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.Float32BufferAttribute(a, 3));
      return { role: role as Face["role"], g };
    });
    const lg = new THREE.BufferGeometry();
    lg.setAttribute("position", new THREE.Float32BufferAttribute(lines, 3));
    return { meshes, lines: lg };
  }, [preview]);
  useEffect(
    () => () => {
      geo?.meshes.forEach((m) => m.g.dispose());
      geo?.lines.dispose();
    },
    [geo],
  );
  const path = useMemo(() => {
    const g = new THREE.BufferGeometry();
    const a: number[] = [];
    for (let i = 0; i + 1 < points.length; i++) a.push(...points[i].at, ...points[i + 1].at);
    g.setAttribute("position", new THREE.Float32BufferAttribute(a, 3));
    return g;
  }, [points]);
  return (
    <group>
      {geo?.meshes.map((m) => (
        <mesh key={m.role} geometry={m.g} renderOrder={4}>
          <meshBasicMaterial color={ROLE_COLOR[m.role]} transparent opacity={m.role === "clip" ? 0.18 : 0.4} side={THREE.DoubleSide} depthWrite={false} />
        </mesh>
      ))}
      {geo && (
        <lineSegments geometry={geo.lines} renderOrder={5}>
          <lineBasicMaterial color={preview?.walkable ? "#ff6a4a" : "#ffe9a8"} transparent opacity={0.85} />
        </lineSegments>
      )}
      <lineSegments geometry={path} renderOrder={6}>
        <lineBasicMaterial color="#4ad6ff" depthTest={false} transparent />
      </lineSegments>
      <Handles points={points} picked={picked} />
    </group>
  );
}

function faceNormal(p: Vec3[]): Vec3 {
  // (Newell's method: any flat polygon)
  let x = 0,
    y = 0,
    z = 0;
  for (let i = 0; i < p.length; i++) {
    const a = p[i],
      b = p[(i + 1) % p.length];
    x += (a[1] - b[1]) * (a[2] + b[2]);
    y += (a[2] - b[2]) * (a[0] + b[0]);
    z += (a[0] - b[0]) * (a[1] + b[1]);
  }
  const l = Math.hypot(x, y, z) || 1;
  return [x / l, y / l, z / l];
}

/** The points' handles: about the same size on screen at any zoom, in every view. */
function Handles({ points, picked }: { points: RampPoint[]; picked: number | null }) {
  const refs = useRef<(THREE.Mesh | null)[]>([]);
  useFrame(({ camera, size }) => {
    for (let i = 0; i < points.length; i++) {
      const m = refs.current[i];
      if (!m) continue;
      let perPx: number;
      if (camera instanceof THREE.OrthographicCamera) perPx = (camera.top - camera.bottom) / camera.zoom / Math.max(1, size.height);
      else {
        const c = camera as THREE.PerspectiveCamera;
        perPx = (m.getWorldPosition(new THREE.Vector3()).distanceTo(c.position) * 2 * Math.tan(((c.fov || 60) * Math.PI) / 360)) / Math.max(1, size.height);
      }
      m.scale.setScalar(perPx * (i === picked ? 8 : 6));
    }
  });
  return (
    <>
      {points.map((p, i) => (
        <mesh key={i} ref={(m) => (refs.current[i] = m)} position={p.at} userData={{ kind: "ramp-pt", index: i }} renderOrder={7}>
          <sphereGeometry args={[1, 14, 10]} />
          <meshBasicMaterial color={i === picked ? "#ff8f3a" : "#4ad6ff"} depthTest={false} transparent />
        </mesh>
      ))}
    </>
  );
}

/** The Ramp tool's own keys: Enter makes the ramp, Escape clears the points, Delete or Backspace
 *  takes away the picked point (else the last), only while the Ramp tool has points and not in a
 *  field, so the editor's own keys work otherwise. The editor's shortcuts leave these keys to it
 *  (Shortcuts.ts asks here first, as it asks the camera): Delete is also the editor's delete,
 *  which would otherwise take the key and delete the map's picked brushes instead (T-017). */
export function rampWantsKey(e: KeyboardEvent): boolean {
  if (useEditor.getState().tool !== "ramp" || !useRamp.getState().points.length) return false;
  // (a question is open, "lose the hand edits?": Enter and Esc are its keys)
  if (sheetOpen()) return false;
  const t = e.target as HTMLElement | null;
  if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.tagName === "SELECT" || t.isContentEditable)) return false;
  if (e.key === "Enter" || e.key === "Escape") return true;
  return (e.key === "Delete" || e.key === "Backspace") && !e.metaKey && !e.ctrlKey;
}

export function useRampKeys() {
  const tool = useEditor((s) => s.tool);
  const ask = useConfirm();
  useEffect(() => {
    if (tool !== "ramp") return;
    const key = (e: KeyboardEvent) => {
      if (!rampWantsKey(e)) return;
      const st = useRamp.getState();
      if (e.key === "Enter") void finishRamp(ask);
      else if (e.key === "Escape") clearRamp();
      else removeRampPoint(st.picked ?? st.points.length - 1);
      e.preventDefault();
      e.stopPropagation();
    };
    window.addEventListener("keydown", key, true);
    return () => window.removeEventListener("keydown", key, true);
  }, [tool, ask]);
}

// ---- the options bar and the Inspector --------------------------------------------------

function Num({ label, title, value, min, max, step = 1, onChange }: { label: ReactNode; title: string; value: number; min: number; max: number; step?: number; onChange: (n: number) => void }) {
  return (
    <label title={title}>
      {label}
      <NumInput min={min} max={max} step={step} value={value} onChange={onChange} />
    </label>
  );
}

/** The tool options bar while the Ramp tool is on. */
export function RampOptions() {
  const s = useRamp();
  const ask = useConfirm();
  const n = s.points.length;
  useRampKeys();
  return (
    <>
      <div className="seg" role="group" aria-label={tr("editor:rampTool.curve")}>
        {(["spline", "arcs"] as const).map((c) => (
          <button
            key={c}
            type="button"
            aria-pressed={s.curve === c}
            title={tr(`editor:rampTool.curveTip_${c}`)}
            // (arcs need each corner's radius: points made without one get a round corner)
            onClick={() =>
              s.set(
                c === "arcs"
                  ? {
                      curve: c,
                      points: s.points.map((q, i) =>
                        i > 0 && i < s.points.length - 1 && !q.radius
                          ? {
                              ...q,
                              radius: Math.max(512, Math.round(s.width * 1.5)),
                            }
                          : q,
                      ),
                    }
                  : { curve: c },
              )
            }
          >
            {tr(`editor:rampTool.curve_${c}`)}
          </button>
        ))}
      </div>
      <Num label={tr("editor:rampTool.angle")} title={tr("editor:rampTool.angleTip")} value={s.angle} min={46} max={80} onChange={(v) => s.set({ angle: v })} />
      <Num label={tr("editor:rampTool.width")} title={tr("editor:rampTool.widthTip")} value={s.width} min={32} max={8192} step={16} onChange={(v) => s.set({ width: v })} />
      <Num label={tr("editor:rampTool.height")} title={tr("editor:rampTool.heightTip")} value={s.height} min={16} max={8192} step={16} onChange={(v) => s.set({ height: v })} />
      <Num label={tr("editor:rampTool.pieces")} title={tr("editor:rampTool.piecesTip")} value={s.segments} min={1} max={64} onChange={(v) => s.set({ segments: Math.round(v) })} />
      <Num label={tr("editor:rampTool.pathHeight")} title={tr("editor:rampTool.pathHeightTip")} value={s.z} min={-4096} max={4096} step={16} onChange={(v) => s.set({ z: v })} />
      {s.error ? (
        <span className="ramp-error-inline" title={s.error}>
          {s.error}
        </span>
      ) : (
        <span className="muted editor-option-note">
          {n === 0
            ? tr("editor:rampTool.clickToStart")
            : n === 1
              ? tr("editor:rampTool.clickNext")
              : s.editing != null
                ? tr("editor:rampTool.editingNote", { name: s.editingName })
                : tr("editor:rampTool.pointsSoFar", { count: n })}
        </span>
      )}
      {n >= 2 && (
        <BusyButton
          className="btn primary"
          busy={s.busy}
          disabled={!!s.error}
          label={s.editing != null ? tr("editor:rampTool.apply") : tr("editor:rampTool.make")}
          busyLabel={tr("editor:rampTool.saving")}
          onClick={() => void finishRamp(ask)}
        />
      )}
      {(n > 0 || s.editing != null) && (
        <button type="button" className="btn" onClick={clearRamp}>
          {tr("editor:rampTool.cancel")}
        </button>
      )}
    </>
  );
}

const TEX_KEYS: (keyof RampTextures)[] = ["surf", "lip", "under", "ends"];

/** The Inspector while the Ramp tool is on: every setting, the points, the result and the budget. */
export function RampPanel() {
  const s = useRamp();
  const tex = useEditor((x) => x.texture);
  const p = s.preview;
  const textures = s.textures ?? { surf: tex, lip: tex, under: tex, ends: tex };
  const setPoint = (i: number, part: Partial<RampPoint>) =>
    s.set({
      points: s.points.map((q, k) => (k === i ? { ...q, ...part } : q)),
      // (the last point's height is where the next one goes: Path Z follows it)
      ...(part.at && i === s.points.length - 1 ? { z: part.at[2] } : {}),
    });
  return (
    <section className="tools-panel ramp-panel" data-testid="ramp-panel">
      <h3>{s.editing != null ? tr("editor:rampTool.editingTitle", { name: s.editingName }) : tr("editor:rampTool.title")}</h3>
      <p className="small-note muted">{tr("editor:rampTool.help")}</p>
      {s.editing != null && <p className="small-note">{tr("editor:rampTool.editingHidden")}</p>}
      {s.error && (
        <p className="ramp-error" role="alert">
          {s.error}
        </p>
      )}
      <div className="editor-row ramp-fields">
        <label className="editor-field" title={tr("editor:rampTool.sidesTip")}>
          {tr("editor:rampTool.sides")}
          <select value={s.sides} onChange={(e) => s.set({ sides: e.target.value as RampSpec["sides"] })}>
            <option value="both">{tr("editor:rampTool.sides_both")}</option>
            <option value="left">{tr("editor:rampTool.sides_left")}</option>
            <option value="right">{tr("editor:rampTool.sides_right")}</option>
          </select>
        </label>
        <label className="editor-field" title={tr("editor:rampTool.lipTip")}>
          {tr("editor:rampTool.lip")}
          <NumInput min={0} max={1024} step={8} value={s.lip} onChange={(lip) => s.set({ lip })} />
        </label>
        <label className="editor-field" title={tr("editor:rampTool.gridTip")}>
          {tr("editor:rampTool.grid")}
          <select value={s.grid} onChange={(e) => s.set({ grid: Number(e.target.value) })}>
            {[1, 2, 4, 8, 16].map((g) => (
              <option key={g} value={g}>
                {g}
              </option>
            ))}
          </select>
        </label>
        <label className="editor-field" title={tr("editor:rampTool.capTip")}>
          {tr("editor:rampTool.cap")}
          <select value={s.cap} onChange={(e) => s.set({ cap: e.target.value as RampSpec["cap"] })}>
            {(["none", "start", "end", "both"] as const).map((c) => (
              <option key={c} value={c}>
                {tr(`editor:rampTool.cap_${c}`)}
              </option>
            ))}
          </select>
        </label>
        <label className="editor-check" title={tr("editor:rampTool.clipTip")}>
          <input type="checkbox" checked={s.clip} onChange={(e) => s.set({ clip: e.target.checked })} /> {tr("editor:rampTool.clip")}
        </label>
      </div>
      <h4>{tr("editor:rampTool.points")}</h4>
      {s.points.length === 0 ? (
        <p className="small-note muted">{tr("editor:rampTool.noPoints")}</p>
      ) : (
        <table className="ramp-points">
          <thead>
            <tr>
              <th>#</th>
              <th>X</th>
              <th>Y</th>
              <th>Z</th>
              <th title={tr("editor:rampTool.bankTip")}>{tr("editor:rampTool.bank")}</th>
              {s.curve === "arcs" && <th title={tr("editor:rampTool.radiusTip")}>{tr("editor:rampTool.radius")}</th>}
              <th />
            </tr>
          </thead>
          <tbody>
            {s.points.map((q, i) => (
              <tr key={i} className={i === s.picked ? "picked" : undefined} onClick={() => s.set({ picked: i })}>
                <td>{i + 1}</td>
                {[0, 1, 2].map((a) => (
                  <td key={a}>
                    <NumInput
                      step={16}
                      min={-8192}
                      max={8192}
                      value={q.at[a]}
                      aria-label={`${["X", "Y", "Z"][a]} ${i + 1}`}
                      onChange={(n) =>
                        setPoint(i, {
                          at: q.at.map((v, k) => (k === a ? n : v)) as Vec3,
                        })
                      }
                    />
                  </td>
                ))}
                <td>
                  <NumInput
                    min={-30}
                    max={30}
                    value={q.bank}
                    aria-label={`${tr("editor:rampTool.bank")} ${i + 1}`}
                    onChange={(bank) => setPoint(i, { bank })}
                  />
                </td>
                {s.curve === "arcs" && (
                  <td>
                    <NumInput
                      min={0}
                      max={8192}
                      step={32}
                      value={q.radius}
                      disabled={i === 0 || i === s.points.length - 1}
                      aria-label={`${tr("editor:rampTool.radius")} ${i + 1}`}
                      onChange={(radius) => setPoint(i, { radius })}
                    />
                  </td>
                )}
                <td>
                  <button
                    type="button"
                    className="btn small"
                    title={tr("editor:rampTool.removePoint")}
                    aria-label={tr("editor:rampTool.removePoint")}
                    onClick={(e) => (e.stopPropagation(), removeRampPoint(i))}
                  >
                    ×
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      <h4>{tr("editor:rampTool.textures")}</h4>
      <div className="ramp-textures">
        {TEX_KEYS.map((k) => (
          <label key={k} className="editor-field" title={tr(`editor:rampTool.texTip_${k}`)}>
            {tr(`editor:rampTool.tex_${k}`)}
            <span className="ramp-tex">
              <input
                type="text"
                maxLength={15}
                spellCheck={false}
                value={textures[k]}
                onChange={(e) =>
                  s.set({
                    textures: {
                      ...textures,
                      [k]: e.target.value.trim().toUpperCase(),
                    },
                  })
                }
              />
              <button type="button" className="btn small" title={tr("editor:rampTool.useCurrentTip", { tex })} onClick={() => s.set({ textures: { ...textures, [k]: tex } })}>
                {tr("editor:rampTool.useCurrent")}
              </button>
            </span>
          </label>
        ))}
      </div>
      {p && <RampResultView p={p} />}
    </section>
  );
}

function RampResultView({ p }: { p: Preview }) {
  const pieces = p.pieces.filter((x) => x.kind === "ramp").length;
  return (
    <>
      <h4>{tr("editor:rampTool.result")}</h4>
      <ul className="ramp-facts">
        <li>
          {tr("editor:rampTool.factPieces", {
            count: pieces,
            brushes: p.cost.brushes,
          })}
        </li>
        <li>{p.joints ? tr("editor:rampTool.factJoints", { count: p.joints }) : tr("editor:rampTool.factNoJoints")}</li>
        <li>
          {p.angle[0] === p.angle[1]
            ? tr("editor:rampTool.factAngle", { a: p.angle[0] })
            : tr("editor:rampTool.factAngles", {
                lo: p.angle[0],
                hi: p.angle[1],
              })}
        </li>
        <li>
          {tr("editor:rampTool.factLength", {
            length: p.length,
            rounding: p.rounding,
          })}
        </li>
      </ul>
      {p.notes.map((n, i) => (
        <p key={i} className="ramp-error" role="alert">
          {n}
        </p>
      ))}
      <h4 title={p.budget.basis}>{tr("editor:rampTool.budget")}</h4>
      <div className="ramp-budget">
        {p.budget.bars.map((b) => (
          <div
            key={b.name}
            className={`ramp-bar ${b.status}`}
            title={tr("editor:rampTool.barTip", {
              ramp: b.ramp,
              map: b.map,
              max: b.max,
            })}
          >
            <span className="ramp-bar-name">{tr(`editor:rampTool.bar_${b.name}`)}</span>
            <span className="ramp-bar-track">
              <span className="ramp-bar-fill" style={{ width: `${Math.min(100, b.percent)}%` }} />
            </span>
            <span className="ramp-bar-num">
              {tr("editor:rampTool.barNum", {
                ramp: b.ramp,
                percent: b.percent,
              })}
            </span>
          </div>
        ))}
      </div>
      <p className="small-note muted">{p.budget.basis}</p>
      {p.budget.tips.map((t, i) => (
        <p key={i} className="small-note">
          {t}
        </p>
      ))}
      <p className="small-note muted">{tr("editor:rampTool.botsNote")}</p>
    </>
  );
}

/** In the Inspector when a ramp is picked: what it is, Edit ramp, Keep as brushes. */
export function RampSelected({ groups }: { groups: { id: number; name: string }[] }) {
  const busy = useRef(false);
  if (!groups.length) return null;
  return (
    <div className="ramp-selected" data-testid="ramp-selected">
      {groups.map((g) => (
        <div key={g.id} className="editor-row">
          <span>{g.name === tr("editor:rampTool.title") ? g.name : tr("editor:rampTool.selected", { name: g.name })}</span>
          <button type="button" className="btn small" onClick={() => void editRamp(g.id)}>
            {tr("editor:rampTool.edit")}
          </button>
          <button
            type="button"
            className="btn small"
            title={tr("editor:rampTool.keepTip")}
            onClick={async () => {
              if (busy.current) return;
              busy.current = true;
              try {
                await rampCmd({ op: "keep_brushes", group: g.id });
              } finally {
                busy.current = false;
              }
            }}
          >
            {tr("editor:rampTool.keep")}
          </button>
        </div>
      ))}
    </div>
  );
}
