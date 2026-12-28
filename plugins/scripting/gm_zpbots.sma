/*
	gm_zpbots - Zombie Plague for Loner-Strike's bot brain (Zombie Plague 4.3 and 5.0)

	Tells the brain who is a zombie, through the mode's roles (ls_mode role <id> zombie |
	nemesis | assassin | human | survivor | sniper), never by team: ZP moves players between
	teams late and other zombie mods use either team. Also who can leap and how often (ZP
	launches a bot's leap itself; the brain lines it up and knows when it's back), who the last
	human is, and an avoid riding on each zombie for the human side's paths (ls_mode avoid_ent,
	team 3). With that the brain plays zombie (packs from several sides, leading the run, going
	for the lone and the reloading, round the side of a corridor) and human (a holdout from the
	nav mesh, together, backing off while shooting, the next holdout when one falls, the last
	human hiding) - cs_bot_ls_zombie.cpp.

	Which ZP: 5.0 by its core library (zp50_core), 4.3 by its zp_delay cvar. Kept in sync from
	ZP's forwards (infect, cure, last human, round start) and a check every second (respawns,
	players joining, a class set by an admin).

	Extra items: human bots buy what helps a holdout with their ammo packs, in the order a good
	player does - an unlimited clip (when the server has such an item), then a machine gun or
	auto-sniper (a spawn-menu rifle runs dry too soon), then a frost, then a fire grenade, and
	a flare on a dark map last - only with no zombie close by, through ZP's own buying (its prices and limits). The packs are earned as
	everyone earns them (ZP's damage reward: a pack per 500 damage by default), none handed out.
	A bot close to affording the clip keeps its packs for it rather than spend them on fire. A
	zombie badly hurt in a fight buys Zombie Madness. ZP's own random bot buys stand aside while
	this is on (gm_zpbots_buy).

	Without the brain (no ls_mode_ver 5) it does nothing but the buying and the first round's start.

	The first round's start (gm_zpstart): ZP picks its game mode once, at the start of the round
	(5.0: 0.1 s in, with whoever is alive then). A game started from the app loads the map, the
	round starts on an empty server, and the person and the bots join after that: 5.0 found
	nobody alive, picked no mode, and never looked again - the whole round went by without a
	zombie (Zombie Escape, whose bots all join one side, so the game's own "Game Commencing"
	restart never came). 4.3 keeps asking every 2 s, but a player who joins too late to spawn
	(both sides filled and 20 s gone) isn't alive for it either. So: once the mode's countdown is
	over, a round with no game mode yet and two or more players on the teams is restarted, once,
	as the game does when a match commences; everyone spawns and ZP counts down as at any round
	start. A round that has had a zombie is never touched; a second restart in a row never
	happens (logged instead).

	Zombie classes: each bot zombie turns into the class the moment needs (ze_classes below), in every ZP mode.

	Cvars: gm_zpbots 1 (on), gm_zpbots_buy 1 (the buying), gm_zpbots_class 1 (the class pick), gm_zpbots_debug 0 (log what it sends),
	gm_zpstart 1 (the first round's start), gm_zpstart_debug 0
*/

#include <amxmodx>
#include <fakemeta>

#define PLUGIN  "GM ZP Bots"
#define VERSION "1.1"
#define AUTHOR  "Loner-Strike"

// ZP 4.3 (zombieplague.inc)
native zp_get_user_zombie(id)
native zp_get_user_nemesis(id)
native zp_get_user_survivor(id)
native zp_get_user_first_zombie(id)
native zp_get_user_last_zombie(id)
native zp_get_user_last_human(id)
native zp_get_user_ammo_packs(id)
native zp_get_extra_item_id(const name[])
native zp_force_buy_extra_item(id, itemid, ignorecost = 0)
native zp_has_round_started()
// ZP 5.0 (zp50_core.inc, zp50_class_*.inc, zp50_items.inc, zp50_ammopacks.inc)
native zp_core_is_zombie(id)
native zp_core_is_first_zombie(id)
native zp_core_is_last_zombie(id)
native zp_core_is_last_human(id)
native zp_class_nemesis_get(id)
native zp_class_assassin_get(id)
native zp_class_survivor_get(id)
native zp_class_sniper_get(id)
native zp_ammopacks_get(id)
native zp_items_get_id(const real_name[])
native zp_items_get_cost(itemid)
native zp_items_force_buy(id, itemid, ignorecost = false)
native zp_gamemodes_get_current()
native zp_class_zombie_get_id(const real_name[])
native zp_get_zombie_class_id(const name[])
native zp_set_user_zombie_class(id, classid)
native zp_class_zombie_get_current(id)
#define ZP_NO_GAME_MODE -2
#define ZP_CLASS_NOT_AVAILABLE 1

enum { ZP_NONE, ZP_43, ZP_50 }
enum { R_NONE, R_HUMAN, R_SURVIVOR, R_SNIPER, R_ZOMBIE, R_NEMESIS, R_ASSASSIN }
new const ROLE_NAMES[][] = { "-", "human", "survivor", "sniper", "zombie", "nemesis", "assassin" }

