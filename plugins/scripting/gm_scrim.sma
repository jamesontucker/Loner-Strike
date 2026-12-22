/*
	gm_scrim - the "Match (5v5)" game mode: scrims and pick-up games.

	Warmup: free respawns and $16000 until enough players type /ready (or an admin
	  types /start). The HUD shows how many are ready.
	Knife round (optional): knives only; the winners vote to stay or switch sides.
	Live: first to more than half of gm_scrim_maxrounds (MR15 = 30 rounds, MR12 = 24).
	  Teams swap sides (and scores) at half-time. With overtime on, a tie plays MR3
	  blocks with $10000: first to 4 of 6 rounds, swapping after 3.
	Each round starts with the score in chat ("CT 7 - 5 T"); the scoreboard shows the
	  match score, not the game's own (which restarts at half-time).
	Pauses: /pause by a team's captain (a team gets gm_scrim_pauses per match) or an
	  admin. It starts at the next freeze time and holds the whole game (the engine's
	  pause) until /unpause by that team's captain or an admin, or by anyone once
	  gm_scrim_pausetime seconds have passed. Captain: on each team, the player who
	  typed /ready first (else the first human on the team).
	Admin (flag c, or the listen-server host): /start, /restart (the match from 0-0),
	  /warmup (stop the match).
	Results: data/gamemodes/matches.json, one JSON object per line: date, map, both
	  teams' players and scores. data/gamemodes/scrim_status.json (gm_scrimstatus)
	  is the live state for the app.
	Bots: gm_scrim_bots 0 removes them (bot_quota 0); 1 (default) leaves them to the
	  game's own bot settings, like every other mode. Bots count as ready. Hooks use RegisterHamPlayer,
	  so Condition Zero bots (another class) are covered.

	Bot economy (gm_scrim_boteco 1): each live round a team of bots decides like a
	  team of people would: full buy when it can afford rifles and armour, a save
	  ("eco") when it can't, and sometimes a force buy when a save would lose the
	  match anyway. Bots can't be told what to buy, so on a save their money is
	  capped for the buy time (pistol and armour money) and given back after, less
	  what they spent. A bot calls it in team chat now and then.

	Career nights (Loner-Strike's Career mode; not CZ's own Career, Tour of Duty): when the app
	  starts the game with +localinfo ls_career <id> and data/gamemodes/career_match.ini has the
	  same id, this map is that night: both clans' players are added by name to their sides (no
	  quota bots, no renames), the person stays on their clan's side, the rounds and rules come
	  from the file (a scrim can play all of its rounds), and the end writes career_result.json
	  (per player: kills, deaths, headshots, damage, opening duels, clutches, multi-kills, plants,
	  defuses; per round: who won, on which side, how, each side's buy; every kill with its round
	  time and where the two stood). career_live.json is the same, so far, after every round
	  (complete 0): a night that stops can start again from it (resume=, the crash rule).
	Co-op Career (career_match.ini host=, humans=, spectators=): up to five people on your clan, the
	  host and up to four friends; see "co-op Career" below. Without those keys a night is as above.
	Settings: data/gamemodes/scrim.cfg (written by the app), re-read with gm_scrimreload.
	Server commands: gm_scrimreload, gm_scrimstatus, gm_scrim <start|restart|warmup|pause|unpause>
	Cvars: gm_scrim_maxrounds, gm_scrim_overtime, gm_scrim_knife, gm_scrim_bots,
	       gm_scrim_players, gm_scrim_pauses, gm_scrim_pausetime
*/

#include <amxmodx>
#include <ls_cmd>
#include <ls_lang>
#include <amxmisc>
#include <cstrike>
#include <fun>
#include <fakemeta>
#include <hamsandwich>
#include <ls_hudplan>
#include <ls_botsay>

// gm_botvoice (optional): a bot's chat line also said on the mic when it can be (the voice pack's clip, else a live
// line); call 1: a caller's call (buys, rotate, spots), said whenever it can be (2.0: prebaked calls, pack 2e). Typed
// either way (bot_line)
native botvoice_say(id, const text[], team, const lang[] = "", call = 0)
// gm_trail (optional): a person's part of the plan now - the overlay's "You" line
native trail_info(id, plan[], plen, part[], partlen, place[], placelen)

#define PLUGIN  "Match mode"
#define VERSION "1.0"
#define AUTHOR  "gamemodes"

#define TAG          "^4[Match]^1"
#define TASK_HUD     7600
#define TASK_RESPAWN 7700
#define TASK_STRIP   7800
#define TASK_START   7900
#define TASK_VOTE    7950
#define TASK_NEXT    7960
#define TASK_PAUSABLE 7980
// overtime: each block's start money and rounds a half (the Match page: gm_scrim_ot_money, gm_scrim_ot_half;
// a Career night always plays $10000 and MR3)
#define OT_MONEY     ot_money()
#define OT_HALF      ot_half()
#define MAX_ROSTER   16

enum { PH_NONE, PH_WARMUP, PH_KNIFE, PH_VOTE, PH_LIVE, PH_OVER }
new const PHASE_NAME[][] = { "none", "warmup", "knife", "vote", "live", "over" }

// Cvars changed for warmup and the knife round, put back when the match goes live
new const OVERRIDE[][] = { "mp_round_infinite", "mp_buy_anywhere", "mp_freezetime", "mp_friendlyfire", "mp_weapons_allow_map_placed", "mp_give_player_c4" }
new g_Live[sizeof OVERRIDE][16], bool:g_HaveLive
// what this plugin last set each one to: a different value means the menu or the app changed it
new g_Set[sizeof OVERRIDE][16], bool:g_HaveSet[sizeof OVERRIDE]

new g_pMaxRounds, g_pOvertime, g_pKnife, g_pBots, g_pPlayers, g_pPauses, g_pPauseTime
new g_DataDir[128], g_Hud, g_MsgTeamScore
new bool:g_Career

// ---- a Career night (career_match.ini; see the top) -----------------------------------------
#define TASK_LSC      7990
#define LSC_BOTS      6
#define LSC_MAXP      16
#define LSC_MAXR      48
new bool:g_Lsc, g_LscId[48], g_LscKind[12], g_LscMax, bool:g_LscAll, bool:g_LscKnife, bool:g_LscOt
// a person's own model on a side (career_match.ini "look=<name in the game>,<ct model>,<t model>"; you:
// "lookyou=<ct>,<t>"; persona.rs): ahead of the clan's, set on every spawn. Precached here, so whoever
// joins downloads them. A model that isn't there is the clan's (or the game's own), as before.
#define LSC_LOOKS 16
new g_LookName[LSC_LOOKS][32], g_LookModel[LSC_LOOKS][2][32], g_LookCount
new g_LookYou[2][32]
// a model we set on him (to put the game's own back on a side where he has none)
new bool:g_LookSet[33]
// (plans=1: the app wrote the night's two plan files, maps/<map>.career_a.lsp with the first clan on T
// and career_b with it on CT; the brain is pointed at the right one whenever the sides change)
new bool:g_LscPlans
// (a Career night's round time in minutes, 0: the server's own; the server's own is put back at the end)
new Float:g_LscRoundTime
new Float:g_OldRoundTime = -1.0
// the server's name tonight ("bH vs SR - scrim"), for the scoreboard; "" keeps the server's own
new g_LscHost[64]
// caller=: your clan's in-game leader (a bot's name; "" you call); youpos=: your starting position
// (entry, awp, support, lurk, anchor). The brain gives your group to you and the caller tells you
// where (bot_ls_caller, bot_ls_you_kind); its mid-round calls (rotate) are said in team chat.
#define TASK_LSC_CALLS 7996
new g_LscCaller[32], g_LscYouPos[12], g_LscYouSerial, g_LscCallSerial, g_LscTrust = 50
// knows=1: the app wrote maps/career.knows (how well each player knows each plan: the brain's
// bot_ls_knows). kind=dryrun: a dry run, the other side stands still unarmed and can't be hurt
new bool:g_LscKnows
// each round, your clan's practice record (the brain's ls_plan_rec_<side>): meetings made, timed
// out, throws, missed
new g_RRec[LSC_MAXR][4]
// each round: whether you went where the caller sent you (-2 no call, -1 not judged, 0 no, 1 yes), and where
new g_RYou[LSC_MAXR], g_RYouAt[LSC_MAXR][28]
// when the person may be joined up to their side next (lsc_warmup_tick)
new Float:g_LscJoinTry[33]
// the clan the person plays for (0 or 1; -1: nobody plays, the bots alone)
new g_LscHuman = -1
new g_LscName[2][48], CsTeams:g_LscStart0
new g_LscBots[2][LSC_BOTS][32], g_LscBotN[2], g_LscAdds, Float:g_LscAllInAt
// the match team (gm_scrim's 0/1) career team 0 is, from when the match goes live
new g_LscOf0
// stats, by name (a player who leaves and comes back keeps theirs)
new g_StName[LSC_MAXP][32], g_StTeam[LSC_MAXP], bool:g_StBot[LSC_MAXP], g_StN
new g_StK[LSC_MAXP], g_StD[LSC_MAXP], g_StHs[LSC_MAXP], g_StDmg[LSC_MAXP], g_StOk[LSC_MAXP], g_StOd[LSC_MAXP]
new g_StClutch[LSC_MAXP], g_StK3[LSC_MAXP], g_StK4[LSC_MAXP], g_StK5[LSC_MAXP], g_StPlant[LSC_MAXP], g_StDefuse[LSC_MAXP]
new g_StTk[LSC_MAXP], g_StRounds[LSC_MAXP]
new g_RoundK[33], bool:g_FirstBlood, Float:g_PreHp[33]
// a live round of the night is being played: from its start to its end. Kills and damage outside
// (the second before the going-live restart, between a round's end and the next, the half-time
// restart, after the night's over) don't count: an extra opening duel came from one of those
new bool:g_LscInRound
// this round's last one standing per side (1 T, 2 CT) and how many enemies were left then
new g_ClutchBy[3], g_ClutchVs[3]
// rounds: the career team that won (-1 a draw), the side it won on (1 T, 2 CT), how
new g_RWin[LSC_MAXR], g_RSide[LSC_MAXR], g_RWhy[LSC_MAXR], g_RClutch[LSC_MAXR], g_RClutchVs[LSC_MAXR], g_RN, g_Why
// a round that ended with the clans mixed across the sides (N-01): the app never takes the night's
// result from it on as a real one (it goes on from the last good round)
new bool:g_RMixed[LSC_MAXR]
// rounds voided in a row because the clans were mixed (put right at each freeze; past LSC_MIXED_MAX
// a round counts, marked "mixed", and the app takes the night from the last good round)
new g_LscMixedRun
#define LSC_MIXED_MAX 3
// lsc_live has worked out which match team each clan is (g_LscOf0): until then (going live, a
// resumed night's second half) a clan's side is where its players stand, not g_Side0's
new bool:g_LscSidesKnown
enum { WHY_NONE, WHY_ELIM, WHY_BOMB, WHY_DEFUSE, WHY_TIME, WHY_RESCUE, WHY_DRAW }
new const WHY_NAME[][] = { "", "elim", "bomb", "defuse", "time", "rescue", "draw" }
// every kill this night: round, seconds into it, killer and victim (stat lines), where each stood,
// a headshot, the weapon
#define LSC_MAXK      480
new g_KN, g_KRound[LSC_MAXK], Float:g_KTime[LSC_MAXK], g_KBy[LSC_MAXK], g_KOf[LSC_MAXK], g_KPos[LSC_MAXK][6], bool:g_KHs[LSC_MAXK], g_KGun[LSC_MAXK][12]
new Float:g_LscRoundAt
// each round's buys (gm_scrim's bot economy call for each side: 0 buy, 1 save, 2 force)
new g_RBuyT[LSC_MAXR], g_RBuyCT[LSC_MAXR]
// the plan each side began the round with (the brain's ls_plan_t / ls_plan_ct; "" none): scouting
new g_RPlan[LSC_MAXR][2][40]
// each side's plan this round as last seen (the brain clears ls_plan_<side> when a plan is dropped:
// after the plant, half the team down; the round still began with it)
#define TASK_LSC_PLANS 7997
new g_LscSeenPlan[2][40]
// resume=: the score and rounds a night starts from again (crash rule: everyone at $4500)
new g_LscResume[3], bool:g_LscResuming, bool:g_LscResumeMoney
// cvars a Career night holds where they are: the same named players all match long
new const LSC_FIX[][] = { "gm_regulars", "0", "gm_clans", "0", "gm_botjoin", "0", "gm_botvotes", "0", "gm_churn", "0",
	"mp_autoteambalance", "0", "mp_limitteams", "0", "bot_quota_mode", "normal", "bot_join_after_player", "0", "bot_auto_vacate", "0",
	// (a night ends when the match does: no rotation, votes or time limit)
	"mp_timelimit", "0", "gm_rtv", "0", "gm_modevote", "0", "gm_modevote_every", "0" }
// the game was started for a Career night (localinfo) that isn't this one: said in chat
new bool:g_LscMissed
// How the night's game ended, for the app's crash check (career/crash.rs), in career_live.json's
// "end": "" still on (or gone without a word: killed, crashed, the power went), "left" (the person
// left the server), "shutdown" (the server shut down cleanly: disconnect, quit, the window closed),
// "fatal" (the engine's Sys_Error, its text in "fatal"). Only once the night has gone live.
new bool:g_LscLive, g_LscEnd[12], g_LscFatal[160]
// what the live file last said of your side's plan and your part (lsc_plan_follow: written again when they change)
new g_LscPlanSaid[200]
// the teams as the match started (lsc_lineup_note): 1 each clan on its own side, 0 not, -1 not yet;
// each side's names (CT, T) as JSON strings
new g_LscLineupOk = -1, g_LscLineupSide[2][420]

// ---- co-op Career (career_match.ini host=, humans=, spectators=) ---------------------------------
// Up to five people play on your clan: the host (the person above: human=, youpos=; host=<SteamID>,
// or the listen server's own player, or whoever joins from this computer: 127.x) and up to four friends, humans=<SteamID>|<game name>|<pos>;... Each friend's game name is forced for
// the night (BotProfile_Career.db has a profile by that name, for a stand-in). Anyone else watches
// (spectators=1) or is kicked. Warmup waits for the people (peoplewait= seconds, 300; then a friend
// who isn't there plays as a bot). A person who drops mid-match: the game pauses at the next freeze
// time for up to 3 minutes (holdsecs=); not back by then, a stand-in bot by their name plays on (a friend's; the
// host has none), and leaves again when they come back. The brain gives each person their own group
// (bot_ls_people "<name>/<pos>,...": who's here, the host first; ls_you_<side>_<i> back), the caller
// tells each of them where by name, and each is judged every round ("people", "yous", "dropped" in
// the result). holdsecs=<n>: the drop hold's wait (180). The app sends "gm_scrim holdcheck" over rcon every
// 5 s on a co-op night, so the hold ends on time while the game is paused (tasks don't run then; an
// engine forward is a second way). debugpeople=<bot>/<pos>,... (bench tests only): bots of bots0 counted as people for
// the calls and the judging (the brain's bot_ls_people_bots); debugdrop=1: kicking one of them is a drop
#define LSC_PEOPLE    5
#define LSC_ROLE_SPEC 9
#define TASK_LSC_KICK  8300
#define TASK_LSC_NAME  8350
#define TASK_LSC_KEEP  8460
#define TASK_LSC_SAY   8400
#define TASK_LSC_GLHF  8500   // + the bot's id: its gl hf as a Career match begins
enum { PS_ABSENT, PS_HERE, PS_DROPPED, PS_STANDIN }
new bool:g_LscCoop, bool:g_LscSpecs, g_LscHostAuth[44]
// hostwatch=1: the host coaches from the side (his role in the career is Coach): he's tonight's person 0
// as ever (his clan's Timeout and calls are his), but he watches; the friends play (COOP-1)
new bool:g_LscHostWatch
// hostlocal=1: whoever joins from this computer is the host (the app's own game always does). 0 when
// friends come in through a tunnel agent on this computer (playit): they'd all look local then
new bool:g_LscHostLocal = true
// the people: 0 the host (his own game name once he's here), then the friends in humans= order, then
// debugpeople's bots
new g_LscPN, g_LscPName[LSC_PEOPLE][32], g_LscPAuth[LSC_PEOPLE][44], g_LscPPos[LSC_PEOPLE][12], bool:g_LscPBot[LSC_PEOPLE]
new g_LscPState[LSC_PEOPLE], g_LscPId[LSC_PEOPLE], g_LscPWaitFrom[LSC_PEOPLE]
// each player slot's part tonight: -1 not known yet, 0-4 a person, LSC_ROLE_SPEC a spectator
new g_LscRole[33] = { -1, ... }
// the brain's slots (bot_ls_people's order): the person in each (-1 none), the last serial seen, and the
// one told this round (0 none)
new g_LscSlotP[LSC_PEOPLE] = { -1, ... }, g_LscSlotSerial[LSC_PEOPLE], g_LscSlotTold[LSC_PEOPLE]
// who dropped: name, the round (the log's: 0 the night's first), 0 left on purpose / 1 timed out
#define LSC_MAXDROP 16
new g_DropN, g_DropName[LSC_MAXDROP][32], g_DropRound[LSC_MAXDROP], g_DropWhy[LSC_MAXDROP]
// the drop hold (the game's pause, for a person who dropped): on, since when, the forward that runs
// while the game is paused (tasks don't); and one wanted once another pause is over
new bool:g_LscHold, g_LscHoldAt, g_LscHoldFwd, g_LscBeatAt, bool:g_LscHoldNext
new Float:g_LscWarmAt, g_LscPeopleWait = 300, Float:g_LscSayPeopleAt, Float:g_LscSayNext
// holdsecs=: how long the drop hold waits (180, 10-600); the minutes left last said. debugdrop=1 (bench
// tests only): a debugpeople bot that's kicked counts as a person who dropped
new g_LscHoldSecs = 180, g_LscHoldMins, bool:g_LscDebugDrop
// each round, each person's call (like g_RYou) and where
new g_RYous[LSC_MAXR][LSC_PEOPLE], g_RYousAt[LSC_MAXR][LSC_PEOPLE][28]
// (solo: the serial of your call when the round began; a round with no new call has none)
new g_LscYouSerialAt

// One of tonight's people (co-op)
lsc_is_person(p)
{
	return g_LscRole[p] >= 0 && g_LscRole[p] < LSC_PEOPLE
}

// One of tonight's people who plays: not the host when he coaches from the side (hostwatch=1)
lsc_plays(p)
{
	return lsc_is_person(p) && !(g_LscHostWatch && g_LscRole[p] == 0)
}

new g_Phase = PH_NONE
new bool:g_Ready[33], g_ReadyOrder[33], g_ReadyCount

// Live match. Team 0 is the team that was CT when the match went live.
new g_Score[2], CsTeams:g_Side0, g_Rounds, g_Half, g_MaxRounds, bool:g_OtOn
new bool:g_InOt, g_OtRound, g_OtBase[2], g_OtBlock
new bool:g_RoundOver, bool:g_IgnoreEnd, bool:g_InFreeze, bool:g_AnnounceLive
// Career game feel (gm_careerfeel): lo3 restarts still to come
new g_Lo3Left, bool:g_FeelEnd
// the round "Round N of M" was last said for (a round said once: never in live-on-three's restarts, nor again when
// a round restarts; winfix r65b saw "Round 1 of 24" six times)
new g_RoundSaid = -1
// the night's result is written: the next map in this game process isn't a Career night any more
// (the app's next start, Quick play or any mode, may reuse the running game; +localinfo stays
// for the whole process, so it's emptied when this map ends)
new bool:g_LscFinished
#define TASK_LO3 7985
new g_StartMoney[16], bool:g_MoneyChanged
new g_Roster[2][MAX_ROSTER][32], g_RosterN[2]

// Knife round vote
new CsTeams:g_VoteSide, g_Vote[33], g_VoteMenus[33] = { -1, ... }

// Pauses
// bot economy: what each side does this round, and bots' money held back on a save
enum { BUY_FULL, BUY_ECO, BUY_FORCE }
#define TASK_BOTMONEY 6301
#define TASK_CALLBUY  6310
new g_pBotEco, g_pLast, g_SideBuy[3], g_Held[33], g_Cap[33]
new g_pOtMoney, g_pOtHalf
// each side's buy this round for Loner-Strike's bot brain (gm_scrim_buy_t / _ct: 0 buy, 1 save, 2 force)
new g_pBuySide[3]
new g_PausesLeft[2], bool:g_PausePending, g_PauseTeam = -1, bool:g_Paused, g_PausedAt, g_PauseBy[32]

set_phase(ph)
{
	g_Phase = ph
	set_cvar_num("gm_scrim_phase", ph == PH_OVER ? PH_NONE : ph)
	if (ph != PH_LIVE)
		lsc_plans_hold(false)
	if (ph != PH_LIVE && ph != PH_OVER && get_cvar_pointer("gm_scrim_score"))
		set_cvar_string("gm_scrim_score", "")
}

// A Career night's going-live restarts (LIVE on 3) aren't rounds: the brain's plans are held off through them,
// so it picks once, for the round that counts. (2026-12-18: each restart drew a new plan - an anti-eco on the
// pistol round among them - and the person was told three different jobs in 20 s.) Put back as that round
// begins, as a night ends, and when the plugin goes
new g_LscPlansHeld = -1

lsc_plans_hold(bool:hold)
{
	new p = get_cvar_pointer("bot_ls_plans")
	if (!p)
		return
	if (hold && g_LscPlansHeld < 0)
	{
		g_LscPlansHeld = get_pcvar_num(p)
		set_pcvar_num(p, 0)
	}
	else if (!hold && g_LscPlansHeld >= 0)
	{
		set_pcvar_num(p, g_LscPlansHeld)
		g_LscPlansHeld = -1
	}
}

public plugin_natives()
{
	set_native_filter("scrim_native_filter")
}

