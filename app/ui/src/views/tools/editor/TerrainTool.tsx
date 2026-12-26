// The terrain tool (K): make rolling ground, sculpt it with a brush, paint it by slope or by hand,
// see what's too steep to walk and what it costs the compiler. The ground is plain GoldSrc brushes
// (each cell two triangular prisms) kept together as one terrain group; the app does the work
// (editor/terrain.rs) and this page sends the strokes and draws the brush, the area and the
// too-steep faces.

import { Html } from "@react-three/drei";
import { useEffect, useMemo, useRef, useState } from "react";
import * as THREE from "three";
import { BusyButton, Info, Sheet } from "../../../ui";
import { NumInput } from "../../../numInput";
import { NumBox } from "../../../numberSlider";
import { serverText, tr } from "../../../i18n";
import type { Vec3 } from "../viewer/coords";
import { texUrl } from "./editorApi";
import { Line } from "./StableLine";
import { snap, useEditor, type ViewId } from "./store";
import { holdPointer } from "../common/pointerHold";
import { pickedTerrain, rayGround, groundAt, terrainOfBrush, useTerrain, type Budget, type SculptTool, type SlopeRule, type TerrainInfo } from "./terrainStore";

type Ray = { o: Vec3; d: Vec3 };

export type TerrainDown = {
  ev: PointerEvent;
  /** the brush and point under the mouse, when it's a brush */
  hitBrush: number | null;
  hitPoint: Vec3 | null;
  ray: (e: { clientX: number; clientY: number }) => Ray;
  view: ViewId;
  axis: number;
  controlsOff: (off: boolean) => void;
  invalidate: () => void;
};

const SCULPTS: { id: SculptTool; colour: string }[] = [
  { id: "raise", colour: "#7dffb0" },
  { id: "lower", colour: "#ff9f5a" },
  { id: "flatten", colour: "#5ab8ff" },
  { id: "smooth", colour: "#7ee8ff" },
  { id: "noise", colour: "#c79bff" },
  { id: "walkable", colour: "#ffd84a" },
];
const sculptLabel = (t: SculptTool) => tr(`editor:terrain.tool.${t}`);
const sculptTip = (t: SculptTool) => tr(`editor:terrain.tip.${t}`);
const CELLS = [32, 64, 128, 256];
/** Raise, Lower and Smooth keep working while the mouse is held still. */
const REPEATS: SculptTool[] = ["raise", "lower", "smooth"];

function onPlaneZ(r: Ray, z: number): Vec3 | null {
  if (Math.abs(r.d[2]) < 1e-6) return null;
  const t = (z - r.o[2]) / r.d[2];
  if (t < 0) return null;
  return [r.o[0] + r.d[0] * t, r.o[1] + r.d[1] * t, z];
}

/** Where the brush is: on the terrain's ground under the mouse, else on what was clicked. */
function groundPoint(info: TerrainInfo | null, r: Ray, fallback: Vec3 | null): Vec3 | null {
  if (info) {
    const p = rayGround(info, r.o, r.d);
    if (p) return p;
  }
  return fallback;
}

let strokeCounter = 0;

/** Sends a stroke's dabs as they come, one request at a time (each step folds into one undo step). */
function strokeSender(base: Record<string, unknown>, group: number) {
  const drag = `terrain-${Date.now()}-${++strokeCounter}`;
  let pending: [number, number][] = [];
  let busy = false;
  let failed = false;
  let sent = 0;
  let report: { pieces: number; clamped: number; steep: number; changed: number; healed: number } | null = null;
  let done: (() => void) | null = null;
  const run = async () => {
    if (busy) return;
    busy = true;
    while (pending.length && !failed) {
      const dabs = pending;
      pending = [];
      const r = await useEditor.getState().cmd({ ...base, group, dabs, drag }, { doc: false, quiet: true });
      if (r.error) {
        failed = true;
        useEditor.getState().notify(serverText(r), true);
      } else {
        sent += dabs.length;
        report = (r as { terrain?: { report?: typeof report } }).terrain?.report ?? report;
        void useTerrain.getState().refresh(group);
      }
    }
    busy = false;
    done?.();
  };
  return {
    add(d: [number, number][]) {
      if (failed || !d.length) return;
      pending.push(...d);
      void run();
    },
    async finish() {
      if (busy) await new Promise<void>((res) => (done = res));
      return { sent, report, failed };
    },
  };
}

