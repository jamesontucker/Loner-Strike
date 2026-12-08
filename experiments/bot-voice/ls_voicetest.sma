// ls_voicetest: TEST ONLY (in no pack). A bot says a ready-made clip on the game's voice chat.
//
//   ls_say_voice <bot> <clip>   bot: part of its name, #userid, or "any" (one someone can hear)
//                               clip: a file in addons/amxmodx/data/ls_voicetest/, without .lsv
//   ls_say_stop                 stops everyone
//   ls_voice_any 1              everyone hears it, whatever the teams (0: the game's own rules)
//   ls_voice_debug 1            (benches with no people) also "sends" to bots and HLTV
//
// Clips are made by encoder/ (Steam's Opus voice packets). Each packet goes out as svc_voicedata
// with the bot's slot as the talker: what the engine sends for a player who talks.

#include <amxmodx>
#include <fakemeta>

#define SVC_VOICEDATA 53
#define MAX_PACKET 400    // (the engine's message buffer is 512 bytes; overflowing it ends the server)
#define MAX_TALKERS 2
#define LEAD 0.12         // sent this early, so a slow frame doesn't make a gap
#define PER_FRAME 3       // at most this many packets a frame, when catching up

new g_Dir[128], g_pAny, g_pDebug, g_pVoice
new bool:g_Hears[33][33]                     // [listener][talker], as the game last set it
new g_File[33], g_Left[33], g_Sent[33], g_Count[33]
new Float:g_Start[33], Float:g_Step[33], g_Reach[33]
new g_Buf[MAX_PACKET], g_Late

public plugin_init()
{
	register_plugin("LS voice test", "0.1", "Loner-Strike")
	register_srvcmd("ls_say_voice", "cmd_say")
	register_srvcmd("ls_say_stop", "cmd_stop")
	g_pAny = register_cvar("ls_voice_any", "0")
	g_pDebug = register_cvar("ls_voice_debug", "0")
	g_pVoice = get_cvar_pointer("sv_voiceenable")
	register_forward(FM_Voice_SetClientListening, "fw_listen", 0)
	register_forward(FM_StartFrame, "fw_frame", 0)
	get_localinfo("amxx_datadir", g_Dir, charsmax(g_Dir))
	add(g_Dir, charsmax(g_Dir), "/ls_voicetest")
}

public plugin_end()
	cmd_stop()

public client_putinserver(id)
	forget(id)

public client_disconnected(id)
{
	stop(id)
	forget(id)
}

forget(id)
{
	for (new i = 1; i <= 32; i++)
		g_Hears[id][i] = g_Hears[i][id] = false
}

// the game works out who hears whom (teams, the dead, mutes) several times a second
public fw_listen(listener, talker, bool:on)
{
	if (1 <= listener <= 32 && 1 <= talker <= 32)
		g_Hears[listener][talker] = on
	return FMRES_IGNORED
}

bool:hears(id, bot)
{
	if (!is_user_connected(id) || id == bot)
		return false
	if ((is_user_bot(id) || is_user_hltv(id)) && !get_pcvar_num(g_pDebug))
		return false
	if (g_pVoice && !get_pcvar_num(g_pVoice))
		return false
	if (get_pcvar_num(g_pAny) || (get_pcvar_num(g_pDebug) && is_user_hltv(id)))
		return true
	// (the game's own engine answers GetClientListening wrongly; ours on servers doesn't, and it
	// also knows what other plugins set)
	if (is_dedicated_server())
		return engfunc(EngFunc_GetClientListening, id, bot) != 0
	return g_Hears[id][bot]
}

listeners(bot)
{
	new n
	for (new i = 1; i <= MaxClients; i++)
		n += hears(i, bot) ? 1 : 0
	return n
}

