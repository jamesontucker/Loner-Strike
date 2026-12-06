/*
 * gm_lsczp.sma - Class Studio's classes in Zombie Plague (docs/CLASSES.md §5).
 *
 * In the Zombie Plague 4.x / ZP Advanced and ZP 5.0 (Zombie Escape) modes, the classes the mode
 * offers (<mode>.classes.ini) with side = zombie are registered as ZP zombie classes: ZP's own
 * class menu offers them, and ZP sets their model, health, speed, gravity and knockback (mapped
 * from the class: speed times the knife's 250 on 4.x, a multiplier on 5.0). When a player turns
 * into one, gm_classes adds the rest: abilities, passive triggers, jump, the HUD line. side =
 * human (and any) classes are ZP 5.0 human classes the same way; on 4.x, which has no human
 * classes, gm_classes gives them at spawn as in any mode and again after an antidote. Nemesis,
 * assassin, survivor and sniper have no class.
 *
 * Which ZP runs is told by which of its natives were there when this plugin loaded (ZP's cvars
 * don't exist yet while precaching, when classes have to be registered): list it after ZP's
 * class plugins, with gm_classes loaded before it. Loads anywhere: without ZP or gm_classes it
 * does nothing. gm_classes asks api_owned(id) whether ZP hands a player's class out.
 */

#include <amxmodx>
#include <ls_classes>

#pragma semicolon 1

/* ZP 4.x / ZP Advanced */
native zp_register_zombie_class(const name[], const info[], const model[], const clawmodel[], hp, speed, Float:gravity, Float:knockback);
native zp_get_user_zombie_class(id);
native zp_get_user_zombie(id);
native zp_get_user_nemesis(id);
native zp_get_user_survivor(id);
/* ZP 5.0 */
native zp_class_zombie_register(const name[], const description[], health, Float:speed, Float:gravity);
native zp_class_zombie_register_model(classid, const model[]);
native zp_class_zombie_register_kb(classid, Float:knockback);
native zp_class_zombie_get_current(id);
native zp_class_human_register(const name[], const description[], health, Float:speed, Float:gravity);
native zp_class_human_register_model(classid, const model[]);
native zp_class_human_get_current(id);
native zp_core_is_zombie(id);
native zp_class_nemesis_get(id);
native zp_class_assassin_get(id);
native zp_class_survivor_get(id);
native zp_class_sniper_get(id);

new Trie:g_missing;        /* ZP natives that weren't there at load */
new g_zp;                  /* 4, 5, or 0: no ZP (or no gm_classes) */
new g_n;
new g_name[LSC_MAX][32];
new g_zId[LSC_MAX];        /* ZP's zombie class id of each of ours (-1: not one) */
new g_hId[LSC_MAX];        /* ZP 5.0's human class id (-1) */

public plugin_natives()
{
	g_missing = TrieCreate();
	set_native_filter("native_filter");
}

/* (ZP's natives missing: noted, and this plugin loads anyway) */
public native_filter(const name[], index, trap)
{
	if (!equal(name, "zp_", 3))
		return PLUGIN_CONTINUE;
	if (!trap)
	{
		TrieSetCell(g_missing, name, 1);
		return PLUGIN_HANDLED;
	}
	return PLUGIN_CONTINUE;
}

stock bool:has(const name[])
	return !TrieKeyExists(g_missing, name);

