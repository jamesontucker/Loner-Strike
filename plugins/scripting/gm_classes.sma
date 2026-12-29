/*
 * gm_classes.sma - Loner-Strike's player classes (Class Studio; docs/CLASSES.md §2-§4).
 *
 * A class is a player model, stats (health, armor, speed, gravity, jump, knockback taken),
 * weapons given, allowed and forbidden, up to 16 abilities on the game's own keys (and a quick
 * menu for the rest) with cooldowns and uses, and passive triggers. Server side only: players need nothing but the
 * files the server sends.
 *
 *   addons/amxmodx/configs/gamemodes/classes.ini          the classes (made in Class Studio)
 *   addons/amxmodx/configs/gamemodes/<mode>.classes.ini   how this mode hands them out:
 *                                                         pick/when/change, then <class> <any|t|ct>
 *
 * No <mode>.classes.ini: the mode offers no classes.
 *
 * A class is in a game only when something there hands it out: the mode's file offers it (or its
 * also = line names it: classes the mode's own logic sets, Game Mode Studio's Set Class; also = *
 * for any), or this map's class changers and classes= keys name it (the map's own entities and its
 * map packs). Only those load their files (models, sounds, effect sprites); lsc_set, api_set and
 * the menus take only those. The rest are left out of the game entirely.
 *
 * Keys: flashlight (impulse 100), nightvision, spray (impulse 201), use_hold (hold use 0.4 s on
 * nothing usable), jump_air (jump in the air), passive (on at spawn), menu (the ability menu).
 * A key holds one ability: a second one on it, and every one with key = menu (the default from
 * ability4 on), is on the ability menu. Its key is menu_key (use_hold, nightvision, spray or
 * flashlight), else the first of those no ability is on, else use_hold (whose ability then is in
 * the menu too); say /abilities and ls_abilities open it as well. ls_ability <1-16> and say
 * /ability <1-16> work for anyone who binds their own keys. say /class or class: the class menu.
 *
 * Tests: lsc_set <#id|name> <class|none>, lsc_use <#id|name> <slot>, lsc_list [class] (a
 * class: its abilities and the keys they ended up on), lsc_reload (the
 * mode's file again; classes.ini itself is read at map start, its files precached then),
 * lsc_debug 1 (a log line per ability, refusal, HUD change, bot choice and stat applied).
 *
 * Forwards and callfunc API: include/ls_classes.inc.
 */

#include <amxmodx>
#include <amxmisc>
#include <fakemeta>
#include <hamsandwich>
#include <cstrike>
#include <fun>
#include <engine>
#include <ls_lang>
#include <ls_fx>
#define LSAB_HOST_HURT
#include <ls_abilities>
#include <ls_classes>

#pragma semicolon 1
/* (blasts that set off blasts run inside each other, and a mode's On Ability Used may use the next) */
#pragma dynamic 32768

#define PLUGIN  "Loner-Strike Classes"
#define VERSION "0.1"

#define MAX_C       LSC_MAX
#define NAB         (MAX_C * LSC_SLOTS)
#define NTR         (MAX_C * LSC_TRIGGERS)
#define FX_PER      4
#define MAX_GIVE    8
#define TASK_APPLY  7752100
/* an ability that sets off another (a mode's nodes) that sets off another: this deep at most */
#define AB_DEEP     8
/* the ability menu: abilities a page, seconds it stays open */
#define AM_PAGE     7
#define AM_SECS     10.0
#define AM_TITLE    "LSC Abilities"
#define LSW_IMPULSE 47400
#define XO_WEAPON   4
#define XO_PLAYER   5
#define m_LastHitGroup 75
#define m_iId       43
#define m_rgpPlayerItems_Box 34

#define ABI(%1,%2) ((%1) * LSC_SLOTS + (%2))
#define TRI(%1,%2) ((%1) * LSC_TRIGGERS + (%2))

enum { PICK_MENU = 0, PICK_TEAM, PICK_RANDOM, PICK_FORCED };
new const PICK_WORDS[][] = { "menu", "team", "random", "forced" };

/* ---- the classes ---- */
new g_n;
new g_cName[MAX_C][25], g_cDisp[MAX_C][32], g_cDesc[MAX_C][64];
new g_cModel[MAX_C][3][32];                 /* any, t, ct */
new g_cTeam[MAX_C], g_cSide[MAX_C], g_cRole[MAX_C];
new g_cHealth[MAX_C], g_cArmor[MAX_C], g_cHelmet[MAX_C];
new Float:g_cSpeed[MAX_C], Float:g_cGrav[MAX_C], Float:g_cJump[MAX_C], Float:g_cKnock[MAX_C];
new g_cWeapons[MAX_C][160], g_cStrip[MAX_C], g_cAllow[MAX_C][160], g_cForbid[MAX_C][160];
new g_cLow[MAX_C], Float:g_cTimer[MAX_C], g_cLimit[MAX_C], g_cTaste[MAX_C], g_cModes[MAX_C][96], g_cSndPick[MAX_C][64];
/* abilities (class * LSC_SLOTS + slot) */
new g_ab[NAB][LSAB_PER][LsAb], g_abN[NAB], g_abName[NAB][32], g_abKey[NAB], Float:g_abCd[NAB], g_abUses[NAB];
new g_abSnd[NAB][64], g_abFx[NAB][FX_PER][LsFx], g_abFxN[NAB], g_abBot[NAB];
/* the key it ended up on (LSC_KEY_MENU: the ability menu); per class: one past its last ability, how
   many are on keys and in the menu, the menu's key (-1 none; g_cMenuAsk: what the file asks) */
new g_abOn[NAB], g_cLast[MAX_C], g_cKeyed[MAX_C], g_cMenuN[MAX_C], g_cMenuKey[MAX_C], g_cMenuAsk[MAX_C];
/* (bots: how near an enemy must be for it to reach, 0 any; whether it needs an enemy aimed at) */
new Float:g_abReach[NAB], bool:g_abAims[NAB];
/* passive triggers (class * 7 + trigger) */
new g_tr[NTR][LSAB_PER][LsAb], g_trN[NTR], g_trFx[NTR][FX_PER][LsFx], g_trFxN[NTR];

/* ---- this mode ---- */
new g_modeId[32];
new g_offer[MAX_C], g_offerTeam[MAX_C], g_offerOrder[MAX_C], g_nOffer;
new g_pick, g_whenRound, g_changeNow, bool:g_modeFile;
/* the classes in this game (the header: offered, the mode's also =, or named by this map), their count;
   the names, read before classes.ini: the mode file's classes and also = (g_wantMode), also = alone,
   this map's classes= values, and also = * */
new bool:g_cIn[MAX_C], g_nIn;
new g_wantMode[512], g_wantAlso[512], g_wantMap[512], bool:g_wantAll;

/* ---- players ---- */
new g_cls[33] = { -1, ... }, g_next[33] = { -1, ... };
new Float:g_ready[33][LSC_SLOTS], g_used[33][LSC_SLOTS], Float:g_lastUse[33][LSC_SLOTS], Float:g_lastAny[33];
new Float:g_spawnAt[33], bool:g_lowFired[33], Float:g_timerNext[33];
/* (an ability used this life: a change of class waits for the next spawn, so it can't ready them again) */
new bool:g_usedLife[33];
/* (the run speed the fastest class needs: sv_maxspeed is kept at least this high) */
new g_raiseSpeed;
/* (the class was given by the mode or a command, lsc_set / Set Class: a bot keeps it, like a person) */
new bool:g_setBy[33];
new bool:g_useHeld[33], Float:g_useAt[33], bool:g_useDone[33];
new bool:g_wasGround[33], Float:g_kbVel[33][3];
new g_hudText[33][384], Float:g_hudAgain[33], Float:g_hudNext[33];
new g_menuRound[33], g_rolledRound[33];
new Float:g_botWant[33][LSC_SLOTS], Float:g_botNext[33], Float:g_botPause[33][LSC_SLOTS];
new g_hurtBy[33], Float:g_hurtAt[33], g_hurtSlot[33];
new Float:g_saidAt[33];
/* g_susp: the class is off for now (a Jailbreak last request: stock rules); g_lite: Zombie Plague
   sets the stats (model, health, speed, gravity, knockback), the class adds the rest (gm_lsczp) */
new bool:g_susp[33], bool:g_lite[33], bool:g_modelSet[33];
/* the menu a class changer opened (ls_class_changer): its classes= list, and that it applies now */
new g_menuOnly[33][160], bool:g_menuStation[33];
/* giving the class's weapons right now (api_giving: a mode's own pickup rules let them pass) */
new bool:g_giving[33];
/* the class the brain knows for creature hates = class:<name> (ls_creature class; brain ls_creature_ver 4+) */
new g_pub[33] = { -1, ... }, bool:g_brainClass;
new g_trDepth, g_abDepth, g_curSlot = -1, bool:g_powers;
/* bots with more than three abilities: the pause after one, and when each way of use (LSC_BOT_*) last was */
new Float:g_botGap[33], Float:g_botKind[33][LSC_BOTS];
/* the ability menu: its menu id, and each player's page, when it closes, redraws, and whose it is */
new g_amId, g_amPage[33], Float:g_amUntil[33], Float:g_amNext[33], g_amCls[33], bool:g_amCooling[33];

new bool:g_freeze, g_round, Float:g_roundAt;
new g_cDebug, g_hudSync, g_fwChosen, g_fwAbility, g_menuCb;
new bool:g_inPrecache;

/* gm_people's traits (bots' taste), optional */
native people_get(id, const key[]);

public plugin_natives()
	set_native_filter("native_filter");

public native_filter(const name[], index, trap)
	return (!trap && equal(name, "people_", 7)) ? PLUGIN_HANDLED : PLUGIN_CONTINUE;

/* ======================================================================================== */
/* ---- reading the files ---- */

stock read_mode_id()
{
	new path[128];
	get_localinfo("amxx_datadir", path, charsmax(path));
	if (!path[0])
		copy(path, charsmax(path), "addons/amxmodx/data");
	add(path, charsmax(path), "/gamemodes/current.txt");
	g_modeId[0] = 0;
	new f = fopen(path, "rt");
	if (!f)
		return;
	fgets(f, g_modeId, charsmax(g_modeId));
	fclose(f);
	trim(g_modeId);
	strtolower(g_modeId);
}

stock config_path(out[], len, const file[])
{
	get_localinfo("amxx_configsdir", out, len);
	if (!out[0])
		copy(out, len, "addons/amxmodx/configs");
	format(out, len, "%s/gamemodes/%s", out, file);
}

/* (a file full of mistakes: the first 20 are logged) */
new g_badSaid;

/* cuts a line at ; # or // (a value never holds them: the same rule as weapons.ini) */
stock cut_comment(line[])
{
	/* (Notepad's UTF-8 mark at the start of a file) */
	if ((line[0] & 0xFF) == 0xEF && (line[1] & 0xFF) == 0xBB && (line[2] & 0xFF) == 0xBF)
		line[0] = line[1] = line[2] = ' ';
	for (new i = 0; line[i]; i++)
	{
		if (line[i] == ';' || line[i] == '#' || (line[i] == '/' && line[i + 1] == '/'))
		{
			line[i] = 0;
			break;
		}
	}
	trim(line);
}

stock bool:valid_name(const n[])
{
	if (!n[0] || strlen(n) > 24)
		return false;
	for (new i = 0; n[i]; i++)
		if (!(('a' <= n[i] <= 'z') || ('0' <= n[i] <= '9') || n[i] == '_'))
			return false;
	return true;
}

stock bool:has_control(const v[])
{
	for (new i = 0; v[i]; i++)
		if (0 < v[i] < 32 || v[i] == 127)
			return true;
	return false;
}

/* shown text: no " ; % [ ] = | (INI and format injection) */
stock bool:shown_ok(const v[])
{
	for (new i = 0; v[i]; i++)
		if (v[i] == '"' || v[i] == ';' || v[i] == '%' || v[i] == '[' || v[i] == ']' || v[i] == '=' || v[i] == '|')
			return false;
	return true;
}

