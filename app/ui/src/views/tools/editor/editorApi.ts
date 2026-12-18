// The map editor's server side (tools/editor.rs, TOOLS-PLAN 3.8): one open document held
// by the app with its undo history. The page sends commands and asks for what changed by
// revision; files are only ever picked with the system's dialog.

import { postJsonAt } from "../../../api";
import { readLsmb } from "../viewer/bundle";
import type { Vec3 } from "../viewer/coords";
import { tr } from "../../../i18n";

export type DocState = { docId: number; revision: number; name: string; saved: boolean; dirty: boolean; undo: string | null; redo: string | null; /** 2.0: view settings agents can change too */ view?: ViewPrefs };
/** 2.0 (editor extras): what the views show that agents can change too (the page follows `seq`). */
export type ViewPrefs = { animate: boolean; toggled: boolean; portals: boolean; seq: number };
export type FlatViewId = "top" | "front" | "side";
/** 2.0: a picture behind a flat view (J.A.C.K.'s background image), saved with the project. */
export type Background = { view: FlatViewId; picture: string; scale: number; offset: [number, number]; opacity: number; visible: boolean; name?: string | null; width?: number | null; height?: number | null };

export type DocBrush = { id: number; entity: number | null; group: number | null; min: Vec3; max: Vec3; /** 2.0: an invalid solid (Triangulate makes it valid) */ invalid?: boolean };
export type DocEntity = { id: number; classname: string; keys: [string, string][]; group: number | null; brushes: number[] };
export type DocGroup = { id: number; name: string; parent: number | null; hidden: boolean; locked: boolean; /** a surf ramp (the Ramp tool's) */ ramp?: boolean };
export type Stats = { brushes: number; faces: number; entities: number; point_entities: number; brush_entities: number; textures: number };

export type CordonBox = { min: Vec3; max: Vec3 };
export type Cordon = { boxes: CordonBox[]; on: boolean; seal: "sky" | "black"; keepLights: boolean };
export type VisSet = { name: string; brushes: number[]; entities: number[] };
/** The editor's settings kept in the project (not in the .map). */
export type EditorSettings = { fgd: string | null; visSets: VisSet[]; cordon: Cordon; mapName?: string | null; /** 2.0 */ backgrounds?: Background[] };

export type Doc = DocState & {
  world: { wads: string[]; keys: [string, string][] };
  editor?: EditorSettings;
  brushes: DocBrush[];
  entities: DocEntity[];
  groups: DocGroup[];
  bounds: [Vec3, Vec3];
  stats: Stats;
};

/** Checks: what a deeper check's fix needs (sent back with the fix as is). */
export type FixData = { face?: number; otherBrush?: number; otherFace?: number; to?: Vec3; dist?: number };
export type MoreFix = { fix: string; brush?: number; entity?: number; fixData?: FixData };
export type Issue = {
  level: "info" | "warning" | "error";
  code: string;
  message: string;
  brush?: number;
  entity?: number;
  texture?: string;
  fix?: string;
  /** P5: a mode kit marker or component to place, "<mode>:<id>" */
  place?: string;
  /** Checks: where it is (GoldSrc), the face, the suggested fix, the fix's details and other fixes */
  at?: Vec3;
  face?: number;
  hint?: string;
  fixData?: FixData;
  moreFixes?: MoreFix[];
};
export type Checks = { docId: number; revision: number; issues: Issue[]; stats: Stats; texturesChecked: boolean; /** Checks: the document changed while they ran (asked again) */ stale?: boolean };

export type WadTextures = { name: string; found: boolean; error?: string; textures: { name: string; width: number; height: number }[] };

/** One face of a brush as drawn: a polygon (fan) in the bundle's vertex arrays. */
export type MeshFace = {
  face: number;
  texture: string;
  normal: Vec3;
  start: number;
  count: number;
  /** Valve 220: [u axis x3, u offset, v axis x3, v offset, rotation, u scale, v scale] */
  align?: number[];
};