public scrim_native_filter(const name[], index, trap)
{
	return (!trap && (equal(name, "botvoice_", 9) || equal(name, "trail_", 6))) ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

// A bot's line: always typed through ls_botsay.inc (put off while too soon after his last line, tried again if the
// game didn't take it: the chat keeps the caller's answers and calls for everyone, the nights check them there), and
// also said on the mic when gm_botvoice can (call: its pack clip or a live line)
bot_line(id, bool:team, const text[], bool:call)
{
	if (LibraryExists("gm_botvoice", LibType_Library))
		botvoice_say(id, text, team ? 1 : 0, "en", call ? 1 : 0)
	ls_bot_say(id, team, text)
}

public plugin_init()
{
	ls_register_dictionaries()
	register_plugin(PLUGIN, VERSION, AUTHOR)
	// other plugins read this (gm_extras leaves warmup alone); a new map starts with no match
	set_pcvar_num(register_cvar("gm_scrim_phase", "0"), PH_NONE)
	g_pMaxRounds = register_cvar("gm_scrim_maxrounds", "30")
	g_pOvertime  = register_cvar("gm_scrim_overtime", "1")
	g_pKnife     = register_cvar("gm_scrim_knife", "1")
	g_pBots      = register_cvar("gm_scrim_bots", "1")
	g_pBotEco    = register_cvar("gm_scrim_boteco", "1")
	g_pOtMoney   = register_cvar("gm_scrim_ot_money", "10000")
	g_pOtHalf    = register_cvar("gm_scrim_ot_half", "3")
	// (1 on a half's last round or a match point: money won't carry over, so the bots buy what they can and the
	// brain's books take their "last" plans; the brain reads it since the match keeps mp_maxrounds at 0)
	g_pLast      = register_cvar("gm_scrim_last", "0")
	g_pBuySide[1] = register_cvar("gm_scrim_buy_t", "0")
	g_pBuySide[2] = register_cvar("gm_scrim_buy_ct", "0")
	g_pPlayers   = register_cvar("gm_scrim_players", "10")
	g_pPauses    = register_cvar("gm_scrim_pauses", "2")
	g_pPauseTime = register_cvar("gm_scrim_pausetime", "60")
	// 1 on a Career night (gamemodes tells the app, which locks Play's controls)
	set_pcvar_num(register_cvar("gm_scrim_career", "0"), 0)
	// the match's round and each side's match score for other plugins (gm_botchat's AI prompt): "<round> <ct> <t>
	// <rounds>", "" when no match is on. The engine's own counts take in the warmup and the going-live restarts,
	// and start over at half-time
	set_pcvar_string(register_cvar("gm_scrim_score", ""), "")

	register_srvcmd("gm_scrimreload", "srv_reload")
	register_srvcmd("gm_scrimstatus", "srv_status")
	register_srvcmd("lsc_looks", "srv_looks")
	register_srvcmd("gm_scrim", "srv_scrim")

	say_cmd("ready", "cmd_ready")
	say_cmd("r", "cmd_ready")
	say_cmd("notready", "cmd_notready")
	say_cmd("unready", "cmd_notready")
	say_cmd("start", "cmd_start")
	say_cmd("forcestart", "cmd_start")
	say_cmd("pause", "cmd_pause")
	say_cmd("unpause", "cmd_unpause")
	say_cmd("resume", "cmd_unpause")
	say_cmd("restart", "cmd_restart")
	say_cmd("warmup", "cmd_warmup")
	say_cmd("score", "cmd_score")
	say_cmd("stay", "cmd_stay")
	say_cmd("switch", "cmd_switch")
	say_cmd("match", "cmd_help")
	// co-op Career: spectators stay spectators, people stay on their clan's side
	register_clcmd("jointeam", "cmd_lsc_jointeam")
	register_clcmd("chooseteam", "cmd_lsc_jointeam")
	register_menucmd(register_menuid("Team_Select", 1), 1023, "menu_lsc_team")

	// RegisterHamPlayer also covers Condition Zero bots (a different class)
	RegisterHamPlayer(Ham_Spawn, "fw_spawn_post", 1)
	RegisterHamPlayer(Ham_Killed, "fw_killed_post", 1)
	RegisterHam(Ham_Touch, "weaponbox", "fw_touch_weapon")
	RegisterHam(Ham_Touch, "armoury_entity", "fw_touch_weapon")

	register_event("HLTV", "ev_newround", "a", "1=0", "2=0")
	register_logevent("ev_round_start", 2, "1=Round_Start")
	register_event("SendAudio", "ev_twin", "a", "2&%!MRAD_terwin")
	register_event("SendAudio", "ev_ctwin", "a", "2&%!MRAD_ctwin")
	register_event("SendAudio", "ev_draw", "a", "2&%!MRAD_rounddraw")
	register_event("TeamInfo", "ev_teaminfo", "a")
	g_MsgTeamScore = get_user_msgid("TeamScore")
	register_message(g_MsgTeamScore, "msg_teamscore")
	// a Career night's numbers
	register_event("DeathMsg", "ev_lsc_death", "a")
	RegisterHamPlayer(Ham_TakeDamage, "fw_lsc_damage_pre", 0)
	RegisterHamPlayer(Ham_TakeDamage, "fw_lsc_damage_post", 1)
	register_event("TextMsg", "ev_lsc_why", "a", "2&#Target_Bombed", "2&#Bomb_Defused", "2&#Target_Saved", "2&#CTs_Win",
		"2&#Terrorists_Win", "2&#All_Hostages_Rescued", "2&#Hostages_Not_Rescued", "2&#Round_Draw")
	register_logevent("ev_lsc_planted", 3, "2=Planted_The_Bomb")
	// the engine's fatal error (Sys_Error), said to the game DLL before the game closes
	register_forward(FM_Sys_Error, "fw_lsc_sys_error")
	register_logevent("ev_lsc_defused", 3, "2=Defused_The_Bomb")

	get_datadir(g_DataDir, charsmax(g_DataDir))
	add(g_DataDir, charsmax(g_DataDir), "/gamemodes")
	g_Hud = CreateHudSyncObj()
}

say_cmd(const name[], const handler[])
{
	register_clcmd(fmt("say /%s", name), handler)
	register_clcmd(fmt("say_team /%s", name), handler)
	register_clcmd(fmt("say .%s", name), handler)
	register_clcmd(fmt("say_team .%s", name), handler)
}

public plugin_cfg()
{
	// Tour of Duty missions play as designed (same check as the other plugins)
	new pass[64], team[8]
	get_cvar_string("sv_password", pass, charsmax(pass))
	get_cvar_string("humans_join_team", team, charsmax(team))
	g_Career = pass[0] && (equali(team, "CT") || equali(team, "T"))
	if (g_Career)
		return
	g_Lsc = lsc_load()
	set_cvar_num("gm_scrim_career", g_Lsc ? 1 : 0)
	// a Career night has only its own players: none from a saved bot count (Quick play's) in the
	// seconds before lsc_begin (gamemodes keeps it at 0 too: career_clean)
	if (g_Lsc)
		set_cvar_num("bot_quota", 0)
	// (not a Career night, or one without plan files: the map's own plans)
	if (!g_Lsc || !g_LscPlans)
		lsc_plans()
	// The Game Mode Menu puts the mode's and the saved settings back at 4 seconds
	set_task(6.0, "task_begin")
}

public plugin_end()
{
	// a night's result still waiting for its moment goes now; else how the night's game ended
	if (g_Lsc && task_exists(TASK_LSC + 1))
	{
		remove_task(TASK_LSC + 1)
		lsc_write_result()
	}
	else
		lsc_note_end("shutdown")
	if (g_OldRoundTime >= 0.0)
		set_cvar_float("mp_roundtime", g_OldRoundTime)
	restore_live()
	restore_money()
	// a Career night's cvars go back to what they were before it (the next game in this process,
	// Quick play or any mode, starts as if there had been no Career night)
	if (g_Lsc)
		lsc_restore_cvars()
	if (g_LscFinished)
		set_localinfo("ls_career", "")
	// the next mode isn't a match (cvars outlive the plugin)
	set_cvar_num("gm_scrim_phase", 0)
	set_cvar_num("gm_scrim_last", 0)
	set_cvar_num("gm_scrim_career", 0)
	set_cvar_string("gm_scrim_score", "")
	lsc_plans_hold(false)
}

public task_begin()
{
	// started for a Career night that didn't arrive: nobody should think this is it
	if (g_LscMissed)
		set_task(5.0, "task_lsc_missed", TASK_LSC + 2, _, _, "b")
	load_settings()
	if (g_Lsc)
		lsc_begin()
	else
		apply_bots()
	enter_warmup(false)
	set_task(1.0, "task_hud", TASK_HUD, _, _, "b")
}

load_settings()
{
	new path[160]
	formatex(path, charsmax(path), "%s/scrim.cfg", g_DataDir)
	// (its cvars set now, for what reads them right after: never exec + server_exec, which could
	// run a map change waiting in the queue inside this call - ls_cmd.inc)
	if (file_exists(path))
		ls_apply_cfg(path)
}

public srv_reload()
{
	if (g_Career || g_Lsc)
		return PLUGIN_HANDLED
	load_settings()
	apply_bots()
	server_print("[Match] settings reloaded")
	return PLUGIN_HANDLED
}

// gm_scrim <start|restart|warmup|pause|unpause|timeout>: the app's buttons (as an admin; timeout: the host's team's own)
public srv_scrim()
{
	if (g_Career || g_Phase == PH_NONE)
	{
		server_print("[Match] Not running.")
		return PLUGIN_HANDLED
	}
	new a[16]
	read_argv(1, a, charsmax(a))
	if (equal(a, "start"))        admin_start("@HOST@")
	else if (equal(a, "restart")) admin_restart("@HOST@")
	else if (equal(a, "warmup"))  admin_warmup("@HOST@")
	else if (equal(a, "pause"))   request_pause(0, -1, "@HOST@")
	else if (equal(a, "unpause")) do_unpause("@HOST@")
	else if (equal(a, "timeout")) host_timeout()
	else if (equal(a, "holdcheck"))
	{
		// (the app, over rcon every few seconds on a co-op night: rcon is still answered while the game is
		// paused, when tasks don't run, so a drop hold ends on time whatever the engine calls)
		lsc_hold_check()
		if (g_LscHold)
			server_print("[Match] hold: %d waiting, %d s in, game time %.1f", lsc_waiting(), get_systime() - g_LscHoldAt, get_gametime())
		else
			server_print("[Match] hold: off, game time %.1f", get_gametime())
		return PLUGIN_HANDLED
	}
	else                          server_print("[Match] Unknown action.")
	write_status()
	return PLUGIN_HANDLED
}

// a dictionary line in chat for one player or everyone (id 0), each in their own language
// (data/lang/loner_*.txt, SC_). @HOST@ in a value becomes "The host" in that language
// (only as the one who did something: "%s started the match.").
/* msg(0, ...) for a line with a count: each player gets the plural form of their language
 * (ls_pkey), the server console the server's. The line takes the count as its only value. */
msg_count(const base[], n)
{
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_bot(p))
			msg(p, ls_pkey(p, base, n), n)
	new tmpl[384], buf[384], key[48]
	copy(key, charsmax(key), ls_pkey(0, base, n))
	if (!ls_lookup(tmpl, charsmax(tmpl), key, LANG_SERVER))
		copy(tmpl, charsmax(tmpl), key)
	formatex(buf, charsmax(buf), tmpl, n)
	markers(LANG_SERVER, buf, charsmax(buf))
	server_print("[Match] %s", buf)
}

msg(id, const key[], any:...)
{
	new tmpl[384], buf[384], tag[48]
	for (new p = id ? id : 1; p <= (id ? id : MaxClients); p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		if (!ls_lookup(tmpl, charsmax(tmpl), key, p))
			copy(tmpl, charsmax(tmpl), key)
		vformat(buf, charsmax(buf), tmpl, 3)
		markers(p, buf, charsmax(buf))
		ls_lookup(tag, charsmax(tag), "SC_TAG", p)
		ls_chat_split(p, tag, buf)
	}
	if (id == 0)
	{
		if (!ls_lookup(tmpl, charsmax(tmpl), key, LANG_SERVER))
			copy(tmpl, charsmax(tmpl), key)
		vformat(buf, charsmax(buf), tmpl, 3)
		markers(LANG_SERVER, buf, charsmax(buf))
		server_print("[Match] %s", buf)
	}
}

markers(lang, buf[], len)
{
	static const MARK[][] = { "@HOST@" }
	static const KEY[][] = { "SC_HOST" }
	new t[64]
	for (new i = 0; i < sizeof MARK; i++)
	{
		if (contain(buf, MARK[i]) == -1)
			continue
		ls_lookup(t, charsmax(t), KEY[i], lang)
		replace_all(buf, len, MARK[i], t)
	}
}

bool:is_admin(id)
{
	// the listen-server host is player 1
	return (get_user_flags(id) & ADMIN_KICK) != 0 || (!is_dedicated_server() && id == 1)
}

bool:on_team(id)
{
	new CsTeams:t = cs_get_user_team(id)
	return t == CS_TEAM_T || t == CS_TEAM_CT
}

bool:is_human(id)
{
	return is_user_connected(id) && !is_user_bot(id) && !is_user_hltv(id)
}

// 0 or 1 (match team) for a side; sides are CS_TEAM_T / CS_TEAM_CT
team_of(CsTeams:side)
{
	return side == g_Side0 ? 0 : 1
}

side_score(CsTeams:side)
{
	return g_Score[team_of(side)]
}

// The captain: the player on that side who typed /ready first, else its first human
captain_of(CsTeams:side)
{
	new best = 0, order = 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_human(p) || cs_get_user_team(p) != side)
			continue
		if (g_ReadyOrder[p] && (!order || g_ReadyOrder[p] < order))
		{
			best = p
			order = g_ReadyOrder[p]
		}
		else if (!best)
			best = p
	}
	return best
}

score_line(out[], len)
{
	formatex(out, len, "CT %d - %d T", side_score(CS_TEAM_CT), side_score(CS_TEAM_T))
}

// ---------------------------------------------------------------------------
// Cvars for warmup and the knife round
// ---------------------------------------------------------------------------

save_live()
{
	if (g_HaveLive)
	{
		sync_live()
		return
	}
	for (new i = 0; i < sizeof OVERRIDE; i++)
	{
		g_HaveSet[i] = false
		if (get_cvar_pointer(OVERRIDE[i]))
			get_cvar_string(OVERRIDE[i], g_Live[i], charsmax(g_Live[]))
	}
	g_HaveLive = true
}

// A setting changed (Game Mode Menu, the app) while warmup or the knife round had it
// overridden is the new value for the match: keep it instead of putting the old one back
sync_live()
{
	new cur[16]
	for (new i = 0; i < sizeof OVERRIDE; i++)
	{
		if (!g_HaveSet[i] || !get_cvar_pointer(OVERRIDE[i]))
			continue
		get_cvar_string(OVERRIDE[i], cur, charsmax(cur))
		if (!equal(cur, g_Set[i]))
		{
			copy(g_Live[i], charsmax(g_Live[]), cur)
			g_HaveSet[i] = false
		}
	}
}

restore_live()
{
	if (!g_HaveLive)
		return
	sync_live()
	for (new i = 0; i < sizeof OVERRIDE; i++)
	{
		g_HaveSet[i] = false
		if (get_cvar_pointer(OVERRIDE[i]))
			set_cvar_string(OVERRIDE[i], g_Live[i])
	}
	g_HaveLive = false
}

set_if(const cvar[], const value[])
{
	if (!get_cvar_pointer(cvar))
		return
	if (g_HaveLive)
	{
		for (new i = 0; i < sizeof OVERRIDE; i++)
		{
			if (!equal(OVERRIDE[i], cvar))
				continue
			// a change made meanwhile is kept before this one overwrites it
			sync_live()
			copy(g_Set[i], charsmax(g_Set[]), value)
			g_HaveSet[i] = true
		}
	}
	set_cvar_string(cvar, value)
	// remember it as the engine stores it, so the comparison is like for like
	for (new i = 0; i < sizeof OVERRIDE; i++)
		if (g_HaveSet[i] && equal(OVERRIDE[i], cvar))
			get_cvar_string(cvar, g_Set[i], charsmax(g_Set[]))
}

ot_money()
	return (g_Career || g_Lsc || !g_pOtMoney) ? 10000 : clamp(get_pcvar_num(g_pOtMoney), 800, 16000)

ot_half()
	return (g_Career || g_Lsc || !g_pOtHalf) ? 3 : clamp(get_pcvar_num(g_pOtHalf), 1, 15)

// Overtime money, put back afterwards
set_ot_money()
{
	if (!g_MoneyChanged)
	{
		get_cvar_string("mp_startmoney", g_StartMoney, charsmax(g_StartMoney))
		g_MoneyChanged = true
	}
	set_cvar_num("mp_startmoney", OT_MONEY)
}

restore_money()
{
	if (!g_MoneyChanged)
		return
	set_cvar_string("mp_startmoney", g_StartMoney)
	g_MoneyChanged = false
}

// ---------------------------------------------------------------------------
// Bots
// ---------------------------------------------------------------------------

// gm_scrim_bots 0: people only. 1: the bots are the game's own bot settings (how many, and
// Fixed / Fill server / Per human), the same as in every other mode; the match doesn't
// change them. Coming back from people only puts the saved bot count back.
apply_bots()
{
	if (!get_cvar_pointer("bot_quota"))
		return
	if (!get_pcvar_num(g_pBots))
	{
		if (get_cvar_num("bot_quota") != 0)
			server_cmd("bot_quota 0")
		return
	}
	if (get_cvar_num("bot_quota") != 0)
		return
	// the saved count: Play's (global.cfg), then the one picked in game in this mode (mode_<id>.cfg)
	new path[160], mode[32]
	formatex(path, charsmax(path), "%s/global.cfg", g_DataDir)
	if (file_exists(path))
		server_cmd("exec ^"%s^"", path)
	formatex(path, charsmax(path), "%s/current.txt", g_DataDir)
	new f = fopen(path, "rt")
	if (f)
	{
		fgets(f, mode, charsmax(mode))
		fclose(f)
		trim(mode)
	}
	formatex(path, charsmax(path), "%s/mode_%s.cfg", g_DataDir, mode[0] ? mode : "match")
	if (file_exists(path))
		server_cmd("exec ^"%s^"", path)
}

// ---------------------------------------------------------------------------
// Warmup and ready
// ---------------------------------------------------------------------------

enter_warmup(bool:restart)
{
	remove_task(TASK_START)
	remove_task(TASK_VOTE)
	remove_task(TASK_NEXT)
	close_vote()
	set_phase(PH_WARMUP)
	g_Paused = false
	g_PausePending = false
	restore_money()
	arrayset(g_Ready, false, sizeof g_Ready)
	arrayset(g_ReadyOrder, 0, sizeof g_ReadyOrder)
	g_ReadyCount = 0
	save_live()
	set_if("mp_round_infinite", "1")
	set_if("mp_buy_anywhere", "1")
	set_if("mp_freezetime", "0")
	set_if("mp_friendlyfire", "0")
	set_if("mp_give_player_c4", "1")
	restore_one("mp_weapons_allow_map_placed")
	if (restart)
	{
		g_IgnoreEnd = true
		server_cmd("sv_restart 1")
	}
	else
		for (new p = 1; p <= MaxClients; p++)
			if (is_user_connected(p) && on_team(p) && !is_user_alive(p))
				queue_respawn(p, 1.0)
	msg_count("SC_WARMUP", needed())
}

restore_one(const cvar[])
{
	for (new i = 0; i < sizeof OVERRIDE; i++)
		if (equal(OVERRIDE[i], cvar) && g_HaveLive)
			set_if(cvar, g_Live[i])
}

// Ready players needed to start. People only: gm_scrim_players. With bots, the game's bot
// settings decide how many play, so it's everyone on a team (bots are always ready), at
// most gm_scrim_players and at least two.
needed()
{
	new want = clamp(get_pcvar_num(g_pPlayers), 1, MaxClients)
	if (!get_pcvar_num(g_pBots))
		return want
	new playing = 0
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_hltv(p) && on_team(p))
			playing++
	// (a Career night waits for its two lineups and its people, not for whoever has joined so far: "2 players
	// ready" while the bots were still coming in, 2026-12-18)
	if (g_Lsc)
		return clamp(max(playing, g_LscBotN[0] + g_LscBotN[1] + (g_LscHuman >= 0 ? (g_LscCoop && g_LscHostWatch ? g_LscPN - 1 : max(1, g_LscPN)) : 0)), 2, MaxClients)
	return clamp(playing, 2, max(want, 2))
}

// Ready players on a team; bots are always ready
ready_count()
{
	new n = 0
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_hltv(p) && on_team(p) && (is_user_bot(p) || g_Ready[p]))
			n++
	return n
}

public cmd_ready(id)
{
	if (g_Phase != PH_WARMUP)
		return PLUGIN_HANDLED
	if (!on_team(id))
	{
		msg(id, "SC_JOIN_TEAM")
		return PLUGIN_HANDLED
	}
	if (g_Ready[id])
	{
		msg(id, "SC_ALREADY_READY")
		return PLUGIN_HANDLED
	}
	g_Ready[id] = true
	g_ReadyOrder[id] = ++g_ReadyCount
	new name[32]
	get_user_name(id, name, charsmax(name))
	msg(0, "SC_READY", name, ready_count(), needed())
	check_ready()
	return PLUGIN_HANDLED
}

public cmd_notready(id)
{
	if (g_Phase != PH_WARMUP || !g_Ready[id])
		return PLUGIN_HANDLED
	g_Ready[id] = false
	g_Held[id] = g_Cap[id] = 0
	g_ReadyOrder[id] = 0
	new name[32]
	get_user_name(id, name, charsmax(name))
	msg(0, "SC_NOT_READY", name, ready_count(), needed())
	if (task_exists(TASK_START))
	{
		remove_task(TASK_START)
		msg(0, "SC_START_CANCELED")
	}
	return PLUGIN_HANDLED
}

check_ready()
{
	// (a Career night waits for all of its players)
	if (g_Phase != PH_WARMUP || task_exists(TASK_START) || (g_Lsc && lsc_missing()))
		return
	if (ready_count() >= needed())
	{
		msg(0, "SC_ALL_READY")
		set_task(5.0, "task_start", TASK_START)
	}
}

public task_start()
{
	if (g_Phase != PH_WARMUP)
		return
	start_match()
}

start_match()
{
	if (g_Lsc ? g_LscKnife : get_pcvar_num(g_pKnife) != 0)
		start_knife()
	else
		go_live(false)
}

public cmd_start(id)
{
	if (!is_admin(id))
	{
		msg(id, "SC_ADMIN_START")
		return PLUGIN_HANDLED
	}
	new name[32]
	get_user_name(id, name, charsmax(name))
	admin_start(name)
	return PLUGIN_HANDLED
}

admin_start(const who[])
{
	if (g_Phase != PH_WARMUP)
	{
		server_print("[Match] The match has already started.")
		return
	}
	remove_task(TASK_START)
	msg(0, "SC_STARTED", who)
	start_match()
}

// ---------------------------------------------------------------------------
// Knife round and the side vote
// ---------------------------------------------------------------------------

start_knife()
{
	set_phase(PH_KNIFE)
	save_live()
	set_if("mp_round_infinite", "0")
	set_if("mp_buy_anywhere", "0")
	set_if("mp_freezetime", "3")
	set_if("mp_friendlyfire", "0")
	set_if("mp_weapons_allow_map_placed", "0")
	set_if("mp_give_player_c4", "0")
	g_IgnoreEnd = true
	server_cmd("sv_restart 1")
	msg(0, "SC_KNIFE")
}

knife_won(CsTeams:side)
{
	set_phase(PH_VOTE)
	g_VoteSide = side
	arrayset(g_Vote, 0, sizeof g_Vote)
	new voters = 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_human(p) || cs_get_user_team(p) != side)
			continue
		show_vote(p)
		voters++
	}
	msg(0, side == CS_TEAM_CT ? "SC_KNIFE_WON_CT" : "SC_KNIFE_WON_T")
	if (feel_on())
	{
		new text[96]
		formatex(text, charsmax(text), "%L", LANG_SERVER, side == CS_TEAM_CT ? "SC_HUD_KNIFE_CTS" : "SC_HUD_KNIFE_TS")
		feel_hud(LSR_MATCH, LSP_HIGH, 0xFFDC50, voters ? 6.0 : 3.0, 2.0, text)
	}
	set_task(voters ? 15.0 : 3.0, "task_vote_end", TASK_VOTE)
}

show_vote(id)
{
	// each player's own, in their language
	if (g_VoteMenus[id] == -1)
	{
		new menu = menu_create(fmt("%L", id, "SC_VOTE_TITLE"), "menu_vote")
		menu_additem(menu, fmt("%L", id, g_VoteSide == CS_TEAM_CT ? "SC_STAY_CT" : "SC_STAY_T"), "1")
		menu_additem(menu, fmt("%L", id, g_VoteSide == CS_TEAM_CT ? "SC_SWITCH_T" : "SC_SWITCH_CT"), "2")
		menu_setprop(menu, MPROP_EXIT, MEXIT_NEVER)
		g_VoteMenus[id] = menu
	}
	menu_display(id, g_VoteMenus[id])
}

close_vote()
{
	for (new p = 1; p <= MaxClients; p++)
	{
		if (g_VoteMenus[p] == -1)
			continue
		new menu, newmenu
		if (is_human(p) && player_menu_info(p, menu, newmenu) && newmenu == g_VoteMenus[p])
			menu_cancel(p)
		menu_destroy(g_VoteMenus[p])
		g_VoteMenus[p] = -1
	}
}

public menu_vote(id, menu, item)
{
	if (item < 0 || g_Phase != PH_VOTE)
		return PLUGIN_HANDLED
	cast_vote(id, item == 0 ? 1 : 2)
	return PLUGIN_HANDLED
}

public cmd_stay(id)
{
	cast_vote(id, 1)
	return PLUGIN_HANDLED
}

public cmd_switch(id)
{
	cast_vote(id, 2)
	return PLUGIN_HANDLED
}

cast_vote(id, choice)
{
	if (g_Phase != PH_VOTE || cs_get_user_team(id) != g_VoteSide)
		return
	g_Vote[id] = choice
	new name[32]
	get_user_name(id, name, charsmax(name))
	for (new p = 1; p <= MaxClients; p++)
		if (is_human(p) && cs_get_user_team(p) == g_VoteSide)
			msg(p, choice == 1 ? "SC_VOTES_STAY" : "SC_VOTES_SWITCH", name)
	// everyone on the team has voted: no need to wait
	new left = 0
	for (new p = 1; p <= MaxClients; p++)
		if (is_human(p) && cs_get_user_team(p) == g_VoteSide && !g_Vote[p])
			left++
	if (!left)
	{
		remove_task(TASK_VOTE)
		set_task(1.0, "task_vote_end", TASK_VOTE)
	}
}

public task_vote_end()
{
	if (g_Phase != PH_VOTE)
		return
	new stay = 0, swap = 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_human(p) || cs_get_user_team(p) != g_VoteSide)
			continue
		if (g_Vote[p] == 1) stay++
		else if (g_Vote[p] == 2) swap++
	}
	close_vote()
	new bool:sw = swap > stay
	msg(0, sw ? "SC_SWITCH" : "SC_STAY")
	// (the league's line: which clan won it and the side it plays first)
	if (g_Lsc)
	{
		new CsTeams:plays = sw ? (g_VoteSide == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT) : g_VoteSide
		feel_ask("feel_knife", lsc_side_of(0) == g_VoteSide ? 0 : 1, plays == CS_TEAM_T ? 1 : 2)
	}
	go_live(sw)
}

// ---------------------------------------------------------------------------
// Live
// ---------------------------------------------------------------------------