/* a relative game path: no .. no \ no : */
stock bool:safe_path(const p[])
	return p[0] && containi(p, "..") < 0 && contain(p, "\") < 0 && contain(p, ":") < 0 && p[0] != '/';

stock word_index(const value[], const words[][], n, keep)
{
	for (new i = 0; i < n; i++)
		if (equali(value, words[i]))
			return i;
	return keep;
}

stock Float:clampf(Float:v, Float:lo, Float:hi)
	return v < lo ? lo : (v > hi ? hi : v);

stock defaults(c, const name[])
{
	copy(g_cName[c], charsmax(g_cName[]), name);
	copy(g_cDisp[c], charsmax(g_cDisp[]), name);
	g_cDesc[c][0] = 0;
	for (new k = 0; k < 3; k++)
		g_cModel[c][k][0] = 0;
	g_cTeam[c] = 0;
	g_cSide[c] = 0;
	g_cRole[c] = 0;
	g_cHealth[c] = 100;
	g_cArmor[c] = 0;
	g_cHelmet[c] = 0;
	g_cSpeed[c] = 1.0;
	g_cGrav[c] = 1.0;
	g_cJump[c] = 1.0;
	g_cKnock[c] = 1.0;
	g_cWeapons[c][0] = 0;
	g_cStrip[c] = 0;
	g_cAllow[c][0] = 0;
	g_cForbid[c][0] = 0;
	g_cLow[c] = 30;
	g_cTimer[c] = 10.0;
	g_cLimit[c] = 0;
	g_cTaste[c] = LSC_TASTE_ASSAULT;
	g_cModes[c][0] = 0;
	g_cSndPick[c][0] = 0;
	g_cMenuAsk[c] = -1;
	for (new s = 0; s < LSC_SLOTS; s++)
	{
		new i = ABI(c, s);
		g_abN[i] = 0;
		formatex(g_abName[i], charsmax(g_abName[]), "Ability %d", s + 1);
		g_abKey[i] = s == 0 ? LSC_KEY_FLASHLIGHT : (s == 1 ? LSC_KEY_NIGHTVISION : (s == 2 ? LSC_KEY_SPRAY : LSC_KEY_MENU));
		g_abCd[i] = 10.0;
		g_abUses[i] = 0;
		g_abSnd[i][0] = 0;
		g_abFxN[i] = 0;
		g_abBot[i] = -1;
	}
	for (new t = 0; t < LSC_TRIGGERS; t++)
	{
		g_trN[TRI(c, t)] = 0;
		g_trFxN[TRI(c, t)] = 0;
	}
}

stock refuse(c, const key[], const why[])
	log_amx("[classes] %s: %s refused (%s)", g_cName[c], key, why);

/* a sound under sound/ that's there (stock pak files count) */
stock bool:sound_ok(const p[])
{
	if (!safe_path(p) || strlen(p) > 63)
		return false;
	new full[80];
	formatex(full, charsmax(full), "sound/%s", p);
	if (file_exists(full, true))
		return true;
	/* a dedicated server has none of the game's own sounds (the players have them, in the game's
	   own files): one in the game's own folders is taken as one of those */
	return is_dedicated_server() && stock_sound(p);
}

stock bool:stock_sound(const p[])
{
	static const DIRS[][] = { "agrunt/", "ambience/", "apache/", "aslave/", "barnacle/", "barney/", "boid/", "bullchicken/",
		"buttons/", "common/", "controller/", "debris/", "doors/", "events/", "fans/", "fvox/", "garg/", "gman/", "gonarch/",
		"hassault/", "headcrab/", "hgrunt/", "holo/", "hornet/", "hostage/", "houndeye/", "ichy/", "items/", "leech/", "misc/",
		"nihilanth/", "plats/", "player/", "radio/", "roach/", "scientist/", "squeek/", "tentacle/", "tride/", "turret/",
		"vox/", "weapons/", "x/", "zombie/" };
	new n = strlen(p);
	if (n < 5 || !equali(p[n - 4], ".wav"))
		return false;
	/* (straight in one of them: the game has no deeper folders there) */
	for (new i = 0; i < sizeof DIRS; i++)
	{
		new d = strlen(DIRS[i]);
		if (n > d && equali(p, DIRS[i], d) && contain(p[d], "/") < 0)
			return true;
	}
	return false;
}

stock set_key(c, const key[], const value[])
{
	if (has_control(value))
	{
		refuse(c, key, "control characters");
		return;
	}
	/* abilityN_* */
	if (equali(key, "ability", 7) && '1' <= key[7] <= '9')
	{
		new at = 7, s = 0;
		while ('0' <= key[at] <= '9' && at < 10)
			s = s * 10 + (key[at++] - '0');
		if (s > LSC_SLOTS)
		{
			if (!key[at] && g_badSaid++ < 20)
				log_amx("[classes] %s: %s left out: %d abilities at most", g_cName[c], key, LSC_SLOTS);
			return;
		}
		new i = ABI(c, s - 1);
		if (!key[at])
		{
			g_abN[i] = lsab_parse(value, g_ab[i], LSAB_PER);
			return;
		}
		if (key[at] != '_')
			return;
		new sub[16];
		copy(sub, charsmax(sub), key[at + 1]);
		if (equali(sub, "name"))
		{
			if (!shown_ok(value) || strlen(value) > 31)
				refuse(c, key, "31 letters, no ^" ; % [ ] = |");
			else if (value[0])
				copy(g_abName[i], charsmax(g_abName[]), value);
		}
		else if (equali(sub, "key"))
			g_abKey[i] = word_index(value, LSC_KEY_WORDS, LSC_KEYS, g_abKey[i]);
		else if (equali(sub, "cd"))
			g_abCd[i] = str_to_float(value);
		else if (equali(sub, "uses"))
			g_abUses[i] = clamp(str_to_num(value), 0, 100);
		else if (equali(sub, "snd"))
		{
			if (!value[0])
				g_abSnd[i][0] = 0;
			else if (!sound_ok(value))
				refuse(c, key, "not a sound file here");
			else
				copy(g_abSnd[i], charsmax(g_abSnd[]), value);
		}
		else if (equali(sub, "fx"))
			g_abFxN[i] = g_inPrecache ? lsfx_parse(value, g_abFx[i], FX_PER) : g_abFxN[i];
		else if (equali(sub, "bot"))
			g_abBot[i] = word_index(value, LSC_BOT_WORDS, LSC_BOTS, -1);
		return;
	}
	if (equali(key, "on_", 3) || equali(key, "fx_", 3))
	{
		new t = word_index(key[3], LSC_TR_WORDS, LSC_TRIGGERS, -1);
		if (t < 0)
			return;
		new i = TRI(c, t);
		if (key[0] == 'o' || key[0] == 'O')
			g_trN[i] = lsab_parse(value, g_tr[i], LSAB_PER);
		else if (g_inPrecache)
			g_trFxN[i] = lsfx_parse(value, g_trFx[i], FX_PER);
		return;
	}
	if (equali(key, "name"))
	{
		if (!shown_ok(value) || strlen(value) > 31)
			refuse(c, key, "31 letters, no ^" ; % [ ] = |");
		else if (value[0])
			copy(g_cDisp[c], charsmax(g_cDisp[]), value);
	}
	else if (equali(key, "desc"))
	{
		if (!shown_ok(value) || strlen(value) > 63)
			refuse(c, key, "63 letters, no ^" ; % [ ] = |");
		else
			copy(g_cDesc[c], charsmax(g_cDesc[]), value);
	}
	else if (equali(key, "model") || equali(key, "model_t") || equali(key, "model_ct"))
	{
		new k = equali(key, "model") ? 0 : (equali(key, "model_t") ? 1 : 2);
		g_cModel[c][k][0] = 0;
		if (!value[0])
			return;
		if (!valid_name(value) && !(strlen(value) <= 31 && safe_path(value) && contain(value, "/") < 0 && contain(value, " ") < 0))
		{
			refuse(c, key, "not a model name");
			return;
		}
		copy(g_cModel[c][k], charsmax(g_cModel[][]), value);
	}
	else if (equali(key, "menu_key"))
	{
		new k = word_index(value, LSC_KEY_WORDS, LSC_KEYS, -1);
		g_cMenuAsk[c] = (0 <= k <= LSC_KEY_USE_HOLD) ? k : -1;
	}
	else if (equali(key, "team"))
		g_cTeam[c] = equali(value, "t") ? 1 : (equali(value, "ct") ? 2 : 0);
	else if (equali(key, "side"))
		g_cSide[c] = equali(value, "human") ? 1 : (equali(value, "zombie") ? 2 : 0);
	else if (equali(key, "role"))
		g_cRole[c] = equali(value, "guard") ? 1 : (equali(value, "prisoner") ? 2 : 0);
	else if (equali(key, "health"))
		g_cHealth[c] = clamp(str_to_num(value), 1, 10000);
	else if (equali(key, "armor"))
		g_cArmor[c] = clamp(str_to_num(value), 0, 255);
	else if (equali(key, "helmet"))
		g_cHelmet[c] = str_to_num(value) ? 1 : 0;
	else if (equali(key, "speed"))
		g_cSpeed[c] = clampf(str_to_float(value), 0.3, 2.0);
	else if (equali(key, "gravity"))
		g_cGrav[c] = clampf(str_to_float(value), 0.1, 3.0);
	else if (equali(key, "jump"))
		g_cJump[c] = clampf(str_to_float(value), 0.5, 3.0);
	else if (equali(key, "knockback"))
		g_cKnock[c] = clampf(str_to_float(value), 0.0, 5.0);
	else if (equali(key, "weapons"))
	{
		/* 8 at most */
		new rest[160], w[32], out[160], n = 0;
		copy(rest, charsmax(rest), value);
		while (rest[0] && n < MAX_GIVE)
		{
			argbreak(rest, w, charsmax(w), rest, charsmax(rest));
			if (!w[0])
				break;
			strtolower(w);
			if (out[0])
				add(out, charsmax(out), " ");
			add(out, charsmax(out), w);
			n++;
		}
		copy(g_cWeapons[c], charsmax(g_cWeapons[]), out);
	}
	else if (equali(key, "strip"))
		g_cStrip[c] = str_to_num(value) ? 1 : 0;
	else if (equali(key, "allow"))
	{
		copy(g_cAllow[c], charsmax(g_cAllow[]), value);
		strtolower(g_cAllow[c]);
	}
	else if (equali(key, "forbid"))
	{
		copy(g_cForbid[c], charsmax(g_cForbid[]), value);
		strtolower(g_cForbid[c]);
	}
	else if (equali(key, "low_health"))
		g_cLow[c] = clamp(str_to_num(value), 1, 10000);
	else if (equali(key, "timer"))
		g_cTimer[c] = clampf(str_to_float(value), 1.0, 600.0);
	else if (equali(key, "limit"))
		g_cLimit[c] = clamp(str_to_num(value), 0, 32);
	else if (equali(key, "bot"))
		g_cTaste[c] = word_index(value, LSC_TASTE_WORDS, LSC_TASTES, LSC_TASTE_ASSAULT);
	else if (equali(key, "modes"))
	{
		copy(g_cModes[c], charsmax(g_cModes[]), value);
		strtolower(g_cModes[c]);
	}
	else if (equali(key, "snd_pick"))
	{
		if (!value[0])
			g_cSndPick[c][0] = 0;
		else if (!sound_ok(value))
			refuse(c, key, "not a sound file here");
		else
			copy(g_cSndPick[c], charsmax(g_cSndPick[]), value);
	}
}

stock load_classes()
{
	new path[160];
	config_path(path, charsmax(path), "classes.ini");
	g_n = 0;
	new f = fopen(path, "rt");
	if (!f)
		return;
	new line[512], key[32], value[400], cur = -1;
	while (!feof(f))
	{
		/* (nothing read: the end, or not a file at all) */
		if (!fgets(f, line, charsmax(line)))
			break;
		cut_comment(line);
		if (!line[0])
			continue;
		if (line[0] == '[')
		{
			new name[32];
			copyc(name, charsmax(name), line[1], ']');
			trim(name);
			strtolower(name);
			cur = -1;
			if (!valid_name(name))
			{
				if (g_badSaid++ < 20)
					log_amx("[classes] [%s] skipped: names are a-z 0-9 _, 24 letters at most", name);
				continue;
			}
			for (new i = 0; i < g_n; i++)
				if (equal(g_cName[i], name))
					cur = i;
			if (cur < 0)
			{
				if (g_n >= MAX_C)
				{
					if (g_badSaid++ < 20)
						log_amx("[classes] [%s] skipped: %d classes at most", name, MAX_C);
					continue;
				}
				cur = g_n++;
				defaults(cur, name);
				formatex(g_lsfxFor, charsmax(g_lsfxFor), "class %s", name);
			}
			/* (a class nothing here hands out: its effects' sprites aren't loaded either) */
			g_lsfxSkip = !wanted(name);
			continue;
		}
		if (cur < 0)
			continue;
		new eq = contain(line, "=");
		if (eq <= 0)
			continue;
		copy(key, min(eq, charsmax(key)), line);
		trim(key);
		strtolower(key);
		copy(value, charsmax(value), line[eq + 1]);
		trim(value);
		set_key(cur, key, value);
	}
	fclose(f);
	g_lsfxSkip = false;
	for (new c = 0; c < g_n; c++)
		for (new s = 0; s < LSC_SLOTS; s++)
		{
			new i = ABI(c, s);
			/* a passive's cooldown is 0; the rest 0.5-300 s */
			g_abCd[i] = g_abKey[i] == LSC_KEY_PASSIVE ? 0.0 : clampf(g_abCd[i], 0.5, 300.0);
			if (g_abBot[i] < 0)
				g_abBot[i] = guess_bot_use(i);
			bot_reach(i);
		}
	for (new c = 0; c < g_n; c++)
		resolve_keys(c);
}

/* which key each ability is really on: one a key, the rest on the ability menu, and the menu's key */
stock resolve_keys(c)
{
	new holds[LSC_KEYS] = { -1, ... };
	g_cLast[c] = 0;
	g_cKeyed[c] = 0;
	g_cMenuN[c] = 0;
	g_cMenuKey[c] = -1;
	for (new s = 0; s < LSC_SLOTS; s++)
	{
		new i = ABI(c, s), k = g_abKey[i];
		g_abOn[i] = k;
		if (!g_abN[i])
			continue;
		g_cLast[c] = s + 1;
		if (k == LSC_KEY_PASSIVE)
			continue;
		if (k != LSC_KEY_MENU && holds[k] >= 0)
		{
			if (g_badSaid++ < 20)
				log_amx("[classes] %s: abilities %d and %d are both on %s: %d is on the ability menu", g_cName[c], holds[k] + 1, s + 1, LSC_KEY_WORDS[k], s + 1);
			g_abOn[i] = k = LSC_KEY_MENU;
		}
		if (k == LSC_KEY_MENU)
			g_cMenuN[c]++;
		else
		{
			holds[k] = s;
			g_cKeyed[c]++;
		}
	}
	if (!g_cMenuN[c])
		return;
	static const TRY[] = { LSC_KEY_USE_HOLD, LSC_KEY_NIGHTVISION, LSC_KEY_SPRAY, LSC_KEY_FLASHLIGHT };
	new mk = g_cMenuAsk[c];
	for (new t = 0; t < sizeof TRY && mk < 0; t++)
		if (holds[TRY[t]] < 0)
			mk = TRY[t];
	if (mk < 0)
		mk = LSC_KEY_USE_HOLD;
	g_cMenuKey[c] = mk;
	/* (the menu's key held an ability: that one's in the menu) */
	if (holds[mk] >= 0)
	{
		g_abOn[ABI(c, holds[mk])] = LSC_KEY_MENU;
		g_cMenuN[c]++;
		g_cKeyed[c]--;
		if (g_badSaid++ < 20)
			log_amx("[classes] %s: %s opens the ability menu, so ability %d is in it", g_cName[c], LSC_KEY_WORDS[mk], holds[mk] + 1);
	}
}

/* how bots use an ability nobody said: by what it does */
stock guess_bot_use(i)
{
	for (new k = 0; k < g_abN[i]; k++)
	{
		switch (g_ab[i][k][LSAB_KIND])
		{
			case LSAB_DASH, LSAB_JETPACK, LSAB_SPEED, LSAB_DOUBLEJUMP, LSAB_WALLCLIMB, LSAB_TELEPORT, LSAB_GRAPPLE: return LSC_BOT_MOVE;
			case LSAB_HEAL, LSAB_ARMOR: return LSC_BOT_HEAL;
			case LSAB_AURA: return g_ab[i][k][LSAB_A] > 0.0 && !g_ab[i][k][LSAB_FLAG] ? LSC_BOT_SUPPORT : LSC_BOT_FIGHT;
			case LSAB_SHIELD, LSAB_INVISIBLE: return LSC_BOT_ESCAPE;
		}
	}
	return LSC_BOT_FIGHT;
}

stock bot_reach(i)
{
	g_abReach[i] = 0.0;
	g_abAims[i] = false;
	for (new k = 0; k < g_abN[i]; k++)
	{
		new kind = g_ab[i][k][LSAB_KIND];
		switch (kind)
		{
			case LSAB_SCREAM: g_abReach[i] = floatmax(g_abReach[i], g_ab[i][k][LSAB_A]);
			case LSAB_AURA: g_abReach[i] = floatmax(g_abReach[i], g_ab[i][k][LSAB_C]);
			case LSAB_FREEZE, LSAB_SLOW, LSAB_BURN, LSAB_POISON, LSAB_MARK, LSAB_GRAVITY: g_abAims[i] = g_abAims[i] || !g_ab[i][k][LSAB_FLAG];
			case LSAB_KNOCKBACK: g_abAims[i] = true;
			case LSAB_PULL: g_abAims[i] = g_abAims[i] || !g_ab[i][k][LSAB_FLAG];
			case LSAB_DAMAGE: g_abAims[i] = g_abAims[i] || g_ab[i][k][LSAB_B] <= 0.0;
		}
	}
}

stock model_file(const m[], out[], len)
	formatex(out, len, "models/player/%s/%s.mdl", m, m);

stock precache_classes()
{
	new raise = 0;
	for (new c = 0; c < g_n; c++)
	{
		if (!g_cIn[c])
		{
			/* (not in this game: none of its files, so nothing can ever show or play one) */
			for (new k = 0; k < 3; k++)
				g_cModel[c][k][0] = 0;
			for (new s = 0; s < LSC_SLOTS; s++)
				g_abSnd[ABI(c, s)][0] = 0;
			g_cSndPick[c][0] = 0;
			continue;
		}
		formatex(g_lsfxFor, charsmax(g_lsfxFor), "class %s (%s)", g_cDisp[c], g_cName[c]);
		for (new k = 0; k < 3; k++)
		{
			if (!g_cModel[c][k][0])
				continue;
			new p[96];
			model_file(g_cModel[c][k], p, charsmax(p));
			if (!file_exists(p, true))
			{
				log_amx("[classes] %s: missing %s, the team's own model is used", g_cName[c], p);
				g_cModel[c][k][0] = 0;
				continue;
			}
			if (!lsfx_model(p))
			{
				g_cModel[c][k][0] = 0;
				continue;
			}
			/* (a model's separate textures) */
			formatex(p, charsmax(p), "models/player/%s/%sT.mdl", g_cModel[c][k], g_cModel[c][k]);
			/* (without them, players couldn't load the model: the team's own is used) */
			if (file_exists(p, true) && !lsfx_model(p))
				g_cModel[c][k][0] = 0;
		}
		for (new s = 0; s < LSC_SLOTS; s++)
			if (g_abSnd[ABI(c, s)][0] && !lsfx_sound(g_abSnd[ABI(c, s)]))
				g_abSnd[ABI(c, s)][0] = 0;
		if (g_cSndPick[c][0] && !lsfx_sound(g_cSndPick[c]))
			g_cSndPick[c][0] = 0;
		raise = max(raise, floatround(260.0 * g_cSpeed[c] * 1.4));
	}
	/* (the server's cap on run speed: raised when a class runs faster; never lowered. server.cfg
	   and the mode's own config run after this, so a lower value set there is raised again) */
	g_raiseSpeed = raise;
	raise_maxspeed();
}

stock raise_maxspeed()
{
	if (g_raiseSpeed > get_cvar_num("sv_maxspeed"))
		set_cvar_num("sv_maxspeed", g_raiseSpeed);
}

public maxspeed_changed(pcvar, const old[], const now[])
{
	if (g_raiseSpeed > str_to_num(now))
	{
		if (debug_on())
			log_amx("[classes] sv_maxspeed %s raised to %d: a class runs that fast", now, g_raiseSpeed);
		raise_maxspeed();
	}
}

stock in_list(const list[], const word[])
{
	if (!word[0])
		return 0;
	new padded[200], pw[40];
	formatex(padded, charsmax(padded), " %s ", list);
	formatex(pw, charsmax(pw), " %s ", word);
	return containi(padded, pw) >= 0;
}

/* ---- which classes this game has ---- */

/* is word one of list's words (spaces between)? */
stock bool:word_in(const list[], const word[])
{
	new w = strlen(word);
	if (!w)
		return false;
	for (new at = 0, i; (i = containi(list[at], word)) >= 0; at += i + 1)
	{
		new s = at + i;
		if ((s == 0 || list[s - 1] == ' ') && (list[s + w] == ' ' || list[s + w] == 0))
			return true;
	}
	return false;
}

/* adds words ("a b", "a,b", quoted) to a list of names, small letters */
stock want_add(list[], len, const words[])
{
	new n = strlen(list);
	if (n >= len - 2)
		return;
	formatex(list[n], len - n, " %s", words);
	replace_all(list[n], len - n, ",", " ");
	replace_all(list[n], len - n, "^"", " ");
	replace_all(list[n], len - n, "^t", " ");
	strtolower(list[n]);
}

/* a classes key's value on one line into g_wantMap: an entity's `"classes" "a b"` (the .bsp) or a map
   pack's classes="a b" / classes=a */
stock want_key(const line[])
{
	for (new at = 0, i; (i = containi(line[at], "classes")) >= 0; at += i + 1)
	{
		new s = at + i, j = s + 7;
		if (s > 0 && line[s - 1] != '"' && line[s - 1] != ' ' && line[s - 1] != '^t')
			continue;
		if (line[j] == '"')
			j++;
		if (line[j] != ' ' && line[j] != '^t' && line[j] != '=')
			continue;
		while (line[j] == ' ' || line[j] == '^t' || line[j] == '=')
			j++;
		new v[256], n = 0;
		if (line[j] == '"')
			for (j++; line[j] && line[j] != '"' && n < charsmax(v); j++)
				v[n++] = line[j];
		else
			for (; line[j] > ' ' && n < charsmax(v); j++)
				v[n++] = line[j];
		v[n] = 0;
		if (v[0])
			want_add(g_wantMap, charsmax(g_wantMap), v);
	}
}

/* the classes this map names: its own entities' classes keys (the .bsp's entity text), then the map
   packs gm_components reads (configs/gamemodes/components and configs/components: <map>.ini and
   <map>.<mode>.ini) */
stock map_class_names()
{
	g_wantMap[0] = 0;
	new map[64], p[192], line[512];
	get_mapname(map, charsmax(map));
	formatex(p, charsmax(p), "maps/%s.bsp", map);
	new f = fopen(p, "rb", true, LSFX_ALL_PATHS);
	if (f)
	{
		/* (a .bsp: the version, then the entities lump's place and length first) */
		new ofs = 0, len = 0;
		fseek(f, 4, SEEK_SET);
		fread(f, ofs, BLOCK_INT);
		fread(f, len, BLOCK_INT);
		if (ofs > 0 && len > 0 && !fseek(f, ofs, SEEK_SET))
		{
			new end = ofs + len, lines = 0;
			while (ftell(f) < end && lines++ < 200000 && fgets(f, line, charsmax(line)))
				if (containi(line, "classes") >= 0)
					want_key(line);
		}
		fclose(f);
	}
	new cfg[96];
	get_localinfo("amxx_configsdir", cfg, charsmax(cfg));
	if (!cfg[0])
		copy(cfg, charsmax(cfg), "addons/amxmodx/configs");
	for (new k = 0; k < 4; k++)
	{
		if (k & 1 && !g_modeId[0])
			continue;
		if (k & 1)
			formatex(p, charsmax(p), "%s/%scomponents/%s.%s.ini", cfg, k < 2 ? "gamemodes/" : "", map, g_modeId);
		else
			formatex(p, charsmax(p), "%s/%scomponents/%s.ini", cfg, k < 2 ? "gamemodes/" : "", map);
		f = fopen(p, "rt");
		if (!f)
			continue;
		while (!feof(f) && fgets(f, line, charsmax(line)))
			if (containi(line, "classes") >= 0)
				want_key(line);
		fclose(f);
	}
}

/* what this mode and map could hand out, before classes.ini is read: the mode file's classes and
   also = names, and the map's */
stock read_wanted()
{
	g_wantMode[0] = g_wantAlso[0] = 0;
	g_wantAll = false;
	new file[48], path[160];
	formatex(file, charsmax(file), "%s.classes.ini", g_modeId[0] ? g_modeId : "classic");
	config_path(path, charsmax(path), file);
	new f = fopen(path, "rt");
	if (f)
	{
		new line[512];
		while (!feof(f) && fgets(f, line, charsmax(line)))
		{
			cut_comment(line);
			if (!line[0])
				continue;
			new eq = contain(line, "=");
			if (eq > 0)
			{
				new key[16];
				copy(key, min(eq, charsmax(key)), line);
				trim(key);
				if (equali(key, "also"))
				{
					want_add(g_wantAlso, charsmax(g_wantAlso), line[eq + 1]);
					want_add(g_wantMode, charsmax(g_wantMode), line[eq + 1]);
				}
				continue;
			}
			new name[32];
			parse(line, name, charsmax(name));
			want_add(g_wantMode, charsmax(g_wantMode), name);
		}
		fclose(f);
	}
	g_wantAll = word_in(g_wantAlso, "*");
	map_class_names();
}

/* (1: this mode or map could hand it out; untagged, as load_classes uses it before here) */
stock wanted(const name[])
	return (g_wantAll || word_in(g_wantMode, name) || word_in(g_wantMap, name)) ? 1 : 0;

/* the classes in this game (once the offer's read) */
stock mark_in()
{
	g_nIn = 0;
	for (new c = 0; c < g_n; c++)
	{
		g_cIn[c] = g_offer[c] || g_wantAll || word_in(g_wantAlso, g_cName[c]) || word_in(g_wantMap, g_cName[c]);
		if (g_cIn[c])
			g_nIn++;
	}
}

/* <mode>.classes.ini: pick, when, change, also, then "<class> <any|t|ct>" lines */
stock load_offer()
{
	g_nOffer = 0;
	g_pick = PICK_MENU;
	g_whenRound = 0;
	g_changeNow = 0;
	arrayset(g_offer, 0, MAX_C);
	arrayset(g_offerTeam, 0, MAX_C);
	new file[48], path[160];
	formatex(file, charsmax(file), "%s.classes.ini", g_modeId[0] ? g_modeId : "classic");
	config_path(path, charsmax(path), file);
	g_modeFile = false;
	new f = fopen(path, "rt");
	if (!f)
		return;
	g_modeFile = true;
	new line[512];
	while (!feof(f))
	{
		/* (nothing read: the end, or not a file at all) */
		if (!fgets(f, line, charsmax(line)))
			break;
		cut_comment(line);
		if (!line[0])
			continue;
		new eq = contain(line, "=");
		if (eq > 0)
		{
			new key[16], value[32];
			copy(key, min(eq, charsmax(key)), line);
			trim(key);
			copy(value, charsmax(value), line[eq + 1]);
			trim(value);
			if (equali(key, "pick"))
				g_pick = word_index(value, PICK_WORDS, sizeof PICK_WORDS, PICK_MENU);
			else if (equali(key, "when"))
				g_whenRound = equali(value, "round");
			else if (equali(key, "change"))
				g_changeNow = equali(value, "now");
			continue;
		}
		new name[32], team[8];
		parse(line, name, charsmax(name), team, charsmax(team));
		strtolower(name);
		new c = find_class(name);
		if (c < 0)
		{
			if (g_badSaid++ < 20)
				log_amx("[classes] %s lists %s, which isn't in classes.ini", file, name);
			continue;
		}
		if (g_offer[c])
			continue;
		/* (lsc_reload: a class this map didn't load joins with the next map, when its files load) */
		if (!g_inPrecache && !g_cIn[c])
		{
			log_amx("[classes] %s lists %s: it joins with the next map (its files load at map start)", file, name);
			continue;
		}
		/* (a class's own modes= list, when it has one, must name this mode) */
		if (g_cModes[c][0] && !in_list(g_cModes[c], g_modeId))
			continue;
		g_offer[c] = 1;
		g_offerTeam[c] = equali(team, "t") ? 1 : (equali(team, "ct") ? 2 : 0);
		g_offerOrder[g_nOffer++] = c;
	}
	fclose(f);
}

stock find_class(const name[])
{
	for (new c = 0; c < g_n; c++)
		if (equali(g_cName[c], name))
			return c;
	return -1;
}

/* ======================================================================================== */
/* ---- start ---- */

public plugin_precache()
{
	g_inPrecache = true;
	read_mode_id();
	lsfx_precache();
	read_wanted();
	load_classes();
	/* (the offer while precaching: gm_lsczp registers the mode's zombie classes with ZP then) */
	load_offer();
	mark_in();
	precache_classes();
	g_inPrecache = false;
}

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, "Loner-Strike");
	ls_register_dictionaries();
	g_cDebug = register_cvar("lsc_debug", "0");
	register_cvar("lsc_version", VERSION, FCVAR_SERVER | FCVAR_SPONLY);
	lsab_init();
	g_hudSync = CreateHudSyncObj();
	if (g_raiseSpeed)
		hook_cvar_change(get_cvar_pointer("sv_maxspeed"), "maxspeed_changed");

	/* (no classes: nothing to hook) */
	if (g_n)
	{
		RegisterHamPlayer(Ham_Spawn, "ham_spawn_post", 1);
		RegisterHamPlayer(Ham_Killed, "ham_killed_post", 1);
		RegisterHamPlayer(Ham_TakeDamage, "ham_takedamage");
		RegisterHamPlayer(Ham_TakeDamage, "ham_takedamage_post", 1);
		/* (Ham_Item_PreFrame: ResetMaxSpeed's slot 69 under the one id every plugin we ship uses for it - scripts/check-ham-slots.py) */
		RegisterHamPlayer(Ham_Item_PreFrame, "ham_resetspeed_post", 1);
		RegisterHam(Ham_Touch, "weaponbox", "ham_touch_box");
		RegisterHam(Ham_Touch, "armoury_entity", "ham_touch_box");
		register_forward(FM_CmdStart, "fm_cmdstart");
		register_forward(FM_PlayerPostThink, "fm_postthink_post", 1);
	}
	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0");
	register_logevent("ev_round_start", 2, "1=Round_Start");

	register_clcmd("say /class", "cmd_menu");
	register_clcmd("say_team /class", "cmd_menu");
	register_clcmd("say /classes", "cmd_menu");
	register_clcmd("class", "cmd_menu");
	register_clcmd("nightvision", "cmd_nightvision");
	register_clcmd("ls_ability", "cmd_ability");
	register_clcmd("ls_abilities", "cmd_abilities");
	g_amId = register_menuid(AM_TITLE);
	register_menucmd(g_amId, 1023, "am_pick");
	register_clcmd("say", "cmd_say");
	register_clcmd("say_team", "cmd_say");
	register_concmd("lsc_set", "cmd_set", ADMIN_CVAR, "<#id|name> <class|none> - sets a player's class now");
	register_concmd("lsc_pick", "cmd_pick", ADMIN_CVAR, "<#id|name> <class> - picks a class for a player as the menu would (team and limit kept)");
	register_concmd("lsc_use", "cmd_use", ADMIN_CVAR, "<#id|name> <1-16> - uses a player's ability");
	register_concmd("lsc_list", "cmd_list", ADMIN_CVAR, "[class] - the classes (or one class's abilities), this mode's offer and who has which");
	register_concmd("lsc_reload", "cmd_reload", ADMIN_CVAR, "- reads this mode's classes file again");

	g_fwChosen = CreateMultiForward("lsc_on_chosen", ET_IGNORE, FP_CELL, FP_CELL);
	g_fwAbility = CreateMultiForward("lsc_on_ability", ET_IGNORE, FP_CELL, FP_CELL, FP_CELL);
	g_menuCb = menu_makecallback("menu_item_cb");
	g_brainClass = get_cvar_num("ls_creature_ver") >= 4;
	log_amx("[classes] %d classes, %d in this game; mode %s offers %d (pick %s, when %s, change %s)%s", g_n, g_nIn, g_modeId, g_nOffer,
		PICK_WORDS[g_pick], g_whenRound ? "round" : "spawn", g_changeNow ? "now" : "next", g_modeFile ? "" : " - no classes file for this mode");
}

stock bool:debug_on()
	return get_pcvar_num(g_cDebug) != 0;

/* ======================================================================================== */
/* ---- choosing ---- */

/* Zombie Plague hands this player's class out (gm_lsczp: a zombie, or every player on ZP 5.0) */
stock bool:zp_owned(id)
{
	if (callfunc_begin("api_owned", "gm_lsczp.amxx") != 1)
		return false;
	callfunc_push_int(id);
	return callfunc_end() > 0;
}

/* may player id have class c (team, side, role)? */
stock bool:fits(id, c)
{
	new team = get_user_team(id);
	if (g_cTeam[c] && g_cTeam[c] != team)
		return false;
	if (g_offer[c] && g_offerTeam[c] && g_offerTeam[c] != team)
		return false;
	/* (zombie classes are the Zombie Plague bridge's to hand out) */
	if (g_cSide[c] == 2)
		return false;
	/* (Jailbreak: guards are the CTs, prisoners the Terrorists) */
	if (g_cRole[c] && g_cRole[c] != (team == 2 ? 1 : 2))
		return false;
	return true;
}

/* how many others on id's team have class c: those who hold it, and (unless held only) those who picked
   it for their next spawn, so two picks for one place can't both go through before anyone spawns */
stock taken(id, c, bool:heldOnly = false)
{
	new team = get_user_team(id), n = 0;
	for (new p = 1; p <= MaxClients; p++)
		if (p != id && is_user_connected(p) && get_user_team(p) == team && (g_cls[p] == c || (!heldOnly && g_next[p] == c)))
			n++;
	return n;
}

stock bool:full(id, c)
	return g_cLimit[c] > 0 && taken(id, c) >= g_cLimit[c];

/* at a spawn: the class's places taken by those who hold it now (a pick made on the other team, or
   before a limit changed, is checked again here) */
stock bool:full_now(id, c)
	return g_cLimit[c] > 0 && taken(id, c, true) >= g_cLimit[c];

stock bool:can_pick(id, c)
	return 0 <= c < g_n && g_offer[c] && fits(id, c) && !full(id, c);

stock random_offered(id)
{
	new list[MAX_C], n = 0;
	for (new k = 0; k < g_nOffer; k++)
		if (can_pick(id, g_offerOrder[k]))
			list[n++] = g_offerOrder[k];
	return n ? list[random(n)] : -1;
}

/* what a player gets at this spawn (-1: none) */
stock decide(id)
{
	if (is_user_bot(id) && g_pick == PICK_MENU)
	{
		if (g_setBy[id] && 0 <= g_next[id] < g_n && fits(id, g_next[id]))
			return g_next[id];
		g_setBy[id] = false;
		/* a bot keeps its pick, sometimes thinks again (when = spawn) */
		if (g_next[id] < 0 || !can_pick(id, g_next[id]) || (!g_whenRound && random_num(1, 100) <= 15))
			g_next[id] = bot_choose(id);
		return g_next[id];
	}
	switch (g_pick)
	{
		case PICK_FORCED:
		{
			if (0 <= g_next[id] < g_n)
				return g_next[id];
			for (new k = 0; k < g_nOffer; k++)
				if (fits(id, g_offerOrder[k]))
					return g_offerOrder[k];
			return -1;
		}
		case PICK_TEAM:
		{
			for (new k = 0; k < g_nOffer; k++)
				if (fits(id, g_offerOrder[k]) && !full(id, g_offerOrder[k]))
					return g_offerOrder[k];
			return -1;
		}
		case PICK_RANDOM:
		{
			if (g_whenRound && g_rolledRound[id] == g_round && 0 <= g_next[id] < g_n && fits(id, g_next[id]))
				return g_next[id];
			g_rolledRound[id] = g_round;
			g_next[id] = random_offered(id);
			return g_next[id];
		}
	}
	/* the menu: the player's pick, when it still fits and still has a place */
	if (0 <= g_next[id] < g_n && (fits(id, g_next[id]) || !g_offer[g_next[id]]))
	{
		if (g_cls[id] != g_next[id] && full_now(id, g_next[id]))
		{
			client_print(id, print_center, "%L", id, "LSC_FULL", g_cDisp[g_next[id]], g_cLimit[g_next[id]]);
			g_next[id] = -1;
			return -1;
		}
		return g_next[id];
	}
	return -1;
}

/* ======================================================================================== */
/* ---- applying ---- */

public ham_spawn_post(id)
{
	if (!is_user_alive(id))
		return HAM_IGNORED;
	lsab_reset(id);
	g_spawnAt[id] = get_gametime();
	g_usedLife[id] = false;
	g_lowFired[id] = false;
	g_susp[id] = false;
	remove_task(TASK_APPLY + id);
	/* after the mode's own spawn code */
	set_task(0.2, "task_apply", TASK_APPLY + id);
	return HAM_IGNORED;
}

public task_apply(task)
{
	new id = task - TASK_APPLY;
	if (!is_user_alive(id))
		return;
	/* (a zombie, or ZP 5.0's classes: gm_lsczp applies them at infection and cure) */
	if (zp_owned(id))
		return;
	if (g_lite[id])
	{
		clear_class(id);
		g_lite[id] = false;
	}
	new c = decide(id);
	if (c >= 0)
		apply_class(id, c);
	else
		clear_class(id);
	/* the menu for humans, per when */
	if (g_pick == PICK_MENU && g_nOffer && !is_user_bot(id))
	{
		if (!g_whenRound || g_menuRound[id] != g_round)
		{
			g_menuRound[id] = g_round;
			show_class_menu(id);
		}
	}
	publish(id);
}

/* tell the brain this player's class (creatures with hates = class:<name>); only on a change */
stock publish(id)
{
	new c = is_user_connected(id) ? g_cls[id] : -1;
	if (!g_brainClass || c == g_pub[id])
		return;
	g_pub[id] = c;
	if (c >= 0)
		server_cmd("ls_creature class %d %s", id, g_cName[c]);
	else
		server_cmd("ls_creature class %d", id);
}

/* every ability ready, unused and forgotten (a spawn, a class change, death, leaving) */
stock clear_slots(id)
{
	for (new s = 0; s < LSC_SLOTS; s++)
	{
		g_ready[id][s] = 0.0;
		g_used[id][s] = 0;
		g_lastUse[id][s] = 0.0;
		g_botWant[id][s] = 0.0;
		g_botPause[id][s] = 0.0;
	}
	for (new k = 0; k < LSC_BOTS; k++)
		g_botKind[id][k] = 0.0;
	g_botGap[id] = 0.0;
}

stock clear_class(id)
{
	if (g_cls[id] < 0)
		return;
	am_close(id);
	clear_slots(id);
	g_cls[id] = -1;
	g_susp[id] = false;
	if (is_user_connected(id))
	{
		/* (its passives and what it was doing end with it: a double jump, an aura...) */
		lsab_reset(id);
		ClearSyncHud(id, g_hudSync);
		/* (only a model the class set; Zombie Plague's gravity stays as ZP set it) */
		if (g_modelSet[id])
			cs_reset_user_model(id);
		g_modelSet[id] = false;
		if (!g_lite[id])
		{
			set_pev(id, pev_gravity, 1.0);
			set_pev(id, pev_max_health, 100.0);
		}
		if (is_user_alive(id))
			ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, id);
	}
	g_hudText[id][0] = 0;
	publish(id);
}

/* stock weapon's spare ammo, full */
stock const MAXBP[] = { 0, 52, 0, 90, 1, 32, 1, 100, 90, 1, 120, 100, 100, 90, 90, 90, 100, 120, 30, 120, 200, 32, 90, 120, 90, 2, 35, 90, 90, 0, 100 };

stock give_one(id, const w[])
{
	new name[40], custom[32];
	if (equal(w, "lsw:", 4))
		copy(custom, charsmax(custom), w[4]);
	else
	{
		formatex(name, charsmax(name), "weapon_%s", w);
		new csw = get_weaponid(name);
		if (csw > 0)
		{
			if (user_has_weapon(id, csw) && csw != CSW_HEGRENADE)
				return 1;
			new ent = give_item(id, name);
			if (ent > 0 && csw < sizeof MAXBP && MAXBP[csw] > 1)
				cs_set_user_bpammo(id, csw, MAXBP[csw]);
			return ent > 0;
		}
		if (equal(w, "item_", 5))
		{
			/* (an item the game doesn't have is a run time error, not a refusal) */
			static const ITEMS[][] = { "item_kevlar", "item_assaultsuit", "item_thighpack", "item_healthkit", "item_battery" };
			for (new i = 0; i < sizeof ITEMS; i++)
				if (equal(w, ITEMS[i]))
					return give_item(id, w) > 0;
			log_amx("[classes] no item %s to give", w);
			return 0;
		}
		copy(custom, charsmax(custom), w);
	}
	if (callfunc_begin("api_give", "gm_customweapons.amxx") != 1)
		return 0;
	callfunc_push_int(id);
	callfunc_push_str(custom, false);
	new r = callfunc_end();
	if (r < 0)
		log_amx("[classes] no weapon %s (stock or custom) to give", w);
	return r > 0;
}

stock give_weapons(id, c)
{
	g_giving[id] = true;
	give_weapons_now(id, c);
	g_giving[id] = false;
}

stock give_weapons_now(id, c)
{
	if (g_cStrip[c])
	{
		new bool:c4 = user_has_weapon(id, CSW_C4) != 0;
		strip_user_weapons(id);
		give_item(id, "weapon_knife");
		if (c4)
		{
			give_item(id, "weapon_c4");
			cs_set_user_plant(id, 1, 1);
		}
	}
	new rest[160], w[32], first[32];
	copy(rest, charsmax(rest), g_cWeapons[c]);
	while (rest[0])
	{
		argbreak(rest, w, charsmax(w), rest, charsmax(rest));
		if (!w[0])
			break;
		if (give_one(id, w) && !first[0] && !equal(w, "knife") && !equal(w, "lsw:", 4))
			copy(first, charsmax(first), w);
	}
	if (first[0] && !is_user_bot(id))
	{
		new cmd[40];
		formatex(cmd, charsmax(cmd), "weapon_%s", first);
		engclient_cmd(id, cmd);
	}
}

stock apply_class(id, c)
{
	if (!is_user_alive(id) || !(0 <= c < g_n))
		return 0;
	new was = g_cls[id];
	lsab_reset(id);
	am_close(id);
	g_cls[id] = c;
	g_susp[id] = false;
	publish(id);
	/* (a Zombie Plague class: ZP's pick, not the next spawn's) */
	if (!g_lite[id])
		g_next[id] = c;
	/* model, stats, weapons (Zombie Plague set those itself) */
	if (!g_lite[id])
	{
		new team = get_user_team(id), m = g_cModel[c][team == 1 ? 1 : (team == 2 ? 2 : 0)][0] ? (team == 1 ? 1 : 2) : 0;
		if (g_cModel[c][m][0])
		{
			cs_set_user_model(id, g_cModel[c][m]);
			g_modelSet[id] = true;
		}
		else if (g_modelSet[id])
		{
			cs_reset_user_model(id);
			g_modelSet[id] = false;
		}
		set_pev(id, pev_max_health, float(g_cHealth[c]));
		set_user_health(id, g_cHealth[c]);
		if (g_cArmor[c] > 0)
			cs_set_user_armor(id, g_cArmor[c], g_cHelmet[c] ? CS_ARMOR_VESTHELM : CS_ARMOR_KEVLAR);
		set_pev(id, pev_gravity, g_cGrav[c]);
		give_weapons(id, c);
	}
	ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, id);
	/* abilities: ready now, no uses yet; a flashlight or spray key keeps that off */
	clear_slots(id);
	if (g_cMenuKey[c] == LSC_KEY_FLASHLIGHT || slot_on(id, LSC_KEY_FLASHLIGHT) >= 0)
		set_pev(id, pev_effects, pev(id, pev_effects) & ~EF_DIMLIGHT);
	g_lowFired[id] = false;
	g_timerNext[id] = get_gametime() + g_cTimer[c];
	g_hudText[id][0] = 0;
	g_hudNext[id] = 0.0;
	/* passives on */
	for (new s = 0; s < g_cLast[c] && g_cls[id] == c; s++)
		if (g_abN[ABI(c, s)] && g_abKey[ABI(c, s)] == LSC_KEY_PASSIVE)
			run_ability(id, s, true);
	fire_trigger(id, LSC_TR_SPAWN, 0, 0.0);
	if (g_cSndPick[c][0] && was != c && !is_user_bot(id))
		client_cmd(id, "spk ^"%s^"", g_cSndPick[c]);
	if (debug_on())
	{
		new Float:mx, Float:gr;
		pev(id, pev_maxspeed, mx);
		pev(id, pev_gravity, gr);
		log_amx("[classes] applied %s to %d: health %d armor %d gravity %.2f maxspeed %.1f jump %.2f knockback %.2f weapons ^"%s^"",
			g_cName[c], id, get_user_health(id), get_user_armor(id), gr, mx, g_cJump[c], g_cKnock[c], g_cWeapons[c]);
	}
	new r;
	ExecuteForward(g_fwChosen, r, id, c);
	return 1;
}

/* ======================================================================================== */
/* ---- speed, jump, knockback, damage ---- */

public ham_resetspeed_post(id)
{
	if (!is_user_alive(id))
		return HAM_IGNORED;
	new Float:m;
	pev(id, pev_maxspeed, m);
	new Float:s = m;
	new c = g_cls[id];
	/* (freeze time's 1.0 stays; Zombie Plague's speed is ZP's) */
	if (c >= 0 && m > 1.0 && !g_susp[id] && !g_lite[id])
		s *= g_cSpeed[c];
	s = lsab_speed(id, s);
	if (s != m)
		set_pev(id, pev_maxspeed, s);
	return HAM_IGNORED;
}

/* a jump from the ground: the height the class asks (sqrt(jump) times the stock 268 u/s) */
public fm_postthink_post(id)
{
	if (!(1 <= id <= MaxClients) || !is_user_alive(id))
		return FMRES_IGNORED;
	new bool:ground = (pev(id, pev_flags) & FL_ONGROUND) != 0;
	new c = g_susp[id] ? -1 : g_cls[id];
	if (c >= 0 && g_wasGround[id] && !ground && g_cJump[c] != 1.0 && (pev(id, pev_button) & IN_JUMP) && pev(id, pev_movetype) == MOVETYPE_WALK)
	{
		new Float:v[3];
		pev(id, pev_velocity, v);
		if (v[2] > 150.0)
		{
			/* (the stock jump's 268.33 u/s, less the gravity of the frame it's had: the difference added) */
			v[2] += (floatsqroot(g_cJump[c]) - 1.0) * 268.33;
			set_pev(id, pev_velocity, v);
			if (debug_on())
				log_amx("[classes] jump %d: up %.0f", id, v[2]);
		}
	}
	g_wasGround[id] = ground;
	return FMRES_IGNORED;
}

/* damage: power-ups and shields an ability started, and the velocity before (knockback) */
public ham_takedamage(victim, inflictor, attacker, Float:damage, bits)
{
	if (!(1 <= victim <= MaxClients))
		return HAM_IGNORED;
	pev(victim, pev_velocity, g_kbVel[victim]);
	new Float:d = damage;
	if (1 <= attacker <= MaxClients && attacker != victim)
		d *= lsab_power_now(attacker);
	if (pev_valid(inflictor))
	{
		new Float:from[3];
		pev(is_user_connected(attacker) ? attacker : inflictor, pev_origin, from);
		d = lsab_shielded(victim, d, from);
	}
	if (d != damage)
	{
		SetHamParamFloat(4, d);
		return HAM_HANDLED;
	}
	return HAM_IGNORED;
}

public ham_takedamage_post(victim, inflictor, attacker, Float:damage, bits)
{
	if (!(1 <= victim <= MaxClients) || !is_user_connected(victim))
		return HAM_IGNORED;
	new c = g_susp[victim] ? -1 : g_cls[victim];
	/* (Zombie Plague's knockback is ZP's) */
	if (c >= 0 && is_user_alive(victim) && g_cKnock[c] != 1.0 && !g_lite[victim])
	{
		new Float:v[3];
		pev(victim, pev_velocity, v);
		for (new k = 0; k < 3; k++)
			v[k] = g_kbVel[victim][k] + (v[k] - g_kbVel[victim][k]) * g_cKnock[c];
		set_pev(victim, pev_velocity, v);
	}
	if (g_trDepth > 0 || damage <= 0.0)
		return HAM_IGNORED;
	if (c >= 0 && is_user_alive(victim))
	{
		fire_trigger(victim, LSC_TR_HURT, (1 <= attacker <= MaxClients) ? attacker : 0, damage);
		if (!g_lowFired[victim] && get_user_health(victim) < g_cLow[c])
		{
			g_lowFired[victim] = true;
			fire_trigger(victim, LSC_TR_LOW, 0, damage);
		}
	}
	if (1 <= attacker <= MaxClients && attacker != victim && is_user_alive(attacker) && g_cls[attacker] >= 0 && !g_susp[attacker])
		fire_trigger(attacker, LSC_TR_HIT, victim, damage);
	return HAM_IGNORED;
}

public ham_killed_post(victim, killer, gib)
{
	if (!(1 <= victim <= MaxClients))
		return HAM_IGNORED;
	new Float:now = get_gametime();
	/* an ability's kill: the chat names it and the class */
	if (1 <= killer <= MaxClients && killer != victim && g_hurtBy[victim] == killer && now - g_hurtAt[victim] < 0.3
		&& g_cls[killer] >= 0 && 0 <= g_hurtSlot[victim] < LSC_SLOTS)
	{
		new kn[32], vn[32];
		get_user_name(killer, kn, charsmax(kn));
		get_user_name(victim, vn, charsmax(vn));
		client_print(0, print_chat, "%L", LANG_PLAYER, "LSC_ABILITY_KILL", kn, g_cDisp[g_cls[killer]], vn, g_abName[ABI(g_cls[killer], g_hurtSlot[victim])]);
	}
	g_hurtAt[victim] = 0.0;
	if (g_cls[victim] >= 0)
		fire_trigger(victim, LSC_TR_DEATH, (1 <= killer <= MaxClients) ? killer : 0, 0.0);
	if (1 <= killer <= MaxClients && killer != victim && is_user_alive(killer) && g_cls[killer] >= 0)
		fire_trigger(killer, LSC_TR_KILL, victim, 0.0);
	lsab_reset(victim);
	if (g_cls[victim] >= 0 && !is_user_alive(victim))
	{
		am_close(victim);
		clear_slots(victim);
	}
	return HAM_IGNORED;
}

/* (ls_abilities: a behavior's damage is about to land: the kill may be an ability's) */
stock lsab_host_hurt(victim, by, kind)
{
	#pragma unused kind
	if (!(1 <= victim <= MaxClients))
		return;
	g_hurtBy[victim] = by;
	g_hurtAt[victim] = get_gametime();
	g_hurtSlot[victim] = g_curSlot;
}

/* ======================================================================================== */
/* ---- allowed and forbidden weapons ---- */

stock stock_category(csw, out[], len)
{
	out[0] = 0;
	if ((1 << csw) & CSW_ALL_PISTOLS)
		copy(out, len, "pistol");
	else if ((1 << csw) & CSW_ALL_SMGS)
		copy(out, len, "smg");
	else if ((1 << csw) & CSW_ALL_SHOTGUNS)
		copy(out, len, "shotgun");
	else if ((1 << csw) & CSW_ALL_SNIPERRIFLES)
		copy(out, len, "sniper");
	else if ((1 << csw) & CSW_ALL_RIFLES)
		copy(out, len, "rifle");
	else if ((1 << csw) & CSW_ALL_MACHINEGUNS)
		copy(out, len, "mg");
	else if ((1 << csw) & CSW_ALL_GRENADES)
		copy(out, len, "grenade");
}

/* may class c hold this (a name like awp or lsw:plasma, its class word)? */
stock bool:allowed(c, const word[], const cat[])
{
	if (equal(word, "knife") || equal(word, "c4") || !word[0])
		return true;
	if (in_list(g_cForbid[c], word) || in_list(g_cForbid[c], cat))
		return false;
	if (!g_cAllow[c][0])
		return true;
	return in_list(g_cAllow[c], word) || in_list(g_cAllow[c], cat);
}

/* a weapon entity's name and class word (custom: lsw:<name> and its class) */
stock weapon_words(ent, word[], wlen, cat[], clen)
{
	word[0] = 0;
	cat[0] = 0;
	if (!pev_valid(ent))
		return;
	new imp = pev(ent, pev_impulse);
	if (imp >= LSW_IMPULSE && imp < LSW_IMPULSE + 128 && callfunc_begin("api_weapon", "gm_customweapons.amxx") == 1)
	{
		new name[32], disp[48], info[5];
		callfunc_push_int(imp - LSW_IMPULSE);
		callfunc_push_array(name, sizeof name, true);
		callfunc_push_array(disp, sizeof disp, true);
		callfunc_push_array(info, sizeof info, true);
		if (callfunc_end())
		{
			static const CL[][] = { "pistol", "smg", "shotgun", "rifle", "sniper", "mg" };
			formatex(word, wlen, "lsw:%s", name);
			copy(cat, clen, CL[clamp(info[3], 0, 5)]);
			return;
		}
	}
	new csw = get_pdata_int(ent, m_iId, XO_WEAPON);
	if (csw <= 0 || csw > 30)
		return;
	new n[32];
	get_weaponname(csw, n, charsmax(n));
	copy(word, wlen, n[7]);
	stock_category(csw, cat, clen);
}

stock say_center(id, const key[], const a[] = "", const b[] = "")
{
	new Float:now = get_gametime();
	if (now - g_saidAt[id] < 1.0)
		return;
	g_saidAt[id] = now;
	if (is_user_bot(id))
		return;
	client_print(id, print_center, "%L", id, key, a, b);
}

/* a weapon on the floor: a class that may not hold it leaves it there */
public ham_touch_box(box, id)
{
	if (!(1 <= id <= MaxClients) || !is_user_alive(id) || g_cls[id] < 0)
		return HAM_IGNORED;
	new c = g_cls[id];
	if (!g_cAllow[c][0] && !g_cForbid[c][0])
		return HAM_IGNORED;
	new word[40], cat[16];
	new cls[16];
	pev(box, pev_classname, cls, charsmax(cls));
	if (equal(cls, "weaponbox"))
	{
		for (new i = 0; i < 6; i++)
		{
			new it = get_pdata_cbase(box, m_rgpPlayerItems_Box + i, XO_WEAPON);
			if (it <= 0 || !pev_valid(it))
				continue;
			weapon_words(it, word, charsmax(word), cat, charsmax(cat));
			if (word[0])
				break;
		}
	}
	else
	{
		/* an armoury: its model names it (models/w_<name>.mdl) */
		new m[64];
		pev(box, pev_model, m, charsmax(m));
		new at = contain(m, "w_");
		if (at >= 0)
		{
			copy(word, charsmax(word), m[at + 2]);
			new dot = contain(word, ".");
			if (dot > 0)
				word[dot] = 0;
			/* (armor on the floor isn't a weapon: any class takes it) */
			if (equal(word, "kevlar") || equal(word, "assault") || equal(word, "thighpack"))
				return HAM_IGNORED;
			new n[32];
			formatex(n, charsmax(n), "weapon_%s", word);
			new csw = get_weaponid(n);
			if (csw > 0)
				stock_category(csw, cat, charsmax(cat));
		}
	}
	if (!word[0] || allowed(c, word, cat))
		return HAM_IGNORED;
	/* (said and logged once a second: a touch repeats every frame while they stand on it) */
	if (debug_on() && get_gametime() - g_saidAt[id] >= 1.0)
		log_amx("[classes] %d (%s) may not pick up %s (%s)", id, g_cName[c], word, cat);
	say_center(id, "LSC_FORBIDDEN", g_cDisp[c], word);
	return HAM_SUPERCEDE;
}

/* buying a stock weapon: the attempt (a player's buy command) and the buy itself (bots buy
   inside the game, past the attempt's hook) */
public CS_OnBuyAttempt(id, item)
	return buy_refused(id, item);

public CS_OnBuy(id, item)
	return buy_refused(id, item);

stock buy_refused(id, item)
{
	if (!(1 <= id <= MaxClients) || g_cls[id] < 0 || item <= 0 || item > 30)
		return PLUGIN_CONTINUE;
	new c = g_cls[id], n[32], cat[16];
	if (!g_cAllow[c][0] && !g_cForbid[c][0])
		return PLUGIN_CONTINUE;
	get_weaponname(item, n, charsmax(n));
	if (!n[0])
		return PLUGIN_CONTINUE;
	stock_category(item, cat, charsmax(cat));
	if (allowed(c, n[7], cat))
		return PLUGIN_CONTINUE;
	say_center(id, "LSC_FORBIDDEN", g_cDisp[c], n[7]);
	if (debug_on())
		log_amx("[classes] %d (%s) may not buy %s", id, g_cName[c], n[7]);
	return PLUGIN_HANDLED;
}

/* buying a custom weapon (gm_customweapons' forward) */
public lsw_on_buy(id, w, price)
{
	if (!(1 <= id <= MaxClients) || g_cls[id] < 0)
		return PLUGIN_CONTINUE;
	new c = g_cls[id];
	if (!g_cAllow[c][0] && !g_cForbid[c][0])
		return PLUGIN_CONTINUE;
	if (callfunc_begin("api_weapon", "gm_customweapons.amxx") != 1)
		return PLUGIN_CONTINUE;
	new name[32], disp[48], info[5];
	callfunc_push_int(w);
	callfunc_push_array(name, sizeof name, true);
	callfunc_push_array(disp, sizeof disp, true);
	callfunc_push_array(info, sizeof info, true);
	if (!callfunc_end())
		return PLUGIN_CONTINUE;
	static const CL[][] = { "pistol", "smg", "shotgun", "rifle", "sniper", "mg" };
	new word[40];
	formatex(word, charsmax(word), "lsw:%s", name);
	if (allowed(c, word, CL[clamp(info[3], 0, 5)]))
		return PLUGIN_CONTINUE;
	say_center(id, "LSC_FORBIDDEN", g_cDisp[c], disp);
	return PLUGIN_HANDLED;
}

/* ======================================================================================== */
/* ---- abilities ---- */

stock aim_end(id, Float:out[3], &hit)
{
	new Float:src[3], Float:ofs[3], Float:ang[3], Float:dir[3], Float:end[3];
	pev(id, pev_origin, src);
	pev(id, pev_view_ofs, ofs);
	for (new i = 0; i < 3; i++)
		src[i] += ofs[i];
	pev(id, pev_v_angle, ang);
	engfunc(EngFunc_MakeVectors, ang);
	global_get(glb_v_forward, dir);
	for (new i = 0; i < 3; i++)
		end[i] = src[i] + dir[i] * 8192.0;
	engfunc(EngFunc_TraceLine, src, end, DONT_IGNORE_MONSTERS, id, 0);
	get_tr2(0, TR_vecEndPos, out);
	hit = get_tr2(0, TR_pHit);
	new Float:n[3];
	get_tr2(0, TR_vecPlaneNormal, n);
	for (new i = 0; i < 3; i++)
		out[i] += n[i] * 8.0;
}

/* damage falling off over a radius, from the owner's ability */
stock area_damage(id, const Float:at[3], Float:r, Float:most)
{
	r = floatmax(r, 16.0);
	new e = -1, n = 0;
	while ((e = engfunc(EngFunc_FindEntityInSphere, e, at, r)) > 0)
	{
		if (!pev_valid(e) || pev(e, pev_takedamage) == DAMAGE_NO || e == id)
			continue;
		if (1 <= e <= MaxClients && !is_user_alive(e))
			continue;
		if (1 <= e <= MaxClients && !lsab_may_hurt(e, id))
			continue;
		new Float:o[3];
		pev(e, pev_origin, o);
		new Float:d = most * (1.0 - floatmin(get_distance_f(o, at) / r, 1.0));
		if (d < 1.0)
			continue;
		/* (a blast is no headshot, whatever hit them last) */
		if (1 <= e <= MaxClients)
			set_pdata_int(e, m_LastHitGroup, HIT_GENERIC, XO_PLAYER);
		if (lsab_deal(e, id, d, DMG_BLAST, 2))
			n++;
	}
	return n;
}

/* one behavior with a player as its owner (abilities and passive triggers) */
stock run_ab(const ab[LsAb], owner, target, const Float:pos[3], Float:dmg)
{
	new who = ab[LSAB_FLAG] ? owner : target;
	new bool:whoOk = 1 <= who <= MaxClients && is_user_alive(who);
	/* (a heal or armor with nobody aimed at: the owner) */
	if (!whoOk && !ab[LSAB_FLAG] && (ab[LSAB_KIND] == LSAB_HEAL || ab[LSAB_KIND] == LSAB_ARMOR))
	{
		who = owner;
		whoOk = is_user_alive(owner) != 0;
	}
	new bool:tOk = 1 <= target <= MaxClients && is_user_alive(target);
	/* (no freezing, burning or shoving a teammate, unless friendly fire is on) */
	if (tOk && !lsab_may_hurt(target, owner) && lsab_harms(ab[LSAB_KIND]) && !ab[LSAB_FLAG] && !(ab[LSAB_KIND] == LSAB_DAMAGE && ab[LSAB_B] > 0.0))
		return 0;
	new Float:o[3];
	pev(owner, pev_origin, o);
	switch (ab[LSAB_KIND])
	{
		case LSAB_TELEPORT:
		{
			if (!lsab_teleport(owner, pos, ab[LSAB_FLAG]))
			{
				say_center(owner, "LSC_NO_ROOM");
				return 0;
			}
			return 1;
		}
		case LSAB_KNOCKBACK:
		{
			if (!tOk)
				return 0;
			new Float:kb = g_cls[target] >= 0 ? g_cKnock[g_cls[target]] : 1.0;
			return lsab_push(target, o, ab[LSAB_A] * kb, ab[LSAB_B] * kb);
		}
		case LSAB_BOOST:
		{
			new Float:under[3];
			under = o;
			under[2] -= 36.0;
			return lsab_push(owner, under, ab[LSAB_A], ab[LSAB_B]);
		}
		case LSAB_PULL:
		{
			if (ab[LSAB_FLAG])
				return lsab_pull_to(owner, pos, ab[LSAB_A]);
			return tOk ? lsab_pull_to(target, o, ab[LSAB_A]) : 0;
		}
		case LSAB_GRAPPLE:
			return lsab_grapple(owner, pos, ab[LSAB_A], ab[LSAB_B]);
		case LSAB_RELEASE:
		{
			lsab_release(owner);
			return 1;
		}
		case LSAB_FREEZE:
			return whoOk ? lsab_freeze(who, ab[LSAB_A]) : 0;
		case LSAB_SLOW:
			return whoOk ? lsab_slow(who, ab[LSAB_A], ab[LSAB_B]) : 0;
		case LSAB_BURN:
			return whoOk ? lsab_dot(who, owner, 0, ab[LSAB_A], ab[LSAB_B]) : 0;
		case LSAB_POISON:
			return whoOk ? lsab_dot(who, owner, 1, ab[LSAB_A], ab[LSAB_B]) : 0;
		case LSAB_HEAL:
		{
			if (!whoOk)
				return 0;
			if (ab[LSAB_B] > 0.0)
				return lsab_dot(who, owner, 2, ab[LSAB_A], ab[LSAB_B]);
			new Float:most;
			pev(who, pev_max_health, most);
			return lsab_heal(who, ab[LSAB_A], ab[LSAB_C] != 100.0 ? ab[LSAB_C] : floatmax(most, 100.0));
		}
		case LSAB_LIFESTEAL:
		{
			new Float:most;
			pev(owner, pev_max_health, most);
			return dmg > 0.0 ? lsab_heal(owner, dmg * floatclamp(ab[LSAB_A], 0.0, 2.0), floatmax(most, 100.0)) : 0;
		}
		case LSAB_GRAVITY:
			return whoOk ? lsab_gravity(who, ab[LSAB_A], ab[LSAB_B]) : 0;
		case LSAB_SHIELD:
			return lsab_shield(owner, ab[LSAB_A], ab[LSAB_B], ab[LSAB_C] > 0.0);
		case LSAB_CREATURE:
		{
			if (!get_cvar_pointer("ls_creature_ver") || !ab[LSAB_WORD][0])
				return 0;
			new count = clamp(floatround(ab[LSAB_B]), 1, 4), made = 0;
			for (new i = 0; i < count; i++)
			{
				if (global_get(glb_maxEntities) - engfunc(EngFunc_NumberOfEntities) < 64)
				{
					log_amx("[classes] creature refused: the server is near its entity limit");
					break;
				}
				new e = create_entity("ls_creature");
				if (e <= 0)
					break;
				DispatchKeyValue(e, "type", ab[LSAB_WORD]);
				new Float:p[3];
				p[0] = pos[0] + float(i % 2) * 40.0 - 20.0 * float(count > 1);
				p[1] = pos[1] + float(i / 2) * 40.0;
				p[2] = pos[2] + 16.0;
				entity_set_origin(e, p);
				DispatchSpawn(e);
				if (is_valid_ent(e) && !(entity_get_int(e, EV_INT_flags) & FL_KILLME))
					made++;
			}
			return made;
		}
		case LSAB_MARK:
			return whoOk ? lsab_mark(who, ab[LSAB_A], ab[LSAB_COLOR]) : 0;
		case LSAB_DAMAGE:
		{
			if (ab[LSAB_B] > 0.0)
				return area_damage(owner, pos, ab[LSAB_B], ab[LSAB_A]);
			return tOk ? lsab_deal(target, owner, ab[LSAB_A], DMG_GENERIC, 2) : 0;
		}
		case LSAB_EXPLODE:
		{
			/* the game's explosion, sized to the blast (150 units: a weapon's, 20) */
			new fx[LsFx], Float:up[3] = { 0.0, 0.0, 1.0 };
			lsfx_defaults(fx, LSFX_EXPLOSION);
			fx[LSFX_SIZE] = clamp(floatround(ab[LSAB_A] / 7.5), 8, 60);
			lsfx_play(fx, pos, pos, 0, owner, 0, up);
			if (debug_on())
				log_amx("[classes] explode by %d at %.0f %.0f %.0f radius %.0f damage %.0f", owner, pos[0], pos[1], pos[2], ab[LSAB_A], ab[LSAB_B]);
			return area_damage(owner, pos, ab[LSAB_A], ab[LSAB_B]) + 1;
		}
		case LSAB_DASH:
			return lsab_dash(owner, ab[LSAB_A], ab[LSAB_B]);
		case LSAB_JETPACK:
			return lsab_jetpack(owner, ab[LSAB_A], ab[LSAB_B]);
		case LSAB_SPEED:
			return whoOk ? lsab_speedup(who, ab[LSAB_B], ab[LSAB_A], 0) : 0;
		case LSAB_INVISIBLE:
			return whoOk ? lsab_invisible(who, ab[LSAB_A], floatround(ab[LSAB_B]), 0) : 0;
		case LSAB_POWER:
			return whoOk ? lsab_power(who, ab[LSAB_B], ab[LSAB_A], 0) : 0;
		case LSAB_ARMOR:
			return whoOk ? lsab_armor(who, ab[LSAB_A], ab[LSAB_C]) : 0;
		case LSAB_AMMO:
		{
			if (!whoOk)
				return 0;
			new csw = get_user_weapon(who);
			if (csw <= 0 || csw >= sizeof MAXBP || MAXBP[csw] <= 1)
				return 0;
			new have = cs_get_user_bpammo(who, csw);
			if (have >= MAXBP[csw])
				return 0;
			cs_set_user_bpammo(who, csw, min(have + 30 * clamp(floatround(ab[LSAB_A]), 1, 10), MAXBP[csw]));
			return 1;
		}
		case LSAB_DOUBLEJUMP:
			return lsab_double_jump(owner, floatround(ab[LSAB_A]), ab[LSAB_B], ab[LSAB_C]);
		case LSAB_WALLCLIMB:
			return lsab_wall_climb(owner, ab[LSAB_A], ab[LSAB_B]);
		case LSAB_AURA:
			return lsab_aura(owner, ab[LSAB_A], ab[LSAB_C], ab[LSAB_B], ab[LSAB_FLAG]);
		case LSAB_SCREAM:
			return lsab_scream(owner, ab[LSAB_A], ab[LSAB_C], ab[LSAB_B]);
	}
	/* (weapon-only behaviors: projectiles, zoom, charge, mode, steal ammo) */
	return 0;
}

stock run_list(const list[][LsAb], n, owner, target, const Float:pos[3], Float:dmg)
{
	new ran = 0;
	for (new k = 0; k < n; k++)
		ran += run_ab(list[k], owner, target, pos, dmg);
	return ran;
}

/* a passive trigger: its behaviors and effects */
stock fire_trigger(id, t, other, Float:dmg)
{
	new c = g_cls[id];
	if (c < 0 || g_susp[id])
		return 0;
	new i = TRI(c, t);
	if (!g_trN[i] && !g_trFxN[i])
		return 0;
	if (g_trDepth > 2)
		return 0;
	g_trDepth++;
	/* (a trigger's damage is no ability slot's: not of this player's, not of whoever set it off) */
	new slot = g_curSlot;
	g_curSlot = -1;
	lsfx_shot(id);
	new Float:o[3], Float:up[3] = { 0.0, 0.0, 1.0 };
	pev(id, pev_origin, o);
	new ran = g_trN[i] ? run_list(g_tr[i], g_trN[i], id, other, o, dmg) : 0;
	if (g_trFxN[i])
	{
		lsfx_shot(id);
		lsfx_play_all(g_trFx[i], g_trFxN[i], o, o, id, id, other, up);
	}
	g_curSlot = slot;
	g_trDepth--;
	if (debug_on())
		log_amx("[classes] trigger %s of %d (%s): %d behaviors ran", LSC_TR_WORDS[t], id, g_cName[c], ran);
	return ran;
}

/* an ability runs (key, command, bot or API): cooldown and uses first. 1 when it ran */
stock run_ability(id, s, bool:passive = false, bool:quiet = false)
{
	if (!is_user_alive(id) || !(0 <= s < LSC_SLOTS))
		return 0;
	new c = g_cls[id];
	if (c < 0 || g_susp[id])
		return 0;
	new i = ABI(c, s);
	if (!g_abN[i])
		return 0;
	new Float:now = get_gametime();
	if (!passive)
	{
		if (g_abKey[i] == LSC_KEY_PASSIVE)
			return 0;
		if (g_freeze)
		{
			if (!quiet)
				say_center(id, "LSC_FREEZE");
			return 0;
		}
		if (g_abUses[i] && g_used[id][s] >= g_abUses[i])
		{
			if (!quiet)
				say_center(id, "LSC_NO_USES", g_abName[i]);
			if (debug_on())
				log_amx("[classes] %d %s refused: no uses left (%d of %d)", id, g_abName[i], g_used[id][s], g_abUses[i]);
			return 0;
		}
		if (now < g_ready[id][s])
		{
			new secs[8];
			num_to_str(floatround(g_ready[id][s] - now, floatround_ceil), secs, charsmax(secs));
			if (!quiet)
				say_center(id, "LSC_NOT_READY", g_abName[i], secs);
			if (debug_on())
				log_amx("[classes] %d %s refused: ready in %.1f s", id, g_abName[i], g_ready[id][s] - now);
			return 0;
		}
	}
	if (g_abDepth >= AB_DEEP)
	{
		if (debug_on())
			log_amx("[classes] %d %s refused: %d abilities deep", id, g_abName[i], g_abDepth);
		return 0;
	}
	g_abDepth++;
	new ran = do_ability(id, c, s, passive, quiet);
	g_abDepth--;
	return ran;
}

/* ... the ability itself, whatever kept it from running already checked */
stock do_ability(id, c, s, bool:passive, bool:quiet)
{
	new i = ABI(c, s), Float:now = get_gametime();
	new Float:pos[3], hit;
	aim_end(id, pos, hit);
	new target = (1 <= hit <= MaxClients && is_user_alive(hit)) ? hit : 0;
	g_curSlot = s;
	/* (what its behaviors draw starts a new effect count) */
	lsfx_shot(id);
	new ran = run_list(g_ab[i], g_abN[i], id, target, pos, 0.0);
	g_curSlot = -1;
	if (!ran)
	{
		if (!passive && !quiet)
			say_center(id, "LSC_NOT_NOW", g_abName[i]);
		if (debug_on())
			log_amx("[classes] %d %s: nothing to do now (not spent)", id, g_abName[i]);
		return 0;
	}
	if (!passive)
	{
		g_ready[id][s] = now + g_abCd[i];
		g_used[id][s]++;
		g_usedLife[id] = true;
		g_lastUse[id][s] = now;
		g_lastAny[id] = now;
	}
	new Float:o[3], Float:up[3] = { 0.0, 0.0, 1.0 };
	pev(id, pev_origin, o);
	if (g_abSnd[i][0])
		emit_sound(id, CHAN_ITEM, g_abSnd[i], VOL_NORM, ATTN_NORM, 0, PITCH_NORM);
	if (g_abFxN[i])
	{
		lsfx_shot(id);
		lsfx_play_all(g_abFx[i], g_abFxN[i], o, pos, id, id, target, up);
	}
	g_hudNext[id] = 0.0;
	if (debug_on())
	{
		new Float:v[3];
		pev(id, pev_velocity, v);
		log_amx("[classes] %d used %s (%s, slot %d): %d behaviors, velocity %.0f %.0f %.0f, use %d, ready in %.1f s",
			id, g_abName[i], g_cName[c], s + 1, ran, v[0], v[1], v[2], g_used[id][s], g_abCd[i]);
	}
	new r;
	ExecuteForward(g_fwAbility, r, id, c, s + 1);
	return 1;
}

/* the slot on a key, -1 none */
stock slot_on(id, key)
{
	new c = g_cls[id];
	if (c < 0)
		return -1;
	for (new s = 0; s < g_cLast[c]; s++)
		if (g_abN[ABI(c, s)] && g_abOn[ABI(c, s)] == key)
			return s;
	return -1;
}

/* does this key open the player's ability menu? */
stock bool:menu_on(id, key)
	return g_cls[id] >= 0 && !g_susp[id] && g_cMenuKey[g_cls[id]] == key && !is_user_bot(id);

/* the use key means an ability only when it can't mean anything else (gm_customweapons' rule):
   nothing usable in front, no planted bomb, hostage, ball, mounted gun or vehicle near, not riding */
stock bool:use_free(id)
{
	if (pev(id, pev_aiment) > 0 || pev(id, pev_movetype) == MOVETYPE_FOLLOW)
		return false;
	new Float:src[3], Float:ofs[3], Float:ang[3], Float:dir[3], Float:end[3];
	pev(id, pev_origin, src);
	pev(id, pev_view_ofs, ofs);
	for (new i = 0; i < 3; i++)
		src[i] += ofs[i];
	pev(id, pev_v_angle, ang);
	engfunc(EngFunc_MakeVectors, ang);
	global_get(glb_v_forward, dir);
	for (new i = 0; i < 3; i++)
		end[i] = src[i] + dir[i] * 96.0;
	engfunc(EngFunc_TraceLine, src, end, DONT_IGNORE_MONSTERS, id, 0);
	new hit = get_tr2(0, TR_pHit);
	if (hit > 0 && pev_valid(hit))
		return false;
	static const NEAR[][] = { "grenade", "hostage_entity", "monster_scientist", "func_tank", "func_tankmortar", "func_vehicle",
		"func_pushable", "func_button", "func_door", "func_rot_button", "momentary_rot_button", "ls_vehicle", "ls_mounted", "lsg_ball", "sj_ball", "soccerjam", "ball" };
	new e = -1;
	while ((e = engfunc(EngFunc_FindEntityInSphere, e, src, 140.0)) > 0)
	{
		if (!pev_valid(e) || e == id)
			continue;
		new cls[32];
		pev(e, pev_classname, cls, charsmax(cls));
		for (new k = 0; k < sizeof NEAR; k++)
			if (equal(cls, NEAR[k]) || (k >= 13 && containi(cls, NEAR[k]) >= 0) || containi(cls, "vehicle") >= 0 || containi(cls, "mounted") >= 0)
			{
				if (k == 0)
				{
					new m[32];
					pev(e, pev_model, m, charsmax(m));
					if (containi(m, "c4") < 0)
						continue;
				}
				return false;
			}
	}
	return true;
}

/* the game's keys */
public fm_cmdstart(id, uc, seed)
{
	if (!(1 <= id <= MaxClients))
		return FMRES_IGNORED;
	new buttons = get_uc(uc, UC_Buttons), last = g_lsabLastBtn[id];
	if (lsab_cmd(id, buttons) && debug_on())
	{
		new Float:v[3];
		pev(id, pev_velocity, v);
		log_amx("[classes] %d double jump / wall climb: velocity %.0f %.0f %.0f, jumps left %d", id, v[0], v[1], v[2], g_lsabDjLeft[id]);
	}
	if (!is_user_alive(id) || g_cls[id] < 0)
		return FMRES_IGNORED;
	new res = FMRES_IGNORED;
	new imp = get_uc(uc, UC_Impulse);
	if (imp == 100 || imp == 201)
	{
		new s = slot_on(id, imp == 100 ? LSC_KEY_FLASHLIGHT : LSC_KEY_SPRAY);
		if (s >= 0)
		{
			set_uc(uc, UC_Impulse, 0);
			run_ability(id, s);
			res = FMRES_HANDLED;
		}
		else if (menu_on(id, imp == 100 ? LSC_KEY_FLASHLIGHT : LSC_KEY_SPRAY))
		{
			set_uc(uc, UC_Impulse, 0);
			am_toggle(id);
			res = FMRES_HANDLED;
		}
	}
	/* jump in the air (not swimming or on a ladder: a jump there is a swim up or a let go) */
	if ((buttons & IN_JUMP) && !(last & IN_JUMP) && !(pev(id, pev_flags) & FL_ONGROUND) && pev(id, pev_movetype) == MOVETYPE_WALK && pev(id, pev_waterlevel) < 2)
	{
		/* (quiet when it can't: jumping in the air is common, a refusal each time would nag) */
		new s = slot_on(id, LSC_KEY_JUMP_AIR);
		if (s >= 0)
			run_ability(id, s, false, true);
	}
	/* hold use 0.4 s */
	if (buttons & IN_USE)
	{
		new Float:now = get_gametime();
		if (!g_useHeld[id])
		{
			g_useHeld[id] = true;
			g_useAt[id] = now;
			g_useDone[id] = false;
		}
		else if (!g_useDone[id] && now - g_useAt[id] >= 0.4)
		{
			g_useDone[id] = true;
			new s = slot_on(id, LSC_KEY_USE_HOLD);
			if (s >= 0 && use_free(id))
				run_ability(id, s);
			else if (s < 0 && menu_on(id, LSC_KEY_USE_HOLD) && use_free(id))
				am_toggle(id);
		}
	}
	else
		g_useHeld[id] = false;
	return res;
}

public cmd_nightvision(id)
{
	if (!is_user_alive(id))
		return PLUGIN_CONTINUE;
	new s = slot_on(id, LSC_KEY_NIGHTVISION);
	if (s < 0)
	{
		if (!menu_on(id, LSC_KEY_NIGHTVISION))
			return PLUGIN_CONTINUE;
		am_toggle(id);
		return PLUGIN_HANDLED;
	}
	run_ability(id, s);
	return PLUGIN_HANDLED;
}

public cmd_abilities(id)
{
	if (1 <= id <= MaxClients)
		am_toggle(id);
	return PLUGIN_HANDLED;
}

public cmd_ability(id)
{
	new arg[8];
	read_argv(1, arg, charsmax(arg));
	new s = str_to_num(arg) - 1;
	if (0 <= s < LSC_SLOTS)
		run_ability(id, s);
	return PLUGIN_HANDLED;
}

public cmd_say(id)
{
	new text[64];
	read_args(text, charsmax(text));
	remove_quotes(text);
	trim(text);
	if (equali(text, "/ability ", 9) || equali(text, "!ability ", 9))
	{
		new s = str_to_num(text[9]) - 1;
		if (0 <= s < LSC_SLOTS)
			run_ability(id, s);
		return PLUGIN_HANDLED;
	}
	if (equali(text, "/abilities") || equali(text, "!abilities"))
	{
		am_toggle(id);
		return PLUGIN_HANDLED;
	}
	return PLUGIN_CONTINUE;
}

/* ======================================================================================== */
/* ---- the ability menu: the abilities no key is left for, then the ones on keys ---- */

/* the abilities it lists, in order (always the same for a class: a number keeps its ability) */
stock am_list(c, list[LSC_SLOTS])
{
	new n = 0;
	for (new s = 0; s < g_cLast[c]; s++)
		if (g_abN[ABI(c, s)] && g_abOn[ABI(c, s)] == LSC_KEY_MENU)
			list[n++] = s;
	for (new s = 0; s < g_cLast[c]; s++)
		if (g_abN[ABI(c, s)] && g_abOn[ABI(c, s)] != LSC_KEY_MENU && g_abOn[ABI(c, s)] != LSC_KEY_PASSIVE)
			list[n++] = s;
	return n;
}

/* is it on this player's screen? */
stock bool:am_open(id)
{
	if (g_amUntil[id] <= get_gametime() || !is_user_connected(id))
		return false;
	new menu, keys;
	get_user_menu(id, menu, keys);
	return menu == g_amId;
}

stock am_close(id)
{
	if (am_open(id))
		show_menu(id, 0, "^n", 1);
	g_amUntil[id] = 0.0;
}

stock am_toggle(id)
{
	if (am_open(id))
	{
		am_close(id);
		return;
	}
	g_amPage[id] = 0;
	g_amUntil[id] = get_gametime() + AM_SECS;
	am_show(id);
}

/* cuts text to len bytes, never inside a letter */
stock utf8_cut(text[], len)
{
	if (strlen(text) <= len)
		return;
	while (len > 0 && (text[len] & 0xC0) == 0x80)
		len--;
	text[len] = 0;
}

/* draws it for the time it has left */
stock am_show(id)
{
	if (!is_user_connected(id) || is_user_bot(id))
	{
		g_amUntil[id] = 0.0;
		return;
	}
	new c = is_user_alive(id) && !g_susp[id] ? g_cls[id] : -1, list[LSC_SLOTS];
	new n = c >= 0 ? am_list(c, list) : 0;
	if (!n)
	{
		g_amUntil[id] = 0.0;
		client_print(id, print_center, "%L", id, "LSC_NO_ABILITIES");
		return;
	}
	new Float:now = get_gametime(), pages = (n + AM_PAGE - 1) / AM_PAGE;
	g_amPage[id] = clamp(g_amPage[id], 0, pages - 1);
	g_amCls[id] = c;
	g_amNext[id] = now + 1.0;
	g_amCooling[id] = false;
	/* (the game takes 512 bytes: when long names pass it, they're cut) */
	new text[512], at, keys;
	for (new cut = 31; cut >= 11; cut -= 10)
	{
		at = formatex(text, charsmax(text), pages > 1 ? "\y%L \d%d/%d^n" : "\y%L^n", id, "LSC_AB_MENU", g_amPage[id] + 1, pages);
		keys = MENU_KEY_0;
		for (new k = 0; k < AM_PAGE && g_amPage[id] * AM_PAGE + k < n; k++)
		{
			new s = list[g_amPage[id] * AM_PAGE + k], i = ABI(c, s), name[32], bool:off = true;
			copy(name, charsmax(name), g_abName[i]);
			utf8_cut(name, cut);
			keys |= 1 << k;
			new st[32];
			if (g_abUses[i] && g_used[id][s] >= g_abUses[i])
				formatex(st, charsmax(st), " %L", id, "LSC_HUD_NONE_LEFT");
			else if (now < g_ready[id][s])
			{
				formatex(st, charsmax(st), " %ds", floatround(g_ready[id][s] - now, floatround_ceil));
				g_amCooling[id] = true;
			}
			else
				off = false;
			at += formatex(text[at], charsmax(text) - at, "\r%d. %s%s\y%s", k + 1, off ? "\d" : "\w", name, st);
			if (g_abUses[i] && g_used[id][s] < g_abUses[i])
				at += formatex(text[at], charsmax(text) - at, " (%d)", g_abUses[i] - g_used[id][s]);
			if (g_abOn[i] != LSC_KEY_MENU)
			{
				new kl[24];
				key_label(id, g_abOn[i], kl, charsmax(kl));
				at += formatex(text[at], charsmax(text) - at, " \d[%s]", kl);
			}
			at += formatex(text[at], charsmax(text) - at, "^n");
		}
		if (pages > 1)
		{
			at += formatex(text[at], charsmax(text) - at, "\r8. \w%L  \r9. \w%L^n", id, "LSC_AB_BACK", id, "LSC_AB_NEXT");
			keys |= MENU_KEY_8 | MENU_KEY_9;
		}
		at += formatex(text[at], charsmax(text) - at, "\r0. \w%L", id, "LSC_AB_CLOSE");
		if (at < charsmax(text) - 1)
			break;
	}
	show_menu(id, keys, text, max(floatround(g_amUntil[id] - now, floatround_ceil), 1), AM_TITLE);
}

/* a number was pressed (key 0 is 1 ... key 9 is 0) */
public am_pick(id, key)
{
	new Float:now = get_gametime(), Float:until = g_amUntil[id], c = g_cls[id], list[LSC_SLOTS];
	g_amUntil[id] = 0.0;
	if (until <= now || key == 9 || !is_user_alive(id) || c < 0 || c != g_amCls[id] || g_susp[id])
		return PLUGIN_HANDLED;
	new n = am_list(c, list);
	if (key == 7 || key == 8)
	{
		/* (round from the last page to the first) */
		new pages = (n + AM_PAGE - 1) / AM_PAGE;
		g_amPage[id] = (g_amPage[id] + (key == 8 ? 1 : pages - 1)) % max(pages, 1);
		g_amUntil[id] = now + AM_SECS;
		am_show(id);
		return PLUGIN_HANDLED;
	}
	new at = g_amPage[id] * AM_PAGE + key;
	if (at >= n)
		return PLUGIN_HANDLED;
	/* (refused: the menu stays, for another) */
	if (!run_ability(id, list[at]) && is_user_alive(id) && g_cls[id] == c && until - now > 0.5)
	{
		g_amUntil[id] = until;
		am_show(id);
	}
	return PLUGIN_HANDLED;
}

/* ======================================================================================== */
/* ---- the menu ---- */

stock key_label(id, key, out[], len)
{
	static const KEYS[LSC_KEYS][] = { "LSC_KEY_FLASHLIGHT", "LSC_KEY_NIGHTVISION", "LSC_KEY_SPRAY", "LSC_KEY_USE_HOLD", "LSC_KEY_JUMP_AIR", "LSC_KEY_PASSIVE", "LSC_KEY_MENU" };
	formatex(out, len, "%L", id, KEYS[clamp(key, 0, LSC_KEYS - 1)]);
}

stock class_line(id, c, out[], len)
{
	new n = formatex(out, len, "%L", id, "LSC_MENU_STATS", g_cHealth[c], g_cSpeed[c], g_cJump[c]), shown = 0, more = 0;
	for (new s = 0; s < g_cLast[c]; s++)
	{
		new i = ABI(c, s);
		if (!g_abN[i])
			continue;
		/* (a menu line has room for three) */
		if (shown >= 3)
		{
			more++;
			continue;
		}
		shown++;
		new k[24];
		key_label(id, g_abOn[i], k, charsmax(k));
		n += formatex(out[n], len - n, "%s%s (%s)", shown > 1 ? ", " : " | ", g_abName[i], k);
	}
	if (more)
		n += formatex(out[n], len - n, ", +%d", more);
}

public cmd_menu(id)
{
	g_menuStation[id] = false;
	g_menuOnly[id][0] = 0;
	show_class_menu(id);
	return PLUGIN_HANDLED;
}

/* the classes a menu lists, in order: the mode's offer; at a class changer the ones its classes=
   names among them (every class in classes.ini it names, in a mode that offers none) */
stock menu_list(id, list[MAX_C])
{
	new n = 0;
	if (g_menuStation[id] && g_menuOnly[id][0] && !g_nOffer)
	{
		for (new c = 0; c < g_n; c++)
			if (g_cIn[c] && in_list(g_menuOnly[id], g_cName[c]))
				list[n++] = c;
		return n;
	}
	for (new k = 0; k < g_nOffer; k++)
	{
		new c = g_offerOrder[k];
		if (g_menuStation[id] && g_menuOnly[id][0] && !in_list(g_menuOnly[id], g_cName[c]))
			continue;
		list[n++] = c;
	}
	return n;
}

stock show_class_menu(id)
{
	if (!is_user_connected(id) || is_user_bot(id))
		return;
	if (zp_owned(id))
	{
		/* (Zombie Escape runs on Zombie Plague 5.0's core: it says Zombie Escape there) */
		client_print(id, print_chat, "%L", id, LibraryExists("gm_ze", LibType_Library) ? "LSC_ZE_OWNS" : "LSC_ZP_OWNS");
		return;
	}
	new list[MAX_C], n = menu_list(id, list);
	if (!n)
	{
		client_print(id, print_chat, "%L", id, "LSC_NONE_HERE");
		return;
	}
	if (g_pick != PICK_MENU && g_modeFile)
	{
		client_print(id, print_chat, "%L", id, "LSC_NOT_PICKED");
		return;
	}
	new title[64];
	formatex(title, charsmax(title), "%L", id, "LSC_MENU_TITLE");
	new menu = menu_create(title, "menu_handler"), longest = 0;
	for (new k = 0; k < n; k++)
	{
		new c = list[k], item[220], line[160], info[8];
		class_line(id, c, line, charsmax(line));
		if (g_cDesc[c][0])
			longest = max(longest, formatex(item, charsmax(item), "%s%s \d- %s^n   \d%s", g_cDisp[c], c == g_cls[id] ? " \y*" : "", g_cDesc[c], line));
		else
			longest = max(longest, formatex(item, charsmax(item), "%s%s^n   \d%s", g_cDisp[c], c == g_cls[id] ? " \y*" : "", line));
		/* (s: picked at a class changer, applies now) */
		formatex(info, charsmax(info), "%d%s", c, g_menuStation[id] ? "s" : "");
		menu_additem(menu, item, info, 0, g_menuCb);
	}
	/* (the game shows 512 bytes of a menu: as many of the longest as fit beside the title and
	   Back / More / Exit, up to 5 a page) */
	menu_setprop(menu, MPROP_PERPAGE, clamp((512 - 120 - strlen(title)) / (longest + 8), 1, 5));
	menu_display(id, menu, 0);
}

public menu_item_cb(id, menu, item)
{
	new info[8], acc, cb;
	menu_item_getinfo(menu, item, acc, info, charsmax(info), _, _, cb);
	new c = str_to_num(info);
	return (fits(id, c) && (!full(id, c) || g_cls[id] == c)) ? ITEM_ENABLED : ITEM_DISABLED;
}

public menu_handler(id, menu, item)
{
	if (item < 0)
	{
		menu_destroy(menu);
		return PLUGIN_HANDLED;
	}
	new info[8], acc, cb;
	menu_item_getinfo(menu, item, acc, info, charsmax(info), _, _, cb);
	menu_destroy(menu);
	new c = str_to_num(info), bool:station = contain(info, "s") > 0;
	if (0 <= c < g_n)
		pick_class(id, c, station);
	return PLUGIN_HANDLED;
}

/* a player's own pick (the menu, or lsc_pick): refused when the class is for the other team or has no
   place left, counting the places others picked for their next spawn. 1 picked, 0 refused */
stock pick_class(id, c, bool:station)
{
	if (zp_owned(id))
		return 0;
	if (!fits(id, c))
	{
		client_print(id, print_center, "%L", id, "LSC_OTHER_TEAM", g_cDisp[c]);
		return 0;
	}
	if (full(id, c) && g_cls[id] != c)
	{
		client_print(id, print_center, "%L", id, "LSC_FULL", g_cDisp[c], g_cLimit[c]);
		return 0;
	}
	g_next[id] = c;
	g_setBy[id] = false;
	/* a class changer: now, with no more health than they had (it isn't a heal) */
	if (station && is_user_alive(id))
	{
		if (g_cls[id] != c)
		{
			new hp = get_user_health(id);
			apply_class(id, c);
			if (hp < get_user_health(id))
				set_user_health(id, max(hp, 1));
		}
		client_print(id, print_center, "%L", id, "LSC_NOW", g_cDisp[c]);
		return 1;
	}
	/* now: their first pick this life, or change = now, within 10 s of spawning */
	if (is_user_alive(id) && (g_cls[id] < 0 || (g_changeNow && !g_usedLife[id])) && get_gametime() - g_spawnAt[id] <= 10.0)
	{
		/* (the damage taken stays taken: switching back and forth isn't a heal) */
		if (g_cls[id] != c)
		{
			new Float:most;
			pev(id, pev_max_health, most);
			new lost = g_cls[id] >= 0 ? floatround(most) - get_user_health(id) : 0;
			apply_class(id, c);
			if (lost > 0)
				set_user_health(id, max(get_user_health(id) - lost, 1));
		}
		client_print(id, print_center, "%L", id, "LSC_NOW", g_cDisp[c]);
	}
	else
		client_print(id, print_center, "%L", id, "LSC_PICKED", g_cDisp[c]);
	return 1;
}

/* ======================================================================================== */
/* ---- the HUD line, bots, timers: every frame ---- */

/* three abilities or fewer, each on a key: each one's state, "ready" said. More: "ready" unsaid, and
   one entry for the menu's. Lines of at most 68 bytes either way (AMX Mod X breaks a HUD line at 69) */
stock hud_line(id, out[], len, &lines)
{
	new c = g_cls[id], n = 0, width = 0;
	out[0] = 0;
	lines = 1;
	if (c < 0)
		return;
	new Float:now = get_gametime(), bool:many = g_cKeyed[c] > 3 || g_cMenuN[c] > 0, ready = 0;
	for (new s = 0; s <= g_cLast[c]; s++)
	{
		new one[128], m = 0, k[24];
		if (s == g_cLast[c])
		{
			/* (after the last: the menu's) */
			if (!g_cMenuN[c])
				break;
			key_label(id, g_cMenuKey[c], k, charsmax(k));
			m = formatex(one, charsmax(one), "%L", id, "LSC_HUD_MENU", k, ready, g_cMenuN[c]);
		}
		else
		{
			new i = ABI(c, s);
			if (!g_abN[i] || g_abOn[i] == LSC_KEY_PASSIVE)
				continue;
			new bool:out_of = g_abUses[i] && g_used[id][s] >= g_abUses[i];
			if (g_abOn[i] == LSC_KEY_MENU)
			{
				if (!out_of && now >= g_ready[id][s])
					ready++;
				continue;
			}
			new st[24];
			key_label(id, g_abOn[i], k, charsmax(k));
			if (out_of)
				formatex(st, charsmax(st), " %L", id, "LSC_HUD_NONE_LEFT");
			else if (now < g_ready[id][s])
				formatex(st, charsmax(st), " %ds", floatround(g_ready[id][s] - now, floatround_ceil));
			else if (!many)
				formatex(st, charsmax(st), " %L", id, "LSC_HUD_READY");
			m = formatex(one, charsmax(one), "%s [%s]%s", g_abName[i], k, st);
			if (g_abUses[i] && !out_of)
				m += formatex(one[m], charsmax(one) - m, " (%d)", g_abUses[i] - g_used[id][s]);
		}
		/* (any line past 68 bytes breaks: three long names too) */
		if (width && width + 4 + m > 68)
		{
			n += formatex(out[n], len - n, "^n%s", one);
			width = m;
			lines++;
		}
		else
		{
			n += formatex(out[n], len - n, "%s%s", n ? "    " : "", one);
			width += m + (width ? 4 : 0);
		}
	}
}

stock show_hud(id, Float:now)
{
	if (is_user_bot(id) && !debug_on())
		return;
	new line[384], lines;
	hud_line(id, line, charsmax(line), lines);
	if (equal(line, g_hudText[id]) && now < g_hudAgain[id])
		return;
	if (!equal(line, g_hudText[id]) && debug_on())
		log_amx("[classes] hud %d: %s", id, line[0] ? line : "(none)");
	copy(g_hudText[id], charsmax(g_hudText[]), line);
	g_hudAgain[id] = now + 10.0;
	if (is_user_bot(id))
		return;
	/* (more lines grow up, off the health and ammo) */
	set_hudmessage(255, 200, 80, -1.0, 0.86 - 0.03 * float(lines - 1), 0, 0.0, 12.0, 0.0, 0.2, -1);
	ShowSyncHudMsg(id, g_hudSync, "%s", line);
}

public server_frame()
{
	if (!g_n && !g_powers)
		return;
	/* (a run time error inside a trigger leaves it high) */
	g_trDepth = 0;
	g_abDepth = 0;
	lsab_think();
	new Float:now = get_gametime();
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || g_cls[id] < 0 || g_susp[id])
			continue;
		new c = g_cls[id];
		if (now >= g_hudNext[id])
		{
			/* (more cooldowns to count: half as often) */
			g_hudNext[id] = now + (g_cKeyed[c] > 3 || g_cMenuN[c] ? 0.5 : 0.25);
			show_hud(id, now);
		}
		/* an open ability menu counts its cooldowns down */
		if (g_amUntil[id] > now && now >= g_amNext[id])
		{
			g_amNext[id] = now + 1.0;
			if (!am_open(id))
				g_amUntil[id] = 0.0;
			else if (g_amCooling[id])
				am_show(id);
		}
		if (g_trN[TRI(c, LSC_TR_TIMER)] && now >= g_timerNext[id])
		{
			g_timerNext[id] = now + g_cTimer[c];
			fire_trigger(id, LSC_TR_TIMER, 0, 0.0);
		}
		/* low health crossed back up: it may fire again */
		if (g_lowFired[id] && get_user_health(id) >= g_cLow[c])
			g_lowFired[id] = false;
		if (is_user_bot(id) && now >= g_botNext[id])
		{
			g_botNext[id] = now + 0.2;
			bot_abilities(id, c, now);
		}
	}
}

