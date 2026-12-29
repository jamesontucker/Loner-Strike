/*
 * gm_lswzp.sma - Weapon Studio's custom weapons as Zombie Plague extra items (docs/WEAPONS.md).
 *
 * In the Zombie Plague (4.x), Zombie Plague Advanced and Zombie Escape (ZP 5.0 based) modes, every
 * custom weapon the mode offers (gm_customweapons, <mode>.weapons.ini) shows in ZP's extra items
 * menu for humans, priced in ammo packs (lsw_zp_cost_div: dollars per pack), and is given by
 * gm_customweapons when bought. Which ZP runs is told by its natives.
 * Loads anywhere: without ZP or gm_customweapons it does nothing.
 */

#include <amxmodx>

#pragma semicolon 1

/* ZP 4.x */
native zp_register_extra_item(const name[], cost, teams);
native zp_get_user_zombie(id);
#define ZP_TEAM_HUMAN (1<<1)
/* ZP 5.0 */
native zp_items_register(const name[], cost);
native zp_core_is_zombie(id);
#define ZP_ITEM_AVAILABLE 0
#define ZP_ITEM_DONT_SHOW 2

/* gm_customweapons' MAX_W */
#define MAX_W 128

new g_item[MAX_W];       /* ZP's item id of each of our weapons (-1: not registered) */
new g_name[MAX_W][32];
new g_n;
new g_zp;                 /* 4: ZP 4.x, 5: ZP 5.0, 0: none */
new g_cDiv;
new bool:g_no4, bool:g_no5;    /* that ZP's natives weren't there at load */

public plugin_natives()
	set_native_filter("native_filter");

/* (ZP's natives missing: noted, and this plugin loads anyway) */
public native_filter(const name[], index, trap)
{
	if (trap || !equal(name, "zp_", 3))
		return PLUGIN_CONTINUE;
	if (equal(name, "zp_register_extra_item"))
		g_no4 = true;
	else if (equal(name, "zp_items_register"))
		g_no5 = true;
	return PLUGIN_HANDLED;
}

public plugin_init()
{
	register_plugin("Loner-Strike Weapons for ZP", "0.1", "Loner-Strike");
	g_cDiv = register_cvar("lsw_zp_cost_div", "150");
	/* (by its natives: the cvars of the ZP played before stay for as long as the server runs) */
	g_zp = !g_no5 ? 5 : (!g_no4 ? 4 : 0);
	for (new i = 0; i < MAX_W; i++)
		g_item[i] = -1;
	if (!g_zp || callfunc_begin("api_count", "gm_customweapons.amxx") != 1)
		return;
	g_n = min(callfunc_end(), MAX_W);
	for (new w = 0; w < g_n; w++)
	{
		new name[32], disp[48], info[5];
		if (callfunc_begin("api_weapon", "gm_customweapons.amxx") != 1)
			break;
		callfunc_push_int(w);
		callfunc_push_array(name, sizeof name, true);
		callfunc_push_array(disp, sizeof disp, true);
		callfunc_push_array(info, sizeof info, true);
		if (!callfunc_end() || !info[0])
			continue;
		copy(g_name[w], charsmax(g_name[]), name);
		new cost = max(1, info[1] / max(get_pcvar_num(g_cDiv), 1));
		g_item[w] = g_zp == 5 ? zp_items_register(disp, cost) : zp_register_extra_item(disp, cost, ZP_TEAM_HUMAN);
	}
}

stock ours(itemid)
{
	for (new w = 0; w < g_n; w++)
		if (g_item[w] >= 0 && g_item[w] == itemid)
			return w;
	return -1;
}

stock give(id, w)
{
	if (callfunc_begin("api_give", "gm_customweapons.amxx") != 1)
		return 0;
	callfunc_push_int(id);
	callfunc_push_str(g_name[w], false);
	return callfunc_end() > 0;
}

/* ZP 4.x */
public zp_extra_item_selected(id, itemid)
{
	new w = ours(itemid);
	if (w >= 0)
		give(id, w);
	return PLUGIN_CONTINUE;
}

/* ZP 5.0: humans only */
public zp_fw_items_select_pre(id, itemid, ignorecost)
{
	if (ours(itemid) < 0)
		return ZP_ITEM_AVAILABLE;
	return zp_core_is_zombie(id) ? ZP_ITEM_DONT_SHOW : ZP_ITEM_AVAILABLE;
}

public zp_fw_items_select_post(id, itemid, ignorecost)
{
	new w = ours(itemid);
	if (w >= 0)
		give(id, w);
}
