/*
 * ls_abilities.inc - Loner-Strike's shared behaviors (abilities): what a weapon's trigger, and
 * later a class's or character's ability key, can do to players without code. Nothing in here
 * knows about weapons: every behavior takes who does it, where (a position and a surface's
 * normal) and to whom (docs/WEAPONS.md §7.4). gm_customweapons and gm_classes (Class Studio,
 * docs/CLASSES.md: dash, jetpack, double_jump, wall_climb, aura, scream) include the same file.
 * Each host keeps its own copy of the state below: an effect a plugin's behavior starts is
 * ended, and its speed applied, by that plugin's own lsab_think and max-speed hook. What a player
 * looks like meanwhile (glows, invisibility) is worked out from all of them together (lsab_glow).
 *
 * Written behavior lists (weapons.ini on_<trigger> keys):
 *
 *     <behavior> key=value ... | <behavior> ...        (up to LSAB_PER behaviors)
 *
 * The host plugin:
 *   - calls lsab_init() in plugin_init and lsab_think() every server frame (or 0.05 s);
 *   - calls lsab_cmd(id, buttons) from FM_CmdStart (double jump, wall climb: the jump key);
 *   - calls lsab_reset(id) on spawn and death;
 *   - returns lsab_speed(id, speed) from its max-speed hook (freeze and slow);
 *   - may define LSAB_HOST_HURT before including this: then lsab_host_hurt(victim, by, kind) is
 *     called before every damage a behavior deals over time (to credit its weapon in kills);
 *   - runs the list with lsab_run(list, n, ctx) (ctx: owner, target, position, normal, damage).
 */

#if defined _ls_abilities_included
	#endinput
#endif
#define _ls_abilities_included

#include <amxmodx>
#include <fakemeta>
#include <hamsandwich>
#include <fun>

#define LSAB_PER 4

enum
{
	LSAB_NONE = 0,
	LSAB_TELEPORT,      /* to=proj|hit|aim  telefrag=0|1 */
	LSAB_KNOCKBACK,     /* force= up=        (the target, away from the position) */
	LSAB_BOOST,         /* force= up=        (the owner, away from the position: rocket jump) */
	LSAB_PULL,          /* force=  who=self|target   (self: toward the position; target: toward the owner) */
	LSAB_GRAPPLE,       /* speed= time=      (the owner reeled to the position while it lasts) */
	LSAB_RELEASE,       /* ends a grapple, removes the owner's projectiles of the weapon */
	LSAB_FREEZE,        /* time= */
	LSAB_SLOW,          /* time= factor=     (A seconds, B times the speed) */
	LSAB_BURN,          /* dps= time= */
	LSAB_POISON,        /* dps= time= */
	LSAB_HEAL,          /* hps= time= who=self|target  max= (time=0: at once) */
	LSAB_LIFESTEAL,     /* part=  (of the damage dealt, back to the owner) */
	LSAB_MINE,          /* radius= arm=      (the projectile waits, then goes off near an enemy) */
	LSAB_DETONATE,      /* the owner's waiting projectiles of the weapon go off */
	LSAB_HOMING,        /* strength= cone=   (the projectile turns toward enemies) */
	LSAB_GRAVITY,       /* value= time= who=self|target */
	LSAB_SHIELD,        /* time= block= deflect=0|1 */
	LSAB_CREATURE,      /* type=<Creature Studio name> count= */
	LSAB_ZOOM,          /* level=1|2 */
	LSAB_CHARGE,        /* time= mult=       (hold the trigger to charge the next shot) */
	LSAB_MODE,          /* to=<weapon>       (alt fire switches to another weapon's settings) */
	LSAB_STEALAMMO,     /* amount= */
	LSAB_MARK,          /* time= color=      (glows through the fight, shown on radar to the owner's team) */
	LSAB_DAMAGE,        /* amount= radius=   (at the position) */
	LSAB_EXPLODE,       /* radius= damage=   (the weapon's impact effects too) */
	LSAB_SPAWN,         /* proj=<weapon> count= spread=   (child projectiles from the position) */
	LSAB_DASH,          /* force= up=        (the owner, along the aim: abilities) */
	LSAB_JETPACK,       /* force= time=      (the owner lifted while it lasts: abilities) */
	LSAB_SPEED,         /* factor= time= who=  (runs faster or slower) */
	LSAB_INVISIBLE,     /* time= alpha=       (0 unseen .. 255 seen) */
	LSAB_POWER,         /* mult= time=        (damage dealt times mult: quad damage) */
	LSAB_ARMOR,         /* amount= max= */
	LSAB_AMMO,          /* amount=            (clips into the weapon in hand's reserve) */
	LSAB_DOUBLEJUMP,    /* jumps= up= time=   (extra jumps in the air; time=0: till death, or as long as a passive lasts) */
	LSAB_WALLCLIMB,     /* speed= time=       (moving into a wall holding jump climbs it; time=0 as above) */
	LSAB_AURA,          /* hps= radius= time= who=team|enemy  (heals, or hps<0 hurts, everyone near each half second) */
	LSAB_SCREAM,        /* radius= time= factor=  (enemies in sight slowed to factor, 0 frozen, screens shaken) */
	LSAB_KINDS
};

stock const LSAB_WORDS[LSAB_KINDS][] = { "none", "teleport", "knockback", "boost", "pull", "grapple", "release", "freeze", "slow",
	"burn", "poison", "heal", "lifesteal", "mine", "detonate", "homing", "gravity", "shield", "creature", "zoom", "charge",
	"mode", "steal_ammo", "mark", "damage", "explode", "spawn", "dash", "jetpack", "speed", "invisible", "power", "armor", "ammo",
	"double_jump", "wall_climb", "aura", "scream" };

/* a behavior: its kind, numbers, a word (a weapon, creature or "to") */
enum _:LsAb
{
	LSAB_KIND,
	Float:LSAB_A,       /* force, time, dps, radius, strength, value, amount, level, part */
	Float:LSAB_B,       /* up, factor, time (dot), arm, cone, block, mult, count, damage */
	Float:LSAB_C,       /* max, deflect, spread */
	LSAB_FLAG,          /* telefrag, who (0 target, 1 self) */
	LSAB_COLOR,         /* r<<16|g<<8|b */
	LSAB_WORD[32]
};

/* where and to whom a behavior happens */
enum _:LsAbCtx
{
	LSAB_OWNER,
	LSAB_TARGET,
	LSAB_ENT,           /* the projectile (0 hitscan or a key) */
	Float:LSAB_POS[3],
	Float:LSAB_NORMAL[3],
	Float:LSAB_DMG      /* the damage just dealt (on hit) */
};

