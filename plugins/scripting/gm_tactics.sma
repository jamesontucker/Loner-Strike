/*
	gm_tactics - Tactics: a person's plans for a map, by chat and voice

	The plans are the bot brain's (ls_plan, maps/<map>.lsp: the app's Tactics page). This is what
	people say about them:
	  "let's do long split"     the team runs that plan (how many go along: gm_botchat_obey)
	  "go"                      a plan's wait is over
	  "forget the plan"         the team plays normally
	  /savethrow [name]         the grenade they just threw, kept for the map's plans
	  /throws, /delthrow <name> the saved ones
	Saving and deleting: the host of the game and the server's admins (cfg access). A bot on a
	person's team says the plan's name in team chat as they start it.

	How each plan does is kept for the app: data/gamemodes/plans/<map>.txt, a line a plan,
	"<t|ct> <runs> <won> <name>" (the plan a side began the round with; not in a simulation).

	gm_botchat passes on what people type and say by voice (tactics_said); without it, what they type.
*/

#include <amxmodx>
#include <amxmisc>
#include <fakemeta>
#include <ls_cmd>
#include <ls_lang>
#include <ls_plans>
#include <ls_botsay>

#define PLUGIN  "GM Tactics"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

#define MAX_RECORDS 128

// gm_people (optional): your bot friends (docs/notes/BotFriends.md) and who "you" are
native people_is_friend(id)
native people_you()
// gm_botvoice (optional): the caller's line also said on the mic when it can be (call 1: whenever there's a clip or a
// live line, 2.0's prebaked calls); it's typed either way
native botvoice_say(id, const text[], team, const lang[] = "", call = 0)

new g_pEv, g_pNowT, g_pNowCT, g_pPlans, g_pDone[3]
// A Career night with a bot caller (the brain's bot_ls_caller): a person's call is a suggestion he
// may turn down ("suggest ...", "how about ..."), or an overrule that wins ("lets do ...", "plan ...");
// gm_career_trust (0-100, from the app) is how likely he takes a suggestion. Counted for the app in
// gm_career_calls: "<suggested> <taken> <overruled>" (every person's together). Any person on the
// caller's side may call (co-op Career has up to five); with more than one there, he answers by name.
new g_Suggested, g_Taken, g_Overruled
// A suggestion made while the side's caller is dead (or the round is over and he's down): he hears it when he's
// back at the next round's start and answers it then (task_now); the person is told so at once. One a side, the
// latest; who made it (0 none) and the plan's words
new g_PendId[3], g_PendPlan[3][64]
// A suggestion or a call made before a Career night is live: who (and his userid) and what was said; made once
// it is (task_now)
new g_PreId, g_PreUser, g_PreMsg[128]
new g_Done[3]                // the last result of each side's it has written down
new bool:g_ModeBook          // the map has one of the app's mode plan books (maps/<map>.mode.lsp)
new g_Last[3][48]
new bool:g_MatchMode, bool:g_ClassicMode   // the mode (data/gamemodes/current.txt): match, classic

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	ls_register_dictionaries()
	register_clcmd("say", "cmd_say")
	register_cvar("gm_career_trust", "50")
	register_cvar("gm_career_calls", "")
	register_clcmd("say_team", "cmd_say")
	register_srvcmd("gm_tactics_selftest", "cmd_selftest")
	register_srvcmd("gm_tactics_resolve", "cmd_resolve")
	set_task(1.0, "task_now", 0, _, _, "b")
}

public plugin_natives()
{
	set_native_filter("native_filter")
}

