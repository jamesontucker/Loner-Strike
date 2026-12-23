// A whole fake Loner-Strike behind the app's page, for clicking through it in a browser with no
// Rust side (and for the screenshots): `npm run fake:app` (tests/fake-app/vite.config.ts). The
// same kind of answers the Playwright fake suite gives (app-fakes.ts), as a dev-server middleware,
// with more of the app filled in: your game hosting de_dust2, four servers (one running with
// players and reports waiting, one stopped, one on a Linux VPS, one shared with you), a Career a
// half season in (fixtures/career/more-full.json). POSTs answer ok and change a few things
// (overlay settings, phone access, saved bot count) so switches stay switched.

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { modeGroupsAnswer } from "./mode-groups-fake";
import type { IncomingMessage, ServerResponse } from "node:http";
import { drillCommunity, practice } from "./practice-fakes";

const here = dirname(fileURLToPath(import.meta.url));
const fixture = (name: string) => JSON.parse(readFileSync(join(here, "..", "fixtures", "career", `${name}.json`), "utf8"));

const set = (cvar: string, name: string, cat: number, values: string, labels: string, value: string) => ({ cvar, name, cat, scope: 1, value, values, labels, visible: 1 });
const SETTINGS = [
  set("bot_difficulty", "Difficulty", 1, "0 1 2 3", "Easy|Normal|Hard|Expert", "2"),
  set("bot_chatter", "Voice callouts", 1, "normal minimal radio off", "Normal|Minimal|Radio only|Off", "normal"),
  set("gm_botchat", "Typed chat", 1, "0 1 2 3", "Off|Now and then|Normal|Chatty", "2"),
  set("gm_botstyle", "Style", 1, "0 1 2", "Careful|Balanced|Aggressive", "1"),
  set("bot_ls_plans", "Bots use tactics", 1, "0 1 2", "Never|Sometimes|Always", "1"),
  set("gm_micspam", "Mic spammers", 1, "0 1", "Off On", "1"),
  set("gm_micspam_bots", "How many bots", 1, "1 2 3", "Rare|Some|Lots", "1"),
  set("gm_micspam_rate", "How often they play", 1, "1 2 3", "Now and then|Often|Constantly", "1"),
  set("gm_micspam_music", "Music on the mic", 1, "1 0", "On Off", "1"),
  set("gm_micspam_sounds", "Sound spam", 1, "1 0", "On Off", "1"),
  set("mp_roundtime", "Round time", 2, "1.75 2 3 5", "1:45|2:00|3:00|5:00", "2"),
  set("mp_freezetime", "Freeze time", 2, "0 3 6", "None|3 s|6 s", "3"),
  set("mp_startmoney", "Start money", 2, "800 1600 4000 16000", "$800|$1600|$4000|$16000", "800"),
  set("mp_friendlyfire", "Friendly fire", 2, "0 1", "Off|On", "0"),
  set("mp_buytime", "Buy time", 2, "0.25 0.5 1", "15 s|30 s|1 min", "0.25"),
  set("gm_killsound", "Kill sounds", 3, "0 1", "Off|On", "1"),
  set("gm_blood", "More blood", 3, "0 1", "Off|On", "0"),
  set("gm_headshot_fx", "Headshot effect", 3, "0 1", "Off|On", "1"),
];
const MODES = ["classic Classic", "csdm Deathmatch", "gungame Gun Game", "hns Hide and Seek", "jailbreak Jailbreak", "surf Surf", "zombie Zombie Plague"].map((m) => ({ id: m.split(" ")[0], name: m.slice(m.indexOf(" ") + 1), desc: "Bomb and hostage maps, the way it's always been.", flags: "", own: false }));
const MAPS = ["de_dust2", "de_inferno", "de_nuke", "cs_office", "de_aztec", "de_train", "cs_italy", "surf_ski_2"].map((name, i) => ({ name, cat: name.split("_")[0], nav: true, thumb: null, by: "", source: "stock", fav: i < 2, hidden: false, recent: i }));
const player = (uid: number, name: string, team: string, bot: number, frags: number, deaths: number, host = 0) => ({ uid, name, team, bot, alive: 1, hp: 100, armor: bot ? 0 : 100, money: 2400, frags, deaths, god: 0, noclip: 0, frozen: 0, host, steamid: bot ? "BOT" : `STEAM_0:1:${1000 + uid}` });
const BOTS = ["Fudge", "Kevin", "xX_sn1per_Xx", "grandpa_joe", "Moose", "Tubby", "Rook", "Sauce", "Bishop"];
const live = (map: string, mode: string, humans: string[], bots: number, max: number) => ({
  online: true,
  state: { mode, map, nav: 1, career: 0, navbatch: 0, navleft: 0, bots, quota: bots, humans: humans.length, maxplayers: max, timeleft: 840, presets: 0, addons_pending: 0, version: "2.0.0", crashmap: "", preset: "", peaceful: 0, paused: 0, recording: 0, timelimit: 20 },
  modes: MODES,
  settings: SETTINGS,
  addons: [{ id: "quake", name: "Quake sounds", desc: "Announcer for multi-kills and streaks.", on: 1 }, { id: "parachute", name: "Parachute", desc: "Hold E while falling.", on: 0 }],
  addonsets: [],
  players: [...humans.map((n, i) => player(2 + i, n, i % 2 ? "T" : "CT", 0, 8 - i, 3, i === 0 ? 1 : 0)), ...BOTS.slice(0, bots).map((n, i) => player(20 + i, n, i % 2 ? "CT" : "T", 1, [12, 3, 9, 7, 5, 4, 8, 2, 6][i], 4))],
  presets: [],
  events: [],
  me: {},
});