/** A face's alignment, unpacked. */
export type Align = { u: Vec3; v: Vec3; ou: number; ov: number; rot: number; su: number; sv: number };
export function alignOf(f: MeshFace | undefined): Align | null {
  const a = f?.align;
  if (!a || a.length < 11) return null;
  return { u: [a[0], a[1], a[2]], ou: a[3], v: [a[4], a[5], a[6]], ov: a[7], rot: a[8], su: a[9], sv: a[10] };
}

/** Entity definitions (tools/editor.rs /fgd, from our Counter-Strike FGD). */
export type FgdKey = {
  name: string;
  type: string;
  label: string;
  default?: string;
  help?: string;
  choices?: { value: string; label: string }[];
  flags?: { bit: number; label: string; on: boolean }[];
};
export type Prefab = {
  id: string;
  /** P5: the prefab's permanent id (UUID v4) */
  uid?: string;
  name: string;
  tags: string[];
  author: string;
  description: string;
  builtin: boolean;
  brushes: number;
  entities: number;
  size: Vec3;
  textures: string[];
  wads: string[];
  created: number;
  thumb: string;
};

/** A game mode component in the library (editor/components.json). */
export type ComponentDef = {
  class: string;
  group: string;
  title: string;
  blurb: string;
  visual: "ring" | "box" | "point" | "beam_up" | "link";
  radius_key?: string;
  size_key?: string;
  link_keys?: string[];
  badge_key?: string;
  brush?: boolean;
  colour: [number, number, number];
  needs_nav?: boolean;
};

export type FgdClass = { name: string; kind: "point" | "solid"; description: string; size?: number[]; color?: number[]; keys: FgdKey[]; /** 2.0: the FGD's studio(), sprite(), iconsprite() ("" = the model key) */ studio?: string; sprite?: string; iconsprite?: string };
export type RecentFile = { index: number; name: string; folder: string; project: boolean; found: boolean };
export type Recovery = { found: boolean; name?: string; time?: number; brushes?: number; entities?: number; project?: boolean; /** the autosave of the map still open in the app (left with Leave, not lost) */ open?: boolean };
export type MeshBrush = { id: number; entity: number | null; group: number | null; faces: MeshFace[] };
export type MeshUpdate = { docId: number; revision: number; full: boolean; removed: number[]; brushes: MeshBrush[]; pos: Float32Array; uv: Float32Array };

export type CmdResult = {
  error?: string;
  created?: { brushes: number[]; entities: number[] };
  note?: string | null;
  changed?: boolean;
  docChanged?: boolean;
  label?: string | null;
  state?: DocState;
  /** P5 (perf): what the command changed in the document (null: ask for all of it) */
  changes?: DocChanges | null;
};

/** P5 (perf): the document's changes since revision `from` (a command's answer, or
 *  GET doc?doc=&since=): changed and removed brushes and entities in the document's own shape,
 *  and the small parts whole. */
export type DocChanges = DocState & {
  from: number;
  brushes: DocBrush[];
  removedBrushes: number[];
  entities: DocEntity[];
  removedEntities: number[];
  groups: DocGroup[];
  world: Doc["world"];
  editor?: EditorSettings;
  bounds: [Vec3, Vec3];
  stats: Stats;
  changes?: true;
};


type Err = { error?: string };

/** JSON GET; a failure to arrive reads like any other error. */
async function getJson<T>(path: string): Promise<T & Err> {
  try {
    const r = await fetch(path, { credentials: "same-origin", headers: { "X-Panel": "1" } });
    return (await r.json()) as T & Err;
  } catch {
    return { error: tr("common:errors.unreachable") } as T & Err;
  }
}

async function post<T>(path: string, body: unknown = {}): Promise<T & Err> {
  try {
    return await postJsonAt<T & Err>(path, body, null);
  } catch {
    return { error: tr("common:errors.unreachable") } as T & Err;
  }
}

