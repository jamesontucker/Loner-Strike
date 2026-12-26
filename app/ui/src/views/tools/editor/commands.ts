// P5: every editor command in one list (id, plain label, menu, keys, what it does), so the
// menu bar, the command palette, the cheat sheet and the shortcut editor all agree. Keys are
// in Shortcuts.ts; the old key handler in MapEditor.tsx still does the keys that aren't here
// (arrows nudge, Esc, 1-9 camera marks, Alt to ignore the grid).

import { goToLeak, loadLeakFile } from "./LeakTools"; // P5
import { useLeak } from "./compileApi"; // P5
import { useTools } from "../../../stores/tools";
import type { Vec3 } from "../viewer/coords";
import { selectionIds } from "./EditorScene";
import { copySelection, paste } from "./MapEditor";
import { deleteSelection, duplicate, hideSelection, isolateSelection, showAll, TOOLS } from "./Panels";
import { frameFlat, LAYOUTS, setLayout, toggleMaximise, usePanes } from "./panes";
import { cmd2, importRmf, useP5, type Ids, type SideTab } from "./p5store";
import { modeFor, setPaneMode, type RenderMode } from "./renderModes";
import { NAV_PRESETS, setNavPreset, stepSpeed, useNav as useNavKeys } from "./navigation";
import { applyDockPreset, DOCK_PRESETS, showPanel, type DockPresetId } from "./dockState";
import { DOCK_PANELS } from "./dockPanels";
import { EMPTY_SEL, selectionBounds, useEditor, type ViewId } from "./store";
import { useNav } from "../../../store";
import { projectMapNameOf } from "./ComponentPanel";
import { startTour } from "./Tour";
import { useBrowser } from "./contentApi";
import { toggleFrameTime } from "./FrameTime"; // MCP: frame-time readout
import { budgetWarnings } from "./BudgetPanel";
import { canPasteTransform, clipNow, copyProps, copyTransform, pasteProps, pasteTransform } from "./inspectClip"; // Inspector Copy / Paste
import { dropToFloor } from "./dropToFloor";
import { parityCommands } from "./ParityPanels"; // 2.0 (editor parity)
import { extrasCommands } from "./extrasCommands"; // 2.0 (editor extras)
import { serverText, tr } from "../../../i18n";
import { getJson } from "../../../api";

// 1.0.1: Brush (Hammer's Tools menu) holds what shapes brushes, so Edit fits a short window
export type Menu = "File" | "Edit" | "Brush" | "View" | "Select" | "Tools" | "Map" | "Help";
/** A menu's name in the current language. */
export const menuName = (m: Menu) => tr(`editor:menuBar.menu.${m.toLowerCase()}`);
export type Command = {
  id: string;
  label: string;
  menu: Menu;
  /** a line under the label in the palette */
  hint?: string;
  run: () => void | Promise<void>;
  /** greyed out when false */
  when?: () => boolean;
  /** what a key press says when `when` is false ("Pick a brush first to hollow it.") */
  needs?: string;
  /** works while flying in the 3D view (else the key goes to the camera) */
  fly?: boolean;
  /** shown in menus after a line */
  sep?: boolean;
  /** not in the menu bar (palette and keys only) */
  hidden?: boolean;
};

// ---- helpers -----------------------------------------------------------------------------

const S = () => useEditor.getState();
const hasSel = () => {
  const s = S().sel;
  return s.brushes.length + s.entities.length > 0;
};
const brushSel = () => selectionIds().brushes.length > 0;

/** Picks these, the way a click would: brushes of brush entities pick the entity. */
export function selectIds(ids: Ids, add = false) {
  const s = S();
  const owner = new Map((s.doc?.brushes ?? []).map((b) => [b.id, b.entity]));
  const ents = new Set(ids.entities);
  const brushes: number[] = [];
  for (const b of ids.brushes) {
    const e = owner.get(b);
    if (e != null) ents.add(e);
    else brushes.push(b);
  }
  const cur = s.sel;
  s.select(add ? { brushes: [...new Set([...cur.brushes, ...brushes])], entities: [...new Set([...cur.entities, ...ents])], face: null } : { brushes, entities: [...ents], face: null });
  const n = brushes.length + ents.size;
  s.notify(n ? tr("editor:commands.pickedThings", { count: n }) : tr("editor:commands.nothingLikeThatFound"));
}

/** Frames what's picked in every view (else the whole map). */
export function frame(all = false) {
  const s = S();
  const b = all ? null : selectionBounds();
  const box = b ?? s.doc?.bounds;
  if (!box) return;
  const [min, max] = box;
  const centre = min.map((x, i) => (x + max[i]) / 2) as Vec3;
  useTools.getState().look(centre, Math.max(64, ...max.map((x, i) => x - min[i])));
  frameFlat(min, max);
}

/** Asks before an action (set by the menu bar to the app's confirm sheet). */
export const askHooks: { ask: (text: string, ok: string) => Promise<boolean> } = { ask: async () => true };

/** Tools > Community's Publish, for the map compiled from this one (P4's, moved here with the one
 *  bar). P5: a limit over 90% (Budget panel) is said first. */
