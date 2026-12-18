// The editor's dialogs: paste special (copies in a row, a ring or a spiral), map properties
// (world, sun, rules, texture files, entity definitions) and the entity report. All on
// EditorDialog: a header, a body that scrolls, a footer that stays; Enter does the main
// action, Esc closes; numbers are checked as you type.

import { SkyChooseButton } from "./ParityPanels"; // 2.0 (editor parity): the sky box picker
import { useEffect, useMemo, useState } from "react";
import { BusyButton, Info } from "../../../ui";
import { useTools } from "../../../stores/tools";
import type { Vec3 } from "../viewer/coords";
import { clearFgd, getFgd, getGameWads, pickFgd, type DocEntity, type EditorSettings } from "./editorApi";
import { DialogSection, EditorDialog, Field } from "./EditorDialog";
import { selectionIds } from "./EditorScene";
import { rgbToHex, hexToRgb } from "./EntityForm";
import { reloadFgd, useFgd } from "./fgd";
import { keyOf, originOf, selectionBounds, useEditor } from "./store";
import { serverText, tr } from "../../../i18n";

export function Dialogs() {
  const dialog = useEditor((s) => s.dialog);
  const close = () => useEditor.getState().set({ dialog: null });
  if (dialog === "paste") return <PasteSpecial onClose={close} />;
  if (dialog === "props") return <MapProperties onClose={close} />;
  if (dialog === "report") return <EntityReport onClose={close} />;
  return null;
}

/** A number typed in a field: the value, or an error when it's not one or out of range. */
/** `empty`: what to say when nothing is typed (the text, already translated) */
function checkNum(text: string, lo: number, hi: number, empty: string, optional = false): string | null {
  if (!text.trim()) return optional ? null : empty;
  const n = Number(text);
  if (!Number.isFinite(n)) return tr("editor:dialogs.thatIsntANumber");
  if (n < lo || n > hi) return tr("editor:dialogs.between", { lo, hi });
  return null;
}

function Vec({ label, value, onChange, step, help }: { label: string; value: string[]; onChange: (v: string[]) => void; step: number; help?: string }) {
  const bad = value.some((x) => x.trim() !== "" && !Number.isFinite(Number(x)));
  return (
    <Field label={label} hint={help} error={bad ? tr("editor:dialogs.numbersOnly") : null}>
      {(id) => (
        <div className="ed-vec" id={id}>
          {(["X", "Y", "Z"] as const).map((a, i) => (
            <label key={a}>
              <span>{a}</span>
              <input
                type="number"
                step={step}
                value={value[i]}
                aria-label={`${label} ${a}`}
                onChange={(e) => {
                  const v = [...value];
                  v[i] = e.target.value;
                  onChange(v);
                }}
              />
            </label>
          ))}
        </div>
      )}
    </Field>
  );
}

const vecNum = (v: string[]) => v.map((x) => Number(x) || 0) as Vec3;

