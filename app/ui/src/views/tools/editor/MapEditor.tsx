// Map editor: a modern take on Hammer over agent E's brush core. One 3D view first
// (top/front/side are 1-4 away), a toolbar, push/pull faces, W/E/R gizmos with snapping
// (Alt ignores it), live checks, undo for every gesture, save/open and .map import/export.
// The document lives in the app (tools/editor.rs); this page draws it and sends commands.

import { useRegisterStudioPlay } from "../../../stores/studioPlay";
import { AXES, coordsNote } from "./AxisTriad";
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { sheetOpen, useConfirm, useToast } from "../../../ui";
import { useTools } from "../../../stores/tools";
import type { ToolProps } from "../registry";
import { canDraw3d, SceneBoundary } from "../viewer/Scene";
import { EditorScene } from "./EditorScene";
import { BusyLabel, deleteSelection, duplicate, hideSelection, isolateSelection, showAll, Toolbar, ToolOptions, TOOLS } from "./Panels";
import { selectionIds } from "./EditorScene";
import { Dialogs } from "./Dialogs";
// P4: prefab library, outside changes (MCP agents), Publish
import { useOutsideChanges } from "./extras";
import { useToolCrumbs, useToolSteps } from "../common/shell";
import { useReportAddress } from "../common/address";
import { useDirty, useNav, useSaveOnQuit } from "../../../store";
import { useToolArg } from "../../../stores/tools";
// P5: menu bar + keys + palette, outliner, project files, undo history, selection size
import { MenuBar, SelectionSize } from "./MenuBar";
import { useP5 } from "./p5store";
import { DockArea, DockDropZones, DockFloats, useDockColumns } from "./Dock";
import { showPanel } from "./dockState";
import { blenderFly, useNav as useNavPreset } from "./navigation";
import { importOther, playtestNow } from "./commands";
import { gotoSection } from "./contentApi";
import * as api from "./editorApi";
import type { RecentFile, Recovery } from "./editorApi";
import { EMPTY_SEL, facesOf, useEditor, type ViewId } from "./store";

/** How often unsaved changes are written to the autosave file. */
const AUTOSAVE_MS = 3 * 60 * 1000;
import "./editor.css";
import { fmtDate, serverText, tr } from "../../../i18n";
import { useSelectionSync } from "./selectionSync"; // MCP: agents see the selection
import { FrameTimeReadout } from "./FrameTime"; // MCP: frame-time readout
import { useHintKeys } from "./HintsDock"; // the Hint tool: its panel and keys
import { ClipText } from "../common/ClipText";
import { ParityDialogs } from "./ParityPanels"; // 2.0 (editor parity)
import { useExtras } from "./extrasStore"; // 2.0 (editor extras)
import { BackgroundDialog } from "./BackgroundPictures"; // 2.0 (editor extras)

type Tab = "inspect" | "outline" | "textures" | "library" | "checks" | "compile" | "project" | "history" | "content"; // P5: project, history, content


const isField = (t: EventTarget | null) => t instanceof HTMLElement && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName));

