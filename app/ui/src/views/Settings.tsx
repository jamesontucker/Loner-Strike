import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useModeGroups } from "../modeGroups";
import { SideNav } from "../SideNav";
import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { useServerStartMode } from "../stores/serverStart";
import { currentTarget, getJson, isSharedId, options, postJson, sameValue, targetKey, useActions } from "../api";
import { PlayBases } from "./PlayBases";
import { ModeTables } from "./ModeTables";
import { BOT_STYLE_NOTE, BOT_STYLES } from "../games";
import { serverText, hasText, tr, useLang } from "../i18n";
import { reloadAppInfo, useAppInfo } from "../queries";
import { usePlayDrafts } from "../stores/playDraft";
import type { Addon, AddonSet, LiveState, Mode, Online, Setting } from "../types";
import { ModeVoteList } from "./ModeVote";
import { BusyButton, Info, LoadError, OptionsInfo, SectionHead, Segmented, Skeleton, useCommand, useConfirm, useToast } from "../ui";
import { modeDesc, modeDescOf, modeName } from "../gameText";

/** Text by cvar from rules:<group>.<cvar>, in the current language; undefined when there is none. */
function textFor(group: string): Record<string, string | undefined> {
  return new Proxy({} as Record<string, string | undefined>, {
    get: (_, k) => (typeof k === "string" && hasText(`rules:${group}.${k}`) ? tr(`rules:${group}.${k}`) : undefined),
  });
}
// Short explanations under settings, as in the old panel
// (in the rules namespace: notes.<cvar>; a setting without one has none)
const NOTES = textFor("notes");
// A "?" for settings whose name and choices don't explain them and that have no note
const INFO = textFor("info");

/** The catalog's key for a cvar: lowercase, as the script writes it (the game has PBR_Deathmatch). */
const msKey = (cvar: string) => cvar.toLowerCase();
/** A setting's name in the current language: modeSettings:<cvar>.name, written from the game's
 *  dictionary (GMS_<CVAR>) by scripts/i18n-game-to-app.py; else the name the game sends. */
const settingName = (s: Pick<Setting, "cvar" | "name">) => (hasText(`modeSettings:${msKey(s.cvar)}.name`) ? tr(`modeSettings:${msKey(s.cvar)}.name`) : s.name);
/** Its choices' labels ("|"-separated, in the order of its values) the same way, from
 *  modeSettings:<cvar>.options.<n> (GMS_<CVAR>_V); a label without one stays as the game sends it. */
const settingLabels = (s: Setting) =>
  options(s.values, s.labels).map(([, l], i) => (hasText(`modeSettings:${msKey(s.cvar)}.options.${i}`) ? tr(`modeSettings:${msKey(s.cvar)}.options.${i}`) : l)).join("|");

/** Settings the page shows as its own slider instead of in the list (Bots: Personality, Men and women, Talk vs type). */
export const SLIDER_SETTINGS = ["gm_personality", "gm_women", "gm_botvoice_talk"];
const listed = (s: Setting) => s.visible && !SLIDER_SETTINGS.includes(s.cvar);

/** Jump to's index of the game's settings (jumpSettings.ts): a setting's row as the pages show it
 *  (shown at all, its name, the words its filter finds it by) and its Rules section. */
export const settingRow = {
  listed,
  name: settingName,
  words: (s: Setting) => `${settingName(s)} ${NOTES[s.cvar] ?? ""} ${INFO[s.cvar] ?? ""} ${s.name} ${s.cvar}`,
  ruleTab: (cvar: string) => ruleTab(cvar),
  /** the next game's settings the pages show (as useSaved works them out: the mode's own, the style's) */
  shownSaved: (v: { mode?: string; modes?: Mode[]; settings?: Setting[]; foundation?: boolean }) =>
    (v.settings ?? []).filter((s) => s.visible && savedVisible(s, v.modes?.find((m) => m.id === v.mode), v.settings ?? [], !!v.foundation)),
  ruleTabLabel: (id: string) => (id === "mode" ? "" : tr(`rules:tabs.${RULE_TABS.find(([x]) => x === id)?.[1] ?? id}`)),
};

/** The game's scope for a setting saved per mode (0: not saved, 1: every mode, 2: this mode). */
const SCOPE_MODE = 2;
const SCOPE_EVERY = 1;
const playingName = (data: Online) => {
  const m = data.modes.find((x) => x.id === data.state.mode);
  return m ? modeName(m) : tr("rules:thisMode");
};
/** Whether every listed setting of a section is saved per mode, some are, or none. */
function scopeOf(data: Online, cat: number): "all" | "some" | "none" {
  const all = data.settings.filter((s) => s.cat === cat && listed(s));
  const per = all.filter((s) => s.scope === SCOPE_MODE).length;
  return !per ? "none" : per === all.length ? "all" : "some";
}
/** The page note's first part, the same on your game and on a server: where changes are saved. */
export function savedNote(data: Online, cat: number) {
  const scope = scopeOf(data, cat);
  const mode = playingName(data);
  return scope === "all" ? tr("rules:savedFor", { mode }) : scope === "some" ? tr("rules:savedSome", { mode }) : "";
}
/** Rules and Effects: the same words on your game and on servers. */
export const RULES_NOTE = (data: Online) => `${savedNote(data, 2)} ${tr("rules:rulesNote")}`.trim();
export const FUN_NOTE = (data: Online) => `${savedNote(data, 3)} ${tr("rules:funNote")}`.trim();