go_live(bool:swap)
{
	if (swap)
		swap_teams()
	restore_live()
	restore_money()
	// the match decides when it's over, not the map
	set_cvar_num("mp_maxrounds", 0)
	set_cvar_num("mp_winlimit", 0)
	set_cvar_num("mp_timelimit", 0)
	// (the era's round time on a Career night: 1:45)
	if (g_Lsc && g_LscRoundTime > 0.0)
	{
		if (g_OldRoundTime < 0.0)
			g_OldRoundTime = get_cvar_float("mp_roundtime")
		set_cvar_float("mp_roundtime", g_LscRoundTime)
	}

	set_phase(PH_LIVE)
	// (the round that's on is the warmup's: nothing counts until the restart's first round)
	// (a Career match: about half the bots wish gl hf in all chat, a couple of seconds to six apart, as the night begins)
	if (g_Lsc)
		for (new p = 1; p <= MaxClients; p++)
			if (is_user_connected(p) && is_user_bot(p) && lsc_hash(p) % 10 < 5)
				set_task(2.0 + float(lsc_hash(p) % 40) / 10.0, "task_lsc_glhf", TASK_LSC_GLHF + p)
	g_LscInRound = false
	g_Side0 = CS_TEAM_CT
	g_Score[0] = g_Score[1] = 0
	g_Rounds = 0
	g_RoundSaid = -1
	g_Half = 1
	g_MaxRounds = g_Lsc ? g_LscMax : (get_pcvar_num(g_pMaxRounds) == 24 ? 24 : 30)
	g_OtOn = g_Lsc ? g_LscOt : get_pcvar_num(g_pOvertime) != 0
	g_InOt = false
	g_OtRound = g_OtBlock = 0
	g_PausesLeft[0] = g_PausesLeft[1] = clamp(get_pcvar_num(g_pPauses), 0, 10)
	g_PausePending = false
	g_RosterN[0] = g_RosterN[1] = 0
	g_AnnounceLive = true
	// (a Career night: each clan on its own side, which clan is which match team, a clean sheet,
	// or where it stopped)
	if (g_Lsc)
	{
		g_LscSidesKnown = false
		if (lsc_lineup(true))
			log_amx("[Match] Career night %s: the teams were mixed going live, put right", g_LscId)
		lsc_live()
	}
	g_IgnoreEnd = true
	if (g_Lsc)
		lsc_plans_hold(true)
	// (a Career night that plays all its rounds - a scrim - says so; "first to 7" when it isn't was wrong)
	if (g_Lsc && g_LscAll)
		msg(0, "SC_GOING_LIVE_ALL", g_MaxRounds, g_MaxRounds / 2)
	else
		msg(0, g_OtOn ? "SC_GOING_LIVE_OT" : "SC_GOING_LIVE", g_MaxRounds / 2 + 1, g_MaxRounds / 2)
	// a Career night with the game feel: live on three restarts, like every league plugin
	g_Lo3Left = feel_on() ? feel_ask("feel_lo3") : 0
	if (g_Lo3Left > 1)
	{
		feel_ask("feel_lo3_step", 1)
		server_cmd("sv_restart 1")
		set_task(2.2, "task_lo3", TASK_LO3)
		return
	}
	g_Lo3Left = 0
	server_cmd("sv_restart 1")
}

public task_lo3()
{
	if (g_Phase != PH_LIVE || g_Lo3Left <= 1)
		return
	g_Lo3Left--
	g_IgnoreEnd = true
	feel_ask("feel_lo3_step", 4 - g_Lo3Left)
	server_cmd("sv_restart 1")
	if (g_Lo3Left > 1)
		set_task(2.2, "task_lo3", TASK_LO3)
}

// a Career night with gm_careerfeel running: our HUD lines go through its queue (ls_hudplan.inc)
bool:feel_on()
{
	return g_Lsc && feel_ask("feel_active") == 1
}

// Everyone on T goes CT and back, keeping a matching player model
swap_teams()
{
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_hltv(p))
			continue
		new CsInternalModel:model
		new CsTeams:t = cs_get_user_team(p, model)
		if (t == CS_TEAM_T)
			cs_set_user_team(p, CS_TEAM_CT, swap_model(model, true))
		else if (t == CS_TEAM_CT)
			cs_set_user_team(p, CS_TEAM_T, swap_model(model, false))
	}
}

CsInternalModel:swap_model(CsInternalModel:model, bool:to_ct)
{
	switch (model)
	{
		case CS_T_TERROR:   return CS_CT_URBAN
		case CS_T_LEET:     return CS_CT_GSG9
		case CS_T_ARCTIC:   return CS_CT_SAS
		case CS_T_GUERILLA: return CS_CT_GIGN
		case CS_CT_URBAN:   return CS_T_TERROR
		case CS_CT_GSG9:    return CS_T_LEET
		case CS_CT_SAS:     return CS_T_ARCTIC
		case CS_CT_GIGN:    return CS_T_GUERILLA
		case CZ_T_MILITIA:  return CZ_CT_SPETSNAZ
		case CZ_CT_SPETSNAZ: return CZ_T_MILITIA
	}
	return to_ct ? CS_CT_URBAN : CS_T_TERROR
}

send_scores()
{
	if (g_Phase == PH_LIVE || g_Phase == PH_OVER)
		set_cvar_string("gm_scrim_score", fmt("%d %d %d %d", min(g_Rounds + (g_RoundOver || g_Phase == PH_OVER ? 0 : 1), g_MaxRounds) , side_score(CS_TEAM_CT), side_score(CS_TEAM_T), g_MaxRounds))
	message_begin(MSG_ALL, g_MsgTeamScore)
	write_string("CT")
	write_short(side_score(CS_TEAM_CT))
	message_end()
	message_begin(MSG_ALL, g_MsgTeamScore)
	write_string("TERRORIST")
	write_short(side_score(CS_TEAM_T))
	message_end()
}

// The scoreboard shows the match score
public msg_teamscore(msgid, dest, id)
{
	if (g_Phase != PH_LIVE && g_Phase != PH_OVER)
		return PLUGIN_CONTINUE
	new team[16]
	get_msg_arg_string(1, team, charsmax(team))
	if (team[0] == 'C')
		set_msg_arg_int(2, get_msg_argtype(2), side_score(CS_TEAM_CT))
	else if (team[0] == 'T')
		set_msg_arg_int(2, get_msg_argtype(2), side_score(CS_TEAM_T))
	return PLUGIN_CONTINUE
}

public ev_newround()
{
	g_InFreeze = true
	g_RoundOver = false
	g_IgnoreEnd = false
	give_back_money()
	if (g_Phase == PH_LIVE)
	{
		add_roster()
		if (g_Lsc)
			lsc_new_round()
		// after the round's money is paid out
		set_task(0.2, "task_bot_buy")
		if (g_AnnounceLive && g_Lo3Left > 1)
		{
			// (a restart of the three: the round that counts comes after the last)
		}
		else if (g_AnnounceLive)
		{
			g_AnnounceLive = false
			g_Lo3Left = 0
			// (the round that counts: the brain picks its plans now)
			lsc_plans_hold(false)
			if (g_Lsc)
				lsc_lineup_note()
			if (!(feel_on() && feel_ask("feel_live")))
			{
				// (a little higher than the game's own center messages)
				set_hudmessage(80, 220, 120, -1.0, 0.24, 0, 0.0, 5.0, 0.2, 0.5, -1)
				ShowSyncHudMsg(0, g_Hud, "%L", LANG_PLAYER, "SC_HUD_LIVE")
				msg(0, "SC_LIVE")
			}
			// (a night that stopped goes on: said, not a new match's start; N-11)
			if (g_Lsc && g_LscResuming)
			{
				if (g_InOt)
					msg(0, "SC_RESUMED_OT", g_LscResume[2] + 1, g_LscResume[0], g_LscResume[1])
				else
					msg(0, "SC_RESUMED", g_LscResume[2] + 1, g_LscResume[0], g_LscResume[1])
			}
		}
		if (g_Lsc && !g_AnnounceLive)
			feel_round_now()
		new line[32]
		score_line(line, charsmax(line))
		new round = g_Rounds + 1
		new said = g_InOt ? 1000 + g_OtBlock * 100 + g_OtRound : round
		if (!(g_AnnounceLive && g_Lo3Left > 1) && said != g_RoundSaid)
		{
			g_RoundSaid = said
			log_amx("[Match] round said: %d", said)
			if (g_InOt)
				msg(0, "SC_OT_ROUND", g_OtBlock + 1, g_OtRound + 1, line)
			else
				msg(0, "SC_ROUND", round, g_MaxRounds, line)
		}
		send_scores()
		if (g_PausePending)
			set_task(0.3, "task_pause_now")
	}
}

public ev_round_start()
{
	g_InFreeze = false
	g_LscRoundAt = get_gametime()
	// (a resumed night's $4500 was handed out by the restart: back to the usual from here, once the
	// round that counts is on - not between LIVE ON 3's restarts, where the rest of them then handed
	// out $800 and the brain took the round for a pistol round, its pistol book at $4500; N-11)
	if (g_LscResumeMoney && g_Phase == PH_LIVE && !g_AnnounceLive)
	{
		g_LscResumeMoney = false
		restore_money()
	}
	// a dry run: the other clan stands where it spawned, unarmed and unhurt
	if (g_Lsc && g_Phase == PH_LIVE && equal(g_LscKind, "dryrun"))
		set_task(0.2, "lsc_dry_freeze")
	// buy time runs from here
	remove_task(TASK_BOTMONEY)
	set_task(floatmax(get_cvar_float("mp_buytime"), 0.1) * 60.0 + 1.0, "task_give_back", TASK_BOTMONEY)
}

// ---- bot economy -------------------------------------------------------------------


// the side (1 T, 2 CT) that won the last pistol round, for the round after it
new g_PistolWon

bool:pistol_round()
{
	return !g_InOt && (g_Rounds == 0 || g_Rounds == g_MaxRounds / 2)
}

// The half's last round, or one side a round from the match
bool:last_round()
{
	if (g_Phase != PH_LIVE || g_InOt)
		return false
	if (g_Rounds == g_MaxRounds / 2 - 1 || g_Rounds == g_MaxRounds - 1)
		return true
	return side_score(CS_TEAM_T) >= g_MaxRounds / 2 || side_score(CS_TEAM_CT) >= g_MaxRounds / 2
}

public task_bot_buy()
{
	set_pcvar_num(g_pLast, last_round() ? 1 : 0)
	if (g_Phase != PH_LIVE || !get_pcvar_num(g_pBotEco))
	{
		set_pcvar_num(g_pBuySide[1], BUY_FULL)
		set_pcvar_num(g_pBuySide[2], BUY_FULL)
		return
	}
	for (new t = 1; t <= 2; t++)
		plan_side(t)
}

// What a side does this round, from its bots' money (people on it choose for themselves)
plan_side(t)
{
	new bots[32], n, total
	for (new p = 1; p <= MaxClients; p++)
	{
		if (is_user_connected(p) && is_user_bot(p) && get_user_team(p) == t)
		{
			bots[n++] = p
			total += cs_get_user_money(p)
		}
	}
	g_SideBuy[t] = BUY_FULL
	set_pcvar_num(g_pBuySide[t], BUY_FULL)
	if (!n || pistol_round() || g_InOt)
		return
	new avg = total / n
	// rifle and armour (the CT rifles cost more); the round after a won pistol round is
	// never a save: SMGs and armour on the pistol-round money, the way people play it
	new full = t == 1 ? 3150 : 3750
	if (avg >= full || g_PistolWon == t)
		g_SideBuy[t] = BUY_FULL
	else
	{
		// one round from losing the match: saving doesn't help, buy what you can
		new CsTeams:side = t == 1 ? CS_TEAM_T : CS_TEAM_CT
		new them = side_score(side == CS_TEAM_T ? CS_TEAM_CT : CS_TEAM_T)
		// (the half's last round too: the money doesn't carry into the next half)
		new last = them >= g_MaxRounds / 2 || last_round()
		g_SideBuy[t] = (last || (avg >= 2500 && random_num(1, 100) <= 30)) ? BUY_FORCE : BUY_ECO
	}
	// (the bot brain reads it when the bots buy: 0.5 s or more into the round, after this)
	set_pcvar_num(g_pBuySide[t], g_SideBuy[t])
	if (g_SideBuy[t] == BUY_ECO)
	{
		for (new i = 0; i < n; i++)
		{
			new p = bots[i], money = cs_get_user_money(p)
			// pistol and armour money, a bit different per bot
			new cap = random_num(650, 1050)
			if (money > cap)
			{
				g_Held[p] = money
				g_Cap[p] = cap
				cs_set_user_money(p, cap, 0)
			}
		}
	}
	// someone calls it, not every round
	if (random_num(1, 100) <= 55)
		set_task(random_float(1.0, 4.0), "task_call_buy", TASK_CALLBUY + bots[random_num(0, n - 1)])
}

public task_call_buy(task)
{
	new p = task - TASK_CALLBUY
	if (!is_user_connected(p) || g_Phase != PH_LIVE)
		return
	new t = get_user_team(p)
	if (t < 1 || t > 2)
		return
	static const ECO[][] = { "eco", "save", "eco this one", "eco pls", "lets save" }
	static const FORCE[][] = { "force buy", "force", "lets force", "full force" }
	static const FULL[][] = { "buy up", "full buy", "buy", "nades too" }
	switch (g_SideBuy[t])
	{
		case BUY_ECO: bot_line(p, true, ECO[random_num(0, sizeof ECO - 1)], true)
		case BUY_FORCE: bot_line(p, true, FORCE[random_num(0, sizeof FORCE - 1)], true)
		default: if (random_num(1, 100) <= 30) bot_line(p, true, FULL[random_num(0, sizeof FULL - 1)], true)
	}
}

public task_give_back()
{
	give_back_money()
}

// After the buy time: the money held back, plus anything earned since, less what was spent
give_back_money()
{
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!g_Cap[p])
			continue
		if (is_user_connected(p))
			cs_set_user_money(p, min(16000, max(0, g_Held[p] + cs_get_user_money(p) - g_Cap[p])), 0)
		g_Held[p] = g_Cap[p] = 0
	}
}

public ev_twin()
{
	round_won(CS_TEAM_T)
}

public ev_ctwin()
{
	round_won(CS_TEAM_CT)
}

public ev_draw()
{
	round_won(CS_TEAM_UNASSIGNED)
}

round_won(CsTeams:side)
{
	if (g_IgnoreEnd || g_RoundOver)
		return
	g_RoundOver = true
	if (g_Phase == PH_KNIFE)
	{
		if (side == CS_TEAM_T || side == CS_TEAM_CT)
			knife_won(side)
		else
			msg(0, "SC_KNIFE_DRAW")
		return
	}
	if (g_Phase != PH_LIVE)
		return
	// (a solo Career night's draw because a side emptied - the person dropped, the bots were taken
	// out - isn't a round: it doesn't count, and what it did is put back at the next round as a
	// restart's is; N-01: it was a draw in the log and an extra round)
	if (g_Lsc && !g_LscCoop && side == CS_TEAM_UNASSIGNED && lsc_side_empty())
	{
		g_LscInRound = true
		log_amx("[Match] Career night %s: a round ended with a side empty: it doesn't count", g_LscId)
		return
	}
	// (a round played with the clans mixed across the sides isn't one either: voided, the teams put
	// right at the next freeze; N-01)
	if (g_Lsc && !g_LscCoop && g_LscSidesKnown && lsc_lineup(false) > 0 && g_LscMixedRun < LSC_MIXED_MAX)
	{
		g_LscMixedRun++
		g_LscInRound = true
		log_amx("[Match] Career night %s: a round played with the clans mixed doesn't count (%d in a row)", g_LscId, g_LscMixedRun)
		return
	}
	g_LscMixedRun = 0
	g_LscInRound = false
	g_PistolWon = pistol_round() ? (_:side) : 0
	if (g_Lsc)
		lsc_round_end(side)
	g_Rounds++
	if (side == CS_TEAM_T || side == CS_TEAM_CT)
		g_Score[team_of(side)]++
	send_scores()
	new line[32]
	score_line(line, charsmax(line))
	if (side == CS_TEAM_UNASSIGNED)
		msg(0, "SC_ROUND_DRAWN", line)
	else
		msg(0, side == CS_TEAM_CT ? "SC_CTS_WIN" : "SC_TS_WIN", line)
	check_progress()
	if (g_Lsc && g_Phase == PH_LIVE)
		lsc_write_live()
}

// After each live round: half-time, overtime or the end
check_progress()
{
	new a = g_Score[0], b = g_Score[1], half = g_MaxRounds / 2
	if (!g_InOt)
	{
		// (a Career scrim plays all of its rounds)
		if ((a > half || b > half) && !(g_Lsc && g_LscAll))
			return finish()
		if (g_Rounds == half)
			return halftime()
		if (g_Rounds >= g_MaxRounds)
		{
			if (a != b || !g_OtOn)
				return finish()
			start_overtime_block()
		}
		return 0
	}
	g_OtRound++
	new da = a - g_OtBase[0], db = b - g_OtBase[1]
	if (da > OT_HALF || db > OT_HALF)
		return finish()
	if (g_OtRound == OT_HALF)
		return halftime()
	if (g_OtRound >= OT_HALF * 2)
	{
		if (da != db)
			return finish()
		g_OtBlock++
		start_overtime_block()
	}
	return 0
}

start_overtime_block()
{
	g_InOt = true
	g_OtRound = 0
	g_OtBase[0] = g_Score[0]
	g_OtBase[1] = g_Score[1]
	msg(0, "SC_TIED", g_OtBlock + 1, OT_MONEY)
	set_task(3.0, "task_ot_start", TASK_NEXT)
}

public task_ot_start()
{
	if (g_Phase != PH_LIVE)
		return
	set_ot_money()
	g_IgnoreEnd = true
	server_cmd("sv_restart 1")
}

// gm_careerfeel: a live round starts (your clan's score first, the rounds that win it now)
feel_round_now()
{
	new s0 = lsc_score(0), s1 = lsc_score(1), need, ot = 0
	if (!g_InOt)
		need = g_LscAll ? 0 : g_MaxRounds / 2 + 1
	else
	{
		new b0 = g_OtBase[g_LscOf0], b1 = g_OtBase[1 - g_LscOf0]
		// (first to OT_HALF + 1 in the block: the match point is relative to its start)
		need = max(b0, b1) + OT_HALF + 1
		ot = g_OtRound == 0 ? 1 : 2
	}
	feel_ask("feel_round", g_Rounds + 1, s0, s1, need, ot, g_MaxRounds)
}

halftime()
{
	new line[32]
	score_line(line, charsmax(line))
	// (overtime's swap halfway through its block is its own: not "Half-time" with the whole score; N-12)
	new text[64]
	if (g_InOt)
	{
		new da = g_Score[0] - g_OtBase[0], db = g_Score[1] - g_OtBase[1], ot[16]
		formatex(ot, charsmax(ot), "%d - %d", da, db)
		msg(0, "SC_OT_SWITCH", g_OtBlock + 1, ot)
		formatex(text, charsmax(text), "Overtime %d^n%s", g_OtBlock + 1, ot)
	}
	else
	{
		msg(0, "SC_HALFTIME", line)
		formatex(text, charsmax(text), "Half-time^n%s", line)
	}
	if (!(feel_on() && feel_hud(LSR_MATCH, LSP_TOP, 0xFFFFFF, 4.0, 6.0, text)))
	{
		set_hudmessage(255, 255, 255, -1.0, 0.3, 0, 0.0, 4.0, 0.2, 0.5, -1)
		ShowSyncHudMsg(0, g_Hud, "%s", text)
	}
	set_task(3.0, "task_halftime", TASK_NEXT)
	return 0
}

public task_halftime()
{
	if (g_Phase != PH_LIVE)
		return
	swap_teams()
	g_LscInRound = false
	g_Side0 = g_Side0 == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT
	g_Half++
	if (g_Lsc)
		lsc_plans()
	g_IgnoreEnd = true
	server_cmd("sv_restart 1")
	send_scores()
}

// Who played for each team (anyone on it at the start of a live round)
add_roster()
{
	new name[32]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_hltv(p) || !on_team(p))
			continue
		new t = team_of(cs_get_user_team(p))
		get_user_name(p, name, charsmax(name))
		new bool:known = false
		for (new i = 0; i < g_RosterN[t]; i++)
			if (equal(g_Roster[t][i], name))
				known = true
		if (!known && g_RosterN[t] < MAX_ROSTER)
			copy(g_Roster[t][g_RosterN[t]++], charsmax(g_Roster[][]), name)
	}
}

// the captain's name of match team t (0 or 1); false when it has none
bool:team_captain(t, name[], len)
{
	new CsTeams:side = t == 0 ? g_Side0 : (g_Side0 == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT)
	new c = captain_of(side)
	if (!c)
		return false
	get_user_name(c, name, len)
	return true
}

// a team's name for matches.json (data the app reads, English on purpose); chat and the
// HUD use SC_OVER_WIN_CAPTAIN / _NUMBER instead
team_label(t, out[], len)
{
	new name[32]
	if (g_Lsc)
	{
		copy(out, len, g_LscName[t == g_LscOf0 ? 0 : 1])
		return
	}
	if (team_captain(t, name, charsmax(name)))
		formatex(out, len, "Team %s", name)
	else
		formatex(out, len, "Team %d", t + 1)
}

finish()
{
	set_phase(PH_OVER)
	g_LscInRound = false
	remove_task(TASK_NEXT)
	new l0[40], l1[40]
	team_label(0, l0, charsmax(l0))
	team_label(1, l1, charsmax(l1))
	new a = g_Score[0], b = g_Score[1]
	// a Career night with the game feel: it shows the end (ritual, trophy, report, goodbyes)
	new bool:feel = g_Lsc && feel_on()
	if (feel)
		g_FeelEnd = feel_ask("feel_over", a == b ? -1 : ((a > b ? 0 : 1) == g_LscOf0 ? 0 : 1), lsc_score(0), lsc_score(1)) == 1
	else
		g_FeelEnd = false
	set_hudmessage(255, 220, 80, -1.0, 0.28, 0, 0.0, 10.0, 0.2, 0.5, -1)
	if (a == b)
	{
		msg(0, "SC_OVER_DRAW", a, b)
		if (!g_FeelEnd)
			ShowSyncHudMsg(0, g_Hud, "%L", LANG_PLAYER, "SC_HUD_OVER_DRAW", a, b)
	}
	else
	{
		// a team is named after its captain, or numbered when it has none; a Career night's by its clan
		new w = a > b ? 0 : 1, cap[40]
		if (g_Lsc)
		{
			team_label(w, cap, charsmax(cap))
			msg(0, "SC_OVER_WIN_CLAN", cap, max(a, b), min(a, b))
			if (!g_FeelEnd)
				ShowSyncHudMsg(0, g_Hud, "%L", LANG_PLAYER, "SC_HUD_OVER_WIN_CLAN", cap, max(a, b), min(a, b))
		}
		else if (team_captain(w, cap, charsmax(cap)))
		{
			msg(0, "SC_OVER_WIN_CAPTAIN", cap, max(a, b), min(a, b))
			if (!g_FeelEnd)
				ShowSyncHudMsg(0, g_Hud, "%L", LANG_PLAYER, "SC_HUD_OVER_WIN_CAPTAIN", cap, max(a, b), min(a, b))
		}
		else
		{
			msg(0, "SC_OVER_WIN_NUMBER", w + 1, max(a, b), min(a, b))
			if (!g_FeelEnd)
				ShowSyncHudMsg(0, g_Hud, "%L", LANG_PLAYER, "SC_HUD_OVER_WIN_NUMBER", w + 1, max(a, b), min(a, b))
		}
	}
	write_result(l0, l1)
	write_status()
	if (g_Lsc)
	{
		// the night is over: the app reads it (in a moment: the game's text saying how the last
		// round ended comes just after it's counted); the game stays where it is until the person leaves
		set_task(1.5, "task_lsc_result", TASK_LSC + 1)
		lsc_write_live()
		msg(0, "SC_CAREER_OVER")
		lsc_wrap_up(a == b ? CS_TEAM_UNASSIGNED : ((a > b ? 0 : 1) == 0 ? g_Side0 : (g_Side0 == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT)))
		return 0
	}
	msg(0, "SC_BACK_TO_WARMUP")
	set_task(20.0, "task_after_match", TASK_NEXT)
	return 0
}

public task_after_match()
{
	if (g_Phase == PH_OVER)
		enter_warmup(true)
}

// ---------------------------------------------------------------------------
// Admin: restart and stop
// ---------------------------------------------------------------------------

public cmd_restart(id)
{
	if (!is_admin(id))
	{
		msg(id, "SC_ADMIN_RESTART")
		return PLUGIN_HANDLED
	}
	new name[32]
	get_user_name(id, name, charsmax(name))
	admin_restart(name)
	return PLUGIN_HANDLED
}