public ev_new_round()
{
	g_round++;
	g_freeze = get_cvar_num("mp_freezetime") > 0;
}

public ev_round_start()
{
	g_freeze = false;
	g_roundAt = get_gametime();
}

/* ======================================================================================== */
/* ---- bots (docs/CLASSES.md §4) ---- */

/* a bot's aggression, teamwork (0-1), skill (0-3) and whether it likes snipers: gm_people's
   person when it runs (the same table it tells the brain), else a roll from its name */
stock bot_traits(id, &Float:aggr, &Float:team, &skill, &bool:sniper)
{
	static const Float:AGGR[] = { 0.9, 0.65, 0.35, 0.2, 0.15, 0.35, 0.95, 0.5, 0.4, 0.55, 0.6 };
	static const Float:TEAM[] = { 0.25, 0.2, 0.05, 0.35, 0.3, 0.3, 0.15, 0.45, 0.05, 0.75, 0.25 };
	new style = -1;
	if (LibraryExists("gm_people", LibType_Library))
	{
		style = people_get(id, "style");
		skill = people_get(id, "skill");
	}
	if (style < 0 || style >= sizeof AGGR)
	{
		new name[32], h = 0;
		get_user_name(id, name, charsmax(name));
		for (new i = 0; name[i]; i++)
			h = (h * 31 + name[i]) & 0xFFFFFF;
		style = h % sizeof AGGR;
		skill = (h / 11) % 4;
	}
	aggr = AGGR[style];
	team = TEAM[style];
	skill = clamp(skill, 0, 3);
	sniper = style == 5;
}