// the items, by their names in zombieplague.ini (both versions use the same)
#define ITEM_M249    "M249 Para Machinegun"
#define ITEM_SG550   "SG550 Auto-Sniper"
#define ITEM_FROST   "Frost Nade"
#define ITEM_FIRE    "Napalm Nade"
#define ITEM_MADNESS "Zombie Madness"
#define ITEM_FLARE   "Flare"
#define ITEM_INFBOMB "Infection Bomb"
// (no stock ZP has an unlimited clip: the names the common add-on items go by)
new const CLIP_ITEMS[][] = { "Unlimited Clip", "Infinite Clip", "Unlimited Ammo", "Infinite Ammo" }

// the brain keeps 32 avoids at most
#define MAX_AVOIDS 24

new g_zp, bool:g_brain
new g_pOn, g_pBuy, g_pDebug, g_pClass
new g_role[33], Float:g_leap[33], bool:g_avoid[33], g_navoid
new g_last
new Float:g_buyAt[33], Float:g_triedAt[33][7], bool:g_madness[33], Float:g_peak[33], bool:g_clip[33]
new g_want[33] = { -1, ... }	// Zombie Escape: the zombie class a bot turns into next (-1 ZP's own pick)
new g_cls[4] = { -2, ... }		// (ZE's classes by kind - classic, raptor, fat, light: -1 not on the server, -2 not looked up)
new g_clsWhy[33][24]
new g_told[33] = { -1, ... }
new Float:g_lastHp[33]	// (4.3: the next class it was last told)
new g_clipItem = -2	// the server's unlimited clip item (-1 none, -2 not looked up yet)
#define AMMO_KEEP 2		// packs a human keeps for ammo (ZP refills a bot's ammo for a pack when it runs low)
new Trie:g_costs		// ZP 4.3's item prices, read from zombieplague.ini (5.0 says them itself)

// the first round's start (gm_zpstart)
new g_pStart, g_pStartDebug
new Float:g_roundAt		// when this round began (HLTV)
new Float:g_highRoll[33]	// (this round's roll for the light class on a map whose humans camp high)
new bool:g_roundOver	// it ended (or the game restarts it)
new bool:g_hadMode		// this round's game mode started
new g_stalled			// seconds in a row it has looked stalled
new g_kicks				// restarts since a round last got its game mode (at most 1)
new bool:g_saidStuck

// (the extra-item guns a holdout wants: a hundred-round machine gun or an auto-sniper - a rifle
// from the spawn menu runs dry with a zombie on top of it)
#define ZOMBIE_GUNS ((1<<CSW_M249)|(1<<CSW_SG550)|(1<<CSW_G3SG1))

public plugin_natives()
{
	set_native_filter("native_filter")
}

// (one version's natives are missing: fine, only the other's are called)
public native_filter(const name[], index, trap)
{
	return trap ? PLUGIN_CONTINUE : PLUGIN_HANDLED
}

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pOn = register_cvar("gm_zpbots", "1")
	g_pBuy = register_cvar("gm_zpbots_buy", "1")
	g_pDebug = register_cvar("gm_zpbots_debug", "0")
	g_pStart = register_cvar("gm_zpstart", "1")
	g_pStartDebug = register_cvar("gm_zpstart_debug", "0")
	g_pClass = register_cvar("gm_zpbots_class", "1")
	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0")
	register_logevent("ev_round_end", 2, "1=Round_End")
	register_event("TextMsg", "ev_round_end", "a", "2=#Game_will_restart_in")
}

public plugin_cfg()
{
	if (LibraryExists("zp50_core", LibType_Library))
		g_zp = ZP_50
	else if (get_cvar_pointer("zp_delay"))
		g_zp = ZP_43
	new ver = get_cvar_pointer("ls_mode_ver")
	g_brain = ver && get_pcvar_num(ver) >= 5
	if (g_zp == ZP_NONE)
	{
		log_amx("no Zombie Plague found: nothing to do")
		return
	}
	log_amx("Zombie Plague %s, bots: %s", g_zp == ZP_50 ? "5.0" : "4.3", g_brain ? "the brain plays it" : "no brain (buying only)")
	hint("zp on")
	g_roundAt = get_gametime()
	set_task(1.0, "start_check", 0, _, _, "b")
	set_task(1.0, "sync_all", 0, _, _, "b")
	set_task(2.0, "buy_tick", 0, _, _, "b")
}

public plugin_end()
{
	if (g_zp != ZP_NONE)
		hint("zp off")
}

stock hint(const fmt[], any:...)
{
	if (!g_brain || !get_pcvar_num(g_pOn))
		return 0
	new line[160]
	vformat(line, charsmax(line), fmt, 2)
	if (get_pcvar_num(g_pDebug))
		log_amx("ls_mode %s", line)
	server_cmd("ls_mode %s", line)
	return 1
}