/* over time, per player */
stock Float:g_lsabFreeze[33], Float:g_lsabSlow[33], Float:g_lsabSlowBy[33];
stock Float:g_lsabDotEnd[33][3], Float:g_lsabDotRate[33][3], g_lsabDotBy[33][3], Float:g_lsabDotNext[33];
stock Float:g_lsabGravEnd[33], Float:g_lsabGravWas[33];
stock Float:g_lsabShieldEnd[33], Float:g_lsabShieldBlock[33], g_lsabShieldDeflect[33];
stock Float:g_lsabMarkEnd[33];
stock Float:g_lsabHookEnd[33], Float:g_lsabHookAt[33][3], Float:g_lsabHookSpeed[33], Float:g_lsabHookDraw[33];
stock Float:g_lsabJetEnd[33], Float:g_lsabJetForce[33];
stock Float:g_lsabMax[33];
stock Float:g_lsabFastEnd[33], Float:g_lsabFastBy[33], Float:g_lsabInvisEnd[33], g_lsabInvisBy[33], Float:g_lsabPowerEnd[33], Float:g_lsabPowerBy[33];
/* double jump, wall climb, aura: an end of LSAB_TILL_RESET lasts till lsab_reset (death, spawn) */
#define LSAB_TILL_RESET 100000000.0
stock Float:g_lsabDjEnd[33], g_lsabDjMax[33], g_lsabDjLeft[33], Float:g_lsabDjUp[33], g_lsabLastBtn[33];
stock Float:g_lsabWallEnd[33], Float:g_lsabWallSpeed[33];
stock Float:g_lsabAuraEnd[33], Float:g_lsabAuraHps[33], Float:g_lsabAuraR[33], g_lsabAuraEnemy[33];
/* ---- what a player looks like while something's done to them ----
   One look at a time, the first of: frozen, burning, poisoned, marked, invisible, slowed. When it ends
   the next one shows. Every plugin with this file says what it wants (lsab_fw_want) and one of them
   draws it, so two plugins' effects on one player don't undo each other. The look something else gave
   the player (a mode's own glow) comes back afterwards; being slowed never covers one. */
#define LSAB_LOOK_SLOW   1
#define LSAB_LOOK_INVIS  2
#define LSAB_LOOK_MARK   3
#define LSAB_LOOK_POISON 4
#define LSAB_LOOK_BURN   5
#define LSAB_LOOK_FREEZE 6
/* frozen's blue, paler and thinner */
#define LSAB_SLOW_RGB    0x78AADC
/* a look is its number << 24 | its color (invisible: its alpha) */
stock g_lsabMarkRgb[33], g_lsabFwWant = -1, g_lsabFwWho = -1, g_lsabFwGlow = -1, Float:g_lsabThought = -10.0, Float:g_lsabGlowNext;
/* (the one that draws:) what it drew, what was there before, what something else has drawn over */
stock g_lsabDrawn[33], g_lsabOver[33], g_lsabWasFx[33], g_lsabWasMode[33], g_lsabWasRgb[33], g_lsabWasAmt[33];

/* what this plugin's effects make of a player now (0 nothing) */
public lsab_fw_want(id)
{
	new Float:now = get_gametime();
	if (g_lsabFreeze[id] > now)
		return LSAB_LOOK_FREEZE << 24 | 0x0078FF;
	if (g_lsabDotEnd[id][0] > now)
		return LSAB_LOOK_BURN << 24 | 0xFF5A00;
	if (g_lsabDotEnd[id][1] > now)
		return LSAB_LOOK_POISON << 24 | 0x3CDC28;
	if (g_lsabMarkEnd[id] > now)
		return LSAB_LOOK_MARK << 24 | (g_lsabMarkRgb[id] & 0xFFFFFF);
	if (g_lsabInvisEnd[id] > now)
		return LSAB_LOOK_INVIS << 24 | g_lsabInvisBy[id];
	/* (speed below 1 slows too) */
	if ((g_lsabSlow[id] > now && g_lsabSlowBy[id] < 0.99) || (g_lsabFastEnd[id] > now && g_lsabFastBy[id] < 0.99))
		return LSAB_LOOK_SLOW << 24 | LSAB_SLOW_RGB;
	return 0;
}

/* who draws: the last of the plugins whose lsab_think runs (highest number wins) */
public lsab_fw_who()
	return get_gametime() - g_lsabThought < 1.0 ? get_plugin(-1) + 1 : 0;

public lsab_fw_glow(id, force)
{
	if (lsab_draws())
		lsab_glow(id, force != 0);
}

stock bool:lsab_draws()
{
	new who;
	return ExecuteForward(g_lsabFwWho, who) && who == get_plugin(-1) + 1;
}

/* something started (force: it shows even over a mode's own look) or ended: at once, not at the next look */
stock lsab_relook(id, bool:force = false)
{
	new ret;
	if (g_lsabFwGlow >= 0)
		ExecuteForward(g_lsabFwGlow, ret, id, force);
}

/* a look's renderfx, rendermode and renderamt */
/* ...and its color back */
stock lsab_look(look, &fx, &mode, &amt)
{
	fx = kRenderFxGlowShell;
	mode = kRenderNormal;
	switch (look >>> 24)
	{
		case LSAB_LOOK_FREEZE: amt = 12;
		case LSAB_LOOK_MARK: amt = 25;
		case LSAB_LOOK_SLOW: amt = 4;
		case LSAB_LOOK_INVIS:
		{
			fx = kRenderFxNone;
			mode = kRenderTransAlpha;
			amt = look & 255;
		}
		default: amt = 10;
	}
	return (look >>> 24) == LSAB_LOOK_INVIS ? 0 : look & 0xFFFFFF;
}

stock lsab_glow(id, bool:force = false)
{
	if (!is_user_connected(id))
	{
		g_lsabDrawn[id] = 0;
		g_lsabOver[id] = 0;
		return;
	}
	new top, bool:alive = is_user_alive(id) != 0;
	if (alive)
		ExecuteForward(g_lsabFwWant, top, id);
	new Float:c[3], Float:a, fx, mode, rgb, amt;
	pev(id, pev_rendercolor, c);
	pev(id, pev_renderamt, a);
	fx = pev(id, pev_renderfx);
	mode = pev(id, pev_rendermode);
	rgb = clamp(floatround(c[0]), 0, 255) << 16 | clamp(floatround(c[1]), 0, 255) << 8 | clamp(floatround(c[2]), 0, 255);
	amt = floatround(a);
	/* still what was drawn? */
	new bool:ours = false, f, m, n;
	if (g_lsabDrawn[id])
	{
		new l = lsab_look(g_lsabDrawn[id], f, m, n);
		ours = fx == f && mode == m && amt == n && rgb == l;
	}
	/* (drawn by the other plugin with this file, which has stopped since: nobody else would take it off) */
	if (!ours && fx == kRenderFxGlowShell && mode == kRenderNormal && ((rgb == 0x0078FF && amt == 12) || (rgb == 0xFF5A00 && amt == 10) || (rgb == 0x3CDC28 && amt == 10) || (rgb == LSAB_SLOW_RGB && amt == 4)))
	{
		ours = true;
		g_lsabDrawn[id] = -1;
		g_lsabWasFx[id] = kRenderFxNone;
		g_lsabWasMode[id] = kRenderNormal;
	}
	if (!top && !ours && !g_lsabDrawn[id])
	{
		g_lsabOver[id] = 0;
		return;
	}
	if (!ours)
	{
		/* nothing drawn yet, or something else changed it since: that's what's theirs */
		if (fx == kRenderFxNone && mode == kRenderNormal)
			g_lsabOver[id] = 0;
		else if (g_lsabDrawn[id])
			g_lsabOver[id] = g_lsabDrawn[id];
		g_lsabDrawn[id] = 0;
		g_lsabWasFx[id] = fx;
		g_lsabWasMode[id] = mode;
		g_lsabWasRgb[id] = rgb;
		g_lsabWasAmt[id] = amt;
	}
	else if (top == g_lsabDrawn[id])
		return;
	/* (theirs: slowed leaves it alone, and so does one they've drawn over, till it starts again) */
	new bool:theirs = g_lsabWasFx[id] != kRenderFxNone || g_lsabWasMode[id] != kRenderNormal;
	if (theirs && top && ((top >>> 24) == LSAB_LOOK_SLOW || (!force && top == g_lsabOver[id])))
		top = 0;
	else if (top)
	{
		rgb = lsab_look(top, f, m, n);
		set_user_rendering(id, f, rgb >> 16 & 255, rgb >> 8 & 255, rgb & 255, m, n);
		g_lsabDrawn[id] = top;
		g_lsabOver[id] = 0;
		return;
	}
	/* over: what was there before (a body's plain) */
	if (ours && alive && theirs)
		set_user_rendering(id, g_lsabWasFx[id], g_lsabWasRgb[id] >> 16 & 255, g_lsabWasRgb[id] >> 8 & 255, g_lsabWasRgb[id] & 255, g_lsabWasMode[id], g_lsabWasAmt[id]);
	else if (ours)
		set_user_rendering(id);
	g_lsabDrawn[id] = 0;
}

