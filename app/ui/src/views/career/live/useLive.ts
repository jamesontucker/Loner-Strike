// The live match page's feed (career/live.rs): asked for once a second while the page is shown
// (never while it's hidden: a minimized app or a phone gone to sleep asks nothing), the kills
// gathered as they come. Reading it costs the game nothing: the app reads files the game writes.
import { useEffect, useRef, useState } from "react";
import { postJson } from "../../../api";

export type Side = "T" | "CT" | "";
export type LivePlayer = {
  /** the game's slot (null: only in the live file, not on the map yet) */
  n: number | null;
  /** the career player's id, "you", or "" (someone the career doesn't know) */
  id: string;
  name: string;
  clan: 0 | 1;
  bot: boolean;
  side: Side;
  alive: boolean;
  hp: number;
  x: number | null;
  y: number | null;
  z: number | null;
  yaw: number | null;
  /** kills and deaths so far (null before the match is live) */
  k: number | null;
  d: number | null;
};
export type LiveKill = { n: number; t: number; by: string; byId: string; byClan: number | null; bySide: Side; of: string; ofId: string; ofClan: number | null; ofSide: Side; hs: boolean; weapon: string; at: [number, number]; round: boolean };
export type Frame = { zoom: number; origin: [number, number, number]; rotated: boolean };
export type LiveFeed = {
  ok: boolean;
  on: boolean;
  why?: "noton" | "norecorder" | "nothere";
  match?: string;
  map?: string | null;
  phase?: string;
  round?: number | null;
  maxrounds?: number | null;
  half?: number | null;
  score?: [number, number] | null;
  /** each clan's side now */
  sides?: [Side, Side];
  clans?: [string, string] | null;
  players?: LivePlayer[];
  kills?: LiveKill[];
  last?: number;
  fallen?: { at: [number, number]; side: Side }[];
  bomb?: [number, number] | null;
  recording?: boolean;
  picture?: { state: "ready" | "making" | "none"; map?: string; frame?: Frame };
  /** a match on the hidden server: its own speed and the speed now */
  speed?: { own: number; now: number } | null;
};
/** which match: one of your nights, or a match on the hidden server by its id */
export type Which = { night: string } | { match: string };

const POLL = 1000;
const SLOW = 4000;
const KEEP_KILLS = 30;

const query = (w: Which) => ("night" in w ? `night=${encodeURIComponent(w.night)}` : `match=${encodeURIComponent(w.match)}`);

async function getFeed(career: string, w: Which, since: number, signal: AbortSignal): Promise<LiveFeed> {
  const r = await fetch(`/api/career/${encodeURIComponent(career)}/live?${query(w)}&since=${since}`, { credentials: "same-origin", headers: { "X-Panel": "1" }, signal });
  if (!r.ok) throw new Error(String(r.status));
  return (await r.json()) as LiveFeed;
}

/** The feed for a match while `on` (the night or match is being played), with the kills so far */
export function useLive(career: string, w: Which | null, on: boolean): { feed: LiveFeed | null; kills: LiveKill[] } {
  const [feed, setFeed] = useState<LiveFeed | null>(null);
  const [kills, setKills] = useState<LiveKill[]>([]);
  const key = w ? `${career}/${query(w)}` : "";
  const last = useRef({ key: "", n: 0, match: "" });
  useEffect(() => {
    if (!w || !on) return;
    let gone = false;
    let timer: number | undefined;
    const ctl = new AbortController();
    if (last.current.key !== key) {
      last.current = { key, n: 0, match: "" };
      setKills([]);
      setFeed(null);
    }
    const tick = async () => {
      timer = undefined;
      if (gone) return;
      if (document.hidden) return; // (visibilitychange starts it again)
      let next = SLOW;
      try {
        const f = await getFeed(career, w, last.current.n, ctl.signal);
        if (gone) return;
        // another match, or a new recording (the map loaded again): the kills start over
        const fresh = (f.match ?? "") !== last.current.match || (f.last ?? 0) < last.current.n;
        if (fresh) last.current = { key, n: 0, match: f.match ?? "" };
        const got = f.kills ?? [];
        if (fresh) setKills(got.slice(-KEEP_KILLS));
        else if (got.length) setKills((k) => [...k, ...got.filter((x) => x.n > (k[k.length - 1]?.n ?? 0))].slice(-KEEP_KILLS));
        last.current.n = Math.max(fresh ? 0 : last.current.n, f.last ?? 0);
        setFeed(f);
        if (f.on) next = POLL;
      } catch {
        if (gone) return;
      }
      if (!gone) timer = window.setTimeout(tick, next);
    };
    const shown = () => {
      if (!document.hidden && timer === undefined) void tick();
    };
    document.addEventListener("visibilitychange", shown);
    void tick();
    return () => {
      gone = true;
      ctl.abort();
      if (timer !== undefined) window.clearTimeout(timer);
      document.removeEventListener("visibilitychange", shown);
    };
  }, [key, on]); // eslint-disable-line react-hooks/exhaustive-deps
  return { feed: on ? feed : null, kills: on ? kills : [] };
}

/** Watching a match on the hidden server: it plays at `speed` while the page is shown (said every
 *  few seconds; the app lets it go back to its own speed when that stops), and at its own speed
 *  again as the page closes. */
export function useWatchSpeed(career: string, w: Which | null, on: boolean, speed: number) {
  const key = w ? `${career}/${query(w)}` : "";
  const url = `/api/career/${encodeURIComponent(career)}/live/watch`;
  useEffect(() => {
    if (!w || !on) return;
    let gone = false;
    const say = () => {
      if (!gone && !document.hidden) void postJson(url, { ...w, speed }).catch(() => undefined);
    };
    say();
    const timer = window.setInterval(say, 4000);
    document.addEventListener("visibilitychange", say);
    return () => {
      gone = true;
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", say);
    };
  }, [key, on, speed]); // eslint-disable-line react-hooks/exhaustive-deps
  // (leaving the page: its own speed again at once, not after the app's hold runs out)
  useEffect(() => {
    if (!w || !on) return;
    return () => void postJson(url, { ...w, speed: 99 }).catch(() => undefined);
  }, [key, on]); // eslint-disable-line react-hooks/exhaustive-deps
}

/** Asks for a map's picture ahead (the Match night page, before the game starts): it's drawn once
 *  and kept, so the live page has it at once */
export function warmMapPicture(career: string, map: string) {
  if (!map) return;
  void fetch(`/api/career/${encodeURIComponent(career)}/live/map/${encodeURIComponent(map)}`, { credentials: "same-origin", headers: { "X-Panel": "1" } }).catch(() => undefined);
}
