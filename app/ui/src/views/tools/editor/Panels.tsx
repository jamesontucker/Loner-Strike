// The editor's side panels: the toolbar and tool options, the inspector (entity keys with
// real controls, brush actions, texture alignment, map settings), the outline of the map,
// the texture browser and the live checks.

import { setVisSets } from "./extras"; // P4
import { MarqueeOptions } from "./Marquee"; // P4
import { useEffect, useMemo, useState, type ReactNode } from "react";
import { BusyButton, Info } from "../../../ui";
import { useTools } from "../../../stores/tools";
import type { Vec3 } from "../viewer/coords";
import { getGameWads, getTextures, texUrl, type DocEntity, type WadTextures } from "./editorApi";
import { selectionIds } from "./EditorScene";
import { ShapeExtraFields } from "./ShapeSettings"; // Parity A
import { VertexActions } from "./VertexActions"; // Parity A
import { EMPTY_SEL, facesOf, keyOf, originOf, selectionBounds, useEditor, type ShapeKind, type ToolId } from "./store";
import { useFgd } from "./fgd";
import { FaceSheet, RecentTextures } from "./FaceSheet";
import { EntityForm } from "./EntityForm";
import { MultiEntityKeys } from "./MultiEntityKeys"; // P5
import { BrushFacts, TransformSection } from "./InspectParts"; // P5
import { openInspectMenu } from "./InspectMenu"; // right-click Copy / Paste (the menu itself is mounted by the menu bar)
import { propItems } from "./inspectMenus";
import { DecalToolOptions, SkyChooseButton } from "./ParityPanels"; // 2.0 (editor parity)
import { serverText, tr } from "../../../i18n";
import { ArchStart } from "./P5Dialogs"; // P5
import { TEXTURE_MIME } from "./P4Scene"; // P5: textures drag onto faces
import { useP5 } from "./p5store"; // P5
import { TerrainOptions, TerrainPanel, TerrainPickedNote } from "./TerrainTool"; // the terrain tool
import { RampOptions, RampPanel, RampSelected } from "./RampTool"; // surf ramps

/** The surf ramps the picked brushes belong to (by their own group or one it's in). */
function rampGroups(brushes: number[]): { id: number; name: string }[] {
  const s = useEditor.getState();
  const groups = s.doc?.groups ?? [];
  const byId = new Map(groups.map((g) => [g.id, g]));
  const found = new Map<number, string>();
  if (!brushes.length || !groups.some((g) => g.ramp)) return [];
  const groupOf = new Map((s.doc?.brushes ?? []).map((b) => [b.id, b.group]));
  for (const id of brushes) {
    let g = groupOf.get(id) ?? null;
    for (let i = 0; g != null && i < 64; i++) {
      const x = byId.get(g);
      if (!x) break;
      if (x.ramp) found.set(x.id, x.name);
      g = x.parent;
    }
  }
  return [...found].map(([id, name]) => ({ id, name }));
}

// ---- toolbar --------------------------------------------------------------------------

export const TOOLS: { id: ToolId; label: string; key: string; tip: string }[] = [
  { id: "select", get label() { return tr("editor:panels.select"); }, key: "Q", get tip() { return tr("editor:panels.clickToPickDrag"); } },
  { id: "move", get label() { return tr("editor:panels.move"); }, key: "W", get tip() { return tr("editor:panels.dragTheArrowsToMove"); } },
  { id: "rotate", get label() { return tr("editor:panels.rotate"); }, key: "E", get tip() { return tr("editor:panels.dragTheRingsToTurn"); } },
  { id: "scale", get label() { return tr("editor:panels.scale"); }, key: "R", get tip() { return tr("editor:panels.dragTheHandlesToStretch"); } },
  { id: "vertex", get label() { return tr("editor:panels.vertex"); }, key: "V", get tip() { return tr("editor:panels.dragACornerYellow"); } },
  { id: "box", get label() { return tr("editor:panels.box"); }, key: "B", get tip() { return tr("editor:panels.dragOnTheFloor"); } },
  { id: "shape", get label() { return tr("editor:panels.shape"); }, key: "C", get tip() { return tr("editor:panels.dragToDrawACylinder"); } },
  { id: "clip", get label() { return tr("editor:panels.clip"); }, key: "X", get tip() { return tr("editor:panels.clickTwoPointsToPlace"); } },
  { id: "entity", get label() { return tr("editor:panels.entity"); }, key: "N", get tip() { return tr("editor:panels.clickASurfaceToPlace"); } },
  { id: "texture", get label() { return tr("editor:panels.texture"); }, key: "T", get tip() { return tr("editor:panels.clickAFaceToPick"); } },
  { id: "measure", get label() { return tr("editor:panels.measure"); }, key: "M", get tip() { return tr("editor:panels.dragBetweenTwoPoints"); } },
  { id: "hint", get label() { return tr("editor:panels.hint"); }, key: "Y", get tip() { return tr("editor:panels.clickAFloor"); } },
  { id: "terrain", get label() { return tr("editor:terrain.toolName"); }, key: "K", get tip() { return tr("editor:terrain.toolTip"); } },
  { id: "ramp", get label() { return tr("editor:rampTool.tool"); }, key: "J", get tip() { return tr("editor:rampTool.toolTip"); } }, // surf ramps
  { id: "decal", get label() { return tr("editorParity:decals.tool"); }, key: "⇧D", get tip() { return tr("editorParity:decals.toolTip"); } }, // 2.0 (editor parity)
];