/* stacking a timed effect: 0 the time starts over, 1 adds up, 2 a running one isn't touched */
stock Float:lsab_until(Float:end, Float:time, stack)
{
	new Float:now = get_gametime();
	if (end > now)
	{
		if (stack == 1)
			return floatmin(end + time, now + 600.0);
		if (stack == 2)
			return end;
	}
	return now + floatclamp(time, 0.1, 600.0);
}

stock lsab_speedup(id, Float:factor, Float:time, stack = 0)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabFastEnd[id] = lsab_until(g_lsabFastEnd[id], time, stack);
	g_lsabFastBy[id] = floatclamp(factor, 0.1, 3.0);
	lsab_relook(id);
	ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, id);
	return 1;
}

stock lsab_invisible(id, Float:time, alpha, stack = 0)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabInvisEnd[id] = lsab_until(g_lsabInvisEnd[id], time, stack);
	g_lsabInvisBy[id] = clamp(alpha, 0, 255);
	lsab_relook(id, true);
	return 1;
}

stock lsab_power(id, Float:mult, Float:time, stack = 0)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabPowerEnd[id] = lsab_until(g_lsabPowerEnd[id], time, stack);
	g_lsabPowerBy[id] = floatclamp(mult, 0.1, 10.0);
	return 1;
}

/* the damage a player deals now is times this (quad damage) */
stock Float:lsab_power_now(id)
	return (1 <= id <= 32 && g_lsabPowerEnd[id] > get_gametime()) ? g_lsabPowerBy[id] : 1.0;

stock lsab_armor(id, Float:amount, Float:most)
{
	if (!is_user_alive(id))
		return 0;
	new Float:a;
	pev(id, pev_armorvalue, a);
	new Float:top = most > 0.0 ? floatmin(most, 255.0) : 100.0;
	if (a >= top)
		return 0;
	set_pev(id, pev_armorvalue, floatmin(a + amount, top));
	return 1;
}

/* what's left of a player's timed effects, for a HUD line: seconds (0 none) */
stock Float:lsab_left(id, kind)
{
	new Float:now = get_gametime(), Float:end = 0.0;
	switch (kind)
	{
		case LSAB_SPEED: end = g_lsabFastEnd[id];
		case LSAB_INVISIBLE: end = g_lsabInvisEnd[id];
		case LSAB_POWER: end = g_lsabPowerEnd[id];
		case LSAB_SHIELD: end = g_lsabShieldEnd[id];
		case LSAB_GRAVITY: end = g_lsabGravEnd[id];
	}
	return end > now ? end - now : 0.0;
}
stock g_lsabBeamSpr;

stock lsab_init()
{
	g_lsabBeamSpr = engfunc(EngFunc_ModelIndex, "sprites/laserbeam.spr");
	/* (ET_CONTINUE: the highest answer) */
	g_lsabFwWant = CreateMultiForward("lsab_fw_want", ET_CONTINUE, FP_CELL);
	g_lsabFwWho = CreateMultiForward("lsab_fw_who", ET_CONTINUE);
	g_lsabFwGlow = CreateMultiForward("lsab_fw_glow", ET_IGNORE, FP_CELL, FP_CELL);
}

stock lsab_kind(const word[])
{
	for (new k = 1; k < LSAB_KINDS; k++)
		if (equali(word, LSAB_WORDS[k]))
			return k;
	if (equali(word, "stealammo") || equali(word, "steal"))
		return LSAB_STEALAMMO;
	if (equali(word, "reveal"))
		return LSAB_MARK;
	return LSAB_NONE;
}

stock lsab_defaults(ab[LsAb], kind)
{
	ab[LSAB_KIND] = kind;
	ab[LSAB_A] = 0.0;
	ab[LSAB_B] = 0.0;
	ab[LSAB_C] = 0.0;
	ab[LSAB_FLAG] = 0;
	ab[LSAB_COLOR] = (255 << 16) | (60 << 8) | 60;
	ab[LSAB_WORD][0] = 0;
	switch (kind)
	{
		case LSAB_KNOCKBACK: { ab[LSAB_A] = 400.0; ab[LSAB_B] = 150.0; }
		case LSAB_BOOST: { ab[LSAB_A] = 500.0; ab[LSAB_B] = 250.0; }
		case LSAB_PULL: { ab[LSAB_A] = 600.0; ab[LSAB_FLAG] = 1; }
		case LSAB_GRAPPLE: { ab[LSAB_A] = 800.0; ab[LSAB_B] = 4.0; }
		case LSAB_FREEZE: ab[LSAB_A] = 1.5;
		case LSAB_SLOW: { ab[LSAB_A] = 2.0; ab[LSAB_B] = 0.5; }
		case LSAB_BURN, LSAB_POISON: { ab[LSAB_A] = 6.0; ab[LSAB_B] = 3.0; }
		case LSAB_HEAL: { ab[LSAB_A] = 10.0; ab[LSAB_B] = 0.0; ab[LSAB_C] = 100.0; }
		case LSAB_LIFESTEAL: ab[LSAB_A] = 0.3;
		case LSAB_MINE: { ab[LSAB_A] = 120.0; ab[LSAB_B] = 1.0; }
		case LSAB_HOMING: { ab[LSAB_A] = 4.0; ab[LSAB_B] = 60.0; }
		case LSAB_GRAVITY: { ab[LSAB_A] = 0.4; ab[LSAB_B] = 5.0; }
		case LSAB_SHIELD: { ab[LSAB_A] = 2.0; ab[LSAB_B] = 0.6; }
		case LSAB_CREATURE: ab[LSAB_B] = 1.0;
		case LSAB_ZOOM: ab[LSAB_A] = 1.0;
		case LSAB_CHARGE: { ab[LSAB_A] = 1.5; ab[LSAB_B] = 3.0; }
		case LSAB_STEALAMMO: ab[LSAB_A] = 5.0;
		case LSAB_MARK: ab[LSAB_A] = 6.0;
		case LSAB_DAMAGE: { ab[LSAB_A] = 20.0; ab[LSAB_B] = 0.0; }
		case LSAB_EXPLODE: { ab[LSAB_A] = 150.0; ab[LSAB_B] = 60.0; }
		case LSAB_SPAWN: { ab[LSAB_B] = 4.0; ab[LSAB_C] = 30.0; }
		case LSAB_DASH: { ab[LSAB_A] = 700.0; ab[LSAB_B] = 120.0; }
		case LSAB_JETPACK: { ab[LSAB_A] = 380.0; ab[LSAB_B] = 1.5; }
		case LSAB_SPEED: { ab[LSAB_A] = 10.0; ab[LSAB_B] = 1.4; ab[LSAB_FLAG] = 1; }
		case LSAB_INVISIBLE: { ab[LSAB_A] = 10.0; ab[LSAB_B] = 20.0; ab[LSAB_FLAG] = 1; }
		case LSAB_POWER: { ab[LSAB_A] = 15.0; ab[LSAB_B] = 4.0; ab[LSAB_FLAG] = 1; }
		case LSAB_ARMOR: { ab[LSAB_A] = 25.0; ab[LSAB_C] = 100.0; ab[LSAB_FLAG] = 1; }
		case LSAB_AMMO: { ab[LSAB_A] = 1.0; ab[LSAB_FLAG] = 1; }
		/* (jumps, up 268: the stock jump's speed; time C) */
		case LSAB_DOUBLEJUMP: { ab[LSAB_A] = 1.0; ab[LSAB_B] = 268.0; ab[LSAB_C] = 0.0; ab[LSAB_FLAG] = 1; }
		case LSAB_WALLCLIMB: { ab[LSAB_A] = 200.0; ab[LSAB_B] = 0.0; ab[LSAB_FLAG] = 1; }
		/* (hps A, time B, radius C; flag: 0 team, 1 enemy) */
		case LSAB_AURA: { ab[LSAB_A] = 5.0; ab[LSAB_B] = 0.0; ab[LSAB_C] = 200.0; }
		/* (radius A, factor B, time C) */
		case LSAB_SCREAM: { ab[LSAB_A] = 300.0; ab[LSAB_B] = 0.3; ab[LSAB_C] = 2.0; }
	}
}

