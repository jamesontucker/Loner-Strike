// The range's View menu, in both studios: where it's looked at from (when there's a choice), what's drawn
// over it, and the measurements. It stays open while things are switched.

import { useEffect, useRef, useState } from "react";
import { Popover } from "../common/Popover";
import { COLORS } from "./measure";
import { isOn, MEASURES, layers as store, useLayers, type Layer, type Place } from "./layers";
import "./viewmenu.css";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "range");

export function ViewMenu({ place, layers, measures = [], cameras, camera, onCamera, label, className = "btn small" }: {
  place: Place;
  /** the ones that apply to what's on show (layersFor) */
  layers: Layer[];
  measures?: Layer[];
  /** [value, words]: none, no cameras to choose from */
  cameras?: readonly (readonly [string, string])[];
  camera?: string;
  onCamera?: (c: string) => void;
  label?: string;
  /** the button's look */
  className?: string;
}) {
  useLayers();
  const [open, setOpen] = useState(false);
  const first = useRef<HTMLDivElement>(null);
  // (the panel is drawn at the end of the page: Tab alone wouldn't find it)
  useEffect(() => {
    if (open) first.current?.querySelector<HTMLElement>("input:checked, input")?.focus();
  }, [open]);
  // (a weapon's marks, trails and ammo are the game's; a class's path is the studio's; glows are the game's)
  const game = layers.filter((l) => l === "glows" || (place === "weapon" && (l === "hits" || l === "path" || l === "ammo")));
  const all = [...layers, ...measures];
  const box = (l: Layer) => (
    <label key={l} className="vm-row">
      <input type="checkbox" checked={isOn(place, l)} onChange={(e) => store.set(place, [l], e.target.checked)} data-layer={l} />
      {COLORS[l] !== undefined && <i className="vm-swatch" style={{ background: `#${COLORS[l]!.toString(16).padStart(6, "0")}` }} aria-hidden="true" />}
      {tx(`layer.${place === "class" && l === "labels" ? "tags" : l}`)}
    </label>
  );
  return (
    <span className="vm-anchor">
      <button type="button" className={className} aria-haspopup="dialog" aria-expanded={open} onClick={() => setOpen(!open)}>
        {label ?? tx("viewMenu")} <span aria-hidden="true">▾</span>
      </button>
      <Popover open={open} onClose={() => setOpen(false)} label={label ?? tx("viewMenu")} className="vm">
        <div ref={first} className="vm-in">
        {cameras && cameras.length > 0 && (
          <fieldset>
            <legend>{tx("camera")}</legend>
            {cameras.map(([v, l]) => (
              <label key={v} className="vm-row">
                <input type="radio" name={`vm-camera-${place}`} checked={v === camera} onChange={() => onCamera?.(v)} />
                {l}
              </label>
            ))}
          </fieldset>
        )}
        {game.length > 0 && (
          <fieldset>
            <legend>{tx("inGame")}</legend>
            {game.map(box)}
          </fieldset>
        )}
        <fieldset>
          <legend>{tx("showHere")}</legend>
          {layers.filter((l) => !game.includes(l)).map(box)}
        </fieldset>
        {measures.length > 0 && (
          <fieldset>
            <legend>{tx("measure")}</legend>
            <label className="vm-row vm-all">
              <input
                type="checkbox"
                checked={measures.every((l) => isOn(place, l))}
                ref={(el) => {
                  if (el) el.indeterminate = measures.some((l) => isOn(place, l)) && !measures.every((l) => isOn(place, l));
                }}
                onChange={(e) => store.set(place, MEASURES, e.target.checked)}
              />
              {tx("allMeasures")}
            </label>
            {measures.map(box)}
          </fieldset>
        )}
        <div className="vm-foot">
          <button type="button" className="btn small" onClick={() => store.set(place, layers, true)}>
            {tx("showAll")}
          </button>
          <button type="button" className="btn small" onClick={() => store.set(place, all, false)}>
            {tx("hideAll")}
          </button>
          <button type="button" className="btn small" onClick={() => store.reset(place)}>
            {tx("reset")}
          </button>
        </div>
        </div>
      </Popover>
    </span>
  );
}
