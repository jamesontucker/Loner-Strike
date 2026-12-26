// The layout sweep's fuller answers (layout-sweep.spec.ts): the pages that the sweep's bare fakes
// (every unknown request answered {}) left on an error card, filled in as a player would see them
// after a while: long names, many rows, long lines. The base is the fake app (fake-app/fake-api.ts)
// and the fixtures other specs use (coach, botchat, people, Skin Studio); the shapes follow the
// Rust routes (extras.rs, sounds.rs, community.rs, scrim.rs, coach, tools/spray.rs, gb.rs).
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { answer as fakeApp, resetFake } from "./fake-app/fake-api";
import { skinsAnswer } from "./skin-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fx = (dir: string, name: string) => JSON.parse(readFileSync(join(here, "fixtures", dir, `${name}.json`), "utf8"));
const NOW = 1765320000;

// ---- names that run long (CS names go to 31 characters)
const LONG = ["xX_HeadshotMachine_2004_Xx", "[aSc] Grandpa Joe the Third", "TheGreatestAWPerOfAllTime", "pocket_aces", "Мария Кузнецова", "Jinx", "a_very_patient_camper_indeed", "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW", "Señor Defuse-Kit", "noob", "Kevin from accounting", "ÆØÅ-Ström", "flashbang_enjoyer", "rush_b_dont_stop", "Mod Squad | Ollie"];
const nameAt = (i: number) => LONG[i % LONG.length];
const steam = (i: number) => `STEAM_0:${i % 2}:${4000123 + i * 7919}`;
const MAP_NAMES = ["de_dust2", "de_inferno", "de_nuke", "cs_office", "de_aztec", "de_train", "cs_italy", "de_cbble", "de_dust2_long_remake_final_v3", "cs_assault_hd_2026_edition", "zm_ice_attack_reloaded", "surf_ski_2", "surf_utopia_v3", "de_mirage_csgo_port_b4", "awp_india", "aim_map_usp_vs_deagle", "fy_iceworld", "de_prodigy", "cs_militia", "de_vertigo_classic_remake", "ze_dustwood_lb", "br_valley", "ls_outpost", "de_cpl_strike", "de_tuscan", "cs_siege", "de_piranesi", "de_survivor_beta_fixed", "jail_xmf_v3_final_final", "35hp_2"];
const mapRow = (name: string, i: number) => ({ name, cat: name.split("_")[0], nav: i % 5 !== 3, thumb: null, by: i > 7 ? "a_mapper_with_a_long_name" : "", source: i > 7 ? "gamebanana" : "stock", fav: i < 3, hidden: false, recent: i });
export const MAPS_FULL = MAP_NAMES.map(mapRow);

// ---- Rotation & extras: a long rotation, six long chat messages, the modes' own rotations
function extras() {
  const base = fakeApp("/api/extras", false, null, null) as { settings: Record<string, unknown>; rotation: Record<string, unknown> };
  return {
    ...base,
    settings: {
      ...base.settings,
      ads: {
        on: true, minutes: 3, random: true, prefix: "[Friday Night Frags]", credit: true,
        messages: [
          { text: "Welcome to {server}! Next map: {nextmap}. Say rtv to vote for the next map, nominate to put one on the list.", color: "green" },
          { text: "Join our Discord to report cheaters, suggest maps and find people to play with: discord.gg/fridaynightfrags", color: "default" },
          { text: "Rules: no cheating, no spawn killing, no mic spam, no racism. Admins can kick or ban without warning.", color: "red" },
          { text: "{players} playing on {map}, {timeleft} left. Like the server? Say !donate to keep it running.", color: "blue" },
          { text: "Willkommen! Bitte keine Beleidigungen im Chat, sonst gibt es eine Verwarnung oder einen Bann.", color: "grey" },
          { text: "Supercalifragilisticexpialidocious_long_word_without_any_spaces_at_all_to_see_what_wraps", color: "default" },
        ],
      },
      fastdl: "https://fastdl.fridaynightfrags.example.net/cstrike/with/a/rather/long/path/",
    },
    rotation: { file: "mapcycle.txt", main: MAP_NAMES.slice(0, 18), main_error: null, modes: { surf: ["surf_ski_2", "surf_utopia_v3", "surf_mesa", "surf_greatriver_xdre4m"], zombie: ["zm_ice_attack_reloaded", "zm_dust_world", "zm_fortress_v2_final"], gungame: MAP_NAMES.slice(14, 20) } },
  };
}
const CW_IDS = ["weapons", "use", "class", "abilities", "help", "welcome", "rtv", "nominate", "rtm", "votekick", "voteban", "report", "vip", "donate", "gm", "guns", "shop", "ready", "score", "pause"];
const CHATWORDS = { commands: CW_IDS.map((id, i) => ({ id, words: i % 3 === 0 ? ["guns", "buy", "waffen", "armas", "оружие"] : i % 3 === 1 ? ["menu"] : [] })), taken: ["weapons", "use", "class", "rtv", "gm", "help"], modes: [{ id: "csdm", name: "Deathmatch", words: ["guns", "weapons_menu"] }, { id: "zombie", name: "Zombie Plague", words: ["zmenu", "extras"] }], max: 16, max_bytes: 31, max_words: 5, plugin: true };

