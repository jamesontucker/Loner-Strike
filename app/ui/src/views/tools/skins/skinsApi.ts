// Skin Studio's server side (tools/weaponskins.rs).
import { get, post } from "../common/api";
import { getModel, type ModelBundle } from "../assets/assetsApi";

export type SkinModel = { slot: "v" | "p" | "w"; path: string; exists: boolean };
export type SkinWeapon = { id: string; label: string; custom: boolean; base?: string; models: SkinModel[] };
export type SkinTexture = { index: number; name: string; width: number; height: number; flags: number; masked: boolean; chrome: boolean; png: string; islands: string };
export type ModelTextures = { path: string; name: string; textures: SkinTexture[] };
export type SavedSkin = { id: string; name: string; weapon: string; created: number; applied: boolean; textures: number; thumb?: string };
export type SkinFileTexture = { index: number; name: string; width: number; height: number; masked: boolean; png: string };
export type SkinFile = { id?: string; name: string; weapon: string; dither: boolean; created?: number; models: { slot: string; path: string; textures: SkinFileTexture[] }[] };

const q = (path: string, current: boolean) => `path=${encodeURIComponent(path)}${current ? "&current=1" : ""}`;
export const skinWeapons = () => get<{ game: string; weapons: SkinWeapon[] }>("/api/tools/skins/weapons");
export const modelTextures = (path: string, current: boolean) => get<ModelTextures>(`/api/tools/skins/model?${q(path, current)}`);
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
