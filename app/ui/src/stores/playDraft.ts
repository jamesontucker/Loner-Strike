import { create } from "zustand";
import { createJSONStorage, persist, type StateStorage } from "zustand/middleware";
import { queryClient } from "../queries";

// ---- the Start a game form, kept per game ---------------------------------------------
// What you picked on Play survives leaving the page and restarting the app. Only what you
// chose is kept; anything left alone follows the game (last map, the mode's own settings).

export type PlayDraft = {
  mode?: string;
  bots?: number;
  map?: string;
  /** settings changed on the form (cvar: value) */
  changed: Record<string, string>;
};

const EMPTY: PlayDraft = { changed: {} };

type Drafts = {
  /** by game id ("cstrike", "czero") */
  drafts: Record<string, PlayDraft>;
  set: (game: string, d: Partial<PlayDraft>) => void;
  /** a start sent, by target: the time, until the game comes up or the request fails
   *  (kept outside the page, so leaving and coming back doesn't offer Start twice) */
  launching: Record<string, number>;
  startLaunch: (target: string) => void;
  endLaunch: (target: string) => void;
  /** the modes your own game was seen playing, newest first, by game id (Pick a mode's
   *  Recently played) */
  recentModes: Record<string, string[]>;
  played: (game: string, mode: string) => void;
};

/** How many modes Recently played keeps. */
const RECENT_KEEP = 8;

// localStorage can throw (private window, storage off): then the draft lasts until the app closes
const safe: StateStorage = {
  getItem: (k) => {
    try {
      return localStorage.getItem(k);
    } catch {
      return null;
    }
  },
  setItem: (k, v) => {
    try {
      localStorage.setItem(k, v);
    } catch {
      /* private window */
    }
  },
  removeItem: (k) => {
    try {
      localStorage.removeItem(k);
    } catch {
      /* private window */
    }
  },
};

export const usePlayDrafts = create<Drafts>()(
  persist(
    (set) => ({
      drafts: {},
      set: (game, d) => set((s) => ({ drafts: { ...s.drafts, [game]: { ...EMPTY, ...s.drafts[game], ...d } } })),
      launching: {},
      startLaunch: (target) => set((s) => ({ launching: { ...s.launching, [target]: Date.now() } })),
      endLaunch: (target) =>
        set((s) => {
          if (!(target in s.launching)) return s;
          const launching = { ...s.launching };
          delete launching[target];
          return { launching };
        }),
      recentModes: {},
      played: (game, mode) =>
        set((s) => {
          const had = s.recentModes[game] ?? [];
          return { recentModes: { ...s.recentModes, [game]: [mode, ...had.filter((m) => m !== mode)].slice(0, RECENT_KEEP) } };
        }),
    }),
    {
      name: "ls.playDraft",
      version: 1,
      // an older save comes through as it is; merge below keeps only what's well-formed
      migrate: (saved) => saved as never,
      storage: createJSONStorage(() => safe),
      partialize: (s) => ({ drafts: s.drafts, recentModes: s.recentModes }),
      // only well-formed drafts come back (an older or damaged copy is dropped)
      merge: (saved, now) => {
        const drafts = (saved as { drafts?: unknown } | undefined)?.drafts;
        const ok = drafts && typeof drafts === "object" && Object.values(drafts).every((d) => d && typeof d === "object" && typeof (d as { changed?: unknown }).changed === "object");
        const recent = (saved as { recentModes?: unknown } | undefined)?.recentModes;
        const recentOk = recent && typeof recent === "object" && Object.values(recent).every((l) => Array.isArray(l) && l.every((m) => typeof m === "string"));
        return { ...now, drafts: ok ? (drafts as typeof now.drafts) : {}, recentModes: recentOk ? (recent as typeof now.recentModes) : {} };
      },
    },
  ),
);

/** The form for one game, and a setter for it. */
export function usePlayDraft(game: string) {
  const draft = usePlayDrafts((s) => s.drafts[game]) ?? EMPTY;
  const set = usePlayDrafts((s) => s.set);
  return [draft, (d: Partial<PlayDraft>) => set(game, d)] as const;
}

/** The modes your own game was seen playing, newest first (Recently played). */
export const useRecentModes = (game: string) => usePlayDrafts((s) => s.recentModes[game]) ?? NONE;
const NONE: string[] = [];

// A game that comes up ends "Starting…", whichever page is open at the time. Your own game
// playing a mode puts it first in Recently played (however it got there: Quick play, Switch
// mode, the in-game menu or a vote).
queryClient.getQueryCache().subscribe((e) => {
  const [kind, target] = e.query.queryKey as [string, string | null];
  if (kind !== "state") return;
  const data = e.query.state.data as { online?: boolean; state?: { mode?: string } } | undefined;
  if (!data?.online) return;
  usePlayDrafts.getState().endLaunch(target ?? "local");
  const game = (queryClient.getQueryData(["app", null]) as { game?: { id?: string } | null } | undefined)?.game?.id;
  const mode = data.state?.mode;
  // (only a change is set: the state is asked for every few seconds and each set saves)
  if (!target && game && mode && usePlayDrafts.getState().recentModes[game]?.[0] !== mode) usePlayDrafts.getState().played(game, mode);
});