// ---- Sounds: three pools of long-named tracks, packs, your downloaded sounds
const track = (name: string, size: number, on = true, pack: string | null = null, problem: string | null = null) => ({ name, size, on, kind: name.endsWith(".wav") ? "wav" : "mp3", pack, problem });
function sounds() {
  const base = fakeApp("/api/sounds", false, null, null) as Record<string, unknown>;
  const many = (side: string, n: number) => Array.from({ length: n }, (_, i) => track(`${side}_win_${["guitar_riff_extended_remix", "drums", "orchestral_brass_section_take_4", "synthwave_outro", "chiptune"][i % 5]}_${i + 1}.${i % 4 === 3 ? "wav" : "mp3"}`, 280000 + i * 91000, i % 3 !== 2, i % 4 === 0 ? "Round End Pack Deluxe Edition" : null, i === 5 ? "Too long: round-end music should be under 15 seconds (this one is 41)." : null));
  return {
    ...base,
    music: {
      installed: true, on: true, total: 7_400_000, limit: 8_000_000, good: 4_000_000, warn_total: 6_000_000, max: 32,
      pools: [
        { id: "t", label: "Terrorists win", tracks: many("t", 9), on: 6, over: false },
        { id: "ct", label: "Counter-Terrorists win", tracks: many("ct", 8), on: 5, over: true },
        { id: "any", label: "Either team", tracks: many("any", 4), on: 3, over: false },
      ],
    },
  };
}
const PACKS = {
  packs: [
    { id: 41022, name: "Round End Pack Deluxe Edition (32 tracks, both teams)", author: "beatsmith_and_the_round_enders", kind: "music", about: "Thirty-two short round-end tracks for both teams: guitar, brass, synthwave and chiptune, each under ten seconds so nobody waits.", installed: true, url: "https://gamebanana.com/sounds/41022" },
    { id: 39811, name: "HD Weapon Sounds", author: "foley_fox", kind: "replace", about: "Crisper gunshots and reloads for every stock weapon.", installed: false, url: "https://gamebanana.com/sounds/39811", note: "Players hear it after downloading it once." },
    { id: 39812, name: "Quake announcer, the original voice", author: "q3fan", kind: "replace", about: "Headshot, multi kill, ultra kill, monster kill and humiliation in the voice you remember.", installed: false, url: "https://gamebanana.com/sounds/39812" },
    { id: 39813, name: "Zombie moans", author: "brainz", kind: "replace", about: "Scarier zombies for Zombie Plague.", installed: true, url: "https://gamebanana.com/sounds/39813" },
  ],
  jobs: [],
};

