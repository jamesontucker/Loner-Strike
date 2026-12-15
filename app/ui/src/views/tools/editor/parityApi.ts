// 2.0 (editor parity with Hammer 3.5 and J.A.C.K.): the page side of tools/editor/parity.rs and
// tools/compileprofiles.rs: decals, sky boxes, texture lights, path chains and compile profiles.

import { create } from "zustand";
import { getJsonAt, postJsonAt } from "../../../api";
import type { Vec3 } from "../viewer/coords";
import type { DocChanges, DocState } from "./editorApi";
import { mergeState, useEditor } from "./store";
import { serverText, tr } from "../../../i18n";

type Err = { error?: string };
const E = "/api/tools/editor";
const C = "/api/tools/compile";

async function get<T>(path: string): Promise<T & Err> {
  try {
    return await getJsonAt<T & Err>(path, null);
  } catch {
    return { error: tr("common:errors.unreachable") } as T & Err;
  }
}
async function post<T>(path: string, body: unknown): Promise<T & Err> {
  try {
    return await postJsonAt<T & Err>(path, body, null);
  } catch {
    return { error: tr("common:errors.unreachable") } as T & Err;
  }
}

// ---- decals ---------------------------------------------------------------------------------

export type Decal = { name: string; width: number; height: number };
export const getDecals = () => get<{ decals: Decal[]; wad?: string; noGame?: boolean }>(`${E}/decals`);
export const decalUrl = (name: string) => `${E}/decal/${encodeURIComponent(name.toLowerCase())}.png`;

let decalCache: Promise<Map<string, Decal>> | null = null;
/** The game's decals by lower-case name (read once a session; empty when the game isn't set up). */
export function decalsByName(): Promise<Map<string, Decal>> {
  decalCache ??= getDecals().then((r) => new Map((r.decals ?? []).map((d) => [d.name.toLowerCase(), d])));
  return decalCache;
}

/** The decal the Decal tool places (and the browser's pick). */
export const useDecal = create<{ decal: string; set: (d: string) => void }>((set) => ({
  decal: (() => {
    try {
      return localStorage.getItem("ls.editor.decal") || "{scorch1";
    } catch {
      return "{scorch1";
    }
  })(),
  set: (decal) => {
    try {
      localStorage.setItem("ls.editor.decal", decal);
    } catch {
      /* fine */
    }
    set({ decal });
  },
}));

// ---- the sky box ---------------------------------------------------------------------------

export type Sky = { name: string; from: "game" | "map"; complete: boolean; sides: string[] };
export const SKY_SIDES = ["rt", "bk", "lf", "ft", "up", "dn"] as const;
export const getSkies = () => get<{ skies: Sky[]; current: string; noGame?: boolean }>(`${E}/skies`);
export const skyUrl = (name: string, side: string) => `${E}/sky?name=${encodeURIComponent(name)}&side=${side}`;

/** View > Sky in the 3D view: the map's sky box behind everything (and on sky faces). */
export const useSkyView = create<{ on: boolean; toggle: () => void }>((set, get) => ({
  on: (() => {
    try {
      return localStorage.getItem("ls.editor.skyView") !== "0";
    } catch {
      return true;
    }
  })(),
  toggle: () => {
    const on = !get().on;
    try {
      localStorage.setItem("ls.editor.skyView", on ? "1" : "0");
    } catch {
      /* fine */
    }
    set({ on });
  },
}));

// ---- texture lights ------------------------------------------------------------------------

export type TexLight = { texture: string; value: string; ok?: boolean };
export const getTexLights = () => get<{ entity: number | null; lights: TexLight[]; suggest: string[]; used: number }>(`${E}/texlights`);

// ---- edits ---------------------------------------------------------------------------------

type Ids = { brushes: number[]; entities: number[] };
export type ParityResult = Err & { created?: Ids; reversed?: number; lights?: number; changed?: boolean; docChanged?: boolean; state?: DocState; changes?: DocChanges | null };

/** One edit through the parity route (one undo step), the view brought up to date as cmd2 does. */
export async function parityCmd(body: Record<string, unknown>, opts: { quiet?: boolean } = {}): Promise<ParityResult> {
  const s = useEditor.getState();
  s.set({ working: s.working + 1 });
  try {
    const r = await post<ParityResult>(`${E}/parity`, body);
    if (r.state) mergeState(r.state);
    if (r.error) {
      if (!opts.quiet) s.notify(serverText(r), true);
      return r;
    }
    if (r.changed) await useEditor.getState().syncMeshes();
    if (r.changed || r.docChanged) {
      if (!useEditor.getState().applyChanges(r.changes)) await useEditor.getState().catchUp();
      useEditor.getState().refreshChecks();
    }
    return r;
  } finally {
    useEditor.setState((x) => ({ working: x.working - 1 }));
  }
}

export const placeDecal = (point: Vec3, decal: string) => parityCmd({ op: "place_decal", point, decal });
export const pathEdit = (action: "add_next" | "insert" | "reverse", entity: number, at?: Vec3) => parityCmd({ op: "path", action, entity, ...(at ? { at } : {}) });
export const setTexLights = (lights: [string, string][]) => parityCmd({ op: "set_texlights", lights });

// ---- compile profiles ----------------------------------------------------------------------

export type StageId = "csg" | "bsp" | "vis" | "rad";
export type SwitchArg = { kind: "flag" | "int" | "number" | "choice" | "rgb"; min?: number; max?: number; choices?: string[] };
export type SwitchInfo = { name: string; help: string; arg: SwitchArg };
export type Profile = {
  name: string;
  builtin: boolean;
  note: string;
  stages: { vis: boolean; rad: boolean };
  switches: Record<StageId, string>;
  lines: { stage: StageId; line: string }[];
  error?: string | null;
};
export type Profiles = { compiler: string; profiles: Profile[]; switches: Record<StageId, SwitchInfo[]>; notAllowed: { name: string; why: string }[] };
export const getProfiles = () => get<Profiles>(`${C}/profiles`);
export const checkSwitches = (stage: StageId, text: string) => get<{ ok: boolean; args?: string[]; errors?: string[] }>(`${C}/profiles/check?stage=${stage}&text=${encodeURIComponent(text)}`);
export const saveProfile = (p: { name: string; note?: string; stages: { vis: boolean; rad: boolean }; switches: Record<StageId, string>; replace?: boolean }) => post<{ ok?: boolean; profile?: Profile }>(`${C}/profiles/save`, p);
export const deleteProfile = (name: string) => post<{ ok?: boolean }>(`${C}/profiles/delete`, { name });

/** The profile a compile and a playtest use: per map (by its map name), else the last one picked. */
const PROFILE_KEY = "ls.compile.profile";
export function profileFor(uid: string | null | undefined): string {
  try {
    return (uid && localStorage.getItem(`${PROFILE_KEY}.${uid}`)) || localStorage.getItem(PROFILE_KEY) || "";
  } catch {
    return "";
  }
}
export function keepProfile(uid: string | null | undefined, name: string) {
  try {
    localStorage.setItem(PROFILE_KEY, name);
    if (uid) localStorage.setItem(`${PROFILE_KEY}.${uid}`, name);
  } catch {
    /* fine */
  }
}