export default function MapEditor(_: ToolProps) {
  const doc = useEditor((s) => s.doc);
  // P5: the bare "editor" address is the start screen (the "Map editor" crumb, Back), even with a
  // map open in the app; "editor:<map>" is the open map. A new page per address (the shell
  // starts the page over), so this is decided once, when the page opens.
  const toolArg = useToolArg();
  const [atStart, setAtStart] = useState(() => !toolArg);
  const startedWith = useRef<number | null | undefined>(undefined);
  if (atStart && doc !== undefined && startedWith.current === undefined) startedWith.current = doc?.docId ?? null;
  useEffect(() => {
    // something on the start screen opened a map (new, open, import, recent, recover)
    if (atStart && startedWith.current !== undefined && doc && doc.docId !== startedWith.current) setAtStart(false);
  }, [atStart, doc]);
  const showing = !!doc && !atStart;
  // B-W6: the start screen and the open map are one page here, so the "Map editor" crumb, Back and Forward
  // go between them without the shell starting the page over, and without asking "Leave without saving
  // your changes?": the map stays open in the app with its changes (the start screen says so).
  useToolSteps("editor", (to) => {
    const d = useEditor.getState().doc;
    if (to === "") {
      startedWith.current = d?.docId ?? null;
      setAtStart(true);
      return true;
    }
    if (d && to === addressName(d.name)) {
      setAtStart(false);
      return true;
    }
    return false;
  });
  // the header's Playtest: the bar's Playtest (beside Save) with a map open; off in the header without one
  useRegisterStudioPlay("editor", showing ? { run: playtestNow, inPage: true } : { run: () => undefined, reason: tr("nav:crossLink.testInPlayNoMap") });
  useReportAddress("editor", showing ? `editor:${addressName(doc.name)}` : "editor");
  // P4 (P6's request): the open map's name in the breadcrumb, and a check before leaving with unsaved changes
  useToolCrumbs("editor", showing ? [{ label: doc.name }] : null);
  useDirty("editor", showing && !!doc?.dirty);
  // 1.2: Save on the way out (QuitGuard): an unnamed map asks where, as Save does
  useSaveOnQuit(
    "editor",
    async () => {
      const s = useEditor.getState();
      // (a file action already running finishes first)
      for (let i = 0; i < 600 && useEditor.getState().fileBusy; i++) await new Promise((r) => setTimeout(r, 100));
      await s.file("save");
      return !useEditor.getState().doc?.dirty;
    },
    () => void api.discardRecovery(),
  );
  const loadError = useEditor((s) => s.loadError);
  const fileBusy = useEditor((s) => s.fileBusy);
  const toast = useToast();
  const ask = useConfirm();
  useSelectionSync(); // MCP
  useHintKeys();

  useEffect(() => {
    useEditor.getState().setNotify((t, e) => toast(t, e));
  }, [toast]);
  useEffect(() => {
    // the flat map view of the viewer isn't one of ours: the editor has its own
    if (useTools.getState().camera === "top") useTools.getState().setCamera("orbit");
    void useEditor.getState().load();
  }, []);

  /** Starting over (new, open, import) asks first when there are unsaved changes. */
  const replace = async (what: "new" | "open" | "import" | "recover" | number) => {
    const d = useEditor.getState().doc;
    if (d?.dirty && !(await ask(tr(what === "new" ? "editor:unsaved.newMap" : "editor:unsaved.openAnother", { name: d.name }), { ok: tr("editor:mapEditor.leave"), danger: true }))) return;
    await useEditor.getState().file(what);
  };

  if (doc === undefined) {
    return (
      <div className="tools-page">
        <p className="muted">
          <span className="spinner" aria-hidden="true" />
          {tr("editor:mapEditor.openingTheEditor")}
        </p>
      </div>
    );
  }
  if (doc === null || atStart) return <Start onPick={replace} busy={fileBusy} error={loadError} open={doc ? { name: doc.name, dirty: doc.dirty, go: () => setAtStart(false) } : null} />;
  return <Editor replace={replace} />;
}

/** The open map in the editor's address ("editor:<this>"). */
const addressName = (name: string) => name.replace(/[^A-Za-z0-9_.-]+/g, "_") || "map";

type Pick = "new" | "open" | "import" | "recover" | number;
/** the tools that fix a compiled map without its source, by what they fix (the start card's .bsp row) */
const BSP_TOOLS = [["files", "doctor"], ["bots", "navfix"], ["places", "callouts"], ["radar", "radar"], ["look", "map"]] as const;