const E = "/api/tools/editor";

export const getDoc = () => getJson<Doc>(`${E}/doc`);
/** P5 (perf): only what changed since a revision (or the whole document when that's too far back). */
export const getDocSince = (doc: number, since: number) => getJson<Doc | (DocChanges & { changes: true })>(`${E}/doc?doc=${doc}&since=${since}`);
/** P5 (perf): answers when the document moves past `revision` (or after 25 s). */
export const waitState = (doc: number, revision: number, signal?: AbortSignal, view?: number) =>
  fetch(`${E}/state?wait=${revision}&doc=${doc}${view != null ? `&view=${view}` : ""}`, { signal, headers: { "X-Panel": "1" } }).then((r) => r.json() as Promise<DocState & Err>, () => ({ error: "not reached" }) as DocState & Err);
/** Checks: the stretched-texture limits (the Checks panel's settings, kept per computer). */
export const CHECK_LIMITS_KEY = "ls.editor.checkLimits";
export function checkLimits(): { minScale: number; maxScale: number } {
  try {
    const v = JSON.parse(localStorage.getItem(CHECK_LIMITS_KEY) ?? "null");
    if (v && v.minScale > 0 && v.maxScale > 0) return { minScale: Number(v.minScale), maxScale: Number(v.maxScale) };
  } catch {
    /* defaults */
  }
  return { minScale: 0.1, maxScale: 4 };
}
export const getChecks = () => {
  const l = checkLimits();
  return getJson<Checks>(`${E}/checks?minScale=${l.minScale}&maxScale=${l.maxScale}`);
};
export const getTextures = () => getJson<{ wads: WadTextures[]; noGame?: boolean }>(`${E}/textures`);
export const getGameWads = () => getJson<{ wads: { name: string; game: string }[] }>(`${E}/wads`);
export const texUrl = (name: string) => `${E}/tex/${encodeURIComponent(name)}.png`;

export const sendCmd = (body: Record<string, unknown>) => post<CmdResult>(`${E}/cmd`, body);
export const undo = () => post<CmdResult>(`${E}/undo`);
export const redo = () => post<CmdResult>(`${E}/redo`);
export const newMap = () => post<DocState>(`${E}/new`);
export const openProject = () => post<DocState & { cancelled?: boolean }>(`${E}/open`);
export const importMap = () => post<DocState & { cancelled?: boolean }>(`${E}/import-map`);
export const saveProject = (as = false) => post<{ cancelled?: boolean; saved?: boolean; file?: string; state?: DocState }>(`${E}/save`, { as });
/** r4 U-025: `triangulated` invalid solids went as valid brushes, `dropped` couldn't be split and were left out */
export const copySelection = (brushes: number[], entities: number[]) => post<{ text: string; brushes: number; entities: number; triangulated?: number; dropped?: number }>(`${E}/copy`, { brushes, entities });
export const getFgd = () => getJson<{ classes: FgdClass[]; source: string; custom?: { file: string; path: string; error?: string } }>(`${E}/fgd`);
export const getRecent = () => getJson<{ files: RecentFile[] }>(`${E}/recent`);

