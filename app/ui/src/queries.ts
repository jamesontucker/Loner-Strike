// What the app fetches, cached per target (your own game or a server) with TanStack Query:
// each target keeps its own data, a failed request keeps the last good answer, and a
// switch never shows one target's data on another's page.

import { QueryClient, useQuery } from "@tanstack/react-query";
import { useEffect, useRef, useState } from "react";
import { getJsonAt, isSharedId, isSignedOut, ON_THIS_COMPUTER, SIGNED_OUT } from "./api";
import { currentTarget, useNav } from "./store";
import { tr } from "./i18n";
import type { AdminList, AdminReply, AppInfo, GameState, MapInfo, Online, ServerList } from "./types";
import type { Job } from "./views/Setup";
import type { Scan } from "./views/Setup";

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: 1,
      // polling is per query; a window coming back to the front checks again
      refetchOnWindowFocus: true,
      // P5 (perf audit #10): a window coming back refetches only what's older than this (it
      // refetched everything after a second); polls and invalidations are unaffected
      staleTime: 30_000,
    },
  },
});

/** The open target: null is your own game. */
export const useTarget = () => useNav((s) => s.server);

const lost = () => (ON_THIS_COMPUTER ? tr("common:shared.lostComputer") : tr("common:shared.lostPhone"));

/** Why the app can't be reached, for a failed request (a signed-out phone says so). */
export const lostReason = (e: unknown) => (isSignedOut(e) ? SIGNED_OUT : lost());

/** Bumped when your game switches (CS 1.6 / Condition Zero share the "local" target), so
 *  one game's live state is never shown, even briefly, as the other's. */
let liveGen = 0;
export const forgetLive = () => {
  liveGen++;
  queryClient.removeQueries({ queryKey: ["state"] });
};

/** How long a game that stops answering still shows as live (a map change, a slow reply). */
const GRACE_MS = 6000;

/** The live game (or server), every 2 seconds while the window is visible. A short gap in
 *  answers (a map loading) keeps the last live state, flagged `reconnecting`, instead of
 *  every live page falling back to "start a game". `lost`: the app itself isn't answering
 *  (past that grace period), with why in the state's reason. */
export function useGameState() {
  const target = useTarget();
  const q = useQuery({
    queryKey: ["state", target],
    queryFn: ({ signal }) => getJsonAt<GameState>("/api/state", target, signal),
    // P5 (perf audit #10): every 2 s while a game or server is up (or its window is open),
    // else every 5 s: an idle app asked 30 times a minute
    refetchInterval: (q) => (q.state.data && (q.state.data.online || q.state.data.game_open) ? 2000 : 5000),
    retry: 0,
  });
  const last = useRef<{ target: string | null; gen: number; data: Online; at: number } | null>(null);
  // re-render once the grace period runs out, even if no new answer comes
  const [, tick] = useState(0);
  const data = q.data;
  // a failed check keeps the old data in TanStack Query: the newer of the two decides
  const failing = q.isError && q.errorUpdatedAt >= q.dataUpdatedAt;
  let state: GameState | null = null;
  let reconnecting = false;
  let lost = false;
  const why = lostReason(q.error);
  if (data?.online && !failing) {
    last.current = { target, gen: liveGen, data, at: q.dataUpdatedAt };
    state = data;
  } else if (data || q.isError) {
    const l = last.current;
    if (l && l.target === target && l.gen === liveGen && Date.now() - l.at < GRACE_MS) {
      state = l.data;
      reconnecting = true;
    } else if (failing) {
      state = { online: false, reason: why };
      lost = true;
    } else {
      state = data ?? { online: false, reason: why };
      lost = !data;
    }
  }
  useEffect(() => {
    if (!reconnecting) return;
    const t = setTimeout(() => tick((n) => n + 1), GRACE_MS);
    return () => clearTimeout(t);
  }, [reconnecting]);
  const refresh = () => queryClient.invalidateQueries({ queryKey: ["state", target] });
  return { state, reconnecting, lost, refresh };
}

/** The game (or server) the app is about: version, what's installed, updates. */
export function useAppInfo() {
  const target = useTarget();
  return useQuery({ queryKey: ["app", target], queryFn: ({ signal }) => getJsonAt<AppInfo>("/api/app", target, signal) });
}
export const reloadAppInfo = () => queryClient.invalidateQueries({ queryKey: ["app"] });

/** The game's own maps: without those only in the other game's maps folder (a Condition
 *  Zero map in CS 1.6, a CS 1.6 map in Condition Zero), which pickers, rotations and votes
 *  never offer. */
export const ownMaps = (maps: MapInfo[]) => maps.filter((m) => !m.other);