export async function publishMap() {
  const d = S().doc;
  if (!d) return;
  const over = await budgetWarnings();
  if (over.length && !(await askHooks.ask(tr("editor:commands.nearTheEnginesLimitsPlayers", { over: over.join("; ") }), tr("editor:commands.publishAnyway")))) return;
  const map = projectMapNameOf(d);
  // 2.0 (UX audit C): Publish packs the compiled map from the game, so a map that isn't there yet
  // is compiled into the game first (the Compile panel does it, then opens Publish)
  if (!(await inTheGame(map))) {
    if (!(await askHooks.ask(tr("editor:commands.publishNeedsTheGame", { map }), tr("editor:commands.compileAndPublish")))) return;
    openTab("compile");
    const p = useP5.getState();
    p.set({ publishAsked: p.publishAsked + 1 });
    return;
  }
  useNav.getState().go("tools", `community:publish:${map}`);
}

/** Whether the game's maps folder has this map (the app's map list). */
async function inTheGame(map: string): Promise<boolean> {
  try {
    const maps = await getJson<{ name: string }[]>("/api/maps");
    return Array.isArray(maps) && maps.some((m) => m.name.toLowerCase() === map.toLowerCase());
  } catch {
    // (the list didn't answer: Publish itself says what's wrong)
    return true;
  }
}

/** Playtest from anywhere (F5, Map > Playtest, the editor bar): the Compile panel opens and starts it. */
export function playtestNow() {
  openTab("compile");
  const p = useP5.getState();
  p.set({ playtestAsked: p.playtestAsked + 1 });
}

export function openTab(tab: SideTab) {
  useP5.getState().set({ tab });
  showPanel(tab);
}

async function similar(by: Record<string, unknown>) {
  const ids = selectionIds();
  const s = S();
  const faceTex = s.sel.face ? s.brushes.get(s.sel.face.brush)?.faces.find((f) => f.face === s.sel.face!.face)?.texture : null;
  const body = by.by === "texture" && faceTex ? { ...by, textures: [faceTex] } : by;
  const r = await cmd2({ op: "similar", ...ids, similar: body });
  if (r.select) selectIds(r.select);
}

async function touching(inside: boolean) {
  const r = await cmd2({ op: "touching", ...selectionIds(), inside });
  if (r.select) selectIds(r.select, false);
}

/** Copies of what's picked: `offset` grid steps over (0: in place), with new target names. */
/** Duplicates what's picked (and picks the copies). `merge`: a Shift-drag copy's key, so the
 *  move that follows joins it as one "Copy" undo step. */
export async function duplicateWith(offset: Vec3, merge?: string) {
  const ids = selectionIds();
  if (!ids.brushes.length && !ids.entities.length) return;
  const r = await cmd2({ op: "duplicate", ...ids, offset, rename: true, ...(merge ? { merge } : {}) });
  if (r.created) {
    const owned = new Set(r.created.entities);
    const brushes = r.created.brushes.filter((b) => !owned.has(S().brushes.get(b)?.entity ?? -1));
    S().select({ brushes, entities: r.created.entities, face: null });
  }
}

function invert() {
  const s = S();
  const pickedB = new Set(s.sel.brushes);
  const pickedE = new Set(s.sel.entities);
  const { locked } = useP5.getState();
  const brushes = [...s.brushes.values()].filter((b) => b.entity == null && !pickedB.has(b.id) && !s.hidden.brushes.has(b.id) && !locked.brushes.has(b.id)).map((b) => b.id);
  const entities = (s.doc?.entities ?? []).filter((e) => !pickedE.has(e.id) && !s.hidden.entities.has(e.id) && !locked.entities.has(e.id)).map((e) => e.id);
  s.select({ brushes, entities, face: null });
}

function selectAll() {
  const s = S();
  s.select({ brushes: [...s.brushes.keys()].filter((id) => s.brushes.get(id)?.entity == null && !s.hidden.brushes.has(id)), entities: s.doc?.entities.filter((x) => !s.hidden.entities.has(x.id)).map((x) => x.id) ?? [], face: null });
}

export function lockSelection(lock: boolean) {
  const p = useP5.getState();
  const ids = selectionIds();
  const brushes = new Set(p.locked.brushes);
  const entities = new Set(p.locked.entities);
  if (lock) {
    if (!ids.brushes.length && !ids.entities.length) return;
    ids.brushes.forEach((b) => brushes.add(b));
    S().sel.entities.forEach((e) => entities.add(e));
    p.set({ locked: { brushes, entities } });
    S().select(EMPTY_SEL);
    S().notify(tr("editor:commands.lockedItCantBePicked"));
  } else p.set({ locked: { brushes: new Set(), entities: new Set() } });
}

function transformSel(body: Record<string, unknown>) {
  const ids = selectionIds();
  if (!ids.brushes.length && !ids.entities.length) return;
  const b = selectionBounds();
  const pivot = b ? b[0].map((x, i) => (x + b[1][i]) / 2) : undefined;
  void S().cmd({ op: "transform", ...ids, pivot, lock: S().textureLock, ...body });
}
const mirror = (axis: number) => transformSel({ scale: [0, 1, 2].map((i) => (i === axis ? -1 : 1)) });
const turn = (axis: number, degrees: number) => transformSel({ rotate: { axis: [0, 1, 2].map((i) => (i === axis ? 1 : 0)), degrees } });

async function align(axis: number, edge: "min" | "centre" | "max") {
  await cmd2({ op: "align", ...selectionIds(), axis, edge, lock: S().textureLock });
}
async function distribute(axis: number) {
  await cmd2({ op: "distribute", ...selectionIds(), axis, lock: S().textureLock });
}

function setView(v: ViewId) {
  S().set({ view: v });
}

/** File actions that replace the open map ask first when there are unsaved changes (set by the menu bar). */
export const fileHooks: { replace: (what: "new" | "open" | "import" | "other") => void } = { replace: (w) => void (w === "other" ? importOther() : S().file(w)) };