/* "behavior key=value ... | ..." into out (max at most); returns how many */
stock lsab_parse(const text[], out[][LsAb], max)
{
	new n = 0, rest[400], one[160], word[48], key[16], val[40];
	copy(rest, charsmax(rest), text);
	while (rest[0] && n < max)
	{
		/* (entries are split by | : weapons.ini takes ; as a comment) */
		new tmp[400];
		copy(tmp, charsmax(tmp), rest);
		strtok(tmp, one, charsmax(one), rest, charsmax(rest), '|');
		trim(one);
		if (!one[0])
			continue;
		new pos = 0, first = 1, kind = LSAB_NONE;
		while (one[pos])
		{
			new used = 0;
			while (one[pos] == ' ' || one[pos] == 9)
				pos++;
			if (!one[pos])
				break;
			while (one[pos + used] && one[pos + used] != ' ' && one[pos + used] != 9 && used < charsmax(word))
			{
				word[used] = one[pos + used];
				used++;
			}
			word[used] = 0;
			pos += used;
			if (first)
			{
				first = 0;
				kind = lsab_kind(word);
				if (kind == LSAB_NONE)
					break;
				lsab_defaults(out[n], kind);
				continue;
			}
			new eq = contain(word, "=");
			if (eq <= 0)
				continue;
			copy(key, min(eq, charsmax(key)), word);
			copy(val, charsmax(val), word[eq + 1]);
			new Float:f = str_to_float(val);
			/* each key lands in the slot its kind reads */
			if (equali(key, "telefrag") || equali(key, "deflect"))
			{
				out[n][LSAB_FLAG] = str_to_num(val) ? 1 : 0;
				if (equali(key, "deflect"))
					out[n][LSAB_C] = str_to_num(val) ? 1.0 : 0.0;
			}
			else if (equali(key, "who"))
				out[n][LSAB_FLAG] = equali(val, kind == LSAB_AURA ? "enemy" : "self") ? 1 : 0;
			else if (equali(key, "jumps"))
				out[n][LSAB_A] = f;
			else if (equali(key, "radius") && kind == LSAB_AURA)
				out[n][LSAB_C] = f;
			else if (equali(key, "to") || equali(key, "type") || equali(key, "proj"))
			{
				copy(out[n][LSAB_WORD], 31, val);
				strtolower(out[n][LSAB_WORD]);
			}
			else if (equali(key, "color"))
			{
				new a[6], b[6], c[6], r2[20];
				copy(r2, charsmax(r2), val);
				strtok(r2, a, charsmax(a), r2, charsmax(r2), ',');
				strtok(r2, b, charsmax(b), c, charsmax(c), ',');
				out[n][LSAB_COLOR] = (clamp(str_to_num(a), 0, 255) << 16) | (clamp(str_to_num(b), 0, 255) << 8) | clamp(str_to_num(c), 0, 255);
			}
			else if (equali(key, "force") || equali(key, "speed") || equali(key, "dps") || equali(key, "hps") || equali(key, "radius")
				|| equali(key, "strength") || equali(key, "value") || equali(key, "amount") || equali(key, "level") || equali(key, "part"))
			{
				/* (a grapple's or jetpack's time is B; a freeze's, slow's, shield's, mark's is A) */
				out[n][LSAB_A] = f;
			}
			else if (equali(key, "time"))
			{
				switch (kind)
				{
					case LSAB_FREEZE, LSAB_SLOW, LSAB_SHIELD, LSAB_MARK, LSAB_CHARGE, LSAB_SPEED, LSAB_INVISIBLE, LSAB_POWER: out[n][LSAB_A] = f;
					case LSAB_DOUBLEJUMP, LSAB_SCREAM: out[n][LSAB_C] = f;
					default: out[n][LSAB_B] = f;
				}
			}
			else if (equali(key, "alpha"))
				out[n][LSAB_B] = f;
			else if ((equali(key, "factor") || equali(key, "mult")) && (kind == LSAB_SPEED || kind == LSAB_POWER))
				out[n][LSAB_B] = f;
			else if (equali(key, "up") || equali(key, "factor") || equali(key, "arm") || equali(key, "cone") || equali(key, "block")
				|| equali(key, "mult") || equali(key, "count") || equali(key, "damage"))
				out[n][LSAB_B] = f;
			else if (equali(key, "max") || equali(key, "spread"))
				out[n][LSAB_C] = f;
		}
		if (kind != LSAB_NONE)
		{
			/* the ranges the game keeps */
			out[n][LSAB_A] = floatclamp(out[n][LSAB_A], -5000.0, 5000.0);
			out[n][LSAB_B] = floatclamp(out[n][LSAB_B], -5000.0, 5000.0);
			out[n][LSAB_C] = floatclamp(out[n][LSAB_C], -5000.0, 5000.0);
			n++;
		}
	}
	return n;
}

/* ---- movement ---- */

/* room for a hull there (hit: who's in the way) */
stock bool:lsab_room(id, const Float:p[3], hull, monsters, &hit)
{
	engfunc(EngFunc_TraceHull, p, p, monsters, hull, id, 0);
	hit = get_tr2(0, TR_pHit);
	return !get_tr2(0, TR_StartSolid) && !get_tr2(0, TR_AllSolid);
}

/* where a player fits near a spot: standing or (duck) ducked, close by first, always in sight of the
   spot (never through a wall). telefrag: a spot an enemy stands on will do, blocker is who. */
