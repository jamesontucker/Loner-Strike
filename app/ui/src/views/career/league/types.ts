// A league of your own (career/custom.rs): the .lsleague file and the editor's limits.
import type { TakeOption } from "../parts";

export type LeagueStats = { aim: number; reflexes: number; nerve: number; teamwork: number; aggression: number; utility: number };
export type LeaguePlayer = {
  format?: string;
  version?: number;
  /** the handle (nickname) the game shows */
  name: string;
  /** the real name ("" none) */
  real?: string;
  /** his key (an edit keeps his history by it) */
  key?: string;
  country: string;
  age: number;
  pos: string;
  gun: string;
  traits: string;
  bio: string;
  pitch: number;
  stats: LeagueStats;
  /** "f", "m" or "" (the career's slider decides) */
  gender: string;
  /** gm_people's kind ("" rolled from the name) */
  arch?: string;
  voice: string;
};
export type LeagueClan = { key: string; name: string; tag: string; region: string; colors: string[]; logo?: unknown; style: string; strength: number; players: LeaguePlayer[] };
export type LeagueTier = { name: string; clans: string[] };
export type LeagueFile = { format: "lsleague"; version: number; name: string; length: string; maps: string[]; tiers: LeagueTier[]; clans: LeagueClan[]; sparring?: LeagueClan | null; start: number };
export type LeagueChoices = {
  maxTiers: number;
  minTier: number;
  maxTier: number;
  maxClans: number;
  maxPlayers: number;
  five: number;
  maxMaps: number;
  strength: [number, number];
  defaultStrength: number;
  lengths: string[];
  weeks: Record<string, number>;
  regions: string[];
  styles: string[];
  positions: string[];
  guns: string[];
  stat: [number, number];
  maxBytes: number;
  traits: { key: string; values: string[] }[];
  divisions: string[];
};
export type LeagueOption = TakeOption & { tier: number; tierName: string; region: string; colors?: string[]; logo?: unknown };
export type LeagueCheck = { league: LeagueFile; notes: string[]; options: LeagueOption[] };

export const DEFAULT_CHOICES: LeagueChoices = {
  maxTiers: 4, minTier: 2, maxTier: 40, maxClans: 160, maxPlayers: 12, five: 5, maxMaps: 16, strength: [30, 92], defaultStrength: 60,
  lengths: ["normal", "short"], weeks: { normal: 8, short: 6 }, regions: ["us", "uk", "de", "se", "fi", "pl", "fr", "nl", "dk", "br", "ru", "au"],
  styles: ["rush", "awp", "slow", "fakes", "plain"], positions: ["entry", "awp", "support", "lurk", "anchor"], guns: ["ak47", "m4a1", "awp", "mp5", "galil", "famas", "deagle"],
  stat: [20, 95], maxBytes: 1536 * 1024, traits: [], divisions: ["open", "main", "premier", "invite"],
};

/** a player's skill: the five skills' average */
export const skillOf = (p: LeaguePlayer) => Math.round((p.stats.aim + p.stats.reflexes + p.stats.nerve + p.stats.teamwork + p.stats.utility) / 5);

/** a key free in the file, from a name */
export function freeKey(f: LeagueFile, name: string) {
  const base = name.toLowerCase().replace(/[^a-z0-9_-]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 18) || "clan";
  const used = new Set(f.clans.map((c) => c.key));
  if (!used.has(base)) return base;
  for (let i = 2; ; i++) if (!used.has(`${base}-${i}`)) return `${base}-${i}`;
}

/** a new player at a clan's strength */
export function newPlayer(name: string, pos: string, strength: number, region: string): LeaguePlayer {
  const s = Math.max(20, Math.min(95, strength));
  return { format: "lsplayer", version: 1, name, real: "", country: region, age: 20, pos, gun: pos === "awp" ? "awp" : pos === "support" || pos === "anchor" ? "m4a1" : "ak47", traits: "", bio: "", pitch: 100, stats: { aim: s, reflexes: s, nerve: s, teamwork: s, aggression: 50, utility: s }, gender: "", arch: "", voice: "" };
}

/** the trait's value in a player's traits ("talk=chatty humor=dry") */
export const traitOf = (traits: string, key: string) => traits.split(/\s+/).find((t) => t.startsWith(`${key}=`))?.slice(key.length + 1) ?? "";
export function withTrait(traits: string, key: string, value: string) {
  const rest = traits.split(/\s+/).filter((t) => t && !t.startsWith(`${key}=`));
  return (value ? [...rest, `${key}=${value}`] : rest).join(" ");
}

/** gm_people's kinds the editor offers (people.ini archetypes; labels from the people namespace) */
export const KINDS = ["", "just_plays", "quiet_good_player", "average_joe", "chill_regular", "nice_guy", "helpful_vet", "lurker", "lurker_sniper", "sneaky_flanker", "backline_awper", "ninja", "camper", "patient_holder", "tryhard", "ex_clan_vet", "clan_member", "esports_wannabe", "stats_nerd", "awp_whore", "deagle_cowboy", "headshot_guy", "clutch_player", "overconfident", "salty", "salty_vet", "rager", "blames_lag", "joker", "dry_wit", "troll", "leet_kid", "nade_spammer", "yapper", "teen_rusher", "school_kid", "old_timer", "beta_vet", "dad_gamer", "night_owl", "caller", "quiet_igl", "objective_guy", "team_player", "wholesome"];
