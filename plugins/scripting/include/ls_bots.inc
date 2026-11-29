/*
 * ls_bots.inc - drive Loner-Strike's bots from any AMX Mod X plugin.
 *
 * Loner-Strike's bots are Condition Zero's bots with a new brain (a ReGameDLL fork).
 * gm_botapi.amxx turns these natives into the brain's ls_bot and ls_mode commands, so a
 * plugin can give a bot an enemy, make it leave someone alone, freeze it, send it
 * somewhere, keep the knife out, make players zombies, and ask what it's doing. It covers
 * what SyPB's and E-Bot's natives do; docs/BOT-API.md has every native, examples, and a
 * table of SyPB and E-Bot names to port from.
 *
 *   #include <amxmodx>
 *   #include <ls_bots>
 *
 *   public plugin_init()
 *   {
 *       register_plugin("Boss Fight", "1.0", "me")
 *   }
 *
 *   public boss_spawned(boss)
 *   {
 *       if (!lsbot_api_version())
 *           return;    // not Loner-Strike's brain: do it the old way
 *       for (new id = 1; id <= MaxClients; id++)
 *           if (lsbot_is_ours(id))
 *               lsbot_mark_entity(boss, LSB_ATTACK, 3.0);
 *   }
 *
 * The plugin still loads where gm_botapi isn't running (another bot mod, plain CS): every
 * native is optional, and lsbot_api_version() is 0 there. If your plugin has its own
 * native filter, call lsbot_native_filter() from it.
 *
 * Times are seconds from now: LSB_FOREVER (-1.0) lasts till you clear it, 0.0 clears it.
 * "bot" is a player index; a native given a human, or a bot that isn't ours, does nothing.
 */

#if defined _ls_bots_included
	#endinput
#endif
#define _ls_bots_included

#if !defined LSB_PROVIDER
	#pragma reqlib ls_bots
	#if !defined AMXMODX_NOAUTOLOAD
		#pragma loadlib ls_bots
	#endif
#endif

#define LSB_FOREVER -1.0

/* lsbot_set_enemy flags */
#define LSB_ENEMY_ONLY 1    // no other enemy while it lasts (SyPB's enemy search block)
#define LSB_ENEMY_HUNT 2    // and go after them when out of sight (a hunt goal)

/* lsbot_mark_entity actions */
#define LSB_ATTACK 1        // shoot it (a breakable, a boss NPC, a turret)
#define LSB_AVOID  2        // keep away from it (a radius around it, moving with it)
#define LSB_GOTO   3        // every bot is drawn to it (moving with it)

/* lsbot_set_relation */
#define LSB_NORMAL 0        // as the teams say
#define LSB_FRIEND 1        // a teammate, whatever the teams say
#define LSB_FOE    2        // an enemy, whatever the teams say

/* lsbot_get_state's task (CS bot tasks) */
enum
{
	LSB_TASK_SEEK_AND_DESTROY = 0,
	LSB_TASK_PLANT_BOMB,
	LSB_TASK_FIND_TICKING_BOMB,
	LSB_TASK_DEFUSE_BOMB,
	LSB_TASK_GUARD_TICKING_BOMB,
	LSB_TASK_GUARD_BOMB_DEFUSER,
	LSB_TASK_GUARD_LOOSE_BOMB,
	LSB_TASK_GUARD_BOMB_ZONE,
	LSB_TASK_ESCAPE_FROM_BOMB,
	LSB_TASK_HOLD_POSITION,
	LSB_TASK_FOLLOW,
	LSB_TASK_VIP_ESCAPE,
	LSB_TASK_GUARD_VIP_ESCAPE_ZONE,
	LSB_TASK_COLLECT_HOSTAGES,
	LSB_TASK_RESCUE_HOSTAGES,
	LSB_TASK_GUARD_HOSTAGES,
	LSB_TASK_GUARD_HOSTAGE_RESCUE_ZONE,
	LSB_TASK_MOVE_TO_LAST_KNOWN_ENEMY_POSITION,
	LSB_TASK_MOVE_TO_SNIPER_SPOT,
	LSB_TASK_SNIPING
};

/* lsbot_detected_mod() */
enum
{
	LSB_MOD_NONE = 0,
	LSB_MOD_ZP43,           // Zombie Plague 4.3 (zp_delay)
	LSB_MOD_ZP50,           // Zombie Plague 5.0 (zp_gamemode_delay)
	LSB_MOD_BIOHAZARD,      // Biohazard (bh_starttime)
	LSB_MOD_ZE,             // Zombie Escape (ze_release_time)
	LSB_MOD_ZOMBIE,         // another zombie mod (zm_ / ze_ / zp_ map, zombie models seen)
	LSB_MOD_CSDM,           // CSDM (csdm_active 1)
	LSB_MOD_KNIFE           // a knife arena (ka_ / 35hp_ map)
};

