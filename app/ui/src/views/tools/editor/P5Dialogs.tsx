// P5: find and replace (textures, classnames, keys, values), transform by exact numbers (move,
// turn, stretch, line up and spread out), go to a brush or entity by number (compiler
// messages), grid and snapping settings, and replace with an entity or a prefab.

import { useEffect, useState } from "react";
import { BusyButton, Sheet } from "../../../ui";
import { useTools } from "../../../stores/tools";
import type { Vec3 } from "../viewer/coords";
import { selectionIds } from "./EditorScene";
import { frame, selectIds } from "./commands";
import { useFgd } from "./fgd";
import { cmd2, useP5, type FindSpec, type Found } from "./p5store";
import { originOf, selectionBounds, useEditor } from "./store";
import { AXES } from "./AxisTriad";
import { TerrainHelp } from "./TerrainTool"; // Help > Terrain
import { serverText, tr, Trans } from "../../../i18n";
import { NumInput } from "../../../numInput";

export function P5Dialogs() {
  const dialog = useP5((s) => s.dialog);
  const close = () => useP5.getState().set({ dialog: null });
  if (dialog === "find") return <FindReplace onClose={close} />;
  if (dialog === "transform") return <Transform onClose={close} />;
  if (dialog === "goto") return <GoTo onClose={close} />;
  if (dialog === "grid") return <GridSettings onClose={close} />;
  if (dialog === "replaceWith") return <ReplaceWith onClose={close} />;
  if (dialog === "info") return <MapInfo onClose={close} />;
  if (dialog === "coords") return <Coordinates onClose={close} />;
  if (dialog === "terrain") return <TerrainHelp onClose={close} />;
  return null;
}

const FIELDS: { id: FindSpec["field"]; label: string; find: string; replace: string }[] = [
  { id: "texture", get label() { return tr("editor:p5Dialogs.textures"); }, find: "e.g. CRATE01", replace: "e.g. CRATE02" },
  { id: "classname", get label() { return tr("editor:p5Dialogs.entityTypes"); }, find: "e.g. func_wall", replace: "e.g. func_illusionary" },
  { id: "value", get label() { return tr("editor:p5Dialogs.values"); }, find: "e.g. door1", replace: "e.g. gate1" },
  { id: "key", get label() { return tr("editor:p5Dialogs.keyNames"); }, find: "e.g. target", replace: "e.g. killtarget" },
];

