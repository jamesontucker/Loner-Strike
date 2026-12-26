// Skin Studio's stickers panel: add a picture, text or shape; pick one to change its size, turn,
// opacity and mirror (and its text or shape); order and remove them. Placing and moving happen
// on the 3D preview (drag a picture onto the model; drag the selected sticker over it).

import { useRef } from "react";
import { Info } from "../../../ui";
import { NumBox } from "../../../numberSlider";
import { tr, type Vars } from "../../../i18n";
import { FONTS, SHAPES, type FontKey, type ShapeKey } from "./stickers";
import type { SkinLayer } from "./skinsApi";

const tx = (k: string, v?: Vars) => tr(k, v, "skins");

type Props = {
  layers: SkinLayer[];
  sel: number;
  onSelect: (i: number) => void;
  onChange: (i: number, patch: Partial<SkinLayer>) => void;
  onText: (i: number, text: NonNullable<SkinLayer["text"]>) => void;
  onShape: (i: number, shape: NonNullable<SkinLayer["shape"]>) => void;
  onRemove: (i: number) => void;
  onMove: (i: number, by: -1 | 1) => void;
  onAddPicture: (f: File) => void;
  onAddText: () => void;
  onAddShape: (s: ShapeKey) => void;
  /** ready-made places for this model (chest, back, arm / side, other side) */
  spots: string[];
  onSpot: (i: number, spot: string) => void;
  /** the largest sensible sticker width on this model, model units */
  maxWidth: number;
  busy: boolean;
};

