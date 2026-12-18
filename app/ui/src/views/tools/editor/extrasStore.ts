// 2.0 editor extras (J.A.C.K. and Hammer features): the view settings agents can change too
// (texture animation, the toggled +A set, portals), the compiled map's portals, background
// pictures behind the flat views, Triangulate for invalid solids and .rmf/.jmf export.
// Everything that changes the map goes through the app (undoable); view settings live in the
// app too, so an AI agent's change shows here at once (the state watcher follows `view.seq`).

import { create } from "zustand";
import * as api from "./editorApi";
import { useLeak } from "./compileApi";
import type { Background, EditorSettings, FlatViewId, PortalsReply, ViewPrefs } from "./editorApi";
import { useEditor } from "./store";
import { serverList, serverText, tr } from "../../../i18n";

const ALLOW_KEY = "ls.editor.allowInvalid";

function loadAllow(): boolean {
  try {
    return localStorage.getItem(ALLOW_KEY) === "1";
  } catch {
    return false;
  }
}

type ExtrasState = {
  view: ViewPrefs;
  /** the Vertex tool: a move that bends a face or dents the brush is done anyway (J.A.C.K.'s way) */
  allowInvalid: boolean;
  portals: PortalsReply | null;
  /** the portal file is being read */
  portalsBusy: boolean;
  /** the Background pictures dialog is open */
  bgOpen: boolean;
  set: (p: Partial<Omit<ExtrasState, "set">>) => void;
};

export const useExtras = create<ExtrasState>((set) => ({
  view: { animate: true, toggled: false, portals: true, seq: -1 },
  allowInvalid: loadAllow(),
  portals: null,
  portalsBusy: false,
  bgOpen: false,
  set: (p) => set(p),
}));

export function setAllowInvalid(on: boolean) {
  useExtras.getState().set({ allowInvalid: on });
  try {
    localStorage.setItem(ALLOW_KEY, on ? "1" : "0");
  } catch {
    /* not kept */
  }
}

/** The view settings from the app (its state, or a change made here). */
function applyView(v: ViewPrefs | undefined) {
  if (!v) return;
  const before = useExtras.getState().view;
  if (before.seq === v.seq && before.animate === v.animate && before.toggled === v.toggled && before.portals === v.portals) return;
  useExtras.getState().set({ view: v });
  // portals switched on (by an agent, or a compile): fetch them when they aren't here yet
  if (v.portals && !useExtras.getState().portals) void refreshPortals();
}

// the document's state carries the view settings: follow them
useEditor.subscribe((s, prev) => {
  const v = (s.doc as { view?: ViewPrefs } | null)?.view;
  if (v && v !== (prev.doc as { view?: ViewPrefs } | null)?.view) applyView(v);
  // U-026: another map opened (New, Open, Recover…): the portals and the leak line are the last
  // compile's of one map, so they're asked for again (the app answers for the open map only)
  const id = s.doc?.docId;
  if (id != null && id !== prev.doc?.docId) {
    useExtras.getState().set({ portals: null });
    if (useExtras.getState().view.portals) void refreshPortals();
    void useLeak.getState().refresh();
  }
});

/** Changes a view setting (in the app, so agents and other windows see it too). */
export async function setViewPref(p: Partial<Omit<ViewPrefs, "seq">>) {
  // (shown at once; the app's answer settles it)
  const cur = useExtras.getState().view;
  useExtras.getState().set({ view: { ...cur, ...p } });
  const r = await api.setView(p);
  if (r.error) {
    useExtras.getState().set({ view: cur });
    return useEditor.getState().notify(serverText(r), true);
  }
  useExtras.getState().set({ view: r });
  if (r.portals && !useExtras.getState().portals?.loaded) void refreshPortals();
}

// ---- portals -----------------------------------------------------------------------------------

export async function refreshPortals() {
  const r = await api.getPortals();
  if (!r.error) useExtras.getState().set({ portals: r });
  return r;
}

/** Loads a portal file (.prt) picked in the file dialog. */
export async function loadPortalFile() {
  useExtras.getState().set({ portalsBusy: true });
  try {
    const r = await api.loadPortals();
    if (r.error) return useEditor.getState().notify(serverText(r), true);
    if (r.cancelled) return;
    useExtras.getState().set({ portals: r, view: { ...useExtras.getState().view, portals: true } });
    useEditor.getState().notify(tr("editor:extras.portalsLoaded", { count: r.count ?? 0, leafs: r.leafs ?? 0, file: r.file ?? "" }));
  } finally {
    useExtras.getState().set({ portalsBusy: false });
  }
}

export async function clearPortalFile() {
  const r = await api.clearPortals();
  if (r.error) return useEditor.getState().notify(serverText(r), true);
  useExtras.getState().set({ portals: { loaded: false } });
}

// ---- triangulate ---------------------------------------------------------------------------------

/** The picked brushes that are invalid solids (the Vertex tool's picked corners' brushes too). */
export function pickedInvalid(): number[] {
  const s = useEditor.getState();
  const ids = new Set<number>([...s.sel.brushes, ...s.verts.map((v) => v.brush)]);
  return (s.doc?.brushes ?? []).filter((b) => b.invalid && ids.has(b.id)).map((b) => b.id);
}

/** Every invalid solid in the map. */
export function allInvalid(): number[] {
  return (useEditor.getState().doc?.brushes ?? []).filter((b) => b.invalid).map((b) => b.id);
}

/** Triangulate: invalid solids split into valid convex brushes (one undo step). */
export async function triangulate(ids: number[]) {
  if (!ids.length) return useEditor.getState().notify(tr("editor:extras.noInvalidPicked"), true);
  const r = await useEditor.getState().cmd({ op: "triangulate", brushes: ids });
  if (!r.error) useEditor.getState().set({ verts: [] });
  return r;
}

// ---- background pictures ------------------------------------------------------------------------

export const backgroundOf = (view: FlatViewId): Background | null => (useEditor.getState().doc?.editor?.backgrounds ?? []).find((b) => b.view === view) ?? null;

/** One background change, undoable; the document is brought up to date with it. A picture
 *  (`file`) goes to the app as the file itself (U-003). */
export async function editBackground(body: Parameters<typeof api.setBackground>[0], file?: File) {
  const r = file ? await api.uploadBackground(body.view, file, file.name) : await api.setBackground(body);
  if (r.error) {
    useEditor.getState().notify(serverText(r), true);
    return r;
  }
  if (r.cancelled) return r;
  const d = useEditor.getState().doc;
  if (d && r.backgrounds) useEditor.setState({ doc: { ...d, ...(r.state ?? {}), editor: { ...(d.editor as EditorSettings), backgrounds: r.backgrounds } } });
  return r;
}

// ---- .rmf / .jmf export -------------------------------------------------------------------------

export async function exportOther(format: "rmf" | "jmf") {
  const s = useEditor.getState();
  if (s.fileBusy) return s.notify(tr("editor:extras.waitForTheFile"), true);
  s.set({ fileBusy: format === "rmf" ? tr("editor:extras.exportingRmf") : tr("editor:extras.exportingJmf") });
  try {
    const r = await api.exportOther(format);
    if (r.error) return s.notify(serverText(r), true);
    if (r.cancelled) return;
    const notes = serverList(r, "notes");
    s.notify(tr("editor:extras.exported", { file: r.file ?? "" }) + (notes.length ? ` ${notes.join(" ")}` : ""), notes.length > 0);
  } finally {
    useEditor.getState().set({ fileBusy: null });
  }
}

if (import.meta.env.DEV) (window as unknown as { __lsExtras?: typeof useExtras }).__lsExtras = useExtras;