function FindReplace({ onClose }: { onClose: () => void }) {
  const texture = useEditor((s) => s.texture);
  const [field, setField] = useState<FindSpec["field"]>("texture");
  const [find, setFind] = useState("");
  const [rep, setRep] = useState("");
  const [key, setKey] = useState("");
  const [whole, setWhole] = useState(true);
  const [mcase, setCase] = useState(false);
  const [inSel, setInSel] = useState(false);
  // 2.0 (J.A.C.K.'s rescale): a texture of another size keeps the old one's size on the face
  const [rescale, setRescale] = useState(() => {
    try {
      return localStorage.getItem("ls.editor.replaceRescale") === "1";
    } catch {
      return false;
    }
  });
  const keepRescale = (on: boolean) => {
    setRescale(on);
    try {
      localStorage.setItem("ls.editor.replaceRescale", on ? "1" : "0");
    } catch {
      /* not kept */
    }
  };
  const [found, setFound] = useState<Found | null>(null);
  const [busy, setBusy] = useState<"find" | "replace" | null>(null);
  const hasSel = useEditor((s) => s.sel.brushes.length + s.sel.entities.length > 0);
  const f = FIELDS.find((x) => x.id === field)!;
  // a picked face or brush: start from its texture
  useEffect(() => {
    const s = useEditor.getState();
    const face = s.sel.face;
    const t = face ? s.brushes.get(face.brush)?.faces.find((x) => x.face === face.face)?.texture : s.sel.brushes[0] != null ? s.brushes.get(s.sel.brushes[0])?.faces[0]?.texture : null;
    if (t) setFind(t);
  }, []);
  useEffect(() => setFound(null), [field, find, key, whole, mcase, inSel]);
  const spec = (): FindSpec => {
    const ids = selectionIds();
    return { field, find: find.trim(), replace: rep.trim(), key: field === "value" && key.trim() ? key.trim() : null, whole, case: mcase, brushes: inSel ? ids.brushes : null, entities: inSel ? ids.entities : null, rescale: field === "texture" && rescale };
  };
  const doFind = async () => {
    setBusy("find");
    try {
      const r = await cmd2({ op: "find", spec: spec() });
      if (r.found) setFound(r.found);
    } finally {
      setBusy(null);
    }
  };
  const doReplace = async () => {
    setBusy("replace");
    try {
      const r = await cmd2({ op: "replace", spec: spec() });
      if (!r.error) {
        useEditor.getState().notify(r.note ? serverText(r, "note") : tr("editor:p5Dialogs.replaced"));
        setFound(null);
      }
    } finally {
      setBusy(null);
    }
  };
  return (
    <Sheet label={tr("editor:p5Dialogs.findAndReplace")} onClose={onClose} className="sheet ed-dialog">
      <h2>{tr("editor:p5Dialogs.findAndReplace")}</h2>
      <div className="seg" role="group" aria-label={tr("editor:p5Dialogs.whatToLook")}>
        {FIELDS.map((x) => (
          <button key={x.id} type="button" aria-pressed={field === x.id} onClick={() => setField(x.id)}>
            {x.label}
          </button>
        ))}
      </div>
      <div className="ed-form">
        {field === "value" && (
          <label>
            {tr("editor:p5Dialogs.onlyTheKey")}
            <input value={key} onChange={(e) => setKey(e.target.value)} placeholder={tr("editor:p5Dialogs.anyKeyOrEG")} spellCheck={false} />
          </label>
        )}
        <label>
          {tr("editor:p5Dialogs.find")}
          <input autoFocus value={find} onChange={(e) => setFind(e.target.value)} placeholder={f.find} spellCheck={false} onKeyDown={(e) => e.key === "Enter" && void doFind()} />
        </label>
        <label>
          {tr("editor:p5Dialogs.replace2")}
          <span className="row">
            <input value={rep} onChange={(e) => setRep(e.target.value)} placeholder={f.replace} spellCheck={false} />
            {field === "texture" && (
              <button type="button" className="btn small" title={tr("editor:p5Dialogs.theTexturePickedInTextures")} onClick={() => setRep(texture)}>
                {tr("editor:p5Dialogs.currentTexture")}
              </button>
            )}
          </span>
        </label>
        <div className="row wrap">
          <label className="editor-check">
            <input type="checkbox" checked={whole} onChange={(e) => setWhole(e.target.checked)} /> {field === "value" ? tr("editor:p5Dialogs.wholeValueOnly") : tr("editor:p5Dialogs.wholeNameOnly")}
          </label>
          <label className="editor-check">
            <input type="checkbox" checked={mcase} onChange={(e) => setCase(e.target.checked)} /> {tr("editor:p5Dialogs.matchUpperLowerCase")}
          </label>
          <label className="editor-check" title={hasSel ? "" : tr("editor:p5Dialogs.pickSomethingFirst2")}>
            <input type="checkbox" checked={inSel && hasSel} disabled={!hasSel} onChange={(e) => setInSel(e.target.checked)} /> {tr("editor:p5Dialogs.onlyInWhatsPicked")}
          </label>
          {field === "texture" && (
            <label className="editor-check" title={tr("editor:p5Dialogs.rescaleTip")}>
              <input type="checkbox" data-testid="replace-rescale" checked={rescale} onChange={(e) => keepRescale(e.target.checked)} /> {tr("editor:p5Dialogs.rescale")}
            </label>
          )}
        </div>
      </div>
      {found && (
        <p className="small-note">
          {found.count ? tr("editor:p5Dialogs.foundInPlaces", { count: found.count, what: [found.brushes.length ? tr("editor:count.brushes", { count: found.brushes.length }) : "", found.entities.length ? tr("editor:count.entities", { count: found.entities.length }) : ""].filter(Boolean).join(", ") }) : tr("editor:p5Dialogs.nothingMatches")}{" "}
          {found.count > 0 && (
            <button
              type="button"
              className="linklike"
              onClick={() => {
                selectIds(found);
                frame(false);
              }}
            >
              {tr("editor:p5Dialogs.pick")}
            </button>
          )}
        </p>
      )}
      <div className="row">
        <span className="push" />
        <button type="button" className="btn small" onClick={onClose}>
          {tr("editor:p5Dialogs.close")}
        </button>
        <BusyButton busy={busy === "find"} className="btn small" label={tr("editor:p5Dialogs.find")} busyLabel={tr("editor:p5Dialogs.looking")} disabled={!find.trim() || !!busy} onClick={() => void doFind()} />
        <BusyButton
          busy={busy === "replace"}
          className="btn small primary"
          label={found?.count ? tr("editor:p5Dialogs.replaceN", { n: found.count }) : tr("editor:p5Dialogs.replaceAll")}
          busyLabel={tr("editor:p5Dialogs.replacing")}
          disabled={!find.trim() || !!busy || (field !== "value" && !rep.trim())}
          onClick={() => void doReplace()}
        />
      </div>
      <p className="small-note muted">{tr("editor:p5Dialogs.replacingIsOneStepUndo")}</p>
    </Sheet>
  );
}