/** How long a picked value shows before the game's own answer wins regardless. */
const PENDING_MS = 3000;

/** Values just picked, per setting: shown instead of the polled one until the game
 *  reports the same value (or a few seconds pass), so a control doesn't jump back to
 *  the old value between the save and the next poll. */
export function usePending() {
  const picked = useRef(new Map<string, { v: string; at: number }>());
  const [, tick] = useState(0);
  const set = useCallback((k: string, v: string) => {
    picked.current.set(k, { v, at: Date.now() });
    tick((n) => n + 1);
    setTimeout(() => tick((n) => n + 1), PENDING_MS + 50);
  }, []);
  const clear = useCallback((k: string) => {
    picked.current.delete(k);
    tick((n) => n + 1);
  }, []);
  const value = (k: string, polled: string) => {
    const p = picked.current.get(k);
    if (!p) return polled;
    if (sameValue(polled, p.v) || Date.now() - p.at > PENDING_MS) {
      picked.current.delete(k);
      return polled;
    }
    return p.v;
  };
  return { set, clear, value };
}

/** The Rules page's tabs: the game's general settings by subject; anything else belongs to
 *  the mode (GunGame's weapon order, Zombie Plague's zombies, ...) and gets its own tab. */
const RULE_TABS: [string, string, string[]][] = [
  ["rounds", "rounds", ["mp_roundtime", "mp_freezetime", "mp_timelimit", "mp_maxrounds", "mp_winlimit", "mp_round_infinite", "mp_c4timer", "gm_nobomb", "gm_hostage_ai"]],
  ["teams", "teams", ["mp_friendlyfire", "mp_autoteambalance", "mp_limitteams", "mp_tkpunish", "mp_autokick"]],
  ["money", "money", ["mp_startmoney", "mp_buytime", "mp_buy_anywhere", "mp_free_armor", "mp_auto_reload_weapons", "mp_weapons_allow_map_placed"]],
  ["players", "players", ["mp_forcerespawn", "mp_respawn_immunitytime", "mp_forcecamera", "sv_alltalk", "mp_flashlight", "mp_falldamage", "mp_footsteps", "mp_scoreboard_showhealth", "mp_scoreboard_showmoney", "gm_welcome", "amx_language"]],
  ["voting", "voting", ["gm_rtv", "gm_modevote", "gm_modevote_every", "gm_moderotate"]],
];
const ruleTab = (cvar: string) => RULE_TABS.find(([, , cvars]) => cvars.includes(cvar))?.[0] ?? "mode";

// ---- editing a mode that isn't being played -----------------------------------------
// Live, the game itself says which settings a mode has (its plugins' cvars exist). For
// another mode the page uses what that mode showed the last time it was played, and for
// one it hasn't seen yet these rules (the same ones the Game Mode Menu applies).
const GG = ["gungame", "gungame_team", "gungame_solo"];
const DM = ["csdm", "csdm_ffa"];
const BR = ["br", "br_duo", "br_squads"];
const FAMILIES: [string, string[]][] = [
  ["mp_ls_vehicles", ["fun"]], ["bot_ls_drive", ["fun"]], ["ls_ammo_scarce", BR], ["ls_death_crates", BR], ["ls_squad_ff", ["br_duo", "br_squads"]], ["sv_maxvelocity", ["surf"]], ["gm_gg_", GG], ["gg_handicap_on", ["gungame", "gungame_solo"]], ["gg_bots_skipnade", ["gungame", "gungame_solo"]], ["gg_teamplay_", ["gungame_team"]], ["gg_", GG], ["gmdm_", DM], ["gm_zp_", ["zombie", "zp5", "ze"]], ["zp_spawn_delay", ["zombie"]], ["zp_zombie_health_scale", ["zombie"]], ["zp_zombie_speed_scale", ["zombie"]], ["zp_zombie_first_hp_multiplier", ["zp5"]], ["zp_zombie_first_hp", ["zombie"]], ["zp_human_speed", ["zombie"]], ["zp_nvg_give", ["zombie"]], ["zp_human_health", ["zombie"]], ["zp_nem_enabled", ["zombie"]], ["zp_surv_enabled", ["zombie"]], ["zp_sniper_chance", ["zp5"]], ["zp_assassin_enable", ["zp5"]], ["zp_lighting", ["zombie", "zp5"]], ["zp_gamemode_delay", ["zp5", "ze"]], ["zp_respawn_delay", ["zp5"]], ["zp_leap_zombies", ["zombie"]], ["zp_leap_zombie", ["zp5"]], ["zp_ammop_", ["zp5", "ze"]], ["zp_buy_custom_time", ["zp5", "ze"]], ["zp_nvision_zombie", ["zp5", "ze"]], ["zp_human_armor_default", ["zp5", "ze"]], ["zp_grenade_frost_duration", ["zp5", "ze"]], ["zp_remove_doors", ["zombie", "zp5"]], ["zp_knockback", ["zombie"]], ["zp_delay", ["zombie"]], ["zp_extra_items", ["zombie"]], ["zp_zombie_classes", ["zombie"]], ["zp_human_last_extrahp", ["zombie"]], ["zp_zombie_armor", ["zombie"]], ["zp_human_damage_reward", ["zombie"]], ["zp_", ["zombie", "zp5", "ze"]], ["gm_ze_", ["ze"]], ["gm_race_", ["race"]], ["gm_jb_", ["jailbreak"]],
  ["wc3_", ["war3"]], ["sh_", ["shero"]], ["hns_", ["hns", "hns_chase"]], ["pbmoves_", ["paintball"]], ["kz_", ["kreedz"]],
  ["deathrun_", ["deathrun"]], ["lst_", ["laststand"]], ["br_bleed", ["br_duo", "br_squads"]], ["br_lobby", ["br_duo", "br_squads"]], ["br_", ["br", "br_duo", "br_squads"]], ["dr_", ["deathrun"]], ["PBR_", ["paintball"]], ["bb_", ["basebuilder"]], ["gm_botbuild", ["basebuilder"]], ["sj_", ["soccerjam"]], ["fn_", ["deathrace"]], ["deathrace_", ["deathrace"]],
];
// (gamemodes.sma's MODE_FAMILIES is the same table: the game hides a row of another mode's
// family even while that mode's cvar is still registered from an earlier map)
/** Settings only for modes with a flag in modes.ini (the Game Mode Menu's SD_NeedFlag). */
const NEEDS_FLAG: Record<string, string> = { gm_weapons: "w", gm_gg_order: "g", gm_zp_specials: "z", mp_forcerespawn: "w", gm_autorespawn: "w" };
/** Modes a flagged setting shows in all the same (Racing's respawn after a crash). */
const FLAG_ALSO: Record<string, string[]> = { mp_forcerespawn: ["race"] };
/** General settings a mode replaces with its own or forces itself (gamemodes.sma's MODE_REPLACED). */
const REPLACED_IN: Record<string, string[]> = {
  gm_nobomb: [...GG, ...DM], mp_respawn_immunitytime: [...GG, ...DM, "paintball"], zp_deathmatch: ["ze"], mp_round_infinite: ["ze", "practice"],
  mp_maxrounds: ["match"], mp_timelimit: ["match"], mp_winlimit: ["match"], mp_flashlight: ["zombie", "zp5", "ze"],
  mp_roundtime: ["practice", "basebuilder"], mp_freezetime: ["practice"], mp_autoteambalance: ["practice"], mp_limitteams: ["practice"], mp_c4timer: ["practice"], gm_infammo: ["practice"], gm_hsonly: ["practice"],
  mp_startmoney: ["practice", ...BR], mp_buytime: ["practice", ...BR], mp_free_armor: BR, mp_buy_anywhere: ["laststand"], br_squad: ["br_duo", "br_squads"],
};

