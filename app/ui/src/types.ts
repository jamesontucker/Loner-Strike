// Shapes of what the app's local server returns (same protocol as the Python panel).
import { tr } from "./i18n";

export type LiveState = {
  mode: string;
  map: string;
  nav: number;
  career: number;
  /** a Career night is on (gm_scrim): Play's controls are locked */
  lsc?: number;
  navbatch: number;
  navleft: number;
  /** bots playing now */
  bots: number;
  /** the bot count asked for (the saved target); missing on older plugins, use `bots` then */
  quota?: number;
  humans: number;
  maxplayers: number;
  timeleft: number;
  presets: number;
  addons_pending: number;
  version: string;
  crashmap: string;
  preset: string;
  peaceful: number;
  paused: number;
  recording: number;
  timelimit: number;
  /** rounds won this map (newer plugins; 0 in modes without rounds) */
  rounds_t?: number;
  rounds_ct?: number;
  /** the map after this one ("" when it's this one again) */
  nextmap?: string;
  /** safe mode: a mode turned off after it stopped the server twice while starting ("" or missing: none) */
  safemode?: string;
  /** bots learning this map: percent done (-1 or missing: not learning), and what step */
  learn?: number;
  learnstep?: string;
};

export type Mode = { id: string; name: string; desc: string; flags: string; options: number };
export type Setting = {
  cvar: string;
  name: string;
  cat: number;
  scope: number;
  value: string;
  values: string;
  labels: string;
  visible: number;
};
export type Addon = { id: string; name: string; desc: string; on: number; loaded: number };
export type AddonSet = { addon: string; cvar: string; name: string; value: string; values: string; labels: string };
export type Player = {
  uid: number;
  name: string;
  team: "T" | "CT" | "SPEC" | string;
  bot: number;
  alive: number;
  hp: number;
  armor: number;
  money: number;
  frags: number;
  deaths: number;
  god: number;
  noclip: number;
  frozen: number;
  host: number;
  /** Jailbreak's warden (older plugins leave it out) */
  warden?: number;
  /** SteamID (STEAM_0:1:123), or STEAM_ID_LAN / BOT / VALVE_ID_LAN when there isn't one */
  steamid?: string;
};
export type Preset = { id: string; name: string; desc: string; mode: string; map: string; bots: number; user: number };
export type GameEvent = { seq: number; time: number; kind?: string; [k: string]: unknown };

export type Online = {
  online: true;
  state: LiveState;
  modes: Mode[];
  settings: Setting[];
  addons: Addon[];
  addonsets: AddonSet[];
  players: Player[];
  presets: Preset[];
  events: GameEvent[];
  me: { uid?: number; haspos?: number };
};
export type Offline = { online: false; reason: string; reason_key?: string; reason_args?: Record<string, string>; game_open?: boolean };
export type GameState = Online | Offline;

export type MapInfo = {
  name: string;
  title?: string;
  cat: string;
  nav: boolean;
  thumb: "shot" | "radar" | "lookup" | null;
  by: string;
  source: "stock" | "download" | "added" | "server";
  mod?: number;
  modName?: string;
  pack?: string[];
  fav: boolean;
  hidden: boolean;
  recent: number;
  /** a zm_ map that is an escape map from before ze_ (Zombie Escape lists it): why */
  zmEscape?: "known" | "name" | "content";
  /** only in the other game's maps folder: left out of lists unless asked for */
  other?: boolean;
  /** that game: "Condition Zero" or "Counter-Strike 1.6" */
  otherGame?: string;
  /** a map that crashes the game while it loads (maps.rs BROKEN_MAPS): why it's never played (it's hidden too) */
  broken?: string;
};

export type GbItem = { id: number; name: string; author: string; type: string; image: string | null; likes: number; views: number; added: number; installed: boolean; audio?: string | null };
export type GbSection = [string, string, [number, string][]];
export type GbPage = { items: GbItem[]; total: number; done: boolean; page: number; categories: [number, string][]; section?: string; sections?: GbSection[] };
export type GbFile = {
  id: number; file: string; size: number; downloads: number; added: number; supported: boolean; virus: boolean;
  contents?: string[]; replaces?: string[]; conflicts?: { path: string; mod: number; name: string }[]; listed?: boolean;
};
export type GbDetails = { id: number; name: string; author: string; type: string; text: string; images: string[]; files: GbFile[]; url: string; installed: unknown; section?: string; audio?: string | null; replaces?: string[] };
export type GbJob = { id: string; mod: number; file: number; state: string; message?: string; got?: number; size?: number; maps?: string[]; name?: string };