// 1.0.1: "Remove missing" (the start page, File > Recent). The app keeps a missing file on its
// list (it may be back next time, on a drive that's plugged in again); the editor stops showing
// the ones you removed, and shows one again if it's found.
const HIDDEN_RECENT = "ls.editor.recentHidden";
const recentKey = (f: RecentFile) => `${f.folder}/${f.name}`;
function hiddenRecent(): Set<string> {
  try {
    const v = JSON.parse(localStorage.getItem(HIDDEN_RECENT) ?? "[]");
    return new Set(Array.isArray(v) ? v.filter((x) => typeof x === "string") : []);
  } catch {
    return new Set();
  }
}
/** The recent files, without the missing ones you removed. */
export async function getRecentShown(): Promise<{ files?: RecentFile[]; error?: string }> {
  const r = await getRecent();
  if (r.error || !r.files) return r;
  const hidden = hiddenRecent();
  return { files: r.files.filter((f) => f.found || !hidden.has(recentKey(f))) };
}
/** Takes every missing file off the lists shown; returns what's left. */
export function removeMissingRecent(files: RecentFile[]): RecentFile[] {
  const hidden = hiddenRecent();
  for (const f of files) if (!f.found) hidden.add(recentKey(f));
  try {
    localStorage.setItem(HIDDEN_RECENT, JSON.stringify([...hidden].slice(-60)));
  } catch {
    /* private window */
  }
  return files.filter((f) => f.found);
}
export const openRecent = (index: number) => post<DocState>(`${E}/open-recent`, { index });
export const autosave = () => post<{ saved: boolean }>(`${E}/autosave`);
export const getRecovery = () => getJson<Recovery>(`${E}/recovery`);
export const recover = () => post<DocState>(`${E}/recover`);
export const discardRecovery = () => post<{ discarded: boolean }>(`${E}/discard-recovery`);
export const getState = () => getJson<DocState>(`${E}/state`);
export const saveSettings = (body: { visSets?: VisSet[]; cordon?: Cordon; mapName?: string }) => post<DocState & { editor: EditorSettings }>(`${E}/settings`, body);
export const pickFgd = () => post<DocState & { editor?: EditorSettings; cancelled?: boolean; classes?: number }>(`${E}/fgd/pick`);
export const clearFgd = () => post<DocState & { editor: EditorSettings }>(`${E}/fgd/clear`);
export const soundUrl = (path: string) => `${E}/sound?path=${encodeURIComponent(path)}`;
/** P5: an update of one of your prefabs from the same source, waiting for your yes */
export type PrefabUpdate = { uid: string; id: string; name: string; changes: string[] };
export const getPrefabs = () => getJson<{ prefabs: Prefab[]; folder: string; pending?: PrefabUpdate[] }>(`${E}/prefabs`);
export const settlePrefabUpdate = (uid: string, apply: boolean) => post<{ ok?: boolean; updated?: string; name?: string }>(`${E}/prefabs/update`, { uid, apply });
export const savePrefab = (b: { name: string; tags: string[]; author: string; description: string; brushes: number[]; entities: number[]; thumb?: string | null; /** P5: the id of your prefab this replaces (keeps its uid) */ replace?: string }) =>
  post<{ ok?: boolean; id?: string; name?: string; /** r4 U-025: invalid solids saved as valid brushes */ triangulated?: number; note?: string | null }>(`${E}/prefabs/save`, b);
export const editPrefab = (b: { id: string; name?: string; tags?: string[]; description?: string }) => post<{ ok?: boolean }>(`${E}/prefabs/edit`, b);
export const deletePrefab = (id: string) => post<{ ok?: boolean }>(`${E}/prefabs/delete`, { id });
export const exportPrefab = (id: string) => post<{ ok?: boolean; cancelled?: boolean; file?: string }>(`${E}/prefabs/export`, { id });
export const importPrefab = () => post<{ ok?: boolean; cancelled?: boolean; prefabs?: string[]; wads?: string[]; skipped?: string[]; waiting?: string[]; copies?: string[]; /** 2.0: what changed on the way in */ notes?: string[] }>(`${E}/prefabs/import`);
export const getComponents = () => getJson<{ groups: string[]; components: ComponentDef[] }>(`${E}/components`);
export const getPackPreview = (map: string) => getJson<{ text: string; count: number; skipped: string[] }>(`${E}/components/pack?map=${encodeURIComponent(map)}`);
export const savePack = (map: string, mode?: string) => post<{ ok?: boolean; count?: number; file?: string; skipped?: string[] }>(`${E}/components/save-pack`, { map, mode: mode || undefined });
export const loadPack = (map: string, mode?: string) => post<DocState & { count?: number; bad?: string[]; file?: string }>(`${E}/components/load-pack`, { map, mode: mode || undefined });
export const exportMap = () => post<{ cancelled?: boolean; exported?: boolean; file?: string }>(`${E}/export-map`);