stock bot_choose(id)
{
	new Float:aggr, Float:team, skill, bool:sniper;
	bot_traits(id, aggr, team, skill, sniper);
	new best = -1, Float:bestScore = -100.0;
	for (new k = 0; k < g_nOffer; k++)
	{
		new c = g_offerOrder[k];
		if (!can_pick(id, c))
			continue;
		new Float:sc;
		switch (g_cTaste[c])
		{
			case LSC_TASTE_ASSAULT: sc = aggr;
			case LSC_TASTE_SUPPORT: sc = team;
			case LSC_TASTE_SNIPER: sc = sniper ? 1.0 : 0.1;
			case LSC_TASTE_SCOUT: sc = 0.25 * float(skill) * 0.6 + aggr * 0.3;
			case LSC_TASTE_STEALTH: sc = 0.25 * float(skill) * 0.6 + (1.0 - aggr) * 0.3;
			case LSC_TASTE_TANK: sc = 0.25 * float(3 - skill) * 0.8;
		}
		/* a little randomness, and a team isn't all one class */
		sc += random_float(0.0, 0.35) - 0.15 * float(taken(id, c));
		if (sc > bestScore)
		{
			bestScore = sc;
			best = c;
		}
	}
	if (debug_on())
		log_amx("[classes] bot %d chose %s (aggression %.2f teamwork %.2f skill %d sniper %d)", id, best >= 0 ? g_cName[best] : "none", aggr, team, skill, sniper);
	return best;
}