// ---- the servers ---------------------------------------------------------------------------
const base = { error: null, imported: false, loner: true, ready: true, game: "cstrike", visibility: "listed", installed: ["core", "foundation", "amxx"], outdated: [], password: "", keep_running: false, tick_rate: 300 };
const SERVERS = [
  { ...base, id: "s1", name: "Dust2 only", state: "running", uptime: 8040, port: 27016, map: "de_dust2", maxplayers: 16, dir: "/fake/servers/dust2", address: "192.168.1.20:27016", connect: "192.168.1.20:27016", outdated: ["core", "foundation"] },
  { ...base, id: "s2", name: "Zombie night", game: "czero", state: "stopped", uptime: 0, port: 27017, map: "zm_ice_attack", maxplayers: 20, dir: "/fake/servers/zombie", address: "192.168.1.20:27017", connect: "192.168.1.20:27017", visibility: "unlisted", password: "brains" },
  { ...base, id: "s3", name: "Surf EU", state: "running", pending_restart: ["options"], uptime: 260000, port: 27015, map: "surf_ski_2", maxplayers: 24, dir: "/home/ls/surf", host: "203.0.113.7", address: "203.0.113.7:27015", connect: "surf.example.net:27015", public_address: "surf.example.net" },
  // made a minute ago: nothing set up yet (its Overview shows the next steps)
  { ...base, id: "s4", name: "My first server", state: "stopped", uptime: 0, port: 27018, map: "de_dust2", maxplayers: 16, dir: "/fake/servers/first", address: "192.168.1.20:27018", connect: "192.168.1.20:27018", visibility: "unlisted" },
  { ...base, id: "sh-0a1b2c3d", name: "Pals' pub", state: "running", uptime: 4000, port: 27015, map: "de_inferno", maxplayers: 12, dir: "", connect: "198.51.100.4:27015", shared: { role: "moderator", reachable: true } },
];
const SERVER_LIVE: Record<string, ReturnType<typeof live>> = {
  s1: live("de_dust2", "classic", ["Jinx", "pocket_aces", "Grandma"], 6, 16),
  s3: live("surf_ski_2", "surf", ["wave", "zz_top", "Mira", "Lucas", "nopechuck"], 0, 24),
  "sh-0a1b2c3d": live("de_inferno", "classic", ["ben", "lolo"], 4, 12),
};
const LOCAL = live("de_dust2", "classic", ["you"], 9, 16);
const report = (t: number, from: string, about: string, reason: string, done = false) => ({ t, from, from_id: `STEAM_0:1:${t % 997}`, about, about_id: `STEAM_0:0:${t % 991}`, reason, done, map: "de_dust2" });
const statRow = (pos: number, name: string, k: number, d: number, time: number) => ({ pos, rank: pos, name, auth: `STEAM_0:1:${1000 + pos}`, steam: true, k, d, kd: +(k / Math.max(1, d)).toFixed(2), hs: Math.round(k * 0.4), hs_pct: 40, acc: 22, shots: k * 9, hits: k * 2, dmg: k * 110, tk: 0, time, body: { head: 40, chest: 30, stomach: 10, arms: 10, legs: 10 }, bomb: { planted: 3, exploded: 1, defused: 2, defusing: 2 } });
const community = (open: number) => ({ settings: { filter: "stars", words: ["noob"], chatlog: true, reports: true, stats_bots: false }, gags: [{ id: "STEAM_0:0:4411", name: "loudmouth", until: 0, chat: true, voice: true }], now: 1765320000, open_reports: open, plugin: true, dedicated: true });
const REPORTS: Record<string, ReturnType<typeof report>[]> = {
  local: [report(1765300000, "Grandma", "xX_n00b_Xx", "spamming the mic")],
  s1: [report(1765310000, "Jinx", "aimbot_andy", "wallhack, follows through smoke"), report(1765312000, "pocket_aces", "loudmouth", "slurs in chat"), report(1765200000, "Jinx", "afk_alan", "afk all map", true)],
};