/** A press with the terrain tool. */
export function terrainDown(c: TerrainDown) {
  const ts = useTerrain.getState();
  const s = useEditor.getState();
  if (ts.mode === "create") return createDrag(c);
  if (ts.mode === "paint" && ts.paintMode === "slope") {
    s.notify(tr("editor:terrain.slopeUsesPanel"));
    return;
  }
  const group = (c.hitBrush != null ? terrainOfBrush(c.hitBrush) : null) ?? ts.group ?? pickedTerrain();
  if (group == null) {
    s.notify(tr("editor:terrain.noTerrainHere"), true);
    return;
  }
  const info = ts.info?.group === group ? ts.info : null;
  if (!info) void ts.refresh(group);
  const first = groundPoint(info, c.ray(c.ev), c.hitPoint);
  if (!first) return;
  c.controlsOff(true);
  const base: Record<string, unknown> =
    ts.mode === "sculpt"
      ? { op: "terrain_sculpt", tool: ts.brush, radius: ts.radius, strength: ts.strength, falloff: ts.falloff, height: ts.brush === "flatten" ? ts.flatHeight ?? undefined : undefined, seed: Math.floor(Math.random() * 1e9) }
      : { op: "terrain_paint", mode: ts.paintMode, radius: ts.radius, texture: s.texture };
  const sender = strokeSender(base, group);
  const spacing = Math.max(4, ts.radius * 0.25);
  let last: Vec3 = first;
  let cursor: Vec3 = first;
  sender.add([[first[0], first[1]]]);
  useTerrain.setState({ cursor: first, stroking: true });
  // Raise, Lower and Smooth keep working while held still: one dab for every 90 ms held, by the
  // clock (a busy page runs the timer late, and holding still then built half the hill: WebKit on a
  // big map), at most ten at once after a long stall
  let dabbed = performance.now();
  const repeat =
    ts.mode === "sculpt" && REPEATS.includes(ts.brush)
      ? window.setInterval(() => {
          const due = Math.floor((performance.now() - dabbed) / 90);
          if (due < 1) return;
          dabbed += due * 90;
          sender.add(Array.from({ length: Math.min(due, 10) }, (): [number, number] => [cursor[0], cursor[1]]));
        }, 90)
      : 0;
  const move = (m: PointerEvent) => {
    const t = useTerrain.getState();
    const p = groundPoint(t.info?.group === group ? t.info : null, c.ray(m), null) ?? onPlaneZ(c.ray(m), last[2]);
    if (!p) return;
    cursor = p;
    useTerrain.setState({ cursor: p });
    const dx = p[0] - last[0];
    const dy = p[1] - last[1];
    const dist = Math.hypot(dx, dy);
    if (dist < spacing) return;
    const n = Math.floor(dist / spacing);
    const dabs: [number, number][] = [];
    for (let i = 1; i <= n; i++) dabs.push([last[0] + (dx * i * spacing) / dist, last[1] + (dy * i * spacing) / dist]);
    last = [dabs[dabs.length - 1][0], dabs[dabs.length - 1][1], p[2]];
    sender.add(dabs);
    c.invalidate();
  };
  // (the stroke ends however the press does: let go, or lost to another window or the system;
  // what was sent so far is kept as the one undo step)
  const end = async () => {
    if (repeat) window.clearInterval(repeat);
    c.controlsOff(false);
    const r = await sender.finish();
    const e = useEditor.getState();
    try {
      if (r.sent) {
        await e.refreshDoc();
        e.refreshChecks();
        await useTerrain.getState().refresh(group);
      }
    } finally {
      // (the stroke is over once the page has the map as it left it: undo, redo and the next stroke see it)
      useTerrain.setState({ stroking: false });
    }
    if (r.report) {
      const rep = r.report;
      useTerrain.setState({
        last: [
          tr("editor:terrain.report.pieces", { count: rep.pieces }),
          rep.steep ? tr("editor:terrain.report.steep", { count: rep.steep }) : tr("editor:terrain.report.allWalkable"),
          rep.clamped ? tr("editor:terrain.report.clamped", { count: rep.clamped }) : "",
          rep.changed ? tr("editor:terrain.report.changed", { count: rep.changed }) : "",
        ]
          .filter(Boolean)
          .join(" "),
      });
    }
  };
  holdPointer(c.ev, { move, end: () => void end() });
}

/** Create: drag the area on the ground (the 3D view or the top view). */
function createDrag(c: TerrainDown) {
  const ts = useTerrain.getState();
  if (c.axis !== 2) {
    useEditor.getState().notify(tr("editor:terrain.dragInTop"), true);
    return;
  }
  const z = ts.height;
  const a = onPlaneZ(c.ray(c.ev), z);
  if (!a) return;
  const sa: Vec3 = [snap(a[0]), snap(a[1]), z];
  c.controlsOff(true);
  const areaOf = (b: Vec3) => ({ x0: Math.min(sa[0], b[0]), y0: Math.min(sa[1], b[1]), x1: Math.max(sa[0], b[0]), y1: Math.max(sa[1], b[1]) });
  const move = (m: PointerEvent) => {
    const p = onPlaneZ(c.ray(m), z);
    if (!p) return;
    useTerrain.getState().set({ area: areaOf([snap(p[0]), snap(p[1]), z]) });
    c.invalidate();
  };
  // (a lost press keeps the area drawn so far, as letting go does)
  holdPointer(c.ev, {
    move,
    end: () => {
      c.controlsOff(false);
      const ar = useTerrain.getState().area;
      if (ar && (ar.x1 - ar.x0 < 1 || ar.y1 - ar.y0 < 1)) useTerrain.getState().set({ area: null });
    },
  });
}

/** The mouse moving with the terrain tool (no button): the brush's ring follows the ground. */
export function terrainHover(e: PointerEvent, ray: (e: { clientX: number; clientY: number }) => Ray, fallback: Vec3 | null) {
  const ts = useTerrain.getState();
  if (ts.stroking || ts.mode === "create") return;
  const p = groundPoint(ts.info, ray(e), fallback);
  const old = ts.cursor;
  if (!p) {
    if (old) useTerrain.setState({ cursor: null });
    return;
  }
  if (!old || Math.abs(old[0] - p[0]) + Math.abs(old[1] - p[1]) + Math.abs(old[2] - p[2]) > 0.5) useTerrain.setState({ cursor: p });
}

