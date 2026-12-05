// The demo manager's server side (tools/demos.rs).

import { get, post } from "../common/api";

export type Demo = {
  /** which folder: "game:cstrike", "game:czero", "server:<id>" */
  at: string;
  where: string;
  game: string;
  hltv: boolean;
  /** recorded by HLTV (wherever it is now): the recorder watched, so there's no path of its own */
  byHltv?: boolean;
  name: string;
  size: number;
  modified: number;
  /** the game can be started with it (plain name) */
  playable: boolean;
  /** a name the game can be told to play (for "Rename to a safe name") */
  safeName?: string;
  map?: string;
  seconds?: number;
  protocol?: number;
  error?: string;
  /** readable but can't be played (cut short: still being recorded, or damaged) */
  problem?: string;
};

export type DemoList = { demos: Demo[]; places: { at: string; label: string; folder: string | null }[]; gameOpen: boolean };

export type DemoDetail = {
  map: string;
  game: string;
  protocol: number;
  seconds: number;
  parts: { title: string; seconds: number; frames: number }[];
  names: string[];
  server: string | null;
  maxPlayers: number | null;
  frames: number;
  problem: string | null;
  cutShort?: boolean;
  canReplay: boolean;
};

type Done = { ok?: boolean; message?: string };

export const listDemos = (signal?: AbortSignal) => get<DemoList>("/api/tools/demos", signal);
export const demoDetail = (d: Demo, signal?: AbortSignal) => get<DemoDetail>(`/api/tools/demos/detail?${new URLSearchParams({ at: d.at, name: d.name })}`, signal);
export const renameDemo = (d: Demo, to: string) => post<Done & { name?: string }>("/api/tools/demos/rename", { at: d.at, name: d.name, to });
export const deleteDemo = (d: Demo) => post<Done>("/api/tools/demos/delete", { at: d.at, name: d.name });
export const playDemo = (d: Demo) => post<Done & { gameOpen?: boolean; command?: string; copied?: boolean }>("/api/tools/demos/play", { at: d.at, name: d.name });
export const demoToReplay = (d: Demo) => post<Done & { id?: string; map?: string }>("/api/tools/demos/replay", { at: d.at, name: d.name });
export const revealDemo = (d: Demo) => post<Done>("/api/tools/demos/reveal", { at: d.at, name: d.name });

/** Demo to clip (tools/clip.rs): phase while it runs, then done (file, size), failed or stopped. */
export type ClipPhase = "preparing" | "downloading" | "starting" | "seeking" | "recording" | "encoding" | "done" | "failed" | "stopped";
export type ClipJob = { demo: string; format: "mp4" | "gif"; phase: ClipPhase; frames: number; expected: number; got: number; total: number; error: string | null; file: string | null; size: number };
export type ClipStatus = { clip: ClipJob | null; active: boolean; /** which ffmpeg a clip uses: an installed one, the one the app downloaded, or null (the first clip downloads it) */ ffmpeg: "installed" | "downloaded" | null; maxSeconds: number; seconds: number; limit: number };
export const clipStatus = (signal?: AbortSignal) => get<ClipStatus>("/api/tools/demos/clip", signal);
export const makeClip = (d: Demo, req: { from?: number; to?: number; format: "mp4" | "gif" }) => post<Done>("/api/tools/demos/clip", { at: d.at, name: d.name, ...req });
export const stopClip = () => post<Done>("/api/tools/demos/clip/cancel");
export const revealClip = () => post<Done>("/api/tools/demos/clip/reveal");