/* a mode where the teams don't just fight (Jailbreak: only a rebel and the guards) */
stock bool:at_war(id, p)
{
	if (callfunc_begin("api_fights", "gm_jail.amxx") != 1)
		return true;
	callfunc_push_int(id);
	callfunc_push_int(p);
	return callfunc_end() != 0;
}

/* the nearest enemy the bot can see in front of it (0 none), and its distance */
stock bot_enemy(id, &Float:dist)
{
	new Float:o[3], Float:ang[3], Float:fwd[3], best = 0;
	dist = 99999.0;
	pev(id, pev_origin, o);
	pev(id, pev_v_angle, ang);
	engfunc(EngFunc_MakeVectors, ang);
	global_get(glb_v_forward, fwd);
	for (new p = 1; p <= MaxClients; p++)
	{
		if (p == id || !is_user_alive(p) || lsab_mates(id, p))
			continue;
		new Float:e[3], Float:d[3];
		pev(p, pev_origin, e);
		new Float:l = get_distance_f(o, e);
		if (l > 2000.0 || l >= dist)
			continue;
		for (new k = 0; k < 3; k++)
			d[k] = (e[k] - o[k]) / floatmax(l, 1.0);
		if (d[0] * fwd[0] + d[1] * fwd[1] + d[2] * fwd[2] < 0.5 || !lsab_sees(id, p) || !at_war(id, p))
			continue;
		best = p;
		dist = l;
	}
	return best;
}