public native_filter(const name[], index, trap)
{
	return (!trap && (equal(name, "people_", 7) || equal(name, "botvoice_", 9))) ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

public plugin_cfg()
{
	g_pEv = get_cvar_pointer("ls_plan_ev")
	g_pNowT = get_cvar_pointer("ls_plan_t")
	g_pNowCT = get_cvar_pointer("ls_plan_ct")
	g_pPlans = get_cvar_pointer("bot_ls_plans")
	g_pDone[1] = get_cvar_pointer("ls_plan_done_t")
	g_pDone[2] = get_cvar_pointer("ls_plan_done_ct")
	// (what's there from before this map has been written down already)
	for (new t = 1; t <= 2; t++)
	{
		new v[96]
		if (g_pDone[t])
			get_pcvar_string(g_pDone[t], v, charsmax(v))
		g_Done[t] = str_to_num(v)
	}
	new map[64], book[96]
	get_mapname(map, charsmax(map))
	formatex(book, charsmax(book), "maps/%s.%s.lsp", map, LS_MODE_BOOK)
	g_ModeBook = file_exists(book) != 0
	mode_books_follow()
	// (the mode's id: a plan can be for some modes only)
	new path[128], id[32]
	get_datadir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/current.txt")
	new f = fopen(path, "rt")
	if (f)
	{
		fgets(f, id, charsmax(id))
		fclose(f)
		trim(id)
	}
	g_MatchMode = bool:equal(id, "match")
	g_ClassicMode = bool:equal(id, "classic")
	new p = get_cvar_pointer("ls_plan_mode")
	// (Hide and Seek: Chase is "hns" to the brain: its knife chase and ledge guard are Hide and Seek's, and
	// so are the plans: the brain picks plans by this id, so a plan made for hns plays in both)
	if (p)
		set_pcvar_string(p, equal(id, "hns_chase") ? "hns" : id)
}

// A plan's name said out loud by a bot ("long split"): a Career night, a scrim or match (Match mode, the Matchmaking
// style on Classic), where a team agrees on one. On a pub the bots still play the map's plans, they just don't call
// them by name (owner 2026-12-23: plan names in Classic pubs) - gm_botchat's match_like, and Career
bool:plan_names_said()
{
	if (get_cvar_pointer("gm_scrim_career") && get_cvar_num("gm_scrim_career"))
		return true
	new phase = get_cvar_pointer("gm_scrim_phase") ? get_cvar_num("gm_scrim_phase") : 0
	return (phase > 0 && phase < 5) || g_MatchMode || (g_ClassicMode && get_cvar_num("gm_botstyle") == 2)
}

bool:trusted(id)
{
	return (id == 1 && !is_dedicated_server()) || (get_user_flags(id) & ADMIN_CFG)
}

// The brain's answer to a command: "<serial> <what> <result> <text>"
bool:ask(const cmd[], result[], rlen, text[], tlen)
{
	result[0] = text[0] = 0
	if (!g_pEv)
		return false
	// (the one command, through ls_cmd: running the command queue here could run a map change inside
	// this say handler - ls_cmd.inc. No answer from a brain without ls_cmd, or while the map changes)
	if (!ls_brain_now("%s", cmd))
		return false
	new ev[192], part[48]
	get_pcvar_string(g_pEv, ev, charsmax(ev))
	new at = argparse(ev, 0, part, charsmax(part))
	at = at >= 0 ? argparse(ev, at, part, charsmax(part)) : -1
	at = at >= 0 ? argparse(ev, at, result, rlen) : -1
	if (at >= 0)
	{
		copy(text, tlen, ev[at])
		trim(text)
	}
	return result[0] != 0
}

// nothing a console line minds
clean(s[], len, const from[])
{
	new n
	for (new i = 0; from[i] && n < len; i++)
	{
		new c = from[i]
		if ((c >= 0 && c < 32) || c == '"' || c == ';' || c == '\' || c == '%' || c == '$')
			continue
		s[n++] = c
	}
	s[n] = 0
	trim(s)
}

public cmd_say(id)
{
	new msg[128]
	read_args(msg, charsmax(msg))
	remove_quotes(msg)
	trim(msg)
	if (equali(msg, "/savethrow", 10) && (!msg[10] || msg[10] == ' '))
	{
		save_throw(id, msg[10])
		return PLUGIN_HANDLED
	}
	if (equali(msg, "/throws"))
	{
		list_throws(id)
		return PLUGIN_HANDLED
	}
	if (equali(msg, "/delthrow ", 10))
	{
		del_throw(id, msg[10])
		return PLUGIN_HANDLED
	}
	if (msg[0] != '/' && !is_user_bot(id) && find_plugin_byfile("gm_botchat.amxx") == INVALID_PLUGIN_ID)
		tactics_said(id, msg)
	return PLUGIN_CONTINUE
}

save_throw(id, const rest[])
{
	if (!trusted(id))
	{
		client_print(id, print_chat, "%L", id, "TAC_ADMINS")
		return
	}
	new name[48], cmd[96], res[24], text[64]
	clean(name, charsmax(name), rest)
	formatex(cmd, charsmax(cmd), "ls_plan savethrow %d ^"%s^"", id, name)
	if (!ask(cmd, res, charsmax(res), text, charsmax(text)))
		return
	if (equal(res, "ok"))
		client_print(id, print_chat, "%L", id, "TAC_SAVED", text)
	else if (equal(res, "none"))
		client_print(id, print_chat, "%L", id, "TAC_NO_THROW")
	else if (equal(res, "flying"))
		client_print(id, print_chat, "%L", id, "TAC_FLYING")
	else if (equal(res, "nonav"))
		client_print(id, print_chat, "%L", id, "TAC_NO_NAV")
	else if (equal(res, "taken"))
		client_print(id, print_chat, "%L", id, "TAC_TAKEN", text)
	else if (equal(res, "full"))
		client_print(id, print_chat, "%L", id, "TAC_FULL")
	else
		client_print(id, print_chat, "%L", id, "TAC_WRITE")
}

list_throws(id)
{
	new res[24], text[128]
	if (!ask("ls_plan throws", res, charsmax(res), text, charsmax(text)))
		return
	if (str_to_num(res) > 0)
		client_print(id, print_chat, "%L", id, "TAC_THROWS", text)
	else
		client_print(id, print_chat, "%L", id, "TAC_NO_THROWS")
}

del_throw(id, const rest[])
{
	if (!trusted(id))
	{
		client_print(id, print_chat, "%L", id, "TAC_ADMINS")
		return
	}
	new name[48], cmd[96], res[24], text[64]
	clean(name, charsmax(name), rest)
	formatex(cmd, charsmax(cmd), "ls_plan delthrow ^"%s^"", name)
	if (!ask(cmd, res, charsmax(res), text, charsmax(text)))
		return
	if (equal(res, "ok"))
		client_print(id, print_chat, "%L", id, "TAC_DELETED", text)
	else if (equal(res, "none"))
		client_print(id, print_chat, "%L", id, "TAC_NO_SUCH", name)
	else
		client_print(id, print_chat, "%L", id, "TAC_WRITE")
}

// What a person typed or said by voice (gm_botchat): 1 when it was about a plan
public tactics_said(id, const said[])
{
	new team = is_user_connected(id) ? get_user_team(id) : 0
	// (the host watching his Career night from the side, the coach: he calls for his clan)
	if (team != 1 && team != 2)
		team = watch_side(id)
	if (!g_pEv || (team != 1 && team != 2))
		return 0
	// lowercase letters, digits and single spaces
	new msg[128], n
	for (new i = 0; said[i] && n < charsmax(msg); i++)
	{
		new c = said[i]
		if (c == 39)
			continue
		if (c >= 'A' && c <= 'Z')
			c += 32
		if (!(c >= 'a' && c <= 'z') && !(c >= '0' && c <= '9') && !(c < 0 || c > 127))
		{
			if (!n || msg[n - 1] == ' ')
				continue
			c = ' '
		}
		msg[n++] = c
	}
	msg[n] = 0
	trim(msg)
	if (!msg[0])
		return 0
	new const side[][] = { "", "t", "ct" }
	new cmd[160], res[24], text[64]

	static const FORGET[][] = { "forget the plan", "forget plan", "forget that plan", "cancel the plan", "drop the plan", "no plan", "screw the plan", "never mind the plan", "nevermind the plan", "stop the plan" }
	for (new i = 0; i < sizeof FORGET; i++)
	{
		if (!equal(msg, FORGET[i]))
			continue
		formatex(cmd, charsmax(cmd), "ls_plan forget %s", side[team])
		ask(cmd, res, charsmax(res), text, charsmax(text))
		return equal(res, "ok") ? 1 : 0
	}
	// ("go": also everything else it ever meant, so gm_botchat still hears it)
	if (equal(msg, "go") || equal(msg, "go go") || equal(msg, "go go go") || equal(msg, "go now"))
	{
		formatex(cmd, charsmax(cmd), "ls_plan go %s", side[team])
		ask(cmd, res, charsmax(res), text, charsmax(text))
		return 0
	}
	static const SUGGEST[][] = { "suggest ", "how about ", "what about ", "maybe ", "we could do ", "should we do " }
	static const DO[][] = { "lets do ", "lets run ", "lets play ", "lets go with ", "lets try ", "let us do ", "can we do ", "we do ", "ok do ", "do ", "run ", "play ", "go with ", "plan " }
	// (a Career night before it's live - the warmup, the knife round, LIVE ON 3 - has no plans yet and no caller
	// named: a suggestion or a call then is kept for the first live round, and the person told so at once, never
	// left without an answer; winfix r65's Watch night)
	if (career_prelive())
	{
		for (new pass = 0; pass < 2; pass++)
			for (new i = 0; i < (pass ? sizeof DO : sizeof SUGGEST); i++)
			{
				new len = strlen(pass ? DO[i] : SUGGEST[i])
				if (!equal(msg, pass ? DO[i] : SUGGEST[i], len) || !msg[len])
					continue
				// (chat like "do it" / "run" isn't a call: only the clear ones are kept)
				if (pass && !(i < 7 || equal(DO[i], "plan ")))
					continue
				g_PreId = id
				g_PreUser = get_user_userid(id)
				copy(g_PreMsg, charsmax(g_PreMsg), msg)
				// (said back by the play's own name when tonight's plans have it: "CSS pistol 2-2-1", not
				// the words as matched, "css pistol 2 2 1"; winfix r65b)
				new shown[64]
				prelive_name(team, msg[len], shown, charsmax(shown))
				client_print(id, print_chat, "%L", id, pass ? "TAC_PRELIVE_CALL" : "TAC_PRELIVE_SUGGEST", shown)
				log_amx("calls: before the match is live, kept for its first round: %s", msg)
				return 1
			}
	}
	// Career: the caller on your side (a bot), when there's one tonight
	new caller = career_caller(id, team)
	// (a dead caller hears nothing until he's back: the suggestion waits for the next round's start, and the
	// person hears so now - from the chat or the app's overlay and phone, which say it the same way)
	new down = caller ? 0 : career_caller_down(id, team)
	for (new i = 0; i < sizeof SUGGEST && (caller || down); i++)
	{
		new len = strlen(SUGGEST[i])
		if (!equal(msg, SUGGEST[i], len) || !msg[len])
			continue
		if (!caller)
		{
			g_PendId[team] = id
			copy(g_PendPlan[team], charsmax(g_PendPlan[]), msg[len])
			new cname[32]
			get_user_name(down, cname, charsmax(cname))
			client_print(id, print_chat, "%L", id, "TAC_CALLER_DOWN", cname)
			log_amx("calls: a suggestion for %s, dead: it waits for the next round (%s)", cname, g_PendPlan[team])
			return 1
		}
		suggest_now(id, team, caller, msg[len])
		return 1
	}
	for (new i = 0; i < sizeof DO; i++)
	{
		new len = strlen(DO[i])
		if (!equal(msg, DO[i], len) || !msg[len])
			continue
		static const ODDS[] = { 35, 65, 92, 100 }
		new p = get_cvar_pointer("gm_botchat_obey")
		new odds = ODDS[p ? clamp(get_pcvar_num(p), 0, 3) : 2]
		friend_odds(id, team, odds)
		// (the words as people say them - "b rush" - to the plan's own name, "Eco rush B": resolve_plan)
		new name[64]
		resolve_plan(team, msg[len], name, charsmax(name))
		formatex(cmd, charsmax(cmd), "ls_plan call %s %d %s", side[team], odds, name)
		if (!ask(cmd, res, charsmax(res), text, charsmax(text)) || equal(res, "none"))
		{
			// (a Career night where you call: a plan call that matches nothing for this side gets an
			// answer, not silence; only a clear call, "lets do X" / "plan X", never chat like "do it";
			// a bot caller says "we dont have that one" in his own words; N-08) - and what can be called
			if (equal(res, "none") && (i < 7 || equal(DO[i], "plan ")) && get_cvar_pointer("gm_scrim_career") && get_cvar_num("gm_scrim_career"))
			{
				new boss = caller ? caller : career_caller_down(id, team)
				if (boss)
					caller_says(boss, id, team, "we dont have that one")
				else
					client_print(id, print_chat, "%L", id, "TAC_NO_PLAN", msg[len])
				tell_callable(id, team)
			}
			return 0
		}
		// (a suggestion still waiting for a dead caller is over: this call is the side's now)
		g_PendId[team] = 0
		client_print(id, print_chat, "%L", id, equal(res, "next") ? "TAC_NEXT" : "TAC_RUNNING", text)
		// (over the caller's head: it wins, and he remembers; over a dead caller's too, and he still answers -
		// caller_says puts a dead caller's answer in a living person's own chat, N-06)
		new boss = caller ? caller : career_caller_down(id, team)
		if (boss)
		{
			g_Overruled++
			caller_says(boss, id, team, "fine. your call")
			career_count()
		}
		return 1
	}
	return 0
}

// ---- the words people use for a plan, to the plan's own name ----------------------------------------
// People call plans the way they talk: "b rush" for "Eco rush B", "long" for "Force long A", "cat stack" for
// "Rival pistol cat stack". The brain only takes a plan's whole name (or one that's in what was said), so a
// call is put into its name here first: the side's plans tonight (the brain's file: bot_ls_plans_file's, else the
// map's own, else the fallback book - P::ReadFile), each word said found in the name (in any order, short forms
// too: "mid" middle, "cat" catwalk), the one with the fewest other words. Nothing like it: the words go as said,
// and the answer says what can be called (tell_callable).

#define MAX_SIDE_PLANS 64
new g_SidePlans[MAX_SIDE_PLANS][64], g_SidePlanPistol[MAX_SIDE_PLANS], g_SidePlanN

// The side's plans in the brain's file now (1 T, 2 CT), into g_SidePlans; how many
side_plans(team)
{
	g_SidePlanN = 0
	new map[64], file[32], v[40], path[128]
	get_mapname(map, charsmax(map))
	new p = get_cvar_pointer("bot_ls_plans_file")
	if (p)
		get_pcvar_string(p, v, charsmax(v))
	new n
	for (new i = 0; v[i] && n < charsmax(file); i++)
		if (isalnum(v[i]) || v[i] == '_')
			file[n++] = v[i]
	file[n] = 0
	if (file[0])
	{
		formatex(path, charsmax(path), "maps/%s.%s.lsp", map, file)
		return read_side_plans(path, team)
	}
	formatex(path, charsmax(path), "maps/%s.lsp", map)
	if (read_side_plans(path, team))
		return g_SidePlanN
	// (the side has none of the person's: the fallback book's, unless the file's plans replace it on both sides)
	if (replaces_both(path))
		return 0
	p = get_cvar_pointer("bot_ls_plans_fallback")
	v[0] = 0
	if (p)
		get_pcvar_string(p, v, charsmax(v))
	if (!v[0] || containi(v, "/") != -1 || containi(v, "\") != -1 || containi(v, ".") != -1)
		return 0
	formatex(path, charsmax(path), "maps/%s.%s.lsp", map, v)
	return read_side_plans(path, team)
}

// A file of the person's that says "replace both" and has a plan or book line: its plans replace the fallback book
// on both sides (the brain's ReadFile; without it, only on the sides it has plans for)
bool:replaces_both(const path[])
{
	new f = fopen(path, "rt")
	if (!f)
		return false
	new line[512], w1[16], w2[16], bool:both, bool:plans
	while (fgets(f, line, charsmax(line)))
	{
		trim(line)
		w1[0] = 0
		w2[0] = 0
		parse(line, w1, charsmax(w1), w2, charsmax(w2))
		if (equal(w1, "replace"))
			both = equal(w2, "both") != 0
		else if (equal(w1, "plan") || equal(w1, "book"))
			plans = true
	}
	fclose(f)
	return both && plans
}

read_side_plans(const path[], team)
{
	g_SidePlanN = 0
	new f = fopen(path, "rt")
	if (!f)
		return 0
	new line[512], want[8]
	copy(want, charsmax(want), team == 1 ? "plan t " : "plan ct ")
	while (g_SidePlanN < MAX_SIDE_PLANS && fgets(f, line, charsmax(line)))
	{
		if (!equal(line, want, strlen(want)))
			continue
		new at = contain(line, " name=")
		if (at == -1)
			continue
		new name[64]
		copy(name, charsmax(name), line[at + 6])
		trim(name)
		if (!name[0])
			continue
		new bool:dup = false
		for (new k = 0; k < g_SidePlanN; k++)
			if (equal(g_SidePlans[k], name))
				dup = true
		if (dup)
			continue
		copy(g_SidePlans[g_SidePlanN], charsmax(g_SidePlans[]), name)
		g_SidePlanPistol[g_SidePlanN] = contain(line, " when=pistol") != -1
		g_SidePlanN++
	}
	fclose(f)
	return g_SidePlanN
}

// A name or what was said as plain words: lowercase letters and digits, one space between
plain_words(const from[], out[], len)
{
	new n
	for (new i = 0; from[i] && n < len; i++)
	{
		new c = from[i]
		if (c >= 'A' && c <= 'Z')
			c += 32
		if ((c >= 'a' && c <= 'z') || (c >= '0' && c <= '9'))
			out[n++] = c
		else if (n && out[n - 1] != ' ')
			out[n++] = ' '
	}
	while (n && out[n - 1] == ' ')
		n--
	out[n] = 0
}

// Whether a word said is this word of a plan's name: the same, one a short form of the other ("tunnel"
// "tunnels", "cat" "catwalk", "mid" "middle"), or a word people use for it
bool:word_is(const said[], const name[])
{
	if (equal(said, name))
		return true
	new ls = strlen(said), ln = strlen(name)
	if (ls >= 3 && ln >= 3 && (equal(name, said, ls) || equal(said, name, ln)))
		return true
	static const SAME[][][] = { { "middle", "mid" }, { "catwalk", "cat" }, { "tunnel", "tuns" }, { "tunnels", "tuns" }, { "bombsite", "site" }, { "apartments", "apps" }, { "apartments", "apts" }, { "fast", "rush" } }
	for (new i = 0; i < sizeof SAME; i++)
		if ((equal(said, SAME[i][0]) && equal(name, SAME[i][1])) || (equal(said, SAME[i][1]) && equal(name, SAME[i][0])))
			return true
	return false
}

// Words that say nothing about which plan: left out of the match
bool:filler(const w[])
{
	static const F[][] = { "the", "an", "plan", "play", "strat", "please", "pls", "plz", "now", "this", "round", "it", "we", "us", "go", "lets", "do", "one", "that", "again", "then" }
	for (new i = 0; i < sizeof F; i++)
		if (equal(w, F[i]))
			return true
	return false
}

// What was said, as the side's plan whose name has every word of it (the fewest other words wins); else the
// words as said. True when a plan was found
bool:resolve_plan(team, const said[], out[], olen)
{
	copy(out, olen, said)
	if (!side_plans(team))
		return false
	return resolve_in(said, out, olen)
}

// Before a Career night is live the brain has no plan file yet: the play's name from tonight's file for the
// clan on this side (career_a: the clan on T, career_b: on CT, as gm_scrim points the brain at them), else the
// words as said
prelive_name(team, const said[], out[], olen)
{
	copy(out, olen, said)
	new map[64], path[128]
	get_mapname(map, charsmax(map))
	// (the person's side first; before live he may not be on his clan's yet - the stand-in joins T in the warmup
	// of a night his clan starts on CT - so the other side's plays are tried too)
	for (new k = 0; k < 2; k++)
	{
		new t = k ? 3 - team : team
		formatex(path, charsmax(path), "maps/%s.%s.lsp", map, t == 1 ? "career_a" : "career_b")
		if (read_side_plans(path, t) && resolve_in(said, out, olen))
			return
	}
	copy(out, olen, said)
}

// resolve_plan over the plans in g_SidePlans
bool:resolve_in(const said[], out[], olen)
{
	copy(out, olen, said)
	new s[96]
	plain_words(said, s, charsmax(s))
	if (!s[0])
		return false
	new words[12][24], nw
	{
		new rest[96], w[24]
		copy(rest, charsmax(rest), s)
		while (rest[0] && nw < sizeof words)
		{
			strtok2(rest, w, charsmax(w), rest, charsmax(rest), ' ', TRIM_FULL)
			// ("a" is a site, never a filler)
			if (w[0] && !filler(w))
				copy(words[nw++], charsmax(words[]), w)
		}
	}
	new best = -1, bestExtra = 999
	for (new k = 0; k < g_SidePlanN; k++)
	{
		new name[96]
		plain_words(g_SidePlans[k], name, charsmax(name))
		// (the whole name said, or said in a longer line: the brain's own match, kept)
		new ps[100], pn[100]
		formatex(ps, charsmax(ps), " %s ", s)
		formatex(pn, charsmax(pn), " %s ", name)
		if (equal(name, s) || (strlen(name) >= 3 && contain(ps, pn) != -1))
		{
			copy(out, olen, g_SidePlans[k])
			return true
		}
		if (!nw)
			continue
		new nwords[16][24], nn
		{
			new rest[96], w[24]
			copy(rest, charsmax(rest), name)
			while (rest[0] && nn < sizeof nwords)
			{
				strtok2(rest, w, charsmax(w), rest, charsmax(rest), ' ', TRIM_FULL)
				if (w[0])
					copy(nwords[nn++], charsmax(nwords[]), w)
			}
		}
		new bool:all = true
		for (new i = 0; i < nw && all; i++)
		{
			new bool:found = false
			for (new j = 0; j < nn && !found; j++)
				found = word_is(words[i], nwords[j])
			all = found
		}
		// (fewer other words wins; a pistol-round plan only when nothing else is like it, an eco round's only when
		// "eco" was said or nothing else is: "long" is the gun round's long take)
		new bool:eco = false, bool:saidEco = false
		for (new j = 0; j < nn; j++)
			if (equal(nwords[j], "eco"))
				eco = true
		for (new i = 0; i < nw; i++)
			if (equal(words[i], "eco"))
				saidEco = true
		new extra = nn - nw + (g_SidePlanPistol[k] ? 50 : 0) + (eco && !saidEco ? 10 : 0)
		if (all && extra < bestExtra)
		{
			best = k
			bestExtra = extra
		}
	}
	if (best < 0)
		return false
	copy(out, olen, g_SidePlans[best])
	return true
}

// gm_tactics_resolve <t|ct> <words>: the plan a call with those words runs tonight (the side's plans in the brain's file)
public cmd_resolve()
{
	new side[4], words[96], out[64]
	read_argv(1, side, charsmax(side))
	read_args(words, charsmax(words))
	remove_quotes(words)
	trim(words)
	new at = contain(words, " ")
	new n = side_plans(equali(side, "ct") ? 2 : 1)
	if (at <= 0)
	{
		server_print("gm_tactics_resolve <t|ct> <words>")
		return PLUGIN_HANDLED
	}
	if (resolve_in(words[at + 1], out, charsmax(out)))
		server_print("gm_tactics_resolve: %d plans; ^"%s^" -> ^"%s^"", n, words[at + 1], out)
	else
		server_print("gm_tactics_resolve: %d plans; ^"%s^" -> nothing like it", n, words[at + 1])
	return PLUGIN_HANDLED
}

// gm_tactics_selftest: the words people use, to dust2's plan names (the era book's own)
public cmd_selftest()
{
	static const NAMES[][] = { "Pistol long A", "compLexity default split", "Eco rush B", "Eco rush long", "Force long A", "Rival pistol cat stack", "Rival B tunnels creep", "SK B all five", "3D fake B split to B", "Cat open", "2-1-2 strong B", "Eco stack B", "Anti-eco: start deep", "Verge: AWPs pick mid" }
	static const PISTOL[] = { 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0 }
	// said, the plan it should be ("" none)
	static const CASES[][][] = {
		{ "b rush", "Eco rush B" }, { "rush b", "Eco rush B" }, { "fast b", "Eco rush B" }, { "lets do the b rush", "Eco rush B" },
		{ "long", "Force long A" }, { "long a", "Force long A" }, { "cat stack", "Rival pistol cat stack" }, { "b tunnels", "Rival B tunnels creep" },
		{ "tuns creep", "Rival B tunnels creep" }, { "split", "compLexity default split" }, { "all five b", "SK B all five" }, { "anti eco", "Anti-eco: start deep" },
		{ "Eco rush B", "Eco rush B" }, { "awps pick middle", "Verge: AWPs pick mid" }, { "eco stack b please", "Eco stack B" }, { "catwalk open", "Cat open" },
		{ "pistol long a", "Pistol long A" }, { "c rush", "" }, { "dance party", "" }
	}
	g_SidePlanN = 0
	for (new i = 0; i < sizeof NAMES; i++)
	{
		copy(g_SidePlans[i], charsmax(g_SidePlans[]), NAMES[i])
		g_SidePlanPistol[i] = PISTOL[i]
		g_SidePlanN++
	}
	new pass, fail, out[64]
	for (new i = 0; i < sizeof CASES; i++)
	{
		new bool:found = resolve_in(CASES[i][0], out, charsmax(out))
		new bool:ok = CASES[i][1][0] ? (found && equal(out, CASES[i][1])) : !found
		if (ok)
			pass++
		else
		{
			fail++
			server_print("gm_tactics selftest FAIL: ^"%s^" -> %s (want %s)", CASES[i][0], found ? out : "nothing", CASES[i][1][0] ? CASES[i][1] : "nothing")
		}
	}
	server_print("gm_tactics selftest: %d passed, %d failed", pass, fail)
	g_SidePlanN = 0
	return PLUGIN_HANDLED
}

// The plans that can be called on this side, a few, in the person's chat (TAC_CAN_CALL): after a call or a
// suggestion that matched none
tell_callable(id, team)
{
	if (!is_user_connected(id) || !side_plans(team))
		return
	new list[160], n
	for (new pass = 0; pass < 2 && n < 4; pass++)
		for (new k = 0; k < g_SidePlanN && n < 4; k++)
		{
			// (the gun-round plans first)
			if ((g_SidePlanPistol[k] != 0) != (pass == 1))
				continue
			if (n)
				add(list, charsmax(list), ", ")
			add(list, charsmax(list), g_SidePlans[k])
			n++
		}
	if (n)
		client_print(id, print_chat, "%L", id, "TAC_CAN_CALL", list)
}

// A Career night not live yet: the warmup, the knife round, or LIVE ON 3 (gm_scrim holds the brain's plans off
// through its restarts: bot_ls_plans 0) - the caller isn't named and no plan can be called
bool:career_prelive()
{
	if (!get_cvar_pointer("gm_scrim_career") || !get_cvar_num("gm_scrim_career"))
		return false
	// (gm_scrim's PH_LIVE)
	if (get_cvar_num("gm_scrim_phase") != 4)
		return true
	return g_pPlans && get_pcvar_num(g_pPlans) <= 0
}

// The call or suggestion kept from before the night was live, made now it is (its own way: to the caller, or
// the side's plan, with the answer it gets then)
prelive_calls()
{
	if (!g_PreId || career_prelive())
		return
	new id = g_PreId
	g_PreId = 0
	if (!is_user_connected(id) || get_user_userid(id) != g_PreUser)
		return
	log_amx("calls: the one kept from before the match was live, now: %s", g_PreMsg)
	tactics_said(id, g_PreMsg)
}

// A suggestion to the caller, alive: he takes it (gm_career_trust's odds) or not, and says so in team chat
suggest_now(id, team, caller, const plan[])
{
	new const side[][] = { "", "t", "ct" }
	new cmd[160], res[24], text[64]
	g_Suggested++
	new tp = get_cvar_pointer("gm_career_trust")
	new trust = tp ? clamp(get_pcvar_num(tp), 0, 100) : 50
	if (random_num(0, 99) >= trust)
	{
		caller_says(caller, id, team, "nah not this round")
		career_count()
		return
	}
	new name[64]
	resolve_plan(team, plan, name, charsmax(name))
	formatex(cmd, charsmax(cmd), "ls_plan call %s 100 %s", side[team], name)
	if (!ask(cmd, res, charsmax(res), text, charsmax(text)) || equal(res, "none"))
	{
		caller_says(caller, id, team, "we dont have that one")
		tell_callable(id, team)
		career_count()
		return
	}
	g_Taken++
	caller_says(caller, id, team, fmt("ok %s", text))
	career_count()
}

// The suggestions waiting for a dead caller: his answer once he's alive again (the next round's start). One whose
// person left, or on a side that has no caller any more, goes
pending_suggestions()
{
	for (new t = 1; t <= 2; t++)
	{
		new id = g_PendId[t]
		if (!id)
			continue
		if (!is_user_connected(id))
		{
			g_PendId[t] = 0
			continue
		}
		new team = get_user_team(id)
		if (team != 1 && team != 2)
			team = watch_side(id)
		if (team != t)
		{
			g_PendId[t] = 0
			continue
		}
		new caller = career_caller(id, t)
		if (!caller)
		{
			if (!career_caller_down(id, t))
				g_PendId[t] = 0
			continue
		}
		g_PendId[t] = 0
		log_amx("calls: the waiting suggestion to the caller, back (%s)", g_PendPlan[t])
		suggest_now(id, t, caller, g_PendPlan[t])
	}
}

// The side gm_scrim says the host's clan is on while he watches his Career night (1 T, 2 CT); 0 not
watch_side(id)
{
	if (!get_cvar_pointer("gm_scrim_career") || !get_cvar_num("gm_scrim_career") || callfunc_begin("lsc_watch_side", "gm_scrim.amxx") != 1)
		return 0
	callfunc_push_int(id)
	return callfunc_end()
}

// The bot caller on the person's side tonight (bot_ls_caller names him), alive; 0 none. A dead one is
// career_caller_down's: a suggestion to him waits for the next round (g_PendId, TAC_CALLER_DOWN), and an
// overrule over his head still gets his answer (N-06)
career_caller(id, team)
{
	if (!get_cvar_pointer("bot_ls_caller") || !is_user_connected(id) || is_user_bot(id))
		return 0
	new want[32], name[32]
	get_cvar_string("bot_ls_caller", want, charsmax(want))
	if (!want[0])
		return 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || !is_user_bot(p) || !is_user_alive(p) || get_user_team(p) != team)
			continue
		get_user_name(p, name, charsmax(name))
		if (equali(name, want))
			return p
	}
	return 0
}

// The bot caller on the person's side tonight when he's dead (connected, on the side, not alive); 0 none, or alive
career_caller_down(id, team)
{
	if (!get_cvar_pointer("bot_ls_caller") || !is_user_connected(id) || is_user_bot(id))
		return 0
	new want[32], name[32]
	get_cvar_string("bot_ls_caller", want, charsmax(want))
	if (!want[0])
		return 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || !is_user_bot(p) || is_user_alive(p) || get_user_team(p) != team)
			continue
		get_user_name(p, name, charsmax(name))
		if (equali(name, want))
			return p
	}
	return 0
}