// ---- the server pages' tabs -------------------------------------------------------------------
// (only the Linux VPS has a host)
type Srv = (typeof SERVERS)[number] & { host?: string };
const linux = (srv: Srv | null | undefined) => !!srv?.host;
const ROTATION = { file: "mapcycle.txt", main: ["de_dust2", "de_inferno", "de_nuke", "cs_office", "de_train"], main_error: null, modes: { surf: ["surf_ski_2", "surf_mesa", "surf_utopia_v3"], zombie: ["zm_ice_attack", "zm_dust_world"] } };
const extras = (srv: Srv | null | undefined) => ({
  settings: {
    rotation_random: false,
    rtv_cycle: true,
    ads: { on: true, minutes: 4, random: false, prefix: "[LS]", messages: [{ text: "Welcome to {server}! Next map: {nextmap}", color: "green" }, { text: "Join our Discord: discord.gg/example", color: "default" }], credit: true },
    afk: { on: true, spec: 60, kick: 180 },
    ping: { on: false, max: 200, checks: 5 },
    fastdl: srv?.id === "s3" ? "https://surf.example.net/fastdl/" : "",
    joins: { on: true, country: true, skip_bots: true },
    votes: { kick: true, ban: false, percent: 60, min_players: 4, ban_minutes: 30, cooldown: 120, kick_bots: false },
    empty: { on: srv?.id === "s3", minutes: 10, map: srv?.id === "s3" ? "surf_ski_2" : "de_dust2", mode: srv?.id === "s3" ? "surf" : "classic" },
  },
  rotation: ROTATION,
  modes: MODES.map((m) => ({ id: m.id, name: m.name })),
  current_mode: srv?.id === "s3" ? "surf" : srv?.id === "s2" ? "zombie" : "classic",
  plugin: true,
  dedicated: !!srv,
  geoip: true,
  schedule: srv ? { on: srv.id === "s3", time: "05:00", needs_app: !linux(srv) } : null,
});
const welcome = { style: "builtin", note: "Be nice, no cheats, have fun. Type !rtv to vote for the next map.", html: null, url: null, max: 1500 };
const ABILITIES = { gear: ["owner", "admin", "vip"], hook: ["owner", "admin"], jump: ["owner", "admin", "vip"], respawn: ["owner", "admin"], noclip: ["owner"], god: ["owner"], tp: ["owner", "admin"], tag: ["owner", "admin", "moderator", "vip"], every_mode: false };
const admins = {
  people: [
    { id: "STEAM_0:1:1002", name: "Jinx", role: "admin", expires: null, note: "co-owner", expired: false },
    { id: "STEAM_0:1:1003", name: "pocket_aces", role: "moderator", expires: null, note: "", expired: false },
    { id: "STEAM_0:0:5521", name: "Grandma", role: "vip", expires: "2027-01-31", note: "donated in Nov", expired: false },
    { id: "STEAM_0:0:7710", name: "old_timer", role: "vip", expires: "2026-11-30", note: "", expired: true },
  ],
  donate: "https://ko-fi.com/example",
  perks: { armor: true, defuse: true, nades: false, money: 1000, tag: true, chat: true, host: false },
  abilities: ABILITIES,
  bans: [{ kind: "id", value: "STEAM_0:0:66613" }, { kind: "ip", value: "203.0.113.99" }],
  today: "2026-12-10",
  users_ini: true,
  seen: [
    { id: "STEAM_0:1:1002", name: "Jinx", aka: ["jinx_x"], first: 1760000000, last: 1765319000, visits: 88 },
    { id: "STEAM_0:0:5521", name: "Grandma", aka: [], first: 1762000000, last: 1765310000, visits: 31 },
    { id: "STEAM_0:0:66613", name: "aimbot_andy", aka: ["andy", "xX_andy_Xx"], first: 1765200000, last: 1765311000, visits: 2 },
  ],
};
const LISTS = { lists: { admins: ["s1", "s3"], bans: ["s1", "s3", "local:cstrike"], filter: [], welcome: [], messages: [] }, targets: [{ id: "local:cstrike", name: "Your game (CS 1.6)" }, { id: "local:czero", name: "Your game (Condition Zero)" }, { id: "s1", name: "Dust2 only" }, { id: "s2", name: "Zombie night" }, { id: "s3", name: "Surf EU" }] };
const track = (name: string, size: number, on = true, pack: string | null = null) => ({ name, size, on, kind: name.endsWith(".wav") ? "wav" : "mp3", pack, problem: null });
const sounds = (srv: Srv | null | undefined) => ({
  game: srv ? srv.game : mutable.game,
  hl: srv ? srv.dir : "/fake/Half-Life",
  dedicated: !!srv,
  setup: true,
  music: {
    installed: true,
    on: true,
    pools: [
      { id: "t", label: "Terrorists win", tracks: [track("t_win_guitar.mp3", 412000), track("t_win_drums.mp3", 380000, false)], on: 1, over: false },
      { id: "ct", label: "Counter-Terrorists win", tracks: [track("ct_win_brass.mp3", 455000), track("ct_win_synth.wav", 990000, true, "Round End Pack")], on: 2, over: false },
      { id: "any", label: "Either team", tracks: [track("round_end_classic.mp3", 300000)], on: 1, over: false },
    ],
    total: 2537000,
    limit: 8000000,
    good: 4000000,
    warn_total: 6000000,
    max: 32,
  },
  quake: { installed: true, on: true },
  announcer: "classic",
});
const PACKS = {
  packs: [
    { id: 41022, name: "Round End Pack", author: "beatsmith", kind: "music", about: "Ten short round-end tracks for both teams.", installed: true, url: "https://gamebanana.com/sounds/41022" },
    { id: 39811, name: "HD Weapon Sounds", author: "foley_fox", kind: "replace", about: "Crisper gunshots and reloads for every stock weapon.", installed: false, url: "https://gamebanana.com/sounds/39811", note: "Players hear it after downloading it once." },
  ],
  jobs: [],
};
const GB_SECTIONS: [string, string, [number, string][]][] = [
  ["maps", "Maps", [[1, "Defuse"], [2, "Hostage"], [3, "Surf"], [4, "Zombie"]]],
  ["skins", "Skins", [[10, "Rifles"], [11, "Pistols"], [12, "Knives"]]],
  ["players", "Players", [[20, "Terrorists"], [21, "Counter-Terrorists"]]],
  ["sounds", "Sounds", [[30, "Music"], [31, "Weapons"]]],
  ["sprays", "Sprays", []],
];
const gbItem = (id: number, name: string, author: string, type: string, likes: number, installed = false) => ({ id, name, author, type, image: null, likes, views: likes * 40, added: 1760000000 + id, installed });
const GB_PAGE = { items: [gbItem(1, "de_dust2_2x2", "mapper_mo", "Defuse", 820, true), gbItem(2, "surf_mesa", "slidy", "Surf", 640), gbItem(3, "cs_assault_hd", "remakes", "Hostage", 410), gbItem(4, "zm_dust_world", "brainz", "Zombie", 388), gbItem(5, "de_cbble_remake", "mapper_mo", "Defuse", 301), gbItem(6, "awp_india", "classic_maps", "Defuse", 256)], total: 6, done: true, page: 1, categories: GB_SECTIONS[0][2], section: "maps", sections: GB_SECTIONS };
const GB_INSTALLED = [
  { mod: 1, section: "maps", name: "de_dust2_2x2", author: "mapper_mo", url: "https://gamebanana.com/mods/1", date: 1764000000, maps: ["de_dust2_2x2"], files: 4, local: true, server: true, on: true },
  { mod: 51, section: "skins", name: "AK-47 Redline", author: "skinner", url: "https://gamebanana.com/mods/51", date: 1763000000, files: 3, local: true, server: false, on: true },
];
// (left_out: what gm_content says the game left out on that map, E5: LeftOut.tsx)
const SERVER_CONTENT = {
  items: [{ mod: 1, section: "maps" }],
  slots: {
    map: "de_dust2", mode: "classic", models: 212, sounds: 301, generic: 40, time: Math.floor(Date.now() / 1000) - 600,
    left_out: [
      { for: "weapon Plasma Rifle (plasma_rifle)", kind: "model", file: "models/ls/weapons/plasma_rifle/v_plasma.mdl", why: "broken", map_models: 31 },
      { for: "class Tank (tank)", kind: "model", file: "models/player/lstank/lstank.mdl", why: "full", map_models: 488 },
      { for: "class Tank (tank)", kind: "sound", file: "ls/classes/tank/stomp.wav", why: "full", map_models: 488 },
    ],
  },
  limit: 512,
  ours: 3,
};
const communityServer = (srv: Srv) => ({
  server: { id: srv.id, name: srv.name, remote: linux(srv), ready: true, game: srv.game },
  items: [
    { key: "map:br_valley", kind: "map", name: "br_valley", author: "you", url: "", maps: ["br_valley"], mode: "", on: true, there: true },
    { key: "map:ls_outpost", kind: "map", name: "ls_outpost", author: "Loner-Strike", url: "https://gamebanana.com/mods/2", maps: ["ls_outpost"], mode: "", on: false, there: false },
    { key: "mode:capture_flag", kind: "mode", name: "Capture the Flag", author: "flagbearer", url: "", maps: [], mode: "ctf", on: true, there: true },
  ],
});
const voiceSizes = [{ size: "base", bytes: 148e6, downloaded: true, recommended: true, slow: false }, { size: "small", bytes: 488e6, downloaded: false, recommended: false, slow: false }];
const voice = (srv: Srv) => ({ installed: true, installing: false, progress: 100, model_bytes: 148e6, remote: linux(srv), enabled: srv.id !== "s2", supported: true, running: srv.state === "running", error: null, log: srv.state === "running" ? ["rush b", "cover me", "follow me Fudge"] : [], setup: null, setup_failed: null, turn_on: [], outdated: false, choice: { lang: "auto", app_lang: "en", effective: "en", size: "base", sizes: voiceSizes, cores: 8 } });
const TIERS = [
  { tier: "light", model: "qwen2.5-1.5b", name: "Light", size: 1.1e9, downloaded: true, recommended: true, slow: false },
  { tier: "full", model: "qwen2.5-7b", name: "Full", size: 4.7e9, downloaded: false, recommended: false, slow: true },
];
// the app's two models (the Light one downloaded)
const SC_MODELS = TIERS.map((t) => ({ id: t.model, name: t.tier === "full" ? "Qwen 2.5 7B" : "Qwen 2.5 1.5B", size: t.size, speed: t.tier === "full" ? "slow" : "fast", good_at: t.tier === "full" ? "Longer, smarter replies" : "Quick banter", credit: "Qwen team", page: "https://huggingface.co/Qwen", mode: "chat", downloaded: t.downloaded, tier: t.tier }));
const chatty = (srv: Srv) =>
  linux(srv)
    ? { enabled: true, linux: true, running: true, model: "Qwen 2.5 1.5B", model_size: 1.1e9, credit: "Qwen team", page: "https://huggingface.co/Qwen", slots: 6, setup: null, setup_failed: null }
    : { enabled: srv.id === "s1", linux: false, running: srv.state === "running", model: "Qwen 2.5 1.5B", model_size: 1.1e9, model_id: "qwen2.5-1.5b", choice: { current: "light", tiers: TIERS, cores: 8, ram: 16 }, credit: "Qwen team", page: "https://huggingface.co/Qwen", supported: true, status: { state: srv.id === "s1" ? "ready" : "off", reason: null } };