/** Makes the terrain at hand: the picked one (or the only one), kept up with edits and undo. */
export function useTerrainSync() {
  const tool = useEditor((s) => s.tool);
  const sel = useEditor((s) => s.sel);
  const rev = useEditor((s) => s.doc?.revision);
  useEffect(() => {
    if (tool !== "terrain") return;
    const g = pickedTerrain() ?? useTerrain.getState().group;
    void useTerrain.getState().refresh(g);
  }, [tool, sel, rev]);
}

// ---- in the views ------------------------------------------------------------------------

/** The brush's ring, the create area and the faces too steep to walk. */
export function TerrainOverlay() {
  const tool = useEditor((s) => s.tool);
  useTerrainSync();
  if (tool !== "terrain") return null;
  return (
    <group>
      <SteepFaces />
      <BrushRing />
      <CreateArea />
    </group>
  );
}

function BrushRing() {
  const cursor = useTerrain((s) => s.cursor);
  const mode = useTerrain((s) => s.mode);
  const brush = useTerrain((s) => s.brush);
  const radius = useTerrain((s) => s.radius);
  const falloff = useTerrain((s) => s.falloff);
  const info = useTerrain((s) => s.info);
  const paintMode = useTerrain((s) => s.paintMode);
  if (!cursor || mode === "create" || (mode === "paint" && paintMode === "slope")) return null;
  const colour = mode === "paint" ? (paintMode === "erase" ? "#ff7a7a" : "#ffffff") : SCULPTS.find((x) => x.id === brush)?.colour ?? "#ffffff";
  const ring = (r: number) => {
    const pts: Vec3[] = [];
    for (let i = 0; i <= 64; i++) {
      const a = (i / 64) * Math.PI * 2;
      const x = cursor[0] + Math.cos(a) * r;
      const y = cursor[1] + Math.sin(a) * r;
      const z = (info ? groundAt(info, x, y) : null) ?? cursor[2];
      pts.push([x, y, z + 2]);
    }
    return pts;
  };
  const core = radius * (1 - falloff);
  return (
    <group>
      <Line points={ring(radius)} color={colour} lineWidth={2} depthTest={false} renderOrder={11} />
      {core > 2 && mode === "sculpt" && <Line points={ring(core)} color={colour} lineWidth={1} dashed dashSize={10} gapSize={8} depthTest={false} renderOrder={11} />}
      <mesh position={[cursor[0], cursor[1], cursor[2] + 2]} renderOrder={11}>
        <sphereGeometry args={[3, 10, 8]} />
        <meshBasicMaterial color={colour} depthTest={false} />
      </mesh>
    </group>
  );
}

function CreateArea() {
  const mode = useTerrain((s) => s.mode);
  const area = useTerrain((s) => s.area);
  const cell = useTerrain((s) => s.cell);
  const height = useTerrain((s) => s.height);
  const estimate = useTerrain((s) => s.estimate);
  const bad = useTerrain((s) => s.estimateError);
  if (mode !== "create" || !area) return null;
  // (only a good estimate places the grid: an area that can't be made is drawn as typed, in red)
  const est = bad || !estimate || estimate.error ? null : estimate;
  // the grid it'll get (rounded to whole cells, as the app makes it)
  const cols = est?.cols ?? Math.max(1, Math.round((area.x1 - area.x0) / cell));
  const rows = est?.rows ?? Math.max(1, Math.round((area.y1 - area.y0) / cell));
  const x0 = est?.origin?.[0] ?? Math.round(area.x0);
  const y0 = est?.origin?.[1] ?? Math.round(area.y0);
  const x1 = x0 + cols * cell;
  const y1 = y0 + rows * cell;
  const z = height + 1;
  const lines: Vec3[][] = [];
  const every = Math.max(1, Math.ceil(Math.max(cols, rows) / 48));
  for (let c = 0; c <= cols; c += every) lines.push([[x0 + c * cell, y0, z], [x0 + c * cell, y1, z]]);
  for (let r = 0; r <= rows; r += every) lines.push([[x0, y0 + r * cell, z], [x1, y0 + r * cell, z]]);
  const status = bad ? "red" : est?.budget?.status ?? "green";
  const colour = status === "red" ? "#ff6a6a" : status === "yellow" ? "#ffd84a" : "#7dffb0";
  return (
    <group>
      <Line points={[[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z], [x0, y0, z]]} color={colour} lineWidth={2.5} depthTest={false} renderOrder={10} />
      {lines.map((l, i) => (
        <Line key={i} points={l} color={colour} lineWidth={0.75} transparent opacity={0.55} depthTest={false} renderOrder={10} />
      ))}
      <Html position={[(x0 + x1) / 2, (y0 + y1) / 2, z]} center zIndexRange={[5, 0]} style={{ pointerEvents: "none" }}>
        <span className={`editor-measure${bad ? " terrain-area-bad" : ""}`} data-testid="terrain-area-label">
          {bad ?? tr("editor:terrain.areaLabel", { cols, rows, brushes: (cols * rows * 2).toLocaleString("en-US") })}
        </span>
      </Html>
    </group>
  );
}