export function StickersPanel(p: Props) {
  const file = useRef<HTMLInputElement>(null);
  const l = p.layers[p.sel];
  /** a slider and its number box; `snap`: the grid a typed number goes onto (default `step`) */
  const slider = (key: string, label: string, value: number, min: number, max: number, step: number, set: (v: number) => void, o: { suffix?: string; digits?: number; snap?: number; fixed?: boolean } = {}) => (
    <label key={key} className="cs-ctl sks-slider">
      <span>{label}</span>
      <input type="range" min={min} max={max} step={step} value={value} onChange={(e) => set(Number(e.target.value))} aria-label={label} />
      <NumBox value={value} min={min} max={max} step={step} snap={o.snap} digits={o.digits} fixed={o.fixed} suffix={o.suffix} label={label} onChange={set} />
    </label>
  );
  return (
    <fieldset className="sks-group sks-stickers">
      <legend>
        {tx("stickers.title")} <Info text={tx("stickers.help")} />
      </legend>
      <div className="row sks-wide">
        <button type="button" className="btn small" disabled={p.busy} onClick={() => file.current?.click()}>{tx("stickers.addPicture")}</button>
        <input ref={file} type="file" accept="image/png,image/jpeg" hidden aria-label={tx("stickers.addPicture")} onChange={(e) => (e.target.files?.[0] && p.onAddPicture(e.target.files[0]), (e.target.value = ""))} />
        <button type="button" className="btn small" disabled={p.busy} onClick={p.onAddText}>{tx("stickers.addText")}</button>
        <select className="sks-shape-add" value="" disabled={p.busy} onChange={(e) => e.target.value && p.onAddShape(e.target.value as ShapeKey)} aria-label={tx("stickers.addShape")}>
          <option value="">{tx("stickers.addShape")}</option>
          {SHAPES.map((s) => <option key={s} value={s}>{tx(`stickers.shape.${s}`)}</option>)}
        </select>
      </div>
      {p.layers.length === 0 ? (
        <p className="muted small-note">{tx("stickers.none")}</p>
      ) : (
        <ul className="sks-layers" role="listbox" aria-label={tx("stickers.list")}>
          {p.layers.map((x, i) => (
            <li key={i} role="option" aria-selected={i === p.sel} className={i === p.sel ? "on" : ""}>
              <button type="button" className="sks-layer-pick" onClick={() => p.onSelect(i)}>
                <img src={x.png} alt="" />
                <span>{x.kind === "text" ? x.text?.text || tx("stickers.text") : x.name || tx(`stickers.kind.${x.kind}`)}</span>
              </button>
              <button type="button" className="btn small" disabled={i === 0} onClick={() => p.onMove(i, -1)} aria-label={tx("stickers.down")} title={tx("stickers.down")}>▼</button>
              <button type="button" className="btn small" disabled={i === p.layers.length - 1} onClick={() => p.onMove(i, 1)} aria-label={tx("stickers.up")} title={tx("stickers.up")}>▲</button>
              <button type="button" className="btn small danger" onClick={() => p.onRemove(i)} aria-label={tx("stickers.remove")} title={tx("stickers.remove")}>✕</button>
            </li>
          ))}
        </ul>
      )}
      {l && (
        <div className="sks-layer-edit">
          {p.spots.length > 0 && (
            <div className="row sks-wide">
              <span className="muted">{tx("stickers.putOn")}</span>
              {p.spots.map((s) => <button key={s} type="button" className="btn small" onClick={() => p.onSpot(p.sel, s)}>{tx(`stickers.spot.${s}`)}</button>)}
            </div>
          )}
          {l.kind === "text" && l.text && (
            <div className="row sks-wide">
              <input type="text" maxLength={40} value={l.text.text} onChange={(e) => p.onText(p.sel, { ...l.text!, text: e.target.value })} aria-label={tx("stickers.text")} />
              <select value={l.text.font} onChange={(e) => p.onText(p.sel, { ...l.text!, font: e.target.value as FontKey })} aria-label={tx("stickers.font")}>
                {(Object.keys(FONTS) as FontKey[]).map((f) => <option key={f} value={f} style={{ fontFamily: FONTS[f].family }}>{FONTS[f].label}</option>)}
              </select>
              <input type="color" value={l.text.color} onChange={(e) => p.onText(p.sel, { ...l.text!, color: e.target.value })} aria-label={tx("stickers.color")} />
              <label className="tl-check">
                <input type="checkbox" checked={!!l.text.outline} onChange={(e) => p.onText(p.sel, { ...l.text!, outline: e.target.checked ? "#000000" : null })} />
                {tx("stickers.outline")}
              </label>
              {l.text.outline && <input type="color" value={l.text.outline} onChange={(e) => p.onText(p.sel, { ...l.text!, outline: e.target.value })} aria-label={tx("stickers.outlineColor")} />}
            </div>
          )}
          {l.kind === "shape" && l.shape && (
            <div className="row sks-wide">
              <select value={l.shape.shape} onChange={(e) => p.onShape(p.sel, { ...l.shape!, shape: e.target.value as ShapeKey })} aria-label={tx("stickers.shapeKind")}>
                {SHAPES.map((s) => <option key={s} value={s}>{tx(`stickers.shape.${s}`)}</option>)}
              </select>
              <input type="color" value={l.shape.color} onChange={(e) => p.onShape(p.sel, { ...l.shape!, color: e.target.value })} aria-label={tx("stickers.color")} />
              <input type="color" value={l.shape.color2 ?? "#ffffff"} onChange={(e) => p.onShape(p.sel, { ...l.shape!, color2: e.target.value })} aria-label={tx("stickers.color2")} />
            </div>
          )}
          {slider("size", tx("stickers.size"), Math.round(l.width * 10) / 10, Math.max(0.5, p.maxWidth / 40), p.maxWidth, Math.max(0.1, p.maxWidth / 200), (w) => p.onChange(p.sel, { width: w, height: (w * l.height) / l.width }), { digits: 1, snap: 0.1, fixed: true })}
          {slider("angle", tx("stickers.angle"), l.angle, -180, 180, 1, (a) => p.onChange(p.sel, { angle: a }), { suffix: "°" })}
          {slider("opacity", tx("stickers.opacity"), Math.round(l.opacity * 100), 5, 100, 1, (o) => p.onChange(p.sel, { opacity: o / 100 }), { suffix: "%" })}
          <label className="tl-check">
            <input type="checkbox" checked={l.mirror} onChange={(e) => p.onChange(p.sel, { mirror: e.target.checked })} />
            {tx("stickers.mirror")}
          </label>
          <p className="muted small-note">{tx("stickers.moveNote")}</p>
        </div>
      )}
    </fieldset>
  );
}