stock bool:lsab_safe_spot(id, const Float:to[3], Float:out[3], &blocker, &bool:duck, bool:telefrag)
{
	static const Float:R[] = { 0.0, 17.0, 24.0, 34.0, 48.0 };
	static const Float:H[] = { 0.0, 18.0, 37.0, -18.0, -37.0, 54.0, -54.0, -72.0 };
	static const Float:D[][2] = { {1.0, 0.0}, {-1.0, 0.0}, {0.0, 1.0}, {0.0, -1.0}, {1.0, 1.0}, {-1.0, -1.0}, {1.0, -1.0}, {-1.0, 1.0} };
	static const Float:OFF[][3] = { {0.0, 0.0, 0.0}, {0.0, 0.0, 2.0}, {0.0, 0.0, -2.0}, {2.0, 0.0, 0.0}, {-2.0, 0.0, 0.0}, {0.0, 2.0, 0.0}, {0.0, -2.0, 0.0} };
	blocker = 0;
	/* (a spot right on a surface: a step off it) */
	new Float:from[3], n;
	for (n = 0; n < sizeof OFF; n++)
	{
		for (new k = 0; k < 3; k++)
			from[k] = to[k] + OFF[n][k];
		if (engfunc(EngFunc_PointContents, from) != CONTENTS_SOLID)
			break;
	}
	if (n >= sizeof OFF)
		return false;
	/* near standing, near ducked, further standing, further ducked */
	for (new pass = 0; pass < 4; pass++)
	{
		new hull = (pass & 1) ? HULL_HEAD : HULL_HUMAN;
		for (new r = (pass < 2) ? 0 : 3; r < ((pass < 2) ? 3 : sizeof R); r++)
			for (new h = 0; h < sizeof H; h++)
				for (new d = 0; d < (r ? sizeof D : 1); d++)
				{
					new Float:p[3], hit;
					p[0] = from[0] + R[r] * D[d][0];
					p[1] = from[1] + R[r] * D[d][1];
					p[2] = from[2] + H[h];
					new bool:free = lsab_room(id, p, hull, DONT_IGNORE_MONSTERS, hit);
					if (!free)
					{
						new who, dummy;
						who = hit;
						if (!telefrag || pass > 1 || !(1 <= who <= MaxClients) || who == id || !is_user_alive(who) || !lsab_may_hurt(who, id)
							|| !lsab_room(id, p, hull, IGNORE_MONSTERS, dummy))
							continue;
						hit = who;
					}
					engfunc(EngFunc_TraceLine, from, p, IGNORE_MONSTERS, id, 0);
					new Float:f;
					get_tr2(0, TR_flFraction, f);
					if (f < 1.0 || get_tr2(0, TR_StartSolid))
						continue;
					out = p;
					duck = (pass & 1) != 0;
					blocker = free ? 0 : hit;
					return true;
				}
	}
	return false;
}

/* moves a player to a spot or right by it (telefrag kills an enemy standing there). Returns 1
   moved, 0 no room. */
stock lsab_teleport(id, const Float:to[3], telefrag)
{
	if (!is_user_alive(id))
		return 0;
	new Float:spot[3], blocker, bool:duck;
	if (!lsab_safe_spot(id, to, spot, blocker, duck, telefrag != 0))
		return 0;
	if (blocker)
	{
		/* telefrag: the one standing there dies, by the one arriving; one who can't: beside them */
		lsab_deal(blocker, id, 10000.0, DMG_CRUSH | DMG_ALWAYSGIB, 3);
		if (!is_user_alive(id) || (is_user_alive(blocker) && !lsab_safe_spot(id, to, spot, blocker, duck, false)))
			return 0;
	}
	if (duck)
	{
		set_pev(id, pev_flags, pev(id, pev_flags) | FL_DUCKING);
		engfunc(EngFunc_SetSize, id, Float:{ -16.0, -16.0, -18.0 }, Float:{ 16.0, 16.0, 18.0 });
		set_pev(id, pev_view_ofs, Float:{ 0.0, 0.0, 12.0 });
	}
	engfunc(EngFunc_SetOrigin, id, spot);
	set_pev(id, pev_velocity, Float:{ 0.0, 0.0, 0.0 });
	return 1;
}

/* a push on ent away from a point (force along, up added) */
stock lsab_push(ent, const Float:from[3], Float:force, Float:up)
{
	if (!pev_valid(ent))
		return 0;
	new Float:o[3], Float:v[3], Float:d[3];
	pev(ent, pev_origin, o);
	pev(ent, pev_velocity, v);
	for (new i = 0; i < 3; i++)
		d[i] = o[i] - from[i];
	new Float:l = vector_length(d);
	if (l < 1.0)
	{
		d[0] = 0.0; d[1] = 0.0; d[2] = 1.0; l = 1.0;
	}
	for (new i = 0; i < 3; i++)
		v[i] += d[i] / l * force;
	v[2] += up;
	set_pev(ent, pev_velocity, v);
	return 1;
}

/* a pull of ent toward a point */
stock lsab_pull_to(ent, const Float:to[3], Float:speed)
{
	if (!pev_valid(ent))
		return 0;
	new Float:o[3], Float:d[3];
	pev(ent, pev_origin, o);
	for (new i = 0; i < 3; i++)
		d[i] = to[i] - o[i];
	new Float:l = vector_length(d);
	if (l < 1.0)
		return 0;
	for (new i = 0; i < 3; i++)
		d[i] = d[i] / l * speed;
	set_pev(ent, pev_velocity, d);
	return 1;
}

stock lsab_grapple(id, const Float:to[3], Float:speed, Float:time)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabHookAt[id] = to;
	g_lsabHookSpeed[id] = floatclamp(speed, 100.0, 2000.0);
	/* off the ground first: ground friction would eat the pull */
	if (pev(id, pev_flags) & FL_ONGROUND)
	{
		new Float:o[3];
		pev(id, pev_origin, o);
		o[2] += 2.0;
		engfunc(EngFunc_SetOrigin, id, o);
		set_pev(id, pev_flags, pev(id, pev_flags) & ~FL_ONGROUND);
	}
	g_lsabHookEnd[id] = get_gametime() + floatclamp(time, 0.2, 30.0);
	g_lsabHookDraw[id] = 0.0;
	return 1;
}

stock lsab_release(id)
{
	g_lsabHookEnd[id] = 0.0;
	g_lsabJetEnd[id] = 0.0;
}

/* ---- over time ---- */

/* kind: 0 burn, 1 poison, 2 heal; rate per second (heal: per second, by = who heals) */
stock lsab_dot(id, by, kind, Float:rate, Float:time)
{
	if (!is_user_alive(id) || kind < 0 || kind > 2)
		return 0;
	g_lsabDotEnd[id][kind] = get_gametime() + floatclamp(time, 0.1, 60.0);
	g_lsabDotRate[id][kind] = floatclamp(rate, 0.0, 500.0);
	g_lsabDotBy[id][kind] = by;
	if (kind < 2)
		lsab_relook(id, true);
	return 1;
}

stock lsab_heal(id, Float:amount, Float:most)
{
	if (!is_user_alive(id))
		return 0;
	new Float:hp;
	pev(id, pev_health, hp);
	new Float:top = most > 0.0 ? most : 100.0;
	if (hp >= top)
		return 0;
	set_pev(id, pev_health, floatmin(hp + amount, top));
	return 1;
}

stock lsab_freeze(id, Float:time)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabFreeze[id] = get_gametime() + floatclamp(time, 0.1, 30.0);
	lsab_relook(id, true);
	ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, id);
	return 1;
}

stock lsab_slow(id, Float:time, Float:factor)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabSlow[id] = get_gametime() + floatclamp(time, 0.1, 30.0);
	g_lsabSlowBy[id] = floatclamp(factor, 0.05, 1.0);
	lsab_relook(id);
	ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, id);
	return 1;
}

stock lsab_gravity(id, Float:value, Float:time)
{
	if (!is_user_alive(id))
		return 0;
	if (g_lsabGravEnd[id] <= get_gametime())
		pev(id, pev_gravity, g_lsabGravWas[id]);
	set_pev(id, pev_gravity, floatclamp(value, 0.05, 4.0));
	g_lsabGravEnd[id] = get_gametime() + floatclamp(time, 0.1, 60.0);
	return 1;
}

stock lsab_shield(id, Float:time, Float:block, deflect)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabShieldEnd[id] = get_gametime() + floatclamp(time, 0.1, 30.0);
	g_lsabShieldBlock[id] = floatclamp(block, 0.0, 1.0);
	g_lsabShieldDeflect[id] = deflect;
	return 1;
}

stock lsab_mark(id, Float:time, color)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabMarkEnd[id] = get_gametime() + floatclamp(time, 0.1, 60.0);
	g_lsabMarkRgb[id] = color;
	lsab_relook(id, true);
	return 1;
}

stock bool:lsab_marked(id)
	return 1 <= id <= 32 && g_lsabMarkEnd[id] > get_gametime();