admin_restart(const who[])
{
	if (g_Paused)
		do_unpause(who)
	remove_task(TASK_NEXT)
	if (g_Phase == PH_KNIFE || g_Phase == PH_VOTE)
	{
		remove_task(TASK_VOTE)
		close_vote()
		msg(0, "SC_RESTARTED_KNIFE", who)
		start_knife()
	}
	else if (g_Phase == PH_LIVE || g_Phase == PH_OVER)
	{
		msg(0, "SC_RESTARTED", who)
		go_live(false)
	}
	else
		msg(0, "SC_NO_MATCH")
}

public cmd_warmup(id)
{
	if (!is_admin(id))
	{
		msg(id, "SC_ADMIN_STOP")
		return PLUGIN_HANDLED
	}
	new name[32]
	get_user_name(id, name, charsmax(name))
	admin_warmup(name)
	return PLUGIN_HANDLED
}

admin_warmup(const who[])
{
	if (g_Phase == PH_WARMUP)
		return
	if (g_Paused)
		do_unpause(who)
	msg(0, "SC_STOPPED", who)
	enter_warmup(true)
}

// ---------------------------------------------------------------------------
// Pauses
// ---------------------------------------------------------------------------

public cmd_pause(id)
{
	new name[32]
	get_user_name(id, name, charsmax(name))
	if (is_admin(id))
	{
		request_pause(id, -1, name)
		return PLUGIN_HANDLED
	}
	new CsTeams:side = cs_get_user_team(id)
	if (side != CS_TEAM_T && side != CS_TEAM_CT)
		return PLUGIN_HANDLED
	if (captain_of(side) != id)
	{
		new cap = captain_of(side), cname[32]
		get_user_name(cap, cname, charsmax(cname))
		msg(id, "SC_CAPTAIN_PAUSE", cname)
		return PLUGIN_HANDLED
	}
	request_pause(id, team_of(side), name)
	return PLUGIN_HANDLED
}

// The overlay's Timeout (gm_scrim timeout): the host's own team's tactical pause, one of theirs
// (in a Career night the host's clan; anywhere else as if their captain said /pause)
host_timeout()
{
	new host = g_Lsc && g_LscCoop ? lsc_pid(0) : 0
	for (new p = 1; p <= MaxClients && !host; p++)
		if (is_human(p) && !is_user_hltv(p))
		{
			host = p
			break
		}
	if (!host)
	{
		server_print("[Match] Nobody to call it.")
		return
	}
	new CsTeams:side = cs_get_user_team(host)
	// (a Career night he watches, the coach: his clan's timeout)
	if (side != CS_TEAM_T && side != CS_TEAM_CT)
		side = CsTeams:lsc_watch_side(host)
	if (side != CS_TEAM_T && side != CS_TEAM_CT)
	{
		server_print("[Match] Join a team first.")
		return
	}
	new name[32]
	get_user_name(host, name, charsmax(name))
	request_pause(host, team_of(side), name)
}

// The side the host's clan plays on now (1 T, 2 CT) when he watches his own Career night from the
// side (a Coach, or Watch): his calls (gm_tactics) and the overlay's Timeout are his clan's.
// 0 for anyone on a team, a stranger, or a night where he plays
public lsc_watch_side(id)
{
	if (!g_Lsc || !is_human(id) || on_team(id))
		return 0
	if (g_LscCoop ? lsc_pid(0) != id : g_LscHuman >= 0)
		return 0
	return _:lsc_side_of(0)
}

// team: 0/1 for a captain's tactical pause, -1 for an admin
request_pause(id, team, const who[])
{
	if (g_Phase != PH_LIVE)
	{
		if (id) msg(id, "SC_PAUSE_LIVE")
		else server_print("[Match] Pauses are for live matches.")
		return
	}
	if (g_Paused || g_PausePending)
	{
		if (id) msg(id, "SC_PAUSE_ON")
		return
	}
	if (team >= 0)
	{
		if (g_PausesLeft[team] <= 0)
		{
			msg(id, "SC_NO_PAUSES")
			return
		}
		g_PausesLeft[team]--
	}
	g_PauseTeam = team
	copy(g_PauseBy, charsmax(g_PauseBy), who)
	if (g_InFreeze)
		pause_now()
	else
	{
		g_PausePending = true
		msg(0, "SC_PAUSE_CALLED", who)
	}
}

public task_pause_now()
{
	if (g_PausePending && g_Phase == PH_LIVE)
		pause_now()
}

pause_now()
{
	g_PausePending = false
	g_Paused = true
	g_PausedAt = get_systime()
	new secs = max(10, get_pcvar_num(g_pPauseTime))
	if (g_PauseTeam >= 0)
		msg(0, "SC_PAUSED", g_PauseBy, g_PausesLeft[g_PauseTeam], secs)
	else if (equal(g_PauseBy, "@DROP@"))
		lsc_hold_on()
	else
		msg(0, equal(g_PauseBy, "@HOST@") ? "SC_PAUSED_HOST" : "SC_PAUSED_ADMIN", g_PauseBy)
	write_status()
	set_cvar_num("pausable", 1)
	// setpause/unpause don't toggle, so this stays in step with the game's own pause.
	// A dedicated server takes it from a player, a listen server from the host.
	server_cmd("setpause")
	new p = any_human()
	if (p)
		client_cmd(p, "setpause")
}

any_human()
{
	for (new p = 1; p <= MaxClients; p++)
		if (is_human(p))
			return p
	return 0
}

public cmd_unpause(id)
{
	if (!g_Paused)
	{
		if (g_PausePending && (is_admin(id) || (on_team(id) && team_of(cs_get_user_team(id)) == g_PauseTeam && captain_of(cs_get_user_team(id)) == id)))
		{
			g_PausePending = false
			if (g_PauseTeam >= 0)
				g_PausesLeft[g_PauseTeam]++
			msg(0, "SC_PAUSE_OFF")
		}
		return PLUGIN_HANDLED
	}
	new name[32]
	get_user_name(id, name, charsmax(name))
	new bool:mine = on_team(id) && team_of(cs_get_user_team(id)) == g_PauseTeam && captain_of(cs_get_user_team(id)) == id
	new waited = get_systime() - g_PausedAt
	new limit = max(10, get_pcvar_num(g_pPauseTime))
	if (is_admin(id) || mine || (g_PauseTeam >= 0 && waited >= limit))
		do_unpause(name)
	else if (g_PauseTeam >= 0)
		msg(id, "SC_PAUSE_LEFT", limit - waited)
	else
		msg(id, "SC_ADMIN_PAUSED")
	return PLUGIN_HANDLED
}

do_unpause(const who[], bool:quiet = false)
{
	if (!g_Paused)
	{
		g_PausePending = false
		return
	}
	g_Paused = false
	// (a co-op drop hold ended by hand, or by itself: whoever isn't back gets a stand-in)
	if (g_LscHold)
		lsc_hold_ended()
	else if (g_LscHoldNext)
		lsc_hold_want()
	if (!quiet)
		msg(0, "SC_PAUSE_ENDED", who)
	server_cmd("unpause")
	new p = any_human()
	if (p)
		client_cmd(p, "unpause")
	// pausable has to stay on until the unpause arrives; tasks only run again once
	// play does, so this switches it off right after (clients can't pause on their own)
	remove_task(TASK_PAUSABLE)
	set_task(0.5, "task_pausable_off", TASK_PAUSABLE)
}

public task_pausable_off()
{
	if (!g_Paused)
		set_cvar_num("pausable", 0)
}

// ---------------------------------------------------------------------------
// Players: respawn in warmup, knives in the knife round
// ---------------------------------------------------------------------------

public client_disconnected(id, bool:drop, message[], maxlen)
{
	lsc_person_out(id, message)
	// one of a solo night's bots gone (kicked, a team-kill kick, the game making room): the quota
	// follows the bots that are left, so the game adds no random profile in its place, and it comes
	// back by name (live: lsc_keep_teams in a moment; warmup: task_lsc_add) (PL-11)
	if (g_Lsc && !g_LscCoop && is_user_bot(id) && !is_user_hltv(id) && g_Phase != PH_NONE && g_Phase != PH_OVER && lsc_clan_of(id) >= 0)
	{
		new left = 0
		for (new p = 1; p <= MaxClients; p++)
			if (p != id && is_user_connected(p) && is_user_bot(p) && !is_user_hltv(p))
				left++
		if (get_cvar_num("bot_quota") > left)
			set_cvar_num("bot_quota", left)
		if (g_Phase == PH_LIVE && !task_exists(TASK_LSC_KEEP))
			set_task(0.3, "task_lsc_keep", TASK_LSC_KEEP)
	}
	// the person leaving a solo Career night's server (on their own listen server the shutdown follows);
	// on a co-op night people drop and come back while the night goes on (lsc_person_out)
	if (g_Lsc && !g_LscCoop && !is_user_bot(id))
		lsc_note_end("left")
	g_LscJoinTry[id] = 0.0
	g_Ready[id] = false
	g_ReadyOrder[id] = 0
	g_Vote[id] = 0
	// held money from a bot eco round: the next player in this slot starts clean
	g_Held[id] = g_Cap[id] = 0
	g_LookSet[id] = false
	remove_task(id + TASK_RESPAWN)
	remove_task(id + TASK_STRIP)
}

public fw_spawn_post(id)
{
	if (!is_user_alive(id))
		return
	if (g_Lsc)
		lsc_set_model(id)
	if (g_Phase == PH_WARMUP)
		cs_set_user_money(id, max(get_cvar_num("mp_maxmoney"), 16000), 0)
	else if (g_Phase == PH_KNIFE || g_Phase == PH_VOTE)
		set_task(0.2, "task_strip", id + TASK_STRIP)
}

public task_strip(taskid)
{
	new id = taskid - TASK_STRIP
	if (!is_user_alive(id) || (g_Phase != PH_KNIFE && g_Phase != PH_VOTE))
		return
	strip_user_weapons(id)
	give_item(id, "weapon_knife")
	cs_set_user_money(id, 0, 0)
}

public fw_touch_weapon(ent, toucher)
{
	if ((g_Phase == PH_KNIFE || g_Phase == PH_VOTE) && toucher >= 1 && toucher <= MaxClients)
		return HAM_SUPERCEDE
	return HAM_IGNORED
}

public fw_killed_post(victim, attacker, gib)
{
	if (g_Phase != PH_WARMUP)
		return
	// the dropped guns' own think frees them (deleting the box leaks edicts)
	new ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "weaponbox")) > 0)
		if (pev(ent, pev_owner) == victim)
			set_pev(ent, pev_nextthink, get_gametime() + 0.1)
	queue_respawn(victim, 2.0)
}

// Someone who picks a team in warmup shouldn't wait for a round that never ends
public ev_teaminfo()
{
	new id = read_data(1)
	if (g_Phase == PH_WARMUP && is_user_connected(id) && !is_user_alive(id))
		queue_respawn(id, 1.0)
	// (live on a solo Career night: a person who comes back joins their clan's side; N-01)
	if (g_Lsc && !g_LscCoop && g_Phase == PH_LIVE && is_user_connected(id) && is_human(id) && !task_exists(TASK_LSC_KEEP))
		set_task(0.3, "task_lsc_keep", TASK_LSC_KEEP)
}

queue_respawn(id, Float:delay)
{
	remove_task(id + TASK_RESPAWN)
	set_task(delay, "task_respawn", id + TASK_RESPAWN)
}

public task_respawn(taskid)
{
	new id = taskid - TASK_RESPAWN
	if (g_Phase != PH_WARMUP || !is_user_connected(id) || is_user_alive(id) || !on_team(id))
		return
	ExecuteHamB(Ham_CS_RoundRespawn, id)
}

// ---------------------------------------------------------------------------
// HUD and chat
// ---------------------------------------------------------------------------

public task_hud()
{
	// (the overlay's Career tab: your side's plan and your part as soon as they change - the caller's pick at the
	// freeze time, a call, a finish, a rotation - not only at the round's end)
	if (g_Lsc && g_Phase == PH_LIVE && g_LscLive)
		lsc_plan_follow()
	if (g_Lsc && g_Phase == PH_WARMUP && lsc_warmup_tick())
		return
	// a Career night nobody of yours plays in (you watch): people stay spectators all match
	if (g_Lsc && g_LscHuman < 0)
		lsc_keep_watching()
	// co-op: people on their clan's side, spectators off the teams, the drop hold
	if (g_Lsc && g_LscCoop)
		lsc_coop_tick()
	if (g_Phase == PH_WARMUP)
	{
		new notready[160], name[32], n = 0
		for (new p = 1; p <= MaxClients; p++)
		{
			if (!is_human(p) || !on_team(p) || g_Ready[p])
				continue
			get_user_name(p, name, charsmax(name))
			if (n < 5)
				format(notready, charsmax(notready), "%s%s%s", notready, n ? ", " : "", name)
			n++
		}
		set_hudmessage(120, 200, 255, 0.02, 0.2, 0, 0.0, 1.1, 0.0, 0.0, -1)
		for (new p = 1; p <= MaxClients; p++)
		{
			if (!is_human(p))
				continue
			if (!n)
				ShowSyncHudMsg(p, g_Hud, "%s", ls_cmd_text(p, "SC_HUD_WARMUP", ready_count(), needed()))
			else if (n > 5)
				ShowSyncHudMsg(p, g_Hud, "%s", ls_cmd_text(p, "SC_HUD_WARMUP_WAIT_MORE", ready_count(), needed(), notready, n - 5))
			else
				ShowSyncHudMsg(p, g_Hud, "%s", ls_cmd_text(p, "SC_HUD_WARMUP_WAIT", ready_count(), needed(), notready))
		}
	}
	else if (g_Phase == PH_VOTE && !feel_on())
	{
		set_hudmessage(255, 220, 80, -1.0, 0.2, 0, 0.0, 1.1, 0.0, 0.0, -1)
		ShowSyncHudMsg(0, g_Hud, "%L", LANG_PLAYER, g_VoteSide == CS_TEAM_CT ? "SC_HUD_KNIFE_CTS" : "SC_HUD_KNIFE_TS")
	}
}

public cmd_score(id)
{
	if (g_Phase == PH_LIVE || g_Phase == PH_OVER)
	{
		new line[32]
		score_line(line, charsmax(line))
		msg(id, g_InOt ? "SC_SCORE_OT" : "SC_SCORE", line, g_Rounds, g_MaxRounds)
	}
	else if (g_Phase == PH_WARMUP)
		msg(id, "SC_SCORE_WARMUP", ready_count(), needed())
	else
		msg(id, "SC_SCORE_KNIFE")
	return PLUGIN_HANDLED
}

public cmd_help(id)
{
	msg(id, "SC_HELP")
	return PLUGIN_HANDLED
}

// ---------------------------------------------------------------------------
// Files for the app
// ---------------------------------------------------------------------------

json_escape(const src[], out[], len)
{
	new j
	for (new i = 0; src[i] && j < len - 2; i++)
	{
		new c = src[i]
		if (c == '"' || c == '\')
		{
			out[j++] = '\'
			out[j++] = c
		}
		else if (c >= 32)
			out[j++] = c
	}
	out[j] = 0
}

write_names(f, t)
{
	new esc[72]
	for (new i = 0; i < g_RosterN[t]; i++)
	{
		json_escape(g_Roster[t][i], esc, charsmax(esc))
		fprintf(f, "%s^"%s^"", i ? "," : "", esc)
	}
}

// matches.json: one finished match per line
write_result(const l0[], const l1[])
{
	add_roster()
	new f = fopen(fmt("%s/matches.json", g_DataDir), "at")
	if (!f)
		return
	new map[32], date[24], e0[80], e1[80]
	get_mapname(map, charsmax(map))
	get_time("%Y-%m-%d %H:%M", date, charsmax(date))
	json_escape(l0, e0, charsmax(e0))
	json_escape(l1, e1, charsmax(e1))
	new a = g_Score[0], b = g_Score[1]
	fprintf(f, "{^"date^":^"%s^",^"ts^":%d,^"map^":^"%s^",^"maxrounds^":%d,^"rounds^":%d,^"overtime^":%d,^"winner^":%d,^"teams^":[",
		date, get_systime(), map, g_MaxRounds, g_Rounds, g_InOt, a > b ? 1 : (b > a ? 2 : 0))
	fprintf(f, "{^"name^":^"%s^",^"score^":%d,^"players^":[", e0, a)
	write_names(f, 0)
	fprintf(f, "]},{^"name^":^"%s^",^"score^":%d,^"players^":[", e1, b)
	write_names(f, 1)
	fprintf(f, "]}]}^n")
	fclose(f)
}

public srv_status()
{
	write_status()
	server_print("Scrim status written")
	return PLUGIN_HANDLED
}

write_status()
{
	new f = fopen(fmt("%s/scrim_status.json", g_DataDir), "wt")
	if (!f)
		return
	new map[32], esc[72], name[32]
	get_mapname(map, charsmax(map))
	new live = g_Phase == PH_LIVE || g_Phase == PH_OVER
	new left = g_Paused ? max(0, max(10, get_pcvar_num(g_pPauseTime)) - (get_systime() - g_PausedAt)) : 0
	fprintf(f, "{^"phase^":^"%s^",^"map^":^"%s^",^"ready^":%d,^"needed^":%d,^"ct^":%d,^"t^":%d,^"round^":%d,^"maxrounds^":%d,^"half^":%d,^"overtime^":%d,^"paused^":%d,^"pause_pending^":%d,^"pause_left^":%d,^"vote_side^":^"%s^",^"players^":[",
		PHASE_NAME[g_Phase], map, ready_count(), needed(), live ? side_score(CS_TEAM_CT) : 0, live ? side_score(CS_TEAM_T) : 0,
		live ? g_Rounds + (g_Phase == PH_LIVE && !g_RoundOver ? 1 : 0) : 0, live ? g_MaxRounds : get_pcvar_num(g_pMaxRounds),
		live ? g_Half : 0, g_InOt, g_Paused, g_PausePending, left,
		g_Phase == PH_VOTE ? (g_VoteSide == CS_TEAM_CT ? "CT" : "T") : "")
	new first = true, capct = captain_of(CS_TEAM_CT), capt = captain_of(CS_TEAM_T)
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_hltv(p))
			continue
		new CsTeams:t = cs_get_user_team(p)
		get_user_name(p, name, charsmax(name))
		json_escape(name, esc, charsmax(esc))
		fprintf(f, "%s{^"name^":^"%s^",^"team^":^"%s^",^"bot^":%d,^"ready^":%d,^"captain^":%d}", first ? "" : ",", esc,
			t == CS_TEAM_CT ? "CT" : (t == CS_TEAM_T ? "T" : "SPEC"), is_user_bot(p), is_user_bot(p) || g_Ready[p], p == capct || p == capt)
		first = false
	}
	fprintf(f, "]}^n")
	fclose(f)
}

// ---------------------------------------------------------------------------
// A Career night (Loner-Strike's Career mode; the top of the file)
// ---------------------------------------------------------------------------

// ---- a Career clan's logo on its players (the Skin Studio's models) ---------------------------
// career_match.ini "models0=<ct model>,<t model>" and "models1=...": the app writes them for a
// clan whose logo goes on its players (Clan tab: logo on your players). Read here, before the
// rest of the file, as models are precached only now; a model that isn't there, or an empty
// name, is the game's own. Set on every spawn by the player's clan and side.
new g_LscModel[2][2][32]

public plugin_precache()
{
	new want[48]
	get_localinfo("ls_career", want, charsmax(want))
	if (!want[0])
		return
	new dir[128], path[192]
	get_datadir(dir, charsmax(dir))
	formatex(path, charsmax(path), "%s/gamemodes/career_match.ini", dir)
	new f = fopen(path, "rt")
	if (!f)
		return
	new line[256], id[48], bool:ours = false
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		if (equal(line, "id=", 3))
		{
			copy(id, charsmax(id), line[3])
			trim(id)
			ours = equal(id, want) != 0
		}
		else if (ours && equal(line, "look=", 5) && g_LookCount < LSC_LOOKS)
		{
			new who[32], rest[80], ct[32], t[32]
			strtok(line[5], who, charsmax(who), rest, charsmax(rest), ',')
			strtok(rest, ct, charsmax(ct), t, charsmax(t), ',')
			trim(who)
			new bool:a = lsc_look_ready(ct), bool:b = lsc_look_ready(t)
			if (who[0] && (a || b))
			{
				copy(g_LookName[g_LookCount], charsmax(g_LookName[]), who)
				copy(g_LookModel[g_LookCount][0], charsmax(g_LookModel[][]), ct)
				copy(g_LookModel[g_LookCount][1], charsmax(g_LookModel[][]), t)
				g_LookCount++
			}
		}
		else if (ours && equal(line, "lookyou=", 8))
		{
			new ct[32], t[32]
			strtok(line[8], ct, charsmax(ct), t, charsmax(t), ',')
			lsc_look_ready(ct)
			lsc_look_ready(t)
			copy(g_LookYou[0], charsmax(g_LookYou[]), ct)
			copy(g_LookYou[1], charsmax(g_LookYou[]), t)
		}
		else if (equal(line, "models", 6) && (line[6] == '0' || line[6] == '1') && line[7] == '=')
		{
			new c = line[6] - '0', ct[32], t[32]
			strtok(line[8], ct, charsmax(ct), t, charsmax(t), ',')
			trim(ct)
			trim(t)
			copy(g_LscModel[c][0], charsmax(g_LscModel[][]), ct)
			copy(g_LscModel[c][1], charsmax(g_LscModel[][]), t)
		}
	}
	fclose(f)
	for (new c = 0; c < 2; c++)
		for (new s = 0; s < 2; s++)
		{
			new m[32]
			copy(m, charsmax(m), g_LscModel[c][s])
			g_LscModel[c][s][0] = 0
			// (another night's file, or a name that isn't a plain model folder: stock)
			if (!ours || !m[0] || !lsc_model_ok(m))
				continue
			formatex(path, charsmax(path), "models/player/%s/%s.mdl", m, m)
			if (!file_exists(path))
			{
				log_amx("[Match] Career night: no %s, the game's own model instead", path)
				continue
			}
			precache_model(path)
			copy(g_LscModel[c][s], charsmax(g_LscModel[][]), m)
		}
}

// A person's own model from a look line, made ready: precached (and its texture file, so a joining player
// downloads both) when it's a plain name that's there; "" in place when it isn't. True when there's one.
bool:lsc_look_ready(m[])
{
	trim(m)
	if (!m[0])
		return false
	new path[96]
	formatex(path, charsmax(path), "models/player/%s/%s.mdl", m, m)
	if (!lsc_model_ok(m) || !file_exists(path))
	{
		log_amx("[Match] Career night: no %s, the clan's model instead", path)
		m[0] = 0
		return false
	}
	precache_model(path)
	formatex(path, charsmax(path), "models/player/%s/%sT.mdl", m, m)
	if (file_exists(path))
		precache_generic(path)
	return true
}

bool:lsc_model_ok(const m[])
{
	for (new i = 0; m[i]; i++)
		if (!((m[i] >= 'a' && m[i] <= 'z') || (m[i] >= '0' && m[i] <= '9') || m[i] == '_'))
			return false
	return true
}

lsc_set_model(id)
{
	new CsTeams:team = cs_get_user_team(id)
	if (team != CS_TEAM_CT && team != CS_TEAM_T)
		return
	new side = team == CS_TEAM_CT ? 0 : 1, m[32]
	lsc_own_look(id, side, m, charsmax(m))
	if (!m[0])
		copy(m, charsmax(m), g_LscModel[lsc_team_of(id)][side])
	if (m[0])
	{
		cs_set_user_model(id, m)
		g_LookSet[id] = true
	}
	// (his own model on the other side, none on this one: the game's own again)
	else if (g_LookSet[id])
	{
		cs_reset_user_model(id)
		g_LookSet[id] = false
	}
}

// A player's own model on a side ("" none): a bot by his name in the game; you (the person: on a co-op
// night the host, else whoever plays who isn't a bot)
lsc_own_look(id, side, m[], len)
{
	m[0] = 0
	if (is_user_bot(id))
	{
		new name[32]
		get_user_name(id, name, charsmax(name))
		for (new i = 0; i < g_LookCount; i++)
			if (equal(g_LookName[i], name))
			{
				copy(m, len, g_LookModel[i][side])
				return
			}
		return
	}
	if (g_LookYou[side][0] && (g_LscCoop ? lsc_pid(0) == id : !is_user_hltv(id)))
		copy(m, len, g_LookYou[side])
}

// lsc_looks (server console): who wears what now, for checks: "<name> <CT|T> <model> (own|clan|game)"
public srv_looks()
{
	server_print("[Match] Career looks: %d of their own, you %s,%s", g_LookCount, g_LookYou[0], g_LookYou[1])
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id))
			continue
		new CsTeams:team = cs_get_user_team(id)
		if (team != CS_TEAM_CT && team != CS_TEAM_T)
			continue
		new name[32], model[32], own[32], side = team == CS_TEAM_CT ? 0 : 1
		get_user_name(id, name, charsmax(name))
		cs_get_user_model(id, model, charsmax(model))
		lsc_own_look(id, side, own, charsmax(own))
		server_print("[Match] %s %s %s (%s)", name, side ? "T" : "CT", model, own[0] && equal(own, model) ? "own" : g_LscModel[lsc_team_of(id)][side][0] && equal(g_LscModel[lsc_team_of(id)][side], model) ? "clan" : "game")
	}
	return PLUGIN_HANDLED
}