// The caller answers a person in team chat: by name when more than one person is on the side
// ("[bH]Kev" -> "kev, fine. your call")
caller_says(caller, id, team, const text[])
{
	// (a coach watching from the side doesn't see his clan's team chat, and a living person doesn't
	// see a dead caller's: the answer goes to him too)
	if (get_user_team(id) != team || (!is_user_alive(caller) && is_user_alive(id)))
	{
		new cname[32]
		get_user_name(caller, cname, charsmax(cname))
		client_print(id, print_chat, "(%s) %s", cname, text)
	}
	new people = 0
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_bot(p) && !is_user_hltv(p) && get_user_team(p) == team)
			people++
	if (people < 2)
	{
		caller_type(caller, text)
		return
	}
	new name[32], at = 0
	get_user_name(id, name, charsmax(name))
	if (name[0] == '[')
	{
		new close = contain(name, "]")
		if (close > 0 && name[close + 1])
			at = close + 1
	}
	strtolower(name[at])
	trim(name[at])
	caller_type(caller, fmt("%s, %s", name[at], text))
}

// The caller's team chat line: never lost to the game's 0.66 s rule when he's just said something (his spot call
// for you at the round's start, the plan's name) - ls_botsay.inc puts it off till it can be said, and tries again
// if it wasn't
caller_type(caller, const line[])
{
	// (typed always, for everyone and the nights' checks; also said on the mic when gm_botvoice can)
	if (LibraryExists("gm_botvoice", LibType_Library))
		botvoice_say(caller, line, 1, "en", 1)
	ls_bot_say(caller, true, line)
}