// ---- what you got from GameBanana (Skins & models, Sounds › Your sounds)
const gb = (mod: number, section: string, name: string, author: string, o: Record<string, unknown> = {}) => ({ mod, section, name, author, url: `https://gamebanana.com/mods/${mod}`, date: NOW - mod * 3600, files: 3 + (mod % 7), local: true, server: false, on: mod % 4 !== 0, ...o });
const GB_INSTALLED = [
  gb(1, "maps", "de_dust2_2x2", "mapper_mo", { maps: ["de_dust2_2x2"] }),
  gb(51, "skins", "AK-47 Redline (HD, with new animations and a custom sound pack)", "skinner_with_a_long_handle_2004"),
  gb(52, "skins", "M4A1 Hyper Beast", "skinner"),
  gb(53, "skins", "AWP Dragon Lore", "lore_master"),
  gb(54, "skins", "Desert Eagle Blaze", "blazeit"),
  gb(55, "skins", "Karambit Fade", "knife_guy"),
  gb(56, "skins", "USP-S Kill Confirmed (silencer on and off)", "skinner"),
  gb(61, "players", "Leet Crew HD remake with better hands", "modeller_mo"),
  gb(62, "players", "SAS Modern Warfare", "sas_fan", { who: "ct", class: "sas" }),
  gb(63, "players", "Phoenix Connexion classic", "retro", { who: "t", class: "terror" }),
  gb(71, "sprays", "Rainbow skull tag", "tagger"),
  gb(72, "sprays", "Loner-Strike logo, animated", "ls_fan"),
  gb(81, "gui", "Clean HUD with bigger numbers for big screens", "hud_maker"),
  gb(82, "sprites", "Neon crosshair sprites", "neon"),
  gb(91, "sounds", "HD Weapon Sounds for every stock weapon", "foley_fox"),
  gb(92, "sounds", "Quake announcer", "q3fan"),
  gb(93, "sounds", "Footsteps from Source, ported back", "steps"),
];

// ---- Moderation and Stats
const reasons = ["wallhack, follows people through smoke every round and prefires every corner on every map", "slurs in chat", "afk all map", "mic spam with loud music for five minutes", "team killing on purpose after he died", "aimbot", "Ghosting: tells the other team where we are while dead and spectating", "name is offensive"];
const REPORTS = Array.from({ length: 12 }, (_, i) => ({ t: NOW - i * 5400, from: nameAt(i + 3), from_id: steam(i + 3), about: nameAt(i), about_id: steam(i), reason: reasons[i % reasons.length], done: i > 8, map: MAP_NAMES[i % MAP_NAMES.length] }));
const community = () => ({
  settings: { filter: "stars", words: ["noob", "n00b", "ez", "trash", "uninstall", "a_very_long_word_nobody_types", "кемпер", "Vollidiot"], chatlog: true, reports: true, stats_bots: false },
  gags: Array.from({ length: 5 }, (_, i) => ({ id: steam(i), name: nameAt(i), until: i % 2 ? NOW + 3600 * (i + 1) : 0, chat: true, voice: i !== 2 })),
  now: NOW, open_reports: REPORTS.filter((r) => !r.done).length, plugin: true, dedicated: false,
});
const chatTexts = ["gg wp", "rush b", "anyone got a defuse kit? I'll drop you an AK next round if you get me one", "nice shot", "who keeps team flashing me, seriously, three rounds in a row now", "lol", "eco this round, save for next", "Ich habe den Bombenleger, er ist bei B im Tunnel, kommt alle schnell", "ez", "wait for me at long A, don't peek until I flash"];
const CHAT = Array.from({ length: 40 }, (_, i) => ({ t: NOW - i * 47, id: steam(i % 9), name: nameAt(i % 9), team: i % 3 ? "CT" : "T", scope: i % 4 ? "all" : "team", status: i % 11 === 0 ? "dead" : "", text: chatTexts[i % chatTexts.length] }));
const statRow = (pos: number, name: string, k: number, d: number, time: number) => ({ pos, rank: pos, name, auth: steam(pos), steam: pos % 6 !== 0, k, d, kd: +(k / Math.max(1, d)).toFixed(2), hs: Math.round(k * 0.4), hs_pct: 40 + (pos % 9), acc: 18 + (pos % 11), shots: k * 9, hits: k * 2, dmg: k * 110, tk: pos % 5, time, body: { head: 40, chest: 30, stomach: 10, arms: 10, legs: 10 }, bomb: { planted: 3, exploded: 1, defused: 2, defusing: 2 } });
const STATS = { players: Array.from({ length: 30 }, (_, i) => statRow(i + 1, nameAt(i), 12412 - i * 397, 3180 + i * 120, 9_000_000 - i * 280_000)), bots_hidden: 9, updated: NOW, reset_pending: false, csx: true, rank_by: 0, online: true, has_file: true };
const team = (name: string, score: number, players: string[]) => ({ name, score, players });
const SCRIM = {
  settings: { max_rounds: 30, overtime: true, knife: true, bots: false, players: 5, pauses: 2, pause_seconds: 60, ot_money: 10000, ot_half: 3, bot_eco: true },
  status: { phase: "live", map: "de_dust2_long_remake_final_v3", ready: 10, needed: 10, ct: 9, t: 7, round: 17, maxrounds: 30, half: 2, overtime: 0, paused: 0, pause_pending: 0, pause_left: 2, vote_side: "", players: Array.from({ length: 10 }, (_, i) => ({ name: nameAt(i), team: i < 5 ? "CT" : "T", bot: 0, ready: 1, captain: i % 5 === 0 ? 1 : 0 })) },
  matches: Array.from({ length: 8 }, (_, i) => ({ date: `2026-12-${String(20 - i).padStart(2, "0")} 21:${String(10 + i).padStart(2, "0")}`, ts: NOW - i * 86400, map: MAP_NAMES[(i * 3) % MAP_NAMES.length], maxrounds: 30, rounds: 24 + (i % 7), overtime: i % 4 === 0 ? 1 : 0, winner: i % 2, teams: [team(i % 2 ? "Friday Night Frags Academy" : "aSc", 16 - (i % 3), LONG.slice(0, 5)), team("The Regulars Who Never Leave", 10 + (i % 5), LONG.slice(5, 10))] })),
  current_mode: "classic", installed: true, plugin: true,
};
function admins() {
  const a = fakeApp("/api/admins", false, null, null) as Record<string, unknown>;
  return {
    ...a,
    // (banned people the app has seen show by name; the rest by SteamID)
    bans: [...Array.from({ length: 8 }, (_, i) => ({ kind: "id", value: steam(i % 2 ? i : i + 40), ...(i % 3 ? { left: 86400 * (i + 1) } : {}), ...(i % 2 ? { by: nameAt(i + 5) } : {}) })), { kind: "ip", value: "203.0.113.99" }],
    seen: Array.from({ length: 20 }, (_, i) => ({ id: steam(i), name: nameAt(i), aka: i % 3 ? [nameAt(i + 4), nameAt(i + 7), "unnamed"] : [], first: NOW - (i + 30) * 86400, last: NOW - i * 3600, visits: 300 - i * 13 })),
  };
}