public client_putinserver(id)
{
	g_told[id] = -1
	g_want[id] = -1
	g_role[id] = R_NONE
	g_leap[id] = -1.0
	g_avoid[id] = false
	g_madness[id] = false
	g_buyAt[id] = 0.0
	g_clip[id] = false
	for (new k = 0; k < 7; k++)
		g_triedAt[id][k] = -100.0
}

public client_disconnected(id)
{
	if (g_avoid[id])
	{
		g_avoid[id] = false
		g_navoid--
		hint("forget zp%d", id)
	}
	g_role[id] = R_NONE
	if (g_last == id)
		g_last = 0
}

public ev_new_round()
{
	g_roundAt = get_gametime()
	g_roundOver = false
	g_hadMode = false
	g_stalled = 0
	if (g_zp == ZP_NONE)
		return
	// (a plugin's ls_mode reset all, or a mode change, turns it off: on again each round)
	hint("zp on")
	for (new i = 1; i <= MaxClients; i++)
		g_highRoll[i] = random_float(0.0, 1.0)
	for (new id = 1; id <= MaxClients; id++)
	{
		g_madness[id] = false
		g_clip[id] = false
	}
	set_task(0.5, "sync_all")
}

public ev_round_end()
{
	if (!g_roundOver)
		high_learn()
	g_roundOver = true
}

/* ---- where this map's humans camp: high, where no route goes ---- */

// Each second of a running round: the living humans standing where the mesh has no area on their level (a crate top, a
// ledge - zm_ice_attack3's boxes) against all of them. A round's share is learned per map (data/gm_zpbots_high.ini,
// 0.8 old 0.2 new); a map whose humans camp high leans its bots toward the light class (Poison/Light: 0.75 gravity, the
// jumps and boosts up there) at their next pick, as players learn a map
native botnav_on_mesh(const Float:pos[3])
new g_highN, g_highAll, Float:g_highShare = -1.0, g_highMap[32]

high_sample()
{
	if (g_roundOver || !mode_running() || !LibraryExists("gm_botnav", LibType_Library))
		return
	new Float:o[3]
	for (new j = 1; j <= MaxClients; j++)
	{
		if (!is_user_alive(j) || is_zombie(j) || !(pev(j, pev_flags) & FL_ONGROUND))
			continue
		pev(j, pev_origin, o)
		g_highAll++
		if (!botnav_on_mesh(o))
			g_highN++
	}
}

high_path(path[], len)
{
	get_localinfo("amxx_datadir", path, len)
	add(path, len, "/gm_zpbots_high.ini")
}

Float:high_share()
{
	new map[32]
	get_mapname(map, charsmax(map))
	if (g_highShare >= 0.0 && equali(map, g_highMap))
		return g_highShare
	copy(g_highMap, charsmax(g_highMap), map)
	g_highShare = 0.0
	new path[128], line[96], key[40], val[16]
	high_path(path, charsmax(path))
	new f = fopen(path, "rt")
	if (f)
	{
		while (!feof(f))
		{
			fgets(f, line, charsmax(line))
			trim(line)
			if (parse(line, key, charsmax(key), val, charsmax(val)) == 2 && equali(key, map))
				g_highShare = floatclamp(str_to_float(val), 0.0, 1.0)
		}
		fclose(f)
	}
	return g_highShare
}

high_learn()
{
	if (g_highAll < 20)
	{
		g_highN = g_highAll = 0
		return
	}
	new Float:round = float(g_highN) / float(g_highAll), Float:old = high_share()
	g_highShare = old * 0.8 + round * 0.2
	g_highN = g_highAll = 0
	// (the file again with this map's line in it)
	new path[128], tmp[132], line[96], key[40], val[16]
	high_path(path, charsmax(path))
	formatex(tmp, charsmax(tmp), "%s.new", path)
	new out = fopen(tmp, "wt")
	if (!out)
		return
	new f = fopen(path, "rt")
	if (f)
	{
		while (!feof(f))
		{
			fgets(f, line, charsmax(line))
			trim(line)
			if (parse(line, key, charsmax(key), val, charsmax(val)) == 2 && !equali(key, g_highMap))
				fprintf(out, "%s %s^n", key, val)
		}
		fclose(f)
	}
	fprintf(out, "%s %.3f^n", g_highMap, g_highShare)
	fclose(out)
	delete_file(path)
	rename_file(tmp, path, 1)
	if (get_pcvar_num(g_pDebug))
		log_amx("zpclass map %s: humans high %.0f%% of the round, learned %.0f%%", g_highMap, round * 100.0, g_highShare * 100.0)
}

/* ---- the first round's start ---- */

// ZP's game mode is on (4.3: started or starting; 5.0: a mode is running)
bool:mode_running()
{
	if (g_zp == ZP_50)
		return zp_gamemodes_get_current() != ZP_NO_GAME_MODE
	return zp_has_round_started() != 0
}

// when the mode's own countdown from the round's start is over (+ a little)
Float:mode_due()
{
	new p = get_cvar_pointer(g_zp == ZP_50 ? "zp_gamemode_delay" : "zp_delay")
	new Float:delay = (g_zp == ZP_50 ? 0.2 : 2.0) + (p ? get_pcvar_float(p) : 10.0)
	return g_roundAt + delay + 3.0
}