stock lsab_jetpack(id, Float:force, Float:time)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabJetForce[id] = floatclamp(force, 50.0, 1500.0);
	g_lsabJetEnd[id] = get_gametime() + floatclamp(time, 0.1, 10.0);
	return 1;
}

/* the owner along the aim (a dash) */
stock lsab_dash(id, Float:force, Float:up)
{
	if (!is_user_alive(id))
		return 0;
	new Float:ang[3], Float:fwd[3], Float:v[3];
	pev(id, pev_v_angle, ang);
	ang[0] = 0.0;
	engfunc(EngFunc_MakeVectors, ang);
	global_get(glb_v_forward, fwd);
	pev(id, pev_velocity, v);
	for (new i = 0; i < 2; i++)
		v[i] = fwd[i] * force;
	v[2] = floatmax(v[2], 0.0) + up;
	set_pev(id, pev_velocity, v);
	return 1;
}

/* ---- double jump, wall climb, aura, scream (Class Studio's, for weapons and items too) ---- */

/* an end time: time 0 lasts till lsab_reset */
stock Float:lsab_end_or_reset(Float:time)
	return time > 0.0 ? get_gametime() + floatclamp(time, 0.1, 600.0) : LSAB_TILL_RESET;

stock lsab_double_jump(id, jumps, Float:up, Float:time)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabDjMax[id] = clamp(jumps, 1, 5);
	g_lsabDjLeft[id] = g_lsabDjMax[id];
	g_lsabDjUp[id] = floatclamp(up, 100.0, 1000.0);
	g_lsabDjEnd[id] = lsab_end_or_reset(time);
	return 1;
}

stock lsab_wall_climb(id, Float:speed, Float:time)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabWallSpeed[id] = floatclamp(speed, 50.0, 800.0);
	g_lsabWallEnd[id] = lsab_end_or_reset(time);
	return 1;
}

/* enemy: 0 the owner's team (the owner too), 1 the other team */
stock lsab_aura(id, Float:hps, Float:radius, Float:time, enemy)
{
	if (!is_user_alive(id))
		return 0;
	g_lsabAuraHps[id] = floatclamp(hps, -200.0, 200.0);
	g_lsabAuraR[id] = floatclamp(radius, 32.0, 1500.0);
	g_lsabAuraEnemy[id] = enemy ? 1 : 0;
	g_lsabAuraEnd[id] = lsab_end_or_reset(time);
	return 1;
}

/* can a see b's eyes (no walls between)? */
stock bool:lsab_sees(a, b)
{
	new Float:s[3], Float:e[3], Float:o[3];
	pev(a, pev_origin, s);
	pev(a, pev_view_ofs, o);
	for (new i = 0; i < 3; i++)
		s[i] += o[i];
	pev(b, pev_origin, e);
	pev(b, pev_view_ofs, o);
	for (new i = 0; i < 3; i++)
		e[i] += o[i];
	engfunc(EngFunc_TraceLine, s, e, IGNORE_MONSTERS, a, 0);
	new Float:f;
	get_tr2(0, TR_flFraction, f);
	return f >= 1.0;
}

/* enemies near and in sight: slowed to factor (0: frozen) for time, screens shaken. Returns how many */
stock lsab_scream(id, Float:radius, Float:time, Float:factor)
{
	if (!is_user_alive(id))
		return 0;
	new Float:o[3], Float:p[3], n = 0;
	pev(id, pev_origin, o);
	radius = floatclamp(radius, 32.0, 2000.0);
	static msgShake;
	if (!msgShake)
		msgShake = get_user_msgid("ScreenShake");
	for (new v = 1; v <= MaxClients; v++)
	{
		if (v == id || !is_user_alive(v) || lsab_mates(id, v))
			continue;
		pev(v, pev_origin, p);
		if (get_distance_f(o, p) > radius || !lsab_sees(id, v))
			continue;
		if (factor <= 0.05)
			lsab_freeze(v, time);
		else
			lsab_slow(v, time, factor);
		if (!is_user_bot(v))
		{
			message_begin(MSG_ONE_UNRELIABLE, msgShake, _, v);
			write_short(10 << 12);
			write_short(clamp(floatround(floatclamp(time, 0.1, 10.0) * 4096.0), 0, 65535));
			write_short(20 << 8);
			message_end();
		}
		n++;
	}
	return n;
}

/* from FM_CmdStart: the jump key for double jumps and wall climbs. Returns 1 when it moved them */
stock lsab_cmd(id, buttons)
{
	if (!(1 <= id <= 32))
		return 0;
	new last = g_lsabLastBtn[id];
	g_lsabLastBtn[id] = buttons;
	if (!is_user_alive(id))
		return 0;
	new Float:now = get_gametime(), flags = pev(id, pev_flags), did = 0;
	new bool:ground = (flags & FL_ONGROUND) != 0;
	if (g_lsabDjEnd[id] > 0.0)
	{
		if (g_lsabDjEnd[id] <= now)
			g_lsabDjEnd[id] = 0.0;
		else if (ground)
			g_lsabDjLeft[id] = g_lsabDjMax[id];
		else if ((buttons & IN_JUMP) && !(last & IN_JUMP) && g_lsabDjLeft[id] > 0 && pev(id, pev_movetype) == MOVETYPE_WALK
			&& pev(id, pev_waterlevel) < 2)
		{
			new Float:v[3];
			pev(id, pev_velocity, v);
			v[2] = g_lsabDjUp[id];
			set_pev(id, pev_velocity, v);
			g_lsabDjLeft[id]--;
			did = 1;
		}
	}
	if (g_lsabWallEnd[id] > 0.0)
	{
		if (g_lsabWallEnd[id] <= now)
			g_lsabWallEnd[id] = 0.0;
		else if ((buttons & IN_JUMP) && (buttons & IN_FORWARD) && pev(id, pev_movetype) == MOVETYPE_WALK)
		{
			/* a wall right in front (steep, not a slope or a step) */
			new Float:ang[3], Float:fwd[3], Float:o[3], Float:e[3];
			pev(id, pev_v_angle, ang);
			ang[0] = 0.0;
			engfunc(EngFunc_MakeVectors, ang);
			global_get(glb_v_forward, fwd);
			pev(id, pev_origin, o);
			for (new i = 0; i < 3; i++)
				e[i] = o[i] + fwd[i] * 28.0;
			engfunc(EngFunc_TraceLine, o, e, IGNORE_MONSTERS, id, 0);
			new Float:f, Float:nrm[3];
			get_tr2(0, TR_flFraction, f);
			get_tr2(0, TR_vecPlaneNormal, nrm);
			if (f < 1.0 && floatabs(nrm[2]) < 0.3)
			{
				new Float:v[3];
				pev(id, pev_velocity, v);
				v[2] = g_lsabWallSpeed[id];
				set_pev(id, pev_velocity, v);
				did = 1;
			}
		}
	}
	return did;
}

/* each half second: an aura heals (or hurts) the players near its owner */
stock lsab_aura_tick(id, Float:now)
{
	if (g_lsabAuraEnd[id] <= 0.0)
		return;
	if (g_lsabAuraEnd[id] <= now)
	{
		g_lsabAuraEnd[id] = 0.0;
		return;
	}
	new Float:o[3], Float:p[3], Float:amt = g_lsabAuraHps[id] * 0.5;
	pev(id, pev_origin, o);
	for (new v = 1; v <= MaxClients; v++)
	{
		if (!is_user_alive(v))
			continue;
		new bool:same = v == id || lsab_mates(id, v);
		if (g_lsabAuraEnemy[id] ? same : !same)
			continue;
		pev(v, pev_origin, p);
		if (get_distance_f(o, p) > g_lsabAuraR[id])
			continue;
		if (amt > 0.0)
		{
			new Float:most;
			pev(v, pev_max_health, most);
			lsab_heal(v, amt, most > 0.0 ? most : 100.0);
		}
		else if (amt < 0.0 && v != id)
			lsab_deal(v, id, -amt, DMG_GENERIC, 2);
	}
}