// bot voices on a Linux server: the pack on, live lines never tested (a server here: the Bots page's)
const botvoice = (srv: Srv) =>
  linux(srv)
    ? { linux: true, pack: { on: true, voices: 245, bytes: 52994755 }, live: { on: false, state: "off", bytes: 2333984928, device: "auto", usableMs: 3000, pausedMs: null, test: null, page: "https://huggingface.co/Qwen/Qwen3-TTS-12Hz-1.7B-CustomVoice" }, setup: null, setup_failed: null }
    : { linux: false };
const hltv = (srv: Srv) => ({
  available: true,
  settings: { enabled: srv.id === "s1", port: srv.port + 5, delay: 30, max_spectators: 32, name: `${srv.name} TV`, password: "", record: true },
  default_name: `${srv.name} TV`,
  default_port: srv.port + 5,
  state: srv.id === "s1" ? "running" : "stopped",
  error: null,
  uptime: srv.id === "s1" ? 7900 : 0,
  connected: srv.id === "s1",
  spectators: srv.id === "s1" ? 2 : null,
  slots: srv.id === "s1" ? 32 : null,
  recording: srv.id === "s1" ? "auto-2612101830-de_dust2.dem" : null,
  server_running: srv.state === "running",
  remote: linux(srv),
  addresses: { computer: `127.0.0.1:${srv.port + 5}`, network: srv.host ? null : `192.168.1.20:${srv.port + 5}`, internet: srv.host ? `${srv.host}:${srv.port + 5}` : null },
  visibility: srv.visibility,
  demos: [{ name: "auto-2612091930-de_dust2.dem", size: 38e6, modified: 1765305000 }, { name: "auto-2612082100-de_inferno.dem", size: 52e6, modified: 1765220000 }],
  console: ["HLTV listening on port " + (srv.port + 5), "Recording to auto-2612101830-de_dust2.dem"],
});
const webstatus = (srv: Srv) => {
  const on = srv.id === "s3";
  return {
    host: srv.host ?? null,
    settings: { enabled: on, domain: on ? "surf.example.net" : "", origins: [], counter: true, mode: on ? "caddy" : "tunnel", fastdl: on },
    token_saved: false,
    own_tunnel: false,
    existing_tunnel: null,
    port: 8028,
    suggested_domain: srv.host ? "surf.example.net" : null,
    state: on ? "running" : "off",
    reason: null,
    live: on ? { online: true, name: srv.name, map: srv.map, players: 5, bots: 0, max_players: srv.maxplayers } : null,
    status_url: on ? "https://surf.example.net/status" : null,
    visit_url: on ? "https://surf.example.net/" : null,
    fastdl_url: on ? "https://surf.example.net/fastdl/" : null,
    discord: { live: on, busy: false, address: on ? "surf.example.net:27015" : null },
  };
};
const consoleLines = (srv: Srv) =>
  srv.state === "running"
    ? [`L 12/10/2026 - 18:30:01: Loading map "${srv.map}"`, "L 12/10/2026 - 18:30:02: Server cvars start", `L 12/10/2026 - 18:30:04: Started map "${srv.map}"`, 'L 12/10/2026 - 18:31:12: "Jinx<2><STEAM_0:1:1002><>" entered the game', 'L 12/10/2026 - 18:32:40: "Jinx<2><STEAM_0:1:1002><CT>" say "gg wp"']
    : ["Server stopped."];
