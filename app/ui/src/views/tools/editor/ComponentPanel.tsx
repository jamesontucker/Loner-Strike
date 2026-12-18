// Game mode components (Gameplay > Components): the library from W1's components.json with
// the forms from lonerstrike.fgd. Drag a card onto the map (or Place, then click) to add one;
// zones, capture points, spawners and the like are drawn in 3D. "Save as component file"
// writes the map's components as a pack (configs/components/<map>.ini) to try a mode on any
// map, stock ones too, without compiling; "Load" brings a pack in to edit.

import { useEffect, useMemo, useRef, useState } from "react";
import { BusyButton, useToast } from "../../../ui";
import * as api from "./editorApi";
import type { ComponentDef } from "./editorApi";
import { dragging, loadComponents, useP4 } from "./extras";
import { COMPONENT_MIME } from "./P4Scene";
import { useEditor } from "./store";
import "./p4.css";
import { serverText, tr } from "../../../i18n";
import { mapNameProblem } from "./mapName";

const norm = (s: string) => s.toLowerCase().replace(/[_-]+/g, " ");

/** The compiler's name for a document name (as tools/compile.rs map_name). */
export function mapNameOf(name: string) {
  const n = name.trim().toLowerCase().replace(/[^a-z0-9_-]/g, "_").replace(/_+/g, "_").replace(/^_+|_+$/g, "").slice(0, 31);
  if (!n || n === "untitled") return "ls_newmap";
  // (a name Windows or the compiler can't take: "con", "-")
  return mapNameProblem(n) ? `ls_${n}`.slice(0, 31).replace(/-/g, "_") : n;
}

/** The name the open map compiles to (as tools/compile.rs project_map_name): the project's own map
 *  name when it has a good one, else its document name as the compiler writes it. Component files
 *  are saved under it, the game loads them by it and the editor's checks read them by it (T-014). */
export function projectMapNameOf(doc: { name?: string; editor?: { mapName?: string | null } | null } | null | undefined) {
  const own = doc?.editor?.mapName;
  return own && !mapNameProblem(own) ? own : mapNameOf(doc?.name ?? "");
}