public start_check()
{
	if (g_zp == ZP_NONE || g_roundOver)
		return
	if (mode_running())
	{
		g_hadMode = true
		g_kicks = 0
		g_saidStuck = false
		return
	}
	// (a round that had its mode keeps it, whatever happens to its zombies: ZP ends that one)
	if (g_hadMode || !get_pcvar_num(g_pStart) || get_gametime() < mode_due())
	{
		g_stalled = 0
		return
	}
	new players, alive
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id) || is_user_hltv(id))
			continue
		new team = get_user_team(id)
		if (team != 1 && team != 2)
			continue
		players++
		if (is_user_alive(id))
			alive++
	}
	if (players < 2)
	{
		g_stalled = 0
		return
	}
	new secs = floatround(get_gametime() - g_roundAt)
	if (get_pcvar_num(g_pStartDebug))
		log_amx("[zpstart] no game mode %d s into the round, %d players (%d alive), %d s so", secs, players, alive, g_stalled + 1)
	// (a few seconds in a row: the rest of a group joining gets into the restarted round too)
	if (++g_stalled < 3)
		return
	if (g_kicks >= 1)
	{
		if (!g_saidStuck)
		{
			g_saidStuck = true
			log_amx("[zpstart] still no game mode %d s into the round after a restart (%d players, %d alive): not restarting again", secs, players, alive)
		}
		return
	}
	g_kicks++
	g_roundOver = true
	log_amx("[zpstart] no game mode %d s into the round with %d players (%d alive): they joined after it began; restarting the round once", secs, players, alive)
	server_cmd("sv_restartround 1")
}

/* ---- ZP's forwards: a change right away ---- */

public zp_user_infected_pre(id, infector, nemesis)
{
	if (g_zp == ZP_43 && id >= 1 && id <= MaxClients && g_want[id] >= 0 && is_user_bot(id))
		zp_set_user_zombie_class(id, g_want[id])
}
public zp_user_infected_post(id, infector, nemesis)
{
	sync(id)
	if (g_want[id] >= 0 && is_user_bot(id) && get_pcvar_num(g_pDebug))
		log_amx("zpclass %d %d %s", id, g_want[id], g_clsWhy[id])
}
public zp_user_humanized_post(id, survivor) sync(id)
public zp_user_last_human(id) sync_last()
public zp_user_last_zombie(id) set_task(0.1, "sync_all")
public zp_round_started(gamemode, id) set_task(0.1, "sync_all")

public zp_fw_core_infect_post(id, attacker)
{
	sync(id)
	if (g_want[id] >= 0 && is_user_bot(id) && get_pcvar_num(g_pDebug))
		log_amx("zpclass %d %d %s", id, zp_class_zombie_get_current(id), g_clsWhy[id])
}
public zp_fw_core_cure_post(id, attacker) sync(id)
public zp_fw_core_last_human(id) sync_last()
public zp_fw_core_last_zombie(id) set_task(0.1, "sync_all")
public zp_fw_gamemodes_start(game_mode_id) set_task(0.1, "sync_all")

/* ---- who is what ---- */

bool:lib(const name[])
{
	return LibraryExists(name, LibType_Library) != 0
}

role_of(id)
{
	if (g_zp == ZP_50)
	{
		if (zp_core_is_zombie(id))
		{
			if (lib("zp50_class_nemesis") && zp_class_nemesis_get(id))
				return R_NEMESIS
			if (lib("zp50_class_assassin") && zp_class_assassin_get(id))
				return R_ASSASSIN
			return R_ZOMBIE
		}
		if (lib("zp50_class_survivor") && zp_class_survivor_get(id))
			return R_SURVIVOR
		if (lib("zp50_class_sniper") && zp_class_sniper_get(id))
			return R_SNIPER
		return R_HUMAN
	}
	if (zp_get_user_zombie(id))
		return zp_get_user_nemesis(id) ? R_NEMESIS : R_ZOMBIE
	return zp_get_user_survivor(id) ? R_SURVIVOR : R_HUMAN
}

Float:cvar_f(const name[])
{
	new p = get_cvar_pointer(name)
	return p ? get_pcvar_float(p) : 0.0
}

cvar_n(const name[])
{
	new p = get_cvar_pointer(name)
	return p ? get_pcvar_num(p) : 0
}