export type AppInfo = {
  version: string;
  update: { version: string; notes?: string } | null;
  game: {
    id: string; dir: string; hl: string; dedicated?: boolean; port?: number; installed?: string[]; outdated?: string[]; unmanaged?: string[]; unbuilt?: string[];
    /** the player's own game with another bot brain (brain) or a bot pack's files (files) in it: ForeignBots */
    foreign_bots?: { brain: boolean; files: string[] } | null;
    // the host's owner rights in their own game (game::owner_rights): null when fine
    owner_rights?: { users: "missing" | "changed" | "unreadable" | null; admin: "missing" | "off" | null } | null;
    /** the other game in the same Half-Life folder, set up and with parts waiting (Parity A) */
    others?: { id: string; dir: string; hl: string; outdated: string[] }[];
  } | null;
  bots?: number | null;
  lastmap?: string | null;
  /** updates were looked for since the app started (at start, or Check now): B11 */
  update_checked?: boolean;
};

export type PhoneInfo = { enabled: boolean; address?: string; url?: string; qr?: string; error?: string | null };

export type ServerInfo = {
  id: string;
  name: string;
  /** on another machine (a VPS): its address */
  host?: string | null;
  address?: string;
  /** a domain name (or IP, optionally with :port) pointing at it, shown in place of the IP */
  public_address?: string | null;
  /** the address shown and shared: the public address when set, else the machine's, else this
   *  computer's LAN address (never 127.0.0.1 unless lan_unknown) */
  connect?: string;
  /** on this computer, no public address, and its LAN address can't be told: say so, don't show one */
  lan_unknown?: boolean;
  /** on another machine: why it didn't answer last time (it's shown stopped meanwhile) */
  unreachable?: string | null;
  /** What waits for a restart, kept by the app so it survives reloads. Older apps send just
   *  true (new files went up to its machine: used after a restart or map change); newer ones
   *  say what: { files, options, hltv, sounds } (or a list of those words). See restartPending. */
  /** on another machine with a daily restart on: the app does the restart, so only while it's open */
  restart_needs_app?: boolean;
  /** on another machine: its service still has the old start options, written before the next start */
  service_stale?: boolean;
  /** why its service couldn't be written on its machine, when that's for the owner to put right
   *  (a folder of theirs linked where the game's fence won't follow) */
  service_problem?: string;
  /** live bot voice lines paused by the game while it's busy: its frame time (ms) */
  bot_voice_paused?: number | null;
  pending_restart?: boolean | RestartReason[] | Partial<Record<RestartReason, unknown>>;
  listen_ip?: string;
  extra_args?: string;
  tick_rate?: number;
  /** bots keep playing with nobody on (bot_join_after_player 0) */
  bots_when_empty?: boolean;
  /** the host picked that; otherwise it follows the visibility (on when listed) */
  bots_when_empty_set?: boolean;
  /** on this computer: keeps running after the app closes */
  keep_running?: boolean;
  /** notifications: someone joins; helpers (shared control) make a big change */
  notify_joins?: boolean;
  notify_helpers?: boolean;
  /** Loner-Strike's parts older than this app's ("core" plugins, "foundation" bot brain, mods) */
  outdated?: string[];
  /** those updates going in now; started again after (it was running); waiting its turn */
  updating?: boolean;
  restarts_after?: boolean;
  update_queued?: boolean;
  /** what that update is doing ("stopping", "installing", "machine", "uploading", "starting"...) and its setup job */
  update_phase?: string | null;
  update_job?: string | null;
  /** they go in by themselves once nobody is playing; not any more after failing too often */
  auto_update?: boolean;
  auto_update_stopped?: boolean;
  /** why its last update didn't go in */
  update_error?: { error: string } | null;
  /** a Linux server whose update didn't go in on its machine, its last good version not sent back
   *  yet: it stays stopped until that's done (put-back) or its files are reinstalled */
  send_back_owed?: boolean;
  /** a Linux server: other folders on its machine its game may read (maps kept elsewhere) */
  extra_folders?: string[];
  /** folders found linked from its folder: offered, allowed only if the owner says so */
  suggested_folders?: string[];
  /** links in its folder its game can't follow any more and that can't be allowed ("link -> where") */
  blocked_links?: string[];
  /** why it couldn't be sent back yet, as last tried */
  send_back_why?: string;
  /** its files being reinstalled now (Reinstall this server's files) */
  reinstalling?: boolean;
  /** on another machine, its bot brain update not in yet: uploads but settings wait for it */
  uploads_held?: boolean;
  /** on the Loner-Strike server list (Find servers) */
  ls_listed?: boolean;
  /** "Allow players with their own copy of the game" (Reunion on the server) */
  own_copies?: boolean;
  /** the owner's own Reunion (our setting off), checked: what isn't safe in its reunion.cfg */
  own_reunion?: { state: "safe" | "unsafe" | "unknown"; settings?: string[] } | null;
  /** the owner's claim from their own copy of the game, while there's one to tell */
  owner_claim?: { state: "waiting" | "claimed" | "refused" | "expired"; left?: number; id?: string; why?: string } | null;
  /** the join password ("" for none) */
  password?: string;
  /** component ids installed on it */
  installed?: string[];
  game: "cstrike" | "czero";
  port: number;
  visibility: "lan" | "unlisted" | "listed";
  map: string;
  maxplayers: number;
  ready: boolean;
  state: "running" | "stopped" | "crashed" | "setting-up" | "failed" | "checking";
  uptime: number;
  error: string | null;
  imported: boolean;
  loner: boolean;
  dir: string;
  /** a server a friend shared with you (control/): your role there, and whether their app answers */
  shared?: { role: "admin" | "moderator"; reachable: boolean; why?: string };
};
/** What can wait for a restart: new files on the machine, start options, HLTV's settings,
 *  sound changes (used from the next map). */
