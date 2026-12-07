/*
 * ls_classes.inc - Loner-Strike's player classes (Class Studio; docs/CLASSES.md), from any plugin.
 *
 * gm_classes.amxx reads addons/amxmodx/configs/gamemodes/classes.ini (the classes) and
 * <mode>.classes.ini (which ones a mode offers and how players get one). There are no natives:
 * everything goes through callfunc into gm_classes.amxx, so a plugin using this loads (and its
 * stocks return -1 / 0) where gm_classes isn't running.
 *
 * Classes are numbered 0 .. lsc_count() - 1 for this map. Ability slots are 1 .. LSC_SLOTS.
 *
 * Forwards (define the public in your plugin to hear them):
 *
 *   public lsc_on_chosen(id, c)          a class was applied to a player (spawn, pick, lsc_set)
 *   public lsc_on_ability(id, c, slot)   a player used an ability (slot 1-16), after it ran
 *
 * Public functions of gm_classes.amxx (callfunc), wrapped by the stocks below:
 *   api_count()                          how many classes
 *   api_class(i, name[32], disp[32])     a class's name (ini section) and shown name; 0 if none
 *   api_offered(i)                       1 when this mode offers it
 *   api_find(const name[])               its number, or -1
 *   api_get(id)                          a player's class (-1 none)
 *   api_set(id, const name[])            sets it now ("" clears); 1 done
 *   api_use(id, slot)                    uses an ability as if its key were pressed; 1 it ran
 *   api_reset_cd(id, slot)               its cooldown over now (slot 0: all of them)
 *   api_ready(id, slot)                  tenths of a second until it's ready (0 ready, -1 none or no uses left)
 *   Float:api_knockback(id)              how hard pushes move them (the class's knockback, 1.0 without one)
 *   api_in(id, const list[])             1 when their class is one of list (names, space-separated)
 *   api_menu(id, const only[])           the pick menu as a class changer opens it: only those
 *                                        classes ("" the mode's offer), applied at once
 *   api_open(id)                         the pick menu as /class opens it; 1 it opened
 *   api_suspend(id, on)                  the class off (1) / back (0): no abilities, stock stats
 *   api_equip(id)                        the class's weapons and armor again (after a mode's own equip)
 *   api_giving(id)                       1 while it's handing them the class's weapons
 *   api_zpinfo(i, model[32], desc[64], nums[6]), api_zp(id, const name[], how): gm_lsczp's
 */

#if defined _ls_classes_included
	#endinput
#endif
#define _ls_classes_included

#define LSC_PLUGIN  "gm_classes.amxx"
#define LSC_MAX     32
#define LSC_SLOTS   16

/* the key an ability is on (menu: the ability menu) */
enum { LSC_KEY_FLASHLIGHT = 0, LSC_KEY_NIGHTVISION, LSC_KEY_SPRAY, LSC_KEY_USE_HOLD, LSC_KEY_JUMP_AIR, LSC_KEY_PASSIVE, LSC_KEY_MENU, LSC_KEYS };
stock const LSC_KEY_WORDS[LSC_KEYS][] = { "flashlight", "nightvision", "spray", "use_hold", "jump_air", "passive", "menu" };

/* how bots use an ability */
enum { LSC_BOT_FIGHT = 0, LSC_BOT_ESCAPE, LSC_BOT_MOVE, LSC_BOT_HEAL, LSC_BOT_SUPPORT, LSC_BOT_NEVER, LSC_BOTS };
stock const LSC_BOT_WORDS[LSC_BOTS][] = { "fight", "escape", "move", "heal", "support", "never" };

/* a bot's taste in classes */
enum { LSC_TASTE_ASSAULT = 0, LSC_TASTE_SUPPORT, LSC_TASTE_SNIPER, LSC_TASTE_SCOUT, LSC_TASTE_TANK, LSC_TASTE_STEALTH, LSC_TASTES };
stock const LSC_TASTE_WORDS[LSC_TASTES][] = { "assault", "support", "sniper", "scout", "tank", "stealth" };

/* passive triggers (on_<word>, fx_<word>) */
enum { LSC_TR_SPAWN = 0, LSC_TR_KILL, LSC_TR_HURT, LSC_TR_HIT, LSC_TR_LOW, LSC_TR_DEATH, LSC_TR_TIMER, LSC_TRIGGERS };
stock const LSC_TR_WORDS[LSC_TRIGGERS][] = { "spawn", "kill", "hurt", "hit", "low_health", "death", "timer" };

stock bool:lsc_running()
	return is_plugin_loaded(LSC_PLUGIN, true) != -1;

stock lsc_count()
{
	if (callfunc_begin("api_count", LSC_PLUGIN) != 1)
		return 0;
	return callfunc_end();
}

stock lsc_class(c, name[32], disp[32])
{
	if (callfunc_begin("api_class", LSC_PLUGIN) != 1)
		return 0;
	callfunc_push_int(c);
	callfunc_push_array(name, 32, true);
	callfunc_push_array(disp, 32, true);
	return callfunc_end();
}

stock lsc_find(const name[])
{
	if (callfunc_begin("api_find", LSC_PLUGIN) != 1)
		return -1;
	callfunc_push_str(name, false);
	return callfunc_end();
}

stock lsc_offered(c)
{
	if (callfunc_begin("api_offered", LSC_PLUGIN) != 1)
		return 0;
	callfunc_push_int(c);
	return callfunc_end();
}

stock lsc_get(id)
{
	if (callfunc_begin("api_get", LSC_PLUGIN) != 1)
		return -1;
	callfunc_push_int(id);
	return callfunc_end();
}

stock lsc_set(id, const name[])
{
	if (callfunc_begin("api_set", LSC_PLUGIN) != 1)
		return 0;
	callfunc_push_int(id);
	callfunc_push_str(name, false);
	return callfunc_end();
}

stock lsc_use(id, slot)
{
	if (callfunc_begin("api_use", LSC_PLUGIN) != 1)
		return 0;
	callfunc_push_int(id);
	callfunc_push_int(slot);
	return callfunc_end();
}

stock lsc_reset_cd(id, slot = 0)
{
	if (callfunc_begin("api_reset_cd", LSC_PLUGIN) != 1)
		return 0;
	callfunc_push_int(id);
	callfunc_push_int(slot);
	return callfunc_end();
}

stock lsc_ready(id, slot)
{
	if (callfunc_begin("api_ready", LSC_PLUGIN) != 1)
		return -1;
	callfunc_push_int(id);
	callfunc_push_int(slot);
	return callfunc_end();
}

stock lsc_in(id, const list[])
{
	if (callfunc_begin("api_in", LSC_PLUGIN) != 1)
		return 0;
	callfunc_push_int(id);
	callfunc_push_str(list, false);
	return callfunc_end();
}

stock lsc_menu(id, const only[] = "")
{
	if (callfunc_begin("api_menu", LSC_PLUGIN) != 1)
		return 0;
	callfunc_push_int(id);
	callfunc_push_str(only, false);
	return callfunc_end();
}

stock lsc_suspend(id, on)
{
	if (callfunc_begin("api_suspend", LSC_PLUGIN) != 1)
		return 0;
	callfunc_push_int(id);
	callfunc_push_int(on);
	return callfunc_end();
}

stock lsc_equip(id)
{
	if (callfunc_begin("api_equip", LSC_PLUGIN) != 1)
		return 0;
	callfunc_push_int(id);
	return callfunc_end();
}

stock lsc_giving(id)
{
	if (callfunc_begin("api_giving", LSC_PLUGIN) != 1)
		return 0;
	callfunc_push_int(id);
	return callfunc_end();
}