function Start({ onPick, busy, error, open }: { onPick: (w: Pick) => void; busy: string | null; error: string | null; open?: { name: string; dirty: boolean; go: () => void } | null }) {
  const [recent, setRecent] = useState<RecentFile[]>([]);
  const [rec, setRec] = useState<Recovery | null>(null);
  useEffect(() => {
    void api.getRecentShown().then((r) => !r.error && setRecent(r.files ?? []));
    void api.getRecovery().then((r) => !r.error && setRec(r));
  }, []);
  const when = rec?.time ? fmtDate(rec.time * 1000, { dateStyle: "short", timeStyle: "short" }) : "";
  return (
    <div className="tools-page">
      <section className="panel editor-start">
        <h3>
          {tr("editor:mapEditor.mapEditor")}
        </h3>
        <p className="muted measure">
          {tr("editor:mapEditor.buildCounterStrikeMaps")}
        </p>
        {error && <p className="banner">{error}</p>}
        {/* (B-W6: not the map still open here: its changes weren't lost, the banner below takes you back to it) */}
        {rec?.found && !rec.open && (
          <div className="banner editor-recover" role="status">
            <span>
              {tr(when ? "editor:mapEditor.recoveredWhen" : "editor:mapEditor.recovered", { name: rec.name || tr("editor:mapEditor.untitled"), when, brushes: tr("editor:count.brushes", { count: rec.brushes ?? 0 }), entities: tr("editor:count.entities", { count: rec.entities ?? 0 }) })}
            </span>
            <span className="editor-recover-actions">
              <button type="button" className="btn small primary" disabled={!!busy} onClick={() => onPick("recover")}>
                {tr("editor:mapEditor.recover")}
              </button>
              <button type="button" className="btn small" disabled={!!busy} onClick={() => void api.discardRecovery().then(() => setRec(null))}>
                {tr("editor:mapEditor.throwItAway")}
              </button>
            </span>
          </div>
        )}
        {/* P5: the map still open in the app (from the "Map editor" crumb or Back) */}
        {open && (
          <div className="banner editor-recover" role="status">
            <span>
              {tr(open.dirty ? "editor:mapEditor.stillOpenDirty" : "editor:mapEditor.stillOpen", { name: open.name })}
            </span>
            <span className="editor-recover-actions">
              <button type="button" className="btn small primary" disabled={!!busy} onClick={open.go}>
                {tr("editor:mapEditor.backTo", { name: open.name })}
              </button>
            </span>
          </div>
        )}
        <div className="editor-start-actions">
          <button type="button" className="btn primary" disabled={!!busy} onClick={() => onPick("new")}>
            {tr("editor:mapEditor.newMap")}
          </button>
          <button type="button" className="btn" disabled={!!busy} onClick={() => onPick("open")}>
            {tr("editor:mapEditor.openAProject")}
          </button>
          <button type="button" className="btn" disabled={!!busy} title={tr("editor:mapEditor.aMapFromTrenchbroomHammer")} onClick={() => onPick("import")}>
            {tr("editor:mapEditor.importAMap")}
          </button>
          {/* P5: Hammer .rmf / J.A.C.K. .jmf */}
          <button type="button" className="btn" disabled={!!busy} title={tr("editor:mapEditor.brushesEntitiesGroupsAndVisgroups")} onClick={() => void importOther()}>
            {tr("editor:mapEditor.importFromHammerJ")}
          </button>
          <BusyLabel busy={!!busy} label={busy ?? ""} />
        </div>
        <p className="small-note muted">{tr("editor:mapEditor.aNewMapStarts")}</p>
        {/* 2.0 (UX audit C): someone with only a compiled map (.bsp) found no way on from here */}
        <div className="editor-start-bsp">
          <p className="small-note">
            <strong>{tr("editor:mapEditor.bsp.title")}</strong> {tr("editor:mapEditor.bsp.text")}
          </p>
          <div className="editor-start-actions">
            {BSP_TOOLS.map(([k, id]) => (
              <button key={id} type="button" className="btn small" title={tr(`editor:mapEditor.bsp.${k}Title`)} onClick={() => useNav.getState().go("tools", id)}>
                {tr(`editor:mapEditor.bsp.${k}`)}
              </button>
            ))}
          </div>
        </div>
        {recent.length > 0 && (
          <div className="editor-recent-files">
            <h4>
              {tr("editor:mapEditor.recent")}
              {recent.some((f) => !f.found) && (
                <button type="button" className="linklike small-note editor-recent-clear" title={tr("editor:mapEditor.takeTheFilesThatArent")} onClick={() => setRecent(api.removeMissingRecent(recent))}>
                  {tr("editor:mapEditor.removeMissing")}
                </button>
              )}
            </h4>
            <ul>
              {recent.map((f) => (
                <li key={f.index}>
                  <button type="button" className="linklike" disabled={!!busy || !f.found} title={f.found ? tr("editor:mapEditor.openName", { name: f.name }) : tr("editor:mapEditor.notThereAnyMore")} onClick={() => onPick(f.index)}>
                    {f.name}
                  </button>{" "}
                  <span className="muted small-note">
                    {f.folder}
                    {f.project ? "" : " · .map"}
                    {f.found ? "" : " · missing"}
                  </span>
                </li>
              ))}
            </ul>
          </div>
        )}
      </section>
    </div>
  );
}