/** The brush meshes that changed since a revision (all of them without one). */
export async function getMeshes(docId: number | null, since: number | null): Promise<MeshUpdate> {
  const q = new URLSearchParams();
  if (docId != null) q.set("doc", String(docId));
  if (since != null) q.set("since", String(since));
  let r: Response;
  try {
    r = await fetch(`${E}/meshes?${q}`, { credentials: "same-origin", headers: { "X-Panel": "1" } });
  } catch {
    throw new Error(tr("common:errors.unreachable"));
  }
  if (!r.ok) {
    let msg = tr("editor:editorApi.shapesUnreadable");
    try {
      msg = String((await r.json()).error ?? msg);
    } catch {
      /* keep the plain words */
    }
    throw new Error(msg);
  }
  const b = readLsmb(await r.arrayBuffer(), tr("editor:editorApi.shapesUnreadableReply"));
  const h = b.header as Partial<MeshUpdate>;
  return {
    docId: Number(h.docId),
    revision: Number(h.revision),
    full: !!h.full,
    removed: Array.isArray(h.removed) ? h.removed : [],
    brushes: Array.isArray(h.brushes) ? h.brushes : [],
    pos: (b.get("pos") as Float32Array | null) ?? new Float32Array(),
    uv: (b.get("uv") as Float32Array | null) ?? new Float32Array(),
  };
}

// ---- 2.0 (editor extras): backgrounds, portals, view settings, animated textures, export ----

export type PortalsReply = { loaded: boolean; shown?: boolean; file?: string; from?: "compile" | "file"; map?: string; leafs?: number; count?: number; portals?: number[][]; cancelled?: boolean };
export const backgroundUrl = (key: string) => `${E}/background/${encodeURIComponent(key)}`;
export type BackgroundReply = { changed?: boolean; backgrounds?: Background[]; state?: DocState; cancelled?: boolean };
export const setBackground = (body: { view: FlatViewId; action: "load" | "set" | "remove"; scale?: number; offset?: [number, number]; opacity?: number; visible?: boolean }) => post<BackgroundReply>(`${E}/background`, body);
/** The biggest picture file the app takes (MAX_PICTURE_FILE). */
export const MAX_PICTURE_BYTES = 32 << 20;
/** U-003: a picture file sent as it is (no base64: a 20 MB photo is 20 MB), one undo step. */
export async function uploadBackground(view: FlatViewId, file: Blob, name: string): Promise<BackgroundReply & Err> {
  try {
    const r = await fetch(`${E}/background-upload?view=${encodeURIComponent(view)}&name=${encodeURIComponent(name)}`, {
      method: "POST",
      credentials: "same-origin",
      headers: { "Content-Type": "application/octet-stream", "X-Panel": "1" },
      body: file,
    });
    return (await r.json()) as BackgroundReply & Err;
  } catch {
    return { error: tr("common:errors.unreachable") };
  }
}
export const getPortals = () => getJson<PortalsReply>(`${E}/portals`);
export const loadPortals = () => post<PortalsReply>(`${E}/portals/load`);
export const clearPortals = () => post<PortalsReply>(`${E}/portals/clear`);
export const getView = () => getJson<ViewPrefs>(`${E}/view`);
export const setView = (v: Partial<Omit<ViewPrefs, "seq">>) => post<ViewPrefs>(`${E}/view`, v);
export const exportOther = (format: "rmf" | "jmf") => post<{ cancelled?: boolean; exported?: boolean; file?: string; notes?: string[] }>(`${E}/export-other`, { format });
