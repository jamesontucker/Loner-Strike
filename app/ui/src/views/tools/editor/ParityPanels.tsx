// 2.0 (editor parity with Hammer 3.5 and J.A.C.K.): the editor's controls for decals (the Decal
// tool, a browser of the game's decals.wad), the sky box picker, per-map texture lights, and
// path_corner / path_track chains (add next, insert, reverse), with their menu commands.
// Mounted once by the editor (<ParityDialogs />); the 3D side is ParityScene.tsx.

import { useEffect, useMemo, useState } from "react";
import { create } from "zustand";
import { BusyButton } from "../../../ui";
import { DialogSection, EditorDialog } from "./EditorDialog";
import type { DocEntity } from "./editorApi";
import { texUrl } from "./editorApi";
import { decalUrl, getDecals, getSkies, getTexLights, pathEdit, setTexLights, SKY_SIDES, skyUrl, useDecal, useSkyView, type Decal, type Sky, type TexLight } from "./parityApi";
import { selectionIds } from "./EditorScene";
import { keyOf, useEditor } from "./store";
import type { Command } from "./commands";
import "./parity.css";
import { serverText, tr, type Vars } from "../../../i18n";

const T = (k: string, v?: Vars) => tr(`editorParity:${k}`, v);

type Dialog = "decals" | "sky" | "texlights" | null;
/** Which parity dialog is open (and what a pick does: the decal browser can set a picked
 *  infodecal's decal; the sky picker can fill a field, Map properties', instead of saving). */
export const useParityUi = create<{ dialog: Dialog; decalFor: number | null; skyInto: ((name: string) => void) | null; open: (d: Dialog, decalFor?: number | null, skyInto?: ((name: string) => void) | null) => void }>((set) => ({
  dialog: null,
  decalFor: null,
  skyInto: null,
  open: (dialog, decalFor = null, skyInto = null) => set({ dialog, decalFor, skyInto }),
}));

export function ParityDialogs() {
  const d = useParityUi((s) => s.dialog);
  const close = () => useParityUi.getState().open(null);
  if (d === "decals") return <DecalBrowser onClose={close} />;
  if (d === "sky") return <SkyPicker onClose={close} />;
  if (d === "texlights") return <TexLightsDialog onClose={close} />;
  return null;
}

// ---- decals ---------------------------------------------------------------------------------

/** The game's decals as pictures: pick one for the Decal tool (or for the picked infodecal). */
export function DecalBrowser({ onClose }: { onClose: () => void }) {
  const [list, setList] = useState<Decal[] | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const forEntity = useParityUi((s) => s.decalFor);
  const cur = useDecal((s) => s.decal);
  const ent = useEditor((s) => (forEntity != null ? s.doc?.entities.find((e) => e.id === forEntity) : undefined));
  const [pick, setPick] = useState(() => (ent ? keyOf(ent.keys, "texture") ?? cur : cur).toLowerCase());
  useEffect(() => {
    void getDecals().then((r) => {
      if (r.error) setErr(serverText(r));
      else if (r.noGame) setErr(T("decals.setUpTheGame"));
      else setList(r.decals);
    });
  }, []);
  const shown = useMemo(() => (list ?? []).filter((d) => d.name.includes(q.trim().toLowerCase())), [list, q]);
  const use = (name: string) => {
    if (forEntity != null) void useEditor.getState().cmd({ op: "set_key", entity: forEntity, key: "texture", value: name });
    else {
      useDecal.getState().set(name);
      useEditor.getState().set({ tool: "decal" });
    }
    onClose();
  };
  return (
    <EditorDialog
      title={T("decals.title")}
      subtitle={forEntity != null ? T("decals.forEntity") : T("decals.subtitle")}
      size="lg"
      onClose={onClose}
      primary={{ label: forEntity != null ? T("decals.useIt") : T("decals.pickIt"), onClick: () => use(pick), disabled: !pick || !list?.some((d) => d.name === pick) }}
      footerNote={T("decals.footer")}
    >
      <div className="editor-row">
        <input type="search" placeholder={T("decals.find")} aria-label={T("decals.find")} value={q} onChange={(e) => setQ(e.target.value)} autoFocus />
        <span className="small-note muted">{T("decals.count", { count: shown.length })}</span>
      </div>
      {err && <p className="small-note">{err}</p>}
      {!list && !err && (
        <p className="small-note muted">
          <span className="spinner" aria-hidden="true" />
          {T("decals.reading")}
        </p>
      )}
      <div className="editor-tex-grid parity-decal-grid">
        {shown.slice(0, 400).map((d) => (
          <button key={d.name} type="button" className="editor-tex parity-decal" aria-pressed={d.name === pick} title={`${d.name} (${d.width}×${d.height})`} onClick={() => setPick(d.name)} onDoubleClick={() => use(d.name)}>
            <img src={decalUrl(d.name)} alt="" loading="lazy" />
            <span>{d.name}</span>
          </button>
        ))}
      </div>
    </EditorDialog>
  );
}