function Editor({ replace }: { replace: (w: Pick) => Promise<void> }) {
  // Parity A (PerfAudit): the document's id only; reading the whole document (or the busy count)
  // here re-rendered the whole editor, panels and all, on every edit
  const docId = useEditor((s) => s.doc!.docId);
  // P5: panels live in the dock (dockPanels.tsx); a tab request shows that panel wherever it is
  const setTab = (t: Tab) => {
    useP5.getState().set({ tab: t });
    showPanel(t);
  };
  const dockCols = useDockColumns(); // P5
  const [lost, setLost] = useState(0);
  const has3d = useMemo(() => canDraw3d(), []);
  // the camera frames the map once per document, not after every edit
  const bounds = useMemo(() => useEditor.getState().doc!.bounds, [docId]);

  useKeys(replace);
  useAutosave();
  useOutsideChanges(); // P4
  // P4: another page can open a tab ("editor:prefabs")
  const arg = useToolArg();
  useEffect(() => {
    // P5: prefabs are in the Content Browser now
    if (arg === "prefabs") {
      gotoSection("prefab");
      setTab("content");
    } else if (arg === "components") setTab("library");
    else if (arg === "compile" || arg === "checks") setTab(arg);
  }, [arg]);

  return (
    <div className="tools-page editor-page">
      <MenuBar /> {/* P5 */}
      <FrameTimeReadout /> {/* MCP: View > Show frame time */}
      {/* (P5: the old button row (New, Open, Import .map, Save, Save as, Export .map, Recent, Map
          properties, Playtest, Publish, Undo, Redo, the views) is in the one bar now: MenuBar.tsx) */}
      <div className="editor-main" style={dockCols}>
        <Toolbar />
        <DockArea side="left" />
        <div className="tools-stage">
          <ToolOptions />
          <div className="tools-canvas">
            {!has3d ? (
              <div className="tools-overlay">{tr("editor:mapEditor.yourSystemCantShow3d")}</div>
            ) : (
              <SceneBoundary
                key={lost}
                fallback={
                  <div className="tools-overlay">
                    {tr("editor:mapEditor.the3dViewStopped")}
                    <button type="button" className="btn" onClick={() => setLost((n) => n + 1)}>
                      {tr("editor:mapEditor.tryAgain")}
                    </button>
                  </div>
                }
              >
                <EditorScene key={`${docId}-${lost}`} /* P5: views switch inside their panes now */ bounds={bounds} docId={docId} onLost={() => setLost((n) => n + 1)} />
              </SceneBoundary>
            )}
          </div>
          <DockArea side="bottom" />
          <Status />
        </div>
        <DockArea side="right" /> {/* P5: dockable panels (dockPanels.tsx lists them) */}
      </div>
      <Dialogs />
      <ParityDialogs /> {/* 2.0 (editor parity): decals, sky box, texture lights */}
      <BackgroundDialog /> {/* 2.0 (editor extras): pictures behind the flat views */}
      <DockFloats />
      <DockDropZones />
    </div>
  );
}

