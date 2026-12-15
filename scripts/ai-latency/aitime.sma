// aitime: test only (scripts/ai-latency), never shipped. Marks on the server console (qconsole.log with
// -condebug, which aibench.py reads with the wall clock) when a line heard by voice reaches the bots, and the
// first thing each bot does after it: starts towards the person who talked, starts moving from standing,
// jumps or crouches, drops a gun. Load it first in plugins.ini: gm_botchat's gm_botchat_ask handler ends the
// command, so a later plugin wouldn't see it. People on the server are made unhurtable (a stand-in that dies
// can't give orders), and nothing else changes.
//
//   [at] ask <userid> <words>          the line reached the bots (gm_extras ran gm_botchat_ask)
//   [at] took <bot> <ms>               the brain took an order (it marks the time in the bot's fuser4, as
//                                      gm_botchat's own check reads it): the bot starts on it
//   [at] act <kind> <bot> <ms>         kind: toward, move, jump, duck, drop; ms after the ask

#include <amxmodx>
#include <fakemeta>
#include <fun>

#define WATCH 6.0

new Float:g_AskAt, g_Asker, bool:g_Was[33][5], bool:g_Done[33][5], Float:g_Last, Float:g_Took[33]
new const KIND[][] = { "toward", "move", "jump", "duck", "drop" }

public plugin_init()
{
	register_plugin("aitime (test)", "1.0", "Loner-Strike")
	register_srvcmd("gm_botchat_ask", "on_ask")
	register_forward(FM_StartFrame, "on_frame", 1)
	register_event("ResetHUD", "on_spawn", "be")
}

public on_spawn(id)
{
	if (!is_user_bot(id))
	{
		server_print("[at] spawn %d team=%d", id, get_user_team(id))
		set_task(0.3, "task_god", id)
	}
}

public task_god(id)
{
	if (is_user_alive(id))
		set_user_godmode(id, 1)
}

public on_ask()
{
	new uid[12], text[160]
	read_argv(1, uid, charsmax(uid))
	read_argv(2, text, charsmax(text))
	server_print("[at] ask %s %s", uid, text)
	g_Asker = find_player("k", str_to_num(uid))
	new n[2][2]
	for (new b = 1; b <= MaxClients; b++)
		if (is_user_connected(b) && is_user_bot(b) && (get_user_team(b) == 1 || get_user_team(b) == 2))
			n[get_user_team(b) - 1][is_user_alive(b) ? 1 : 0]++
	server_print("[at] teams t=%d+%d dead ct=%d+%d dead asker team=%d alive=%d", n[0][1], n[0][0], n[1][1], n[1][0], g_Asker ? get_user_team(g_Asker) : -1, g_Asker ? is_user_alive(g_Asker) : -1)
	g_AskAt = get_gametime()
	for (new b = 1; b <= MaxClients; b++)
	{
		for (new k = 0; k < sizeof KIND; k++)
		{
			g_Was[b][k] = is_user_alive(b) && state_of(b, k)
			g_Done[b][k] = false
		}
		g_Took[b] = 0.0
		if (is_user_connected(b))
			pev(b, pev_fuser4, g_Took[b])
	}
	return PLUGIN_CONTINUE
}

bool:state_of(b, k)
{
	new Float:v[3]
	pev(b, pev_velocity, v)
	new Float:speed = floatsqroot(v[0] * v[0] + v[1] * v[1])
	switch (k)
	{
		case 0:
		{
			if (!g_Asker || !is_user_connected(g_Asker) || speed < 80.0)
				return false
			new Float:me[3], Float:to[3]
			pev(b, pev_origin, me)
			pev(g_Asker, pev_origin, to)
			new Float:dx = to[0] - me[0], Float:dy = to[1] - me[1], Float:d = floatsqroot(dx * dx + dy * dy)
			return d > 1.0 && (dx * v[0] + dy * v[1]) / (d * speed) > 0.8
		}
		case 1: return speed > 60.0
		case 2: return (pev(b, pev_button) & IN_JUMP) != 0
		case 3: return (pev(b, pev_button) & IN_DUCK) != 0
	}
	return false
}

public on_frame()
{
	if (g_AskAt <= 0.0)
		return
	new Float:now = get_gametime()
	if (now - g_AskAt > WATCH)
	{
		g_AskAt = 0.0
		return
	}
	if (now - g_Last < 0.005)
		return
	g_Last = now
	for (new b = 1; b <= MaxClients; b++)
	{
		if (!is_user_connected(b) || !is_user_bot(b) || !is_user_alive(b))
			continue
		new Float:took
		pev(b, pev_fuser4, took)
		if (took > g_Took[b] && took >= g_AskAt - 0.05)
		{
			g_Took[b] = took
			server_print("[at] took %d %d", b, floatround((now - g_AskAt) * 1000.0))
		}
		for (new k = 0; k < 4; k++)
		{
			if (g_Done[b][k])
				continue
			new bool:s = state_of(b, k)
			if (s && !g_Was[b][k])
			{
				g_Done[b][k] = true
				server_print("[at] act %s %d %d", KIND[k], b, floatround((now - g_AskAt) * 1000.0))
			}
			else if (!s)
				g_Was[b][k] = false
		}
	}
}

public client_command(id)
{
	new c[16]
	read_argv(0, c, charsmax(c))
	// (a person's commands, for the run's log: whether the stand-in joined)
	if (!is_user_bot(id) && (equal(c, "jointeam") || equal(c, "joinclass") || equal(c, "menuselect")))
	{
		new a[8]
		read_argv(1, a, charsmax(a))
		server_print("[at] cmd %d %s %s team=%d alive=%d", id, c, a, get_user_team(id), is_user_alive(id))
	}
	if (g_AskAt <= 0.0 || !is_user_bot(id) || g_Done[id][4])
		return PLUGIN_CONTINUE
	if (equal(c, "drop"))
	{
		g_Done[id][4] = true
		server_print("[at] act drop %d %d", id, floatround((get_gametime() - g_AskAt) * 1000.0))
	}
	return PLUGIN_CONTINUE
}