/** The Decal tool's options: the decal it places, and the browser. */
export function DecalToolOptions() {
  const decal = useDecal((s) => s.decal);
  return (
    <>
      <span className="editor-current-tex parity-current-decal" title={T("decals.toolHint")}>
        <img src={decalUrl(decal)} alt="" onError={(e) => (e.currentTarget.style.visibility = "hidden")} onLoad={(e) => (e.currentTarget.style.visibility = "visible")} />
        {decal}
      </span>
      <button type="button" className="btn small" onClick={() => useParityUi.getState().open("decals")}>
        {T("decals.choose")}
      </button>
      <span className="muted editor-option-note">{T("decals.toolHint")}</span>
    </>
  );
}

/** Inspect, an infodecal: its picture, and Choose… */
export function DecalChoice({ entity }: { entity: DocEntity }) {
  const name = keyOf(entity.keys, "texture") ?? "";
  return (
    <div className="editor-row parity-decal-choice">
      {name && <img className="parity-decal-thumb" src={decalUrl(name)} alt="" onError={(e) => (e.currentTarget.style.visibility = "hidden")} />}
      <span className="mono">{name || T("decals.none")}</span>
      <button type="button" className="btn small" onClick={() => useParityUi.getState().open("decals", entity.id)}>
        {T("decals.choose")}
      </button>
    </div>
  );
}

// ---- path chains ------------------------------------------------------------------------------

export const isPath = (c: string) => c === "path_corner" || c === "path_track";

/** Inspect, a path_corner or path_track: Add next, Insert after, Reverse the chain. */
export function PathButtons({ entity }: { entity: DocEntity }) {
  const [busy, setBusy] = useState<string | null>(null);
  const run = async (action: "add_next" | "insert" | "reverse") => {
    setBusy(action);
    const r = await pathEdit(action, entity.id);
    setBusy(null);
    if (r.created?.entities.length) useEditor.getState().select({ brushes: [], entities: r.created.entities, face: null });
    if (r.reversed) useEditor.getState().notify(T("paths.reversed", { count: r.reversed }));
  };
  const hasNext = !!keyOf(entity.keys, "target");
  return (
    <div className="editor-row wrap parity-path-buttons" role="group" aria-label={T("paths.group")}>
      <BusyButton className="btn small" busy={busy === "add_next"} label={T("paths.addNext")} busyLabel={T("paths.adding")} title={T("paths.addNextHint")} onClick={() => void run("add_next")} />
      <BusyButton className="btn small" busy={busy === "insert"} label={T("paths.insert")} busyLabel={T("paths.adding")} title={hasNext ? T("paths.insertHint") : T("paths.insertNeedsNext")} disabled={!hasNext} onClick={() => void run("insert")} />
      <BusyButton className="btn small" busy={busy === "reverse"} label={T("paths.reverse")} busyLabel={T("paths.reversing")} title={T("paths.reverseHint")} onClick={() => void run("reverse")} />
    </div>
  );
}

// ---- the sky box ------------------------------------------------------------------------------

