/*
	ls_hudcal - test only, never shipped: shows one HUD source at a time, exactly as the plugin
	that owns it draws it (position, channel, timing), so a client screenshot can measure its box.
	Used by scripts/career-feel-tests (hudtest.py) for the Career HUD plan (ls_hudplan.inc).

	hudcal <source>   one source (see SRC below); hudcal list; hudcal freeze (the person stands
	still looking at a fixed spot, bots stop)
*/
#include <amxmodx>
#include <amxmisc>
#include <fakemeta>
#include <cstrike>
#include <fun>
#include <ls_hudplan>

#pragma semicolon 0

new const SRC[][] = {
	"tsay3", "tsay6", "csay3", "csay6", "at2", "at3", "imessage", "timeleft",
	"statsx_killer", "statsx_attacker", "statsx_victim",
	"misc25", "misc30", "misc35", "misc38", "misc50", "misc60", "misc75", "misc85",
	"gm_welcome", "gm_navbatch", "gm_learning", "gm_announce", "gm_dmg", "ex_link",
	"sc_warmup", "sc_knife", "sc_live", "sc_half", "sc_over",
	"center1", "center2", "hint", "status", "chat", "menu", "feed", "left",
	"feel_banner", "feel_match", "feel_toast", "feel_corner"
}

// a Career region exactly as gm_careerfeel draws it (show_region / task_corner)
region(r, const l0[], const l1[], const l2[], c0, c1)
{
	new t[3][128]
	copy(t[0], 127, l0); copy(t[1], 127, l1); copy(t[2], 127, l2)
	for (new l = 0; l < 3; l++)
	{
		if (!t[l][0])
			continue
		new rgb = l ? c1 : c0
		if (r == LSR_BANNER || r == LSR_MATCH)
		{
			// (as gm_careerfeel: the first line, then the rest in one message from y + STEP)
			if (l == 2)
				continue
			new Float:y = LSR_Y[r] + (l ? LSR_STEP : 0.0)
			set_hudmessage((rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255, LSR_X[r], y, 0, 0.0, 6.0, 0.15, 0.35, -1)
			if (l == 1 && t[2][0])
				show_hudmessage(0, "%s^n%s", t[1], t[2])
			else
				show_hudmessage(0, "%s", t[l])
			continue
		}
		set_dhudmessage((rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255, LSR_X[r], LSR_Y[r] + LSR_STEP * float(l), 0, 0.0, 6.0, 0.15, 0.35)
		show_dhudmessage(0, "%s", t[l])
	}
}

public plugin_init()
{
	register_plugin("ls_hudcal", "1.0", "Loner-Strike tests")
	register_srvcmd("hudcal", "srv_cal")
}

human()
{
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_bot(p))
			return p
	return 0
}

hud(r, g, b, Float:x, Float:y, Float:hold, const text[])
{
	set_hudmessage(r, g, b, x, y, 0, 0.0, hold, 0.0, 0.0, -1)
	show_hudmessage(0, "%s", text)
}

public srv_cal()
{
	new s[24]
	read_argv(1, s, charsmax(s))
	new id = human()
	new const L[] = "Admin : the quick brown fox jumps over the lazy dog, twice"
	if (equal(s, "list"))
	{
		for (new i = 0; i < sizeof SRC; i++)
			server_print("%s", SRC[i])
	}
	else if (equal(s, "ents"))
	{
		// what gm_careerfeel could have left in the world
		new n = 0, e = -1, cls[32]
		while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", "ls_feel_trophy")) > 0) n++
		new k = 0
		for (new i = MaxClients + 1; i < global_get(glb_maxEntities); i++)
		{
			if (!pev_valid(i))
				continue
			pev(i, pev_classname, cls, charsmax(cls))
			if (equal(cls, "ls_feel", 7))
				k++
		}
		new li[48]
		get_localinfo("ls_career", li, charsmax(li))
		server_print("[hudcal] ls_feel entities: %d (trophies %d); localinfo ls_career=^"%s^"", k, n, li)
		for (new p = 1; p <= MaxClients; p++)
			if (is_user_connected(p))
			{
				new name[32]
				get_user_name(p, name, charsmax(name))
				server_print("[hudcal] player %s frozen=%d godmode=%d", name, (pev(p, pev_flags) & FL_FROZEN) ? 1 : 0, get_user_godmode(p))
			}
	}
	else if (equal(s, "botcsay") || equal(s, "botat2"))
	{
		// an admin typing it (a bot with the admin chat flag), the way a person would: client_command sees it
		for (new p = 1; p <= MaxClients; p++)
			if (is_user_connected(p) && is_user_bot(p))
			{
				set_user_flags(p, read_flags("abcdefghijklmnopqrstu"))
				if (equal(s, "botcsay"))
					engclient_cmd(p, "amx_csay", "red", "an admin's center line, typed in the game")
				else
					engclient_cmd(p, "say", "@@an admin's @@ line, typed in the game")
				break
			}
	}
	else if (equal(s, "join") && id)
	{
		engclient_cmd(id, "jointeam", "2")
		engclient_cmd(id, "joinclass", "1")
	}
	else if (equal(s, "clear"))
	{
		for (new c = 1; c <= 4; c++)
		{
			set_hudmessage(0, 0, 0, -1.0, -1.0, 0, 0.0, 0.1, 0.0, 0.0, c)
			show_hudmessage(0, " ")
		}
		client_print(0, print_center, "")
		if (id)
			show_menu(id, 0, "^n", 1)
	}
	else if (equal(s, "freeze") && id)
	{
		set_pev(id, pev_flags, pev(id, pev_flags) | FL_FROZEN)
		new Float:a[3] = { 10.0, 90.0, 0.0 }
		set_pev(id, pev_angles, a)
		set_pev(id, pev_v_angle, a)
		set_pev(id, pev_fixangle, 1)
		server_cmd("bot_stop 1")
	}
	// adminchat (rows 3 and 6 of its cycling rows)
	else if (equal(s, "feel_banner")) region(LSR_BANNER, "1 v 3", "[bH]Squishy", "", 0xFFFFFF, 0x99CCFF)
	else if (equal(s, "feel_match")) region(LSR_MATCH, "--- LIVE ON 3 RESTARTS ---", "LIVE! LIVE! LIVE!", "Good luck, have fun", 0x33FF33, 0xB6FFB6)
	else if (equal(s, "feel_toast")) region(LSR_TOAST, "100th career AWP kill", "[bH]Nap - engraved AWP 100 / 500", "", 0xFFCC33, 0xD8C070)
	else if (equal(s, "feel_corner"))
	{
		set_hudmessage(170, 170, 170, LSR_X[LSR_CORNER], LSR_Y[LSR_CORNER], 0, 0.0, 6.0, 0.0, 0.1, -1)
		show_hudmessage(0, "HLTV: 1,284  +46^nleague record 1,710^nCoach: hold B with two  -  1/3")
	}
	else if (equal(s, "tsay3")) hud(255, 255, 255, 0.05, 0.55 + 3.0 / 35.0, 6.0, L)
	else if (equal(s, "tsay6")) hud(255, 255, 255, 0.05, 0.55 + 6.0 / 35.0, 6.0, L)
	else if (equal(s, "csay3")) hud(255, 255, 255, -1.0, 0.10 + 3.0 / 35.0, 6.0, L)
	else if (equal(s, "csay6")) hud(255, 255, 255, -1.0, 0.10 + 6.0 / 35.0, 6.0, L)
	else if (equal(s, "at2")) hud(255, 255, 255, -1.0, 0.20 + 6.0 / 35.0, 6.0, L)
	else if (equal(s, "at3")) hud(255, 255, 255, -1.0, 0.70 + 6.0 / 35.0, 6.0, L)
	else if (equal(s, "imessage")) hud(0, 100, 255, -1.0, 0.20, 6.0, "This server is using AMX Mod X^nVisit http://www.amxmodx.org")
	else if (equal(s, "timeleft")) hud(255, 255, 255, -1.0, 0.85, 6.0, "Time Left: 0:10")
	else if (equal(s, "statsx_killer")) hud(220, 80, 0, 0.05, 0.15, 6.0, "NS^^lawnchair killed you with awp^nfrom distance of 23.45 meters.^nHe did 115 damage to you with 1 hit(s)^nand still has 100hp and 100ap.")
	else if (equal(s, "statsx_attacker")) hud(220, 80, 0, 0.55, 0.35, 6.0, "Victims:^nNS^^fuzz -- 100 dmg / 2 hits^nNS^^koala -- 34 dmg / 1 hit")
	else if (equal(s, "statsx_victim")) hud(0, 80, 220, 0.55, 0.60, 6.0, "Attackers:^nNS^^lawnchair -- 115 dmg / 1 hit")
	else if (equal(s, "misc25")) hud(255, 100, 100, -1.0, 0.25, 6.0, "NS^^lawnchair sliced and diced [bH]Squishy")
	else if (equal(s, "misc30")) hud(255, 100, 50, -1.0, 0.30, 6.0, "[bH]Squishy is on a KILLING SPREE!")
	else if (equal(s, "misc35")) hud(255, 0, 255, -1.0, 0.35, 6.0, "Wow! [bH]Squishy made a double kill!!!")
	else if (equal(s, "misc38")) hud(0, 255, 255, -1.0, 0.38, 6.0, "[bH]Squishy (64 HP) vs. 3 TERRORISTS: Who will win???")
	else if (equal(s, "misc50")) hud(0, 100, 255, 0.05, 0.50, 6.0, "[bH]Squishy: Multi-Kill! with 4 kills and 2 hs")
	else if (equal(s, "misc60")) hud(255, 50, 0, -1.0, 0.60, 6.0, "NS^^fuzz -- 100 HP / 100 AP / ak47")
	else if (equal(s, "misc75")) hud(255, 200, 0, -1.0, 0.75, 6.0, "C4: 10s")
	else if (equal(s, "misc85")) hud(255, 255, 255, 0.02, 0.85, 6.0, "3 enemies remaining...")
	else if (equal(s, "gm_welcome")) hud(233, 227, 207, -1.0, 0.18, 6.0, "Match  -  Hard bots^nF3: menu   F4: quick menu^nsay /help")
	else if (equal(s, "gm_navbatch")) hud(100, 200, 255, -1.0, 0.15, 6.0, "Building the bots' map for de_dust2 (3 left)")
	else if (equal(s, "gm_learning")) hud(233, 210, 120, -1.0, 0.30, 6.0, "Learning the map: step 3 (45%)")
	else if (equal(s, "gm_announce")) hud(255, 220, 80, -1.0, 0.30, 6.0, "Server restarts in 5 minutes")
	else if (equal(s, "gm_dmg")) { hud(255, 200, 40, 0.53, 0.44, 6.0, "27"); hud(255, 40, 40, 0.53, 0.48, 6.0, "105"); }
	else if (equal(s, "ex_link")) hud(80, 255, 80, -1.0, 0.30, 6.0, "Your phone link code: 4821^nOpen the panel and type 4821")
	else if (equal(s, "sc_warmup")) hud(120, 200, 255, 0.02, 0.20, 6.0, "Career night: Basement Heroes vs Night Shift^nWaiting for: [bH]Nap, [bH]Leek^nThe match starts when everyone is in (2 left)")
	else if (equal(s, "sc_knife")) hud(255, 220, 80, -1.0, 0.20, 6.0, "The CTs won the knife round^nThey're picking a side")
	else if (equal(s, "sc_live")) hud(80, 220, 120, -1.0, 0.24, 6.0, "LIVE^nGood luck, have fun")
	else if (equal(s, "sc_half")) hud(255, 255, 255, -1.0, 0.30, 6.0, "Half-time^nBasement Heroes 9 - 6 Night Shift")
	else if (equal(s, "sc_over")) hud(255, 220, 80, -1.0, 0.28, 6.0, "The match is over: Basement Heroes win 16 - 14")
	else if (equal(s, "center1")) client_print(0, print_center, "Counter-Terrorists Win!")
	else if (equal(s, "center2")) client_print(0, print_center, "The bomb has been planted!^nCounter-Terrorists Win!")
	else if (equal(s, "hint") && id)
	{
		message_begin(MSG_ONE, get_user_msgid("HudTextPro"), _, id)
		write_string("#Hint_press_buy_to_purchase")
		write_byte(1)
		message_end()
	}
	else if (equal(s, "status") && id)
	{
		new bot = 0
		for (new p = 1; p <= MaxClients && !bot; p++)
			if (is_user_connected(p) && is_user_bot(p))
				bot = p
		message_begin(MSG_ONE, get_user_msgid("StatusValue"), _, id); write_byte(1); write_short(1); message_end()
		message_begin(MSG_ONE, get_user_msgid("StatusValue"), _, id); write_byte(2); write_short(bot); message_end()
		message_begin(MSG_ONE, get_user_msgid("StatusValue"), _, id); write_byte(3); write_short(100); message_end()
		message_begin(MSG_ONE, get_user_msgid("StatusText"), _, id); write_byte(0); write_string("1 %c1: %p2^n2  %h: %i3%%"); message_end()
	}
	else if (equal(s, "chat"))
	{
		new const LINES[][] = { "gg all, thx for showing up on time for once", "everyone hold tab!!", "he has 2 on A, 1 hiding cat", "monster kill lol. its a pub", "spray the logo, its tradition" }
		new n = 0
		for (new p = 1; p <= MaxClients && n < sizeof LINES; p++)
			if (is_user_connected(p) && is_user_bot(p))
				engclient_cmd(p, "say", LINES[n++])
	}
	else if (equal(s, "menu") && id)
		show_menu(id, 1023, "\yRadio Commands^n^n1. Cover me^n2. You take the point^n3. Hold this position^n4. Regroup team^n5. Follow me^n6. Taking fire, need assistance^n^n0. Exit", 8, "HudCalMenu")
	else if (equal(s, "feed"))
	{
		new k = 0, v = 0
		for (new p = 1; p <= MaxClients; p++)
			if (is_user_connected(p) && is_user_bot(p))
			{
				if (!k) k = p
				else if (!v) v = p
			}
		new const W[][] = { "awp", "ak47", "m4a1", "deagle", "usp" }
		for (new i = 0; i < 5 && k && v; i++)
		{
			message_begin(MSG_ALL, get_user_msgid("DeathMsg"))
			write_byte(i % 2 ? k : v)
			write_byte(i % 2 ? v : k)
			write_byte(i % 2)
			write_string(W[i])
			message_end()
		}
	}
	else if (equal(s, "left"))
	{
		for (new p = MaxClients; p >= 1; p--)
			if (is_user_connected(p) && is_user_bot(p))
			{
				server_cmd("kick #%d", get_user_userid(p))
				break
			}
	}
	return PLUGIN_HANDLED
}