const ICONS: Record<ToolId, ReactNode> = {
  select: <path d="M5 3l12 8-5 1.5 3 6-2 1-3-6L6 17z" />,
  move: <path d="M12 2l3 3h-2v6h6V9l3 3-3 3v-2h-6v6h2l-3 3-3-3h2v-6H5v2l-3-3 3-3v2h6V5H9z" />,
  rotate: <path d="M12 4a8 8 0 1 1-7.4 5h2.2A6 6 0 1 0 12 6v3L7.5 5 12 1z" />,
  scale: <path d="M3 3h8v2H6.4l5 5-1.4 1.4-5-5V11H3zm18 18h-8v-2h4.6l-5-5 1.4-1.4 5 5V13h2z" />,
  box: <path d="M12 2l9 5v10l-9 5-9-5V7zm0 2.3L5.4 8 12 11.7 18.6 8zM5 9.7v6.1l6 3.4v-6.1zm14 0l-6 3.4v6.1l6-3.4z" />,
  vertex: <path d="M4 4h4v4H4zm12 0h4v4h-4zM4 16h4v4H4zm12 0h4v4h-4zM8 5.5h8v1H8zm0 12h8v1H8zM5.5 8h1v8h-1zm12 0h1v8h-1z" />,
  measure: <path d="M2 16.5 16.5 2 22 7.5 7.5 22zm3 0L7.5 19l1.4-1.4-1.2-1.2 1-1 1.2 1.2 1.4-1.4-2.4-2.4 1-1 2.4 2.4 1.4-1.4-1.2-1.2 1-1 1.2 1.2 1.4-1.4-2.4-2.4 1-1 2.4 2.4 1.4-1.4L16.5 5z" />,
  shape: <path d="M12 2c4.4 0 8 1.3 8 3v14c0 1.7-3.6 3-8 3s-8-1.3-8-3V5c0-1.7 3.6-3 8-3zm0 2C8.1 4 6 5 6 5s2.1 1 6 1 6-1 6-1-2.1-1-6-1zM6 7.3V19c.4.4 2.6 1 6 1s5.6-.6 6-1V7.3C16.5 7.8 14.4 8 12 8s-4.5-.2-6-.7z" />,
  clip: <path d="M9.6 7.6A3 3 0 1 0 8 9.4L10.6 12 8 14.6a3 3 0 1 0 1.6 1.8L12 14l7 7h3L9.6 7.6zM6 8a1 1 0 1 1 0-2 1 1 0 0 1 0 2zm0 10a1 1 0 1 1 0-2 1 1 0 0 1 0 2zm8.4-7.6L19 3h3l-6.2 8.8z" />,
  entity: <path d="M12 2a6 6 0 0 1 6 6c0 4.5-6 12-6 12S6 12.5 6 8a6 6 0 0 1 6-6zm0 3.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z" />,
  texture: <path d="M3 3h8v8H3zm10 0h8v8h-8zM3 13h8v8H3zm10 0h8v8h-8zM5 5v4h4V5zm10 10v4h4v-4z" />,
  hint: <path d="M5 2h2v20H5zm3 1h11l-3 4 3 4H8z" />,
  terrain: <path d="M2 19l5.5-8 3.5 4.5 4-6.5 7 10zm0 2h20v1.5H2z" />,
  ramp: <path d="M2 20 12 4l10 16h-3L12 9 5 20zm5.5 0L12 13l4.5 7z" />,
  decal: <path d="M4 4h16v16H4zm2 2v12h12V6zm3 3h2v2H9zm4 0h2v2h-2zm-4 4h6v2H9z" />, // 2.0 (editor parity)
};

export function Toolbar() {
  const tool = useEditor((s) => s.tool);
  return (
    <nav className="editor-tools" aria-label={tr("editor:panels.editingTools")}>
      {TOOLS.map((t) => (
        <button key={t.id} type="button" className="editor-tool" aria-pressed={tool === t.id} data-cmd={`tool.${t.id}`} data-tip={`${t.label}: ${t.tip}`} title={`${t.label} (${t.key}): ${t.tip}`} onClick={() => useEditor.getState().set({ tool: t.id })}>
          <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" fill="currentColor">
            {ICONS[t.id]}
          </svg>
          <span>{t.label}</span>
          <kbd>{t.key}</kbd>
        </button>
      ))}
    </nav>
  );
}

const GRIDS = [1, 2, 4, 8, 16, 32, 64, 128, 256];

export const ENTITY_CLASSES = [
  ["info_player_start", "CT spawn"],
  ["info_player_deathmatch", "T spawn"],
  ["light", "Light"],
  ["light_spot", "Spot light"],
  ["light_environment", "Sun"],
  ["hostage_entity", "Hostage"],
  ["info_vip_start", "VIP start"],
  ["armoury_entity", "Weapon on the floor"],
  ["ambient_generic", "Sound"],
  ["env_sprite", "Sprite"],
  ["info_target", "Target point"],
  ["info_map_parameters", "Map rules"],
  ["func_buyzone", "(brush) Buy zone"],
] as const;

export const BRUSH_CLASSES = [
  ["func_wall", "Wall (solid entity)"],
  ["func_detail", "Detail (compiler)"], // 2.0 (editor parity): SDHLT's func_detail
  ["func_illusionary", "Not solid"],
  ["func_breakable", "Breakable"],
  ["func_door", "Door"],
  ["func_door_rotating", "Rotating door"],
  ["func_button", "Button"],
  ["func_water", "Water"],
  ["func_ladder", "Ladder"],
  ["func_buyzone", "Buy zone"],
  ["func_bomb_target", "Bomb site"],
  ["func_hostage_rescue", "Hostage rescue"],
  ["trigger_multiple", "Trigger"],
  ["trigger_hurt", "Hurt zone"],
  ["trigger_push", "Push zone"],
  ["trigger_teleport", "Teleport"],
] as const;

const SHAPES: { id: ShapeKind; label: string }[] = [
  { id: "cylinder", get label() { return tr("editor:panels.cylinder"); } },
  { id: "wedge", get label() { return tr("editor:panels.wedge"); } },
  { id: "spike", get label() { return tr("editor:panels.spike"); } },
  { id: "sphere", get label() { return tr("editor:panels.sphere"); } },
  { id: "arch", get label() { return tr("editor:panels.arch"); } },
  { id: "cone", get label() { return tr("editor:panels.cone"); } }, // Parity A
  { id: "torus", get label() { return tr("editor:panels.torus"); } }, // Parity A
];

const num = (v: string, lo: number, hi: number, fallback: number) => {
  const n = Number(v);
  return Number.isFinite(n) ? Math.max(lo, Math.min(hi, n)) : fallback;
};

