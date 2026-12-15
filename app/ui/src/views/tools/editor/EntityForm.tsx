// The entity inspector: a form from the entity definitions (our Counter-Strike FGD) with
// typed fields, flag checkboxes, choice lists, help, colour pickers, an angle dial and
// target name suggestions; keys the definition doesn't know, and unknown classes, fall back
// to plain key/value rows.

import { WeaponPicker } from "../common/WeaponPicker";
import { AssetPreview } from "./AssetPreview";
import { BrushFacts, TransformSection } from "./InspectParts"; // P5
import { useEffect, useMemo, useRef, useState } from "react";
import { Info } from "../../../ui";
import { useTools } from "../../../stores/tools";
import type { Vec3 } from "../viewer/coords";
import type { DocEntity, FgdClass, FgdKey } from "./editorApi";
import { useFgd } from "./fgd";
import { AssetButtons, useAssetDrop } from "./AssetPicker"; // P5
import { kindOfKey, type AssetKind } from "./contentApi"; // P5
import { CreaturePicker } from "../common/CreaturePicker"; // shared creatures
import { ClassListAdd } from "../common/ClassPicker"; // Class Studio
import { DecalChoice, isPath, PathButtons, useParityUi } from "./ParityPanels"; // 2.0 (editor parity)

/** P5: the kind of file a key names: by its FGD type or its value's file type, else by the key's
 *  name (model, sprite, noise…; never a brush model like *12). */
function keyAssetKind(key: string, value: string, fgdType?: string): AssetKind | null {
  if (value.trim().startsWith("*")) return null;
  const k = kindOfKey(value, fgdType);
  if (k) return k;
  if (/^noise\d*$/.test(key)) return "sound";
  if (!value.trim() && (key === "model" || key === "sprite")) return key === "sprite" ? "sprite" : null;
  return null;
}
import { creatureDef, loadCreatures, loadKits, markerDef, useKits } from "./kits"; // P5: kit markers, creature types
import { deleteSelection, duplicate } from "./Panels";
import { keyOf, originOf, selectionBounds, useEditor } from "./store";
import { openInspectMenu } from "./InspectMenu"; // right-click Copy / Paste
import { keyItems, propItems } from "./inspectMenus";
import { tr } from "../../../i18n";

const KEY_HELP: Record<string, string> = {
  get targetname() { return tr("editor:entityForm.thisEntitysNameSoOthers"); },
  get target() { return tr("editor:entityForm.theName"); },
  get killtarget() { return tr("editor:entityForm.nameOfWhat"); },
  get angle() { return tr("editor:entityForm.help.angle"); },
  get _light() { return tr("editor:entityForm.colorAndBrightnessRedGreen"); },
  get rendercolor() { return tr("editor:entityForm.tintColorRedGreenBlue"); },
  get renderamt() { return tr("editor:entityForm.howSeeThrough0"); },
  get rendermode() { return tr("editor:entityForm.help.rendermode"); },
  get spawnflags() { return tr("editor:entityForm.optionsAsANumberEach"); },
  get message() { return tr("editor:entityForm.textOrSoundFile"); },
  get wait() { return tr("editor:entityForm.secondsBeforeItCan"); },
  get speed() { return tr("editor:entityForm.howFastItMoves"); },
  get health() { return tr("editor:entityForm.help.health"); },
  get pitch() { return tr("editor:entityForm.help.pitch"); },
};

const fmt = (v: Vec3) => v.map((x) => Math.round(x)).join(" ");

function names(ents: DocEntity[]): string[] {
  return [...new Set(ents.map((e) => keyOf(e.keys, "targetname")).filter((x): x is string => !!x))].sort();
}

export function rgbToHex(v: string): string {
  const n = v.trim().split(/\s+/).map(Number);
  if (n.length < 3 || !n.slice(0, 3).every(Number.isFinite)) return "#ffffff";
  return "#" + n.slice(0, 3).map((x) => Math.max(0, Math.min(255, Math.round(x))).toString(16).padStart(2, "0")).join("");
}

export function hexToRgb(h: string): string {
  const n = parseInt(h.slice(1), 16);
  return `${(n >> 16) & 255} ${(n >> 8) & 255} ${n & 255}`;
}

