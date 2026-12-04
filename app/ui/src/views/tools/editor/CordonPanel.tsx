// The cordon (Compile tab): compile only some boxes of the map, for quick looks at one area.
// In the panel: one line (on/off, how many boxes, the seal) and the quick "box round what's
// picked"; everything else in the Cordon dialog. Boxes come from what's picked or what's in
// view, are drawn in 3D (everything outside dimmed while the cordon is on), and are kept in the
// project. Sealed in sky (the sun gets in) or black (indoor light stays as in the full map);
// lights near the boxes can come along.

import { useState } from "react";
import type { Vec3 } from "../viewer/coords";
import type { CordonBox } from "./editorApi";
import { DialogSection, EditorDialog, Field } from "./EditorDialog";
import { cordonOf, setCordon, viewBox } from "./extras";
import { selectionBounds, useEditor } from "./store";
import "./p4.css";
import "./dialog.css";
import { tr } from "../../../i18n";

const fmt = (v: Vec3) => v.map((x) => Math.round(x)).join(" ");

/** The picked things' box with a little room round it (walls aren't flush with the seal). */
function fromSelection(): CordonBox | null {
  const b = selectionBounds();
  if (!b) return null;
  return { min: b[0].map((x) => Math.floor((x - 64) / 16) * 16) as Vec3, max: b[1].map((x) => Math.ceil((x + 64) / 16) * 16) as Vec3 };
}

export function CordonPanel({ disabled }: { disabled?: boolean }) {
  const doc = useEditor((s) => s.doc);
  const sel = useEditor((s) => s.sel);
  const [open, setOpen] = useState(false);
  const c = cordonOf(doc);
  const hasSel = sel.brushes.length + sel.entities.length > 0;
  const on = c.on && c.boxes.length > 0;
  const summary = !c.boxes.length ? tr("editor:cordonPanel.wholeMap") : tr(`editor:cordonPanel.summary.${on ? "on" : "off"}.${c.seal === "black" ? "black" : "sky"}${c.keepLights ? "Lights" : ""}`, { count: c.boxes.length });
  return (
    <div className="p4-cordon-line">
      <label className="ed-check" title={c.boxes.length ? tr("editor:cordonPanel.compileOnlyWhatsInside") : tr("editor:cordonPanel.addABoxFirst")}>
        <input type="checkbox" checked={on} disabled={disabled || !c.boxes.length} onChange={(e) => void setCordon({ on: e.target.checked })} />
        <span className="ed-ellipsis" title={summary}>
          Cordon: {summary}
        </span>
      </label>
      <span className="p4-actions">
        <button type="button" className="btn small" disabled={disabled || !hasSel} title={hasSel ? tr("editor:cordonPanel.compileOnlyABoxRound") : tr("editor:cordonPanel.pickSomethingFirst")} onClick={() => { const b = fromSelection(); if (b) void setCordon({ boxes: [b], on: true }); }}>
          {tr("editor:cordonPanel.boxRoundWhatsPicked")}
        </button>
        <button type="button" className="btn small" disabled={disabled} onClick={() => setOpen(true)}>
          {tr("editor:cordonPanel.cordon2")}
        </button>
      </span>
      {open && <CordonDialog onClose={() => setOpen(false)} />}
    </div>
  );
}