// career_match.ini, when the app started this game for it (+localinfo ls_career <id>):
//   id=  kind=match|scrim  maxrounds=  playall=0|1  knife=0|1  overtime=0|1  side0=CT|T
//   human=0|1|-1  team0=  team1=  bots0=Name,Name,...  bots1=...
bool:lsc_load()
{
	new want[48]
	get_localinfo("ls_career", want, charsmax(want))
	if (!want[0])
		return false
	new path[192]
	formatex(path, charsmax(path), "%s/career_match.ini", g_DataDir)
	new f = fopen(path, "rt")
	if (!f)
	{
		log_amx("[Match] Career night %s: no career_match.ini", want)
		g_LscMissed = true
		return false
	}
	g_LscId[0] = g_LscKind[0] = 0
	g_LscMax = 30
	g_LscAll = false
	g_LscKnife = true
	g_LscOt = true
	g_LscPlans = false
	g_LscRoundTime = 0.0
	g_LscHost[0] = 0
	g_LscCaller[0] = g_LscYouPos[0] = 0
	g_LscKnows = false
	g_LscHuman = 0
	g_LscStart0 = CS_TEAM_CT
	g_LscBotN[0] = g_LscBotN[1] = 0
	g_LscResuming = false
	g_LscCoop = g_LscSpecs = g_LscHostWatch = false
	g_LscHostLocal = true
	g_LscHostAuth[0] = 0
	g_LscPeopleWait = 300
	g_LscHoldSecs = 180
	g_LscDebugDrop = false
	copy(g_LscName[0], charsmax(g_LscName[]), "Team 1")
	copy(g_LscName[1], charsmax(g_LscName[]), "Team 2")
	new line[512], key[16], val[400], humans[400], debugp[200]
	humans[0] = debugp[0] = 0
	while (!feof(f))
	{
		fgets(f, line, charsmax(line))
		trim(line)
		new eq = contain(line, "=")
		if (!line[0] || line[0] == ';' || eq <= 0)
			continue
		copy(key, min(eq, charsmax(key)), line)
		copy(val, charsmax(val), line[eq + 1])
		trim(key)
		trim(val)
		if (equal(key, "id"))             copy(g_LscId, charsmax(g_LscId), val)
		else if (equal(key, "kind"))      copy(g_LscKind, charsmax(g_LscKind), val)
		else if (equal(key, "maxrounds")) g_LscMax = clamp(str_to_num(val), 2, 30) & ~1
		else if (equal(key, "playall"))   g_LscAll = str_to_num(val) != 0
		else if (equal(key, "knife"))     g_LscKnife = str_to_num(val) != 0
		else if (equal(key, "overtime"))  g_LscOt = str_to_num(val) != 0
		else if (equal(key, "plans"))     g_LscPlans = str_to_num(val) != 0
		else if (equal(key, "roundtime")) g_LscRoundTime = floatclamp(str_to_float(val), 0.0, 9.0)
		else if (equal(key, "hostname"))  copy(g_LscHost, charsmax(g_LscHost), val)
		else if (equal(key, "caller"))    copy(g_LscCaller, charsmax(g_LscCaller), val)
		else if (equal(key, "youpos"))    copy(g_LscYouPos, charsmax(g_LscYouPos), val)
		else if (equal(key, "trust"))     g_LscTrust = clamp(str_to_num(val), 0, 100)
		else if (equal(key, "knows"))     g_LscKnows = str_to_num(val) != 0
		else if (equal(key, "human"))     g_LscHuman = clamp(str_to_num(val), -1, 1)
		else if (equal(key, "side0"))     g_LscStart0 = equali(val, "T") ? CS_TEAM_T : CS_TEAM_CT
		else if (equal(key, "team0"))     copy(g_LscName[0], charsmax(g_LscName[]), val)
		else if (equal(key, "team1"))     copy(g_LscName[1], charsmax(g_LscName[]), val)
		else if (equal(key, "bots0"))     lsc_names(val, 0)
		else if (equal(key, "bots1"))     lsc_names(val, 1)
		else if (equal(key, "host"))      { copy(g_LscHostAuth, charsmax(g_LscHostAuth), val); g_LscCoop = true; }
		else if (equal(key, "humans"))    { copy(humans, charsmax(humans), val); g_LscCoop = true; }
		else if (equal(key, "spectators")) g_LscSpecs = str_to_num(val) != 0
		else if (equal(key, "hostlocal")) g_LscHostLocal = str_to_num(val) != 0
		else if (equal(key, "hostwatch")) g_LscHostWatch = str_to_num(val) != 0
		else if (equal(key, "peoplewait")) g_LscPeopleWait = clamp(str_to_num(val), 5, 3600)
		else if (equal(key, "debugpeople")) copy(debugp, charsmax(debugp), val)
		else if (equal(key, "holdsecs"))  g_LscHoldSecs = clamp(str_to_num(val), 10, 600)
		else if (equal(key, "debugdrop")) g_LscDebugDrop = str_to_num(val) != 0
		else if (equal(key, "resume"))
		{
			new a[8], b[8], r[8]
			strtok(val, a, charsmax(a), val, charsmax(val), ',')
			strtok(val, b, charsmax(b), r, charsmax(r), ',')
			g_LscResume[0] = max(str_to_num(a), 0)
			g_LscResume[1] = max(str_to_num(b), 0)
			g_LscResume[2] = max(str_to_num(r), 0)
			g_LscResuming = g_LscResume[2] > 0
		}
	}
	fclose(f)
	if (!equal(g_LscId, want))
	{
		log_amx("[Match] Career night %s: career_match.ini is for %s", want, g_LscId)
		g_LscMissed = true
		return false
	}
	// (playing all rounds: no overtime, and a tie is a tie)
	if (g_LscAll)
		g_LscOt = false
	// (co-op needs your clan to have people: a night you watch is a night you watch)
	if (g_LscHuman < 0)
		g_LscCoop = false
	if (debugp[0] && g_LscHuman >= 0)
		g_LscCoop = true
	if (g_LscCoop)
		lsc_people_load(humans, debugp)
	return true
}

// A name from career_match.ini, made safe for the console in place (F7-01): it goes into
// server_cmd("bot_add_t ^"%s^""), where a quote would end the name and a ";" or a line break
// start a command of the file's choosing. The app never writes them; a file from elsewhere might.
// Returns the new length.
lsc_plain_name(name[])
{
	new n = 0
	for (new i = 0; name[i]; i++)
	{
		new c = name[i]
		if (c == '"' || c == ';' || (c >= 0 && c < 32) || c == 127)
			continue
		name[n++] = c
	}
	name[n] = 0
	trim(name)
	return strlen(name)
}

// Whether a name may go into a console command as it is (the last check before server_cmd)
bool:lsc_cmd_safe(const name[])
{
	if (!name[0])
		return false
	for (new i = 0; name[i]; i++)
	{
		new c = name[i]
		if (c == '"' || c == ';' || (c >= 0 && c < 32) || c == 127)
			return false
	}
	return true
}

// bot_add_<side> "<name>", only for a name that can't leave its quotes
lsc_bot_add(CsTeams:side, const name[])
{
	if (!lsc_cmd_safe(name))
	{
		log_amx("[Match] Career night %s: a player's name isn't safe for the console, not added", g_LscId)
		return
	}
	server_cmd("bot_add_%s ^"%s^"", side == CS_TEAM_CT ? "ct" : "t", name)
}

// "Name,Name,..." into clan t's players
lsc_names(const list[], t)
{
	new name[32], n = 0, i = 0
	for (;;)
	{
		new c = list[i]
		if (c == ',' || !c)
		{
			name[n] = 0
			lsc_plain_name(name)
			if (name[0] && g_LscBotN[t] < LSC_BOTS)
				copy(g_LscBots[t][g_LscBotN[t]++], charsmax(g_LscBots[][]), name)
			n = 0
			if (!c)
				break
		}
		else if (n < charsmax(name))
			name[n++] = c
		i++
	}
}

// what the night changes, as it was before (lsc_fix_cvars, the end of the match)
new const LSC_KEEP[][] = { "mp_round_infinite", "bot_stop", "hostname", "bot_quota" }
new g_LscWas[sizeof LSC_FIX / 2 + sizeof LSC_KEEP][64], bool:g_LscWasSaved

lsc_save_cvars()
{
	if (g_LscWasSaved)
		return
	g_LscWasSaved = true
	new n = 0
	for (new i = 0; i < sizeof LSC_FIX; i += 2)
	{
		g_LscWas[n][0] = 0
		if (get_cvar_pointer(LSC_FIX[i]))
			get_cvar_string(LSC_FIX[i], g_LscWas[n], charsmax(g_LscWas[]))
		n++
	}
	for (new i = 0; i < sizeof LSC_KEEP; i++)
	{
		g_LscWas[n][0] = 0
		if (get_cvar_pointer(LSC_KEEP[i]))
			get_cvar_string(LSC_KEEP[i], g_LscWas[n], charsmax(g_LscWas[]))
		n++
	}
}

lsc_restore_cvars()
{
	if (!g_LscWasSaved)
		return
	new n = 0
	for (new i = 0; i < sizeof LSC_FIX; i += 2)
	{
		if (get_cvar_pointer(LSC_FIX[i]))
			set_cvar_string(LSC_FIX[i], g_LscWas[n])
		n++
	}
	for (new i = 0; i < sizeof LSC_KEEP; i++)
	{
		if (get_cvar_pointer(LSC_KEEP[i]))
			set_cvar_string(LSC_KEEP[i], g_LscWas[n])
		n++
	}
	g_LscWasSaved = false
}

lsc_fix_cvars()
{
	lsc_save_cvars()
	for (new i = 0; i < sizeof LSC_FIX; i += 2)
	{
		if (!get_cvar_pointer(LSC_FIX[i]))
			continue
		new cur[16]
		get_cvar_string(LSC_FIX[i], cur, charsmax(cur))
		if (!equal(cur, LSC_FIX[i + 1]))
			set_cvar_string(LSC_FIX[i], LSC_FIX[i + 1])
	}
}

lsc_begin()
{
	lsc_fix_cvars()
	g_LscLineupOk = -1
	g_LscLineupSide[0][0] = g_LscLineupSide[1][0] = 0
	// the scoreboard's title: tonight's clans and what it is (the server's saved name comes back
	// with the next normal game: it's set again from friends.cfg)
	if (g_LscHost[0])
		set_cvar_string("hostname", g_LscHost)
	// Misc Stats' pub announcements (its red "Prepare to FIGHT! Round 1" sat on top of the match's
	// green "LIVE" at the start, both centered at 0.3; then its multi-kill and round lines) aren't
	// for a clan match: off for the night (a map change brings it back)
	if (is_plugin_loaded("miscstats.amxx", true) != -1 && !feel_ask("feel_quake"))
		pause("ac", "miscstats.amxx")
	// only the night's players: nobody from the quota
	server_cmd("bot_kick")
	server_cmd("bot_quota 0")
	g_LscAdds = 0
	g_LscMixedRun = 0
	g_LscSidesKnown = false
	g_LscAllInAt = 0.0
	g_StN = 0
	g_RN = 0
	// (co-op: warmup waits for the people from now; the brain's people list is set going live)
	g_LscWarmAt = get_gametime()
	g_LscSayPeopleAt = get_gametime() + 8.0
	if (get_cvar_pointer("bot_ls_people"))
		set_cvar_string("bot_ls_people", "")
	if (get_cvar_pointer("bot_ls_people_bots"))
		set_cvar_num("bot_ls_people_bots", lsc_debug_people() ? 1 : 0)
	set_task(2.0, "task_lsc_add", TASK_LSC, _, _, "b")
	server_print("[Match] Career night %s (%s): %s vs %s", g_LscId, g_LscKind, g_LscName[0], g_LscName[1])
	// (the app knows the night took: it's in the game now)
	lsc_write_live()
}

// A player by exact name (0: not here)
lsc_find(const name[])
{
	new n[32]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p))
			continue
		get_user_name(p, n, charsmax(n))
		if (equal(n, name))
			return p
	}
	return 0
}

// The side clan c plays on now. Before the match (warmup) the side the night starts it on: team0
// on side0, team1 on the other, never where someone happens to stand. (It followed the person: one
// who joined T before the bots came in put their clan on T, and the other clan, with nobody in yet,
// on its start side, T as well: both clans on T, 2026-12-11.) From the knife round on, where its
// players are (the side vote's swap, half-time), else the other side of the other clan's
CsTeams:lsc_side_of(c)
{
	new CsTeams:other = g_LscStart0 == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT
	new CsTeams:start = c == 0 ? g_LscStart0 : other
	if (g_Phase == PH_NONE || g_Phase == PH_WARMUP)
		return start
	for (new k = 0; k < 2; k++)
	{
		new cc = k ? 1 - c : c
		for (new i = 0; i < g_LscBotN[cc]; i++)
		{
			new p = lsc_find(g_LscBots[cc][i])
			if (p && on_team(p))
				return k ? lsc_other(cs_get_user_team(p)) : cs_get_user_team(p)
		}
		if (cc == g_LscHuman)
			for (new p = 1; p <= MaxClients; p++)
				if (is_human(p) && on_team(p) && (!g_LscCoop || lsc_plays(p)))
					return k ? lsc_other(cs_get_user_team(p)) : cs_get_user_team(p)
	}
	return start
}

CsTeams:lsc_other(CsTeams:side)
{
	return side == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT
}

// The clan a player of tonight's is in (one of its bots by name, a friend's stand-in, the
// person or a co-op friend); -1 anyone else (a stranger, a spectator)
lsc_clan_of(id)
{
	new name[32]
	get_user_name(id, name, charsmax(name))
	for (new c = 0; c < 2; c++)
		for (new i = 0; i < g_LscBotN[c]; i++)
			if (equal(g_LscBots[c][i], name))
				return c
	if (g_LscHuman < 0)
		return -1
	for (new k = 1; k < g_LscPN; k++)
		if (equal(g_LscPName[k], name))
			return g_LscHuman
	if (is_user_bot(id) || is_user_hltv(id) || (g_LscCoop && !lsc_plays(id)))
		return -1
	return g_LscHuman
}

// A player of tonight's to their clan's side (warmup: back in in a moment)
lsc_move(id, CsTeams:side)
{
	if (is_user_alive(id))
		user_silentkill(id)
	cs_set_user_team(id, side)
	if (g_Phase == PH_WARMUP)
		queue_respawn(id, 0.5)
}

// Each clan all on one side and the two on different sides (the person with their clan). fix: anyone
// on the wrong side goes to their clan's: in warmup the night's start sides, later the side most of
// the clan is on (after the knife round's vote the swap moved everyone). How many were (are) wrong.
lsc_lineup(bool:fix)
{
	new n[2][2]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || !on_team(p))
			continue
		new c = lsc_clan_of(p)
		if (c >= 0)
			n[c][cs_get_user_team(p) == CS_TEAM_CT ? 0 : 1]++
	}
	new CsTeams:want0
	if (g_Phase == PH_WARMUP || g_Phase == PH_NONE)
		want0 = g_LscStart0
	// (live: where the match has clan 0 now, its start and every switch since; N-01: after the bots
	// came back on mixed teams, the side most of a clan stood on was a guess)
	else if ((g_Phase == PH_LIVE || g_Phase == PH_OVER) && g_LscSidesKnown)
		want0 = lsc_live_side(0)
	else if (n[0][0] != n[0][1])
		want0 = n[0][0] > n[0][1] ? CS_TEAM_CT : CS_TEAM_T
	else if (n[1][0] != n[1][1])
		want0 = n[1][0] > n[1][1] ? CS_TEAM_T : CS_TEAM_CT
	else
		want0 = g_LscStart0
	new wrong = 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || !on_team(p))
			continue
		new c = lsc_clan_of(p)
		if (c < 0)
			continue
		new CsTeams:want = c == 0 ? want0 : lsc_other(want0)
		if (cs_get_user_team(p) == want)
			continue
		wrong++
		if (fix)
		{
			new name[32]
			get_user_name(p, name, charsmax(name))
			log_amx("[Match] Career night %s: %s (%s) was on %s, moved to %s", g_LscId, name, g_LscName[c],
				cs_get_user_team(p) == CS_TEAM_CT ? "CT" : "T", want == CS_TEAM_CT ? "CT" : "T")
			lsc_move(p, want)
		}
	}
	return wrong
}

// The night's teams as the match starts (its first live round), from the server's own player list:
// the AMX log line and career_live.json's "lineup" (the night tests check them)
lsc_lineup_note()
{
	new names[2][300], json[2][420], cnt[2], clans[2] = { -1, -1 }, bool:mixed
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_hltv(p) || !on_team(p))
			continue
		new s = cs_get_user_team(p) == CS_TEAM_CT ? 0 : 1
		new c = lsc_clan_of(p)
		if (c < 0 || (clans[s] >= 0 && clans[s] != c))
			mixed = true
		if (c >= 0 && clans[s] < 0)
			clans[s] = c
		new name[32], esc[72]
		get_user_name(p, name, charsmax(name))
		json_escape(name, esc, charsmax(esc))
		format(names[s], charsmax(names[]), "%s%s%s", names[s], cnt[s] ? ", " : "", name)
		format(json[s], charsmax(json[]), "%s%s^"%s^"", json[s], cnt[s] ? "," : "", esc)
		cnt[s]++
	}
	g_LscLineupOk = !mixed && cnt[0] && cnt[1] && clans[0] != clans[1] && !lsc_lineup(false) ? 1 : 0
	copy(g_LscLineupSide[0], charsmax(g_LscLineupSide[]), json[0])
	copy(g_LscLineupSide[1], charsmax(g_LscLineupSide[]), json[1])
	log_amx("[Match] Career night %s lineup at the start (%s): CT %s: %s | T %s: %s", g_LscId, g_LscLineupOk ? "ok" : "WRONG",
		clans[0] >= 0 ? g_LscName[clans[0]] : "?", names[0], clans[1] >= 0 ? g_LscName[clans[1]] : "?", names[1])
}

// The side your clan is on now (co-op)
// A clan's side in the live match: the match team it plays as (g_LscOf0) and that team's side now (g_Side0)
CsTeams:lsc_live_side(c)
{
	new t = c == 0 ? g_LscOf0 : 1 - g_LscOf0
	return t == 0 ? g_Side0 : (g_Side0 == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT)
}

// A side with nobody on it (a person dropped, the bots taken out)
bool:lsc_side_empty()
{
	new n[2]
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && on_team(p))
			n[cs_get_user_team(p) == CS_TEAM_CT ? 0 : 1]++
	return !n[0] || !n[1]
}

// A solo Career night, live: the night's players as they were, on their clan's side. A listed bot
// that's gone comes back (by name, on its side), one on the wrong side moves, a bot that isn't
// tonight's goes; the person goes to their clan's side. `respawn`: at a new round's freeze, everyone
// moved spawns there; mid-round only the dead move (N-01: after a person's drop and rejoin the clans
// came back mixed across the sides and stayed so).
// The quota (PL-11): the game's quota manager (every 0.3 s) adds a random profile whenever bot_quota
// is above the bots in, and bot_add_<side> "<name>" raises bot_quota by one. So it's never set to the
// whole night ahead of a named add (that left it one past the night once the add came in: a stranger
// in the next freeze, playing a round). It follows the night's bots that are in, and each named add
// brings it up by one. The strangers' kicks and the quota go through the command buffer in order
// (kicks, then the quota, then the adds), so the game never sees a quota below the bots still in
// (it would kick one of its own choosing) or above them (it would add one).
lsc_keep_teams(bool:respawn)
{
	if (!g_Lsc || g_LscCoop || g_Phase != PH_LIVE || !g_LscSidesKnown)
		return
	new have = 0, out = 0
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || !is_user_bot(p) || is_user_hltv(p))
			continue
		if (lsc_clan_of(p) < 0)
		{
			new name[32]
			get_user_name(p, name, charsmax(name))
			log_amx("[Match] Career night %s: %s isn't one of tonight's players: out", g_LscId, name)
			server_cmd("kick #%d", get_user_userid(p))
			out++
		}
		else
			have++
	}
	// (now: the bots that are in, strangers too, until their kicks run; after the kicks, the night's)
	if (get_cvar_num("bot_quota") != have + out)
		set_cvar_num("bot_quota", have + out)
	if (out)
		server_cmd("bot_quota %d", have)
	for (new c = 0; c < 2; c++)
	{
		new CsTeams:side = lsc_live_side(c)
		for (new i = 0; i < g_LscBotN[c]; i++)
		{
			new p = lsc_find(g_LscBots[c][i])
			if (!p)
				lsc_bot_add(side, g_LscBots[c][i])
			else
				lsc_keep_side(p, side, respawn)
		}
	}
	new person = 0
	for (new p = 1; p <= MaxClients && !person; p++)
		if (is_human(p) && !is_user_hltv(p))
			person = p
	if (person && g_LscHuman >= 0 && (on_team(person) || respawn))
		lsc_keep_side(person, lsc_live_side(g_LscHuman), respawn)
}

lsc_keep_side(p, CsTeams:side, bool:respawn)
{
	if (cs_get_user_team(p) == side || (!respawn && is_user_alive(p)))
		return
	new name[32]
	get_user_name(p, name, charsmax(name))
	log_amx("[Match] Career night %s: %s back on %s", g_LscId, name, side == CS_TEAM_CT ? "CT" : "T")
	if (is_user_alive(p))
		user_silentkill(p)
	cs_set_user_team(p, side)
	if (respawn)
		ExecuteHamB(Ham_CS_RoundRespawn, p)
}

public task_lsc_keep()
{
	lsc_keep_teams(false)
}

CsTeams:lsc_clan_side()
{
	if ((g_Phase == PH_LIVE || g_Phase == PH_OVER) && g_LscHuman >= 0)
	{
		new t = g_LscHuman == 0 ? g_LscOf0 : 1 - g_LscOf0
		return t == 0 ? g_Side0 : (g_Side0 == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT)
	}
	return lsc_side_of(g_LscHuman >= 0 ? g_LscHuman : 0)
}

// Which clan a player is in (by name, a person by the clan they play for)
lsc_team_of(id)
{
	new name[32]
	get_user_name(id, name, charsmax(name))
	for (new c = 0; c < 2; c++)
		for (new i = 0; i < g_LscBotN[c]; i++)
			if (equal(g_LscBots[c][i], name))
				return c
	// (co-op: a friend's stand-in bot plays for your clan too)
	for (new k = 1; k < g_LscPN && g_LscHuman >= 0; k++)
		if (equal(g_LscPName[k], name))
			return g_LscHuman
	if (!is_user_bot(id) && g_LscHuman >= 0)
		return g_LscHuman
	return cs_get_user_team(id) == lsc_side_of(0) ? 0 : 1
}

lsc_missing()
{
	new n = 0
	for (new c = 0; c < 2; c++)
		for (new i = 0; i < g_LscBotN[c]; i++)
			if (!lsc_find(g_LscBots[c][i]))
				n++
	return n
}

// Adds whoever of the night's players isn't in yet, on their clan's side (every 2 s in warmup)
public task_lsc_add()
{
	if (!g_Lsc || g_Phase != PH_WARMUP)
	{
		remove_task(TASK_LSC)
		return
	}
	lsc_fix_cvars()
	if (!lsc_missing())
	{
		// (all in: the quota is the night's players, so nothing adds a stranger or takes one out)
		new want = g_LscBotN[0] + g_LscBotN[1] + lsc_standins()
		if (get_cvar_num("bot_quota") != want)
			set_cvar_num("bot_quota", want)
		return
	}
	if (++g_LscAdds > 10)
	{
		if (g_LscAdds == 11)
			log_amx("[Match] Career night %s: %d players couldn't be added (BotProfile_Career.db?)", g_LscId, lsc_missing())
		return
	}
	for (new c = 0; c < 2; c++)
	{
		new CsTeams:side = lsc_side_of(c)
		for (new i = 0; i < g_LscBotN[c]; i++)
			if (!lsc_find(g_LscBots[c][i]))
				lsc_bot_add(side, g_LscBots[c][i])
	}
}