/* the living player a player aims at (0 none) */
stock aimed_at(id)
{
	new Float:pos[3], hit;
	aim_end(id, pos, hit);
	return (1 <= hit <= MaxClients && is_user_alive(hit)) ? hit : 0;
}

stock mates_near(id, Float:r, Float:below)
{
	new Float:o[3], n = 0;
	pev(id, pev_origin, o);
	for (new p = 1; p <= MaxClients; p++)
	{
		if (p == id || !is_user_alive(p) || !lsab_mates(id, p))
			continue;
		new Float:e[3];
		pev(p, pev_origin, e);
		if (get_distance_f(o, e) > r)
			continue;
		if (below > 0.0)
		{
			new Float:hp, Float:most;
			pev(p, pev_health, hp);
			pev(p, pev_max_health, most);
			if (hp >= below * floatmax(most, 100.0))
				continue;
		}
		n++;
	}
	return n;
}

stock bot_abilities(id, c, Float:now)
{
	if (g_freeze || now - g_lastAny[id] < floatmax(g_botGap[id], 1.0))
		return;
	/* more than three abilities: the one longest unused goes first, with a longer pause between any
	   two and between two of a kind (six dashes aren't one after the other) */
	static const Float:KIND_GAP[LSC_BOTS] = { 0.0, 3.0, 6.0, 3.0, 5.0, 0.0 };
	new bool:many = g_cKeyed[c] + g_cMenuN[c] > 3, pick = -1;
	/* (looked up once, when something asks) */
	new aimed = -1, hurtMates = -1, mates = -1;
	new Float:hp, Float:most, Float:v[3];
	pev(id, pev_health, hp);
	pev(id, pev_max_health, most);
	most = floatmax(most, 1.0);
	pev(id, pev_velocity, v);
	new Float:dist, enemy = bot_enemy(id, dist);
	new Float:frac = hp / most;
	new Float:aggr, Float:team, skill, bool:sniper;
	bot_traits(id, aggr, team, skill, sniper);
	for (new s = 0; s < g_cLast[c]; s++)
	{
		new i = ABI(c, s);
		if (!g_abN[i] || g_abKey[i] == LSC_KEY_PASSIVE || g_abBot[i] == LSC_BOT_NEVER)
			continue;
		if (now < g_ready[id][s] || now < g_botPause[id][s] || (g_abUses[i] && g_used[id][s] >= g_abUses[i]))
		{
			g_botWant[id][s] = 0.0;
			continue;
		}
		new bool:want = false;
		if (g_abBot[i] == LSC_BOT_FIGHT && g_abAims[i] && enemy > 0 && aimed < 0)
			aimed = aimed_at(id);
		if (g_abBot[i] == LSC_BOT_HEAL && hurtMates < 0)
			hurtMates = mates_near(id, 300.0, 0.6);
		if (g_abBot[i] == LSC_BOT_SUPPORT && mates < 0)
			mates = mates_near(id, 500.0, 0.0);
		switch (g_abBot[i])
		{
			case LSC_BOT_FIGHT: want = enemy > 0 && !(frac < 0.4 && dist < 800.0) && (g_abReach[i] <= 0.0 || dist <= g_abReach[i] * 0.9)
				&& (!g_abAims[i] || aimed == enemy);
			case LSC_BOT_ESCAPE: want = frac < 0.4 && enemy > 0 && dist < 800.0;
			case LSC_BOT_MOVE: want = !enemy && floatsqroot(v[0] * v[0] + v[1] * v[1]) > 150.0 && now - g_lastUse[id][s] >= 2.0 * g_abCd[i]
				&& now - g_roundAt > 1.0;
			case LSC_BOT_HEAL: want = frac < 0.6 || hurtMates > 0;
			case LSC_BOT_SUPPORT: want = enemy > 0 && mates >= 2 && now - g_lastUse[id][s] >= 2.0 * g_abCd[i]
				&& (g_abReach[i] <= 0.0 || dist <= g_abReach[i] * 0.9);
		}
		if (!want)
		{
			g_botWant[id][s] = 0.0;
			continue;
		}
		/* a reaction first: 0.3-1.2 s, quicker for the better ones */
		if (g_botWant[id][s] <= 0.0)
		{
			g_botWant[id][s] = now + random_float(0.3, 1.2 - 0.2 * float(skill));
			continue;
		}
		if (now < g_botWant[id][s])
			continue;
		if (!many)
		{
			pick = s;
			break;
		}
		if (g_botKind[id][g_abBot[i]] > 0.0 && now - g_botKind[id][g_abBot[i]] < KIND_GAP[g_abBot[i]])
			continue;
		if (pick < 0 || g_lastUse[id][s] < g_lastUse[id][pick] || (g_lastUse[id][s] == g_lastUse[id][pick] && random_num(0, 1)))
			pick = s;
	}
	if (pick < 0)
		return;
	new i = ABI(c, pick);
	g_botWant[id][pick] = 0.0;
	g_botGap[id] = many ? random_float(1.8, 3.5 - 0.3 * float(skill)) : 1.0;
	if (debug_on())
		log_amx("[classes] bot %d uses %s (%s): enemy %d at %.0f, health %.0f%%", id, g_abName[i], LSC_BOT_WORDS[g_abBot[i]], enemy, enemy ? dist : 0.0, frac * 100.0);
	if (run_ability(id, pick))
	{
		g_botKind[id][g_abBot[i]] = now;
		return;
	}
	/* (it had nothing to do: not tried again for a while) */
	g_botPause[id][pick] = now + 3.0;
	g_lastAny[id] = now;
}