function PasteSpecial({ onClose }: { onClose: () => void }) {
  const grid = useEditor((s) => s.grid);
  const b = selectionBounds();
  const size = b ? (b[1].map((x, i) => x - b[0][i]) as Vec3) : ([64, 64, 64] as Vec3);
  const [copies, setCopies] = useState("4");
  const [offset, setOffset] = useState<string[]>([String(Math.max(grid, Math.round(size[0]))), "0", "0"]);
  const [turn, setTurn] = useState<string[]>(["0", "0", "0"]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const ids = selectionIds();
  const none = !ids.brushes.length && !ids.entities.length;
  const copiesError = checkNum(copies, 1, 256, tr("editor:dialogs.typeCopies"));
  const n = Math.round(Number(copies) || 1);
  const bad = !!copiesError || [...offset, ...turn].some((x) => x.trim() !== "" && !Number.isFinite(Number(x)));
  const go = async () => {
    if (bad || none) return;
    setBusy(true);
    const s = useEditor.getState();
    const r = await s.cmd({ op: "array", ...ids, copies: n, offset: vecNum(offset), rotate: vecNum(turn), lock: s.textureLock }, { quiet: true });
    setBusy(false);
    if (r.error) return setError(serverText(r));
    onClose();
    if (r.created) {
      const owned = new Set(r.created.entities);
      s.select({ brushes: r.created.brushes.filter((x) => !owned.has(useEditor.getState().brushes.get(x)?.entity ?? -1)), entities: r.created.entities, face: null });
    }
  };
  const preset = (o: Vec3, t: Vec3) => {
    setOffset(o.map(String));
    setTurn(t.map(String));
  };
  return (
    <EditorDialog
      title={tr("editor:dialogs.pasteSpecial")}
      subtitle={tr("editor:dialogs.copiesOfWhatsPickedEach")}
      onClose={onClose}
      error={none ? tr("editor:dialogs.pickSomethingFirst") : error}
      primary={{ label: tr("editor:dialogs.makeCopies", { count: n }), onClick: () => void go(), busy, get busyLabel() { return tr("editor:dialogs.copying"); }, disabled: none || bad }}
    >
      <DialogSection title={tr("editor:dialogs.quickStart")}>
        <div className="ed-inline">
          <button type="button" className="btn small" onClick={() => preset([Math.round(size[0]), 0, 0], [0, 0, 0])}>{tr("editor:dialogs.row")}</button>
          <button type="button" className="btn small" onClick={() => preset([Math.round(size[0]), 0, Math.max(grid, 8)], [0, 0, 0])}>{tr("editor:dialogs.stairs")}</button>
          <button type="button" className="btn small" onClick={() => preset([0, 0, 0], [0, 0, Math.round(360 / (n + 1))])}>{tr("editor:dialogs.ring")}</button>
          <button type="button" className="btn small" onClick={() => preset([0, 0, Math.max(grid, 8)], [0, 0, 15])}>{tr("editor:dialogs.spiral")}</button>
        </div>
      </DialogSection>
      <DialogSection title={tr("editor:dialogs.eachCopy")}>
        <Field label={tr("editor:dialogs.copies")} error={copiesError}>{(id) => <input id={id} type="number" min={1} max={256} value={copies} onChange={(e) => setCopies(e.target.value)} />}</Field>
        <Vec label={tr("editor:dialogs.moved")} value={offset} onChange={setOffset} step={grid} />
        <Vec label={tr("editor:dialogs.turned")} value={turn} onChange={setTurn} step={15} help={tr("editor:dialogs.turnsRoundTheMiddle")} />
      </DialogSection>
    </EditorDialog>
  );
}

/** U-078: a map needs no sun (a dark map is fine), so Map properties adds one only from these buttons,
 *  each one undo step. Day: the editor's usual sun, warm and high. Moonlight: a cool, desaturated blue
 *  (150 170 220) at brightness 60, about a fifth of the day sun's light, so a night map reads as night but
 *  floors and players still show without turning gamma up (much under ~40, GoldSrc's untonemapped
 *  lightmaps leave open ground black); pitch -45, lower than the day sun's -60, for longer shadows that
 *  still reach the floor between typical CS walls; angle 45 like the day sun, so swapping one for the
 *  other keeps shadows falling the way the mapper already checked. */
const SUN_PRESETS = {
  day: { light: "255 255 128 200", pitch: "-60", angle: "45" },
  moon: { light: "150 170 220 60", pitch: "-45", angle: "45" },
} as const;

const SKIES = ["desert", "night", "city", "cliff", "office", "snow", "space", "morning", "dusk", "black", "neb1", "trainyard", "2desert", "backalley", "de_storm", "green", "hav", "cx", "tornsky"];

function MapProperties({ onClose }: { onClose: () => void }) {
  const doc = useEditor((s) => s.doc)!;
  const [gameWads, setGameWads] = useState<{ name: string; game: string }[] | null>(null);
  const kv = (k: string) => keyOf(doc.world.keys, k) ?? "";
  const [sky, setSky] = useState(kv("skyname"));
  const [title, setTitle] = useState(kv("message"));
  const [light, setLight] = useState(kv("light"));
  const [range, setRange] = useState(kv("MaxRange"));
  const [wads, setWads] = useState(doc.world.wads);
  const [adding, setAdding] = useState("");
  const sun = doc.entities.find((e) => e.classname === "light_environment");
  const sunLight = (sun && keyOf(sun.keys, "_light")) || SUN_PRESETS.day.light;
  const [sunColour, setSunColour] = useState(rgbToHex(sunLight));
  const [sunBright, setSunBright] = useState(sunLight.split(/\s+/)[3] ?? "200");
  const [sunPitch, setSunPitch] = useState((sun && keyOf(sun.keys, "pitch")) || SUN_PRESETS.day.pitch);
  const [sunAngle, setSunAngle] = useState((sun && keyOf(sun.keys, "angle")) || SUN_PRESETS.day.angle);
  const [addingSun, setAddingSun] = useState<"day" | "moon" | null>(null);
  // U-078: a sun only when the mapper asks for one (one undo step); the fields then show its values
  const addSun = async (kind: "day" | "moon") => {
    const p = SUN_PRESETS[kind];
    const s = useEditor.getState();
    setAddingSun(kind);
    setError(null);
    try {
      const c = selectionBounds({ ...s, sel: { brushes: [...s.brushes.keys()], entities: [], face: null } });
      const o = c ? [(c[0][0] + c[1][0]) / 2, (c[0][1] + c[1][1]) / 2, c[1][2] - 32].map(Math.round) : [0, 0, 128];
      const r = await s.cmd({ op: "add_entity", classname: "light_environment", origin: o, keys: [["_light", p.light], ["pitch", p.pitch], ["angle", p.angle]] }, { quiet: true });
      if (r.error) return setError(serverText(r));
      setSunColour(rgbToHex(p.light));
      setSunBright(p.light.split(/\s+/)[3]);
      setSunPitch(p.pitch);
      setSunAngle(p.angle);
    } finally {
      setAddingSun(null);
    }
  };
  const rules = doc.entities.find((e) => e.classname === "info_map_parameters");
  const [buying, setBuying] = useState((rules && keyOf(rules.keys, "buying")) || "0");
  const [bomb, setBomb] = useState((rules && keyOf(rules.keys, "bombradius")) || "");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    void getGameWads().then((r) => setGameWads(r.wads ?? []));
  }, []);
  const listed = new Set(wads.map((w) => w.split(/[\\/]/).pop()!.toLowerCase()));
  const errors = {
    range: checkNum(range, 1024, 32768, tr("editor:dialogs.typeDistance"), true),
    light: checkNum(light, 0, 255, tr("editor:dialogs.typeLight"), true),
    bright: checkNum(sunBright, 0, 5000, tr("editor:dialogs.typeBrightness")),
    pitch: checkNum(sunPitch, -90, 90, tr("editor:dialogs.typeHeight")),
    angle: checkNum(sunAngle, 0, 360, tr("editor:dialogs.typeAngle")),
    bomb: checkNum(bomb, 0, 4096, tr("editor:dialogs.typeRadius"), true),
    sky: sky.trim() && !/^[A-Za-z0-9_-]{1,32}$/.test(sky.trim()) ? tr("editor:dialogs.lettersNumbersAndOnly") : null,
  };
  const bad = Object.values(errors).some(Boolean);
  const save = async () => {
    if (bad) return;
    setBusy(true);
    setError(null);
    const s = useEditor.getState();
    try {
      const keys = doc.world.keys.filter(([k]) => !["skyname", "message", "light", "MaxRange"].includes(k));
      for (const [k, v] of [["skyname", sky], ["message", title], ["light", light], ["MaxRange", range]] as const) if (v.trim()) keys.push([k, v.trim()]);
      const r = await s.cmd({ op: "set_world", keys, wads }, { quiet: true });
      if (r.error) return setError(serverText(r));
      const sunValue = `${hexToRgb(sunColour)} ${sunBright || "200"}`;
      if (sun) {
        for (const [k, v] of [["_light", sunValue], ["pitch", sunPitch], ["angle", sunAngle]] as const) if ((keyOf(sun.keys, k) ?? "") !== v) await s.cmd({ op: "set_key", entity: sun.id, key: k, value: v });
      }
      // (no sun: Save never adds one, U-078; the section's buttons do)
      const wantRules = buying !== "0" || bomb.trim() !== "";
      if (rules) {
        if ((keyOf(rules.keys, "buying") ?? "0") !== buying) await s.cmd({ op: "set_key", entity: rules.id, key: "buying", value: buying === "0" ? "" : buying });
        if ((keyOf(rules.keys, "bombradius") ?? "") !== bomb.trim()) await s.cmd({ op: "set_key", entity: rules.id, key: "bombradius", value: bomb.trim() });
      } else if (wantRules) {
        const keys: [string, string][] = [];
        if (buying !== "0") keys.push(["buying", buying]);
        if (bomb.trim()) keys.push(["bombradius", bomb.trim()]);
        await s.cmd({ op: "add_entity", classname: "info_map_parameters", origin: [0, 0, 0], keys });
      }
      onClose();
    } finally {
      setBusy(false);
    }
  };
  return (
    <EditorDialog
      title={tr("editor:dialogs.mapProperties")}
      subtitle={doc.name}
      size="lg"
      onClose={onClose}
      error={error}
      primary={{ get label() { return tr("editor:dialogs.saveProperties"); }, onClick: () => void save(), busy, get busyLabel() { return tr("editor:dialogs.saving"); }, disabled: bad }}
      footerNote={bad ? tr("editor:dialogs.fixTheFieldsInRed") : tr("editor:dialogs.oneUndoStepPerChange")}
    >
      <DialogSection title={tr("editor:dialogs.world")} cols={2}>
        <Field label={tr("editor:dialogs.title")} hint={tr("editor:dialogs.shownWhileTheMapLoads")}>{(id) => <input id={id} value={title} onChange={(e) => setTitle(e.target.value)} placeholder="de_mymap" />}</Field>
        <Field label={tr("editor:dialogs.sky")} error={errors.sky}>
          {(id) => (
            <>
              <span className="editor-row">
                <input id={id} value={sky} list="editor-skies" onChange={(e) => setSky(e.target.value)} placeholder="desert" spellCheck={false} />
                <SkyChooseButton into={setSky} /> {/* 2.0 (editor parity) */}
              </span>
              <datalist id="editor-skies">
                {SKIES.map((x) => (
                  <option key={x} value={x} />
                ))}
              </datalist>
            </>
          )}
        </Field>
        <Field label={tr("editor:dialogs.drawDistance")} hint={tr("editor:dialogs.howFarPlayersSeeUnits")} error={errors.range}>
          {(id) => <input id={id} type="number" min={1024} max={32768} step={512} value={range} onChange={(e) => setRange(e.target.value)} placeholder="4096" />}
        </Field>
        <Field label={tr("editor:dialogs.baseLight")} hint={tr("editor:dialogs.aLittleLightEverywhere")} error={errors.light}>
          {(id) => <input id={id} type="number" min={0} max={255} value={light} onChange={(e) => setLight(e.target.value)} placeholder="0" />}
        </Field>
      </DialogSection>
      <DialogSection title={tr("editor:dialogs.sun")} cols={sun ? 2 : undefined}>
        {!sun ? (
          <div className="ed-no-sun">
            <p className="ed-dlg-note muted">{tr("editor:dialogs.noSunYet")}</p>
            <div className="ed-inline">
              <BusyButton className="btn small" busy={addingSun === "day"} disabled={!!addingSun} label={tr("editor:dialogs.addDaySun")} busyLabel={tr("editor:dialogs.addingSun")} title={tr("editor:dialogs.addDaySunTip")} onClick={() => void addSun("day")} />
              <BusyButton className="btn small" busy={addingSun === "moon"} disabled={!!addingSun} label={tr("editor:dialogs.addMoonlight")} busyLabel={tr("editor:dialogs.addingSun")} title={tr("editor:dialogs.addMoonlightTip")} onClick={() => void addSun("moon")} />
            </div>
          </div>
        ) : (
          <>
        <Field label={tr("editor:dialogs.color")}>{(id) => <input id={id} type="color" value={sunColour} onChange={(e) => setSunColour(e.target.value)} />}</Field>
        <Field label={tr("editor:dialogs.brightness")} error={errors.bright}>{(id) => <input id={id} type="number" min={0} max={5000} value={sunBright} onChange={(e) => setSunBright(e.target.value)} />}</Field>
        <Field label={tr("editor:dialogs.heightPitch")} hint={tr("editor:dialogs.n90ShinesStraightDown30")} error={errors.pitch}>
          {(id) => <input id={id} type="number" min={-90} max={0} value={sunPitch} onChange={(e) => setSunPitch(e.target.value)} />}
        </Field>
        <Field label={tr("editor:dialogs.fromAngle")} hint={tr("editor:dialogs.whichWayTheSunlightTravels")} error={errors.angle}>
          {(id) => <input id={id} type="number" min={0} max={359} value={sunAngle} onChange={(e) => setSunAngle(e.target.value)} />}
        </Field>
          </>
        )}
      </DialogSection>
      <DialogSection title={tr("editor:dialogs.rules")} cols={2}>
        <Field label={tr("editor:dialogs.buying")}>
          {(id) => (
            <select id={id} value={buying} onChange={(e) => setBuying(e.target.value)}>
              <option value="0">{tr("editor:dialogs.bothTeamsCanBuy")}</option>
              <option value="1">{tr("editor:dialogs.onlyCounterTerrorists")}</option>
              <option value="2">{tr("editor:dialogs.onlyTerrorists")}</option>
              <option value="3">{tr("editor:dialogs.nobody")}</option>
            </select>
          )}
        </Field>
        <Field label={tr("editor:dialogs.bombBlastRadius")} hint={tr("editor:dialogs.emptyTheGames500")} error={errors.bomb}>
          {(id) => <input id={id} type="number" min={0} max={4096} value={bomb} onChange={(e) => setBomb(e.target.value)} placeholder="500" />}
        </Field>
      </DialogSection>
      <DialogSection title={<>{tr("editor:dialogs.textureFilesWads")} <Info text={tr("editor:dialogs.theTextureFilesThisMap")} /></>}>
        <ul className="ed-list">
          {wads.map((w) => (
            <li key={w}>
              <span className="mono" title={w}>{w}</span>
              <button type="button" className="btn small icon" aria-label={tr("editor:dialogs.removeName", { name: w })} title={tr("editor:dialogs.remove")} onClick={() => setWads(wads.filter((x) => x !== w))}>
                ×
              </button>
            </li>
          ))}
          {!wads.length && <li className="muted">{tr("editor:dialogs.noneTheCompilerWontFind")}</li>}
        </ul>
        {/* (nothing left to add: no picker with only its placeholder) */}
        {gameWads && gameWads.some((w) => !listed.has(w.name.toLowerCase())) && (
          <div className="ed-inline">
            <select className="ed-grow" value={adding} onChange={(e) => setAdding(e.target.value)} aria-label={tr("editor:dialogs.addAWad")}>
              <option value="">{tr("editor:dialogs.addAWad2")}</option>
              {gameWads.filter((w) => !listed.has(w.name.toLowerCase())).map((w) => (
                <option key={w.game + w.name} value={w.name}>
                  {w.name} ({w.game})
                </option>
              ))}
            </select>
            <button type="button" className="btn small" disabled={!adding} onClick={() => { setWads([...wads, adding]); setAdding(""); }}>
              {tr("editor:dialogs.add")}
            </button>
          </div>
        )}
      </DialogSection>
      <FgdChoice />
    </EditorDialog>
  );
}