// Warmup on a Career night: the person on their clan's side, the HUD, and the start once
// everyone's in (when the person types /ready, or by itself after a minute and a half)
#define LSC_WAIT 90
bool:lsc_warmup_tick()
{
	// tonight's players on their clan's side (anyone who came in on the other, by whatever: a
	// person's own pick, a leftover bot_join_team)
	lsc_lineup(true)
	new humans = 0, ready = 0
	new CsTeams:mine = g_LscHuman >= 0 ? lsc_side_of(g_LscHuman) : CS_TEAM_SPECTATOR
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_human(p))
			continue
		new CsTeams:t = cs_get_user_team(p)
		// (co-op: only tonight's people play and count; anyone else watches. Not known yet: in a moment)
		if (g_LscCoop && g_LscRole[p] == -1)
			continue
		if (g_LscHuman < 0 || (g_LscCoop && !lsc_plays(p)))
		{
			// nobody plays tonight (or the host coaches from the side): a person here watches
			if (t == CS_TEAM_T || t == CS_TEAM_CT)
			{
				if (is_user_alive(p))
					user_silentkill(p)
				cs_set_user_team(p, CS_TEAM_SPECTATOR)
			}
			continue
		}
		humans++
		if (g_Ready[p])
			ready++
		if (t == mine)
			continue
		if (t == CS_TEAM_T || t == CS_TEAM_CT)
		{
			if (is_user_alive(p))
				user_silentkill(p)
			cs_set_user_team(p, mine)
			queue_respawn(p, 0.5)
		}
		else
		{
			// not on a team yet: join them up, but only once they've been in a few seconds and
			// at most every 4 s. Each try makes the game open (and close) its team and class
			// menus on their screen; tried every second while the client was still setting up
			// (the welcome window, the first menus), the CS client crashed under Wine with a
			// VGUI heap assert (vgui2 Panel.cpp, 2026-12-09)
			new Float:now = get_gametime()
			if (get_user_time(p, 1) >= 3 && now >= g_LscJoinTry[p])
			{
				g_LscJoinTry[p] = now + 4.0
				engclient_cmd(p, "jointeam", mine == CS_TEAM_T ? "1" : "2")
				engclient_cmd(p, "joinclass", "5")
			}
		}
	}
	// (co-op: the people not here yet too; and a green line now and then naming tonight's people)
	new missing = lsc_missing() + lsc_people_missing()
	if (g_LscCoop && get_gametime() >= g_LscSayPeopleAt)
	{
		g_LscSayPeopleAt = get_gametime() + 45.0
		lsc_say_people()
	}
	set_hudmessage(120, 200, 255, 0.02, 0.2, 0, 0.0, 1.1, 0.0, 0.0, -1)
	if (missing)
	{
		g_LscAllInAt = 0.0
		for (new p = 1; p <= MaxClients; p++)
			if (is_human(p))
				ShowSyncHudMsg(p, g_Hud, "%s", ls_cmd_text(p, "SC_HUD_CAREER_JOIN", g_LscName[0], g_LscName[1], missing))
		return true
	}
	if (g_LscAllInAt == 0.0)
		g_LscAllInAt = get_gametime()
	new left = max(0, LSC_WAIT - floatround(get_gametime() - g_LscAllInAt))
	if ((!humans || ready >= humans || !left) && !task_exists(TASK_START))
		set_task(3.0, "task_start", TASK_START)
	for (new p = 1; p <= MaxClients; p++)
		if (is_human(p))
			ShowSyncHudMsg(p, g_Hud, "%s", ls_cmd_text(p, "SC_HUD_CAREER_READY", g_LscName[0], g_LscName[1], left))
	return true
}

lsc_keep_watching()
{
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_human(p) || !on_team(p))
			continue
		if (is_user_alive(p))
			user_silentkill(p)
		cs_set_user_team(p, CS_TEAM_SPECTATOR)
	}
}

// Going live: which match team each clan is, and a clean sheet
lsc_live()
{
	g_LscOf0 = lsc_side_of(0) == CS_TEAM_CT ? 0 : 1
	g_LscSidesKnown = true
	g_StN = 0
	g_RN = 0
	g_KN = 0
	if (g_LscResuming)
		lsc_resume()
	lsc_round_snapshot(false)
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_hltv(p) && on_team(p))
			lsc_stat(p)
	remove_task(TASK_LSC)
	lsc_plans()
	lsc_calls_on()
	if (g_LscHost[0])
		set_cvar_string("hostname", g_LscHost)
	// (co-op: someone who dropped in the knife round is waited for at the first freeze time)
	if (g_LscCoop && lsc_waiting())
		set_task(2.5, "task_lsc_hold_want")
	// (the night's feed says live now, a resumed night's score in it: the app's Timeout trusts the newer
	// of this and scrim_status.json, and the warmup's feed said warmup until round 1 ended; TO-1)
	lsc_write_live()
}

// The caller and your spot for the brain, and the calls said in team chat (a brain without them:
// nothing changes)
lsc_calls_on()
{
	if (get_cvar_pointer("bot_ls_caller"))
		set_cvar_string("bot_ls_caller", g_Lsc ? g_LscCaller : "")
	if (get_cvar_pointer("bot_ls_you_kind"))
		set_cvar_string("bot_ls_you_kind", g_Lsc && g_LscHuman >= 0 && !(g_LscCoop && g_LscHostWatch) ? g_LscYouPos : "")
	if (get_cvar_pointer("gm_career_trust"))
		set_cvar_num("gm_career_trust", g_LscTrust)
	if (get_cvar_pointer("bot_ls_knows"))
		set_cvar_string("bot_ls_knows", g_Lsc && g_LscKnows ? "career" : "")
	if (get_cvar_pointer("bot_ls_dryrun"))
		set_cvar_num("bot_ls_dryrun", g_Lsc && equal(g_LscKind, "dryrun") ? 1 : 0)
	if (get_cvar_pointer("gm_career_calls"))
		set_cvar_string("gm_career_calls", "")
	// your spot's calls (each person's on a co-op night: bot_ls_people); the ones the brain left in its
	// cvars from before aren't tonight's
	g_LscYouSerial = max(lsc_cvar_serial("ls_you_t"), lsc_cvar_serial("ls_you_ct"))
	lsc_people_cvar()
	for (new i = 0; i < LSC_PEOPLE; i++)
	{
		g_LscSlotTold[i] = 0
		g_LscSlotSerial[i] = lsc_slot_serial(i, CS_TEAM_T)
		g_LscSlotSerial[i] = max(g_LscSlotSerial[i], lsc_slot_serial(i, CS_TEAM_CT))
	}
	remove_task(TASK_LSC_CALLS)
	if (g_Lsc && g_LscCaller[0] && g_LscHuman >= 0)
		set_task(0.5, "lsc_calls_tick", TASK_LSC_CALLS, "", 0, "b")
}

// The person playing tonight (0: none)
lsc_person()
{
	for (new p = 1; p <= MaxClients; p++)
		if (is_human(p) && on_team(p))
			return p
	return 0
}

// The caller on the person's side, alive (0: none)
lsc_caller_bot(person)
{
	if (!person || !g_LscCaller[0])
		return 0
	new CsTeams:t = cs_get_user_team(person), name[32]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || !is_user_bot(p) || !is_user_alive(p) || cs_get_user_team(p) != t)
			continue
		get_user_name(p, name, charsmax(name))
		if (equali(name, g_LscCaller))
			return p
	}
	return 0
}

// A nav place for chat: "BombsiteB" -> "bombsite b", "MiddleDoors" -> "middle doors"
lsc_place(const src[], out[], len)
{
	new n = 0
	for (new i = 0; src[i] && n < len - 1; i++)
	{
		new ch = src[i]
		new bool:up = ch >= 'A' && ch <= 'Z', bool:dig = ch >= '0' && ch <= '9'
		new bool:prevDig = src[i - (i > 0 ? 1 : 0)] >= '0' && src[i - (i > 0 ? 1 : 0)] <= '9'
		if (i > 0 && (up || (dig && !prevDig)) && n < len - 2)
			out[n++] = ' '
		out[n++] = up ? ch + 32 : ch
	}
	out[n] = 0
}

public lsc_calls_tick()
{
	if (!g_Lsc || g_Phase != PH_LIVE)
		return
	if (g_LscCoop)
	{
		lsc_calls_tick_coop()
		return
	}
	new person = lsc_person()
	if (!person)
		return
	new bool:ct = cs_get_user_team(person) == CS_TEAM_CT
	new v[96], serial[12], rest[84]
	// your spot this round: "<serial> <group> <place> ..."
	get_cvar_string(ct ? "ls_you_ct" : "ls_you_t", v, charsmax(v))
	strtok(v, serial, charsmax(serial), rest, charsmax(rest), ' ')
	// (serials only go up: a bigger one is this round's call, a smaller one an old one left in the cvar)
	if (serial[0] && str_to_num(serial) > g_LscYouSerial)
	{
		g_LscYouSerial = str_to_num(serial)
		// (the place is a word of its own: "<group> <place> <went>")
		new grp[8], at[40], place[48], went[8]
		strtok(rest, grp, charsmax(grp), rest, charsmax(rest), ' ')
		strtok(rest, at, charsmax(at), went, charsmax(went), ' ')
		new bot = lsc_caller_bot(person)
		if (bot && at[0] && !equal(at, "-"))
		{
			new you[32]
			get_user_name(person, you, charsmax(you))
			lsc_place(at, place, charsmax(place))
			bot_line(bot, true, fmt(ct ? "%s you hold %s" : "%s you take %s", you, place), true)
		}
	}
	// a call mid-round: "<serial> <caller>|<call>|<place>"
	get_cvar_string(ct ? "ls_call_ct" : "ls_call_t", v, charsmax(v))
	strtok(v, serial, charsmax(serial), rest, charsmax(rest), ' ')
	if (serial[0] && str_to_num(serial) != g_LscCallSerial)
	{
		g_LscCallSerial = str_to_num(serial)
		new who[32], call[16], at[40], place[48]
		strtok(rest, who, charsmax(who), rest, charsmax(rest), '|')
		strtok(rest, call, charsmax(call), at, charsmax(at), '|')
		new bot = lsc_caller_bot(person)
		if (bot && equali(who, g_LscCaller) && equal(call, "rotate"))
		{
			lsc_place(at, place, charsmax(place))
			bot_line(bot, true, fmt("rotate %s", place), true)
		}
	}
}

// ---- co-op Career: tonight's people ---------------------------------------------------------------

// humans= "<SteamID>|<game name>|<pos>;..." and debugpeople= "<bot>/<pos>,..." into the people (0 the host)
lsc_people_load(const humans[], const debugp[])
{
	g_LscPN = 1
	g_LscPName[0][0] = g_LscPAuth[0][0] = g_LscPPos[0][0] = 0
	g_LscPBot[0] = false
	new rest[400], one[100], auth[44], name[32], pos[12]
	copy(rest, charsmax(rest), humans)
	while (rest[0] && g_LscPN < LSC_PEOPLE)
	{
		strtok(rest, one, charsmax(one), rest, charsmax(rest), ';')
		trim(one)
		if (!one[0])
			continue
		strtok(one, auth, charsmax(auth), one, charsmax(one), '|')
		strtok(one, name, charsmax(name), pos, charsmax(pos), '|')
		trim(auth)
		lsc_plain_name(name)
		trim(pos)
		if (!name[0])
			continue
		new k = g_LscPN++
		copy(g_LscPAuth[k], charsmax(g_LscPAuth[]), auth)
		copy(g_LscPName[k], charsmax(g_LscPName[]), name)
		copy(g_LscPPos[k], charsmax(g_LscPPos[]), pos)
		g_LscPBot[k] = false
	}
	copy(rest, charsmax(rest), debugp)
	while (rest[0] && g_LscPN < LSC_PEOPLE)
	{
		strtok(rest, one, charsmax(one), rest, charsmax(rest), ',')
		trim(one)
		if (!one[0])
			continue
		strtok(one, name, charsmax(name), pos, charsmax(pos), '/')
		lsc_plain_name(name)
		trim(pos)
		if (!name[0])
			continue
		new k = g_LscPN++
		g_LscPAuth[k][0] = 0
		copy(g_LscPName[k], charsmax(g_LscPName[]), name)
		copy(g_LscPPos[k], charsmax(g_LscPPos[]), pos)
		g_LscPBot[k] = true
	}
	for (new k = 0; k < LSC_PEOPLE; k++)
	{
		g_LscPState[k] = PS_ABSENT
		g_LscPId[k] = 0
		g_LscPWaitFrom[k] = 0
	}
	g_DropN = 0
	g_LscHold = g_LscHoldNext = false
	server_print("[Match] Co-op Career night: %d people (%d friends listed), spectators %s", g_LscPN, g_LscPN - 1 - lsc_debug_people(), g_LscSpecs ? "on" : "off")
}

// debugpeople's bots (bench tests)
lsc_debug_people()
{
	new n = 0
	for (new k = 0; k < g_LscPN; k++)
		if (g_LscPBot[k])
			n++
	return n
}

// Person k's player now (0: not here, or a stand-in plays for them)
lsc_pid(k)
{
	if (k < 0 || k >= g_LscPN)
		return 0
	if (g_LscPBot[k])
	{
		// (debugdrop: dropped, or its stand-in in, it's away)
		if (g_LscPState[k] == PS_DROPPED || g_LscPState[k] == PS_STANDIN)
			return 0
		new p = lsc_find(g_LscPName[k])
		return p && is_user_bot(p) ? p : 0
	}
	new p = g_LscPId[k]
	return g_LscPState[k] == PS_HERE && p && is_user_connected(p) ? p : 0
}

// Person k can drop and be waited for: a person, or a debugpeople bot with debugdrop=1
bool:lsc_droppable(k)
{
	return !g_LscPBot[k] || g_LscDebugDrop
}

// A real ID (a SteamID, or Reunion's VALVE_ one), not STEAM_ID_LAN / _PENDING / BOT / HLTV
bool:lsc_real_id(const auth[])
{
	if (!equal(auth, "STEAM_", 6) && !equal(auth, "VALVE_", 6))
		return false
	return contain(auth, "_ID_") == -1 && auth[6] >= '0' && auth[6] <= '9'
}

// The same account (the universe digit aside: STEAM_0:1:23 is STEAM_1:1:23)
bool:lsc_same_id(const a[], const b[])
{
	if (!a[0] || !b[0])
		return false
	new ca = contain(a, ":"), cb = contain(b, ":")
	if (ca < 0 || cb < 0)
		return equali(a, b) != 0
	return equali(a, b, 6) && equali(a[ca], b[cb])
}

public client_authorized(id)
{
	lsc_identify(id)
}

public client_putinserver(id)
{
	// (the person back in a solo Career night: their drop isn't how the night's game ended, so a
	// crash later is judged as the crash it is, not as leaving; N-02)
	if (g_Lsc && !g_LscCoop && g_LscLive && !is_user_bot(id) && !is_user_hltv(id) && equal(g_LscEnd, "left"))
	{
		g_LscEnd[0] = 0
		lsc_write_live()
	}
	lsc_identify(id)
	// (a friend's name again, now they're in: the game may have numbered it while a stand-in had it)
	if (g_Lsc && g_LscCoop && lsc_is_person(id) && g_LscRole[id] > 0)
		lsc_force_name(id)
}

// A friend keeps their listed name all night; the host's own is noted when he changes it
public client_infochanged(id)
{
	if (!g_Lsc || !g_LscCoop || !lsc_is_person(id) || is_user_bot(id))
		return
	new slot = g_LscRole[id], name[32]
	get_user_info(id, "name", name, charsmax(name))
	if (slot == 0)
		copy(g_LscPName[0], charsmax(g_LscPName[]), name)
	else if (!equal(name, g_LscPName[slot]))
		set_user_info(id, "name", g_LscPName[slot])
}

lsc_force_name(id)
{
	new slot = g_LscRole[id], name[32]
	if (slot <= 0 || slot >= g_LscPN || !is_user_connected(id))
		return
	get_user_info(id, "name", name, charsmax(name))
	if (!equal(name, g_LscPName[slot]))
		set_user_info(id, "name", g_LscPName[slot])
}

public task_lsc_name(taskid)
{
	new id = taskid - TASK_LSC_NAME
	if (is_user_connected(id) && lsc_is_person(id))
		lsc_force_name(id)
}

// Whether an address (get_user_ip without the port) is the host's own computer: 127.0.0.1 exactly
bool:lsc_local_ip(const ip[])
{
	return equal(ip, "127.0.0.1") || equal(ip, "loopback")
}

// Who a joining person is tonight: the host, a listed friend, or someone else (a spectator or kicked)
lsc_identify(id)
{
	if (!g_Lsc || !g_LscCoop || id < 1 || id > MaxClients || !is_user_connected(id) || is_user_bot(id) || is_user_hltv(id) || g_LscRole[id] != -1)
		return
	new auth[44], name[32]
	get_user_authid(id, auth, charsmax(auth))
	// (not known yet: client_authorized comes)
	if (containi(auth, "PENDING") != -1)
		return
	get_user_name(id, name, charsmax(name))
	new bool:real = lsc_real_id(auth), slot = -1, ip[24]
	get_user_ip(id, ip, charsmax(ip), 1)
	// (a listen server's own player is the host, whatever his ID; so is whoever joins from this
	// computer: the host's game always does, by 127.0.0.1, and his SteamID may not be known. Not any
	// 127.x: a test's friend stand-in joins from 127.0.0.2, career-night-tests)
	new bool:local = g_LscHostLocal && lsc_local_ip(ip)
	if ((!is_dedicated_server() && id == 1) || local)
		slot = 0
	else if (real)
	{
		if (lsc_same_id(auth, g_LscHostAuth))
			slot = 0
		for (new k = 1; k < g_LscPN && slot < 0; k++)
			if (!g_LscPBot[k] && lsc_same_id(auth, g_LscPAuth[k]))
				slot = k
	}
	else
	{
		// (no real IDs here, a LAN: a friend by the name their app gave them)
		for (new k = 1; k < g_LscPN && slot < 0; k++)
			if (!g_LscPBot[k] && equal(name, g_LscPName[k]))
				slot = k
	}
	// (the same person twice: the second one watches; but the host from this computer is the host, and
	// whoever had his place watches instead)
	new other = slot >= 0 && g_LscPState[slot] == PS_HERE ? g_LscPId[slot] : 0
	if (other && other != id && is_user_connected(other))
	{
		if (slot == 0 && local)
		{
			g_LscRole[other] = LSC_ROLE_SPEC
			if (!g_LscSpecs)
				set_task(0.2, "task_lsc_kick", TASK_LSC_KICK + other)
		}
		else
			slot = -1
	}
	if (slot < 0)
	{
		g_LscRole[id] = LSC_ROLE_SPEC
		if (!g_LscSpecs)
		{
			log_amx("[Match] Co-op Career night: %s (not one of tonight's people) is kicked", name)
			set_task(0.2, "task_lsc_kick", TASK_LSC_KICK + id)
		}
		return
	}
	lsc_person_in(id, slot)
}

public task_lsc_kick(taskid)
{
	new id = taskid - TASK_LSC_KICK, ip[24]
	if (!is_user_connected(id))
		return
	// (never anyone on this computer, unless friends come in through a tunnel here: hostlocal=0)
	get_user_ip(id, ip, charsmax(ip), 1)
	if (g_LscHostLocal && lsc_local_ip(ip))
		return
	if (g_LscRole[id] == LSC_ROLE_SPEC && !g_LscSpecs)
		server_cmd("kick #%d ^"%s^"", get_user_userid(id), ls_t(id, "SC_COOP_KICK"))
}

// A person is here (or back): their slot, their name, their stand-in out, the hold over if it waited for them
lsc_person_in(id, slot)
{
	new was = g_LscPState[slot]
	g_LscRole[id] = slot
	g_LscPId[slot] = id
	g_LscPState[slot] = PS_HERE
	if (slot == 0)
		get_user_name(id, g_LscPName[0], charsmax(g_LscPName[]))
	else
	{
		// (the stand-in leaves first, so the name is free)
		if (was == PS_STANDIN)
			lsc_standin_out(slot)
		lsc_force_name(id)
		remove_task(TASK_LSC_NAME + id)
		set_task(0.6, "task_lsc_name", TASK_LSC_NAME + id)
	}
	server_print("[Match] Co-op Career night: %s is here (person %d)", g_LscPName[slot], slot)
	if (was == PS_DROPPED || was == PS_STANDIN)
		msg(0, "SC_COOP_BACK", g_LscPName[slot])
	g_LscSayPeopleAt = get_gametime() + 2.0
	if (was == PS_DROPPED)
	{
		if (g_LscHold)
			lsc_hold_check()
		else if (!lsc_waiting())
		{
			g_LscHoldNext = false
			if (g_PausePending && equal(g_PauseBy, "@DROP@"))
				g_PausePending = false
		}
	}
	if (g_Phase == PH_LIVE && g_InFreeze)
		lsc_people_cvar()
}

// A person left: in the match, their slot is dropped (left on purpose, or timed out), and the game
// waits for them at the next freeze time
lsc_person_out(id, const why[])
{
	if (id < 1 || id > MaxClients)
		return
	new slot = g_LscRole[id]
	g_LscRole[id] = -1
	remove_task(TASK_LSC_KICK + id)
	remove_task(TASK_LSC_NAME + id)
	// (debugdrop: a debugpeople bot kicked mid-match drops like a person; the quota goes down with it,
	// so the game doesn't add another bot in its place)
	if (g_Lsc && g_LscCoop && g_LscDebugDrop && is_user_bot(id) && g_Phase == PH_LIVE)
	{
		new name[32]
		get_user_name(id, name, charsmax(name))
		for (new k = 0; k < g_LscPN && slot < 0; k++)
			if (g_LscPBot[k] && g_LscPState[k] != PS_DROPPED && g_LscPState[k] != PS_STANDIN && equal(name, g_LscPName[k]))
				slot = k
		if (slot < 0)
			return
		set_cvar_num("bot_quota", max(0, get_cvar_num("bot_quota") - 1))
	}
	else if (!g_Lsc || !g_LscCoop || slot < 0 || slot >= g_LscPN || g_LscPId[slot] != id)
		return
	g_LscPId[slot] = 0
	if (g_Phase != PH_KNIFE && g_Phase != PH_VOTE && g_Phase != PH_LIVE)
	{
		g_LscPState[slot] = PS_ABSENT
		return
	}
	g_LscPState[slot] = PS_DROPPED
	g_LscPWaitFrom[slot] = get_systime()
	// ("Client sent 'drop'": they quit; anything else - timed out, a crash, overflowed - didn't mean to)
	new bool:left = containi(why, "drop") != -1 || containi(why, "disconnect") != -1
	if (g_DropN < LSC_MAXDROP)
	{
		copy(g_DropName[g_DropN], charsmax(g_DropName[]), g_LscPName[slot])
		g_DropRound[g_DropN] = g_RN
		g_DropWhy[g_DropN] = left ? 0 : 1
		g_DropN++
	}
	server_print("[Match] Co-op Career night: %s dropped in round %d (%s: %s)", g_LscPName[slot], g_RN + 1, left ? "left" : "timeout", why)
	msg(0, "SC_COOP_DROPPED", g_LscPName[slot], g_LscHoldSecs / 60, g_LscHoldSecs % 60)
	lsc_hold_want()
}

// Someone dropped and still being waited for (no stand-in yet)
lsc_waiting()
{
	new n = 0
	for (new k = 0; k < g_LscPN; k++)
		if (lsc_droppable(k) && g_LscPState[k] == PS_DROPPED && (!g_LscHold || get_systime() - max(g_LscPWaitFrom[k], g_LscHoldAt) < g_LscHoldSecs))
			n++
	return n
}

public task_lsc_hold_want()
{
	lsc_hold_want()
}

// The drop hold, at the next freeze time (now, in one): gm_scrim's own pause, "@DROP@"
lsc_hold_want()
{
	g_LscHoldNext = false
	if (!g_Lsc || g_Phase != PH_LIVE || g_LscHold || !lsc_waiting())
		return
	// (another pause on, or called: the hold comes once that one's over)
	if (g_Paused || g_PausePending)
	{
		g_LscHoldNext = true
		return
	}
	g_PauseTeam = -1
	copy(g_PauseBy, charsmax(g_PauseBy), "@DROP@")
	if (g_InFreeze)
		pause_now()
	else
		g_PausePending = true
}

// The pause began (pause_now): wait, counting real seconds (the game's time stands still, and its tasks)
lsc_hold_on()
{
	g_LscHold = true
	g_LscHoldAt = get_systime()
	g_LscBeatAt = 0
	g_LscHoldMins = (g_LscHoldSecs + 59) / 60
	// (a forward the engine still calls while paused: its updates to each connected person)
	if (!g_LscHoldFwd)
		g_LscHoldFwd = register_forward(FM_UpdateClientData, "fw_lsc_hold_beat", 1)
	new names[160]
	for (new k = 0; k < g_LscPN; k++)
		if (lsc_droppable(k) && g_LscPState[k] == PS_DROPPED)
			format(names, charsmax(names), "%s%s%s", names, names[0] ? ", " : "", g_LscPName[k])
	msg(0, "SC_COOP_HOLD", g_LscHoldSecs / 60, g_LscHoldSecs % 60, names)
	server_print("[Match] Co-op hold on: up to %d s for %s", g_LscHoldSecs, names)
}

