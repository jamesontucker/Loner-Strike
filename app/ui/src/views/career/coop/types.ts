// Co-op Career's views (career/coop/mod.rs host_view and friend_view, friend.rs)
import type { Stats } from "../types";

export type Card = { id: string; name: string; game_name: string; pos: string; gun: string; age: number; region: string; bench: boolean; human: boolean; form: string; mark?: string; stats?: Stats; morale?: number; bio?: string | null; /** a man or a woman chosen when it was made ("m" / "f"; "" or absent: the career's mix) */ gender?: string; drift?: Record<string, number> | null; awards?: unknown; memories?: { key: string; args: Record<string, unknown>; count: number }[] };
export type Friend = { id: string; name: string; steam: boolean; player: Card | null; seen: number | null; online: boolean; officer: boolean; version: string; added: string; ready: string | null; avail?: Record<string, string> | null; measured: { level: number | null; range: number; nights: number } | null };
export type HostView = {
  on: boolean;
  host: string;
  settings: { wait: number; pings: boolean; balance: boolean; binding: boolean; spectators: boolean; port: number; game_address: string };
  friends: Friend[];
  invites: { id: string; expires: number }[];
  max_friends: number;
  people: number;
  cap: number;
  reach: { addresses: string[]; port: number };
  ready: { night: string; since: number; due: number; late: boolean; missing: { id: string; name: string; player: string | null; cant: boolean }[] } | null;
  server: { night: string } | null;
  balance: { shift: number; why: unknown; expected: { measured: number; level: number; range: number } | null; start_up: boolean; started_up: boolean };
  votes: { id: string; kind: string; night: string; about: string; options: string[]; count: number[]; picked: number | null }[];
  suggestions: { id: string; from: string; name: string; kind: string; text: string; taken: boolean | null; why: string; at: number; week: number }[];
  offnights: { from: string; name: string; kind: string; minutes: number; numbers: number[]; week: number }[];
  former: [string, string, string][];
};
export type FriendView = {
  career: { id: string; clan: string; tag: string; game: string; year: number; season: string; week: number; consequences: string; pace: string; /** the host's role (an older host's app doesn't say): a Coach watches from the side */ role?: string };
  host: string;
  me: { id: string; name: string; officer: boolean; made: boolean; /** whether the host's app knows their SteamID (without it their player is a bot on co-op nights; an older host's app doesn't say) */ steam?: boolean; player: Card | null; /** what the bots remember from what you said in #clan (theirs alone: lockermem.rs) */ talked?: { id: number; who: string; kind: string; state: string; text: string }[] };
  roster: Card[];
  people: number;
  next: { id: string; /** the night's uid (unique across seasons) */ key?: string; kind: string; vs: string; map: string; at: number | null; state: string; how: string; in_five: boolean } | null;
  table: { name: string; division: string; rows: { clan: string; ours: boolean; played: number; won: number; lost: number; drawn: number; diff: number }[] } | null;
  results: { night: string; kind: string; vs: string; map: string; score: [number, number]; how: string; mine: { k: number; d: number; hs: number; adr: number; mvp: boolean } | null }[];
  /** #clan's last lines; at a season's start the ones before it carry their season (archive.rs recent) */
  clan: { n: number; who: string; name: string; key: string; args: Record<string, unknown>; season?: string; year?: number }[];
  ready: { night: string; since: number; wait: number; mine: string | null; answers: { name: string; answer: string }[] } | null;
  server: { up: boolean; night: string; in: boolean; live?: { round: number; maxrounds: number; score: [number, number] } | null } | null;
  budget: { cap: number; min: number; max: number; positions: string[]; guns: string[]; full: boolean };
  avail: Record<string, string> | null;
  votes: { id: string; kind: string; night: string; about: string; options: string[]; mine: number | null; count: number[]; bots: { name: string; pick: number }[]; picked: number | null; binding: boolean }[];
  suggestions: { id: string; kind: string; text: string; taken: boolean | null; why: string }[];
  offnights: { left: number };
  /** co-op nights' scrapbook cards (the host's app draws them; fetched over the link) with this friend's own line */
  scrapbook?: { night: string; kind: string; vs: string; map: string; score: [number, number]; mine: { k: number; d: number; hs: number; adr: number; clutch: number; rating: number; mvp: boolean } | null; lines: unknown[] }[];
  version: string;
};
export type Joined = { id: string; clan: string; tag: string; game: string; host: string; added: string; cache: { next: FriendView["next"] | null; card: Card | null; as_of: number } };
export type JoinedView = { online: boolean; offline?: boolean; why?: string; error?: string; joined: Joined; view?: FriendView; cache?: Joined["cache"] };