type TTab = "move" | "turn" | "stretch" | "arrange";

function Vec({ value, onChange, step }: { value: Vec3; onChange: (v: Vec3) => void; step: number }) {
  return (
    <span className="ed-vec3">
      {(["X", "Y", "Z"] as const).map((a, i) => (
        <label key={a}>
          <span>{a}</span>
          <NumInput
            step={step}
            value={value[i]}
            onChange={(n) => {
              const v: Vec3 = [...value];
              v[i] = n;
              onChange(v);
            }}
          />
        </label>
      ))}
    </span>
  );
}

function Transform({ onClose }: { onClose: () => void }) {
  const grid = useEditor((s) => s.grid);
  const lock = useEditor((s) => s.textureLock);
  const sel = useEditor((s) => s.sel);
  const many = sel.brushes.length + sel.entities.length > 1;
  const [tab, setTab] = useState<TTab>(many && useP5.getState().dialog === "transform" ? "move" : "move");
  const [move, setMove] = useState<Vec3>([0, 0, 0]);
  const [axis, setAxis] = useState(2);
  const [deg, setDeg] = useState(90);
  const [scale, setScale] = useState<Vec3>([100, 100, 100]);
  const [busy, setBusy] = useState(false);
  const b = selectionBounds();
  const size = b ? (b[1].map((x, i) => Math.round((x - b[0][i]) * 100) / 100) as Vec3) : null;
  const centre = b ? (b[0].map((x, i) => (x + b[1][i]) / 2) as Vec3) : null;
  const run = async (body: Record<string, unknown>) => {
    setBusy(true);
    try {
      await useEditor.getState().cmd({ op: "transform", ...selectionIds(), pivot: centre, lock, ...body });
    } finally {
      setBusy(false);
    }
  };
  const apply = () => {
    if (tab === "move") return run({ translate: move });
    if (tab === "turn") return run({ rotate: { axis: [0, 1, 2].map((i) => (i === axis ? 1 : 0)), degrees: deg } });
    return run({ scale: scale.map((x) => x / 100) });
  };
  const arrange = async (body: Record<string, unknown>) => {
    setBusy(true);
    try {
      await cmd2({ ...selectionIds(), lock, ...body });
    } finally {
      setBusy(false);
    }
  };
  return (
    <Sheet label={tr("editor:p5Dialogs.transform")} onClose={onClose} className="sheet ed-dialog">
      <h2>{tr("editor:p5Dialogs.transform")}</h2>
      {size && centre ? (
        <p className="small-note muted mono">
          {tr("editor:p5Dialogs.sizeMiddle", { size: size.join(" × "), middle: centre.map((x) => Math.round(x)).join(" ") })}
        </p>
      ) : (
        <p className="small-note">{tr("editor:p5Dialogs.pickSomethingFirst")}</p>
      )}
      <div className="seg" role="group" aria-label={tr("editor:p5Dialogs.kind")}>
        {(
          [
            ["move", tr("editor:p5Dialogs.tab.move")],
            ["turn", tr("editor:p5Dialogs.tab.turn")],
            ["stretch", tr("editor:p5Dialogs.tab.stretch")],
            ["arrange", tr("editor:p5Dialogs.lineUp")],
          ] as [TTab, string][]
        ).map(([id, l]) => (
          <button key={id} type="button" aria-pressed={tab === id} onClick={() => setTab(id)}>
            {l}
          </button>
        ))}
      </div>
      <div className="ed-form">
        {tab === "move" && (
          <label>
            {tr("editor:p5Dialogs.moveByUnits")}
            <Vec value={move} onChange={setMove} step={grid} />
          </label>
        )}
        {tab === "turn" && (
          <>
            <div className="row">
              <span className="muted">{tr("editor:p5Dialogs.round")}</span>
              <div className="seg" role="group" aria-label={tr("editor:p5Dialogs.axis")}>
                {["X", "Y", "Z"].map((a, i) => (
                  <button key={a} type="button" aria-pressed={axis === i} onClick={() => setAxis(i)}>
                    {a}
                  </button>
                ))}
              </div>
            </div>
            <label>
              {tr("editor:p5Dialogs.degreesAnticlockwiseSeen")}
              <NumInput step={15} value={deg} onChange={setDeg} />
            </label>
          </>
        )}
        {tab === "stretch" && (
          <label>
            {tr("editor:p5Dialogs.stretchToOfNowRound")}
            <Vec value={scale} onChange={setScale} step={25} />
          </label>
        )}
        {tab === "arrange" && (
          <>
            {!many && <p className="small-note">{tr("editor:p5Dialogs.pickTwoOrMoreThings")}</p>}
            {["X", "Y", "Z"].map((a, i) => (
              <div key={a} className="row wrap">
                <span className="ed-arr-axis">{a}</span>
                {(["min", "centre", "max"] as const).map((edge) => (
                  <button key={edge} type="button" className="btn small" disabled={!many || busy} onClick={() => void arrange({ op: "align", axis: i, edge })}>
                    {edge === "min" ? (i === 2 ? tr("editor:p5Dialogs.bottoms") : tr("editor:p5Dialogs.lowSides")) : edge === "max" ? (i === 2 ? tr("editor:p5Dialogs.tops") : tr("editor:p5Dialogs.highSides")) : tr("editor:p5Dialogs.middles")}
                  </button>
                ))}
                <button type="button" className="btn small" disabled={sel.brushes.length + sel.entities.length < 3 || busy} title={tr("editor:p5Dialogs.equalGapsBetweenThemFirst")} onClick={() => void arrange({ op: "distribute", axis: i })}>
                  {tr("editor:p5Dialogs.spreadOut")}
                </button>
              </div>
            ))}
          </>
        )}
      </div>
      <div className="row">
        <span className="muted small-note">{lock ? tr("editor:p5Dialogs.textureLock2") : tr("editor:p5Dialogs.textureLockOff")}</span>
        <span className="push" />
        <button type="button" className="btn small" onClick={onClose}>
          {tr("editor:p5Dialogs.close")}
        </button>
        {tab !== "arrange" && <BusyButton busy={busy} className="btn small primary" label={tr("editor:p5Dialogs.apply")} busyLabel={tr("editor:p5Dialogs.working")} disabled={!size} onClick={() => void apply()} />}
      </div>
    </Sheet>
  );
}