/** Per game or server: servers can have different mods. (v2: the lists games before 2.0's
 *  visibility fix showed had rows of other modes, and none of the rows added with it) */
const seenKey = (mode: string) => `ls.modeSettings2.${targetKey()}.${mode}`;
function seenSettings(mode: string): string[] | null {
  try {
    const v = JSON.parse(localStorage.getItem(seenKey(mode)) ?? "null");
    return Array.isArray(v) ? v : null;
  } catch {
    return null;
  }
}
/** Remembers which settings the mode being played shows, for editing it later from another. */
function rememberSettings(data: Online) {
  try {
    const list = data.settings.filter((s) => s.visible && s.scope === SCOPE_MODE).map((s) => s.cvar).sort();
    if (list.length) localStorage.setItem(seenKey(data.state.mode), JSON.stringify(list));
  } catch {
    /* no storage: the rules below still work */
  }
}
function belongsTo(s: Setting, mode: Mode): boolean {
  const seen = seenSettings(mode.id);
  if (seen) return seen.includes(s.cvar);
  if (REPLACED_IN[s.cvar]?.includes(mode.id)) return false;
  if (NEEDS_FLAG[s.cvar]) return mode.flags.includes(NEEDS_FLAG[s.cvar]) || !!FLAG_ALSO[s.cvar]?.includes(mode.id);
  const fam = FAMILIES.find(([prefix]) => s.cvar.startsWith(prefix));
  return !fam || fam[1].includes(mode.id);
}

/** Another mode's saved settings, for the Rules page's mode picker. */
type Editing = { mode: Mode; values: Record<string, string | null>; save: (cvar: string, value: string) => Promise<boolean> };

// ---- settings for the next game, without a game running -------------------------------
// The pages edit the files the game applies when it starts (saved.rs). The page gets the
// same shape as a game's state, with what a running game would show worked out here.

/** What saved.rs answers. */
type SavedView = { mode: string; map: string; bots: number | null; modes: Mode[]; settings: Setting[]; addons: Addon[]; addonsets: AddonSet[]; foundation: boolean; error?: string };
type SavedReply = { ok?: boolean; error?: string };

/** Changing the next game's settings instead of a running one's. */
export type Saved = {
  /** the mode the per-mode settings are for: the one the next game starts in, or one picked */
  mode: string;
  setMode: (id: string | null) => void;
  save: (cvar: string, value: string) => Promise<boolean>;
  setBots: (n: number) => Promise<boolean>;
  addon: (body: { id: string; on?: boolean; cvar?: string; value?: string }) => Promise<boolean>;
  reset: (what: "shared" | "mode") => Promise<boolean>;
};

/** The note on every page without a game: where the changes go (a server: when it starts). */
export let SAVED_NOTE = "";
const relabel = () => {
  SAVED_NOTE = tr("rules:savedNote");
};
export const savedNoteNow = () => (currentTarget() && !isSharedId(currentTarget()!) ? tr("rules:savedNoteServer") : SAVED_NOTE);
relabel();
useLang.subscribe(relabel);