/** A compass dial for "angle": drag or click to point it. */
export function AngleDial({ value, onChange }: { value: number; onChange: (v: number) => void }) {
  const r = 18;
  const a = (value * Math.PI) / 180;
  const set = (e: React.PointerEvent<SVGSVGElement>) => {
    const b = e.currentTarget.getBoundingClientRect();
    const x = e.clientX - (b.left + b.width / 2);
    const y = -(e.clientY - (b.top + b.height / 2));
    let deg = Math.round((Math.atan2(y, x) * 180) / Math.PI);
    if (!e.altKey) deg = Math.round(deg / 15) * 15;
    onChange((deg + 360) % 360);
  };
  return (
    <svg className="editor-dial" viewBox="-22 -22 44 44" width="44" height="44" onPointerDown={set} role="slider" aria-valuenow={value} aria-label={tr("editor:entityForm.facing")}>
      <circle r={r} />
      <line x1={0} y1={0} x2={Math.cos(a) * r} y2={-Math.sin(a) * r} />
      <text x={r - 2} y={3} fontSize="6">E</text>
      <text x={-2} y={-r + 7} fontSize="6">N</text>
    </svg>
  );
}

const setKey = (e: DocEntity, k: string, value: string) => void useEditor.getState().cmd({ op: "set_key", entity: e.id, key: k, value });

/** A plain key/value row (keys the definition doesn't know). */
function KeyField({ e, k, v, all }: { e: DocEntity; k: string; v: string; all: string[] }) {
  const [text, setText] = useState(v);
  useEffect(() => setText(v), [v]);
  const commit = (value: string) => value !== v && setKey(e, k, value);
  const list = k === "target" || k === "killtarget" || k === "master" ? `editor-names-${e.id}` : undefined;
  // P5: a file dragged from the Content Browser onto the field
  const drop = useAssetDrop(keyAssetKind(k, text), (nv) => (setText(nv), commit(nv)));
  return (
    <div className={`editor-key${drop.hot ? " p5-drop-hot" : ""}`} {...drop.props} onContextMenu={(ev) => openInspectMenu(ev, keyItems(k, v))}>
      <span className="editor-key-name" title={KEY_HELP[k] ?? k}>
        {k}
      </span>
      <div className="editor-key-value">
        {(k === "_light" || k === "rendercolor") && (
          <input
            type="color"
            value={rgbToHex(text)}
            onChange={(ev) => {
              const rest = text.trim().split(/\s+/).slice(3).join(" ");
              setText(`${hexToRgb(ev.target.value)}${rest ? " " + rest : ""}`);
            }}
            onBlur={() => commit(text)}
            aria-label={`${k} color`}
          />
        )}
        {k === "angle" && (
          <AngleDial
            value={Number(text) || 0}
            onChange={(deg) => {
              setText(String(deg));
              commit(String(deg));
            }}
          />
        )}
        <input
          value={text}
          list={list}
          onChange={(ev) => setText(ev.target.value)}
          onBlur={() => commit(text)}
          onKeyDown={(ev) => {
            if (ev.key === "Enter") commit(text);
            if (ev.key === "Escape") setText(v);
          }}
          aria-label={k}
          disabled={k === "classname"}
        />
        {list && (
          <datalist id={list}>
            {all.map((n) => (
              <option key={n} value={n} />
            ))}
          </datalist>
        )}
        <AssetPreview value={text} />
        {/* P5: Choose… / Show in Content Browser / Use selected */}
        {keyAssetKind(k, text) && <AssetButtons kind={keyAssetKind(k, text)!} value={text} label={k} set={(nv) => (setText(nv), commit(nv))} />}
        {k !== "classname" && (
          <button type="button" className="btn small icon" title={tr("editor:entityForm.removeThisKey")} aria-label={tr("editor:entityForm.removeKeyName", { key: k })} onClick={() => setKey(e, k, "")}>
            ×
          </button>
        )}
      </div>
    </div>
  );
}