/* ---- Is it ours? ------------------------------------------------------- */

/** The bot API's version in the game DLL (1 and up), 0 when it isn't Loner-Strike's brain. */
native lsbot_api_version();

/** True for a bot run by Loner-Strike's brain (alive or not). */
native bool:lsbot_is_ours(id);

/** True when the brain is playing (false in modes where a plugin steers the bots: surf, deathrun...). */
native bool:lsbot_brain_on();

/* ---- Enemies ------------------------------------------------------------ */

/**
 * Makes a bot fight a player first whenever it sees them.
 *
 * The target has to be an enemy to the bot (other team, or LSB_FOE): set the relation
 * first to turn it on a teammate.
 *
 * @param bot     The bot
 * @param target  The player to fight
 * @param secs    How long (LSB_FOREVER: till cleared)
 * @param flags   LSB_ENEMY_ONLY, LSB_ENEMY_HUNT
 */
native lsbot_set_enemy(bot, target, Float:secs = 10.0, flags = 0);

/** The player the bot is fighting or watching now (0 none). */
native lsbot_get_enemy(bot);

/** Ends lsbot_set_enemy (and its hunt). */
native lsbot_clear_enemy(bot);

/**
 * The bot leaves a player alone: never shoots at them, never chases them.
 *
 * @param target  The player; 0 for everyone (SyPB's ignore_enemies)
 * @param secs    How long (LSB_FOREVER: till cleared)
 */
native lsbot_ignore(bot, target, Float:secs = LSB_FOREVER);

/** Ends lsbot_ignore for that player (0: every ignore, everyone included). */
native lsbot_unignore(bot, target = 0);

/**
 * How one player sees another: a friend or a foe, whatever the teams say (a squad in free
 * for all, a traitor, a zombie on the same team). One way: call it twice for both ways.
 */
native lsbot_set_relation(id, other, relation);

/* ---- Movement and looking ----------------------------------------------- */

/** No walking, strafing or jumping; it still turns and shoots. 0.0 lets it go. */
native lsbot_freeze(bot, Float:secs = LSB_FOREVER);

/** Eyes on a spot (aiming at an enemy still wins). */
native lsbot_look_at(bot, const Float:origin[3], Float:secs = 2.0);

/** Eyes on an entity, following it, till it's gone. */
native lsbot_look_at_entity(bot, ent, Float:secs = 2.0);

/**
 * Sends a bot somewhere: it walks there along the nav and holds near the spot.
 *
 * @param prio    0-100: 90 and up straight away, below that its own personality may wait
 *                or turn it down (see docs/BOT-API.md)
 * @param secs    How long the goal stands (LSB_FOREVER: till lsbot_stop)
 * @param radius  How close counts as there (0: the brain's default)
 */
native lsbot_go_to(bot, const Float:origin[3], prio = 90, Float:secs = LSB_FOREVER, Float:radius = 0.0);

/** ...to an entity, following it as it moves, till it's gone. */
native lsbot_go_to_entity(bot, ent, prio = 90, Float:secs = LSB_FOREVER, Float:radius = 0.0);

/** Makes a bot follow a player (a teammate) for a while. */
native lsbot_follow(bot, leader, Float:secs = 20.0);

/** Everything this API set on the bot ends: goals, enemy, ignores, freeze, look, blocks. */
native lsbot_stop(bot);

/* ---- Weapons ------------------------------------------------------------ */

/** The bot touches no weapon (nor the bomb) for a while. */
native lsbot_block_pickup(bot, Float:secs = LSB_FOREVER);

/** The bot never presses reload for a while (the game still reloads an empty gun). */
native lsbot_block_reload(bot, Float:secs = LSB_FOREVER);

/** The knife out, even in a fight. 0.0 gives it its gun back. */
native lsbot_force_knife(bot, Float:secs = LSB_FOREVER);

/** The trigger held (secondary: right click), aimed wherever it looks. */
native lsbot_force_fire(bot, Float:secs = 1.0, secondary = 0);

/** Sets the clip of the gun in its hands (SyPB's set_weapon_clip). Works on anyone. */
native lsbot_set_clip(id, clip);

/* ---- Entities and areas (every bot) --------------------------------------- */

/**
 * Marks an entity for every bot.
 *
 * @param action  LSB_ATTACK (value: threat, 1 normal), LSB_AVOID (value: cost 1-10, -1 never
 *                walk there), LSB_GOTO (value: weight 0-1)
 * @param radius  LSB_AVOID / LSB_GOTO: how far around it
 * @param secs    How long (LSB_FOREVER: till lsbot_unmark_entity or it's gone)
 */