/** Jailbreak rows and the row they follow (gamemodes.sma's jb_parent_on). */
const JB_PARENT: Record<string, string> = {
  gm_jb_lr_max: "gm_jb_lr", gm_jb_lr_types: "gm_jb_lr", gm_jb_special_chance: "gm_jb_special", gm_jb_special_max: "gm_jb_special",
  gm_jb_game_streak: "gm_jb_games", gm_jb_order_deadline: "gm_jb_auto_fd",
};
/** Settings that need Loner-Strike's game DLL (its ls_bot), as gamemodes.sma's setting_visible. */
const NEEDS_LS_DLL = ["gm_bf_salute", "gm_bf_look", "gm_bf_celebrate", "gm_botchat_stop", "mp_ls_vehicles", "bot_ls_drive"];
/** Whether a setting shows for the next game: setting_visible's rules, without a game to ask. */
function savedVisible(s: Setting, mode: Mode | undefined, all: Setting[], foundation: boolean): boolean {
  // a Jailbreak row that only matters while the one above it is on (gamemodes.sma's jb_parent_on)
  const parent = JB_PARENT[s.cvar];
  if (parent && Number(all.find((x) => x.cvar === parent)?.value || "1") === 0) return false;
  // the old SoccerJam ball helper only plays with the Original bots
  if (s.cvar === "sj_bots" && Number(all.find((x) => x.cvar === "gm_botstyle")?.value || "1") !== 0) return false;
  if (s.scope === SCOPE_MODE) return !mode || belongsTo(s, mode);
  // the server language is for dedicated servers (your own game follows the app's language)
  if (s.cvar === "amx_language") return !!currentTarget();
  // what the bots from elsewhere speak only matters when there are some (gamemodes.sma's setting_visible)
  if (s.cvar === "gm_botlang_other") return Number(all.find((x) => x.cvar === "gm_botlang_mix")?.value || "0") !== 0;
  if (NEEDS_LS_DLL.includes(s.cvar) && !foundation) return false;
  // Deathrun's old trap helper steps back while the bot brain (Loner-Strike's game DLL) plays Deathrun
  if (s.cvar.startsWith("dr_bot_") && foundation) return false;
  const style = Number(all.find((x) => x.cvar === "gm_botstyle")?.value || "1");
  // the style's own personalities replace the roster; its switches only matter with a style on
  if (s.cvar === "bot_profile_db") return style === 0;
  if ((/^gm_(hb|bf)_/.test(s.cvar) || s.cvar === "gm_personality" || s.cvar === "gm_botchat_stop") && style === 0) return false;
  // only Locked In, Gods, Hackers (with the bhop script) and Mixed lobby's Locked In players hop
  if (s.cvar === "gm_hb_bhop") return style >= 5 && style <= 8;
  // a hacking server's cheats (Hackers, 6), or the occasional hacker's in any other style
  const occasional = all.find((x) => x.cvar === "gm_hack_occasional")?.value === "1";
  if (s.cvar === "gm_hack_occasional") return style !== 0 && style !== 6;
  if (s.cvar.startsWith("gm_hack_")) return style === 6 || (style !== 0 && occasional);
  return true;
}

/** A game's state for pages that need one, from what the next game starts with. */
function savedState(v: SavedView): LiveState {
  // (no count saved yet: what Play starts a first game with)
  const bots = v.bots ?? 9;
  return {
    mode: v.mode, map: v.map, nav: 1, career: 0, navbatch: 0, navleft: 0, bots, quota: bots, humans: 0, maxplayers: 32, timeleft: -1, presets: 0,
    addons_pending: 0, version: "", crashmap: "", preset: "", peaceful: 0, paused: 0, recording: 0, timelimit: 0,
  };
}

/** Keeps Play's Start a game form in step with a change made here, so starting doesn't put
 *  back what the form had (it sends what was picked on it). Your own game only. */
function followOnPlay(gameId: string | undefined, cvar: string, value: string, otherMode: boolean) {
  if (!gameId || currentTarget()) return;
  const { drafts, set } = usePlayDrafts.getState();
  const d = drafts[gameId];
  if (!d) return;
  if (cvar === "bot_quota") return set(gameId, { bots: Number(value) });
  // (a mode's own setting changed for a mode other than the one the form starts in: not the form's)
  if (!(cvar in d.changed) || otherMode) return;
  set(gameId, { changed: { ...d.changed, [cvar]: value } });
}

