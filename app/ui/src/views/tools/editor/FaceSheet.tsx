// The face sheet (Hammer's texture application tool, modernised): the picked faces' texture
// and its numbers, justify and align buttons, treat-as-one, recent textures. In the 3D view
// the picked face can be dragged to slide its texture, with handles to turn and stretch it.

import { FaceFacts } from "./InspectParts"; // P5
import { viewBasis } from "./AxisTriad"; // P5
import { useP5 } from "./p5store"; // P5
import { usePanes } from "./panes"; // P5
import { useEffect, useState } from "react";
import { Info } from "../../../ui";
import { alignOf, texUrl } from "./editorApi";
import { facesOf, useEditor, type FaceRef } from "./store";
import { tr } from "../../../i18n";

const round = (x: number, k = 1000) => Math.round(x * k) / k;

/** A number box that sends on Enter or when you leave it (only if it changed). */
function NumField({ label, value, step, onSet, title }: { label: string; value: number | null; step: number; onSet: (v: number) => void; title?: string }) {
  const shown = value == null ? "" : String(round(value));
  const [text, setText] = useState(shown);
  useEffect(() => setText(shown), [shown]);
  const commit = () => {
    const n = Number(text);
    if (text.trim() === "" || !Number.isFinite(n) || text === shown) return setText(shown);
    onSet(n);
  };
  return (
    <label className="editor-num" title={title}>
      <span>{label}</span>
      <input
        type="number"
        step={step}
        value={text}
        placeholder={value == null ? "mixed" : undefined}
        onChange={(e) => setText(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => {
          if (e.key === "Enter") commit();
          if (e.key === "Escape") setText(shown);
        }}
      />
    </label>
  );
}

export function RecentTextures({ onPick, onPaint }: { onPick: (t: string) => void; onPaint?: (t: string) => void }) {
  const recent = useEditor((s) => s.recentTex);
  const current = useEditor((s) => s.texture);
  if (!recent.length) return null;
  return (
    <div className="editor-recent" role="list" aria-label={tr("editor:faceSheet.recentTextures")}>
      {recent.map((t) => (
        <button
          key={t}
          type="button"
          role="listitem"
          className="editor-recent-tex"
          aria-pressed={t.toLowerCase() === current.toLowerCase()}
          title={onPaint ? tr("editor:faceSheet.paintHint", { texture: t }) : t}
          onClick={() => onPick(t)}
          onDoubleClick={() => onPaint?.(t)}
        >
          <img src={texUrl(t)} alt={t} onError={(e) => (e.currentTarget.style.visibility = "hidden")} />
        </button>
      ))}
    </div>
  );
}

export function FaceSheet() {
  const sel = useEditor((s) => s.sel);
  const brushes = useEditor((s) => s.brushes);
  const texture = useEditor((s) => s.texture);
  const grid = useEditor((s) => s.grid);
  const one = useEditor((s) => s.treatAsOne);
  const lock = useEditor((s) => s.textureLock);
  const [fit, setFit] = useState<[number, number]>([1, 1]);
  const eyedrop = useP5((p) => p.eyedrop);
  const s = useEditor.getState();
  const refs = facesOf(sel);
  const faces = refs.map((r) => brushes.get(r.brush)?.faces.find((x) => x.face === r.face)).filter((f) => !!f);
  const first = faces[0];
  const a = alignOf(first);
  const aligns = faces.map(alignOf);
  // a number is shown only when every picked face has the same one
  const same = (k: "ou" | "ov" | "su" | "sv" | "rot") => (a && aligns.every((x) => x && Math.abs(x[k] - a[k]) < 1e-6) ? a[k] : null);
  const texNames = [...new Set(faces.map((f) => f.texture))];
  const list = refs.map((r: FaceRef) => [r.brush, r.face]);
  const align = (action: string, extra: Record<string, unknown> = {}) => void s.cmd({ op: "align", faces: list, action, one, ...extra });
  const set = (k: string, v: number) => align("set", { [k]: v });
  const paint = (t: string) => void s.cmd({ op: "set_texture", faces: list, texture: t });
  return (
    <section className="tools-panel editor-facesheet">
      <h3>
        {refs.length === 1 ? tr("editor:faceSheet.face") : tr("editor:count.faces", { count: refs.length })}{" "}
        <Info text={tr("editor:faceSheet.shiftClickFaces")} />
      </h3>
      <div className="editor-face-tex">
        {first && <img src={texUrl(first.texture)} alt="" onError={(e) => (e.currentTarget.style.visibility = "hidden")} />}
        <div>
          <div className="mono">{texNames.length === 1 ? texNames[0] : `${texNames.length} textures`}</div>
          <div className="editor-row wrap">
            <button type="button" className="btn small" disabled={!faces.length || texNames.every((t) => t === texture)} onClick={() => paint(texture)} title={tr("editor:faceSheet.putTheCurrentTexture")}>
              Paint “{texture}”
            </button>
            {texNames.length === 1 && texNames[0] !== texture && (
              <button type="button" className="btn small" onClick={() => s.set({ texture: texNames[0] })}>
                {tr("editor:faceSheet.useThisOne")}
              </button>
            )}
            <button
              type="button"
              className="btn small"
              aria-pressed={eyedrop}
              title={tr("editor:faceSheet.pickUpATextureClick")}
              onClick={() => {
                useP5.getState().set({ eyedrop: !eyedrop });
                if (!eyedrop && s.tool !== "texture") s.set({ tool: "texture" });
              }}
            >
              {eyedrop ? tr("editor:faceSheet.clickAFace") : tr("editor:faceSheet.pickUp")}
            </button>
          </div>
        </div>
      </div>
      <RecentTextures onPick={(t) => s.set({ texture: t })} onPaint={paint} />
      <FaceFacts /> {/* P5: which brush, which way, world or face aligned */}

      <div className="editor-sheet-grid">
        <span className="editor-sheet-head" />
        <span className="editor-sheet-head">{tr("editor:faceSheet.across")}</span>
        <span className="editor-sheet-head">{tr("editor:faceSheet.down")}</span>
        <span className="editor-sheet-label" title={tr("editor:faceSheet.textureOffsetInPixels")}>{tr("editor:faceSheet.shift")}</span>
        <NumField label={tr("editor:faceSheet.shiftAcross")} value={same("ou")} step={grid} onSet={(v) => set("ou", v)} />
        <NumField label={tr("editor:faceSheet.shiftDown")} value={same("ov")} step={grid} onSet={(v) => set("ov", v)} />
        <span className="editor-sheet-label" title={tr("editor:faceSheet.unitsPerTexturePixel")}>{tr("editor:faceSheet.scale")}</span>
        <NumField label={tr("editor:faceSheet.scaleAcross")} value={same("su")} step={0.05} onSet={(v) => set("su", v)} />
        <NumField label={tr("editor:faceSheet.scaleDown")} value={same("sv")} step={0.05} onSet={(v) => set("sv", v)} />
        <span className="editor-sheet-label">{tr("editor:faceSheet.turn")}</span>
        <NumField label={tr("editor:faceSheet.rotationDegrees")} value={same("rot")} step={15} onSet={(v) => set("rot", v)} />
        <span />
      </div>
      <div className="editor-row wrap editor-nudges">
        <button type="button" className="btn small" title={tr("editor:faceSheet.slideLeftPixels", { grid })} onClick={() => align("shift", { u: -grid, v: 0 })}>←</button>
        <button type="button" className="btn small" title={tr("editor:faceSheet.slideRightPixels", { grid })} onClick={() => align("shift", { u: grid, v: 0 })}>→</button>
        <button type="button" className="btn small" title={tr("editor:faceSheet.slideUpPixels", { grid })} onClick={() => align("shift", { u: 0, v: -grid })}>↑</button>
        <button type="button" className="btn small" title={tr("editor:faceSheet.slideDownPixels", { grid })} onClick={() => align("shift", { u: 0, v: grid })}>↓</button>
        <span className="editor-gap" />
        {[-90, -15, 15, 90].map((d) => (
          <button key={d} type="button" className="btn small" title={tr("editor:faceSheet.turnTheTexture")} onClick={() => align("rotate", { degrees: d })}>
            {d > 0 ? `+${d}°` : `${d}°`}
          </button>
        ))}
      </div>

      <h4>
        {tr("editor:faceSheet.justify")} <Info text={tr("editor:faceSheet.lineTheTextureUp")} />
      </h4>
      <div className="editor-justify" role="group" aria-label={tr("editor:faceSheet.justify")}>
        {(
          [
            ["left", "Left"],
            ["right", "Right"],
            ["top", "Top"],
            ["bottom", "Bottom"],
            ["center", "Center"],
            ["fit", "Fit"],
          ] as const
        ).map(([m, l]) => (
          <button key={m} type="button" className="btn small" onClick={() => align("justify", { mode: m })}>
            {l}
          </button>
        ))}
      </div>
      <label className="editor-check" title={tr("editor:faceSheet.justifyFitAndCenterWork")}>
        <input type="checkbox" checked={one} onChange={(e) => s.set({ treatAsOne: e.target.checked })} /> {tr("editor:faceSheet.treatAsOne")}
      </label>
      <div className="editor-row">
        <span className="muted">{tr("editor:faceSheet.fit")}</span>
        <input type="number" min={0.1} step={1} value={fit[0]} onChange={(e) => setFit([Number(e.target.value), fit[1]])} aria-label={tr("editor:faceSheet.repeatsAcross")} title={tr("editor:faceSheet.repeatsAcross")} />
        <span className="muted">×</span>
        <input type="number" min={0.1} step={1} value={fit[1]} onChange={(e) => setFit([fit[0], Number(e.target.value)])} aria-label={tr("editor:faceSheet.repeatsDown")} title={tr("editor:faceSheet.repeatsDown")} />
        <button type="button" className="btn small" title={tr("editor:faceSheet.fitTheTextureThisMany")} onClick={() => align("fit", { u: fit[0], v: fit[1] })}>
          {tr("editor:faceSheet.fitRepeats")}
        </button>
      </div>
      <h4>{tr("editor:faceSheet.align")}</h4>
      <div className="editor-row wrap">
        <button type="button" className="btn small" title={tr("editor:faceSheet.projectFromTheWorldsAxes")} onClick={() => align("world")}>
          {tr("editor:faceSheet.toTheWorld")}
        </button>
        <button type="button" className="btn small" title={tr("editor:faceSheet.lieFlatAlongThisFace")} onClick={() => align("face")}>
          {tr("editor:faceSheet.toTheFace")}
        </button>
        <button
          type="button"
          className="btn small"
          title={tr("editor:faceSheet.squareToTheViewYoure")}
          onClick={() => {
            const b = viewBasis(usePanes.getState().active ?? 0);
            if (!b) return s.notify(tr("editor:faceSheet.lookAtTheFace"), true);
            align("view", { right: b.right, up: b.up });
          }}
        >
          {tr("editor:faceSheet.toTheView")}
        </button>
      </div>
      <p className="small-note muted p5-face-mouse">
        {tr("editor:faceSheet.inThe3dView")} <b>{tr("editor:faceSheet.rightClick")}</b> {tr("editor:faceSheet.aFaceToPaint")}{texture}”; <b>{tr("editor:faceSheet.altRightClick")}</b> {tr("editor:faceSheet.paintItAndCarry")}{" "}<b>{tr("editor:faceSheet.altClick")}</b> {tr("editor:faceSheet.picksUpAFacesTexture")}
      </p>
      <label className="editor-check" title={tr("editor:faceSheet.texturesStayPut")}>
        <input type="checkbox" checked={lock} onChange={(e) => s.set({ textureLock: e.target.checked })} /> {tr("editor:faceSheet.textureLockWhenMovingBrushes")}
      </label>
    </section>
  );
}