// ---- Welcome page: the player's own page, with a long note
const WELCOME_CUSTOM = { style: "custom", note: "", url: null, max: 1500, html: `<html><head><style>body{background:#3e4637;color:#dedfd6;font:15px Verdana,sans-serif;padding:20px}h1{color:#c4b550}</style></head><body><h1>{server}</h1><p>Welcome {player}! You're on {map} ({mode}) with {players} others.</p><ul><li>No cheating, no spawn killing, no mic spam.</li><li>Say rtv to vote for the next map; nominate to put one on the list.</li><li>Join our Discord: discord.gg/fridaynightfrags_with_a_long_invite_code</li></ul></body></html>` };
const WELCOME_BUILTIN = { style: "builtin", note: "Be nice, no cheats, have fun. Type !rtv to vote for the next map, !nominate to put one on the list and !donate to help keep the server running. Bitte keine Beleidigungen. Admins: Jinx, pocket_aces, Grandma.", html: null, url: null, max: 1500 };

// ---- Match reviews (coach-reviews.spec's fixtures): six reviews, the coach on and recording
const REVIEW = fx("coach", "review");
type Rev = typeof REVIEW;
const you = (r: Rev) => r.outcome.teams[0].find((l: { id: string }) => l.id === "you") ?? { k: 0, d: 0 };
const brief = (r: Rev, i = 0) => ({ id: i ? `m${r.at - i * 86400}` : r.id, at: r.at - i * 86400, map: i ? MAP_NAMES[(i * 4) % MAP_NAMES.length] : r.map, mode: r.mode, score: i ? [16 - i, 8 + i] : r.outcome.score, rounds: i ? 24 : r.outcome.rounds, minutes: r.minutes + i * 7, bots: r.bots, team: r.team, you: { k: you(r).k + i * 3, d: you(r).d + i }, replay: i % 2 === 0 && !!r.recording, note: r.outcome.coach[i % Math.max(1, r.outcome.coach.length)] ?? null });
function coach(path: string, post: boolean, body: unknown) {
  const state = { on: true, keep: 15, cap_mb: 300, modes: ["classic"], recording: true, disk_mb: 231.4, reviews: Array.from({ length: 6 }, (_, i) => brief(REVIEW, i)) };
  if (path === "/api/coach/settings") return { ...state, ...(body as object) };
  if (path === "/api/coach") return state;
  const why = path.match(/\/why\/(\d+)$/);
  if (why) {
    const i = Number(why[1]);
    return { ok: true, round: i, won: REVIEW.outcome.log[i].w === 0, reasons: REVIEW.more[i].why, said: null };
  }
  if (path === `/api/coach/reviews/${REVIEW.id}`) return { ok: true, review: REVIEW };
  return post ? { ok: true } : { ok: false, error: "That match review isn't here (it may have been removed)." };
}