const SECURITY = [
  { id: "ssh_keys", label: "SSH sign-in with keys only", ok: true, why: "Passwords are off for SSH.", fix: null },
  { id: "firewall", label: "Firewall on", ok: true, why: "Only the game, web status and SSH ports are open.", fix: null },
  { id: "updates", label: "Security updates install by themselves", ok: false, why: "unattended-upgrades isn't set up.", fix: "updates" },
];
const control = (srv: Srv) => ({
  members: [
    { id: "m1", name: "Jinx", role: "admin", steam: "STEAM_0:1:1002", added: "2026-11-20", seen: 1765319000, invited_by: "you", via_app: true },
    { id: "m2", name: "pocket_aces", role: "moderator", steam: "STEAM_0:1:1003", added: "2026-12-01", seen: 1765200000, invited_by: "Jinx" },
  ],
  invites: [{ id: "i1", role: "moderator", steam: "", expires: 1765400000, by: "you" }],
  addresses: srv.host ? [`${srv.host}:8030`] : ["192.168.1.20:8030"],
  port: 8030,
  listening: 8030,
  activity: [
    { id: "a1", at: 1765318000, who: "Jinx", member: "m1", role: "admin", path: "/api/community/gag", body: { name: "loudmouth" }, can_undo: true },
    { id: "a2", at: 1765310000, who: "pocket_aces", member: "m2", role: "moderator", path: "/api/admins/kick", body: { name: "afk_alan" } },
  ],
  // (only a Linux server's shared control is on the server itself)
  ...(srv.host ? { mode: "server" } : {}),
  url: srv.host ? "https://surf.example.net/control" : null,
  domain: srv.host ? "surf.example.net" : "",
  tunnel: false,
  reachable: true,
  reach_error: null,
});
const BOTSPRAYS = { items: [{ file: "ls_logo.png", name: "Loner-Strike logo", sample: true, on: true }, { file: "smiley.png", name: "Smiley", sample: true, on: true }, { file: "my_tag.png", name: "my_tag", sample: false, on: true }], max: 16, maxOwn: 8, side: 64 };
const SHARE = { installed: true, connected: true, claim: null, phase: "online", error: "", address: { host: "fuzzy-panda.playit.gg", ip: "147.185.221.10", port: 41234 }, account: "you@example.com", name: "Loner-Strike", password: "", method: "playit", tailscale: { installed: false }, port: 27015, shared_port: 27015 };
const browserRow = (address: string, name: string, map: string, players: number, bots: number, max: number, ping: number, last?: number) => ({ address, info: { name, map, game: "cstrike", players, bots, max_players: max, password: false, secure: true }, ping, answered: true, last_played: last });
const BROWSER = [
  browserRow("203.0.113.7:27015", "Surf EU | Loner-Strike", "surf_ski_2", 5, 0, 24, 38, 1765300000),
  browserRow("198.51.100.4:27015", "Pals' pub", "de_inferno", 2, 4, 12, 22, 1765310000),
  browserRow("192.0.2.55:27015", "Dust2 24/7 | Classic", "de_dust2", 18, 0, 32, 61),
  browserRow("192.0.2.80:27016", "Zombie Plague 5.0 [EU]", "zm_ice_attack", 14, 6, 26, 74),
];

// ---- what changes when you click ---------------------------------------------------------
const fresh = () => ({ game: "cstrike" as "cstrike" | "czero", overlay: { borderless: false, menu: true, key_on: true, key: "f9", keys: ["f8", "f9", "ins"], conflict: null as string | null, fullscreen: false, told_fullscreen: false }, phone: { enabled: true, address: "http://192.168.1.20:8027/?k=fake", qr: "" }, bots: 9, colorVision: process.env.LS_FAKE_CVD || "normal", autoRadar: true, radarFirst: 0, modeMoves: {} as Record<string, string> });
let mutable = fresh();
/** the Steam Deck's keyboard switch (deck.rs) and how often the page asked for the keyboard */
const deckFake = { keyboard: true, opened: 0 };
const QR = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 21 21"><rect width="21" height="21" fill="#fff"/><path d="M1 1h7v7H1zM13 1h7v7h-7zM1 13h7v7H1z" fill="#000"/><path d="M3 3h3v3H3zM15 3h3v3h-3zM3 15h3v3H3zM10 10h2v2h-2zM14 14h3v3h-3z" fill="#fff"/></svg>`;
mutable.phone.qr = QR;
/** Back to the start (a spec's next test). */
export function resetFake() {
  mutable = fresh();
  mutable.phone.qr = QR;
}
const career = fixture("more-full");
// (careerux: the careers list with the half-season career first, the others behind it)
const careerNew = fixture("fresh");
/** ?lsc: the career whose night is on now (the overlay's Career tab) */
const careerNight = fixture("calling");
// (careerux: the week-1 career gets the guide's step 2, someone waiting in the Locker room, and the
// Browser: the same Living world data as the other career, with an empty site and forum)
careerNew.career.events = [{ id: "strat", who: "nap", chan: "#clan", night: "scrim1", args: {}, answer: null }];
careerNew.waiting = 1;
// (careerux: a lived-in Browser and League for the preview: the forum's threads, fragwire.net's
// headlines and the rivalries from career-more-league.spec)
{
  const W5 = (2004 - 2000) * 2 * 40 + 5;
  const when = (week: number) => ({ year: 2004, season: "spring", week });
  const v = career;
  v.more.site.forum = [
    { id: `rumor${W5 - 2}`, title: "more.forum.rumor.0.title", args: { name: "Mara", them: "Rampage Gaming" }, posts: [{ who: "*", key: "more.forum.rumor.0", args: { name: "Mara", them: "Rampage Gaming" }, when: when(3) }] },
    { id: `claim${W5}`, title: "more.forum.claim.0.title", args: { tag: "aSc", name: "Sable" }, posts: [{ who: "escape", key: "more.forum.claim.0", args: { tag: "aSc", name: "Sable" }, when: when(5) }, { who: "nap", key: "more.forum.claim.1", args: { tag: "aSc", name: "Sable" }, when: when(5) }, { who: "admin", key: "more.forum.verdict.notProven", args: { name: "Sable" }, when: when(5) }] },
  ];
  v.more.site.news.push({ key: "more.news.claim", args: { tag: "aSc", name: "Sable", by: "Kinetic" }, when: when(5) }, { key: "more.news.derby", args: { a: "Ascension", b: "Rampage Gaming", us: 11, them: 13, map: "de_nuke" }, when: when(5) });
  const r = v.more.rivalry.rivals as { clan: string }[];
  const set = (id: string, o: object) => {
    const x = r.find((y) => y.clan === id);
    if (x) Object.assign(x, o);
  };
  set("ns", { heat: 84, active: true, label: "grudge", w: 1, l: 3, streak: -2, why: ["more.rivalry.why.assigned", "more.rivalry.why.closeLoss", "more.rivalry.why.claim"], moments: [{ key: "more.rivalry.moment.won", args: { us: 13, them: 11, map: "de_dust2", best: "Vex" }, year: 2003, season: "fall", week: 3 }] });
  set("cad", { heat: 45, active: true, label: "derby" });
}
careerNew.more = structuredClone(career.more);
careerNew.more.site.posts = [];
careerNew.more.site.forum = [];
careerNew.more.site.news = [];
careerNew.more.cups = { ...careerNew.more.cups, cup: null, history: [], wins: 0 };
const careerList = (() => {
  const l = fixture("list");
  // the half-season career first (week 5), then the same clan's brand-new career (week 1: the
  // first-week guide shows there)
  return { careers: [{ ...l.careers[0], id: career.career.id, week: career.career.week, name: "Ascension" }, { ...l.careers[0], name: "Ascension (new)" }] };
})();
/** the host's co-op panel: co-op on, Kev joined and in the five (career-coop.spec's fake host) */
const coopHost = {
  on: true, host: "You",
  settings: { wait: 3, pings: false, balance: true, binding: false, spectators: false, port: 27015, game_address: "" },
  friends: [{ id: "m1", name: "Kev", steam: true, player: { id: "coop-m1", name: "Kev", game_name: "[aSc]Kev", pos: "entry", gun: "ak47", age: 24, region: "uk", bench: false, human: true, form: "steady" }, seen: Math.floor(Date.now() / 1000) - 10, online: true, officer: false, version: "2.0.0", added: "2026-12-10 20:00", ready: null, measured: null }],
  invites: [], max_friends: 4, people: 2, cap: 10,
  reach: { addresses: ["203.0.113.40"], port: 27030 },
  ready: null, server: null,
  balance: { shift: 0, why: null, expected: null, start_up: false, started_up: false },
  votes: [], suggestions: [], offnights: [], former: [],
};