/** Every sky box the map can use, as pictures; picking one sets the map's sky (one undo step). */
export function SkyPicker({ onClose }: { onClose: () => void }) {
  const [list, setList] = useState<Sky[] | null>(null);
  const [cur, setCur] = useState("");
  const [err, setErr] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    void getSkies().then((r) => {
      if (r.error) return setErr(serverText(r));
      if (r.noGame && !r.skies.length) setErr(T("sky.setUpTheGame"));
      setList(r.skies);
      setCur(r.current);
    });
  }, []);
  const shown = (list ?? []).filter((s) => s.name.includes(q.trim().toLowerCase()));
  const pickedSky = list?.find((s) => s.name === cur);
  const into = useParityUi((s) => s.skyInto);
  const save = async () => {
    if (into) {
      into(cur);
      return onClose();
    }
    const doc = useEditor.getState().doc;
    if (!doc) return;
    setBusy(true);
    const keys = doc.world.keys.filter(([k]) => k !== "skyname");
    keys.push(["skyname", cur]);
    const r = await useEditor.getState().cmd({ op: "set_world", keys });
    setBusy(false);
    if (!r.error) onClose();
  };
  return (
    <EditorDialog
      title={T("sky.title")}
      subtitle={T("sky.subtitle")}
      size="lg"
      onClose={onClose}
      primary={{ label: T("sky.useIt"), onClick: () => void save(), busy, busyLabel: T("sky.saving"), disabled: !cur }}
      footerNote={pickedSky && !pickedSky.complete ? T("sky.missingSides", { sides: SKY_SIDES.filter((x) => !pickedSky.sides.includes(x)).join(", ") }) : T("sky.footer")}
    >
      <div className="editor-row">
        <input type="search" placeholder={T("sky.find")} aria-label={T("sky.find")} value={q} onChange={(e) => setQ(e.target.value)} autoFocus />
        <label className="editor-check" title={T("sky.showInViewHint")}>
          <input type="checkbox" checked={useSkyView((s) => s.on)} onChange={() => useSkyView.getState().toggle()} /> {T("sky.showInView")}
        </label>
      </div>
      {err && <p className="small-note">{err}</p>}
      {!list && !err && (
        <p className="small-note muted">
          <span className="spinner" aria-hidden="true" />
          {T("sky.reading")}
        </p>
      )}
      {pickedSky && (
        <DialogSection title={T("sky.preview", { name: pickedSky.name })}>
          <div className="parity-sky-strip" aria-label={T("sky.sides")}>
            {SKY_SIDES.map((side) => (
              <figure key={side}>
                {pickedSky.sides.includes(side) ? <img src={skyUrl(pickedSky.name, side)} alt="" /> : <div className="parity-sky-missing">{T("sky.missing")}</div>}
                <figcaption>{T(`sky.side.${side}`)}</figcaption>
              </figure>
            ))}
          </div>
        </DialogSection>
      )}
      <div className="editor-tex-grid parity-sky-grid">
        {shown.map((s) => (
          <button key={s.name} type="button" className="editor-tex parity-sky" aria-pressed={s.name === cur} title={`${s.name}${s.from === "map" ? ` (${T("sky.fromMap")})` : ""}${s.complete ? "" : ` · ${T("sky.incomplete")}`}`} onClick={() => setCur(s.name)} onDoubleClick={() => setCur(s.name)}>
            {s.sides.includes("ft") ? <img src={skyUrl(s.name, "ft")} alt="" loading="lazy" /> : <div className="parity-sky-missing" />}
            <span>
              {s.name}
              {s.from === "map" ? " ★" : ""}
              {s.complete ? "" : " !"}
            </span>
          </button>
        ))}
      </div>
    </EditorDialog>
  );
}

/** A Choose… button beside a sky field. */
export function SkyChooseButton({ into }: { into?: (name: string) => void }) {
  return (
    <button type="button" className="btn small" onClick={() => useParityUi.getState().open("sky", null, into ?? null)} title={T("sky.chooseHint")}>
      {T("sky.choose")}
    </button>
  );
}

// ---- texture lights ---------------------------------------------------------------------------

