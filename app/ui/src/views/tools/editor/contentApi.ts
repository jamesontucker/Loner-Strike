// P5: the Content Browser's data (tools/editor/browser.rs): models, sprites and sounds with where
// they came from, sprite pictures, sound facts; Favorites and Recent (this computer only); the
// browser's selection (for the entity form's "Use selected" and "Show in Content Browser"); and
// the credits and permission of an asset from T's credits data (docs/notes/Assets.md 2.3, route
// agreed in docs/notes/P5.md), shown as "not checked yet" until that route is there.

import { soundOptions } from "../common/SoundOptions";
import { create } from "zustand";
import { tr } from "../../../i18n";

export type AssetKind = "model" | "sprite" | "sound";
export type AssetSource = "game" | "downloaded" | "community" | "mine" | "other";
export type AssetItem = {
  kind: AssetKind;
  folder: string;
  path: string;
  name: string;
  size: number;
  source: AssetSource;
  page: { key: string; name: string; url: string; author: string } | null;
};
export type DownloadGroup = { key: string; name: string; url: string; count: number };
export type AssetList = { items: AssetItem[]; downloads: DownloadGroup[]; capped?: boolean; game: boolean; error?: string };

const E = "/api/tools/editor/content";
const q = (a: { folder: string; path: string }) => `folder=${encodeURIComponent(a.folder)}&path=${encodeURIComponent(a.path)}`;

const lists = new Map<AssetKind, Promise<AssetList>>();
/** Every asset of a kind (fetched once; `fresh` asks again, after a download or a copy). */
export function assetList(kind: AssetKind, fresh = false): Promise<AssetList> {
  if (fresh) lists.delete(kind);
  let p = lists.get(kind);
  if (!p) {
    p = fetch(`${E}/list?kind=${kind}`, { headers: { "X-Panel": "1" } })
      .then((r) => r.json() as Promise<AssetList>)
      .catch(() => ({ items: [], downloads: [], game: false, get error() { return tr("editor:contentApi.theListCouldntBeRead"); } }) as AssetList);
    lists.set(kind, p);
    void p.then((r) => r.error && lists.delete(kind));
  }
  return p;
}

export const spriteUrl = (a: { folder: string; path: string }, frame = 0) => `${E}/sprite.png?${q(a)}&frame=${frame}`;
export type SpriteInfo = { frames: number; width: number; height: number; format: string; orientation: string; size: number; error?: string };
export const spriteInfo = (a: { folder: string; path: string }) => fetch(`${E}/sprite/info?${q(a)}`, { headers: { "X-Panel": "1" } }).then((r) => r.json() as Promise<SpriteInfo>);
export type SoundInfo = { format: string; rate?: number; bits?: number; channels?: number; seconds?: number; loops?: boolean; warn?: string | null; warnings?: string[]; note?: string; size?: number; error?: string };
export const soundInfo = (a: { folder: string; path: string }) => fetch(`${E}/sound/info?${q(a)}`, { headers: { "X-Panel": "1" } }).then((r) => r.json() as Promise<SoundInfo>);
/** The editor's sound route plays the first one the game would find (the list's own). */
export const soundPlayUrl = (path: string) => `/api/tools/editor/sound?path=${encodeURIComponent(path)}`;

// ---- Import and Export (Parity A) ----------------------------------------------------------------

export type ImportSummary = {
  imported?: { name: string; path: string; converted?: string }[];
  renamed?: { from: string; to: string }[];
  taken?: { name: string; path: string; suggest: string }[];
  refused?: { name: string; why: string }[];
  message?: string;
  /** the message's sentences, each with its key (notes_keys): shown translated */
  notes?: string[];
  needProject?: boolean;
  error?: string;
};
const postJson = <T,>(url: string, body: unknown) =>
  fetch(url, { method: "POST", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify(body) })
    .then((r) => r.json() as Promise<T>)
    .catch(() => ({ get error() { return tr("editor:contentApi.couldntReachTheAppTry"); } }) as T);