/** Hammer/J.A.C.K. import (tools/editor/workspace.rs); what didn't come over is said. */
export async function importOther() {
  const s = S();
  if (s.fileBusy) return;
  s.set({ fileBusy: tr("editor:store.busy.import") });
  try {
    const r = await importRmf();
    if (r.error) return s.notify(serverText(r), true);
    if (r.cancelled) return;
    await S().load();
    const notes = r.notes ?? [];
    S().notify(notes.length ? tr("editor:commands.importedNotes", { notes: notes.join(" ") }) : tr("editor:commands.importedSaveItToMake"));
  } finally {
    useEditor.setState({ fileBusy: null });
  }
}

function cyclePaneMode() {
  const p = usePanes.getState();
  const order: RenderMode[] = ["textured", "flat", "wire", "texwire", "collision", "bytype", "missing"];
  const cur = modeFor(p.modes?.[p.active], p.views[p.active]);
  setPaneMode(p.active, order[(order.indexOf(cur) + 1) % order.length]);
}

const AX = ["X", "Y", "Z"];


/** Why a command can't run now, for a key press that did nothing (1.0.1). */
export function whyNot(c: Command): string {
  if (c.needs) return c.needs;
  if (c.when === brushSel) return tr("editor:commands.pickBrushFirst");
  return tr("editor:commands.pickFirst");
}

// ---- the list ------------------------------------------------------------------------------