/** The target's maps: its own, or with `other` the other game's too (the Maps page can show them). */
export function useMaps({ other = false }: { other?: boolean } = {}) {
  const target = useTarget();
  return useQuery({
    queryKey: ["maps", target],
    queryFn: async ({ signal }) => {
      const m = await getJsonAt<MapInfo[]>("/api/maps", target, signal);
      return Array.isArray(m) ? m : [];
    },
    select: other ? undefined : ownMaps,
    // the app looks for map pictures in the background: the cards fill in as they're found
    refetchInterval: (q) => (q.state.data?.some((m) => m.thumb === "lookup") ? 5000 : false),
  });
}
/** Looks at the maps folder again (a map added or learned), for the open target. */
export async function reloadMaps() {
  const target = useNav.getState().server;
  try {
    const m = await getJsonAt<MapInfo[]>("/api/maps?refresh", target);
    if (Array.isArray(m)) queryClient.setQueryData(["maps", target], m);
  } catch {
    /* the last list stays */
  }
}

/** The Steam installs on this computer and what's set up in them. */
export function useScan() {
  return useQuery({ queryKey: ["scan"], queryFn: ({ signal }) => getJsonAt<Scan>("/api/setup/scan", null, signal), staleTime: Infinity });
}
export const reloadScan = () => queryClient.invalidateQueries({ queryKey: ["scan"] });

/** The dedicated servers, every 5 seconds. */
export function useServers(on = true) {
  return useQuery({
    queryKey: ["servers"],
    queryFn: ({ signal }) => getJsonAt<ServerList>("/api/servers", null, signal),
    // P5 (perf audit #10): with no servers there's nothing to follow: every 30 s (a new one
    // invalidates the list anyway)
    refetchInterval: (q) => (q.state.data && !q.state.data.servers?.length ? 30_000 : 5000),
    enabled: on,
  });
}
export const reloadServers = () => queryClient.invalidateQueries({ queryKey: ["servers"] });

/** Your role on the open server when a friend shared it with you (shared control), or null
 *  for your own servers and game. Unsure: the more limited role, so nothing shown fails. */
export function sharedRole(): "admin" | "moderator" | null {
  const t = currentTarget();
  if (!isSharedId(t)) return null;
  const s = queryClient.getQueryData<ServerList>(["servers"])?.servers.find((x) => x.id === t);
  // listed, and not shared: your own
  if (s && !s.shared) return null;
  return s?.shared?.role ?? "moderator";
}

/** The open target's admins, VIPs and who has joined (the Admins page's list), for the
 *  Players page's roles and player info. */
export function useAdminList() {
  const target = useTarget();
  return useQuery({
    queryKey: ["admins", target],
    enabled: !isSharedId(target),
    queryFn: async ({ signal }) => {
      const r = await getJsonAt<AdminReply>("/api/admins", target, signal);
      if (!("people" in r)) throw new Error(r.error);
      return r;
    },
    staleTime: 15_000,
    retry: 0,
  });
}
/** A reply from an Admins change (the new list), for the open target. */
export const setAdminList = (r: AdminList) => queryClient.setQueryData(["admins", useNav.getState().server], r);

// ---- the setup job (one for the whole app) --------------------------------------------

const fetchJob = (signal?: AbortSignal) => getJsonAt<Job>("/api/setup/job", null, signal);

/** The setup job, polled while one runs. Every page showing install progress reads this. */
export function useSetupJob() {
  return useQuery({
    queryKey: ["setupJob"],
    queryFn: ({ signal }) => fetchJob(signal),
    refetchInterval: (q) => (q.state.data?.state === "running" ? 800 : false),
  });
}

/** useSetupJob, also asked every `ms` while none runs: for a page showing a job something
 *  else may start (a server's map copy after a mode switched in game). */
export function useSetupJobWatch(ms: number) {
  return useQuery({
    queryKey: ["setupJob"],
    queryFn: ({ signal }) => fetchJob(signal),
    refetchInterval: (q) => (q.state.data?.state === "running" ? 800 : ms),
  });
}

/** Follows the setup job to its end: the finished job, or null if the app stopped
 *  answering (10 failed checks in a row) so a caller can say so instead of spinning on.
 *  Call it right after starting a job. */
export async function waitForSetupJob(): Promise<Job | null> {
  let misses = 0;
  let idle = 0;
  let seenRunning = false;
  for (;;) {
    await new Promise((r) => setTimeout(r, 800));
    let j: Job;
    try {
      j = await fetchJob();
    } catch {
      if (++misses >= 10) return null;
      continue;
    }
    misses = 0;
    queryClient.setQueryData(["setupJob"], j);
    if (j.state === "running") seenRunning = true;
    if (j.state === "done" || j.state === "error") return j;
    // the job went away (the app restarted): nothing more to follow
    if (j.state === "idle" && seenRunning) return null;
    // never started (or the app restarted before it showed): stop asking after ~8 s
    if (j.state === "idle" && ++idle >= 10) return null;
  }
}

// ---- what needs looking at (the sidebar's small counts) --------------------------------

/** Open player reports on your own game, checked once a minute. */
export function useOpenReports() {
  return useQuery({
    queryKey: ["reports", "local"],
    queryFn: async ({ signal }) => {
      const r = await getJsonAt<{ reports?: { done: boolean }[] }>("/api/community/reports", null, signal);
      return (r.reports ?? []).filter((x) => !x.done).length;
    },
    refetchInterval: 60_000,
  });
}