/** What the current tool can be set to, above the 3D view. */
export function ToolOptions() {
  const s = useEditor();
  const fgd = useFgd();
  const clip = s.clipInfo;
  const picking = s.tool === "select" || s.tool === "move" || s.tool === "rotate" || s.tool === "scale";
  const points = fgd ? [...fgd.values()].filter((c) => c.kind === "point").map((c) => c.name) : ENTITY_CLASSES.filter(([c]) => !c.startsWith("func_")).map(([c]) => c);
  const m = s.measure;
  const len = m ? Math.hypot(m.b[0] - m.a[0], m.b[1] - m.a[1], m.b[2] - m.a[2]) : 0;
  return (
    <div className="editor-options">
      <label>
        {tr("editor:panels.grid")}
        <select value={s.grid} onChange={(e) => s.set({ grid: Number(e.target.value) })} title={tr("editor:panels.gridSizeAndChange")}>
          {GRIDS.map((g) => (
            <option key={g} value={g}>
              {g}
            </option>
          ))}
        </select>
      </label>
      <span className={`editor-snap${s.alt !== !!s.snapOff ? " off" : ""}`} title={tr("editor:panels.clickToTurnGridSnapping")} role="button" tabIndex={0} onClick={() => s.set({ snapOff: !s.snapOff })} style={{ cursor: "pointer" }}>
        {s.alt !== !!s.snapOff ? (s.alt ? tr("editor:panels.snapOffAlt") : tr("editor:panels.snapOff")) : tr("editor:panels.snap")}
      </span>
      <label className="editor-check" title={tr("editor:panels.texturesStayPut")}>
        <input type="checkbox" checked={s.textureLock} onChange={(e) => s.set({ textureLock: e.target.checked })} /> {tr("editor:panels.textureLock")}
      </label>
      <label className="editor-check" title={s.textureLock ? tr("editor:panels.onStretchingABrushStretches") : tr("editor:panels.worksWithTextureLock")}>
        <input type="checkbox" disabled={!s.textureLock} checked={s.textureLock && s.scaleLock} onChange={(e) => s.set({ scaleLock: e.target.checked })} /> {tr("editor:panels.scaleLock")}
      </label>
      {picking && (
        <div className="seg" role="group" aria-label={tr("editor:panels.whatAClickPicks")}>
          {(["groups", "objects", "solids"] as const).map((k) => (
            <button key={k} type="button" aria-pressed={s.selectMode === k} title={k === "groups" ? tr("editor:panels.clickingSomethingInAGroup") : k === "objects" ? tr("editor:panels.clickingPicksJustThatBrush") : tr("editor:panels.clickingPicksSingleBrushesEven")} onClick={() => s.set({ selectMode: k })}>
              {k === "groups" ? tr("editor:panels.pickGroups") : k === "objects" ? tr("editor:panels.pickObjects") : tr("editor:panels.pickBrushes")}
            </button>
          ))}
        </div>
      )}
      {(picking || s.tool === "texture") && <MarqueeOptions texture={s.tool === "texture"} />}
      {s.tool === "vertex" && <VertexActions /> /* Parity A: merge corners, how to split */}
      {s.tool === "vertex" && <span className="muted">{s.verts.length ? tr("editor:panels.cornersPicked", { count: s.verts.length }) : tr("editor:panels.pickABrushThenClick")}</span>}
      {s.tool === "shape" && (
        <div className="seg" role="group" aria-label={tr("editor:panels.shape")}>
          {SHAPES.map((x) => (
            <button key={x.id} type="button" aria-pressed={s.shape === x.id} onClick={() => s.set({ shape: x.id })}>
              {x.label}
            </button>
          ))}
        </div>
      )}
      {(s.tool === "box" || s.tool === "shape") && (
        <label>
          {tr("editor:panels.height")}
          <input type="number" min={1} max={4096} step={s.grid} value={s.boxHeight} onChange={(e) => s.set({ boxHeight: num(e.target.value, 1, 4096, 128) })} />
        </label>
      )}
      {s.tool === "shape" && s.shape !== "wedge" && (
        <label title={s.shape === "sphere" ? tr("editor:panels.facetsRoundTheMiddle") : s.shape === "arch" || s.shape === "torus" ? tr("editor:panels.howManyPieces3") : tr("editor:panels.sides364")}>
          {s.shape === "arch" || s.shape === "torus" ? tr("editor:panels.pieces") : tr("editor:panels.sides")}
          <input type="number" min={s.shape === "sphere" ? 4 : 3} max={s.shape === "sphere" ? 32 : 64} value={s.sides} onChange={(e) => s.set({ sides: Math.round(num(e.target.value, s.shape === "sphere" ? 4 : 3, s.shape === "sphere" ? 32 : 64, 12)) })} />
        </label>
      )}
      {s.tool === "shape" && (s.shape === "arch" || s.shape === "torus") && (
        <>
          <label title={tr("editor:panels.howFarRoundTheArch")}>
            Arc°
            <input type="number" min={1} max={360} value={s.archArc} onChange={(e) => s.set({ archArc: num(e.target.value, 1, 360, 180) })} />
          </label>
          <label title={s.shape === "torus" ? tr("editor:panels.howWideTheRingsTube") : tr("editor:panels.howThickTheArchsWall")}>
            {s.shape === "torus" ? tr("editor:panels.tubeWidth") : tr("editor:panels.wall")}
            <input type="number" min={1} max={1024} step={s.grid} value={s.archWall} onChange={(e) => s.set({ archWall: num(e.target.value, 1, 1024, 16) })} />
          </label>
          <ArchStart /> {/* P5 */}
        </>
      )}
      {s.tool === "shape" && <ShapeExtraFields /> /* Parity A: cone top, tube sides, add height, Preview */}
      {s.tool === "ramp" && <RampOptions /> /* surf ramps: RampTool.tsx */}
      {s.tool === "texture" && (
        <div className="seg" role="group" aria-label={tr("editor:panels.whatAClickDoes")}>
          <button type="button" aria-pressed={s.texClick === "pick"} title={tr("editor:panels.clickPicksFacesToLine")} onClick={() => s.set({ texClick: "pick" })}>
            {tr("editor:panels.clickPicks")}
          </button>
          <button type="button" aria-pressed={s.texClick === "paint"} title={tr("editor:panels.clickPaintsTheCurrentTexture")} onClick={() => s.set({ texClick: "paint" })}>
            {tr("editor:panels.clickPaints")}
          </button>
        </div>
      )}
      {(s.tool === "box" || s.tool === "shape" || s.tool === "texture" || s.tool === "clip") && (
        <span className="editor-current-tex" title={tr("editor:panels.theTextureNewBrushes")}>
          <img src={texUrl(s.texture)} alt="" onError={(e) => (e.currentTarget.style.visibility = "hidden")} onLoad={(e) => (e.currentTarget.style.visibility = "visible")} />
          {s.texture}
        </span>
      )}
      {s.tool === "entity" && (
        <label>
          {tr("editor:panels.place")}
          <input className="editor-class-input" list="editor-point-classes" value={s.entityClass} onChange={(e) => s.set({ entityClass: e.target.value.trim() })} aria-label={tr("editor:panels.entityToPlace")} spellCheck={false} />
          <datalist id="editor-point-classes">
            {points.map((c) => (
              <option key={c} value={c}>
                {fgd?.get(c)?.description ?? (ENTITY_CLASSES.some(([x]) => x === c) ? tr(`editor:classes.${c === "func_buyzone" ? "brush_func_buyzone" : c}`) : undefined)}
              </option>
            ))}
          </datalist>
        </label>
      )}
      {s.tool === "entity" && fgd?.get(s.entityClass) && <span className="muted editor-option-note">{fgd.get(s.entityClass)!.description}</span>}
      {s.tool === "hint" && <span className="muted editor-option-note">{tr("editor:panels.mapHintsForTheBots")}</span>}
      {s.tool === "terrain" && <TerrainOptions />}
      {s.tool === "decal" && <DecalToolOptions /> /* 2.0 (editor parity) */}
      {s.tool === "measure" && (
        <span className="mono">
          {m ? `${Math.round(len * 100) / 100} units  (x ${Math.round(m.b[0] - m.a[0])}, y ${Math.round(m.b[1] - m.a[1])}, z ${Math.round(m.b[2] - m.a[2])})` : tr("editor:panels.dragFromOnePoint")}
        </span>
      )}
      {s.tool === "clip" && (
        <>
          <span className="muted">
            {!clip?.points
              ? s.sel.brushes.length + s.sel.entities.length === 0
                ? tr("editor:panels.pickABrushFirstThen")
                : tr("editor:panels.clickTheFirstPoint")
              : clip.points === 1
                ? tr("editor:panels.clickTheSecondPoint")
                : clip.points === 2 && (clip.max ?? 2) > 2
                  ? tr("editor:panels.cutPlacedStraightUpClick")
                  : tr("editor:panels.cutPlaced")}
          </span>
          <div className="seg" role="group" aria-label={tr("editor:panels.whichSideStaysTab")}>
            {(["both", "back", "front"] as const).map((k) => (
              <button key={k} type="button" aria-pressed={clip?.keep === k} title={tr("editor:panels.tabSwitches")} onClick={() => s.setClipKeep?.(k)}>
                {k === "both" ? tr("editor:panels.keepBoth") : k === "back" ? tr("editor:panels.keepBehind") : tr("editor:panels.keepInFront")}
              </button>
            ))}
          </div>
          <button type="button" className="btn small primary" disabled={(clip?.points ?? 0) < 2} title={(clip?.points ?? 0) < 2 ? tr("editor:panels.clickTwoPoints") : undefined} onClick={() => s.doClip?.()}>
            {tr("editor:panels.cut")}
          </button>
        </>
      )}
    </div>
  );
}