public fw_lsc_hold_beat(id, sendweapons, cd)
{
	if (g_LscHold && get_systime() != g_LscBeatAt)
	{
		g_LscBeatAt = get_systime()
		lsc_hold_check()
	}
	return FMRES_IGNORED
}

// (and any command a person sends while paused - a chat line, a key - looks again too)
public client_command(id)
{
	if (g_LscHold && get_systime() != g_LscBeatAt)
	{
		g_LscBeatAt = get_systime()
		lsc_hold_check()
	}
	return PLUGIN_CONTINUE
}

// Still someone to wait for? Else back to the game (whoever isn't back gets a stand-in)
lsc_hold_check()
{
	if (!g_LscHold)
		return
	if (lsc_waiting())
	{
		// (each time another whole minute has gone: how long the wait has left; checked every second
		// or every 5, so by the minute, not by the exact second)
		new left = max(0, g_LscHoldSecs - (get_systime() - g_LscHoldAt))
		new mins = (left + 59) / 60
		if (mins < g_LscHoldMins && left > 0)
		{
			g_LscHoldMins = mins
			msg(0, "SC_COOP_WAITING", left / 60, left % 60)
		}
		return
	}
	msg(0, "SC_COOP_RESUME")
	server_print("[Match] Co-op hold over after %d s", get_systime() - g_LscHoldAt)
	do_unpause("", true)
}

// The hold's over (do_unpause: by itself, or someone unpaused): stand-ins for whoever isn't back
lsc_hold_ended()
{
	g_LscHold = false
	if (g_LscHoldFwd)
	{
		unregister_forward(FM_UpdateClientData, g_LscHoldFwd, 1)
		g_LscHoldFwd = 0
	}
	set_task(1.0, "task_lsc_standins")
}

public task_lsc_standins()
{
	for (new k = 1; k < g_LscPN; k++)
		if (lsc_droppable(k) && g_LscPState[k] == PS_DROPPED)
			lsc_standin_in(k)
}

// A friend's player plays as a bot (their profile has their name), on your clan's side
lsc_standin_in(slot)
{
	if (slot <= 0 || slot >= g_LscPN || !lsc_droppable(slot))
		return
	lsc_bot_add(lsc_clan_side(), g_LscPName[slot])
	g_LscPState[slot] = PS_STANDIN
	server_print("[Match] Co-op Career night: a stand-in plays for %s", g_LscPName[slot])
	msg(0, "SC_COOP_STANDIN", g_LscPName[slot])
}

// (bot_kick by name takes one off the quota too, so nobody's added in its place)
lsc_standin_out(slot)
{
	new p = lsc_find(g_LscPName[slot])
	if (p && is_user_bot(p) && lsc_cmd_safe(g_LscPName[slot]))
		server_cmd("bot_kick ^"%s^"", g_LscPName[slot])
}

// Stand-ins in the game now
lsc_standins()
{
	new n = 0
	for (new k = 1; k < g_LscPN; k++)
	{
		new p = g_LscPState[k] == PS_STANDIN ? lsc_find(g_LscPName[k]) : 0
		if (p && is_user_bot(p))
			n++
	}
	return n
}

// Warmup: people not here yet (once peoplewait has gone by, a friend's player plays as a bot and the
// night goes on without the host's wait)
lsc_people_missing()
{
	if (!g_LscCoop)
		return 0
	new bool:late = get_gametime() - g_LscWarmAt >= float(g_LscPeopleWait)
	new n = 0
	for (new k = 0; k < g_LscPN; k++)
	{
		if (g_LscPBot[k] || g_LscPState[k] != PS_ABSENT)
			continue
		if (!late)
			n++
		else if (k > 0)
		{
			msg(0, "SC_COOP_ABSENT", g_LscPName[k])
			lsc_standin_in(k)
		}
	}
	return n
}

// The green line in warmup: who the people are tonight
lsc_say_people()
{
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_human(p))
			continue
		// (in each person's own language)
		new line[190]
		for (new k = 0; k < g_LscPN; k++)
		{
			new part[64]
			// (the host who coaches from the side isn't one who plays)
			if (k == 0 && g_LscHostWatch)
				continue
			if (k == 0 && !g_LscPName[0][0])
				copy(part, charsmax(part), ls_t(p, "SC_COOP_THE_HOST"))
			else
				copy(part, charsmax(part), g_LscPName[k])
			if (g_LscPState[k] == PS_ABSENT && !g_LscPBot[k])
				format(part, charsmax(part), "%s %s", part, ls_t(p, "SC_COOP_NOT_HERE"))
			else if (g_LscPState[k] == PS_STANDIN)
				format(part, charsmax(part), "%s %s", part, ls_t(p, "SC_COOP_BOT_TONIGHT"))
			format(line, charsmax(line), "%s%s%s", line, line[0] ? ", " : "", part)
		}
		if (line[0])
			client_print_color(p, print_team_default, "%L", p, "SC_COOP_PEOPLE", line)
	}
}

// Every second after warmup: people on your clan's side, spectators off the teams, the drop hold
lsc_coop_tick()
{
	new CsTeams:mine = lsc_clan_side()
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_human(p) || g_LscRole[p] == -1)
			continue
		new CsTeams:t = cs_get_user_team(p)
		if (!lsc_plays(p))
		{
			if (t == CS_TEAM_T || t == CS_TEAM_CT)
			{
				if (is_user_alive(p))
					user_silentkill(p)
				cs_set_user_team(p, CS_TEAM_SPECTATOR)
			}
			continue
		}
		if (t == mine || g_Phase == PH_OVER)
			continue
		if (t == CS_TEAM_T || t == CS_TEAM_CT)
		{
			if (is_user_alive(p))
				user_silentkill(p)
			cs_set_user_team(p, mine)
		}
		else
		{
			// (back from a drop: joined up once they've been in a few seconds, at most every 4 s; see
			// lsc_warmup_tick for why not more often)
			new Float:now = get_gametime()
			if (get_user_time(p, 1) >= 3 && now >= g_LscJoinTry[p])
			{
				g_LscJoinTry[p] = now + 4.0
				engclient_cmd(p, "jointeam", mine == CS_TEAM_T ? "1" : "2")
				engclient_cmd(p, "joinclass", "5")
			}
		}
	}
	if (g_LscHold)
		lsc_hold_check()
}

// Co-op: a spectator stays one; a person picks no other side than their clan's
public cmd_lsc_jointeam(id)
{
	// (a Career night you watch, nobody of yours playing: the team menu can't put a watcher on a team, only
	// Spectate; winfix r65b: a mistyped key auto-assigned the watcher to T in the warmup and a round restarted)
	if (g_Lsc && g_LscHuman < 0 && !is_user_bot(id))
	{
		new arg[4]
		read_argv(1, arg, charsmax(arg))
		if (!arg[0] || arg[0] == '6')
			return PLUGIN_CONTINUE
		lsc_watch_says(id)
		return PLUGIN_HANDLED
	}
	if (!g_Lsc || !g_LscCoop || is_user_bot(id) || g_LscRole[id] == -1)
		return PLUGIN_CONTINUE
	if (!lsc_plays(id))
	{
		new arg[4]
		read_argv(1, arg, charsmax(arg))
		return (arg[0] == '6' || !arg[0]) ? PLUGIN_CONTINUE : PLUGIN_HANDLED
	}
	if (g_Phase == PH_WARMUP && g_LscHuman >= 0 && on_team(id))
		return PLUGIN_HANDLED
	if (g_Phase != PH_WARMUP && on_team(id))
		return PLUGIN_HANDLED
	return PLUGIN_CONTINUE
}

// The old-style team menu (no VGUI): its keys go to the game, not through jointeam; on a night you watch only
// Spectate (6) is taken
public menu_lsc_team(id, key)
{
	if (!g_Lsc || g_LscHuman >= 0 || is_user_bot(id) || key == 5)
		return PLUGIN_CONTINUE
	lsc_watch_says(id)
	return PLUGIN_HANDLED
}

lsc_watch_says(id)
{
	client_print(id, print_center, "%L", id, "SC_WATCH_ONLY")
	log_amx("[Match] Career night %s: a team pick while watching kept back", g_LscId)
}

// bot_ls_people for the brain: the people playing now, "<game name>/<pos>", the host first; and which
// person is in each of the brain's slots
lsc_people_cvar()
{
	arrayset(g_LscSlotP, -1, LSC_PEOPLE)
	if (!get_cvar_pointer("bot_ls_people"))
		return
	new list[256], n = 0
	for (new k = 0; k < g_LscPN && n < LSC_PEOPLE && g_Lsc && g_LscCoop && g_LscHuman >= 0; k++)
	{
		new p = lsc_pid(k), name[32]
		if (!p || !on_team(p))
			continue
		get_user_name(p, name, charsmax(name))
		// (a comma would break the list: such a name is just counted where they are)
		if (!name[0] || contain(name, ",") != -1)
			continue
		format(list, charsmax(list), "%s%s%s/%s", list, n ? "," : "", name, k == 0 ? g_LscYouPos : g_LscPPos[k])
		g_LscSlotP[n++] = k
	}
	set_cvar_string("bot_ls_people", list)
}

// The serial in the brain's ls_you_<side>_<i> (0 none)
lsc_slot_serial(i, CsTeams:side)
{
	return lsc_cvar_serial(fmt("ls_you_%s_%d", side == CS_TEAM_CT ? "ct" : "t", i))
}

// The serial a "<serial> ..." cvar of the brain's starts with (0 none, or no such cvar)
lsc_cvar_serial(const cv[])
{
	if (!get_cvar_pointer(cv))
		return 0
	new v[96]
	get_cvar_string(cv, v, charsmax(v))
	return str_to_num(v)
}

// "[bH]Kev" -> "Kev" (the clan tag off, for chat)
lsc_short_name(const name[], out[], len)
{
	new at = 0
	if (name[0] == '[')
	{
		new close = contain(name, "]")
		if (close > 0 && name[close + 1])
			at = close + 1
	}
	copy(out, len, name[at])
	trim(out)
	if (!out[0])
		copy(out, len, name)
}

// Something a bot says in team chat a moment later (lines one after another, not all at once)
lsc_say_later(bot, const text[])
{
	new Float:now = get_gametime()
	new Float:at = floatmax(now + 0.1, g_LscSayNext)
	g_LscSayNext = at + 1.2
	new data[100]
	data[0] = get_user_userid(bot)
	copy(data[1], charsmax(data) - 1, text)
	set_task(at - now, "task_lsc_say", TASK_LSC_SAY, data, sizeof data)
}

public task_lsc_say(const data[])
{
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && is_user_bot(p) && get_user_userid(p) == data[0])
		{
			if (is_user_alive(p))
				bot_line(p, true, data[1], true)
			return
		}
}

// Co-op: the caller tells each person their spot by name (and a teammate offers an entry a flash);
// a mid-round call once, as on a solo night
lsc_calls_tick_coop()
{
	new first = 0
	for (new i = 0; i < LSC_PEOPLE; i++)
	{
		new k = g_LscSlotP[i]
		new p = k >= 0 ? lsc_pid(k) : 0
		if (!p || !on_team(p))
			continue
		if (!first)
			first = p
		new CsTeams:side = cs_get_user_team(p)
		new bool:ct = side == CS_TEAM_CT
		new cv[16], v[96], serial[12], rest[84]
		formatex(cv, charsmax(cv), "ls_you_%s_%d", ct ? "ct" : "t", i)
		if (!get_cvar_pointer(cv))
			return
		get_cvar_string(cv, v, charsmax(v))
		strtok(v, serial, charsmax(serial), rest, charsmax(rest), ' ')
		new s = str_to_num(serial)
		// (serials only go up: a new one is this round's call)
		if (s <= g_LscSlotSerial[i])
			continue
		g_LscSlotSerial[i] = s
		g_LscSlotTold[i] = s
		new grp[8], at[40], place[48], name[32], you[32], went[8]
		strtok(rest, grp, charsmax(grp), rest, charsmax(rest), ' ')
		strtok(rest, at, charsmax(at), went, charsmax(went), ' ')
		new bot = lsc_caller_bot(p)
		if (!bot || !at[0] || equal(at, "-"))
			continue
		get_user_name(p, name, charsmax(name))
		lsc_short_name(name, you, charsmax(you))
		lsc_place(at, place, charsmax(place))
		lsc_say_later(bot, fmt(ct ? "%s you hold %s" : "%s you take %s", you, place))
		// (an entry gets a flash from a teammate, some rounds)
		if (!ct && equali(k == 0 ? g_LscYouPos : g_LscPPos[k], "entry") && random_num(0, 99) < 45)
		{
			for (new b = 1; b <= MaxClients; b++)
			{
				if (b == bot || !is_user_connected(b) || !is_user_bot(b) || !is_user_alive(b) || cs_get_user_team(b) != side)
					continue
				static const FLASH[][] = { "flash for %s", "ill flash for %s", "%s ill pop a flash for u", "flashing for %s" }
				lsc_say_later(b, fmt(FLASH[random_num(0, sizeof FLASH - 1)], you))
				break
			}
		}
	}
	if (!first)
		return
	// a call mid-round: "<serial> <caller>|<call>|<place>"
	new bool:ct = cs_get_user_team(first) == CS_TEAM_CT
	new v[96], serial[12], rest[84]
	get_cvar_string(ct ? "ls_call_ct" : "ls_call_t", v, charsmax(v))
	strtok(v, serial, charsmax(serial), rest, charsmax(rest), ' ')
	if (serial[0] && str_to_num(serial) != g_LscCallSerial)
	{
		g_LscCallSerial = str_to_num(serial)
		new who[32], call[16], at[40], place[48]
		strtok(rest, who, charsmax(who), rest, charsmax(rest), '|')
		strtok(rest, call, charsmax(call), at, charsmax(at), '|')
		new bot = lsc_caller_bot(first)
		if (bot && equali(who, g_LscCaller) && equal(call, "rotate"))
		{
			lsc_place(at, place, charsmax(place))
			bot_line(bot, true, fmt("rotate %s", place), true)
		}
	}
}

// Co-op round end: each person's call (-2 none, -1 not judged, 0 didn't go, 1 went) and where; "you" is the host's
lsc_judge_people(r)
{
	for (new k = 0; k < LSC_PEOPLE; k++)
	{
		g_RYous[r][k] = -2
		g_RYousAt[r][k][0] = 0
	}
	for (new i = 0; i < LSC_PEOPLE && g_LscCaller[0]; i++)
	{
		new k = g_LscSlotP[i]
		if (k < 0 || !g_LscSlotTold[i])
			continue
		new p = lsc_pid(k)
		new CsTeams:side = p && on_team(p) ? cs_get_user_team(p) : lsc_clan_side()
		new cv[16], v[96], a[12], b[8], at[40], went[8]
		formatex(cv, charsmax(cv), "ls_you_%s_%d", side == CS_TEAM_CT ? "ct" : "t", i)
		if (!get_cvar_pointer(cv))
			continue
		get_cvar_string(cv, v, charsmax(v))
		strtok(v, a, charsmax(a), v, charsmax(v), ' ')
		strtok(v, b, charsmax(b), v, charsmax(v), ' ')
		strtok(v, at, charsmax(at), went, charsmax(went), ' ')
		if (!a[0] || str_to_num(a) != g_LscSlotTold[i])
			continue
		g_RYous[r][k] = went[0] ? clamp(str_to_num(went), -1, 1) : -1
		copy(g_RYousAt[r][k], charsmax(g_RYousAt[][]), equal(at, "-") ? "" : at)
	}
	g_RYou[r] = g_RYous[r][0]
	copy(g_RYouAt[r], charsmax(g_RYouAt[]), g_RYousAt[r][0])
}

// Each clan plays its own plans: the brain reads the file with the first clan on the side it's on
// now (bot_ls_plans_file; a brain without it plays the map's own plans, as before)
lsc_plans()
{
	if (!get_cvar_pointer("bot_ls_plans_file"))
		return
	if (!g_Lsc || !g_LscPlans)
	{
		set_cvar_string("bot_ls_plans_file", "")
		return
	}
	new CsTeams:side0 = g_LscOf0 == 0 ? g_Side0 : (g_Side0 == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT)
	set_cvar_string("bot_ls_plans_file", side0 == CS_TEAM_T ? "career_a" : "career_b")
	server_cmd("ls_plan reload")
}

// Starting again from where a night stopped (the app writes resume= and the sides as they were):
// the score and rounds, the half, overtime, and everyone at $4500 for the first round
// ($10000 in overtime), as the leagues' crash rules had it
lsc_resume()
{
	new r = g_LscResume[2], half = g_MaxRounds / 2
	g_Score[g_LscOf0] = g_LscResume[0]
	g_Score[1 - g_LscOf0] = g_LscResume[1]
	g_Rounds = r
	g_Half = r >= half ? 2 : 1
	if (r >= g_MaxRounds && g_OtOn)
	{
		// (at the start of an overtime block: the app resumes there)
		g_InOt = true
		g_OtRound = 0
		g_OtBlock = (r - g_MaxRounds) / (OT_HALF * 2)
		g_OtBase[0] = g_Score[0]
		g_OtBase[1] = g_Score[1]
		set_ot_money()
	}
	else
	{
		if (!g_MoneyChanged)
		{
			get_cvar_string("mp_startmoney", g_StartMoney, charsmax(g_StartMoney))
			g_MoneyChanged = true
		}
		set_cvar_num("mp_startmoney", 4500)
		g_LscResumeMoney = true
	}
	server_print("[Match] Career night %s goes on from %d-%d after %d rounds", g_LscId, g_LscResume[0], g_LscResume[1], r)
}

// A player's line in the stats (-1: no room)
lsc_stat(id)
{
	if (id < 1 || id > MaxClients || !is_user_connected(id))
		return -1
	new name[32]
	get_user_name(id, name, charsmax(name))
	for (new i = 0; i < g_StN; i++)
		if (equal(g_StName[i], name))
		{
			// (co-op: a friend and their stand-in share the line; it's a person's if they played)
			if (!is_user_bot(id))
				g_StBot[i] = false
			return i
		}
	if (g_StN >= LSC_MAXP)
		return -1
	new i = g_StN++
	copy(g_StName[i], charsmax(g_StName[]), name)
	g_StBot[i] = is_user_bot(id) != 0
	g_StTeam[i] = lsc_team_of(id)
	g_StK[i] = g_StD[i] = g_StHs[i] = g_StDmg[i] = g_StOk[i] = g_StOd[i] = 0
	g_StClutch[i] = g_StK3[i] = g_StK4[i] = g_StK5[i] = g_StPlant[i] = g_StDefuse[i] = g_StTk[i] = g_StRounds[i] = 0
	return i
}

// What the round so far changed, put back when it never ends: a restart in the middle of a live round (the
// engine's "Game Commencing" when a death finds a side it thought empty, an sv_restart, a LIVE-on-3 restart)
// gives no round end, and nothing from it counts - not its kills, damage, plants or opening duels. (2026-12-18:
// round 1 restarted after LIVE, and its kill stayed: one kill too many, and a 5-kill "ace" that wasn't)
new g_SnapKN, g_SnapK[LSC_MAXP], g_SnapD[LSC_MAXP], g_SnapHs[LSC_MAXP], g_SnapDmg[LSC_MAXP], g_SnapOk[LSC_MAXP], g_SnapOd[LSC_MAXP]
new g_SnapTk[LSC_MAXP], g_SnapPlant[LSC_MAXP], g_SnapDefuse[LSC_MAXP]

lsc_round_snapshot(bool:back)
{
	for (new i = 0; i < LSC_MAXP; i++)
	{
		if (back)
		{
			g_StK[i] = g_SnapK[i]; g_StD[i] = g_SnapD[i]; g_StHs[i] = g_SnapHs[i]; g_StDmg[i] = g_SnapDmg[i]
			g_StOk[i] = g_SnapOk[i]; g_StOd[i] = g_SnapOd[i]; g_StTk[i] = g_SnapTk[i]; g_StPlant[i] = g_SnapPlant[i]; g_StDefuse[i] = g_SnapDefuse[i]
		}
		else
		{
			g_SnapK[i] = g_StK[i]; g_SnapD[i] = g_StD[i]; g_SnapHs[i] = g_StHs[i]; g_SnapDmg[i] = g_StDmg[i]
			g_SnapOk[i] = g_StOk[i]; g_SnapOd[i] = g_StOd[i]; g_SnapTk[i] = g_StTk[i]; g_SnapPlant[i] = g_StPlant[i]; g_SnapDefuse[i] = g_StDefuse[i]
		}
	}
	if (back)
		g_KN = g_SnapKN
	else
		g_SnapKN = g_KN
}

lsc_new_round()
{
	// (the night's players as they were, on their clan's side, before the round starts: N-01)
	if (!g_LscCoop)
		lsc_keep_teams(true)
	// (the last round began and never ended: a restart - what it did is put back)
	if (g_LscInRound)
	{
		if (g_KN != g_SnapKN)
			log_amx("[Match] a round restarted before it ended: %d kill(s) from it don't count", g_KN - g_SnapKN)
		lsc_round_snapshot(true)
	}
	lsc_round_snapshot(false)
	g_LscSeenPlan[0][0] = g_LscSeenPlan[1][0] = 0
	remove_task(TASK_LSC_PLANS)
	set_task(0.5, "lsc_plans_tick", TASK_LSC_PLANS, "", 0, "b")
	arrayset(g_RoundK, 0, sizeof g_RoundK)
	g_FirstBlood = false
	g_LscInRound = true
	g_ClutchBy[1] = g_ClutchBy[2] = 0
	g_ClutchVs[1] = g_ClutchVs[2] = 0
	g_Why = WHY_NONE
	lsc_fix_cvars()
	// (your call this round is one the brain makes from now: the last round's stays in its cvar)
	g_LscYouSerialAt = g_LscYouSerial
	// co-op: who's here for the brain, a fresh round of calls
	if (g_LscCoop)
	{
		lsc_people_cvar()
		arrayset(g_LscSlotTold, 0, LSC_PEOPLE)
	}
	// (everyone on a team has a line, kills or not)
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && !is_user_hltv(p) && on_team(p))
			lsc_stat(p)
}

public ev_lsc_death()
{
	if (!g_Lsc || g_Phase != PH_LIVE || !g_LscInRound)
		return
	new k = read_data(1), v = read_data(2), hs = read_data(3)
	new vi = lsc_stat(v)
	if (vi >= 0)
		g_StD[vi]++
	if (k >= 1 && k <= MaxClients && k != v && is_user_connected(k))
	{
		new ki = lsc_stat(k)
		if (ki >= 0)
		{
			if (cs_get_user_team(k) == cs_get_user_team(v))
				g_StTk[ki]++
			else
			{
				g_StK[ki]++
				if (hs)
					g_StHs[ki]++
				g_RoundK[k]++
				lsc_log_kill(k, v, ki, vi, hs)
				if (!g_FirstBlood && !g_RoundOver)
				{
					g_FirstBlood = true
					g_StOk[ki]++
					if (vi >= 0)
						g_StOd[vi]++
				}
			}
		}
	}
	if (!g_RoundOver)
		lsc_clutch_check(v)
}

lsc_log_kill(k, v, ki, vi, hs)
{
	if (g_KN >= LSC_MAXK)
		return
	new n = g_KN++
	g_KRound[n] = g_RN
	g_KTime[n] = g_InFreeze ? 0.0 : get_gametime() - g_LscRoundAt
	g_KBy[n] = ki
	g_KOf[n] = vi
	g_KHs[n] = hs != 0
	new Float:o[3]
	pev(k, pev_origin, o)
	g_KPos[n][0] = floatround(o[0])
	g_KPos[n][1] = floatround(o[1])
	g_KPos[n][2] = floatround(o[2])
	pev(v, pev_origin, o)
	g_KPos[n][3] = floatround(o[0])
	g_KPos[n][4] = floatround(o[1])
	g_KPos[n][5] = floatround(o[2])
	new w[24]
	read_data(4, w, charsmax(w))
	copy(g_KGun[n], charsmax(g_KGun[]), w)
}

// The last one standing on a side, with enemies left: a clutch if the side wins the round
lsc_clutch_check(dead)
{
	new alive[3], last[3]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (p == dead || !is_user_alive(p))
			continue
		new t = _:cs_get_user_team(p)
		if (t == 1 || t == 2)
		{
			alive[t]++
			last[t] = p
		}
	}
	for (new s = 1; s <= 2; s++)
	{
		if (alive[s] == 1 && alive[3 - s] >= 1 && !g_ClutchBy[s])
		{
			g_ClutchBy[s] = last[s]
			g_ClutchVs[s] = alive[3 - s]
		}
	}
}

public fw_lsc_damage_pre(victim, inflictor, attacker, Float:damage, bits)
{
	if (g_Lsc && victim >= 1 && victim <= MaxClients)
		g_PreHp[victim] = float(max(get_user_health(victim), 0))
	return HAM_IGNORED
}