// How often this player can leap (0: not at all), by ZP's leap cvars for its class
Float:leap_of(id, role)
{
	new bool:z5 = g_zp == ZP_50
	switch (role)
	{
		case R_NEMESIS, R_ASSASSIN:
			return cvar_n("zp_leap_nemesis") ? cvar_f("zp_leap_nemesis_cooldown") : 0.0
		case R_SURVIVOR:
			return cvar_n("zp_leap_survivor") ? cvar_f("zp_leap_survivor_cooldown") : 0.0
		case R_ZOMBIE:
		{
			new mode = cvar_n(z5 ? "zp_leap_zombie" : "zp_leap_zombies")
			new bool:can
			switch (mode)
			{
				case 1: can = true
				case 2: can = (z5 ? zp_core_is_first_zombie(id) : zp_get_user_first_zombie(id)) != 0
				case 3: can = (z5 ? zp_core_is_last_zombie(id) : zp_get_user_last_zombie(id)) != 0
				default: can = false
			}
			return can ? cvar_f(z5 ? "zp_leap_zombie_cooldown" : "zp_leap_zombies_cooldown") : 0.0
		}
	}
	return 0.0
}

bool:zombie_role(role)
{
	return role >= R_ZOMBIE
}

sync(id)
{
	if (g_zp == ZP_NONE || !is_user_connected(id))
		return
	new bool:alive = is_user_alive(id) != 0
	new role = alive ? role_of(id) : R_HUMAN
	// (an unlimited clip is for a life as a human)
	if (!alive || zombie_role(role))
		g_clip[id] = false
	if (role != g_role[id])
	{
		g_role[id] = role
		g_madness[id] = false
		g_peak[id] = 0.0
		hint("role %d %s", id, ROLE_NAMES[role])
	}
	new Float:leap = alive ? leap_of(id, role) : 0.0
	if (leap != g_leap[id])
	{
		g_leap[id] = leap
		hint("zp leap %d %.1f", id, leap)
	}
	// (the human side's paths keep off a living zombie: the brain drops it when they die)
	new bool:want = alive && zombie_role(role)
	if (want && !g_avoid[id] && g_navoid < MAX_AVOIDS)
	{
		g_avoid[id] = true
		g_navoid++
		// (a path cost under 5: the brain's "strong avoid" would have a human run out of it
		// rather than hold a holdout with a zombie at the door)
		new bool:big = role == R_NEMESIS || role == R_ASSASSIN
		hint("avoid_ent zp%d %d %d %s 0 3", id, id, big ? 400 : 260, big ? "4.5" : "4")
	}
	else if (!want && g_avoid[id])
	{
		g_avoid[id] = false
		g_navoid--
		hint("forget zp%d", id)
	}
}

sync_last()
{
	new last = 0
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id))
			continue
		if (g_zp == ZP_50 ? zp_core_is_last_human(id) : zp_get_user_last_human(id))
		{
			last = id
			break
		}
	}
	if (last != g_last)
	{
		g_last = last
		hint("zp last %d", last)
	}
}

public sync_all()
{
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_connected(id))
			sync(id)
	sync_last()
	high_sample()
	ze_classes()
}

/* ---- the zombie class for the moment (every Zombie Plague mode) ---- */

// ZP gives a bot a class at random each time it turns. A person picks the one the moment needs: behind humans who are
// on the run, the fast one (Raptor); at a hold, where they've stopped and the guns are all on the way in, the heavy one
// the bullets push back least (Fat; 4.3's Big); under humans up high, the light one (low gravity: Light; 4.3's
// Poison); close in on runners, the all-rounder (Classic). In Zombie Escape every class has the same health (gm_ze's),
// so it's speed against knockback, and the first zombies, sent back to the spawn, go fast; in Zombie Plague a fast
// class has half the health, so at a hold the heavy one wins wherever it comes from. Kept up to date each second for
// every bot (a human bot turns where it's bitten): ZP 5.0 asks when it picks (zp_fw_class_zombie_select_pre: every
// other class not available to that bot), ZP 4.3 is told the next class (zp_set_user_zombie_class). gm_zpbots_class 0:
// ZP's own random pick
// (gm_ze loaded, not only its cvar: a plugin's cvar outlives it, so after Zombie Escape a Zombie Plague
// map would still read gm_ze 1 and its bots would pick classes as in Zombie Escape)
bool:ze_on()
{
	new p = get_cvar_pointer("gm_ze")
	return g_zp == ZP_50 && p && get_pcvar_num(p) != 0 && LibraryExists("gm_ze", LibType_Library)
}

ze_class_ids()
{
	if (g_cls[0] != -2)
		return
	if (g_zp == ZP_50)
	{
		g_cls[0] = zp_class_zombie_get_id("Classic Zombie")
		g_cls[1] = zp_class_zombie_get_id("Raptor Zombie")
		g_cls[2] = zp_class_zombie_get_id("Fat Zombie")
		g_cls[3] = zp_class_zombie_get_id("Light Zombie")
	}
	else
	{
		g_cls[0] = zp_get_zombie_class_id("Classic Zombie")
		g_cls[1] = zp_get_zombie_class_id("Raptor Zombie")
		g_cls[2] = zp_get_zombie_class_id("Big Zombie")
		g_cls[3] = zp_get_zombie_class_id("Poison Zombie")
	}
}

bool:is_zombie(id)
{
	return (g_zp == ZP_50 ? zp_core_is_zombie(id) : zp_get_user_zombie(id)) != 0
}