// ---- inspector ------------------------------------------------------------------------

function useSelectedEntity(): DocEntity | null {
  const sel = useEditor((s) => s.sel);
  const doc = useEditor((s) => s.doc);
  if (sel.entities.length !== 1 || sel.brushes.length) return null;
  return doc?.entities.find((e) => e.id === sel.entities[0]) ?? null;
}

const fmt = (v: Vec3) => v.map((x) => Math.round(x)).join(" ");

export function Inspector() {
  const sel = useEditor((s) => s.sel);
  const ent = useSelectedEntity();
  const tool = useEditor((s) => s.tool);
  if (tool === "terrain") return <TerrainPanel />;
  if (tool === "ramp") return <RampPanel />; // surf ramps: RampTool.tsx
  const body = sel.face && !sel.brushes.length && !sel.entities.length ? <FaceSheet /> : ent ? <EntityForm e={ent} /> : sel.brushes.length || sel.entities.length ? <SelectionPanel /> : <MapPanel />;
  return body;
}

function SelectionPanel() {
  const sel = useEditor((s) => s.sel);
  const thickness = useEditor((s) => s.thickness);
  const grid = useEditor((s) => s.grid);
  const [tie, setTie] = useState("func_wall");
  const fgd = useFgd();
  const bounds = selectionBounds();
  const ids = selectionIds();
  const s = useEditor.getState();
  const size = bounds ? bounds[1].map((x, i) => x - bounds[0][i]) : null;
  const centre = bounds ? (bounds[0].map((x, i) => (x + bounds[1][i]) / 2) as Vec3) : null;
  const n = ids.brushes.length;
  const turn90 = (axis: number, degrees: number) => {
    const ax: Vec3 = [0, 0, 0];
    ax[axis] = 1;
    void s.cmd({ op: "transform", ...ids, rotate: { axis: ax, degrees }, pivot: centre, lock: s.textureLock });
  };
  const mirror = (axis: number) => {
    const f: Vec3 = [1, 1, 1];
    f[axis] = -1;
    void s.cmd({ op: "transform", ...ids, scale: f, pivot: centre, lock: s.textureLock });
  };
  return (
    <section className="tools-panel">
      <TerrainPickedNote />
      <h3 onContextMenu={(ev) => (sel.entities.length ? openInspectMenu(ev, propItems()) : undefined)}>
        {n && sel.entities.length
          ? tr("editor:mapEditor.brushesAndEntities", { brushes: tr("editor:count.brushes", { count: n }), entities: tr("editor:count.entities", { count: sel.entities.length }) })
          : n
            ? tr("editor:count.brushes", { count: n })
            : sel.entities.length
              ? tr("editor:count.entities", { count: sel.entities.length })
              : ""}
      </h3>
      {size && <p className="small-note muted">{tr("editor:panels.sizeCenter", { size: fmt(size as Vec3), center: fmt(centre!) })}</p>}
      <RampSelected groups={rampGroups(ids.brushes)} /> {/* surf ramps: Edit ramp, Keep as brushes */}
      <TransformSection /> {/* P5: location, rotation, scale */}
      <BrushFacts brushIds={ids.brushes} /> {/* P5: textures, owner, visgroups */}
      <MultiEntityKeys /> {/* P5: keys of several entities at once */}
      {n > 0 && (
        <>
          <div className="editor-row">
            <label className="editor-field">
              {tr("editor:panels.wallThickness")}
              <input type="number" min={1} max={256} value={thickness} onChange={(e) => s.set({ thickness: Math.max(1, Math.min(256, Number(e.target.value) || 8)) })} />
            </label>
            <button type="button" className="btn small" data-cmd="edit.hollow" data-tip={tr("editor:panels.makeItARoomWalls")} title={tr("editor:panels.makeItARoomWalls")} onClick={() => void s.cmd({ op: "hollow", brushes: ids.brushes, thickness })}>
              {tr("editor:panels.hollow")}
            </button>
          </div>
          <div className="editor-row wrap">
            <button type="button" className="btn small" disabled={n < 2} data-cmd="edit.merge" title={n < 2 ? tr("editor:panels.pickTwoOrMoreBrushes") : tr("editor:panels.oneBrushAroundAll")} onClick={() => void s.cmd({ op: "merge", brushes: ids.brushes })}>
              {tr("editor:panels.merge")}
            </button>
            <button
              type="button"
              className="btn small"
              disabled={n !== 1}
              data-cmd="edit.carve"
              title={n !== 1 ? tr("editor:panels.pickExactlyOneBrush") : tr("editor:panels.cutThisBrushsShapeOut")}
              onClick={() => void s.cmd({ op: "carve", cutter: ids.brushes[0], targets: [...useEditor.getState().brushes.keys()] })}
            >
              {tr("editor:panels.carve")}
            </button>
            <button type="button" className="btn small" data-cmd="edit.snap" title={tr("editor:panels.putEveryCorner", { grid })} onClick={() => void s.cmd({ op: "snap", brushes: ids.brushes, grid })}>
              {tr("editor:panels.snapToGrid")}
            </button>
            <button type="button" className="btn small" data-cmd="edit.duplicate" data-tip={tr("editor:panels.aCopyOneGridStep")} title={tr("editor:panels.aCopyOneGridStep")} onClick={() => duplicate()}>
              {tr("editor:panels.duplicate")}
            </button>
            <button type="button" className="btn small" data-cmd="edit.pasteSpecial" data-tip={tr("editor:panels.severalCopiesEachMoved")} title={tr("editor:panels.severalCopiesEachMoved")} onClick={() => s.set({ dialog: "paste" })}>
              {tr("editor:panels.pasteSpecial")}
            </button>
          </div>
          <div className="editor-row wrap">
            <span className="muted editor-row-label">{tr("editor:panels.flip")}</span>
            {["X", "Y", "Z"].map((a, i) => (
              <button key={a} type="button" className="btn small" data-cmd={`edit.mirror${a}`} title={tr("editor:panels.mirrorAlong", { axis: a })} onClick={() => mirror(i)}>
                {a}
              </button>
            ))}
          </div>
          <div className="editor-row wrap">
            <span className="muted editor-row-label">{tr("editor:panels.turn90")}</span>
            {["X", "Y", "Z"].map((a, i) => (
              <button key={a} type="button" className="btn small" title={tr("editor:panels.turn90RoundShift", { axis: a })} onClick={(ev) => turn90(i, ev.shiftKey ? -90 : 90)}>
                {a}
              </button>
            ))}
          </div>
          {!sel.entities.length && (
            <div className="editor-row">
              <select value={tie} onChange={(e) => setTie(e.target.value)} aria-label={tr("editor:panels.entityType")}>
                {BRUSH_CLASSES.map(([c]) => (
                  <option key={c} value={c}>
                    {tr(`editor:classes.${c}`)}
                  </option>
                ))}
                {fgd && (
                  <optgroup label={tr("editor:panels.everyBrushEntity")}>
                    {[...fgd.values()].filter((c) => c.kind === "solid" && c.name !== "worldspawn").map((c) => (
                      <option key={c.name} value={c.name} title={c.description}>
                        {c.name}
                      </option>
                    ))}
                  </optgroup>
                )}
              </select>
              <button
                type="button"
                className="btn small"
                data-cmd="edit.tie"
                title={tr("editor:panels.turnTheseBrushes")}
                onClick={async () => {
                  const r = await s.cmd({ op: "tie", brushes: ids.brushes, classname: tie });
                  if (r.created?.entities.length) s.select({ brushes: [], entities: r.created.entities, face: null });
                }}
              >
                {tr("editor:panels.tieToEntity")}
              </button>
            </div>
          )}
        </>
      )}
      <div className="editor-row wrap">
        <button
          type="button"
          className="btn small"
          data-cmd="edit.group"
          title={tr("editor:panels.keepTheseTogetherAClick")}
          onClick={async () => {
            const name = `Group ${(useEditor.getState().doc?.groups.length ?? 0) + 1}`;
            await s.cmd({ op: "group", name, brushes: sel.brushes, entities: sel.entities });
          }}
        >
          {tr("editor:panels.group")}
        </button>
        {centre && size && (
          <button type="button" className="btn small" data-cmd="view.frame" title={tr("editor:panels.bringItIntoTheMiddle")} onClick={() => useTools.getState().look(centre, Math.max(...size))}>
            {tr("editor:panels.frame")}
          </button>
        )}
        <button type="button" className="btn small" data-cmd="sel.hide" data-tip={tr("editor:panels.showEverythingBrings")} title={tr("editor:panels.hideWhatsPickedForNow")} onClick={() => hideSelection()}>
          {tr("editor:panels.hide")}
        </button>
        <button type="button" className="btn small" data-cmd="sel.isolate" data-tip={tr("editor:panels.hideEverythingElse")} title={tr("editor:panels.hideEverythingElse")} onClick={() => isolateSelection()}>
          {tr("editor:panels.isolate")}
        </button>
        <button type="button" className="btn small danger" data-cmd="edit.delete" title={tr("editor:panels.deleteWhatsPicked")} onClick={() => deleteSelection()}>
          {tr("editor:panels.delete")}
        </button>
      </div>
    </section>
  );
}