/** Answers for the main pages (app-fakes open()'s handle): the fuller ones, else the fake app's,
 *  else undefined (open()'s own). */
export function mainAnswer(o: { welcome?: "custom" } = {}) {
  resetFake();
  return (path: string, post: boolean, body: unknown): unknown => {
    if (path.startsWith("/api/coach")) return coach(path, post, body);
    if (post) return path.startsWith("/api/") ? { ok: true } : undefined;
    const own: Record<string, unknown> = {
      "/api/maps": MAPS_FULL,
      "/api/extras": extras(),
      "/api/chatwords": CHATWORDS,
      "/api/sounds": sounds(),
      "/api/sounds/packs": PACKS,
      "/api/gb/installed": GB_INSTALLED,
      "/api/community": community(),
      "/api/community/settings": community(),
      "/api/community/reports": { reports: REPORTS },
      "/api/community/chat": { lines: CHAT, more: true },
      "/api/community/stats": STATS,
      "/api/scrim": SCRIM,
      "/api/admins": admins(),
      "/api/admins/bans": admins(),
      "/api/welcome": o.welcome === "custom" ? WELCOME_CUSTOM : WELCOME_BUILTIN,
    };
    if (path in own) return own[path];
    // (the fake app's answers for the rest of these pages: lists, practice, GameBanana)
    if (/^\/api\/(lists|practice|gb\/|servercontent|botsprays|tools\/community\/)/.test(path)) return fakeApp(path, post, body as Record<string, unknown> | null, null);
    return undefined;
  };
}

// ---- the tools: Skin Studio, Bot people, Bot chat, Spray maker
const SPRAY = {
  games: [
    { game: "cstrike", label: "Counter-Strike 1.6", current: null, readOnly: false, canRestore: true },
    { game: "czero", label: "Counter-Strike: Condition Zero", current: { error: "The game's spray file couldn't be read (tempdecal.wad is 0 bytes)." }, readOnly: true, canRestore: false },
  ],
  picked: null,
};
const DESIGNS = { designs: ["My clan tag", "Friday Night Frags logo with the long subtitle", "skull", "Rainbow", "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWW", "Grandma's cat", "Neon 2004", "rush b"].map((name, i) => ({ id: `d${i}`, name, updated: NOW - i * 86400, thumb: null })) };
const LIBRARY = { items: [{ key: "spray-77", kind: "spray", name: "Skull tag with a long name from the Community", author: "tagger_with_a_long_handle", url: "https://example.com/77", mode: "", update: null, pulled: false }, { key: "spray-78", kind: "spray", name: "Smiley", author: "smile", url: "https://example.com/78", mode: "", update: { version: "1.2" }, pulled: false }], maps: {}, modes: {}, prefabs: {}, creatures: {} };
const SKINS_SAVED = ["AK-47 Redline (my own, the third try with the new colors)", "M4A1 desert camo", "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW", "Knife: pink", "AWP Grandma's Revenge"].map((name, i) => ({ id: `s${i + 1}`, name, weapon: ["ak47", "m4a1", "deagle", "knife", "awp"][i], created: NOW - i * 3600, applied: i === 0, textures: 1 + i }));