ze_classes()
{
	if (g_zp == ZP_NONE || !get_pcvar_num(g_pOn) || !get_pcvar_num(g_pClass))
		return
	new bool:ze = ze_on()
	ze_class_ids()
	static Float:o[3], Float:h[3], Float:v[3], Float:near[3]
	// (a hold: most of the humans stood their ground 8 s and more - a door, a lift, a defend; a zombie keeps its class
	// till it dies, so a stop of a few seconds on the run isn't one)
	static Float:holdSince
	new alive = 0, stood = 0
	for (new j = 1; j <= MaxClients; j++)
	{
		if (!is_user_alive(j) || is_zombie(j))
			continue
		alive++
		pev(j, pev_velocity, v)
		if (floatsqroot(v[0] * v[0] + v[1] * v[1]) < 80.0)
			stood++
	}
	if (alive >= 3 && stood * 2 >= alive)
	{
		if (holdSince <= 0.0 || holdSince > get_gametime())
			holdSince = get_gametime()
	}
	else
		holdSince = 0.0
	new bool:holding = holdSince > 0.0 && get_gametime() - holdSince >= 8.0
	for (new id = 1; id <= MaxClients; id++)
	{
		g_want[id] = -1
		if (!is_user_connected(id) || !is_user_bot(id))
			continue
		// (where it'll come from: where it stands, or - dead - the spawn it comes back at, far behind)
		new bool:here = is_user_alive(id) != 0
		new bool:human = here && !is_zombie(id)
		pev(id, pev_origin, o)
		new Float:best = 999999.0, nh = 0
		for (new j = 1; j <= MaxClients; j++)
		{
			if (j == id || !is_user_alive(j) || is_zombie(j))
				continue
			pev(j, pev_origin, h)
			new Float:d = get_distance_f(o, h)
			if (d < best)
			{
				best = d
				near = h
			}
			nh++
		}
		if (!nh)
			continue
		// (the humans round the nearest: how many, and how many of them standing their ground)
		new crowd = 0, still = 0
		for (new j = 1; j <= MaxClients; j++)
		{
			if (!is_user_alive(j) || is_zombie(j))
				continue
			pev(j, pev_origin, h)
			if (get_distance_f(near, h) > 500.0)
				continue
			crowd++
			pev(j, pev_velocity, v)
			if (floatsqroot(v[0] * v[0] + v[1] * v[1]) < 80.0)
				still++
		}
		new kind, why[24]
		// (before the round's infection: whoever turns first is sent back to the spawn, the humans 20 s ahead)
		if (ze && !mode_running())
		{
			kind = 1
			copy(why, charsmax(why), "first, sent back")
		}
		else if (!ze)
		{
			// (Zombie Plague: the heavy one - slow - only for one that turns right at a camp, among three or more humans; one
			// that comes back at the spawn walks there, so the all-rounder; under humans up high, the light one; the fast
			// one has half the health and the camps shred it, so never. A slow heavy sent at camps from the spawn lost
			// rounds on zm_deko2)
			if (here && human && best < 600.0 && crowd >= 3)
			{
				kind = 2
				copy(why, charsmax(why), "at a camp")
			}
			else if (near[2] - o[2] > 150.0 && best < 900.0)
			{
				kind = 3
				copy(why, charsmax(why), "up high")
			}
			// (a map whose humans camp high: the light one some of the time - as much as they camp high, at most 6 in 10 -
			// for the jumps and boosts up there; the all-rounder otherwise)
			else if (high_share() >= 0.15 && g_highRoll[id] < floatmin(0.6, high_share() * 1.5))
			{
				kind = 3
				copy(why, charsmax(why), "map's camps high")
			}
			else
			{
				kind = 0
				copy(why, charsmax(why), "all-rounder")
			}
		}
		else if (!here || (!human && best > 1200.0))
		{
			kind = 1
			copy(why, charsmax(why), "far behind")
		}
		else if (holding && crowd >= 3 && still * 2 >= crowd)
		{
			kind = 2
			copy(why, charsmax(why), "a hold")
		}
		else if (near[2] - o[2] > 150.0 && best < 900.0)
		{
			kind = 3
			copy(why, charsmax(why), "up high")
		}
		else if (best > 400.0)
		{
			kind = 1
			copy(why, charsmax(why), "on the run")
		}
		else
		{
			kind = 0
			copy(why, charsmax(why), "close in")
		}
		if (g_cls[kind] < 0)
			kind = 0
		if (g_cls[kind] >= 0)
		{
			// (4.3: told the next class - only a change, it asks nothing)
			if (g_zp == ZP_43 && g_told[id] != g_cls[kind])
				zp_set_user_zombie_class(id, g_cls[kind])
			g_told[id] = g_cls[kind]
			g_want[id] = g_cls[kind]
			copy(g_clsWhy[id], charsmax(g_clsWhy[]), why)
		}
	}
}

public zp_fw_class_zombie_select_pre(id, classid)
{
	if (id < 1 || id > MaxClients || g_want[id] < 0 || !is_user_bot(id))
		return PLUGIN_CONTINUE
	return classid == g_want[id] ? PLUGIN_CONTINUE : ZP_CLASS_NOT_AVAILABLE
}