/** Hide the selection (this page only, not saved). */
export function hideSelection() {
  const s = useEditor.getState();
  const ids = selectionIds();
  if (!ids.brushes.length && !ids.entities.length) return;
  const brushes = new Set(s.hidden.brushes);
  const entities = new Set(s.hidden.entities);
  ids.brushes.forEach((b) => brushes.add(b));
  ids.entities.forEach((e) => entities.add(e));
  s.set({ hidden: { brushes, entities }, sel: EMPTY_SEL });
}

/** Hide everything but the selection. */
export function isolateSelection() {
  const s = useEditor.getState();
  const ids = selectionIds();
  if (!ids.brushes.length && !ids.entities.length) return;
  const keepB = new Set(ids.brushes);
  const keepE = new Set(ids.entities);
  const brushes = new Set([...s.brushes.keys()].filter((b) => !keepB.has(b)));
  const entities = new Set((s.doc?.entities ?? []).filter((e) => !keepE.has(e.id)).map((e) => e.id));
  s.set({ hidden: { brushes, entities } });
}

export function showAll() {
  useEditor.getState().set({ hidden: { brushes: new Set(), entities: new Set() } });
}

export function deleteSelection() {
  const s = useEditor.getState();
  const { sel } = s;
  if (!sel.brushes.length && !sel.entities.length) return;
  void s.cmd({ op: "delete", brushes: sel.brushes, entities: sel.entities }).then((r) => {
    if (!r.error) s.select(EMPTY_SEL);
  });
}