/* the speed a player may run (freeze stops, slow scales) */
stock Float:lsab_speed(id, Float:speed)
{
	if (!(1 <= id <= 32))
		return speed;
	new Float:now = get_gametime();
	if (g_lsabFreeze[id] > now)
		return 1.0;
	if (g_lsabSlow[id] > now)
		speed *= g_lsabSlowBy[id];
	if (g_lsabFastEnd[id] > now)
		speed *= g_lsabFastBy[id];
	return speed;
}

/* damage coming at a player: what a shield leaves (from: where it comes from) */
stock Float:lsab_shielded(id, Float:damage, const Float:from[3])
{
	if (!(1 <= id <= 32) || g_lsabShieldEnd[id] <= get_gametime())
		return damage;
	/* only from the front (within 70 degrees of the aim) */
	new Float:ang[3], Float:fwd[3], Float:o[3], Float:d[3];
	pev(id, pev_v_angle, ang);
	engfunc(EngFunc_MakeVectors, ang);
	global_get(glb_v_forward, fwd);
	pev(id, pev_origin, o);
	for (new i = 0; i < 3; i++)
		d[i] = from[i] - o[i];
	new Float:l = vector_length(d);
	if (l < 1.0)
		return damage;
	new Float:dot = (d[0] * fwd[0] + d[1] * fwd[1] + d[2] * fwd[2]) / l;
	return dot > 0.34 ? damage * (1.0 - g_lsabShieldBlock[id]) : damage;
}

stock bool:lsab_deflects(id)
	return 1 <= id <= 32 && g_lsabShieldEnd[id] > get_gametime() && g_lsabShieldDeflect[id] != 0;

/* are these two players on the same side (never in a free-for-all)? */
stock bool:lsab_mates(a, b)
	return 1 <= a <= MaxClients && 1 <= b <= MaxClients && is_user_connected(a) && is_user_connected(b)
		&& get_user_team(a) == get_user_team(b) && !get_cvar_num("mp_freeforall");

/* may by's weapon or ability hurt this player? Not a teammate with friendly fire off. The game
   checks that itself for bullets and fire, but not for blasts (DMG_BLAST) */
stock bool:lsab_may_hurt(victim, by)
	return victim == by || !lsab_mates(victim, by) || get_cvar_num("mp_friendlyfire") != 0;

/* a behavior that only ever harms whoever it's on */
stock bool:lsab_harms(kind)
{
	switch (kind)
	{
		case LSAB_KNOCKBACK, LSAB_FREEZE, LSAB_SLOW, LSAB_BURN, LSAB_POISON, LSAB_STEALAMMO, LSAB_MARK, LSAB_DAMAGE:
			return true;
	}
	return false;
}

/* damage dealt by a behavior (kind: 0 burn, 1 poison, 2 other, 3 telefrag) */
stock lsab_deal(victim, by, Float:dmg, bits, kind)
{
	if (!pev_valid(victim) || pev(victim, pev_takedamage) == DAMAGE_NO || dmg <= 0.0)
		return 0;
#if defined LSAB_HOST_HURT
	lsab_host_hurt(victim, by, kind);
#else
	#pragma unused kind
#endif
	new att = is_user_connected(by) ? by : 0;
	ExecuteHamB(Ham_TakeDamage, victim, att, att, dmg, bits);
	return 1;
}

stock lsab_reset(id)
{
	if (!(1 <= id <= 32))
		return;
	g_lsabFreeze[id] = 0.0;
	g_lsabSlow[id] = 0.0;
	for (new k = 0; k < 3; k++)
		g_lsabDotEnd[id][k] = 0.0;
	if (g_lsabGravEnd[id] > 0.0 && is_user_connected(id))
		set_pev(id, pev_gravity, g_lsabGravWas[id] > 0.0 ? g_lsabGravWas[id] : 1.0);
	g_lsabGravEnd[id] = 0.0;
	g_lsabShieldEnd[id] = 0.0;
	g_lsabMarkEnd[id] = 0.0;
	g_lsabHookEnd[id] = 0.0;
	g_lsabJetEnd[id] = 0.0;
	g_lsabFastEnd[id] = 0.0;
	g_lsabPowerEnd[id] = 0.0;
	g_lsabInvisEnd[id] = 0.0;
	g_lsabDjEnd[id] = 0.0;
	g_lsabWallEnd[id] = 0.0;
	g_lsabAuraEnd[id] = 0.0;
	lsab_relook(id);
}

/* every frame: damage and healing over time, ends, the grapple's reel */
stock lsab_think()
{
	new Float:now = get_gametime();
	new bool:tick = now >= g_lsabDotNext[0];
	if (tick)
		g_lsabDotNext[0] = now + 0.5;
	g_lsabThought = now;
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id))
			continue;
		if (g_lsabFreeze[id] > 0.0 && g_lsabFreeze[id] <= now)
		{
			g_lsabFreeze[id] = 0.0;
			ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, id);
		}
		if (g_lsabSlow[id] > 0.0 && g_lsabSlow[id] <= now)
		{
			g_lsabSlow[id] = 0.0;
			ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, id);
		}
		if (g_lsabGravEnd[id] > 0.0 && g_lsabGravEnd[id] <= now)
		{
			g_lsabGravEnd[id] = 0.0;
			set_pev(id, pev_gravity, g_lsabGravWas[id] > 0.0 ? g_lsabGravWas[id] : 1.0);
		}
		if (g_lsabFastEnd[id] > 0.0 && g_lsabFastEnd[id] <= now)
		{
			g_lsabFastEnd[id] = 0.0;
			ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, id);
		}
		if (g_lsabPowerEnd[id] > 0.0 && g_lsabPowerEnd[id] <= now)
			g_lsabPowerEnd[id] = 0.0;
		if (g_lsabInvisEnd[id] > 0.0 && g_lsabInvisEnd[id] <= now)
			g_lsabInvisEnd[id] = 0.0;
		if (g_lsabMarkEnd[id] > 0.0 && g_lsabMarkEnd[id] <= now)
			g_lsabMarkEnd[id] = 0.0;
		if (tick)
		{
			for (new k = 0; k < 3; k++)
			{
				if (g_lsabDotEnd[id][k] <= 0.0)
					continue;
				if (g_lsabDotEnd[id][k] <= now)
				{
					g_lsabDotEnd[id][k] = 0.0;
					continue;
				}
				if (k == 2)
				{
					/* (a class's own health, when it has more than 100) */
					new Float:most;
					pev(id, pev_max_health, most);
					lsab_heal(id, g_lsabDotRate[id][k] * 0.5, floatmax(most, 100.0));
				}
				else
					lsab_deal(id, g_lsabDotBy[id][k], g_lsabDotRate[id][k] * 0.5, k == 0 ? DMG_BURN : DMG_POISON, k);
				if (!is_user_alive(id))
					break;
			}
			if (is_user_alive(id))
				lsab_aura_tick(id, now);
		}
		if (!is_user_alive(id))
			continue;
		/* the grapple reels its player in, the rope drawn each fifth of a second */
		if (g_lsabHookEnd[id] > now)
		{
			new Float:o[3];
			pev(id, pev_origin, o);
			if (get_distance_f(o, g_lsabHookAt[id]) < 40.0)
				g_lsabHookEnd[id] = 0.0;
			else
			{
				lsab_pull_to(id, g_lsabHookAt[id], g_lsabHookSpeed[id]);
				if (now >= g_lsabHookDraw[id] && g_lsabBeamSpr)
				{
					g_lsabHookDraw[id] = now + 0.2;
#if defined _ls_fx_included
					if (lsfx_room("Beam", 1, id))
#endif
					{
						new gun = id;
#if defined _ls_fx_included
						gun = max(lsfx_gun(id), id);
#endif
						message_begin(MSG_BROADCAST, SVC_TEMPENTITY);
						write_byte(TE_BEAMENTPOINT);
						write_short(gun);
						engfunc(EngFunc_WriteCoord, g_lsabHookAt[id][0]);
						engfunc(EngFunc_WriteCoord, g_lsabHookAt[id][1]);
						engfunc(EngFunc_WriteCoord, g_lsabHookAt[id][2]);
						write_short(g_lsabBeamSpr);
						write_byte(0);
						write_byte(0);
						write_byte(2);
						write_byte(8);
						write_byte(0);
						write_byte(200);
						write_byte(200);
						write_byte(200);
						write_byte(160);
						write_byte(0);
						message_end();
					}
				}
			}
		}
		if (g_lsabJetEnd[id] > now)
		{
			new Float:v[3];
			pev(id, pev_velocity, v);
			v[2] = floatmax(v[2], 0.0) + g_lsabJetForce[id] * 0.05;
			v[2] = floatmin(v[2], g_lsabJetForce[id]);
			set_pev(id, pev_velocity, v);
		}
	}
	/* ten times a second: looks that ended, and ones something else changed */
	if (now >= g_lsabGlowNext && g_lsabFwWho >= 0)
	{
		g_lsabGlowNext = now + 0.1;
		if (lsab_draws())
			for (new id = 1; id <= MaxClients; id++)
				lsab_glow(id);
	}
}

