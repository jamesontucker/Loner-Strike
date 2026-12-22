// ls_botsay.inc - a bot's chat line that isn't lost (Career's caller: his answers, your spot, his calls)
//
// The game drops a line a player says within 0.66 s of their last one (ReGameDLL Host_Say, m_flLastTalk), and a
// caller often talks several times at a round's start: his spot call for you (gm_scrim), his answer to your
// suggestion or call (gm_tactics), the plan's name, his own chatter. A line sent while he's still too soon waits
// its turn; and a line that didn't get said anyway (the game didn't note it: something of his came first in the
// same moment) is tried again, a few times, never left out without a word in the log. A line put off keeps the
// bot's userid: one that left meanwhile, and whoever took his slot, says nothing.
//
//   ls_bot_say(bot, team, line)   team: say_team, else say
//
// Needs <amxmodx> and <fakemeta> (get_ent_data_float, AMX Mod X 1.9+). Its set_task callback is ls_bot_say_task.

#if defined _ls_botsay_included
	#endinput
#endif
#define _ls_botsay_included

#define LS_BOTSAY_TRIES 8

stock ls_bot_say(bot, bool:team, const line[], tries = 0, userid = 0)
{
	if (!is_user_connected(bot) || !is_user_bot(bot) || (userid && get_user_userid(bot) != userid) || !line[0])
		return
	if (!userid)
		userid = get_user_userid(bot)
	new Float:now = get_gametime()
	new Float:last = get_ent_data_float(bot, "CBasePlayer", "m_flLastTalk")
	// (a time from before the map's clock started again: the game takes it as just now; it's as good as never)
	new Float:wait = last > now ? 0.0 : last + 0.7 - now
	if (wait <= 0.0)
	{
		engclient_cmd(bot, team ? "say_team" : "say", line)
		// (said: the game noted it now)
		if (get_ent_data_float(bot, "CBasePlayer", "m_flLastTalk") == now)
			return
		wait = 0.7
	}
	new name[32]
	get_user_name(bot, name, charsmax(name))
	if (tries >= LS_BOTSAY_TRIES)
	{
		log_amx("[botsay] %s: not said after %d tries: %s", name, tries, line)
		return
	}
	log_amx("[botsay] %s: put off %.2f s (try %d): %s", name, wait, tries + 1, line)
	new data[100]
	data[0] = bot
	data[1] = tries + 1
	data[2] = userid
	data[3] = team ? 1 : 0
	copy(data[4], charsmax(data) - 4, line)
	set_task(floatmax(wait, 0.1), "ls_bot_say_task", 0, data, sizeof data)
}

public ls_bot_say_task(const data[])
{
	ls_bot_say(data[0], data[3] != 0, data[4], data[1], data[2])
}
