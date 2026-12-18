/*
 * ls_cmd.inc - asking the brain something, and applying a .cfg, without running the
 * engine's command queue.
 *
 * Never call server_exec() in a Loner-Strike plugin. It runs the WHOLE command queue, not
 * just what the plugin queued, and a map change can be waiting in it: engine_changelevel()
 * and the game's own end of map only queue "changelevel <map>". Run from inside a plugin
 * (a native, a task, a forward, a say handler), the change then happens inside that call:
 * every plugin is unloaded and the next map loads under it, and when the call returns into
 * the plugin's code, which is gone, the server crashes (the map change crash of 1.2,
 * 2026-12-08: amxmodx_mm.dll in amxx_DynaCallback / LogError / amx_Exec into freed memory).
 *
 *   ls_brain_now("ls_bot %d query", id)   one brain command, run now, alone (the brain's
 *                                          ls_cmd channel: the game DLL's KeyValue entry).
 *                                          true: it ran, its answer is in the cvar it writes
 *                                          (ls_bot_q, ls_plan_ev, ls_creature_last).
 *                                          false: no answer now - a brain without ls_cmd, or
 *                                          a brain whose ls_cmd doesn't take that command
 *                                          ("not a brain command": the feat14 brain and older
 *                                          turned ls_prac down): it's queued instead, so it
 *                                          still happens. Or the brain turned it down for now
 *                                          (ls_cmd_err says why: the map changing, a call from
 *                                          inside another...). Every refusal is logged, once
 *                                          per command and reason.
 *   ls_apply_cfg(path)                     a .cfg's cvars set now, its other commands queued
 *                                          (the engine runs them at the next frame's start)
 *
 * scripts/check-no-server-exec.sh fails the release if server_exec( shows up in a plugin.
 */

#if defined _ls_cmd_included
	#endinput
#endif
#define _ls_cmd_included

#include <amxmodx>
#include <fakemeta>

// true when a line can go to the server's console as ONE command: no ; and no control
// characters. A ; or a line break would end it and start a second command (the console splits
// on them), so text from a map, a file or a player must never reach server_cmd without this.
stock bool:ls_cmd_line_ok(const line[])
{
	for (new i = 0; line[i]; i++)
		if (line[i] == ';' || (line[i] > 0 && line[i] < 32) || line[i] == 127)
			return false
	return true
}

