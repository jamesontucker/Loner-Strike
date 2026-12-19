/* A MOTD window, sent as it is: never opened as a file.
 *
 * AMXX's show_motd(id, body, title) first asks the engine to open a file named by the body when
 * it is shorter than 128 characters (LOAD_FILE_FOR_ME). A link ("http://127.0.0.1:8027/...") or a
 * short text with a ':' in it is then a file name with ':' in it, and on a game that is its own
 * server (a listen server: a Career night played on this computer) the game's filesystem_stdio.dll
 * stops it with "Assertion failed! ... BaseFileSystem.cpp Line: 471 Expression: !strchr(pFileName,
 * ':')" (2.0 Career match end crash, 2026-12-18). ls_motd_send sends the same messages show_motd
 * does (AMXX util.cpp UTIL_ShowMOTD: the title as ServerName, the body in 175-byte MOTD parts, the
 * server's name back) and never opens a file. Every MOTD in our plugins goes through it
 * (scripts/check-no-colon-paths.py fails on a show_motd anywhere else). */

#if defined _ls_motd_send_included
	#endinput
#endif
#define _ls_motd_send_included

/* id: one player (a bot or a player not in the game gets nothing, as with show_motd); title "" is
 * the server's name, as with show_motd */
stock ls_motd_send(id, const body[], const title[])
{
	if (id < 1 || id > MaxClients || !is_user_connected(id) || is_user_bot(id))
		return
	static msgMotd, msgName
	if (!msgMotd)
	{
		msgMotd = get_user_msgid("MOTD")
		msgName = get_user_msgid("ServerName")
	}
	new len = strlen(body)
	if (!msgMotd || !len)
		return
	static host[64]
	get_cvar_string("hostname", host, charsmax(host))
	if (msgName)
	{
		message_begin(MSG_ONE, msgName, _, id)
		if (title[0])
			write_string(title)
		else
			write_string(host)
		message_end()
	}
	static part[176]
	for (new at = 0; at < len; )
	{
		new n = min(175, len - at)
		copy(part, n, body[at])
		at += n
		message_begin(MSG_ONE, msgMotd, _, id)
		write_byte(at >= len ? 1 : 0)
		write_string(part)
		message_end()
	}
	if (msgName)
	{
		message_begin(MSG_ONE, msgName, _, id)
		write_string(host)
		message_end()
	}
}