function CordonDialog({ onClose }: { onClose: () => void }) {
  const doc = useEditor((s) => s.doc);
  const sel = useEditor((s) => s.sel);
  const c = cordonOf(doc);
  const hasSel = sel.brushes.length + sel.entities.length > 0;
  const [msg, setMsg] = useState<string | null>(null);
  const add = (b: CordonBox | null, replace: boolean) => {
    if (!b) return setMsg(tr("editor:cordonPanel.pickSomeBrushesOrEntities"));
    setMsg(null);
    void setCordon({ boxes: replace ? [b] : [...c.boxes, b].slice(0, 32), on: true });
  };
  const fromView = () => {
    const b = doc ? viewBox(doc.bounds) : null;
    if (!b) return setMsg(tr("editor:cordonPanel.openAView"));
    add(b, false);
  };
  return (
    <EditorDialog
      title={tr("editor:cordonPanel.cordon")}
      subtitle={tr("editor:cordonPanel.compileOnlyPart")}
      onClose={onClose}
      closeLabel={tr("toolsCommon:done")}
      error={msg}
      secondary={
        <label className="ed-check">
          <input type="checkbox" checked={c.on && c.boxes.length > 0} disabled={!c.boxes.length} onChange={(e) => void setCordon({ on: e.target.checked })} /> {tr("editor:cordonPanel.compileOnlyInsideTheBoxes")}
        </label>
      }
    >
      <DialogSection title={tr("editor:cordonPanel.boxes")} aside={<span className="small-note muted">{tr("editor:cordonPanel.boxesOf", { count: c.boxes.length, max: 32 })}</span>}>
        <div className="ed-inline">
          <button type="button" className="btn small" disabled={!hasSel} title={tr("editor:cordonPanel.oneBoxRoundWhatsPicked")} onClick={() => add(fromSelection(), true)}>
            {tr("editor:cordonPanel.roundWhatsPicked")}
          </button>
          <button type="button" className="btn small" disabled={!hasSel} title={tr("editor:cordonPanel.anotherBoxRoundWhatsPicked")} onClick={() => add(fromSelection(), false)}>
            {tr("editor:cordonPanel.addOneRoundWhatsPicked")}
          </button>
          <button type="button" className="btn small" title={tr("editor:cordonPanel.aBoxRound")} onClick={fromView}>
            {tr("editor:cordonPanel.addOneFromTheView")}
          </button>
        </div>
        {c.boxes.length ? (
          <ul className="ed-list">
            {c.boxes.map((b, i) => (
              <li key={i}>
                <span className="mono" title={tr("editor:cordonPanel.range", { min: fmt(b.min), max: fmt(b.max) })}>
                  {i + 1}. {fmt(b.min)} → {fmt(b.max)}
                </span>
                <button type="button" className="btn small icon" aria-label={tr("editor:cordonPanel.removeBox", { number: i + 1 })} title={tr("editor:cordonPanel.removeThisBox")} onClick={() => void setCordon({ boxes: c.boxes.filter((_, j) => j !== i), on: c.boxes.length > 1 && c.on })}>
                  ×
                </button>
              </li>
            ))}
          </ul>
        ) : (
          <p className="small-note muted">{tr("editor:cordonPanel.noBoxesYetTheWhole")}</p>
        )}
        {c.boxes.length > 0 && (
          <button type="button" className="btn small" onClick={() => void setCordon({ boxes: [], on: false })}>
            {tr("editor:cordonPanel.removeAllBoxes")}
          </button>
        )}
      </DialogSection>
      <DialogSection title={tr("editor:cordonPanel.howItsClosedOff")} cols={2}>
        <Field label={tr("editor:cordonPanel.seal")} hint={tr("editor:cordonPanel.skyLetsTheSun")}>
          {(id) => (
            <select id={id} value={c.seal} onChange={(e) => void setCordon({ seal: e.target.value as "sky" | "black" })}>
              <option value="sky">{tr("editor:cordonPanel.skyOutdoors")}</option>
              <option value="black">{tr("editor:cordonPanel.blackIndoors")}</option>
            </select>
          )}
        </Field>
        <Field label={tr("editor:cordonPanel.lights")} hint={tr("editor:cordonPanel.lightsUpTo1024Units")}>
          {(id) => (
            <label className="ed-check" htmlFor={id}>
              <input id={id} type="checkbox" checked={c.keepLights} onChange={(e) => void setCordon({ keepLights: e.target.checked })} /> {tr("editor:cordonPanel.keepLightsFromOutside")}
            </label>
          )}
        </Field>
      </DialogSection>
      <p className="small-note muted">{tr("editor:cordonPanel.touchingBoxesAreJoinedLinks")}</p>
    </EditorDialog>
  );
}