/** Compiler numbers: entity 0 is the world (its brushes in id order), then entities in id order. */
export function byMapNumber(entity: number, brush: number | null): { brushes: number[]; entities: number[] } | string {
  const doc = useEditor.getState().doc;
  if (!doc) return tr("editor:p5Dialogs.noMapIsOpen");
  const ents = [...doc.entities].sort((a, b) => a.id - b.id);
  const brushesOf = (eid: number | null) => doc.brushes.filter((b) => b.entity === eid).sort((a, b) => a.id - b.id);
  if (entity === 0) {
    const list = brushesOf(null);
    if (brush == null) return tr("editor:p5Dialogs.entity0IsTheWorld");
    const b = list[brush];
    return b ? { brushes: [b.id], entities: [] } : tr("editor:p5Dialogs.theWorldHasBrushes", { count: list.length, last: list.length - 1 });
  }
  const e = ents[entity - 1];
  if (!e) return tr("editor:p5Dialogs.thereAreEntitiesBesides", { count: ents.length });
  if (brush == null) return { brushes: [], entities: [e.id] };
  const b = brushesOf(e.id)[brush];
  return b ? { brushes: [b.id], entities: [] } : tr("editor:p5Dialogs.entityHasBrushes", { classname: e.classname, count: brushesOf(e.id).length });
}