career_count()
{
	new p = get_cvar_pointer("gm_career_calls")
	if (p)
		set_pcvar_string(p, fmt("%d %d %d", g_Suggested, g_Taken, g_Overruled))
}

// A team starting a plan: one of its bots says its name, if there's a person to read it
// The app's mode plan books (maps/<map>.mode.lsp, app tools/tactics/modebooks.rs: Hide and Seek, Jailbreak, Base
// Builder and Battle Royale plans, each A/B tested): a map with one plays it on each side the person has no Tactics
// of their own for (the brain's ReadFile: theirs always win on their side, both sides with "replace both"); each
// plan's modes= keeps it to its mode.
// Set at the map's start and checked every second: gm_humanbots points the same cvar at the era playbooks on the
// maps that have those (a bot style change sets it again), and no map has both. Off a mode book's map it's theirs (a
// "mode" left from the map before is cleared)
mode_books_follow()
{
	new p = get_cvar_pointer("bot_ls_plans_fallback")
	if (!p)
		return
	new v[32]
	get_pcvar_string(p, v, charsmax(v))
	if (g_ModeBook && !equal(v, LS_MODE_BOOK))
		set_pcvar_string(p, LS_MODE_BOOK)
	else if (!g_ModeBook && equal(v, LS_MODE_BOOK))
		set_pcvar_string(p, "")
}