/** The next game's settings for the pages to edit, and how to change them. */
export function useSaved() {
  const toast = useToast();
  const qc = useQueryClient();
  const gameId = useAppInfo().data?.game?.id;
  // your own game starts in the mode on Play's form, a server in the one it ran last
  const draftMode = usePlayDrafts((s) => (gameId && !currentTarget() ? s.drafts[gameId]?.mode : undefined));
  // (a stopped server: the mode picked in Start in on its page, stores/serverStart.ts)
  const startMode = useServerStartMode((s) => (currentTarget() ? s.mode[currentTarget()!] : undefined));
  const [picked, setPicked] = useState<string | null>(null);
  const want = picked ?? draftMode ?? startMode ?? "";
  const q = useQuery({
    queryKey: ["savedSettings", targetKey(), want],
    queryFn: () => getJson<SavedView>(`/api/app/saved-settings${want ? `?mode=${encodeURIComponent(want)}` : ""}`),
    // another mode picked: the page stays while its settings load
    placeholderData: (prev) => prev,
  });
  const v = q.data && !q.data.error && Array.isArray(q.data.settings) ? q.data : null;
  const send = async (path: string, body: unknown) => {
    const r = await postJson<SavedReply>(path, body).catch((): SavedReply => ({ error: tr("rules:unreachable") }));
    if (r.error) toast(serverText(r), true);
    await Promise.all([qc.invalidateQueries({ queryKey: ["savedSettings", targetKey()] }), qc.invalidateQueries({ queryKey: ["startOptions"] }), qc.invalidateQueries({ queryKey: ["modeSettings", targetKey()] })]);
    return !r.error;
  };
  // (while a picked mode loads, the old one's view stays on screen: edits go to the picked one)
  const mode = q.isPlaceholderData ? want : v?.mode ?? want;
  const data: Online | null = v && {
    online: true,
    state: savedState(v),
    modes: v.modes,
    settings: v.settings.map((s) => ({ ...s, visible: savedVisible(s, v.modes.find((m) => m.id === v.mode), v.settings, v.foundation) ? 1 : 0 })),
    addons: v.addons,
    addonsets: v.addonsets,
    players: [],
    presets: [],
    events: [],
    me: {},
  };
  const saved: Saved = {
    mode,
    setMode: setPicked,
    save: async (cvar, value) => {
      const ok = await send("/api/app/saved-settings", { mode, cvar, value });
      // (the form starts in its own mode, or without one the mode the game ran last)
      const otherMode = v?.settings.find((s) => s.cvar === cvar)?.scope === SCOPE_MODE && (draftMode ? draftMode !== mode : picked !== null);
      if (ok) followOnPlay(gameId, cvar, value, otherMode);
      return ok;
    },
    setBots: async (n) => {
      const ok = await send("/api/app/saved-settings/bots", { bots: n, ...(mode ? { mode } : {}) });
      if (ok) {
        followOnPlay(gameId, "bot_quota", String(n), false);
        reloadAppInfo();
      }
      return ok;
    },
    addon: (body) => send("/api/app/saved-settings/addon", body),
    reset: (what) => send("/api/app/saved-settings/reset", { what, mode }),
  };
  return { q, error: q.data?.error, data, saved };
}

/** A page for the next game: loads what it starts with, then shows the page with it. */
export function WithSaved({ title, children }: { /** left out: the page has its heading already */ title?: string; children: (data: Online, saved: Saved) => ReactNode }) {
  const { q, error, data, saved } = useSaved();
  if (data) return <>{children(data, saved)}</>;
  return (
    <div className="stack">
      {title && <SectionHead title={title} note={savedNoteNow()} />}
      {error ? <p className="muted">{error}</p> : q.isError ? <LoadError text={tr("rules:loadSavedFailed")} onRetry={() => q.refetch()} /> : <Skeleton rows={4} />}
    </div>
  );
}

/** Settings shown together under their own heading, in the order `cvars` lists them (the Bots
 *  page's sections: Talking with AI Conversation as `extra`, Weapons, ...). `rest` takes the
 *  settings no section names: "mode" the ones saved per mode, "other" the rest. A section
 *  without a `title` is headed by the mode's name. `searchOnly`: settings that live elsewhere (the
 *  Bots page's AI & voice tab), still found by the filter. `words`: what else the filter finds the
 *  section's `extra` by. */
export type SettingsGroup = { id: string; cvars: string[]; title?: string; note?: string; extra?: ReactNode; rest?: "mode" | "other"; searchOnly?: boolean; words?: string };