/* ======================================================================================== */
/* ---- commands ---- */

stock target_of(id, const arg[])
{
	/* (#userid, a name, or a slot number for the server console) */
	if (isdigit(arg[0]) && !arg[1] || (isdigit(arg[0]) && isdigit(arg[1]) && !arg[2]))
	{
		new p = str_to_num(arg);
		if (1 <= p <= MaxClients && is_user_connected(p))
			return p;
	}
	return cmd_target(id, arg, 0);
}

public cmd_set(id, level, cid)
{
	if (!cmd_access(id, level, cid, 3))
		return PLUGIN_HANDLED;
	new a[32], b[32];
	read_argv(1, a, charsmax(a));
	read_argv(2, b, charsmax(b));
	new p = target_of(id, a);
	if (!p)
		return PLUGIN_HANDLED;
	new r = set_class(p, b), c = find_class(b);
	new why[48];
	copy(why, charsmax(why), r ? "done" : (c >= 0 ? "not in this game (this mode and map don't hand it out)" : "no such class"));
	console_print(id, "[classes] %d -> %s: %s", p, b, why);
	log_amx("[classes] lsc_set %d %s: %s", p, b, why);
	return PLUGIN_HANDLED;
}

public cmd_pick(id, level, cid)
{
	if (!cmd_access(id, level, cid, 3))
		return PLUGIN_HANDLED;
	new a[32], b[32];
	read_argv(1, a, charsmax(a));
	read_argv(2, b, charsmax(b));
	new p = target_of(id, a), c = find_class(b);
	if (!p)
		return PLUGIN_HANDLED;
	new r = c >= 0 && g_cIn[c] && pick_class(p, c, false);
	console_print(id, "[classes] pick %d -> %s: %s", p, b, c < 0 ? "no such class" : (r ? "picked" : (g_cIn[c] ? "refused" : "not in this game")));
	log_amx("[classes] lsc_pick %d %s: %s", p, b, c < 0 ? "no such class" : (r ? "picked" : (g_cIn[c] ? "refused" : "not in this game")));
	return PLUGIN_HANDLED;
}