export function commands(): Command[] {
  const s = S();
  const list: Command[] = [
    // File
    { id: "file.new", get label() { return tr("editor:commands.newMap"); }, menu: "File", run: () => fileHooks.replace("new") },
    { id: "file.open", get label() { return tr("editor:commands.openAProject"); }, menu: "File", run: () => fileHooks.replace("open") },
    { id: "file.import", get label() { return tr("editor:commands.importAMap"); }, menu: "File", get hint() { return tr("editor:commands.fromTrenchbroomHammerJA"); }, run: () => fileHooks.replace("import") },
    { id: "file.importOther", get label() { return tr("editor:commands.importAHammerRmf"); }, menu: "File", get hint() { return tr("editor:commands.brushesEntitiesGroupsAndVisgroups"); }, run: () => fileHooks.replace("other") },
    { id: "file.save", get label() { return tr("editor:commands.save"); }, menu: "File", sep: true, run: () => void S().file("save"), fly: true },
    { id: "file.saveAs", get label() { return tr("editor:commands.save2"); }, menu: "File", run: () => void S().file("saveAs"), fly: true },
    { id: "file.export", get label() { return tr("editor:commands.exportAMap"); }, menu: "File", get hint() { return tr("editor:commands.forAnyGoldsrcCompiler"); }, run: () => void S().file("export") },
    { id: "file.project", get label() { return tr("editor:commands.projectFiles"); }, menu: "File", sep: true, get hint() { return tr("editor:commands.theMapsFilesCompileOutput"); }, run: () => openTab("project") },
    { id: "file.props", get label() { return tr("editor:commands.mapProperties"); }, menu: "File", get hint() { return tr("editor:commands.skyWadsSunAndRules"); }, run: () => S().set({ dialog: "props" }) },

    // Edit
    { id: "edit.undo", get label() { return tr("editor:commands.undo"); }, menu: "Edit", hint: s.doc?.undo ? tr("editor:commands.undoWhat", { what: serverText(s.doc, "undo") }) : undefined, when: () => !!S().doc?.undo, get needs() { return tr("editor:commands.nothingToUndo"); }, run: () => void S().undo(), fly: true },
    { id: "edit.redo", get label() { return tr("editor:commands.redo"); }, menu: "Edit", hint: s.doc?.redo ? tr("editor:commands.redoWhat", { what: serverText(s.doc, "redo") }) : undefined, when: () => !!S().doc?.redo, get needs() { return tr("editor:commands.nothingToRedo"); }, run: () => void S().redo(), fly: true },
    { id: "edit.history", get label() { return tr("editor:commands.undoHistory"); }, menu: "Edit", get hint() { return tr("editor:commands.clickAStepToGo"); }, run: () => openTab("history") },
    { id: "edit.cut", get label() { return tr("editor:commands.cut"); }, menu: "Edit", sep: true, when: hasSel, needs: tr("editor:commands.pickSomethingFirst"), run: () => void copySelection(true) },
    { id: "edit.copy", get label() { return tr("editor:commands.copy"); }, menu: "Edit", when: hasSel, needs: tr("editor:commands.pickSomethingFirstToCopy"), run: () => void copySelection(false) },
    { id: "edit.paste", get label() { return tr("editor:commands.paste"); }, menu: "Edit", run: () => void paste() },
    { id: "edit.pasteSpecial", get label() { return tr("editor:commands.pasteSpecial"); }, menu: "Edit", get hint() { return tr("editor:commands.copiesInARowRing"); }, when: hasSel, needs: tr("editor:commands.pasteCopies"), run: () => S().set({ dialog: "paste" }) },
    { id: "edit.duplicate", get label() { return tr("editor:commands.duplicate"); }, menu: "Edit", get hint() { return tr("editor:commands.aCopyOneGridStep"); }, when: hasSel, needs: tr("editor:commands.pickSomethingFirstToDuplicate"), run: () => void duplicateWith([S().grid, S().grid, 0]) },
    { id: "edit.duplicateHere", get label() { return tr("editor:commands.duplicateInPlace"); }, menu: "Edit", get hint() { return tr("editor:commands.aCopyRightOnTop"); }, when: hasSel, needs: tr("editor:commands.pickSomethingFirstToDuplicate"), run: () => void duplicateWith([0, 0, 0]) },
    { id: "edit.duplicateSame", get label() { return tr("editor:commands.duplicateKeepNames"); }, menu: "Edit", hidden: true, get hint() { return tr("editor:commands.aCopyWithTheSame"); }, when: hasSel, needs: tr("editor:commands.pickSomethingFirstToDuplicate"), run: () => void duplicate() },
    { id: "edit.delete", get label() { return tr("editor:commands.delete"); }, menu: "Edit", when: hasSel, needs: tr("editor:commands.pickSomethingFirstToDelete"), run: () => deleteSelection() },
    {
      id: "edit.applyTexture",
      get label() { return tr("editor:commands.applyTheCurrentTexture"); },
      menu: "Edit",
      sep: true,
      get hint() { return tr("editor:commands.toThePickedFaces"); },
      when: () => hasSel() || !!S().sel.face,
      get needs() { return tr("editor:commands.pickABrush"); },
      run: () => {
        const s = S();
        const faces = s.sel.faces?.length ? s.sel.faces : s.sel.face ? [s.sel.face] : [];
        if (faces.length) void s.cmd({ op: "set_texture", faces: faces.map((f) => [f.brush, f.face]), texture: s.texture });
        else void s.cmd({ op: "set_texture", faces: selectionIds().brushes.map((b) => [b, null]), texture: s.texture });
      },
    },
    // Unreal habits (the Inspector's Copy / Paste, End drops to the floor)
    { id: "edit.copyProps", get label() { return tr("editor:commands.copyProperties"); }, menu: "Edit", sep: true, get hint() { return tr("editor:commands.thePickedEntitysKeysNot"); }, when: () => S().sel.entities.length > 0, get needs() { return tr("editor:commands.pickAnEntityFirst"); }, run: () => copyProps() },
    { id: "edit.pasteProps", get label() { return tr("editor:commands.pasteProperties"); }, menu: "Edit", get hint() { return tr("editor:commands.ontoEveryPickedEntityKeys"); }, when: () => S().sel.entities.length > 0 && clipNow()?.kind === "props", get needs() { return tr("editor:commands.copyAnEntitysPropertiesFirst"); }, run: () => void pasteProps() },
    { id: "edit.copyTransform", get label() { return tr("editor:commands.copyTransform"); }, menu: "Edit", get hint() { return tr("editor:commands.locationRotationSizeAndScale"); }, when: hasSel, needs: tr("editor:commands.toCopyItsTransform"), run: () => copyTransform() },
    { id: "edit.pasteTransform", get label() { return tr("editor:commands.pasteTransform"); }, menu: "Edit", get hint() { return tr("editor:commands.ontoWhatsPickedItsMiddle"); }, when: () => canPasteTransform(), get needs() { return tr("editor:commands.copyATransformFirstThen"); }, run: () => void pasteTransform() },
    { id: "edit.dropToFloor", get label() { return tr("editor:commands.dropToTheFloor"); }, menu: "Edit", get hint() { return tr("editor:commands.downOntoTheBrushBelow"); }, when: hasSel, needs: tr("editor:commands.drop"), run: () => void dropToFloor() },
    { id: "edit.find", get label() { return tr("editor:commands.findAndReplace"); }, menu: "Edit", sep: true, get hint() { return tr("editor:commands.texturesClassnamesKeysAndValues"); }, run: () => useP5.getState().set({ dialog: "find" }) },

    // Brush (1.0.1: Hammer's Tools menu; the ids stay edit.* so keys and layouts carry over)
    { id: "edit.transform", get label() { return tr("editor:commands.transform"); }, menu: "Brush", get hint() { return tr("editor:commands.moveTurnOrStretch"); }, when: hasSel, needs: tr("editor:commands.pickSomethingFirstToTransform"), run: () => useP5.getState().set({ dialog: "transform" }) },
    { id: "edit.replaceWith", get label() { return tr("editor:commands.replaceWithEntityOrPrefab"); }, menu: "Brush", get hint() { return tr("editor:commands.swapWhatsPickedForAnother"); }, when: hasSel, needs: tr("editor:commands.replace"), run: () => useP5.getState().set({ dialog: "replaceWith" }) },
    { id: "edit.group", get label() { return tr("editor:commands.group"); }, menu: "Brush", sep: true, when: hasSel, needs: tr("editor:commands.pickSomethingFirstToGroup"), run: () => void S().cmd({ op: "group", name: `Group ${(S().doc?.groups.length ?? 0) + 1}`, brushes: S().sel.brushes, entities: S().sel.entities }) },
    {
      id: "edit.ungroup",
      get label() { return tr("editor:commands.ungroup"); },
      menu: "Brush",
      when: () => ungroupTarget() != null,
      get needs() { return tr("editor:commands.pickSomethingInAGroup"); },
      run: () => {
        const g = ungroupTarget();
        if (g != null) void S().cmd({ op: "ungroup", group: g });
      },
    },
    { id: "edit.tie", get label() { return tr("editor:commands.tieToEntity"); }, menu: "Brush", get hint() { return tr("editor:commands.funcWallPickAnother"); }, when: brushSel, needs: tr("editor:commands.pickABrushFirst"), run: async () => {
      // the new entity is what's picked after (so Move to world works straight away)
      const r = await S().cmd({ op: "tie", brushes: selectionIds().brushes, classname: "func_wall" });
      if (r.created?.entities.length) S().select({ brushes: [], entities: r.created.entities, face: null });
    } },
    {
      id: "edit.toWorld",
      get label() { return tr("editor:commands.moveToWorld"); },
      menu: "Brush",
      get hint() { return tr("editor:commands.brushEntitiesBecomeWorldBrushes"); },
      when: () => S().sel.entities.some((e) => (S().doc?.entities.find((x) => x.id === e)?.brushes.length ?? 0) > 0),
      needs: tr("editor:commands.pickABrushEntity"),
      run: async () => {
        for (const e of S().sel.entities) if (S().doc?.entities.find((x) => x.id === e)?.brushes.length) await S().cmd({ op: "to_world", entity: e });
      },
    },
    { id: "edit.hollow", get label() { return tr("editor:commands.hollow"); }, menu: "Brush", sep: true, when: brushSel, needs: tr("editor:commands.pickABrushFirstToHollow"), run: () => void S().cmd({ op: "hollow", brushes: selectionIds().brushes, thickness: S().thickness }) },
    { id: "edit.carve", get label() { return tr("editor:commands.carve"); }, menu: "Brush", get hint() { return tr("editor:commands.cutThisBrushOut"); }, when: () => selectionIds().brushes.length === 1, get needs() { return tr("editor:commands.pickOneBrushFirstCarve"); }, run: () => void S().cmd({ op: "carve", cutter: selectionIds().brushes[0], targets: [...S().brushes.keys()] }) },
    { id: "edit.merge", get label() { return tr("editor:commands.merge"); }, menu: "Brush", when: () => selectionIds().brushes.length > 1, get needs() { return tr("editor:commands.pickTwoOrMoreBrushes"); }, run: () => void S().cmd({ op: "merge", brushes: selectionIds().brushes }) },
    { id: "edit.snap", get label() { return tr("editor:commands.snapToGrid"); }, menu: "Brush", when: brushSel, needs: tr("editor:commands.snap"), run: () => void S().cmd({ op: "snap", brushes: selectionIds().brushes, grid: S().grid }) },
    ...[0, 1, 2].map((a): Command => ({ id: `edit.mirror${AX[a]}`, label: tr("editor:commands.flipAlong", { axis: AX[a] }), menu: "Brush", sep: a === 0, when: hasSel, needs: tr("editor:commands.flip"), run: () => mirror(a) })),
    ...[0, 1, 2].map((a): Command => ({ id: `edit.turn${AX[a]}`, label: tr("editor:commands.turn90Around", { axis: AX[a] }), menu: "Brush", when: hasSel, needs: tr("editor:commands.turn"), run: () => turn(a, 90) })),
    ...[0, 1, 2].flatMap((a): Command[] =>
      (["min", "centre", "max"] as const).map((edge) => ({
        id: `edit.align${AX[a]}${edge}`,
        label: tr(`editor:commands.lineUp.${edge === "min" ? (a === 2 ? "bottoms" : "lowSides") : edge === "max" ? (a === 2 ? "tops" : "highSides") : "middles"}`, { axis: AX[a] }),
        menu: "Brush",
        hidden: true,
        when: () => selectionIds().brushes.length + S().sel.entities.length > 1,
        get needs() { return tr("editor:commands.pickTwoOrMoreThings"); },
        run: () => void align(a, edge),
      })),
    ),
    ...[0, 1, 2].map((a): Command => ({ id: `edit.distribute${AX[a]}`, label: tr("editor:commands.spreadOutEvenlyAlong", { axis: AX[a] }), menu: "Brush", hidden: true, when: () => selectionIds().brushes.length + S().sel.entities.length > 2, get needs() { return tr("editor:commands.pickThreeOrMoreThings"); }, run: () => void distribute(a) })),

    // Select
    { id: "sel.all", get label() { return tr("editor:commands.selectAll"); }, menu: "Select", run: selectAll },
    { id: "sel.none", get label() { return tr("editor:commands.selectNone"); }, menu: "Select", run: () => S().select(EMPTY_SEL) },
    { id: "sel.invert", get label() { return tr("editor:commands.invertSelection"); }, menu: "Select", run: invert },
    { id: "sel.texture", get label() { return tr("editor:commands.selectSameTexture"); }, menu: "Select", sep: true, get hint() { return tr("editor:commands.everythingWithThePickedBrushs"); }, when: () => hasSel() || !!S().sel.face, get needs() { return tr("editor:commands.pickABrushOrAFace"); }, run: () => void similar({ by: "texture" }) },
    { id: "sel.class", get label() { return tr("editor:commands.selectSameType"); }, menu: "Select", get hint() { return tr("editor:commands.everyEntityOfThePicked"); }, when: hasSel, needs: tr("editor:commands.findOthers"), run: () => void similar({ by: "class" }) },
    {
      id: "sel.value",
      get label() { return tr("editor:commands.selectSameName"); },
      menu: "Select",
      get hint() { return tr("editor:commands.entitiesSharingThePickedOnes"); },
      when: () => S().sel.entities.length > 0,
      get needs() { return tr("editor:commands.pickAnEntityFirstToFind"); },
      run: () => void similar({ by: "value", key: "targetname" }),
    },
    { id: "sel.touching", get label() { return tr("editor:commands.selectTouching"); }, menu: "Select", sep: true, get hint() { return tr("editor:commands.thingsWhoseBoxTouches"); }, when: hasSel, needs: tr("editor:commands.findWhatTouches"), run: () => void touching(false) },
    { id: "sel.inside", get label() { return tr("editor:commands.selectInside"); }, menu: "Select", get hint() { return tr("editor:commands.thingsWhollyInsideTheSelections"); }, when: hasSel, needs: tr("editor:commands.findWhatsInside"), run: () => void touching(true) },
    { id: "sel.goto", get label() { return tr("editor:commands.goToBrushOrEntity"); }, menu: "Select", get hint() { return tr("editor:commands.compilerMessagesEntity3"); }, run: () => useP5.getState().set({ dialog: "goto" }) },
    { id: "sel.hide", get label() { return tr("editor:commands.hide"); }, menu: "Select", sep: true, when: hasSel, needs: tr("editor:commands.pickSomethingFirstToHide"), run: () => hideSelection() },
    { id: "sel.isolate", get label() { return tr("editor:commands.hideEverythingElse"); }, menu: "Select", when: hasSel, needs: tr("editor:commands.toHideEverythingElse"), run: () => isolateSelection() },
    { id: "sel.showAll", get label() { return tr("editor:commands.showEverything"); }, menu: "Select", run: () => showAll() },
    { id: "sel.hideEntities", get label() { return tr("editor:commands.hideAllPointEntities"); }, menu: "Select", get hint() { return tr("editor:commands.spawnsLightsSounds"); }, run: () => hideKind("point") },
    { id: "sel.hideTriggers", get label() { return tr("editor:commands.hideTriggersAndZones"); }, menu: "Select", get hint() { return tr("editor:commands.triggerBuyZonesBombSites"); }, run: () => hideKind("trigger") },
    { id: "sel.hideWorld", get label() { return tr("editor:commands.hideWorldBrushes"); }, menu: "Select", run: () => hideKind("world") },
    { id: "sel.lock", get label() { return tr("editor:commands.lock"); }, menu: "Select", get hint() { return tr("editor:commands.cantBePickedUntilUnlocked"); }, when: hasSel, needs: tr("editor:commands.pickSomethingFirstToLock"), run: () => lockSelection(true) },
    { id: "sel.unlockAll", get label() { return tr("editor:commands.unlockEverything"); }, menu: "Select", when: () => useP5.getState().locked.brushes.size + useP5.getState().locked.entities.size > 0, get needs() { return tr("editor:commands.nothingIsLocked"); }, run: () => lockSelection(false) },
    { id: "sel.groups", get label() { return tr("editor:commands.clicksPickWholeGroups"); }, menu: "Select", sep: true, run: () => S().set({ selectMode: "groups" }) },
    { id: "sel.objects", get label() { return tr("editor:commands.clicksPickSingleObjects"); }, menu: "Select", run: () => S().set({ selectMode: "objects" }) },

    // View
    ...LAYOUTS.map((l, i): Command => ({ id: `view.layout.${l.id}`, label: `Layout: ${l.label}`, menu: "View", hint: l.tip, run: () => setLayout(l.id), fly: true, sep: i === 0 })),
    { id: "view.maximise", get label() { return tr("editor:commands.maximizeThePanePut"); }, menu: "View", when: () => usePanes.getState().layout !== "single", needs: tr("editor:commands.onePaneAlreadyFills"), run: () => toggleMaximise(), fly: true },
    ...(["3d", "top", "front", "side"] as ViewId[]).map((v, i): Command => ({ id: `view.${v}`, get label() { return tr(`editor:commands.view.${v === "3d" ? "v3d" : v}`); }, menu: "View", sep: i === 0, get hint() { return tr("editor:commands.inTheActivePane"); }, run: () => setView(v), fly: true })),
    { id: "view.frame", get label() { return tr("editor:commands.frameSelection"); }, menu: "View", sep: true, when: () => hasSel() || !!S().sel.face, needs: tr("editor:commands.frame"), run: () => frame(false) },
    { id: "view.frameAll", get label() { return tr("editor:commands.frameTheWholeMap"); }, menu: "View", run: () => frame(true) },
    { id: "view.fly", get label() { return tr("editor:commands.flyOrbitCamera"); }, menu: "View", when: () => useNavKeys.getState().preset === "blender", needs: tr("editor:commands.flyCameraIsPart"), run: () => useTools.getState().setCamera(useTools.getState().camera === "fly" ? "orbit" : "fly"), fly: true },
    { id: "view.gridDown", get label() { return tr("editor:commands.smallerGrid"); }, menu: "View", sep: true, run: () => stepGrid(-1), fly: true },
    { id: "view.gridUp", get label() { return tr("editor:commands.biggerGrid"); }, menu: "View", run: () => stepGrid(1), fly: true },
    { id: "view.gridShow", get label() { return tr("editor:commands.showHideTheGrid"); }, menu: "View", run: () => useP5.getState().set({ showGrid: !useP5.getState().showGrid }), fly: true },
    { id: "view.gameView", get label() { return tr("editor:commands.gameViewOnOff"); }, menu: "View", get hint() { return tr("editor:commands.hideTheEditorsHelpersGrid"); }, run: () => useP5.getState().set({ gameView: !useP5.getState().gameView }), fly: true },
    { id: "view.gridSettings", get label() { return tr("editor:commands.gridAndSnapping"); }, menu: "View", get hint() { return tr("editor:commands.gridSizeTurnStepsSnap"); }, run: () => useP5.getState().set({ dialog: "grid" }) },
    { id: "view.texLock", get label() { return tr("editor:commands.textureLockOnOff"); }, menu: "View", run: () => S().set({ textureLock: !S().textureLock }) },
    { id: "view.frameTime", get label() { return tr("editor:commands.showFrameTime"); }, menu: "View", sep: true, get hint() { return tr("editor:commands.framesASecondAndFrame"); }, run: () => toggleFrameTime() }, // MCP
    { id: "view.snap", get label() { return tr("editor:commands.snapToGridOnOff"); }, menu: "View", get hint() { return tr("editor:commands.altStillFlipsItWhile"); }, run: () => S().set({ snapOff: !S().snapOff }), fly: true },
    { id: "view.geoSnap", get label() { return tr("editor:commands.snapToCornersAndEdges"); }, menu: "View", run: () => useP5.getState().set({ geoSnap: !useP5.getState().geoSnap }) },
    ...NAV_PRESETS.map((n, i): Command => ({ id: `view.nav.${n.id}`, label: tr("editor:commands.moveLike", { label: n.label }), menu: "View", sep: i === 0, hint: n.tip, run: () => setNavPreset(n.id), fly: true })),
    { id: "view.speedUp", get label() { return tr("editor:commands.cameraFaster"); }, menu: "View", hidden: true, run: () => stepSpeed(1), fly: true },
    { id: "view.speedDown", get label() { return tr("editor:commands.cameraSlower"); }, menu: "View", hidden: true, run: () => stepSpeed(-1), fly: true },
    { id: "view.models", get label() { return tr("editor:commands.modelsInPlaceOfEntity"); }, menu: "View", get hint() { return tr("editor:commands.hostagesSpawnsWeaponsCyclersDrawn"); }, run: () => useP5.getState().set({ showModels: !useP5.getState().showModels }), fly: true },
    { id: "view.paneMode", get label() { return tr("editor:commands.nextDrawingStyle"); }, menu: "View", get hint() { return tr("editor:commands.texturedFlatWireframeTexturedWire"); }, run: () => cyclePaneMode(), fly: true },
    { id: "view.style.collision", get label() { return tr("editor:commands.drawWhatBlocksWhatCollision"); }, menu: "View", get hint() { return tr("editor:commands.solidGrayClipOrangeNull"); }, run: () => setPaneMode(usePanes.getState().active, "collision") },
    { id: "view.style.bytype", get label() { return tr("editor:commands.drawBrushesByEntityType"); }, menu: "View", get hint() { return tr("editor:commands.worldFuncDetailFuncWall"); }, run: () => setPaneMode(usePanes.getState().active, "bytype") },
    { id: "view.style.missing", get label() { return tr("editor:commands.showMissingTextures"); }, menu: "View", get hint() { return tr("editor:commands.texturesThatCantBeFound"); }, run: () => setPaneMode(usePanes.getState().active, "missing") },

    // View > Panels and layouts
    ...DOCK_PANELS.map((p, i): Command => ({ id: `panel.${p.id}`, label: `Panel: ${p.title}`, menu: "View", sep: i === 0, hint: p.subtitle ? tr("editor:commands.showsItWhereverItsDocked", { subtitle: p.subtitle }) : tr("editor:commands.showItWhereverItsDocked"), run: () => showPanel(p.id) })),
    ...(Object.keys(DOCK_PRESETS) as DockPresetId[]).map((id, i): Command => ({ id: `dock.${id}`, label: tr("editor:commands.panelLayout", { label: DOCK_PRESETS[id].label }), menu: "View", sep: i === 0, hint: DOCK_PRESETS[id].tip, run: () => applyDockPreset(id) })),
    { id: "dock.reset", get label() { return tr("editor:commands.resetThePanelLayout"); }, menu: "View", run: () => applyDockPreset("default") },

    // Tools
    ...TOOLS.map((t, i): Command => ({ id: `tool.${t.id}`, label: `${t.label} tool`, menu: "Tools", hint: t.tip, sep: i === 0 ? false : t.id === "vertex" || t.id === "box", run: () => S().set({ tool: t.id }) })),

    // Map
    { id: "map.props", get label() { return tr("editor:commands.mapProperties"); }, menu: "Map", run: () => S().set({ dialog: "props" }) },
    { id: "map.report", get label() { return tr("editor:commands.entityReport"); }, menu: "Map", run: () => S().set({ dialog: "report" }) },
    { id: "map.info", get label() { return tr("editor:commands.mapInformation"); }, menu: "Map", get hint() { return tr("editor:commands.countsTexturesAndTextureFiles"); }, run: () => useP5.getState().set({ dialog: "info" }) },
    { id: "map.checks", get label() { return tr("editor:commands.checkTheMap"); }, menu: "Map", sep: true, run: () => openTab("checks") },
    { id: "view.content", get label() { return tr("editor:commands.contentBrowser"); }, menu: "View", sep: true, get hint() { return tr("editor:commands.modelsSpritesSoundsTexturesPrefabs"); }, run: () => showPanel("content") },
    { id: "view.contentDrawer", get label() { return tr("editor:commands.contentDrawer"); }, menu: "View", get hint() { return tr("editor:commands.theContentBrowserOver"); }, run: () => useBrowser.getState().set({ drawer: !useBrowser.getState().drawer }), fly: true },
    { id: "view.budget", get label() { return tr("editor:commands.budget"); }, menu: "View", get hint() { return tr("editor:commands.howCloseTheMap"); }, run: () => showPanel("budget") },
    { id: "view.io", label: tr("editor:commands.iOWhatTriggers"), menu: "View", get hint() { return tr("editor:commands.targetsMultiManagersMasters"); }, run: () => showPanel("io") },
    { id: "map.publish", get label() { return tr("editor:commands.publish"); }, menu: "Map", hint: tr("editor:commands.aPackageToShare"), run: publishMap },
    { id: "map.playtest", get label() { return tr("editor:commands.playtest"); }, menu: "Map", get hint() { return tr("editor:commands.compilePut"); }, run: playtestNow },
    { id: "map.tryWithBots", get label() { return tr("insights:menuTryIt"); }, menu: "Map", get hint() { return tr("insights:menuTryItHint"); }, run: () => showPanel("bots") }, // Try it with bots
    { id: "map.timings", get label() { return tr("insights:menuTimings"); }, menu: "Map", get hint() { return tr("insights:menuTimingsHint"); }, run: () => showPanel("timings") }, // Timings
    { id: "map.goToLeak", get label() { return tr("editor:commands.goToLeak"); }, menu: "Map", get hint() { return tr("editor:commands.flyAlongTheLeakLine"); }, when: () => !!useLeak.getState().points, get needs() { return tr("editor:commands.noLeakLineYetCompile"); }, run: () => goToLeak() },
    { id: "map.loadPointfile", get label() { return tr("editor:commands.loadPointfile"); }, menu: "Map", get hint() { return tr("editor:commands.aLeakLineLin"); }, run: () => void loadLeakFile() },
    { id: "map.leakLine", get label() { return tr("editor:commands.showOrHideTheLeak"); }, menu: "Map", when: () => !!useLeak.getState().points, get needs() { return tr("editor:commands.noLeakLineYetCompile"); }, run: () => useLeak.getState().toggle() },
    { id: "map.compile", get label() { return tr("editor:commands.compileAndPlay"); }, menu: "Map", get hint() { return tr("editor:commands.compileWithSdhltShow"); }, run: () => openTab("compile") },
    { id: "map.outline", get label() { return tr("editor:commands.outline"); }, menu: "Map", sep: true, get hint() { return tr("editor:commands.everythingInTheMap"); }, run: () => openTab("outline") },
    { id: "map.textures", get label() { return tr("editor:commands.textures"); }, menu: "Map", run: () => openTab("textures") },
    { id: "map.inspect", get label() { return tr("editor:commands.propertiesOfWhatsPicked"); }, menu: "Map", run: () => openTab("inspect") },
    ...parityCommands(), // 2.0 (editor parity): detail, path chains, sky box, texture lights, decals
    ...extrasCommands(), // 2.0 (editor extras): triangulate, .rmf/.jmf export, backgrounds, animation, portals

    // Help
    { id: "help.palette", get label() { return tr("editor:commands.findACommand"); }, menu: "Help", run: () => useP5.getState().set({ dialog: "palette", paletteText: "" }), fly: true },
    { id: "help.cheats", get label() { return tr("editor:commands.keysCheatSheet"); }, menu: "Help", run: () => useP5.getState().set({ dialog: "cheats" }), fly: true },
    { id: "help.coords", get label() { return tr("editor:commands.coordinatesAndAxes"); }, menu: "Help", get hint() { return tr("editor:commands.zUpXEastY"); }, run: () => useP5.getState().set({ dialog: "coords" }), fly: true },
    { id: "help.terrain", get label() { return tr("editor:terrain.helpMenu"); }, menu: "Help", get hint() { return tr("editor:terrain.helpMenuHint"); }, run: () => useP5.getState().set({ dialog: "terrain" }), fly: true },
    { id: "help.tour", get label() { return tr("editor:commands.firstMapTour"); }, menu: "Help", get hint() { return tr("editor:commands.addCoverALight"); }, run: () => startTour() },
    { id: "help.keys", get label() { return tr("editor:commands.changeKeys"); }, menu: "Help", get hint() { return tr("editor:commands.hammerAndTrenchbroomKeySets"); }, run: () => useP5.getState().set({ dialog: "keys" }) },
  ];
  return list;
}

