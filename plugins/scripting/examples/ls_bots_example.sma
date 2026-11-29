/*
	ls_bots_example - the bot API in a few lines (docs/BOT-API.md).

	  say /bossfight   the nearest bot hunts you for 30 seconds, nobody else
	  say /calm        every bot leaves you alone for 20 seconds
	  say /zombie      you're a zombie to the bots (say it again: human)
	  say /bot         what the bot you're looking at is doing

	Loads and does nothing where Loner-Strike's bots aren't running.
*/

#include <amxmodx>
#include <fakemeta>
#include <ls_bots>

public plugin_init()
{
	register_plugin("Bot API Example", "1.0", "Loner-Strike")
	register_clcmd("say /bossfight", "cmd_boss")
	register_clcmd("say /calm", "cmd_calm")
	register_clcmd("say /zombie", "cmd_zombie")
	register_clcmd("say /bot", "cmd_bot")
}

public cmd_boss(id)
{
	if (!lsbot_api_version())
		return PLUGIN_CONTINUE
	new bot = nearest_bot(id)
	if (bot)
		lsbot_set_enemy(bot, id, 30.0, LSB_ENEMY_ONLY | LSB_ENEMY_HUNT)
	return PLUGIN_CONTINUE
}

public cmd_calm(id)
{
	for (new bot = 1; bot <= MaxClients; bot++)
		if (lsbot_is_ours(bot))
			lsbot_ignore(bot, id, 20.0)
	return PLUGIN_CONTINUE
}

public cmd_zombie(id)
{
	lsbot_set_zombie(id, !lsbot_is_zombie(id))
	return PLUGIN_CONTINUE
}

public cmd_bot(id)
{
	new bot, body
	get_user_aiming(id, bot, body)
	if (!lsbot_is_ours(bot))
		return PLUGIN_CONTINUE
	new state_name[32], task, persona[64], Float:goal[3]
	lsbot_get_state(bot, state_name, charsmax(state_name), task)
	lsbot_persona(bot, persona, charsmax(persona))
	if (lsbot_get_goal(bot, goal))
		client_print(id, print_chat, "%s: %s, task %d, heading to %.0f %.0f %.0f", persona, state_name, task, goal[0], goal[1], goal[2])
	else
		client_print(id, print_chat, "%s: %s, task %d, enemy %d", persona, state_name, task, lsbot_get_enemy(bot))
	return PLUGIN_CONTINUE
}

// The forwards: define the ones you want
public lsbot_on_spotted(bot, enemy)
{
	if (lsbot_is_zombie(enemy) && !lsbot_is_zombie(bot))
		lsbot_force_fire(bot, 0.5)
}

public lsbot_on_died(bot, killer)
{
	if (killer && !is_user_bot(killer))
		client_print(killer, print_center, "You got a bot")
}

nearest_bot(id)
{
	new Float:me[3], Float:at[3], best = 0, Float:bestDist = 999999.0
	pev(id, pev_origin, me)
	for (new bot = 1; bot <= MaxClients; bot++)
	{
		if (!lsbot_is_ours(bot) || !is_user_alive(bot) || get_user_team(bot) == get_user_team(id))
			continue
		pev(bot, pev_origin, at)
		new Float:d = get_distance_f(me, at)
		if (d < bestDist)
		{
			bestDist = d
			best = bot
		}
	}
	return best
}