export function SettingsList({ data, cat, refresh, q = "", tab, editing, saved, groups }: { data: Online; cat: number; refresh: () => void; q?: string; tab?: string; editing?: Editing; saved?: Saved; groups?: SettingsGroup[] }) {
  const run = useCommand(refresh);
  const { run: act, busy } = useActions();
  const key = (cvar: string) => `settings:${targetKey()}:${saved ? `saved:${saved.mode}` : editing ? editing.mode.id : "live"}:${cvar}`;
  const pending = usePending();
  const pick = (s: Setting, v: string) => act(key(s.cvar), async () => {
    pending.set(s.cvar, v);
    // no game: into the next game's files; another mode's own settings go to its saved
    // file; settings shared by every mode change live
    const ok = saved ? await saved.save(s.cvar, v) : editing && s.scope === SCOPE_MODE ? await editing.save(s.cvar, v) : await run("gm_set", [s.cvar, v], true);
    if (!ok) pending.clear(s.cvar);
  }, editing ? tr("rules:changingFor", { name: settingName(s), mode: modeName(editing.mode) }) : tr("rules:changing", { name: settingName(s) }));
  const all = editing
    ? // another mode: its own saved settings, and the ones every mode shares (as they are now)
      data.settings.filter((s) => s.cat === cat && !SLIDER_SETTINGS.includes(s.cvar) && (s.scope === SCOPE_MODE ? belongsTo(s, editing.mode) : s.scope === SCOPE_EVERY && listed(s)))
    : data.settings.filter((s) => s.cat === cat && listed(s));
  const words = q.trim().toLowerCase().split(/\s+/).filter(Boolean);
  // a search looks through every tab
  const list = all.filter((s) => words.length > 0 || !tab || ruleTab(s.cvar) === tab).filter((s) => {
    const text = `${settingName(s)} ${NOTES[s.cvar] ?? ""} ${settingLabels(s)} ${s.name}`.toLowerCase();
    return words.every((w) => text.includes(w));
  });
  // with some settings per mode and some not, the per-mode ones carry the mode's name
  const markMode = !editing && scopeOf(data, cat) === "some";
  const mode = playingName(data);
  if (!all.length) return <p className="muted">{tr("rules:nothingHere")}</p>;
  // a tab whose only content is below the list (Voting's mode list)
  if (tab && !words.length && !list.length) return null;
  const found = (g: SettingsGroup) => words.length > 0 && !!g.words && words.every((w) => g.words!.toLowerCase().includes(w));
  if (!list.length && !groups?.some(found)) return <p className="muted">{tr("rules:noMatch", { q: q.trim() })}</p>;
  const row = (s: Setting) => {
        const value = pending.value(s.cvar, editing && s.scope === SCOPE_MODE ? (editing.values[s.cvar] ?? "") : s.value);
        const style = s.cvar === "gm_botstyle";
        // with Personality at Plain the bots hardly talk, so the lobby's mood has nothing to show in
        const personality = data.settings.find((x) => x.cvar === "gm_personality");
        const moodOff = s.cvar === "gm_mood" && !!personality && Number(pending.value("gm_personality", personality.value)) === 0;
        const note = moodOff ? tr("rules:moodOff") : style ? BOT_STYLE_NOTE[value] : NOTES[s.cvar];
        // our own names for the bot styles (the game's menu has older ones)
        const labels = style ? options(s.values, s.labels).map(([v, l]) => BOT_STYLES.find(([id]) => id === v)?.[1] ?? l).join("|") : settingLabels(s);
        return (
          <div className="setting" key={s.cvar} data-cvar={s.cvar}>
            <div className="name">
              {settingName(s)}
              {INFO[s.cvar] && !NOTES[s.cvar] && <Info text={INFO[s.cvar]} />}
              {markMode && s.scope === SCOPE_MODE && <span className="tag scope-tag" title={tr("rules:savedForOnly", { mode })}>{mode}</span>}
              {editing && s.scope === SCOPE_EVERY && <span className="tag scope-tag" title={tr("rules:everyModeInfo")}>{tr("rules:everyMode")}</span>}
              {note && <span className="note">{note}</span>}
            </div>
            {style ? (
              // (bot style: a dropdown in order of difficulty, Original first - too many for buttons)
              <label className="sort style-pick">
                <select aria-label={settingName(s)} value={value} disabled={busy(key(s.cvar))} onChange={(e) => pick(s, e.target.value)}>
                  {BOT_STYLES.filter(([v]) => options(s.values, s.labels).some(([id]) => id === v)).map(([v, l]) => (
                    <option key={v} value={v}>{l}</option>
                  ))}
                </select>
                <OptionsInfo name={settingName(s)} current={value} options={BOT_STYLES.filter(([v]) => options(s.values, s.labels).some(([id]) => id === v)).map(([v, l]) => ({ value: v, label: l, note: BOT_STYLE_NOTE[v] }))} />
              </label>
            ) : options(s.values, labels).length > 12 ? (
              // (too many for buttons, like the bots' language: a dropdown)
              <label className="sort style-pick">
                <select aria-label={settingName(s)} value={value} disabled={busy(key(s.cvar))} onChange={(e) => pick(s, e.target.value)}>
                  {options(s.values, labels).map(([v, l]) => (
                    <option key={v} value={v}>{l}</option>
                  ))}
                </select>
              </label>
            ) : (
              <Segmented label={settingName(s)} values={s.values} labels={labels} current={value} disabled={busy(key(s.cvar)) || moodOff} onPick={(v) => pick(s, v)} />
            )}
          </div>
        );
  };
  if (!groups?.length) return <div className="settings">{list.map(row)}</div>;
  const groupOf = (s: Setting) =>
    groups.find((g) => g.cvars.includes(s.cvar)) ?? groups.find((g) => g.rest === (s.scope === SCOPE_MODE ? "mode" : "other")) ?? groups.find((g) => g.rest === "other");
  const at = (g: SettingsGroup, s: Setting) => (g.cvars.includes(s.cvar) ? g.cvars.indexOf(s.cvar) : g.cvars.length + list.indexOf(s));
  const loose = list.filter((s) => !groupOf(s));
  return (
    <>
      {groups.map((g) => {
        const rows = list.filter((s) => groupOf(s) === g).sort((a, b) => at(g, a) - at(g, b));
        // (a search that finds none of a section leaves its heading out)
        if (g.searchOnly && !words.length) return null;
        if (!rows.length && !found(g) && (words.length > 0 || !g.extra)) return null;
        const title = g.title ?? (editing ? modeName(editing.mode) : mode);
        return (
          <section className="settings-group" aria-label={title} key={g.id} data-group={g.id}>
            <h3>{title}</h3>
            {g.note && <p className="muted small-note">{g.note}</p>}
            {rows.length > 0 && <div className="settings">{rows.map(row)}</div>}
            {g.extra}
          </section>
        );
      })}
      {loose.length > 0 && <div className="settings">{loose.map(row)}</div>}
    </>
  );
}