function Status() {
  const working = useEditor((s) => s.working > 0); // Parity A: only the status line listens
  const tool = useEditor((s) => s.tool);
  const cursor = useEditor((s) => s.cursor);
  const hover = useTools((s) => s.hover);
  const camera = useTools((s) => s.camera);
  const view = useEditor((s) => s.view);
  const stats = useEditor((s) => s.doc?.stats);
  const t = TOOLS.find((x) => x.id === tool);
  // show "Working…" only for edits that take a moment (P5: over 300 ms, with a spinner)
  const [slow, setSlow] = useState(false);
  useEffect(() => {
    if (!working) return setSlow(false);
    const id = setTimeout(() => setSlow(true), 300);
    return () => clearTimeout(id);
  }, [working]);
  const autosaved = useEditor((s) => s.autosavedAt);
  const navPreset = useNavPreset((n) => n.preset); // P5: the hint follows the navigation preset
  const camHint =
    view !== "3d"
      ? tr("editor:mapEditor.dragOnEmptySpace")
      : navPreset === "unreal"
        ? tr("editor:mapEditor.flyHint")
        : navPreset === "hammer"
          ? tr("editor:mapEditor.holdLeftWasdToFly")
          : camera === "fly"
            ? tr("editor:mapEditor.flyWasdToMoveEsc")
            : tr("editor:mapEditor.dragToTurnRightDrag");
  return (
    <div className="tools-status">
      <ClipText className="mono">
        <span className="ed-coords" title={coordsNote()}>
          {cursor
            ? AXES.map((a, i) => (
                <span key={a.id}>
                  <b style={{ color: a.colour }}>{a.id}</b> {cursor[i]}{" "}
                </span>
              ))
            : "–"}
          <span className="muted ed-coords-note">{tr("editor:mapEditor.zUp")}</span>
        </span>
        <SelectionSize /> {/* P5 */}
      </ClipText>
      {/* one line here (editor.css), so the full text shows on hover when the bar is narrow */}
      <span className="tools-hint" title={`${hover?.label ? hover.label : `${t?.label}: ${t?.tip}`} ${camHint}`}>
        {hover?.label ? hover.label : `${t?.label}: ${t?.tip}`} {camHint}
      </span>
      <span>
        {slow ? (
          <span role="status" aria-live="polite"><BusyLabel busy label={tr("editor:mapEditor.working")} /></span>
        ) : (
          // P5: the map's own entities (stats.entities also counts worldspawn, for the game's limit)
          stats && tr(autosaved ? "editor:mapEditor.statsAutosaved" : "editor:mapEditor.stats", { brushes: tr("editor:count.brushes", { count: stats.brushes }), entities: tr("editor:count.entities", { count: stats.point_entities + stats.brush_entities }), time: autosaved })
        )}
      </span>
    </div>
  );
}

/** Every few minutes, unsaved changes go to the autosave file (recovered after a crash). */
function useAutosave() {
  useEffect(() => {
    let failed = false;
    const id = setInterval(async () => {
      const s = useEditor.getState();
      if (!s.doc?.dirty || s.fileBusy) return;
      const r = await api.autosave();
      if (r.saved) {
        failed = false;
        useEditor.setState({ autosavedAt: fmtDate(new Date(), { hour: "2-digit", minute: "2-digit" }) });
      } else if (r.error && !failed) {
        // 1.2: said once (not every few minutes), until an autosave works again
        failed = true;
        s.notify(tr("editor:mapEditor.autosaveFailed", { reason: serverText(r) }), true);
      }
    }, AUTOSAVE_MS);
    return () => clearInterval(id);
  }, []);
}

/** Copy the selection to the clipboard as .map text (also kept here, in case the system clipboard can't be read). */
export async function copySelection(cut = false) {
  const s = useEditor.getState();
  const ids = selectionIds();
  if (!ids.brushes.length && !ids.entities.length) return;
  const r = await api.copySelection(ids.brushes, ids.entities);
  if (r.error) return s.notify(serverText(r), true);
  // r4 U-025: invalid solids go on the clipboard as valid brushes (Triangulate's); one that
  // can't be split is left out, so Cut keeps the originals rather than lose it
  const dropped = r.dropped ?? 0;
  if (cut && dropped) return s.notify(tr("editor:mapEditor.cutKeptInvalid", { count: dropped }), true);
  s.set({ clip: r.text });
  try {
    await navigator.clipboard.writeText(r.text);
  } catch {
    /* the editor keeps its own copy */
  }
  const fixed = r.triangulated ? tr("editor:mapEditor.copiedTriangulated", { count: r.triangulated }) : "";
  if (cut) {
    const d = await s.cmd({ op: "delete", brushes: s.sel.brushes, entities: s.sel.entities });
    if (!d.error) s.select(EMPTY_SEL);
    if (fixed) s.notify(fixed);
  } else {
    const what = r.entities ? tr("editor:mapEditor.brushesAndEntities", { brushes: tr("editor:count.brushes", { count: r.brushes }), entities: tr("editor:count.entities", { count: r.entities }) }) : tr("editor:count.brushes", { count: r.brushes });
    const left = dropped ? tr("editor:mapEditor.copyLeftOutInvalid", { count: dropped }) : "";
    s.notify([tr("editor:mapEditor.copied", { what }), fixed, left].filter(Boolean).join(" "), !!dropped);
  }
}