function GoTo({ onClose }: { onClose: () => void }) {
  const [mode, setMode] = useState<"map" | "id">("map");
  const [text, setText] = useState("");
  const [err, setErr] = useState<string | null>(null);
  const go = () => {
    const nums = (text.match(/\d+/g) ?? []).map(Number);
    if (!nums.length) return setErr(tr("editor:p5Dialogs.typeANumber"));
    const s = useEditor.getState();
    let r: ReturnType<typeof byMapNumber>;
    if (mode === "map") r = byMapNumber(nums[0], nums.length > 1 ? nums[1] : null);
    else {
      const isEnt = /ent/i.test(text);
      const id = nums[0];
      if (isEnt) r = s.doc?.entities.some((e) => e.id === id) ? { brushes: [], entities: [id] } : tr("editor:p5Dialogs.theresNoEntity", { id });
      else r = s.brushes.has(id) ? { brushes: [id], entities: [] } : s.doc?.entities.some((e) => e.id === id) ? { brushes: [], entities: [id] } : tr("editor:p5Dialogs.theresNoBrushOrEntity", { id });
    }
    if (typeof r === "string") return setErr(r);
    // brushes in a brush entity: pick the brush itself (the compiler means that one)
    s.select({ brushes: r.brushes, entities: r.entities, face: null });
    const ent = r.entities[0] != null ? s.doc?.entities.find((e) => e.id === r.entities[0]) : null;
    const o = ent && !ent.brushes.length ? originOf(ent.keys) : null;
    if (o) useTools.getState().look(o, 64);
    else frame(false);
    onClose();
  };
  return (
    <Sheet label={tr("editor:p5Dialogs.goToANumber")} onClose={onClose} className="sheet ed-dialog">
      <h2>{tr("editor:p5Dialogs.goToABrush")}</h2>
      <div className="seg" role="group" aria-label={tr("editor:p5Dialogs.whichNumbers")}>
        <button type="button" aria-pressed={mode === "map"} onClick={() => setMode("map")} title={tr("editor:p5Dialogs.theNumbersInCompilerMessages")}>
          {tr("editor:p5Dialogs.compilerNumbers")}
        </button>
        <button type="button" aria-pressed={mode === "id"} onClick={() => setMode("id")} title={tr("editor:p5Dialogs.theNumbersThisEditorShows")}>
          {tr("editor:p5Dialogs.editorNumbers")}
        </button>
      </div>
      <div className="ed-form">
        <label>
          {mode === "map" ? tr("editor:p5Dialogs.entityBrushEGEntity") : tr("editor:p5Dialogs.brushOrEntityNumberE")}
          <input
            autoFocus
            value={text}
            onChange={(e) => {
              setText(e.target.value);
              setErr(null);
            }}
            onKeyDown={(e) => e.key === "Enter" && go()}
            placeholder={mode === "map" ? tr("editor:p5Dialogs.entity0Brush12") : "12"}
          />
        </label>
        {err && <p className="small-note ed-err">{err}</p>}
        {mode === "map" && <p className="small-note muted">{tr("editor:p5Dialogs.youCanPasteAWhole")}</p>}
      </div>
      <div className="row">
        <span className="push" />
        <button type="button" className="btn small" onClick={onClose}>
          {tr("editor:p5Dialogs.close")}
        </button>
        <button type="button" className="btn small primary" onClick={go}>
          {tr("editor:p5Dialogs.go")}
        </button>
      </div>
    </Sheet>
  );
}

const GRIDS = [1, 2, 4, 8, 16, 32, 64, 128, 256];
const TURNS = [0, 1, 5, 7.5, 11.25, 15, 22.5, 30, 45, 90];

function GridSettings({ onClose }: { onClose: () => void }) {
  const grid = useEditor((s) => s.grid);
  const lock = useEditor((s) => s.textureLock);
  const snapOff = useEditor((s) => s.snapOff);
  const p = useP5();
  const s = useEditor.getState();
  return (
    <Sheet label={tr("editor:p5Dialogs.gridAndSnapping")} onClose={onClose} className="sheet ed-dialog">
      <h2>{tr("editor:p5Dialogs.gridAndSnapping")}</h2>
      <div className="ed-form">
        <label>
          {tr("editor:p5Dialogs.gridSizeUnitsAndChange")}
          <select value={grid} onChange={(e) => s.set({ grid: Number(e.target.value) })}>
            {GRIDS.map((g) => (
              <option key={g} value={g}>
                {g}
              </option>
            ))}
          </select>
        </label>
        <label className="editor-check">
          <input type="checkbox" checked={p.showGrid} onChange={(e) => p.set({ showGrid: e.target.checked })} /> {tr("editor:p5Dialogs.showTheGrid")}
        </label>
        <label>
          {tr("editor:p5Dialogs.turningSnapsToDegreesHold")}
          <select value={p.rotSnap} onChange={(e) => p.set({ rotSnap: Number(e.target.value) })}>
            {TURNS.map((t) => (
              <option key={t} value={t}>
                {t === 0 ? tr("editor:p5Dialogs.offFree") : `${t}°`}
              </option>
            ))}
          </select>
        </label>
        <label className="editor-check" title={tr("editor:p5Dialogs.brighterLinesEvery64Units")}>
          <input type="checkbox" checked={p.gridMajor} onChange={(e) => p.set({ gridMajor: e.target.checked })} /> {tr("editor:p5Dialogs.flatViews")}
        </label>
        <label className="editor-check" title={tr("editor:p5Dialogs.offThingsMoveFreelyAlt")}>
          <input type="checkbox" checked={!snapOff} onChange={(e) => s.set({ snapOff: !e.target.checked })} /> {tr("editor:p5Dialogs.snapToTheGrid")}
        </label>
        <label className="editor-check" title={tr("editor:p5Dialogs.newPointsBoxesClipPoints")}>
          <input type="checkbox" checked={p.geoSnap} onChange={(e) => p.set({ geoSnap: e.target.checked })} /> {tr("editor:p5Dialogs.snapToBrushCorners")}
        </label>
        <label className="editor-check" title={tr("editor:p5Dialogs.texturesStayPut")}>
          <input type="checkbox" checked={lock} onChange={(e) => s.set({ textureLock: e.target.checked })} /> {tr("editor:p5Dialogs.textureLock")}
        </label>
      </div>
      <div className="row">
        <span className="push" />
        <button type="button" className="btn small primary" onClick={onClose}>
          {tr("editor:p5Dialogs.done")}
        </button>
      </div>
    </Sheet>
  );
}