stock set_class(p, const name[])
{
	if (!is_user_connected(p))
		return 0;
	if (!name[0] || equali(name, "none"))
	{
		g_next[p] = -1;
		clear_class(p);
		return 1;
	}
	new c = find_class(name);
	/* (a class this game doesn't have: its files aren't loaded) */
	if (c < 0 || !g_cIn[c])
		return 0;
	g_next[p] = c;
	g_setBy[p] = true;
	if (is_user_alive(p))
		apply_class(p, c);
	return 1;
}

public cmd_use(id, level, cid)
{
	if (!cmd_access(id, level, cid, 3))
		return PLUGIN_HANDLED;
	new a[32], b[8];
	read_argv(1, a, charsmax(a));
	read_argv(2, b, charsmax(b));
	new p = target_of(id, a);
	if (!p)
		return PLUGIN_HANDLED;
	new s = str_to_num(b) - 1, r = (0 <= s < LSC_SLOTS) ? run_ability(p, s) : 0;
	new Float:v[3];
	pev(p, pev_velocity, v);
	console_print(id, "[classes] %d ability %d: %s", p, s + 1, r ? "ran" : "refused");
	log_amx("[classes] lsc_use %d %d: %s (velocity %.0f %.0f %.0f)", p, s + 1, r ? "ran" : "refused", v[0], v[1], v[2]);
	return PLUGIN_HANDLED;
}

public cmd_list(id, level, cid)
{
	if (!cmd_access(id, level, cid, 1))
		return PLUGIN_HANDLED;
	new only[32];
	read_argv(1, only, charsmax(only));
	if (only[0])
	{
		new c = find_class(only);
		if (c < 0)
		{
			console_print(id, "[classes] no such class: %s", only);
			return PLUGIN_HANDLED;
		}
		console_print(id, "[classes] %s: %d on keys, %d in the ability menu (%s)", g_cName[c], g_cKeyed[c], g_cMenuN[c], g_cMenuKey[c] >= 0 ? LSC_KEY_WORDS[g_cMenuKey[c]] : "no menu");
		for (new s = 0; s < g_cLast[c]; s++)
		{
			new i = ABI(c, s);
			if (g_abN[i])
				console_print(id, "    %d. %s: %s, %.1f s, %d uses, %d behaviors, bots %s", s + 1, g_abName[i], LSC_KEY_WORDS[g_abOn[i]], g_abCd[i], g_abUses[i], g_abN[i], LSC_BOT_WORDS[g_abBot[i]]);
		}
		return PLUGIN_HANDLED;
	}
	console_print(id, "[classes] mode %s: pick %s, when %s, change %s, %d offered", g_modeId, PICK_WORDS[g_pick], g_whenRound ? "round" : "spawn", g_changeNow ? "now" : "next", g_nOffer);
	new out[160], no = 0;
	for (new c = 0; c < g_n; c++)
	{
		if (!g_cIn[c])
		{
			no += formatex(out[no], charsmax(out) - no, "%s%s", no ? " " : "", g_cName[c]);
			continue;
		}
		new abl[160], n = 0, more = 0;
		for (new s = 0; s < LSC_SLOTS; s++)
			if (g_abN[ABI(c, s)])
			{
				/* (three here; all of them with lsc_list <class>) */
				if (s >= 3 && n)
					more++;
				else
					n += formatex(abl[n], charsmax(abl) - n, " %s/%s/%.1fs", g_abName[ABI(c, s)], LSC_KEY_WORDS[g_abKey[ABI(c, s)]], g_abCd[ABI(c, s)]);
			}
		if (more)
			formatex(abl[n], charsmax(abl) - n, " +%d more", more);
		console_print(id, "  %s (%s)%s hp %d speed %.2f grav %.2f jump %.2f kb %.2f%s", g_cName[c], g_cDisp[c], g_offer[c] ? " [offered]" : "",
			g_cHealth[c], g_cSpeed[c], g_cGrav[c], g_cJump[c], g_cKnock[c], abl);
	}
	/* (not "  name" lines: the app reads those as the classes this game has) */
	if (no)
		console_print(id, "[classes] not in this game (this mode and map don't hand them out): %s", out);
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && g_cls[p] >= 0)
		{
			new name[32];
			get_user_name(p, name, charsmax(name));
			console_print(id, "  #%d %s: %s", p, name, g_cName[g_cls[p]]);
		}
	return PLUGIN_HANDLED;
}

public cmd_reload(id, level, cid)
{
	if (!cmd_access(id, level, cid, 1))
		return PLUGIN_HANDLED;
	read_mode_id();
	load_offer();
	console_print(id, "[classes] %s: %d offered (classes.ini itself is read at map start)", g_modeId, g_nOffer);
	log_amx("[classes] reloaded %s.classes.ini: %d offered, pick %s", g_modeId, g_nOffer, PICK_WORDS[g_pick]);
	return PLUGIN_HANDLED;
}

public client_disconnected(id)
{
	g_cls[id] = -1;
	if (g_pub[id] >= 0)
	{
		g_pub[id] = -1;
		if (g_brainClass)
			server_cmd("ls_creature class %d", id);
	}
	g_next[id] = -1;
	g_setBy[id] = false;
	g_usedLife[id] = false;
	g_amUntil[id] = 0.0;
	clear_slots(id);
	g_lastAny[id] = 0.0;
	g_hudText[id][0] = 0;
	g_menuRound[id] = 0;
	g_rolledRound[id] = 0;
	remove_task(TASK_APPLY + id);
	lsab_reset(id);
	g_susp[id] = false;
	g_lite[id] = false;
	g_modelSet[id] = false;
	g_menuStation[id] = false;
}

/* ======================================================================================== */
/* ---- API (callfunc; include/ls_classes.inc wraps it) ---- */

public api_count()
	return g_n;

public api_class(i, name[], disp[])
{
	if (!(0 <= i < g_n))
		return 0;
	copy(name, 31, g_cName[i]);
	copy(disp, 31, g_cDisp[i]);
	return 1;
}

public api_offered(i)
	return (0 <= i < g_n) && g_offer[i];

public api_find(const name[])
	return find_class(name);

public api_get(id)
	return (1 <= id <= MaxClients) ? g_cls[id] : -1;

public api_set(id, const name[])
	return (1 <= id <= MaxClients) ? set_class(id, name) : 0;

public api_use(id, slot)
	return (1 <= id <= MaxClients && 1 <= slot <= LSC_SLOTS) ? run_ability(id, slot - 1) : 0;

public api_reset_cd(id, slot)
{
	if (!(1 <= id <= MaxClients))
		return 0;
	for (new s = 0; s < LSC_SLOTS; s++)
		if (!slot || s == slot - 1)
			g_ready[id][s] = 0.0;
	g_hudNext[id] = 0.0;
	return 1;
}

/* how hard a push moves this player (the class's knockback; 1.0 without a class): gm_customweapons'
   knockback behavior scales by it. Returned as a float's bits (callfunc returns a cell). */
public Float:api_knockback(id)
	return (1 <= id <= MaxClients && g_cls[id] >= 0) ? g_cKnock[g_cls[id]] : 1.0;

public api_ready(id, slot)
{
	if (!(1 <= id <= MaxClients) || !(1 <= slot <= LSC_SLOTS) || g_cls[id] < 0)
		return -1;
	new s = slot - 1, i = ABI(g_cls[id], s);
	if (!g_abN[i] || (g_abUses[i] && g_used[id][s] >= g_abUses[i]))
		return -1;
	new Float:left = g_ready[id][s] - get_gametime();
	return left > 0.0 ? floatround(left * 10.0, floatround_ceil) : 0;
}

/* a class changer (gm_components' ls_class_changer) opens the menu: only the classes in only[]
   ("" the mode's offer), applied at once. 1 when the menu opened */
public api_menu(id, const only[])
{
	if (debug_on())
		log_amx("[classes] class changer menu for %d (classes ^"%s^")", id, only);
	if (!(1 <= id <= MaxClients) || !is_user_alive(id) || is_user_bot(id))
		return 0;
	g_menuStation[id] = true;
	copy(g_menuOnly[id], charsmax(g_menuOnly[]), only);
	new list[MAX_C];
	if (zp_owned(id) || !menu_list(id, list) || (g_pick != PICK_MENU && g_modeFile))
	{
		show_class_menu(id);
		g_menuStation[id] = false;
		return 0;
	}
	show_class_menu(id);
	g_menuStation[id] = false;
	return 1;
}

/* Game Mode Studio's Open Class Menu: the menu /class opens, with the mode's rules. 0, and nothing
   said, where there's nothing to pick (a bot, no classes, a mode that hands them out, a ZP mode) */
public api_open(id)
{
	if (!(1 <= id <= MaxClients) || !is_user_connected(id) || is_user_bot(id) || zp_owned(id))
		return 0;
	g_menuStation[id] = false;
	g_menuOnly[id][0] = 0;
	new list[MAX_C];
	if (!menu_list(id, list) || (g_pick != PICK_MENU && g_modeFile))
		return 0;
	show_class_menu(id);
	return 1;
}

/* 1 when the player's class is one of list[] (names, space-separated) */
public api_in(id, const list[])
{
	if (!(1 <= id <= MaxClients) || g_cls[id] < 0)
		return 0;
	return in_list(list, g_cName[g_cls[id]]);
}

/* the class off for now (on = 1) and back (0): no abilities, triggers or HUD line, the stock speed,
   gravity, jump and knockback. Jailbreak's last request duels; a new spawn ends it */
public api_suspend(id, on)
{
	if (!(1 <= id <= MaxClients) || g_cls[id] < 0)
		return 0;
	if (g_susp[id] == (on != 0))
		return 1;
	g_susp[id] = on != 0;
	if (!is_user_alive(id))
		return 1;
	if (g_susp[id])
	{
		lsab_reset(id);
		am_close(id);
		ClearSyncHud(id, g_hudSync);
		g_hudText[id][0] = 0;
	}
	else
		g_hudNext[id] = 0.0;
	if (!g_lite[id])
		set_pev(id, pev_gravity, g_susp[id] ? 1.0 : g_cGrav[g_cls[id]]);
	ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, id);
	/* (back: the passives the suspend ended are on again, as at spawn) */
	if (!g_susp[id])
	{
		new c = g_cls[id];
		for (new s = 0; s < g_cLast[c] && g_cls[id] == c; s++)
			if (g_abN[ABI(c, s)] && g_abKey[ABI(c, s)] == LSC_KEY_PASSIVE)
				run_ability(id, s, true);
	}
	if (debug_on())
		log_amx("[classes] %d (%s) %s", id, g_cName[g_cls[id]], g_susp[id] ? "suspended" : "back");
	return 1;
}

/* for gm_lsczp, at map start: a class's ZP numbers (side 0 any 1 human 2 zombie, health, speed,
   gravity and knockback in thousandths, offered by this mode), its model and description */
public api_zpinfo(i, model[], desc[], nums[])
{
	if (!(0 <= i < g_n))
		return 0;
	copy(model, 31, g_cModel[i][0]);
	copy(desc, 63, g_cDesc[i]);
	nums[0] = g_cSide[i];
	nums[1] = g_cHealth[i];
	nums[2] = floatround(g_cSpeed[i] * 1000.0);
	nums[3] = floatround(g_cGrav[i] * 1000.0);
	nums[4] = floatround(g_cKnock[i] * 1000.0);
	nums[5] = g_offer[i];
	return 1;
}

/* gm_lsczp, as Zombie Plague turns a player: how 0 drops their class (a nemesis, survivor, or a
   class that isn't ours), 1 gives name[] on ZP's stats (the abilities, triggers, jump and HUD),
   2 gives back their own pick in full (a 4.x human again: an antidote) */
public api_zp(id, const name[], how)
{
	if (!(1 <= id <= MaxClients) || !is_user_connected(id))
		return 0;
	switch (how)
	{
		case 0:
		{
			/* (ZP has just set its stats: they stay) */
			g_lite[id] = true;
			clear_class(id);
			g_lite[id] = false;
		}
		case 1:
		{
			new c = find_class(name);
			if (c < 0 || !is_user_alive(id))
				return 0;
			g_lite[id] = true;
			if (g_cls[id] >= 0)
				clear_class(id);
			apply_class(id, c);
			if (debug_on())
				log_amx("[classes] %d is %s on Zombie Plague's stats", id, g_cName[c]);
		}
		case 2:
		{
			if (g_lite[id])
				clear_class(id);
			g_lite[id] = false;
			if (!is_user_alive(id))
				return 0;
			new c = decide(id);
			if (c >= 0)
				apply_class(id, c);
			else
				clear_class(id);
		}
	}
	return 1;
}

/* the class's weapons and armor again (a mode that equips its players after the class did:
   Jailbreak's guards and prisoners). 1 when it had a class */
public api_equip(id)
{
	if (!(1 <= id <= MaxClients) || !is_user_alive(id) || g_cls[id] < 0 || g_lite[id] || g_susp[id])
		return 0;
	new c = g_cls[id];
	if (g_cArmor[c] > 0)
		cs_set_user_armor(id, g_cArmor[c], g_cHelmet[c] ? CS_ARMOR_VESTHELM : CS_ARMOR_KEVLAR);
	give_weapons(id, c);
	return 1;
}

/* 1 while gm_classes is handing a player the class's weapons (Jailbreak: not a prisoner's pickup) */
public api_giving(id)
	return (1 <= id <= MaxClients) && g_giving[id];

/* Game Mode Studio's Clear Powers and Has Power (kind "": all of them): the effects this plugin runs */
public api_power_end(id, const kind[])
	return kind[0] && lsab_kind(kind) == LSAB_NONE ? 0 : lsab_end(id, lsab_kind(kind));

public api_power_has(id, const kind[])
	return kind[0] && lsab_on(id, lsab_kind(kind)) ? 1 : 0;

/* Game Mode Studio's Apply Power: a timed effect (slow, burn, shield...) on a player; by: who did it
   (0 nobody). 1 when it took. With no classes on the server the hooks it needs come on here */
public api_power(id, const kind[], Float:time, Float:strength, by)
{
	power_hooks();
	new r = lsab_give(id, by, lsab_kind(kind), time, strength);
	if (debug_on())
		log_amx("[classes] power %s on %d by %d for %.1f strength %.2f: %d", kind, id, by, time, strength, r);
	return r;
}

stock power_hooks()
{
	if (g_n || g_powers)
		return;
	g_powers = true;
	RegisterHamPlayer(Ham_Spawn, "power_over", 1);
	RegisterHamPlayer(Ham_Killed, "power_over", 1);
	RegisterHamPlayer(Ham_TakeDamage, "ham_takedamage");
	/* (Ham_Item_PreFrame: ResetMaxSpeed's slot 69 under the one id every plugin we ship uses for it - scripts/check-ham-slots.py) */
	RegisterHamPlayer(Ham_Item_PreFrame, "ham_resetspeed_post", 1);
	register_forward(FM_CmdStart, "fm_cmdstart");
}

public power_over(id)
{
	lsab_reset(id);
	return HAM_IGNORED;
}