export type RestartReason = "files" | "options" | "hltv" | "sounds";
export type RestartPending = Record<RestartReason, boolean> & {
  /** the app says what waits (not just "new files"): what it says replaces the page's own guess */
  known: boolean;
};
/** What waits for a restart on a server, from what the app reports (any of its shapes). */
export function restartPending(s?: ServerInfo | null): RestartPending {
  const p = s?.pending_restart;
  const none = { files: false, options: false, hltv: false, sounds: false };
  if (!p) return { ...none, known: false };
  if (p === true) return { ...none, files: true, known: false };
  if (Array.isArray(p)) return { files: p.includes("files"), options: p.includes("options"), hltv: p.includes("hltv"), sounds: p.includes("sounds"), known: true };
  if (typeof p === "object") return { files: !!p.files, options: !!p.options, hltv: !!p.hltv, sounds: !!p.sounds, known: true };
  return { ...none, known: false };
}
/** Anything on a server waits for a restart. */
export const waitsForRestart = (s?: ServerInfo | null) => {
  const r = restartPending(s);
  return r.files || r.options || r.hltv || r.sounds;
};
export type ServerList = { selected: string; local: string | null; servers: ServerInfo[]; steamcmd: boolean };

/** The Admins page's list (GET /api/admins), the parts the Players page uses. */
export type AdminRole = "owner" | "admin" | "moderator" | "vip";
export type AdminPerson = { id: string; name: string; role: AdminRole; expires: string | null; note: string; expired: boolean };
export type SeenPlayer = { id: string; name: string; aka: string[]; first: number; last: number; visits: number };
export type AdminList = { people: AdminPerson[]; seen: SeenPlayer[]; bans: { kind: "id" | "ip"; value: string }[]; today: string; users_ini: boolean };
export type AdminReply = AdminList | { ok: false; error: string };

/** The host name shown for a server: its public address's name, else the VPS's IP (none for a server on this computer without one). */
export const serverHost = (s: ServerInfo) => (s.public_address ? s.public_address.split(":")[0] : s.host) ?? null;

/** The address players connect to, as shown and shared. */
export const serverAddress = (s: ServerInfo) => s.connect ?? s.address ?? `${s.host ?? "127.0.0.1"}:${s.port}`;

/** The bot count asked for: the saved target, or (older plugins) the bots playing. */
export const botTarget = (st: LiveState) => (typeof st.quota === "number" ? st.quota : st.bots);

/** A few words when fewer bots are playing than asked for: "3 of 10 playing", or, with
 *  nobody on and the bots waiting for someone, "Bots join when someone does". */
export function botsNote(st: LiveState): string | null {
  const target = botTarget(st);
  if (st.bots >= target) return null;
  if (st.humans === 0 && st.bots === 0) return tr("games:botsNote.waiting");
  return tr("games:botsNote.playing", { bots: st.bots, target });
}