export async function duplicate() {
  const s = useEditor.getState();
  const ids = selectionIds();
  if (!ids.brushes.length && !ids.entities.length) return;
  const r = await s.cmd({ op: "duplicate", brushes: ids.brushes, entities: ids.entities, offset: [s.grid, s.grid, 0] });
  if (r.created) {
    const owned = new Set(r.created.entities);
    const brushes = r.created.brushes.filter((b) => !owned.size || !owned.has(useEditor.getState().brushes.get(b)?.entity ?? -1));
    s.select({ brushes, entities: r.created.entities, face: null });
  }
}

// ---- map settings --------------------------------------------------------------------

function MapPanel() {
  const doc = useEditor((s) => s.doc);
  const [wads, setWads] = useState<{ name: string; game: string }[] | null>(null);
  const [adding, setAdding] = useState("");
  useEffect(() => {
    void getGameWads().then((r) => setWads(r.wads ?? []));
  }, []);
  if (!doc) return null;
  const s = useEditor.getState();
  const sky = keyOf(doc.world.keys, "skyname") ?? "";
  const setKey = (k: string, v: string) => {
    const keys = doc.world.keys.filter(([a]) => a !== k);
    if (v) keys.push([k, v]);
    void s.cmd({ op: "set_world", keys });
  };
  const listed = new Set(doc.world.wads.map((w) => w.split(/[\\/]/).pop()!.toLowerCase()));
  return (
    <section className="tools-panel">
      <h3>{tr("editor:panels.mapSettings")}</h3>
      <p className="small-note muted">
        {/* (entities without the world, as the status bar and Map information count them) */}
        {tr("editor:panels.mapStats", { brushes: tr("editor:count.brushes", { count: doc.stats.brushes }), entities: tr("editor:count.entities", { count: doc.stats.point_entities + doc.stats.brush_entities }), textures: tr("editor:count.textures", { count: doc.stats.textures }) })}
      </p>
      <div className="editor-row wrap">
        <button type="button" className="btn small" onClick={() => s.set({ dialog: "props" })}>
          {tr("editor:panels.mapProperties")}
        </button>
        <button type="button" className="btn small" onClick={() => s.set({ dialog: "report" })}>
          {tr("editor:panels.entityReport")}
        </button>
      </div>
      <label className="editor-field">
        {tr("editor:panels.sky")}
        <input defaultValue={sky} key={sky} placeholder="desert" onBlur={(e) => e.target.value.trim() !== sky && setKey("skyname", e.target.value.trim())} />
      </label>
      <SkyChooseButton /> {/* 2.0 (editor parity): the sky box picker */}
      <h4>
        {tr("editor:panels.textureFilesWads")} <Info text={tr("editor:panels.theTextureFilesThisMap")} />
      </h4>
      <ul className="editor-wads">
        {doc.world.wads.map((w) => (
          <li key={w}>
            <span className="mono">{w}</span>
            <button type="button" className="btn small icon" aria-label={tr("editor:dialogs.removeName", { name: w })} title={tr("editor:panels.remove")} onClick={() => void s.cmd({ op: "set_world", wads: doc.world.wads.filter((x) => x !== w) })}>
              ×
            </button>
          </li>
        ))}
      </ul>
      {/* (nothing left to add: no picker with only its placeholder) */}
      {wads && wads.some((w) => !listed.has(w.name.toLowerCase())) && (
        <div className="editor-row">
          <select value={adding} onChange={(e) => setAdding(e.target.value)} aria-label={tr("editor:panels.addAWad")}>
            <option value="">{tr("editor:panels.addAWad2")}</option>
            {wads.filter((w) => !listed.has(w.name.toLowerCase())).map((w) => (
              <option key={w.game + w.name} value={w.name}>
                {w.name} ({w.game})
              </option>
            ))}
          </select>
          <button type="button" className="btn small" disabled={!adding} onClick={() => void s.cmd({ op: "set_world", wads: [...doc.world.wads, adding] }).then(() => setAdding(""))}>
            {tr("editor:panels.add")}
          </button>
        </div>
      )}
    </section>
  );
}

// ---- outline (hierarchy) -------------------------------------------------------------

const PAGE = 300;

export function Outline() {
  const doc = useEditor((s) => s.doc);
  const sel = useEditor((s) => s.sel);
  const [q, setQ] = useState("");
  const [open, setOpen] = useState<Record<string, boolean>>({ world: false, entities: true, groups: true });
  const [more, setMore] = useState(PAGE);
  if (!doc) return null;
  const s = useEditor.getState();
  const query = q.trim().toLowerCase();
  const world = doc.brushes.filter((b) => b.entity == null);
  const ents = doc.entities.filter((e) => !query || e.classname.includes(query) || (keyOf(e.keys, "targetname") ?? "").toLowerCase().includes(query));
  const pickB = (id: number, add: boolean) => s.select(add ? { ...sel, brushes: sel.brushes.includes(id) ? sel.brushes.filter((x) => x !== id) : [...sel.brushes, id], face: null } : { brushes: [id], entities: [], face: null });
  const pickE = (id: number, add: boolean) => s.select(add ? { ...sel, entities: sel.entities.includes(id) ? sel.entities.filter((x) => x !== id) : [...sel.entities, id], face: null } : { brushes: [], entities: [id], face: null });
  const toggle = (k: string) => setOpen((o) => ({ ...o, [k]: !o[k] }));
  const lookAt = (min: Vec3, max: Vec3) => useTools.getState().look(min.map((x, i) => (x + max[i]) / 2) as Vec3, Math.max(64, ...max.map((x, i) => x - min[i])));
  return (
    <section className="tools-panel editor-outline">
      <input type="search" placeholder={tr("editor:panels.findAnEntityOrName")} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tr("editor:panels.find")} />
      <Visibility />
      {doc.groups.length > 0 && (
        <>
          <button type="button" className="editor-tree-head" aria-expanded={open.groups} onClick={() => toggle("groups")}>
            Groups ({doc.groups.length})
          </button>
          {open.groups &&
            doc.groups.map((g) => {
              const bs = doc.brushes.filter((b) => b.group === g.id).map((b) => b.id);
              const es = doc.entities.filter((e) => e.group === g.id).map((e) => e.id);
              return (
                <div key={g.id} className="editor-tree-row">
                  <button type="button" className="linklike" onClick={() => s.select({ brushes: bs, entities: es, face: null })}>
                    {g.name} <span className="muted">({bs.length + es.length})</span>
                  </button>
                  <button type="button" className="btn small" aria-pressed={g.hidden} title={g.hidden ? tr("editor:panels.show") : tr("editor:panels.hide")} onClick={() => void s.cmd({ op: "group_flags", group: g.id, hidden: !g.hidden })}>
                    {g.hidden ? tr("editor:panels.show") : tr("editor:panels.hide")}
                  </button>
                  <button type="button" className="btn small" title={tr("editor:panels.ungroup")} onClick={() => void s.cmd({ op: "ungroup", group: g.id })}>
                    {tr("editor:panels.ungroup")}
                  </button>
                </div>
              );
            })}
        </>
      )}
      <button type="button" className="editor-tree-head" aria-expanded={open.entities} onClick={() => toggle("entities")}>
        Entities ({ents.length})
      </button>
      {open.entities &&
        ents.slice(0, more).map((e) => {
          const name = keyOf(e.keys, "targetname");
          return (
            <button
              key={e.id}
              type="button"
              className="editor-tree-item"
              aria-pressed={sel.entities.includes(e.id)}
              onClick={(ev) => pickE(e.id, ev.shiftKey || ev.ctrlKey || ev.metaKey)}
              onDoubleClick={() => {
                const o = originOf(e.keys);
                if (o) useTools.getState().look(o, 64);
                else {
                  const b = selectionBounds();
                  if (b) lookAt(b[0], b[1]);
                }
              }}
            >
              {e.classname}
              {name && <span className="muted"> “{name}”</span>}
              {e.brushes.length > 0 && <span className="muted"> · {tr("editor:count.brushes", { count: e.brushes.length })}</span>}
            </button>
          );
        })}
      {open.entities && ents.length > more && (
        <button type="button" className="btn small" onClick={() => setMore(more + PAGE)}>
          {tr("editor:panels.showMore")}
        </button>
      )}
      <button type="button" className="editor-tree-head" aria-expanded={open.world} onClick={() => toggle("world")}>
        {tr("editor:panels.worldBrushesCount", { count: world.length })}
      </button>
      {open.world &&
        world.slice(0, more).map((b) => (
          <button key={b.id} type="button" className="editor-tree-item" aria-pressed={sel.brushes.includes(b.id)} onClick={(ev) => pickB(b.id, ev.shiftKey || ev.ctrlKey || ev.metaKey)} onDoubleClick={() => lookAt(b.min, b.max)}>
            {tr("editor:panels.brush")}{" "}{b.id} <span className="muted">{fmt(b.max.map((x, i) => x - b.min[i]) as Vec3)}</span>
          </button>
        ))}
      {open.world && world.length > more && (
        <button type="button" className="btn small" onClick={() => setMore(more + PAGE)}>
          {tr("editor:panels.showMore")}
        </button>
      )}
      <p className="small-note muted">{tr("editor:panels.shiftClickToPickSeveral")}</p>
    </section>
  );
}