public cmd_say()
{
	new who[32], clip[32]
	read_argv(1, who, charsmax(who))
	read_argv(2, clip, charsmax(clip))
	if (!clip[0])
	{
		server_print("[voice] ls_say_voice <bot|any> <clip>")
		return PLUGIN_HANDLED
	}
	for (new i; clip[i]; i++)
	{
		if (!isalnum(clip[i]) && clip[i] != '_')
		{
			server_print("[voice] clip names are letters, digits and _")
			return PLUGIN_HANDLED
		}
	}
	if (g_pVoice && !get_pcvar_num(g_pVoice))
	{
		server_print("[voice] sv_voiceenable is 0: voice chat is off")
		return PLUGIN_HANDLED
	}
	new bot
	if (equali(who, "any"))
	{
		for (new i = 1; i <= MaxClients; i++)
		{
			if (is_user_connected(i) && is_user_bot(i) && !g_File[i] && listeners(i) && (!bot || (is_user_alive(i) && !is_user_alive(bot))))
				bot = i
		}
		if (!bot)
		{
			server_print("[voice] no bot anyone here can hear right now (the game's rules: your own team). Join a team, or ls_voice_any 1")
			return PLUGIN_HANDLED
		}
	}
	else
		bot = who[0] == '#' ? find_player("k", str_to_num(who[1])) : find_player("bl", who)
	if (!bot || !is_user_bot(bot))
	{
		server_print("[voice] no bot called '%s'", who)
		return PLUGIN_HANDLED
	}
	new talking
	for (new i = 1; i <= MaxClients; i++)
		talking += g_File[i] ? 1 : 0
	if (g_File[bot] || talking >= MAX_TALKERS)
	{
		server_print("[voice] %s", g_File[bot] ? "that bot is already talking" : "two bots are already talking")
		return PLUGIN_HANDLED
	}

	new path[192], head[4], count, ms
	formatex(path, charsmax(path), "%s/%s.lsv", g_Dir, clip)
	new f = fopen(path, "rb")
	if (!f)
	{
		server_print("[voice] no clip %s", path)
		return PLUGIN_HANDLED
	}
	if (fread_blocks(f, head, 4, BLOCK_BYTE) != 4 || head[0] != 'L' || head[1] != 'S' || head[2] != 'V' || head[3] != '1'
		|| !fread(f, count, BLOCK_SHORT) || !fread(f, ms, BLOCK_SHORT) || !(1 <= count <= 1000) || !(20 <= ms <= 200))
	{
		fclose(f)
		server_print("[voice] %s isn't a clip", path)
		return PLUGIN_HANDLED
	}
	g_File[bot] = f
	g_Left[bot] = g_Count[bot] = count
	g_Sent[bot] = 0
	g_Reach[bot] = 0
	g_Start[bot] = get_gametime()
	g_Step[bot] = ms / 1000.0
	new name[32]
	get_user_name(bot, name, charsmax(name))
	server_print("[voice] %s says '%s' (%.1f s), heard by %d", name, clip, count * g_Step[bot], listeners(bot))
	return PLUGIN_HANDLED
}

public cmd_stop()
{
	for (new i = 1; i <= 32; i++)
		stop(i)
	return PLUGIN_HANDLED
}

stop(bot)
{
	if (g_File[bot])
		fclose(g_File[bot])
	g_File[bot] = 0
}

public fw_frame()
{
	static Float:now, n
	now = get_gametime()
	for (new bot = 1; bot <= MaxClients; bot++)
	{
		n = 0
		while (g_File[bot] && n < PER_FRAME && now >= g_Start[bot] + g_Sent[bot] * g_Step[bot] - LEAD)
		{
			if (now > g_Start[bot] + g_Sent[bot] * g_Step[bot] + 0.1)
				g_Late++
			if (!packet(bot))
				break
			n++
		}
	}
	return FMRES_IGNORED
}

// the bot's next packet, to everyone who hears it; false when it's done talking
bool:packet(bot)
{
	new len
	if (!is_user_connected(bot) || !fread(g_File[bot], len, BLOCK_SHORT) || !(12 <= len <= MAX_PACKET)
		|| fread_blocks(g_File[bot], g_Buf, len, BLOCK_BYTE) != len)
	{
		server_print("[voice] stopped early, %d of %d packets", g_Sent[bot], g_Count[bot])
		stop(bot)
		return false
	}
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!hears(id, bot))
			continue
		message_begin(MSG_ONE_UNRELIABLE, SVC_VOICEDATA, _, id)
		write_byte(bot - 1)
		write_short(len)
		for (new i; i < len; i++)
			write_byte(g_Buf[i] & 0xFF)
		message_end()
		g_Reach[bot]++
	}
	g_Sent[bot]++
	if (--g_Left[bot] <= 0)
	{
		server_print("[voice] done: %d packets, %d sent, %.2f s, %d late so far", g_Sent[bot], g_Reach[bot], get_gametime() - g_Start[bot], g_Late)
		stop(bot)
		return false
	}
	return true
}