public fw_lsc_damage_post(victim, inflictor, attacker, Float:damage, bits)
{
	if (!g_Lsc || g_Phase != PH_LIVE || !g_LscInRound || attacker < 1 || attacker > MaxClients || attacker == victim || !is_user_connected(attacker)
		|| victim < 1 || victim > MaxClients || cs_get_user_team(attacker) == cs_get_user_team(victim))
		return HAM_IGNORED
	new dealt = clamp(floatround(g_PreHp[victim]) - max(get_user_health(victim), 0), 0, 100)
	new i = lsc_stat(attacker)
	if (i >= 0)
		g_StDmg[i] += dealt
	return HAM_IGNORED
}

// How the round ended (the game's centre text, around the round's end)
public ev_lsc_why()
{
	if (!g_Lsc)
		return
	new m[32], w = WHY_NONE
	read_data(2, m, charsmax(m))
	if (equal(m, "#Target_Bombed"))                                   w = WHY_BOMB
	else if (equal(m, "#Bomb_Defused"))                               w = WHY_DEFUSE
	else if (equal(m, "#Target_Saved") || equal(m, "#Hostages_Not_Rescued")) w = WHY_TIME
	else if (equal(m, "#All_Hostages_Rescued"))                       w = WHY_RESCUE
	else if (equal(m, "#Round_Draw"))                                 w = WHY_DRAW
	else                                                              w = WHY_ELIM
	// (after the round was counted: that round's, and into the live file now, so the last round
	// before a stop has its reason too; N-10)
	if (g_RoundOver && g_RN > 0 && g_RWhy[g_RN - 1] == WHY_NONE)
	{
		g_RWhy[g_RN - 1] = w
		if (g_Phase == PH_LIVE)
			lsc_write_live()
	}
	else
		g_Why = w
}

lsc_planter(bool:defuse)
{
	if (!g_Lsc || g_Phase != PH_LIVE)
		return
	new arg[96], name[32]
	read_logargv(0, arg, charsmax(arg))
	parse_loguser(arg, name, charsmax(name))
	new p = lsc_find(name)
	new i = p ? lsc_stat(p) : -1
	if (i < 0)
		return
	if (defuse)
		g_StDefuse[i]++
	else
		g_StPlant[i]++
}

public ev_lsc_planted()
{
	lsc_planter(false)
}

public ev_lsc_defused()
{
	lsc_planter(true)
}

// the clan on that side (match team -> clan)
public lsc_plans_tick()
{
	if (!g_Lsc || !get_cvar_pointer("ls_plan_t"))
		return
	for (new k = 0; k < 2; k++)
	{
		new v[48]
		get_cvar_string(k ? "ls_plan_ct" : "ls_plan_t", v, charsmax(v))
		if (v[0] && !g_LscSeenPlan[k][0])
			copy(g_LscSeenPlan[k], charsmax(g_LscSeenPlan[]), v[v[0] == '!' ? 1 : 0])
	}
}

public lsc_dry_freeze()
{
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || !is_user_bot(p) || !is_user_alive(p) || !on_team(p))
			continue
		if (lsc_clan_of_side(cs_get_user_team(p)) != 1)
			continue
		strip_user_weapons(p)
		set_user_godmode(p, 1)
		set_pev(p, pev_flags, pev(p, pev_flags) | FL_FROZEN)
	}
}

lsc_clan_of_side(CsTeams:side)
{
	return team_of(side) == g_LscOf0 ? 0 : 1
}

lsc_score(c)
{
	return g_Score[c == 0 ? g_LscOf0 : 1 - g_LscOf0]
}

lsc_round_end(CsTeams:side)
{
	if (g_RN >= LSC_MAXR)
		return
	new r = g_RN++, s = _:side
	g_RMixed[r] = !g_LscCoop && g_LscSidesKnown && lsc_lineup(false) > 0
	if (g_RMixed[r])
		log_amx("[Match] Career night %s: round %d ended with the clans mixed across the sides", g_LscId, r + 1)
	g_RSide[r] = (s == 1 || s == 2) ? s : 0
	g_RWin[r] = g_RSide[r] ? lsc_clan_of_side(side) : -1
	g_RWhy[r] = g_Why != WHY_NONE ? g_Why : (g_RSide[r] ? WHY_NONE : WHY_DRAW)
	g_RClutch[r] = -1
	g_RClutchVs[r] = 0
	g_RBuyT[r] = g_SideBuy[1]
	g_RBuyCT[r] = g_SideBuy[2]
	// your clan's practice record this round (the brain's ls_plan_rec_<side>: "<serial> <made> <timed out> <throws> <missed>")
	arrayset(g_RRec[r], 0, 4)
	if (get_cvar_pointer("ls_plan_rec_t"))
	{
		new v[64], a[5][12]
		get_cvar_string(lsc_side_of(0) == CS_TEAM_CT ? "ls_plan_rec_ct" : "ls_plan_rec_t", v, charsmax(v))
		parse(v, a[0], charsmax(a[]), a[1], charsmax(a[]), a[2], charsmax(a[]), a[3], charsmax(a[]), a[4], charsmax(a[]))
		for (new k = 0; k < 4; k++)
			g_RRec[r][k] = clamp(str_to_num(a[k + 1]), 0, 99)
	}
	// where the caller sent you, and whether you went (the brain's ls_you_<side>: "<serial> <group> <place> <went>")
	g_RYou[r] = -2
	g_RYouAt[r][0] = 0
	new person = g_LscCaller[0] && !g_LscCoop ? lsc_person() : 0
	if (g_LscCoop)
		lsc_judge_people(r)
	else if (person && get_cvar_pointer("ls_you_t"))
	{
		new v[96], a[12], b[8], at[40], went[8]
		get_cvar_string(cs_get_user_team(person) == CS_TEAM_CT ? "ls_you_ct" : "ls_you_t", v, charsmax(v))
		strtok(v, a, charsmax(a), v, charsmax(v), ' ')
		strtok(v, b, charsmax(b), v, charsmax(v), ' ')
		strtok(v, at, charsmax(at), went, charsmax(went), ' ')
		if (a[0] && str_to_num(a) == g_LscYouSerial && g_LscYouSerial != g_LscYouSerialAt)
		{
			g_RYou[r] = went[0] ? clamp(str_to_num(went), -1, 1) : -1
			copy(g_RYouAt[r], charsmax(g_RYouAt[]), equal(at, "-") ? "" : at)
		}
	}
	for (new k = 0; k < 2; k++)
	{
		g_RPlan[r][k][0] = 0
		new cv[] = "ls_plan_t", cv2[] = "ls_plan_ct"
		if (get_cvar_pointer(k ? cv2 : cv))
		{
			new v[48]
			get_cvar_string(k ? cv2 : cv, v, charsmax(v))
			// ("!name": a person called it; the name either way)
			if (v[0] == '!')
				copy(g_RPlan[r][k], charsmax(g_RPlan[][]), v[1])
			else
				copy(g_RPlan[r][k], charsmax(g_RPlan[][]), v)
		}
		// (dropped before the end: the one it began with)
		if (!g_RPlan[r][k][0] && g_LscSeenPlan[k][0])
			copy(g_RPlan[r][k], charsmax(g_RPlan[][]), g_LscSeenPlan[k])
	}
	if (g_RSide[r] && g_ClutchBy[s] && is_user_connected(g_ClutchBy[s]))
	{
		new i = lsc_stat(g_ClutchBy[s])
		if (i >= 0)
		{
			g_StClutch[i]++
			g_RClutch[r] = i
			g_RClutchVs[r] = g_ClutchVs[s]
		}
	}
	for (new p = 1; p <= MaxClients; p++)
	{
		// a round played: by who was on a team when it ended (a restart's extra new round isn't one)
		if (is_user_connected(p) && !is_user_hltv(p) && on_team(p))
		{
			new j = lsc_stat(p)
			if (j >= 0)
				g_StRounds[j]++
		}
		if (g_RoundK[p] < 3 || !is_user_connected(p))
			continue
		new i = lsc_stat(p)
		if (i < 0)
			continue
		if (g_RoundK[p] >= 5)
			g_StK5[i]++
		else if (g_RoundK[p] == 4)
			g_StK4[i]++
		else
			g_StK3[i]++
	}
}

public task_lsc_missed()
{
	if (g_Phase == PH_WARMUP)
		msg(0, "SC_CAREER_MISSED")
}

// ---- the end of a night: gg, and everyone goes home --------------------------------------
// Like a real one: the score stays up, nobody fights on (everyone frozen and unhurt, no new
// round), the bots type their gg's (a few each side, by who they are), then leave one by one over
// the next half minute, the losing side a little sooner, someone with a "gtg" first. The person
// stays until they quit.

#define TASK_LSC_GG    8100
#define TASK_LSC_LEAVE 8200
new CsTeams:g_LscWon

lsc_wrap_up(CsTeams:won)
{
	g_LscWon = won
	remove_task(TASK_LSC_CALLS)
	remove_task(TASK_LSC_PLANS)
	set_cvar_num("mp_round_infinite", 1)
	set_cvar_num("mp_timelimit", 0)
	if (get_cvar_pointer("bot_stop"))
		set_cvar_num("bot_stop", 1)
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_hltv(p))
			continue
		if (is_user_alive(p))
		{
			set_user_godmode(p, 1)
			set_pev(p, pev_flags, pev(p, pev_flags) | FL_FROZEN)
		}
		if (!is_user_bot(p) || g_FeelEnd)
			continue
		new CsTeams:t = cs_get_user_team(p)
		new bool:winner = won != CS_TEAM_UNASSIGNED && t == won
		new h = lsc_hash(p)
		// most say gg, in their own words, a second or six apart
		if (h % 10 < 8)
			set_task(1.5 + float(h % 60) / 10.0, "task_lsc_gg", TASK_LSC_GG + p)
		// and go: the losing side 10-25 s, the winners 18-40 s
		new Float:leave = winner ? 18.0 + float(h % 220) / 10.0 : 10.0 + float(h % 150) / 10.0
		set_task(leave, "task_lsc_leave", TASK_LSC_LEAVE + p)
	}
}

// gm_careerfeel had no goodbyes of its own for tonight: ours, as on any Career night
public feel_leave_plain()
{
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || !is_user_bot(p))
			continue
		new bool:winner = g_LscWon != CS_TEAM_UNASSIGNED && cs_get_user_team(p) == g_LscWon
		new h = lsc_hash(p)
		if (h % 10 < 8)
			set_task(1.5 + float(h % 60) / 10.0, "task_lsc_gg", TASK_LSC_GG + p)
		new Float:leave = winner ? 18.0 + float(h % 220) / 10.0 : 10.0 + float(h % 150) / 10.0
		set_task(leave, "task_lsc_leave", TASK_LSC_LEAVE + p)
	}
	return 1
}

lsc_hash(p)
{
	new name[32], h = 5381
	get_user_name(p, name, charsmax(name))
	for (new i = 0; name[i]; i++)
		h = ((h << 5) + h + name[i]) & 0x7FFFFFFF
	return h
}

public task_lsc_glhf(taskid)
{
	new p = taskid - TASK_LSC_GLHF
	if (!is_user_connected(p) || !is_user_bot(p))
		return
	static const GLHF[][] = { "gl hf", "glhf", "gl hf all", "gl", "glhf all", "gl hf" }
	bot_line(p, false, GLHF[(lsc_hash(p) / 11) % sizeof GLHF], false)
}

public task_lsc_gg(taskid)
{
	new p = taskid - TASK_LSC_GG
	if (!is_user_connected(p) || !is_user_bot(p))
		return
	static const WIN[][] = { "gg", "gg wp", "ggs", "gg all", "gg ez", "gg wp nice try", "gg :)", "ggwp" }
	static const LOSE[][] = { "gg", "gg wp", "ggs", "gg, rematch?", "gg we'll get u next time", "gg lag", "gg wp, too good", "gg i guess" }
	static const DRAW[][] = { "gg", "gg close one", "ggs", "gg wp all" }
	new CsTeams:t = cs_get_user_team(p)
	new h = lsc_hash(p) / 7
	if (g_LscWon == CS_TEAM_UNASSIGNED)
		bot_line(p, false, DRAW[h % sizeof DRAW], false)
	else if (t == g_LscWon)
		bot_line(p, false, WIN[h % sizeof WIN], false)
	else
		bot_line(p, false, LOSE[h % sizeof LOSE], false)
}

public task_lsc_leave(taskid)
{
	new p = taskid - TASK_LSC_LEAVE
	if (!is_user_connected(p) || !is_user_bot(p))
		return
	static const BYE[][] = { "gtg", "cya sunday", "cya", "gotta go, gn", "bed. gn all", "cya next week" }
	new h = lsc_hash(p) / 13
	if (h % 3 == 0)
		bot_line(p, false, BYE[h % sizeof BYE], false)
	// (the quota follows, so nobody's added back in their place)
	new left = 0
	for (new i = 1; i <= MaxClients; i++)
		if (is_user_connected(i) && is_user_bot(i))
			left++
	set_cvar_num("bot_quota", max(0, left - 1))
	server_cmd("kick #%d", get_user_userid(p))
}

public task_lsc_result()
{
	lsc_write_result()
	g_LscFinished = true
}

// A file the app reads: written whole, then put in place
lsc_put(const tmp[], const final[])
{
	if (file_exists(final))
		delete_file(final)
	rename_file(tmp, final, 1)
}

// career_live.json: the night so far, in career_result.json's shape (complete 0), after every round:
// the app shows where it is, and a night that stops can start again from it
lsc_write_live()
{
	g_LscLive = true
	lsc_plan_now(g_LscPlanSaid, charsmax(g_LscPlanSaid))
	lsc_write_json("career_live.json", false)
}

// Your side's plan now (the brain's ls_plan_t/ct) and your part of it, "<plan>|<part>"
lsc_plan_now(out[], len)
{
	new plan[48], you[100]
	lsc_side_plan(plan, charsmax(plan))
	lsc_you_part(you, charsmax(you))
	// (and the calls made tonight: a try that stops keeps the ones made since the file was last written)
	new calls[32]
	if (get_cvar_pointer("gm_career_calls"))
		get_cvar_string("gm_career_calls", calls, charsmax(calls))
	formatex(out, len, "%s|%s|%s", plan, you, calls)
}

// The live file again when your side's plan, your part or the calls changed since it was last written
lsc_plan_follow()
{
	new now[200]
	lsc_plan_now(now, charsmax(now))
	if (!equal(now, g_LscPlanSaid))
		lsc_write_live()
}

// Your clan's side's plan (the brain's ls_plan_t/ct; one a person called starts with "!")
lsc_side_plan(plan[], len)
{
	plan[0] = 0
	new CsTeams:ours = g_LscOf0 == 0 ? g_Side0 : (g_Side0 == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT)
	new pp = get_cvar_pointer(ours == CS_TEAM_T ? "ls_plan_t" : "ls_plan_ct")
	if (pp)
		get_pcvar_string(pp, plan, len)
}

// Your part of your side's plan now, as the plan line in chat says it (gm_trail: "Plan: X, you: Long"): the
// part's name, and the place it ends when that's a place of its own; "" when you have none (a Coach watching,
// no trail, dead before it was given)
lsc_you_part(out[], len)
{
	out[0] = 0
	new person = g_LscCoop ? 0 : lsc_person()
	if (!person || find_plugin_byfile("gm_trail.amxx") == INVALID_PLUGIN_ID)
		return
	new plan[48], part[48], place[48]
	if (trail_info(person, plan, charsmax(plan), part, charsmax(part), place, charsmax(place)) != 1)
		return
	if (equali(part, "Best spawns: ", 13))
		copy(out, len, part[13])
	else
		copy(out, len, part)
	if (place[0] && !equal(place, "-"))
	{
		new at[48]
		lsc_place(place, at, charsmax(at))
		if (!out[0])
			copy(out, len, at)
		else if (at[0] && containi(out, at) == -1)
			format(out, len, "%s (%s)", out, at)
	}
}

// How the night's game ended (g_LscEnd), written into career_live.json at once: the first word
// stays ("left" then the shutdown it brings), but a fatal error is always said
lsc_note_end(const how[])
{
	if (!g_Lsc || !g_LscLive || (g_LscEnd[0] && !equal(how, "fatal")))
		return
	copy(g_LscEnd, charsmax(g_LscEnd), how)
	lsc_write_live()
}

public fw_lsc_sys_error(const text[])
{
	if (g_Lsc && g_LscLive)
	{
		copy(g_LscFatal, charsmax(g_LscFatal), text)
		lsc_note_end("fatal")
	}
	return FMRES_IGNORED
}

// career_result.json: the whole night, for the app
lsc_write_result()
{
	// (the night's recording closed first, whole, so the app never copies it mid-write: N-05)
	if (callfunc_begin("simrec_close", "gm_simrec.amxx") == 1)
		callfunc_end()
	lsc_write_json("career_result.json", true)
}

lsc_write_json(const name[], bool:complete)
{
	new tmp[192], final[192]
	formatex(tmp, charsmax(tmp), "%s/%s.tmp", g_DataDir, name)
	formatex(final, charsmax(final), "%s/%s", g_DataDir, name)
	new f = fopen(tmp, "wt")
	if (!f)
		return
	new id[96], map[32], date[24], esc[72]
	json_escape(g_LscId, id, charsmax(id))
	get_mapname(map, charsmax(map))
	get_time("%Y-%m-%d %H:%M", date, charsmax(date))
	new a = lsc_score(0), b = lsc_score(1)
	fprintf(f, "{^"id^":^"%s^",^"kind^":^"%s^",^"map^":^"%s^",^"date^":^"%s^",^"ts^":%d,^"phase^":^"%s^",^"round^":%d,^"half^":%d,^"maxrounds^":%d,^"rounds^":%d,^"overtime^":%d,^"human^":%d,^"from^":[%d,%d,%d],^"score^":[%d,%d],^"winner^":%d,^"teams^":[",
		id, g_LscKind, map, date, get_systime(), PHASE_NAME[g_Phase], g_Rounds, g_Half, g_MaxRounds, g_Rounds, g_InOt, g_LscHuman,
		g_LscResuming ? g_LscResume[0] : 0, g_LscResuming ? g_LscResume[1] : 0, g_LscResuming ? g_LscResume[2] : 0, a, b, a > b ? 0 : (b > a ? 1 : -1))
	for (new c = 0; c < 2; c++)
	{
		json_escape(g_LscName[c], esc, charsmax(esc))
		fprintf(f, "%s{^"name^":^"%s^",^"players^":[", c ? "," : "", esc)
		new first = true
		for (new i = 0; i < g_StN; i++)
		{
			if (g_StTeam[i] != c)
				continue
			json_escape(g_StName[i], esc, charsmax(esc))
			fprintf(f, "%s{^"name^":^"%s^",^"bot^":%d,^"k^":%d,^"d^":%d,^"hs^":%d,^"dmg^":%d,^"ok^":%d,^"od^":%d,^"clutch^":%d,^"k3^":%d,^"k4^":%d,^"k5^":%d,^"plant^":%d,^"defuse^":%d,^"tk^":%d,^"rounds^":%d}",
				first ? "" : ",", esc, g_StBot[i], g_StK[i], g_StD[i], g_StHs[i], g_StDmg[i], g_StOk[i], g_StOd[i], g_StClutch[i],
				g_StK3[i], g_StK4[i], g_StK5[i], g_StPlant[i], g_StDefuse[i], g_StTk[i], g_StRounds[i])
			first = false
		}
		fprintf(f, "]}")
	}
	// your calls over the caller's head (gm_tactics): suggested, taken, overruled
	new calls[32]
	if (get_cvar_pointer("gm_career_calls"))
		get_cvar_string("gm_career_calls", calls, charsmax(calls))
	new cs[3][8]
	parse(calls, cs[0], charsmax(cs[]), cs[1], charsmax(cs[]), cs[2], charsmax(cs[]))
	fprintf(f, "],^"calls^":[%d,%d,%d", str_to_num(cs[0]), str_to_num(cs[1]), str_to_num(cs[2]))
	// for the overlay's Career tab: your side now, your clan's timeouts left, your side's plan (the brain's ls_plan_t/ct)
	new CsTeams:ours = g_LscOf0 == 0 ? g_Side0 : (g_Side0 == CS_TEAM_CT ? CS_TEAM_T : CS_TEAM_CT)
	new plan[48], pesc[100]
	new pp = get_cvar_pointer(ours == CS_TEAM_T ? "ls_plan_t" : "ls_plan_ct")
	if (pp)
		get_pcvar_string(pp, plan, charsmax(plan))
	json_escape(plan, pesc, charsmax(pesc))
	fprintf(f, "],^"side^":^"%s^",^"pauses^":%d,^"plan^":^"%s^"", ours == CS_TEAM_T ? "T" : "CT", g_PausesLeft[g_LscOf0], pesc)
	// (your part of it now, the plan line's "you: ...")
	new you[100], yesc[200]
	lsc_you_part(you, charsmax(you))
	json_escape(you, yesc, charsmax(yesc))
	fprintf(f, ",^"you^":^"%s^"", yesc)
	// the teams as the match started (lsc_lineup_note; ok -1 not started yet)
	fprintf(f, ",^"lineup^":{^"ok^":%d,^"ct^":[%s],^"t^":[%s]}", g_LscLineupOk, g_LscLineupSide[0], g_LscLineupSide[1])
	// co-op: tonight's people (0 the host, then the friends by game name) and who dropped when
	if (g_LscCoop)
	{
		fprintf(f, ",^"people^":[")
		for (new k = 0; k < g_LscPN; k++)
		{
			json_escape(g_LscPName[k], esc, charsmax(esc))
			fprintf(f, "%s^"%s^"", k ? "," : "", esc)
		}
		fprintf(f, "],^"dropped^":[")
		for (new d = 0; d < g_DropN; d++)
		{
			json_escape(g_DropName[d], esc, charsmax(esc))
			fprintf(f, "%s[^"%s^",%d,^"%s^"]", d ? "," : "", esc, g_DropRound[d], g_DropWhy[d] ? "timeout" : "left")
		}
		fprintf(f, "]")
	}
	fprintf(f, ",^"log^":[")
	for (new r = 0; r < g_RN; r++)
	{
		new who[72]
		if (g_RClutch[r] >= 0)
			json_escape(g_StName[g_RClutch[r]], who, charsmax(who))
		new pt[88], pc[88]
		json_escape(g_RPlan[r][0], pt, charsmax(pt))
		json_escape(g_RPlan[r][1], pc, charsmax(pc))
		fprintf(f, "%s{^"w^":%d,^"side^":^"%s^",^"why^":^"%s^",^"clutch^":^"%s^",^"vs^":%d,^"buy^":[%d,%d],^"plans^":[^"%s^",^"%s^"],^"you^":[%d,^"%s^"],^"rec^":[%d,%d,%d,%d]", r ? "," : "", g_RWin[r],
			g_RSide[r] == 1 ? "T" : (g_RSide[r] == 2 ? "CT" : ""), WHY_NAME[g_RWhy[r]], g_RClutch[r] >= 0 ? who : "", g_RClutchVs[r], g_RBuyT[r], g_RBuyCT[r], pt, pc, g_RYou[r], g_RYouAt[r],
			g_RRec[r][0], g_RRec[r][1], g_RRec[r][2], g_RRec[r][3])
		if (g_RMixed[r])
			fprintf(f, ",^"mixed^":1")
		// (co-op: each person's call, in "people" order)
		if (g_LscCoop)
		{
			fprintf(f, ",^"yous^":[")
			for (new k = 0; k < g_LscPN; k++)
			{
				new ya[60]
				json_escape(g_RYousAt[r][k], ya, charsmax(ya))
				fprintf(f, "%s[%d,^"%s^"]", k ? "," : "", g_RYous[r][k], ya)
			}
			fprintf(f, "]")
		}
		fprintf(f, "}")
	}
	// every kill: [round (0 = this night's first), seconds into it, killer, victim (names), killer x y z, victim x y z, headshot, weapon]
	fprintf(f, "],^"kills^":[")
	for (new n = 0; n < g_KN; n++)
	{
		new kn[72], vn[72]
		json_escape(g_KBy[n] >= 0 ? g_StName[g_KBy[n]] : "", kn, charsmax(kn))
		json_escape(g_KOf[n] >= 0 ? g_StName[g_KOf[n]] : "", vn, charsmax(vn))
		fprintf(f, "%s[%d,%.1f,^"%s^",^"%s^",%d,%d,%d,%d,%d,%d,%d,^"%s^"]", n ? "," : "", g_KRound[n], g_KTime[n], kn, vn,
			g_KPos[n][0], g_KPos[n][1], g_KPos[n][2], g_KPos[n][3], g_KPos[n][4], g_KPos[n][5], g_KHs[n], g_KGun[n])
	}
	static fesc[330]
	json_escape(g_LscFatal, fesc, charsmax(fesc))
	fprintf(f, "],^"end^":^"%s^",^"fatal^":^"%s^",^"complete^":%d}^n", g_LscEnd, fesc, complete)
	fclose(f)
	lsc_put(tmp, final)
}