function ungroupTarget(): number | null {
  const s = S();
  const groups = s.doc?.groups ?? [];
  const pickedGroups = new Set<number>();
  for (const b of s.doc?.brushes ?? []) if (s.sel.brushes.includes(b.id) && b.group != null) pickedGroups.add(b.group);
  for (const e of s.doc?.entities ?? []) if (s.sel.entities.includes(e.id) && e.group != null) pickedGroups.add(e.group);
  const top = [...pickedGroups].map((g) => {
    let cur = g;
    for (let i = 0; i < 32; i++) {
      const p = groups.find((x) => x.id === cur)?.parent;
      if (p == null) break;
      cur = p;
    }
    return cur;
  });
  return top[0] ?? null;
}

/** Hide a whole kind of thing (on top of what's hidden already). */
function hideKind(kind: "point" | "trigger" | "world") {
  const s = S();
  const brushes = new Set(s.hidden.brushes);
  const entities = new Set(s.hidden.entities);
  for (const e of s.doc?.entities ?? []) {
    if (kind === "point" && !e.brushes.length) entities.add(e.id);
    if (kind === "trigger" && e.brushes.length && /^trigger_|^func_(buyzone|bomb_target|hostage_rescue|vip_safetyzone|escapezone)$/.test(e.classname)) entities.add(e.id);
  }
  if (kind === "world") for (const b of s.doc?.brushes ?? []) if (b.entity == null) brushes.add(b.id);
  s.set({ hidden: { brushes, entities } });
}

function stepGrid(d: number) {
  const grids = [1, 2, 4, 8, 16, 32, 64, 128, 256];
  const g = S().grid;
  const i = grids.indexOf(g);
  S().set({ grid: grids[Math.max(0, Math.min(grids.length - 1, (i < 0 ? 4 : i) + d))] });
}
