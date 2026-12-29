/*
 * ls_weapons.inc - natives and forwards of gm_customweapons.amxx, Loner-Strike's custom weapons
 * (Weapon Studio; docs/WEAPONS.md).
 *
 * A custom weapon is a stock weapon (its base) that gm_customweapons dresses up: models, sounds,
 * damage, ammo, timing, recoil, spread, fire mode, projectiles, price. They're defined in
 * addons/amxmodx/configs/gamemodes/weapons.ini; which ones a mode offers, at what price and to
 * whom, in configs/gamemodes/<mode>.weapons.ini.
 *
 * Weapons are numbered 0 .. lsw_count() - 1 for this map; find one by its name with
 * lsw_find("plasma_rifle"). Without gm_customweapons running these natives are missing: check
 * lsw_running() first (or put the natives in your own native filter).
 */

#if defined _ls_weapons_included
	#endinput
#endif
#define _ls_weapons_included

#pragma reqlib ls_weapons
#if !defined AMXMODX_NOAUTOLOAD
	#pragma loadlib ls_weapons
#endif

/* the mark on a custom weapon's entity: pev_impulse = LSW_IMPULSE + its number */
#define LSW_IMPULSE 47400
/* custom weapons a server holds at most (all modes together): numbers 0 .. LSW_MAX - 1 */
#define LSW_MAX     128

/* lsw_stat() */
enum
{
	LSW_STAT_DAMAGE = 0,   /* per bullet or pellet */
	LSW_STAT_HEADSHOT,     /* head multiplier */
	LSW_STAT_RANGE_MOD,    /* damage kept per 500 units */
	LSW_STAT_RANGE,        /* how far a bullet reaches */
	LSW_STAT_CLIP,
	LSW_STAT_RESERVE,
	LSW_STAT_RATE,         /* seconds between shots */
	LSW_STAT_RELOAD,       /* seconds */
	LSW_STAT_RECOIL,       /* times the base's kick */
	LSW_STAT_SPREAD,       /* degrees (0 for a laser) */
	LSW_STAT_PELLETS,
	LSW_STAT_FIRE_MODE,    /* LSW_MODE_* */
	LSW_STAT_BURST,
	LSW_STAT_PROJ_SPEED,   /* 0: hitscan */
	LSW_STAT_SPEED,        /* holder's walk speed */
	LSW_STAT_COST,
	LSW_STAT_AMMO_COST,
	LSW_STAT_TEAM,         /* 0 any, 1 T, 2 CT */
	LSW_STAT_BASE,         /* the base weapon's CSW_ id */
	LSW_STAT_CLASS,        /* LSW_CLASS_* */
	LSW_STAT_PRICE,        /* the price in this mode */
	LSW_STAT_OFFERED,      /* 1: this mode offers it */
	LSW_STAT_EFFECT,       /* LSW_FX_* */
	LSW_STAT_EFFECT_RADIUS,
	LSW_STAT_EFFECT_DAMAGE
};

enum { LSW_MODE_SEMI = 0, LSW_MODE_AUTO, LSW_MODE_BURST, LSW_MODE_PUMP, LSW_MODE_BOLT };
enum { LSW_CLASS_PISTOL = 0, LSW_CLASS_SMG, LSW_CLASS_SHOTGUN, LSW_CLASS_RIFLE, LSW_CLASS_SNIPER, LSW_CLASS_MG };
enum { LSW_FX_NONE = 0, LSW_FX_TRACER, LSW_FX_EXPLODE, LSW_FX_FIRE, LSW_FX_FREEZE };

stock bool:lsw_running()
	return bool:LibraryExists("ls_weapons", LibType_Library);

/** How many custom weapons this map has. */
native lsw_count();

/** A weapon's number by its name (plasma_rifle), or -1. */
native lsw_find(const name[]);

/** Its name (the ini section) and the name players see. */
native lsw_name(w, out[], len);
native lsw_display(w, out[], len);

/** Gives it (the slot's weapon is dropped first, like a buy). Returns the entity, or 0. */
native lsw_give(id, w);

/** Takes it away if they have it. */
native lsw_strip(id, w);

/** The custom weapon in their hands, or -1. */
native lsw_in_hand(id);

/** Does the player carry it? */
native bool:lsw_has(id, w);

/** A number about it (LSW_STAT_*). */
native Float:lsw_stat(w, stat);

/** Buys it for the player with the mode's rules (buy zone, buy time, money, team).
 *  Returns 1 when bought; 0 and a reason in chat otherwise. */
native lsw_buy(id, w);

/** Opens the buy menu (only the weapons the mode offers to their side). */
native lsw_menu(id);

/* Forwards: define the ones you want. */

/* a shot (after the bullets went) */
forward lsw_on_fire(id, w);
/* someone was killed with it (victim: a player) */
forward lsw_on_kill(killer, victim, w, headshot);
/* about to be bought: return PLUGIN_HANDLED to refuse */
forward lsw_on_buy(id, w, price);

/* Every trigger of a weapon (docs/WEAPONS.md §7.4): t is one of LSW_TRG_*; pos and normal are
   where it happened (a hit's point and surface, a projectile's spot), target the player or entity
   it happened to (0 none), ent the projectile (0 hitscan or a key). A weapon's logic graph
   (Game Mode Studio, On Weapon ... events) listens here. */
forward lsw_on_event(w, t, owner, target, ent, const Float:pos[3], const Float:normal[3]);

/* An item was picked up (used = 0) or used from the pocket (used = 1). */
forward lsw_on_item(id, w, used);

enum
{
	LSW_TRG_PRIMARY = 0,
	LSW_TRG_SECONDARY,
	LSW_TRG_RELOAD,
	LSW_TRG_HELD,
	LSW_TRG_TIMER,
	LSW_TRG_HIT,
	LSW_TRG_KILL,
	LSW_TRG_BOUNCE,
	LSW_TRG_STICK,
	LSW_TRG_PIERCE,
	LSW_TRG_SPLIT,
	LSW_TRG_RETURN,
	LSW_TRG_EXPIRE,
	LSW_TRG_PROJ_HIT,
	LSW_TRG_IMPACT,
	LSW_TRG_USE,
	LSW_TRG_PICKUP
};
