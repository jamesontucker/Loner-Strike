// Skin Studio's server side (tools/weaponskins.rs).
import { get, post } from "../common/api";
import { getModel, type ModelBundle } from "../assets/assetsApi";

export type SkinModel = { slot: "v" | "p" | "w" | "m"; path: string; exists: boolean };
export type SkinWeapon = { id: string; label: string; custom: boolean; base?: string; kind?: "weapon" | "player" | "hands"; team?: "ct" | "t" | "vip"; models: SkinModel[] };
/** A sticker: its picture, its place on the model (model space), size in model units, turn in degrees. */
export type SkinLayer = {
  kind: "image" | "text" | "shape";
  name: string;
  png: string;
  point: [number, number, number];
  normal: [number, number, number];
  angle: number;
  width: number;
  height: number;
  mirror: boolean;
  opacity: number;
  body?: number;
  text?: { text: string; font: "cs" | "stencil" | "tech" | "block"; color: string; outline?: string | null };
  shape?: { shape: "stripe" | "stripes" | "circle" | "star" | "chevron" | "tag"; color: string; color2?: string | null };
};
export type DecalTexture = { index: number; x: number; y: number; w: number; h: number; png: string };
export type SkinServer = { id: string; name: string; remote: boolean; game: string; on: boolean; /** false: a Condition Zero class's skin and a 1.6 server (nobody plays that class there) */ fits?: boolean };
/** `parts`: each texel's part (base64 bytes: 0 none, k = the model's parts[k - 1]; tools/skinparts.rs) */
export type SkinTexture = { index: number; name: string; width: number; height: number; flags: number; masked: boolean; chrome: boolean; png: string; islands: string; parts?: string };
/** A part of a model in plain words (grip, barrel, slide...) and the textures it's on. */
export type SkinPart = { id: string; name: string; textures: number[] };
export type ModelTextures = { path: string; name: string; textures: SkinTexture[]; parts?: SkinPart[] };
export type SavedSkin = { id: string; name: string; weapon: string; created: number; applied: boolean; textures: number; stickers?: number; thumb?: string; earned?: { label?: string } | null };
/** A texture's editable look in the file (tools/weaponskins.rs check_look): its recolors by the
 *  model's part ids, so the skin opens again with them changeable. None in older skins. */
export type SkinFileLook = {
  hue: number;
  saturation: number;
  brightness: number;
  tint?: { color: string; amount: number };
  fills: { part: string; mode: "tint" | "hue" | "color"; color: string; hue: number; amount: number }[];
  picture?: string;
  base?: string;
  baked?: boolean;
};
export type SkinFileTexture = { index: number; name: string; width: number; height: number; masked: boolean; png: string; look?: SkinFileLook };
export type SkinFile = { id?: string; name: string; weapon: string; dither: boolean; created?: number; models: { slot: string; path: string; textures: SkinFileTexture[]; layers?: SkinLayer[] }[]; earned?: { label?: string } | null };

const q = (path: string, current: boolean) => `path=${encodeURIComponent(path)}${current ? "&current=1" : ""}`;
export const skinWeapons = () => get<{ game: string; weapons: SkinWeapon[] }>("/api/tools/skins/weapons");
/** `weapon`: a Weapon Studio weapon's id, so its own model's parts are named like its base's */
export const modelTextures = (path: string, current: boolean, weapon?: string) =>
  get<ModelTextures>(`/api/tools/skins/model?${q(path, current)}${weapon?.startsWith("custom:") ? `&weapon=${encodeURIComponent(weapon)}` : ""}`);
export const skinBundle = (path: string, current: boolean, signal?: AbortSignal): Promise<ModelBundle> => getModel({ folder: "", path }, signal, `/api/tools/skins/bundle?${q(path, current)}`);
export const quantize = (b: { png: string; width: number; height: number; masked: boolean; dither: boolean }) => post<{ png: string; colors: number }>("/api/tools/skins/quantize", b);
export const listSkins = () => get<{ skins: SavedSkin[]; game: string }>("/api/tools/skins/list");
export const getSkin = (id: string) => get<SkinFile & { id: string }>(`/api/tools/skins/get?id=${encodeURIComponent(id)}`);
export const saveSkin = (s: SkinFile) => post<{ ok?: boolean; id?: string; reapplied?: boolean }>("/api/tools/skins/save", s);
export const applySkin = (id: string) => post<{ ok?: boolean; files?: number; skipped?: string[] }>("/api/tools/skins/apply", { id });
export const revertSkin = (b: { id?: string; weapon?: string }) => post<{ ok?: boolean; reverted?: number }>("/api/tools/skins/revert", b);
export const deleteSkin = (id: string) => post<{ ok?: boolean }>("/api/tools/skins/delete", { id });
export const exportSkin = (id: string) => post<{ ok?: boolean; cancelled?: boolean; file?: string }>("/api/tools/skins/export", { id });
export const importSkin = () => post<{ ok?: boolean; cancelled?: boolean; id?: string }>("/api/tools/skins/import");
export const exportTexture = (b: { png: string; width: number; height: number; name: string }) => post<{ ok?: boolean; cancelled?: boolean; file?: string }>("/api/tools/skins/export-texture", b);
export const decals = (b: { path: string; current: boolean; layers: SkinLayer[] }) =>
  post<{ textures: DecalTexture[]; outlines: (number[][] | null)[] }>("/api/tools/skins/decals", b);
export const spot = (path: string, current: boolean, where: string) =>
  get<{ point: [number, number, number]; normal: [number, number, number]; width: number; height: number; angle: number }>(`/api/tools/skins/spot?${q(path, current)}&spot=${where}`);
export const skinServers = (id: string) => get<{ servers: SkinServer[] }>(`/api/tools/skins/servers?id=${encodeURIComponent(id)}`);
export const sendSkin = (b: { id: string; server: string; remove?: boolean }) => post<{ ok?: boolean; removed?: boolean; warning?: string; skipped?: string[] }>("/api/tools/skins/send", b);