/* ---- powers: one timed effect on a player by its kind (Game Mode Studio's Apply Power, Clear Powers
   and Has Power, through gm_classes' and gm_customweapons' api_power_*) ---- */

/* strength 0: the kind's usual. slow, speed, gravity: times; burn, poison, heal: a second; shield: the
   part it stops (0-1); power: damage times; invisible: 1 unseen to 255 seen; jetpack, knockback: how
   hard; double_jump: extra jumps; wall_climb: speed. 1 when it took */
stock lsab_give(id, by, kind, Float:time, Float:str)
{
	if (!(1 <= id <= MaxClients) || !is_user_alive(id))
		return 0;
	time = floatclamp(time, 0.1, 600.0);
	new bool:usual = !(str > 0.0);
	switch (kind)
	{
		case LSAB_FREEZE: return lsab_freeze(id, time);
		case LSAB_SLOW: return lsab_slow(id, time, usual ? 0.5 : str);
		case LSAB_BURN: return lsab_dot(id, by, 0, usual ? 6.0 : str, time);
		case LSAB_POISON: return lsab_dot(id, by, 1, usual ? 6.0 : str, time);
		case LSAB_HEAL: return lsab_dot(id, by, 2, usual ? 10.0 : str, time);
		case LSAB_MARK: return lsab_mark(id, time, (255 << 16) | (60 << 8) | 60);
		case LSAB_SPEED: return lsab_speedup(id, usual ? 1.4 : str, time);
		case LSAB_GRAVITY: return lsab_gravity(id, usual ? 0.4 : str, time);
		case LSAB_SHIELD: return lsab_shield(id, time, usual ? 0.6 : str, 0);
		case LSAB_POWER: return lsab_power(id, usual ? 2.0 : str, time);
		case LSAB_INVISIBLE: return lsab_invisible(id, time, usual ? 20 : floatround(floatmin(str, 255.0)));
		case LSAB_DOUBLEJUMP: return lsab_double_jump(id, usual ? 1 : floatround(floatmin(str, 5.0)), 268.0, time);
		case LSAB_WALLCLIMB: return lsab_wall_climb(id, usual ? 200.0 : str, time);
		case LSAB_JETPACK: return lsab_jetpack(id, usual ? 380.0 : str, time);
		case LSAB_KNOCKBACK:
		{
			/* (away from whoever did it; nobody: straight up) */
			new Float:from[3], Float:force = usual ? 400.0 : floatmin(str, 3000.0);
			pev(id, pev_origin, from);
			if (by != id && 1 <= by <= MaxClients && is_user_connected(by))
				pev(by, pev_origin, from);
			else
				from[2] -= 32.0;
			return lsab_push(id, from, force, force * 0.4);
		}
	}
	return 0;
}

/* is one running? (the kind's end time against now) */
stock bool:lsab_on(id, kind)
{
	if (!(1 <= id <= MaxClients) || !is_user_alive(id))
		return false;
	new Float:end;
	switch (kind)
	{
		case LSAB_FREEZE: end = g_lsabFreeze[id];
		case LSAB_SLOW: end = g_lsabSlow[id];
		case LSAB_BURN: end = g_lsabDotEnd[id][0];
		case LSAB_POISON: end = g_lsabDotEnd[id][1];
		case LSAB_HEAL: end = g_lsabDotEnd[id][2];
		case LSAB_MARK: end = g_lsabMarkEnd[id];
		case LSAB_DOUBLEJUMP: end = g_lsabDjEnd[id];
		case LSAB_WALLCLIMB: end = g_lsabWallEnd[id];
		case LSAB_JETPACK: end = g_lsabJetEnd[id];
		default: return lsab_left(id, kind) > 0.0;
	}
	return end > get_gametime();
}

/* ends one kind (LSAB_NONE: all of them). One that lasts till death, a class's own, stays */
stock lsab_end(id, kind)
{
	if (!(1 <= id <= MaxClients) || !is_user_alive(id))
		return 0;
	new bool:all = kind == LSAB_NONE, n = 0;
	for (new k = 1; k < LSAB_KINDS; k++)
	{
		if ((!all && k != kind) || !lsab_on(id, k))
			continue;
		n++;
		switch (k)
		{
			case LSAB_FREEZE: g_lsabFreeze[id] = 0.0;
			case LSAB_SLOW: g_lsabSlow[id] = 0.0;
			case LSAB_BURN: g_lsabDotEnd[id][0] = 0.0;
			case LSAB_POISON: g_lsabDotEnd[id][1] = 0.0;
			case LSAB_HEAL: g_lsabDotEnd[id][2] = 0.0;
			case LSAB_MARK: g_lsabMarkEnd[id] = 0.0;
			case LSAB_SPEED: g_lsabFastEnd[id] = 0.0;
			case LSAB_SHIELD: g_lsabShieldEnd[id] = 0.0;
			case LSAB_POWER: g_lsabPowerEnd[id] = 0.0;
			case LSAB_INVISIBLE: g_lsabInvisEnd[id] = 0.0;
			case LSAB_JETPACK: g_lsabJetEnd[id] = 0.0;
			case LSAB_GRAVITY:
			{
				g_lsabGravEnd[id] = 0.0;
				set_pev(id, pev_gravity, g_lsabGravWas[id] > 0.0 ? g_lsabGravWas[id] : 1.0);
			}
			case LSAB_DOUBLEJUMP:
			{
				if (g_lsabDjEnd[id] == LSAB_TILL_RESET)
					n--;
				else
					g_lsabDjEnd[id] = 0.0;
			}
			case LSAB_WALLCLIMB:
			{
				if (g_lsabWallEnd[id] == LSAB_TILL_RESET)
					n--;
				else
					g_lsabWallEnd[id] = 0.0;
			}
		}
	}
	if (n)
	{
		lsab_relook(id);
		ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, id);
	}
	return n;
}