public plugin_precache()
{
	for (new c = 0; c < LSC_MAX; c++)
	{
		g_zId[c] = -1;
		g_hId[c] = -1;
	}
	if (has("zp_class_zombie_register") && has("zp_core_is_zombie") && has("zp_class_zombie_get_current"))
		g_zp = 5;
	else if (has("zp_register_zombie_class") && has("zp_get_user_zombie") && has("zp_get_user_zombie_class"))
		g_zp = 4;
	if (!g_zp || !lsc_running())
	{
		g_zp = 0;
		return;
	}
	g_n = min(lsc_count(), LSC_MAX);
	new zombies, humans;
	for (new c = 0; c < g_n; c++)
	{
		new model[32], desc[64], nums[6], disp[32];
		if (callfunc_begin("api_zpinfo", LSC_PLUGIN) != 1)
			break;
		callfunc_push_int(c);
		callfunc_push_array(model, sizeof model, true);
		callfunc_push_array(desc, sizeof desc, true);
		callfunc_push_array(nums, sizeof nums, true);
		/* (only the classes this mode offers) */
		if (!callfunc_end() || !nums[5] || !lsc_class(c, g_name[c], disp))
			continue;
		new side = nums[0], hp = nums[1];
		new Float:speed = float(nums[2]) / 1000.0, Float:grav = float(nums[3]) / 1000.0, Float:kb = float(nums[4]) / 1000.0;
		if (side == 2)
		{
			if (g_zp == 5)
			{
				g_zId[c] = zp_class_zombie_register(disp, desc, hp, speed, grav);
				if (g_zId[c] >= 0)
				{
					if (model[0])
						zp_class_zombie_register_model(g_zId[c], model);
					zp_class_zombie_register_kb(g_zId[c], kb);
				}
			}
			else
				g_zId[c] = zp_register_zombie_class(disp, desc, model[0] ? model : "zombie_source", "v_knife_zombie.mdl",
					hp, floatround(250.0 * speed), grav, kb);
			if (g_zId[c] >= 0)
			{
				zombies++;
				log_amx("[lsczp] %s: ZP zombie class %d", g_name[c], g_zId[c]);
			}
			else
				log_amx("[lsczp] ZP refused the zombie class %s (a class of that name already?)", g_name[c]);
		}
		else if (g_zp == 5 && has("zp_class_human_register"))
		{
			g_hId[c] = zp_class_human_register(disp, desc, hp, speed, grav);
			if (g_hId[c] >= 0)
			{
				if (model[0] && has("zp_class_human_register_model"))
					zp_class_human_register_model(g_hId[c], model);
				humans++;
				log_amx("[lsczp] %s: ZP human class %d", g_name[c], g_hId[c]);
			}
			else
				log_amx("[lsczp] ZP refused the human class %s (a class of that name already?)", g_name[c]);
		}
	}
	log_amx("[lsczp] Zombie Plague %s: %d zombie and %d human classes registered", g_zp == 5 ? "5.0" : "4.x", zombies, humans);
}

public plugin_init()
	register_plugin("Loner-Strike Classes for ZP", "0.1", "Loner-Strike");

stock ours_zombie(zid)
{
	for (new c = 0; c < g_n; c++)
		if (g_zId[c] >= 0 && g_zId[c] == zid)
			return c;
	return -1;
}

stock ours_human(hid)
{
	for (new c = 0; c < g_n; c++)
		if (g_hId[c] >= 0 && g_hId[c] == hid)
			return c;
	return -1;
}

stock tell(id, const name[], how)
{
	if (callfunc_begin("api_zp", LSC_PLUGIN) != 1)
		return;
	callfunc_push_int(id);
	callfunc_push_str(name, false);
	callfunc_push_int(how);
	callfunc_end();
}

/* (a ZP 5.0 special class: its own plugin's native, when that plugin runs) */
stock bool:special5(id, bool:zombie)
{
	if (zombie)
		return (has("zp_class_nemesis_get") && zp_class_nemesis_get(id)) || (has("zp_class_assassin_get") && zp_class_assassin_get(id));
	return (has("zp_class_survivor_get") && zp_class_survivor_get(id)) || (has("zp_class_sniper_get") && zp_class_sniper_get(id));
}

/* gm_classes asks: does ZP hand this player's class out? (a zombie; everyone on ZP 5.0) */
public api_owned(id)
{
	if (!g_zp || !is_user_connected(id))
		return 0;
	if (g_zp == 5)
		return 1;
	return zp_get_user_zombie(id) || (has("zp_get_user_survivor") && zp_get_user_survivor(id)) ? 1 : 0;
}

/* ---- ZP 4.x ---- */

public zp_user_infected_post(id, infector, nemesis)
{
	if (g_zp != 4)
		return;
	new c = nemesis ? -1 : ours_zombie(zp_get_user_zombie_class(id));
	tell(id, c >= 0 ? g_name[c] : "", c >= 0 ? 1 : 0);
}

public zp_user_humanized_post(id, survivor)
{
	if (g_zp != 4)
		return;
	tell(id, "", survivor ? 0 : 2);
}

/* ---- ZP 5.0 ---- */

public zp_fw_core_infect_post(id, attacker)
{
	if (g_zp != 5)
		return;
	new c = special5(id, true) ? -1 : ours_zombie(zp_class_zombie_get_current(id));
	tell(id, c >= 0 ? g_name[c] : "", c >= 0 ? 1 : 0);
}

/* (ZP 5.0 cures everyone at spawn too: a human's class comes from here) */
public zp_fw_core_cure_post(id, attacker)
{
	if (g_zp != 5)
		return;
	new c = (special5(id, false) || !has("zp_class_human_get_current")) ? -1 : ours_human(zp_class_human_get_current(id));
	tell(id, c >= 0 ? g_name[c] : "", c >= 0 ? 1 : 0);
}

