/*
	Game Mode Menu
	One in-game menu for game modes, maps, bots, match/fun settings, player tools,
	add-ons and every AMX Mod X admin menu.

	Open with: gamemenu (bound to F3), or say /gm, /menu, /modes

	Files:
	  configs/gamemodes/modes.ini            list of modes
	  configs/gamemodes/<id>.plugins.ini     plugins loaded for that mode
	  configs/gamemodes/<id>.cfg             cvars for that mode
	  configs/gamemodes/base.cfg             defaults executed before every mode
	  configs/gamemodes/mappresets.ini       maps that automatically use a mode
	  configs/gamemodes/maps/<id>.txt        optional map list for that mode
	  configs/gamemodes/addons.ini           optional add-ons (+ addons/<id>.ini settings)
	  configs/gamemodes/help/<lang>/<page>.txt  Help pages: general, addons, career and one per
	                                         mode (HELP_PAGES), in the player's language or English
	  configs/plugins-gamemode.ini           generated, do not edit
	  configs/plugins-gmaddons.ini           generated, do not edit
	  data/gamemodes/                        saved menu settings and state

	During Tour of Duty (career) matches the menu stays out of the way: mode plugins
	are paused and no settings are applied, so missions play as designed.
*/

#include <amxmodx>
#include <ls_botlang>
#include <amxmisc>
#include <cstrike>
#include <fun>
#include <fakemeta>
#include <hamsandwich>
#include <ls_lang>
#include <ls_modegroups>
#include <ls_motd>
#include <ls_cmd>
#include <ls_friends>
#include <ls_hudplan>

// (menus and messages build long texts on the stack: longer still in some languages)
#pragma dynamic 16384

// gm_community: true for chat that never shows (muted player, filtered out)
native gm_chat_blocked(id, const text[])

#define PLUGIN  "Game Mode Menu"
#define VERSION "2.0"
#define AUTHOR  "local"

#define ACCESS        ADMIN_CFG
#define MAX_MODES     128   // modes.ini lines read (the app refuses a mode past this)
#define MAX_ADDONS    32
#define TASK_LOADOUT  4100
#define TASK_HINT     4200
#define TASK_NAVPOLL  4300
#define TASK_AUTODIFF 4600
#define TASK_LEARNGUARD 4700
#define TASK_NOBOMB   4800
#define TASK_SELFRESPAWN 4400
#define TASK_MONEY       4500
#define TASK_EDICTS   4900
#define TASK_WEAPCHECK 5400
#define TASK_PAUSE    5000
#define TASK_RECLAIM  5100
#define TASK_CLAIMNOTE 5200
#define TASK_FRIENDS  5300
// bot friends' blocks + the style's file (docs/notes/BotFriends.md): in the data folder, bot_profile_db names it by this path
#define FRIENDS_DB "addons/amxmodx/data/gamemodes/BotProfile_Friends.db"
#define TASK_FRIENDS_ADD 5301
#define TASK_FRIENDS_TEAM 5302

// Help pages are shown as an HTML MOTD: the page's text, escaped, between these (kept in step
// with scripts/help-pages-check.py, which checks every page fits the MOTD in every language)
#define HELP_HEAD "<html><head><meta charset=^"utf-8^"><style>body{background:#2C3124;color:#E9E3CF;margin:12px 16px}pre{font:14px/1.35 Consolas,'Courier New',monospace;white-space:pre-wrap}</style></head><body><pre>"
#define HELP_TAIL "</pre></body></html>"

// The help page each mode shows (help/<lang>/<page>.txt); any other mode shows "general"
new const HELP_PAGES[][][] =
{
	{ "csdm", "csdm" }, { "csdm_ffa", "csdm" }, { "zombie", "zombie" }, { "zp5", "zombie" }, { "ze", "ze" },
	{ "jailbreak", "jailbreak" }, { "race", "race" }, { "deathrace", "deathrace" }, { "fun", "fun" }, { "war3", "war3" }, { "shero", "shero" },
	{ "hns", "hns" }, { "hns_chase", "hns_chase" }, { "paintball", "paintball" }, { "kreedz", "kreedz" }, { "match", "match" },
	{ "laststand", "laststand" }, { "br", "br" }, { "br_duo", "br" }, { "br_squads", "br" }
}

// Settings rows that belong to a family of modes, by cvar prefix: shown only while one of those
// modes runs (a mode plugin's cvars stay registered after its map, so the cvar existing isn't
// enough). The same table as the app's FAMILIES (app/ui/src/views/Settings.tsx); checked by
// scripts/help-pages-check.py.
new const MODE_FAMILIES[][][] =
{
	{ "mp_ls_vehicles", "fun" }, { "bot_ls_drive", "fun" }, { "ls_ammo_scarce", "br br_duo br_squads" }, { "ls_death_crates", "br br_duo br_squads" }, { "ls_squad_ff", "br_duo br_squads" }, { "sv_maxvelocity", "surf" }, { "gm_gg_", "gungame gungame_team gungame_solo" }, { "gg_handicap_on", "gungame gungame_solo" }, { "gg_bots_skipnade", "gungame gungame_solo" }, { "gg_teamplay_", "gungame_team" }, { "gg_", "gungame gungame_team gungame_solo" }, { "gmdm_", "csdm csdm_ffa" },
	{ "gm_zp_", "zombie zp5 ze" },
	// (Zombie Plague 4.3 and 5.0 cvars of their own: a cvar stays registered after its map, so the other
	// version's modes would show a row that does nothing there)
	{ "zp_spawn_delay", "zombie" }, { "zp_zombie_health_scale", "zombie" }, { "zp_zombie_speed_scale", "zombie" }, { "zp_zombie_first_hp_multiplier", "zp5" }, { "zp_zombie_first_hp", "zombie" }, { "zp_human_speed", "zombie" }, { "zp_nvg_give", "zombie" }, { "zp_human_health", "zombie" }, { "zp_nem_enabled", "zombie" }, { "zp_surv_enabled", "zombie" }, { "zp_sniper_chance", "zp5" }, { "zp_assassin_enable", "zp5" }, { "zp_lighting", "zombie zp5" },
	{ "zp_gamemode_delay", "zp5 ze" }, { "zp_respawn_delay", "zp5" }, { "zp_leap_zombies", "zombie" }, { "zp_leap_zombie", "zp5" }, { "zp_ammop_", "zp5 ze" }, { "zp_buy_custom_time", "zp5 ze" }, { "zp_nvision_zombie", "zp5 ze" }, { "zp_human_armor_default", "zp5 ze" }, { "zp_grenade_frost_duration", "zp5 ze" }, { "zp_remove_doors", "zombie zp5" }, { "zp_knockback", "zombie" }, { "zp_delay", "zombie" }, { "zp_extra_items", "zombie" }, { "zp_zombie_classes", "zombie" }, { "zp_human_last_extrahp", "zombie" }, { "zp_zombie_armor", "zombie" }, { "zp_human_damage_reward", "zombie" }, { "zp_", "zombie zp5 ze" }, { "gm_ze_", "ze" }, { "gm_race_", "race" }, { "gm_jb_", "jailbreak" },
	{ "wc3_", "war3" }, { "sh_", "shero" }, { "hns_", "hns hns_chase" }, { "pbmoves_", "paintball" }, { "kz_", "kreedz" },
	{ "deathrun_", "deathrun" }, { "lst_", "laststand" }, { "br_bleed", "br_duo br_squads" }, { "br_lobby", "br_duo br_squads" }, { "br_", "br br_duo br_squads" }, { "dr_", "deathrun" }, { "PBR_", "paintball" },
	{ "bb_", "basebuilder" }, { "gm_botbuild", "basebuilder" }, { "sj_", "soccerjam" }, { "fn_", "deathrace" }, { "deathrace_", "deathrace" }
}

// General rows a mode replaces with its own or forces itself, hidden in those modes (by the mode, not by
// whether a mode plugin's cvar exists: those stay registered after their map). The same table as the
// app's REPLACED_IN (app/ui/src/views/Settings.tsx); checked by scripts/help-pages-check.py.
new const MODE_REPLACED[][][] =
{
	// GunGame has its own objectives switch, deathmatch removes them
	{ "gm_nobomb", "gungame gungame_team gungame_solo csdm csdm_ffa" },
	// GunGame, deathmatch and Paintball have their own spawn protection
	{ "mp_respawn_immunitytime", "gungame gungame_team gungame_solo csdm csdm_ffa paintball" },
	// Zombie Escape needs Zombie Plague's respawn and its own round end as ze.cfg sets them
	{ "zp_deathmatch", "ze" },
	// (Practice: its drills set these themselves, gm_practice drill_cvars)
	{ "mp_round_infinite", "ze practice" },
	// a match goes live with gm_scrim's own round and time limits
	{ "mp_maxrounds", "match" }, { "mp_timelimit", "match" }, { "mp_winlimit", "match" },
	// Zombie Plague's own flashlight and night vision need the game's flashlight on
	{ "mp_flashlight", "zombie zp5 ze" },
	// (Base Builder: the build, prep and fight phases set it, gm_botbuild round_time_fit)
	{ "mp_roundtime", "practice basebuilder" }, { "mp_freezetime", "practice" }, { "mp_autoteambalance", "practice" },
	{ "mp_limitteams", "practice" }, { "mp_c4timer", "practice" }, { "gm_infammo", "practice" }, { "gm_hsonly", "practice" },
	// Battle Royale starts everyone with nothing and nothing to buy
	{ "mp_startmoney", "practice br br_duo br_squads" }, { "mp_buytime", "practice br br_duo br_squads" },
	{ "mp_free_armor", "br br_duo br_squads" },
	// Last Stand's own Buy anywhere (lst_buy_anywhere) sets it every wave
	{ "mp_buy_anywhere", "laststand" },
	// Duos and Squads are Battle Royale with the squad size picked
	{ "br_squad", "br_duo br_squads" }
}

enum { CAT_HIDDEN, CAT_BOT, CAT_MATCH, CAT_FUN }
enum { SC_NONE, SC_GLOBAL, SC_MODE }

enum _:SettingData
{
	SD_Cvar[32],
	SD_Name[24],
	SD_Values[64],
	SD_Labels[128],
	SD_Cat,
	SD_Scope,
	SD_NeedFlag[4]
}

// amx_language's choices: too long for the table's SD_Values/SD_Labels, so its row says "@lang" and
// setting_choices() fills these in. Every language with a dictionary whose letters the game can draw
// (docs/notes/I18N-plugins.md); GMS_AMX_LANGUAGE_V in each loner_*.txt has the same names in order.
new const LANG_VALUES[] = "en ru ua pl de es bp tr lv cn ro bg sr hr cz sk hu lt fr it pt kz az uz vi id mn gr nl sv fi et be tl ms tw jp ko"
new const LANG_LABELS[] = "English|Русский|Українська|Polski|Deutsch|Español|Português (BR)|Türkçe|Latviešu|简体中文|Română|Български|Srpski|Hrvatski|Čeština|Slovenčina|Magyar|Lietuvių|Français|Italiano|Português (PT)|Қазақша|Azərbaycanca|O‘zbekcha|Tiếng Việt|Bahasa Indonesia|Монгол|Ελληνικά|Nederlands|Svenska|Suomi|Eesti|Беларуская|Filipino|Bahasa Melayu|繁體中文|日本語|한국어"

new const SETTINGS[][SettingData] =
{
	// (per mode: a count picked in game, in one mode, stays in that mode - mode_<id>.cfg. global.cfg's
	// bot_quota is Play's count from the app, every mode's when it has none of its own: g_PlayBots)
	{ "bot_quota",          "Bot count",        "",                         "",                                    CAT_HIDDEN, SC_MODE,   "" },
	{ "gm_mappresets",      "Map presets",      "0 1",                      "Off On",                              CAT_HIDDEN, SC_GLOBAL, "" },
	{ "bot_difficulty",     "Difficulty",       "0 1 2 3",                  "Easy Normal Hard Expert",             CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_bot_weapons",     "Bot weapons",      "0 1 2 3",                  "Any Pistols Snipers Knives",          CAT_BOT,    SC_MODE,   "" },
	{ "bot_join_team",      "Bots join",        "any T CT",                 "Any Terrorists CTs",                  CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_botstyle",        "Bot style",        "0 4 1 8 9 2 3 10 5 7 6",   "Original|Newbie lobby|Pub server|Mixed lobby|LAN party|Matchmaking|Veterans|Old-timers|Locked In|Gods|Hackers", CAT_BOT, SC_GLOBAL, "" },
	{ "gm_mood",            "Lobby mood",       "0 1 2",                    "Friendly|Normal|Toxic",               CAT_BOT,    SC_GLOBAL, "" },
	// Talking, together after the core bot settings (the app's Bots page shows them under one heading)
	{ "bot_chatter",        "Voice callouts",   "normal minimal radio off", "Normal|Minimal|Radio only|Off",       CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hb_radio",        "Extra radio calls", "1 0",                    "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_botchat",         "Typed chat",       "0 1 2 3",                  "Off|Now and then|Normal|Chatty",      CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_botchat_humans",  "Bots answer your chat", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_botchat_obey",    "Bots follow orders", "0 1 2 3",                "Rarely|Their own way|Mostly|Always",  CAT_BOT,    SC_GLOBAL, "" },
	{ "bot_ls_plans",       "Bots use tactics", "0 1 2",                    "Never|Sometimes|Always",              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_trail",           "Plan trail",       "0 1",                      "Off|On",                              CAT_BOT,    SC_GLOBAL, "" },
	// the bots' language (ls_botlang.inc): auto is the host's (the app's language); some from elsewhere
	// (their choices, every language, come from ls_botlang.inc: setting_choices)
	{ "gm_botlang",         "Bots' language",   "", "", CAT_BOT, SC_GLOBAL, "" },
	{ "gm_botlang_mix",     "Bots from elsewhere", "0 10 20 35 50",         "None|A few|Some|Many|Half",           CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_botlang_other",   "Their language",   "", "", CAT_BOT, SC_GLOBAL, "" },
	{ "gm_botchat_deadchat", "Dead bots' chat", "1 0",                      "Everyone sees it|Only the dead",      CAT_BOT,    SC_GLOBAL, "" },
	// (gm_botvoice: the share of bot chat lines said on the voice chat instead of typed; a slider in the app)
	{ "gm_botvoice_talk",   "Talk vs type",     "0 25 40 60 80 100",        "Always type|Mostly type|Some talk|Like a pub|Mostly talk|Always talk", CAT_BOT, SC_GLOBAL, "" },
	// (gm_botvoice: bots who play music or spam sound clips on the mic, HLDJ / HLSS style; the soundboard is the app's)
	{ "gm_micspam",         "Mic spammers",     "0 1",                      "Off On",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_micspam_bots",    "How many bots",    "1 2 3",                    "Rare|Some|Lots",                      CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_micspam_rate",    "How often they play", "1 2 3",                 "Now and then|Often|Constantly",       CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_micspam_music",   "Music on the mic", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_micspam_sounds",  "Sound spam",       "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_botchat_stop",    "Bots stop to type", "1 0",                     "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_voice_heard",     "Show what voice heard", "0 1",                 "Off On",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hb_reaction",     "Human reaction times", "1 0",                  "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hb_aim",          "Human aim & bursts", "1 0",                    "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hb_mistakes",     "Bot mistakes",     "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hb_bhop",         "Pro bots bunnyhop", "1 0",                     "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_level",      "How blatant",      "0 1 2",                    "Closet|Mixed|Rage",                   CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_wall",       "Wallhack and ESP", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_aim",        "Aimbot",           "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_trigger",    "Triggerbot",       "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_spin",       "Spinbot",          "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_recoil",     "No recoil",        "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_spread",     "No spread",        "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_noflash",    "No flash or smoke", "1 0",                     "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_wallbang",   "Wallbangs",        "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_bhop",       "Bhop script",      "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_backtrack",  "Backtrack",        "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hack_occasional", "Occasional hacker", "0 1",                     "Off On",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_personality",     "Personality",      "0 50 100 150 200",         "Plain|Mild|Normal|Strong|Exaggerated", CAT_BOT,   SC_GLOBAL, "" },
	{ "gm_women",           "Men and women",    "0 10 25 50 100",         "All men|Mostly men|Some women|Half and half|All women", CAT_BOT, SC_GLOBAL, "" },
	{ "gm_hb_hold",         "Bots hold angles", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "bot_profile_db",     "Bot roster",       "BotProfile.db BotProfileEnhanced.db", "Classic|Enhanced (next map)", CAT_BOT, SC_GLOBAL, "" },
	{ "bot_stop",           "Freeze bots",      "0 1",                      "No Yes",                              CAT_BOT,    SC_NONE,   "" },
	{ "gm_autodiff",        "Auto difficulty",  "0 1",                      "Off|On (bots adapt to how you're doing)", CAT_BOT, SC_GLOBAL, "" },
	{ "gm_regulars",        "Bot names",        "1 0",                      "Regulars & clan tags|Classic CZ names", CAT_BOT, SC_GLOBAL, "" },
	{ "gm_memory",          "Bots remember you", "1 0",                     "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_churn",           "Players come & go", "0 1 2",                   "Off|Now and then|Busy server",        CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hb_habits",       "Bots play in character", "1 0",               "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hb_tilt",         "Bots tilt & panic", "1 0",                     "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hb_showoff",      "Bots show off",    "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hb_afk",          "Bots go AFK",      "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hb_sprays",       "Bots spray",       "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_hb_disrespect",   "Bots can be rude", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_bf_weapons",      "Bots fidget with guns", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_bf_spawn",        "Bots goof off in spawn", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_bf_flashlight",   "Bots flick flashlights", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_bf_salute",       "Bots salute teammates", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_bf_look",         "Bots look around", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_bf_celebrate",    "Bots celebrate wins", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_bf_breakables",   "Bots shoot breakables", "1 0",                    "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_bf_drop",         "Bots drop guns",   "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_bf_bad",          "Newbie bad habits", "1 0",                     "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_bf_cheeky",       "Cheeky bots",      "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_clans",           "Clans stick together", "1 0",                  "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_botjoin",         "Bots trickle in",  "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_botvotes",        "Bots vote for maps", "1 0",                    "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_botping",         "Bots show a ping", "1 0",                      "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "gm_rtv",             "Rock the vote",    "1 0",                      "On Off",                              CAT_MATCH,  SC_GLOBAL, "" },
	{ "gm_modevote",        "Mode voting",      "1 0",                      "On Off",                              CAT_MATCH,  SC_GLOBAL, "" },
	{ "gm_modevote_every",  "Mode change at map end", "0 2 3 5",            "Off|Every 2 maps|Every 3 maps|Every 5 maps", CAT_MATCH, SC_GLOBAL, "" },
	{ "gm_moderotate",      "How the mode changes", "0 1 2",                "Players vote|Next on the list|Random from the list", CAT_MATCH, SC_GLOBAL, "" },
	{ "gm_welcome",         "Welcome screen",   "1 2 0",                    "Once per session|Every map|Off",      CAT_MATCH,  SC_GLOBAL, "" },
	{ "gm_atmo_adverts",    "Server adverts",   "1 0",                      "On Off",                              CAT_MATCH,  SC_GLOBAL, "" },
	{ "gm_atmo_spec",       "Bots sit out in spec", "1 0",                  "On Off",                              CAT_BOT,    SC_GLOBAL, "" },
	{ "wc3_xp_multiplier",     "Leveling speed",      "0.1 0.25 0.5 1.0",          "Very fast|Fast|Normal|Slow (original)", CAT_MATCH, SC_MODE, "" },
	{ "wc3_start_level",       "Starting level",      "0 2 4 6",                   "0|2|4|6",                               CAT_MATCH, SC_MODE, "" },
	{ "wc3_races",             "Races",               "4 8 9",                     "Classic 4|Standard 8|Plus Chameleon",             CAT_MATCH, SC_MODE, "" },
	{ "wc3_ult_cooldown",      "Ultimate cooldown",   "20 35 50",                  "Short|Normal|Long",                     CAT_MATCH, SC_MODE, "" },
	{ "wc3_ult_delay", "Ultimates locked for", "0 5 15 30", "None|5s|15s|30s", CAT_MATCH, SC_MODE, "" },
	{ "wc3_buy_dead", "Shop while dead", "1 0", "Yes|No", CAT_MATCH, SC_MODE, "" },
	{ "wc3_buy_zone", "Shop items where", "0 1", "Anywhere|Buy zone only", CAT_MATCH, SC_MODE, "" },
	{ "wc3_grenade_protection", "Limit HE grenades", "0 1", "Off|One HE per round", CAT_MATCH, SC_MODE, "" },
	{ "wc3_bot_buy_item",      "Bots buy items",      "0 0.33 0.66 1.0",           "Never|Sometimes|Often|Always",          CAT_BOT, SC_MODE, "" },
	{ "zp_sniper_chance",      "Sniper rounds",       "10 20 50",                  "Often|Sometimes|Rare",                  CAT_MATCH, SC_MODE, "" },
	{ "zp_assassin_enable",    "Assassin rounds",     "1 0",                       "On Off",                                CAT_MATCH, SC_MODE, "" },
	{ "zp_starting_ammo_packs", "Starting ammo packs", "5 20 100",                  "5|20|100",                              CAT_MATCH, SC_MODE, "" },
	{ "hns_hidetime",          "Hide time",           "5 10 15 20",                "5s|10s|15s|20s",                        CAT_MATCH, SC_MODE, "" },
	{ "hns_hiders_flashbangs", "Hider flashbangs",    "0 1 2",                     "None|One|Two",                          CAT_MATCH, SC_MODE, "" },
	{ "hns_hiders_grenades", "Hider HE grenades", "0 1 2", "None|One|Two", CAT_MATCH, SC_MODE, "" },
	{ "hns_hiders_smokegren", "Hider smoke grenades", "0 1 2", "None|One|Two", CAT_MATCH, SC_MODE, "" },
	{ "hns_footsteps", "Silent footsteps", "0 1 2 3", "Nobody|Hiders|Seekers|Everyone", CAT_MATCH, SC_MODE, "" },
	{ "hns_noslowdown", "No landing slowdown", "0 1", "Off|On", CAT_MATCH, SC_MODE, "" },
	{ "hns_semiclip",          "Walk through players", "0 1 2",                     "Off|Teammates|Everyone",                CAT_MATCH, SC_MODE, "" },
	{ "hns_noboosting", "Boosting", "0 1 2", "Allowed|Not on teammates|Not on anyone", CAT_MATCH, SC_MODE, "" },
	{ "hns_nubslash", "Seekers' slash", "3 5 0", "After 3 lost rounds|After 5 lost rounds|Never", CAT_MATCH, SC_MODE, "" },
	{ "hns_teamchange", "Teams swap", "0 3 5 10", "When seekers win|Every 3 rounds|Every 5 rounds|Every 10 rounds", CAT_MATCH, SC_MODE, "" },
	{ "hns_removedoors", "Map doors", "1 0", "Removed|Kept", CAT_MATCH, SC_MODE, "" },
	{ "hns_removebreakables", "Glass and vents", "1 0", "Removed|Kept", CAT_MATCH, SC_MODE, "" },
	{ "hns_lights", "Map lighting", "m h e", "Normal|Dim|Dark", CAT_MATCH, SC_MODE, "" },
	{ "PBR_Deathmatch",        "Paintball respawn",   "0 1",                       "Elimination|Respawn after 3s",          CAT_MATCH, SC_MODE, "" },
	{ "pbmoves_enabled",       "Sprint (right-click)", "1 0",                       "On Off",                                CAT_MATCH, SC_MODE, "" },
	{ "PBR_GunMode", "Main gun", "1 0 2", "Pick from a menu|Earned by kills|Random", CAT_MATCH, SC_MODE, "" },
	{ "PBR_SpawnProtect", "Spawn protection", "0 3 5", "Off|3s|5s", CAT_MATCH, SC_MODE, "" },
	{ "PBR_Hegrenade", "Paint grenade", "1 0", "Yes|No", CAT_MATCH, SC_MODE, "" },
	{ "PBR_Smokegrenade", "Smoke grenade", "1 0", "Yes|No", CAT_MATCH, SC_MODE, "" },
	{ "PBR_Vendetta_Enable", "Vendetta", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "PBR_SuperLauncher_Enable", "Super Launcher", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "pbmoves_maxstamina", "Sprint stamina", "400 700 1200", "Short|Normal|Long", CAT_MATCH, SC_MODE, "" },
	{ "kz_hook_prize",         "Hook after finishing", "1 0",                       "On Off",                                CAT_MATCH, SC_MODE, "" },
	{ "kz_checkpoints", "Checkpoints", "1 0", "Allowed|Off (pro runs only)", CAT_MATCH, SC_MODE, "" },
	{ "kz_pause", "Pause during a run", "1 0", "Allowed|Off", CAT_MATCH, SC_MODE, "" },
	{ "kz_noclip_pause", "Noclip while paused", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "kz_hook_speed", "Hook speed", "300 600 1000", "Slow (classic)|Normal|Fast", CAT_MATCH, SC_MODE, "" },
	{ "kz_semiclip", "Walk through climbers", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "kz_spawn_mainmenu", "Menu on spawn", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "kz_other_weapons", "Other weapons", "1 0", "Allowed|Off", CAT_MATCH, SC_MODE, "" },
	{ "kz_show_timer", "Timer display", "2 1 0", "Round timer|HUD|Off", CAT_MATCH, SC_MODE, "" },
	{ "deathrun_lifesystem",   "Extra lives",         "0 1 2",                     "Off|Earned by kills|Kills and T wins",                          CAT_MATCH, SC_MODE, "" },
	{ "lst_waves",             "Waves",               "5 10 15 0",                 "5|10|15|Endless",                       CAT_MATCH, SC_MODE, "" },
	{ "lst_difficulty",        "Wave difficulty",     "0 1 2 3",                   "Easy|Normal|Hard|Nightmare",            CAT_MATCH, SC_MODE, "" },
	{ "lst_revive",            "Revive time",         "0 15 30 60",                "Off|15s|30s|60s",                       CAT_MATCH, SC_MODE, "" },
	{ "lst_prepare", "Setup time", "30 45 60 90", "30s|45s|60s|90s", CAT_MATCH, SC_MODE, "" },
	{ "lst_break", "Break between waves", "10 20 30 45", "10s|20s|30s|45s", CAT_MATCH, SC_MODE, "" },
	{ "lst_wave_money", "Money per wave", "400 800 1500 2500", "$400|$800|$1500|$2500", CAT_MATCH, SC_MODE, "" },
	{ "lst_drops", "Supply drops", "0 1 2 3", "Off|Every wave|Every 2 waves|Every 3 waves", CAT_MATCH, SC_MODE, "" },
	{ "lst_shop_scale", "Shop prices", "0.5 1 1.5 2", "Half|Normal|1.5x|Double", CAT_MATCH, SC_MODE, "" },
	{ "lst_alive_max", "Enemies at once", "0 24 48 96", "Auto|24|48|96", CAT_MATCH, SC_MODE, "" },
	{ "lst_wait_human", "Bots-only stands", "1 0", "Wait for a person|Bots play anyway", CAT_MATCH, SC_MODE, "" },
	{ "lst_he_carry", "HE grenades carried", "1 3 5", "1 (the game's)|3|5", CAT_MATCH, SC_MODE, "" },
	{ "lst_flash_carry", "Flashbangs carried", "2 3 4", "2 (the game's)|3|4", CAT_MATCH, SC_MODE, "" },
	{ "lst_smoke_carry", "Smoke grenades carried", "1 2 3", "1 (the game's)|2|3", CAT_MATCH, SC_MODE, "" },
	{ "br_squad",              "Squads",              "1 2 4",                     "Solo|Duos|Squads of 4",                 CAT_MATCH, SC_MODE, "" },
	{ "br_start",              "Start with",          "knife knife+glock18",       "Knife|Knife and a pistol",              CAT_MATCH, SC_MODE, "" },
	{ "br_drop",               "Loot-up time",        "10 15 20 40",               "10s|15s|20s|40s",                           CAT_MATCH, SC_MODE, "" },
	{ "br_zone_start",         "Zone starts after",   "20 30 40 90",               "20s|30s|40s|90s",                           CAT_MATCH, SC_MODE, "" },
	{ "br_zone_first_wait", "First zone shrink", "30 45 60 90", "30s|45s|60s|90s", CAT_MATCH, SC_MODE, "" },
	{ "br_drops", "Supply drops", "0 1 3 5", "None|1|3|5", CAT_MATCH, SC_MODE, "" },
	{ "br_dropin", "Start", "1 0", "Drop in from the sky|On the ground", CAT_MATCH, SC_MODE, "" },
	{ "ls_ammo_scarce", "Ammo", "1 0", "Scarce|Normal", CAT_MATCH, SC_MODE, "" },
	{ "ls_death_crates", "Death crates", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "br_wait_human", "Bots-only games", "1 0", "Wait for a person|Bots play anyway", CAT_MATCH, SC_MODE, "" },
	{ "br_lobby", "Squad lobby", "0 15 30 60", "None|15s|30s|60s", CAT_MATCH, SC_MODE, "" },
	{ "br_bleed", "Bleed-out time", "0 30 45 60", "No knock-downs|30s|45s|60s", CAT_MATCH, SC_MODE, "" },
	{ "ls_squad_ff", "Squad friendly fire", "0 1", "Off|On", CAT_MATCH, SC_MODE, "" },
	{ "lst_overrun",           "Base overrun after",  "10 15 25 0",                "10s|15s|25s|Never",                      CAT_MATCH, SC_MODE, "" },
	{ "lst_last_chance",       "Bots' last chance",   "15 30 60 0",                "15s|30s|60s|Bots carry on alone",       CAT_MATCH, SC_MODE, "" },
	{ "lst_lives",             "Nightmare lives",     "3 5 10",                    "3|5|10",                                CAT_MATCH, SC_MODE, "" },
	{ "lst_shopkeeper",        "Shopkeeper",          "barney gman none",          "Barney|G-Man|Nobody (next map)",        CAT_MATCH, SC_MODE, "" },
	{ "lst_buy_anywhere",      "Buy anywhere",        "0 1",                       "Off|Between waves",                     CAT_MATCH, SC_MODE, "" },
	{ "lst_creatures",         "Enemies",             "1 0",                       "Creatures (next map)|Zombie bots",      CAT_MATCH, SC_MODE, "" },
	{ "lst_fliers",            "Flying creatures",    "0 1 2",                     "Off|Round table|Earlier",               CAT_MATCH, SC_MODE, "" },
	{ "deathrun_giveusp",      "Runners get a USP",   "0 1",                       "No Yes",                                CAT_MATCH, SC_MODE, "" },
	{ "deathrun_terrnfd", "No fall damage for T", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "deathrun_blockkill", "Kill command", "1 0", "Blocked|Allowed", CAT_MATCH, SC_MODE, "" },
	{ "deathrun_semiclip", "Walk through runners", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "dr_bot_traps",          "Bot springs traps",   "1 0",                       "On Off",                                CAT_BOT, SC_MODE, "" },
	{ "dr_bot_trap_chance",    "Bot trap eagerness",  "15 35 70",                  "Low|Normal|High",                       CAT_BOT, SC_MODE, "" },
	{ "bb_build_time",         "Build time",          "45 90 145",                 "45s|90s|145s",                          CAT_MATCH, SC_MODE, "" },
	{ "bb_prep_time", "Prep time", "20 30 40 60", "20s|30s|40s|60s", CAT_MATCH, SC_MODE, "" },
	{ "bb_move_max_block", "Blocks per builder", "15 25 40 999", "15|25|40|No limit", CAT_MATCH, SC_MODE, "" },
	{ "bb_bot_zombie_classes", "Bot zombie classes",  "1 3 6 12",                  "Basic|3|6|All",                         CAT_BOT, SC_MODE, "" },
	{ "bb_bot_damage", "Bot builder damage", "1 1.5 2.5 4", "Off|1.5x|2.5x|4x", CAT_BOT, SC_MODE, "" },
	{ "gm_botbuild_per_base",  "Bots per base",       "0 2 3 4",                   "No limit|2|3|4",                        CAT_MATCH, SC_MODE, "" },
	{ "gm_botbuild", "Bots build bases", "1 0", "On|Off", CAT_BOT, SC_MODE, "" },
	{ "gm_botbuild_split", "Bots split at", "4 6 8 99", "4 bots|6 bots|8 bots|Never", CAT_BOT, SC_MODE, "" },
	{ "gm_botbuild_saved", "Bots use saved bases", "1 0", "On|Off", CAT_BOT, SC_MODE, "" },
	{ "gm_botbuild_doors", "Bot bases' way in", "mixed hard plain crawl jump tower", "Mixed|Hard doors|Plain gaps|Crawl doors|Jump doors|Towers", CAT_BOT, SC_MODE, "" },
	{ "gm_botbuild_layered", "Bot bases' second walls", "35 0 100", "Sometimes|Never|Always", CAT_BOT, SC_MODE, "" },
	{ "bb_unlocks", "Guns & classes unlock", "0 1 2", "Classic|Faster|Everything open", CAT_MATCH, SC_MODE, "" },
	{ "sj_score",              "Goals to win",        "5 10 15 25",                "5|10|15|25",                            CAT_MATCH, SC_MODE, "" },
	{ "sj_random",             "Shuffle teams",       "0 1",                       "No Yes",                                CAT_MATCH, SC_MODE, "" },
	{ "sj_kick", "Kick power", "500 650 800 1000", "Soft|Normal|Hard|Very hard", CAT_MATCH, SC_MODE, "" },
	{ "sj_reset", "Loose ball resets after", "15 30 60", "15s|30s|60s", CAT_MATCH, SC_MODE, "" },
	{ "sj_goalsafety", "Goal guard radius", "0 400 650 900", "Off|Small|Normal|Large", CAT_MATCH, SC_MODE, "" },
	{ "sj_bots",               "Bots chase the ball", "1 0",                       "On Off",                                CAT_BOT, SC_MODE, "" },
	{ "sh_maxpowers",          "Max heroes",          "3 5 10 15",                 "3|5|10|15",                             CAT_MATCH, SC_MODE, "" },
	{ "sh_minlevel",           "Starting level",      "0 1 3 5",                   "0|1|3|5",                               CAT_MATCH, SC_MODE, "" },
	{ "sh_maxbinds",           "Power-key heroes",    "1 2 3",                     "1|2|3",                                 CAT_MATCH, SC_MODE, "" },
	{ "sh_savexp", "Save XP", "1 0", "Saved|This map only", CAT_MATCH, SC_MODE, "" },
	{ "sh_lvllimit", "Top-level hero limit", "0 1 2", "Off|1 at your top level|2 at your top level", CAT_MATCH, SC_MODE, "" },
	{ "sh_alivedrop", "Drop heroes alive", "1 0", "Allowed|Only when dead", CAT_MATCH, SC_MODE, "" },
	{ "sh_mercyxpmode", "Catch-up XP", "2 0", "Low levels only|Off", CAT_MATCH, SC_MODE, "" },
	{ "sh_objectivexp", "Objective XP", "0 8 16 32", "Off|8|16|32", CAT_MATCH, SC_MODE, "" },
	{ "sh_hsmult", "Headshot XP bonus", "1.0 1.5 2.0", "None|1.5x|2x", CAT_MATCH, SC_MODE, "" },
	{ "sh_bot_powers",         "Bots use powers",     "1 0",                       "On Off",                                CAT_BOT, SC_MODE, "" },
	{ "sh_bot_powerdelay", "Bots' power key delay", "1 3 6", "1s|3s|6s", CAT_BOT, SC_MODE, "" },
	// Jailbreak (gm_jail), Racing (gm_race), Zombie Escape (gm_ze)
	{ "gm_jb_ratio", "Prisoners per guard", "2 3 4 5", "2|3|4|5", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_warden_wait", "Warden picked after", "3 6 10 15", "3s|6s|10s|15s", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_autoopen", "Auto-open cells", "30 60 90 0", "After 30s|After 60s|After 90s|Never", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_first_freeday", "Day 1 is a freeday", "1 0", "Yes|No", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_warn", "Warning before KOS", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_restricted", "Restricted areas", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_freekill_limit", "Freekills before swap", "2 3 5 0", "2|3|5|Never", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_games", "Warden's games", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_game_streak", "Same game in a row", "1 2 3 5", "Up to 1|Up to 2|Up to 3|Up to 5", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_auto_fd", "Automatic freedays", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_order_deadline", "First order within", "30 60 90 0", "30s|60s|90s|No limit", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_takeover", "Warden takeover time", "5 10 20", "5s|10s|20s", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_lr", "Last request", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_lr_max", "Last request duels", "1 3 5", "1|3|5", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_lr_types", "Duel types", "1 0", "All|Classic only", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_special", "Special days", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_special_chance", "Special day chance", "5 10 25", "Rare|Normal|Often", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_special_max", "Special days per map", "1 2 4", "1|2|4", CAT_MATCH, SC_MODE, "" },
	{ "gm_jb_rebels", "Prisoner bots rebel", "0 50 100 200", "Never|Less|Normal|More", CAT_BOT, SC_MODE, "" },
	{ "gm_jb_escort", "Guard bots escort", "1 0", "On|Off", CAT_BOT, SC_MODE, "" },
	{ "gm_jb_posts", "Guard bots keep posts", "1 0", "On|Off", CAT_BOT, SC_MODE, "" },
	{ "gm_race_laps", "Laps", "1 3 5 10", "1|3|5|10", CAT_MATCH, SC_MODE, "" },
	{ "gm_race_pvp", "Racers can fight", "0 1", "No|Yes", CAT_MATCH, SC_MODE, "" },
	{ "gm_race_wait", "Wait after the winner", "15 30 60", "15s|30s|60s", CAT_MATCH, SC_MODE, "" },
	// Death Race (Xalus's Deathrace): its own cvars; the add-ons Reincarnation and Slipstream are off by default
	{ "deathrace_touch_breaktype", "Crates break on", "1 2 0", "Touch (crates)|Touch (all breakables)|Shots only", CAT_MATCH, SC_MODE, "" },
	{ "deathrace_reincarnation_status", "Respawn where you died", "0 1", "Off|On", CAT_MATCH, SC_MODE, "" },
	{ "deathrace_slipstream", "Slipstream", "0 1", "Off|On", CAT_MATCH, SC_MODE, "" },
	{ "fn_freeze_duration", "Frost freeze time", "2 4 6", "2s|4s|6s", CAT_MATCH, SC_MODE, "" },
	{ "fn_hitself", "Frost hits thrower", "1 0", "Yes|No", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_zombie_health", "Zombie health", "2500 5000 10000", "2500|5000|10000 (classic ZE)", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_knockback", "Knockback", "1.5 2.5 4", "1.5x|2.5x|4x", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_first_per", "First zombies", "6 8 12", "1 per 6 players|1 per 8 players|1 per 12 players", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_zombie_speed", "Zombie speed", "250 280 320 350", "250 (a knife's)|280|320 (classic ZE)|350", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_human_speed_bonus", "Human speed bonus", "0 10 20 30", "None|+10|+20 (classic ZE)|+30", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_first_health", "First zombies' health", "0 15000 20000", "Twice the zombies'|15000 (classic ZE)|20000", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_release", "First zombies held", "0 3 5 10", "Off|3s|5s|10s", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_late_zombie", "Late joiners as zombies", "0 1", "Off|On", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_knockback_duck", "Crouch knockback", "1 0.5 0.25", "Full|0.5x|0.25x", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_zombie_gravity", "Zombie gravity", "1.0 0.8", "Normal|0.8 (classic ZE)", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_human_health", "Human health", "100 200 300", "100|200|300 (classic ZE)", CAT_MATCH, SC_MODE, "" },
	{ "gm_ze_buy_armor", "Humans can buy armor", "0 1", "Off (classic ZE)|On", CAT_MATCH, SC_MODE, "" },
	// gm_components' healing items (ls_heal_carry modes): in slot 5 like grenades, or F and the menu only
	{ "ls_heal_slot", "Healing items in slot 5", "1 0", "On|Off (F and the menu only)", CAT_MATCH, SC_MODE, "" },
	// players whose game doesn't say its language (setinfo lang) read this one: dedicated servers only
	{ "amx_language", "Server language", "@lang", "@lang", CAT_MATCH, SC_GLOBAL, "" },
	{ "bot_allow_pistols",  "Bots use pistols", "1 0",                      "Yes No",                              CAT_BOT,    SC_MODE,   "" },
	{ "bot_allow_shotguns", "Bots use shotguns", "1 0",                     "Yes No",                              CAT_BOT,    SC_MODE,   "" },
	{ "bot_allow_sub_machine_guns", "Bots use SMGs", "1 0",                 "Yes No",                              CAT_BOT,    SC_MODE,   "" },
	{ "bot_allow_rifles",   "Bots use rifles",  "1 0",                      "Yes No",                              CAT_BOT,    SC_MODE,   "" },
	{ "bot_allow_machine_guns", "Bots use machine guns", "1 0",             "Yes No",                              CAT_BOT,    SC_MODE,   "" },
	{ "bot_allow_snipers",  "Bots use snipers", "1 0",                      "Yes No",                              CAT_BOT,    SC_MODE,   "" },
	{ "bot_allow_grenades", "Bots use grenades", "1 0",                     "Yes No",                              CAT_BOT,    SC_MODE,   "" },
	{ "bot_defer_to_human", "Leave objective to me", "0 1",                       "Off On",                              CAT_BOT,  SC_MODE,   "" },
	{ "bot_walk",           "Bots walk only",   "0 1",                       "Off On",                              CAT_BOT,  SC_MODE,   "" },
	{ "bot_allow_rogues",   "Rogue bots",       "1 0",                       "Some|None",                           CAT_BOT,  SC_MODE,   "" },
	{ "bot_quota_mode",     "Bot count mode",   "normal fill match",         "Fixed|Fill server|Per human",         CAT_BOT,  SC_GLOBAL,   "" },
	{ "bot_zombie",         "Peaceful bots",    "0 1",                      "Off|On (they don't move or shoot)",   CAT_BOT,    SC_NONE,   "" },
	{ "bot_ls_drive", "Bots drive vehicles", "0 0.3 1", "Never|Sometimes|Whenever they can", CAT_BOT, SC_MODE, "" },

	{ "mp_roundtime",       "Round time",       "1.75 3 5 6 9",             "1:45 3:00 5:00 6:00 9:00",                 CAT_MATCH,  SC_MODE,   "" },
	{ "mp_freezetime",      "Freeze time",      "0 3 6 10",                 "0s 3s 6s 10s",                        CAT_MATCH,  SC_MODE,   "" },
	{ "mp_buytime",         "Buy time",         "0 0.25 0.5 1.5 3 9",       "None 0:15 0:30 1:30 3:00 9:00",            CAT_MATCH,  SC_MODE,   "" },
	{ "mp_startmoney",      "Start money",      "800 3000 8000 16000",      "$800 $3000 $8000 $16000",             CAT_MATCH,  SC_MODE,   "" },
	{ "mp_friendlyfire",    "Friendly fire",    "0 1",                      "Off On",                              CAT_MATCH,  SC_MODE,   "" },
	{ "mp_autoteambalance", "Team balance",     "1 0",                      "Auto|Off",                            CAT_MATCH,  SC_MODE,   "" },
	{ "mp_limitteams",      "Max team difference", "2 1 3 0",               "2 players|1 player|3 players|No limit", CAT_MATCH, SC_MODE,  "" },
	{ "mp_tkpunish", "Punish team kills", "0 1", "Off|On", CAT_MATCH, SC_MODE, "" },
	{ "mp_autokick", "Kick idlers & TKers", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "mp_forcerespawn",    "Respawn",          "0 1 3 5",                  "Off|After 1s|After 3s|After 5s",      CAT_MATCH,  SC_MODE,   "w" },
	{ "mp_respawn_immunitytime", "Spawn protection", "0 2 3 5",             "Off|2s|3s|5s",                        CAT_MATCH,  SC_MODE,   "" },
	{ "mp_forcecamera", "Dead can watch", "0 1 2", "Anyone|Own team|Own team, first person", CAT_MATCH, SC_MODE, "" },
	{ "sv_alltalk", "All talk", "0 1", "Off|On", CAT_MATCH, SC_MODE, "" },
	{ "mp_flashlight", "Flashlights", "0 1", "Off|On", CAT_MATCH, SC_MODE, "" },
	{ "mp_timelimit",       "Map time limit",   "0 10 20 30 45 60",         "None|10 min|20 min|30 min|45 min|60 min", CAT_MATCH, SC_MODE, "" },
	{ "mp_maxrounds",       "Round limit",      "0 10 16 30",               "None 10 16 30",                       CAT_MATCH,  SC_MODE,   "" },
	{ "mp_winlimit", "Win limit", "0 8 16", "None|8 wins|16 wins", CAT_MATCH, SC_MODE, "" },
	{ "mp_buy_anywhere",    "Buy anywhere",     "0 1",                       "Off On",                              CAT_MATCH,  SC_MODE,   "" },
	{ "mp_round_infinite",  "Endless rounds",   "0 1",                       "Off On",                              CAT_MATCH,  SC_MODE,   "" },
	{ "mp_falldamage",      "Fall damage",      "1 0",                       "On Off",                              CAT_MATCH,  SC_MODE,   "" },
	{ "mp_footsteps",       "Footsteps",        "1 0",                       "On Off",                              CAT_MATCH,  SC_MODE,   "" },
	{ "mp_free_armor",      "Free armor",       "0 1 2",                     "Off|Kevlar|Kevlar + helmet",          CAT_MATCH,  SC_MODE,   "" },
	{ "mp_auto_reload_weapons", "Auto-reload",      "0 1",                       "Off On",                              CAT_MATCH,  SC_MODE,   "" },
	{ "mp_weapons_allow_map_placed", "Map weapons",      "1 0",                       "Keep|Remove",                         CAT_MATCH,  SC_MODE,   "" },
	{ "mp_scoreboard_showhealth", "Scoreboard health", "3 0",                       "Shown|Hidden",                        CAT_MATCH,  SC_MODE,   "" },
	{ "mp_scoreboard_showmoney", "Scoreboard money", "3 0",                       "Shown|Hidden",                        CAT_MATCH,  SC_MODE,   "" },
	{ "gm_nobomb",          "Bomb planting",    "0 1",                      "Allowed|Off",                         CAT_MATCH,  SC_MODE,   "" },
	{ "mp_ls_vehicles", "Vehicle fights", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "gm_hostage_ai",      "Hostage AI",       "1 0",                      "Condition Zero|Classic 1.6",          CAT_MATCH,  SC_GLOBAL, "" },
	{ "gg_block_objectives", "Bomb & hostages", "0 1",                      "On|Off",                              CAT_MATCH,  SC_MODE,   "" },
	{ "mp_c4timer",         "C4 timer",         "25 35 45",                 "25s 35s 45s",                         CAT_MATCH,  SC_MODE,   "" },
	{ "gmdm_random_spawns", "Spawn points",     "1 0",                      "Random|Team spawns",                  CAT_MATCH,  SC_MODE,   "" },
	{ "gmdm_respawn_delay", "Respawn delay",    "0.5 1.5 3 5",               "0.5s 1.5s 3s 5s",                     CAT_MATCH,  SC_MODE,   "" },
	{ "gmdm_protect",       "Spawn protection", "0 2 4",                     "Off 2s 4s",                           CAT_MATCH,  SC_MODE,   "" },
	{ "gmdm_guns",          "Gun menu",         "0 1 2 3 4",                "Everything|Rifles|SMGs & shotguns|Snipers|Pistols only", CAT_MATCH, SC_MODE, "" },
	{ "gmdm_grenade",       "Free grenade",     "1 0",                       "Yes No",                              CAT_MATCH,  SC_MODE,   "" },
	{ "gmdm_armor", "Armor", "0 1 2", "None|Kevlar|Kevlar + helmet", CAT_MATCH, SC_MODE, "" },
	{ "gmdm_flash", "Free flashbang", "0 1", "No|Yes", CAT_MATCH, SC_MODE, "" },
	{ "gmdm_smoke", "Free smoke grenade", "0 1", "No|Yes", CAT_MATCH, SC_MODE, "" },
	{ "gg_dm",              "Respawn",          "1 0",                       "Instant|Next round",                  CAT_MATCH,  SC_MODE,   "" },
	{ "gg_dm_spawn_random", "Spawn points",     "2 0",                       "Random|Team spawns",                  CAT_MATCH,  SC_MODE,   "" },
	{ "gg_dm_spawn_delay",  "Respawn delay",    "0.5 1.5 3 5",               "0.5s 1.5s 3s 5s",                     CAT_MATCH,  SC_MODE,   "" },
	{ "gg_dm_sp_time",      "Spawn protection", "0 2 4",                     "Off 2s 4s",                           CAT_MATCH,  SC_MODE,   "" },
	{ "gm_gg_order",        "Weapon order",     "0 1 2 3 4",                "Classic|No shotguns|Short game|Big guns first|Pistols & snipers", CAT_MATCH, SC_MODE, "g" },
	{ "gg_warmup_timer_setting", "Warmup",       "0 30 60",                  "Off 30s 60s",                         CAT_MATCH,  SC_MODE,   "" },
	{ "gg_ignore_bots",     "Bots can win",     "0 2",                      "Yes No",                              CAT_MATCH,  SC_MODE,   "" },
	{ "gg_bots_skipnade", "Bots skip grenade level", "0 1", "No|Yes", CAT_BOT, SC_MODE, "" },
	{ "gg_kills_per_lvl",   "Kills per gun",    "1 2 3 5",                   "1 2 3 5",                             CAT_MATCH,  SC_MODE,   "" },
	{ "gg_kills_botmod",    "Bot kills count",  "1 0.5",                     "Full|Half",                           CAT_MATCH,  SC_MODE,   "" },
	{ "gg_turbo",           "New gun",          "1 0",                       "Right away|Next spawn",               CAT_MATCH,  SC_MODE,   "" },
	{ "gg_knife_pro",       "Knife steals a level", "1 0",                       "Yes No",                              CAT_MATCH,  SC_MODE,   "" },
	{ "gg_nade_glock",      "Pistol with grenade", "1 0",                       "Yes No",                              CAT_MATCH,  SC_MODE,   "" },
	{ "gg_handicap_on", "Late joiners start", "0 1 2", "Level 1|Average level|Lowest level", CAT_MATCH, SC_MODE, "" },
	{ "gg_nade_refresh", "New grenade after", "0 3 5 10", "Off|3s|5s|10s", CAT_MATCH, SC_MODE, "" },
	{ "gg_give_armor", "Armor", "0 100", "None|Kevlar + helmet", CAT_MATCH, SC_MODE, "" },
	{ "gg_awp_oneshot", "AWP one shot", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "gg_triple_on", "Triple bonus", "0 2", "Off|On", CAT_MATCH, SC_MODE, "" },
	{ "gg_suicide_penalty", "Suicide loses a level", "1 0", "Yes|No", CAT_MATCH, SC_MODE, "" },
	{ "gg_map_iterations", "Games per map", "1 2 3", "1|2|3", CAT_MATCH, SC_MODE, "" },
	{ "gg_teamplay_knife_mod", "Knife level kills", "0.33 0.5 1", "A third|Half|All", CAT_MATCH, SC_MODE, "" },
	{ "gg_teamplay_nade_mod", "Grenade level kills", "0.33 0.5 1", "A third|Half|All", CAT_MATCH, SC_MODE, "" },
	{ "zp_deathmatch",      "Respawn",          "0 1 2 3 4",                 "Off|As human|As zombie|Random|Balanced", CAT_MATCH,  SC_MODE,   "" },
	{ "zp_spawn_delay",     "Respawn delay",    "2 5 10",                    "2s 5s 10s",                           CAT_MATCH,  SC_MODE,   "" },
	{ "zp_zombie_health_scale", "Zombie health", "0.5 1 1.5 2",             "Half|Normal|1.5x|Double",             CAT_MATCH,  SC_MODE,   "" },
	{ "zp_zombie_speed_scale", "Zombie speed",  "0.8 1 1.2 1.4",            "Slower|Normal|Faster|Much faster",    CAT_MATCH,  SC_MODE,   "" },
	{ "zp_zombie_first_hp", "First zombie health", "1 2 3",                 "Normal|Double|Triple",                CAT_MATCH,  SC_MODE,   "" },
	{ "zp_human_speed",     "Human speed",      "0 240 280",                "Weapon speed|Normal|Fast",            CAT_MATCH,  SC_MODE,   "" },
	{ "zp_nvg_give",        "Night vision",     "1 2 0",                    "Auto on|In inventory|None",           CAT_MATCH,  SC_MODE,   "" },
	{ "zp_human_health",    "Human health",     "100 200 500",               "100 200 500",                         CAT_MATCH,  SC_MODE,   "" },
	{ "gm_zp_specials",     "Special rounds",   "10 20 50",                 "Often|Sometimes|Rarely",              CAT_MATCH,  SC_MODE,   "z" },
	{ "zp_nem_enabled",     "Nemesis rounds",   "1 0",                       "On Off",                              CAT_MATCH,  SC_MODE,   "" },
	{ "zp_surv_enabled",    "Survivor rounds",  "1 0",                       "On Off",                              CAT_MATCH,  SC_MODE,   "" },
	{ "zp_knockback", "Knockback", "0 1", "Off|On", CAT_MATCH, SC_MODE, "" },
	{ "zp_leap_zombies", "Zombie leap", "0 1 2 3", "Off|All zombies|First zombie|Last zombie", CAT_MATCH, SC_MODE, "" },
	{ "zp_delay", "Infection starts after", "5 10 15 20", "5s|10s|15s|20s", CAT_MATCH, SC_MODE, "" },
	{ "zp_extra_items", "Extra items", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "zp_zombie_classes", "Zombie classes", "1 0", "On|Off", CAT_MATCH, SC_MODE, "" },
	{ "zp_human_last_extrahp", "Last human bonus HP", "0 100 250 500", "None|+100|+250|+500", CAT_MATCH, SC_MODE, "" },
	{ "zp_zombie_armor", "Damage zombies take", "0.5 0.75 1", "Half|75% (normal)|Full", CAT_MATCH, SC_MODE, "" },
	{ "zp_human_damage_reward", "Damage per ammo pack", "250 500 1000 0", "250|500|1000|Off", CAT_MATCH, SC_MODE, "" },
	{ "zp_human_unlimited_ammo", "Human unlimited ammo", "0 1 2", "Off|Reserve ammo|No reloads", CAT_MATCH, SC_MODE, "" },
	{ "zp_remove_doors", "Remove doors", "0 1 2", "Keep|Rotating ones|All", CAT_MATCH, SC_MODE, "" },
	{ "zp_gamemode_delay", "Infection starts after", "10 15 20 30", "10s|15s|20s|30s", CAT_MATCH, SC_MODE, "" },
	{ "zp_respawn_delay", "Respawn delay", "2 3 5 10", "2s|3s|5s|10s", CAT_MATCH, SC_MODE, "" },
	{ "zp_zombie_first_hp_multiplier", "First zombie health", "1.0 2.0 3.0", "Normal|Double|Triple", CAT_MATCH, SC_MODE, "" },
	{ "zp_leap_zombie", "Zombie leap", "0 1 2 3", "Off|All zombies|First zombie|Last zombie", CAT_MATCH, SC_MODE, "" },
	{ "zp_ammop_winner", "Ammo packs for a win", "1 3 5 10", "1|3|5|10", CAT_MATCH, SC_MODE, "" },
	{ "zp_ammop_zombie_damaged_hp", "Damage per ammo pack", "250 500 1000", "250|500|1000", CAT_MATCH, SC_MODE, "" },
	{ "zp_buy_custom_time", "Weapon menu time", "15 25 60", "15s|25s|60s", CAT_MATCH, SC_MODE, "" },
	{ "zp_nvision_zombie", "Zombie night vision", "2 1 0", "Auto on|In inventory|None", CAT_MATCH, SC_MODE, "" },
	{ "zp_human_armor_default", "Human armor", "0 100 200", "None|100|200", CAT_MATCH, SC_MODE, "" },
	{ "zp_grenade_frost_duration", "Frost grenade freeze", "2 3 5", "2s|3s|5s", CAT_MATCH, SC_MODE, "" },

	{ "gm_weapons",         "Weapons",          "0 1 2 3 4 5 6",            "All Knives Pistols Deagle AWP Scout Grenades", CAT_FUN, SC_MODE, "w" },
	{ "sv_gravity",         "Gravity",          "800 600 400 210",          "Normal|Low|Lower|Scoutz & Knivez",    CAT_FUN,    SC_MODE,   "" },
	{ "sv_airaccelerate",   "Air control",      "10 100",                   "Normal|Surf / bhop",                  CAT_FUN,    SC_MODE,   "" },
	{ "sv_maxvelocity", "Top speed", "2000 3500", "Normal|Surf (3500)", CAT_FUN, SC_MODE, "" },
	{ "gm_infammo",         "Unlimited ammo",   "0 1",                      "Off On",                              CAT_FUN,    SC_MODE,   "" },
	{ "gm_hsonly",          "Headshots only",   "0 1",                      "Off On",                              CAT_FUN,    SC_MODE,   "" },
	{ "zp_lighting",        "Zombie darkness",  "a b d g 0",                "Pitch black|Very dark|Dark|Dim|Normal lighting", CAT_MATCH, SC_MODE, "" },
	{ "gm_autobhop",        "Auto bunnyhop",    "0 1",                      "Off On",                              CAT_FUN,    SC_MODE,   "" },
	{ "gm_tracers",         "Bullet tracers",   "0 1 2",                    "Off Tracers Lasers",                  CAT_FUN,    SC_GLOBAL, "" },
	{ "gm_dmgnumbers",      "Damage numbers",   "0 1",                      "Off On",                              CAT_FUN,    SC_GLOBAL, "" },
	{ "mp_infinite_grenades", "Infinite grenades", "0 1",                       "Off On",                              CAT_FUN,  SC_MODE,   "" },
	{ "gm_impacts",         "Show bullet impacts", "0 1",                       "Off On",                              CAT_FUN,  SC_GLOBAL,   "" },
	{ "gm_nadetrail",       "Grenade trails",   "0 1",                       "Off On",                              CAT_FUN,  SC_GLOBAL,   "" },
	// "w": only modes with normal rounds (Zombie Plague, Deathrun, Base Builder and SoccerJam run their own respawns)
	{ "gm_autorespawn",     "Respawn me instantly", "0 1",                  "Off On",                              CAT_FUN,    SC_MODE,   "w" },
	{ "gm_infmoney",        "Unlimited money",  "0 1",                      "Off On",                              CAT_FUN,    SC_MODE,   "" }
}

// Max backpack ammo, indexed by CSW_*
new const MAXBP[31] = { 0, 52, 0, 90, 0, 32, 0, 100, 90, 0, 120, 100, 100, 90, 90, 90, 100, 120, 30, 120, 200, 32, 90, 120, 90, 0, 35, 90, 90, 0, 100 }

new const BOT_COUNTS[] = { 0, 1, 2, 3, 4, 5, 7, 9, 11, 13, 15, 19, 23, 31 }

new const GIVE_WEAPONS[][][] =
{
	{ "weapon_ak47",      "GM_GIVE_AK47" },
	{ "weapon_m4a1",      "GM_GIVE_M4A1" },
	{ "weapon_awp",       "GM_GIVE_AWP" },
	{ "weapon_deagle",    "GM_GIVE_DEAGLE" },
	{ "weapon_scout",     "GM_GIVE_SCOUT" },
	{ "weapon_m249",      "GM_GIVE_M249" },
	{ "weapon_mp5navy",   "GM_GIVE_MP5NAVY" },
	{ "weapon_p90",       "GM_GIVE_P90" },
	{ "weapon_xm1014",    "GM_GIVE_XM1014" },
	{ "weapon_sg552",     "GM_GIVE_SG552" },
	{ "weapon_aug",       "GM_GIVE_AUG" },
	{ "weapon_g3sg1",     "GM_GIVE_G3SG1" },
	{ "weapon_elite",     "GM_GIVE_ELITE" },
	{ "nades",            "GM_GIVE_NADES" },
	{ "armor",            "GM_GIVE_ARMOR" }
}

new const ADMIN_MENUS[][][] =
{
	{ "amx_kickmenu",        "GM_ADMIN_AMX_KICKMENU" },
	{ "amx_banmenu",         "GM_ADMIN_AMX_BANMENU" },
	{ "amx_slapmenu",        "GM_ADMIN_AMX_SLAPMENU" },
	{ "amx_teammenu",        "GM_ADMIN_AMX_TEAMMENU" },
	{ "amx_clcmdmenu",       "GM_ADMIN_AMX_CLCMDMENU" },
	{ "amx_votemapmenu",     "GM_ADMIN_AMX_VOTEMAPMENU" },
	{ "gm_votemode",         "GM_ADMIN_GM_VOTEMODE" },
	{ "amx_restmenu",        "GM_ADMIN_AMX_RESTMENU" },
	{ "amx_statscfgmenu",    "GM_ADMIN_AMX_STATSCFGMENU" },
	{ "amx_cvarmenu",        "GM_ADMIN_AMX_CVARMENU" },
	{ "amx_plugincvarmenu",  "GM_ADMIN_AMX_PLUGINCVARMENU" },
	{ "amx_plugincmdmenu",   "GM_ADMIN_AMX_PLUGINCMDMENU" },
	{ "amx_pausecfgmenu",    "GM_ADMIN_AMX_PAUSECFGMENU" },
	{ "amx_cmdmenu",         "GM_ADMIN_AMX_CMDMENU" },
	{ "amx_cfgmenu",         "GM_ADMIN_AMX_CFGMENU" },
	{ "amx_speechmenu",      "GM_ADMIN_AMX_SPEECHMENU" },
	{ "amx_langmenu",        "GM_ADMIN_AMX_LANGMENU" },
	{ "amxmodmenu",          "GM_ADMIN_AMXMODMENU" }
}

enum { MC_DE, MC_CS, MC_OBJ, MC_SURF, MC_FUN, MC_OTHER, MC_COUNT }
new const MAPCAT_KEYS[MC_COUNT][] = { "GM_MAPCAT_0", "GM_MAPCAT_1", "GM_MAPCAT_2", "GM_MAPCAT_3", "GM_MAPCAT_4", "GM_MAPCAT_5" }

new bool:g_BotHams
new bool:g_Paused
// (one more than modes.ini may fill: gm_modes_reload keeps a mode taken off while it plays)
new g_ModeId[MAX_MODES + 1][32]
new g_ModeName[MAX_MODES + 1][48]
new g_ModeDesc[MAX_MODES + 1][64]
new g_ModeCmd[MAX_MODES + 1][32]
new g_ModeFlags[MAX_MODES + 1][8]
new g_ModeGroup[MAX_MODES + 1]     // where it's listed (ls_modegroups.inc: LS_GROUP_ID)
new g_ModeCount
new g_Cur

new g_AddonId[MAX_ADDONS][32]
new g_AddonName[MAX_ADDONS][48]
new g_AddonPlugins[MAX_ADDONS][160]
new g_AddonDesc[MAX_ADDONS][64]
new g_AddonCmd[MAX_ADDONS][32]
new bool:g_AddonOn[MAX_ADDONS]
new bool:g_AddonLoaded[MAX_ADDONS]
new g_AddonCount

// Each add-on's settings (its configs/gamemodes/addons/<id>.ini), read once instead of
// opening the file for every setting on every gm_status. Read again when the file changes.
enum _:AddonSet
{
	AS_Cvar[32],
	AS_Name[32],
	AS_Values[96],
	AS_Labels[128]
}
new Array:g_AddonSets[MAX_ADDONS]
new g_AddonIniTime[MAX_ADDONS]
new Float:g_AddonCheckAt

// When status.json was last written: the panel polls every 2 seconds (more with a phone
// open too), and one written under a second ago is still current
new Float:g_StatusAt = -10.0

#define MAX_PRESETS 48

new g_PresetId[MAX_PRESETS][24]
new g_PresetName[MAX_PRESETS][40]
new g_PresetDesc[MAX_PRESETS][64]
new g_PresetMode[MAX_PRESETS][32]
new g_PresetMap[MAX_PRESETS][32]
new g_PresetBots[MAX_PRESETS]
new g_PresetSettings[MAX_PRESETS][1024]
new bool:g_PresetUser[MAX_PRESETS]
new g_PresetCount
new g_PickPreset[33]
new bool:g_ApplyingPreset

new bool:g_SavedHas[sizeof SETTINGS]
new g_SavedVal[sizeof SETTINGS][40]
// global.cfg's bot_quota: the app's Play count (Play, Settings > Bots, a new server), kept as it is
// when the menu writes global.cfg; the menu's own count goes in the mode's file (bot_quota: SC_MODE)
new g_PlayBots[8]

new Array:g_Maps
new Array:g_MapNav

new g_PickMode[33]      // mode chosen in the mode menu, -1 = keep current
new g_PickCat[33]
new g_Target[33]        // player picked in player tools
new bool:g_God[33]
new bool:g_Noclip[33]

new bool:g_Career
new bool:g_LearnGuard, Float:g_LearnTimelimit
new bool:g_LearnSeen                              // the bots were seen learning this map (BotProgress)
new bool:g_Reloading
new bool:g_FirstMap               // the first map since the server started
new bool:g_ModeSwitched           // this map runs another mode than the last map did (same server run)
new g_ProfileLoaded[96]           // bot_profile_db as this map loaded (CZ reads it before plugins)
new g_CurGone                     // gm_modes_reload: the mode playing now was taken off (listed until the map changes, not picked again)
new g_GoMode = -1                 // the mode picked for the next map (-1: the current one)
new g_NextMode = -1, g_NextMap[32] // a vote's mode for when this map ends (gm_pubserver), and its map
new bool:g_NextByRotation         // ... picked by the mode rotation, not a vote
new Float:g_MapsAt = -100.0       // when g_Maps was last read from the maps folders
new g_pBotPlay                    // gm_botplay: how bots play together on this map (botplay.ini)
new g_ReloadNote[96]
new g_ReloadNoteFile[160]   // the same note for reloadnote.txt: its key, then its values, tab-separated
#define MODEL_SLOTS 511
#define MODEL_SLACK 4                // a map's own studio models (env_model, cyclers) and rounding
// Base Builder's count before it has been measured on this server (Loner-Strike's plugins,
// the game and Base Builder's ~95 models: 260-263 measured on the four shipped bb_ maps, 2026-11-14)
#define BASEBUILDER_SLOTS 264
new g_ModelMax                    // the highest model slot handed out on this map (see "Model slots")
new bool:g_NoFit                  // this map has too many models for the mode: its plugins were paused
new g_SafeFrom[32]                // safe mode: the mode turned off on this load (it stopped the server twice while starting)
new bool:g_SafeWriting            // ... switching to Classic for it (its note stays)
new g_NoFitMode[32]               // ... that mode
new g_NavPolls

new g_CfgDir[128], g_DataDir[128]
// the Owner's claim in game (claim_owner)
#define OWNER_FLAGS "abcdefghijklmnopqrstu"
// (the app writes the code just before the game starts joining: a slow start still fits)
#define CLAIM_SECS 120
new bool:g_Claimed[MAX_PLAYERS + 1]
new bool:g_ClaimWait[MAX_PLAYERS + 1]    // an Owner claim waiting for Reunion's answer (gm_claim_hw)
new bool:g_ClaimListed[MAX_PLAYERS + 1]  // ...and whether the claim file listed this ID
new g_ClaimNote[MAX_PLAYERS + 1][16]
new g_pWeapons, g_pBotWeapons, g_pInfAmmo, g_pHsOnly, g_pLoadout
// gm_weapons' guns (apply_weapons): the CSW_ bits a weapon-restricted preset lets anyone hold, 0 = no limit.
// amx_restrict only stops buying, so a map's own guns (armoury_entity), a dropped gun and a
// game_player_equip are stopped here (fy_pool_day in Pistols Only: 24 of 33 kills were rifles, 2026-12-18)
new g_WeapAllow
const WA_PISTOLS = (1<<CSW_GLOCK18)|(1<<CSW_USP)|(1<<CSW_P228)|(1<<CSW_DEAGLE)|(1<<CSW_ELITE)|(1<<CSW_FIVESEVEN)
const WA_NADES = (1<<CSW_HEGRENADE)|(1<<CSW_FLASHBANG)|(1<<CSW_SMOKEGRENADE)
const WA_ALWAYS = (1<<CSW_KNIFE)|(1<<CSW_C4)
new bool:g_MapPlacedForced, g_MapPlacedWas[8]
new g_pGGOrder, g_pZPSpecials, g_pNoBomb, g_pImpacts, g_pNadeTrail
new bool:g_Recording, g_DemoName[64]
new g_pBhop, g_pTracers, g_pDmgNumbers
new g_BeamSpr, g_HudSync[2], g_HudNext, g_HudNav
new Float:g_PreHealth[33]
new g_pAutoRespawn, g_pInfMoney, g_pAutoDiff
new g_DiffKills, g_DiffDeaths

// practice: one saved spot per player
new Float:g_SavedPos[33][3], Float:g_SavedAng[33][3], bool:g_HasPos[33]

// crash memory and round-start summary
new g_CrashMap[32]
new bool:g_SummaryShown
// a round is over or hasn't begun (freeze time): from the round's end or a new round to Round_Start
new bool:g_RoundQuiet = true
new g_LastPreset[80]

// kill feed / chat log for the control panel (ring buffer of JSON fragments)
#define MAX_EVENTS 40
new g_EvBody[MAX_EVENTS][256]
new g_EvTime[MAX_EVENTS]
new g_EvSeq

// The map's own sky (its worldspawn sets sv_skyname, its light_environment the sky color, as the
// map loads), read before any mode's plugin changes them: Zombie Plague (4.3 and 5.0) puts its
// own sky and a black sky color in and never takes them out, so the next map without a sky or a
// light_environment of its own kept them. Put back as the map ends (plugin_end).
new g_MapSky[32], g_MapSkyColor[3]
new const SKYCOLOR_CVARS[][] = { "sv_skycolor_r", "sv_skycolor_g", "sv_skycolor_b" }

public plugin_precache()
{
	// every language's words (data/lang/loner_*.txt), before anything prints
	ls_register_dictionaries()
	get_cvar_string("sv_skyname", g_MapSky, charsmax(g_MapSky))
	for (new i = 0; i < 3; i++)
		g_MapSkyColor[i] = get_cvar_num(SKYCOLOR_CVARS[i])
	register_forward(FM_PrecacheModel, "fw_precache_model_post", 1)
	g_BeamSpr = precache_model("sprites/laserbeam.spr")
	apply_hostage_ai()
	safe_mode_guard()
	if (!g_SafeFrom[0])
		precache_guard()
}

// Hostage AI (gm_hostage_ai): Condition Zero's hostages (they follow, crouch, flee, talk) or
// the classic CS 1.6 ones. ReGameDLL ships hostage_ai_enable 0, so Condition Zero got 1.6's
// hostages; this turns CZ's back on. The game DLL reads it as each hostage precaches, before
// plugin_init, so it's set here, from the saved choice (global.cfg) as plugin_precache runs
// before the cvar exists on a server's first map. A change takes effect on the next map
// (hostages made for one kind don't switch halfway). CS 1.6 without CZ's hostage models stays
// classic: the game DLL turns it off itself.
apply_hostage_ai()
{
	new p = get_cvar_pointer("hostage_ai_enable")
	if (!p)
		return
	new on = 1, q = get_cvar_pointer("gm_hostage_ai")
	if (q)
		on = get_pcvar_num(q)
	new path[192], line[96], key[32], val[16]
	get_datadir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/global.cfg")
	new f = fopen(path, "rt")
	if (f)
	{
		while (fgets(f, line, charsmax(line)))
		{
			trim(line)
			parse(line, key, charsmax(key), val, charsmax(val))
			if (equali(key, "gm_hostage_ai") && val[0])
				on = str_to_num(val)
		}
		fclose(f)
	}
	set_pcvar_num(p, on ? 1 : 0)
}

public plugin_natives()
{
	// for gm_pubserver's mode vote: the modes, the maps that suit one, and switching
	register_library("gm_modes")
	register_native("gm_modes_count", "n_modes_count")
	register_native("gm_modes_info", "n_modes_info")
	register_native("gm_modes_group", "n_modes_group")
	register_native("gm_modes_current", "n_modes_current")
	register_native("gm_modes_maps", "n_modes_maps")
	register_native("gm_modes_go", "n_modes_go")
	register_native("gm_modes_next", "n_modes_next")
	register_native("gm_modes_rotation", "n_modes_rotation")
	// still loads without gm_community
	set_native_filter("native_filter")
}

public native_filter(const name[], index, trap)
{
	return (!trap && equal(name, "gm_chat_blocked")) ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

// the map that comes next (nextmap.amxx's amx_nextmap), for the app's top bar: "" when it's
// this one again or not known
next_map_name()
{
	static next[32]
	next[0] = 0
	if (get_cvar_pointer("amx_nextmap"))
		get_cvar_string("amx_nextmap", next, charsmax(next))
	new cur[32]
	get_mapname(cur, charsmax(cur))
	if (!next[0] || equali(next, cur) || !is_map_valid(next) || contain(next, "^"") != -1)
		next[0] = 0
	return next
}

// rounds won by each team this map (the game's TeamScore), for the app's top bar
new g_RoundsT, g_RoundsCT
new g_LearnPct = -1                              // bots learning the map: percent (-1: not), and the step
new g_LearnStep[32]
new Float:g_LearnShownAt

public ev_teamscore()
{
	new team[16]
	read_data(1, team, charsmax(team))
	new n = read_data(2)
	if (equal(team, "TERRORIST"))
		g_RoundsT = n
	else if (equal(team, "CT"))
		g_RoundsCT = n
}

public plugin_init()
{
	register_event("TeamScore", "ev_teamscore", "a")
	// the bots learning a map: their progress bar is made for Condition Zero's screen and
	// comes out squashed in 1.6, so it's shown here instead (and passed to the app)
	new mBot = get_user_msgid("BotProgress")
	if (mBot)
		register_message(mBot, "msg_botprogress")
	register_plugin(PLUGIN, VERSION, AUTHOR)

	g_pWeapons    = register_cvar("gm_weapons", "0")
	g_pGGOrder    = register_cvar("gm_gg_order", "0")
	g_pNoBomb     = register_cvar("gm_nobomb", "0")
	register_cvar("gm_hostage_ai", "1")
	g_pImpacts    = register_cvar("gm_impacts", "0")
	g_pNadeTrail  = register_cvar("gm_nadetrail", "0")
	g_pZPSpecials = register_cvar("gm_zp_specials", "20")
	g_pBotWeapons = register_cvar("gm_bot_weapons", "0")
	g_pInfAmmo    = register_cvar("gm_infammo", "0")
	g_pHsOnly     = register_cvar("gm_hsonly", "0")
	g_pLoadout    = register_cvar("gm_loadout", "")
	g_pBhop       = register_cvar("gm_autobhop", "0")
	g_pTracers    = register_cvar("gm_tracers", "0")
	g_pDmgNumbers = register_cvar("gm_dmgnumbers", "0")
	g_pAutoRespawn = register_cvar("gm_autorespawn", "0")
	g_pInfMoney   = register_cvar("gm_infmoney", "0")
	g_pAutoDiff   = register_cvar("gm_autodiff", "0")
	set_task(60.0, "task_autodiff", TASK_AUTODIFF, _, _, "b")

	register_clcmd("gamequick", "cmd_quick")
	// the Loner-Strike menu: the overlay's controls in the game (fullscreen)
	register_clcmd("lsmenu", "cmd_lsmenu")
	register_clcmd("say /lsmenu", "cmd_lsmenu")
	register_clcmd("say_team /lsmenu", "cmd_lsmenu")
	register_clcmd("say /q", "cmd_quick")
	register_clcmd("gm_savepos", "cmd_savepos")
	register_clcmd("gm_loadpos", "cmd_loadpos")
	register_srvcmd("gm_pos", "srv_pos")
	register_srvcmd("gm_crash", "srv_crash")
	register_srvcmd("gm_ownerend", "srv_ownerend")

	RegisterHam(Ham_Killed, "player", "fw_killed_post", 1)
	register_event("Money", "ev_money", "b")
	register_event("DeathMsg", "ev_death", "a")
	register_logevent("ev_roundstart", 2, "1=Round_Start")
	register_logevent("ev_roundend", 2, "1=Round_End")
	register_event("HLTV", "ev_newround", "a", "1=0", "2=0")
	register_event("SendAudio", "ev_win_t", "a", "2&%!MRAD_terwin")
	register_event("SendAudio", "ev_win_ct", "a", "2&%!MRAD_ctwin")
	register_event("SendAudio", "ev_win_draw", "a", "2&%!MRAD_rounddraw")
	register_clcmd("say", "hook_say")
	register_clcmd("say_team", "hook_say")
	register_cvar("gm_mappresets", "1")
	// for gm_humanbots: 0 team, 1 solo, 2 hold (set once the mode for this map is known)
	g_pBotPlay = register_cvar("gm_botplay", "1")

	register_clcmd("gamemenu", "cmd_menu")
	register_clcmd("say /gm", "cmd_menu")
	register_clcmd("say /menu", "cmd_menu")
	register_clcmd("say /modes", "cmd_menu")
	register_clcmd("say_team /gm", "cmd_menu")

	// Control panel API (sent over RCON by the companion web app)
	register_srvcmd("gm_status", "srv_status")
	register_srvcmd("gm_quiet", "srv_quiet")
	register_srvcmd("gm_mode", "srv_mode")
	register_srvcmd("gm_claim_hw", "srv_claim_hw")
	register_srvcmd("gm_modes_reload", "srv_modes_reload")
	register_srvcmd("gm_map", "srv_map")
	register_srvcmd("gm_set", "srv_set")
	register_srvcmd("gm_addon", "srv_addon")
	register_srvcmd("gm_addonset", "srv_addonset")
	register_srvcmd("gm_restartmap", "srv_restartmap")
	register_srvcmd("gm_pause", "srv_pause")
	register_srvcmd("gm_do", "srv_do")
	register_srvcmd("gm_announce", "srv_announce")
	register_srvcmd("gm_team", "srv_team")
	register_srvcmd("gm_bots", "srv_bots")
	register_srvcmd("gm_match", "srv_match")
	register_srvcmd("gm_player", "srv_player")
	register_srvcmd("gm_nav", "srv_nav")
	register_srvcmd("gm_preset", "srv_preset")
	register_srvcmd("gm_mapfit", "srv_mapfit")
	register_srvcmd("gm_presetsave", "srv_presetsave")
	register_srvcmd("gm_presetdel", "srv_presetdel")
	register_clcmd("gm_presetname", "cmd_presetname")

	RegisterHam(Ham_Spawn, "player", "fw_spawn_post", 1)
	RegisterHam(Ham_TraceAttack, "player", "fw_traceattack")
	RegisterHam(Ham_TraceAttack, "player", "fw_traceattack_post", 1)
	RegisterHam(Ham_TraceAttack, "worldspawn", "fw_traceattack_post", 1)
	RegisterHam(Ham_TakeDamage, "player", "fw_takedamage_pre")
	RegisterHam(Ham_TakeDamage, "player", "fw_takedamage_post", 1)
	register_forward(FM_PlayerPreThink, "fw_prethink")
	register_forward(FM_SetModel, "fw_setmodel_post", 1)
	register_event("CurWeapon", "ev_curweapon", "be", "1=1")
	set_task(1.5, "task_bot_ammo", _, _, _, "b")   // bots get no CurWeapon messages
	// a weapon-restricted preset: no picking up, being handed or keeping a gun outside it (weapon_allowed)
	RegisterHam(Ham_Touch, "armoury_entity", "fw_armoury_touch")
	RegisterHam(Ham_Touch, "weaponbox", "fw_weaponbox_touch")
	new wname[32]
	for (new csw = CSW_P228; csw <= CSW_P90; csw++)
	{
		if (get_weaponname(csw, wname, charsmax(wname)) && wname[0])
			RegisterHam(Ham_Item_AddToPlayer, wname, "fw_weapon_added_post", 1)
	}
	g_HudSync[0] = CreateHudSyncObj()
	g_HudSync[1] = CreateHudSyncObj()
	g_HudNav = CreateHudSyncObj()

	get_configsdir(g_CfgDir, charsmax(g_CfgDir))
	get_datadir(g_DataDir, charsmax(g_DataDir))
	format(g_DataDir, charsmax(g_DataDir), "%s/gamemodes", g_DataDir)
	if (!dir_exists(g_DataDir))
		mkdir(g_DataDir)

	// what CZ loaded the bots from on this map (read before plugins start)
	get_cvar_string("bot_profile_db", g_ProfileLoaded, charsmax(g_ProfileLoaded))
	// localinfo outlives map changes but not the server: empty means a fresh start
	new up[4]
	get_localinfo("gm_up", up, charsmax(up))
	g_FirstMap = !up[0]
	if (g_FirstMap)
		set_localinfo("gm_up", "1")

	migrate_secret_files()
	apply_panel_rcon()

	g_Career = detect_career()
	check_last_session()
	read_data_line("lastpreset.txt", g_LastPreset, charsmax(g_LastPreset))

	load_modes()
	load_current()
	load_saved()
	check_roster_file()
	load_addons()
	load_presets()
	if (g_SafeFrom[0])
		fall_back_safe()
	else if (g_NoFit)
		fall_back_from_nofit()
	else
	{
		// past the map's first 20 s of frames: this mode starts fine (safe mode)
		set_task(20.0, "task_started_ok")
		remember_model_slots()
		check_map_presets()
	}
}

public plugin_cfg()
{
	note_mode_switch()
	// The app starts a game from loner_start.cfg (+exec), not +map: empty it now the server is
	// up, so a resolution change (the engine reloads and runs the command line again) lands
	// on the main menu instead of starting a second server in the same process, which crashes
	if (file_size("loner_start.cfg") > 0)
	{
		new f = fopen("loner_start.cfg", "wt")
		if (f)
			fclose(f)
	}
	// server.cfg (run after plugin_init) can bring back an old password
	apply_panel_rcon()
	// Career's per-night plan file (gm_scrim points the brain at it on a Career night): any other
	// game, even later in the same game session, plays the map's own plans
	if (get_cvar_pointer("bot_ls_plans_file") && !ls_career_on())
		set_cvar_string("bot_ls_plans_file", "")
	// (and its caller and the person's spot)
	if (get_cvar_pointer("bot_ls_caller") && !ls_career_on())
		set_cvar_string("bot_ls_caller", "")
	if (get_cvar_pointer("bot_ls_you_kind") && !ls_career_on())
		set_cvar_string("bot_ls_you_kind", "")
	if (get_cvar_pointer("bot_ls_knows") && !ls_career_on())
		set_cvar_string("bot_ls_knows", "")
	if (get_cvar_pointer("bot_ls_dryrun") && !ls_career_on())
		set_cvar_num("bot_ls_dryrun", 0)
	// (co-op Career's people, and the bench's bots-as-people switch)
	if (get_cvar_pointer("bot_ls_people") && !ls_career_on())
		set_cvar_string("bot_ls_people", "")
	if (get_cvar_pointer("bot_ls_people_bots") && !ls_career_on())
		set_cvar_num("bot_ls_people_bots", 0)
	if (g_Career)
	{
		career_cleanup()
		return
	}
	new map[32]
	get_mapname(map, charsmax(map))
	check_first_profile(map)
	if (g_Reloading)
	{
		set_task(0.5, "task_changelevel", 0, map, sizeof map)
		return
	}
	// server name, password and when bots join, from the start of the map (again at 4s)
	new path[192]
	formatex(path, charsmax(path), "%s/friends.cfg", g_DataDir)
	apply_cfg_now(path)
	career_clean(0)
	// (Practice: none till the drill says how many, a second in - not the last mode's count)
	keep_owned_quota(0)
	set_pcvar_num(g_pBotPlay, botplay_for(g_Cur, map))
	apply_ls_cvars()
	set_task(1.0, "task_apply")
	set_task(4.0, "task_reapply_saved")
	// invited bot friends join by name, once the saved bot count is back (and before gm_pubserver
	// starts letting the rest in a few at a time, at 6 s)
	set_task(4.3, "task_friends_invite", TASK_FRIENDS)
	set_task(5.0, "task_learn_guard_start")
	set_task(30.0, "task_edicts", TASK_EDICTS, _, _, "b")
	remember_recent()
	if (navbatch_active())
		set_task(3.0, "task_navbatch")
}

// CZ reads bot_profile_db when the game rules are made, before any plugin runs, so on
// the first map after the server starts the bot style or roster set last session (or
// on the panel since) isn't in yet: set it and load the map again, once.
check_first_profile(const map[])
{
	if (!g_FirstMap || navbatch_active())
		return
	new want[96]
	wanted_profile(g_Cur, map, want, charsmax(want))
	if (equali(want, g_ProfileLoaded))
		return
	set_cvar_string("bot_profile_db", want)
	// the reload's changelevel picks the style's file again: give it the saved style
	new s = find_setting("gm_botstyle")
	if (g_SavedHas[s] && get_cvar_pointer("gm_botstyle"))
		set_cvar_string("gm_botstyle", g_SavedVal[s])
	if (!g_Reloading)
	{
		g_Reloading = true
		log_amx("Bot personalities %s (loaded %s) - reloading %s", want, g_ProfileLoaded, map)
	}
}

// The control panel stores its RCON password here (written by the panel helper). Secret files
// have .ini names, which the engine never lets a player download (it serves .txt and .json).
apply_panel_rcon()
{
	new pw[64]
	read_data_line("panel_rcon.ini", pw, charsmax(pw))
	if (!pw[0])
		read_data_line("panel_rcon.txt", pw, charsmax(pw))
	if (pw[0])
		set_cvar_string("rcon_password", pw)
	// admins' passwords come in "_pw": a userinfo key starting with "_" stays between
	// the client and the server, any other goes to every player (the app pins it in friends.cfg too)
	new f = get_cvar_pointer("amx_password_field")
	if (f)
		set_pcvar_string(f, "_pw")
}

// Secret files from before 1.2 under .txt/.json names: moved to their .ini names (the app does
// the same), so players can't download them. One that differs from its .ini file is kept as a copy
// the engine never serves (panel_rcon.old.ini); one that can't be moved is tried again on the
// next map. An old plain-text claim code is only deleted.
migrate_secret_files()
{
	migrate_secret("panel_rcon.txt", "panel_rcon.ini", true)
	migrate_secret("friends.json", "friends.ini", true)
	migrate_secret("owner_claimed.txt", "owner_claimed.ini", true)
	migrate_secret("owner_claim.txt", "owner_claim.ini", false)
	migrate_secret("lslink/answers.txt", "lslink/answers.ini", true)
}

migrate_secret(const old[], const now[], bool:keep)
{
	new from[192], to[192]
	formatex(from, charsmax(from), "%s/%s", g_DataDir, old)
	if (!file_exists(from))
		return
	formatex(to, charsmax(to), "%s/%s", g_DataDir, now)
	if (keep)
	{
		if (file_size(to) <= 0)
		{
			if (file_exists(to))
				delete_file(to)
			rename_file(from, to, 1)
			return
		}
		if (!same_file(from, to))
		{
			// the first copy's name that's free, or already has the same in it
			new copyto[192], len = strlen(to) - 4
			for (new i = 1; i < 100; i++)
			{
				copy(copyto, len, to)
				if (i == 1)
					add(copyto, charsmax(copyto), ".old.ini")
				else
					format(copyto, charsmax(copyto), "%s.old%d.ini", copyto, i)
				if (!file_exists(copyto))
				{
					rename_file(from, copyto, 1)
					return
				}
				if (same_file(from, copyto))
				{
					delete_file(from)
					return
				}
			}
			return
		}
	}
	delete_file(from)
}

bool:same_file(const a[], const b[])
{
	new fa = fopen(a, "rb"), fb = fopen(b, "rb")
	new bool:same = fa && fb
	while (same)
	{
		new c = fgetc(fa)
		if (c != fgetc(fb))
			same = false
		else if (c == -1)
			break
	}
	if (fa)
		fclose(fa)
	if (fb)
		fclose(fb)
	return same
}

// A saved roster whose file isn't installed (Enhanced never was): back to Classic
check_roster_file()
{
	new r = find_setting("bot_profile_db")
	if (g_SavedHas[r] && !file_exists(g_SavedVal[r], true))
	{
		log_amx("Bot roster %s is missing - using BotProfile.db", g_SavedVal[r])
		set_setting(r, "BotProfile.db")
	}
	new cur[96]
	get_cvar_string("bot_profile_db", cur, charsmax(cur))
	if (!cur[0] || !file_exists(cur, true))
		set_cvar_string("bot_profile_db", "BotProfile.db")
}

public task_apply()
{
	apply_all(true)
}

// GunGame and Zombie Plague run their own config files around the same time as
// task_apply, so put the mode's settings and the saved ones back once they're done
public task_reapply_saved()
{
	if (g_Career)
		return
	new path[192], quota = get_cvar_num("bot_quota")
	formatex(path, charsmax(path), "%s/gamemodes/%s.cfg", g_CfgDir, g_ModeId[g_Cur])
	apply_cfg_now(path)
	formatex(path, charsmax(path), "%s/global.cfg", g_DataDir)
	apply_cfg_now(path)
	formatex(path, charsmax(path), "%s/mode_%s.cfg", g_DataDir, g_ModeId[g_Cur])
	strip_hidden_saved(path)
	apply_cfg_now(path)
	// server name and password from the panel's Friends tab
	formatex(path, charsmax(path), "%s/friends.cfg", g_DataDir)
	apply_cfg_now(path)
	career_clean(quota)
	keep_owned_quota(quota)
	keep_learn_guard()
	apply_panel_rcon()
	apply_gg_order(false)
	apply_zp_specials()
	apply_nobomb()
	sync_chasecam()
	sync_mode_cvars()
	apply_botstyle()
	apply_ls_cvars()
	practice_on_top()
}

// Practice: the drill's own cvars back over what was just put back (the mode's cfg: endless rounds,
// a 9-minute round, no freeze time; the saved settings: another mode's bot count). An active drill
// is never overridden by them: a retake or execute drill got practice.cfg's endless round and 31 bots
// 4 s into the map (2026-12-18). gm_practice's prac_cfg_again; a gm_practice without it is left be
// (keep_owned_quota still keeps its bot count).
practice_on_top()
{
	if (equali(g_ModeId[g_Cur], "practice") && callfunc_begin("prac_cfg_again", "gm_practice.amxx") == 1)
		callfunc_end()
}

// Practice: a small box where each of your bullets landed (red on players), for 4s
show_impact(id, const Float:at[3], bool:player)
{
	message_begin(MSG_ONE_UNRELIABLE, SVC_TEMPENTITY, _, id)
	write_byte(TE_BOX)
	write_coord(floatround(at[0] - 1.5))
	write_coord(floatround(at[1] - 1.5))
	write_coord(floatround(at[2] - 1.5))
	write_coord(floatround(at[0] + 1.5))
	write_coord(floatround(at[1] + 1.5))
	write_coord(floatround(at[2] + 1.5))
	write_short(40)
	if (player) { write_byte(255); write_byte(40);  write_byte(40);  }
	else        { write_byte(60);  write_byte(140); write_byte(255); }
	message_end()
}

// Practice: a trail behind thrown grenades
public fw_setmodel_post(ent, const model[])
{
	if (!get_pcvar_num(g_pNadeTrail) || !pev_valid(ent) || !equal(model, "models/w_", 9))
		return
	new r, g, b
	if (contain(model, "hegrenade") != -1)          { r = 255; g = 60;  b = 40;  }
	else if (contain(model, "flashbang") != -1)     { r = 255; g = 255; b = 255; }
	else if (contain(model, "smokegrenade") != -1)  { r = 80;  g = 255; b = 80;  }
	else
		return
	new classname[16]
	pev(ent, pev_classname, classname, charsmax(classname))
	if (!equal(classname, "grenade"))
		return
	message_begin(MSG_BROADCAST, SVC_TEMPENTITY)
	write_byte(TE_BEAMFOLLOW)
	write_short(ent)
	write_short(g_BeamSpr)
	write_byte(30)   // life (3s)
	write_byte(2)    // width
	write_byte(r)
	write_byte(g)
	write_byte(b)
	write_byte(180)  // brightness
	message_end()
}

public plugin_end()
{
	write_data_line("session.txt", "clean")
	if (g_MapSky[0])
		set_cvar_string("sv_skyname", g_MapSky)
	for (new i = 0; i < 3; i++)
		set_cvar_num(SKYCOLOR_CVARS[i], g_MapSkyColor[i])
	// a normal map change or quit: never counts against the mode (safe mode)
	safe_mark("end")
	apply_next_mode()
	if (g_Maps != Invalid_Array)
	{
		ArrayDestroy(g_Maps)
		ArrayDestroy(g_MapNav)
	}
}

// ---------------------------------------------------------------------------
// Tour of Duty detection
// ---------------------------------------------------------------------------

// The Tour of Duty screen sets a random sv_password and forces humans_join_team
// before running "career <map>". Normal New Game / Create Server do neither.
bool:detect_career()
{
	new pass[64], team[8]
	get_cvar_string("sv_password", pass, charsmax(pass))
	get_cvar_string("humans_join_team", team, charsmax(team))
	return pass[0] && (equali(team, "CT") || equali(team, "T"))
}

// Pause the current mode's plugins and undo any per-mode tweaks left in cvars.
career_cleanup()
{
	new path[192], line[128], name[64]
	formatex(path, charsmax(path), "%s/plugins-gamemode.ini", g_CfgDir)
	new f = fopen(path, "rt")
	if (f)
	{
		while (!feof(f))
		{
			fgets(f, line, charsmax(line))
			trim(line)
			if (!line[0] || line[0] == ';')
				continue
			parse(line, name, charsmax(name))
			pause("ac", name)
		}
		fclose(f)
	}
	// and the always-on plugins that would change a mission's game. Paused: the ones nothing calls
	// but by callfunc (which a paused plugin just turns down): gm_classes and gm_customweapons hand
	// out the last mode's classes and custom weapons, gm_tactics runs the bot brain's plans from chat.
	// Left running, each with its own Tour of Duty check: gm_botfun, gm_botvoice and gm_people (other
	// plugins call their natives, and a paused plugin's native is a runtime error for the caller),
	// gm_humanbots, gm_botchat, gm_pubserver, gm_atmosphere, gm_extras and gm_vip. Left as they are:
	// gm_community (stats, chat moderation and reports for the app), gm_botping (the scoreboard's
	// pings), gm_content (the host's own skins, already precached), gm_botapi (natives for other
	// plugins; it only acts on mods it recognizes), gm_trail (draws a plan's way, and missions have
	// none with the brain off) and restmenu (restricts only what a mode's config restricts, and
	// those aren't run in a mission).
	static const ALWAYS_OFF[][] = { "gm_classes.amxx", "gm_customweapons.amxx", "gm_tactics.amxx" }
	for (new i = 0; i < sizeof ALWAYS_OFF; i++)
		pause("ac", ALWAYS_OFF[i])
	set_pcvar_num(g_pWeapons, 0)
	set_pcvar_num(g_pBotWeapons, 0)
	set_pcvar_num(g_pInfAmmo, 0)
	set_pcvar_num(g_pHsOnly, 0)
	set_pcvar_string(g_pLoadout, "")
	apply_bot_weapons()
	set_cvar_num("sv_gravity", 800)
	set_cvar_num("sv_airaccelerate", 10)
	// a mission keeps its designed bots: Loner-Strike's bot brain off (apply_ls_cvars puts it
	// back on the next map that isn't a mission)
	if (cvar_exists("bot_ls_fight"))
	{
		static const LS[][] = { "bot_ls_fight", "bot_ls_solo", "bot_ls_routes", "bot_ls_lines", "bot_ls_pauses", "bot_ls_own_memory", "bot_ls_match" }
		for (new i = 0; i < sizeof LS; i++)
			set_cvar_num(LS[i], 0)
	}
	log_amx("Tour of Duty match detected - game mode plugins, classes, custom weapons and tactics paused, settings left alone.")
}

// ---------------------------------------------------------------------------
// Modes & config files
// ---------------------------------------------------------------------------

load_modes()
{
	new path[192], line[256], id[32], name[48], desc[64], cmd[32], flags[8], group[16]
	formatex(path, charsmax(path), "%s/gamemodes/modes.ini", g_CfgDir)

	new f = fopen(path, "rt")
	if (!f)
	{
		log_amx("Missing %s", path)
		copy(g_ModeId[0], charsmax(g_ModeId[]), "classic")
		copy(g_ModeName[0], charsmax(g_ModeName[]), "Classic")
		g_ModeGroup[0] = 0
		g_ModeCount = 1
		return
	}

	new over
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (!line[0] || line[0] == ';' || line[0] == '/')
			continue

		id[0] = name[0] = desc[0] = cmd[0] = flags[0] = group[0] = 0
		parse(line, id, charsmax(id), name, charsmax(name), desc, charsmax(desc), cmd, charsmax(cmd), flags, charsmax(flags), group, charsmax(group))
		if (!id[0])
			continue
		if (g_ModeCount >= MAX_MODES)
		{
			over++
			continue
		}

		copy(g_ModeId[g_ModeCount], charsmax(g_ModeId[]), id)
		copy(g_ModeName[g_ModeCount], charsmax(g_ModeName[]), name[0] ? name : id)
		copy(g_ModeDesc[g_ModeCount], charsmax(g_ModeDesc[]), desc)
		copy(g_ModeCmd[g_ModeCount], charsmax(g_ModeCmd[]), cmd)
		copy(g_ModeFlags[g_ModeCount], charsmax(g_ModeFlags[]), flags)
		// (no group, as in a line from before groups: the built-in mode's own, else More modes)
		g_ModeGroup[g_ModeCount] = ls_mode_group(id, group)
		g_ModeCount++
	}
	fclose(f)
	if (over)
	{
		log_amx("modes.ini lists %d modes; the Game Mode Menu holds %d, so the last %d are left out. Remove some modes.", MAX_MODES + over, MAX_MODES, over)
		server_print("[Game Mode] modes.ini lists more than %d modes: the last %d are left out.", MAX_MODES, over)
	}
}

// gm_modes_reload: reads modes.ini again now (the app sends it after adding or taking off a
// mode), so gm_mode <new> works on this map. Picks held by index keep pointing at the same
// mode by id; the mode playing now stays listed until the map changes even if it went.
public srv_modes_reload()
{
	status_stale()
	new cur[32], go[32], next[32], pick[33][32]
	copy(cur, charsmax(cur), g_ModeId[g_Cur])
	if (g_GoMode >= 0)
		copy(go, charsmax(go), g_ModeId[g_GoMode])
	if (g_NextMode >= 0)
		copy(next, charsmax(next), g_ModeId[g_NextMode])
	for (new i = 1; i <= 32; i++)
		if (g_PickMode[i] >= 0 && g_PickMode[i] < g_ModeCount)
			copy(pick[i], charsmax(pick[]), g_ModeId[g_PickMode[i]])
	new name[48], desc[64], cmd[32], flags[8]
	copy(name, charsmax(name), g_ModeName[g_Cur])
	copy(desc, charsmax(desc), g_ModeDesc[g_Cur])
	copy(cmd, charsmax(cmd), g_ModeCmd[g_Cur])
	copy(flags, charsmax(flags), g_ModeFlags[g_Cur])
	new group = g_ModeGroup[g_Cur]

	g_ModeCount = 0
	load_modes()
	new listed = g_ModeCount

	g_Cur = find_mode(cur)
	g_CurGone = g_Cur < 0
	if (g_CurGone)
	{
		g_Cur = g_ModeCount++
		copy(g_ModeId[g_Cur], charsmax(g_ModeId[]), cur)
		copy(g_ModeName[g_Cur], charsmax(g_ModeName[]), name)
		copy(g_ModeDesc[g_Cur], charsmax(g_ModeDesc[]), desc)
		copy(g_ModeCmd[g_Cur], charsmax(g_ModeCmd[]), cmd)
		copy(g_ModeFlags[g_Cur], charsmax(g_ModeFlags[]), flags)
		g_ModeGroup[g_Cur] = group
	}
	g_GoMode = go[0] ? find_mode(go) : -1
	g_NextMode = next[0] ? find_mode(next) : -1
	for (new i = 1; i <= 32; i++)
		if (g_PickMode[i] >= 0)
			g_PickMode[i] = pick[i][0] ? find_mode(pick[i]) : -1
	server_print("[Game Mode] Modes reloaded: %d", listed)
	return PLUGIN_HANDLED
}

find_mode(const id[])
{
	for (new i = 0; i < g_ModeCount; i++)
		if (equali(g_ModeId[i], id))
			return i
	return -1
}

read_data_line(const file[], out[], len)
{
	new path[192]
	formatex(path, charsmax(path), "%s/%s", g_DataDir, file)
	out[0] = 0
	new f = fopen(path, "rt")
	if (f)
	{
		fgets(f, out, len)
		trim(out)
		fclose(f)
	}
}

write_data_line(const file[], const value[])
{
	new path[192]
	formatex(path, charsmax(path), "%s/%s", g_DataDir, file)
	if (!value[0])
	{
		delete_file(path)
		return
	}
	new f = fopen(path, "wt")
	if (f)
	{
		fprintf(f, "%s^n", value)
		fclose(f)
	}
}

load_current()
{
	new id[32]
	read_data_line("current.txt", id, charsmax(id))
	g_Cur = max(find_mode(id), 0)
	// saved mode was uninstalled: rewrite the plugin list too, or its removed
	// .amxx files keep failing to load on every map
	if (id[0] && find_mode(id) < 0)
		write_mode_plugins(g_Cur)
	else if (!g_Career && !g_SafeFrom[0])
		heal_mode_plugins()
}

// AMXX loads the mode's plugins from plugins-gamemode.ini before any plugin runs, and
// current.txt can name a mode whose plugins aren't in it: a reinstall removes the list but
// keeps current.txt, and a server copy gets current.txt only. The mode's settings then run
// with none of its plugins (Last Stand: everyone CT in an endless round, no waves, the bots
// dead and nothing happening). Write the list and load the map again, once per mode per
// server start (a list that can't be written doesn't reload for ever).
heal_mode_plugins()
{
	if (mode_plugins_listed(g_Cur))
		return
	new done[32]
	get_localinfo("gm_healed", done, charsmax(done))
	if (equali(done, g_ModeId[g_Cur]))
	{
		log_amx("%s's plugins are still missing from plugins-gamemode.ini (can't write it?)", g_ModeId[g_Cur])
		return
	}
	set_localinfo("gm_healed", g_ModeId[g_Cur])
	write_mode_plugins(g_Cur)
	g_Reloading = true
	log_amx("%s's plugins weren't in plugins-gamemode.ini: written, loading the map again", g_ModeId[g_Cur])
}

// every plugin the mode lists (configs/gamemodes/<id>.plugins.ini) is in plugins-gamemode.ini
bool:mode_plugins_listed(mode)
{
	new src[192], dst[192], line[128], name[64]
	formatex(src, charsmax(src), "%s/gamemodes/%s.plugins.ini", g_CfgDir, g_ModeId[mode])
	formatex(dst, charsmax(dst), "%s/plugins-gamemode.ini", g_CfgDir)
	new f = fopen(src, "rt")
	if (!f)
		return true
	new bool:all = true
	while (all && fgets(f, line, charsmax(line)))
	{
		trim(line)
		if (!line[0] || line[0] == ';')
			continue
		parse(line, name, charsmax(name))
		if (containi(name, ".amxx") != -1 && !ini_lists_plugin(dst, name))
			all = false
	}
	fclose(f)
	return all
}

bool:ini_lists_plugin(const path[], const plugin[])
{
	new f = fopen(path, "rt")
	if (!f)
		return false
	new line[128], name[64], bool:found
	while (!found && fgets(f, line, charsmax(line)))
	{
		trim(line)
		if (!line[0] || line[0] == ';')
			continue
		parse(line, name, charsmax(name))
		found = equali(name, plugin) != 0
	}
	fclose(f)
	return found
}

mode_has_flag(mode, flag)
{
	return contain(g_ModeFlags[mode], fmt("%c", flag)) != -1
}

// Writes configs/plugins-gamemode.ini from the mode's plugin list. AMXX loads every
// configs/plugins-*.ini on map load, so this takes effect on the next map change.
write_mode_plugins(mode)
{
	new src[192], dst[192], line[192]
	formatex(src, charsmax(src), "%s/gamemodes/%s.plugins.ini", g_CfgDir, g_ModeId[mode])
	formatex(dst, charsmax(dst), "%s/plugins-gamemode.ini", g_CfgDir)

	new out = fopen(dst, "wt")
	if (!out)
		return
	fprintf(out, "; Generated by gamemodes.amxx - edit configs/gamemodes/%s.plugins.ini instead^n", g_ModeId[mode])

	new in = fopen(src, "rt")
	if (in)
	{
		while (!feof(in))
		{
			fgets(in, line, charsmax(line))
			fputs(out, line)
		}
		fclose(in)
	}
	fclose(out)
	write_data_line("current.txt", g_ModeId[mode])
	// a mode picked again: safe mode's note has done its job
	if (!g_SafeWriting)
		write_data_line("safemode.txt", "")
}

// A .cfg's settings in effect now, for the code right after: its cvars set at once, anything
// else in it queued (ls_cmd.inc). Never exec + server_exec: running the command queue here
// could run a map change waiting in it, inside this plugin's call - the 1.2 map change crash
apply_cfg_now(const path[])
{
	if (file_exists(path))
		ls_apply_cfg(path)
}

// base.cfg -> <mode>.cfg -> saved global settings -> saved mode settings -> add-on settings
apply_all(bool:restart)
{
	new path[192], quota = get_cvar_num("bot_quota")
	// (base.cfg and the mode's cfg set mp_weapons_allow_map_placed again: nothing of ours to put back)
	g_MapPlacedForced = false
	formatex(path, charsmax(path), "%s/gamemodes/base.cfg", g_CfgDir)
	apply_cfg_now(path)
	formatex(path, charsmax(path), "%s/gamemodes/%s.cfg", g_CfgDir, g_ModeId[g_Cur])
	apply_cfg_now(path)
	formatex(path, charsmax(path), "%s/global.cfg", g_DataDir)
	apply_cfg_now(path)
	formatex(path, charsmax(path), "%s/mode_%s.cfg", g_DataDir, g_ModeId[g_Cur])
	strip_hidden_saved(path)
	apply_cfg_now(path)
	for (new a = 0; a < g_AddonCount; a++)
	{
		if (!g_AddonLoaded[a])
			continue
		formatex(path, charsmax(path), "%s/gamemodes/addons/%s.cfg", g_CfgDir, g_AddonId[a])
		apply_cfg_now(path)
		formatex(path, charsmax(path), "%s/addon_%s.cfg", g_DataDir, g_AddonId[a])
		apply_cfg_now(path)
	}
	career_clean(quota)
	keep_owned_quota(quota)
	keep_learn_guard()

	apply_weapons()
	apply_gg_order(false)
	apply_zp_specials()
	apply_nobomb()
	sync_chasecam()
	sync_mode_cvars()
	apply_botstyle()
	apply_ls_cvars()
	practice_on_top()
	if (restart)
		server_cmd("sv_restart 1")
}

// gm_gg_order picks one of these for GunGame's gg_weapon_order
new const GG_ORDERS[][] =
{
	"glock18,usp,p228,deagle,fiveseven,elite,m3,xm1014,tmp,mac10,mp5navy,ump45,p90,galil,famas,ak47,scout,m4a1,sg552,aug,m249,hegrenade,knife",
	"glock18,usp,p228,deagle,fiveseven,elite,tmp,mac10,mp5navy,ump45,p90,galil,famas,ak47,scout,m4a1,sg552,aug,m249,hegrenade,knife",
	"glock18,deagle,mp5navy,p90,m3,famas,ak47,m4a1,awp,hegrenade,knife",
	"m249,aug,sg552,m4a1,ak47,famas,galil,scout,p90,ump45,mp5navy,mac10,tmp,xm1014,m3,elite,fiveseven,deagle,p228,usp,glock18,hegrenade,knife",
	"glock18,usp,p228,fiveseven,elite,deagle,scout,awp,sg550,g3sg1,hegrenade,knife"
}

// GunGame reads the order 6 seconds into the map; mid-map it needs telling
apply_gg_order(bool:now)
{
	if (!get_cvar_pointer("gg_weapon_order"))
		return
	set_cvar_string("gg_weapon_order", GG_ORDERS[clamp(get_pcvar_num(g_pGGOrder), 0, sizeof GG_ORDERS - 1)])
	if (now && callfunc_begin("setup_weapon_order", "gungame.amxx") == 1)
		callfunc_end()
}

// gm_zp_specials sets the 1-in-N chance of every Zombie Plague special round: 4.3's (zombie) or 5.0's (zp5,
// whose sniper and assassin rounds have rows of their own)
apply_zp_specials()
{
	if (!mode_has_flag(g_Cur, 'z'))
		return
	new n = clamp(get_pcvar_num(g_pZPSpecials), 2, 100)
	new const zp4[][] = { "zp_nem_chance", "zp_surv_chance", "zp_swarm_chance", "zp_multi_chance", "zp_plague_chance" }
	new const zp5[][] = { "zp_nemesis_chance", "zp_survivor_chance", "zp_swarm_chance", "zp_multi_chance", "zp_plague_chance", "zp_armageddon_chance" }
	if (equal(g_ModeId[g_Cur], "zp5"))
	{
		for (new i = 0; i < sizeof zp5; i++)
			if (get_cvar_pointer(zp5[i]))
				set_cvar_num(zp5[i], n)
		return
	}
	for (new i = 0; i < sizeof zp4; i++)
		if (get_cvar_pointer(zp4[i]))
			set_cvar_num(zp4[i], n)
}

saved_file(scope, path[], len)
{
	if (scope == SC_GLOBAL)
		formatex(path, len, "%s/global.cfg", g_DataDir)
	else
		formatex(path, len, "%s/mode_%s.cfg", g_DataDir, g_ModeId[g_Cur])
}

load_saved()
{
	new path[192], line[128], cvar[32], val[40]
	for (new scope = SC_GLOBAL; scope <= SC_MODE; scope++)
	{
		saved_file(scope, path, charsmax(path))
		new f = fopen(path, "rt")
		if (!f)
			continue
		while (!feof(f))
		{
			fgets(f, line, charsmax(line))
			trim(line)
			if (!line[0] || line[0] == '/')
				continue
			parse(line, cvar, charsmax(cvar), val, charsmax(val))
			if (scope == SC_GLOBAL && equali(cvar, "bot_quota"))
				copy(g_PlayBots, charsmax(g_PlayBots), val)
			new s = find_setting(cvar)
			// (a row this mode hides now - MODE_REPLACED - is the mode's own: strip_hidden_saved drops it)
			if (s != -1 && SETTINGS[s][SD_Scope] == scope && !(scope == SC_MODE && replaced_here(SETTINGS[s][SD_Cvar])))
			{
				g_SavedHas[s] = true
				copy(g_SavedVal[s], charsmax(g_SavedVal[]), val)
			}
		}
		fclose(f)
	}
	saved_file(SC_MODE, path, charsmax(path))
	strip_hidden_saved(path)
}

// A mode's saved file without the rows this mode hides (MODE_REPLACED): one saved before the row was hidden here
// (Zombie Escape's Endless rounds up to install-r57) would still override the mode's own cfg every map - ZE's
// mp_round_infinite "0" ended a round the moment a lone zombie fell - and the host can't see it to undo it.
// The file is written again only when it has one; every other line stays as it was
strip_hidden_saved(const path[])
{
	new f = fopen(path, "rt")
	if (!f)
		return
	new Array:keep = ArrayCreate(128), line[128], raw[128], cvar[32], dropped = 0
	while (!feof(f))
	{
		if (!fgets(f, raw, charsmax(raw)))
			break
		copy(line, charsmax(line), raw)
		trim(line)
		if (line[0] && line[0] != '/')
		{
			parse(line, cvar, charsmax(cvar))
			new s = find_setting(cvar)
			if (s != -1 && SETTINGS[s][SD_Scope] == SC_MODE && replaced_here(SETTINGS[s][SD_Cvar]))
			{
				log_amx("Saved %s for mode %s dropped: the mode sets it itself (the row is hidden there)", line, g_ModeId[g_Cur])
				dropped++
				continue
			}
		}
		if (line[0])
			ArrayPushString(keep, line)
	}
	fclose(f)
	if (dropped)
	{
		f = fopen(path, "wt")
		if (f)
		{
			for (new i = 0, n = ArraySize(keep); i < n; i++)
			{
				ArrayGetString(keep, i, line, charsmax(line))
				fprintf(f, "%s^n", line)
			}
			fclose(f)
		}
	}
	ArrayDestroy(keep)
}

write_saved(scope)
{
	new path[192]
	saved_file(scope, path, charsmax(path))
	new f = fopen(path, "wt")
	if (!f)
		return
	fprintf(f, "// Saved by the Game Mode Menu^n")
	if (scope == SC_GLOBAL && g_PlayBots[0])
		fprintf(f, "bot_quota ^"%s^"^n", g_PlayBots)
	for (new s = 0; s < sizeof SETTINGS; s++)
		if (g_SavedHas[s] && SETTINGS[s][SD_Scope] == scope)
			fprintf(f, "%s ^"%s^"^n", SETTINGS[s][SD_Cvar], g_SavedVal[s])
	fclose(f)
}

find_setting(const cvar[])
{
	for (new s = 0; s < sizeof SETTINGS; s++)
		if (equali(SETTINGS[s][SD_Cvar], cvar))
			return s
	return -1
}

set_setting(s, const val[])
{
	set_cvar_string(SETTINGS[s][SD_Cvar], val)

	new scope = SETTINGS[s][SD_Scope]
	if (scope != SC_NONE)
	{
		g_SavedHas[s] = true
		copy(g_SavedVal[s], charsmax(g_SavedVal[]), val)
		write_saved(scope)
	}
	// (the plan trail's switch: now someone's choice, gm_trail_explicit)
	if (equali(SETTINGS[s][SD_Cvar], "gm_trail") && get_cvar_pointer("gm_trail_explicit"))
		set_cvar_num("gm_trail_explicit", 1)
}

bool:presets_enabled()
{
	new s = find_setting("gm_mappresets")
	return !g_SavedHas[s] || str_to_num(g_SavedVal[s]) != 0
}

public task_save_quota()
{
	// (Practice's drill and a Career night set their own count: a change there isn't anyone's choice
	// for later)
	if (bots_owned())
		return
	new q[8]
	num_to_str(bot_quota_target(), q, charsmax(q))
	set_setting(find_setting("bot_quota"), q)
}

// Modes that set their own bot count, whatever was saved or played before: Practice (gm_practice's
// drill: how many its spots or plan need) and a Career night (gm_scrim adds the night's players).
// The saved counts (global.cfg's Play count, mode_<id>.cfg's) don't apply there and nothing there
// is saved as a count.
bool:bots_owned()
{
	return g_Career || ls_career_on() || equali(g_ModeId[g_Cur], "practice")
}

// Practice: the bot count as it was before the configs ran (the drill's, or 0 at the map's start),
// put back after them (Career's is career_clean's)
keep_owned_quota(quota)
{
	if (bots_owned() && !g_Career && !ls_career_on())
		set_cvar_num("bot_quota", quota)
}

// While gm_pubserver lets bots join a few at a time, bot_quota is held low;
// gm_botjoin_target is the full count then (0 otherwise).
bot_quota_target()
{
	new p = get_cvar_pointer("gm_botjoin_target")
	new target = p ? get_pcvar_num(p) : 0
	return target > 0 ? target : get_cvar_num("bot_quota")
}

// Bot count changes from the menu: let the rest join now and stop the ramp,
// so it doesn't later raise a count the player just picked.
end_bot_ramp()
{
	new p = get_cvar_pointer("gm_botjoin_target")
	if (!p || get_pcvar_num(p) <= 0)
		return
	set_cvar_num("bot_quota", get_pcvar_num(p))
	set_pcvar_num(p, 0)
}

// ---------------------------------------------------------------------------
// Map presets: maps listed in mappresets.ini switch to a mode automatically.
// The mode that was active before is restored on the next map without a preset.
// ---------------------------------------------------------------------------

preset_mode_for(const map[])
{
	new path[192], line[128], pattern[64], id[32]
	formatex(path, charsmax(path), "%s/gamemodes/mappresets.ini", g_CfgDir)
	new f = fopen(path, "rt")
	if (!f)
		return -1
	new result = -1
	while (!feof(f) && result == -1)
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (!line[0] || line[0] == ';' || line[0] == '/')
			continue
		parse(line, pattern, charsmax(pattern), id, charsmax(id))
		new len = strlen(pattern)
		if (len && pattern[len - 1] == '*')
		{
			if (equali(map, pattern, len - 1))
				result = find_mode(id)
		}
		else if (equali(map, pattern))
			result = find_mode(id)
	}
	fclose(f)
	return result
}

check_map_presets()
{
	new map[32], last[32]
	get_mapname(map, charsmax(map))
	read_data_line("lastmap.txt", last, charsmax(last))
	write_data_line("lastmap.txt", map)

	if (g_Career || navbatch_active() || equali(map, last) || !presets_enabled())
		return

	new premode[32]
	read_data_line("premode.txt", premode, charsmax(premode))

	new target = preset_mode_for(map)
	if (target >= 0)
	{
		// (a variant of the preset's mode stays: Battle Royale Duos on a br_ map) W3
		if (target == g_Cur || mode_family(g_ModeId[target], g_ModeId[g_Cur])) // W3
			return
		// an escape map from before ze_ (zm_*: Zombie Plague's preset) stays in Zombie Escape
		if (equali(g_ModeId[g_Cur], "ze") && zm_escape_map(map))
			return
		// a map with more models than the engine can load with the mode's own (the server
		// would stop while loading it): stay in this mode
		if (!mode_fits_map(target, map))
		{
			log_amx("Map preset: %s has too many models for %s (%d of %d slots) - staying in %s", map, g_ModeName[target], map_models_needed(target, map), MODEL_SLOTS, g_ModeName[g_Cur])
			return
		}
		if (!premode[0])
			write_data_line("premode.txt", g_ModeId[g_Cur])
		set_reload_note("GM_NOTE_MAP_PRESET", mode_mark(target))
	}
	else
	{
		if (!premode[0])
			return
		write_data_line("premode.txt", "")
		target = find_mode(premode)
		if (target < 0 || target == g_Cur)
			return
		set_reload_note("GM_NOTE_BACK_TO", mode_mark(target))
	}

	write_mode_plugins(target)
	g_Cur = target
	g_Reloading = true
	write_data_line("reloadnote.txt", g_ReloadNoteFile)
	log_amx("%s - reloading %s", g_ReloadNote, map)
}

// ---------------------------------------------------------------------------
// Model slots: the engine loads at most 512 models a map (slot 0 is never used). The
// game, every plugin and the map's own brush pieces (doors, breakables, Base Builder's
// blocks: "*1", "*2"...) share them, and one too many stops the server while the map
// loads ("Model '*252' failed to precache because the item count is over the 512
// limit"). A map's brush pieces load after everything else, so a mode fits a map when
// the mode's own count (the game, the plugins and the mode's models, measured each time
// the mode plays) plus the map's pieces stay under the limit.
// ---------------------------------------------------------------------------

new Trie:g_MapPieces = Invalid_Trie

public fw_precache_model_post(const model[])
{
	new n = get_orig_retval()
	if (n > g_ModelMax)
		g_ModelMax = n
}

// the map's brush pieces (models lump size / 64, minus the world itself); 0 when unknown
map_pieces(const map[])
{
	if (!map[0])
		return 0
	new key[32], n
	copy(key, charsmax(key), map)
	strtolower(key)
	if (g_MapPieces == Invalid_Trie)
		g_MapPieces = TrieCreate()
	else if (TrieGetCell(g_MapPieces, key, n))
		return n
	n = 0
	new f = fopen(fmt("maps/%s.bsp", map), "rb", true)
	if (f)
	{
		// header: version, then 15 lumps of (offset, length); the models lump is number 14
		new version, len
		fread(f, version, BLOCK_INT)
		if (version == 30 && fseek(f, 4 + 14 * 8 + 4, SEEK_SET) == 0 && fread(f, len, BLOCK_INT) > 0 && len > 0)
			n = max(len / 64 - 1, 0)
		fclose(f)
	}
	TrieSetCell(g_MapPieces, key, n)
	return n
}

// the mode's own count: measured the last time it played here, else a known one
mode_slots_for(const id[])
{
	new path[192], line[64], m[32], v[12], n
	new datadir[128]
	get_datadir(datadir, charsmax(datadir))
	formatex(path, charsmax(path), "%s/gamemodes/modelslots.ini", datadir)
	new f = fopen(path, "rt")
	if (f)
	{
		while (fgets(f, line, charsmax(line)))
		{
			trim(line)
			parse(line, m, charsmax(m), v, charsmax(v))
			if (equali(m, id))
			{
				n = str_to_num(v)
				break
			}
		}
		fclose(f)
	}
	if (n <= 0 && equali(id, "basebuilder"))
		n = BASEBUILDER_SLOTS
	return n
}

map_models_needed(mode, const map[])
{
	if (mode < 0 || mode >= g_ModeCount)
		return 0
	return mode_slots_for(g_ModeId[mode]) + map_pieces(map)
}

bool:slots_fit(slots, pieces)
{
	return slots <= 0 || pieces <= 0 || slots + pieces + MODEL_SLACK <= MODEL_SLOTS
}

bool:mode_fits_map(mode, const map[])
{
	if (mode < 0 || mode >= g_ModeCount)
		return true
	return slots_fit(mode_slots_for(g_ModeId[mode]), map_pieces(map))
}

// gm_mapfit <mode> <map>: whether the mode can play the map (its model slots)
public srv_mapfit()
{
	new id[32], map[32]
	read_argv(1, id, charsmax(id))
	read_argv(2, map, charsmax(map))
	new mode = find_mode(id)
	if (mode < 0 || !is_map_valid(map))
	{
		server_print("[Game Mode] Usage: gm_mapfit <mode id> <installed map>")
		return PLUGIN_HANDLED
	}
	new slots = mode_slots_for(g_ModeId[mode]), pieces = map_pieces(map)
	server_print("[Game Mode] %s on %s: %d model slots for the mode + %d map pieces of %d - %s", g_ModeName[mode], map, slots, pieces, MODEL_SLOTS, slots_fit(slots, pieces) ? "fits" : "too many")
	return PLUGIN_HANDLED
}

// While this map loads, before the mode's plugins load their models: when the mode can't fit
// the map (a map change the checks above didn't see: the app starting a game, a rotation, the
// console), pause the mode's plugins so the map still loads; plugin_init then picks a mode
// that fits and loads the map again.
precache_guard()
{
	new datadir[128], path[192], mode[32], map[32]
	get_datadir(datadir, charsmax(datadir))
	formatex(path, charsmax(path), "%s/gamemodes/current.txt", datadir)
	new f = fopen(path, "rt")
	if (!f)
		return
	fgets(f, mode, charsmax(mode))
	fclose(f)
	trim(mode)
	get_mapname(map, charsmax(map))
	new slots = mode_slots_for(mode), pieces = map_pieces(map)
	if (!mode[0] || slots_fit(slots, pieces))
		return

	new paused = pause_mode_plugins()
	g_NoFit = true
	copy(g_NoFitMode, charsmax(g_NoFitMode), mode)
	log_amx("%s has too many models for %s (%d + %d of %d slots): its %d plugins are paused on this load", map, mode, slots, pieces, MODEL_SLOTS, paused)
}

// pauses the mode's plugins (plugins-gamemode.ini) on this load, before their precache and init
pause_mode_plugins()
{
	new cfg[128], path[192], line[128], plugin[64], paused
	get_configsdir(cfg, charsmax(cfg))
	formatex(path, charsmax(path), "%s/plugins-gamemode.ini", cfg)
	new f = fopen(path, "rt")
	if (f)
	{
		while (fgets(f, line, charsmax(line)))
		{
			trim(line)
			if (!line[0] || line[0] == ';')
				continue
			parse(line, plugin, charsmax(plugin))
			if (containi(plugin, ".amxx") != -1 && pause("ac", plugin))
				paused++
		}
		fclose(f)
	}
	return paused
}

// ---------------------------------------------------------------------------
// Safe mode: data/gamemodes/modestart.txt is "<mode> <map> <start|ok|end> <starts that failed>".
// "start" is written while a map loads, "ok" once it's had 20 s of frames, "end" on a normal map
// change or quit. A start still at "start" when the next one begins ended in a crash or a hang
// (the watchdog ended it); two of the same mode in a row and the server starts in Classic, with
// a note for the app (safemode.txt) until a mode is picked again.
// ---------------------------------------------------------------------------

// failed starts in a row, given the last record and the mode about to start (pure: the decision)
stock safe_fails(const lastMode[], const lastState[], lastFails, const mode[])
{
	if (!mode[0] || !equali(lastMode, mode) || !equal(lastState, "start"))
		return 0
	return lastFails + 1
}

stock bool:safe_fall_back(fails, const mode[])
{
	return fails >= 2 && mode[0] && !equali(mode, "classic")
}

safe_path(path[], len, const file[])
{
	new datadir[128]
	get_datadir(datadir, charsmax(datadir))
	formatex(path, len, "%s/gamemodes/%s", datadir, file)
}

safe_write(const mode[], const map[], const st[], fails)
{
	new path[192]
	safe_path(path, charsmax(path), "modestart.txt")
	new f = fopen(path, "wt")
	if (f)
	{
		fprintf(f, "%s %s %s %d^n", mode, map, st, fails)
		fclose(f)
	}
}

// the mode and map of this load, as recorded, with a new state
safe_mark(const what[])
{
	new path[192], line[128], mode[32], map[32], st[8], n[8]
	safe_path(path, charsmax(path), "modestart.txt")
	new f = fopen(path, "rt")
	if (!f)
		return
	fgets(f, line, charsmax(line))
	fclose(f)
	parse(line, mode, charsmax(mode), map, charsmax(map), st, charsmax(st), n, charsmax(n))
	if (mode[0])
		safe_write(mode, map, what, 0)
}

public task_started_ok()
{
	safe_mark("ok")
}

// While this map loads (before the mode's plugins load): the last start of this same mode never
// got going, twice: its plugins are paused, and plugin_init switches to Classic and loads again
safe_mode_guard()
{
	new path[192], line[128], mode[32], map[32], lm[32], lmap[32], lst[8], ln[8]
	safe_path(path, charsmax(path), "current.txt")
	new f = fopen(path, "rt")
	if (f)
	{
		fgets(f, mode, charsmax(mode))
		fclose(f)
	}
	trim(mode)
	safe_path(path, charsmax(path), "modestart.txt")
	f = fopen(path, "rt")
	if (f)
	{
		fgets(f, line, charsmax(line))
		fclose(f)
		parse(line, lm, charsmax(lm), lmap, charsmax(lmap), lst, charsmax(lst), ln, charsmax(ln))
	}
	get_mapname(map, charsmax(map))
	new fails = safe_fails(lm, lst, str_to_num(ln), mode)
	if (!safe_fall_back(fails, mode))
	{
		safe_write(mode[0] ? mode : "classic", map, "start", fails)
		return
	}
	new paused = pause_mode_plugins()
	copy(g_SafeFrom, charsmax(g_SafeFrom), mode)
	log_amx("Safe mode: %s stopped the server %d times in a row while starting (last on %s): its %d plugins are paused, starting in Classic", mode, fails, lmap, paused)
	// (the reload into Classic is a normal start of its own)
	safe_write("classic", map, "end", 0)
}

// after safe_mode_guard: Classic, the note, and load the map again
fall_back_safe()
{
	new map[32]
	get_mapname(map, charsmax(map))
	write_data_line("lastmap.txt", map)
	write_data_line("premode.txt", "")
	new target = find_mode("classic")
	if (target < 0)
		target = 0
	new was = find_mode(g_SafeFrom), wasname[48], note[192]
	copy(wasname, charsmax(wasname), was >= 0 ? g_ModeName[was] : g_SafeFrom)
	formatex(note, charsmax(note), "%s was turned off after it stopped the server twice while starting; fix it or switch back to it", wasname)
	write_data_line("safemode.txt", note)
	set_reload_note("GM_NOTE_SAFE_MODE", was >= 0 ? mode_mark(was) : wasname)
	write_data_line("reloadnote.txt", g_ReloadNoteFile)
	g_SafeWriting = true
	write_mode_plugins(target)
	g_SafeWriting = false
	g_Cur = target
	g_Reloading = true
	log_amx("Safe mode: %s - reloading %s in %s", note, map, g_ModeName[target])
}

// after precache_guard: back to the mode from before a map preset, else Classic, and reload
fall_back_from_nofit()
{
	new map[32], premode[32]
	get_mapname(map, charsmax(map))
	// the reload must not apply this map's preset again
	write_data_line("lastmap.txt", map)
	read_data_line("premode.txt", premode, charsmax(premode))
	write_data_line("premode.txt", "")
	new target = find_mode(premode)
	if (target < 0 || equali(g_ModeId[target], g_NoFitMode) || !mode_fits_map(target, map))
		target = find_mode("classic")
	if (target < 0 || equali(g_ModeId[target], g_NoFitMode))
		return
	new was = find_mode(g_NoFitMode), wasname[48]
	copy(wasname, charsmax(wasname), was >= 0 ? g_ModeName[was] : "that mode")
	set_reload_note("GM_NOTE_TOO_MANY_MODELS", map, was >= 0 ? mode_mark(was) : wasname, mode_mark(target))
	write_mode_plugins(target)
	g_Cur = target
	g_Reloading = true
	write_data_line("reloadnote.txt", g_ReloadNoteFile)
	log_amx("%s - reloading %s", g_ReloadNote, map)
}

// Measures the mode's own count on this map (every slot handed out, less the map's brush
// pieces) for mode_slots_for. The world and any studio models the map places count as the
// mode's, so it errs on the safe side.
remember_model_slots()
{
	new total = g_ModelMax, most = global_get(glb_maxEntities), model[8], pieces
	new bool:seen[MODEL_SLOTS + 1]
	for (new e = 1; e < most; e++)
	{
		if (!pev_valid(e))
			continue
		new idx = pev(e, pev_modelindex)
		if (idx <= 0 || idx > MODEL_SLOTS)
			continue
		if (idx > total)
			total = idx
		pev(e, pev_model, model, charsmax(model))
		if (model[0] == '*' && !seen[idx])
		{
			seen[idx] = true
			pieces++
		}
	}
	// (the map's brush pieces as the .bsp has them: the engine precaches every one at load, but a
	// piece whose entity is gone - a broken crate or window - isn't seen above, and counting only
	// the live ones made a breakable map's mode count swing, e.g. Death Race 182 vs 197 with 15
	// crates broken, and refuse maps that fit)
	new mapname[32]
	get_mapname(mapname, charsmax(mapname))
	pieces = max(pieces, map_pieces(mapname))
	new slots = total - pieces
	if (slots <= 0 || g_Cur < 0 || g_Cur >= g_ModeCount)
		return

	// rewrite modelslots.ini with this mode's line replaced
	new path[192], line[64], m[32]
	formatex(path, charsmax(path), "%s/modelslots.ini", g_DataDir)
	new Array:keep = ArrayCreate(64)
	new f = fopen(path, "rt")
	if (f)
	{
		while (fgets(f, line, charsmax(line)))
		{
			trim(line)
			parse(line, m, charsmax(m))
			if (line[0] && line[0] != ';' && !equali(m, g_ModeId[g_Cur]))
				ArrayPushString(keep, line)
		}
		fclose(f)
	}
	f = fopen(path, "wt")
	if (f)
	{
		fprintf(f, "; Model slots each mode uses before a map's own pieces (gamemodes.amxx measures them)^n")
		for (new i = 0; i < ArraySize(keep); i++)
		{
			ArrayGetString(keep, i, line, charsmax(line))
			fprintf(f, "%s^n", line)
		}
		fprintf(f, "%s %d^n", g_ModeId[g_Cur], slots)
		fclose(f)
	}
	ArrayDestroy(keep)
}

// ---------------------------------------------------------------------------
// Bot navigation (.nav) tools
// ---------------------------------------------------------------------------

bool:has_nav(const map[])
{
	return bool:file_exists(fmt("maps/%s.nav", map), true)
}

bool:navbatch_active()
{
	return bool:file_exists(fmt("%s/navqueue.txt", g_DataDir))
}

// Safety net: when the map is close to the engine's entity limit (a crash with
// "ED_Alloc: no free edicts"), clear dropped weapons the proper way
public task_edicts()
{
	new used = engfunc(EngFunc_NumberOfEntities), most = global_get(glb_maxEntities)
	if (used * 100 < most * 85)
		return
	new ent = MaxClients, cleared
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "weaponbox")) > 0)
	{
		new model[24]
		pev(ent, pev_model, model, charsmax(model))
		if (equal(model, "models/w_backpack.mdl"))   // the bomb
			continue
		set_pev(ent, pev_nextthink, get_gametime() + 0.1)   // its Kill think frees the guns inside too
		cleared++
	}
	log_amx("Entities at %d of %d - cleared %d dropped weapons", used, most, cleared)
}

// Learning a big map can outlast the map timer, and a map change throws the work
// away, so the timer is held at 0 until the .nav file is saved.
public task_learn_guard_start()
{
	new map[32]
	get_mapname(map, charsmax(map))
	if (!g_Career && get_cvar_num("bot_quota") > 0 && !has_nav(map))
		learn_guard_start()
}

// Saved settings put back while the guard holds the timer: their limit waits for the bots
keep_learn_guard()
{
	if (!g_LearnGuard)
		return
	new Float:t = get_cvar_float("mp_timelimit")
	if (t > 0.0)
	{
		g_LearnTimelimit = t
		set_cvar_float("mp_timelimit", 0.0)
	}
}

learn_guard_start()
{
	if (g_LearnGuard)
		return
	g_LearnGuard = true
	g_LearnTimelimit = get_cvar_float("mp_timelimit")
	set_cvar_float("mp_timelimit", 0.0)
	set_task(5.0, "task_learn_guard", TASK_LEARNGUARD, _, _, "b")
	if (g_LearnTimelimit > 0.0)
		gm_print(0, "GM_LEARN_TIMER_PAUSED")
}

public task_learn_guard()
{
	new map[32]
	get_mapname(map, charsmax(map))
	if (!has_nav(map))
		return
	remove_task(TASK_LEARNGUARD)
	g_LearnGuard = false
	// The nav came from outside while no bot was learning the map (the app's nav pack, after the
	// map loaded without one): the bots only read a map's nav as it loads, so it's loaded again for
	// them (H3, c13 Arch bench: a server made before the pack arrived sat with no bots).
	if (!g_LearnSeen)
	{
		log_amx("%s's bot navigation arrived after the map loaded: loading it again for the bots", map)
		server_cmd("changelevel %s", map)
		return
	}
	// mp_timelimit counts from map start, so give the full time again from now
	if (g_LearnTimelimit > 0.0)
	{
		set_cvar_float("mp_timelimit", g_LearnTimelimit + get_gametime() / 60.0)
		gm_print(0, "GM_LEARN_DONE", floatround(g_LearnTimelimit))
	}
}

// CZ has no "generate" command: learning starts when a bot spawns on a map
// without a .nav file. Bots that are already in (and stuck) are re-added.
start_learning()
{
	learn_guard_start()
	if (get_playersnum_ex(GetPlayers_ExcludeHuman))
	{
		server_cmd("bot_kick")
		set_task(1.0, "task_addbot")
	}
	else
		server_cmd("bot_add")
	g_NavPolls = 0
	remove_task(TASK_NAVPOLL)
	set_task(5.0, "task_navpoll", TASK_NAVPOLL, _, _, "b")
}

public task_addbot()
{
	server_cmd("bot_add")
}

// bot_nav_analyze is carried out by a bot, so make sure one is in the game.
start_analyze()
{
	if (get_playersnum_ex(GetPlayers_ExcludeHuman))
		server_cmd("bot_nav_analyze")
	else
	{
		server_cmd("bot_add")
		set_task(3.0, "task_analyze")
	}
}

public task_analyze()
{
	server_cmd("bot_nav_analyze")
}

public task_navpoll()
{
	new map[32]
	get_mapname(map, charsmax(map))
	g_NavPolls++

	if (has_nav(map))
	{
		remove_task(TASK_NAVPOLL)
		gm_print(0, "GM_NAV_SAVED", map)
		if (navbatch_active())
			set_task(2.0, "task_navbatch")
		return
	}
	if (navbatch_active())
	{
		set_hudmessage(100, 200, 255, -1.0, 0.15, 0, 0.0, 5.5, 0.0, 0.0, -1)
		ShowSyncHudMsg(0, g_HudNav, "%L", LANG_PLAYER, "GM_HUD_NAVBATCH", map, navqueue_count())
		if (g_NavPolls > 120) // ~10 minutes without a result: skip this map
		{
			remove_task(TASK_NAVPOLL)
			navqueue_remove(map)
			set_task(1.0, "task_navbatch")
		}
	}
}

navqueue_count()
{
	new path[192], line[64], n
	formatex(path, charsmax(path), "%s/navqueue.txt", g_DataDir)
	new f = fopen(path, "rt")
	if (!f)
		return 0
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (line[0])
			n++
	}
	fclose(f)
	return n
}

// Removes a map from the queue and returns the first remaining map without a .nav file.
navqueue_remove(const map[], next[] = "", nlen = 0)
{
	new path[192], line[64]
	formatex(path, charsmax(path), "%s/navqueue.txt", g_DataDir)
	new Array:keep = ArrayCreate(32)
	new f = fopen(path, "rt")
	if (f)
	{
		while (!feof(f))
		{
			fgets(f, line, charsmax(line))
			trim(line)
			if (line[0] && !equali(line, map) && !has_nav(line))
				ArrayPushString(keep, line)
		}
		fclose(f)
	}
	if (nlen)
		next[0] = 0
	if (!ArraySize(keep))
		delete_file(path)
	else
	{
		f = fopen(path, "wt")
		if (f)
		{
			for (new i = 0; i < ArraySize(keep); i++)
			{
				ArrayGetString(keep, i, line, charsmax(line))
				fprintf(f, "%s^n", line)
			}
			fclose(f)
		}
		if (nlen)
			ArrayGetString(keep, 0, next, nlen)
	}
	ArrayDestroy(keep)
}

public task_navbatch()
{
	if (!navbatch_active())
		return
	new map[32], next[32]
	get_mapname(map, charsmax(map))
	if (!has_nav(map))
	{
		start_learning()
		return
	}
	navqueue_remove(map, next, charsmax(next))
	if (!next[0])
	{
		gm_print(0, "GM_NAVBATCH_DONE")
		return
	}
	gm_print(0, "GM_NAVBATCH_NEXT", next, navqueue_count())
	set_task(3.0, "task_changelevel", 0, next, sizeof next)
}

// A shipped .nav can be broken (bots stuck, or CZ stops with "No areas for this
// zone"). Move it to data/gamemodes/navbackup, reload the map, and learn it again.
rebuild_nav()
{
	new map[32]
	get_mapname(map, charsmax(map))
	rebuild_nav_map(map)
}

rebuild_nav_map(const map[])
{
	new backup[192], path[96]
	formatex(backup, charsmax(backup), "%s/navbackup", g_DataDir)
	if (!dir_exists(backup))
		mkdir(backup)
	format(backup, charsmax(backup), "%s/%s.nav", backup, map)

	new const dirs[][] = { "maps", "../cstrike/maps" }
	for (new i = 0; i < sizeof dirs; i++)
	{
		formatex(path, charsmax(path), "%s/%s.nav", dirs[i], map)
		if (!file_exists(path))
			continue
		if (file_exists(backup))
			delete_file(backup)
		if (!rename_file(path, backup, 1))
			delete_file(path)
	}
	if (has_nav(map))
	{
		gm_print(0, "GM_NAV_REMOVE_FAILED", map)
		return
	}

	new f = fopen(fmt("%s/navqueue.txt", g_DataDir), "wt")
	if (f)
	{
		fprintf(f, "%s^n", map)
		fclose(f)
	}
	gm_print(0, "GM_NAV_REBUILDING", map)
	new data[32]
	copy(data, charsmax(data), map)
	set_task(1.5, "task_changelevel", 0, data, sizeof data)
}

start_navbatch(id)
{
	build_maps()
	new path[192], map[32], count
	formatex(path, charsmax(path), "%s/navqueue.txt", g_DataDir)
	new f = fopen(path, "wt")
	if (!f)
		return
	for (new i = 0; i < ArraySize(g_Maps); i++)
	{
		if (ArrayGetCell(g_MapNav, i))
			continue
		ArrayGetString(g_Maps, i, map, charsmax(map))
		fprintf(f, "%s^n", map)
		count++
	}
	fclose(f)
	if (!count)
	{
		delete_file(path)
		gm_print(id, "GM_NAVBATCH_NONE")
		return
	}
	gm_print(0, "GM_NAVBATCH_START", count)
	set_task(1.0, "task_navbatch")
}

// ---------------------------------------------------------------------------
// Add-ons
// ---------------------------------------------------------------------------

// configs/gamemodes/addons.ini:  id "Name" "plugin1.amxx plugin2.amxx" "Description" "options command"
load_addons()
{
	new path[192], line[384], id[32], name[48], plugins[160], desc[64], cmd[32]
	formatex(path, charsmax(path), "%s/gamemodes/addons.ini", g_CfgDir)

	new f = fopen(path, "rt")
	if (!f)
		return
	while (!feof(f) && g_AddonCount < MAX_ADDONS)
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (!line[0] || line[0] == ';' || line[0] == '/')
			continue
		id[0] = name[0] = plugins[0] = desc[0] = cmd[0] = 0
		parse(line, id, charsmax(id), name, charsmax(name), plugins, charsmax(plugins), desc, charsmax(desc), cmd, charsmax(cmd))
		if (!id[0] || !plugins[0])
			continue
		copy(g_AddonId[g_AddonCount], charsmax(g_AddonId[]), id)
		copy(g_AddonName[g_AddonCount], charsmax(g_AddonName[]), name[0] ? name : id)
		copy(g_AddonPlugins[g_AddonCount], charsmax(g_AddonPlugins[]), plugins)
		copy(g_AddonDesc[g_AddonCount], charsmax(g_AddonDesc[]), desc)
		copy(g_AddonCmd[g_AddonCount], charsmax(g_AddonCmd[]), cmd)
		g_AddonSets[g_AddonCount] = Invalid_Array
		g_AddonCount++
	}
	fclose(f)

	formatex(path, charsmax(path), "%s/addons.txt", g_DataDir)
	f = fopen(path, "rt")
	if (!f)
		return
	while (!feof(f))
	{
		fgets(f, id, charsmax(id))
		trim(id)
		for (new i = 0; i < g_AddonCount; i++)
			if (id[0] && equali(id, g_AddonId[i]))
				g_AddonOn[i] = g_AddonLoaded[i] = true
	}
	fclose(f)

	// the ones running this map are in every status: read their settings now
	for (new i = 0; i < g_AddonCount; i++)
		if (g_AddonLoaded[i])
			load_addon_settings(i)
}

// Saves enabled add-ons and writes configs/plugins-gmaddons.ini (loaded on next map).
write_addons()
{
	new path[192], name[64], pos
	formatex(path, charsmax(path), "%s/addons.txt", g_DataDir)
	new f = fopen(path, "wt")
	if (f)
	{
		for (new i = 0; i < g_AddonCount; i++)
			if (g_AddonOn[i])
				fprintf(f, "%s^n", g_AddonId[i])
		fclose(f)
	}

	formatex(path, charsmax(path), "%s/plugins-gmaddons.ini", g_CfgDir)
	f = fopen(path, "wt")
	if (!f)
		return
	fprintf(f, "; Generated by gamemodes.amxx - toggle add-ons from the in-game menu^n")
	for (new i = 0; i < g_AddonCount; i++)
	{
		if (!g_AddonOn[i])
			continue
		pos = 0
		while ((pos = argparse(g_AddonPlugins[i], pos, name, charsmax(name))) != -1)
			fprintf(f, "%s^n", name)
	}
	fclose(f)
}

bool:addons_pending()
{
	for (new i = 0; i < g_AddonCount; i++)
		if (g_AddonOn[i] != g_AddonLoaded[i])
			return true
	return false
}

// configs/gamemodes/addons/<id>.ini:  cvar "Label" "value1 value2 ..." "Label1|Label2|..."
addon_ini(a, path[], len)
{
	formatex(path, len, "%s/gamemodes/addons/%s.ini", g_CfgDir, g_AddonId[a])
}

bool:addon_has_options(a)
{
	new path[192]
	addon_ini(a, path, charsmax(path))
	return g_AddonCmd[a][0] || file_exists(path)
}

// Reads (or reads again) an add-on's settings into g_AddonSets[a].
load_addon_settings(a)
{
	new path[192], line[384], set[AddonSet]
	addon_ini(a, path, charsmax(path))
	if (g_AddonSets[a] == Invalid_Array)
		g_AddonSets[a] = ArrayCreate(AddonSet)
	else
		ArrayClear(g_AddonSets[a])
	g_AddonIniTime[a] = file_exists(path) ? GetFileTime(path, FileTime_LastChange) : 0
	new f = fopen(path, "rt")
	if (!f)
		return
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (!line[0] || line[0] == ';' || line[0] == '/')
			continue
		arrayset(set, 0, sizeof set)
		parse(line, set[AS_Cvar], charsmax(set[AS_Cvar]), set[AS_Name], charsmax(set[AS_Name]), set[AS_Values], charsmax(set[AS_Values]), set[AS_Labels], charsmax(set[AS_Labels]))
		ArrayPushArray(g_AddonSets[a], set)
	}
	fclose(f)
}

// An add-on updated while the game runs: at most every 10 seconds, read again the
// settings of any whose ini changed since.
check_addon_settings()
{
	new Float:now = get_gametime()
	if (now < g_AddonCheckAt)
		return
	g_AddonCheckAt = now + 10.0
	new path[192]
	for (new a = 0; a < g_AddonCount; a++)
	{
		if (g_AddonSets[a] == Invalid_Array)
			continue
		addon_ini(a, path, charsmax(path))
		if ((file_exists(path) ? GetFileTime(path, FileTime_LastChange) : 0) != g_AddonIniTime[a])
			load_addon_settings(a)
	}
}

bool:read_addon_setting(a, n, cvar[], clen, name[], nlen, values[], vlen, labels[], llen)
{
	if (g_AddonSets[a] == Invalid_Array)
		load_addon_settings(a)
	if (n < 0 || n >= ArraySize(g_AddonSets[a]))
		return false
	new set[AddonSet]
	ArrayGetArray(g_AddonSets[a], n, set)
	copy(cvar, clen, set[AS_Cvar])
	copy(name, nlen, set[AS_Name])
	copy(values, vlen, set[AS_Values])
	copy(labels, llen, set[AS_Labels])
	return true
}

save_addon_settings(a)
{
	new path[192], cvar[32], name[32], values[96], labels[128], cur[64]
	formatex(path, charsmax(path), "%s/addon_%s.cfg", g_DataDir, g_AddonId[a])
	new f = fopen(path, "wt")
	if (!f)
		return
	fprintf(f, "// Saved by the Game Mode Menu^n")
	for (new n = 0; read_addon_setting(a, n, cvar, charsmax(cvar), name, charsmax(name), values, charsmax(values), labels, charsmax(labels)); n++)
	{
		if (!get_cvar_pointer(cvar))
			continue
		get_cvar_string(cvar, cur, charsmax(cur))
		fprintf(f, "%s ^"%s^"^n", cvar, cur)
	}
	fclose(f)
}

// ---------------------------------------------------------------------------
// Weapon presets, bot weapons, loadouts, effects
// ---------------------------------------------------------------------------

apply_weapons()
{
	switch (get_pcvar_num(g_pWeapons))
	{
		case 1: { server_cmd("amx_restrict on");                                     set_pcvar_string(g_pLoadout, "knife");  set_pcvar_num(g_pBotWeapons, 3); }
		case 2: { server_cmd("amx_restrict on;amx_restrict off pistol ammo equip"); set_pcvar_string(g_pLoadout, "");       set_pcvar_num(g_pBotWeapons, 1); }
		case 3: { server_cmd("amx_restrict on;amx_restrict off deagle ammo equip"); set_pcvar_string(g_pLoadout, "deagle"); set_pcvar_num(g_pBotWeapons, 1); }
		case 4: { server_cmd("amx_restrict on;amx_restrict off awp ammo equip");    set_pcvar_string(g_pLoadout, "awp");    set_pcvar_num(g_pBotWeapons, 2); }
		case 5:
		{
			// (scoutzdeaglez hands out a deagle with the scout: kept, as its author meant)
			new map[32]
			get_mapname(map, charsmax(map))
			if (equali(map, "scoutzdeaglez", 13))
			{
				server_cmd("amx_restrict on;amx_restrict off scout deagle ammo equip")
				set_pcvar_string(g_pLoadout, "scout deagle")
			}
			else
			{
				server_cmd("amx_restrict on;amx_restrict off scout ammo equip")
				set_pcvar_string(g_pLoadout, "scout")
			}
			set_pcvar_num(g_pBotWeapons, 2)
		}
		// (bots get no "only" choice: knives-only would keep them off their grenades)
		case 6: { server_cmd("amx_restrict on;amx_restrict off hegrenade");          set_pcvar_string(g_pLoadout, "hegrenade"); set_pcvar_num(g_pBotWeapons, 0); }
		default:{ server_cmd("amx_restrict off");                                    set_pcvar_string(g_pLoadout, ""); }
	}
	apply_weapon_limit()
	apply_bot_weapons()
}

// What gm_weapons lets anyone hold, kept the same as its amx_restrict lines above ("equip" lets the
// grenades through; Grenade War only the HE). The knife and the bomb always.
weapon_allow_bits()
{
	switch (get_pcvar_num(g_pWeapons))
	{
		case 1: return WA_ALWAYS
		case 2: return WA_ALWAYS | WA_NADES | WA_PISTOLS
		case 3: return WA_ALWAYS | WA_NADES | (1<<CSW_DEAGLE)
		case 4: return WA_ALWAYS | WA_NADES | (1<<CSW_AWP)
		case 5:
		{
			new map[32]
			get_mapname(map, charsmax(map))
			return WA_ALWAYS | WA_NADES | (1<<CSW_SCOUT) | (equali(map, "scoutzdeaglez", 13) ? (1<<CSW_DEAGLE) : 0)
		}
		case 6: return WA_ALWAYS | (1<<CSW_HEGRENADE)
	}
	return 0
}

// A weapon-restricted preset turns the map's own guns off (mp_weapons_allow_map_placed 0: the game
// hides every armoury_entity at the next round's start; the touch hook covers the rest of this round),
// and puts the setting back when the menu picks All again
apply_weapon_limit()
{
	g_WeapAllow = weapon_allow_bits()
	new p = get_cvar_pointer("mp_weapons_allow_map_placed")
	if (!p)
		return
	if (g_WeapAllow)
	{
		if (!g_MapPlacedForced)
		{
			get_pcvar_string(p, g_MapPlacedWas, charsmax(g_MapPlacedWas))
			g_MapPlacedForced = true
		}
		set_pcvar_num(p, 0)
	}
	else if (g_MapPlacedForced)
	{
		g_MapPlacedForced = false
		set_pcvar_string(p, g_MapPlacedWas)
	}
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_alive(id) && !task_exists(id + TASK_WEAPCHECK))
			set_task(0.1, "task_weapcheck", id + TASK_WEAPCHECK)
}

bool:weapon_allowed(csw)
{
	return !g_WeapAllow || csw <= 0 || csw > CSW_P90 || (g_WeapAllow & (1<<csw)) != 0
}

// a map's gun on the floor (armoury_entity): not picked up when the preset doesn't allow it
public fw_armoury_touch(ent, id)
{
	if (!g_WeapAllow || !(1 <= id <= MaxClients) || !pev_valid(ent))
		return HAM_IGNORED
	// (armor gives CSW_VEST/CSW_VESTHELM, past the guns: weapon_allowed lets it through)
	return weapon_allowed(cs_get_armoury_type(ent)) ? HAM_IGNORED : HAM_SUPERCEDE
}

// a dropped gun (weaponbox, m_rgpPlayerItems at 34..39): not picked up if anything in it isn't allowed
public fw_weaponbox_touch(box, id)
{
	if (!g_WeapAllow || !(1 <= id <= MaxClients) || !pev_valid(box))
		return HAM_IGNORED
	for (new slot = 0; slot < 6; slot++)
	{
		new item = get_pdata_cbase(box, 34 + slot, 4)
		while (item > 0 && pev_valid(item))
		{
			if (!weapon_allowed(cs_get_weapon_id(item)))
				return HAM_SUPERCEDE
			item = get_pdata_cbase(item, 42, 4)	// m_pNext
		}
	}
	return HAM_IGNORED
}

// any other way a gun reaches a player (a map's game_player_equip, a plugin's give): taken back
// right after, so nothing outside the preset is ever held
public fw_weapon_added_post(weapon, id)
{
	if (g_WeapAllow && 1 <= id <= MaxClients && pev_valid(weapon) && !weapon_allowed(cs_get_weapon_id(weapon))
		&& !task_exists(id + TASK_WEAPCHECK))
		set_task(0.1, "task_weapcheck", id + TASK_WEAPCHECK)
}

public task_weapcheck(taskid)
{
	new id = taskid - TASK_WEAPCHECK
	if (!g_WeapAllow || !is_user_alive(id))
		return
	new weapons[32], n, name[32], bool:stripped
	get_user_weapons(id, weapons, n)
	for (new i = 0; i < n; i++)
	{
		if (weapon_allowed(weapons[i]))
			continue
		get_weaponname(weapons[i], name, charsmax(name))
		if (drop_banned_weapon(id, name, weapons[i]))
			stripped = true
	}
	if (!stripped)
		return
	// Pistols Only on a map whose equip handed out only rifles: the side's usual pistol, as a spawn without one gives
	if (get_pcvar_num(g_pWeapons) == 2 && !(pev(id, pev_weapons) & WA_PISTOLS))
		give_full(id, cs_get_user_team(id) == CS_TEAM_CT ? "weapon_usp" : "weapon_glock18")
	if (!user_has_weapon(id, CSW_KNIFE))
		give_item(id, "weapon_knife")
}

// one gun out of a player's hands and gone (not dropped: it would be on the floor for the next one)
bool:drop_banned_weapon(id, const name[], csw)
{
	new item = -1
	while ((item = engfunc(EngFunc_FindEntityByString, item, "classname", name)) > 0)
	{
		if (pev(item, pev_owner) == id)
			break
	}
	if (item <= 0)
		return false
	if (held_weapon(id) == csw)
		ExecuteHamB(Ham_Weapon_RetireWeapon, item)
	if (!ExecuteHamB(Ham_RemovePlayerItem, id, item))
		return false
	ExecuteHamB(Ham_Item_Kill, item)
	set_pev(id, pev_weapons, pev(id, pev_weapons) & ~(1<<csw))
	return true
}

apply_bot_weapons()
{
	new w = get_pcvar_num(g_pBotWeapons)
	set_cvar_num("bot_pistols_only", w == 1)
	set_cvar_num("bot_snipers_only", w == 2)
	set_cvar_num("bot_knives_only", w == 3)
}

give_full(id, const weapon[])
{
	if (equal(weapon, "nades"))
	{
		give_item(id, "weapon_hegrenade")
		give_item(id, "weapon_flashbang")
		give_item(id, "weapon_flashbang")
		give_item(id, "weapon_smokegrenade")
		return
	}
	if (equal(weapon, "armor"))
	{
		cs_set_user_armor(id, 100, CS_ARMOR_VESTHELM)
		return
	}
	give_item(id, weapon)
	new csw = get_weaponid(weapon)
	if (0 < csw < sizeof MAXBP && MAXBP[csw])
		cs_set_user_bpammo(id, csw, MAXBP[csw])
}

public fw_spawn_post(id)
{
	if (!is_user_alive(id))
		return
	if (g_God[id])
		set_user_godmode(id, 1)
	if (g_Noclip[id])
		set_user_noclip(id, 1)
	new loadout[64]
	get_pcvar_string(g_pLoadout, loadout, charsmax(loadout))
	if (loadout[0])
		set_task(0.2, "task_loadout", id + TASK_LOADOUT)
	if (get_pcvar_num(g_pNoBomb))
		set_task(0.3, "task_nobomb", id + TASK_NOBOMB)
}

public task_nobomb(taskid)
{
	strip_c4(taskid - TASK_NOBOMB)
}

// gm_nobomb: nobody carries the bomb, so it can't be planted
strip_c4(id)
{
	if (!is_user_alive(id) || !user_has_weapon(id, CSW_C4))
		return
	new ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "weapon_c4")) > 0)
	{
		if (pev(ent, pev_owner) != id)
			continue
		if (held_weapon(id) == CSW_C4)
			engclient_cmd(id, "weapon_knife")
		if (ExecuteHamB(Ham_RemovePlayerItem, id, ent))
		{
			ExecuteHamB(Ham_Item_Kill, ent)
			set_pev(id, pev_weapons, pev(id, pev_weapons) & ~(1 << CSW_C4))
		}
		break
	}
	cs_set_user_plant(id, 0, 0)
}

// Each bot style (gm_humanbots.amxx) has its own personality file. CZ reads
// bot_profile_db when a map loads, so the personalities follow on the next map.
#define BOTSTYLE_MATCHMAKING 2
#define BOTSTYLE_LANPARTY    9
new const BOTSTYLE_FILES[][] = { "", "BotProfile_Pub.db", "BotProfile_Matchmaking.db", "BotProfile_Veterans.db", "BotProfile_Newbie.db",
	"BotProfile_LockedIn.db", "BotProfile_Hackers.db", "BotProfile_Gods.db",
	// Mixed lobby: the Pub server file has the widest spread of personalities
	"BotProfile_Pub.db",
	"BotProfile_LanParty.db", "BotProfile_OldTimers.db" }

// How bots play together (configs/gamemodes/botplay.ini): each style has a file per way
enum { PLAY_TEAM, PLAY_SOLO, PLAY_HOLD }

// The way for a mode on a map: a map rule wins over the mode's; not listed: solo.
// No botplay.ini (an older install, without the files either): team, the plain file.
botplay_for(mode, const map[])
{
	new path[192], line[96], key[48], how[16]
	formatex(path, charsmax(path), "%s/gamemodes/botplay.ini", g_CfgDir)
	new f = fopen(path, "rt")
	if (!f)
		return PLAY_TEAM
	new byMap = -1, byMode = -1
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (!line[0] || line[0] == ';' || line[0] == '/')
			continue
		parse(line, key, charsmax(key), how, charsmax(how))
		new v = equali(how, "team") ? PLAY_TEAM : equali(how, "solo") ? PLAY_SOLO : equali(how, "hold") ? PLAY_HOLD : -1
		if (v == -1)
			continue
		new len = strlen(key)
		if (len && key[len - 1] == '*')
		{
			if (byMap == -1 && equali(map, key, len - 1))
				byMap = v
		}
		else if (byMap == -1 && equali(map, key))
			byMap = v
		else if (byMode == -1 && mode >= 0 && equali(g_ModeId[mode], key))
			byMode = v
	}
	fclose(f)
	return byMap != -1 ? byMap : byMode != -1 ? byMode : PLAY_SOLO
}

// Sets bot_profile_db for the next map: the style's file for how bots play there.
// CZ reads it when the next map loads.
apply_botstyle()
{
	// the map that comes when this one ends (nextmap.amxx), or this one again
	new map[32]
	if (get_cvar_pointer("amx_nextmap"))
		get_cvar_string("amx_nextmap", map, charsmax(map))
	if (!map[0] || !is_map_valid(map))
		get_mapname(map, charsmax(map))
	// a mode vote picked the mode for that map
	if (g_NextMode >= 0 && equali(map, g_NextMap))
	{
		apply_botstyle_for(g_NextMode, map, false)
		return
	}
	apply_botstyle_for(g_Cur, map, true)
}

// A Career night starts clean whatever was played before it in this game: the saved choices of
// Quick play / Play (global.cfg, mode_match.cfg: a bot count, which side bots or people join,
// team limits, the bot style, occasional hackers) don't come into it. gm_scrim adds the night's
// own players by name and keeps the bot count; a reapply keeps what it was (quota: the count
// before the reapply) once gm_scrim has started (gm_scrim_phase), 0 before that. The same values
// as the hidden server's (tools/health.rs configure: bot style as the plugin's default, Pub).
new const CAREER_CLEAN[][] = { "bot_join_team", "any", "humans_join_team", "any", "mp_limitteams", "0",
	"mp_autoteambalance", "0", "bot_quota_mode", "normal", "bot_join_after_player", "0", "bot_auto_vacate", "0",
	"gm_botstyle", "1", "gm_hack_occasional", "0" }
career_clean(quota)
{
	apply_trail()
	if (g_Career || !ls_career_on())
		return
	for (new i = 0; i < sizeof CAREER_CLEAN; i += 2)
		if (get_cvar_pointer(CAREER_CLEAN[i]))
			set_cvar_string(CAREER_CLEAN[i], CAREER_CLEAN[i + 1])
	new phase = get_cvar_pointer("gm_scrim_phase") ? get_cvar_num("gm_scrim_phase") : 0
	set_cvar_num("bot_quota", phase ? quota : 0)
}

// The plan trail (gm_trail.sma): off by default (base.cfg), on in Practice (practice.cfg) and in a
// Career night (here); a saved choice (global.cfg: the app's switch, the menu) wins over both. Run
// with career_clean, after every config. gm_trail_explicit tells gm_trail.sma which it is, so the
// game's default never counts as someone turning it on or off (a Career night's on doesn't follow
// anyone into Quick play).
apply_trail()
{
	new s = find_setting("gm_trail")
	if (s == -1 || !get_cvar_pointer("gm_trail"))
		return
	if (!g_SavedHas[s] && !g_Career && ls_career_on())
		set_cvar_string("gm_trail", "1")
	if (get_cvar_pointer("gm_trail_explicit"))
		set_cvar_num("gm_trail_explicit", g_SavedHas[s] ? 1 : 0)
}

// A Career match from the app: +localinfo ls_career <match id> on the command line, and its
// players' file there (BotProfile_Career.db). Not CZ's own Career (g_Career, Tour of Duty).
bool:ls_career_on()
{
	new career[48]
	get_localinfo("ls_career", career, charsmax(career))
	if (!career[0] || !file_exists("BotProfile_Career.db", true))
		return false
	// (and the night's file is still there and for this id: the app takes it away before any
	// other start, and +localinfo lasts for the whole game process)
	new dir[128], path[192], line[96]
	get_localinfo("amxx_datadir", dir, charsmax(dir))
	formatex(path, charsmax(path), "%s/gamemodes/career_match.ini", dir[0] ? dir : "addons/amxmodx/data")
	new f = fopen(path, "rt")
	if (!f)
		return false
	new bool:ok = false
	while (!feof(f) && !ok)
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (equal(line, "id=", 3) && equal(line[3], career))
			ok = true
	}
	fclose(f)
	return ok
}

apply_botstyle_for(mode, const map[], bool:presets)
{
	if (g_Career || ls_career_on())
		return
	// a map with a preset switches to its mode as it loads
	if (presets && presets_enabled())
	{
		new p = preset_mode_for(map)
		if (p >= 0)
			mode = p
	}
	new file[96]
	new bool:styled = get_cvar_pointer("gm_botstyle") && botstyle_file(get_cvar_num("gm_botstyle"), mode, map, file, charsmax(file))
	if (!styled)
		roster_file(file, charsmax(file))
	// invited bot friends: their blocks in front of that file (BotProfile_Friends.db)
	if (friends_profile(file, file, charsmax(file)))
	{
		set_cvar_string("bot_profile_db", file)
		return
	}
	if (styled)
		set_cvar_string("bot_profile_db", file)
	else
	{
		// friends no longer invited: back to the roster
		new cur[96]
		get_cvar_string("bot_profile_db", cur, charsmax(cur))
		if (equali(cur, FRIENDS_DB))
			set_cvar_string("bot_profile_db", file)
	}
}

// The roster picked in the menu (Classic when it's missing)
roster_file(out[], len)
{
	new r = find_setting("bot_profile_db")
	copy(out, len, g_SavedHas[r] ? g_SavedVal[r] : "BotProfile.db")
	if (!out[0] || equali(out, FRIENDS_DB) || !file_exists(out, true))
		copy(out, len, "BotProfile.db")
}

// The personalities file of bot style st for how bots play in that mode on that map.
// false: no style, or its file isn't installed (the roster setting applies then).
bool:botstyle_file(st, mode, const map[], file[], len)
{
	if (!(0 < st < sizeof BOTSTYLE_FILES) || !file_exists(BOTSTYLE_FILES[st], true))
		return false
	new play = botplay_for(mode, map)
	// Matchmaking is the team style: an organised side on Classic's objectives; a LAN party
	// is friends playing together, so the team file there too
	if ((st == BOTSTYLE_MATCHMAKING || st == BOTSTYLE_LANPARTY) && play == PLAY_SOLO && mode >= 0 && equal(g_ModeId[mode], "classic"))
		play = PLAY_TEAM
	copy(file, len, BOTSTYLE_FILES[st])
	if (play != PLAY_TEAM)
	{
		new stem[40]
		copy(stem, min(charsmax(stem), strlen(file) - 3), file)     // without ".db"
		formatex(file, len, "%s%s.db", stem, play == PLAY_SOLO ? "_Solo" : "_Hold")
		if (!file_exists(file, true))
			copy(file, len, BOTSTYLE_FILES[st])
	}
	return true
}

// The file bots should have loaded on this map: the saved bot style's, else the saved
// roster (Classic when that file is missing)
wanted_profile(mode, const map[], out[], len)
{
	wanted_profile_base(mode, map, out, len)
	// invited bot friends: the same file with their blocks in front
	friends_profile(out, out, len)
}

wanted_profile_base(mode, const map[], out[], len)
{
	// a Career match (the app starts it with +localinfo ls_career <match id>): its own players,
	// named in BotProfile_Career.db, whatever the bot style says
	if (ls_career_on())
	{
		copy(out, len, "BotProfile_Career.db")
		return
	}
	if (get_cvar_pointer("gm_botstyle"))
	{
		new s = find_setting("gm_botstyle")
		new st = g_SavedHas[s] ? str_to_num(g_SavedVal[s]) : get_cvar_num("gm_botstyle")
		if (botstyle_file(st, mode, map, out, len))
			return
	}
	new r = find_setting("bot_profile_db")
	if (g_SavedHas[r])
		copy(out, len, g_SavedVal[r])
	else
		copy(out, len, g_ProfileLoaded)
	if (!out[0] || equali(out, FRIENDS_DB) || !file_exists(out, true))
		copy(out, len, "BotProfile.db")
}

// Modes a plugin steers the bots through: Loner-Strike's bot brain stays out of them (their
// cfgs say so too; keep the two lists alike, and gm_botfun's NOVELTY)
// (not basebuilder: gm_botbuild builds, the brain plays it - still in gm_humanbots' NO_IDLE and
// gm_botfun's NOVELTY, as gm_botnav drives the builders during the build time)
// (nor soccerjam: the brain plays it itself, bot_ls_soccer - it stays in NOVELTY and NO_IDLE, no
// sprays, holds or AFKs on the pitch)
new const STEERED_MODES[][] = { "hns", "hns_chase", "deathrun", "kreedz", "surf" }

bool:steered_mode(mode)
{
	if (mode < 0)
		return false
	for (new i = 0; i < sizeof STEERED_MODES; i++)
		if (equal(g_ModeId[mode], STEERED_MODES[i]))
			return true
	return false
}

// Loner-Strike's bot brain (its game DLL's bot_ls_* cvars) for the bot style and the mode.
// Run after every config (base.cfg, the mode's cfg, the saved settings) and when the style
// changes, so it has the last word and agrees with the cfgs:
//   the Original style (plain CZ bots): everything off, and each bot told it's nobody in
//     particular any more (a persona reset); chat and fake pings stay, as their own
//     features with their own settings
//   a steered mode: all of it off (its plugin moves the bots; as its cfg sets)
//   otherwise: all on (base.cfg's values)
// Matchmaking on Classic plays as an organised side: the bot brain's match habits on, the
// bots playing together (gm_botplay team, the team profile) and no rogues, the way
// match_like() in the plugins sees it; a LAN party on Classic plays together too
new bool:g_RoguesForced, g_RoguesWas

apply_ls_cvars()
{
	if (!cvar_exists("bot_ls_fight") || g_Career)
		return
	// (gm_botstyle is gm_humanbots' own cvar: with that plugin not loaded it isn't there and would read 0, "Original",
	// switching the brain off without a word - a missing one counts as 1, the brain on, and says so once)
	static bool:s_NoStyleSaid
	new st = 1
	if (get_cvar_pointer("gm_botstyle"))
		st = get_cvar_num("gm_botstyle")
	else if (!s_NoStyleSaid)
	{
		s_NoStyleSaid = true
		log_amx("gm_botstyle isn't registered (gm_humanbots not loaded?): the bot brain stays on, as style 1")
	}
	new bool:original = st == 0
	new bool:steered = steered_mode(g_Cur)
	new bool:off = original || steered
	set_cvar_num("bot_ls_fight", off ? 0 : 1)
	set_cvar_num("bot_ls_solo", off ? 0 : 1)
	set_cvar_string("bot_ls_routes", off ? "0" : "1.0")
	set_cvar_string("bot_ls_lines", off ? "0" : "1.0")
	set_cvar_string("bot_ls_pauses", off ? "0" : "1.0")
	set_cvar_num("bot_ls_own_memory", off ? 0 : 1)
	if (original)
	{
		for (new id = 1; id <= MaxClients; id++)
			if (is_user_connected(id) && is_user_bot(id))
			{
				server_cmd("ls_bot %d persona -1 -1 -1 1 1 -1", id)
				server_cmd("ls_bot %d chatter -1", id)
			}
	}
	new bool:classic = g_Cur >= 0 && equal(g_ModeId[g_Cur], "classic")
	new bool:mm = classic && st == BOTSTYLE_MATCHMAKING
	// rogues: none for Matchmaking on Classic; back to the saved setting after (only if this
	// set it: the setting is the user's otherwise)
	if (mm && !g_RoguesForced)
	{
		g_RoguesWas = get_cvar_num("bot_allow_rogues")
		g_RoguesForced = true
	}
	if (mm)
		set_cvar_num("bot_allow_rogues", 0)
	else if (g_RoguesForced)
	{
		set_cvar_num("bot_allow_rogues", g_RoguesWas)
		g_RoguesForced = false
	}
	if (classic)
	{
		set_cvar_num("bot_ls_match", mm ? 1 : 0)
		if (mm || st == BOTSTYLE_LANPARTY)
			set_pcvar_num(g_pBotPlay, PLAY_TEAM)
		else
		{
			new map[32]
			get_mapname(map, charsmax(map))
			set_pcvar_num(g_pBotPlay, botplay_for(g_Cur, map))
		}
	}
}

// ReGameDLL can stop the bomb being handed out at all; strip_c4 covers the rest
// The Rules page's "Dead can watch" is mp_forcecamera; the game reads mp_forcechasecam too, which follows it
sync_chasecam()
{
	if (get_cvar_pointer("mp_forcechasecam"))
		set_cvar_num("mp_forcechasecam", get_cvar_num("mp_forcecamera"))
}

// A mode's settings that are the game DLL's own rules (Loner-Strike's mp_ls_ cvars), set after the configs and
// when the Rules page changes them; base.cfg puts the game's own values back for every other mode
new const MODE_GAME_CVARS[][][] =
{
	// Zombie Escape's Humans can buy armor: the game's buy check (the menu, autobuy, rebuy, the bots' buying)
	{ "ze", "gm_ze_buy_armor", "mp_ls_buy_armor" },
	// Last Stand's grenades carried: the game's carry limits (buying, picking up, the shop)
	{ "laststand", "lst_he_carry", "mp_ls_he_carry" },
	{ "laststand", "lst_flash_carry", "mp_ls_flash_carry" },
	{ "laststand", "lst_smoke_carry", "mp_ls_smoke_carry" }
}

sync_mode_cvars()
{
	new val[16]
	for (new i = 0; i < sizeof MODE_GAME_CVARS; i++)
	{
		if (!equal(g_ModeId[g_Cur], MODE_GAME_CVARS[i][0]) || !get_cvar_pointer(MODE_GAME_CVARS[i][1]) || !get_cvar_pointer(MODE_GAME_CVARS[i][2]))
			continue
		get_cvar_string(MODE_GAME_CVARS[i][1], val, charsmax(val))
		set_cvar_string(MODE_GAME_CVARS[i][2], val)
	}
}

apply_nobomb()
{
	if (get_cvar_pointer("mp_give_player_c4"))
		set_cvar_num("mp_give_player_c4", get_pcvar_num(g_pNoBomb) ? 0 : 1)
}

strip_c4_all()
{
	for (new id = 1; id <= MaxClients; id++)
		strip_c4(id)
}

public task_loadout(taskid)
{
	new id = taskid - TASK_LOADOUT
	if (!is_user_alive(id))
		return

	new loadout[64], name[24], weapon[32]
	get_pcvar_string(g_pLoadout, loadout, charsmax(loadout))
	if (!loadout[0])
		return

	new bool:hadC4 = bool:user_has_weapon(id, CSW_C4)
	strip_user_weapons(id)
	give_item(id, "weapon_knife")

	new pos
	while ((pos = argparse(loadout, pos, name, charsmax(name))) != -1)
	{
		if (equali(name, "knife"))
			continue
		formatex(weapon, charsmax(weapon), "weapon_%s", name)
		give_full(id, weapon)
	}

	if (hadC4)
	{
		give_item(id, "weapon_c4")
		cs_set_user_plant(id, 1, 1)
	}
}

// The weapon a player holds. get_user_weapon is stale for bots (they get no
// CurWeapon messages), so read the active item instead.
held_weapon(id)
{
	new item = get_pdata_cbase(id, 373)
	return pev_valid(item) ? cs_get_weapon_id(item) : 0
}

// Unlimited ammo for bots, which ev_curweapon never sees
public task_bot_ammo()
{
	if (!get_pcvar_num(g_pInfAmmo))
		return
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || !is_user_bot(id))
			continue
		new csw = held_weapon(id)
		if (0 < csw < sizeof MAXBP && MAXBP[csw] && cs_get_user_bpammo(id, csw) < MAXBP[csw])
			cs_set_user_bpammo(id, csw, MAXBP[csw])
	}
}

public ev_curweapon(id)
{
	if (!get_pcvar_num(g_pInfAmmo))
		return
	new csw = read_data(2)
	if (0 < csw < sizeof MAXBP && MAXBP[csw] && cs_get_user_bpammo(id, csw) < MAXBP[csw])
		cs_set_user_bpammo(id, csw, MAXBP[csw])
}

public fw_traceattack(victim, attacker, Float:damage, Float:dir[3], tr, bits)
{
	if (!get_pcvar_num(g_pHsOnly) || !is_user_connected(attacker) || attacker == victim)
		return HAM_IGNORED
	if (held_weapon(attacker) == CSW_KNIFE)
		return HAM_IGNORED
	if (get_tr2(tr, TR_iHitgroup) != HIT_HEAD)
		return HAM_SUPERCEDE
	return HAM_IGNORED
}

public fw_traceattack_post(victim, attacker, Float:damage, Float:dir[3], tr, bits)
{
	new mode = get_pcvar_num(g_pTracers), impacts = get_pcvar_num(g_pImpacts)
	if ((!mode && !impacts) || !(bits & DMG_BULLET) || !(1 <= attacker <= MaxClients) || !is_user_alive(attacker))
		return
	if (held_weapon(attacker) == CSW_KNIFE)
		return

	new Float:end[3], start[3]
	get_tr2(tr, TR_vecEndPos, end)
	if (impacts && !is_user_bot(attacker))
		show_impact(attacker, end, victim > MaxClients || victim < 1 ? false : true)
	if (!mode)
		return
	get_user_origin(attacker, start, 1)
	start[2] -= 6

	message_begin(MSG_BROADCAST, SVC_TEMPENTITY)
	if (mode == 1)
	{
		write_byte(TE_TRACER)
		write_coord(start[0])
		write_coord(start[1])
		write_coord(start[2])
		write_coord(floatround(end[0]))
		write_coord(floatround(end[1]))
		write_coord(floatround(end[2]))
	}
	else
	{
		write_byte(TE_BEAMPOINTS)
		write_coord(start[0])
		write_coord(start[1])
		write_coord(start[2])
		write_coord(floatround(end[0]))
		write_coord(floatround(end[1]))
		write_coord(floatround(end[2]))
		write_short(g_BeamSpr)
		write_byte(0)    // start frame
		write_byte(0)    // framerate
		write_byte(1)    // life (0.1s)
		write_byte(4)    // width
		write_byte(0)    // noise
		if (get_user_team(attacker) == 1) { write_byte(255); write_byte(120); write_byte(40); }
		else                              { write_byte(60);  write_byte(160); write_byte(255); }
		write_byte(200)  // brightness
		write_byte(0)    // scroll
	}
	message_end()
}

public fw_takedamage_pre(victim, inflictor, attacker, Float:damage, bits)
{
	pev(victim, pev_health, g_PreHealth[victim])
}

public fw_takedamage_post(victim, inflictor, attacker, Float:damage, bits)
{
	if (!get_pcvar_num(g_pDmgNumbers) || !(1 <= attacker <= MaxClients) || attacker == victim)
		return
	if (!is_user_connected(attacker) || is_user_bot(attacker))
		return

	new Float:hp
	pev(victim, pev_health, hp)
	new dealt = floatround(g_PreHealth[victim] - floatmax(hp, 0.0))
	if (dealt <= 0)
		return

	g_HudNext = !g_HudNext
	if (hp <= 0.0)
		set_hudmessage(255, 40, 40, 0.53, g_HudNext ? 0.44 : 0.48, 0, 0.0, 1.0, 0.0, 0.3, -1)
	else
		set_hudmessage(255, 200, 40, 0.53, g_HudNext ? 0.44 : 0.48, 0, 0.0, 1.0, 0.0, 0.3, -1)
	ShowSyncHudMsg(attacker, g_HudSync[g_HudNext], "%d", dealt)
}

public fw_prethink(id)
{
	if (!get_pcvar_num(g_pBhop) || !is_user_alive(id))
		return FMRES_IGNORED

	set_pev(id, pev_fuser2, 0.0) // no slowdown after landing
	if (!(pev(id, pev_button) & IN_JUMP))
		return FMRES_IGNORED
	if (!(pev(id, pev_flags) & FL_ONGROUND) || pev(id, pev_waterlevel) >= 2 || pev(id, pev_movetype) == MOVETYPE_FLY)
		return FMRES_IGNORED

	new Float:vel[3]
	pev(id, pev_velocity, vel)
	vel[2] = 250.0
	set_pev(id, pev_velocity, vel)
	set_pev(id, pev_gaitsequence, 6)
	return FMRES_IGNORED
}

public client_putinserver(id)
{
	g_God[id] = g_Noclip[id] = false
	ls_motd_putinserver(id)
	// (admin.amxx may have set this player's access again since the claim)
	if (g_Claimed[id])
		set_user_flags(id, read_flags(OWNER_FLAGS))
	if (g_ClaimNote[id][0])
		set_task(5.0, "task_claim_note", id + TASK_CLAIMNOTE)
	// the code (used up or not) out of the game's settings, so it isn't sent to other servers
	// (the app takes it out of config.cfg too)
	new code[4]
	get_user_info(id, "_lsclaim", code, charsmax(code))
	if (code[0] && !is_user_bot(id))
		client_cmd(id, "setinfo _lsclaim ^"^"")
	ls_fix_game_lang(id)
	if (!is_user_bot(id))
		clean_client_state(id)
	if (!is_user_bot(id))
		set_task(8.0, "task_hint", id + TASK_HINT)
	else if (!g_BotHams && get_cvar_pointer("bot_quota"))
		set_task(0.1, "task_bot_hams", id)
}

// A mode switch is a map change: every plugin starts again, base.cfg puts every mode's cvars
// back and the game resends its weapon list (signon). What lives on in the game client itself
// is put back here, for every mode (this plugin is always loaded). The fog: Battle Royale's
// drop and storm haze (gm_components' Fog message) stayed when the next map has no env_fog of
// its own (a map with one gets its fog from the game right after this). The slot-5 healing
// items' HUD entries are gm_components' own to keep clean (W3_HEAL_HUDID: only ids the game
// resends at every map change, or 2, which no item sets).
clean_client_state(id)
{
	clean_client_settings(id)
	static msgFog
	if (!msgFog)
		msgFog = get_user_msgid("Fog")
	if (msgFog <= 0 || engfunc(EngFunc_FindEntityByString, -1, "classname", "env_fog") > 0)
		return
	message_begin(MSG_ONE, msgFog, _, id)
	for (new i = 0; i < 7; i++)
		write_byte(0)
	message_end()
}

// localinfo outlives the map: the mode the last map ran, so a join knows it came from another mode
note_mode_switch()
{
	if (g_Cur < 0)
		return
	new was[32]
	get_localinfo("gm_lastmode", was, charsmax(was))
	g_ModeSwitched = was[0] && !equal(was, g_ModeId[g_Cur])
	set_localinfo("gm_lastmode", g_ModeId[g_Cur])
}

bool:cur_mode_is(const id[])
{
	return g_Cur >= 0 && equal(g_ModeId[g_Cur], id)
}

// Game settings bundled mods change in the player's own game (saved in their config.cfg, so
// they outlive the mode, the map and the game): put back to the game's own in every other
// mode, once per join. Only a value the mod sets is changed back, so a player's own choice
// stays. Warcraft 3 turns hud_centerid off (its own HUD in the middle); SoccerJam sets the
// keyboard move speeds to 1000 (walking with Shift then runs: 1000 x 0.52 is over any
// weapon's top speed); Base Builder hides the radar and puts fps_max down to 101 at 150 or
// more (what it was is kept in the player's setinfo _lsfps here and given back after).
// (Zombie Plague's cl_minmodels 0 is the game's own default.) A mode switch also stops the
// last mode's music still playing (mp3: Zombie Plague's ambience and round songs, GunGame's
// winner song).
clean_client_settings(id)
{
	if (is_user_hltv(id))
		return
	if (g_ModeSwitched)
		client_cmd(id, "mp3 stop")
	if (!cur_mode_is("war3"))
		query_client_cvar(id, "hud_centerid", "client_setting_back")
	if (!cur_mode_is("soccerjam"))
	{
		query_client_cvar(id, "cl_forwardspeed", "client_setting_back")
		query_client_cvar(id, "cl_backspeed", "client_setting_back")
		query_client_cvar(id, "cl_sidespeed", "client_setting_back")
	}
	if (cur_mode_is("basebuilder"))
	{
		query_client_cvar(id, "fps_max", "client_setting_back")
		return
	}
	client_cmd(id, "drawradar")
	new fps[12]
	get_user_info(id, "_lsfps", fps, charsmax(fps))
	if (fps[0])
		query_client_cvar(id, "fps_max", "client_setting_back")
}

public client_setting_back(id, const cvar[], const value[])
{
	if (!is_user_connected(id) || equal(value, "Bad CVAR request"))
		return
	if (equal(cvar, "hud_centerid"))
	{
		if (equal(value, "0"))
			client_cmd(id, "hud_centerid 1")
		return
	}
	if (equal(cvar, "fps_max"))
	{
		new Float:now = str_to_float(value)
		if (cur_mode_is("basebuilder"))
		{
			// (Base Builder puts anything over 150 down to 101: keep what the player had)
			if (now > 101.0)
				client_cmd(id, "setinfo _lsfps ^"%d^"", floatround(now))
			return
		}
		new fps[12]
		get_user_info(id, "_lsfps", fps, charsmax(fps))
		if (fps[0] && floatabs(now - 101.0) < 0.5 && str_to_num(fps) > 101)
			client_cmd(id, "fps_max %d", str_to_num(fps))
		client_cmd(id, "setinfo _lsfps ^"^"")
		return
	}
	// cl_forwardspeed, cl_backspeed, cl_sidespeed
	if (str_to_float(value) >= 999.0)
		client_cmd(id, "%s 400", cvar)
}

// ---------------------------------------------------------------------------
// The Owner's claim in game, for an Owner without a SteamID the app knows: the app writes
// the SHA-256 of a one-time code to owner_claim.ini (a name the engine never lets a player
// download) and starts the game joining with the code (setinfo _lsclaim, which only the server
// sees). The code is hashed here and compared; a matching try uses the file up whatever comes
// of it. Taken within CLAIM_SECS, from a VALVE_ ID that Reunion made from the copy's own
// hardware key (never one made from an address, which others behind it share, never a STEAM_
// one or a *_ID_* one). That player gets the Owner's access now; owner_claimed.ini tells the
// app ("<ID>^t<name>", or "-^t<why>" for a claim turned down), which puts the ID on the admin
// list. From then on the app writes the claimed IDs under the hash, and only they can use the
// code: the same thing on every Join, for that visit (map changes included). Without a valid
// code, a VALVE_ ID never gets the Owner's access (users.ini lists none).
// ---------------------------------------------------------------------------

// Reunion's word on where the player's ID came from: their own hardware key (from their
// client's ticket), not their address, Steam or HLTV. Asked through the command queue and
// read back by gm_claim_hw right behind it in the same queue run (dp_r_id_provider holds the
// last asked player's): never server_exec here, which could run a map change inside this call
bool:hardware_id_asked(id)
{
	if (!get_cvar_pointer("dp_r_id_provider"))
		return false
	server_cmd("dp_clientinfo %d;gm_claim_hw %d %d", id, id, get_user_userid(id))
	return true
}

bool:provider_is_hardware()
{
	new p = get_cvar_pointer("dp_r_id_provider")
	if (!p)
		return false
	switch (get_pcvar_num(p))
	{
		case 3, 4, 5, 7, 8, 10: return true
	}
	return false
}

// gm_claim_hw <id> <userid>: the rest of an Owner claim, once Reunion has said where the ID came from
public srv_claim_hw()
{
	new a[8], b[16]
	read_argv(1, a, charsmax(a))
	read_argv(2, b, charsmax(b))
	new id = str_to_num(a)
	if (id < 1 || id > MaxClients || !is_user_connected(id) || get_user_userid(id) != str_to_num(b) || !g_ClaimWait[id])
		return PLUGIN_HANDLED
	g_ClaimWait[id] = false
	if (!provider_is_hardware())
	{
		claim_refused(id, "no own id")
		return PLUGIN_HANDLED
	}
	if (!g_ClaimListed[id])
	{
		claim_refused(id, "other id")
		return PLUGIN_HANDLED
	}
	claim_granted(id)
	return PLUGIN_HANDLED
}

// A player's ID that's really theirs: a SteamID or a VALVE_ one from Reunion, never
// STEAM_ID_LAN / STEAM_ID_PENDING / VALVE_ID_LAN / BOT / HLTV (anyone can have those)
stock bool:valid_playerid(const auth[])
{
	if (!equal(auth, "STEAM_", 6) && !equal(auth, "VALVE_", 6))
		return false
	return contain(auth, "_ID_") == -1 && auth[6] >= '0' && auth[6] <= '9'
}

claim_owner(id)
{
	g_Claimed[id] = false
	g_ClaimWait[id] = false
	g_ClaimNote[id][0] = 0
	new code[40]
	get_user_info(id, "_lsclaim", code, charsmax(code))
	if (!code[0])
		return
	new path[192], want[72], got[72]
	formatex(path, charsmax(path), "%s/owner_claim.ini", g_DataDir)
	// nothing waiting: an old code the game kept in its config.cfg, said nothing about
	if (!file_exists(path))
		return
	read_data_line("owner_claim.ini", want, charsmax(want))
	hash_string(code, Hash_Sha256, got, charsmax(got))
	if (strlen(want) != 64 || !equali(want, got))
	{
		claim_refused(id, "wrong code")
		return
	}
	new auth[40]
	get_user_authid(id, auth, charsmax(auth))
	new bool:listed = claim_allows(path, auth)
	// the right code: used up now, whatever comes of it
	new age = get_systime() - GetFileTime(path, FileTime_LastChange)
	delete_file(path)
	if (age > CLAIM_SECS)
	{
		claim_refused(id, "too late")
		return
	}
	if (!equal(auth, "VALVE_", 6) || !valid_playerid(auth))
	{
		claim_refused(id, equal(auth, "STEAM_", 6) ? "steam" : "no own id")
		return
	}
	// (Reunion's answer comes in the queue's next run: gm_claim_hw finishes it)
	g_ClaimListed[id] = listed
	g_ClaimWait[id] = true
	if (!hardware_id_asked(id))
	{
		g_ClaimWait[id] = false
		claim_refused(id, "no own id")
	}
}

claim_granted(id)
{
	new auth[40]
	get_user_authid(id, auth, charsmax(auth))
	new name[32]
	get_user_name(id, name, charsmax(name))
	replace_all(name, charsmax(name), "^t", " ")
	write_data_line("owner_claimed.ini", fmt("%s^t%s", auth, name))
	set_localinfo(fmt("ls_own%d", id), fmt("%d %s", get_user_userid(id), auth))
	start_visit(id)
	log_amx("Owner claimed in game by %s", auth)
}

// Whether the claim file's code is for this ID: the IDs under the hash, or anyone when there
// are none (the first claim)
bool:claim_allows(const path[], const auth[])
{
	new f = fopen(path, "rt")
	if (!f)
		return false
	new line[72], bool:any, bool:found
	fgets(f, line, charsmax(line))
	while (!found && fgets(f, line, charsmax(line)))
	{
		trim(line)
		if (!line[0])
			continue
		any = true
		found = bool:equali(line, auth)
	}
	fclose(f)
	return found || !any
}

// The Owner's access for this visit. Put back every 2 s: a reload of the admins (the app's
// Admins page) or a name change makes admin.amxx look it up again
start_visit(id)
{
	g_Claimed[id] = true
	set_user_flags(id, read_flags(OWNER_FLAGS))
	remove_task(id + TASK_RECLAIM)
	set_task(2.0, "task_reclaim", id + TASK_RECLAIM, _, _, "b")
}

// A map change loads the plugin again and the players come back: a visit goes on for the same
// user id (every new connection gets a new one) and ID. localinfo outlives the map, not the server.
keep_visit(id)
{
	new key[16], was[64], auth[40]
	formatex(key, charsmax(key), "ls_own%d", id)
	get_localinfo(key, was, charsmax(was))
	if (!was[0])
		return
	get_user_authid(id, auth, charsmax(auth))
	if (equal(was, fmt("%d %s", get_user_userid(id), auth)))
		start_visit(id)
	else
		set_localinfo(key, "")
}

// gm_ownerend <ID>: a claimed Owner the app took off the list (it reloads the admins next)
public srv_ownerend()
{
	new who[40], auth[40]
	read_argv(1, who, charsmax(who))
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!g_Claimed[id])
			continue
		get_user_authid(id, auth, charsmax(auth))
		if (!equali(auth, who))
			continue
		g_Claimed[id] = false
		remove_task(id + TASK_RECLAIM)
		set_localinfo(fmt("ls_own%d", id), "")
		if (is_user_connected(id))
		{
			remove_user_flags(id)
			set_user_flags(id, ADMIN_USER)
		}
	}
	return PLUGIN_HANDLED
}

// A claim turned down: the app is told (owner_claimed.ini) and the player sees why in chat
// once they're in
claim_refused(id, const why[])
{
	write_data_line("owner_claimed.ini", fmt("-^t%s", why))
	copy(g_ClaimNote[id], charsmax(g_ClaimNote[]), why)
	log_amx("Owner claim turned down (%s)", why)
}

public task_claim_note(taskid)
{
	new id = taskid - TASK_CLAIMNOTE
	if (!is_user_connected(id) || !g_ClaimNote[id][0])
		return
	client_print(id, print_chat, "[%L] %L", id, "GM_HOST", id, "GM_CLAIM_REFUSED")
	g_ClaimNote[id][0] = 0
}

// (a name change makes admin.amxx look the player's access up again); a game language the client
// can't draw (Arabic, Hebrew, Thai...) reads English (ls_lang.inc)
public client_infochanged(id)
{
	if (is_user_connected(id))
		ls_fix_game_lang(id)
	if (g_Claimed[id])
		set_task(0.2, "task_reclaim", id + TASK_RECLAIM)
}

public task_reclaim(taskid)
{
	new id = taskid - TASK_RECLAIM
	if (is_user_connected(id) && g_Claimed[id])
		set_user_flags(id, read_flags(OWNER_FLAGS))
}

// Who joined, for the app's Players list (the app folds seen.log into its own list).
public client_authorized(id)
{
	if (is_user_bot(id) || is_user_hltv(id))
		return
	claim_owner(id)
	if (!g_Claimed[id])
		keep_visit(id)
	new auth[40], name[32]
	get_user_authid(id, auth, charsmax(auth))
	// real IDs only (SteamIDs, Reunion's VALVE_ ones): not STEAM_ID_LAN / STEAM_ID_PENDING / BOT
	if (!valid_playerid(auth))
		return
	get_user_name(id, name, charsmax(name))
	new f = fopen(fmt("%s/seen.log", g_DataDir), "at")
	if (f)
	{
		fprintf(f, "%d^t%s^t%s^n", get_systime(), auth, name)
		fclose(f)
	}
}

// Condition Zero bots are a different class from human players, so hooks
// registered on "player" never fire for them. Register them again on the first
// bot that joins.
public task_bot_hams(id)
{
	if (g_BotHams || !is_user_connected(id))
		return
	g_BotHams = true
	RegisterHamFromEntity(Ham_Killed, id, "fw_killed_post", 1)
	RegisterHamFromEntity(Ham_Spawn, id, "fw_spawn_post", 1)
	RegisterHamFromEntity(Ham_TraceAttack, id, "fw_traceattack")
	RegisterHamFromEntity(Ham_TraceAttack, id, "fw_traceattack_post", 1)
	RegisterHamFromEntity(Ham_TakeDamage, id, "fw_takedamage_pre")
	RegisterHamFromEntity(Ham_TakeDamage, id, "fw_takedamage_post", 1)
}

public client_disconnected(id)
{
	g_Claimed[id] = false
	g_ClaimNote[id][0] = 0
	ls_motd_disconnected(id)
	remove_task(id + TASK_RECLAIM)
	remove_task(id + TASK_CLAIMNOTE)
	// per-player tasks must not carry over to whoever takes the slot next
	remove_task(id + TASK_HINT)
	remove_task(id + TASK_LOADOUT)
	remove_task(id + TASK_NOBOMB)
	remove_task(id + TASK_SELFRESPAWN)
	remove_task(id + TASK_MONEY)
}

public task_hint(taskid)
{
	new id = taskid - TASK_HINT
	if (!is_user_connected(id))
		return
	if (g_Career)
	{
		gm_print(id, "GM_HINT_CAREER")
		return
	}
	new note[160]
	read_data_line("reloadnote.txt", note, charsmax(note))
	if (note[0])
	{
		write_data_line("reloadnote.txt", "")
		print_reload_note(id, note)
	}
	// the menus are for admins (and the host): everyone else just hears what's on
	// (once a run, and not on a Career night: nothing there for the F3 item to do)
	new hinted[4]
	get_localinfo("gm_crashhint", hinted, charsmax(hinted))
	if (g_CrashMap[0] && !hinted[0] && is_owner(id) && !ls_career_on())
	{
		set_localinfo("gm_crashhint", "1")
		gm_print(id, "GM_HINT_CRASH", g_CrashMap)
	}
	if (can_match(id))
		gm_print(id, "GM_HINT_ADMIN", mode_shown(id, g_Cur))
	else if (can_quick(id))
		gm_print(id, "GM_HINT_QUICK", mode_shown(id, g_Cur))
	else
		gm_print(id, "GM_HINT_PLAYER", mode_shown(id, g_Cur))
}

// Green "[Game Mode]" prefix in chat. Also echoed to the server console so the
// control panel sees the result of the commands it sends.
//
// key is a dictionary key (data/lang/loner_*.txt): each player reads it in their own
// language; the console and the app's event list get the server's (amx_language).
gm_print(id, const key[], any:...)
{
	new tmpl[384], text[384]
	if (id)
	{
		if (!is_user_connected(id))
			return
		lang_tmpl(id, key, tmpl, charsmax(tmpl))
		vformat(text, charsmax(text), tmpl, 3)
		gm_chat(id, text)
		return
	}
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		lang_tmpl(p, key, tmpl, charsmax(tmpl))
		vformat(text, charsmax(text), tmpl, 3)
		gm_chat(p, text)
	}
	lang_tmpl(LANG_SERVER, key, tmpl, charsmax(tmpl))
	vformat(text, charsmax(text), tmpl, 3)
	gm_echo(text)
}

// a mode's name in a player's language (LANG_SERVER: the server's), as a %s value: the
// dictionary's GM_MODE_NAME_<ID> while modes.ini still has the built-in English (ls_mode_name)
mode_shown(id, m)
{
	new out[64]
	if (m >= 0 && m <= MAX_MODES)
		ls_mode_name(id, g_ModeId[m], g_ModeName[m], out, charsmax(out))
	return out
}

// gm_print to everyone with a mode's name in each one's language. shape: 0 (the name),
// 1 (name, map), 2 (map, name, n1, n2)
gm_print_mode(const key[], m, shape, const map[] = "", n1 = 0, n2 = 0)
{
	new tmpl[384], text[384]
	for (new p = 1; p <= MaxClients + 1; p++)
	{
		new who = p > MaxClients ? LANG_SERVER : p
		if (who != LANG_SERVER && (!is_user_connected(p) || is_user_bot(p)))
			continue
		lang_tmpl(who, key, tmpl, charsmax(tmpl))
		switch (shape)
		{
			case 0: formatex(text, charsmax(text), tmpl, mode_shown(who, m))
			case 1: formatex(text, charsmax(text), tmpl, mode_shown(who, m), map)
			default: formatex(text, charsmax(text), tmpl, map, mode_shown(who, m), n1, n2)
		}
		if (who == LANG_SERVER)
			gm_echo(text)
		else
			gm_chat(p, text)
	}
}

// gm_print with a setting's name (translated for each player) as its one value
gm_print_setting(id, const key[], s)
{
	new name[48], tmpl[384], text[384], dummy[2]
	for (new p = id ? id : 1; p <= (id ? id : MaxClients); p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		setting_lang(p, s, "", name, charsmax(name), dummy, 0)
		lang_tmpl(p, key, tmpl, charsmax(tmpl))
		formatex(text, charsmax(text), tmpl, name)
		gm_chat(p, text)
	}
	if (!id)
	{
		setting_lang(LANG_SERVER, s, "", name, charsmax(name), dummy, 0)
		lang_tmpl(LANG_SERVER, key, tmpl, charsmax(tmpl))
		formatex(text, charsmax(text), tmpl, name)
		gm_echo(text)
	}
}

// the auto difficulty's note: the difficulty's name in each player's language
gm_print_diff(const key[], kills, deaths, d)
{
	new tmpl[384], text[384]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		lang_tmpl(p, key, tmpl, charsmax(tmpl))
		formatex(text, charsmax(text), tmpl, kills, deaths, diff_name(p, d))
		gm_chat(p, text)
	}
	lang_tmpl(LANG_SERVER, key, tmpl, charsmax(tmpl))
	formatex(text, charsmax(text), tmpl, kills, deaths, diff_name(LANG_SERVER, d))
	gm_echo(text)
}

gm_chat(id, const text[])
{
	new prefix[48]
	lang_tmpl(id, "GM_PREFIX", prefix, charsmax(prefix))
	// (long lines in other languages go over two chat lines: ls_lang.inc)
	ls_chat_split(id, prefix, text)
}

// the console (so the control panel sees the result of the commands it sends) and the app's events
gm_echo(const text[])
{
	server_print("[Game Mode] %s", text)
	new esc[512]
	json_escape(text, esc, charsmax(esc))
	add_event(fmt("^"kind^":^"info^",^"text^":^"%s^"", esc))
}

// a key's text for a player (or LANG_SERVER), unformatted; the server's language, then the
// key itself when the player's language doesn't have it
lang_tmpl(id, const key[], out[], len)
{
	// (AMX Mod X falls back to the server's language, then English, by itself)
	if (!ls_lookup(out, len, key, id))
		copy(out, len, key)
}

stock lang_onoff(id, bool:on, const oncol[] = "\y", const offcol[] = "\d")
{
	static out[48]
	formatex(out, charsmax(out), "%s%L", on ? oncol : offcol, id, on ? "GM_ON" : "GM_OFF")
	return out
}

stock diff_name(id, d)
{
	static out[32]
	formatex(out, charsmax(out), "%L", id, fmt("GM_DIFF_%d", clamp(d, 0, 3)))
	return out
}

// a setting's name and value labels in a player's language (GMS_<CVAR>, GMS_<CVAR>_V in
// data/lang; the labels there are |-separated). Labels are only swapped when the translation
// has one per value (values ""/llen 0: just the name).
setting_lang(id, s, const values[], name[], nlen, labels[], llen)
{
	new up[40], key[48], t[640]
	copy(up, charsmax(up), SETTINGS[s][SD_Cvar])
	strtoupper(up)
	formatex(key, charsmax(key), "GMS_%s", up)
	new who = id
	if (!ls_lookup(name, nlen, key, who))
		copy(name, nlen, SETTINGS[s][SD_Name])
	if (!llen || !values[0])
		return
	formatex(key, charsmax(key), "GMS_%s_V", up)
	if (!ls_lookup(t, charsmax(t), key, who))
		return
	new bars
	for (new i = 0; t[i]; i++)
		if (t[i] == '|')
			bars++
	if (bars + 1 == count_tokens(values) || (bars + 1 > count_tokens(values) && equal(SETTINGS[s][SD_Cvar], "bot_profile_db")))
		copy(labels, llen, t)
}

// a mode as a reload note's value: "@mode:<id>", shown as its name in the reader's language
mode_mark(m)
{
	new out[48]
	formatex(out, charsmax(out), "@mode:%s", g_ModeId[m])
	return out
}

// a reload note's value as shown to id (LANG_SERVER: the server): "@mode:<id>" is the mode's name
note_value(id, const v[])
{
	new out[64]
	if (equal(v, "@mode:", 6))
	{
		new m = find_mode(v[6])
		if (m >= 0)
			copy(out, charsmax(out), mode_shown(id, m))
		else
			copy(out, charsmax(out), v[6])
	}
	else
		copy(out, charsmax(out), v)
	return out
}

// reloadnote.txt: the key and up to three values, tab-separated; g_ReloadNote: the server's text
// (a value "@mode:<id>" is a mode's name, shown in each reader's language: mode_mark)
set_reload_note(const key[], const a[] = "", const b[] = "", const c[] = "")
{
	new tmpl[128]
	lang_tmpl(LANG_SERVER, key, tmpl, charsmax(tmpl))
	formatex(g_ReloadNote, charsmax(g_ReloadNote), tmpl, note_value(LANG_SERVER, a), note_value(LANG_SERVER, b), note_value(LANG_SERVER, c))
	formatex(g_ReloadNoteFile, charsmax(g_ReloadNoteFile), "%s^t%s^t%s^t%s", key, a, b, c)
}

print_reload_note(id, const note[])
{
	// (a note from before 1.1.1 is plain English)
	if (!equal(note, "GM_", 3) || contain(note, "^t") == -1)
	{
		new tmpl[384], text[384]
		lang_tmpl(id, "GM_NOTE_PLAIN", tmpl, charsmax(tmpl))
		formatex(text, charsmax(text), tmpl, note)
		gm_chat(id, text)
		return
	}
	new key[40], a[64], b[64], c[64], rest[160]
	new rest2[160]
	strtok2(note, key, charsmax(key), rest, charsmax(rest), '^t')
	strtok2(rest, a, charsmax(a), rest2, charsmax(rest2), '^t')
	strtok2(rest2, b, charsmax(b), c, charsmax(c), '^t')
	new tmpl[384], text[384]
	lang_tmpl(id, key, tmpl, charsmax(tmpl))
	formatex(text, charsmax(text), tmpl, note_value(id, a), note_value(id, b), note_value(id, c))
	new tmpl2[384], text2[384]
	lang_tmpl(id, "GM_NOTE_PLAIN", tmpl2, charsmax(tmpl2))
	formatex(text2, charsmax(text2), tmpl2, text)
	gm_chat(id, text2)
}

// ---------------------------------------------------------------------------
// Value helpers
// ---------------------------------------------------------------------------

nth_token(const str[], n, out[], len)
{
	new pos, i
	out[0] = 0
	while ((pos = argparse(str, pos, out, len)) != -1)
	{
		if (i++ == n)
			return true
	}
	out[0] = 0
	return false
}

// Index of cur in a space-separated value list, or -1.
value_index(const values[], const cur[])
{
	new val[40], pos, i
	while ((pos = argparse(values, pos, val, charsmax(val))) != -1)
	{
		if (equali(cur, val) || (isdigit(val[0]) && isdigit(cur[0]) && floatabs(str_to_float(cur) - str_to_float(val)) < 0.01))
			return i
		i++
	}
	return -1
}

count_tokens(const values[])
{
	new val[40], pos, n
	while ((pos = argparse(values, pos, val, charsmax(val))) != -1)
		n++
	return n
}

next_value(const values[], const cur[], out[], len)
{
	new n = count_tokens(values)
	if (n)
		nth_token(values, (value_index(values, cur) + 1) % n, out, len)
}

// Labels are separated by '|' if present, otherwise by spaces. Falls back to the raw value.
value_label(const values[], const labels[], const cur[], out[], len)
{
	new n = value_index(values, cur)
	copy(out, len, cur)
	if (n == -1 || !labels[0])
		return
	if (contain(labels, "|") == -1)
	{
		nth_token(labels, n, out, len)
		return
	}
	new start, i
	for (new pos = 0; ; pos++)
	{
		if (labels[pos] == '|' || !labels[pos])
		{
			if (i++ == n)
			{
				copy(out, min(len, pos - start), labels[start])
				return
			}
			if (!labels[pos])
				return
			start = pos + 1
		}
	}
}

// The title and handler of the menu made last (gm_menu), for menu_nav's fitting.
new g_MenuTitle[256]
new g_MenuHandler[32]

// menu_create that remembers the title and handler, so menu_nav can fit the menu.
gm_menu(const title[], const handler[])
{
	copy(g_MenuTitle, charsmax(g_MenuTitle), title)
	copy(g_MenuHandler, charsmax(g_MenuHandler), handler)
	return menu_create(title, handler)
}

// Submenus: 8/9 page through the list, 0 goes back to the parent menu. Long lines wrap, and a
// page that would pass the client's 512 bytes (long translations) shows fewer items, padded
// so back/next/0 stay on 8/9/0 (ls_menu_fit; the menu may be made again: menu is updated, and
// a handler's item / 7 is still the page). extra: bytes of menu_addtext lines (such a menu
// isn't made again). maxper 0: a menu without pages (it gets pages only if it doesn't fit).
menu_nav(&menu, id, const nextkey[] = "GM_MENU_NEXT", const exitkey[] = "GM_MENU_BACK", extra = 0, maxper = 7)
{
	new back[64], next[64], ex[64]
	formatex(back, charsmax(back), "%L", id, "GM_MENU_PREV")
	formatex(next, charsmax(next), "%L", id, nextkey)
	formatex(ex, charsmax(ex), "%L", id, exitkey)
	menu_setprop(menu, MPROP_BACKNAME, back)
	menu_setprop(menu, MPROP_NEXTNAME, next)
	menu_setprop(menu, MPROP_EXITNAME, ex)
	return ls_menu_fit(menu, g_MenuTitle, extra ? "" : g_MenuHandler, back, next, ex, maxper, extra)
}

get_info(menu, item, info[], len)
{
	new dummy
	menu_item_getinfo(menu, item, dummy, info, len, _, _, dummy)
}

// ---------------------------------------------------------------------------
// Main menu
// ---------------------------------------------------------------------------

// Who gets what in the menus (the app's roles, admins.rs): the Owner (ADMIN_CFG) everything;
// an Admin (ADMIN_MAP) what runs the match: presets, the mode, the map, bots, match settings,
// and from F4 a round restart, the bot count, respawn, peaceful bots; a Moderator (ADMIN_KICK)
// only F4's round restart. Server-wide setup, fun effects and the god mode/noclip/money kind
// stay the Owner's. Every handler checks again (a menu can be on screen when a role changes).
bool:is_owner(id)
{
	return (get_user_flags(id) & ACCESS) != 0
}

bool:can_match(id)
{
	return is_owner(id) || (get_user_flags(id) & ADMIN_MAP) != 0
}

bool:can_quick(id)
{
	return can_match(id) || (get_user_flags(id) & ADMIN_KICK) != 0
}

bool:has_access(id)
{
	if (can_match(id))
		return true
	gm_print(id, can_quick(id) ? "GM_MENU_ADMINS_ONLY" : "GM_NEED_ADMIN")
	return false
}

public cmd_menu(id)
{
	// Practice: F3 opens the drill's menu first (gm_practice), the Game menu is an item in it
	if (equali(g_ModeId[g_Cur], "practice") && callfunc_begin("prac_menu_open", "gm_practice.amxx") == 1)
	{
		callfunc_push_int(id)
		callfunc_end()
		return PLUGIN_HANDLED
	}
	if (has_access(id))
		show_main(id)
	return PLUGIN_HANDLED
}

// gm_practice's "Game menu" item
public show_main_public(id)
{
	if (has_access(id))
		show_main(id)
}

show_main(id)
{
	new title[160], map[32]
	get_mapname(map, charsmax(map))
	if (g_Career)
		formatex(title, charsmax(title), "%L", id, "GM_MAIN_TITLE_CAREER", map)
	else
		formatex(title, charsmax(title), "%L", id, has_nav(map) ? "GM_MAIN_TITLE" : "GM_MAIN_TITLE_NONAV", mode_shown(id, g_Cur), map)

	new menu = gm_menu(title, "main_handler")
	new bool:owner = is_owner(id)
	if (g_CrashMap[0] && !g_Career && owner)
		menu_additem(menu, fmt("%L", id, "GM_MAIN_CRASH", g_CrashMap), "crash")
	if (!g_Career)
	{
		if (g_PresetCount)
			menu_additem(menu, fmt("%L", id, "GM_MAIN_PRESETS"), "presets")
		menu_additem(menu, fmt("%L", id, "GM_MAIN_MODE", mode_shown(id, g_Cur)), "mode")
		menu_additem(menu, navbatch_active() ? fmt("%L", id, "GM_MAIN_MAPS_BATCH", navqueue_count()) : fmt("%L", id, "GM_MAIN_MAPS"), "maps")
		menu_additem(menu, fmt("%L", id, "GM_MAIN_BOTS", get_playersnum_ex(GetPlayers_ExcludeHuman), diff_name(id, get_cvar_num("bot_difficulty"))), "bots")
		menu_additem(menu, fmt("%L", id, "GM_MAIN_MATCH"), "match")
	}
	if (owner)
	{
		menu_additem(menu, fmt("%L", id, "GM_MAIN_FUN"), "fun")
		menu_additem(menu, fmt("%L", id, "GM_MAIN_PLAYERS"), "players")
	}
	if (g_AddonCount && owner)
	{
		new on
		for (new a = 0; a < g_AddonCount; a++)
			if (g_AddonOn[a])
				on++
		menu_additem(menu, addons_pending() ? fmt("%L", id, "GM_MAIN_ADDONS_PENDING") : fmt("%L", id, "GM_MAIN_ADDONS", on), "addons")
	}
	if (owner)
		menu_additem(menu, fmt("%L", id, "GM_MAIN_ADMIN"), "admin")
	if (g_Career)
		menu_additem(menu, fmt("%L", id, "GM_MAIN_HELP"), "help")
	// (one page with 0 to close it; 10 items or too long: pages with 8/9/0)
	menu_nav(menu, id, "GM_MENU_MORE", "GM_MENU_CLOSE", 0, 0)
	menu_display(id, menu)
}

public main_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		return PLUGIN_HANDLED
	}
	new info[16]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)
	if (!can_match(id))
		return PLUGIN_HANDLED
	// the Owner's own items (see is_owner)
	if (!is_owner(id) && (equal(info, "crash") || equal(info, "fun") || equal(info, "players") || equal(info, "addons") || equal(info, "admin")))
		return PLUGIN_HANDLED

	if (equal(info, "crash"))        show_crash(id)
	else if (equal(info, "presets")) show_presets(id)
	else if (equal(info, "mode"))    show_modes(id)
	else if (equal(info, "maps"))
	{
		g_PickMode[id] = -1
		show_map_root(id)
	}
	else if (equal(info, "bots"))    show_settings(id, CAT_BOT, 0)
	else if (equal(info, "match"))   show_settings(id, CAT_MATCH, 0)
	else if (equal(info, "fun"))     show_settings(id, CAT_FUN, 0)
	else if (equal(info, "players")) show_players(id)
	else if (equal(info, "addons"))  show_addons(id, 0)
	else if (equal(info, "admin"))   show_admin(id, 0)
	else if (equal(info, "help"))
		show_help_menu(id)
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Help: a page per mode, and general, add-ons and Tour of Duty pages
// ---------------------------------------------------------------------------

// the running mode's page ("general" when it has none of its own)
help_mode_page(page[], len)
{
	copy(page, len, "general")
	if (g_Career)
	{
		copy(page, len, "career")
		return
	}
	for (new i = 0; i < sizeof HELP_PAGES; i++)
		if (equal(g_ModeId[g_Cur], HELP_PAGES[i][0]))
		{
			copy(page, len, HELP_PAGES[i][1])
			return
		}
}

// help/<the player's language>/<page>.txt, else English's, as an HTML MOTD
show_help(id, const page[])
{
	static html[1536], line[256]
	new lang[8], path[192]
	ls_lang_of(id, lang, charsmax(lang))
	formatex(path, charsmax(path), "%s/gamemodes/help/%s/%s.txt", g_CfgDir, lang, page)
	if (!file_exists(path))
		formatex(path, charsmax(path), "%s/gamemodes/help/en/%s.txt", g_CfgDir, page)
	new f = fopen(path, "rt")
	if (!f)
		return
	new len = copy(html, charsmax(html), HELP_HEAD)
	new tail = strlen(HELP_TAIL)
	while (fgets(f, line, charsmax(line)) && len < charsmax(html) - tail)
	{
		for (new i = 0; line[i] && len < charsmax(html) - tail - 5; i++)
		{
			switch (line[i])
			{
				case '&': len += copy(html[len], charsmax(html) - len, "&amp;")
				case '<': len += copy(html[len], charsmax(html) - len, "&lt;")
				case '>': len += copy(html[len], charsmax(html) - len, "&gt;")
				case '^r': {}
				default: html[len++] = line[i]
			}
		}
	}
	fclose(f)
	html[len] = 0
	ls_chat_words(html, sizeof html - tail)
	add(html, charsmax(html), HELP_TAIL)
	ls_show_motd(id, html, fmt("%L", id, "GM_HELP_TITLE"))
}

// F3's Help: this mode's page, the general one, add-ons, and Tour of Duty in Condition Zero
show_help_menu(id)
{
	new page[24]
	help_mode_page(page, charsmax(page))
	new menu = gm_menu(fmt("%L", id, "GM_HELP_MENU_TITLE"), "help_menu_handler")
	if (!equal(page, "general") && !equal(page, "career"))
		menu_additem(menu, fmt("%L", id, "GM_HELP_THIS_MODE", mode_shown(id, g_Cur)), page)
	menu_additem(menu, fmt("%L", id, "GM_HELP_GENERAL"), "general")
	menu_additem(menu, fmt("%L", id, "GM_HELP_ADDONS"), "addons")
	if (is_running("czero"))
		menu_additem(menu, fmt("%L", id, "GM_HELP_CAREER"), "career")
	menu_nav(menu, id)
	menu_display(id, menu)
}

public help_menu_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (is_user_connected(id))
			show_main(id)
		return PLUGIN_HANDLED
	}
	new page[24]
	get_info(menu, item, page, charsmax(page))
	menu_destroy(menu)
	show_help(id, page)
	show_help_menu(id)
	return PLUGIN_HANDLED
}

// say /help (this mode's page), /help general, /help addons, /help career; true when it was one
bool:help_say(id, const msg[])
{
	if (!equali(msg, "/help", 5) || (msg[5] && msg[5] != ' '))
		return false
	new arg[24]
	copy(arg, charsmax(arg), msg[5])
	trim(arg)
	strtolower(arg)
	if (equal(arg, "general") || equal(arg, "addons") || equal(arg, "career"))
	{
		show_help(id, arg)
		return true
	}
	// (Base Builder answers /help itself)
	if (equal(g_ModeId[g_Cur], "basebuilder"))
		return false
	new page[24]
	help_mode_page(page, charsmax(page))
	show_help(id, page)
	return true
}

// ---------------------------------------------------------------------------
// Game mode menu
// ---------------------------------------------------------------------------

// How many modes each group has; returns how many groups have any
mode_groups(count[LS_GROUPS])
{
	new used
	for (new i = 0; i < g_ModeCount; i++)
		if (!count[g_ModeGroup[i]]++)
			used++
	return used
}

// The mode list opens on the groups (only ones with modes, More modes last), then a page per
// group; one group only: straight to its modes.
show_modes(id)
{
	new count[LS_GROUPS]
	if (mode_groups(count) <= 1)
	{
		show_mode_group(id, g_ModeGroup[g_Cur])
		return
	}
	new title[192]
	formatex(title, charsmax(title), "%L", id, "GM_MODES_TITLE")
	new menu = gm_menu(title, "modes_handler")
	if (g_ModeCmd[g_Cur][0])
		menu_additem(menu, fmt("%L", id, "GM_MODES_OPTIONS", mode_shown(id, g_Cur)), "opt")
	for (new g = 0; g < LS_GROUPS; g++)
		if (count[g])
			menu_additem(menu, fmt("%L", id, g == g_ModeGroup[g_Cur] ? "GM_MODES_GROUP_CURRENT" : "GM_MODES_GROUP", ls_group_name(id, g), count[g]), fmt("g%d", g))
	// (one page when it fits: 9 at most)
	menu_nav(menu, id, "GM_MENU_NEXT", "GM_MENU_BACK", 0, 0)
	menu_display(id, menu)
}

public modes_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		// also called on disconnect: nothing to reopen then
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_main(id)
		return PLUGIN_HANDLED
	}
	new info[8]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)

	if (equal(info, "opt"))
	{
		client_cmd(id, g_ModeCmd[g_Cur])
		return PLUGIN_HANDLED
	}
	show_mode_group(id, str_to_num(info[1]))
	return PLUGIN_HANDLED
}

// One group's modes: the current one marked, the others with their description
show_mode_group(id, group)
{
	new count[LS_GROUPS], groups = mode_groups(count)
	new title[192]
	formatex(title, charsmax(title), "%L", id, groups > 1 ? "GM_MODES_GROUP_TITLE" : "GM_MODES_TITLE", ls_group_name(id, group))
	new menu = gm_menu(title, "modegroup_handler")
	new text[192], desc[128], info[8], items, list[MAX_MODES + 1], n
	// what one line may take for 4 modes a page in 512 bytes (ls_menu_fit's count): a longer
	// description (a translation can take twice the bytes) is shortened, ending in an ellipsis.
	// Shorter lines still get 5-7 a page.
	new back[64], next[64], ex[64]
	formatex(back, charsmax(back), "%L", id, "GM_MENU_PREV")
	formatex(next, charsmax(next), "%L", id, "GM_MENU_NEXT")
	formatex(ex, charsmax(ex), "%L", id, "GM_MENU_BACK")
	new room = (LS_MENU_MAX - (strlen(title) + 21) - (strlen(back) + strlen(next) + strlen(ex) + 26)) / 4 - 8
	// (the groups were skipped: the current mode's options here)
	if (groups <= 1 && g_ModeCmd[g_Cur][0])
	{
		menu_additem(menu, fmt("%L", id, "GM_MODES_OPTIONS", mode_shown(id, g_Cur)), "opt")
		items++
	}
	for (new i = 0; i < g_ModeCount; i++)
	{
		if (g_ModeGroup[i] != group)
			continue
		if (i == g_Cur)
			formatex(text, charsmax(text), "%L", id, "GM_MODES_CURRENT", mode_shown(id, i))
		else if (ls_mode_desc(id, g_ModeId[i], g_ModeDesc[i], desc, charsmax(desc)))
		{
			formatex(text, charsmax(text), "%s \d- ", mode_shown(id, i))
			// (and what the client draws of one run of text: the description runs from the \d)
			if (ls_utf8_shorten(desc, min(room - strlen(text), LS_MENU_RUN - 2)))
				add(text, charsmax(text), desc)
			else
				copy(text, charsmax(text), mode_shown(id, i))
		}
		else
			copy(text, charsmax(text), mode_shown(id, i))
		num_to_str(i, info, charsmax(info))
		menu_additem(menu, text, info)
		list[n++] = i
	}
	// still fewer than 4 a page (long names, a long title): names only
	if (ls_menu_per(menu, title, back, next, ex) < 4)
		for (new k = 0; k < n; k++)
			if (list[k] != g_Cur)
				menu_item_setname(menu, items + k, mode_shown(id, list[k]))
	menu_nav(menu, id)
	menu_display(id, menu)
}

public modegroup_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		// back to the groups (one group: the main menu)
		new count[LS_GROUPS]
		if (mode_groups(count) > 1)
			show_modes(id)
		else
			show_main(id)
		return PLUGIN_HANDLED
	}
	new info[8]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)

	if (equal(info, "opt"))
	{
		client_cmd(id, g_ModeCmd[g_Cur])
		return PLUGIN_HANDLED
	}
	g_PickMode[id] = str_to_num(info)
	show_map_root(id)
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Maps
// ---------------------------------------------------------------------------

map_category(const map[])
{
	if (equali(map, "de_", 3)) return MC_DE
	if (equali(map, "cs_", 3)) return MC_CS
	if (equali(map, "as_", 3) || equali(map, "es_", 3)) return MC_OBJ
	if (equali(map, "surf", 4)) return MC_SURF
	new const fun[][] = { "fy_", "aim_", "awp_", "ka_", "35hp", "scout", "he_", "gg_", "zm_", "dm_", "mg_", "fun_", "knife", "arena", "pool_", "deathrun", "deathrace", "jail", "bhop", "kz_" }
	for (new i = 0; i < sizeof fun; i++)
		if (equali(map, fun[i], strlen(fun[i])))
			return MC_FUN
	return MC_OTHER
}

add_map(Trie:seen, const map[])
{
	if (TrieKeyExists(seen, map) || !is_map_valid(map))
		return
	TrieSetCell(seen, map, 1)
	if (list_has("hidden_maps.txt", map))
		return
	ArrayPushString(g_Maps, map)
}

add_maps_from_dir(Trie:seen, const dir[])
{
	new file[64], FileType:type
	new h = open_dir(dir, file, charsmax(file), type)
	if (!h)
		return
	do
	{
		new len = strlen(file)
		if (len > 4 && equali(file[len - 4], ".bsp"))
		{
			file[len - 4] = 0
			add_map(seen, file)
		}
	}
	while (next_file(h, file, charsmax(file), type))
	close_dir(h)
}

public sort_maps(Array:array, const a[], const b[])
{
	return strcmp(a, b, true)
}

// Builds the list of all playable maps (czero + cstrike) with their nav status.
build_maps()
{
	g_MapsAt = get_gametime()
	if (g_Maps != Invalid_Array)
	{
		ArrayDestroy(g_Maps)
		ArrayDestroy(g_MapNav)
	}
	g_Maps = ArrayCreate(32)
	g_MapNav = ArrayCreate(1)
	new Trie:seen = TrieCreate()
	add_maps_from_dir(seen, "maps")
	add_maps_from_dir(seen, "../cstrike/maps")
	TrieDestroy(seen)
	ArraySortEx(g_Maps, "sort_maps")

	new map[32]
	for (new i = 0; i < ArraySize(g_Maps); i++)
	{
		ArrayGetString(g_Maps, i, map, charsmax(map))
		ArrayPushCell(g_MapNav, has_nav(map))
	}
}

show_map_root(id)
{
	build_maps()
	new mode = g_PickMode[id] >= 0 ? g_PickMode[id] : g_Cur
	new title[128], cur[32], path[192]
	get_mapname(cur, charsmax(cur))
	if (g_PickMode[id] >= 0)
		formatex(title, charsmax(title), "%L", id, "GM_MAPS_PICK_TITLE", mode_shown(id, mode))
	else
		formatex(title, charsmax(title), "%L", id, "GM_MAPS_TITLE", ArraySize(g_Maps))

	new menu = gm_menu(title, "maproot_handler")
	menu_additem(menu, fmt("%L", id, g_PickMode[id] >= 0 ? "GM_MAPS_CURRENT" : "GM_MAPS_RESTART", cur), "cur")
	menu_additem(menu, fmt("%L", id, "GM_MAPS_RANDOM"), "rnd")
	new favs = list_count("favorites.txt"), hidden = list_count("hidden_maps.txt")
	if (favs)
		menu_additem(menu, fmt("%L", id, "GM_MAPS_FAVORITES", favs), "c-3")
	if (list_count("recent.txt") > 1)
		menu_additem(menu, fmt("%L", id, "GM_MAPS_RECENT"), "c-4")

	formatex(path, charsmax(path), "%s/gamemodes/maps/%s.txt", g_CfgDir, g_ModeId[mode])
	if (file_exists(path))
		menu_additem(menu, fmt("%L", id, "GM_MAPS_MODE", mode_shown(id, mode)), "list")

	new counts[MC_COUNT], map[32]
	for (new i = 0; i < ArraySize(g_Maps); i++)
	{
		ArrayGetString(g_Maps, i, map, charsmax(map))
		counts[map_category(map)]++
	}
	for (new c = 0; c < MC_COUNT; c++)
		if (counts[c])
			menu_additem(menu, fmt("%L \d(%d)", id, MAPCAT_KEYS[c], counts[c]), fmt("c%d", c))
	menu_additem(menu, fmt("%L", id, "GM_MAPS_ALL_COUNT", ArraySize(g_Maps)), fmt("c%d", MC_COUNT))

	if (g_PickMode[id] < 0 && is_owner(id))
	{
		menu_additem(menu, fmt("%L", id, list_has("favorites.txt", cur) ? "GM_MAPS_FAV_REMOVE" : "GM_MAPS_FAV_ADD", cur), "fav")
		if (hidden)
			menu_additem(menu, fmt("%L", id, "GM_MAPS_HIDDEN", hidden), "c-5")
		menu_additem(menu, fmt("%L", id, "GM_MAPS_NAV"), "nav")
		menu_additem(menu, fmt("%L", id, "GM_MAPS_PRESETS", lang_onoff(id, presets_enabled(), "\y", "\r")), "preset")
	}
	menu_nav(menu, id)
	menu_display(id, menu)
}

public maproot_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		if (g_PickMode[id] >= 0 && g_PickMode[id] < g_ModeCount) show_mode_group(id, g_ModeGroup[g_PickMode[id]])
		else show_main(id)
		return PLUGIN_HANDLED
	}
	new info[16]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)
	if (!can_match(id))
		return PLUGIN_HANDLED
	// hidden maps, the nav tools, favorites and map presets are the Owner's
	if (!is_owner(id) && (equal(info, "nav") || equal(info, "fav") || equal(info, "preset") || equal(info, "c-5")))
		return PLUGIN_HANDLED

	if (equal(info, "cur"))
	{
		new map[32]
		get_mapname(map, charsmax(map))
		go_map(id, map)
	}
	else if (equal(info, "rnd"))
	{
		new map[32], cur[32]
		get_mapname(cur, charsmax(cur))
		new n = ArraySize(g_Maps)
		for (new tries = 0; tries < 20 && n > 1; tries++)
		{
			ArrayGetString(g_Maps, random(n), map, charsmax(map))
			if (!equali(map, cur))
				break
		}
		go_map(id, map)
	}
	else if (equal(info, "list"))
	{
		g_PickCat[id] = -1
		show_map_list(id, 0)
	}
	else if (info[0] == 'c')
	{
		g_PickCat[id] = str_to_num(info[1])
		if (g_PickCat[id] < 0)
		{
			show_map_list(id, 0)
			return PLUGIN_HANDLED
		}
		show_map_list(id, 0)
	}
	else if (equal(info, "nav"))
		show_nav(id)
	else if (equal(info, "fav"))
	{
		new cur[32]
		get_mapname(cur, charsmax(cur))
		list_set("favorites.txt", cur, !list_has("favorites.txt", cur))
		show_map_root(id)
	}
	else if (equal(info, "preset"))
	{
		set_setting(find_setting("gm_mappresets"), presets_enabled() ? "0" : "1")
		show_map_root(id)
	}
	return PLUGIN_HANDLED
}

show_map_list(id, page)
{
	new mode = g_PickMode[id] >= 0 ? g_PickMode[id] : g_Cur
	new cat = g_PickCat[id]
	new title[96], map[32], cur[32], text[96]
	get_mapname(cur, charsmax(cur))

	if (cat <= -3)
	{
		new const titles[][] = { "GM_LIST_FAVORITES", "GM_LIST_RECENT", "GM_LIST_HIDDEN" }
		new const files[][] = { "favorites.txt", "recent.txt", "hidden_maps.txt" }
		new menu = gm_menu(fmt("%L", id, titles[-cat - 3]), "maplist_handler")
		new Array:list = ArrayCreate(32)
		list_read(files[-cat - 3], list)
		for (new i = 0; i < ArraySize(list); i++)
		{
			ArrayGetString(list, i, map, charsmax(map))
			if (cat == -4 && equali(map, cur))
				continue
			if (cat == -5 || is_map_valid(map))
				menu_additem(menu, fmt("%s%s", map, (cat == -5 || has_nav(map)) ? "" : " \r*"), map)
		}
		ArrayDestroy(list)
		menu_nav(menu, id)
		menu_display(id, menu, page)
		return
	}
	if (cat == -1)
		formatex(title, charsmax(title), "%L", id, "GM_LIST_MODE", mode_shown(id, mode))
	else
		formatex(title, charsmax(title), "%L", id, cat == MC_COUNT ? "GM_LIST_ALL" : "GM_LIST_CAT", cat == MC_COUNT ? "" : fmt("%L", id, MAPCAT_KEYS[cat]))
	new menu = gm_menu(title, "maplist_handler")

	if (cat == -1)
	{
		new path[192], line[64]
		formatex(path, charsmax(path), "%s/gamemodes/maps/%s.txt", g_CfgDir, g_ModeId[mode])
		new f = fopen(path, "rt")
		if (f)
		{
			while (!feof(f))
			{
				fgets(f, line, charsmax(line))
				trim(line)
				if (!line[0] || line[0] == ';' || line[0] == '/')
					continue
				parse(line, map, charsmax(map))
				if (is_map_valid(map))
					menu_additem(menu, fmt("%s%s", map, has_nav(map) ? "" : " \r*"), map)
			}
			fclose(f)
		}
	}
	else
	{
		for (new i = 0; i < ArraySize(g_Maps); i++)
		{
			ArrayGetString(g_Maps, i, map, charsmax(map))
			if (cat != MC_COUNT && map_category(map) != cat)
				continue
			formatex(text, charsmax(text), "%s%s", map, ArrayGetCell(g_MapNav, i) ? "" : " \r*")
			if (equali(map, cur))
				format(text, charsmax(text), "%L", id, "GM_MODES_CURRENT", text)
			menu_additem(menu, text, map)
		}
	}
	menu_nav(menu, id)
	menu_display(id, menu, page)
}

public maplist_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_map_root(id)
		return PLUGIN_HANDLED
	}
	new map[32]
	get_info(menu, item, map, charsmax(map))
	menu_destroy(menu)
	if (g_PickCat[id] == -5)
	{
		list_set("hidden_maps.txt", map, false)
		gm_print(id, "GM_MAP_UNHIDDEN", map)
		show_map_root(id)
		return PLUGIN_HANDLED
	}
	go_map(id, map)
	return PLUGIN_HANDLED
}

go_map(id, const map[])
{
	do_go(g_PickMode[id], map)
}

// mode -1 keeps the current mode (map presets may still apply on load)
do_go(mode, const map[])
{
	if (!mode_fits_map(mode >= 0 ? mode : g_Cur, map))
	{
		new m = mode >= 0 ? mode : g_Cur
		gm_print_mode("GM_MAP_TOO_MANY_MODELS", m, 2, map, map_models_needed(m, map), MODEL_SLOTS)
		log_amx("Not switching: %s has too many models for %s (%d of %d slots)", map, g_ModeName[m], map_models_needed(m, map), MODEL_SLOTS)
		return
	}
	g_GoMode = mode
	if (mode >= 0)
	{
		// an explicit choice wins over map presets
		write_mode_plugins(mode)
		write_data_line("lastmap.txt", map)
		write_data_line("premode.txt", "")
		gm_print_mode("GM_SWITCHING_MODE", mode, 1, map)
	}
	else
		gm_print(0, "GM_CHANGING_MAP", map)
	new data[32]
	copy(data, charsmax(data), map)
	set_task(1.5, "task_changelevel", 0, data, sizeof data)
}

// One map change at a time: the engine's own changelevel ignores a second one for the
// same map load (a raw "changelevel" command queued behind another could run while the
// next map is still starting)
public task_changelevel(const map[])
{
	// a change made here wins over a mode vote's pick for the end of the map
	g_NextMode = -1
	// the bot personalities for how they play in that mode on that map
	apply_botstyle_for(g_GoMode >= 0 ? g_GoMode : g_Cur, map, g_GoMode < 0)
	engine_changelevel(map)
}

show_nav(id)
{
	new map[32], title[192]
	get_mapname(map, charsmax(map))
	build_maps()
	new missing
	for (new i = 0; i < ArraySize(g_Maps); i++)
		if (!ArrayGetCell(g_MapNav, i))
			missing++

	formatex(title, charsmax(title), "%L", id, has_nav(map) ? "GM_NAV_TITLE_READY" : "GM_NAV_TITLE_MISSING", missing, ArraySize(g_Maps))
	new menu = gm_menu(title, "nav_handler")
	if (!has_nav(map))
		menu_additem(menu, fmt("%L", id, "GM_NAV_LEARN"), "learn")
	menu_additem(menu, fmt("%L", id, "GM_NAV_ANALYZE"), "analyze")
	if (has_nav(map))
		menu_additem(menu, fmt("%L", id, "GM_NAV_REBUILD"), "rebuild")
	if (navbatch_active())
		menu_additem(menu, fmt("%L", id, "GM_NAV_STOP", navqueue_count()), "stop")
	else if (missing)
		menu_additem(menu, fmt("%L", id, "GM_NAV_BATCH", missing), "batch")
	menu_additem(menu, fmt("%L", id, "GM_NAV_LIST"), "list")
	menu_nav(menu, id)
	menu_display(id, menu)
}

public nav_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_map_root(id)
		return PLUGIN_HANDLED
	}
	new info[16]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)

	if (equal(info, "list"))
		show_missing_nav(id, 0)
	else
	{
		do_nav(id, info)
		if (equal(info, "stop"))
			show_nav(id)
	}
	return PLUGIN_HANDLED
}

// learn | analyze | batch | stop
do_nav(id, const action[])
{
	if (equal(action, "learn"))
	{
		gm_print(0, "GM_NAV_LEARNING")
		start_learning()
	}
	else if (equal(action, "analyze"))
	{
		new map[32]
		get_mapname(map, charsmax(map))
		if (has_nav(map))
		{
			start_analyze()
			gm_print(0, "GM_NAV_ANALYZING")
		}
		else
		{
			gm_print(0, "GM_NAV_LEARN_FIRST")
			start_learning()
		}
	}
	else if (equal(action, "rebuild"))
		rebuild_nav()
	else if (equal(action, "batch"))
		start_navbatch(id)
	else if (equal(action, "stop"))
	{
		delete_file(fmt("%s/navqueue.txt", g_DataDir))
		remove_task(TASK_NAVPOLL)
		gm_print(0, "GM_NAVBATCH_STOPPED")
	}
}

show_missing_nav(id, page)
{
	new menu = gm_menu(fmt("%L", id, "GM_NAV_MISSING_TITLE"), "missingnav_handler")
	new map[32]
	for (new i = 0; i < ArraySize(g_Maps); i++)
	{
		if (ArrayGetCell(g_MapNav, i))
			continue
		ArrayGetString(g_Maps, i, map, charsmax(map))
		menu_additem(menu, map, map)
	}
	menu_nav(menu, id)
	menu_display(id, menu, page)
}

public missingnav_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_nav(id)
		return PLUGIN_HANDLED
	}
	new map[32], path[192]
	get_info(menu, item, map, charsmax(map))
	menu_destroy(menu)

	// a one-map batch: load it, learn it, then stop
	formatex(path, charsmax(path), "%s/navqueue.txt", g_DataDir)
	new f = fopen(path, "wt")
	if (f)
	{
		fprintf(f, "%s^n", map)
		fclose(f)
	}
	g_PickMode[id] = -1
	go_map(id, map)
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Settings menus (bots / match / fun)
// ---------------------------------------------------------------------------

// The values (and labels) a setting offers. The Enhanced bot roster only shows when
// its file is installed: CZ loads no bots at all from a missing file.
setting_choices(s, values[], vlen, labels[], llen)
{
	copy(values, vlen, SETTINGS[s][SD_Values])
	copy(labels, llen, SETTINGS[s][SD_Labels])
	if (equal(SETTINGS[s][SD_Values], "@lang"))
	{
		copy(values, vlen, LANG_VALUES)
		copy(labels, llen, LANG_LABELS)
	}
	// the bots' language and the others': every language the bots speak, by its own name
	new bool:main = bool:equal(SETTINGS[s][SD_Cvar], "gm_botlang")
	if (main || equal(SETTINGS[s][SD_Cvar], "gm_botlang_other"))
	{
		copy(values, vlen, main ? "auto" : "en any")
		copy(labels, llen, main ? "Same as the app" : "English|Any")
		for (new l = main ? 0 : 1; l < LS_LANGS; l++)
		{
			add(values, vlen, fmt(" %s", LS_LANG_CODE[l]))
			add(labels, llen, fmt("|%s", LS_LANG_NAME[l]))
		}
	}
	if (equal(SETTINGS[s][SD_Cvar], "bot_profile_db") && !file_exists("BotProfileEnhanced.db", true))
	{
		copy(values, vlen, "BotProfile.db")
		copy(labels, llen, "Classic")
	}
}

setting_visible(s, cat)
{
	if (SETTINGS[s][SD_Cat] != cat)
		return false
	// settings that belong to a mode's plugin only show while it is loaded, and only in its modes
	if (!get_cvar_pointer(SETTINGS[s][SD_Cvar]) || !family_ok(SETTINGS[s][SD_Cvar]))
		return false
	if (g_Career && SETTINGS[s][SD_Scope] != SC_GLOBAL)
		return false
	// the style's own personalities replace the roster; its switches only matter with a style on
	if (get_cvar_pointer("gm_botstyle"))
	{
		new bool:styled = get_cvar_num("gm_botstyle") != 0
		if (equal(SETTINGS[s][SD_Cvar], "bot_profile_db") && styled)
			return false
		if ((equal(SETTINGS[s][SD_Cvar], "gm_hb_", 6) || equal(SETTINGS[s][SD_Cvar], "gm_bf_", 6) || equal(SETTINGS[s][SD_Cvar], "gm_personality")
			|| equal(SETTINGS[s][SD_Cvar], "gm_botchat_stop")) && !styled)
			return false
		// only Locked In (5), Hackers (6) and Gods (7) hop, and Mixed lobby's (8) Locked In players
		if (equal(SETTINGS[s][SD_Cvar], "gm_hb_bhop") && !(5 <= get_cvar_num("gm_botstyle") <= 8))
			return false
		// a hacking server's cheats (Hackers, 6); the occasional hacker in any other style
		if (equal(SETTINGS[s][SD_Cvar], "gm_hack_", 8) && !equal(SETTINGS[s][SD_Cvar], "gm_hack_occasional") && get_cvar_num("gm_botstyle") != 6
			&& !(styled && get_cvar_num("gm_hack_occasional")))
			return false
		if (equal(SETTINGS[s][SD_Cvar], "gm_hack_occasional") && (!styled || get_cvar_num("gm_botstyle") == 6))
			return false
	}
	// saluting, looking around, celebrating and stopping to type need Loner-Strike's game DLL
	// (its ls_bot)
	if ((equal(SETTINGS[s][SD_Cvar], "gm_bf_salute") || equal(SETTINGS[s][SD_Cvar], "gm_bf_look") || equal(SETTINGS[s][SD_Cvar], "gm_bf_celebrate")
		|| equal(SETTINGS[s][SD_Cvar], "gm_botchat_stop")) && !get_cvar_pointer("bot_ls_routes"))
		return false
	// Condition Zero's hostages need ReGameDLL (hostage_ai_enable) and CZ's hostage models: in
	// CS 1.6 only when the game has them (the game DLL goes back to classic hostages without)
	if (equal(SETTINGS[s][SD_Cvar], "gm_hostage_ai") && (!get_cvar_pointer("hostage_ai_enable") || !file_exists("models/hostageA.mdl", true)))
		return false
	// a general row this mode replaces or forces (MODE_REPLACED)
	if (replaced_here(SETTINGS[s][SD_Cvar]))
		return false
	// (Racing has no normal rounds, but crashing out puts you back in: its respawn delay shows)
	if (SETTINGS[s][SD_NeedFlag][0] && !mode_has_flag(g_Cur, SETTINGS[s][SD_NeedFlag][0])
		&& !(equal(SETTINGS[s][SD_Cvar], "mp_forcerespawn") && equal(g_ModeId[g_Cur], "race")))
		return false
	// Deathrun's old trap helper steps back while the bot brain plays Deathrun (deathrun.cfg bot_ls_deathrun)
	if (equal(SETTINGS[s][SD_Cvar], "dr_bot_", 7) && get_cvar_pointer("bot_ls_deathrun") && get_cvar_num("bot_ls_deathrun") > 0)
		return false
	// the old ball helper only plays with the Original bots; the bot brain plays SoccerJam itself
	if (equal(SETTINGS[s][SD_Cvar], "sj_bots") && get_cvar_pointer("gm_botstyle") && get_cvar_num("gm_botstyle") != 0)
		return false
	// a Jailbreak setting that only matters while the one above it is on
	if (equal(SETTINGS[s][SD_Cvar], "gm_jb_", 6) && !jb_parent_on(SETTINGS[s][SD_Cvar]))
		return false
	if (equal(SETTINGS[s][SD_Cvar], "amx_language") && !is_dedicated_server())
		return false
	// the healing items' slot only matters where they're carried
	if (equal(SETTINGS[s][SD_Cvar], "ls_heal_slot") && !(get_cvar_pointer("ls_heal_carry") && get_cvar_num("ls_heal_carry")))
		return false
	// what the bots from elsewhere speak only matters when there are some
	if (equal(SETTINGS[s][SD_Cvar], "gm_botlang_other") && get_cvar_num("gm_botlang_mix") == 0)
		return false
	return true
}

bool:replaced_here(const cvar[])
{
	new list[96], me[40]
	formatex(me, charsmax(me), " %s ", g_ModeId[g_Cur])
	for (new i = 0; i < sizeof MODE_REPLACED; i++)
		if (equal(cvar, MODE_REPLACED[i][0]))
		{
			formatex(list, charsmax(list), " %s ", MODE_REPLACED[i][1])
			return contain(list, me) != -1
		}
	return false
}

// a row of a mode family (MODE_FAMILIES) only in those modes; any other row always
bool:family_ok(const cvar[])
{
	for (new i = 0; i < sizeof MODE_FAMILIES; i++)
	{
		if (!equal(cvar, MODE_FAMILIES[i][0], strlen(MODE_FAMILIES[i][0])))
			continue
		new list[96], me[40]
		formatex(list, charsmax(list), " %s ", MODE_FAMILIES[i][1])
		formatex(me, charsmax(me), " %s ", g_ModeId[g_Cur])
		return contain(list, me) != -1
	}
	return true
}

bool:jb_parent_on(const cvar[])
{
	if (equal(cvar, "gm_jb_lr_max") || equal(cvar, "gm_jb_lr_types"))
		return get_cvar_num("gm_jb_lr") != 0
	if (equal(cvar, "gm_jb_special_chance") || equal(cvar, "gm_jb_special_max"))
		return get_cvar_num("gm_jb_special") != 0
	if (equal(cvar, "gm_jb_game_streak"))
		return get_cvar_num("gm_jb_games") != 0
	if (equal(cvar, "gm_jb_order_deadline"))
		return get_cvar_num("gm_jb_auto_fd") != 0
	return true
}

show_settings(id, cat, page)
{
	new const titles[][] = { "", "GM_SET_TITLE_BOTS", "GM_SET_TITLE_MATCH", "GM_SET_TITLE_FUN" }
	new title[160], head[96]
	formatex(head, charsmax(head), "%L", id, titles[cat])
	if (g_Career)
		formatex(title, charsmax(title), "%L", id, "GM_SET_SAVED_ALL", head)
	else
		formatex(title, charsmax(title), "%L", id, "GM_SET_SAVED_MODE", head, mode_shown(id, g_Cur))
	new menu = gm_menu(title, "settings_handler")
	new text[128], info[16], label[48], cur[40], svals[256], slabels[640]

	if (cat == CAT_BOT)
	{
		menu_additem(menu, fmt("%L", id, "GM_SET_BOTCOUNT", get_playersnum_ex(GetPlayers_ExcludeHuman)), "a:count")
		menu_additem(menu, fmt("%L", id, "GM_SET_ADD_T"), "a:addt")
		menu_additem(menu, fmt("%L", id, "GM_SET_ADD_CT"), "a:addct")
		menu_additem(menu, fmt("%L", id, "GM_SET_KICK_BOTS"), "a:kick")
		menu_additem(menu, fmt("%L", id, "GM_SET_KILL_BOTS"), "a:kill")
	}
	else if (cat == CAT_MATCH)
	{
		menu_additem(menu, fmt("%L", id, "GM_SET_RESTART_NOW"), "a:restart")
		menu_additem(menu, fmt("%L", id, "GM_SET_RESET"), "a:reset")
	}

	for (new s = 0; s < sizeof SETTINGS; s++)
	{
		if (!setting_visible(s, cat))
			continue
		get_cvar_string(SETTINGS[s][SD_Cvar], cur, charsmax(cur))
		setting_choices(s, svals, charsmax(svals), slabels, charsmax(slabels))
		new sname[48]
		setting_lang(id, s, svals, sname, charsmax(sname), slabels, charsmax(slabels))
		value_label(svals, slabels, cur, label, charsmax(label))
		formatex(text, charsmax(text), "%s: \y%s", sname, label)
		formatex(info, charsmax(info), "%d %d", cat, s)
		menu_additem(menu, text, info)
	}

	menu_nav(menu, id)
	menu_display(id, menu, page)
}

public settings_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_main(id)
		return PLUGIN_HANDLED
	}
	new info[16]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)

	new page = item / 7

	if (info[0] == 'a')
	{
		if (equal(info, "a:count"))
		{
			show_botcount(id)
			return PLUGIN_HANDLED
		}
		else if (equal(info, "a:restart") || equal(info, "a:reset"))
		{
			do_match(info[2])
			show_settings(id, CAT_MATCH, page)
			return PLUGIN_HANDLED
		}
		do_bots(info[2], 0)
		set_task(0.3, "task_reshow_bots", id)
		return PLUGIN_HANDLED
	}

	new scat[4], sidx[4]
	parse(info, scat, charsmax(scat), sidx, charsmax(sidx))
	new cat = str_to_num(scat), s = str_to_num(sidx)

	new cur[40], val[40], svals[256], slabels[640]
	get_cvar_string(SETTINGS[s][SD_Cvar], cur, charsmax(cur))
	setting_choices(s, svals, charsmax(svals), slabels, charsmax(slabels))
	next_value(svals, cur, val, charsmax(val))
	do_set(id, s, val)

	show_settings(id, cat, page)
	return PLUGIN_HANDLED
}

// restart | reset | resetshared
do_match(const action[])
{
	if (equal(action, "reset"))
	{
		new path[192]
		saved_file(SC_MODE, path, charsmax(path))
		delete_file(path)
		for (new s = 0; s < sizeof SETTINGS; s++)
			if (SETTINGS[s][SD_Scope] == SC_MODE)
				g_SavedHas[s] = false
		apply_all(true)
		gm_print_mode("GM_MODE_RESET", g_Cur, 0)
	}
	else if (equal(action, "resetshared"))
	{
		// every bot and fun setting shared by all modes back to its default (base.cfg has
		// them); the bot count, map presets and the shared rules stay
		for (new s = 0; s < sizeof SETTINGS; s++)
			if (SETTINGS[s][SD_Scope] == SC_GLOBAL && (SETTINGS[s][SD_Cat] == CAT_BOT || SETTINGS[s][SD_Cat] == CAT_FUN))
				g_SavedHas[s] = false
		write_saved(SC_GLOBAL)
		// the roster isn't in base.cfg (a bot style picks its own): back to the game's own
		set_cvar_string("bot_profile_db", "BotProfile.db")
		apply_all(false)
		// difficulty only reaches bots added from now on
		respawn_bots()
		gm_print(0, "GM_CAREER_RESET")
	}
	else
		server_cmd("sv_restart 1")
}

// addt | addct | kick | kill | count (with n)
do_bots(const action[], n)
{
	end_bot_ramp()
	if (equal(action, "addt"))       server_cmd("bot_add_t")
	else if (equal(action, "addct")) server_cmd("bot_add_ct")
	else if (equal(action, "kick"))  server_cmd("bot_kick")
	else if (equal(action, "kill"))  server_cmd("bot_kill")
	else if (equal(action, "count")) server_cmd("bot_quota %d", clamp(n, 0, MaxClients - 1))
	set_task(1.0, "task_save_quota")
}

// Sets a setting, saves it, and applies whatever goes with it.
do_set(id, s, const rawval[])
{
	if (!g_ApplyingPreset && g_LastPreset[0] && SETTINGS[s][SD_Scope] != SC_NONE)
	{
		g_LastPreset[0] = 0
		write_data_line("lastpreset.txt", "")
	}
	new cvar[32], val[40]
	copy(cvar, charsmax(cvar), SETTINGS[s][SD_Cvar])
	copy(val, charsmax(val), rawval)
	// a roster file that isn't installed: bots wouldn't load at all
	if (equal(cvar, "bot_profile_db") && !file_exists(val, true))
		copy(val, charsmax(val), "BotProfile.db")
	set_setting(s, val)

	// while the bots learn the map the timer stays at 0: the new limit starts when they're done
	if (g_LearnGuard && equal(cvar, "mp_timelimit"))
	{
		g_LearnTimelimit = str_to_float(val)
		set_cvar_float("mp_timelimit", 0.0)
		gm_print(id, "GM_TIMELIMIT_SAVED")
		return
	}
	if (equal(cvar, "gm_weapons"))
	{
		apply_weapons()
		// keep the bot weapon choice that the preset picked
		new bw[4]
		get_pcvar_string(g_pBotWeapons, bw, charsmax(bw))
		set_setting(find_setting("gm_bot_weapons"), bw)
		gm_print(0, "GM_WEAPONS_NEXT_SPAWN")
	}
	else if (equal(cvar, "gm_bot_weapons"))
		apply_bot_weapons()
	else if (equal(cvar, "gm_gg_order"))
	{
		apply_gg_order(true)
		gm_print(0, "GM_GG_ORDER")
	}
	else if (equal(cvar, "gm_zp_specials"))
		apply_zp_specials()
	else if (equal(cvar, "gm_nobomb"))
	{
		apply_nobomb()
		if (get_pcvar_num(g_pNoBomb))
			strip_c4_all()
		gm_print(0, get_pcvar_num(g_pNoBomb) ? "GM_BOMB_OFF" : "GM_BOMB_ON")
	}
	else if (equal(cvar, "mp_weapons_allow_map_placed") || equal(cvar, "mp_round_infinite") || equal(cvar, "mp_free_armor"))
		gm_print_setting(id, "GM_SET_NEXT_ROUND", s)
	else if (equal(cvar, "gg_block_objectives"))
		gm_print_setting(0, "GM_SET_NEXT_ROUND", s)
	else if (equal(cvar, "zp_", 3) || equal(cvar, "gg_dm_spawn_random") || equal(cvar, "gmdm_guns"))
		gm_print_setting(id, "GM_SET_NEXT_SPAWN", s)
	else if (equal(cvar, "mp_forcecamera"))
		sync_chasecam()
	else if (equal(cvar, "gm_ze_buy_armor") || equal(cvar, "lst_", 4))
		sync_mode_cvars()
	else if (equal(cvar, "bot_difficulty"))
		respawn_bots()
	else if (equal(cvar, "bot_profile_db"))
	{
		gm_print(id, "GM_ROSTER_NEXT_MAP")
		// (with friends invited: the new roster with their blocks in front)
		apply_botstyle()
	}
	else if (equal(cvar, "gm_botstyle"))
	{
		apply_ls_cvars()
		if (get_cvar_num("gm_botstyle"))
			apply_botstyle()
		else
		{
			// back to the roster picked in the menu
			new r = find_setting("bot_profile_db")
			set_cvar_string("bot_profile_db", g_SavedHas[r] ? g_SavedVal[r] : "BotProfile.db")
			// (with friends invited: that roster with their blocks in front)
			apply_botstyle()
		}
		gm_print(0, "GM_BOTSTYLE_CHANGED")
	}
	else if (equal(cvar, "mp_", 3))
		gm_print_setting(id, "GM_SET_RESTART_ROUND", s)
}

public task_reshow_bots(id)
{
	if (is_user_connected(id))
		show_settings(id, CAT_BOT, 0)
}

// Bot difficulty only applies to newly added bots, so re-add the current ones.
respawn_bots()
{
	end_bot_ramp()
	new q = get_cvar_num("bot_quota")
	if (q <= 0)
		return
	server_cmd("bot_kick")
	set_task(0.5, "task_requota", q)
	gm_print(0, "GM_BOTS_READDING")
}

public task_requota(q)
{
	server_cmd("bot_quota %d", q)
	set_task(1.0, "task_save_quota")
}

show_botcount(id)
{
	new menu = gm_menu(fmt("%L", id, "GM_BOTCOUNT_TITLE"), "botcount_handler")
	new info[4], limit = MaxClients - 1
	for (new i = 0; i < sizeof BOT_COUNTS; i++)
	{
		if (BOT_COUNTS[i] > limit)
			break
		num_to_str(BOT_COUNTS[i], info, charsmax(info))
		menu_additem(menu, BOT_COUNTS[i] ? info : fmt("%L", id, "GM_BOTCOUNT_NONE"), info)
	}
	if (BOT_COUNTS[sizeof BOT_COUNTS - 1] > limit)
	{
		num_to_str(limit, info, charsmax(info))
		menu_additem(menu, fmt("%L", id, "GM_BOTCOUNT_FULL", limit), info)
	}
	menu_nav(menu, id)
	menu_display(id, menu)
}

public botcount_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_settings(id, CAT_BOT, 0)
		return PLUGIN_HANDLED
	}
	new info[4]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)

	end_bot_ramp()
	server_cmd("bot_quota %s", info)
	set_task(1.0, "task_save_quota")
	set_task(1.2, "task_reshow_bots", id)
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Player tools
// ---------------------------------------------------------------------------

show_players(id)
{
	new menu = gm_menu(fmt("%L", id, "GM_PLAYERS_TITLE"), "players_handler")
	new name[32], text[96], info[8]
	new players[32], num
	get_players(players, num)

	get_user_name(id, name, charsmax(name))
	menu_additem(menu, fmt("%L", id, "GM_PLAYERS_ME", name), fmt("%d", id))
	menu_additem(menu, fmt("%L", id, "GM_PLAYERS_ALL_RESPAWN"), "all:respawn")
	menu_additem(menu, fmt("%L", id, "GM_PLAYERS_ALL_HEAL"), "all:heal")
	for (new i = 0; i < num; i++)
	{
		new p = players[i]
		if (p == id)
			continue
		get_user_name(p, name, charsmax(name))
		new CsTeams:team = cs_get_user_team(p)
		new tags[64]
		formatex(tags, charsmax(tags), "%L", id, team == CS_TEAM_T ? "GM_TEAM_T_SHORT" : (team == CS_TEAM_CT ? "GM_TEAM_CT_SHORT" : "GM_TEAM_SPEC_SHORT"))
		if (is_user_bot(p))
			format(tags, charsmax(tags), "%s%L", tags, id, "GM_PLAYERS_TAG_BOT")
		if (!is_user_alive(p))
			format(tags, charsmax(tags), "%s%L", tags, id, "GM_PLAYERS_TAG_DEAD")
		formatex(text, charsmax(text), "%s \d(%s)", name, tags)
		num_to_str(p, info, charsmax(info))
		menu_additem(menu, text, info)
	}
	menu_nav(menu, id)
	menu_display(id, menu)
}

public players_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_main(id)
		return PLUGIN_HANDLED
	}
	new info[16]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)

	if (equal(info, "all:", 4))
	{
		new players[32], num
		get_players(players, num)
		for (new i = 0; i < num; i++)
		{
			new p = players[i]
			if (equal(info, "all:respawn"))
			{
				if (!is_user_alive(p) && (cs_get_user_team(p) == CS_TEAM_T || cs_get_user_team(p) == CS_TEAM_CT))
					ExecuteHamB(Ham_CS_RoundRespawn, p)
			}
			else if (is_user_alive(p))
			{
				set_user_health(p, 100)
				cs_set_user_armor(p, 100, CS_ARMOR_VESTHELM)
			}
		}
		show_players(id)
		return PLUGIN_HANDLED
	}

	new p = str_to_num(info)
	if (!is_user_connected(p))
	{
		show_players(id)
		return PLUGIN_HANDLED
	}
	g_Target[id] = p
	show_player_actions(id)
	return PLUGIN_HANDLED
}

show_player_actions(id)
{
	new p = g_Target[id]
	if (!is_user_connected(p))
	{
		show_players(id)
		return
	}
	new name[32], title[96]
	get_user_name(p, name, charsmax(name))
	formatex(title, charsmax(title), "%L", id, "GM_PACT_TITLE", name, is_user_alive(p) ? get_user_health(p) : 0, cs_get_user_money(p))
	new menu = gm_menu(title, "pactions_handler")

	menu_additem(menu, fmt("%L", id, "GM_PACT_GOD", lang_onoff(id, g_God[p])), "god")
	menu_additem(menu, fmt("%L", id, "GM_PACT_NOCLIP", lang_onoff(id, g_Noclip[p])), "noclip")
	menu_additem(menu, fmt("%L", id, "GM_PACT_GIVE"), "give")
	menu_additem(menu, fmt("%L", id, "GM_PACT_HEAL"), "heal")
	menu_additem(menu, fmt("%L", id, "GM_PACT_MONEY"), "money")
	menu_additem(menu, is_user_alive(p) ? fmt("%L", id, "GM_PACT_RESPAWN") : fmt("%L", id, "GM_PACT_RESPAWN_DEAD"), "respawn")
	menu_additem(menu, fmt("%L", id, "GM_PACT_TEAM"), "team")
	if (p != id)
	{
		menu_additem(menu, fmt("%L", id, "GM_PACT_BRING"), "bring")
		menu_additem(menu, fmt("%L", id, "GM_PACT_GOTO"), "goto")
		menu_additem(menu, (pev(p, pev_flags) & FL_FROZEN) ? fmt("%L", id, "GM_PACT_UNFREEZE") : fmt("%L", id, "GM_PACT_FREEZE"), "freeze")
		menu_additem(menu, fmt("%L", id, "GM_PACT_SLAP"), "slap")
		menu_additem(menu, fmt("%L", id, "GM_PACT_SLAY"), "slay")
		menu_additem(menu, fmt("%L", id, "GM_PACT_KICK"), "kick")
	}
	menu_nav(menu, id)
	menu_display(id, menu)
}

public pactions_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_players(id)
		return PLUGIN_HANDLED
	}
	new info[16]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)

	new p = g_Target[id]
	if (!is_user_connected(p))
	{
		show_players(id)
		return PLUGIN_HANDLED
	}
	if (equal(info, "give"))
	{
		show_give(id)
		return PLUGIN_HANDLED
	}
	do_player(id, p, info)
	if (equal(info, "kick"))
		set_task(0.3, "task_reshow_players", id)
	else
		show_player_actions(id)
	return PLUGIN_HANDLED
}

// actor is the player "bring"/"goto" are relative to.
do_player(actor, p, const action[], const arg[] = "")
{
	new bool:alive = bool:is_user_alive(p)

	if (equal(action, "god"))
	{
		g_God[p] = !g_God[p]
		if (alive) set_user_godmode(p, g_God[p])
	}
	else if (equal(action, "noclip"))
	{
		g_Noclip[p] = !g_Noclip[p]
		if (alive) set_user_noclip(p, g_Noclip[p])
	}
	else if (equal(action, "give") && alive && arg[0])
		give_full(p, arg)
	else if (equal(action, "heal") && alive)
	{
		set_user_health(p, 100)
		cs_set_user_armor(p, 100, CS_ARMOR_VESTHELM)
	}
	else if (equal(action, "money"))
		cs_set_user_money(p, 16000)
	else if (equal(action, "respawn"))
	{
		if (cs_get_user_team(p) == CS_TEAM_T || cs_get_user_team(p) == CS_TEAM_CT)
			ExecuteHamB(Ham_CS_RoundRespawn, p)
	}
	else if (equal(action, "team"))
	{
		new CsTeams:team = cs_get_user_team(p)
		cs_set_user_team(p, team == CS_TEAM_T ? CS_TEAM_CT : CS_TEAM_T)
		if (alive)
			ExecuteHamB(Ham_CS_RoundRespawn, p)
	}
	else if (equal(action, "bring") && alive && is_user_connected(actor) && actor != p)
	{
		new origin[3]
		get_user_origin(actor, origin, 3)
		origin[2] += 40
		set_user_origin(p, origin)
	}
	else if (equal(action, "goto") && alive && is_user_alive(actor) && actor != p)
	{
		new origin[3]
		get_user_origin(p, origin)
		origin[2] += 80
		set_user_origin(actor, origin)
	}
	else if (equal(action, "freeze") && alive)
	{
		new flags = pev(p, pev_flags)
		set_pev(p, pev_flags, (flags & FL_FROZEN) ? (flags & ~FL_FROZEN) : (flags | FL_FROZEN))
	}
	else if (equal(action, "slap") && alive)
		user_slap(p, 0)
	else if (equal(action, "slay") && alive)
		user_kill(p)
	else if (equal(action, "kick"))
		server_cmd("kick #%d", get_user_userid(p))
}

public task_reshow_players(id)
{
	if (is_user_connected(id))
		show_players(id)
}

show_give(id)
{
	new menu = gm_menu(fmt("%L", id, "GM_GIVE_TITLE"), "give_handler")
	for (new i = 0; i < sizeof GIVE_WEAPONS; i++)
		menu_additem(menu, fmt("%L", id, GIVE_WEAPONS[i][1]), GIVE_WEAPONS[i][0])
	menu_nav(menu, id)
	menu_display(id, menu)
}

public give_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_player_actions(id)
		return PLUGIN_HANDLED
	}
	new weapon[24]
	get_info(menu, item, weapon, charsmax(weapon))
	menu_destroy(menu)

	new p = g_Target[id]
	if (is_user_alive(p))
		give_full(p, weapon)
	show_give(id)
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Add-ons menu
// ---------------------------------------------------------------------------

show_addons(id, page)
{
	new menu = gm_menu(fmt("%L", id, "GM_ADDONS_TITLE"), "addons_handler")
	new text[192], info[4], name[64], desc[128]

	if (addons_pending())
		menu_additem(menu, fmt("%L", id, "GM_ADDONS_RESTART"), "r")

	for (new i = 0; i < g_AddonCount; i++)
	{
		new bool:changed = g_AddonOn[i] != g_AddonLoaded[i]
		ls_cfg_text(id, "GM_ADDON_NAME_", g_AddonId[i], g_AddonName[i], name, charsmax(name))
		ls_cfg_text(id, "GM_ADDON_DESC_", g_AddonId[i], g_AddonDesc[i], desc, charsmax(desc))
		formatex(text, charsmax(text), "%s: %s%L%s%s%s", name, changed ? "\r" : (g_AddonOn[i] ? "\y" : "\d"), id, g_AddonOn[i] ? "GM_ON" : "GM_OFF",
			changed ? "*" : "", desc[0] ? " \d- " : "", desc)
		num_to_str(i, info, charsmax(info))
		menu_additem(menu, text, info)
	}
	menu_nav(menu, id)
	menu_display(id, menu, page)
}

public addons_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_main(id)
		return PLUGIN_HANDLED
	}
	new info[4]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)

	if (info[0] == 'r')
	{
		new map[32]
		get_mapname(map, charsmax(map))
		gm_print(0, "GM_ADDONS_RESTARTING")
		set_task(1.5, "task_changelevel", 0, map, sizeof map)
		return PLUGIN_HANDLED
	}

	new i = str_to_num(info)
	if (g_AddonLoaded[i] && g_AddonOn[i] && addon_has_options(i))
	{
		show_addon_options(id, i)
		return PLUGIN_HANDLED
	}
	g_AddonOn[i] = !g_AddonOn[i]
	write_addons()
	show_addons(id, item / 7)
	return PLUGIN_HANDLED
}

show_addon_options(id, a, page = 0)
{
	new title[96], info[16], text[128], label[48]
	new cvar[32], name[32], values[96], labels[128], cur[64]
	ls_cfg_text(id, "GM_ADDON_NAME_", g_AddonId[a], g_AddonName[a], text, charsmax(text))
	formatex(title, charsmax(title), "\y%s", text)
	new menu = gm_menu(title, "addon_opt_handler")

	for (new n = 0; read_addon_setting(a, n, cvar, charsmax(cvar), name, charsmax(name), values, charsmax(values), labels, charsmax(labels)); n++)
	{
		if (!get_cvar_pointer(cvar))
			continue
		get_cvar_string(cvar, cur, charsmax(cur))
		value_label(values, labels, cur, label, charsmax(label))
		formatex(text, charsmax(text), "%s: \y%s", name, label)
		formatex(info, charsmax(info), "s %d %d", a, n)
		menu_additem(menu, text, info)
	}
	if (g_AddonCmd[a][0])
	{
		formatex(info, charsmax(info), "o %d", a)
		menu_additem(menu, fmt("%L", id, "GM_ADDON_MORE"), info)
	}
	formatex(info, charsmax(info), "t %d", a)
	menu_additem(menu, fmt("%L", id, "GM_ADDON_TURN_OFF"), info)
	menu_nav(menu, id)
	menu_display(id, menu, page)
}

public addon_opt_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_addons(id, 0)
		return PLUGIN_HANDLED
	}
	new info[16]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)

	new kind[2], sa[4], sn[4]
	parse(info, kind, charsmax(kind), sa, charsmax(sa), sn, charsmax(sn))
	new a = str_to_num(sa)

	if (kind[0] == 'o')
		client_cmd(id, g_AddonCmd[a])
	else if (kind[0] == 't')
	{
		g_AddonOn[a] = false
		write_addons()
		show_addons(id, 0)
	}
	else
	{
		new cvar[32], name[32], values[96], labels[128], cur[64], val[64]
		if (read_addon_setting(a, str_to_num(sn), cvar, charsmax(cvar), name, charsmax(name), values, charsmax(values), labels, charsmax(labels)))
		{
			get_cvar_string(cvar, cur, charsmax(cur))
			next_value(values, cur, val, charsmax(val))
			set_cvar_string(cvar, val)
			save_addon_settings(a)
		}
		show_addon_options(id, a, item / 7)
	}
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Admin tools: shortcuts to every AMX Mod X menu
// ---------------------------------------------------------------------------

show_admin(id, page)
{
	new menu = gm_menu(fmt("%L", id, "GM_ADMIN_TITLE"), "admin_handler")
	menu_additem(menu, fmt("%L", id, "GM_ADMIN_HELP"), "help")
	for (new i = 0; i < sizeof ADMIN_MENUS; i++)
		menu_additem(menu, fmt("%L", id, ADMIN_MENUS[i][1]), ADMIN_MENUS[i][0])
	menu_nav(menu, id)
	menu_display(id, menu, page)
}

public admin_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_main(id)
		return PLUGIN_HANDLED
	}
	new cmd[32]
	get_info(menu, item, cmd, charsmax(cmd))
	menu_destroy(menu)
	if (equal(cmd, "help"))
		show_help_menu(id)
	else
		client_cmd(id, cmd)
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Control panel API. The companion web app sends these over RCON.
// gm_status writes data/gamemodes/status.json (one JSON object per line);
// RCON output is too lossy for large replies, so the panel reads the file.
// ---------------------------------------------------------------------------

// safe mode's note for the app (JSON-escaped), "" when there's none
safe_note()
{
	static note[192], esc[256]
	read_data_line("safemode.txt", note, charsmax(note))
	json_escape(note, esc, charsmax(esc))
	return esc
}

json_escape(const src[], out[], len)
{
	new j
	for (new i = 0; src[i] && j < len - 2; i++)
	{
		new c = src[i]
		if (c == '"' || c == '\')
		{
			out[j++] = '\'
			out[j++] = c
		}
		else if (c >= 32)
			out[j++] = c
	}
	out[j] = 0
}

// The listen-server host (first human), used as "me" for bring/goto.
// A dedicated server has no host: the first human there is just a stranger.
host_player()
{
	if (is_dedicated_server())
		return 0
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_bot(p) && !is_user_hltv(p))
			return p
	return 0
}

// Every other panel command can change what the status says: the next one is written fresh.
status_stale()
{
	g_StatusAt = -10.0
}

public srv_status()
{
	// polled from more than one place: a file this fresh answers for it
	new Float:now = get_gametime()
	if (now >= g_StatusAt && now - g_StatusAt < 1.0)
	{
		server_print("GM status written")
		return PLUGIN_HANDLED
	}
	check_addon_settings()

	new map[32], esc[128], esc2[128], esc3[1024], cur[40]
	get_mapname(map, charsmax(map))

	new plabel[48], pesc[96]
	get_preset_label(plabel, charsmax(plabel))
	json_escape(plabel, pesc, charsmax(pesc))

	new f = fopen(fmt("%s/status.json", g_DataDir), "wt")
	if (!f)
		return PLUGIN_HANDLED

	fprintf(f, "{^"t^":^"state^",^"learn^":%d,^"learnstep^":^"%s^",^"mode^":^"%s^",^"map^":^"%s^",^"nav^":%d,^"career^":%d,^"navbatch^":%d,^"navleft^":%d,^"bots^":%d,^"quota^":%d,^"humans^":%d,^"maxplayers^":%d,^"timeleft^":%d,^"presets^":%d,^"addons_pending^":%d,^"version^":^"%s^",^"crashmap^":^"%s^",^"preset^":^"%s^",^"peaceful^":%d,^"paused^":%d,^"recording^":%d,^"timelimit^":%d,^"rounds_t^":%d,^"rounds_ct^":%d,^"nextmap^":^"%s^",^"safemode^":^"%s^",^"lsc^":%d}^n",
		g_LearnPct, g_LearnStep, g_ModeId[g_Cur], map, has_nav(map), g_Career, navbatch_active(), navbatch_active() ? navqueue_count() : 0,
		get_playersnum_ex(GetPlayers_ExcludeHuman), bot_quota_target(), get_playersnum_ex(GetPlayers_ExcludeBots), MaxClients,
		get_timeleft(), presets_enabled(), addons_pending(), VERSION, g_CrashMap, pesc, get_cvar_num("bot_zombie"), g_Paused, g_Recording, get_cvar_num("mp_timelimit"), g_RoundsT, g_RoundsCT, next_map_name(), safe_note(),
		// (a Career night is on: gm_scrim says so; the app locks Play's controls)
		get_cvar_pointer("gm_scrim_career") ? get_cvar_num("gm_scrim_career") : 0)

	for (new i = 0; i < g_ModeCount; i++)
	{
		json_escape(g_ModeName[i], esc, charsmax(esc))
		json_escape(g_ModeDesc[i], esc2, charsmax(esc2))
		fprintf(f, "{^"t^":^"mode^",^"id^":^"%s^",^"name^":^"%s^",^"desc^":^"%s^",^"flags^":^"%s^",^"options^":%d,^"group^":^"%s^"}^n",
			g_ModeId[i], esc, esc2, g_ModeFlags[i], g_ModeCmd[i][0] != 0, LS_GROUP_ID[g_ModeGroup[i]])
	}

	new svals[256], slabels[640]
	for (new s = 0; s < sizeof SETTINGS; s++)
	{
		if (SETTINGS[s][SD_Cat] == CAT_HIDDEN)
			continue
		get_cvar_string(SETTINGS[s][SD_Cvar], cur, charsmax(cur))
		json_escape(cur, esc, charsmax(esc))
		setting_choices(s, svals, charsmax(svals), slabels, charsmax(slabels))
		json_escape(slabels, esc3, charsmax(esc3))
		fprintf(f, "{^"t^":^"setting^",^"cvar^":^"%s^",^"name^":^"%s^",^"cat^":%d,^"scope^":%d,^"value^":^"%s^",^"values^":^"%s^",^"labels^":^"%s^",^"visible^":%d}^n",
			SETTINGS[s][SD_Cvar], SETTINGS[s][SD_Name], SETTINGS[s][SD_Cat], SETTINGS[s][SD_Scope], esc,
			svals, esc3, setting_visible(s, SETTINGS[s][SD_Cat]))
	}

	new cvar[32], name[32], values[96], labels[128]
	for (new a = 0; a < g_AddonCount; a++)
	{
		json_escape(g_AddonName[a], esc, charsmax(esc))
		json_escape(g_AddonDesc[a], esc2, charsmax(esc2))
		fprintf(f, "{^"t^":^"addon^",^"id^":^"%s^",^"name^":^"%s^",^"desc^":^"%s^",^"on^":%d,^"loaded^":%d}^n",
			g_AddonId[a], esc, esc2, g_AddonOn[a], g_AddonLoaded[a])
		if (!g_AddonLoaded[a])
			continue
		for (new n = 0; read_addon_setting(a, n, cvar, charsmax(cvar), name, charsmax(name), values, charsmax(values), labels, charsmax(labels)); n++)
		{
			if (!get_cvar_pointer(cvar))
				continue
			get_cvar_string(cvar, cur, charsmax(cur))
			json_escape(cur, esc, charsmax(esc))
			json_escape(labels, esc3, charsmax(esc3))
			fprintf(f, "{^"t^":^"addonset^",^"addon^":^"%s^",^"cvar^":^"%s^",^"name^":^"%s^",^"value^":^"%s^",^"values^":^"%s^",^"labels^":^"%s^"}^n",
				g_AddonId[a], cvar, name, esc, values, esc3)
		}
	}

	new pname[32], team[8], auth[40], authesc[80]
	// Jailbreak's warden (gm_jail), marked on the app's Players page
	new wuid = get_cvar_pointer("jb_warden_uid") ? get_cvar_num("jb_warden_uid") : 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_hltv(p))
			continue
		get_user_name(p, pname, charsmax(pname))
		json_escape(pname, esc, charsmax(esc))
		get_user_authid(p, auth, charsmax(auth))
		json_escape(auth, authesc, charsmax(authesc))
		switch (cs_get_user_team(p))
		{
			case CS_TEAM_T:  copy(team, charsmax(team), "T")
			case CS_TEAM_CT: copy(team, charsmax(team), "CT")
			default:         copy(team, charsmax(team), "SPEC")
		}
		new bool:alive = bool:is_user_alive(p)
		fprintf(f, "{^"t^":^"player^",^"uid^":%d,^"name^":^"%s^",^"team^":^"%s^",^"bot^":%d,^"alive^":%d,^"hp^":%d,^"armor^":%d,^"money^":%d,^"frags^":%d,^"deaths^":%d,^"god^":%d,^"noclip^":%d,^"frozen^":%d,^"host^":%d,^"warden^":%d,^"steamid^":^"%s^"}^n",
			get_user_userid(p), esc, team, is_user_bot(p), alive, alive ? get_user_health(p) : 0, alive ? get_user_armor(p) : 0,
			cs_get_user_money(p), get_user_frags(p), cs_get_user_deaths(p), g_God[p], g_Noclip[p],
			(pev(p, pev_flags) & FL_FROZEN) != 0, p == host_player(), wuid && get_user_userid(p) == wuid, authesc)
	}
	write_preset_status(f)
	write_event_status(f)
	new host = host_player()
	fprintf(f, "{^"t^":^"me^",^"uid^":%d,^"haspos^":%d}^n", host ? get_user_userid(host) : 0, (host && g_HasPos[host]) ? 1 : 0)
	fprintf(f, "{^"t^":^"end^"}^n")
	fclose(f)
	g_StatusAt = get_gametime()
	server_print("GM status written")
	return PLUGIN_HANDLED
}

bool:career_blocked()
{
	if (!g_Career)
		return false
	server_print("[Game Mode] Not available during a Tour of Duty match.")
	return true
}

// gm_mode <id> [map]
public srv_mode()
{
	status_stale()
	if (career_blocked())
		return PLUGIN_HANDLED
	new id[32], map[32]
	read_argv(1, id, charsmax(id))
	read_argv(2, map, charsmax(map))
	new mode = find_mode(id)
	if (mode < 0 || (g_CurGone && mode == g_Cur))
	{
		server_print("[Game Mode] Unknown mode: %s", id)
		return PLUGIN_HANDLED
	}
	if (!map[0])
		get_mapname(map, charsmax(map))
	if (!is_map_valid(map))
	{
		server_print("[Game Mode] Unknown map: %s", map)
		return PLUGIN_HANDLED
	}
	do_go(mode, map)
	return PLUGIN_HANDLED
}

// gm_map <map>  (keeps the mode; map presets may apply)
public srv_map()
{
	status_stale()
	if (career_blocked())
		return PLUGIN_HANDLED
	new map[32]
	read_argv(1, map, charsmax(map))
	if (!is_map_valid(map))
	{
		server_print("[Game Mode] Unknown map: %s", map)
		return PLUGIN_HANDLED
	}
	do_go(-1, map)
	return PLUGIN_HANDLED
}

// gm_set <cvar> <value>  (only settings the menu knows about)
public srv_set()
{
	status_stale()
	new cvar[32], val[40]
	read_argv(1, cvar, charsmax(cvar))
	read_argv(2, val, charsmax(val))
	new s = find_setting(cvar)
	if (s == -1 || SETTINGS[s][SD_Cat] == CAT_HIDDEN && !equal(cvar, "gm_mappresets"))
	{
		server_print("[Game Mode] Unknown setting: %s", cvar)
		return PLUGIN_HANDLED
	}
	if (SETTINGS[s][SD_Scope] != SC_GLOBAL && career_blocked())
		return PLUGIN_HANDLED
	do_set(0, s, val)
	server_print("[Game Mode] %s = %s", cvar, val)
	return PLUGIN_HANDLED
}

find_addon(const id[])
{
	for (new a = 0; a < g_AddonCount; a++)
		if (equali(g_AddonId[a], id))
			return a
	return -1
}

// gm_addon <id> <0|1>
public srv_addon()
{
	status_stale()
	new id[32], val[4]
	read_argv(1, id, charsmax(id))
	read_argv(2, val, charsmax(val))
	new a = find_addon(id)
	if (a == -1)
	{
		server_print("[Game Mode] Unknown add-on: %s", id)
		return PLUGIN_HANDLED
	}
	g_AddonOn[a] = str_to_num(val) != 0
	write_addons()
	server_print("[Game Mode] Add-on %s %s (restart the map to apply)", id, g_AddonOn[a] ? "on" : "off")
	return PLUGIN_HANDLED
}

// gm_addonset <addon> <cvar> <value>
public srv_addonset()
{
	status_stale()
	new id[32], cvar[32], val[64], name[32], values[96], labels[128], c[32]
	read_argv(1, id, charsmax(id))
	read_argv(2, cvar, charsmax(cvar))
	read_argv(3, val, charsmax(val))
	new a = find_addon(id)
	if (a == -1)
		return PLUGIN_HANDLED
	for (new n = 0; read_addon_setting(a, n, c, charsmax(c), name, charsmax(name), values, charsmax(values), labels, charsmax(labels)); n++)
	{
		if (equali(c, cvar) && get_cvar_pointer(cvar))
		{
			set_cvar_string(cvar, val)
			save_addon_settings(a)
			server_print("[Game Mode] %s = %s", cvar, val)
			break
		}
	}
	return PLUGIN_HANDLED
}

public srv_restartmap()
{
	status_stale()
	new map[32]
	get_mapname(map, charsmax(map))
	gm_print(0, "GM_RESTARTING_MAP")
	set_task(1.0, "task_changelevel", 0, map, sizeof map)
	return PLUGIN_HANDLED
}

// gm_pause: toggles the engine's pause. On a listen server the console's
// command is sent on by the host player, so everything freezes, bots included.
// Plugin tasks don't run while paused, which is why pausable stays on until
// task_pause_check runs again after play resumes.
public srv_pause()
{
	status_stale()
	// the server console can't pause a dedicated server, a player has to send it
	new p
	if (is_dedicated_server())
	{
		for (p = 1; p <= MaxClients; p++)
			if (is_user_connected(p) && !is_user_bot(p) && !is_user_hltv(p))
				break
		if (p > MaxClients)
		{
			server_print("GM pause unavailable")
			return PLUGIN_HANDLED
		}
	}
	set_cvar_num("pausable", 1)
	// setpause/unpause don't toggle, so a lost command can't leave us out of step
	if (p)
		client_cmd(p, g_Paused ? "unpause" : "setpause")
	else
		server_cmd(g_Paused ? "unpause" : "setpause")
	g_Paused = !g_Paused
	// tasks freeze while paused: this runs on time only if no pause happened,
	// otherwise right after the unpause
	remove_task(TASK_PAUSE)
	set_task(0.5, "task_pause_check", TASK_PAUSE)
	server_print("GM %s", g_Paused ? "paused" : "resumed")
	return PLUGIN_HANDLED
}

// Play is running, so we're not paused; switch pausable off again so clients
// can't pause from their console.
public task_pause_check()
{
	g_Paused = false
	set_cvar_num("pausable", 0)
}

// gm_do <addtime|endround|money|heal|votemap|demo>: one-click actions for the host
public srv_do()
{
	status_stale()
	if (career_blocked())
		return PLUGIN_HANDLED
	new arg[16]
	read_argv(1, arg, charsmax(arg))
	new host = host_player()
	if (equal(arg, "addtime"))
	{
		new Float:t = get_cvar_float("mp_timelimit")
		if (t <= 0.0)
			gm_print(0, "GM_NO_TIMELIMIT")
		else
		{
			set_cvar_float("mp_timelimit", t + 10.0)
			gm_print(0, "GM_ADDED_TIME")
		}
	}
	else if (equal(arg, "endround"))
	{
		if (get_cvar_pointer("mp_give_player_c4"))   // ReGameDLL's endround command
			server_cmd("endround")
		else
			server_cmd("sv_restartround 1")
	}
	else if (equal(arg, "money") && host)
	{
		cs_set_user_money(host, max(get_cvar_num("mp_maxmoney"), 16000))
		gm_print(host, "GM_MONEY_TOPPED")
	}
	else if (equal(arg, "votemap") && host)
	{
		// (the overlay's map Vote: the same map vote menu as F4's, on the host's screen)
		client_cmd(host, "amx_votemapmenu")
	}
	else if (equal(arg, "heal") && host && is_user_alive(host))
	{
		set_user_health(host, max(get_user_health(host), 100))
		cs_set_user_armor(host, 100, CS_ARMOR_VESTHELM)
		gm_print(host, "GM_HEALED")
	}
	else if (equal(arg, "demo"))
	{
		// on a listen server the console's record/stop act on the host's game; a dedicated
		// server has no game of its own to record (HLTV records those)
		if (is_dedicated_server())
		{
			gm_print(0, "GM_DEMO_DEDICATED")
			return PLUGIN_HANDLED
		}
		new mod[16]
		get_modname(mod, charsmax(mod))
		if (g_Recording)
		{
			server_cmd("stop")
			gm_print(0, "GM_DEMO_SAVED", mod, g_DemoName)
		}
		else
		{
			new map[32]
			get_mapname(map, charsmax(map))
			get_time(fmt("%s_%%Y%%m%%d_%%H%%M", map), g_DemoName, charsmax(g_DemoName))
			server_cmd("record ^"%s^"", g_DemoName)
			gm_print(0, "GM_DEMO_RECORDING", g_DemoName)
		}
		g_Recording = !g_Recording
	}
	return PLUGIN_HANDLED
}

// gm_announce <text>: message in the middle of everyone's screen
public srv_announce()
{
	status_stale()
	new text[128]
	read_args(text, charsmax(text))
	remove_quotes(text)
	trim(text)
	if (!text[0])
		return PLUGIN_HANDLED
	// (a Career night's top lines make room first: ls_hudplan.inc)
	feel_ask("feel_host_line")
	set_hudmessage(255, 220, 80, -1.0, 0.3, 0, 0.0, 6.0, 0.3, 0.5, -1)
	show_hudmessage(0, "%s", text)
	client_print(0, print_chat, "[%L] %s", LANG_PLAYER, "GM_HOST", text)
	return PLUGIN_HANDLED
}

// gm_team <swap|t|ct|spec>: swap everyone's team, or move the host
public srv_team()
{
	status_stale()
	if (career_blocked())
		return PLUGIN_HANDLED
	new arg[8]
	read_argv(1, arg, charsmax(arg))
	if (equal(arg, "swap"))
	{
		for (new p = 1; p <= MaxClients; p++)
		{
			if (!is_user_connected(p))
				continue
			new CsTeams:t = cs_get_user_team(p)
			if (t == CS_TEAM_T)
				cs_set_user_team(p, CS_TEAM_CT)
			else if (t == CS_TEAM_CT)
				cs_set_user_team(p, CS_TEAM_T)
		}
		// bots would otherwise rejoin their old side (saved, so the menu and the app show it)
		new bj[8]
		get_cvar_string("bot_join_team", bj, charsmax(bj))
		if (!equali(bj, "any"))
			set_setting(find_setting("bot_join_team"), "any")
		server_cmd("sv_restart 1")
		gm_print(0, "GM_TEAMS_SWAPPED")
		return PLUGIN_HANDLED
	}
	new host = host_player()
	if (!host)
		return PLUGIN_HANDLED
	if (equal(arg, "spec"))
	{
		set_cvar_num("allow_spectators", 1)
		engclient_cmd(host, "jointeam", "6")
		gm_print(host, "GM_SPECTATING")
	}
	else if (equal(arg, "t") || equal(arg, "ct"))
	{
		new CsTeams:team = equal(arg, "t") ? CS_TEAM_T : CS_TEAM_CT
		if (cs_get_user_team(host) != team)
		{
			if (is_user_alive(host))
				user_silentkill(host)
			cs_set_user_team(host, team)
		}
		ExecuteHamB(Ham_CS_RoundRespawn, host)
		gm_print(host, team == CS_TEAM_T ? "GM_NOW_T" : "GM_NOW_CT")
	}
	return PLUGIN_HANDLED
}

// gm_bots <addt|addct|kick|kill|count> [n]
public srv_bots()
{
	status_stale()
	if (career_blocked())
		return PLUGIN_HANDLED
	new action[16]
	read_argv(1, action, charsmax(action))
	do_bots(action, read_argv_int(2))
	return PLUGIN_HANDLED
}

// gm_match <restart|reset|resetshared>
public srv_match()
{
	status_stale()
	if (career_blocked())
		return PLUGIN_HANDLED
	new action[16]
	read_argv(1, action, charsmax(action))
	do_match(action)
	return PLUGIN_HANDLED
}

// gm_player <userid|all> <action> [weapon]
public srv_player()
{
	status_stale()
	new target[16], action[16], arg[32]
	read_argv(1, target, charsmax(target))
	read_argv(2, action, charsmax(action))
	read_argv(3, arg, charsmax(arg))
	new host = host_player()

	if (equal(target, "all"))
	{
		for (new p = 1; p <= MaxClients; p++)
		{
			if (!is_user_connected(p))
				continue
			if (equal(action, "respawn") && is_user_alive(p))
				continue
			do_player(host, p, action, arg)
		}
		return PLUGIN_HANDLED
	}
	new p = find_player_ex(FindPlayer_MatchUserId, str_to_num(target))
	if (p)
		do_player(host, p, action, arg)
	return PLUGIN_HANDLED
}

// gm_nav <learn|analyze|batch|stop>
public srv_nav()
{
	status_stale()
	if (career_blocked())
		return PLUGIN_HANDLED
	new action[16]
	read_argv(1, action, charsmax(action))
	do_nav(0, action)
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Presets: one-click setups (mode + settings + bots + optional map).
// Built-in ones live in configs/gamemodes/presets.ini, saved ones in
// data/gamemodes/presets_user.ini. Same line format in both:
//   id "Name" "Description" "mode" "map" "bots" "cvar=value cvar=value ..."
// ---------------------------------------------------------------------------


load_presets()
{
	g_PresetCount = 0
	load_preset_file(fmt("%s/gamemodes/presets.ini", g_CfgDir), false)
	load_preset_file(fmt("%s/presets_user.ini", g_DataDir), true)
}

load_preset_file(const path[], bool:user)
{
	new f = fopen(path, "rt")
	if (!f)
		return
	static line[1400]
	new bots[8]
	while (!feof(f) && g_PresetCount < MAX_PRESETS)
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (!line[0] || line[0] == ';' || line[0] == '/')
			continue
		new i = g_PresetCount
		bots[0] = 0
		parse(line, g_PresetId[i], charsmax(g_PresetId[]), g_PresetName[i], charsmax(g_PresetName[]),
			g_PresetDesc[i], charsmax(g_PresetDesc[]), g_PresetMode[i], charsmax(g_PresetMode[]),
			g_PresetMap[i], charsmax(g_PresetMap[]), bots, charsmax(bots), g_PresetSettings[i], charsmax(g_PresetSettings[]))
		if (!g_PresetId[i][0])
			continue
		g_PresetBots[i] = bots[0] ? str_to_num(bots) : -1
		g_PresetUser[i] = user
		g_PresetCount++
	}
	fclose(f)
}

find_preset(const id[])
{
	for (new i = 0; i < g_PresetCount; i++)
		if (equali(g_PresetId[i], id))
			return i
	return -1
}

apply_preset(p)
{
	if (g_Career)
	{
		gm_print(0, "GM_PRESET_CAREER")
		return
	}
	new mode = g_PresetMode[p][0] ? find_mode(g_PresetMode[p]) : g_Cur
	if (mode < 0)
	{
		gm_print(0, "GM_PRESET_MISSING_MODE", g_PresetName[p], g_PresetMode[p])
		return
	}
	new map[32], cur[32]
	get_mapname(cur, charsmax(cur))
	copy(map, charsmax(map), g_PresetMap[p][0] ? g_PresetMap[p] : cur)
	if (!is_map_valid(map))
		copy(map, charsmax(map), cur)

	// Start the target mode from its defaults
	delete_file(fmt("%s/mode_%s.cfg", g_DataDir, g_ModeId[mode]))
	if (mode == g_Cur)
	{
		for (new s = 0; s < sizeof SETTINGS; s++)
			if (SETTINGS[s][SD_Scope] == SC_MODE)
				g_SavedHas[s] = false
		apply_all(false)
	}

	g_ApplyingPreset = true
	// Global settings apply now; mode settings apply now (same mode) or are
	// written to the target mode's file so they load with it.
	new token[64], cvar[32], val[40], pos, eq
	new f = (mode != g_Cur) ? fopen(fmt("%s/mode_%s.cfg", g_DataDir, g_ModeId[mode]), "wt") : 0
	if (f)
		fprintf(f, "// Saved by the Game Mode Menu (preset %s)^n", g_PresetId[p])
	while ((pos = argparse(g_PresetSettings[p], pos, token, charsmax(token))) != -1)
	{
		eq = contain(token, "=")
		if (eq <= 0)
			continue
		copy(cvar, min(eq, charsmax(cvar)), token)
		copy(val, charsmax(val), token[eq + 1])
		new s = find_setting(cvar)
		if (s == -1)
			continue
		if (SETTINGS[s][SD_Scope] == SC_MODE && mode != g_Cur)
		{
			if (f)
				fprintf(f, "%s ^"%s^"^n", cvar, val)
		}
		else if (!equal(cvar, "bot_difficulty") || g_PresetBots[p] < 0)
			do_set(0, s, val)
		else
		{
			// bots are re-added below with the new count, so just store it
			set_setting(s, val)
			server_cmd("bot_kick")
		}
	}
	if (f)
		fclose(f)
	g_ApplyingPreset = false

	new bool:going = mode != g_Cur || !equali(map, cur)
	if (g_PresetBots[p] >= 0)
	{
		if (going)
		{
			// the map change below would cancel a task: save the count now, the next map adds them
			// (in the mode it's for: another mode's goes in that mode's file)
			end_bot_ramp()
			new n = clamp(g_PresetBots[p], 0, MaxClients - 1)
			if (mode == g_Cur)
				set_setting(find_setting("bot_quota"), fmt("%d", n))
			else
			{
				new bf = fopen(fmt("%s/mode_%s.cfg", g_DataDir, g_ModeId[mode]), "at")
				if (bf)
				{
					fprintf(bf, "bot_quota ^"%d^"^n", n)
					fclose(bf)
				}
			}
		}
		else
			set_task(1.0, "task_preset_bots", g_PresetBots[p])
	}

	gm_print(0, "GM_PRESET_APPLIED", g_PresetName[p])
	formatex(g_LastPreset, charsmax(g_LastPreset), "%s|%s", g_ModeId[mode], g_PresetName[p])
	write_data_line("lastpreset.txt", g_LastPreset)
	g_SummaryShown = false
	if (going)
		do_go(mode, map)
	else
		server_cmd("sv_restart 1")
}

public task_preset_bots(n)
{
	do_bots("count", n)
}

// Saves the current mode, bot count and settings as a new preset.
save_preset(const rawname[])
{
	new name[40]
	copy(name, charsmax(name), rawname)
	replace_all(name, charsmax(name), "^"", "")
	replace_all(name, charsmax(name), "_", " ")
	trim(name)
	if (!name[0])
		return

	new id[24], n = 1
	do formatex(id, charsmax(id), "my%d", n++)
	while (find_preset(id) != -1)

	static settings[1024]
	new cur[40], len
	settings[0] = 0
	for (new s = 0; s < sizeof SETTINGS; s++)
	{
		if (SETTINGS[s][SD_Cat] == CAT_HIDDEN || SETTINGS[s][SD_Scope] == SC_NONE || !get_cvar_pointer(SETTINGS[s][SD_Cvar]))
			continue
		if (equal(SETTINGS[s][SD_Cvar], "bot_profile_db"))
			continue
		get_cvar_string(SETTINGS[s][SD_Cvar], cur, charsmax(cur))
		if (!cur[0] || contain(cur, " ") != -1)
			continue
		len += formatex(settings[len], charsmax(settings) - len, "%s%s=%s", len ? " " : "", SETTINGS[s][SD_Cvar], cur)
	}

	new map[32]
	get_mapname(map, charsmax(map))
	new f = fopen(fmt("%s/presets_user.ini", g_DataDir), "at")
	if (!f)
		return
	fprintf(f, "%s ^"%s^" ^"%s on %s^" ^"%s^" ^"^" ^"%d^" ^"%s^"^n", id, name, g_ModeName[g_Cur], map, g_ModeId[g_Cur],
		get_playersnum_ex(GetPlayers_ExcludeHuman), settings)
	fclose(f)
	load_presets()
	gm_print(0, "GM_PRESET_SAVED", name)
}

delete_preset(p)
{
	if (!g_PresetUser[p])
		return
	// same size load_preset_file reads with; saved presets run past 1000 chars
	static line[1400]
	new path[192], id[24], name[40]
	copy(name, charsmax(name), g_PresetName[p])
	formatex(path, charsmax(path), "%s/presets_user.ini", g_DataDir)
	new Array:keep = ArrayCreate(sizeof line)
	new f = fopen(path, "rt")
	if (f)
	{
		while (!feof(f))
		{
			fgets(f, line, charsmax(line))
			trim(line)
			if (!line[0])
				continue
			parse(line, id, charsmax(id))
			if (!equali(id, g_PresetId[p]))
				ArrayPushString(keep, line)
		}
		fclose(f)
	}
	f = fopen(path, "wt")
	if (f)
	{
		for (new i = 0; i < ArraySize(keep); i++)
		{
			ArrayGetString(keep, i, line, charsmax(line))
			fprintf(f, "%s^n", line)
		}
		fclose(f)
	}
	ArrayDestroy(keep)
	load_presets()
	gm_print(0, "GM_PRESET_DELETED", name)
}

show_presets(id)
{
	new menu = gm_menu(fmt("%L", id, "GM_PRESETS_TITLE"), "presets_handler")
	new text[128], info[8]
	for (new i = 0; i < g_PresetCount; i++)
	{
		if (g_PresetUser[i] && (i == 0 || !g_PresetUser[i - 1]))
			menu_addtext(menu, fmt("%L", id, "GM_PRESETS_YOURS"), 0)
		formatex(text, charsmax(text), "%s \d- %s", g_PresetName[i], g_PresetDesc[i])
		num_to_str(i, info, charsmax(info))
		menu_additem(menu, text, info)
	}
	if (is_owner(id))
		menu_additem(menu, fmt("%L", id, "GM_PRESETS_SAVE"), "save")
	new yours[96]
	formatex(yours, charsmax(yours), "%L", id, "GM_PRESETS_YOURS")
	menu_nav(menu, id, _, _, strlen(yours) + 2)
	menu_display(id, menu)
}

public presets_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_main(id)
		return PLUGIN_HANDLED
	}
	new info[8]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)
	if (!can_match(id) || (equal(info, "save") && !is_owner(id)))
		return PLUGIN_HANDLED

	if (equal(info, "save"))
	{
		gm_print(id, "GM_PRESET_TYPE_NAME")
		client_cmd(id, "messagemode gm_presetname")
		return PLUGIN_HANDLED
	}
	new p = str_to_num(info)
	if (g_PresetUser[p])
	{
		g_PickPreset[id] = p
		new m = gm_menu(fmt("\y%s^n\d%s", g_PresetName[p], g_PresetDesc[p]), "userpreset_handler")
		menu_additem(m, fmt("%L", id, "GM_PRESET_APPLY"), "a")
		menu_additem(m, fmt("%L", id, "GM_PRESET_DELETE"), "d")
		menu_nav(m, id)
		menu_display(id, m)
		return PLUGIN_HANDLED
	}
	apply_preset(p)
	return PLUGIN_HANDLED
}

public userpreset_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_presets(id)
		return PLUGIN_HANDLED
	}
	new info[4]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)
	new p = g_PickPreset[id]
	if (p < 0 || p >= g_PresetCount)
		return PLUGIN_HANDLED
	if (info[0] == 'a')
		apply_preset(p)
	else
	{
		delete_preset(p)
		show_presets(id)
	}
	return PLUGIN_HANDLED
}

public cmd_presetname(id)
{
	if (!(get_user_flags(id) & ACCESS))
		return PLUGIN_HANDLED
	new name[64]
	read_args(name, charsmax(name))
	remove_quotes(name)
	save_preset(name)
	return PLUGIN_HANDLED
}

// gm_preset <id>
public srv_preset()
{
	status_stale()
	new id[24]
	read_argv(1, id, charsmax(id))
	new p = find_preset(id)
	if (p == -1)
		server_print("[Game Mode] Unknown preset: %s", id)
	else
		apply_preset(p)
	return PLUGIN_HANDLED
}

// gm_presetsave <name_with_underscores>
public srv_presetsave()
{
	status_stale()
	new name[64]
	read_argv(1, name, charsmax(name))
	save_preset(name)
	return PLUGIN_HANDLED
}

// gm_presetdel <id>
public srv_presetdel()
{
	status_stale()
	new id[24]
	read_argv(1, id, charsmax(id))
	new p = find_preset(id)
	if (p != -1)
		delete_preset(p)
	return PLUGIN_HANDLED
}

write_preset_status(f)
{
	new esc[96], esc2[128]
	for (new i = 0; i < g_PresetCount; i++)
	{
		json_escape(g_PresetName[i], esc, charsmax(esc))
		json_escape(g_PresetDesc[i], esc2, charsmax(esc2))
		fprintf(f, "{^"t^":^"preset^",^"id^":^"%s^",^"name^":^"%s^",^"desc^":^"%s^",^"mode^":^"%s^",^"map^":^"%s^",^"bots^":%d,^"user^":%d}^n",
			g_PresetId[i], esc, esc2, g_PresetMode[i], g_PresetMap[i], g_PresetBots[i], g_PresetUser[i])
	}
}

// ---------------------------------------------------------------------------
// Map lists in data/gamemodes: favorites.txt, recent.txt, hidden_maps.txt
// (one map per line; the control panel edits the same files)
// ---------------------------------------------------------------------------

list_read(const file[], Array:out)
{
	new f = fopen(fmt("%s/%s", g_DataDir, file), "rt")
	if (!f)
		return
	new line[64]
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (line[0])
			ArrayPushString(out, line)
	}
	fclose(f)
}

list_write(const file[], Array:list)
{
	new f = fopen(fmt("%s/%s", g_DataDir, file), "wt")
	if (!f)
		return
	new line[64]
	for (new i = 0; i < ArraySize(list); i++)
	{
		ArrayGetString(list, i, line, charsmax(line))
		fprintf(f, "%s^n", line)
	}
	fclose(f)
}

bool:list_has(const file[], const map[])
{
	new Array:list = ArrayCreate(64)
	list_read(file, list)
	new line[64], bool:found
	for (new i = 0; i < ArraySize(list) && !found; i++)
	{
		ArrayGetString(list, i, line, charsmax(line))
		found = bool:equali(line, map)
	}
	ArrayDestroy(list)
	return found
}

list_count(const file[])
{
	new Array:list = ArrayCreate(64)
	list_read(file, list)
	new n = ArraySize(list)
	ArrayDestroy(list)
	return n
}

// Adds or removes a map; added maps go to the front.
list_set(const file[], const map[], bool:on, cap = 0)
{
	new Array:list = ArrayCreate(64)
	list_read(file, list)
	new line[64]
	for (new i = ArraySize(list) - 1; i >= 0; i--)
	{
		ArrayGetString(list, i, line, charsmax(line))
		if (equali(line, map))
			ArrayDeleteItem(list, i)
	}
	if (on)
	{
		if (ArraySize(list))
			ArrayInsertStringBefore(list, 0, map)
		else
			ArrayPushString(list, map)
	}
	while (cap && ArraySize(list) > cap)
		ArrayDeleteItem(list, ArraySize(list) - 1)
	list_write(file, list)
	ArrayDestroy(list)
}

remember_recent()
{
	new map[32]
	get_mapname(map, charsmax(map))
	list_set("recent.txt", map, true, 12)
}

// ---------------------------------------------------------------------------
// Crash memory: session.txt holds the map while it is running and "clean"
// after a normal map change or quit. Anything else means the game died.
// The map it died on (crashmap.txt) is kept while this run of the game or server lasts: the F3 item is
// there, and the hint is said once (localinfo gm_crashhint). The next start after a run that ended
// cleanly forgets it. (It used to stay till F3 dismissed it, said on every map load: 10 times in one
// evening, Career nights included.)
// ---------------------------------------------------------------------------

check_last_session()
{
	new last[32], map[32]
	read_data_line("session.txt", last, charsmax(last))
	if (last[0] && !equal(last, "clean"))
	{
		copy(g_CrashMap, charsmax(g_CrashMap), last)
		write_data_line("crashmap.txt", last)
		set_localinfo("gm_crashhint", "")
		log_amx("Last session ended unexpectedly on %s", last)
	}
	else if (g_FirstMap)
	{
		// (a new start, and the last run ended cleanly: nothing to tell)
		g_CrashMap[0] = 0
		if (file_exists(fmt("%s/crashmap.txt", g_DataDir)))
			write_data_line("crashmap.txt", "")
	}
	else
		read_data_line("crashmap.txt", g_CrashMap, charsmax(g_CrashMap))
	get_mapname(map, charsmax(map))
	write_data_line("session.txt", map)
}

clear_crash()
{
	g_CrashMap[0] = 0
	write_data_line("crashmap.txt", "")
}

// rebuild | hide | dismiss
do_crash(const action[])
{
	if (!g_CrashMap[0])
		return
	new map[32]
	copy(map, charsmax(map), g_CrashMap)
	clear_crash()
	if (equal(action, "rebuild"))
		rebuild_nav_map(map)
	else if (equal(action, "hide"))
	{
		list_set("hidden_maps.txt", map, true)
		gm_print(0, "GM_MAP_HIDDEN", map)
	}
}

show_crash(id)
{
	new menu = gm_menu(fmt("%L", id, "GM_CRASH_TITLE", g_CrashMap), "crash_handler")
	menu_additem(menu, fmt("%L", id, "GM_CRASH_REBUILD"), "rebuild")
	menu_additem(menu, fmt("%L", id, "GM_CRASH_HIDE"), "hide")
	menu_additem(menu, fmt("%L", id, "GM_CRASH_DISMISS"), "dismiss")
	menu_nav(menu, id)
	menu_display(id, menu)
}

public crash_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (!is_user_connected(id))
			return PLUGIN_HANDLED
		show_main(id)
		return PLUGIN_HANDLED
	}
	new info[16]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)
	do_crash(info)
	if (!equal(info, "rebuild"))
		show_main(id)
	return PLUGIN_HANDLED
}

// gm_crash <rebuild|hide|dismiss>
public srv_crash()
{
	status_stale()
	new action[16]
	read_argv(1, action, charsmax(action))
	do_crash(action)
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Practice tools: instant respawn, unlimited money, saved spot
// ---------------------------------------------------------------------------


public fw_killed_post(victim, attacker, gib)
{
	new host = host_player()
	if (host && victim == host)
		g_DiffDeaths++
	else if (host && attacker == host)
		g_DiffKills++
	if (get_pcvar_num(g_pAutoRespawn) && is_user_connected(victim) && !is_user_bot(victim))
		set_task(1.0, "task_selfrespawn", victim + TASK_SELFRESPAWN)
}

// Auto difficulty: once a minute, look at the host's kills and deaths since
// the last change and nudge bot_difficulty one step.
public task_autodiff()
{
	if (!get_pcvar_num(g_pAutoDiff) || g_Career || !host_player())
		return
	// a hand-set value outside 0-3 would index past NAMES below
	new diff = clamp(get_cvar_num("bot_difficulty"), 0, 3), step = 0
	if (g_DiffKills >= 6 && g_DiffKills >= g_DiffDeaths * 2 && diff < 3)
		step = 1
	else if (g_DiffDeaths >= 5 && g_DiffDeaths * 2 >= g_DiffKills * 3 && diff > 0)
		step = -1
	if (!step)
		return
	new s = find_setting("bot_difficulty"), val[4]
	num_to_str(diff + step, val, charsmax(val))
	do_set(0, s, val)
	gm_print_diff(step > 0 ? "GM_AUTODIFF_UP" : "GM_AUTODIFF_DOWN", g_DiffKills, g_DiffDeaths, diff + step)
	g_DiffKills = g_DiffDeaths = 0
}

public task_selfrespawn(taskid)
{
	new id = taskid - TASK_SELFRESPAWN
	// a mode with its own respawn rules
	if (!mode_has_flag(g_Cur, 'w'))
		return
	if (is_user_connected(id) && !is_user_alive(id) && (cs_get_user_team(id) == CS_TEAM_T || cs_get_user_team(id) == CS_TEAM_CT))
		ExecuteHamB(Ham_CS_RoundRespawn, id)
}

public ev_money(id)
{
	if (get_pcvar_num(g_pInfMoney) && read_data(1) < 16000)
	{
		remove_task(id + TASK_MONEY)
		set_task(0.1, "task_money", id + TASK_MONEY)
	}
}

public task_money(taskid)
{
	new id = taskid - TASK_MONEY
	if (is_user_connected(id))
		cs_set_user_money(id, 16000, 0)
}

save_pos(id)
{
	if (!is_user_alive(id))
		return
	pev(id, pev_origin, g_SavedPos[id])
	pev(id, pev_v_angle, g_SavedAng[id])
	g_HasPos[id] = true
	gm_print(id, "GM_SPOT_SAVED")
}

load_pos(id)
{
	if (!g_HasPos[id])
	{
		gm_print(id, "GM_SPOT_NONE")
		return
	}
	if (!is_user_alive(id))
		return
	engfunc(EngFunc_SetOrigin, id, g_SavedPos[id])
	set_pev(id, pev_velocity, Float:{ 0.0, 0.0, 0.0 })
	set_pev(id, pev_angles, g_SavedAng[id])
	set_pev(id, pev_v_angle, g_SavedAng[id])
	set_pev(id, pev_fixangle, 1)
}

public cmd_savepos(id)
{
	if (get_user_flags(id) & ACCESS)
		save_pos(id)
	return PLUGIN_HANDLED
}

public cmd_loadpos(id)
{
	if (get_user_flags(id) & ACCESS)
		load_pos(id)
	return PLUGIN_HANDLED
}

// gm_pos <save|load>  (for the host)
public srv_pos()
{
	status_stale()
	new action[8]
	read_argv(1, action, charsmax(action))
	new host = host_player()
	if (!host)
		return PLUGIN_HANDLED
	if (equal(action, "save"))
		save_pos(host)
	else
		load_pos(host)
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Quick menu (F4): the actions used most often, one key each
// ---------------------------------------------------------------------------

public cmd_quick(id)
{
	if (can_quick(id))
		show_quick(id)
	else
		gm_print(id, "GM_NEED_ADMIN")
	return PLUGIN_HANDLED
}

show_quick(id)
{
	new bool:owner = is_owner(id), bool:admin = can_match(id)
	new menu = gm_menu(admin ? fmt("%L", id, "GM_QUICK_TITLE_ADMIN") : fmt("%L", id, "GM_QUICK_TITLE"), "quick_handler")
	if (!g_Career)
	{
		menu_additem(menu, fmt("%L", id, "GM_QUICK_RESTART"), "restart")
		menu_additem(menu, fmt("%L", id, "GM_QUICK_BOTUP", get_playersnum_ex(GetPlayers_ExcludeHuman)), "botup")
		menu_additem(menu, fmt("%L", id, "GM_QUICK_BOTDOWN"), "botdown")
		menu_additem(menu, fmt("%L", id, "GM_QUICK_PEACE", lang_onoff(id, get_cvar_num("bot_zombie") != 0)), "peace")
		menu_additem(menu, fmt("%L", id, "GM_QUICK_VOTEMAP"), "votemap")
		if (mode_vote_here())
			menu_additem(menu, fmt("%L", id, "GM_QUICK_VOTEMODE"), "votemode")
	}
	if (grid_allows(id, "gm_vip_god"))
		menu_additem(menu, fmt("%L", id, "GM_PACT_GOD", lang_onoff(id, g_God[id])), "god")
	if (grid_allows(id, "gm_vip_noclip"))
		menu_additem(menu, fmt("%L", id, "GM_QUICK_NOCLIP", lang_onoff(id, g_Noclip[id])), "noclip")
	if (admin)
		menu_additem(menu, fmt("%L", id, "GM_QUICK_RESPAWN"), "respawn")
	if (grid_allows(id, "gm_vip_tp"))
	{
		menu_additem(menu, g_HasPos[id] ? fmt("%L", id, "GM_QUICK_SAVE_REPLACE") : fmt("%L", id, "GM_QUICK_SAVE"), "save")
		menu_additem(menu, fmt("%s%L", g_HasPos[id] ? "" : "\d", id, "GM_QUICK_LOAD"), "load")
	}
	if (owner)
	{
		new map[32]
		get_mapname(map, charsmax(map))
		menu_additem(menu, fmt("%L", id, list_has("favorites.txt", map) ? "GM_QUICK_FAV" : "GM_MAPS_FAV_ADD", map), "fav")
		menu_additem(menu, fmt("%L", id, "GM_QUICK_HEAL"), "heal")
		if (!g_Career)
			menu_additem(menu, fmt("%L", id, "GM_QUICK_MONEY"), "money")
	}
	menu_nav(menu, id, "GM_MENU_MORE", "GM_MENU_CLOSE")
	menu_display(id, menu)
}

// The role as gm_vip counts it for its ability grid (1 vip, 2 moderator, 4 admin, 8 owner)
quick_role_bit(id)
{
	new flags = get_user_flags(id)
	if (flags & ADMIN_RCON)
		return 8
	if (flags & ADMIN_BAN)
		return 4
	if (flags & ADMIN_KICK)
		return 2
	if (flags & ADMIN_LEVEL_H)
		return 1
	return 0
}

// F4's god mode, noclip and saved spot follow the Admins page's ability grid (gm_vip's masks:
// /god, /noclip, /save and /tp go by the same), the Owner always has them
bool:grid_allows(id, const cvar[])
{
	if (is_owner(id))
		return true
	new p = get_cvar_pointer(cvar)
	return p && (get_pcvar_num(p) & quick_role_bit(id)) != 0
}

// gm_pubserver runs the mode vote (gm_votemode): only offered when it's loaded
bool:mode_vote_here()
{
	return is_plugin_loaded("gm_pubserver.amxx", true) != -1
}

// ---------------------------------------------------------------------------
// The Loner-Strike menu (say /lsmenu, a key bound to lsmenu, or /overlay with the app's menu setting): the overlay's controls inside the
// game, for true fullscreen where the overlay window can't show (the app's Overlay page). A
// Career night: a timeout and orders; mode, map and bots are the league's.
// ---------------------------------------------------------------------------

new const LS_ORDERS[][] = { "follow me", "wait here", "go b", "save your gun", "drop me an awp" }
new const LS_ORDER_KEYS[][] = { "GM_LS_ORDER_FOLLOW", "GM_LS_ORDER_HOLD", "GM_LS_ORDER_GOB", "GM_LS_ORDER_SAVE", "GM_LS_ORDER_AWP" }

public cmd_lsmenu(id)
{
	if (has_access(id))
		show_lsmenu(id)
	return PLUGIN_HANDLED
}

bool:ls_night()
{
	return get_cvar_pointer("gm_scrim_career") && get_cvar_num("gm_scrim_career") != 0
}

show_lsmenu(id)
{
	new bool:night = ls_night() || g_Career
	new menu = gm_menu(fmt("%L", id, night ? "GM_LS_TITLE_CAREER" : "GM_LS_TITLE"), "lsmenu_handler")
	if (night)
	{
		menu_additem(menu, fmt("%L", id, "GM_LS_TIMEOUT"), "timeout")
		menu_additem(menu, fmt("%L", id, "GM_LS_ORDERS"), "orders")
		menu_additem(menu, fmt("\d%L", id, "GM_LS_BOTS_LOCKED"), "locked")
		menu_additem(menu, fmt("\d%L", id, "GM_LS_MAP_LOCKED"), "locked")
		menu_addtext(menu, fmt("%L", id, "GM_LS_CALLS_HINT"), 0)
	}
	else
	{
		new s = find_setting("bot_difficulty")
		menu_additem(menu, fmt("%L", id, "GM_LS_MODE", mode_shown(id, g_Cur)), "mode")
		menu_additem(menu, fmt("%L", id, "GM_LS_MAP"), "map")
		menu_additem(menu, fmt("%L", id, "GM_LS_BOTS", get_playersnum_ex(GetPlayers_ExcludeHuman)), "bots")
		if (s >= 0)
			menu_additem(menu, fmt("%L", id, "GM_LS_DIFF", diff_name(id, get_cvar_num("bot_difficulty"))), "diff")
		if (find_setting("gm_botstyle") >= 0)
			menu_additem(menu, fmt("%L", id, "GM_LS_STYLE"), "style")
		menu_additem(menu, fmt("%L", id, "GM_LS_ORDERS"), "orders")
		menu_additem(menu, fmt("%L", id, "GM_LS_VOTE"), "vote")
	}
	menu_nav(menu, id, "GM_MENU_MORE", "GM_MENU_EXIT_LS", 0, 0)
	menu_display(id, menu)
}

public lsmenu_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		return PLUGIN_HANDLED
	}
	new info[16]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)
	if (!can_match(id))
		return PLUGIN_HANDLED
	new bool:night = ls_night() || g_Career
	if (equal(info, "orders"))         show_lsorders(id)
	else if (equal(info, "timeout"))   server_cmd("gm_scrim timeout")
	else if (equal(info, "locked"))
	{
		gm_print(id, "GM_LS_LOCKED")
		show_lsmenu(id)
	}
	else if (night)                    show_lsmenu(id)
	else if (equal(info, "mode"))      show_modes(id)
	else if (equal(info, "map"))
	{
		g_PickMode[id] = -1
		show_map_root(id)
	}
	else if (equal(info, "bots"))      show_settings(id, CAT_BOT, 0)
	else if (equal(info, "diff"))      show_lspick(id, find_setting("bot_difficulty"))
	else if (equal(info, "style"))     show_lspick(id, find_setting("gm_botstyle"))
	else if (equal(info, "vote"))
	{
		new menu2 = gm_menu(fmt("%L", id, "GM_LS_VOTE_TITLE"), "lsvote_handler")
		menu_additem(menu2, fmt("%L", id, "GM_QUICK_VOTEMAP"), "votemap")
		if (mode_vote_here())
			menu_additem(menu2, fmt("%L", id, "GM_QUICK_VOTEMODE"), "votemode")
		menu_nav(menu2, id)
		menu_display(id, menu2)
	}
	return PLUGIN_HANDLED
}

public lsvote_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (is_user_connected(id))
			show_lsmenu(id)
		return PLUGIN_HANDLED
	}
	new info[16]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)
	if (can_match(id))
		client_cmd(id, equal(info, "votemap") ? "amx_votemapmenu" : "gm_votemode")
	return PLUGIN_HANDLED
}

// one setting's values to pick from (bot difficulty, bot style)
show_lspick(id, s)
{
	if (s < 0)
		return
	new svals[256], slabels[640], sname[48], cur[40], val[40], label[48]
	get_cvar_string(SETTINGS[s][SD_Cvar], cur, charsmax(cur))
	setting_choices(s, svals, charsmax(svals), slabels, charsmax(slabels))
	setting_lang(id, s, svals, sname, charsmax(sname), slabels, charsmax(slabels))
	new menu = gm_menu(fmt("\y%s", sname), "lspick_handler")
	for (new i = 0; i < 32; i++)
	{
		nth_token(svals, i, val, charsmax(val))
		if (!val[0])
			break
		value_label(svals, slabels, val, label, charsmax(label))
		menu_additem(menu, equal(val, cur) ? fmt("%s \y*", label) : label, fmt("%d %s", s, val))
	}
	menu_nav(menu, id)
	menu_display(id, menu)
}

public lspick_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (is_user_connected(id))
			show_lsmenu(id)
		return PLUGIN_HANDLED
	}
	new info[48], ss[8], val[40]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)
	if (!can_match(id))
		return PLUGIN_HANDLED
	parse(info, ss, charsmax(ss), val, charsmax(val))
	new s = str_to_num(ss)
	if (s >= 0 && s < sizeof SETTINGS)
		do_set(id, s, val)
	show_lsmenu(id)
	return PLUGIN_HANDLED
}

// orders to your bots: said for you in team chat, in the words they understand (gm_botchat)
show_lsorders(id)
{
	new menu = gm_menu(fmt("%L", id, "GM_LS_ORDERS_TITLE"), "lsorders_handler")
	for (new i = 0; i < sizeof LS_ORDERS; i++)
		menu_additem(menu, fmt("%L", id, LS_ORDER_KEYS[i]), fmt("%d", i))
	menu_nav(menu, id)
	menu_display(id, menu)
}

public lsorders_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		if (is_user_connected(id))
			show_lsmenu(id)
		return PLUGIN_HANDLED
	}
	new info[8]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)
	new i = str_to_num(info)
	if (i >= 0 && i < sizeof LS_ORDERS && is_user_connected(id))
		engclient_cmd(id, "say_team", LS_ORDERS[i])
	return PLUGIN_HANDLED
}

// What F4 item each role may use (show_quick shows the same): Moderators and up keep the game
// going (restart, bots, peaceful bots, map and mode votes), Admins and up respawn, the grid
// decides god mode, noclip and the saved spot, the rest is the Owner's
bool:quick_allowed(id, const info[])
{
	if (is_owner(id))
		return true
	if (equal(info, "restart") || equal(info, "botup") || equal(info, "botdown") || equal(info, "peace") || equal(info, "votemap") || equal(info, "votemode"))
		return can_quick(id)
	if (equal(info, "respawn"))
		return can_match(id)
	if (equal(info, "god"))
		return grid_allows(id, "gm_vip_god")
	if (equal(info, "noclip"))
		return grid_allows(id, "gm_vip_noclip")
	if (equal(info, "save") || equal(info, "load"))
		return grid_allows(id, "gm_vip_tp")
	return false
}

public quick_handler(id, menu, item)
{
	if (item == MENU_EXIT)
	{
		menu_destroy(menu)
		return PLUGIN_HANDLED
	}
	new info[16]
	get_info(menu, item, info, charsmax(info))
	menu_destroy(menu)
	if (!quick_allowed(id, info))
		return PLUGIN_HANDLED

	// bots still trickling in (gm_pubserver) count as in already
	new ramp = get_cvar_pointer("gm_botjoin_target")
	new bots = max(get_playersnum_ex(GetPlayers_ExcludeHuman), ramp ? get_pcvar_num(ramp) : 0)
	if (equal(info, "votemap") || equal(info, "votemode"))
	{
		// (the vote's own menu takes over: F4 isn't shown again)
		client_cmd(id, equal(info, "votemap") ? "amx_votemapmenu" : "gm_votemode")
		return PLUGIN_HANDLED
	}
	if (equal(info, "restart"))      do_match("restart")
	else if (equal(info, "botup"))   do_bots("count", bots + 1)
	else if (equal(info, "botdown")) do_bots("count", max(bots - 1, 0))
	else if (equal(info, "save"))    save_pos(id)
	else if (equal(info, "load"))    load_pos(id)
	else if (equal(info, "peace"))   do_set(id, find_setting("bot_zombie"), get_cvar_num("bot_zombie") ? "0" : "1")
	else if (equal(info, "fav"))
	{
		new map[32]
		get_mapname(map, charsmax(map))
		new bool:on = !list_has("favorites.txt", map)
		list_set("favorites.txt", map, on)
		gm_print(id, on ? "GM_FAV_ADDED" : "GM_FAV_REMOVED", map)
	}
	else if (equal(info, "heal"))    server_cmd("gm_do heal")
	else if (equal(info, "money"))   server_cmd("gm_do money")
	else                             do_player(id, id, info)

	set_task(0.3, "task_reshow_quick", id)
	return PLUGIN_HANDLED
}

public task_reshow_quick(id)
{
	if (is_user_connected(id))
		show_quick(id)
}

// ---------------------------------------------------------------------------
// Round-start summary and the control panel's feed
// ---------------------------------------------------------------------------

get_preset_label(out[], len)
{
	out[0] = 0
	new sep = contain(g_LastPreset, "|")
	if (sep > 0 && equal(g_LastPreset, g_ModeId[g_Cur], sep))
		copy(out, len, g_LastPreset[sep + 1])
}

public ev_roundstart()
{
	g_RoundQuiet = false
	if (get_pcvar_num(g_pNoBomb))
		strip_c4_all()
	add_event("^"kind^":^"round^",^"text^":^"Round started^"")
	if (!g_SummaryShown)
	{
		g_SummaryShown = true
		set_task(0.5, "task_summary")
	}
}

public task_summary()
{
	if (g_Career)
		return
	new preset[48]
	get_preset_label(preset, charsmax(preset))
	new bots = get_playersnum_ex(GetPlayers_ExcludeHuman)
	new d = clamp(get_cvar_num("bot_difficulty"), 0, 3)
	// the F3/F4 keys only mean something to those who can open the menus (admins, the host)
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id) || is_user_bot(id))
			continue
		set_hudmessage(233, 227, 207, -1.0, 0.18, 0, 0.0, 5.0, 0.4, 1.0, -1)
		new keys[24] = "GM_HUD_SUMMARY"
		if (can_match(id))
			copy(keys, charsmax(keys), "GM_HUD_SUMMARY_F3")
		else if (can_quick(id))
			copy(keys, charsmax(keys), "GM_HUD_SUMMARY_F4")
		show_hudmessage(id, "%L", id, keys, mode_shown(id, g_Cur), preset[0] ? "  -  " : "", preset, bots, diff_name(id, d))
	}
}

new Float:g_LastWin
round_result(const text[])
{
	if (get_gametime() - g_LastWin < 1.0)
		return
	g_LastWin = get_gametime()
	// friends on your side or against you, just before the next round
	if (!task_exists(TASK_FRIENDS_TEAM))
		set_task(3.6, "task_friends_team", TASK_FRIENDS_TEAM)
	add_event(fmt("^"kind^":^"round^",^"text^":^"%s^"", text))
}

public ev_roundend()  { g_RoundQuiet = true; }
public ev_newround()  { g_RoundQuiet = true; }

// For the app (hostwatch.rs): "GM quiet 1" at a quiet moment, when a helper that stopped (the voice
// model, AI Conversation's) may load again without fighting the game mid-fight: freeze time, the
// round over, or nobody playing alive (every person dead, watching, or none here)
public srv_quiet()
{
	new bool:alive
	for (new p = 1; p <= MaxClients && !alive; p++)
		if (is_user_connected(p) && !is_user_bot(p) && !is_user_hltv(p) && is_user_alive(p))
			alive = true
	server_print("GM quiet %d", (g_RoundQuiet || !alive) ? 1 : 0)
	return PLUGIN_HANDLED
}

public ev_win_t()    { round_result("Terrorists win the round"); }
public ev_win_ct()   { round_result("Counter-Terrorists win the round"); }
public ev_win_draw() { round_result("Round draw"); }

team_code(id, out[], len)
{
	switch (cs_get_user_team(id))
	{
		case CS_TEAM_T:  copy(out, len, "T")
		case CS_TEAM_CT: copy(out, len, "CT")
		default:         copy(out, len, "SPEC")
	}
}

public ev_death()
{
	new killer = read_data(1), victim = read_data(2), hs = read_data(3)
	new weapon[24], kname[32], vname[32], kesc[64], vesc[64], kteam[6], vteam[6]
	read_data(4, weapon, charsmax(weapon))
	if (!is_user_connected(victim))
		return
	get_user_name(victim, vname, charsmax(vname))
	json_escape(vname, vesc, charsmax(vesc))
	team_code(victim, vteam, charsmax(vteam))
	kesc[0] = kteam[0] = 0
	if (killer != victim && is_user_connected(killer))
	{
		get_user_name(killer, kname, charsmax(kname))
		json_escape(kname, kesc, charsmax(kesc))
		team_code(killer, kteam, charsmax(kteam))
	}
	add_event(fmt("^"kind^":^"kill^",^"killer^":^"%s^",^"kteam^":^"%s^",^"victim^":^"%s^",^"vteam^":^"%s^",^"weapon^":^"%s^",^"hs^":%d",
		kesc, kteam, vesc, vteam, weapon, hs))
}

// A password typed into chat after a mode's account command ("/login secret", Base Builder's):
// the command alone is kept
hide_password(msg[])
{
	if (msg[0] != '/' && msg[0] != '!')
		return
	static const CMDS[][] = { "login", "password", "register", "account", "haslo", "konto", "zaloguj", "zarejestruj" }
	for (new i = 0; i < sizeof CMDS; i++)
	{
		// (the longest match isn't needed: anything run onto the word goes too, as "/loginsecret" works there)
		new l = strlen(CMDS[i])
		if (equali(msg[1], CMDS[i], l))
		{
			msg[1 + l] = 0
			return
		}
	}
}

public hook_say(id)
{
	new msg[128], cmd[12], name[32], esc[160], nesc[64], team[6]
	read_args(msg, charsmax(msg))
	remove_quotes(msg)
	trim(msg)
	if (!msg[0] || !is_user_connected(id))
		return PLUGIN_CONTINUE
	help_say(id, msg)
	// a line nobody else saw stays out of the app's event feed too
	if (LibraryExists("gm_community", LibType_Library) && gm_chat_blocked(id, msg))
		return PLUGIN_CONTINUE
	read_argv(0, cmd, charsmax(cmd))
	get_user_name(id, name, charsmax(name))
	hide_password(msg)
	json_escape(msg, esc, charsmax(esc))
	json_escape(name, nesc, charsmax(nesc))
	team_code(id, team, charsmax(team))
	add_event(fmt("^"kind^":^"chat^",^"name^":^"%s^",^"team^":^"%s^",^"teamonly^":%d,^"text^":^"%s^"", nesc, team, equal(cmd, "say_team"), esc))
	return PLUGIN_CONTINUE
}

add_event(const body[])
{
	new i = g_EvSeq % MAX_EVENTS
	copy(g_EvBody[i], charsmax(g_EvBody[]), body)
	g_EvTime[i] = get_systime()
	g_EvSeq++
}

write_event_status(f)
{
	for (new n = max(0, g_EvSeq - MAX_EVENTS); n < g_EvSeq; n++)
	{
		new i = n % MAX_EVENTS
		fprintf(f, "{^"t^":^"event^",^"seq^":%d,^"time^":%d,%s}^n", n, g_EvTime[i], g_EvBody[i])
	}
}

// ---------------------------------------------------------------------------
// Mode vote (gm_pubserver runs it): the maps that suit a mode, and switching to
// it the usual way (the mode's own saved settings, plugins and bot personalities;
// the bot count stays). Votes are on modes, not presets: a preset resets settings
// and the bot count, which a vote shouldn't do.
// ---------------------------------------------------------------------------

// Map names that suit a mode without its own map list (the app's Play page uses the same)
new const MODE_PREFIXES[][][] =
{
	{ "zombie",      "zm_ zp_ ze_" },
	{ "zp5",         "zm_ zp_ ze_" },
	{ "ze",          "ze_" },
	{ "hns",         "hns_ hnsbr_ hnscn_ hnsru_ hnsbg_ hide_ hide" },
	{ "hns_chase",   "hns_ hnsbr_ hnscn_ hnsru_ hnsbg_ hide_ hide" },
	{ "deathrun",    "deathrun_ dr_" },
	{ "deathrace",   "deathrace_" },
	{ "fun",         "fun_ crazy supercrazy megacrazy" },
	{ "race",        "race_ kart_ ka_kart he_kart" },
	{ "jailbreak",   "jail_ jb_" },
	{ "kreedz",      "kz_ bkz_ xc_ kzm_" },
	{ "surf",        "surf_" },
	{ "soccerjam",   "soccerjam sj_" },
	{ "basebuilder", "bb_ basebuilder" },
	{ "paintball",   "pb_ paintball cspaintball" },
	{ "knife",       "ka_ knife 35hp" },
	{ "grenadewar",  "he_" },
	{ "awp",         "awp_" },
	{ "scoutz",      "scoutz scout" },
	{ "pistols",     "aim_ fy_ pistol" },
	{ "deagle",      "aim_ fy_ deagle" },
	{ "classic",     "de_ cs_ as_" },
	{ "war3",        "de_ cs_" },
	{ "shero",       "de_ cs_" }
}

// P5: everyday maps a mode is also made for, by exact name, besides its own (br_*, ls_*): its map
// votes keep to these and its own, never the everyday filler (the app's Play page lists the same)
new const MODE_ALSO[][][] =
{
	{ "br",        "de_aztec cs_italy de_dust2 de_inferno de_train" },
	{ "laststand", "de_dust2 de_inferno de_nuke de_aztec cs_office" }
}

// Escape maps from before the ze_ prefix, named zm_ (the app's zm_escape.rs KNOWN; it also finds
// others by their entities and switches to them in Zombie Escape explicitly, gm_mode ze <map>)
new const ZM_ESCAPE_MAPS[] = "zm_osprey_escape"

bool:zm_escape_map(const map[])
{
	if (!equali(map, "zm_", 3))
		return false
	if (containi(map, "escape") >= 0)
		return true
	new tok[32], pos
	while ((pos = argparse(ZM_ESCAPE_MAPS, pos, tok, charsmax(tok))) != -1)
		if (equali(map, tok))
			return true
	return false
}

// The MODE_ALSO entry of this mode or its family (br_duo, br_squads: br), or -1
also_of(const id[])
{
	for (new i = 0; i < sizeof MODE_ALSO; i++)
		if (mode_family(MODE_ALSO[i][0], id))
			return i
	return -1
}

bool:also_fits(a, const map[])
{
	new tok[32], pos
	while ((pos = argparse(MODE_ALSO[a][1], pos, tok, charsmax(tok))) != -1)
		if (equali(map, tok))
			return true
	return false
}

// Modes that only work on maps made for them: never offered on an everyday map
new const MAP_MODES[][] = { "kreedz", "surf", "soccerjam", "basebuilder", "deathrun", "deathrace", "fun", "race", "jailbreak" }
// Modes with a look of their own: their maps aren't everyday maps for other modes
new const THEMED_MODES[][] = { "zombie", "zp5", "ze", "hns", "hns_chase", "paintball" }

bool:needs_maps(const id[])
{
	for (new i = 0; i < sizeof MAP_MODES; i++)
		if (equali(id, MAP_MODES[i]))
			return true
	return false
}

bool:name_fits(const id[], const map[])
{
	new tok[24], pos
	for (new i = 0; i < sizeof MODE_PREFIXES; i++)
	{
		if (!equali(id, MODE_PREFIXES[i][0]))
			continue
		pos = 0
		while ((pos = argparse(MODE_PREFIXES[i][1], pos, tok, charsmax(tok))) != -1)
			if (equali(map, tok, strlen(tok)))
				return true
	}
	return false
}

// mappresets.ini, read once per look-up: patterns and the mode id each one picks
read_preset_list(Array:pats, Array:ids)
{
	new line[128], pattern[64], id[32]
	new f = fopen(fmt("%s/gamemodes/mappresets.ini", g_CfgDir), "rt")
	if (!f)
		return
	while (fgets(f, line, charsmax(line)))
	{
		trim(line)
		if (!line[0] || line[0] == ';' || line[0] == '/')
			continue
		pattern[0] = id[0] = 0
		parse(line, pattern, charsmax(pattern), id, charsmax(id))
		if (pattern[0] && id[0])
		{
			ArrayPushString(pats, pattern)
			ArrayPushString(ids, id)
		}
	}
	fclose(f)
}

// The mode id a map preset gives this map ("" for none)
preset_id_of(Array:pats, Array:ids, const map[], out[], len)
{
	new pattern[64]
	out[0] = 0
	for (new i = 0; i < ArraySize(pats); i++)
	{
		ArrayGetString(pats, i, pattern, charsmax(pattern))
		new plen = strlen(pattern)
		if ((plen && pattern[plen - 1] == '*') ? equali(map, pattern, plen - 1) : equali(map, pattern))
		{
			ArrayGetString(ids, i, out, len)
			return
		}
	}
}

// Made for this mode: its map preset says so, or (no preset) its name fits the mode
bool:made_for(const id[], const map[], Array:pats, Array:ids)
{
	new preset[32]
	preset_id_of(pats, ids, map, preset, charsmax(preset))
	if (preset[0])
		return mode_family(preset, id) // W3: br_ maps suit br_duo and br_squads too
	return name_fits(id, map)
}

// W3: a mode and its variants ("br", "br_duo", "br_squads") are one family for map presets
bool:mode_family(const base[], const id[]) // W3
{ // W3
	new n = strlen(base) // W3
	return equali(base, id) || (equali(id, base, n) && id[n] == '_') // W3
} // W3

// Made for a mode that needs its own maps, or one with its own look
bool:special_map(const map[], Array:pats, Array:ids)
{
	for (new i = 0; i < sizeof MAP_MODES; i++)
		if (made_for(MAP_MODES[i], map, pats, ids))
			return true
	for (new i = 0; i < sizeof THEMED_MODES; i++)
		if (made_for(THEMED_MODES[i], map, pats, ids))
			return true
	return false
}

// Maps in a list file (one per line, ; and // comments, a .bsp ending is fine)
read_map_file(const path[], Array:into)
{
	new f = fopen(path, "rt")
	if (!f)
		return
	new line[64], map[32]
	while (fgets(f, line, charsmax(line)))
	{
		trim(line)
		if (!line[0] || line[0] == ';' || line[0] == '/')
			continue
		parse(line, map, charsmax(map))
		new len = strlen(map)
		if (len > 4 && equali(map[len - 4], ".bsp"))
			map[len - 4] = 0
		if (map[0] && is_map_valid(map))
			ArrayPushString(into, map)
	}
	fclose(f)
}

add_suited(const map[], bool:nav, Array:withNav, Array:without, Trie:seen, Trie:hidden)
{
	new key[32]
	copy(key, charsmax(key), map)
	strtolower(key)
	if (TrieKeyExists(seen, key) || TrieKeyExists(hidden, key))
		return
	TrieSetCell(seen, key, 1)
	ArrayPushString(nav ? withNav : without, map)
}

// The maps that suit a mode, added to `out`: the host's rotation for the mode, else the
// mode's own map list (maps/<id>.txt), else maps made for it (map presets, then names);
// a mode that plays anywhere also gets everyday maps when few are made for it. Maps bots
// know come first, the rest only when fewer than two do. Hidden maps never. Returns how many.
mode_maps(mode, Array:out)
{
	if (mode < 0 || mode >= g_ModeCount || out == Invalid_Array)
		return 0
	new Float:now = get_gametime()
	if (g_Maps == Invalid_Array || now < g_MapsAt || now - g_MapsAt > 60.0)
		build_maps()
	new id[32], map[32], key[32]
	copy(id, charsmax(id), g_ModeId[mode])
	new Trie:hidden = TrieCreate(), Trie:seen = TrieCreate()
	new Array:list = ArrayCreate(32), Array:withNav = ArrayCreate(32), Array:without = ArrayCreate(32)
	list_read("hidden_maps.txt", list)
	for (new i = 0; i < ArraySize(list); i++)
	{
		ArrayGetString(list, i, key, charsmax(key))
		strtolower(key)
		TrieSetCell(hidden, key, 1)
	}
	ArrayClear(list)
	read_map_file(fmt("%s/rotation_%s.txt", g_DataDir, id), list)
	if (!ArraySize(list))
		read_map_file(fmt("%s/gamemodes/maps/%s.txt", g_CfgDir, id), list)
	for (new i = 0; i < ArraySize(list); i++)
	{
		ArrayGetString(list, i, map, charsmax(map))
		add_suited(map, has_nav(map), withNav, without, seen, hidden)
	}
	if (!ArraySize(withNav) && !ArraySize(without))
	{
		new also = also_of(id) // P5
		new Array:pats = ArrayCreate(64), Array:ids = ArrayCreate(32)
		read_preset_list(pats, ids)
		for (new i = 0; i < ArraySize(g_Maps); i++)
		{
			ArrayGetString(g_Maps, i, map, charsmax(map))
			if (made_for(id, map, pats, ids) || (also >= 0 && also_fits(also, map)) || (equali(id, "ze") && zm_escape_map(map)))
				add_suited(map, bool:ArrayGetCell(g_MapNav, i), withNav, without, seen, hidden)
		}
		if (!needs_maps(id) && also < 0 && ArraySize(withNav) < 3)
		{
			for (new i = 0; i < ArraySize(g_Maps); i++)
			{
				ArrayGetString(g_Maps, i, map, charsmax(map))
				if (ArrayGetCell(g_MapNav, i) && !special_map(map, pats, ids))
					add_suited(map, true, withNav, without, seen, hidden)
			}
		}
		ArrayDestroy(pats)
		ArrayDestroy(ids)
	}
	new before = ArraySize(out)
	for (new i = 0; i < ArraySize(withNav); i++)
	{
		ArrayGetString(withNav, i, map, charsmax(map))
		if (mode_fits_map(mode, map))
			ArrayPushString(out, map)
	}
	if (ArraySize(withNav) < 2)
		for (new i = 0; i < ArraySize(without); i++)
		{
			ArrayGetString(without, i, map, charsmax(map))
			if (mode_fits_map(mode, map))
				ArrayPushString(out, map)
		}
	TrieDestroy(hidden)
	TrieDestroy(seen)
	ArrayDestroy(list)
	ArrayDestroy(withNav)
	ArrayDestroy(without)
	return ArraySize(out) - before
}

// gm_modes_rotation(const id[], Array:out): for a mode played on maps made for it (Deathrun,
// Base Builder, Kreedz, Surf, SoccerJam, the zombie modes, Hide and Seek, Paintball), the maps
// that suit it, as its rotation when the host gave it none; 0 for a mode that plays on everyday
// maps (the game's map cycle serves those) or an unknown one
public n_modes_rotation(plugin, params)
{
	new id[32]
	get_string(1, id, charsmax(id))
	new mode = find_mode(id)
	if (mode < 0)
		return 0
	new bool:themed
	for (new i = 0; i < sizeof THEMED_MODES; i++)
		if (equali(id, THEMED_MODES[i]))
			themed = true
	if (!themed && !needs_maps(id))
		return 0
	return mode_maps(mode, Array:get_param(2))
}

// gm_modes_count()
public n_modes_count(plugin, params)
{
	return g_ModeCount
}

// gm_modes_info(mode, id[], idlen, name[], namelen)
public n_modes_info(plugin, params)
{
	new i = get_param(1)
	if (i < 0 || i >= g_ModeCount)
		return 0
	set_string(2, g_ModeId[i], get_param(3))
	set_string(4, g_ModeName[i], get_param(5))
	return 1
}

// gm_modes_group(mode): the group it's listed under (ls_modegroups.inc: LS_GROUP_ID), -1 none
public n_modes_group(plugin, params)
{
	new i = get_param(1)
	if (i < 0 || i >= g_ModeCount)
		return -1
	return g_ModeGroup[i]
}

// gm_modes_current(): the mode playing now (-1 in a Tour of Duty match)
public n_modes_current(plugin, params)
{
	return g_Career ? -1 : g_Cur
}

// gm_modes_maps(mode, Array:out): adds the maps that suit the mode, returns how many
public n_modes_maps(plugin, params)
{
	return mode_maps(get_param(1), Array:get_param(2))
}

bool:vote_target_ok(mode, const map[])
{
	return !g_Career && mode >= 0 && mode < g_ModeCount && map[0] && is_map_valid(map)
}

// gm_modes_go(mode, map): switch now, the same way as the menu and the app
public n_modes_go(plugin, params)
{
	new mode = get_param(1), map[32]
	get_string(2, map, charsmax(map))
	if (!vote_target_ok(mode, map))
		return 0
	do_go(mode, map)
	return 1
}

// gm_modes_next(mode, map): the map (and mode) for when this map ends. The map goes in
// amx_nextmap, which nextmap.amxx changes to; the mode is put in place as the map ends.
public n_modes_next(plugin, params)
{
	new mode = get_param(1), map[32]
	get_string(2, map, charsmax(map))
	if (!vote_target_ok(mode, map))
		return 0
	g_NextMode = mode == g_Cur ? -1 : mode
	g_NextByRotation = params >= 3 && get_param(3) != 0
	copy(g_NextMap, charsmax(g_NextMap), map)
	if (get_cvar_pointer("amx_nextmap"))
		set_cvar_string("amx_nextmap", map)
	// CZ reads the bot personalities when the next map loads
	apply_botstyle_for(mode, map, mode == g_Cur)
	return 1
}

// The map is ending: a mode a vote picked starts with the next map, if that's still the
// voted map (a change made since, or one to another map, keeps the mode)
apply_next_mode()
{
	if (g_NextMode < 0 || g_Career)
		return
	new next[32]
	if (get_cvar_pointer("amx_nextmap"))
		get_cvar_string("amx_nextmap", next, charsmax(next))
	if (equali(next, g_NextMap))
	{
		write_mode_plugins(g_NextMode)
		// an explicit choice wins over map presets
		write_data_line("lastmap.txt", g_NextMap)
		write_data_line("premode.txt", "")
		set_reload_note(g_NextByRotation ? "GM_NOTE_ROTATION" : "GM_NOTE_VOTED", mode_mark(g_NextMode))
		write_data_line("reloadnote.txt", g_ReloadNoteFile)
	}
	g_NextMode = -1
}

// ---------------------------------------------------------------------------------------
// Bots learning a map (the game's BotProgress message: 0 draw <percent> <title>, 1 start
// <title>, 2 hide): shown as a plain line on screen, and in the app's status
// ---------------------------------------------------------------------------------------

public msg_botprogress(msgid, dest, ent)
{
	new kind = get_msg_arg_int(1)
	new title[48]
	if (kind != 2)
		g_LearnSeen = true
	if (kind == 2)
	{
		g_LearnPct = -1
		g_LearnStep[0] = 0
		return PLUGIN_HANDLED
	}
	get_msg_arg_string(kind == 0 ? 3 : 2, title, charsmax(title))
	// (g_LearnStep goes to the app in English; the screen shows the player's language)
	new stepkey[24] = "GM_LEARN_STEP_WALK"
	if (containi(title, "Hiding") != -1)
	{
		copy(g_LearnStep, charsmax(g_LearnStep), "finding hiding spots")
		copy(stepkey, charsmax(stepkey), "GM_LEARN_STEP_HIDING")
	}
	else if (containi(title, "Approach") != -1)
	{
		copy(g_LearnStep, charsmax(g_LearnStep), "working out the approaches")
		copy(stepkey, charsmax(stepkey), "GM_LEARN_STEP_APPROACH")
	}
	else
		copy(g_LearnStep, charsmax(g_LearnStep), "walking the map")
	g_LearnPct = kind == 0 ? clamp(get_msg_arg_int(2), 0, 100) : 0
	// (on screen at most twice a second)
	new Float:now = get_gametime()
	if (now - g_LearnShownAt >= 0.5)
	{
		g_LearnShownAt = now
		set_hudmessage(233, 210, 120, -1.0, 0.30, 0, 0.0, 1.2, 0.0, 0.1, -1)
		for (new p = 1; p <= MaxClients; p++)
		{
			if (!is_user_connected(p) || is_user_bot(p))
				continue
			new step[64]
			formatex(step, charsmax(step), "%L", p, stepkey)
			show_hudmessage(p, "%L", p, "GM_HUD_LEARNING", step, g_LearnPct)
		}
	}
	return PLUGIN_HANDLED
}

// ---- bot friends (docs/notes/BotFriends.md) --------------------------------------------
// The app writes botfriends.ini and friends_profiles.db (the invited friends' bot profile blocks)
// in data/gamemodes. With someone invited, bots load from BotProfile_Friends.db: those blocks
// in front of the file the game would have loaded (composed here for later maps; the app does
// the first). At map start the invited friends join by name (bot_add "<name>"), and before each
// round a friend set to play with you or against you is moved to that side. Never in a Career
// match or CZ's own Career; friends play at their own level (their blocks, nothing added here).


new g_FrName[LSF_MAX][32], g_FrInv[LSF_MAX], g_FrTeam[LSF_MAX], g_FrAlways[LSF_MAX], g_FrKind[LSF_MAX], g_FrCount
new g_FrAdd[LSF_MAX], g_FrAddN, g_FrTries

// Plain team modes, where who's on which side doesn't matter to the mode (gm_pubserver's clans list)
new const FRIEND_TEAM_MODES[][] = { "classic", "csdm", "gungame_team", "gungame_solo", "knife", "grenadewar", "pistols", "deagle", "awp", "scoutz", "paintball", "war3", "shero", "fun" }

bool:friends_team_mode()
{
	if (g_Cur < 0)
		return false
	for (new i = 0; i < sizeof FRIEND_TEAM_MODES; i++)
		if (equal(g_ModeId[g_Cur], FRIEND_TEAM_MODES[i]))
			return true
	return false
}

friends_profiles_path(out[], len)
{
	formatex(out, len, "%s/friends_profiles.db", g_DataDir)
}

// Someone invited, their profiles written, and not a Career match: friends come to this game
bool:friends_on()
{
	if (g_Career || ls_career_on())
		return false
	g_FrCount = lsf_load(g_FrName, g_FrInv, g_FrTeam, g_FrAlways, g_FrKind)
	new bool:any
	for (new i = 0; i < g_FrCount; i++)
		if (g_FrInv[i])
			any = true
	if (!any)
		return false
	new path[192]
	friends_profiles_path(path, charsmax(path))
	return bool:file_exists(path)
}

// With friends invited: BotProfile_Friends.db made from base (rewritten only when it would
// change) and its name in out; false (out untouched) without friends
bool:friends_profile(const base[], out[], len)
{
	if (!friends_on())
		return false
	new style[96]
	copy(style, charsmax(style), base)
	if (!style[0] || equali(style, FRIENDS_DB) || !file_exists(style, true))
		copy(style, charsmax(style), "BotProfile.db")
	if (!friends_compose(style))
		return false
	copy(out, len, FRIENDS_DB)
	return true
}

// The file's lines as they should be: "// friends + <style>", friends_profiles.db, a blank line,
// the style's file. Compared with what's there first, so a map change rewrites it only when
// the invites or the style changed
bool:friends_compose(const style[])
{
	new src[192], header[96]
	friends_profiles_path(src, charsmax(src))
	formatex(header, charsmax(header), "// friends + %s", style)
	if (friends_same(header, src, style))
		return true
	new fs = fopen(src, "rt")
	if (!fs)
		return false
	new fb = fopen(style, "rt", true)
	new fo = fopen(FRIENDS_DB, "wt")
	if (!fo)
	{
		fclose(fs)
		if (fb)
			fclose(fb)
		log_amx("Friends: can't write %s", FRIENDS_DB)
		return false
	}
	static line[512]
	fprintf(fo, "%s^n", header)
	while (fgets(fs, line, charsmax(line)))
	{
		friends_chomp(line)
		fprintf(fo, "%s^n", line)
	}
	fprintf(fo, "^n")
	if (fb)
	{
		while (fgets(fb, line, charsmax(line)))
		{
			friends_chomp(line)
			fprintf(fo, "%s^n", line)
		}
		fclose(fb)
	}
	fclose(fo)
	fclose(fs)
	log_amx("Friends: wrote %s (friends + %s)", FRIENDS_DB, style)
	return true
}

bool:friends_same(const header[], const src[], const style[])
{
	new fo = fopen(FRIENDS_DB, "rt")
	if (!fo)
		return false
	static have[512], want[512]
	new bool:same = friends_next(fo, have, charsmax(have)) && equal(have, header)
	for (new part = 0; part < 3 && same; part++)
	{
		if (part == 1)
		{
			same = friends_next(fo, have, charsmax(have)) && !have[0]
			continue
		}
		new f = part == 0 ? fopen(src, "rt") : fopen(style, "rt", true)
		if (!f)
			continue
		while (same && fgets(f, want, charsmax(want)))
		{
			friends_chomp(want)
			same = friends_next(fo, have, charsmax(have)) && equal(have, want)
		}
		fclose(f)
	}
	// (and nothing after)
	if (same && friends_next(fo, have, charsmax(have)))
		same = false
	fclose(fo)
	return same
}

bool:friends_next(f, out[], len)
{
	out[0] = 0
	if (!fgets(f, out, len))
		return false
	friends_chomp(out)
	return true
}

friends_chomp(s[])
{
	new n = strlen(s)
	while (n > 0 && (s[n - 1] == '^n' || s[n - 1] == '^r'))
		s[--n] = 0
}

bool:friend_in_game(i)
{
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_connected(id) && is_user_bot(id) && lsf_match(id, g_FrName, g_FrCount) == i)
			return true
	return false
}

// Map start: the invited friends not here yet join by name. The bot count goes down by as many
// first (bot_add puts it back up by one each), so it still says how many bots there are
public task_friends_invite()
{
	if (g_Reloading || navbatch_active() || !friends_on())
		return
	// the bots came from another file (the reload to load it hasn't happened): no blocks to add from
	if (!equali(g_ProfileLoaded, FRIENDS_DB))
	{
		log_amx("Friends: bots loaded %s, not %s - nobody brought in", g_ProfileLoaded, FRIENDS_DB)
		return
	}
	new map[32]
	get_mapname(map, charsmax(map))
	if (!has_nav(map))
		return
	// a listen server: not before its host is in (the game keeps player 1 for them)
	if (!is_dedicated_server() && !get_playersnum_ex(GetPlayers_ExcludeBots))
	{
		if (++g_FrTries < 90)
			set_task(1.0, "task_friends_invite", TASK_FRIENDS)
		return
	}
	new target = bot_quota_target(), q = get_cvar_num("bot_quota")
	if (target <= 0)
		return
	// always-bring first, then the rest, in the list's order; never more than the bot count
	g_FrAddN = 0
	for (new pass = 0; pass < 2; pass++)
		for (new i = 0; i < g_FrCount && g_FrAddN < target; i++)
			if (g_FrInv[i] && (pass == 0) == (g_FrAlways[i] != 0) && !friend_in_game(i))
				g_FrAdd[g_FrAddN++] = i
	if (!g_FrAddN)
		return
	new bots = get_playersnum_ex(GetPlayers_ExcludeHuman)
	new mode[12]
	get_cvar_string("bot_quota_mode", mode, charsmax(mode))
	if (equali(mode, "match"))
	{
		// (per person: the count isn't bots, so it's set back as it was after the adds)
		friends_add_now()
		server_cmd("bot_quota %d", q)
		return
	}
	if (target == q && bots + g_FrAddN > q)
	{
		// the bots are in already: some leave first, then the friends take their places
		server_cmd("bot_quota %d", q - g_FrAddN)
		set_task(1.0, "task_friends_add", TASK_FRIENDS_ADD)
		return
	}
	// (bots still joining, or joining a few at a time: the full count, with the friends in it)
	server_cmd("bot_quota %d", target - g_FrAddN)
	friends_add_now()
}

public task_friends_add()
{
	friends_add_now()
}

friends_add_now()
{
	new you = lsf_you()
	new yt = you ? get_user_team(you) : 0
	new bool:teams = friends_team_mode() && !get_cvar_num("gm_scrim_phase")
	// the sides as they are (the game kicks a bot from a side two or more bigger than the other,
	// and the newest could be a friend): each friend goes where it should, and a bot that isn't
	// a friend changes sides first if that side would be two bigger
	new on[3]
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_connected(id) && (get_user_team(id) == 1 || get_user_team(id) == 2))
			on[get_user_team(id)]++
	for (new k = 0; k < g_FrAddN; k++)
	{
		new i = g_FrAdd[k]
		new cmd[12] = "bot_add"
		if (teams)
		{
			new want = (g_FrTeam[i] != LSF_RANDOM && (yt == 1 || yt == 2)) ? (g_FrTeam[i] == LSF_WITH ? yt : 3 - yt) : (on[1] <= on[2] ? 1 : 2)
			if (on[want] >= on[3 - want] + 1 && friends_make_room(want, you))
			{
				on[want]--
				on[3 - want]++
			}
			on[want]++
			copy(cmd, charsmax(cmd), want == 1 ? "bot_add_t" : "bot_add_ct")
		}
		new name[32]
		copy(name, charsmax(name), g_FrName[i])
		replace_all(name, charsmax(name), "^"", "")
		replace_all(name, charsmax(name), ";", "")
		// (nor a control character: a line break would start a second console command too)
		for (new c = 0; name[c]; c++)
			if (name[c] > 0 && name[c] < 32)
				name[c] = ' '
		server_cmd("%s ^"%s^"", cmd, name)
		log_amx("Friends: bringing %s (%s)", name, cmd)
	}
	g_FrAddN = 0
}

// A bot that isn't a friend (nor you) goes from that side to the other (a dead one first; a living
// one starts again at its new side's spawn: the map has only just started)
bool:friends_make_room(team, you)
{
	new pick
	for (new pass = 0; pass < 2 && !pick; pass++)
		for (new id = 1; id <= MaxClients && !pick; id++)
			if (id != you && is_user_connected(id) && is_user_bot(id) && get_user_team(id) == team
				&& lsf_match(id, g_FrName, g_FrCount) < 0 && (pass == 1 || !is_user_alive(id)))
				pick = id
	if (!pick)
		return false
	cs_set_user_team(pick, team == 1 ? CS_TEAM_CT : CS_TEAM_T)
	if (is_user_alive(pick))
		ExecuteHamB(Ham_CS_RoundRespawn, pick)
	return true
}

// Just before a round: a friend who plays with you (or against you) on the wrong side swaps with
// a bot that isn't a friend on the side it wants, so team sizes stay (as gm_pubserver's clans).
// Only the dead move; plain team modes only, never in a match, a scrim or a Career
public task_friends_team()
{
	if (g_Career || ls_career_on() || get_cvar_num("gm_scrim_phase") || !friends_team_mode())
		return
	new you = lsf_you()
	if (!you)
		return
	new CsTeams:yt = cs_get_user_team(you)
	if (yt != CS_TEAM_T && yt != CS_TEAM_CT)
		return
	g_FrCount = lsf_load(g_FrName, g_FrInv, g_FrTeam, g_FrAlways, g_FrKind)
	if (!g_FrCount)
		return
	new fr[33]
	for (new id = 1; id <= MaxClients; id++)
		fr[id] = (is_user_connected(id) && is_user_bot(id)) ? lsf_match(id, g_FrName, g_FrCount) : -1
	for (new a = 1; a <= MaxClients; a++)
	{
		if (fr[a] < 0 || g_FrTeam[fr[a]] == LSF_RANDOM || a == you || is_user_alive(a))
			continue
		new CsTeams:ta = cs_get_user_team(a)
		if (ta != CS_TEAM_T && ta != CS_TEAM_CT)
			continue
		new CsTeams:want = g_FrTeam[fr[a]] == LSF_WITH ? yt : (yt == CS_TEAM_T ? CS_TEAM_CT : CS_TEAM_T)
		if (ta == want)
			continue
		new name[32]
		get_user_name(a, name, charsmax(name))
		// a bot that isn't a friend on that side takes this one's place
		new swapped
		for (new c = 1; c <= MaxClients && !swapped; c++)
		{
			if (c == a || c == you || fr[c] >= 0 || !is_user_connected(c) || !is_user_bot(c) || is_user_alive(c) || cs_get_user_team(c) != want)
				continue
			cs_set_user_team(a, want)
			cs_set_user_team(c, ta)
			swapped = c
		}
		// nobody to swap with: moved anyway when that side is two or more short
		if (!swapped)
		{
			new onT, onCT
			for (new p = 1; p <= MaxClients; p++)
				if (is_user_connected(p))
					switch (cs_get_user_team(p))
					{
						case CS_TEAM_T: onT++
						case CS_TEAM_CT: onCT++
					}
			if ((want == CS_TEAM_T ? onT : onCT) + 1 < (ta == CS_TEAM_T ? onT : onCT))
			{
				cs_set_user_team(a, want)
				swapped = -1
			}
		}
		if (swapped)
			log_amx("Friends: %s moved to %s (%s you)", name, want == CS_TEAM_T ? "T" : "CT", g_FrTeam[fr[a]] == LSF_WITH ? "with" : "against")
	}
}