export function SettingsPage({
  title,
  note,
  data,
  cat,
  refresh,
  children,
  pickMode = false,
  saved,
  docs,
  groups,
  headed = false,
}: {
  title: string;
  note: string;
  data: Online;
  cat: number;
  refresh: () => void;
  children?: ReactNode;
  /** a picker for editing another mode's saved settings */
  pickMode?: boolean;
  /** no game running: the next game's settings */
  saved?: Saved;
  /** the docs.html section for the Docs button */
  docs?: string;
  /** settings shown in sections, each under its heading (SettingsList) */
  groups?: SettingsGroup[];
  /** the page has its heading already (Bots, over its tabs): only the note here */
  headed?: boolean;
}) {
  const [q, setQ] = useState("");
  // (the modes in their groups, as every mode list: modeGroups.ts)
  const modeGroups = useModeGroups();
  const [picked, setPicked] = useState<string | null>(null);
  // the mode being edited: the one being played unless another is picked
  const [editId, setEditId] = useState<string | null>(null);
  const toast = useToast();
  const qc = useQueryClient();
  const playing = data.state.mode;
  // (what the next game would show is worked out here, so only a game's own list is kept)
  useEffect(() => {
    if (!saved) rememberSettings(data);
  }, [data, saved]);
  const other = !saved && pickMode && editId && editId !== playing ? data.modes.find((m) => m.id === editId) : undefined;
  const otherCvars = other ? data.settings.filter((s) => s.cat === cat && s.scope === SCOPE_MODE && belongsTo(s, other)).map((s) => s.cvar) : [];
  const savedQ = useQuery({
    queryKey: ["modeSettings", targetKey(), other?.id, cat],
    queryFn: () => getJson<{ values?: Record<string, string | null>; error?: string }>(`/api/app/mode-settings?mode=${encodeURIComponent(other!.id)}&cvars=${otherCvars.join(",")}`),
    enabled: !!other,
  });
  const editing: Editing | undefined = other && {
    mode: other,
    values: savedQ.data?.values ?? {},
    save: async (cvar, value) => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/app/mode-settings", { mode: other.id, cvar, value }).catch(() => ({ error: tr("rules:unreachable") }) as { ok?: boolean; error?: string });
      if (r.error) toast(serverText(r), true);
      await qc.invalidateQueries({ queryKey: ["modeSettings", targetKey(), other.id] });
      return !r.error;
    },
  };
  const shown = editing
    ? data.settings.filter((s) => s.cat === cat && (otherCvars.includes(s.cvar) || (s.scope === SCOPE_EVERY && listed(s))))
    : data.settings.filter((s) => s.cat === cat && listed(s));
  const count = shown.length;
  // Rules: tabs by subject, the mode's own settings first; tabs with nothing to set are left out
  const tabs: [string, string][] =
    cat === 2
      ? ([["mode", other ? modeName(other) : playingName(data)], ...RULE_TABS.map(([id, label]) => [id, tr(`rules:tabs.${label}`)])] as [string, string][]).filter(
          ([id]) => (id === "voting" && !editing) || shown.some((s) => ruleTab(s.cvar) === id),
        )
      : [];
  const tab = tabs.length ? (tabs.find(([id]) => id === picked) ?? tabs[0])[0] : undefined;
  const searching = q.trim().length > 0;
  const headNote = editing ? tr("rules:editingNote", { mode: modeName(editing.mode) }) : saved ? `${savedNoteNow()} ${note}`.trim() : note;
  return (
    <div className="stack">
      <div>
        {headed ? <p className="muted page-note">{headNote}</p> : <SectionHead docs={docs} title={title} note={headNote} />}
        {children}
      </div>
      <div className="stack-tight">
        {pickMode && data.modes.length > 1 && (
          <label className="sort mode-pick">
            <span>{tr("rules:settingsFor")}</span>
            <select
              value={other ? other.id : playing}
              onChange={(e) => {
                if (saved) saved.setMode(e.target.value);
                else setEditId(e.target.value === playing ? null : e.target.value);
                setPicked(null);
              }}
            >
              {modeGroups.group(data.modes, (m) => m).map((g) => {
                const opts = g.items.map((m) => <option key={m.id} value={m.id}>{m.id === playing && !saved ? tr("rules:playingNow", { mode: modeName(m) }) : modeName(m)}</option>);
                return g.id ? <optgroup key={g.id} label={g.label}>{opts}</optgroup> : opts;
              })}
            </select>
            <OptionsInfo name={tr("mods:gameMode")} current={other ? other.id : playing} options={modeGroups.group(data.modes, (m) => m).flatMap((g) => g.items.map((m) => ({ value: m.id, label: modeName(m), note: modeDesc(m) || modeDescOf(m.id), group: g.label || undefined })))} />
          </label>
        )}
        {count > 6 && (
          <input className="search full" type="search" placeholder={tr("rules:filter", { count, example: tr(`rules:filterExamples.${FILTER_EXAMPLES[cat] ?? "other"}`) })} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tr("rules:filterLabel")} />
        )}
        {/* the sections down the left (while a filter is typed, the matches from all of them) */}
        <PartsNav on={tabs.length > 1 && !searching} label={tr("rules:sections", { title })} items={tabs} current={tab ?? ""} onPick={setPicked}>
        {editing && savedQ.data?.error ? (
          <p className="muted">{savedQ.data.error}</p>
        ) : editing && savedQ.isLoading ? (
          <p className="muted"><span className="spinner" aria-hidden="true" />{tr("rules:loadingMode", { mode: modeName(editing.mode) })}</p>
        ) : (
          <SettingsList data={data} cat={cat} refresh={refresh} q={q} tab={tab} editing={editing} saved={saved} groups={groups} />
        )}
        {cat === 2 && !editing && (tab === "voting" || searching) && <ModeVoteList data={data} />}
        {/* a hosted server's Base Builder: the bases you saved in Play, there too (savedbases.rs) */}
        {cat === 2 && !searching && tab === "mode" && (other ? other.id : saved ? saved.mode : playing) === "basebuilder" && hostedServer() && <PlayBases server={hostedServer()!} />}
        {/* the mode's tables: classes, item costs, heroes, loot (modetables.rs) */}
        {cat === 2 && !searching && tab === "mode" && <ModeTables mode={other ? other.id : saved ? saved.mode : playing} />}
        </PartsNav>
      </div>
    </div>
  );
}