export function answer(path: string, post: boolean, body: Record<string, unknown> | null, target: string | null, o: { idle?: boolean; deck?: boolean; gameMode?: boolean; radar?: string | null; lsc?: boolean } = {}): unknown {
  const srv = target ? SERVERS.find((s) => s.id === target) : null;
  // Play > Practice (practice-fakes.ts)
  if (path.startsWith("/api/practice")) return practice(path, post, o);
  if (path.startsWith("/api/tools/community/")) {
    const d = drillCommunity(path, post, body);
    if (d !== undefined) return d;
  }
  // (http://127.0.0.1:5300/?overlay=1&lsc: a Career night on in your game, so the overlay window has
  // its Career tab: the career with a night being played, calling.json, round 8 of a scrim)
  if (o.lsc && path === "/api/career") return { careers: [{ ...careerList.careers[0], id: careerNight.career.id, name: "Ascension", tonight: true }] };
  if (o.lsc && path.startsWith(`/api/career/${careerNight.career.id}`)) return post ? { ok: true } : structuredClone(careerNight);
  // Career
  if (path === "/api/career") return careerList;
  if (path === "/api/career/world") return fixture("world");
  if (path === "/api/career/hall") return fixture("hall");
  if (path === "/api/coop/joined") return { joined: [], hall: [] };
  // (with co-op on the page checks reachability by itself: reachable here)
  if (path.startsWith("/api/career/") && path.endsWith("/coop")) return post ? ((body as { do?: string })?.do === "check" ? { ok: true, results: [{ address: "203.0.113.40", ok: true }] } : { ok: true }) : coopHost;
  if (path.startsWith("/api/career/")) {
    if (path.includes("/site-file/") || path.includes("/crest")) return { ok: true };
    if (path.startsWith(`/api/career/${careerNew.career.id}`)) {
      // (answering the Locker room: the message is answered, nobody waits)
      if (post && path.endsWith("/answer")) {
        const ev = careerNew.career.events[Number((body as { event?: number })?.event ?? 0)];
        if (ev) ev.answer = Number((body as { choice?: number })?.choice ?? 0);
        careerNew.waiting = careerNew.career.events.filter((e: { answer: unknown }) => e.answer == null).length;
      }
      return structuredClone(careerNew);
    }
    return structuredClone(career);
  }
  switch (path) {
    case "/api/app":
      return { version: "2.0.0", update: null, game: srv ? { id: srv.game, dir: srv.dir, hl: srv.dir, dedicated: true, installed: srv.installed, outdated: srv.outdated, unmanaged: [], unbuilt: [], others: [] } : { id: mutable.game, dir: `/fake/Half-Life/${mutable.game}`, hl: "/fake/Half-Life", dedicated: false, installed: ["core", "foundation", "amxx"], outdated: ["foundation"], unmanaged: [], unbuilt: [], others: [] }, bots: mutable.bots, lastmap: "de_dust2" };
    case "/api/state":
      if (srv) return SERVER_LIVE[srv.id] ?? { online: false, reason: "The server isn't running.", reason_key: "game.offline", game_open: false };
      // (http://127.0.0.1:5300/?idle: your game isn't hosting, so Quick play shows its start form)
      if (o.idle) return { online: false, reason: "The game isn't running.", reason_key: "game.offline", game_open: false };
      if (o.lsc) return { ...LOCAL, state: { ...LOCAL.state, lsc: 1 } };
      return LOCAL;
    case "/api/servers":
      return { servers: SERVERS };
    // What bots remember (botmemory.rs): two bots and your servers' switches
    case "/api/botmemory": {
      const now = Math.floor(Date.now() / 1000);
      const mo = (kind: string, map: string, days: number, good: boolean, detail = 0) => ({ kind, good, map, first: now - days * 86400, last: now - days * 86400, strength: 2, detail, until: now + (good ? 24 : 5) * 86400, text: "" });
      return {
        ok: true, game: true, on: true, you: "STEAM_0:1:42",
        bots: [
          { bot: "Sable", nickname: "clutch god", numbers: { feeling: 24, days: 4, killed_you: 3, you_killed: 7, last_seen: now - 86400, text: "" }, moments: [mo("clutch", "de_inferno", 3, true, 3), mo("kept", "de_dust2", 1, true, 1)] },
          { bot: "Mira", nickname: "", numbers: { feeling: -12, days: 2, killed_you: 5, you_killed: 1, last_seen: now - 2 * 86400, text: "" }, moments: [mo("broke", "de_aztec", 2, false, 1)] },
        ],
        servers: SERVERS.filter((x) => !x.shared).map((x) => ({ id: x.id, name: x.name, remote: !!x.host, on: true })),
      };
    }
    case "/api/setup/scan":
      return { installs: [{ hl: "/fake/Half-Life", kind: "steam", games: [{ id: "cstrike", name: "Counter-Strike 1.6", installed: true, components: ["core", "foundation", "amxx"], foreign: false }, { id: "czero", name: "Counter-Strike: Condition Zero", installed: true, components: ["core", "foundation", "amxx"], foreign: false }] }], catalog: [], native_mac: false };
    case "/api/maps":
      return MAPS;
    case "/api/app/start-options":
      return { mode: "classic", modes: MODES.map((m) => ({ ...m, settings: {} })) };
    case "/api/app/saved-settings":
      return post ? { ok: true } : { mode: "classic", map: "de_dust2", bots: mutable.bots, modes: MODES, settings: SETTINGS, addons: [], addonsets: [], foundation: true };
    // the game switch (sidebar CS 1.6 / CZ, Settings › Game): your game becomes the other one
    case "/api/servers/select":
      if (post && typeof body?.id === "string" && /^local:(cstrike|czero)$/.test(body.id)) mutable.game = body.id.slice(6) as "cstrike" | "czero";
      return { ok: true };
    case "/api/app/game":
      if (post && (body?.game === "cstrike" || body?.game === "czero")) mutable.game = body.game;
      return { ok: true };
    case "/api/app/saved-settings/bots":
      if (post && typeof body?.bots === "number") mutable.bots = body.bots;
      return { ok: true };
    // the Steam Deck (deck.rs): http://127.0.0.1:5300/?deck (Desktop Mode) or ?deck&gamemode
    case "/api/app/deck":
      if (post && typeof body?.keyboard === "boolean") deckFake.keyboard = body.keyboard;
      return { deck: !!o.deck, game_mode: !!o.gameMode, keyboard: deckFake.keyboard };
    case "/api/app/deck/keyboard":
      deckFake.opened += 1;
      return { ok: true };
    case "/api/app/overlay/settings":
      if (post) Object.assign(mutable.overlay, body ?? {});
      return mutable.overlay;
    case "/api/app/overlay":
      return { ok: true, open: true };
    case "/api/app/phone":
      if (post) mutable.phone.enabled = !!body?.enabled;
      return mutable.phone;
    // (where each mode is listed: mode-groups-fake.ts)
    case "/api/app/mode-groups":
      return modeGroupsAnswer(MODES.map((m) => m.id), mutable.modeMoves, post, body);
    case "/api/app/prefs":
      // (color vision: Settings › Accessibility; LS_FAKE_CVD starts the app in a mode)
      if (post && typeof body?.color_vision === "string") mutable.colorVision = body.color_vision;
      if (post && typeof body?.auto_radar === "boolean") mutable.autoRadar = body.auto_radar;
      return { auto_update: true, keep_servers: true, game_folders: ["/fake/Half-Life"], notify_joins: true, notify_helpers: true, auto_backups: true, auto_radar: mutable.autoRadar, color_vision: mutable.colorVision };
    // auto radar (tools/autoradar.rs): ?radar=working shows one being made; with ?radar=made one is
    // made 4 s after the first ask, for the "Made a radar for ..." note
    case "/api/tools/radar-auto": {
      if (o.radar === "made" && !mutable.radarFirst) mutable.radarFirst = Date.now();
      const made = o.radar === "made" && Date.now() - mutable.radarFirst > 4000 ? 1 : 0;
      return { on: mutable.autoRadar, working: o.radar === "working" && mutable.autoRadar ? "ze_dustwood_lb" : null, queued: 0, seq: made, made: made ? [{ seq: 1, map: "ze_dustwood_lb", at: 1765318000 }] : [] };
    }
    case "/api/app/storage":
      return { downloads: 120e6, pictures: 30e6, folder: "/fake/Loner-Strike" };
    case "/api/app/servers-folder":
      return { dir: null, default: "/fake/Loner-Strike/servers", mac: true };
    case "/api/mcp":
      return { enabled: true, changes: false, running: true, port: 8040, url: "http://127.0.0.1:8040/mcp", token: "ls_fake_token_0123456789", error: null, keep: true, port_pref: 8040, port_note: null, setups: [{ client: "claude-code", label: "Claude Code", kind: "stdio", where: "Terminal", text: "claude mcp add loner-strike -- /fake/Loner-Strike/loner-strike --mcp" }, { client: "claude-code", label: "Claude Code", kind: "http", where: "Terminal", text: "claude mcp add --transport http loner-strike http://127.0.0.1:8040/mcp" }], userOnly: ["Your passwords and the server console password", "Deleting servers, backups or your files", "Making a server public or turning on Shared control"], log: [{ n: 1, at: 1765318000, tool: "servers.list", detail: "4 servers", outcome: "done", note: "" }] };
    case "/api/extras":
      return extras(srv);
    case "/api/lists":
      return post ? { ok: true } : LISTS;
    case "/api/sounds":
      return sounds(srv);
    case "/api/sounds/packs":
      return PACKS;
    case "/api/gb/browse":
      return GB_PAGE;
    case "/api/gb/jobs":
      return [];
    case "/api/gb/installed":
      return GB_INSTALLED;
    case "/api/servercontent":
      return SERVER_CONTENT;
    case "/api/botsprays":
      return BOTSPRAYS;
    case "/api/mods/plugins":
      return { plugins: ["deathbeams.amxx", "rtv_plus.amxx"], packs: [] };
    case "/api/tools/plugins":
      return { game: "cstrike", compiler: true, compilerProblem: null, running: false, trying: [], folders: [{ id: "mine", name: "My plugins", files: [{ name: "deathbeams.sma" }] }] };
    case "/api/tools/studio/mode-settings":
      return { settings: [] };
    case "/api/tools/community/remix-updates":
      return { updates: [] };
    case "/api/setup/job":
      return { state: "idle", steps: [], progress: 0 };
    case "/api/safety/changed":
      return { files: [], usage: { bytes: 0, files: 0, versions: 0, cap: 500e6 } };
    case "/api/app/lan":
      return { ip: "192.168.1.20", port: 27015 };
    case "/api/app/direct":
      return { on: false, address: "198.51.100.23:27015", error: null, shared_address: false, port: 27015 };
    case "/api/share":
      return SHARE;
    case "/api/app/vlans":
      return { zerotier: "10.147.17.5" };
    case "/api/browser/list":
      return { servers: BROWSER, favorites: ["203.0.113.7:27015"] };
    case "/api/community/reports":
      if (post) return { reports: REPORTS[target ?? "local"] ?? [] };
      return { reports: REPORTS[target ?? "local"] ?? [] };
    case "/api/community":
    case "/api/community/settings":
      return community((REPORTS[target ?? "local"] ?? []).filter((r) => !r.done).length);
    case "/api/community/stats":
      return { players: [statRow(1, "Jinx", 412, 180, 90000), statRow(2, "pocket_aces", 301, 220, 61000), statRow(3, "Grandma", 150, 160, 40000)], bots_hidden: 9, updated: 1765320000, reset_pending: false, csx: true, rank_by: 0, online: true, has_file: true };
    case "/api/community/chat":
      return { lines: [{ t: 1765319000, id: "STEAM_0:1:1002", name: "Jinx", team: "CT", scope: "all", status: "", text: "gg wp" }, { t: 1765319100, id: "STEAM_0:1:1003", name: "pocket_aces", team: "T", scope: "team", status: "", text: "rush b" }], more: false };
    case "/api/backup/auto":
      return { on: true, dir: "/fake/backups", servers: [{ id: "s3", name: "Surf EU", newest: { at: 1765300000, bytes: 84e6 }, count: 7 }] };
    case "/api/crashes/summary":
      return { s1: { last24h: 0, warnings: 0 }, s3: { last24h: 1, warnings: 0 } };
    case "/api/smartchat":
      return { enabled: false, model: "qwen2.5-1.5b", supported: true, download: null, status: { state: "off", reason: null, running: null, trial: false }, models: SC_MODELS, servers: ["s1"], choice: { current: "light", tiers: TIERS, cores: 8, ram: 16 } };
    case "/api/playvoice":
      return { mode: "ptt", game: true, hosting: true, running: true, ready: true };
    case "/api/tools/community/library":
    case "/api/tools/community/origins":
      return { items: [], maps: {}, modes: {}, prefabs: {}, creatures: {}, pages: {}, updates: 0, waiting: 0 };
    case "/api/admins":
    case "/api/admins/bans":
      return post ? { ok: true } : admins;
    case "/api/welcome":
      return post ? { ok: true } : welcome;
  }
  // a server's own tabs (/api/servers/<id>/...)
  const tab = /^\/api\/servers\/([^/]+)\/([a-z]+)$/.exec(path);
  const of = tab ? SERVERS.find((s) => s.id === tab[1]) : null;
  if (tab && of && !post) {
    if (tab[2] === "console") return { lines: consoleLines(of) };
    if (tab[2] === "security") return { items: linux(of) ? SECURITY : [] };
    if (tab[2] === "chatty") return chatty(of);
    if (tab[2] === "botvoice") return botvoice(of);
    if (tab[2] === "voice") return voice(of);
    if (tab[2] === "hltv") return hltv(of);
    if (tab[2] === "webstatus") return webstatus(of);
  }
  if (/^\/api\/servers\/[^/]+\/webstatus\/health$/.test(path)) return { control: { ok: true }, fastdl: { ok: true }, discord: { live: { ok: true } } };
  const ctl = /^\/api\/control\/server\/([^/]+)$/.exec(path);
  if (ctl && !post) return control(SERVERS.find((s) => s.id === ctl[1]) ?? SERVERS[0]);
  const comm = /^\/api\/tools\/community\/server\/([^/]+)$/.exec(path);
  if (comm && !post) return communityServer(SERVERS.find((s) => s.id === decodeURIComponent(comm[1])) ?? SERVERS[0]);
  if (/^\/api\/roles\/server\/[^/]+\/applications$/.test(path) && !post)
    return { applications: [{ id: "ap1", state: "pending", discord_name: "frag_queen", steamid: "STEAM_0:0:88123", linked_on: "Surf EU", availability: "Evenings EU", reason: "Regular here for a year, happy to help keep it clean.", at: 1765300000 }] };
  if (/^\/api\/roles\/server\/[^/]+$/.test(path) && !post) return { claimed: true, official: false, owner_linked: true, owner_code: null, owner_code_expires: null, settings: { applications: true, discord_mods_decide: false, honor_supporters: true } };
  if (/^\/api\/servers\/[^/]+\/modes$/.test(path)) return { modes: MODES, mode: "classic" };
  // a new server's next steps: My first server has done none, Zombie night still needs an admin
  const ns = path.match(/^\/api\/servers\/([^/]+)\/next-steps$/);
  if (ns) {
    const todo: Record<string, string[]> = { s4: ["mode", "maps", "join", "admin"], s2: ["admin"] };
    const left = todo[ns[1]] ?? [];
    const steps = [["mode", "modes"], ["maps", "extras"], ["join", "join"], ["admin", "admins"]].map(([id, tab]) => ({ id, done: !left.includes(id), tab }));
    return { steps, done: left.length === 0 };
  }
  if (/^\/api\/servers\/[^/]+\/crashes/.test(path)) return { last24h: 0, total: 0, crashes: [], warnings: [], capture: "", alerts: { discord: false, discordLinked: false, local: true } };
  if (post) return { ok: true };
  return {};
}