// true when text can go into a console command as one quoted argument: also no "
stock bool:ls_cmd_text_ok(const text[])
{
	return ls_cmd_line_ok(text) && contain(text, "^"") < 0
}

// a copy fit for a log line: ; " and control characters shown as ?
stock ls_cmd_shown(const from[], out[], len)
{
	new n = 0
	for (new i = 0; from[i] && n < len; i++)
	{
		new c = from[i]
		out[n++] = (c == ';' || c == '"' || (c > 0 && c < 32) || c == 127) ? '?' : c
	}
	out[n] = 0
}

// true when the brain takes ls_cmd calls (a brain from before it: ls_brain_now only queues)
stock bool:ls_brain_direct()
{
	new p = get_cvar_pointer("ls_cmd_direct")
	return p && get_pcvar_num(p) >= 1
}

// A refusal, logged once per command (its first two words: "ls_prac rethrow") and reason, so one
// refused command can't hide another. (A refusal while the map changes is expected, not a fault.)
stock ls_cmd_said(const cmd[], const why[], bool:queued)
{
	// (the ones said so far, each on its own line: "\nls_prac ev|not a brain command\n...")
	static said[1536]
	new key[128], w1[32], w2[32]
	new pos = argparse(cmd, 0, w1, charsmax(w1))
	if (pos >= 0)
		argparse(cmd, pos, w2, charsmax(w2))
	formatex(key, charsmax(key), "^n%s %s|%s^n", w1, w2, why)
	if (contain(said, key) >= 0)
		return
	if (!said[0] || strlen(said) + strlen(key) >= charsmax(said))
		copy(said, charsmax(said), "^n")
	add(said, charsmax(said), key[1])
	new shown[128]
	ls_cmd_shown(cmd, shown, charsmax(shown))
	if (queued)
		log_amx("[ls_cmd] the brain's ls_cmd didn't take ^"%s^" (%s): queued to the console instead, so it runs with no answer now (an older brain)", shown, why)
	else
		log_amx("[ls_cmd] the brain didn't take ^"%s^": %s", shown, why)
}

stock bool:ls_brain_now(const fmt[], any:...)
{
	static cmd[512]
	vformat(cmd, charsmax(cmd), fmt, 2)
	// (names from a map or a drill file go into these: one with a ; or a line break in it would
	// run a second command through the queue below)
	if (!ls_cmd_line_ok(cmd))
	{
		new shown[128]
		ls_cmd_shown(cmd, shown, charsmax(shown))
		log_amx("[ls_cmd] refused a brain command with a ; or a control character in it: %s", shown)
		return false
	}
	if (!ls_brain_direct())
	{
		// (a brain from before ls_cmd: the command still happens, at the next frame's start)
		server_cmd("%s", cmd)
		return false
	}
	new kvd = create_kvd()
	set_kvd(kvd, KV_ClassName, "ls_cmd")
	set_kvd(kvd, KV_KeyName, "ls_cmd")
	set_kvd(kvd, KV_Value, cmd)
	set_kvd(kvd, KV_fHandled, 0)
	dllfunc(DLLFunc_KeyValue, 0, kvd)
	new bool:ran = get_kvd(kvd, KV_fHandled) != 0
	free_kvd(kvd)
	if (!ran)
	{
		new why[96]
		get_cvar_string("ls_cmd_err", why, charsmax(why))
		// a brain that has the command but whose ls_cmd doesn't route it (a brain from before the
		// one list of its commands): the console still runs it, one frame later, with no answer now.
		// A command no brain has gets the engine's "Unknown command" there, not silence.
		new bool:queued = equal(why, "not a brain command", 19) != 0
		if (queued)
			server_cmd("%s", cmd)
		ls_cmd_said(cmd, why, queued)
	}
	return ran
}


// One command of a .cfg line (no ; in it): a cvar with a value is set now, an exec is
// followed (a few deep), anything else is queued
stock ls_cfg_command(const line[], depth)
{
	new name[64], value[256]
	new pos = argparse(line, 0, name, charsmax(name))
	if (!name[0])
		return 0
	if (equali(name, "exec"))
	{
		if (pos >= 0)
			argparse(line, pos, value, charsmax(value))
		if (value[0] && depth < 4)
			return ls_apply_cfg_at(value, depth + 1)
		server_cmd("%s", line)
		return 0
	}
	// (a cvar's name alone prints it: that's a command, queued)
	new p = get_cvar_pointer(name)
	if (p && pos != -1 && argparse(line, pos, value, charsmax(value)) != -1)
	{
		set_pcvar_string(p, value)
		return 1
	}
	server_cmd("%s", line)
	return 0
}

stock ls_apply_cfg_at(const path[], depth)
{
	new f = fopen(path, "rt")
	if (!f)
	{
		// (the engine's exec also looks in cfg/ and the base game; queue it there)
		server_cmd("exec ^"%s^"", path)
		return 0
	}
	new line[512], cmd[512], set
	while (fgets(f, line, charsmax(line)))
	{
		// split on ; outside quotes, drop // comments outside quotes
		new n = strlen(line), c = 0, bool:q = false
		for (new i = 0; i <= n; i++)
		{
			new ch = line[i]
			if (ch == '"')
				q = !q
			if (!q && ch == '/' && line[i + 1] == '/')
				ch = 0
			if (ch == 0 || ch == '^n' || ch == '^r' || (!q && ch == ';'))
			{
				cmd[c] = 0
				trim(cmd)
				if (cmd[0])
					set += ls_cfg_command(cmd, depth)
				c = 0
				if (ch == 0 || ch == '^n' || ch == '^r')
					break
				continue
			}
			if (c < charsmax(cmd))
				cmd[c++] = ch
		}
	}
	fclose(f)
	return set
}

// path: as exec takes it (from the mod's folder). Returns how many cvars it set now.
stock ls_apply_cfg(const path[])
{
	return ls_apply_cfg_at(path, 0)
}