/* ---- extra items ---- */

enum { BUY_GUN, BUY_FROST, BUY_FIRE, BUY_MADNESS, BUY_CLIP, BUY_FLARE, BUY_INFBOMB }

item_id(const name[])
{
	return g_zp == ZP_50 ? zp_items_get_id(name) : zp_get_extra_item_id(name)
}

packs(id)
{
	return g_zp == ZP_50 ? zp_ammopacks_get(id) : zp_get_user_ammo_packs(id)
}

// An item's price in packs (-1 not known). ZP 4.3 has no native for it: its zombieplague.ini lists the weapons
// and grenades (NAMES = ... / COSTS = ...), and the hard coded ones by name
item_cost(item, const name[])
{
	if (g_zp == ZP_50)
		return item >= 0 ? zp_items_get_cost(item) : -1
	if (!g_costs)
	{
		g_costs = TrieCreate()
		new path[128], line[512], names[512]
		get_localinfo("amxx_configsdir", path, charsmax(path))
		add(path, charsmax(path), "/zombieplague.ini")
		new f = fopen(path, "rt")
		while (f && !feof(f))
		{
			fgets(f, line, charsmax(line))
			trim(line)
			if (equal(line, "NAMES", 5))
				copy(names, charsmax(names), line[contain(line, "=") + 1])
			else if (equal(line, "COSTS", 5) && names[0])
			{
				new costs[256], n[64], c[16]
				copy(costs, charsmax(costs), line[contain(line, "=") + 1])
				while (names[0] && costs[0])
				{
					strtok(names, n, charsmax(n), names, charsmax(names), ',')
					strtok(costs, c, charsmax(c), costs, charsmax(costs), ',')
					trim(n)
					trim(c)
					if (n[0])
						TrieSetCell(g_costs, n, str_to_num(c))
				}
				names[0] = 0
			}
			else if (contain(line, "ZOMBIE MADNESS") == 0)
				TrieSetCell(g_costs, ITEM_MADNESS, str_to_num(line[contain(line, "=") + 1]))
			else if (contain(line, "INFECTION BOMB") == 0)
				TrieSetCell(g_costs, ITEM_INFBOMB, str_to_num(line[contain(line, "=") + 1]))
		}
		if (f)
			fclose(f)
	}
	new cost
	return TrieGetCell(g_costs, name, cost) ? cost : -1
}

// Bought through ZP (its price, its limits, its own checks); true if it took the packs
bool:buy_item(id, slot, item, const name[])
{
	new now_packs = packs(id)
	g_triedAt[id][slot] = get_gametime()
	if (item < 0)
		return false
	// (a human keeps a couple of packs for ammo - a gun run dry with a zombie on it was what killed most
	// of them; an unlimited clip needs none)
	if (slot != BUY_CLIP && slot != BUY_MADNESS && slot != BUY_INFBOMB)
	{
		new cost = item_cost(item, name)
		if (cost < 0 || now_packs - cost < AMMO_KEEP)
			return false
	}
	if (g_zp == ZP_50)
	{
		if (zp_items_get_cost(item) > now_packs)
			return false
		zp_items_force_buy(id, item, false)
	}
	else
		zp_force_buy_extra_item(id, item, 0)
	new bool:took = packs(id) < now_packs
	if (took && get_pcvar_num(g_pDebug))
		log_amx("bot %d bought %s", id, name)
	return took
}

bool:buy(id, slot, const name[])
{
	return buy_item(id, slot, item_id(name), name)
}

// The server's unlimited clip item, if it has one (looked up once a map)
clip_item()
{
	if (g_clipItem == -2)
	{
		g_clipItem = -1
		for (new k = 0; k < sizeof CLIP_ITEMS && g_clipItem < 0; k++)
			g_clipItem = item_id(CLIP_ITEMS[k])
		if (g_clipItem < 0)
			g_clipItem = -1
	}
	return g_clipItem
}

// Close to affording the clip (ZP 5.0 says its price; 4.3 doesn't): its packs kept for it
bool:saving_for_clip(id)
{
	new item = clip_item()
	if (item < 0 || g_clip[id] || g_zp != ZP_50)
		return false
	new cost = zp_items_get_cost(item)
	return cost > packs(id) && packs(id) * 10 >= cost * 6
}

// A dark map (ZP's lighting a to h): a flare shows them coming
bool:dark_map()
{
	new p = get_cvar_pointer("zp_lighting")
	if (!p)
		return false
	new light[4]
	get_pcvar_string(p, light, charsmax(light))
	return light[1] == 0 && light[0] >= 'a' && light[0] <= 'h'
}

// A zombie of the other side within that far
humans_within(id, Float:range)
{
	static Float:o[3], Float:h[3]
	pev(id, pev_origin, o)
	new n = 0
	for (new j = 1; j <= MaxClients; j++)
	{
		if (j == id || !is_user_alive(j) || is_zombie(j))
			continue
		pev(j, pev_origin, h)
		if (get_distance_f(o, h) <= range)
			n++
	}
	return n
}