/** The middleware: /api/* answered here, /thumb/* a 404 (the page draws its stand-ins). */
export function fakeApi(req: IncomingMessage, res: ServerResponse, next: () => void) {
  const url = new URL(req.url ?? "/", "http://x");
  if (url.pathname.startsWith("/thumb/")) {
    res.statusCode = 404;
    return res.end();
  }
  if (!url.pathname.startsWith("/api/")) return next();
  // (LS_MODEL_API: the game's own player models from a Tools dev server, for Career's portraits and
  // the 3D team view; without it they 404 and Career draws its stand-ins)
  if (url.pathname.startsWith("/api/tools/assets/model")) {
    const api = process.env.LS_MODEL_API;
    if (!api) {
      res.statusCode = 404;
      return res.end();
    }
    void fetch(api + url.pathname + url.search).then(async (r) => {
      res.statusCode = r.status;
      r.headers.forEach((v, k) => k !== "content-encoding" && k !== "content-length" && res.setHeader(k, v));
      res.end(Buffer.from(await r.arrayBuffer()));
    }, () => ((res.statusCode = 404), res.end()));
    return;
  }
  const target = (req.headers["x-target"] as string | undefined) || null;
  const post = req.method === "POST";
  let raw = "";
  req.on("data", (c) => (raw += c));
  req.on("end", () => {
    let body: Record<string, unknown> | null = null;
    try {
      body = raw ? JSON.parse(raw) : null;
    } catch {
      body = null;
    }
    // the page's own address says which fake: ?idle (your game not hosting), ?lsc (a Career night on)
    const page = new URL(String(req.headers.referer ?? "http://x/"), "http://x");
    const out = answer(url.pathname, post, body, target === "local" ? null : target, { idle: page.searchParams.has("idle"), deck: page.searchParams.has("deck"), gameMode: page.searchParams.has("gamemode"), radar: page.searchParams.get("radar"), lsc: page.searchParams.has("lsc") });
    res.setHeader("Content-Type", "application/json");
    res.end(JSON.stringify(out ?? {}));
  });
}