public task_now()
{
	mode_books_follow()
	pending_suggestions()
	prelive_calls()
	if (!g_pNowT || !g_pNowCT || !g_pPlans)
		return
	for (new t = 1; t <= 2; t++)
	{
		new v[96]
		if (g_pDone[t])
			get_pcvar_string(g_pDone[t], v, charsmax(v))
		// "<serial> <won> <name>"
		new at = contain(v, " ")
		if (at > 0 && str_to_num(v) != g_Done[t])
		{
			g_Done[t] = str_to_num(v)
			new bool:won = v[at + 1] == '1'
			if (v[at + 2] == ' ')
				record(t, won, v[at + 3])
		}
		new now[48]
		get_pcvar_string(t == 1 ? g_pNowT : g_pNowCT, now, charsmax(now))
		if (equal(now, g_Last[t]))
			continue
		copy(g_Last[t], charsmax(g_Last[]), now)
		// (one a person called needs no telling: it starts with a "!"; and on a pub nobody names it)
		if (!now[0] || now[0] == '!' || !plan_names_said())
			continue
		new bots[32], nb, people
		for (new i = 1; i <= MaxClients; i++)
		{
			if (!is_user_connected(i) || get_user_team(i) != t)
				continue
			if (!is_user_bot(i))
				people++
			else if (is_user_alive(i))
				bots[nb++] = i
		}
		if (!people || !nb)
			continue
		new line[48]
		copy(line, charsmax(line), now)
		strtolower(line)
		// (typed as ever, put off till it can be; also said on the mic when it can be: the pack has the common plans' names)
		new who = bots[random(nb)]
		if (LibraryExists("gm_botvoice", LibType_Library))
			botvoice_say(who, line, 1, "en", 1)
		ls_bot_say(who, true, line)
	}
}