function EntityReport({ onClose }: { onClose: () => void }) {
  const doc = useEditor((s) => s.doc)!;
  const fgd = useFgd();
  const [q, setQ] = useState("");
  const [cls, setCls] = useState("");
  const [picked, setPicked] = useState<Set<number>>(new Set());
  const classes = useMemo(() => {
    const m = new Map<string, number>();
    for (const e of doc.entities) m.set(e.classname, (m.get(e.classname) ?? 0) + 1);
    return [...m.entries()].sort((a, b) => a[0].localeCompare(b[0]));
  }, [doc.entities]);
  const query = q.trim().toLowerCase();
  const rows = doc.entities.filter((e) => (!cls || e.classname === cls) && (!query || e.classname.includes(query) || e.keys.some(([k, v]) => k !== "classname" && v.toLowerCase().includes(query))));
  const s = useEditor.getState();
  const where = (e: DocEntity) => {
    const o = originOf(e.keys);
    return o ? o.map(Math.round).join(" ") : e.brushes.length ? tr("editor:dialogs.brushes", { count: e.brushes.length }) : "–";
  };
  const look = (e: DocEntity) => {
    s.select({ brushes: [], entities: [e.id], face: null });
    const o = originOf(e.keys);
    if (o) useTools.getState().look(o, 96);
    else {
      const b = selectionBounds();
      if (b) useTools.getState().look(b[0].map((x, i) => (x + b[1][i]) / 2) as Vec3, Math.max(64, ...b[1].map((x, i) => x - b[0][i])));
    }
    onClose();
  };
  const toggle = (id: number) =>
    setPicked((p) => {
      const n = new Set(p);
      if (n.has(id)) n.delete(id);
      else n.add(id);
      return n;
    });
  const allShown = rows.length > 0 && rows.every((e) => picked.has(e.id));
  return (
    <EditorDialog
      title={tr("editor:dialogs.entityReport")}
      subtitle={tr("editor:dialogs.entitiesDoubleClickARow", { count: doc.entities.length })}
      size="lg"
      onClose={onClose}
      closeLabel={tr("editor:editorDialog.close")}
      primary={{
        label: picked.size ? tr("editor:dialogs.pickN", { n: picked.size }) : tr("editor:dialogs.pick"),
        disabled: !picked.size,
        onClick: () => {
          s.select({ brushes: [], entities: [...picked], face: null });
          onClose();
        },
      }}
      secondary={
        <button type="button" className="btn danger" disabled={!picked.size} onClick={() => void s.cmd({ op: "delete", entities: [...picked] }).then((r) => !r.error && setPicked(new Set()))}>
          {tr("editor:dialogs.delete")}{" "}{picked.size || ""}
        </button>
      }
    >
      <div className="ed-inline">
        <input className="ed-grow" type="search" placeholder={tr("editor:dialogs.findByClassName")} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tr("editor:dialogs.find")} autoFocus />
        <select value={cls} onChange={(e) => setCls(e.target.value)} aria-label={tr("editor:dialogs.class")}>
          <option value="">{tr("editor:dialogs.everyClass", { count: doc.entities.length })}</option>
          {classes.map(([c, n]) => (
            <option key={c} value={c}>
              {c} ({n})
            </option>
          ))}
        </select>
      </div>
      <div className="ed-table-wrap">
        <table>
          <thead>
            <tr>
              <th>
                <input type="checkbox" checked={allShown} disabled={!rows.length} aria-label={tr("editor:dialogs.tickAllShown")} title={tr("editor:dialogs.tickAllShown")} onChange={() => setPicked(allShown ? new Set() : new Set(rows.map((e) => e.id)))} />
              </th>
              <th>{tr("editor:dialogs.class")}</th>
              <th>{tr("editor:dialogs.name")}</th>
              <th>{tr("editor:dialogs.where")}</th>
            </tr>
          </thead>
          <tbody>
            {rows.slice(0, 500).map((e) => (
              <tr key={e.id} aria-selected={picked.has(e.id)} onDoubleClick={() => look(e)}>
                <td>
                  <input type="checkbox" checked={picked.has(e.id)} onChange={() => toggle(e.id)} aria-label={tr("editor:dialogs.pickName", { name: e.classname })} />
                </td>
                <td title={fgd?.get(e.classname)?.description ?? e.classname}>{e.classname}</td>
                <td className="mono" title={keyOf(e.keys, "targetname") ?? ""}>{keyOf(e.keys, "targetname") ?? ""}</td>
                <td className="mono">{where(e)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {rows.length > 500 && <p className="small-note muted">{tr("editor:dialogs.showing500OfNarrow", { count: rows.length })}</p>}
      {!rows.length && <p className="small-note muted">{tr("editor:dialogs.nothingMatches")}</p>}
    </EditorDialog>
  );
}

/** P4: the map's own entity definitions (an FGD file read on top of ours; kept in the project). */
function FgdChoice() {
  const file = useEditor((s) => s.doc?.editor?.fgd ?? null);
  const [busy, setBusy] = useState(false);
  const [msg, setMsg] = useState<{ text: string; bad?: boolean } | null>(null);
  const [info, setInfo] = useState<{ source: string; error?: string } | null>(null);
  useEffect(() => {
    void getFgd().then((r) => !r.error && setInfo({ source: r.source, error: r.custom?.error }));
  }, [file]);
  const done = async (r: { error?: string; editor?: EditorSettings; cancelled?: boolean; classes?: number; dirty?: boolean; revision?: number }) => {
    setBusy(false);
    if (r.error) return setMsg({ text: serverText(r), bad: true });
    if (r.cancelled) return;
    const d = useEditor.getState().doc;
    if (d && r.editor) useEditor.setState({ doc: { ...d, editor: r.editor, dirty: r.dirty ?? d.dirty, revision: r.revision ?? d.revision } });
    await reloadFgd();
    setMsg(r.classes != null ? { text: tr("editor:dialogs.readEntityClasses", { count: r.classes }) } : { get text() { return tr("editor:dialogs.backToOursOnly"); } });
  };
  return (
    <DialogSection title={<>{tr("editor:dialogs.entityDefinitions")} <Info text={tr("editor:dialogs.theEntityClassesKeys")} /></>}>
      <p className="small-note">{info?.source ?? tr("editor:dialogs.lonerStrikeEntityDefinitions")}</p>
      {info?.error && (
        <p className="small-note ed-field-error" role="alert">
          {tr("editor:dialogs.fileCouldntBeRead", { file, error: info.error })}
        </p>
      )}
      {msg && <p className={`small-note${msg.bad ? " ed-field-error" : " muted"}`} role="status">{msg.text}</p>}
      <div className="ed-inline">
        <BusyButton className="btn small" busy={busy} label={file ? tr("editor:dialogs.chooseAnotherFgd") : tr("editor:dialogs.addYourOwnFgd")} busyLabel={tr("editor:dialogs.reading")} onClick={() => { setBusy(true); setMsg(null); void pickFgd().then(done); }} />
        {file && (
          <button type="button" className="btn small" disabled={busy} onClick={() => { setBusy(true); setMsg(null); void clearFgd().then(done); }}>
            {tr("editor:dialogs.useOursOnly")}
          </button>
        )}
      </div>
    </DialogSection>
  );
}