export function ComponentPanel() {
  const toast = useToast();
  const doc = useEditor((s) => s.doc);
  const [lib, setLib] = useState<{ groups: string[]; components: ComponentDef[] } | null>(null);
  const [q, setQ] = useState("");
  const [map, setMap] = useState(() => projectMapNameOf(doc));
  // r4 U-070 (T-014): the Map field follows the open map's compile name (Save As, the Project's
  // map name, another map opened) until you type your own; another map opened starts it over
  const wanted = projectMapNameOf(doc);
  const docId = doc?.docId ?? null;
  const typed = useRef(false);
  const typedOn = useRef(docId);
  useEffect(() => {
    if (typedOn.current !== docId) {
      typedOn.current = docId;
      typed.current = false;
    }
    if (!typed.current) setMap(wanted);
  }, [docId, wanted]);
  const [mode, setMode] = useState("");
  const [busy, setBusy] = useState<"save" | "load" | null>(null);
  useEffect(() => {
    void loadComponents().then(setLib);
  }, []);
  const count = doc?.entities.filter((e) => e.classname.startsWith("ls_")).length ?? 0;
  const shown = useMemo(() => {
    const words = norm(q).split(/\s+/).filter(Boolean);
    return (lib?.components ?? []).filter((c) => words.every((w) => norm(`${c.title} ${c.class} ${c.blurb} ${c.group}`).includes(w)));
  }, [lib, q]);
  const groups = (lib?.groups ?? []).filter((g) => shown.some((c) => c.group === g));

  const save = async () => {
    setBusy("save");
    const r = await api.savePack(map.trim(), mode.trim());
    setBusy(null);
    if (r.error) return toast(serverText(r), true);
    // P5: the file had these already: nothing written
    if ((r as { unchanged?: boolean }).unchanged) return toast(tr("editor:componentPanel.unchanged", { file: r.file, count: r.count }));
    toast([tr("editor:componentPanel.saved", { count: r.count, file: r.file, map }), r.skipped?.length ? tr("editor:componentPanel.leftOut", { list: r.skipped.join("; ") }) : ""].filter(Boolean).join(" "));
  };
  const load = async () => {
    setBusy("load");
    const r = await api.loadPack(map.trim(), mode.trim());
    setBusy(null);
    if (r.error) return toast(serverText(r), true);
    const s = useEditor.getState();
    await s.syncMeshes();
    await s.refreshDoc();
    s.refreshChecks();
    toast([tr("editor:componentPanel.loaded", { count: r.count, file: r.file }), r.bad?.length ? tr("editor:componentPanel.badLines", { count: r.bad.length }) : ""].filter(Boolean).join(" "));
  };

  return (
    <div className="p4-prefabs">
      <input className="p4-search" type="search" placeholder={tr("editor:componentPanel.searchComponents")} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tr("editor:componentPanel.searchComponents")} />
      {!lib && (
        <p className="small-note muted">
          <span className="spinner" aria-hidden="true" />
          {tr("editor:componentPanel.loadingComponents")}
        </p>
      )}
      {groups.map((g) => (
        <div key={g} className="stack-tight">
          <h4 className="p4-head">{g}</h4>
          <div className="p4-comp-list">
            {shown
              .filter((c) => c.group === g)
              .map((c) => (
                <div
                  key={c.class}
                  className="p4-comp"
                  draggable
                  onDragStart={(e) => {
                    e.dataTransfer.setData(COMPONENT_MIME, c.class);
                    e.dataTransfer.setData("text/plain", c.class);
                    e.dataTransfer.effectAllowed = "copy";
                    dragging.current = { id: c.class, size: [32, 32, 32], component: true };
                  }}
                  onDragEnd={() => (dragging.current = null)}
                  title={`${c.class}: ${[c.blurb, c.brush ? tr("editor:componentPanel.madeOfBrushes") : "", c.needs_nav ? tr("editor:componentPanel.needsNav") : ""].filter(Boolean).join(" ")}\n${tr("editor:componentPanel.dragOntoMap")}`}
                >
                  <span className="p4-comp-dot" style={{ background: `rgb(${c.colour.join(",")})` }} aria-hidden="true" />
                  <span className="p4-comp-text">
                    <strong>{c.title}</strong>
                    <span className="muted">{c.blurb}</span>
                  </span>
                  <button type="button" className="btn small" title={tr("editor:componentPanel.thenClickOnTheMap")} onClick={() => useP4.getState().set({ placing: { id: c.class, name: c.title, component: true }, turn: 0 })}>
                    {tr("editor:componentPanel.place")}
                  </button>
                </div>
              ))}
          </div>
        </div>
      ))}
      <fieldset className="p4-cordon p4-pack">
        <legend>{tr("editor:componentPanel.componentFileTryAMode")}</legend>
        <p className="small-note muted">
          {count ? tr("editor:componentPanel.inThisMap", { count }) : tr("editor:componentPanel.noComponentsInThisMap")} {tr("editor:componentPanel.aComponentFileAdds")}
        </p>
        <div className="editor-row wrap">
          <label className="editor-field compile-inline">
            {tr("editor:componentPanel.map")}
            <input
              value={map}
              maxLength={31}
              spellCheck={false}
              onChange={(e) => {
                typed.current = true;
                setMap(e.target.value.replace(/\s/g, "_"));
              }}
            />
          </label>
          <label className="editor-field compile-inline" title={tr("editor:componentPanel.onlyForThisGameMode")}>
            {tr("editor:componentPanel.mode")}
            <input value={mode} maxLength={32} placeholder={tr("editor:componentPanel.modeAny")} spellCheck={false} onChange={(e) => setMode(e.target.value.replace(/\s/g, ""))} />
          </label>
        </div>
        <div className="p4-actions">
          <BusyButton className="btn small primary" busy={busy === "save"} label={tr("editor:componentPanel.saveAsComponentFile")} busyLabel={tr("editor:componentPanel.saving")} disabled={!count || !map.trim() || !!busy} onClick={() => void save()} />
          <BusyButton className="btn small" busy={busy === "load"} label={tr("editor:componentPanel.loadComponentFile")} busyLabel={tr("editor:componentPanel.loading")} disabled={!map.trim() || !!busy} onClick={() => void load()} />
        </div>
        <p className="small-note muted">
          {tr("editor:componentPanel.saved2")} <span className="p4-mono-path">{tr("editor:componentPanel.addonsAmxmodxConfigsComponents")}{map || "<map>"}{mode ? `.${mode}` : ""}.ini</span> {tr("editor:componentPanel.inYourGameTheOld")}
        </p>
      </fieldset>
    </div>
  );
}