// One more round of a plan, in the map's file (a new file put in its place, so it's never half written)
record(team, bool:won, const plan[])
{
	new map[64], name[48], path[160], tmp[168]
	get_mapname(map, charsmax(map))
	for (new i = 0; map[i]; i++)
		if (!isalnum(map[i]) && map[i] != '_' && map[i] != '-' && map[i] != '.')
			map[i] = '_'
	clean(name, charsmax(name), plan)
	if (!name[0] || map[0] == '.')
		return
	get_datadir(path, charsmax(path))
	add(path, charsmax(path), "/gamemodes/plans")
	if (!dir_exists(path))
		mkdir(path)
	format(path, charsmax(path), "%s/%s.txt", path, map)
	formatex(tmp, charsmax(tmp), "%s.part", path)

	new const SIDE[][] = { "", "t", "ct" }
	new Array:lines = ArrayCreate(96)
	new runs, wins, line[96]
	new f = fopen(path, "rt")
	if (f)
	{
		while (ArraySize(lines) < MAX_RECORDS && fgets(f, line, charsmax(line)))
		{
			trim(line)
			new side[4], a[12], b[12]
			new at = argparse(line, 0, side, charsmax(side))
			at = at >= 0 ? argparse(line, at, a, charsmax(a)) : -1
			at = at >= 0 ? argparse(line, at, b, charsmax(b)) : -1
			if (at < 0 || !line[at])
				continue
			while (line[at] == ' ')
				at++
			if (equal(side, SIDE[team]) && equal(line[at], name))
			{
				runs = max(0, str_to_num(a))
				wins = clamp(str_to_num(b), 0, runs)
				continue
			}
			if (line[at] && (equal(side, "t") || equal(side, "ct")))
				ArrayPushString(lines, line)
		}
		fclose(f)
	}
	// (the latest first: with too many, the one not used for longest goes)
	f = fopen(tmp, "wt")
	if (f)
	{
		fprintf(f, "%s %d %d %s^n", SIDE[team], runs + 1, wins + (won ? 1 : 0), name)
		for (new i = 0; i < min(ArraySize(lines), MAX_RECORDS - 1); i++)
		{
			ArrayGetString(lines, i, line, charsmax(line))
			fprintf(f, "%s^n", line)
		}
		fclose(f)
		if (file_exists(path))
			delete_file(path)
		rename_file(tmp, path, 1)
	}
	ArrayDestroy(lines)
}

// Your bot friends go along with your call more than the others (not when everyone always
// listens): each friend on your side gets a better chance, never a sure one, and the brain still
// leaves out one that can't (an order, a stunt, the VIP). The brain reads bot_ls_plan_friends
// "<odds> <id> <id> ..." with the call (an older brain without it: everyone at the team's odds)
friend_odds(id, team, odds)
{
	new pf = get_cvar_pointer("bot_ls_plan_friends")
	if (!pf)
		return
	new list[128]
	if (odds < 100 && LibraryExists("gm_people", LibType_Library) && people_you() == id)
	{
		new fodds = min(97, odds + (100 - odds) * 55 / 100)
		formatex(list, charsmax(list), "%d", fodds)
		new n
		for (new b = 1; b <= MaxClients; b++)
			if (is_user_connected(b) && is_user_bot(b) && get_user_team(b) == team && people_is_friend(b) == 1)
			{
				add(list, charsmax(list), fmt(" %d", b))
				n++
			}
		if (!n)
			list[0] = 0
	}
	set_pcvar_string(pf, list)
}