// Bot people: named bots and the bots you've played with (bot-played.spec's shape), bot friends
type Fixed = { name: string; arch: string; traits: { key: string; value: string }[]; aim: number | null; reflexes: number | null; aggression: number | null; teamwork: number | null; sex?: string; voice?: string; micspam?: string; other: string[] };
const named = (name: string, arch: string, i: number): Fixed => ({ name, arch, traits: i % 2 ? [{ key: "talk", value: "chatty" }, { key: "humor", value: "troll" }, { key: "skill", value: "good" }] : [{ key: "warmth", value: "warm" }], aim: 40 + i * 7, reflexes: i % 3 ? 55 + i : null, aggression: i % 2 ? 80 : null, teamwork: 35 + i * 5, sex: i % 3 === 1 ? "woman" : "", other: [] });
function peopleStatus() {
  const s = fx("botchat", "people-status");
  const archs = (s.people.archetypes as { name: string }[]).map((a) => a.name);
  s.people.fixed = [LONG[0], LONG[2], "Grandpa_Joe_the_Third", LONG[6], "Mira", "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW"].map((n, i) => named(n.replace(/\s/g, "_").slice(0, 31), archs[i % archs.length], i));
  return s;
}
const playedRow = (name: string, i: number) => {
  const fixed = named(name, "lurker_sniper", i);
  return { name, arch: i % 2 ? "lurker_sniper" : "just_plays", traits: { style: ["lurker", "rusher", "awper", "careful"][i % 4], skill: ["good", "average", "pro", "newbie"][i % 4], talk: "chatty" }, hobbies: i % 3 ? ["wow", "skate"] : [], aim: 50 + i * 3, reflexes: 60, aggression: 40 + i * 4, teamwork: 22 + i * 5, from: (["game", "played", "name", "named"] as const)[i % 4], sure: i % 4 === 2 ? "name" : "played", playedAt: i % 4 === 2 ? 0 : NOW - i * 86400, lastSeen: NOW - i * 86400, days: 1 + i, games: i % 5 === 0 ? 14 + i : null, killedYou: i * 2, youKilled: 3 + i, feeling: [12, -30, 0, 45][i % 4], nickname: i % 3 === 0 ? "the one who always camps the AWP spot" : "", lastGame: i % 4 === 2 ? null : { kills: 9 + i, deaths: 4 + (i % 3) }, named: i % 4 === 3, friend: i % 5 === 0 ? "f1" : null, career: i % 6 === 1 ? [`${name} (Ascension)`, `${name} (Friday Night Frags Academy)`] : [], fixed, asPlayed: fixed };
};
const PLAYED = { ok: true, game: true, memoryOn: true, lastGame: { map: "de_dust2_long_remake_final_v3", mode: "classic", when: NOW - 3600 }, room: 439, bots: ["Sable", "Kettle", "Glacier", ...LONG.slice(0, 9)].map(playedRow) };

/** Answers for the tools (a route over walk-fakes fakeAll's): JSON, bytes, or undefined (fakeAll's) */
export function toolAnswer(path: string, post: boolean, body: Record<string, unknown> | null, query: URLSearchParams): { json?: unknown; bytes?: Buffer } | undefined {
  const skins = skinsAnswer(path, query, body, SKINS_SAVED);
  if (skins) return skins;
  const json: Record<string, unknown> = {
    "/api/tools/people": peopleStatus(),
    "/api/tools/people/played": PLAYED,
    "/api/botfriends": fx("botfriends", "list"),
    "/api/tools/people/hobby-words": fx("botchat", "hobby-words-en"),
    "/api/tools/people/hobby-uses": fx("botchat", "hobby-uses-wow"),
    "/api/tools/people/check": { problems: [], who: [] },
    "/api/tools/botchat": fx("botchat", "status-en"),
    "/api/tools/botchat/check": fx("botchat", "check-line"),
    "/api/tools/spray": SPRAY,
    "/api/tools/spray/designs": DESIGNS,
    "/api/tools/spray/fonts": { fonts: [] },
    "/api/tools/community/library": LIBRARY,
  };
  if (!post && path in json) return { json: json[path] };
  return undefined;
}