/** Red over every face too steep to walk (normal z under 0.7). */
function SteepFaces() {
  const info = useTerrain((s) => s.info);
  const show = useTerrain((s) => s.showSteep);
  const geo = useMemo(() => {
    if (!info?.heights || !show) return null;
    const h = info.heights;
    const w = info.cols + 1;
    const holes = new Set(info.holeTris ?? []);
    const pos: number[] = [];
    const at = (c: number, r: number): Vec3 => [info.origin[0] + c * info.cell, info.origin[1] + r * info.cell, h[r * w + c] + 1];
    for (let r = 0; r < info.rows; r++)
      for (let c = 0; c < info.cols; c++)
        for (let tri = 0; tri < 2; tri++) {
          if (holes.has((r * info.cols + c) * 2 + tri)) continue;
          const even = (c + r) % 2 === 0;
          const k: [number, number][] = even ? (tri === 0 ? [[c, r], [c + 1, r], [c + 1, r + 1]] : [[c, r], [c + 1, r + 1], [c, r + 1]]) : tri === 0 ? [[c, r], [c + 1, r], [c, r + 1]] : [[c + 1, r], [c + 1, r + 1], [c, r + 1]];
          const p = k.map(([x, y]) => at(x, y));
          const u = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
          const v = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
          const n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
          const nz = n[2] / (Math.hypot(n[0], n[1], n[2]) || 1);
          if (nz >= info.steep.limitNormalZ) continue;
          for (const q of p) pos.push(q[0], q[1], q[2]);
        }
    if (!pos.length) return null;
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(pos, 3));
    return g;
  }, [info, show]);
  useEffect(() => () => geo?.dispose(), [geo]);
  if (!geo) return null;
  return (
    <mesh geometry={geo} renderOrder={8} raycast={() => null}>
      <meshBasicMaterial color="#ff3b3b" transparent opacity={0.42} side={THREE.DoubleSide} depthWrite={false} polygonOffset polygonOffsetFactor={-2} polygonOffsetUnits={-2} />
    </mesh>
  );
}

// ---- the options bar -----------------------------------------------------------------------

export function TerrainOptions() {
  const t = useTerrain();
  const texture = useEditor((s) => s.texture);
  return (
    <>
      <div className="seg" role="group" aria-label={tr("editor:terrain.mode")}>
        {(["create", "sculpt", "paint"] as const).map((m) => (
          <button key={m} type="button" aria-pressed={t.mode === m} title={tr(`editor:terrain.modeTip.${m}`)} onClick={() => t.set({ mode: m })}>
            {tr(`editor:terrain.modeName.${m}`)}
          </button>
        ))}
      </div>
      {t.mode === "sculpt" && (
        <div className="seg" role="group" aria-label={tr("editor:terrain.brush")}>
          {SCULPTS.map((x) => (
            <button key={x.id} type="button" aria-pressed={t.brush === x.id} title={sculptTip(x.id)} onClick={() => t.set({ brush: x.id })}>
              <span className="terrain-dot" style={{ background: x.colour }} aria-hidden="true" />
              {sculptLabel(x.id)}
            </button>
          ))}
        </div>
      )}
      {t.mode === "paint" && (
        <div className="seg" role="group" aria-label={tr("editor:terrain.paintHow")}>
          {(["brush", "erase", "slope"] as const).map((m) => (
            <button key={m} type="button" aria-pressed={t.paintMode === m} title={tr(`editor:terrain.paintTip.${m}`)} onClick={() => t.set({ paintMode: m })}>
              {tr(`editor:terrain.paintName.${m}`)}
            </button>
          ))}
        </div>
      )}
      {(t.mode === "sculpt" || (t.mode === "paint" && t.paintMode !== "slope")) && (
        <>
          <label title={tr("editor:terrain.radiusTip")}>
            {tr("editor:terrain.radius")}
            <input type="range" min={16} max={2048} step={16} value={t.radius} onChange={(e) => t.set({ radius: Number(e.target.value) })} aria-label={tr("editor:terrain.radius")} />
            <NumBox className="terrain-num nsl-fill" min={8} max={8192} step={16} snap={1} value={t.radius} label={tr("editor:terrain.radius")} onChange={(radius) => t.set({ radius })} />
          </label>
        </>
      )}
      {t.mode === "sculpt" && (
        <>
          <label title={tr("editor:terrain.strengthTip")}>
            {tr("editor:terrain.strength")}
            <input type="range" min={0.05} max={1} step={0.05} value={t.strength} onChange={(e) => t.set({ strength: Number(e.target.value) })} aria-label={tr("editor:terrain.strength")} />
            <NumBox value={t.strength} min={0.05} max={1} step={0.05} scale={100} suffix="%" label={tr("editor:terrain.strength")} onChange={(strength) => t.set({ strength })} />
          </label>
          <label title={tr("editor:terrain.falloffTip")}>
            {tr("editor:terrain.falloff")}
            <input type="range" min={0} max={1} step={0.05} value={t.falloff} onChange={(e) => t.set({ falloff: Number(e.target.value) })} aria-label={tr("editor:terrain.falloff")} />
            <NumBox value={t.falloff} min={0} max={1} step={0.05} scale={100} suffix="%" label={tr("editor:terrain.falloff")} onChange={(falloff) => t.set({ falloff })} />
          </label>
          {t.brush === "flatten" && (
            <label title={tr("editor:terrain.flatTip")}>
              {tr("editor:terrain.flatTo")}
              <NumInput className="terrain-num" placeholder={tr("editor:terrain.flatAuto")} min={-4096} max={4096} value={t.flatHeight} onChange={(flatHeight) => t.set({ flatHeight })} onEmpty={() => t.set({ flatHeight: null })} />
            </label>
          )}
        </>
      )}
      {t.mode === "paint" && t.paintMode === "brush" && (
        <span className="editor-current-tex" title={tr("editor:terrain.paintTexTip")}>
          <img src={texUrl(texture)} alt="" onError={(e) => (e.currentTarget.style.visibility = "hidden")} onLoad={(e) => (e.currentTarget.style.visibility = "visible")} />
          {texture}
        </span>
      )}
      {t.mode === "create" && (
        <>
          <label title={tr("editor:terrain.cellTip")}>
            {tr("editor:terrain.cell")}
            <select value={t.cell} onChange={(e) => t.set({ cell: Number(e.target.value) })}>
              {CELLS.map((c) => (
                <option key={c} value={c}>
                  {c}
                </option>
              ))}
            </select>
          </label>
          <label title={tr("editor:terrain.heightTip")}>
            {tr("editor:terrain.height")}
            <NumInput className="terrain-num" min={-4000} max={4000} step={16} value={t.height} onChange={(height) => t.set({ height })} />
          </label>
          <span className="muted">{t.area ? tr("editor:terrain.areaReady") : tr("editor:terrain.dragArea")}</span>
        </>
      )}
      {t.mode !== "create" && (
        <label className="editor-check" title={tr("editor:terrain.showSteepTip")}>
          <input type="checkbox" checked={t.showSteep} onChange={(e) => t.set({ showSteep: e.target.checked })} /> {tr("editor:terrain.showSteep")}
        </label>
      )}
      {t.last && t.mode !== "create" && <span className="muted editor-option-note">{t.last}</span>}
    </>
  );
}

