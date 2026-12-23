// view.more rest, rivalry, rep, accuse, cups (career/rest.rs, rivalry.rs, rep.rs, accuse.rs, cups.rs views)
// and the league's forum and news (site.rs view: forum, news)
import type { When } from "./types";

export type RestView = { clock: boolean; players: { id: string; tired: number; word: "fresh" | "tired" | "worn" | string }[]; restHint: string[]; tiredAt: number; wornAt: number };

/** a memorable moment (rivalry.rs moment): a career.json key with its args */
export type RivalMoment = { key: string; args: Record<string, string | number>; year: number; season: string; week: number };
export type Rival = { clan: string; name: string; heat: number; active: boolean; friendly: boolean | null; label: "" | "derby" | "grudge" | string; w: number; l: number; streak: number; moments: RivalMoment[] | null; why: string[] | null };
export type RivalryView = { rivals: Rival[]; activeAt: number; derbyAt: number; grudgeAt: number; max: number };

/** a crowd's parts: [page key, viewers] (rep.rs viewers: base, derby, grudge, topTwo, claim, rep, final, close) */
export type CrowdPart = [string, number];
export type RepView = {
  rep: number;
  word: "shady" | "unknown" | "respected" | "famous" | string;
  seasonAvg: number;
  bigCrowd: number;
  /** the season average that draws a local sponsor (rep.rs sponsor_avg) */
  sponsorAvg?: number;
  expected: { night: string | null; viewers: number; why: CrowdPart[] } | null;
  localSponsor: { who: string; pays: number } | null;
};

/** career extra "claim" (accuse.rs): open until the admins decide the next match week */
export type Claim = { who: string; name: string; by: string; night: string; week: number; sent: boolean; state: "open" | "decided" | string; verdict?: "cleared" | "notProven" | "guilty" | string };
export type AccuseView = { claim: Claim | null; hasDemo: boolean; /** without a demo, the chance in 100 that a player far over the league is found guilty (accuse.rs guilty_pct) */ guiltyPct?: number; past: Claim[] };

export type CupGame = { r: number; a: string; b: string; sa: number; sb: number };
export type Cup = { id: string; name: string; offered: number; entry: number; prize: number; state: "offer" | "on" | "done" | "skipped" | string; slots?: string[]; alive?: string[]; round?: number; games?: CupGame[]; place?: "won" | "final" | "semi" | "quarter" | string; winner?: string };
export type CupsView = { on: boolean; cup: Cup | null; entry: number; prize: number; every: number; history: { name: string; place: string; year: number; season: string; week: number }[]; wins: number };

/** the league forum (site.rs forum): a thread and its posts (who: a player id, "admin", "you" or "*") */
export type ForumPost = { who: string; key: string; args: Record<string, string | number>; when: When };
export type ForumThread = { id: string; title: string; args: Record<string, string | number>; posts: ForumPost[] };
/** fragwire.net (site.rs news) */
export type NewsItem = { key: string; args: Record<string, string | number>; when: When };

/** what the Career additions keep on a night (flattened Night extra) */
export type NightMore = { viewers?: number; viewersWhy?: CrowdPart[]; cup?: string; cupName?: string; round?: number; /** a cup game's stage: quarter, semi, final, or a regional cup's third */ stage?: string; wasScrim?: string };