type PrefabCard = { id: string; name: string; builtin: boolean; thumb: string; brushes: number; entities: number };

function ReplaceWith({ onClose }: { onClose: () => void }) {
  const fgd = useFgd();
  const sel = useEditor((s) => s.sel);
  const doc = useEditor((s) => s.doc);
  const [mode, setMode] = useState<"entity" | "prefab">("entity");
  const [cls, setCls] = useState(useEditor.getState().entityClass);
  const [prefabs, setPrefabs] = useState<PrefabCard[] | null>(null);
  const [pick, setPick] = useState<string>("");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    if (mode !== "prefab" || prefabs) return;
    void fetch("/api/tools/editor/prefabs", { credentials: "same-origin", headers: { "X-Panel": "1" } })
      .then((r) => r.json())
      .then((j) => setPrefabs(Array.isArray(j.prefabs) ? j.prefabs : []))
      .catch(() => setPrefabs([]));
  }, [mode, prefabs]);
  const points = (doc?.entities ?? []).filter((e) => sel.entities.includes(e.id) && !e.brushes.length);
  const brushThings = sel.brushes.length + (doc?.entities ?? []).filter((e) => sel.entities.includes(e.id) && e.brushes.length).length;
  const fgdClass = fgd?.get(cls);
  const toEntity = async () => {
    const s = useEditor.getState();
    setBusy(true);
    try {
      if (fgdClass?.kind === "solid") {
        if (!selectionIds().brushes.length) return s.notify(tr("editor:p5Dialogs.thatsABrushEntityPick"), true);
        const r = await s.cmd({ op: "tie", brushes: selectionIds().brushes, classname: cls });
        if (r.created?.entities.length) s.select({ brushes: [], entities: r.created.entities, face: null });
        return;
      }
      if (!points.length) return s.notify(tr("editor:p5Dialogs.pickPointEntitiesSpawnsLights"), true);
      for (const e of points) await s.cmd({ op: "set_key", entity: e.id, key: "classname", value: cls }, { doc: false });
      await s.refreshDoc();
      s.notify(tr("editor:p5Dialogs.changedEntities", { count: points.length, classname: cls }));
      onClose();
    } finally {
      setBusy(false);
    }
  };
  const toPrefab = async () => {
    const s = useEditor.getState();
    if (!pick) return;
    setBusy(true);
    try {
      // one prefab per picked thing, standing where it stood; then the old ones go
      const spots: Vec3[] = [];
      for (const id of s.sel.brushes) {
        const b = s.brushes.get(id);
        if (b) spots.push([(b.min[0] + b.max[0]) / 2, (b.min[1] + b.max[1]) / 2, b.min[2]]);
      }
      for (const id of s.sel.entities) {
        const e = s.doc?.entities.find((x) => x.id === id);
        if (!e) continue;
        if (e.brushes.length) {
          const g = e.brushes.map((x) => s.brushes.get(x)).filter(Boolean) as { min: Vec3; max: Vec3 }[];
          if (g.length) spots.push([(Math.min(...g.map((x) => x.min[0])) + Math.max(...g.map((x) => x.max[0]))) / 2, (Math.min(...g.map((x) => x.min[1])) + Math.max(...g.map((x) => x.max[1]))) / 2, Math.min(...g.map((x) => x.min[2]))]);
        } else {
          const o = originOf(e.keys);
          if (o) spots.push(o);
        }
      }
      if (!spots.length) return;
      const old = { brushes: s.sel.brushes, entities: s.sel.entities };
      const made: { brushes: number[]; entities: number[] } = { brushes: [], entities: [] };
      for (const p of spots) {
        const r = await s.cmd({ op: "place_prefab", prefab: pick, point: p, normal: [0, 0, 1], grid: 0 }, { doc: false });
        if (r.error) return;
        if (r.created) {
          made.brushes.push(...r.created.brushes);
          made.entities.push(...r.created.entities);
        }
      }
      await s.cmd({ op: "delete", ...old });
      selectIds(made);
      onClose();
    } finally {
      setBusy(false);
    }
  };
  const n = sel.brushes.length + sel.entities.length;
  return (
    <Sheet label={tr("editor:p5Dialogs.replace2")} onClose={onClose} className="sheet ed-dialog">
      <h2>{tr("editor:p5Dialogs.replaceThings", { count: n })}</h2>
      <div className="seg" role="group" aria-label={tr("editor:p5Dialogs.replace2")}>
        <button type="button" aria-pressed={mode === "entity"} onClick={() => setMode("entity")}>
          {tr("editor:p5Dialogs.anotherEntity")}
        </button>
        <button type="button" aria-pressed={mode === "prefab"} onClick={() => setMode("prefab")}>
          {tr("editor:p5Dialogs.aPrefab")}
        </button>
      </div>
      {mode === "entity" ? (
        <div className="ed-form">
          <label>
            {tr("editor:p5Dialogs.entityType")}
            <input list="p5-classes" value={cls} onChange={(e) => setCls(e.target.value.trim())} spellCheck={false} autoFocus />
            <datalist id="p5-classes">
              {[...(fgd?.values() ?? [])].map((c) => (
                <option key={c.name} value={c.name}>
                  {c.description}
                </option>
              ))}
            </datalist>
          </label>
          <p className="small-note muted">
            {fgdClass ? tr(fgdClass.kind === "solid" ? "editor:p5Dialogs.classSolid" : "editor:p5Dialogs.classPoint", { description: fgdClass.description }) : tr("editor:p5Dialogs.pointEntitiesKeepTheirPlace")}
            {fgdClass?.kind !== "solid" && brushThings > 0 && ` ${tr("editor:p5Dialogs.brushesLeft")}`}
          </p>
        </div>
      ) : (
        <div className="ed-prefab-pick">
          {!prefabs && (
            <p className="small-note muted">
              <span className="spinner" aria-hidden="true" />
              {tr("editor:p5Dialogs.readingThePrefabLibrary")}
            </p>
          )}
          {prefabs?.length === 0 && <p className="small-note">{tr("editor:p5Dialogs.noPrefabsYetSaveSome")}</p>}
          {prefabs?.map((p) => (
            <button key={p.id} type="button" className="ed-prefab-card" aria-pressed={pick === p.id} onClick={() => setPick(p.id)} title={tr("editor:p5Dialogs.brushesEntities", { brushes: tr("editor:count.brushes", { count: p.brushes }), entities: tr("editor:count.entities", { count: p.entities }) })}>
              <img src={p.thumb} alt="" loading="lazy" onError={(e) => (e.currentTarget.style.visibility = "hidden")} />
              <span>{p.name}</span>
            </button>
          ))}
          <p className="small-note muted">{tr("editor:p5Dialogs.eachPickedThingIsSwapped")}</p>
        </div>
      )}
      <div className="row">
        <span className="push" />
        <button type="button" className="btn small" onClick={onClose}>
          {tr("editor:p5Dialogs.close")}
        </button>
        <BusyButton busy={busy} className="btn small primary" label={tr("editor:p5Dialogs.replace")} busyLabel={tr("editor:p5Dialogs.replacing")} disabled={!n || (mode === "prefab" ? !pick : !cls)} onClick={() => void (mode === "entity" ? toEntity() : toPrefab())} />
      </div>
    </Sheet>
  );
}