/** Hidden things and visgroups (named groups to hide and show, kept in the project). */
export function Visibility() { // P5: exported for the outliner
  const hidden = useEditor((s) => s.hidden);
  const docName = useEditor((s) => s.doc?.name ?? "");
  const sel = useEditor((s) => s.sel);
  // P4: kept in the project (sets made before, on this computer only, move into it once)
  const key = `ls.editor.vis.${docName}`;
  const groups: VisGroup[] = useEditor((s) => s.doc?.editor?.visSets) ?? [];
  const docId = useEditor((s) => s.doc?.docId);
  useEffect(() => {
    const old = readVis(key);
    if (old.length && !useEditor.getState().doc?.editor?.visSets?.length) {
      void setVisSets(old).then(() => {
        try {
          localStorage.removeItem(key);
        } catch {
          /* private window */
        }
      });
    }
  }, [key, docId]);
  const save = (g: VisGroup[]) => void setVisSets(g);
  const s = useEditor.getState();
  const n = hidden.brushes.size + hidden.entities.size;
  const has = sel.brushes.length + sel.entities.length > 0;
  const isHidden = (g: VisGroup) => g.brushes.every((b) => hidden.brushes.has(b)) && g.entities.every((e) => hidden.entities.has(e));
  const toggle = (g: VisGroup) => {
    const brushes = new Set(hidden.brushes);
    const entities = new Set(hidden.entities);
    const hide = !isHidden(g);
    for (const b of g.brushes) hide ? brushes.add(b) : brushes.delete(b);
    for (const e of g.entities) hide ? entities.add(e) : entities.delete(e);
    s.set({ hidden: { brushes, entities } });
  };
  // P5: called Visgroups (Hammer's word: .rmf imports bring theirs in), with a header and labelled columns
  return (
    <div className="editor-vis" role="group" aria-label={tr("editor:panels.visgroups")}>
      <div className="editor-vis-head">
        <strong>{tr("editor:panels.visgroups")}</strong>
        {groups.length > 0 && <span className="muted">{groups.length}</span>}
        <span className="muted editor-vis-hidden">{n ? `${n} hidden` : tr("editor:panels.nothingHidden")}</span>
        <button type="button" className="btn small" disabled={!n} data-cmd="sel.showAll" title={tr("editor:panels.showEverything")} onClick={() => showAll()}>
          {tr("editor:panels.showAll")}
        </button>
        <button
          type="button"
          className="btn small"
          disabled={!has}
          title={has ? tr("editor:panels.aNamedGroupOfWhats") : tr("editor:panels.pickSomeBrushesOrEntities")}
          onClick={() => {
            const ids = selectionIds();
            save([...groups, { name: `Visgroup ${groups.length + 1}`, brushes: ids.brushes, entities: ids.entities }]);
          }}
        >
          {tr("editor:panels.newVisgroup")}
        </button>
      </div>
      {groups.length > 0 && (
        <div className="editor-vis-cols muted" aria-hidden="true">
          <span>{tr("editor:panels.shown")}</span>
          <span>{tr("editor:panels.name")}</span>
          <span>{tr("editor:panels.things")}</span>
          <span />
        </div>
      )}
      {groups.map((g, i) => (
        <div key={i} className="editor-tree-row editor-vis-row">
          <label className="editor-check" title={isHidden(g) ? tr("editor:panels.isHiddenTickToShow", { name: g.name }) : tr("editor:panels.isShownUntickToHide", { name: g.name })}>
            <input type="checkbox" checked={!isHidden(g)} aria-label={tr("editor:panels.showVisgroup", { name: g.name })} onChange={() => toggle(g)} />
          </label>
          <input className="editor-vis-name" value={g.name} aria-label={tr("editor:panels.visgroupName")} title={tr("editor:panels.theVisgroupsNameClick")} onChange={(e) => save(groups.map((x, j) => (j === i ? { ...x, name: e.target.value } : x)))} />
          <button type="button" className="linklike editor-vis-count" title={tr("editor:panels.pickTheThings", { count: g.brushes.length + g.entities.length })} onClick={() => s.select({ brushes: g.brushes, entities: g.entities, face: null })}>
            {g.brushes.length + g.entities.length}
          </button>
          <button type="button" className="btn small icon" aria-label={tr("editor:panels.removeVisgroup", { name: g.name })} title={tr("editor:panels.removeTheVisgroupNotWhats")} onClick={() => save(groups.filter((_, j) => j !== i))}>
            ×
          </button>
        </div>
      ))}
    </div>
  );
}