/** One field from the definition, with the right control for its type. */
function DefField({ e, def, value, all }: { e: DocEntity; def: FgdKey; value: string | undefined; all: string[] }) {
  const v = value ?? "";
  const [text, setText] = useState(v);
  useEffect(() => setText(v), [v]);
  const commit = (nv: string) => nv !== v && setKey(e, def.name, nv);
  const id = `editor-f-${e.id}-${def.name}`;
  const label = (
    <label className="editor-def-label" htmlFor={id} title={`${def.name}${def.help ? `: ${def.help}` : ""}`}>
      {def.label}
      {def.help && <Info text={def.help} />}
    </label>
  );
  // P5: a file dragged from the Content Browser onto the field
  const drop = useAssetDrop(keyAssetKind(def.name, text, def.type), (nv) => (setText(nv), commit(nv)));
  if (def.type === "flags" && def.flags?.length) {
    const n = Number(v || def.default || 0) | 0;
    return (
      <fieldset className="editor-flags">
        <legend title="spawnflags">{def.label === "spawnflags" ? tr("editor:entityForm.options") : def.label}</legend>
        {def.flags.map((f) => (
          <label key={f.bit} className="editor-check">
            <input
              type="checkbox"
              checked={(n & f.bit) !== 0}
              onChange={(ev) => {
                const next = ev.target.checked ? n | f.bit : n & ~f.bit;
                setKey(e, def.name, next ? String(next) : "");
              }}
            />{" "}
            {f.label}
          </label>
        ))}
      </fieldset>
    );
  }
  const reset = value != null && (
    <button type="button" className="btn small icon" title={def.default ? tr("editor:entityForm.backToTheDefault", { default: def.default }) : tr("editor:entityForm.removeThisKey")} aria-label={tr("editor:entityForm.resetName", { name: def.label })} onClick={() => setKey(e, def.name, "")}>
      ×
    </button>
  );
  let control;
  // shared creatures (CP-ui): a creature type field picks from built-in, your own and installed types
  const creatureKey = (e.classname === "ls_creature" && def.name === "type") || (e.classname === "ls_wave_spawner" && def.name === "types");
  // a weapon spawner's item: a stock weapon or one of this game's custom weapons and items, or typed
  const weaponKey = e.classname === "ls_weapon_spawner" && def.name === "item";
  // Class Studio: a classes key (who may take it, or what a class changer offers) adds this game's classes
  const classesKey = def.name === "classes" && ["ls_weapon_spawner", "ls_pickup", "ls_class_changer"].includes(e.classname);
  if (classesKey) {
    control = (
      <span className="ed-weapon-key">
        <input id={id} className="search" value={text} placeholder={def.default} onChange={(ev) => setText(ev.target.value)} onBlur={() => commit(text)} />
        <ClassListAdd className="ed-weapon-pick" label={tr("toolsCommon:classPicker.add")} value={text} onChange={(nv) => commit(nv)} />
      </span>
    );
  } else if (weaponKey) {
    control = (
      <span className="ed-weapon-key">
        <input id={id} className="search" value={text} placeholder={def.default} onChange={(ev) => setText(ev.target.value)} onBlur={() => commit(text)} />
        <WeaponPicker className="ed-weapon-pick" label={tr("toolsCommon:weaponPicker.pick")} value={text} stock={[["", tr("toolsCommon:weaponPicker.pick")], ...SPAWNER_STOCK]} onChange={(nv) => nv && commit(nv)} />
      </span>
    );
  } else if (creatureKey) {
    control = <CreaturePicker id={id} value={text} list={def.name === "types"} label={def.label} placeholder={def.default} onChange={setText} onCommit={(nv) => commit(nv)} />;
  } else if (def.type === "choices" && def.choices?.length) {
    const known = def.choices.some((c) => c.value === v);
    control = (
      <select id={id} value={v} onChange={(ev) => commit(ev.target.value)}>
        <option value="">{`Default${def.default != null && def.default !== "" ? ` (${def.choices.find((c) => c.value === def.default)?.label ?? def.default})` : ""}`}</option>
        {def.choices.map((c) => (
          <option key={c.value} value={c.value}>
            {c.label}
          </option>
        ))}
        {!known && v && <option value={v}>{v}</option>}
      </select>
    );
    // (C10) a model's automatic collision box as real brushes to shape by hand (Collision: Custom)
    if (def.name === "ls_collision" && /^box/.test(v || def.default || "")) {
      control = (
        <>
          {control}
          <button type="button" className="btn small" title={tr("editor:entityForm.collisionBrushesNote")} onClick={() => void useEditor.getState().cmd({ op: "collision_brushes", entities: [e.id] })}>
            {tr("editor:entityForm.collisionBrushes")}
          </button>
        </>
      );
    }
  } else {
    const isNum = def.type === "integer" || def.type === "float";
    const isColour = def.type === "color255";
    const list = def.type === "target_destination" ? `editor-names-${e.id}` : undefined;
    const parts = text.trim().split(/\s+/);
    control = (
      <>
        {isColour && (
          <input
            type="color"
            value={rgbToHex(text || def.default || "255 255 255")}
            onChange={(ev) => {
              const base = (text || def.default || "").trim().split(/\s+/);
              const rest = base.slice(3).join(" ");
              setText(`${hexToRgb(ev.target.value)}${rest ? " " + rest : ""}`);
            }}
            onBlur={() => commit(text)}
            aria-label={`${def.label} color`}
          />
        )}
        {isColour && (def.name === "_light" || def.name === "_diffuse_light") && (
          <input
            type="number"
            className="editor-bright"
            min={0}
            max={10000}
            title={tr("editor:entityForm.brightness")}
            aria-label={tr("editor:entityForm.brightness")}
            value={parts.length >= 4 ? parts[3] : ""}
            placeholder={(def.default ?? "").split(/\s+/)[3] ?? "200"}
            onChange={(ev) => {
              const base = (text || def.default || "255 255 255").trim().split(/\s+/).slice(0, 3);
              setText(`${base.join(" ")} ${ev.target.value}`.trim());
            }}
            onBlur={() => commit(text)}
            onKeyDown={(ev) => ev.key === "Enter" && commit(text)}
          />
        )}
        {def.type === "angle" && (
          <AngleDial
            value={Number(text || def.default) || 0}
            onChange={(deg) => {
              setText(String(deg));
              commit(String(deg));
            }}
          />
        )}
        <input
          id={id}
          type={isNum ? "number" : undefined}
          step={def.type === "float" ? "any" : undefined}
          value={text}
          placeholder={def.default}
          list={list}
          spellCheck={false}
          onChange={(ev) => setText(ev.target.value)}
          onBlur={() => commit(text.trim())}
          onKeyDown={(ev) => {
            if (ev.key === "Enter") commit(text.trim());
            if (ev.key === "Escape") setText(v);
          }}
        />
        <AssetPreview value={text || def.default || ""} fgdType={def.type} />
        {keyAssetKind(def.name, text, def.type) && <AssetButtons kind={keyAssetKind(def.name, text, def.type)!} value={text} label={def.label} set={(nv) => (setText(nv), commit(nv))} />}
      </>
    );
  }
  return (
    <div className={`editor-key editor-def${drop.hot ? " p5-drop-hot" : ""}`} {...drop.props} onContextMenu={(ev) => openInspectMenu(ev, keyItems(def.name, value ?? ""))}>
      {label}
      <div className="editor-key-value">
        {control}
        {reset}
      </div>
    </div>
  );
}