// (sounds go with how to convert them: tools/soundconv.rs)
export const importFiles = (files: { name: string; data: string; rename?: boolean }[]) => postJson<ImportSummary>(`${E}/import`, { files, sound: soundOptions() });
export const showInFolder = (a: { folder: string; path: string }) => postJson<{ ok?: boolean; error?: string }>(`${E}/reveal`, { folder: a.folder, path: a.path });
export const exportAsset = (a: { folder: string; path: string }) => postJson<{ ok?: boolean; files?: string[]; folder?: string; cancelled?: boolean; error?: string }>(`${E}/export`, { folder: a.folder, path: a.path });
/** A dropped or picked file's bytes as base64 (for the import route). */
export function fileData(f: File): Promise<string> {
  return new Promise((ok, fail) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result).replace(/^data:[^,]*,/, ""));
    r.onerror = () => fail(r.error);
    r.readAsDataURL(f);
  });
}
export const IMPORT_TYPES = ".mdl,.spr,.wav,.mp3,.ogg,.flac,.wad";

// ---- credits and permission (T's data) --------------------------------------------------------

export type Verdict = "ok" | "ask" | "no" | "stock" | "unknown";
export type Credits = {
  source: "stock" | "gamebanana" | "community" | "mine" | "manual" | "unknown";
  page?: { url: string; name: string } | null;
  submitter?: { id?: number; name: string } | null;
  authors?: { group?: string; name: string; role?: string; url?: string }[];
  verdict: Verdict;
  why?: string;
  licence?: string;
  ported?: boolean;
};
const credits = new Map<string, Promise<Credits | null>>();
/** null: the credits data isn't there yet (T's route not in this build) or can't be read. */
export function assetCredits(a: { folder: string; path: string }): Promise<Credits | null> {
  const k = `${a.folder}/${a.path}`;
  let p = credits.get(k);
  if (!p) {
    p = fetch(`/api/tools/credits/asset?${q(a)}`, { headers: { "X-Panel": "1" } })
      .then(async (r) => (r.ok ? ((await r.json()) as Credits & { error?: string }) : null))
      .then((c) => (c && !("error" in c && c.error) && c.verdict ? c : null))
      .catch(() => null);
    credits.set(k, p);
  }
  return p;
}

/** The badge words for a verdict. */
export function verdictBadge(v: Verdict | null | undefined): { label: string; tone: "ok" | "ask" | "no" | "muted"; tip: string } {
  switch (v) {
    case "ok":
      return { get label() { return tr("editor:contentApi.okToShare"); }, tone: "ok", get tip() { return tr("editor:contentApi.itsPageLetsYouUse"); } };
    case "ask":
      return { get label() { return tr("editor:contentApi.askTheAuthor"); }, tone: "ask", get tip() { return tr("editor:contentApi.itsPageSaysToAsk"); } };
    case "no":
      return { get label() { return tr("editor:contentApi.notAllowed"); }, tone: "no", get tip() { return tr("editor:contentApi.itsPageSaysNo"); } };
    case "stock":
      return { get label() { return tr("editor:contentApi.gamesOwn"); }, tone: "muted", get tip() { return tr("editor:contentApi.everyPlayer"); } };
    default:
      return { get label() { return tr("editor:contentApi.notCheckedYet"); }, tone: "muted", get tip() { return tr("editor:contentApi.whereItCame"); } };
  }
}

// ---- Favorites, Recent, the selection ----------------------------------------------------------

const FAV = "ls.editor.content.favorites";
const REC = "ls.editor.content.recent";
const read = (k: string): string[] => {
  try {
    const v = JSON.parse(localStorage.getItem(k) ?? "[]");
    return Array.isArray(v) ? v.filter((x) => typeof x === "string").slice(0, 200) : [];
  } catch {
    return [];
  }
};
const write = (k: string, v: string[]) => {
  try {
    localStorage.setItem(k, JSON.stringify(v));
  } catch {
    /* private window */
  }
};
export const assetKey = (a: { kind: string; path: string }) => `${a.kind}:${a.path.toLowerCase()}`;

type BrowserState = {
  favorites: string[];
  recent: string[];
  /** what's picked in the browser (the entity form's "Use selected") */
  selected: AssetItem | null;
  /** asked to show this one (the entity form's "Show in Content Browser") */
  reveal: { kind: AssetKind; path: string; n: number } | null;
  drawer: boolean;
  /** asked to open a section ("prefab" from another page's "editor:prefabs") */
  goto: { section: string; n: number } | null;
  set: (p: Partial<BrowserState>) => void;
};
export const useBrowser = create<BrowserState>((set) => ({ favorites: read(FAV), recent: read(REC), selected: null, reveal: null, drawer: false, goto: null, set }));