/** The open server when it's one of your own hosted ones (not your game, nor a friend's shared one) */
const hostedServer = () => {
  const t = currentTarget();
  return t && !isSharedId(t) ? t : null;
};

/** Rules and Effects with no game running: the next game's settings. */
/** The filter box's examples: settings that are on that page (Bots, Rules, Effects). */
const FILTER_EXAMPLES: Record<number, string> = { 1: "1", 2: "2", 3: "3" };

export function SavedSettingsPage({ cat }: { cat: 2 | 3 }) {
  const title = cat === 2 ? tr("rules:rules") : tr("rules:fun");
  return (
    <WithSaved title={title}>
      {(data, saved) => (
        <div className="stack">
          {/* where the round buttons are with a game: what they need (as Bots says for its buttons) */}
          <SettingsPage title={title} note={savedNote(data, cat)} data={data} cat={cat} refresh={() => undefined} pickMode saved={saved}>
            {cat === 2 && <p className="muted small-note">{tr("rules:roundButtonsNote")}</p>}
          </SettingsPage>
          {/* the reset, last and in its own panel, as Bots' and Mods' are */}
          {cat === 2 && <MatchButtons refresh={() => undefined} data={data} saved={saved} />}
        </div>
      )}
    </WithSaved>
  );
}

/** Restart / end the round / more time, for the Rules page. Without a game, only the reset (a panel at the page's foot). */
export function MatchButtons({ refresh, data, saved }: { refresh: () => void; data?: Online; saved?: Saved }) {
  const mode = data ? playingName(data) : tr("rules:thisMode");
  const ask = useConfirm();
  const run = useCommand(refresh);
  const { run: act, busy } = useActions();
  const key = (what: string) => `match:${targetKey()}:${what}`;
  const resetAsk = tr("rules:resetAsk", { mode });
  if (saved) {
    return (
      <div className="panel row between">
        <div>
          <b>{tr("rules:resetTitle", { mode })}</b>
          <p className="muted">{tr("rules:resetNote")}</p>
        </div>
        <BusyButton
          className="btn danger"
          busy={busy(key(`reset:${saved.mode}`))}
          label={tr("rules:reset")}
          busyLabel={tr("rules:resetting")}
          onClick={async () => (await ask(resetAsk, { ok: tr("rules:reset"), danger: true })) && act(key(`reset:${saved.mode}`), () => saved.reset("mode"), tr("rules:resettingMode", { mode }))}
        />
      </div>
    );
  }
  return (
    <div className="row">
      {/* (no primary on Rules: its main thing isn't restarting the live round; r5 V-009) */}
      <BusyButton busy={busy(key("restart"))} label={tr("rules:restartRound")} busyLabel={tr("rules:restarting")} onClick={() => act(key("restart"), () => run("gm_match", ["restart"]), tr("rules:restartingRound"))} />
      <BusyButton busy={busy(key("endround"))} label={tr("rules:endRound")} busyLabel={tr("rules:ending")} onClick={() => act(key("endround"), () => run("gm_do", ["endround"]), tr("rules:endingRound"))} />
      <BusyButton busy={busy(key("addtime"))} label={tr("rules:addTime")} busyLabel={tr("rules:adding")} onClick={() => act(key("addtime"), () => run("gm_do", ["addtime"]), tr("rules:addingTime"))} />
      <BusyButton busy={busy(key("modevote"))} label={tr("rules:modeVote")} busyLabel={tr("rules:starting")} onClick={() => act(key("modevote"), () => run("gm_votemode"), tr("rules:startingVote"))} />
      <BusyButton
        className="btn danger"
        busy={busy(key("reset"))}
        label={tr("rules:resetThis")}
        busyLabel={tr("rules:resetting")}
        onClick={async () => (await ask(resetAsk, { ok: tr("rules:reset"), danger: true })) && act(key("reset"), () => run("gm_match", ["reset"]), tr("rules:resettingThis"))}
      />
    </div>
  );
}

/** Rules' sections as the list down the left (SideNav), or the part alone */
function PartsNav({ on, label, items, current, onPick, children }: { on: boolean; label: string; items: [string, string][]; current: string; onPick: (id: string) => void; children: ReactNode }) {
  if (!on) return <>{children}</>;
  return (
    <SideNav className="rules-nav" viewClassName="stack-tight" label={label} current={current} onPick={onPick} groups={[{ id: "sections", items: items.map(([id, label]) => ({ id, label })) }]}>
      {children}
    </SideNav>
  );
}