type Row = { texture: string; color: string; brightness: string };
const rowOf = (l: TexLight): Row => {
  const n = l.value.trim().split(/\s+/);
  return n.length >= 4 ? { texture: l.texture, color: `#${n.slice(0, 3).map((x) => Math.max(0, Math.min(255, Math.round(Number(x) || 0))).toString(16).padStart(2, "0")).join("")}`, brightness: n[3] } : { texture: l.texture, color: "", brightness: n[0] ?? "" };
};
const valueOf = (r: Row) => {
  const b = r.brightness.trim();
  if (!r.color) return b;
  const hex = r.color.replace("#", "");
  return `${parseInt(hex.slice(0, 2), 16)} ${parseInt(hex.slice(2, 4), 16)} ${parseInt(hex.slice(4, 6), 16)} ${b}`;
};
const okBrightness = (b: string) => /^\d+(\.\d+)?$/.test(b.trim()) && Number(b) <= 1_000_000;

/** This map's texture lights: faces with these textures give off light when the map compiles. */
export function TexLightsDialog({ onClose }: { onClose: () => void }) {
  const [rows, setRows] = useState<Row[] | null>(null);
  const [suggest, setSuggest] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const current = useEditor((s) => s.texture);
  useEffect(() => {
    void getTexLights().then((r) => {
      if (r.error) return setError(serverText(r));
      setRows(r.lights.map(rowOf));
      setSuggest(r.suggest);
    });
  }, []);
  const set = (i: number, r: Partial<Row>) => setRows((x) => (x ?? []).map((y, j) => (j === i ? { ...y, ...r } : y)));
  const add = (texture: string) => setRows((x) => [...(x ?? []), { texture, color: "", brightness: "1000" }]);
  const bad = (rows ?? []).some((r) => !r.texture.trim() || !okBrightness(r.brightness));
  // (the map's light-looking textures that have no light yet)
  const more = suggest.filter((s) => !(rows ?? []).some((r) => r.texture.toLowerCase() === s.toLowerCase()));
  const save = async () => {
    setBusy(true);
    const r = await setTexLights((rows ?? []).map((x) => [x.texture.trim(), valueOf(x)]));
    setBusy(false);
    if (r.error) return setError(serverText(r));
    onClose();
  };
  return (
    <EditorDialog
      title={T("texlights.title")}
      subtitle={T("texlights.subtitle")}
      size="lg"
      onClose={onClose}
      error={error}
      primary={{ label: T("texlights.save"), onClick: () => void save(), busy, busyLabel: T("texlights.saving"), disabled: !rows || bad }}
      secondary={
        <button type="button" className="btn small" onClick={() => add(current)} title={T("texlights.addCurrentHint")}>
          {T("texlights.addCurrent", { name: current })}
        </button>
      }
      footerNote={bad ? T("texlights.fixRed") : T("texlights.footer")}
    >
      {!rows && !error && (
        <p className="small-note muted">
          <span className="spinner" aria-hidden="true" />
          {T("texlights.reading")}
        </p>
      )}
      {rows && rows.length === 0 && <p className="small-note muted">{T("texlights.none")}</p>}
      {rows && rows.length > 0 && (
        <table className="parity-texlights">
          <thead>
            <tr>
              <th>{T("texlights.texture")}</th>
              <th>{T("texlights.color")}</th>
              <th>{T("texlights.brightness")}</th>
              <th />
            </tr>
          </thead>
          <tbody>
            {rows.map((r, i) => (
              <tr key={i}>
                <td>
                  <span className="parity-texlight-name">
                    <img src={texUrl(r.texture)} alt="" onError={(e) => (e.currentTarget.style.visibility = "hidden")} onLoad={(e) => (e.currentTarget.style.visibility = "visible")} />
                    <input className="mono" value={r.texture} maxLength={15} spellCheck={false} aria-label={T("texlights.texture")} aria-invalid={!r.texture.trim()} onChange={(e) => set(i, { texture: e.target.value })} />
                  </span>
                </td>
                <td>
                  <label className="editor-check" title={T("texlights.ownColorHint")}>
                    <input type="checkbox" checked={!r.color} onChange={(e) => set(i, { color: e.target.checked ? "" : "#ffffff" })} /> {T("texlights.ownColor")}
                  </label>
                  {r.color && <input type="color" value={r.color} aria-label={T("texlights.color")} onChange={(e) => set(i, { color: e.target.value })} />}
                </td>
                <td>
                  <input className={`mono${okBrightness(r.brightness) ? "" : " parity-bad"}`} value={r.brightness} inputMode="numeric" aria-label={T("texlights.brightness")} aria-invalid={!okBrightness(r.brightness)} onChange={(e) => set(i, { brightness: e.target.value })} />
                </td>
                <td>
                  <button type="button" className="btn small icon" aria-label={T("texlights.remove", { name: r.texture })} title={T("texlights.remove", { name: r.texture })} onClick={() => setRows((x) => (x ?? []).filter((_, j) => j !== i))}>
                    ×
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {more.length > 0 && (
        <DialogSection title={T("texlights.suggest")}>
          <div className="editor-row wrap">
            {more.map((s) => (
              <button key={s} type="button" className="btn small mono" onClick={() => add(s)}>
                + {s}
              </button>
            ))}
          </div>
        </DialogSection>
      )}
      <DialogSection title={T("texlights.howBright")}>
        <p className="small-note muted">{T("texlights.guideText")}</p>
      </DialogSection>
    </EditorDialog>
  );
}

// ---- commands -----------------------------------------------------------------------------------

const S = () => useEditor.getState();
const pickedPath = () => {
  const s = S();
  const id = s.sel.entities.length === 1 ? s.sel.entities[0] : null;
  const e = id != null ? s.doc?.entities.find((x) => x.id === id) : undefined;
  return e && isPath(e.classname) ? e : null;
};
async function pathCmd(action: "add_next" | "insert" | "reverse") {
  const e = pickedPath();
  if (!e) return;
  const r = await pathEdit(action, e.id);
  if (r.created?.entities.length) S().select({ brushes: [], entities: r.created.entities, face: null });
  if (r.reversed) S().notify(T("paths.reversed", { count: r.reversed }));
}

/** The editor's commands for these (menus, the palette, keys). */
export function parityCommands(): Command[] {
  const brushSel = () => selectionIds().brushes.length > 0;
  return [
    { id: "edit.tieDetail", get label() { return T("cmd.tieDetail"); }, menu: "Brush", get hint() { return T("cmd.tieDetailHint"); }, when: brushSel, get needs() { return T("cmd.pickBrushes"); }, run: async () => {
      const r = await S().cmd({ op: "tie", brushes: selectionIds().brushes, classname: "func_detail" });
      if (r.created?.entities.length) S().select({ brushes: [], entities: r.created.entities, face: null });
    } },
    { id: "path.addNext", get label() { return T("paths.addNext"); }, menu: "Edit", sep: true, get hint() { return T("paths.addNextHint"); }, when: () => !!pickedPath(), get needs() { return T("paths.pickOne"); }, run: () => void pathCmd("add_next") },
    { id: "path.insert", get label() { return T("paths.insert"); }, menu: "Edit", get hint() { return T("paths.insertHint"); }, when: () => !!pickedPath() && !!keyOf(pickedPath()!.keys, "target"), get needs() { return T("paths.pickLinked"); }, run: () => void pathCmd("insert") },
    { id: "path.reverse", get label() { return T("paths.reverse"); }, menu: "Edit", get hint() { return T("paths.reverseHint"); }, when: () => !!pickedPath(), get needs() { return T("paths.pickOne"); }, run: () => void pathCmd("reverse") },
    { id: "view.skyBox", get label() { return T("cmd.skyView"); }, menu: "View", get hint() { return T("cmd.skyViewHint"); }, run: () => useSkyView.getState().toggle(), fly: true },
    { id: "map.sky", get label() { return T("cmd.sky"); }, menu: "Map", sep: true, get hint() { return T("cmd.skyHint"); }, run: () => useParityUi.getState().open("sky") },
    { id: "map.texlights", get label() { return T("cmd.texlights"); }, menu: "Map", get hint() { return T("cmd.texlightsHint"); }, run: () => useParityUi.getState().open("texlights") },
    { id: "map.decals", get label() { return T("cmd.decals"); }, menu: "Map", get hint() { return T("cmd.decalsHint"); }, run: () => useParityUi.getState().open("decals") },
  ];
}