// three or more humans within 300 of each other, the group within range of it
bool:humans_bunched(id, Float:range)
{
	static Float:o[3], Float:h[3], Float:g[3]
	pev(id, pev_origin, o)
	for (new j = 1; j <= MaxClients; j++)
	{
		if (!is_user_alive(j) || is_zombie(j))
			continue
		pev(j, pev_origin, h)
		if (get_distance_f(o, h) > range)
			continue
		new n = 0
		for (new k = 1; k <= MaxClients; k++)
		{
			if (!is_user_alive(k) || is_zombie(k))
				continue
			pev(k, pev_origin, g)
			if (get_distance_f(h, g) <= 300.0)
				n++
		}
		if (n >= 3)
			return true
	}
	return false
}

bool:zombie_near(id, Float:range, bool:zombies)
{
	new Float:at[3], Float:o[3]
	pev(id, pev_origin, at)
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == id || !is_user_alive(i) || zombie_role(g_role[i]) != zombies)
			continue
		pev(i, pev_origin, o)
		if (get_distance_f(at, o) < range)
			return true
	}
	return false
}

bool:weak_gun(id)
{
	return !(pev(id, pev_weapons) & ZOMBIE_GUNS)
}

has_weapon(id, csw)
{
	return (pev(id, pev_weapons) & (1<<csw)) != 0
}

public buy_tick()
{
	if (g_zp == ZP_NONE || !get_pcvar_num(g_pBuy))
		return
	new Float:now = get_gametime()
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || !is_user_bot(id) || now < g_buyAt[id])
			continue
		new role = g_role[id]
		if (role == R_HUMAN)
		{
			// (not with a zombie close: a menu at the wrong moment gets people bitten)
			if (zombie_near(id, 700.0, true))
				continue
			// (in order: the clip, a better gun, frost, fire, a flare on a dark map)
			new bool:bought
			new clip = clip_item()
			if (clip >= 0 && !g_clip[id] && now - g_triedAt[id][BUY_CLIP] > 15.0)
			{
				bought = buy_item(id, BUY_CLIP, clip, "an unlimited clip")
				g_clip[id] = bought
			}
			if (!bought && weak_gun(id) && now - g_triedAt[id][BUY_GUN] > 20.0)
				bought = buy(id, BUY_GUN, random_num(0, 2) ? ITEM_M249 : ITEM_SG550)
			if (!bought && !has_weapon(id, CSW_FLASHBANG) && now - g_triedAt[id][BUY_FROST] > 20.0)
				bought = buy(id, BUY_FROST, ITEM_FROST)
			if (!bought && !saving_for_clip(id) && !has_weapon(id, CSW_HEGRENADE) && now - g_triedAt[id][BUY_FIRE] > 20.0)
				bought = buy(id, BUY_FIRE, ITEM_FIRE)
			if (!bought && !saving_for_clip(id) && dark_map() && !has_weapon(id, CSW_SMOKEGRENADE) && now - g_triedAt[id][BUY_FLARE] > 30.0)
				bought = buy(id, BUY_FLARE, ITEM_FLARE)
			// (one at a time, a moment apart, as a person goes through the menu)
			g_buyAt[id] = now + (bought ? random_float(3.0, 6.0) : random_float(4.0, 8.0))
		}
		else if (role == R_ZOMBIE && !g_madness[id])
		{
			// (a moment of madness, as a player uses it: going in on a camp under the guns - being shot right now, two or
			// more of them close, some of its health gone - or badly hurt in a fight, a third of it left)
			new Float:hp
			pev(id, pev_health, hp)
			if (hp > g_peak[id])
				g_peak[id] = hp
			new bool:shot = g_lastHp[id] - hp >= 0.05 * g_peak[id]
			g_lastHp[id] = hp
			new close = humans_within(id, 500.0)
			if (((shot && close >= 2 && hp < 0.7 * g_peak[id]) || (hp < 0.35 * g_peak[id] && close >= 1)) && now - g_triedAt[id][BUY_MADNESS] > 15.0)
			{
				g_madness[id] = buy(id, BUY_MADNESS, ITEM_MADNESS)
				if (g_madness[id] && get_pcvar_num(g_pDebug))
					log_amx("zpmadness %d", id)
			}
			// (an infection bomb, as a player saves for one: for a camp or a bunch - three or more humans close together,
			// within a throw of it - never a lone runner. The brain throws it at them, cs_bot_ls_zombie.cpp)
			else if (!has_weapon(id, CSW_HEGRENADE) && now - g_triedAt[id][BUY_INFBOMB] > 20.0 && humans_bunched(id, 1200.0))
			{
				if (buy(id, BUY_INFBOMB, ITEM_INFBOMB) && get_pcvar_num(g_pDebug))
					log_amx("zpinfbomb %d", id)
			}
			g_buyAt[id] = now + random_float(1.5, 3.0)
		}
	}
}