// ---- the panel (Inspect, while the tool is on) ---------------------------------------------

export function BudgetTable({ b }: { b: Budget }) {
  return (
    <div className="terrain-budget">
      <table>
        <tbody>
          {b.rows.map((r) => (
            <tr key={r.id} className={`terrain-b-${r.status}`}>
              <th scope="row">{serverText(r, "name")}</th>
              <td className="mono">
                {Math.round(r.total).toLocaleString()} / {r.max.toLocaleString()}
              </td>
              <td className="terrain-bar-cell">
                <span className="terrain-bar" aria-hidden="true">
                  <span style={{ width: `${Math.min(100, r.pct)}%` }} />
                </span>
                <span className="mono">{r.pct}%</span>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      <p className="small-note muted">{tr("editor:terrain.budgetBasis")}</p>
    </div>
  );
}

function Suggestion({ b, onCell }: { b: Budget; onCell?: (cell: number) => void }) {
  if (!b.suggest) return null;
  return (
    <div className={`terrain-suggest terrain-b-${b.status}`} role="status">
      <p>{serverText(b.suggest, "text")}</p>
      {onCell && (
        <button type="button" className="btn small" onClick={() => onCell(b.suggest!.cell)}>
          {tr("editor:terrain.useCell", { cell: b.suggest.cell })}
        </button>
      )}
    </div>
  );
}

export function TerrainPanel() {
  const mode = useTerrain((s) => s.mode);
  const stroking = useTerrain((s) => s.stroking);
  useTerrainSync();
  return (
    <div className="terrain-panel" data-testid="terrain-panel" data-stroking={stroking ? "1" : "0"}>
      <div className="row">
        <h3>{tr("editor:terrain.title")}</h3>
        <Info text={tr("editor:terrain.what")} />
        <span className="push" />
        <button type="button" className="btn small" onClick={() => openTerrainHelp()}>
          {tr("editor:terrain.help")}
        </button>
      </div>
      {mode === "create" ? <CreateSection /> : <EditSection />}
    </div>
  );
}

function openTerrainHelp() {
  void import("./p5store").then(({ useP5 }) => useP5.getState().set({ dialog: "terrain" }));
}

function CreateSection() {
  const t = useTerrain();
  const [busy, setBusy] = useState(false);
  const a = t.area;
  const setArea = (k: "x0" | "y0" | "x1" | "y1", v: number) => {
    const cur = a ?? { x0: -512, y0: -512, x1: 512, y1: 512 };
    t.set({ area: { ...cur, [k]: v } });
  };
  const est = t.estimate;
  const bad = t.estimateError;
  const create = async () => {
    if (!a) return;
    setBusy(true);
    const s = useEditor.getState();
    const r = await s.cmd({ op: "terrain_create", min: [a.x0, a.y0], max: [a.x1, a.y1], cell: t.cell, height: t.height, depth: t.depth, detail: t.detail });
    setBusy(false);
    const g = (r as { terrain?: { group?: number } }).terrain?.group;
    if (!r.error && g != null) {
      // (not picked: the selection's outline would hide the ground being sculpted)
      s.select({ brushes: [], entities: [], face: null });
      useTerrain.getState().set({ area: null, mode: "sculpt", group: g, last: null });
      await useTerrain.getState().refresh(g);
    }
  };
  return (
    <>
      <p className="small-note">{tr("editor:terrain.createHow")}</p>
      <div className="terrain-grid2">
        {(["x0", "y0", "x1", "y1"] as const).map((k) => (
          <label key={k}>
            {tr(`editor:terrain.area.${k}`)}
            <NumInput step={t.cell} min={-4096} max={4096} value={a ? a[k] : null} placeholder={tr("editor:terrain.dragOrType")} onChange={(v) => setArea(k, v)} />
          </label>
        ))}
        <label title={tr("editor:terrain.cellTip")}>
          {tr("editor:terrain.cell")}
          <select value={t.cell} onChange={(e) => t.set({ cell: Number(e.target.value) })}>
            {CELLS.map((c) => (
              <option key={c} value={c}>
                {c}
              </option>
            ))}
          </select>
        </label>
        <label title={tr("editor:terrain.heightTip")}>
          {tr("editor:terrain.height")}
          <NumInput step={16} min={-4000} max={4000} value={t.height} onChange={(height) => t.set({ height })} />
        </label>
        <label title={tr("editor:terrain.depthTip")}>
          {tr("editor:terrain.depth")}
          <NumInput min={8} max={4096} step={16} value={t.depth} onChange={(depth) => t.set({ depth })} />
        </label>
      </div>
      <label className="editor-check" title={tr("editor:terrain.detailTip")}>
        <input type="checkbox" checked={t.detail} onChange={(e) => t.set({ detail: e.target.checked })} /> {tr("editor:terrain.detail")}
      </label>
      <p className="small-note muted">{t.detail ? tr("editor:terrain.detailOn") : tr("editor:terrain.detailOff")}</p>
      {est && !bad && (
        <>
          <p className="small-note">{tr("editor:terrain.willMake", { cols: est.cols, rows: est.rows, w: est.size[0], h: est.size[1], brushes: est.brushes.toLocaleString("en-US") })}</p>
          <h4>{tr("editor:terrain.budgetAfter")}</h4>
          <BudgetTable b={est.budget} />
          <Suggestion b={est.budget} onCell={(cell) => t.set({ cell })} />
        </>
      )}
      {bad && (
        <p className="small-note error" role="status" data-testid="terrain-estimate-error">
          {bad}
        </p>
      )}
      <div className="row">
        <span className="push" />
        <BusyButton className="btn small primary" busy={busy} disabled={!a || !!bad} label={tr("editor:terrain.create")} busyLabel={tr("editor:terrain.creating")} onClick={() => void create()} />
      </div>
    </>
  );
}

function EditSection() {
  const info = useTerrain((s) => s.info);
  const t = useTerrain();
  const [busy, setBusy] = useState<string | null>(null);
  if (!info) {
    return (
      <>
        <p className="small-note">{tr("editor:terrain.noneHow")}</p>
        <button type="button" className="btn small" onClick={() => t.set({ mode: "create" })}>
          {tr("editor:terrain.makeOne")}
        </button>
      </>
    );
  }
  const run = async (what: string, body: Record<string, unknown>) => {
    setBusy(what);
    // (the last stroke's line in the options bar would no longer be true)
    useTerrain.setState({ last: null });
    const s = useEditor.getState();
    await s.cmd({ ...body, group: info.group });
    setBusy(null);
    await useTerrain.getState().refresh(info.group);
  };
  const steep = info.steep;
  return (
    <>
      <p className="small-note">
        <b>{info.name}</b> · {tr("editor:terrain.sizeLine", { cols: info.cols, rows: info.rows, cell: info.cell, w: info.size[0], h: info.size[1], pieces: info.pieces })}
      </p>
      <p className="small-note muted">{tr("editor:terrain.heightsLine", { low: Math.round(info.low), high: Math.round(info.high), bottom: info.bottom, kind: info.detail ? tr("editor:terrain.kindDetail") : tr("editor:terrain.kindWorld") })}</p>
      {info.note && <p className="small-note warn">{serverText(info, "note")}</p>}

      <h4>{tr("editor:terrain.walkTitle")}</h4>
      <p className={`small-note ${steep.count ? "warn" : ""}`}>{steep.count ? tr("editor:terrain.steepCount", { count: steep.count, share: steep.share, deg: steep.limitDeg }) : tr("editor:terrain.allWalkable", { deg: steep.limitDeg })}</p>
      <div className="row">
        <label className="editor-check">
          <input type="checkbox" checked={t.showSteep} onChange={(e) => t.set({ showSteep: e.target.checked })} /> {tr("editor:terrain.showSteep")}
        </label>
        <span className="push" />
        <BusyButton className="btn small" busy={busy === "walk"} disabled={!steep.count} label={tr("editor:terrain.makeWalkable")} busyLabel={tr("editor:terrain.working")} title={tr("editor:terrain.makeWalkableTip")} onClick={() => void run("walk", { op: "terrain_sculpt", tool: "walkable", whole: true, radius: 64, strength: 1 })} />
      </div>

      <h4>{tr("editor:terrain.budgetTitle")}</h4>
      <BudgetTable b={info.budget} />
      <Suggestion b={info.budget} onCell={(cell) => void run("cell", { op: "terrain_settings", cell })} />

      <SlopeRules info={info} busy={busy === "slope"} onPaint={(rules, all) => void run("slope", { op: "terrain_paint", mode: "slope", rules, repaint_all: all })} />

      <Settings info={info} busy={busy} run={run} />
      {/* (keyed: another terrain starts from its own heights) */}
      <Heightmap key={info.group} info={info} />
    </>
  );
}

function SlopeRules({ info, busy, onPaint }: { info: TerrainInfo; busy: boolean; onPaint: (rules: SlopeRule[], all: boolean) => void }) {
  const [rules, setRules] = useState<SlopeRule[]>(info.rules);
  const [all, setAll] = useState(false);
  const texture = useEditor((s) => s.texture);
  // The table is the person's until painted: a refresh (a toggle, a stroke, an agent's edit)
  // brings the same saved rules again and leaves it alone. Another terrain brings its own; saved
  // rules that really changed come in only when the table has no edits of its own.
  const saved = JSON.stringify(info.rules);
  const base = useRef({ group: info.group, saved });
  useEffect(() => {
    const b = base.current;
    if (b.group === info.group && b.saved === saved) return;
    setRules((cur) => (b.group !== info.group || JSON.stringify(cur) === b.saved ? info.rules : cur));
    base.current = { group: info.group, saved };
  }, [info.group, saved]); // eslint-disable-line react-hooks/exhaustive-deps
  const edit = (i: number, p: Partial<SlopeRule>) => setRules(rules.map((r, k) => (k === i ? { ...r, ...p } : r)));
  return (
    <>
      <h4>
        {tr("editor:terrain.slopeTitle")} <Info text={tr("editor:terrain.slopeWhat")} />
      </h4>
      <table className="terrain-rules">
        <tbody>
          {rules.map((r, i) => (
            <tr key={i}>
              <td>
                <img src={texUrl(r.texture)} alt="" width={24} height={24} onError={(e) => (e.currentTarget.style.visibility = "hidden")} onLoad={(e) => (e.currentTarget.style.visibility = "visible")} />
              </td>
              <td>
                <input value={r.texture} spellCheck={false} aria-label={tr("editor:terrain.ruleTexture")} onChange={(e) => edit(i, { texture: e.target.value.trim() })} />
              </td>
              <td>
                <label className="terrain-upto">
                  {i === rules.length - 1 ? tr("editor:terrain.steeper") : tr("editor:terrain.upTo")}
                  {i < rules.length - 1 && <NumInput min={0} max={90} step={1} value={r.up_to} aria-label={tr("editor:terrain.upTo")} onChange={(up_to) => edit(i, { up_to })} />}
                  {i < rules.length - 1 && "°"}
                </label>
              </td>
              <td>
                <button type="button" className="btn small terrain-mini" title={tr("editor:terrain.useCurrent", { texture })} onClick={() => edit(i, { texture })}>
                  {tr("editor:terrain.useCurrentShort")}
                </button>
                {rules.length > 1 && (
                  <button type="button" className="btn small terrain-mini" title={tr("editor:terrain.removeRule")} aria-label={tr("editor:terrain.removeRule")} onClick={() => setRules(rules.filter((_, k) => k !== i))}>
                    ×
                  </button>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      <div className="row">
        {rules.length < 8 && (
          <button type="button" className="btn small" onClick={() => setRules([...rules.slice(0, -1), { texture, up_to: Math.min(89, (rules[rules.length - 2]?.up_to ?? 20) + 10) }, rules[rules.length - 1]])}>
            {tr("editor:terrain.addRule")}
          </button>
        )}
        <label className="editor-check" title={tr("editor:terrain.repaintAllTip")}>
          <input type="checkbox" checked={all} onChange={(e) => setAll(e.target.checked)} /> {tr("editor:terrain.repaintAll")}
        </label>
        <span className="push" />
        <BusyButton
          className="btn small primary"
          busy={busy}
          label={tr("editor:terrain.paintBySlope")}
          busyLabel={tr("editor:terrain.painting")}
          onClick={() => onPaint(rules.map((r, i) => (i === rules.length - 1 ? { ...r, up_to: 90 } : r)), all)}
        />
      </div>
    </>
  );
}

function Settings({ info, busy, run }: { info: TerrainInfo; busy: string | null; run: (what: string, body: Record<string, unknown>) => Promise<void> }) {
  const [name, setName] = useState(info.name);
  const [side, setSide] = useState(info.side);
  const [bottom, setBottom] = useState(info.bottom);
  const [cell, setCell] = useState(info.cell);
  const [scale, setScale] = useState(info.scale);
  useEffect(() => {
    setName(info.name);
    setSide(info.side);
    setBottom(info.bottom);
    setCell(info.cell);
    setScale(info.scale);
  }, [info.group, info.name, info.side, info.bottom, info.cell, info.scale]);
  const set = (body: Record<string, unknown>) => run("settings", { op: "terrain_settings", ...body });
  return (
    <details className="terrain-settings">
      <summary>{tr("editor:terrain.settings")}</summary>
      <div className="terrain-grid2">
        <label>
          {tr("editor:terrain.name")}
          <input value={name} onChange={(e) => setName(e.target.value)} onBlur={() => name.trim() && name !== info.name && void set({ name })} />
        </label>
        <label title={tr("editor:terrain.sideTip")}>
          {tr("editor:terrain.side")}
          <input value={side} spellCheck={false} onChange={(e) => setSide(e.target.value.trim())} onBlur={() => side && side !== info.side && void set({ side })} />
        </label>
        <label title={tr("editor:terrain.bottomTip")}>
          {tr("editor:terrain.bottom")}
          <NumInput step={16} commitOnBlur value={bottom} onChange={(v) => { setBottom(v); if (v !== info.bottom) void set({ bottom: v }); }} />
        </label>
        <label title={tr("editor:terrain.scaleTip")}>
          {tr("editor:terrain.scale")}
          <NumInput min={0.05} max={16} step={0.25} commitOnBlur value={scale} onChange={(v) => { setScale(v); if (v !== info.scale) void set({ scale: v }); }} />
        </label>
      </div>
      <label className="editor-check" title={tr("editor:terrain.detailTip")}>
        <input type="checkbox" checked={info.detail} onChange={(e) => void set({ detail: e.target.checked })} /> {tr("editor:terrain.detail")}
      </label>
      <label className="editor-check" title={tr("editor:terrain.autoPaintTip")}>
        <input type="checkbox" checked={info.autoPaint} onChange={(e) => void set({ auto_paint: e.target.checked })} /> {tr("editor:terrain.autoPaint")}
      </label>
      <label className="editor-check" title={tr("editor:terrain.cliffsTip")}>
        <input type="checkbox" checked={info.cliffs} onChange={(e) => void set({ cliffs: e.target.checked })} /> {tr("editor:terrain.cliffs")}
      </label>
      <div className="row">
        <label title={tr("editor:terrain.resampleTip")}>
          {tr("editor:terrain.cell")}
          <select value={cell} onChange={(e) => setCell(Number(e.target.value))}>
            {[...new Set([...CELLS, info.cell])].sort((x, y) => x - y).map((c) => (
              <option key={c} value={c}>
                {c}
              </option>
            ))}
          </select>
        </label>
        <BusyButton className="btn small" busy={busy === "settings"} disabled={cell === info.cell} label={tr("editor:terrain.resample")} busyLabel={tr("editor:terrain.working")} onClick={() => void set({ cell })} />
        <span className="push" />
        <BusyButton className="btn small" busy={busy === "fill"} disabled={!info.holes} label={tr("editor:terrain.fillHoles", { count: info.holes })} busyLabel={tr("editor:terrain.working")} title={tr("editor:terrain.fillHolesTip")} onClick={() => void run("fill", { op: "terrain_settings", refill: true })} />
      </div>
    </details>
  );
}

function Heightmap({ info }: { info: TerrainInfo }) {
  const [low, setLow] = useState(Math.round(info.low));
  const [high, setHigh] = useState(Math.round(Math.max(info.high, info.low + 512)));
  const [busy, setBusy] = useState(false);
  const pick = async (f: File | undefined) => {
    if (!f) return;
    setBusy(true);
    try {
      const b64 = await new Promise<string>((res, rej) => {
        const r = new FileReader();
        r.onload = () => res(String(r.result).replace(/^data:[^,]*,/, ""));
        r.onerror = () => rej(r.error);
        r.readAsDataURL(f);
      }).catch(() => "");
      if (!b64) {
        useEditor.getState().notify(tr("editor:terrain.pngUnreadable"), true);
        return;
      }
      await useEditor.getState().cmd({ op: "terrain_import", group: info.group, png: b64, low, high });
      await useTerrain.getState().refresh(info.group);
    } finally {
      setBusy(false);
    }
  };
  return (
    <details className="terrain-settings">
      <summary>{tr("editor:terrain.heightmap")}</summary>
      <p className="small-note muted">{tr("editor:terrain.heightmapHow")}</p>
      <div className="terrain-grid2">
        <label>
          {tr("editor:terrain.black")}
          <NumInput step={16} min={-4096} max={4096} value={low} onChange={setLow} />
        </label>
        <label>
          {tr("editor:terrain.white")}
          <NumInput step={16} min={-4096} max={4096} value={high} onChange={setHigh} />
        </label>
      </div>
      <label className="btn small terrain-file" aria-busy={busy}>
        {busy ? (
          <>
            <span className="spinner" aria-hidden="true" />
            {tr("editor:terrain.importing")}
          </>
        ) : (
          tr("editor:terrain.pickPng")
        )}
        <input
          type="file"
          accept="image/png"
          hidden
          disabled={busy}
          data-testid="terrain-heightmap-file"
          onChange={(e) => {
            const f = e.currentTarget.files?.[0];
            // (emptied, so picking the same file again, after changing the heights, imports again)
            e.currentTarget.value = "";
            void pick(f);
          }}
        />
      </label>
    </details>
  );
}

/** A small line in Inspect when a terrain is picked with another tool. */
export function TerrainPickedNote() {
  const sel = useEditor((s) => s.sel);
  const g = sel.brushes.length ? terrainOfBrush(sel.brushes[0]) : null;
  if (g == null) return null;
  return (
    <div className="terrain-picked row">
      <span className="small-note">{tr("editor:terrain.picked")}</span>
      <span className="push" />
      <button type="button" className="btn small" onClick={() => useEditor.getState().set({ tool: "terrain" })}>
        {tr("editor:terrain.sculptIt")}
      </button>
    </div>
  );
}

// ---- Help > Terrain ------------------------------------------------------------------------

export function TerrainHelp({ onClose }: { onClose: () => void }) {
  const parts = ["make", "sculpt", "paint", "walk", "budget", "compile", "heightmap", "together"];
  return (
    <Sheet label={tr("editor:terrain.helpTitle")} onClose={onClose} className="sheet ed-dialog terrain-help">
      <h2>{tr("editor:terrain.helpTitle")}</h2>
      <p>{tr("editor:terrain.helpIntro")}</p>
      {parts.map((p) => (
        <section key={p}>
          <h3>{tr(`editor:terrain.helpH.${p}`)}</h3>
          <p>{tr(`editor:terrain.helpP.${p}`)}</p>
        </section>
      ))}
      <div className="row">
        <span className="push" />
        <button type="button" className="btn small primary" onClick={onClose}>
          {tr("editor:p5Dialogs.done")}
        </button>
      </div>
    </Sheet>
  );
}

