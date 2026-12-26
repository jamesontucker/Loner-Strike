// The crosshair & config builder's server side (tools/playercfg.rs): the player's own
// settings, written to userconfig.cfg in the game folder (a block of ours; their lines stay).

import { get, post } from "../common/api";

export type Bind = { key: string; action: string };
export type Choice = { settings: Record<string, string>; binds: Bind[] };

export type GameCfg = {
  game: "cstrike" | "czero";
  label: string;
  exists: boolean;
  /** what the game uses now, every setting the builder knows */
  current: Record<string, string>;
  /** config.cfg's binds plus the player's own (key -> command) */
  binds: Record<string, string>;
  /** what our block sets now */
  ours: Choice;
  hasBlock: boolean;
  ownLines: number;
  /** settings and keys a line of theirs after our block sets again (theirs win) */
  overridden: string[];
  canRestore: boolean;
};
export type Status = { games: GameCfg[]; running: boolean };
type Done = { ok?: boolean; message?: string; status?: GameCfg };

export const cfgStatus = (signal?: AbortSignal) => get<Status>("/api/tools/playercfg", signal);
export const previewCfg = (game: string, choice: Choice) => post<{ lines?: string[] }>("/api/tools/playercfg/preview", { game, choice });
export const saveCfg = (game: string, choice: Choice) => post<Done>("/api/tools/playercfg/save", { game, choice });
export const removeCfg = (game: string) => post<Done>("/api/tools/playercfg/remove", { game });
export const restoreCfg = (game: string) => post<Done>("/api/tools/playercfg/restore", { game });

/** The game's resolution (gamevideo.rs): one setting for Counter-Strike and Condition Zero. */
export type VideoMode = { w: number; h: number; windowed: boolean };
export type VideoStatus = {
  /** where the game keeps it: registry (Windows), bottle (a Mac: read only), conf (Linux hl.conf), app (Loner-Strike passes it) */
  store: "registry" | "bottle" | "conf" | "app";
  can_set: boolean;
  /** what the game is set to; null: no size picked yet (windowed null: not saved) */
  current: { w: number; h: number; windowed: boolean | null } | null;
  /** picked while the game was open: goes in before its next start */
  pending: VideoMode | null;
  screen: [number, number] | null;
  sizes: [number, number][];
  running: boolean;
  /** Settings › Overlay's switch, and whether Play would start the game borderless now */
  borderless: boolean;
  borderless_used: boolean;
  /** Steam launch options that set the size or the window (they win) */
  steam: { game: string; switches: string }[];
  error?: string;
};
export const videoStatus = (signal?: AbortSignal) => get<VideoStatus>("/api/tools/playercfg/video", signal);
export const setVideo = (m: VideoMode) => post<VideoStatus & { ok?: boolean; message?: string }>("/api/tools/playercfg/video", m);