export async function paste() {
  const s = useEditor.getState();
  let text: string | null = null;
  try {
    text = await navigator.clipboard.readText();
  } catch {
    /* fall back to the editor's own copy */
  }
  if (!text || !text.includes("{")) text = s.clip;
  if (!text) return s.notify(tr("editor:mapEditor.copySomeBrushesOrEntities"), true);
  // (Windows' clipboard gives the copy back with CRLF line ends: still the editor's own copy)
  const lf = (t: string | null) => (t ?? "").replace(/\r\n/g, "\n");
  // pasted back into the map it came from: one grid step over, so it isn't hidden in the original
  const off = lf(text) === lf(s.clip) && s.sel.brushes.length + s.sel.entities.length > 0 ? [s.grid, s.grid, 0] : [0, 0, 0];
  const r = await s.cmd({ op: "paste", text, offset: off });
  if (r.created) {
    const owned = new Set(r.created.entities);
    s.select({ brushes: r.created.brushes.filter((b) => !owned.has(useEditor.getState().brushes.get(b)?.entity ?? -1)), entities: r.created.entities, face: null });
  }
}

/** Keyboard: tools, views, bookmarks, undo/redo, copy/paste, hide, delete, duplicate, nudge, save. */
function useKeys(replace: (w: Pick) => Promise<void>) {
  const replaceRef = useRef(replace);
  replaceRef.current = replace;
  // (live as soon as the editor is on screen, as useShortcuts' are: a layout effect)
  useLayoutEffect(() => {
    // Ctrl+1-9 store a camera here (before the app's own Ctrl/⌘+number section keys)
    const capture = (e: KeyboardEvent) => {
      if (isField(e.target) || useEditor.getState().dialog) return;
      const n = /^Digit([1-9])$/.exec(e.code)?.[1];
      if (n && e.ctrlKey && !e.metaKey && !e.altKey && !e.shiftKey) {
        e.preventDefault();
        e.stopImmediatePropagation();
        const s = useEditor.getState();
        s.set({ bookmark: { n: Number(n), store: true, seq: (s.bookmark?.seq ?? 0) + 1 } });
      }
    };
    const down = (e: KeyboardEvent) => {
      const s = useEditor.getState();
      if (e.key === "Alt") s.set({ alt: true });
      // (a dialog of any kind is open: its keys are its own, even with focus fallen to the page; F-1)
      if (isField(e.target) || s.dialog || sheetOpen()) return;
      const mod = e.ctrlKey || e.metaKey;
      const k = e.key.toLowerCase();
      if (mod && k === "z") {
        e.preventDefault();
        void (e.shiftKey ? s.redo() : s.undo());
        return;
      }
      if (mod && k === "y") {
        e.preventDefault();
        void s.redo();
        return;
      }
      if (mod && k === "s") {
        e.preventDefault();
        void s.file(e.shiftKey ? "saveAs" : "save");
        return;
      }
      if (mod && k === "d") {
        e.preventDefault();
        void duplicate();
        return;
      }
      if (mod && (k === "c" || k === "x")) {
        if (window.getSelection()?.toString()) return;
        e.preventDefault();
        void copySelection(k === "x");
        return;
      }
      if (mod && k === "v") {
        e.preventDefault();
        if (e.shiftKey) s.set({ dialog: "paste" });
        else void paste();
        return;
      }
      if (mod && k === "h") {
        e.preventDefault();
        const ids = selectionIds().brushes;
        if (ids.length) void s.cmd({ op: "hollow", brushes: ids, thickness: s.thickness });
        return;
      }
      if (mod && k === "a") {
        e.preventDefault();
        s.select({ brushes: [...s.brushes.keys()].filter((id) => s.brushes.get(id)?.entity == null && !s.hidden.brushes.has(id)), entities: s.doc?.entities.filter((x) => !s.hidden.entities.has(x.id)).map((x) => x.id) ?? [], face: null });
        return;
      }
      if (mod || e.altKey) return;
      // while flying, WASD moves the camera (the same test as Shortcuts.ts)
      const flying = blenderFly() && (s.view === "3d" || useTools.getState().looking);
      if (e.key === "Escape") {
        if (!flying) {
          if (s.tool === "vertex" && s.verts.length) s.set({ verts: [] });
          else s.select(EMPTY_SEL);
        }
        return;
      }
      if (e.key === "Delete" || e.key === "Backspace") {
        e.preventDefault();
        deleteSelection();
        return;
      }
      const digit = /^Digit([1-9])$/.exec(e.code)?.[1];
      if (digit && e.shiftKey) {
        const view = (["3d", "top", "front", "side"] as ViewId[])[Number(digit) - 1];
        if (view) s.set({ view });
        return;
      }
      if (digit) {
        // go to a stored camera (in the 3D view)
        s.set({ view: "3d", bookmark: { n: Number(digit), store: false, seq: (s.bookmark?.seq ?? 0) + 1 } });
        return;
      }
      if (k === "f" && s.view === "3d" && useNavPreset.getState().preset === "blender") return useTools.getState().setCamera(useTools.getState().camera === "fly" ? "orbit" : "fly");
      if (e.key === "[" || e.key === "]") {
        const grids = [1, 2, 4, 8, 16, 32, 64, 128, 256];
        const i = grids.indexOf(s.grid);
        return s.set({ grid: grids[Math.max(0, Math.min(grids.length - 1, (i < 0 ? 4 : i) + (e.key === "]" ? 1 : -1)))] });
      }
      if (flying) return;
      if (k === "h") return e.shiftKey ? isolateSelection() : hideSelection();
      if (k === "u") return showAll();
      const tool = TOOLS.find((t) => t.key.toLowerCase() === k);
      if (tool && !e.shiftKey) return s.set({ tool: tool.id });
      // arrows nudge one grid step (Page Up/Down: up and down): corners, textures, or what's picked
      const nudge: Record<string, [number, number, number]> = { ArrowLeft: [-1, 0, 0], ArrowRight: [1, 0, 0], ArrowUp: [0, 1, 0], ArrowDown: [0, -1, 0], PageUp: [0, 0, 1], PageDown: [0, 0, -1] };
      const n = nudge[e.key];
      if (!n) return;
      if (s.tool === "vertex" && s.verts.length) {
        e.preventDefault();
        const d = n.map((x) => x * s.grid);
        void s.cmd({ op: "move_vertices", picks: s.verts.map((v) => [v.brush, v.p]), delta: d, invalid: useExtras.getState().allowInvalid }).then((r) => {
          if (!r.error) useEditor.setState({ verts: s.verts.map((v) => ({ brush: v.brush, p: v.p.map((x, i) => x + d[i]) as typeof v.p })) });
        });
        return;
      }
      const faces = facesOf(s.sel);
      if (s.tool === "texture" && faces.length && !n[2]) {
        e.preventDefault();
        void s.cmd({ op: "align", faces: faces.map((f) => [f.brush, f.face]), action: "shift", u: -n[0] * s.grid, v: n[1] * s.grid });
        return;
      }
      const ids = selectionIds();
      if (!ids.brushes.length && !ids.entities.length) return;
      e.preventDefault();
      void s.cmd({ op: "transform", ...ids, translate: n.map((x) => x * s.grid), lock: s.textureLock });
    };
    const up = (e: KeyboardEvent) => {
      if (e.key === "Alt") useEditor.getState().set({ alt: false });
    };
    const blur = () => useEditor.getState().set({ alt: false });
    window.addEventListener("keydown", capture, true);
    window.addEventListener("keydown", down);
    window.addEventListener("keyup", up);
    window.addEventListener("blur", blur);
    return () => {
      window.removeEventListener("keydown", capture, true);
      window.removeEventListener("keydown", down);
      window.removeEventListener("keyup", up);
      window.removeEventListener("blur", blur);
    };
  }, []);
}