/** Opens a section of the browser (models, sprites, sounds, texture, prefab, gamebanana). */
export function gotoSection(section: string) {
  const s = useBrowser.getState();
  try {
    localStorage.setItem("ls.editor.content.section", section);
  } catch {
    /* private window */
  }
  s.set({ goto: { section, n: (s.goto?.n ?? 0) + 1 } });
}

export function toggleFavorite(a: AssetItem) {
  const s = useBrowser.getState();
  const k = assetKey(a);
  const favorites = s.favorites.includes(k) ? s.favorites.filter((x) => x !== k) : [k, ...s.favorites];
  write(FAV, favorites);
  s.set({ favorites });
}

/** Marks an asset as just used (placed, chosen for a key). */
export function used(a: { kind: string; path: string }) {
  const s = useBrowser.getState();
  const k = assetKey(a);
  const recent = [k, ...s.recent.filter((x) => x !== k)].slice(0, 40);
  write(REC, recent);
  s.set({ recent });
}

/** Parity A: after a move or rename, favorites and recent follow the file; after a delete, it leaves them. */
export function movedAsset(kind: string, from: string, to: string | null) {
  const s = useBrowser.getState();
  const old = assetKey({ kind, path: from });
  const next = to ? assetKey({ kind, path: to }) : null;
  const swap = (list: string[]) => list.flatMap((k) => (k === old ? (next ? [next] : []) : [k]));
  const favorites = swap(s.favorites);
  const recent = swap(s.recent);
  write(FAV, favorites);
  write(REC, recent);
  s.set({ favorites, recent, selected: s.selected && assetKey(s.selected) === old ? null : s.selected });
}

// ---- your own files (Parity A): folders, move, rename, delete, Copy to Mine --------------------

export type Folders = { model?: string[]; sprite?: string[]; sound?: string[] };
export const getFolders = () =>
  fetch(`${E}/folders`, { headers: { "X-Panel": "1" } })
    .then((r) => r.json() as Promise<{ folders: Folders; project: boolean }>)
    .catch(() => ({ folders: {}, project: false }));
export const newFolder = (kind: string, path: string) => postJson<{ ok?: boolean; path?: string; folders?: Folders; error?: string }>(`${E}/folder`, { kind, path });
export const moveFile = (from: string, to: string) => postJson<{ ok?: boolean; path?: string; references?: number; others?: string; moved?: { from: string; to: string }[]; error?: string }>(`${E}/move`, { from, to });
export const deleteFile = (path: string, confirm = false) => postJson<{ ok?: boolean; uses?: number; ask?: string; deleted?: string[]; error?: string }>(`${E}/delete`, { path, confirm });
export const copyToMine = (a: { folder: string; path: string }) => postJson<ImportSummary & { source?: string }>(`${E}/copy-to-mine`, { folder: a.folder, path: a.path });
export const MINE_MIME = "application/x-ls-mine-file";

/** The kind an entity key's value names (by its FGD type, or its file type). */
export function kindOfKey(value: string, fgdType?: string): AssetKind | null {
  const v = value.trim().toLowerCase();
  if (fgdType === "studio" || v.endsWith(".mdl")) return "model";
  if (fgdType === "sprite" || v.endsWith(".spr")) return "sprite";
  if (fgdType === "sound" || v.endsWith(".wav") || v.endsWith(".mp3")) return "sound";
  return null;
}

/** The value an entity key takes for an asset (sounds without "sound/"). */
export const keyValue = (a: { kind: string; path: string }) => (a.kind === "sound" ? a.path.replace(/^sound\//i, "") : a.path);

/** Does this key value name this asset? */
export function sameAsset(value: string, a: { kind: string; path: string }) {
  const v = value.trim().replace(/\\/g, "/").replace(/^[*#!]/, "").toLowerCase();
  const p = a.path.toLowerCase();
  return v === p || (a.kind === "sound" && `sound/${v}` === p);
}

/** Opens the browser on this asset (its panel, the right section, scrolled to it). */
export function revealAsset(kind: AssetKind, path: string) {
  const s = useBrowser.getState();
  s.set({ reveal: { kind, path, n: (s.reveal?.n ?? 0) + 1 } });
}