const SPAWNER_STOCK: [string, string][] = ["ak47", "m4a1", "awp", "scout", "famas", "galil", "aug", "mp5", "p90", "ump45", "m3", "xm1014", "m249", "deagle", "usp", "glock18", "vesthelm", "he", "hp:50", "table:default"].map((x) => [x, x]);

export function EntityForm({ e }: { e: DocEntity }) {
  const doc = useEditor((s) => s.doc);
  const fgd = useFgd();
  const [nk, setNk] = useState("");
  const [nv, setNv] = useState("");
  const [showRaw, setShowRaw] = useState(false);
  // P5: the wave spawner's types as last set here, until the map catches up (two quick clicks
  // each read the old key and the second undid the first)
  const typesSent = useRef<{ id: number; value: string } | null>(null);
  const typesNow = typesSent.current?.id === e.id ? typesSent.current.value : keyOf(e.keys, "types") ?? "";
  useEffect(() => {
    if (typesSent.current && (typesSent.current.id !== e.id || keyOf(e.keys, "types") === typesSent.current.value)) typesSent.current = null;
  }, [e]);
  const all = useMemo(() => names(doc?.entities ?? []), [doc]);
  const s = useEditor.getState();
  // P5: an ls_marker's form comes from its mode's kit; ls_creature's Type lists every creature type
  const kits = useKits((k) => k.kits);
  const creatures = useKits((k) => k.creatures);
  useEffect(() => {
    if (e.classname === "ls_marker" && !useKits.getState().loaded) void loadKits();
    if (e.classname === "ls_creature" || e.classname === "ls_wave_spawner") void loadCreatures();
  }, [e.classname]);
  const def: FgdClass | undefined = useMemo(
    () => markerDef(e, fgd?.get(e.classname)) ?? creatureDef(fgd?.get(e.classname), creatures),
    [e, fgd, kits, creatures], // eslint-disable-line react-hooks/exhaustive-deps
  );
  const creatureModel =
    e.classname === "ls_creature"
      ? creatures.find((c) => c.name === (keyOf(e.keys, "type") ?? "zombie"))?.model
      : e.classname === "ls_barnacle"
        ? "models/barnacle.mdl"
        : // NPC-editor: an NPC without a model of its own is drawn as Barney (the FGD's default)
          e.classname === "ls_npc" && !keyOf(e.keys, "model")?.trim()
          ? "models/barney.mdl"
          : undefined;
  const name = keyOf(e.keys, "targetname");
  const firedBy = name ? (doc?.entities ?? []).filter((x) => keyOf(x.keys, "target") === name || keyOf(x.keys, "killtarget") === name) : [];
  const target = keyOf(e.keys, "target");
  const targets = target ? (doc?.entities ?? []).filter((x) => keyOf(x.keys, "targetname") === target) : [];
  const o = originOf(e.keys);
  const b = selectionBounds();
  const defined = new Set(def?.keys.map((k) => k.name) ?? []);
  const other = e.keys.filter(([k]) => k !== "classname" && k !== "origin" && !defined.has(k));
  const add = () => {
    const k = nk.trim();
    if (!k || !nv.trim()) return;
    void s.cmd({ op: "set_key", entity: e.id, key: k, value: nv.trim() }).then((r) => {
      if (!r.error) {
        setNk("");
        setNv("");
      }
    });
  };
  return (
    <section className="tools-panel">
      <h3 onContextMenu={(ev) => openInspectMenu(ev, propItems())} title={tr("editor:entityForm.rightClickCopyPasteProperties")}>
        {e.classname}
      </h3>
      <p className="small-note muted">
        {def?.description ? `${def.description} ` : ""}
        {e.brushes.length ? tr("editor:entityForm.brushesDot", { count: e.brushes.length }) : o ? tr("editor:entityForm.at", { origin: fmt(o) }) : tr("editor:entityForm.noOrigin")}
      </p>
      <TransformSection entity={e} /> {/* P5 */}
      {e.classname === "infodecal" && <DecalChoice entity={e} /> /* 2.0 (editor parity) */}
      {isPath(e.classname) && <PathButtons entity={e} />}
      {e.classname === "info_texlights" && (
        <button type="button" className="btn small" onClick={() => useParityUi.getState().open("texlights")}>
          {tr("editorParity:cmd.texlights")}
        </button>
      )}
      {e.brushes.length > 0 && <BrushFacts brushIds={e.brushes} />}
      <datalist id={`editor-names-${e.id}`}>
        {all.map((n) => (
          <option key={n} value={n} />
        ))}
      </datalist>
      {def ? (
        <div className="editor-keys">
          {def.keys.map((k) => (
            <DefField key={k.name} e={e} def={k} value={keyOf(e.keys, k.name)} all={all} />
          ))}
        </div>
      ) : (
        fgd && <p className="small-note muted">{tr("editor:entityForm.thisClassIsnt")}</p>
      )}
      {e.classname === "ls_wave_spawner" && creatures.length > 0 && (
        <div className="editor-key editor-def">
          <span className="editor-def-label" title={tr("editor:entityForm.typesTheCreatureTypes")}>{tr("editor:entityForm.creatureTypes")}</span>
          <div className="editor-key-value">
            <span className="seg p5-chips" role="group" aria-label={tr("editor:entityForm.creatureTypes")}>
              {creatures.map((c) => {
                const list = typesNow.split(/[\s,]+/).filter(Boolean);
                const on = list.includes(c.name);
                return (
                  <button
                    key={c.name}
                    type="button"
                    aria-pressed={on}
                    title={c.model}
                    onClick={() => {
                      const now = (typesSent.current?.id === e.id ? typesSent.current.value : keyOf(e.keys, "types") ?? "").split(/[\s,]+/).filter(Boolean);
                      const value = (now.includes(c.name) ? now.filter((x) => x !== c.name) : [...now, c.name]).join(" ");
                      typesSent.current = { id: e.id, value };
                      setKey(e, "types", value);
                    }}
                  >
                    {c.display}
                  </button>
                );
              })}
            </span>
          </div>
        </div>
      )}
      {creatureModel && (
        <div className="editor-key editor-def">
          <span className="editor-def-label">{tr("editor:entityForm.itsModel")}</span>
          <div className="editor-key-value">
            <span className="mono small-note">{creatureModel}</span>
            <AssetPreview value={creatureModel.trim().split(/\s+/)[0] ?? ""} fgdType="studio" />
          </div>
        </div>
      )}
      {(other.length > 0 || !def) && (
        <div className="editor-keys">
          {def && <h4>{tr("editor:entityForm.otherKeys")}</h4>}
          {(def ? other : e.keys).map(([k, v]) => (
            <KeyField key={k} e={e} k={k} v={v} all={all} />
          ))}
        </div>
      )}
      {def && (
        <button type="button" className="linklike small-note" onClick={() => setShowRaw(!showRaw)} aria-expanded={showRaw}>
          {showRaw ? tr("editor:entityForm.hideTheRawKeys") : tr("editor:entityForm.showTheRawKeys")}
        </button>
      )}
      {def && showRaw && (
        <div className="editor-keys">
          {e.keys.map(([k, v]) => (
            <KeyField key={k} e={e} k={k} v={v} all={all} />
          ))}
        </div>
      )}
      <div className="editor-key add">
        <input placeholder={tr("editor:entityForm.newKey")} value={nk} onChange={(ev) => setNk(ev.target.value)} aria-label={tr("editor:entityForm.newKey")} list="editor-common-keys" />
        <div className="editor-key-value">
          <input placeholder={tr("editor:entityForm.value")} value={nv} onChange={(ev) => setNv(ev.target.value)} onKeyDown={(ev) => ev.key === "Enter" && add()} aria-label={tr("editor:entityForm.newValue")} />
          <button type="button" className="btn small" onClick={add} disabled={!nk.trim() || !nv.trim()}>
            {tr("editor:entityForm.add")}
          </button>
        </div>
        <datalist id="editor-common-keys">
          {Object.keys(KEY_HELP).map((k) => (
            <option key={k} value={k} />
          ))}
        </datalist>
      </div>
      {(targets.length > 0 || firedBy.length > 0) && (
        <div className="editor-links">
          {targets.map((t) => (
            <button key={t.id} type="button" className="linklike" onClick={() => s.select({ brushes: [], entities: [t.id], face: null })}>
              {tr("editor:entityForm.setsOff")}{" "}{t.classname} “{target}”
            </button>
          ))}
          {firedBy.map((t) => (
            <button key={t.id} type="button" className="linklike" onClick={() => s.select({ brushes: [], entities: [t.id], face: null })}>
              {tr("editor:entityForm.setOff")}{" "}{t.classname}
            </button>
          ))}
        </div>
      )}
      <div className="editor-row wrap">
        {b && (
          <button type="button" className="btn small" data-cmd="view.frame" title={tr("editor:entityForm.bringItIntoTheMiddle")} onClick={() => useTools.getState().look(b[0].map((x, i) => (x + b[1][i]) / 2) as Vec3, Math.max(64, ...b[1].map((x, i) => x - b[0][i])))}>
            {tr("editor:entityForm.frame")}
          </button>
        )}
        {e.brushes.length > 0 && (
          <button type="button" className="btn small" title={tr("editor:entityForm.makeItsBrushesPlainWorld")} onClick={() => void s.cmd({ op: "to_world", entity: e.id }).then((r) => !r.error && s.select({ brushes: e.brushes, entities: [], face: null }))}>
            {tr("editor:entityForm.moveToWorld")}
          </button>
        )}
        <button type="button" className="btn small" onClick={() => void duplicate()}>
          {tr("editor:entityForm.duplicate")}
        </button>
        <button type="button" className="btn small danger" onClick={() => deleteSelection()}>
          {tr("editor:entityForm.delete")}
        </button>
      </div>
    </section>
  );
}
