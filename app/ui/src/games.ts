// The two games, and how well the bots handle each mode: one place for every page.
import { tr, useLang } from "./i18n";

export type GameId = "cstrike" | "czero";

/** "Counter-Strike 1.6" or "Condition Zero" */
export const gameTitle = (id?: string | null) => (id === "cstrike" ? "Counter-Strike 1.6" : "Condition Zero");

/** "CS 1.6" or "CZ", where space is tight */
export const gameShort = (id?: string | null) => (id === "cstrike" ? "CS 1.6" : "CZ");

export type BotRating = "great" | "ok" | "weak" | "none";

/** How well bots handle each mode (by mode id, without "mode-"); unlisted modes are "great". */
export const BOT_RATING: Record<string, BotRating> = {
  hns: "ok", hns_chase: "ok", deathrun: "ok", jailbreak: "ok", match: "great", surf: "ok", soccerjam: "great", basebuilder: "ok", kreedz: "none",
  // race: karts finish most races; fun: buttons, teleports and rides, with open problems left
  // (the chooser laser, sniper tower falls); ze: bots escape on some maps and not yet on others
  race: "ok", fun: "ok", ze: "ok",
  // deathrace: the brain races the course, avoids death crates and presses the finish (bench sims pending)
  deathrace: "ok",
};

// The text below is in the current language: these are live bindings, rebuilt when the
// language changes (importers read them at render time).
const STYLE_ORDER = ["0", "4", "1", "8", "9", "2", "10", "3", "5", "7", "6"];
export let BOT_NOTE: Record<BotRating, string> = { great: "", ok: "", weak: "", none: "" };

/** What the bot rating badges mean (their "?" or hover text). */
export let BOT_RATING_INFO = "";

/** Bot styles (gm_botstyle), in the order the in-game menu shows them. */
// Original first, then easiest to hardest (Mixed and LAN party are mixes of levels, about Pub to
// Matchmaking on average; Old-timers mostly Veteran level with a few a notch below)
export let BOT_STYLES: [string, string][] = [];

/** Which of Quick play's Bot style groups each style is in, by how good its players are: 1 Easy
 *  going, 2 Like a real server, 3 Good players, 4 Very hard (by gm_botstyle value). */
export const BOT_STYLE_GROUP: Record<string, 1 | 2 | 3 | 4> = { "0": 1, "4": 1, "1": 2, "8": 2, "9": 2, "2": 3, "10": 3, "3": 3, "5": 4, "7": 4, "6": 4 };

/** What each bot style is like, by gm_botstyle value. */
export let BOT_STYLE_NOTE: Record<string, string> = {};

const relabel = () => {
  BOT_NOTE = { great: tr("games:botNote.great"), ok: tr("games:botNote.ok"), weak: tr("games:botNote.weak"), none: tr("games:botNote.none") };
  BOT_RATING_INFO = tr("games:botRatingInfo");
  BOT_STYLES = STYLE_ORDER.map((v) => [v, tr(`games:botStyle.${v}`)]);
  BOT_STYLE_NOTE = Object.fromEntries(STYLE_ORDER.map((v) => [v, tr(`games:botStyleNote.${v}`)]));
};
relabel();
useLang.subscribe(relabel);