type VisGroup = { name: string; brushes: number[]; entities: number[] };
function readVis(key: string): VisGroup[] {
  try {
    const v = JSON.parse(localStorage.getItem(key) ?? "[]");
    return Array.isArray(v) ? v.filter((x) => x && typeof x.name === "string" && Array.isArray(x.brushes) && Array.isArray(x.entities)) : [];
  } catch {
    return [];
  }
}

// ---- texture browser -----------------------------------------------------------------

export function TextureBrowser() {
  const docWads = useEditor((s) => s.doc?.world.wads.join(";"));
  const current = useEditor((s) => s.texture);
  const [list, setList] = useState<WadTextures[] | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const [more, setMore] = useState(200);
  const [wad, setWad] = useState("");
  // 2.0 (editor parity): only the textures this map uses (Hammer's and J.A.C.K.'s filter)
  const [usedOnly, setUsedOnly] = useState(() => {
    try {
      return localStorage.getItem("ls.editor.texUsed") === "1";
    } catch {
      return false;
    }
  });
  const brushes = useEditor((s) => s.brushes);
  const used = useMemo(() => {
    const u = new Set<string>();
    for (const b of brushes.values()) for (const t of b.textures) u.add(t.toLowerCase());
    return u;
  }, [brushes]);
  useEffect(() => {
    let live = true;
    setList(null);
    void getTextures().then((r) => {
      if (!live) return;
      if (r.error) setErr(serverText(r));
      else if (r.noGame) setErr(tr("editor:panels.setUpTheGame"));
      else {
        setErr(null);
        setList(r.wads);
      }
    });
    return () => {
      live = false;
    };
  }, [docWads]);
  const s = useEditor.getState();
  const query = q.trim().toLowerCase();
  const all = useMemo(
    () => (list ?? []).filter((w) => !wad || w.name === wad).flatMap((w) => w.textures.map((t) => ({ ...t, wad: w.name }))).filter((t) => (!query || t.name.includes(query)) && (!usedOnly || used.has(t.name.toLowerCase()))),
    [list, query, wad, usedOnly, used],
  );
  const paint = (name: string) => {
    s.set({ texture: name });
    const ids = selectionIds().brushes;
    const faces = facesOf(s.sel);
    if (faces.length) void s.cmd({ op: "set_texture", faces: faces.map((f) => [f.brush, f.face]), texture: name });
    else if (ids.length) void s.cmd({ op: "set_texture", faces: ids.map((b) => [b, null]), texture: name });
  };
  return (
    <section className="tools-panel editor-textures">
      <div className="editor-row">
        <input type="search" placeholder={tr("editor:panels.findATexture")} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tr("editor:panels.findATexture")} />
        <select value={wad} onChange={(e) => setWad(e.target.value)} aria-label={tr("editor:panels.whichWad")} title={tr("editor:panels.showOneTextureFile")}>
          <option value="">{tr("editor:panels.allWads")}</option>
          {(list ?? []).filter((w) => w.found).map((w) => (
            <option key={w.name} value={w.name}>
              {w.name.toLowerCase() === "sdhlt.wad" ? tr("editorParity:textures.toolWad", { count: w.textures.length }) : `${w.name} (${w.textures.length})`}
            </option>
          ))}
        </select>
      </div>
      <div className="editor-row wrap">
        <label className="editor-check" title={tr("editorParity:textures.usedOnlyHint")}>
          <input
            type="checkbox"
            checked={usedOnly}
            onChange={(e) => {
              setUsedOnly(e.target.checked);
              try {
                localStorage.setItem("ls.editor.texUsed", e.target.checked ? "1" : "0");
              } catch {
                /* fine */
              }
            }}
          />{" "}
          {tr("editorParity:textures.usedOnly", { count: used.size })}
        </label>
      </div>
      {list && !list.some((w) => w.name.toLowerCase() === "sdhlt.wad" && w.found) && <p className="small-note muted">{tr("editorParity:textures.toolWadMissing")}</p>}
      <RecentTextures onPick={(t) => s.set({ texture: t })} onPaint={paint} />
      <p className="small-note muted">{tr("editor:panels.clickToChooseDoubleClick")} {tr("editor:panels.texturesDot", { count: all.length })}</p>
      {err && <p className="small-note">{err}</p>}
      {!list && !err && (
        <p className="small-note muted">
          <span className="spinner" aria-hidden="true" />
          {tr("editor:panels.readingTheTextureFiles")}
        </p>
      )}
      {list?.filter((w) => !w.found).map((w) => (
        <p key={w.name} className="small-note muted">
          {w.name}: {w.error ?? tr("editor:panels.notFound")}
        </p>
      ))}
      <div className="editor-tex-grid">
        {all.slice(0, more).map((t) => (
          <button
            key={t.wad + t.name}
            type="button"
            className="editor-tex"
            aria-pressed={t.name.toLowerCase() === current.toLowerCase()}
            title={tr("editor:panels.dragOntoAFaceAlt", { name: t.name, width: t.width, height: t.height, wad: t.wad })}
            onClick={() => s.set({ texture: t.name })}
            onDoubleClick={() => paint(t.name)}
            draggable /* P5: onto a face in the views */
            onDragStart={(e) => {
              e.dataTransfer.setData(TEXTURE_MIME, t.name);
              e.dataTransfer.setData("text/plain", t.name);
              e.dataTransfer.effectAllowed = "copy";
            }}
            onDragEnd={() => useP5.getState().set({ dropFace: null })}
          >
            <img src={texUrl(t.name)} alt="" loading="lazy" />
            <span>{t.name}</span>
          </button>
        ))}
      </div>
      {all.length > more && (
        <button type="button" className="btn small" onClick={() => setMore(more + 200)}>
          {tr("editor:outlinePanel.showMoreLeft", { count: all.length - more })}
        </button>
      )}
    </section>
  );
}

export function BusyLabel({ busy, label }: { busy: boolean; label: string }) {
  return busy ? (
    <span className="editor-busy">
      <span className="spinner" aria-hidden="true" />
      {label}
    </span>
  ) : null;
}

export { BusyButton };