/** The arch tool's start angle, next to its other options. */
export function ArchStart() {
  const v = useP5((s) => s.archStart);
  return (
    <label title={tr("editor:p5Dialogs.whereTheArchStarts")}>
      Start°
      <NumInput min={-360} max={360} step={15} value={v} onChange={(archStart) => useP5.getState().set({ archStart })} />
    </label>
  );
}

/** Hammer's Map information: counts, textures and texture files in use. */
function MapInfo({ onClose }: { onClose: () => void }) {
  const doc = useEditor((s) => s.doc);
  const meshes = useEditor((s) => s.brushes);
  if (!doc) return null;
  const tex = new Map<string, number>();
  let faces = 0;
  for (const b of meshes.values()) for (const f of b.faces) {
    faces++;
    tex.set(f.texture, (tex.get(f.texture) ?? 0) + 1);
  }
  const ents = doc.entities;
  const solid = ents.filter((e) => e.brushes.length).length;
  const classes = new Map<string, number>();
  for (const e of ents) classes.set(e.classname, (classes.get(e.classname) ?? 0) + 1);
  const world = doc.brushes.filter((b) => b.entity == null).length;
  const [lo, hi] = doc.bounds;
  const rows: [string, string | number][] = [
    [tr("editor:p5Dialogs.info.brushes"), tr("editor:p5Dialogs.info.brushesValue", { count: doc.brushes.length, world, inEntities: doc.brushes.length - world })],
    [tr("editor:p5Dialogs.info.faces"), faces],
    [tr("editor:p5Dialogs.info.entities"), tr("editor:p5Dialogs.info.entitiesValue", { count: ents.length, point: ents.length - solid, brush: solid })],
    [tr("editor:p5Dialogs.kindsOfEntity"), classes.size],
    [tr("editor:p5Dialogs.info.texturesUsed"), tex.size],
    [tr("editor:p5Dialogs.info.textureFiles"), doc.world.wads.join(", ") || tr("editor:p5Dialogs.info.none")],
    [tr("editor:p5Dialogs.info.groups"), doc.groups.length],
    [tr("editor:p5Dialogs.info.size"), hi.map((x, i) => Math.round(x - lo[i])).join(" × ")],
  ];
  return (
    <Sheet label={tr("editor:p5Dialogs.mapInformation")} onClose={onClose} className="sheet ed-dialog">
      <h2>{tr("editor:p5Dialogs.mapInformation")}</h2>
      <dl className="ed-info">
        {rows.map(([k, v]) => (
          <div key={k}>
            <dt>{k}</dt>
            <dd>{v}</dd>
          </div>
        ))}
      </dl>
      <h4>{tr("editor:p5Dialogs.mostUsedTextures")}</h4>
      <p className="small-note mono">{[...tex.entries()].sort((a, b) => b[1] - a[1]).slice(0, 12).map(([t, n]) => `${t} ${n}`).join(" · ")}</p>
      <h4>{tr("editor:p5Dialogs.entitiesByKind")}</h4>
      <p className="small-note mono">{[...classes.entries()].sort((a, b) => b[1] - a[1]).slice(0, 16).map(([c, n]) => `${c} ${n}`).join(" · ")}</p>
      <div className="row">
        <span className="push" />
        <button type="button" className="btn small primary" onClick={onClose}>
          {tr("editor:p5Dialogs.done")}
        </button>
      </div>
    </Sheet>
  );
}

/** Help > Coordinates and axes: the convention, said once, plainly. */
function Coordinates({ onClose }: { onClose: () => void }) {
  return (
    <Sheet label={tr("editor:p5Dialogs.coordinatesAndAxes")} onClose={onClose} className="sheet ed-dialog">
      <h2>{tr("editor:p5Dialogs.coordinatesAndAxes")}</h2>
      <p>{tr("editor:p5Dialogs.editorUsesTheGames")}</p>
      <ul className="ed-axes">
        {AXES.map((a) => (
          <li key={a.id}>
            <Trans t={tr} k={`editor:p5Dialogs.axisLine.${a.id}`} components={{ b: <b style={{ color: a.colour }} /> }} />
          </li>
        ))}
      </ul>
      <p className="small-note">
        {tr("editor:p5Dialogs.numbersNeverChange")}
      </p>
      <p className="small-note muted">{tr("editor:p5Dialogs.anglesYawTurnsRoundZ")}</p>
      <div className="row">
        <span className="push" />
        <button type="button" className="btn small primary" onClick={onClose}>
          {tr("editor:p5Dialogs.done")}
        </button>
      </div>
    </Sheet>
  );
}