native lsbot_mark_entity(ent, action, Float:value = 1.0, Float:radius = 200.0, Float:secs = LSB_FOREVER);

/** Ends every mark on that entity. */
native lsbot_unmark_entity(ent);

/** Every entity of a class gets shot (threat 0.0: not any more). */
native lsbot_enemy_class(const classname[], Float:threat = 1.0);

/**
 * A circle bots keep out of: cost 1-10 makes paths through it that much dearer, -1 never.
 * team: 0 everyone, 1 only T bots, 2 only CT bots. tag: your name for it (24 letters).
 */
native lsbot_add_avoid(const tag[], const Float:origin[3], Float:radius, Float:cost = -1.0, Float:secs = LSB_FOREVER, team = 0);

/** A circle bots are drawn to (weight 0-1); team as above. */
native lsbot_add_attract(const tag[], const Float:origin[3], Float:radius, Float:weight = 0.5, Float:secs = LSB_FOREVER, team = 0);

/** Takes an avoid or attract away. */
native lsbot_remove_area(const tag[]);

/* ---- Roles, zombies, the mode -------------------------------------------- */

/** A role name the brain and other plugins act on ("zombie", "vip", "medic"); "" none. */
native lsbot_set_role(id, const role[]);
native lsbot_get_role(id, out[], len);

/**
 * Makes a player a zombie for the bots (role "zombie"; "human" when false) - for a zombie
 * mod the bot API doesn't know. The known ones (ZP 4.3, ZP 5.0, Biohazard, Zombie Escape)
 * are followed by themselves.
 */
native lsbot_set_zombie(id, bool:zombie);
native bool:lsbot_is_zombie(id);

/** The mod gm_botapi found running (LSB_MOD_*). */
native lsbot_detected_mod();

/** Tells the brain the mode's id ("" none): bots that know it play it. */
native lsbot_set_mode(const id[]);

/* ---- What a bot is doing ------------------------------------------------- */

/**
 * The bot's state now.
 *
 * @param out     The state's name: Idle, Hunt, Attack, MoveTo, Buy, PlantBomb, DefuseBomb,
 *                Hide, EscapeFromBomb, FollowState, UseEntity, InvestigateNoise... "Dead"
 * @param task    Its task (LSB_TASK_*), by reference
 * @return        1 if the bot is ours, 0 if not
 */
native lsbot_get_state(bot, out[], len, &task = 0);

/** Where it's walking to: 1 and the end of its path, 0 when it isn't walking anywhere. */
native lsbot_get_goal(bot, Float:out[3]);

/** The enemy a plugin set with lsbot_set_enemy (0 none). */
native lsbot_get_forced_enemy(bot);

/**
 * Who the bot is: its persona's archetype ("polite swede", from gm_people) when there is
 * one, else the name it really is (its shown name may be a variant).
 */
native lsbot_persona(bot, out[], len);

/* ---- Forwards (define the ones you want) ---------------------------------- */

/** A bot spotted an enemy (each new one it starts fighting or watching). */
forward lsbot_on_spotted(bot, enemy);

/** A bot died (killer 0: the world). */
forward lsbot_on_died(bot, killer);

/** A player became a zombie, or human again (in a zombie mod, or by lsbot_set_zombie). */
forward lsbot_on_zombie(id, bool:zombie);

/* ---- Optional loading ---------------------------------------------------- */

/*
 * The plugin loads without gm_botapi: every lsbot_ native then does nothing and returns 0.
 * ls_bots.inc sets that up in a plugin_natives() of its own. If your plugin has its own
 * plugin_natives(), put
 *   #define LSB_OWN_PLUGIN_NATIVES
 * before #include <ls_bots> and call lsbot_optional() from yours. With your own native
 * filter instead, return PLUGIN_HANDLED from it for names starting "lsbot_", and from your
 * module filter for the library "ls_bots". With loner.inc too, include loner.inc first:
 * its filters cover both.
 */
stock lsbot_optional()
{
	set_module_filter("lsbot__module_filter");
	set_native_filter("lsbot__native_filter");
}

public lsbot__module_filter(const library[], LibType:type)
{
	return equal(library, "ls_bots") ? PLUGIN_HANDLED : PLUGIN_CONTINUE;
}

public lsbot__native_filter(const name[], index, trap)
{
	return equal(name, "lsbot_", 6) ? PLUGIN_HANDLED : PLUGIN_CONTINUE;
}

#if !defined LSB_OWN_PLUGIN_NATIVES && !defined _loner_included
public plugin_natives()
{
	lsbot_optional();
}
#endif
