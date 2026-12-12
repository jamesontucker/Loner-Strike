/*
	gm_jail - Jailbreak (the "jailbreak" mode, jail_ and jb_ maps)

	Loner-Strike's own Jailbreak rules, written for this mode (the classic JailBreak Extreme
	ruleset: warden, orders, rebels, freedays, last request), with bots that play every role.

	Rules
	  - Terrorists are prisoners (a knife), counter-terrorists guards (an M4A1, a deagle, a vest).
	    One guard for every gm_jb_ratio prisoners: the teams are evened out as each round starts
	    (bots move first, a person only when there are no bots to move; dead bots mid-round too).
	  - The warden: one guard, claimed (say /w) or picked after gm_jb_warden_wait seconds. A
	    person can take it from a bot warden at any time. When the warden dies after the cells
	    open, a guard has gm_jb_takeover seconds to take over (say /w), or it's a freeday
	    (gm_jb_auto_fd); before they open a new one is picked.
	  - The warden's orders (say /menu, or /open /fd /stay /follow /goto /race /box /ss /rlgl
	    /react /hide /cancel), shown on the HUD and in chat: open the cells, freeday, stay where you
	    are, follow me, go to a spot (where the warden looks; a ring marks it), and games that put
	    prisoners out (gm_jb_games): race to a spot (the last one there), boxing (prisoners fight),
	    Simon Says (only orders that start with "Simon says" count: doing an un-prefixed one or
	    missing a Simon one puts you out), red light green light (walk to the ring on green, anyone
	    moving on red is out), last to react (the last one to crouch or jump is out), hide and seek
	    (guards close their eyes, then seek: anyone found is out). No game more than
	    gm_jb_game_streak rounds in a row.
	  - No orders within gm_jb_order_deadline seconds of the cells opening: a freeday.
	  - Special days (gm_jb_special, at most gm_jb_special_max a map): warday (prisoners armed,
	    everyone fair game) and hide and seek day; the warden picks one before the cells open.
	  - The cells open by themselves after gm_jb_autoopen seconds, and stay open (cell doors that
	    shut again by themselves are kept open).
	  - Kill on sight (KOS, "rebels", red on the HUD): a prisoner who hurts a guard, picks up a
	    gun, breaks a vent, loses a game, or doesn't do as told after a warning (leaves the cells
	    before they open, moves off a stay, doesn't follow, never gets to the spot; gm_jb_warn) or
	    stays in a restricted area (the armory, the control room - read from the map) after a
	    warning (gm_jb_restricted). Guards may shoot KOS prisoners. In a boxing game a hit on a
	    guard standing too close doesn't land and doesn't count.
	  - Freekills: a guard killing a prisoner who isn't KOS. Everyone is told; at
	    gm_jb_freekill_limit the guard is moved to the prisoners at the next round. A bot guard's
	    shot at a prisoner who isn't KOS (a stray) doesn't land.
	  - Last request: the last prisoner left (not KOS) picks a duel against a guard - knife,
	    deagle, scout, shotgun, and (gm_jb_lr_types) shot for shot, gun toss, no-scope, dodgeball
	    (HE), Russian roulette, a race; nobody else can hurt either of them. A prisoner who wins gets
	    another, up to gm_jb_lr_max; after that he's fair game.
	  - Days: each round is a day. Day 1 is a freeday (gm_jb_first_freeday).

	Bots (Loner-Strike's bot API and gm_botnav's mesh; the brain plays, this tells it what to do)
	  - A bot warden walks to the cell button and presses it (shoots it, for one that takes
	    damage), up the map's ladders too (a control room); one its nav doesn't reach is pressed
	    from the control room after 20 s. Then it leads the prisoners out and plays games with
	    them, picked for the map (hide and seek wants a big one, red light a long walk), with stays
	    and go-tos between; now and then a special day.
	  - Doors only a button opens (the cells, a hatch over a ladder) are no way through for the
	    bots while they're shut (the brain's ls_mode block).
	  - Guard bots escort: most stand with the warden on his side of the prisoners, spread in a
	    line, facing them; one in three keeps a watch post (the cell doors, the first narrow way to
	    the yard - never the armory). A prisoner walking up gets watched and the guard steps back;
	    an armed KOS prisoner is everyone's first target. They seek in hide and seek, and leave
	    everyone who isn't KOS alone.
	  - Prisoner bots do as they're told, after a moment to react, and play the games the way
	    people do: a reaction time and now and then a slip (falling for an order without "Simon
	    says", a step on red), more for hotheads. Some rebel - how many depends on who they are
	    (gm_people's temper, ego and warmth), the lobby mood (gm_mood) and gm_personality - and
	    they wait for their moment. They go for a gun (armoury spots, equip triggers, buttons that
	    hand guns out, a dead guard's dropped gun), break out through their cell's vent, slip
	    through a fake wall, knife a guard from behind or run off. One who's lost a game takes it,
	    runs or fights, by temper.
	  - The last prisoner bot picks a duel by temper (a hothead the knife or roulette, a cool head
	    shot for shot or a no-scope) and plays it; a guard bot plays it the same way.
	  - A person as warden: the bots obey their orders the same way, said or typed in plain words too
	    (gm_botchat reads them, jb_spoken here): everything on the menu, and come here, everyone out,
	    back to your cells, line up, crouch, jump, spin, face the wall, "on three ...", "Simon says ...",
	    a name, "you two", "everybody except X". They start within a second or so. Any person who's a
	    guard can tell the guard bots (cover the cells, follow me, hold your fire, kill the rebel X:
	    only ever one who's KOS).
	  - A bot as warden answers "warden, ..." from anyone (jb_ask): the order, a freeday, the cells, a
	    game; it grants or refuses by who it is.

	Cvars: gm_jb 1, gm_jb_ratio 3, gm_jb_warden_wait 6, gm_jb_autoopen 60, gm_jb_freekill_limit 3,
	gm_jb_first_freeday 1, gm_jb_rebels 100 (percent: how often bot prisoners rebel), gm_jb_lr 1,
	gm_jb_lr_max 3, gm_jb_lr_types 1 (0: knife, deagle, scout, shotgun only), gm_jb_log 0 (1: events
	to logs/jailbreak.log, for sims), gm_jb_posts 1 (0: guards stand round the warden as in round 1),
	gm_jb_escort 1 (0: round 2's posts, the armory too), gm_jb_games 1 (0: race, boxing and go-to
	only), gm_jb_game_streak 3, gm_jb_warn 1 (0: KOS without a warning), gm_jb_restricted 1,
	gm_jb_auto_fd 1, gm_jb_takeover 10, gm_jb_order_deadline 60 (0 off), gm_jb_special 1,
	gm_jb_special_max 2, gm_jb_special_chance 10 (percent of days a bot warden picks one),
	gm_jb_test_plan 0 (tests: every rebel plan rolled is that kind, 1 gun 2 vent 3 stab 4 run 5
	secret), gm_jb_test_game 0 (tests: the bot warden's games are this order, 6 race .. 11 hide),
	gm_jb_test_lr 0 (tests: the bot's last request is this duel + 1), gm_jb_test_special 0 (1 warday,
	2 hide and seek day: every day from day 2)
	Console: jb_info - the cells the map's wiring gave, the warden, the order, each player's state;
	jb_route <player> <x y z> (the nav route), jb_order <menu item> [x y z] (an order as a person
	warden gives it), jb_equip <player>, jb_lastone, jb_killwarden, jb_person (tests).
*/

#include <amxmodx>
#include <ls_lang>
#include <amxmisc>
#include <fakemeta>
#include <hamsandwich>
#include <cstrike>
#include <fun>

#define LSB_OWN_PLUGIN_NATIVES
#include <ls_bots>
#include <ls_cmd> // ls_brain_now: the prisoners' plan asked without server_exec (the map change crash)
#include <ls_classes>
#include <ls_jail>

// (room for the per-player chat and HUD lines: say_all, ls_expand)
#pragma dynamic 8192

#define PLUGIN  "GM Jailbreak"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

// gm_botnav (the bots' nav mesh), gm_people (who a bot is), gm_botchat: all optional
native botnav_has_mesh()
native botnav_area_count()
native botnav_area(index, Float:center[3])
native botnav_area_at(const Float:pos[3])
native botnav_area_box(index, Float:lo[3], Float:hi[3])
native botnav_flood(slot, const Float:origin[3], ladders = 0)
native botnav_route(const Float:from[3], const Float:to[3], Float:out[], maxpts)
native Float:botnav_flood_dist(slot, area)
native people_get(id, const key[])
native botchat_say_now(id, const section[], other, bool:team)

#define TASK_TICK   7400
#define TASK_HUD    7401
#define TASK_WARDEN 7402
#define TASK_BAL    7403
#define TASK_SPOTS  7404
#define TASK_DOORS  7405
#define TASK_EQUIP  7420	// + id
#define TASK_ACT    7460	// + id: a bot's move in a game
#define TASK_CLAIM  7500	// + id: a guard bot taking over as warden
#define TASK_DUEL   7540	// + id: a bot's move in a duel
#define TASK_OBEY   7580	// + id: a bot doing as told, its moment to react over
#define TASK_POSE   7620	// + id: a bot's spin or dance
#define TASK_LATER  7660	// the warden's order in so many seconds

#define T_TEAM  1
#define CT_TEAM 2

enum
{
	O_NONE = 0,
	O_CELLS,		// before the cells open: stay in them
	O_FREEDAY,
	O_STAY,
	O_FOLLOW,
	O_GOTO,
	O_RACE,
	O_BOX,
	O_SIMON,		// the games (round 3): each puts prisoners out (KOS)
	O_REDLIGHT,
	O_REACT,
	O_HIDE,
	O_LINEUP,		// in a row (round 4)
	O_KINDS
}
// (what players read: ORDER_KEY in data/lang)
new const ORDER_KEY[O_KINDS][] = { "JB_ORDER_NONE", "JB_ORDER_CELLS", "JB_ORDER_FREEDAY", "JB_ORDER_STAY",
	"JB_ORDER_FOLLOW", "JB_ORDER_GO", "JB_ORDER_RACE", "JB_ORDER_BOXING",
	"JB_ORDER_SIMON", "JB_ORDER_REDLIGHT", "JB_ORDER_REACT", "JB_ORDER_HIDE", "JB_ORDER_LINEUP" }
new const ORDER_ID[O_KINDS][] = { "none", "cells", "freeday", "stay", "follow", "goto", "race", "box",
	"simon", "redlight", "react", "hide", "lineup" }

// what a rebel bot goes for (accept: a game's loser who takes it)
enum { P_NONE = 0, P_GUN, P_VENT, P_STAB, P_RUN, P_SECRET, P_ACCEPT, P_TACTIC }
new const PLAN_ID[][] = { "none", "gun", "vent", "stab", "run", "secret", "accept", "tactic" }
// a breakout from the map's plans (the app's Tactics page, side "prisoners"): the bot brain picks it and says
// who has which part (ls_plan route); a part is its stops in order - go, wait for the group, hold there
#define TAC_STOPS 12
new g_RoundSerialJb, g_TacTried[33]
new Float:g_TacLeft[33]
new g_TacN[33], g_TacAt[33], g_TacGroup[33], g_TacDo[33][TAC_STOPS], Float:g_Tac[33][TAC_STOPS][3], Float:g_TacSecs[33][TAC_STOPS], Float:g_TacHere[33]

// moves in the games: crouch, stand up, jump
enum { A_CROUCH = 0, A_STAND, A_JUMP, A_FREEZE, A_GO, A_HIDE, A_HOP, A_SPIN, A_DANCE, A_AWAY, A_LOOK, A_UP, A_DOWN, A_LOWER }

// special days
enum { SD_NONE = 0, SD_WAR, SD_HNS }
new const SPECIAL_ID[][] = { "none", "warday", "hns" }

// restricted areas
enum { Z_ARMORY = 0, Z_CONTROL }
new const ZONE_ID[][] = { "armory", "control" }

/* ---- what players read --------------------------------------------------------------------------
   Every sentence players see is a JB_ key in data/lang/loner_<lang>.txt (English: loner_en.txt),
   shown in each player's language (say_all, big_call, %L). Reasons stay English in the code and the
   log; why_key() gives their keys. */

// guards' posts
enum { POST_DOORS = 0, POST_ARMORY, POST_CHOKE, POST_WATCH }
new const POST_ID[][] = { "doors", "armory", "choke", "watch" }

// how the cells were opened
enum { OPEN_NO = 0, OPEN_BOT, OPEN_HUMAN, OPEN_MENU, OPEN_AUTO, OPEN_FREEDAY }
new const OPEN_ID[][] = { "no", "bot_press", "human_press", "menu", "auto", "freeday" }

// last request duels
// (D_CUSTOM: a custom weapon duel, Weapon Studio: offered only when the mode offers custom weapons)
enum { D_KNIFE = 0, D_DEAGLE, D_SCOUT, D_SHOTGUN, D_S4S, D_TOSS, D_NOSCOPE, D_HE, D_ROULETTE, D_RACE, D_CUSTOM, D_KINDS }
#define D_CLASSIC 4	// (gm_jb_lr_types 0: the first four)
// (what players read: data/lang)
new const DUEL_KEY[D_KINDS][] = { "JB_DUEL_KNIFE", "JB_DUEL_DEAGLE", "JB_DUEL_SCOUT", "JB_DUEL_SHOTGUN", "JB_DUEL_S4S",
	"JB_DUEL_TOSS", "JB_DUEL_NOSCOPE", "JB_DUEL_HE", "JB_DUEL_ROULETTE", "JB_DUEL_RACE", "JB_DUEL_CUSTOM" }
new const DUEL_ID[D_KINDS][] = { "knife", "deagle", "scout", "shotgun", "s4s", "guntoss", "noscope", "he", "roulette", "race", "custom" }
new const DUEL_GUN[D_KINDS][] = { "weapon_knife", "weapon_deagle", "weapon_scout", "weapon_m3", "weapon_deagle",
	"weapon_deagle", "weapon_scout", "weapon_hegrenade", "weapon_deagle", "weapon_knife", "weapon_knife" }
new const DUEL_CSW[D_KINDS] = { CSW_KNIFE, CSW_DEAGLE, CSW_SCOUT, CSW_M3, CSW_DEAGLE, CSW_DEAGLE, CSW_SCOUT, CSW_HEGRENADE,
	CSW_DEAGLE, CSW_KNIFE, CSW_KNIFE }
// (a bot's pick by temper: chill, even, hothead)
new const DUEL_WEIGHT[3][D_KINDS] = {
	{ 8, 10, 10, 4, 20, 13, 14, 5, 7, 9, 10 },
	{ 15, 12, 8, 6, 14, 10, 10, 9, 8, 8, 12 },
	{ 28, 10, 5, 10, 7, 5, 7, 13, 12, 3, 12 }
}
// the custom weapons a custom duel can be fought with (this mode's offer list, guns only), and the one picked
#define MAX_LRW 6
new g_LrW[MAX_LRW][32], g_LrWShown[MAX_LRW][48], g_LrWN
new g_DuelW[32], g_DuelWShown[48]

new g_pOn, g_pRatio, g_pWardenWait, g_pAutoOpen, g_pFkLimit, g_pFirstFd, g_pRebels, g_pLr, g_pLrMax, g_pLog
new g_pPersonality, g_pMood, g_pBuyTime, g_pFF, g_pPosts, g_pTestPlan
new g_pWardenUid
new g_pEscort, g_pGames, g_pStreak, g_pWarn, g_pRestricted, g_pAutoFd, g_pTakeover, g_pDeadline, g_pSpecial
new g_pSpecialMax, g_pSpecialChance, g_pLrTypes, g_pTestGame, g_pTestLr, g_pTestSpecial, g_pRoundTime
new g_MsgFade
new Float:g_GuardLogAt

new bool:g_NoNav, bool:g_NoPeople, bool:g_NoChat
new g_Hud, g_HudBig, g_Beam
new g_MaxPlayers

// ---- the map ----
new g_CellBtn[8], g_CellBtnN
new g_CellDoor[48], g_CellDoorN
new Float:g_CellAt[3]			// the T spawns' middle
new Float:g_DoorAt[3]			// the cell doors' middle
new Float:g_TSpawn[64][3], g_TSpawnN
new Trie:g_MmTargets			// multi_manager targetname -> its targets ("a b c")
new g_Guns[64], g_GunsN			// armoury_entity
new g_Equip[32], g_EquipN		// triggers that hand out guns (-> game_player_equip)
new g_Vent[32], g_VentN			// breakables near the cells
new g_GunBtn[16], g_GunBtnN		// buttons whose wiring hands out guns (to whoever presses them)
new Float:g_Secret[16][3], g_SecretN	// beyond a fake wall (a func_illusionary the nav walks through)
new Float:g_Post[16][3], g_PostKind[16], g_PostN	// where guards stand: the cell doors, the armories, choke points
new Float:g_HurtAt[33]							// a prisoner's last hurt by a guard
new g_GuardPost[33], Float:g_PostUntil[33]			// guard bots: their post (-1 watching the prisoners), till when
new Float:g_Through[33][3], g_VentStep[33]		// a rebel bot through a broken vent: the far side, 1 on the way
new Float:g_Spot[64][3], g_SpotN
new g_Gate[64], g_GateN			// the cells and hatches: no way through for the bots while shut
new g_BDoor[48], g_BDoorBtn[48][4], g_BDoorBtnN[48], g_BDoorN	// doors in the way a button by them opens	// open places a walk from the cells (orders' spots)
new bool:g_Mesh
new Float:g_PressAt[3], bool:g_PressOk		// where the cell button is pressed from (on the mesh)
new bool:g_Forcing
new Float:g_Zone[16][3], Float:g_ZoneR[16], g_ZoneKind[16], g_ZoneN	// restricted areas

// ---- the round ----
new g_Day
new bool:g_Restarted
new bool:g_Live
new Float:g_RoundStart
new g_Warden, bool:g_WardenBot
new bool:g_CellsOpen, g_OpenHow, Float:g_OpenAt
new bool:g_Freeday
new g_Order, Float:g_OrderAt, Float:g_OrderPos[3], g_OrderSerial, bool:g_OrderByBot
new Float:g_NextOrderAt, g_PlanStep
new Float:g_PressSince, Float:g_PressNear
new g_RaceIn[33], g_RaceN, Float:g_RaceEnd
new Float:g_BoxEnd, g_BoxLeft
new bool:g_FFSet, g_FFWas
new Float:g_LastOrderAt					// the warden's last order (the deadline's freeday)
new Float:g_TakeoverUntil				// the warden's dead: a guard may take over till then
new g_Special, g_SpecialN				// today's special day, how many this map
new Float:g_WarAt[3]					// warday: where the guards fall back to

// ---- the games ----
new g_GameOn							// the game going on (its order), O_NONE none
new g_GOut, g_GCmds, g_GStep, Float:g_GNext, Float:g_GCmdAt, g_GAct, bool:g_GSaid, bool:g_GDown, bool:g_GGreen
new g_GStart							// obeying prisoners when it began
new bool:g_GIn[33]						// red light: in the ring
new bool:g_GLost[33]					// out of this game
new g_RedMoves[33]						// red light: half seconds seen walking on red
new Float:g_HideUntil, bool:g_HideSpecial
new g_GamesToday[O_KINDS], g_GameStreak[O_KINDS], g_LastGame
new Float:g_DuckAt[33], Float:g_StandAt[33], Float:g_JumpAt[33], g_LastBtn[33]	// presses, for the games
new bool:g_HoldDuck[33], Float:g_JumpUntil[33]	// bots: what a game has them do

// ---- players ----
new bool:g_Rebel[33], g_RebelWhy[33][48], Float:g_RebelAt[33]
new g_Freekills[33], bool:g_FkMove[33]
new bool:g_Giving[33]
new Float:g_WayAt[33], Float:g_WayWas[33], Float:g_WayNow[33]
new Float:g_StayAt[33][3], Float:g_OutSince[33], Float:g_SpawnAt[33][3], Float:g_FollowGrace
new g_Sent[33], Float:g_SentAt[33]		// bots: the order serial acted on
new Float:g_React[33]					// bots: seconds to react to an order
new g_Plan[33], Float:g_PlanAt[33], g_PlanEnt[33], Float:g_PlanPos[33][3], Float:g_PlanSince[33]
new g_IgnBits[33]						// bots: who it's leaving alone now (bits by player index)
new g_Hunt[33]							// guard bots: the rebel they were sent after
new g_Persona[33][32]
new bool:g_Boxed[33]					// bots: told to fight other prisoners (boxing)
new g_WarnSerial[33]					// the order it was warned about
new bool:g_RebelGame[33]				// KOS for losing a game (or a warday), not for disobeying
new Float:g_HidePos[33][3]				// bots in hide and seek: where they hide
new Float:g_ZoneIn[33], bool:g_ZoneWarned[33], Float:g_ZoneGrace[33]	// in a restricted area since, warned this round, how long it may stay
new Float:g_SeekAt[33]					// guard bots in hide and seek: next place to look

// ---- last request ----
new g_LrCount
new g_Duel[2], g_DuelKind, Float:g_DuelEnd
new bool:g_DuelOn
new g_LrOffered
new g_DuelTurn, Float:g_TurnAt, g_DuelPhase, g_Chamber, g_Pulls, g_ShotBy, g_ClipWas
new bool:g_ForceDmg, Float:g_DuelStart
new Float:g_DuelSpot[3]
new g_TossBox[2], Float:g_TossFrom[2][3], Float:g_TossDist[2], g_TossWin
new Float:g_NextThrow[33]

// ---- spoken orders (round 4) ----
new g_Own[33], Float:g_OwnPos[33][3], Float:g_OwnAt[33], g_OwnSer[33], g_SerN = 1000000	// a prisoner's own order (-1: everyone's)
new Float:g_LinePos[33][3], bool:g_LineIn[33], Float:g_LineLook[3]	// a line up: each one's place
new bool:g_ToCells					// the go-to is back to the cells
new bool:g_JustOpened				// the cells opened with no order yet: out of them
new g_Face[33]						// bots: where to face (an A_), 0 its own way
new Float:g_PoseUntil[33], g_Pose[33], Float:g_PoseYaw[33]
new Float:g_HopUntil[33]
new Float:g_StuckAt[33][3]			// bots: where it was at the last look
new Float:g_StuckSince[33], bool:g_Resend[33]	// bots: not getting anywhere since; sent again next
new g_GameWho						// who plays this game (bits by player index; 0 everyone)
new bool:g_SimonMan					// Simon Says called by the warden in person
new bool:g_GFirst				// the first one wins
new g_Arm[7], Float:g_ArmUntil		// an order for "go": kind, place, flags, who, not, by
new g_Next[7], Float:g_NextAt		// the second order of a line: once they've done the first
new g_GOrd[33], Float:g_GPos[33][3], g_GBy[33], Float:g_GUntil[33]	// guard bots: a person's order
new Float:g_HitGuardAt[33]			// a prisoner's last hit on a guard
new Float:g_HoldFire				// no shooting unarmed rebels till then
new g_KillWho						// guard bots: this rebel first
new Float:g_Pool[3], bool:g_HasPool, Float:g_Yard[3], bool:g_HasYard
new g_WantGame						// the bot warden's next game (asked for)
new g_Asked[33]						// what each has asked the warden for this round (bits by JW_)
new Float:g_ObeySaid, Float:g_NoneSaid[33]
new bool:g_GateShut[64]

// ---- numbers (gm_jb_log) ----
new g_StatOrders, g_StatObeyed, g_StatChecked, g_BlockedHits, Float:g_BlockedAt[33]

public plugin_natives()
{
	set_module_filter("module_filter")
	set_native_filter("native_filter")
}

public module_filter(const library[], LibType:type)
{
	return equal(library, "ls_bots") ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

public native_filter(const name[], index, trap)
{
	if (trap)
		return PLUGIN_CONTINUE
	if (equal(name, "botnav_", 7))
		g_NoNav = true
	else if (equal(name, "people_", 7))
		g_NoPeople = true
	else if (equal(name, "botchat_", 8))
		g_NoChat = true
	else if (!equal(name, "lsbot_", 6))
		return PLUGIN_CONTINUE
	return PLUGIN_HANDLED
}

public plugin_precache()
{
	g_Beam = precache_model("sprites/laserbeam.spr")
	g_MmTargets = TrieCreate()
	register_forward(FM_KeyValue, "fw_keyvalue", 0)
}

// multi_managers keep their targets as keys: read as the map loads
public fw_keyvalue(ent, kvd)
{
	if (!pev_valid(ent))
		return FMRES_IGNORED
	new cls[32], key[64], tname[64]
	get_kvd(kvd, KV_ClassName, cls, charsmax(cls))
	if (equal(cls, "func_door") || equal(cls, "func_door_rotating"))
	{
		// (a door's wait: cell doors that shut by themselves are kept open, see keep_open)
		get_kvd(kvd, KV_KeyName, key, charsmax(key))
		if (equal(key, "wait"))
		{
			new v[16]
			get_kvd(kvd, KV_Value, v, charsmax(v))
			formatex(tname, charsmax(tname), "w%d", ent)
			TrieSetString(g_MmTargets, tname, v)
		}
		return FMRES_IGNORED
	}
	if (equal(cls, "game_player_equip"))
	{
		// (one that hands out a gun, not only a knife or armor: a rebel's way to one)
		get_kvd(kvd, KV_KeyName, key, charsmax(key))
		if (equal(key, "weapon_", 7) && !equal(key, "weapon_knife"))
		{
			formatex(tname, charsmax(tname), "g%d", ent)
			TrieSetString(g_MmTargets, tname, "1")
		}
		return FMRES_IGNORED
	}
	if (!equal(cls, "multi_manager"))
		return FMRES_IGNORED
	get_kvd(kvd, KV_KeyName, key, charsmax(key))
	if (equal(key, "targetname") || equal(key, "classname") || equal(key, "origin") || equal(key, "spawnflags")
		|| equal(key, "wait") || equal(key, "delay"))
		return FMRES_IGNORED
	// (the same target twice is "name#1")
	new hash = contain(key, "#")
	if (hash > 0)
		key[hash] = 0
	// the manager's name may not be set yet: keyed by entity, put together in plugin_cfg
	formatex(tname, charsmax(tname), "#%d", ent)
	new list[256]
	TrieGetString(g_MmTargets, tname, list, charsmax(list))
	if (strlen(list) + strlen(key) + 2 < charsmax(list))
	{
		if (list[0])
			add(list, charsmax(list), " ")
		add(list, charsmax(list), key)
		TrieSetString(g_MmTargets, tname, list)
	}
	return FMRES_IGNORED
}

public plugin_init()
{
	ls_register_dictionaries()
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pOn = register_cvar("gm_jb", "1")
	g_pRatio = register_cvar("gm_jb_ratio", "3")
	g_pWardenWait = register_cvar("gm_jb_warden_wait", "6")
	g_pAutoOpen = register_cvar("gm_jb_autoopen", "60")
	g_pFkLimit = register_cvar("gm_jb_freekill_limit", "3")
	g_pFirstFd = register_cvar("gm_jb_first_freeday", "1")
	g_pRebels = register_cvar("gm_jb_rebels", "100")
	g_pLr = register_cvar("gm_jb_lr", "1")
	g_pLrMax = register_cvar("gm_jb_lr_max", "3")
	g_pLog = register_cvar("gm_jb_log", "0")
	g_pPosts = register_cvar("gm_jb_posts", "1")
	g_pTestPlan = register_cvar("gm_jb_test_plan", "0")	// (tests: every plan rolled is this kind, 1-5)
	g_pEscort = register_cvar("gm_jb_escort", "1")
	g_pGames = register_cvar("gm_jb_games", "1")
	g_pStreak = register_cvar("gm_jb_game_streak", "3")
	g_pWarn = register_cvar("gm_jb_warn", "1")
	g_pRestricted = register_cvar("gm_jb_restricted", "1")
	g_pAutoFd = register_cvar("gm_jb_auto_fd", "1")
	g_pTakeover = register_cvar("gm_jb_takeover", "10")
	g_pDeadline = register_cvar("gm_jb_order_deadline", "60")
	g_pSpecial = register_cvar("gm_jb_special", "1")
	g_pSpecialMax = register_cvar("gm_jb_special_max", "2")
	g_pSpecialChance = register_cvar("gm_jb_special_chance", "10")
	g_pLrTypes = register_cvar("gm_jb_lr_types", "1")
	g_pTestGame = register_cvar("gm_jb_test_game", "0")
	g_pTestLr = register_cvar("gm_jb_test_lr", "0")
	g_pTestSpecial = register_cvar("gm_jb_test_special", "0")
	register_cvar("gm_jb_version", VERSION, FCVAR_SERVER | FCVAR_SPONLY)
	// the warden's userid (0: none), for the app's Players page (gamemodes' gm_state)
	g_pWardenUid = register_cvar("jb_warden_uid", "0")
	g_MaxPlayers = get_maxplayers()

	register_event("HLTV", "ev_new_round", "a", "1=0", "2=0")
	register_logevent("ev_round_start", 2, "1=Round_Start")
	register_logevent("ev_round_end", 2, "1=Round_End")
	register_event("SendAudio", "ev_t_win", "a", "2&%!MRAD_terwin")
	register_event("SendAudio", "ev_ct_win", "a", "2&%!MRAD_ctwin")
	register_event("SendAudio", "ev_draw", "a", "2&%!MRAD_rounddraw")
	// (RegisterHamPlayer: the CZ bots too, their own class under "player")
	RegisterHamPlayer(Ham_Spawn, "fw_spawn_post", 1)
	RegisterHamPlayer(Ham_Killed, "fw_killed_post", 1)
	RegisterHamPlayer(Ham_TakeDamage, "fw_damage")
	RegisterHamPlayer(Ham_AddPlayerItem, "fw_add_item_post", 1)
	RegisterHam(Ham_Use, "func_button", "fw_button_use_post", 1)
	RegisterHam(Ham_Use, "func_rot_button", "fw_button_use_post", 1)
	RegisterHam(Ham_Use, "func_door", "fw_door_use_post", 1)
	RegisterHam(Ham_Use, "func_door_rotating", "fw_door_use_post", 1)
	register_forward(FM_CmdStart, "fw_cmdstart")
	register_forward(FM_SetModel, "fw_setmodel", 1)
	RegisterHam(Ham_Weapon_PrimaryAttack, "weapon_deagle", "fw_deagle_pre", 0)
	RegisterHam(Ham_Weapon_PrimaryAttack, "weapon_deagle", "fw_deagle_post", 1)
	RegisterHam(Ham_Weapon_SecondaryAttack, "weapon_scout", "fw_zoom_pre", 0)
	RegisterHam(Ham_Weapon_SecondaryAttack, "weapon_awp", "fw_zoom_pre", 0)
	RegisterHam(Ham_TakeDamage, "func_breakable", "fw_break_pre", 0)
	RegisterHam(Ham_TakeDamage, "func_breakable", "fw_break_post", 1)
	g_MsgFade = get_user_msgid("ScreenFade")

	register_clcmd("say", "cmd_say")
	register_clcmd("say_team", "cmd_say")
	register_clcmd("jb_menu", "cmd_menu")
	register_srvcmd("jb_info", "cmd_info")
	register_srvcmd("jb_route", "cmd_route")
	register_srvcmd("jb_equip", "cmd_equip")
	register_srvcmd("jb_order", "cmd_order")
	register_srvcmd("jb_lastone", "cmd_lastone")
	register_srvcmd("jb_killwarden", "cmd_killwarden")
	register_srvcmd("jb_person", "cmd_person")
	for (new id = 1; id <= 32; id++)
		g_Own[id] = -1

	g_Hud = CreateHudSyncObj()
	g_HudBig = CreateHudSyncObj()
}

public plugin_cfg()
{
	g_pPersonality = get_cvar_pointer("gm_personality")
	g_pMood = get_cvar_pointer("gm_mood")
	g_pBuyTime = get_cvar_pointer("mp_buytime")
	g_pFF = get_cvar_pointer("mp_friendlyfire")
	g_pRoundTime = get_cvar_pointer("mp_roundtime")
	read_map()
	set_task(0.5, "task_tick", TASK_TICK, _, _, "b")
	set_task(1.0, "task_hud", TASK_HUD, _, _, "b")
	// (gm_botnav reads its mesh in its plugin_cfg: the open places after it)
	set_task(2.0, "task_spots", TASK_SPOTS)
	set_task(1.0, "task_nobuy")
	set_task(4.0, "task_nobuy")
}

public plugin_end()
{
	restore_ff()
}

// buying is the warden's business here: off
public task_nobuy()
{
	if (g_pBuyTime && get_pcvar_float(g_pBuyTime) != 0.0)
		set_pcvar_float(g_pBuyTime, 0.0)
}

/* ---- reading the map ------------------------------------------------------------- */

read_map()
{
	new ent = -1, key[16], list[256], name[64]
	new Trie:waits = TrieCreate()
	// (door waits and equips that hand out guns, by entity, before the trie's let go)
	for (new e = g_MaxPlayers + 1; e < global_get(glb_maxEntities); e++)
	{
		if (!pev_valid(e))
			continue
		formatex(key, charsmax(key), "w%d", e)
		if (TrieGetString(g_MmTargets, key, list, charsmax(list)))
			TrieSetString(waits, key, list)
		formatex(key, charsmax(key), "g%d", e)
		if (TrieGetString(g_MmTargets, key, list, charsmax(list)))
			TrieSetString(waits, key, list)
	}
	// the managers' targets under their names now
	new Trie:named = TrieCreate()
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "multi_manager")) > 0)
	{
		formatex(key, charsmax(key), "#%d", ent)
		if (!TrieGetString(g_MmTargets, key, list, charsmax(list)))
			continue
		pev(ent, pev_targetname, name, charsmax(name))
		if (name[0])
			TrieSetString(named, name, list)
	}
	TrieDestroy(g_MmTargets)
	g_MmTargets = named

	// T spawns: the cells
	new Float:o[3], Float:sum[3]
	g_TSpawnN = 0
	ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "info_player_deathmatch")) > 0)
	{
		pev(ent, pev_origin, o)
		if (g_TSpawnN < sizeof g_TSpawn)
		{
			g_TSpawn[g_TSpawnN] = o
			g_TSpawnN++
		}
		sum[0] += o[0]; sum[1] += o[1]; sum[2] += o[2]
	}
	if (g_TSpawnN)
		for (new k = 0; k < 3; k++)
			g_CellAt[k] = sum[k] / float(g_TSpawnN)

	// the cell doors: named doors next to a T spawn, and what opens them
	g_CellDoorN = 0
	g_CellBtnN = 0
	new Float:dsum[3], dn
	for (new s = 0; s < g_TSpawnN; s++)
	{
		new d = -1
		while ((d = engfunc(EngFunc_FindEntityInSphere, d, g_TSpawn[s], 280.0)) > 0)
		{
			if (!is_cell_door_class(d))
				continue
			pev(d, pev_targetname, name, charsmax(name))
			if (!name[0] || in_list(d, g_CellDoor, g_CellDoorN))
				continue
			// every door of that name is a cell door
			new e = -1
			while ((e = engfunc(EngFunc_FindEntityByString, e, "targetname", name)) > 0)
			{
				if (!is_cell_door_class(e) || in_list(e, g_CellDoor, g_CellDoorN) || g_CellDoorN >= sizeof g_CellDoor)
					continue
				g_CellDoor[g_CellDoorN++] = e
				new Float:c[3]
				ent_center(e, c)
				dsum[0] += c[0]; dsum[1] += c[1]; dsum[2] += c[2]
				dn++
			}
			find_openers(name, 0, g_CellBtn, g_CellBtnN, sizeof g_CellBtn)
		}
	}
	read_gates()
	keep_open(waits)
	if (dn)
		for (new k = 0; k < 3; k++)
			g_DoorAt[k] = dsum[k] / float(dn)
	else
		g_DoorAt = g_CellAt

	// guns the map lays out or hands out (a rebel's way to one), breakables near the cells (vents)
	g_GunsN = 0
	ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "armoury_entity")) > 0 && g_GunsN < sizeof g_Guns)
		g_Guns[g_GunsN++] = ent
	g_EquipN = 0
	ent = -1
	new tgt[64]
	g_GunBtnN = 0
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "game_player_equip")) > 0)
	{
		pev(ent, pev_targetname, name, charsmax(name))
		formatex(key, charsmax(key), "g%d", ent)
		if (!name[0] || !TrieKeyExists(waits, key))
			continue
		// buttons that fire it (the activator gets the guns), the cells' own aside
		new btn[8], bn
		find_openers(name, 0, btn, bn, sizeof btn)
		for (new k = 0; k < bn; k++)
			if (!in_list(btn[k], g_CellBtn, g_CellBtnN) && !in_list(btn[k], g_GunBtn, g_GunBtnN) && g_GunBtnN < sizeof g_GunBtn)
				g_GunBtn[g_GunBtnN++] = btn[k]
		// walked-into triggers that fire it, straight or through a manager
		new t = -1
		while ((t = engfunc(EngFunc_FindEntityByString, t, "classname", "trigger_multiple")) > 0)
		{
			pev(t, pev_target, tgt, charsmax(tgt))
			if (tgt[0] && (equal(tgt, name) || mm_has(tgt, name)) && g_EquipN < sizeof g_Equip && !in_list(t, g_Equip, g_EquipN))
				g_Equip[g_EquipN++] = t
		}
		t = -1
		while ((t = engfunc(EngFunc_FindEntityByString, t, "classname", "trigger_once")) > 0)
		{
			pev(t, pev_target, tgt, charsmax(tgt))
			if (tgt[0] && (equal(tgt, name) || mm_has(tgt, name)) && g_EquipN < sizeof g_Equip && !in_list(t, g_Equip, g_EquipN))
				g_Equip[g_EquipN++] = t
		}
	}
	TrieDestroy(waits)
	g_VentN = 0
	ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_breakable")) > 0 && g_VentN < sizeof g_Vent)
	{
		new Float:mn[3], Float:mx[3], Float:c[3]
		pev(ent, pev_absmin, mn)
		pev(ent, pev_absmax, mx)
		ent_center(ent, c)
		new Float:hp
		pev(ent, pev_health, hp)
		// (small, breakable by a knife in a while, by a cell)
		if (hp <= 0.0 || hp > 300.0 || mx[0] - mn[0] > 160.0 || mx[1] - mn[1] > 160.0 || mx[2] - mn[2] > 160.0)
			continue
		if (pev(ent, pev_spawnflags) & 1)	// only triggered
			continue
		new Float:best = 9999.0
		for (new s = 0; s < g_TSpawnN; s++)
			best = floatmin(best, get_distance_f(c, g_TSpawn[s]))
		if (best < 700.0)
			g_Vent[g_VentN++] = ent
	}
	new map[32]
	get_mapname(map, charsmax(map))
	log_amx("Jailbreak on %s: %d T spawns, %d cell doors, %d cell buttons, %d guns laid out, %d equip triggers, %d gun buttons, %d vents, %d gates",
		map, g_TSpawnN, g_CellDoorN, g_CellBtnN, g_GunsN, g_EquipN, g_GunBtnN, g_VentN, g_GateN)
	jlog("map %s tspawns %d doors %d buttons %d guns %d equips %d gunbuttons %d vents %d", map, g_TSpawnN, g_CellDoorN, g_CellBtnN, g_GunsN, g_EquipN, g_GunBtnN, g_VentN)
}

// Cell doors that shut again by themselves (a wait of a minute: the prisoners slow to come out
// shut back in) stay open once opened, as Jailbreak servers have them: CBaseToggle's m_flWait
// set to -1, found by the map's own value (the offset differs between builds)
keep_open(Trie:waits)
{
	new key[16], v[16], kept
	for (new i = 0; i < g_CellDoorN; i++)
	{
		new d = g_CellDoor[i]
		formatex(key, charsmax(key), "w%d", d)
		if (!TrieGetString(waits, key, v, charsmax(v)))
			continue
		new Float:wait = str_to_float(v)
		if (wait < 0.0)
			continue
		for (new off = 40; off <= 50; off++)
		{
			new Float:got = get_pdata_float(d, off, 4)
			if (got == wait && wait != 0.0)
			{
				set_pdata_float(d, off, -1.0, 4)
				kept++
				break
			}
		}
	}
	if (kept)
		log_amx("Jailbreak: %d cell doors kept open once opened (they shut by themselves)", kept)
}

// Doors with a name that nothing you walk into opens (a button, a manager does): shut, they're
// no way through for the bots (the brain's ls_mode block) - a hatch over a ladder, the cells
read_gates()
{
	g_GateN = 0
	g_BDoorN = 0
	new name[64], cls[32]
	static const DOORS[][] = { "func_door", "func_door_rotating" }
	for (new k = 0; k < sizeof DOORS; k++)
	{
		new d = -1
		while ((d = engfunc(EngFunc_FindEntityByString, d, "classname", DOORS[k])) > 0)
		{
			pev(d, pev_targetname, name, charsmax(name))
			if (!name[0])
				continue
			if (in_list(d, g_CellDoor, g_CellDoorN))
			{
				if (g_GateN < sizeof g_Gate)
					g_Gate[g_GateN++] = d
				continue
			}
			new bool:walk
			new t = -1
			while ((t = engfunc(EngFunc_FindEntityByString, t, "target", name)) > 0 && !walk)
			{
				pev(t, pev_classname, cls, charsmax(cls))
				if (equal(cls, "trigger_multiple") || equal(cls, "trigger_once"))
					walk = true
			}
			if (walk)
				continue
			new Float:mn[3], Float:mx[3]
			pev(d, pev_absmin, mn)
			pev(d, pev_absmax, mx)
			// a hatch (flat, over a ladder or a drop): blocked while shut
			if (mx[2] - mn[2] <= 16.0 && (mx[0] - mn[0] > 24.0 || mx[1] - mn[1] > 24.0))
			{
				if (g_GateN < sizeof g_Gate)
					g_Gate[g_GateN++] = d
				continue
			}
			// a door a button opens: the bots press it on their way through (press_doors)
			if (g_BDoorN < sizeof g_BDoor)
			{
				new n
				find_openers(name, 0, g_BDoorBtn[g_BDoorN], n, sizeof g_BDoorBtn[])
				if (n)
				{
					g_BDoorBtnN[g_BDoorN] = n
					g_BDoor[g_BDoorN++] = d
				}
			}
		}
	}
}

// A bot guard at a shut door a button opens presses its button (the nearest one, within reach of
// where it stands): the brain walks into such doors and waits
press_doors()
{
	new Float:c[3], Float:o[3], Float:b[3]
	for (new i = 0; i < g_BDoorN; i++)
	{
		new d = g_BDoor[i]
		if (!pev_valid(d) || ExecuteHam(Ham_GetToggleState, d) != 1)
			continue
		ent_center(d, c)
		for (new id = 1; id <= g_MaxPlayers; id++)
		{
			if (!is_user_alive(id) || !is_user_bot(id))
				continue
			// (guards; rebels on their way somewhere too)
			if (get_user_team(id) != CT_TEAM && !(get_user_team(id) == T_TEAM && (g_Rebel[id] || g_PlanSince[id] > 0.0)))
				continue
			pev(id, pev_origin, o)
			if (floatabs(o[2] - c[2]) > 90.0 || get_distance_f(o, c) > 170.0)
				continue
			new best, Float:bd = 220.0
			for (new k = 0; k < g_BDoorBtnN[i]; k++)
			{
				ent_center(g_BDoorBtn[i][k], b)
				new Float:dd = get_distance_f(o, b)
				if (dd < bd)
				{
					bd = dd
					best = g_BDoorBtn[i][k]
				}
			}
			if (best)
			{
				ent_center(best, b)
				lsbot_look_at(id, b, 1.0)
				dllfunc(DLLFunc_Use, best, id)
				jlog("door_pressed %d door %d", id, d)
				break
			}
		}
	}
}

// (every couple of seconds: the shut ones blocked a few seconds more)
public block_gates()
{
	if (!lsbot_api_version())
		return
	for (new i = 0; i < g_GateN; i++)
	{
		new d = g_Gate[i]
		if (!pev_valid(d))
			continue
		if (ExecuteHam(Ham_GetToggleState, d) == 1)
		{
			server_cmd("ls_mode block %d 4", d)
			g_GateShut[i] = true
		}
		// (opened: a way through at once, not when the block runs out)
		else if (g_GateShut[i])
		{
			server_cmd("ls_mode block %d 0", d)
			g_GateShut[i] = false
		}
	}
}

// (open now: no waiting for the next look)
gates_opened()
{
	for (new i = 0; i < g_GateN; i++)
		if (g_GateShut[i] && pev_valid(g_Gate[i]) && ExecuteHam(Ham_GetToggleState, g_Gate[i]) != 1)
		{
			block_gates()
			// (and what they were told while it was shut, again)
			for (new id = 1; id <= g_MaxPlayers; id++)
				if (is_user_alive(id) && is_user_bot(id) && obeying(id) && eff(id) != O_STAY)
					g_Sent[id] = 0
			return
		}
}

bool:is_cell_door_class(e)
{
	new cls[32]
	pev(e, pev_classname, cls, charsmax(cls))
	return equal(cls, "func_door") || equal(cls, "func_door_rotating") || equal(cls, "func_wall_toggle")
		|| equal(cls, "func_breakable") || equal(cls, "func_train")
}

bool:mm_has(const mm[], const target[])
{
	new list[256], one[64]
	if (!TrieGetString(g_MmTargets, mm, list, charsmax(list)))
		return false
	while (list[0])
	{
		strtok(list, one, charsmax(one), list, charsmax(list), ' ')
		if (equal(one, target))
			return true
	}
	return false
}

// What fires `name`: buttons straight away, or through managers and relays (a few steps back)
find_openers(const name[], depth, out[], &n, maxn)
{
	if (depth > 3)
		return
	new e = -1, cls[32], tname[64]
	while ((e = engfunc(EngFunc_FindEntityByString, e, "target", name)) > 0)
	{
		pev(e, pev_classname, cls, charsmax(cls))
		if (equal(cls, "func_button") || equal(cls, "func_rot_button"))
		{
			if (!in_list(e, out, n) && n < maxn)
				out[n++] = e
		}
		else if (equal(cls, "trigger_relay") || equal(cls, "multisource") || equal(cls, "multi_manager"))
		{
			pev(e, pev_targetname, tname, charsmax(tname))
			if (tname[0])
				find_openers(tname, depth + 1, out, n, maxn)
		}
	}
	// managers name their targets as keys
	new mm = -1
	while ((mm = engfunc(EngFunc_FindEntityByString, mm, "classname", "multi_manager")) > 0)
	{
		pev(mm, pev_targetname, tname, charsmax(tname))
		if (tname[0] && mm_has(tname, name))
			find_openers(tname, depth + 1, out, n, maxn)
	}
}

bool:in_list(v, const list[], n)
{
	for (new i = 0; i < n; i++)
		if (list[i] == v)
			return true
	return false
}

ent_center(e, Float:c[3])
{
	new Float:mn[3], Float:mx[3]
	pev(e, pev_absmin, mn)
	pev(e, pev_absmax, mx)
	for (new k = 0; k < 3; k++)
		c[k] = (mn[k] + mx[k]) * 0.5
}

// Open places a walk from the cells: where orders send the prisoners
public task_spots()
{
	g_Mesh = !g_NoNav && botnav_has_mesh() != 0
	g_SpotN = 0
	if (!g_Mesh || !g_TSpawnN)
	{
		// (no mesh: the guards' spawns)
		new ent = -1, Float:o[3]
		while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "info_player_start")) > 0 && g_SpotN < sizeof g_Spot)
		{
			pev(ent, pev_origin, o)
			g_Spot[g_SpotN++] = o
		}
		jlog("spots %d (spawns, no mesh)", g_SpotN)
		return
	}
	press_spot()
	botnav_flood(0, g_TSpawn[0], 1)
	new n = botnav_area_count()
	new Float:c[3], Float:lo[3], Float:hi[3]
	// (a sample over the mesh: big areas 500-3500 units' walk from the cells, apart from each other)
	for (new tries = 0; tries < 3 && g_SpotN < 12; tries++)
	{
		new Float:minSize = tries == 0 ? 160.0 : (tries == 1 ? 96.0 : 48.0)
		for (new i = 0; i < n && g_SpotN < sizeof g_Spot; i++)
		{
			new Float:d = botnav_flood_dist(0, i)
			if (d < 500.0 || d > 3500.0)
				continue
			botnav_area_box(i, lo, hi)
			if (hi[0] - lo[0] < minSize || hi[1] - lo[1] < minSize)
				continue
			botnav_area(i, c)
			new bool:near
			for (new s = 0; s < g_SpotN && !near; s++)
				if (get_distance_f(c, g_Spot[s]) < 350.0)
					near = true
			// (not in a cell)
			for (new s = 0; s < g_TSpawnN && !near; s++)
				if (get_distance_f(c, g_TSpawn[s]) < 250.0)
					near = true
			if (near)
				continue
			c[2] += 20.0
			// (not in water: a pool's floor is on the mesh, and a prisoner told to stay there drowns)
			new Float:head[3]
			head = c
			head[2] += 40.0
			if (engfunc(EngFunc_PointContents, c) == CONTENTS_WATER || engfunc(EngFunc_PointContents, head) == CONTENTS_WATER)
				continue
			g_Spot[g_SpotN++] = c
		}
	}
	jlog("spots %d (mesh)", g_SpotN)
	find_places()
	find_secrets()
	find_posts()
	find_zones()
}

// Restricted areas, as Jailbreak servers have them: the armory (a bunch of guns the map lays out or
// hands out, near the guards' spawn or three and more together) and the control room (where the cell
// button is pressed from, when that's away from the cells). Not where the cells are; the orders'
// spots inside one are dropped.
find_zones()
{
	g_ZoneN = 0
	new Float:gp[64][3], gn, Float:c[3]
	for (new i = 0; i < g_GunsN + g_EquipN + g_GunBtnN && gn < sizeof gp; i++)
	{
		new e = i < g_GunsN ? g_Guns[i] : (i < g_GunsN + g_EquipN ? g_Equip[i - g_GunsN] : g_GunBtn[i - g_GunsN - g_EquipN])
		if (!pev_valid(e))
			continue
		if (i < g_GunsN)
			pev(e, pev_origin, c)
		else
			ent_center(e, c)
		gp[gn++] = c
	}
	new bool:used[64]
	for (new i = 0; i < gn && g_ZoneN < sizeof g_Zone; i++)
	{
		if (used[i])
			continue
		new Float:sum[3], m, members[64]
		for (new j = i; j < gn; j++)
			if (!used[j] && get_distance_f(gp[i], gp[j]) < 500.0)
			{
				used[j] = true
				members[m++] = j
				sum[0] += gp[j][0]; sum[1] += gp[j][1]; sum[2] += gp[j][2]
			}
		for (new k = 0; k < 3; k++)
			c[k] = sum[k] / float(m)
		new Float:r = 0.0
		for (new j = 0; j < m; j++)
			r = floatmax(r, get_distance_f(c, gp[members[j]]))
		r = floatclamp(r + 120.0, 150.0, 400.0)
		// (near the guards' spawn, or a real bunch)
		new bool:ct, sp = -1, Float:so[3]
		while ((sp = engfunc(EngFunc_FindEntityByString, sp, "classname", "info_player_start")) > 0 && !ct)
		{
			pev(sp, pev_origin, so)
			if (get_distance_f(so, c) < 1500.0)
				ct = true
		}
		if (!ct && m < 3)
			continue
		add_zone(c, r, Z_ARMORY)
	}
	// the control room: the cell button away from the cells
	if (g_CellBtnN)
	{
		new Float:b[3]
		ent_center(g_CellBtn[0], b)
		new Float:near = 99999.0
		for (new t = 0; t < g_TSpawnN; t++)
			near = floatmin(near, get_distance_f(b, g_TSpawn[t]))
		if (near > 500.0 && get_distance_f(b, g_DoorAt) > 350.0)
			add_zone(g_PressOk ? g_PressAt : b, 200.0, Z_CONTROL)
	}
	// (no order sends prisoners into one)
	new n
	for (new s = 0; s < g_SpotN; s++)
		if (zone_at(g_Spot[s], 100.0) < 0)
			g_Spot[n++] = g_Spot[s]
	new kinds[2]
	for (new i = 0; i < g_ZoneN; i++)
	{
		kinds[g_ZoneKind[i]]++
		jlog("zone %s at %.0f %.0f %.0f r %.0f", ZONE_ID[g_ZoneKind[i]], g_Zone[i][0], g_Zone[i][1], g_Zone[i][2], g_ZoneR[i])
	}
	jlog("zones armory %d control %d spots %d -> %d", kinds[Z_ARMORY], kinds[Z_CONTROL], g_SpotN, n)
	g_SpotN = n
}

add_zone(const Float:at[3], Float:r, kind)
{
	if (g_ZoneN >= sizeof g_Zone)
		return
	// (not over the cells or their doors)
	for (new t = 0; t < g_TSpawnN; t++)
		if (get_distance_f(at, g_TSpawn[t]) < r + 100.0)
			return
	if (g_CellDoorN && get_distance_f(at, g_DoorAt) < r + 60.0)
		return
	g_Zone[g_ZoneN] = at
	g_ZoneR[g_ZoneN] = r
	g_ZoneKind[g_ZoneN++] = kind
}

// The restricted area a point is in (within its reach + margin, a floor or so up or down), -1 none
zone_at(const Float:p[3], Float:margin = 0.0)
{
	for (new i = 0; i < g_ZoneN; i++)
		if (floatabs(p[2] - g_Zone[i][2]) < 120.0 && get_distance_f(p, g_Zone[i]) < g_ZoneR[i] + margin)
			return i
	return -1
}

// Fake walls: a func_illusionary that looks like a wall (not see-through, standing up, thin) with the
// nav's floor going through it - a secret way. Where it leads (the side further from the cells) is a
// rebel's hiding place. (slot 0: the flood from the cells)
find_secrets()
{
	g_SecretN = 0
	new ent = -1, Float:mn[3], Float:mx[3], Float:lo[3], Float:hi[3]
	new n = botnav_area_count()
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_illusionary")) > 0 && g_SecretN < sizeof g_Secret)
	{
		new Float:amt
		pev(ent, pev_renderamt, amt)
		if (pev(ent, pev_rendermode) != kRenderNormal && amt < 200.0)
			continue
		pev(ent, pev_absmin, mn)
		pev(ent, pev_absmax, mx)
		new Float:sx = mx[0] - mn[0], Float:sy = mx[1] - mn[1]
		if (mx[2] - mn[2] < 56.0 || floatmin(sx, sy) > 40.0 || floatmax(sx, sy) < 40.0)
			continue
		// (the floor runs through it)
		new bool:thru
		for (new i = 0; i < n && !thru; i++)
		{
			botnav_area_box(i, lo, hi)
			if (hi[0] < mn[0] || lo[0] > mx[0] || hi[1] < mn[1] || lo[1] > mx[1])
				continue
			if (floatabs(lo[2] - mn[2]) < 24.0 || floatabs(hi[2] - mn[2]) < 24.0)
				thru = true
		}
		if (!thru)
			continue
		// both sides; the one further from the cells
		new Float:c[3], Float:side[2][3], Float:best = -1.0, bi = -1
		ent_center(ent, c)
		for (new k = 0; k < 2; k++)
		{
			side[k] = c
			side[k][2] = mn[2] + 36.0
			if (sx < sy)
				side[k][0] += k ? 80.0 : -80.0
			else
				side[k][1] += k ? 80.0 : -80.0
			new a = botnav_area_at(side[k])
			if (a < 0)
				continue
			new Float:d = botnav_flood_dist(0, a)
			if (d > best)
			{
				best = d
				bi = k
			}
		}
		if (bi < 0 || best < 0.0)
			continue
		g_Secret[g_SecretN++] = side[bi]
	}
	jlog("secrets %d", g_SecretN)
}

// Guards' posts: the cell doors, the armories (the guns a rebel would go for, near the cells first)
// and the narrow ways between the cells and the yard (slot 0: the flood from the cells)
find_posts()
{
	g_PostN = 0
	new Float:p[3], Float:c[3]
	// the cell doors: just outside them
	if (g_CellDoorN && nearest_area_out(g_DoorAt, p))
		add_post(p, POST_DOORS)
	// armories: guns laid out or handed out, in bunches
	new Float:gp[48][3], Float:gd[48], gn
	for (new i = 0; i < g_GunsN + g_EquipN + g_GunBtnN && gn < sizeof gp; i++)
	{
		new e = i < g_GunsN ? g_Guns[i] : (i < g_GunsN + g_EquipN ? g_Equip[i - g_GunsN] : g_GunBtn[i - g_GunsN - g_EquipN])
		if (!pev_valid(e))
			continue
		if (i < g_GunsN)
			pev(e, pev_origin, c)
		else
			ent_center(e, c)
		new a = botnav_area_at(c)
		if (a < 0 || botnav_flood_dist(0, a) < 0.0)
			continue
		gp[gn] = c
		gd[gn] = botnav_flood_dist(0, a)
		gn++
	}
	for (new tries = 0; tries < 3; tries++)
	{
		// (the nearest bunch to the cells not taken yet)
		new bi = -1, Float:bd = 999999.0
		for (new i = 0; i < gn; i++)
			if (gd[i] >= 0.0 && gd[i] < bd)
			{
				bd = gd[i]
				bi = i
			}
		if (bi < 0)
			break
		new Float:sum[3], m
		new Float:at[3]
		at = gp[bi]
		for (new i = 0; i < gn; i++)
			if (gd[i] >= 0.0 && get_distance_f(gp[i], at) < 500.0)
			{
				sum[0] += gp[i][0]; sum[1] += gp[i][1]; sum[2] += gp[i][2]
				gd[i] = -1.0
				m++
			}
		for (new k = 0; k < 3; k++)
			c[k] = sum[k] / float(m)
		if (nearest_area_out(c, p))
			add_post(p, POST_ARMORY)
	}
	// choke points: the first narrow area on the way from the cell doors to the yard
	new Float:pts[96]
	for (new s = 0; s < g_SpotN && s < 6; s++)
	{
		new np = botnav_route(g_DoorAt, g_Spot[s], pts, 32)
		new Float:walked, Float:last[3]
		last = g_DoorAt
		for (new i = 0; i < np; i++)
		{
			new Float:q[3]
			q[0] = pts[i * 3]; q[1] = pts[i * 3 + 1]; q[2] = pts[i * 3 + 2]
			walked += get_distance_f(last, q)
			last = q
			if (walked < 300.0)
				continue
			if (walked > 1500.0)
				break
			new a = botnav_area_at(q)
			if (a < 0)
				continue
			new Float:lo[3], Float:hi[3]
			botnav_area_box(a, lo, hi)
			if (floatmin(hi[0] - lo[0], hi[1] - lo[1]) <= 64.0 && floatmax(hi[0] - lo[0], hi[1] - lo[1]) <= 160.0)
			{
				q[2] += 20.0
				add_post(q, POST_CHOKE)
				break
			}
		}
	}
	new kinds[3]
	for (new i = 0; i < g_PostN; i++)
		kinds[g_PostKind[i]]++
	jlog("posts doors %d armory %d choke %d", kinds[POST_DOORS], kinds[POST_ARMORY], kinds[POST_CHOKE])
}

add_post(const Float:p[3], kind)
{
	if (g_PostN >= sizeof g_Post)
		return
	for (new i = 0; i < g_PostN; i++)
		if (get_distance_f(p, g_Post[i]) < 400.0)
			return
	g_Post[g_PostN] = p
	g_PostKind[g_PostN++] = kind
}

// The middle of the nearest area to a point, outside the cells, that the flood from the cells reaches
bool:nearest_area_out(const Float:at[3], Float:out[3])
{
	new n = botnav_area_count(), Float:c[3], Float:bd = 600.0, bool:got
	for (new i = 0; i < n; i++)
	{
		if (botnav_flood_dist(0, i) < 0.0)
			continue
		botnav_area(i, c)
		new Float:d = get_distance_f(c, at)
		if (d >= bd)
			continue
		new bool:cell
		for (new t = 0; t < g_TSpawnN && !cell; t++)
			if (get_distance_f(c, g_TSpawn[t]) < 180.0)
				cell = true
		if (cell)
			continue
		bd = d
		out = c
		got = true
	}
	if (got)
		out[2] += 20.0
	return got
}

/* ---- rounds ------------------------------------------------------------------------- */

public ev_new_round()
{
	g_RoundSerialJb++
	// (the teams evened out here: the new round's respawn comes after this, as the game's own
	// team balance does)
	if (get_pcvar_num(g_pOn))
		task_balance()
	// (a game cut by the round's end)
	end_game(false)
	g_Live = false
	g_Warden = 0
	g_CellsOpen = false
	g_OpenHow = OPEN_NO
	g_Order = O_CELLS
	g_OrderSerial++
	g_OrderByBot = false
	g_PlanStep = 0
	g_LrCount = 0
	g_LrOffered = 0
	g_DuelOn = false
	g_RaceN = 0
	g_Special = SD_NONE
	g_TakeoverUntil = 0.0
	g_LastOrderAt = 0.0
	g_HideSpecial = false
	// (the games: how many rounds in a row each has been played)
	for (new k = 0; k < O_KINDS; k++)
	{
		g_GameStreak[k] = g_GamesToday[k] ? g_GameStreak[k] + 1 : 0
		g_GamesToday[k] = 0
	}
	g_LastGame = O_NONE
	g_GameWho = 0
	g_ToCells = false
	g_JustOpened = false
	g_Arm[0] = 0
	g_Next[0] = 0
	g_HoldFire = 0.0
	g_KillWho = 0
	g_WantGame = 0
	remove_task(TASK_LATER)
	restore_ff()
	remove_task(TASK_WARDEN)
	remove_task(TASK_DOORS)
	remove_task(TASK_DOORS + 1)
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		g_Rebel[id] = false
		g_WarnSerial[id] = 0
		g_ZoneIn[id] = 0.0
		g_ZoneWarned[id] = false
		g_HoldDuck[id] = false
		g_JumpUntil[id] = 0.0
		g_GLost[id] = false
		g_GIn[id] = false
		pose_clear(id)
		g_Own[id] = -1
		g_GOrd[id] = 0
		g_Asked[id] = 0
		remove_task(TASK_OBEY + id)
		remove_task(TASK_ACT + id)
		remove_task(TASK_CLAIM + id)
		remove_task(TASK_DUEL + id)
		if (is_user_connected(id))
			set_frozen(id, false)
		g_Plan[id] = P_NONE
		g_Hunt[id] = 0
		g_Sent[id] = 0
		g_OutSince[id] = 0.0
		g_IgnBits[id] = 0
		g_Boxed[id] = false
		g_GuardPost[id] = -1
		g_PostUntil[id] = 0.0
		g_VentStep[id] = 0
		if (is_user_connected(id) && is_user_bot(id))
			lsbot_stop(id)
	}
	if (lsbot_api_version())
		server_cmd("ls_mode reset all")
}

public ev_round_start()
{
	if (!get_pcvar_num(g_pOn))
		return
	// (the bots came in after the first round's balance: once, the round again with fair teams)
	if (!g_Day && !g_Restarted && unbalanced())
	{
		g_Restarted = true
		server_cmd("sv_restart 1")
		return
	}
	g_Live = true
	g_Day++
	g_RoundStart = get_gametime()
	g_Freeday = g_Day == 1 && get_pcvar_num(g_pFirstFd) != 0
	g_OrderSerial++
	g_OrderAt = g_RoundStart
	g_StatOrders = 0; g_StatObeyed = 0; g_StatChecked = 0
	new tb, th, cb, ch
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_alive(id))
			continue
		new team = get_user_team(id)
		if (team == T_TEAM)
			is_user_bot(id) ? tb++ : th++
		else if (team == CT_TEAM)
			is_user_bot(id) ? cb++ : ch++
		g_StayAt[id] = Float:{0.0, 0.0, 0.0}
		if (team == T_TEAM && is_user_bot(id))
			roll_plan(id)
	}
	if (g_Day == 1)
	{
		new map[32]
		get_mapname(map, charsmax(map))
		jlog("map %s tspawns %d doors %d buttons %d guns %d equips %d vents %d spots %d", map, g_TSpawnN, g_CellDoorN, g_CellBtnN, g_GunsN, g_EquipN, g_VentN, g_SpotN)
	}
	jlog("day %d start freeday %d prisoners %d+%dh guards %d+%dh", g_Day, g_Freeday, tb, th, cb, ch)
	// (prisoner bots walk round the restricted areas - a gun plan's goal inside one still gets there)
	if (get_pcvar_num(g_pRestricted) && lsbot_api_version())
		for (new z = 0; z < g_ZoneN; z++)
		{
			new tag[24]
			formatex(tag, charsmax(tag), "jbzone%d", z)
			lsbot_add_avoid(tag, g_Zone[z], g_ZoneR[z], 8.0, LSB_FOREVER, T_TEAM)
		}
	say_all(g_Freeday ? "JB_DAY_FREEDAY" : "JB_DAY", g_Day)
	set_task(floatmax(get_pcvar_float(g_pWardenWait), 1.0), "task_pick_warden", TASK_WARDEN)
	if (g_Freeday)
		set_order(O_FREEDAY, 0, Float:{0.0, 0.0, 0.0})
}

public ev_round_end()
{
	g_Live = false
	restore_ff()
	// (the duel's last kill ends the round before the kill's own hook runs: who's still up won it)
	if (g_DuelOn)
		end_duel(!is_user_alive(g_Duel[0]) ? g_Duel[1] : (!is_user_alive(g_Duel[1]) ? g_Duel[0] : 0), "the round ended")
}

public ev_t_win()
{
	round_result("prisoners")
}

public ev_ct_win()
{
	round_result("guards")
}

public ev_draw()
{
	round_result("draw")
}

round_result(const who[])
{
	if (!g_Day)
		return
	new ta, ca
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id))
			get_user_team(id) == T_TEAM ? ta++ : (get_user_team(id) == CT_TEAM ? ca++ : 0)
	jlog("day %d end winner %s prisoners_alive %d guards_alive %d secs %.0f orders %d obey_checks %d obeyed %d cells %s",
		g_Day, who, ta, ca, get_gametime() - g_RoundStart, g_StatOrders, g_StatChecked, g_StatObeyed, OPEN_ID[g_OpenHow])
}

// One guard for every gm_jb_ratio prisoners: bots move first; freekillers at the limit go to the prisoners
public task_balance()
{
	new ratio = max(get_pcvar_num(g_pRatio), 1)
	new players[32], n, t, ct
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_connected(id))
			continue
		new team = get_user_team(id)
		if (team != T_TEAM && team != CT_TEAM)
			continue
		players[n++] = id
		if (g_FkMove[id] && team == CT_TEAM)
		{
			move_team(id, T_TEAM)
			say_all("JB_FREEKILL_DEMOTED", id)
			g_FkMove[id] = false
			g_Freekills[id] = 0
			team = T_TEAM
		}
		team == T_TEAM ? t++ : ct++
	}
	new total = t + ct
	if (total < 2)
		return
	new want = max(1, (total + ratio) / (ratio + 1))
	// too many guards: bots first (not the warden-to-be), then people who came last
	while (ct > want)
	{
		new pick = pick_mover(players, n, CT_TEAM)
		if (!pick)
			break
		move_team(pick, T_TEAM)
		ct--; t++
	}
	while (ct < want)
	{
		new pick = pick_mover(players, n, T_TEAM)
		if (!pick)
			break
		move_team(pick, CT_TEAM)
		ct++; t--
	}
}

bool:unbalanced()
{
	new ratio = max(get_pcvar_num(g_pRatio), 1), t, ct
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_connected(id))
			get_user_team(id) == T_TEAM ? t++ : (get_user_team(id) == CT_TEAM ? ct++ : 0)
	return t + ct >= 2 && ct != max(1, (t + ct + ratio) / (ratio + 1))
}

// During a round: bots who are dead (or just joined) go where they're needed
balance_dead()
{
	new ratio = max(get_pcvar_num(g_pRatio), 1)
	new t, ct, deadT, deadCT
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_connected(id))
			continue
		new team = get_user_team(id)
		if (team == T_TEAM)
		{
			t++
			if (!is_user_alive(id) && is_user_bot(id))
				deadT = id
		}
		else if (team == CT_TEAM)
		{
			ct++
			if (!is_user_alive(id) && is_user_bot(id) && !g_FkMove[id])
				deadCT = id
		}
	}
	if (t + ct < 2)
		return
	new want = max(1, (t + ct + ratio) / (ratio + 1))
	if (ct > want && deadCT)
		move_team(deadCT, T_TEAM)
	else if (ct < want && deadT)
		move_team(deadT, CT_TEAM)
}

pick_mover(const players[], n, from)
{
	new bots[32], bn, people[32], pn
	for (new i = 0; i < n; i++)
	{
		new id = players[i]
		if (!is_user_connected(id) || get_user_team(id) != from)
			continue
		if (is_user_bot(id))
			bots[bn++] = id
		else if (from == T_TEAM || g_Freekills[id] > 0)
			people[pn++] = id
	}
	if (bn)
		return bots[random(bn)]
	// (people move from guards only when they've freekilled, and to guards only if there's no bot)
	if (pn && from == T_TEAM)
		return people[random(pn)]
	if (pn)
		return people[random(pn)]
	return 0
}

move_team(id, team)
{
	if (team == T_TEAM)
		cs_set_user_team(id, CS_TEAM_T, CsInternalModel:random_num(_:CS_T_TERROR, _:CS_T_GUERILLA))
	else
		cs_set_user_team(id, CS_TEAM_CT, CsInternalModel:random_num(_:CS_CT_URBAN, _:CS_CT_GIGN))
}

/* ---- spawning, guns ------------------------------------------------------------------- */

public fw_spawn_post(id)
{
	if (!is_user_alive(id) || !get_pcvar_num(g_pOn))
		return
	g_Rebel[id] = false
	set_user_rendering(id)
	set_frozen(id, false)
	remove_task(TASK_EQUIP + id)
	// (after the map's own equip at spawn)
	set_task(0.2, "task_equip", TASK_EQUIP + id)
	if (is_user_bot(id))
	{
		g_IgnBits[id] = 0
		g_Sent[id] = 0
		if (!g_NoPeople)
			formatex(g_Persona[id], charsmax(g_Persona[]), "temper%d_ego%d_warmth%d", people_get(id, "temper"), people_get(id, "ego"), people_get(id, "warmth"))
	}
}

public task_equip(task)
{
	new id = task - TASK_EQUIP
	if (!is_user_alive(id))
		return
	jlog("equip %d team %d", id, get_user_team(id))
	g_Giving[id] = true
	strip_user_weapons(id)
	give_item(id, "weapon_knife")
	if (get_user_team(id) == CT_TEAM)
	{
		give_item(id, "weapon_m4a1")
		give_item(id, "weapon_deagle")
		cs_set_user_bpammo(id, CSW_M4A1, 90)
		cs_set_user_bpammo(id, CSW_DEAGLE, 35)
		cs_set_user_armor(id, 100, CS_ARMOR_VESTHELM)
		// the guards' custom weapons (Weapon Studio: jailbreak.weapons.ini, "spawn" for ct)
		if (callfunc_begin("api_spawn_give", "gm_customweapons.amxx") == 1)
		{
			callfunc_push_int(id)
			callfunc_end()
		}
	}
	else
	{
		cs_set_user_armor(id, 0, CS_ARMOR_NONE)
		if (is_user_bot(id))
			lsbot_block_pickup(id, LSB_FOREVER)
	}
	// a guard or prisoner class (Class Studio, jailbreak.classes.ini): its weapons and armor over these
	lsc_equip(id)
	cs_set_user_money(id, 0, 0)
	g_Giving[id] = false
	pev(id, pev_origin, g_SpawnAt[id])
}

/* ---- the warden ------------------------------------------------------------------------ */

public task_pick_warden()
{
	if (!g_Live || (g_Warden && is_user_alive(g_Warden)))
		return
	new guards[32], n, people[32], pn
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id) && get_user_team(id) == CT_TEAM)
		{
			guards[n++] = id
			if (!is_user_bot(id))
				people[pn++] = id
		}
	if (!n)
		return
	// (a person half the time when there is one: most like to be it, some don't)
	new pick = pn && random_num(0, 1) ? people[random(pn)] : guards[random(n)]
	make_warden(pick, "picked")
}

make_warden(id, const how[])
{
	new old = g_Warden
	g_Warden = id
	g_WardenBot = is_user_bot(id) != 0
	g_PressSince = 0.0
	g_PressNear = 0.0
	g_NextOrderAt = get_gametime() + 2.0
	g_TakeoverUntil = 0.0
	for (new g = 1; g <= g_MaxPlayers; g++)
		remove_task(TASK_CLAIM + g)
	if (old && old != id && is_user_bot(old))
		guard_reset(old)
	say_all("JB_WARDEN_IS", id, why_key(how))
	ls_happened("jb_on_warden", id)
	jlog("warden %d bot %d how %s t %.1f", id, g_WardenBot, how, get_gametime() - g_RoundStart)
	if (!g_WardenBot)
	{
		client_print(id, print_center, "%s", ls_cmd_text(id, "JB_YOU_ARE_WARDEN"))
		ls_tell(id, print_team_default, "JB_TAG", "JB_SAY_ORDERS")
		set_task(0.3, "task_menu", id)
	}
	else
	{
		if (!g_NoChat)
			botchat_say_now(id, "jb_warden", 0, false)
		// now and then a special day (before the cells open)
		maybe_special()
	}
}

// The warden's dead after the cells opened: a guard may take over for a while, else it's a freeday.
// Guard bots step up now and then (a show-off more, a cool head less), a few seconds in.
start_takeover()
{
	new Float:secs = floatmax(get_pcvar_float(g_pTakeover), 3.0)
	g_TakeoverUntil = get_gametime() + secs
	say_all_n("JB_TAKEOVER", floatround(secs), floatround(secs))
	jlog("takeover_wait secs %.0f", secs)
	for (new g = 1; g <= g_MaxPlayers; g++)
	{
		if (!is_user_alive(g) || !is_user_bot(g) || get_user_team(g) != CT_TEAM)
			continue
		new chance = 40
		if (!g_NoPeople)
		{
			new ego = people_get(g, "ego"), temper = people_get(g, "temper")
			chance += ego == 2 ? 20 : (ego == 0 ? -10 : 0)
			chance += temper == 0 ? -10 : 0
		}
		if (random_num(1, 100) <= chance)
			set_task(random_float(2.0, secs - 1.0), "task_bot_claim", TASK_CLAIM + g)
	}
}

public task_bot_claim(task)
{
	new id = task - TASK_CLAIM
	if (!g_Live || g_TakeoverUntil == 0.0 || (g_Warden && is_user_alive(g_Warden)) || !is_user_alive(id) || get_user_team(id) != CT_TEAM)
		return
	make_warden(id, "took over")
}

auto_freeday(const why[])
{
	if (g_Freeday || !g_Live)
		return
	jlog("auto_freeday %s t %.1f", why, get_gametime() - g_RoundStart)
	end_game(false)
	set_order(O_FREEDAY, 0, Float:{0.0, 0.0, 0.0})
}

public task_menu(id)
{
	if (is_user_alive(id) && id == g_Warden)
		warden_menu(id)
}

/* ---- orders ---------------------------------------------------------------------------- */

set_order(order, by, const Float:pos[3], who = 0, not = 0)
{
	// (who keeps what he was told before: "everybody except X")
	if (not)
		for (new id = 1; id <= g_MaxPlayers; id++)
			if ((not & (1 << (id & 31))) && is_user_alive(id) && g_Own[id] < 0)
			{
				g_OwnPos[id] = g_OrderPos
				own_order(id, is_game(g_Order) ? O_STAY : g_Order)
			}
	// (how the last one went, for the numbers)
	tally_obeyed()
	if (g_Order == O_BOX && order != O_BOX)
		restore_ff()
	// (a game cut short by another order)
	if (game_on())
		end_game(false)
	if (by && order != O_CELLS)
		g_LastOrderAt = get_gametime()
	g_Order = order
	g_OrderAt = get_gametime()
	g_OrderPos = pos
	g_OrderSerial++
	g_OrderByBot = by && (by == g_Warden ? g_WardenBot : is_user_bot(by) != 0)
	g_StatOrders++
	g_RaceN = 0
	g_GameWho = who
	g_ToCells = false
	g_JustOpened = false
	g_GFirst = false
	g_Next[0] = 0
	if (by)
		g_Arm[0] = 0
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		g_RaceIn[id] = 0
		g_OutSince[id] = 0.0
		g_WayAt[id] = 0.0
		g_WayWas[id] = 0.0
		g_WayNow[id] = 0.0
		if (!(not & (1 << (id & 31))))
			g_Own[id] = -1
		if (is_user_alive(id))
		{
			pev(id, pev_origin, g_StayAt[id])
			if (get_user_team(id) == T_TEAM)
				obey_soon(id)
		}
	}
	// (a game for some of them: the rest wait where they are)
	if (who)
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (!(who & (1 << (id & 31))) && is_user_alive(id) && get_user_team(id) == T_TEAM)
				own_order(id, O_STAY)
	if (order == O_FOLLOW)
	{
		// (time to catch up: the farthest prisoner's walk)
		new Float:far, Float:wo[3]
		if (by)
			pev(by, pev_origin, wo)
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (obeying(id))
			{
				new Float:o[3]
				pev(id, pev_origin, o)
				far = floatmax(far, get_distance_f(o, wo))
			}
		g_FollowGrace = floatclamp(far / 180.0 + 15.0, 20.0, 60.0)
	}
	if (order == O_RACE)
	{
		new Float:far
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (obeying(id))
			{
				new Float:o[3]
				pev(id, pev_origin, o)
				far = floatmax(far, get_distance_f(o, pos))
			}
		g_RaceEnd = get_gametime() + floatclamp(far / 160.0 + 8.0, 12.0, 40.0)
	}
	if (order == O_BOX)
	{
		// (a few rounds of it, not to the last man: two down or half a minute)
		g_BoxEnd = get_gametime() + 30.0
		g_BoxLeft = 0
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (obeying(id))
				g_BoxLeft++
		g_BoxLeft = max(1, g_BoxLeft - 2)
		if (g_pFF && !g_FFSet)
		{
			g_FFWas = get_pcvar_num(g_pFF)
			g_FFSet = true
			set_pcvar_num(g_pFF, 1)
		}
	}
	if (order == O_FREEDAY)
		g_Freeday = true
	new who[32]
	if (by)
		get_user_name(by, who, charsmax(who))
	else
		copy(who, charsmax(who), "#JB_THE_PRISON#")
	say_all("JB_ORDER_BY", who, fmt("#%s#", ORDER_KEY[order]))
	set_hudmessage(255, 200, 60, -1.0, 0.25, 0, 0.0, 4.0, 0.2, 0.5, -1)
	ShowSyncHudMsg(0, g_HudBig, "%L", LANG_PLAYER, ORDER_KEY[order])
	ls_happened("jb_on_order", by, 0, ORDER_ID[order])
	jlog("order %s by %d bot %d t %.1f", ORDER_ID[order], by, g_OrderByBot, get_gametime() - g_RoundStart)
	if (is_game(order))
		game_begin(order)
	say_obey(by)
}

tally_obeyed()
{
	if (g_Order != O_STAY && g_Order != O_FOLLOW && g_Order != O_GOTO && g_Order != O_RACE)
		return
	if (get_gametime() - g_OrderAt < 8.0)
		return
	new ok, all, rules
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_alive(id) || get_user_team(id) != T_TEAM)
			continue
		all++
		if (!g_Rebel[id])
			ok++
		// (out of a game isn't disobeying)
		if (!g_Rebel[id] || g_RebelGame[id])
			rules++
	}
	g_StatChecked += all
	g_StatObeyed += ok
	jlog("order_done %s obeyed %d of %d rules %d", ORDER_ID[g_Order], ok, all, rules)
}

bool:obeying(id)
{
	return is_user_alive(id) && get_user_team(id) == T_TEAM && !g_Rebel[id] && !(g_DuelOn && id == g_Duel[0])
}

open_cells(by, how)
{
	if (g_CellsOpen)
		return
	g_Forcing = true
	if (g_CellBtnN)
		dllfunc(DLLFunc_Use, g_CellBtn[0], by ? by : g_CellBtn[0])
	g_Forcing = false
	// (the doors themselves, for a map whose button didn't move them all - a moment later: a
	// manager's delays first)
	remove_task(TASK_DOORS)
	set_task(g_CellBtnN ? 3.0 : 0.1, "task_doors", TASK_DOORS)
	cells_opened(how, by)
}

cells_opened(how, by)
{
	if (g_CellsOpen || !g_Live)
		return
	g_CellsOpen = true
	g_OpenHow = how
	g_OpenAt = get_gametime()
	jlog("cells_open how %s by %d t %.1f", OPEN_ID[how], by, g_OpenAt - g_RoundStart)
	ls_happened("jb_on_cells", by, 0, OPEN_ID[how])
	say_all("JB_CELLS_OPEN")
	// (every cell door, a moment later: jb_temple's upper cells have a button of their own, and a
	// warden's press opened only the lower ones - their prisoners shut in, "not following")
	if (!task_exists(TASK_DOORS))
		set_task(3.0, "task_doors", TASK_DOORS)
	set_task(0.6, "block_gates", TASK_DOORS + 2)
	if (g_Order == O_CELLS)
	{
		if (g_Freeday)
			set_order(O_FREEDAY, by, Float:{0.0, 0.0, 0.0})
		else
		{
			g_Order = O_NONE
			g_OrderSerial++
			g_OrderAt = get_gametime()
			// (a person's warden: they step out and wait for what's next)
			g_JustOpened = true
			for (new id = 1; id <= g_MaxPlayers; id++)
			{
				g_Own[id] = -1
				obey_soon(id)
			}
		}
	}
	g_NextOrderAt = get_gametime() + random_float(1.0, 3.0)
}

// Are these two fighting? A guard and a prisoner only once the prisoner rebels, or in their last
// request's duel (gm_classes: when a bot may use its class's abilities on someone)
public api_fights(a, b)
{
	if (!(1 <= a <= 32) || !(1 <= b <= 32))
		return 0
	if (g_DuelOn && ((a == g_Duel[0] && b == g_Duel[1]) || (a == g_Duel[1] && b == g_Duel[0])))
		return 1
	return g_Rebel[a] || g_Rebel[b]
}

/* ---- Game Mode Studio's Jailbreak nodes (callfunc, no native needed; events: ls_happened.inc) ---- */
#include <ls_happened>

// the warden (0 none), and is this prisoner kill on sight?
public api_warden()
	return g_Warden && is_user_alive(g_Warden) ? g_Warden : 0

public api_rebel(id)
	return id >= 1 && id <= g_MaxPlayers && is_user_alive(id) && g_Rebel[id] ? 1 : 0

// an order, as the warden's (the prison's own, with no warden: only the cells and a freeday). `what` is
// ORDER_ID's word, or "open"; at: where (goto, race, redlight), has 0: where the warden looks. One a
// second at most. 1 when given
new Float:g_StudioOrderAt

public api_order(const what[], const Float:at[3], has)
{
	new w = api_warden(), order = -1
	for (new k = 0; k < O_KINDS; k++)
		if (k != O_CELLS && equal(what, ORDER_ID[k]))
			order = k
	new bool:opens = equal(what, "open") != 0
	if (!g_Live || g_DuelOn || (order < 0 && !opens) || (!w && !opens && order != O_FREEDAY) || get_gametime() - g_StudioOrderAt < 1.0)
		return 0
	g_StudioOrderAt = get_gametime()
	if (!g_CellsOpen && order != O_STAY && order != O_NONE)
		open_cells(w, OPEN_MENU)
	else if (opens)
		return 0
	if (!opens)
	{
		new Float:pos[3], ia[3]
		if (has)
		{
			for (new k = 0; k < 3; k++)
				pos[k] = at[k]
		}
		else if (order == O_FOLLOW)
			pev(w, pev_origin, pos)
		else if (w)
		{
			get_user_origin(w, ia, 3)
			IVecFVec(ia, pos)
			pos[2] += 16.0
		}
		set_order(order, w, pos)
	}
	// (a bot warden leaves it a while before its own next one)
	g_NextOrderAt = floatmax(g_NextOrderAt, get_gametime() + 20.0)
	return 1
}

public task_doors()
{
	for (new i = 0; i < g_CellDoorN; i++)
	{
		new cls[32]
		pev(g_CellDoor[i], pev_classname, cls, charsmax(cls))
		// (CBaseToggle's m_toggle_state: 1 at the bottom, shut)
		if ((equal(cls, "func_door") || equal(cls, "func_door_rotating")) && ExecuteHam(Ham_GetToggleState, g_CellDoor[i]) == 1)
			dllfunc(DLLFunc_Use, g_CellDoor[i], g_CellDoor[i])
	}
}

public fw_button_use_post(ent, caller, activator, use_type, Float:value)
{
	if (!g_Live || g_CellsOpen || g_Forcing || !in_list(ent, g_CellBtn, g_CellBtnN))
		return
	new who = activator >= 1 && activator <= g_MaxPlayers ? activator : 0
	cells_opened(who && is_user_bot(who) ? OPEN_BOT : (who ? OPEN_HUMAN : OPEN_AUTO), who)
	if (who && get_user_team(who) == T_TEAM && !g_Freeday)
		make_rebel(who, "opened the cells")
}

public fw_door_use_post(ent, caller, activator, use_type, Float:value)
{
	if (!g_Live || g_CellsOpen || g_Forcing || !in_list(ent, g_CellDoor, g_CellDoorN))
		return
	new who = activator >= 1 && activator <= g_MaxPlayers ? activator : 0
	cells_opened(who && is_user_bot(who) ? OPEN_BOT : (who ? OPEN_HUMAN : OPEN_AUTO), who)
}

/* ---- rebels, freekills ----------------------------------------------------------------- */

// Kill on sight (a "rebel"): for what they did, or out of a game (game: not for disobeying; quiet:
// no line in chat, no glow - a warday makes them all)
make_rebel(id, const why[], bool:game = false, bool:quiet = false)
{
	if (!is_user_alive(id) || get_user_team(id) != T_TEAM || g_Rebel[id])
		return
	g_Rebel[id] = true
	g_RebelGame[id] = game
	g_RebelAt[id] = get_gametime()
	copy(g_RebelWhy[id], charsmax(g_RebelWhy[]), why)
	ls_happened("jb_on_rebel", id, game, why)
	if (!quiet)
		say_all(game ? "JB_OUT" : "JB_KOS", id, why_key(why))
	new Float:at[3]
	pev(id, pev_origin, at)
	jlog("rebel %d bot %d why %s plan %s t %.1f traits %s at %.0f %.0f %.0f game %d", id, is_user_bot(id) != 0, why, PLAN_ID[g_Plan[id]],
		get_gametime() - g_RoundStart, g_Persona[id], at[0], at[1], at[2], game)
	// a glow: everyone sees who it is
	if (!quiet)
		set_user_rendering(id, kRenderFxGlowShell, 200, 30, 30, kRenderNormal, 12)
	pose_clear(id)
	if (is_user_bot(id))
	{
		lsbot_freeze(id, 0.0)
		lsbot_unignore(id, 0)
		g_IgnBits[id] = 0
		lsbot_block_pickup(id, 0.0)
		server_cmd("ls_mode goal_clear %d", id)
		if (!g_NoChat && random_num(0, 2) == 0)
			botchat_say_now(id, "jb_rebel", 0, false)
		if (game && !quiet)
			loser_choice(id)
		else
			rebel_choice(id)
	}
}

// A bot out of a game: takes it (stands, leaves the guards alone), runs (a gun close by first), or
// fights - a cool head mostly takes it, a hothead fights more
loser_choice(id)
{
	g_Plan[id] = P_NONE
	new temper = g_NoPeople ? 1 : people_get(id, "temper")
	new r = random_num(1, 100)
	new accept = temper == 0 ? 60 : (temper == 2 ? 20 : 40), run = temper == 0 ? 30 : 35
	if (r <= accept)
		g_Plan[id] = P_ACCEPT
	else if (r <= accept + run)
	{
		new Float:o[3]
		pev(id, pev_origin, o)
		if (random_num(0, 2) == 0 && pick_gun(id, o, 1500.0))
			g_Plan[id] = P_GUN
		else
		{
			g_Plan[id] = P_RUN
			pick_plan_target(id)
		}
	}
	if (g_Plan[id] == P_STAB)
		g_Plan[id] = P_NONE
	g_PlanSince[id] = get_gametime()
	jlog("plan %d %s t %.1f traits %s caught_out 1 game 1", id, PLAN_ID[g_Plan[id]], get_gametime() - g_RoundStart, g_Persona[id])
}

public fw_damage(victim, inflictor, attacker, Float:damage, bits)
{
	if (!g_Live || !get_pcvar_num(g_pOn) || attacker < 1 || attacker > g_MaxPlayers || attacker == victim || !is_user_connected(attacker))
		return HAM_IGNORED
	new vt = get_user_team(victim), at = get_user_team(attacker)
	// a duel: only the two of them, only each other
	if (g_DuelOn)
	{
		new bool:vIn = victim == g_Duel[0] || victim == g_Duel[1]
		new bool:aIn = attacker == g_Duel[0] || attacker == g_Duel[1]
		if (vIn != aIn)
			return HAM_SUPERCEDE
		if (vIn && aIn)
			return duel_hit_ok(attacker, inflictor) ? HAM_IGNORED : HAM_SUPERCEDE
	}
	if (vt == at)
	{
		// (boxing: prisoners may hit each other; nobody else on their own side)
		if (vt == T_TEAM && g_Order == O_BOX && (!g_GameWho || ((g_GameWho & (1 << (victim & 31))) && (g_GameWho & (1 << (attacker & 31))))))
			return HAM_IGNORED
		return HAM_SUPERCEDE
	}
	// (boxing: a swing meant for another prisoner that catches a guard standing too close
	// doesn't count, and doesn't land)
	if (at == T_TEAM && vt == CT_TEAM && !g_Rebel[attacker] && g_Order == O_BOX)
		return HAM_SUPERCEDE
	if (at == T_TEAM && vt == CT_TEAM && !g_Rebel[attacker])
		make_rebel(attacker, "hit a guard")
	if (at == T_TEAM && vt == CT_TEAM)
		g_HitGuardAt[attacker] = get_gametime()
	if (at == CT_TEAM && vt == T_TEAM)
		g_HurtAt[victim] = get_gametime()
	// a bot guard's shot at a prisoner who isn't a rebel (a stray, or the brain turning on the next
	// one): doesn't land, and the bot's told again to leave them alone. People's are freekills.
	if (at == CT_TEAM && vt == T_TEAM && is_user_bot(attacker) && !g_Rebel[victim])
	{
		g_BlockedHits++
		if (get_gametime() - g_BlockedAt[attacker] > 1.0)
		{
			g_BlockedAt[attacker] = get_gametime()
			jlog("blocked_hit %d on %d order %s", attacker, victim, ORDER_ID[g_Order])
			lsbot_clear_enemy(attacker)
			lsbot_ignore(attacker, victim, LSB_FOREVER)
			g_Hunt[attacker] = 0
		}
		return HAM_SUPERCEDE
	}
	return HAM_IGNORED
}

public fw_add_item_post(id, item)
{
	if (!g_Live || g_Giving[id] || !is_user_alive(id) || get_user_team(id) != T_TEAM || !pev_valid(item))
		return
	// (a prisoner class's own weapons, handed out at spawn)
	if (lsc_giving(id))
		return
	new wid = cs_get_weapon_id(item)
	if (wid == CSW_KNIFE || (g_DuelOn && id == g_Duel[0]))
		return
	jlog("got_gun %d weapon %d rebel %d plan %s", id, wid, g_Rebel[id], PLAN_ID[g_Plan[id]])
	if (g_Rebel[id])
		return
	make_rebel(id, "picked up a gun")
}

public fw_killed_post(victim, killer, gib)
{
	if (!get_pcvar_num(g_pOn) || !g_Day)
		return
	set_user_rendering(victim)
	new vt = get_user_team(victim)
	new bool:byPlayer = killer >= 1 && killer <= g_MaxPlayers && killer != victim && is_user_connected(killer)
	if (g_GameOn == O_BOX && vt == T_TEAM && g_Live)
		g_GOut++
	if (g_DuelOn && (victim == g_Duel[0] || victim == g_Duel[1]))
	{
		end_duel(victim == g_Duel[0] ? g_Duel[1] : g_Duel[0], "won")
	}
	else if (vt == T_TEAM && byPlayer && get_user_team(killer) == CT_TEAM)
	{
		if (g_Rebel[victim])
			jlog("rebel_caught %d by %d bot %d secs %.1f game %d why %s", victim, killer, is_user_bot(killer) != 0,
				get_gametime() - g_RebelAt[victim], g_RebelGame[victim], g_RebelWhy[victim])
		else if (g_Live)
		{
			g_Freekills[killer]++
			ls_happened("jb_on_freekill", killer, victim)
			new lim = get_pcvar_num(g_pFkLimit)
			say_all("JB_FREEKILLED", killer, victim, g_Freekills[killer], lim)
			set_hudmessage(255, 40, 40, -1.0, 0.32, 0, 0.0, 5.0, 0.1, 0.5, -1)
			ShowSyncHudMsg(killer, g_HudBig, "%L", killer, "JB_HUD_FREEKILL", g_Freekills[killer], lim)
			jlog("freekill %d bot %d victim %d vbot %d order %s count %d", killer, is_user_bot(killer) != 0, victim,
				is_user_bot(victim) != 0, ORDER_ID[g_Order], g_Freekills[killer])
			if (lim > 0 && g_Freekills[killer] >= lim)
				g_FkMove[killer] = true
		}
	}
	else if (vt == T_TEAM)
	{
		new Float:o[3]
		pev(victim, pev_origin, o)
		jlog("prisoner_died %d killer %d rebel %d order %s at %.0f %.0f %.0f goal %.0f %.0f %.0f", victim, killer, g_Rebel[victim],
			ORDER_ID[g_Order], o[0], o[1], o[2], g_OrderPos[0], g_OrderPos[1], g_OrderPos[2])
	}
	else if (vt == CT_TEAM && byPlayer)
		jlog("guard_killed %d by %d bot %d", victim, killer, is_user_bot(killer) != 0)
	if (victim == g_Warden)
		warden_gone()
	if (g_Hunt[victim])
		g_Hunt[victim] = 0
	check_lr()
}

// The warden died or left: before the cells open (or gm_jb_auto_fd 0) another is picked; after,
// a guard may take over, else it's a freeday. A game he was running stops.
warden_gone()
{
	g_Warden = 0
	if (!g_Live)
		return
	remove_task(TASK_WARDEN)
	if (game_on() && g_Order != O_HIDE)
	{
		end_game(false)
		g_Order = O_NONE
		g_OrderSerial++
	}
	if (g_CellsOpen && get_pcvar_num(g_pAutoFd) && !g_Freeday && g_Special == SD_NONE)
		start_takeover()
	else
	{
		say_all("JB_WARDEN_DEAD")
		set_task(3.0, "task_pick_warden", TASK_WARDEN)
	}
}

/* ---- last request ----------------------------------------------------------------------- */

check_lr()
{
	if (!g_Live || g_DuelOn || !get_pcvar_num(g_pLr) || g_LrCount >= get_pcvar_num(g_pLrMax))
		return
	new last, tn, cn
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_alive(id))
			continue
		if (get_user_team(id) == T_TEAM)
		{
			tn++
			last = id
		}
		else if (get_user_team(id) == CT_TEAM)
			cn++
	}
	if (tn != 1 || !cn || g_Rebel[last] || g_LrOffered == last)
		return
	g_LrOffered = last
	// (a game going on stops: this is the round's end game now)
	if (game_on())
	{
		end_game(false)
		g_Order = O_NONE
		g_OrderSerial++
	}
	say_all("JB_LAST_PRISONER", last)
	if (is_user_bot(last))
		set_task(random_float(1.5, 4.0), "task_bot_lr", last)
	else
		lr_menu(last)
}

lr_kinds()
{
	return get_pcvar_num(g_pLrTypes) ? D_CUSTOM : D_CLASSIC
}

// The custom weapons this mode offers that a duel can use (gm_customweapons: guns only, no items or
// parts): g_LrW, g_LrWN
lr_custom_list()
{
	g_LrWN = 0
	if (!get_pcvar_num(g_pLrTypes) || callfunc_begin("api_lr_weapons", "gm_customweapons.amxx") != 1)
		return 0
	new list[MAX_LRW]
	callfunc_push_array(list, sizeof list, true)
	callfunc_push_int(MAX_LRW)
	new n = clamp(callfunc_end(), 0, MAX_LRW)
	for (new i = 0; i < n; i++)
	{
		new name[32], disp[48], info[5]
		if (callfunc_begin("api_weapon", "gm_customweapons.amxx") != 1)
			break
		callfunc_push_int(list[i])
		callfunc_push_array(name, sizeof name, true)
		callfunc_push_array(disp, sizeof disp, true)
		callfunc_push_array(info, sizeof info, true)
		if (!callfunc_end() || !name[0])
			continue
		copy(g_LrW[g_LrWN], charsmax(g_LrW[]), name)
		copy(g_LrWShown[g_LrWN], charsmax(g_LrWShown[]), disp[0] ? disp : name)
		g_LrWN++
	}
	return g_LrWN
}

// The duel's name for a player: the custom weapon's own name, or the duel's in their language
duel_name(id, kind, out[], len)
{
	if (kind == D_CUSTOM)
		formatex(out, len, "%L", id, "JB_DUEL_CUSTOM_OF", g_DuelWShown)
	else
		formatex(out, len, "%L", id, DUEL_KEY[kind])
}

// A bot's pick, by temper (a hothead the knife, roulette or a grenade; a cool head shot for shot, a
// no-scope or a toss), a show-off more for the ones people watch
public task_bot_lr(id)
{
	if (!obeying(id) || g_DuelOn || !g_Live)
		return
	new kinds = lr_kinds(), kind, cw = -1
	new customs = lr_custom_list()
	new test = get_pcvar_num(g_pTestLr)
	if (test >= 1 && test <= D_KINDS && (test - 1 != D_CUSTOM || customs))
		kind = test - 1
	else
	{
		new temper = g_NoPeople ? 1 : people_get(id, "temper"), ego = g_NoPeople ? 1 : people_get(id, "ego")
		new wt[D_KINDS], total
		for (new k = 0; k < kinds; k++)
		{
			wt[k] = DUEL_WEIGHT[clamp(temper, 0, 2)][k]
			if (ego == 2 && (k == D_NOSCOPE || k == D_TOSS || k == D_RACE))
				wt[k] += 6
			if (k == D_RACE && g_SpotN < 2)
				wt[k] = 0
			total += wt[k]
		}
		// (a custom weapon duel too, when the mode offers one)
		if (customs)
		{
			wt[D_CUSTOM] = DUEL_WEIGHT[clamp(temper, 0, 2)][D_CUSTOM]
			total += wt[D_CUSTOM]
		}
		new r = random_num(1, max(total, 1))
		for (new k = 0; k < (customs ? D_KINDS : kinds); k++)
		{
			if (k >= kinds && k != D_CUSTOM)
				continue
			r -= wt[k]
			if (r <= 0)
			{
				kind = k
				break
			}
		}
	}
	if (kind == D_CUSTOM)
		cw = random(customs)
	start_duel(id, nearest_guard(id), kind, cw)
}

nearest_guard(id)
{
	new Float:o[3], Float:p[3], best, Float:bd = 999999.0
	pev(id, pev_origin, o)
	for (new g = 1; g <= g_MaxPlayers; g++)
	{
		if (!is_user_alive(g) || get_user_team(g) != CT_TEAM)
			continue
		pev(g, pev_origin, p)
		new Float:d = get_distance_f(o, p)
		if (d < bd)
		{
			bd = d
			best = g
		}
	}
	return best
}

lr_menu(id)
{
	new title[128]
	formatex(title, charsmax(title), "%L", id, "JB_LR_PICK")
	new m = menu_create(title, "lr_menu_h")
	// (the info is the duel's number: a fitted menu can have blank lines between the items)
	for (new k = 0; k < lr_kinds(); k++)
		menu_additem(m, fmt("%L", id, DUEL_KEY[k]), fmt("%d", k))
	// (a duel with each custom weapon the mode offers: Weapon Studio)
	for (new c = 0; c < lr_custom_list(); c++)
		menu_additem(m, fmt("%L", id, "JB_DUEL_CUSTOM_OF", g_LrWShown[c]), fmt("%d", 100 + c))
	ls_menu_ready(m, id, title, "lr_menu_h")
	menu_display(id, m)
}

public lr_menu_h(id, m, pick)
{
	new item = -1
	if (pick >= 0)
	{
		new info[8], dummy
		menu_item_getinfo(m, pick, dummy, info, charsmax(info), _, _, dummy)
		item = info[0] ? str_to_num(info) : -1
	}
	menu_destroy(m)
	// (100 + n: the nth custom weapon)
	new cw = -1
	if (item >= 100)
	{
		cw = item - 100
		item = cw < lr_custom_list() ? D_CUSTOM : -1
	}
	if (item < 0 || (item >= lr_kinds() && item != D_CUSTOM) || !obeying(id) || g_DuelOn || !g_Live)
		return PLUGIN_HANDLED
	new guards[32], n
	for (new g = 1; g <= g_MaxPlayers; g++)
		if (is_user_alive(g) && get_user_team(g) == CT_TEAM)
			guards[n++] = g
	if (n == 1)
	{
		start_duel(id, guards[0], item, cw)
		return PLUGIN_HANDLED
	}
	new title[128], info[16], name[32], what[64]
	if (item == D_CUSTOM)
		formatex(what, charsmax(what), "%L", id, "JB_DUEL_CUSTOM_OF", g_LrWShown[cw])
	else
		formatex(what, charsmax(what), "%L", id, DUEL_KEY[item])
	formatex(title, charsmax(title), "%L", id, "JB_LR_AGAINST", what)
	new g = menu_create(title, "lr_guard_h")
	for (new i = 0; i < n; i++)
	{
		get_user_name(guards[i], name, charsmax(name))
		formatex(info, charsmax(info), "%d %d %d", guards[i], item, cw)
		menu_additem(g, name, info)
	}
	ls_menu_ready(g, id, title, "lr_guard_h")
	menu_display(id, g)
	return PLUGIN_HANDLED
}

public lr_guard_h(id, m, item)
{
	if (item < 0)
	{
		menu_destroy(m)
		return PLUGIN_HANDLED
	}
	new info[16], a[4], b[4], c[4], dummy
	menu_item_getinfo(m, item, dummy, info, charsmax(info), _, _, dummy)
	menu_destroy(m)
	parse(info, a, charsmax(a), b, charsmax(b), c, charsmax(c))
	new g = str_to_num(a), kind = str_to_num(b), cw = str_to_num(c)
	// (the custom weapons may have changed while the menu was up)
	if (kind == D_CUSTOM && !(0 <= cw < lr_custom_list()))
		return PLUGIN_HANDLED
	if (obeying(id) && is_user_alive(g) && get_user_team(g) == CT_TEAM && !g_DuelOn && g_Live)
		start_duel(id, g, kind, cw)
	return PLUGIN_HANDLED
}

start_duel(p, g, kind, cw = -1)
{
	if (!p || !g)
		return
	// (a custom duel: its weapon, from the list lr_custom_list just read)
	if (kind == D_CUSTOM)
	{
		if (!(0 <= cw < g_LrWN))
			kind = D_DEAGLE
		else
		{
			copy(g_DuelW, charsmax(g_DuelW), g_LrW[cw])
			copy(g_DuelWShown, charsmax(g_DuelWShown), g_LrWShown[cw])
		}
	}
	new Float:now = get_gametime()
	g_DuelOn = true
	g_Duel[0] = p
	g_Duel[1] = g
	g_DuelKind = kind
	g_DuelEnd = now + 90.0
	g_DuelStart = now
	g_LrCount++
	g_DuelPhase = 0
	g_DuelTurn = random_num(0, 1)
	g_TurnAt = now
	g_Pulls = 0
	g_Chamber = random_num(1, 6)
	g_ShotBy = 0
	g_TossWin = 0
	for (new i = 0; i < 2; i++)
	{
		new id = g_Duel[i]
		g_TossBox[i] = 0
		g_TossDist[i] = -1.0
		g_Giving[id] = true
		strip_user_weapons(id)
		// (dodgeball: grenades only - with a knife the bots would never take one out)
		if (kind != D_HE)
			give_item(id, "weapon_knife")
		if (kind == D_CUSTOM)
		{
			// (gm_customweapons hands it out in its slot, with its own clip and reserve)
			if (callfunc_begin("api_give_strip", "gm_customweapons.amxx") == 1)
			{
				callfunc_push_int(id)
				callfunc_push_str(g_DuelW)
				callfunc_end()
			}
		}
		else if (kind != D_KNIFE && kind != D_RACE)
		{
			give_item(id, DUEL_GUN[kind])
			if (kind == D_S4S || kind == D_ROULETTE || kind == D_TOSS)
			{
				// (one shot at a time, handed over each turn; the toss: a round that does nothing, or
				// the game won't take the gun out to throw it)
				set_deagle_clip(id, kind == D_TOSS ? 1 : 0)
				cs_set_user_bpammo(id, CSW_DEAGLE, 0)
			}
			else if (kind != D_HE)
				cs_set_user_bpammo(id, DUEL_CSW[kind], 200)
		}
		g_Giving[id] = false
		// (dodgeball: a good hit is enough)
		set_user_health(id, kind == D_HE ? 50 : 100)
		cs_set_user_armor(id, 0, CS_ARMOR_NONE)
		set_frozen(id, false)
		if (is_user_bot(id))
		{
			new other = g_Duel[1 - i]
			lsbot_freeze(id, 0.0)
			server_cmd("ls_mode goal_clear %d", id)
			lsbot_unignore(id, 0)
			g_IgnBits[id] = 0
			lsbot_block_pickup(id, LSB_FOREVER)
			switch (kind)
			{
				case D_ROULETTE:
				{
					// (stands and waits its turn: the plugin pulls the trigger with it)
					lsbot_ignore(id, other, LSB_FOREVER)
					lsbot_freeze(id, LSB_FOREVER)
					lsbot_look_at_entity(id, other, LSB_FOREVER)
				}
				case D_TOSS, D_RACE:
				{
					lsbot_ignore(id, other, LSB_FOREVER)
					if (kind == D_TOSS)
						set_task(random_float(1.5, 4.0), "task_duel_bot", TASK_DUEL + id)
				}
				case D_HE:
				{
					lsbot_set_enemy(id, other, LSB_FOREVER, LSB_ENEMY_ONLY)
					g_NextThrow[id] = now + random_float(1.0, 2.5)
				}
				default:
				{
					lsbot_set_enemy(id, other, LSB_FOREVER, LSB_ENEMY_ONLY | LSB_ENEMY_HUNT)
					if (kind == D_KNIFE)
						lsbot_force_knife(id, LSB_FOREVER)
					if (kind == D_S4S)
						lsbot_block_reload(id, LSB_FOREVER)
				}
			}
		}
	}
	// (everyone else keeps out of it)
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id) && id != p && id != g && is_user_bot(id))
		{
			lsbot_ignore(id, p, LSB_FOREVER)
			lsbot_ignore(id, g, LSB_FOREVER)
		}
	// (a last request is played by the stock rules: both duelists' classes are off till it ends)
	lsc_suspend(p, 1)
	lsc_suspend(g, 1)
	if (kind == D_CUSTOM)
		say_all("JB_LR_START", p, g, g_DuelWShown)
	else
		say_all("JB_LR_START", p, g, fmt("#%s#", DUEL_KEY[kind]))
	ls_happened("jb_on_lr_start", p, g, DUEL_ID[kind])
	jlog("lr_start %d bot %d vs %d bot %d kind %s", p, is_user_bot(p) != 0, g, is_user_bot(g) != 0, DUEL_ID[kind])
	switch (kind)
	{
		case D_S4S, D_ROULETTE: give_turn(g_DuelTurn)
		case D_TOSS: say_all("JB_TOSS_START")
		case D_RACE:
		{
			race_spot()
			say_all("JB_RACE_START")
			set_frozen(p, true)
			set_frozen(g, true)
			g_DuelEnd = now + 63.0
			set_task(3.0, "task_race_go", TASK_DUEL)
		}
	}
}

// Shot for shot, roulette: one round in the turn-holder's deagle, none in the other's
give_turn(i)
{
	g_DuelTurn = i
	g_TurnAt = get_gametime()
	new id = g_Duel[i], other = g_Duel[1 - i]
	set_deagle_clip(id, 1)
	set_deagle_clip(other, 0)
	if (is_user_bot(id))
	{
		engclient_cmd(id, "weapon_deagle")
		if (g_DuelKind == D_ROULETTE)
			set_task(random_float(1.0, 3.0), "task_duel_bot", TASK_DUEL + id)
	}
	say_all(g_DuelKind == D_ROULETTE ? "JB_RR_TURN" : "JB_S4S_TURN", id)
}

set_deagle_clip(id, clip)
{
	new e = -1
	while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", "weapon_deagle")) > 0)
		if (pev(e, pev_owner) == id)
		{
			cs_set_weapon_ammo(e, clip)
			return
		}
}

// A bot's move in a duel: the roulette's pull (aimed at the other), the toss (a look up the way it
// throws - near 45 degrees, a cool head closer to it - then the drop)
public task_duel_bot(task)
{
	new id = task - TASK_DUEL
	if (!g_DuelOn || !is_user_alive(id) || (id != g_Duel[0] && id != g_Duel[1]))
		return
	new i = id == g_Duel[0] ? 0 : 1, other = g_Duel[1 - i]
	if (g_DuelKind == D_ROULETTE)
	{
		if (g_DuelTurn != i)
			return
		new Float:at[3]
		pev(other, pev_origin, at)
		lsbot_look_at(id, at, 1.0)
		lsbot_force_fire(id, 0.25)
		return
	}
	if (g_DuelKind != D_TOSS || g_DuelPhase != 0 || g_TossBox[i])
		return
	// (a prisoner bot keeps its knife out: the drop names the gun)
	engclient_cmd(id, "weapon_deagle")
	new Float:eye[3], Float:ofs[3]
	pev(id, pev_origin, eye)
	pev(id, pev_view_ofs, ofs)
	eye[2] += ofs[2]
	// (the most open way of eight)
	new Float:best = -1.0, Float:dir[2]
	for (new k = 0; k < 8; k++)
	{
		new Float:a = float(k) * 0.785398 + random_float(-0.2, 0.2)
		new Float:to[3]
		to[0] = eye[0] + floatcos(a) * 600.0
		to[1] = eye[1] + floatsin(a) * 600.0
		to[2] = eye[2] + 150.0
		new tr = create_tr2()
		engfunc(EngFunc_TraceLine, eye, to, IGNORE_MONSTERS, id, tr)
		new Float:frac
		get_tr2(tr, TR_flFraction, frac)
		free_tr2(tr)
		if (frac > best)
		{
			best = frac
			dir[0] = floatcos(a)
			dir[1] = floatsin(a)
		}
	}
	new temper = g_NoPeople ? 1 : people_get(id, "temper")
	new Float:spread = temper == 0 ? 8.0 : (temper == 2 ? 20.0 : 14.0)
	new Float:pitch = (45.0 + random_float(-spread, spread)) * 3.14159 / 180.0
	new Float:look[3]
	look[0] = eye[0] + dir[0] * 100.0
	look[1] = eye[1] + dir[1] * 100.0
	look[2] = eye[2] + floatsin(pitch) / floatcos(pitch) * 100.0
	lsbot_look_at(id, look, 2.0)
	set_task(0.7, "task_toss_drop", TASK_DUEL + id)
}

public task_toss_drop(task)
{
	new id = task - TASK_DUEL
	if (g_DuelOn && g_DuelKind == D_TOSS && g_DuelPhase == 0 && is_user_alive(id) && user_has_weapon(id, CSW_DEAGLE))
		engclient_cmd(id, "drop", "weapon_deagle")
}

public task_race_go()
{
	if (!g_DuelOn || g_DuelKind != D_RACE)
		return
	g_DuelPhase = 1
	say_all("JB_RACE_GO")
	big_call(60, 255, 60, "JB_RACE_GO")
	for (new i = 0; i < 2; i++)
	{
		new id = g_Duel[i]
		set_frozen(id, false)
		if (is_user_bot(id))
			bot_go_in(id, random_float(0.15, 0.5))
	}
}

bot_go_in(id, Float:secs)
{
	set_task(secs, "task_race_bot", TASK_DUEL + id)
}

public task_race_bot(task)
{
	new id = task - TASK_DUEL
	if (g_DuelOn && g_DuelKind == D_RACE && is_user_alive(id))
		lsbot_go_to(id, g_DuelSpot, 100, LSB_FOREVER, 60.0)
}

// The race's ring: far from both, about as far for each
race_spot()
{
	new Float:a[3], Float:b[3], Float:best = -999999.0
	pev(g_Duel[0], pev_origin, a)
	pev(g_Duel[1], pev_origin, b)
	g_DuelSpot = a
	for (new s = 0; s < g_SpotN; s++)
	{
		new Float:da = get_distance_f(a, g_Spot[s]), Float:db = get_distance_f(b, g_Spot[s])
		new Float:score = floatmin(floatmin(da, db), 1500.0) - floatabs(da - db) * 1.5
		if (score > best)
		{
			best = score
			g_DuelSpot = g_Spot[s]
		}
	}
}

// (every tick)
duel_tick(Float:now)
{
	new p = g_Duel[0], g = g_Duel[1]
	if (!is_user_alive(p) || !is_user_alive(g))
		return
	switch (g_DuelKind)
	{
		case D_DEAGLE, D_SCOUT, D_SHOTGUN, D_NOSCOPE:
			for (new i = 0; i < 2; i++)
				cs_set_user_bpammo(g_Duel[i], DUEL_CSW[g_DuelKind], 200)
		case D_HE: he_tick(now)
		case D_S4S:
		{
			new id = g_Duel[g_DuelTurn]
			if (now - g_TurnAt > 12.0)
			{
				jlog("s4s_timeout %d", id)
				give_turn(1 - g_DuelTurn)
			}
			else if (is_user_bot(id) && get_user_weapon(id) != CSW_DEAGLE)
				engclient_cmd(id, "weapon_deagle")
		}
		case D_ROULETTE:
		{
			// (a person who doesn't pull: it's pulled for him)
			if (now - g_TurnAt > 10.0)
				rr_pull(g_Duel[g_DuelTurn])
		}
		case D_TOSS: toss_tick(now)
		case D_RACE:
		{
			ring(g_DuelSpot)
			if (g_DuelPhase != 1)
				return
			new Float:o[3], Float:d[2]
			for (new i = 0; i < 2; i++)
			{
				pev(g_Duel[i], pev_origin, o)
				d[i] = get_distance_f(o, g_DuelSpot)
			}
			new win = -1
			if (d[0] < 130.0 || d[1] < 130.0)
				win = d[0] <= d[1] ? 0 : 1
			else if (now > g_DuelEnd - 1.0)
				win = d[0] <= d[1] ? 0 : 1
			if (win >= 0)
			{
				jlog("lr_race_end winner %d dist %.0f %.0f", g_Duel[win], d[0], d[1])
				force_kill(g_Duel[1 - win], g_Duel[win])
			}
			return
		}
	}
	if (now > g_DuelEnd)
	{
		// too long: the prisoner loses it (a toss's loser, his; dodgeball: the one hurt more)
		new loser = g_DuelKind == D_TOSS && g_TossWin ? (g_TossWin == p ? g : p) : p
		if (g_DuelKind == D_HE && get_user_health(p) > get_user_health(g))
			loser = g
		user_kill(loser, 1)
		end_duel(loser == p ? g : p, "time")
	}
}

force_kill(victim, killer)
{
	g_ForceDmg = true
	ExecuteHamB(Ham_TakeDamage, victim, killer, killer, 1000.0, DMG_BULLET)
	g_ForceDmg = false
}

// Dodgeball: grenades without end; a bot throws one every few seconds when it's in range, else closes in
he_tick(Float:now)
{
	for (new i = 0; i < 2; i++)
	{
		new id = g_Duel[i], other = g_Duel[1 - i]
		if (!user_has_weapon(id, CSW_HEGRENADE))
		{
			g_Giving[id] = true
			give_item(id, "weapon_hegrenade")
			g_Giving[id] = false
		}
		if (!is_user_bot(id) || now < g_NextThrow[id])
			continue
		new Float:o[3], Float:t[3]
		pev(id, pev_origin, o)
		pev(other, pev_origin, t)
		new Float:d = get_distance_f(o, t)
		if (d > 1100.0)
		{
			lsbot_go_to(id, t, 95, 3.0, 600.0)
			g_NextThrow[id] = now + 1.0
			continue
		}
		engclient_cmd(id, "weapon_hegrenade")
		t[2] += d * 0.08
		lsbot_look_at(id, t, 1.5)
		lsbot_force_fire(id, 0.6)
		jlog("he_throw %d dist %.0f weapon %d", id, d, get_user_weapon(id))
		g_NextThrow[id] = now + random_float(2.5, 4.0)
	}
}

// The toss: each drop's box, where it landed against where it was thrown from; then the furthest
// gets a loaded deagle
toss_tick(Float:now)
{
	if (g_DuelPhase != 0)
		return
	new done
	for (new i = 0; i < 2; i++)
	{
		if (g_TossDist[i] >= 0.0)
		{
			done++
			continue
		}
		new b = g_TossBox[i]
		if (!b)
			continue
		if (!pev_valid(b))
		{
			g_TossDist[i] = 0.0
			done++
			continue
		}
		new Float:v[3], Float:o[3]
		pev(b, pev_velocity, v)
		if (!(pev(b, pev_flags) & FL_ONGROUND) && vector_length(v) > 5.0)
			continue
		pev(b, pev_origin, o)
		new Float:dx = o[0] - g_TossFrom[i][0], Float:dy = o[1] - g_TossFrom[i][1]
		g_TossDist[i] = floatsqroot(dx * dx + dy * dy)
		jlog("toss_land %d dist %.0f", g_Duel[i], g_TossDist[i])
		done++
	}
	if (done < 2 && now - g_TurnAt < 20.0)
		return
	new win
	if (g_TossDist[0] < 0.0 && g_TossDist[1] < 0.0)
	{
		say_all("JB_TOSS_NONE")
		win = 1
	}
	else
		win = g_TossDist[0] > g_TossDist[1] ? 0 : 1
	g_TossWin = g_Duel[win]
	new loser = g_Duel[1 - win]
	g_DuelPhase = 2
	g_DuelEnd = now + 25.0
	say_all("JB_TOSS_WIN", g_TossWin, floatround(floatmax(g_TossDist[win], 0.0)), floatround(floatmax(g_TossDist[1 - win], 0.0)))
	jlog("toss_result winner %d %.0f vs %.0f", g_TossWin, g_TossDist[win], g_TossDist[1 - win])
	for (new i = 0; i < 2; i++)
		if (g_TossBox[i] && pev_valid(g_TossBox[i]))
			set_pev(g_TossBox[i], pev_nextthink, get_gametime() + 0.1)
	g_Giving[g_TossWin] = true
	if (user_has_weapon(g_TossWin, CSW_DEAGLE))
		set_deagle_clip(g_TossWin, 7)
	else
		give_item(g_TossWin, "weapon_deagle")
	cs_set_user_bpammo(g_TossWin, CSW_DEAGLE, 0)
	g_Giving[g_TossWin] = false
	if (is_user_bot(g_TossWin))
	{
		lsbot_unignore(g_TossWin, 0)
		lsbot_set_enemy(g_TossWin, loser, LSB_FOREVER, LSB_ENEMY_ONLY | LSB_ENEMY_HUNT)
		engclient_cmd(g_TossWin, "weapon_deagle")
	}
	// (a bot that lost it takes it)
	if (is_user_bot(loser))
		lsbot_freeze(loser, LSB_FOREVER)
}

public fw_setmodel(ent, const model[])
{
	if (!g_DuelOn || g_DuelKind != D_TOSS || g_DuelPhase != 0 || !pev_valid(ent))
		return FMRES_IGNORED
	new cls[16]
	pev(ent, pev_classname, cls, charsmax(cls))
	if (!equal(cls, "weaponbox"))
		return FMRES_IGNORED
	new owner = pev(ent, pev_owner)
	for (new i = 0; i < 2; i++)
		if (owner == g_Duel[i] && !g_TossBox[i])
		{
			g_TossBox[i] = ent
			pev(owner, pev_origin, g_TossFrom[i])
			jlog("toss_throw %d", owner)
		}
	return FMRES_IGNORED
}

// Shot for shot and roulette: a shot by the one whose turn it is (the clip went down)
public fw_deagle_pre(wpn)
{
	g_ShotBy = 0
	if (!g_DuelOn || (g_DuelKind != D_S4S && g_DuelKind != D_ROULETTE))
		return HAM_IGNORED
	new id = pev(wpn, pev_owner)
	if (id != g_Duel[g_DuelTurn])
		return HAM_IGNORED
	g_ShotBy = id
	g_ClipWas = cs_get_weapon_ammo(wpn)
	return HAM_IGNORED
}

public fw_deagle_post(wpn)
{
	new id = g_ShotBy
	g_ShotBy = 0
	if (!id || !g_DuelOn || !pev_valid(wpn) || cs_get_weapon_ammo(wpn) >= g_ClipWas)
		return HAM_IGNORED
	if (g_DuelKind == D_ROULETTE)
		rr_pull(id)
	else
	{
		jlog("s4s_shot %d", id)
		give_turn(id == g_Duel[0] ? 1 : 0)
	}
	return HAM_IGNORED
}

// Russian roulette: one live round in six, at random; the trigger pulled at the other
rr_pull(id)
{
	if (!g_DuelOn || id != g_Duel[g_DuelTurn])
		return
	g_Pulls++
	new other = g_Duel[1 - g_DuelTurn]
	set_deagle_clip(id, 0)
	if (g_Pulls >= g_Chamber)
	{
		say_all("JB_RR_BANG")
		jlog("rr_pull %d n %d live 1", id, g_Pulls)
		force_kill(other, id)
		return
	}
	say_all("JB_RR_CLICK", g_Pulls)
	jlog("rr_pull %d n %d live 0", id, g_Pulls)
	give_turn(1 - g_DuelTurn)
}

// No-scope: no zooming in
public fw_zoom_pre(wpn)
{
	if (!g_DuelOn || g_DuelKind != D_NOSCOPE)
		return HAM_IGNORED
	new id = pev(wpn, pev_owner)
	return id == g_Duel[0] || id == g_Duel[1] ? HAM_SUPERCEDE : HAM_IGNORED
}

// What counts in a duel between the two of them: the duel's own weapon
bool:duel_hit_ok(attacker, inflictor)
{
	if (g_ForceDmg)
		return true
	switch (g_DuelKind)
	{
		case D_KNIFE, D_DEAGLE, D_SCOUT, D_SHOTGUN, D_CUSTOM: return true
		case D_S4S: return inflictor == attacker && get_user_weapon(attacker) == CSW_DEAGLE
		case D_NOSCOPE: return inflictor == attacker && get_user_weapon(attacker) == CSW_SCOUT
		case D_HE:
		{
			if (inflictor == attacker || !pev_valid(inflictor))
				return false
			new cls[16]
			pev(inflictor, pev_classname, cls, charsmax(cls))
			return equal(cls, "grenade") != 0
		}
		case D_TOSS: return g_DuelPhase == 2 && attacker == g_TossWin && inflictor == attacker && get_user_weapon(attacker) == CSW_DEAGLE
	}
	return false
}

end_duel(winner, const how[])
{
	if (!g_DuelOn)
		return
	g_DuelOn = false
	new p = g_Duel[0], g = g_Duel[1]
	ls_happened("jb_on_lr_end", winner, winner == p ? g : (winner == g ? p : 0), DUEL_ID[g_DuelKind])
	jlog("lr_end kind %s winner %s how %s secs %.1f", DUEL_ID[g_DuelKind], winner == p ? "prisoner" : (winner == g ? "guard" : "none"),
		how, get_gametime() - g_DuelStart)
	if (winner)
		say_all("JB_DUEL_WON", winner)
	remove_task(TASK_DUEL)
	for (new i = 0; i < 2; i++)
	{
		new id = g_Duel[i]
		remove_task(TASK_DUEL + id)
		if (g_TossBox[i] && pev_valid(g_TossBox[i]))
			set_pev(g_TossBox[i], pev_nextthink, get_gametime() + 0.1)
		g_TossBox[i] = 0
		if (!is_user_connected(id))
			continue
		lsc_suspend(id, 0)
		set_frozen(id, false)
		if (is_user_bot(id))
		{
			lsbot_clear_enemy(id)
			lsbot_force_knife(id, 0.0)
			lsbot_freeze(id, 0.0)
			lsbot_block_reload(id, 0.0)
			lsbot_unignore(id, 0)
			g_IgnBits[id] = 0
			if (get_user_team(id) == CT_TEAM)
				lsbot_block_pickup(id, 0.0)
		}
	}
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_connected(id) && is_user_bot(id))
			g_IgnBits[id] = -1	// (re-sent at the next tick)
	if (winner == p && is_user_alive(p))
	{
		g_LrOffered = 0
		if (g_LrCount >= get_pcvar_num(g_pLrMax))
			make_rebel(p, "out of last requests")
		else
			set_task(1.0, "task_relr")
	}
}

public task_relr()
{
	check_lr()
}

/* ---- the warden's games ----------------------------------------------------------------------
   Each puts prisoners out: kill on sight, the guards shoot them. People get the call big on the HUD
   and in chat; bots play them with a reaction time and now and then a slip, by who they are. */

bool:is_game(order)
{
	return order == O_RACE || order == O_BOX || (order >= O_SIMON && order <= O_HIDE)
}

bool:game_on()
{
	return g_GameOn != O_NONE
}

game_begin(order)
{
	new Float:now = get_gametime()
	g_GameOn = order
	g_GOut = 0
	g_GStep = 0
	g_GCmdAt = 0.0
	g_GDown = false
	g_GGreen = false
	g_GStart = obeying_count()
	g_GamesToday[order]++
	g_LastGame = order
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		g_GLost[id] = false
		g_GIn[id] = false
		g_HoldDuck[id] = false
		remove_task(TASK_ACT + id)
	}
	switch (order)
	{
		case O_SIMON:
		{
			g_GCmds = urgent() ? random_num(3, 4) : random_num(4, 6)
			g_SimonMan = false
			// (a person calls it himself; says nothing for a while, and it's called for him)
			g_GNext = now + (!g_WardenBot && g_Warden ? 10.0 : 3.5)
			say_all("JB_SIMON_START")
		}
		case O_REDLIGHT:
		{
			// (the first switch, after a moment, is to green)
			g_GNext = now + 3.0
			say_all("JB_RL_START")
		}
		case O_REACT:
		{
			g_GAct = random_num(0, 1) ? A_CROUCH : A_JUMP
			g_GNext = now + random_float(3.5, 7.0)
			say_all("JB_REACT_START")
		}
		case O_HIDE:
			hide_begin(now)
	}
	jlog("game_start %s by %d alive %d streak %d t %.1f", ORDER_ID[order], g_Warden, g_GStart, g_GameStreak[order], now - g_RoundStart)
}

end_game(bool:announce)
{
	if (!game_on())
		return
	new k = g_GameOn
	g_GameOn = O_NONE
	jlog("game_end %s out %d of %d secs %.1f", ORDER_ID[k], g_GOut, g_GStart, get_gametime() - g_OrderAt)
	if (announce)
	{
		if (g_GOut)
			say_all_n("JB_GAME_OVER", g_GOut, fmt("#%s#", ORDER_KEY[k]), g_GOut)
		else
			say_all("JB_GAME_NONE_OUT", fmt("#%s#", ORDER_KEY[k]))
	}
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		g_HoldDuck[id] = false
		g_JumpUntil[id] = 0.0
		remove_task(TASK_ACT + id)
		if (!is_user_alive(id))
			continue
		if (k == O_HIDE && get_user_team(id) == CT_TEAM)
		{
			set_frozen(id, false)
			if (is_user_bot(id))
				lsbot_freeze(id, 0.0)
			else
				screen_fade(id, false)
		}
	}
}

// The round's last couple of minutes with a crowd still in: games put more out and come quicker -
// a round ends in a last request as it does on a server
bool:urgent()
{
	new Float:rt = g_pRoundTime ? get_pcvar_float(g_pRoundTime) * 60.0 : 360.0
	return rt - (get_gametime() - g_RoundStart) < 150.0 && obeying_count() >= 3
}

// How many out before a game stops
game_cap(least)
{
	return max(least, urgent() ? g_GStart / 2 : g_GStart / 3)
}

// Over: a stay, and the warden's next order in a little while
finish_game(Float:now)
{
	new k = g_GameOn
	end_game(true)
	if (k == O_HIDE)
	{
		say_all("JB_HIDE_END")
		new Float:at[3]
		if (g_Warden && is_user_alive(g_Warden))
			pev(g_Warden, pev_origin, at)
		set_order(O_FOLLOW, g_Warden, at)
	}
	else
		set_order(O_STAY, g_Warden, Float:{0.0, 0.0, 0.0})
	g_NextOrderAt = now + random_float(5.0, 9.0)
	// (half the time straight on to the next game; always when time's short)
	if (urgent())
	{
		g_NextOrderAt = now + random_float(3.0, 5.0)
		if (g_PlanStep % 2 == 0)
			g_PlanStep++
	}
	else if (random_num(0, 1))
		g_PlanStep++
}

game_out(id, const why[])
{
	// (never the last one doing as told: he's the round's last request)
	if (g_GLost[id] || !obeying(id) || obeying_count() <= 1)
		return
	g_GLost[id] = true
	g_GOut++
	jlog("game_out %d bot %d game %s why %s", id, is_user_bot(id) != 0, ORDER_ID[g_GameOn], why)
	make_rebel(id, why, true)
}

obeying_count()
{
	new n
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (obeying(id))
			n++
	return n
}

// in the game still: obeying and not out of it
bool:playing(id)
{
	return obeying(id) && !g_GLost[id] && (!g_GameWho || (g_GameWho & (1 << (id & 31))))
}

game_tick(Float:now)
{
	switch (g_GameOn)
	{
		case O_SIMON: simon_tick(now)
		case O_REDLIGHT: redlight_tick(now)
		case O_REACT: react_tick(now)
		case O_HIDE: hide_tick(now)
	}
}

// a big call in the middle of the screen (a JB_ key), each player in their own language
big_call(r, g, b, const key[], any:...)
{
	new tmpl[128], text[128]
	set_hudmessage(r, g, b, -1.0, 0.25, 0, 0.0, 2.5, 0.05, 0.3, -1)
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		if (!ls_lookup(tmpl, charsmax(tmpl), key, p))
			copy(tmpl, charsmax(tmpl), key)
		vformat(text, charsmax(text), tmpl, 5)
		ls_expand(p, text, charsmax(text))
		ShowSyncHudMsg(p, g_HudBig, "%s", text)
	}
}

// -- Simon Says: a command every few seconds, 3 s to do it; with "Simon says" everyone must, without it
// nobody may. Nobody out after all of them: the last one to do the final one is.
simon_tick(Float:now)
{
	if (g_GCmdAt > 0.0)
	{
		new bool:fin = g_GStep >= 100
		if (now < g_GCmdAt + (fin ? 3.5 : 3.0))
			return
		new act = g_GAct, slow, Float:slowAt = -1.0, didn, nDid, nAll
		for (new id = 1; id <= g_MaxPlayers; id++)
		{
			if (!playing(id))
				continue
			new bool:did = simon_did(id, act, g_GSaid)
			if (did)
				nDid++
			nAll++
			if (fin)
			{
				if (!did)
				{
					game_out(id, act == A_STAND ? "last to stand up" : "last to jump")
					continue
				}
				new Float:t = act == A_STAND ? g_StandAt[id] : g_JumpAt[id]
				didn++
				if (t > slowAt)
				{
					slowAt = t
					slow = id
				}
			}
			else if (g_GSaid && !did)
				game_out(id, "didn't do what Simon said")
			else if (!g_GSaid && did)
				game_out(id, "did it without Simon says")
		}
		jlog("simon_eval said %d did %d of %d out %d", g_GSaid, nDid, nAll, g_GOut)
		if (g_SimonMan)
		{
			if (g_GSaid)
				g_GDown = act == A_CROUCH ? true : (act == A_STAND ? false : g_GDown)
			g_GCmdAt = 0.0
			g_GNext = now + 45.0
			if (obeying_count() < 2)
				finish_game(now)
			return
		}
		if (fin)
		{
			if (!g_GOut && slow && didn >= 2)
				game_out(slow, act == A_STAND ? "last to stand up" : "last to jump")
			finish_game(now)
			return
		}
		if (g_GSaid)
			g_GDown = act == A_CROUCH ? true : (act == A_STAND ? false : g_GDown)
		g_GCmdAt = 0.0
		g_GNext = now + random_float(1.5, 3.0)
		new left = obeying_count()
		if (left < 2 || g_GOut >= game_cap(2) || g_GStep >= g_GCmds)
		{
			if (!g_GOut && left >= 2)
				g_GStep = 99
			else
			{
				finish_game(now)
				return
			}
		}
		return
	}
	if (now < g_GNext)
		return
	// (the warden's own game, and nothing from him for a good while: over)
	if (g_SimonMan)
	{
		finish_game(now)
		return
	}
	new tx[24]
	if (g_GStep == 99)
	{
		g_GStep = 100
		g_GSaid = true
		g_GAct = g_GDown ? A_STAND : A_JUMP
		copy(tx, charsmax(tx), g_GDown ? "JB_SIMON_LAST_STAND" : "JB_SIMON_LAST_JUMP")
	}
	else
	{
		g_GStep++
		g_GSaid = random_num(1, 100) <= (g_GStep == 1 ? 80 : 58)
		// (not the same move a third time running)
		new last = g_GAct
		g_GAct = g_GDown ? A_STAND : (random_num(0, 1) ? A_CROUCH : A_JUMP)
		if (!g_GDown && g_GStep > 2 && g_GAct == last && random_num(0, 1))
			g_GAct = last == A_JUMP ? A_CROUCH : A_JUMP
		static const SAID[][] = { "JB_SIMON_CROUCH", "JB_SIMON_STAND", "JB_SIMON_JUMP" }
		static const PLAIN[][] = { "JB_PLAIN_CROUCH", "JB_PLAIN_STAND", "JB_PLAIN_JUMP" }
		copy(tx, charsmax(tx), g_GSaid ? SAID[g_GAct] : PLAIN[g_GAct])
	}
	g_GCmdAt = now
	warden_call(tx)
	static const ACT_ID[][] = { "crouch", "stand", "jump" }
	jlog("simon_cmd %s said %d step %d", ACT_ID[g_GAct], g_GSaid, g_GStep)
	bots_react(g_GAct, g_GSaid, g_GStep >= 100)
}

// Did it, since the command: with "Simon says" crouched / standing at the end; without it, any press
bool:simon_did(id, act, bool:said)
{
	new bool:ducking = (pev(id, pev_flags) & FL_DUCKING) || (pev(id, pev_button) & IN_DUCK)
	switch (act)
	{
		case A_CROUCH: return said ? ducking : g_DuckAt[id] > g_GCmdAt
		case A_STAND: return said ? !ducking : g_StandAt[id] > g_GCmdAt
	}
	return g_JumpAt[id] > g_GCmdAt
}

// Bot prisoners on a call: most do it after a moment (some are slow now and then); a Simon one is
// sometimes missed, a plain one sometimes done anyway - more often by a hothead, less by a cool head
bots_react(act, bool:said, bool:must)
{
	new mood = g_pMood ? get_pcvar_num(g_pMood) : 1
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_bot(id) || !playing(id))
			continue
		new temper = g_NoPeople ? 1 : people_get(id, "temper"), ego = g_NoPeople ? 1 : people_get(id, "ego")
		new Float:r = bot_reaction(id)
		new bool:doit
		if (must)
			doit = true
		else if (said)
			doit = random_float(0.0, 1.0) >= (temper == 2 ? 0.05 : 0.025)
		else
		{
			new Float:fall = temper == 2 ? 0.11 : (temper == 0 ? 0.03 : 0.06)
			if (ego == 2)
				fall += 0.02
			if (mood == 2)
				fall += 0.02
			doit = random_float(0.0, 1.0) < fall
			r *= 0.8
		}
		if (doit)
			bot_act_in(id, act, r)
	}
}

// A bot's reaction: about half a second to a second, a cool head a little slower, now and then slow
Float:bot_reaction(id)
{
	new temper = g_NoPeople ? 1 : people_get(id, "temper")
	new Float:r = random_float(0.35, 1.0) + (temper == 0 ? 0.2 : (temper == 2 ? -0.1 : 0.0))
	if (random_num(1, 100) <= 8)
		r += random_float(0.6, 1.4)
	return r
}

bot_act_in(id, act, Float:secs)
{
	remove_task(TASK_ACT + id)
	new data[1]
	data[0] = act
	set_task(floatmax(secs, 0.05), "task_bot_act", TASK_ACT + id, data, 1)
}

public task_bot_act(const data[], task)
{
	new id = task - TASK_ACT
	if (!is_user_alive(id) || !g_Live)
		return
	bot_act(id, data[0])
}

bot_act(id, act)
{
	switch (act)
	{
		case A_CROUCH: g_HoldDuck[id] = true
		case A_STAND: pose_clear(id)
		case A_JUMP:
		{
			g_HoldDuck[id] = false
			g_JumpUntil[id] = get_gametime() + 0.25
		}
		case A_HOP: g_HopUntil[id] = get_gametime() + 6.0
		case A_SPIN, A_DANCE: pose_start(id, act)
		case A_AWAY, A_LOOK, A_UP, A_DOWN:
		{
			g_Face[id] = act
			face_bot(id)
		}
		case A_LOWER:
		{
			g_Face[id] = A_DOWN
			lsbot_force_knife(id, 5.0)
			face_bot(id)
		}
		case A_FREEZE: lsbot_freeze(id, LSB_FOREVER)
		case A_GO:
		{
			lsbot_freeze(id, 0.0)
			lsbot_go_to(id, g_OrderPos, 100, LSB_FOREVER, 90.0)
		}
		case A_HIDE:
		{
			lsbot_freeze(id, 0.0)
			lsbot_go_to(id, g_HidePos[id], 98, LSB_FOREVER, 60.0)
		}
	}
}

// -- Last to react: "get ready", then the call; the slowest (and anyone who doesn't) is out
react_tick(Float:now)
{
	if (g_GCmdAt == 0.0)
	{
		if (now < g_GNext)
			return
		g_GCmdAt = now
		if (g_GFirst)
			warden_call(g_GAct == A_CROUCH ? "JB_FIRST_CROUCH" : "JB_FIRST_JUMP")
		else
			warden_call(g_GAct == A_CROUCH ? "JB_REACT_CROUCH" : "JB_REACT_JUMP")
		jlog("react_cmd %s", g_GAct == A_CROUCH ? "crouch" : "jump")
		bots_react(g_GAct, true, true)
		return
	}
	if (now < g_GCmdAt + (g_GFirst ? 2.5 : 4.0))
		return
	if (g_GFirst)
	{
		new win, Float:at = 999999.0
		for (new id = 1; id <= g_MaxPlayers; id++)
		{
			new Float:t = g_GAct == A_CROUCH ? g_DuckAt[id] : g_JumpAt[id]
			if (playing(id) && t > g_GCmdAt && t < at)
			{
				at = t
				win = id
			}
		}
		if (win)
			first_won(win)
		finish_game(now)
		return
	}
	new slow, Float:slowAt = -1.0, didn
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!playing(id))
			continue
		new Float:t = g_GAct == A_CROUCH ? g_DuckAt[id] : g_JumpAt[id]
		if (t <= g_GCmdAt)
		{
			game_out(id, "didn't do it")
			continue
		}
		didn++
		if (t > slowAt)
		{
			slowAt = t
			slow = id
		}
	}
	if (!g_GOut && slow && didn >= 2)
	{
		jlog("react_slowest %d secs %.2f", slow, slowAt - g_GCmdAt)
		game_out(slow, g_GAct == A_CROUCH ? "last to crouch" : "last to jump")
	}
	finish_game(now)
}

// -- Red light, green light: walk to the ring on green, still on red (a moment to stop); in the ring is
// safe. Nobody out by the end: the last one in (or the furthest off) is.
redlight_tick(Float:now)
{
	new Float:o[3], Float:v[3]
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!playing(id) || g_GIn[id])
			continue
		pev(id, pev_origin, o)
		if (get_distance_f(o, g_OrderPos) < 150.0)
		{
			g_GIn[id] = true
			g_RaceIn[id] = ++g_RaceN
			if (is_user_bot(id))
			{
				remove_task(TASK_ACT + id)
				lsbot_freeze(id, LSB_FOREVER)
			}
		}
	}
	if (now >= g_GNext)
	{
		g_GGreen = !g_GGreen
		for (new id = 1; id <= g_MaxPlayers; id++)
		{
			if (!is_user_bot(id) || !playing(id) || g_GIn[id])
				continue
			if (g_GGreen)
				bot_act_in(id, A_GO, random_float(0.2, 0.8))
			else
			{
				// (stopping: a quarter to three quarters of a second, a hothead slips more)
				new temper = g_NoPeople ? 1 : people_get(id, "temper")
				new Float:r = random_float(0.25, 0.7) + (temper == 0 ? 0.05 : 0.0)
				if (random_num(1, 100) <= (temper == 2 ? 12 : (temper == 0 ? 4 : 7)))
					r = random_float(0.9, 1.5)
				bot_act_in(id, A_FREEZE, r)
			}
		}
		if (g_GGreen)
		{
			g_GNext = now + random_float(2.5, 5.5)
			big_call(60, 255, 60, "JB_GREEN")
		}
		else
		{
			g_GNext = now + random_float(2.5, 4.5)
			g_GCmdAt = now
			big_call(255, 40, 40, "JB_RED")
		}
		jlog("redlight %s", g_GGreen ? "green" : "red")
	}
	// moving on red, after a moment to stop: still walking half a second later (a bump from someone
	// else isn't walking)
	if (!g_GGreen && g_GCmdAt > 0.0 && now > g_GCmdAt + 0.9)
		for (new id = 1; id <= g_MaxPlayers; id++)
		{
			if (!playing(id) || g_GIn[id])
				continue
			pev(id, pev_velocity, v)
			if (v[0] * v[0] + v[1] * v[1] <= 90.0 * 90.0)
				g_RedMoves[id] = 0
			else if (++g_RedMoves[id] >= 2)
				game_out(id, "moved on red light")
		}
	else
		for (new id = 1; id <= g_MaxPlayers; id++)
			g_RedMoves[id] = 0
	new left, far, lastIn, Float:fd = -1.0
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!playing(id))
			continue
		if (g_GIn[id])
		{
			if (!lastIn || g_RaceIn[id] > g_RaceIn[lastIn])
				lastIn = id
			continue
		}
		left++
		pev(id, pev_origin, o)
		new Float:d = get_distance_f(o, g_OrderPos)
		if (d > fd)
		{
			fd = d
			far = id
		}
	}
	if (!left || now - g_OrderAt > 75.0 || g_GOut >= game_cap(2))
	{
		if (!g_GOut && (far || (lastIn && g_RaceN >= 2)))
			game_out(far ? far : lastIn, "last to the ring")
		finish_game(now)
	}
}

// -- Hide and seek: the guards close their eyes (frozen, a black screen) while the prisoners hide, then
// seek; one a guard sees close enough is found, and out. Over at a third found or when time's up (a hide
// and seek day: when the round is).
hide_begin(Float:now)
{
	new secs = g_HideSpecial ? 60 : 25
	g_HideUntil = now + float(secs)
	g_GStep = 0
	if (g_HideSpecial)
		say_all_n("JB_HNSDAY", secs, secs)
	else
		say_all_n("JB_HIDE_START", secs, secs)
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_alive(id))
			continue
		if (get_user_team(id) == CT_TEAM)
		{
			set_frozen(id, true)
			if (is_user_bot(id))
				lsbot_freeze(id, LSB_FOREVER)
			else
				screen_fade(id, true)
			g_SeekAt[id] = 0.0
		}
		else if (is_user_bot(id) && playing(id) && hide_spot(id, g_HidePos[id]))
			bot_act_in(id, A_HIDE, random_float(0.4, 2.0))
	}
}

hide_tick(Float:now)
{
	if (g_GStep == 0)
	{
		if (now < g_HideUntil)
		{
			for (new id = 1; id <= g_MaxPlayers; id++)
				if (is_user_alive(id) && !is_user_bot(id) && get_user_team(id) == CT_TEAM)
				{
					new left = floatround(g_HideUntil - now)
					client_print(id, print_center, "%L", id, ls_pkey(id, "JB_HIDE_EYES", left), left)
				}
			return
		}
		g_GStep = 1
		g_GNext = now + 35.0
		say_all("JB_HIDE_SEEK")
		big_call(255, 220, 80, "JB_HIDE_SEEK")
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (is_user_alive(id) && get_user_team(id) == CT_TEAM)
			{
				set_frozen(id, false)
				if (is_user_bot(id))
					lsbot_freeze(id, 0.0)
				else
					screen_fade(id, false)
			}
		jlog("hide_seek hiders %d", obeying_count())
		return
	}
	// found: a guard looking their way, close enough, nothing between
	new Float:g[3], Float:p[3], Float:ang[3], Float:fwd[3]
	for (new c = 1; c <= g_MaxPlayers; c++)
	{
		if (!is_user_alive(c) || get_user_team(c) != CT_TEAM)
			continue
		pev(c, pev_origin, g)
		pev(c, pev_view_ofs, p)
		g[2] += p[2]
		pev(c, pev_v_angle, ang)
		angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
		for (new id = 1; id <= g_MaxPlayers; id++)
		{
			if (!playing(id))
				continue
			pev(id, pev_origin, p)
			new Float:to[3]
			for (new k = 0; k < 3; k++)
				to[k] = p[k] - g[k]
			new Float:len = vector_length(to)
			if (len > 800.0 || len < 1.0 || (fwd[0] * to[0] + fwd[1] * to[1] + fwd[2] * to[2]) / len < 0.7)
				continue
			new tr = create_tr2()
			engfunc(EngFunc_TraceLine, g, p, IGNORE_MONSTERS, c, tr)
			new Float:frac
			get_tr2(tr, TR_flFraction, frac)
			free_tr2(tr)
			if (frac < 1.0)
				continue
			jlog("hide_found %d by %d dist %.0f", id, c, len)
			game_out(id, "found")
		}
	}
	if (!g_HideSpecial && (now > g_GNext || g_GOut >= game_cap(1) || !obeying_count()))
		finish_game(now)
}

// Where a bot hides: somewhere the walk from the cells reaches, out of the restricted areas, away from
// the guards and the other hiders; a small nook better. A hothead picks less carefully.
bool:hide_spot(id, Float:out[3])
{
	if (!g_Mesh)
		return false
	new n = botnav_area_count()
	if (n <= 0)
		return false
	new temper = g_NoPeople ? 1 : people_get(id, "temper")
	new Float:noise = temper == 2 ? 1200.0 : (temper == 0 ? 300.0 : 700.0)
	new Float:best = -99999.0, Float:c[3], Float:lo[3], Float:hi[3], Float:gp[3]
	for (new t = 0; t < 70; t++)
	{
		new bool:secret = g_SecretN && t < 4
		if (secret)
			c = g_Secret[random(g_SecretN)]
		else
		{
			new a = random(n)
			new Float:d = botnav_flood_dist(0, a)
			if (d < 300.0 || d > 3000.0)
				continue
			botnav_area(a, c)
			botnav_area_box(a, lo, hi)
			c[2] += 20.0
			if (zone_at(c, 50.0) >= 0)
				continue
		}
		new Float:near = 2000.0
		for (new g = 1; g <= g_MaxPlayers; g++)
			if (is_user_alive(g) && get_user_team(g) == CT_TEAM)
			{
				pev(g, pev_origin, gp)
				near = floatmin(near, get_distance_f(gp, c))
			}
		new Float:score = near + random_float(0.0, noise)
		if (secret)
			score += 400.0
		else if (hi[0] - lo[0] <= 96.0 || hi[1] - lo[1] <= 96.0)
			score += 250.0
		for (new o = 1; o <= g_MaxPlayers; o++)
			if (o != id && is_user_bot(o) && playing(o) && get_distance_f(g_HidePos[o], c) < 250.0)
				score -= 600.0
		if (score > best)
		{
			best = score
			out = c
		}
	}
	return best > -99999.0
}

// A guard bot seeking: from one place to the next, the way a person checks corners
hide_guard(id, Float:now)
{
	if (g_GStep == 0 || now < g_SeekAt[id] || !g_Mesh)
		return
	g_SeekAt[id] = now + random_float(6.0, 10.0)
	new n = botnav_area_count(), Float:c[3]
	for (new t = 0; t < 20 && n > 0; t++)
	{
		new a = random(n)
		new Float:d = botnav_flood_dist(0, a)
		if (d < 200.0 || d > 3000.0)
			continue
		botnav_area(a, c)
		c[2] += 20.0
		lsbot_go_to(id, c, 80, 10.0, 150.0)
		return
	}
}

set_frozen(id, bool:on)
{
	if (!pev_valid(id))
		return
	new f = pev(id, pev_flags)
	set_pev(id, pev_flags, on ? (f | FL_FROZEN) : (f & ~FL_FROZEN))
}

screen_fade(id, bool:dark)
{
	if (!g_MsgFade || !is_user_connected(id) || is_user_bot(id))
		return
	message_begin(MSG_ONE_UNRELIABLE, g_MsgFade, _, id)
	write_short(dark ? (1 << 11) : (1 << 12))
	write_short(dark ? (1 << 12) : 0)
	write_short(dark ? 0x0004 : 0x0000)
	write_byte(0)
	write_byte(0)
	write_byte(0)
	write_byte(255)
	message_end()
}

/* ---- special days, auto-freedays ------------------------------------------------------------ */

// A bot warden, before the cells open, now and then (gm_jb_special_chance, from day 2, at most
// gm_jb_special_max a map)
maybe_special()
{
	if (!get_pcvar_num(g_pSpecial) || g_CellsOpen || g_Freeday || g_Day < 2 || g_Special != SD_NONE)
		return
	new test = get_pcvar_num(g_pTestSpecial)
	if (!test && (g_SpecialN >= get_pcvar_num(g_pSpecialMax) || random_num(1, 100) > get_pcvar_num(g_pSpecialChance)))
		return
	new kind = test == SD_WAR || test == SD_HNS ? test : (g_SpotN >= 8 && g_Mesh && random_num(0, 1) ? SD_HNS : SD_WAR)
	start_special(kind)
}

start_special(kind)
{
	g_Special = kind
	g_SpecialN++
	jlog("special %s day %d n %d", SPECIAL_ID[kind], g_Day, g_SpecialN)
	open_cells(g_Warden, OPEN_MENU)
	if (kind == SD_WAR)
	{
		say_all("JB_WARDAY")
		big_call(255, 40, 40, "JB_WARDAY_BIG")
		g_Order = O_NONE
		g_OrderSerial++
		// (the guards get a few seconds to fall back - the place furthest from the cells - before the
		// prisoners are armed)
		new Float:far = -1.0
		g_WarAt = g_CellAt
		for (new s = 0; s < g_SpotN; s++)
		{
			new Float:d = get_distance_f(g_Spot[s], g_CellAt)
			if (d > far)
			{
				far = d
				g_WarAt = g_Spot[s]
			}
		}
		for (new g = 1; g <= g_MaxPlayers; g++)
			if (is_user_alive(g) && is_user_bot(g) && get_user_team(g) == CT_TEAM)
				lsbot_go_to(g, g_WarAt, 95, 25.0, 300.0)
		set_task(12.0, "task_warday_arm", TASK_DOORS + 1)
	}
	else
	{
		g_HideSpecial = true
		set_order(O_HIDE, g_Warden, Float:{0.0, 0.0, 0.0})
	}
}

public task_warday_arm()
{
	if (!g_Live || g_Special != SD_WAR)
		return
	static const PISTOL[][] = { "weapon_glock18", "weapon_usp", "weapon_p228", "weapon_fiveseven" }
	static const PISTOL_CSW[] = { CSW_GLOCK18, CSW_USP, CSW_P228, CSW_FIVESEVEN }
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_alive(id) || get_user_team(id) != T_TEAM)
			continue
		new k = random(sizeof PISTOL)
		g_Giving[id] = true
		give_item(id, PISTOL[k])
		cs_set_user_bpammo(id, PISTOL_CSW[k], 60)
		g_Giving[id] = false
		// (no plan of its own today: it fights)
		g_Plan[id] = P_NONE
		if (is_user_bot(id))
			lsbot_block_pickup(id, 0.0)
		make_rebel(id, "warday", true, true)
	}
	jlog("warday_armed")
}

// (every tick) No warden took over in time, or no orders since the cells opened: a freeday
freeday_checks(Float:now)
{
	if (g_TakeoverUntil > 0.0 && now > g_TakeoverUntil)
	{
		g_TakeoverUntil = 0.0
		if (!g_Warden || !is_user_alive(g_Warden))
		{
			say_all("JB_FD_NO_WARDEN")
			auto_freeday("warden_dead")
		}
	}
	new Float:dl = get_pcvar_float(g_pDeadline)
	if (dl > 0.0 && get_pcvar_num(g_pAutoFd) && g_CellsOpen && !g_Freeday && g_Special == SD_NONE && !g_DuelOn
		&& g_LastOrderAt < g_OpenAt && now - g_OpenAt >= dl)
	{
		say_all_n("JB_FD_NO_ORDERS", floatround(dl), floatround(dl))
		auto_freeday("no_orders")
	}
}

/* ---- restricted areas, vents ---------------------------------------------------------------- */

// (every tick) An obeying prisoner in the armory or the control room: a warning (and a bot steps
// out), then KOS if still there after 5 s; a second time this round, KOS after a moment
zone_check(Float:now)
{
	if (!get_pcvar_num(g_pRestricted) || !g_ZoneN || g_Special == SD_WAR)
		return
	new Float:o[3]
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!obeying(id))
			continue
		pev(id, pev_origin, o)
		new z = zone_at(o)
		if (z < 0)
		{
			g_ZoneIn[id] = 0.0
			continue
		}
		if (g_ZoneIn[id] == 0.0)
		{
			g_ZoneIn[id] = now
			// (the first time a warning and 5 s to get out; after that, a moment)
			g_ZoneGrace[id] = get_pcvar_num(g_pWarn) && !g_ZoneWarned[id] ? 5.0 : 3.0
			if (g_ZoneGrace[id] > 2.0)
			{
				g_ZoneWarned[id] = true
				new bool:armory = g_ZoneKind[z] == Z_ARMORY
				say_all(armory ? "JB_ZONE_WARN_ARMORY" : "JB_ZONE_WARN_CONTROL", id)
				set_hudmessage(255, 160, 40, -1.0, 0.35, 0, 0.0, 4.0, 0.1, 0.5, -1)
				if (!is_user_bot(id))
					ShowSyncHudMsg(id, g_HudBig, "%L", id, "JB_ZONE_HUD", fmt("%L", id, armory ? "JB_ZONE_ARMORY" : "JB_ZONE_CONTROL"))
				jlog("zone_warn %d bot %d zone %s order %s", id, is_user_bot(id) != 0, ZONE_ID[g_ZoneKind[z]], ORDER_ID[g_Order])
				// (a bot steps out, and stays there if it was told to stay)
				if (is_user_bot(id))
				{
					new Float:dx = o[0] - g_Zone[z][0], Float:dy = o[1] - g_Zone[z][1], Float:len = floatsqroot(dx * dx + dy * dy)
					new Float:out[3]
					out = o
					if (len > 1.0)
					{
						out[0] = g_Zone[z][0] + dx / len * (g_ZoneR[z] + 90.0)
						out[1] = g_Zone[z][1] + dy / len * (g_ZoneR[z] + 90.0)
					}
					// (off the floor: the nearest of the orders' spots)
					if (g_Mesh && botnav_area_at(out) < 0)
					{
						new Float:bd = 999999.0
						for (new sp = 0; sp < g_SpotN; sp++)
							if (get_distance_f(o, g_Spot[sp]) < bd)
							{
								bd = get_distance_f(o, g_Spot[sp])
								out = g_Spot[sp]
							}
					}
					lsbot_freeze(id, 0.0)
					lsbot_go_to(id, out, 98, 6.0, 60.0)
					g_StayAt[id] = out
					g_SentAt[id] = now + 4.0
				}
			}
			continue
		}
		if (now - g_ZoneIn[id] >= g_ZoneGrace[id])
		{
			make_rebel(id, g_ZoneKind[z] == Z_ARMORY ? "went into the armory" : "went into the control room")
		}
	}
}

// A prisoner bot doing as told doesn't break things (the brain knifes what's in its way, a person
// wouldn't with KOS on it); one on a plan of its own does
public fw_break_pre(ent, inflictor, attacker, Float:damage, bits)
{
	if (!g_Live || !get_pcvar_num(g_pOn) || !get_pcvar_num(g_pRestricted) || attacker < 1 || attacker > g_MaxPlayers
		|| !is_user_alive(attacker) || !is_user_bot(attacker) || get_user_team(attacker) != T_TEAM || g_Rebel[attacker])
		return HAM_IGNORED
	if (g_PlanSince[attacker] > 0.0 || in_list(ent, g_CellDoor, g_CellDoorN))
		return HAM_IGNORED
	return HAM_SUPERCEDE
}

// Breaking a vent (any breakable but the cells) is KOS
public fw_break_post(ent, inflictor, attacker, Float:damage, bits)
{
	if (!g_Live || !get_pcvar_num(g_pOn) || !get_pcvar_num(g_pRestricted) || attacker < 1 || attacker > g_MaxPlayers
		|| !is_user_alive(attacker) || get_user_team(attacker) != T_TEAM || g_Rebel[attacker] || !pev_valid(ent))
		return
	if (in_list(ent, g_CellDoor, g_CellDoorN))
		return
	new Float:hp
	pev(ent, pev_health, hp)
	if (pev(ent, pev_solid) != SOLID_NOT && hp > 0.0)
		return
	jlog("vent_kos %d ent %d", attacker, ent)
	make_rebel(attacker, "broke a vent")
}

/* ---- the tick: rules, bots -------------------------------------------------------------- */

public task_tick()
{
	new wuid = g_Live && g_Warden && is_user_connected(g_Warden) ? get_user_userid(g_Warden) : 0
	if (get_pcvar_num(g_pWardenUid) != wuid)
		set_pcvar_num(g_pWardenUid, wuid)
	if (!get_pcvar_num(g_pOn) || !g_Live)
		return
	new Float:now = get_gametime()
	// cells: by themselves after a while
	new Float:auto = get_pcvar_float(g_pAutoOpen)
	if (!g_CellsOpen && auto > 0.0 && now - g_RoundStart >= auto)
		open_cells(0, OPEN_AUTO)
	// (a freeday: the warden opens them, or they open soon by themselves)
	if (g_Freeday && !g_CellsOpen && now - g_RoundStart >= 25.0)
		open_cells(0, OPEN_FREEDAY)
	// a duel: its turns, its ammo, its clock
	if (g_DuelOn)
		duel_tick(now)
	freeday_checks(now)
	zone_check(now)
	game_tick(now)
	gates_opened()
	spoken_tick(now)
	if (floatround(now * 2.0) % 4 == 0)
	{
		balance_dead()
		block_gates()
		press_doors()
	}
	check_orders(now)
	log_guards(now)
	// (a warden in a last request plays the duel, nothing else)
	if (g_Warden && is_user_alive(g_Warden) && g_WardenBot && !(g_DuelOn && g_Warden == g_Duel[1]))
		warden_bot(now)
	// the order's ring
	if ((g_Order == O_GOTO || g_Order == O_RACE || g_Order == O_REDLIGHT) && floatround(now * 2.0) % 4 == 0)
		ring(g_OrderPos)
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_alive(id) || !is_user_bot(id))
			continue
		if (g_DuelOn && (id == g_Duel[0] || id == g_Duel[1]))
			continue
		new team = get_user_team(id)
		if (team == T_TEAM)
			prisoner_bot(id, now)
		else if (team == CT_TEAM && id != g_Warden)
			guard_bot(id, now)
		else if (team == CT_TEAM)
			hunt_rebels(id)
	}
}

// Who didn't do as told (people and bots alike)
check_orders(Float:now)
{
	new Float:o[3], Float:w[3]
	if (g_Warden && is_user_alive(g_Warden))
		pev(g_Warden, pev_origin, w)
	new alive
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (obeying(id))
			alive++
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!obeying(id))
			continue
		pev(id, pev_origin, o)
		new bool:out, ord = eff(id), Float:to[3]
		new Float:since = now - (g_Own[id] >= 0 ? g_OwnAt[id] : g_OrderAt)
		eff_pos(id, to)
		switch (ord)
		{
			case O_CELLS:
			{
				// (out of its cell: well away from where it spawned)
				if (!g_CellsOpen && g_SpawnAt[id][0] != 0.0)
					out = get_distance_f(o, g_SpawnAt[id]) > 500.0
			}
			case O_STAY, O_SIMON, O_REACT:
			{
				if (since > 4.0)
				{
					if (g_StayAt[id][0] == 0.0 && g_StayAt[id][1] == 0.0)
						g_StayAt[id] = o
					out = get_distance_f(o, g_StayAt[id]) > 240.0
				}
				else
					g_StayAt[id] = o
			}
			case O_FOLLOW:
				out = since > g_FollowGrace && g_Warden && is_user_alive(g_Warden)
					&& get_distance_f(o, w) > 1000.0 && (!g_OrderByBot || get_distance_f(o, to) > 600.0)
					&& !on_the_way(id, o, g_OrderByBot ? to : w, now)
			case O_GOTO, O_LINEUP:
				out = since > 30.0 && get_distance_f(o, to) > 450.0 && !(g_ToCells && g_SpawnAt[id][0] != 0.0 && get_distance_f(o, g_SpawnAt[id]) < 450.0)
					&& !on_the_way(id, o, to, now)
			case O_RACE:
			{
				if (!g_RaceIn[id] && get_distance_f(o, g_OrderPos) < 160.0)
				{
					g_RaceIn[id] = ++g_RaceN
				}
			}
		}
		// (shut in: they can't)
		if (!g_CellsOpen && (ord == O_FOLLOW || ord == O_GOTO || ord == O_LINEUP))
			out = false
		if (!out)
		{
			g_OutSince[id] = 0.0
			continue
		}
		if (g_OutSince[id] == 0.0)
			g_OutSince[id] = now
		// (a moment's grace: people step off and back)
		if (now - g_OutSince[id] >= (ord == O_CELLS ? 2.0 : 6.0))
		{
			static const WHY[O_KINDS][] = { "", "left the cells", "", "moved off", "didn't follow", "didn't go", "", "",
				"moved off", "", "moved off", "", "didn't go" }
			// (a warning first: once an order; then it's KOS)
			if (get_pcvar_num(g_pWarn) && g_WarnSerial[id] != eff_ser(id))
			{
				warn(id, WHY[ord])
				g_OutSince[id] = now
				pev(id, pev_origin, g_StayAt[id])
				g_WayAt[id] = 0.0
				g_WayWas[id] = 0.0
			}
			else
				make_rebel(id, WHY[ord])
		}
	}
	// the race: the last one in loses (when the time's up, the one furthest from the ring)
	if (g_Order == O_RACE && g_GameWho)
	{
		alive = 0
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (playing(id))
				alive++
	}
	if (g_Order == O_RACE && g_GFirst && (g_RaceN || now > g_RaceEnd))
	{
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (obeying(id) && g_RaceIn[id] == 1)
				first_won(id)
		finish_game(now)
	}
	else if (g_Order == O_RACE && alive >= 2 && (g_RaceN >= alive - 1 || now > g_RaceEnd))
	{
		new losers, last, Float:far = -1.0
		for (new id = 1; id <= g_MaxPlayers; id++)
			if (playing(id) && !g_RaceIn[id])
			{
				pev(id, pev_origin, o)
				new Float:d = get_distance_f(o, g_OrderPos)
				if (d > far)
				{
					far = d
					last = id
				}
			}
		if (last)
		{
			game_out(last, "lost the race")
			losers++
		}
		jlog("race_end in %d losers %d secs %.1f", g_RaceN, losers, now - g_OrderAt)
		finish_game(now)
	}
	if (g_Order == O_BOX && (alive <= g_BoxLeft || now > g_BoxEnd))
	{
		jlog("box_end alive %d secs %.1f", alive, now - g_OrderAt)
		finish_game(now)
	}
}

// A warning: what they did wrong, to everyone and big on their screen; a bot does as told again
warn(id, const why[])
{
	g_WarnSerial[id] = eff_ser(id)
	say_all("JB_WARN", id, why_key(why))
	set_hudmessage(255, 160, 40, -1.0, 0.35, 0, 0.0, 4.0, 0.1, 0.5, -1)
	if (!is_user_bot(id))
	{
		new w[160]
		copy(w, charsmax(w), why_key(why))
		ls_expand(id, w, charsmax(w))
		ShowSyncHudMsg(id, g_HudBig, "%L", id, "JB_WARN_HUD", w)
	}
	jlog("warn %d bot %d why %s order %s", id, is_user_bot(id) != 0, why, ORDER_ID[g_Order])
	if (is_user_bot(id))
		g_Sent[id] = 0
}

// Still coming: closer by 80 units than six seconds ago (a long walk isn't disobeying)
bool:on_the_way(id, const Float:o[3], const Float:to[3], Float:now)
{
	new Float:d = get_distance_f(o, to)
	if (now - g_WayAt[id] >= 6.0)
	{
		g_WayWas[id] = g_WayNow[id]
		g_WayNow[id] = d
		g_WayAt[id] = now
	}
	return g_WayWas[id] > 0.0 && g_WayWas[id] - d > 80.0
}

// The bot warden: the cell button, then orders in turn
warden_bot(Float:now)
{
	new w = g_Warden
	hunt_rebels(w)
	if (!g_CellsOpen)
	{
		if (!g_CellBtnN)
			return
		new b = g_CellBtn[0], Float:at[3], Float:o[3]
		ent_center(b, at)
		pev(w, pev_origin, o)
		if (g_PressSince == 0.0)
			g_PressSince = now
		new Float:hp
		pev(b, pev_health, hp)
		if (hp > 0.0)
		{
			// (a button that's shot: from where it can see it)
			if (get_distance_f(o, at) < 500.0)
			{
				lsbot_look_at(w, at, 1.0)
				if (now - g_PressSince > 2.0)
					lsbot_force_fire(w, 0.5)
			}
			else
				lsbot_go_to(w, at, 98, 5.0, 300.0)
		}
		else if (g_PressOk)
		{
			// (to where it's pressed from, then a look at it and a press)
			new Float:eye[3]
			eye = o
			eye[2] += 17.0
			if (get_distance_f(eye, at) < 100.0 || (get_distance_f(o, g_PressAt) < 40.0 && get_distance_f(eye, at) < 130.0))
			{
				lsbot_look_at(w, at, 1.0)
				if (now - g_PressNear > 0.8 && g_PressNear > 0.0)
				{
					dllfunc(DLLFunc_Use, b, w)
					jlog("warden_pressed %d after %.1f", w, now - g_PressSince)
					// (the doors may answer through a manager, later and from it: the warden's press)
					cells_opened(OPEN_BOT, w)
				}
				else if (g_PressNear == 0.0)
					g_PressNear = now
			}
			else
			{
				g_PressNear = 0.0
				if (floatround(now * 2.0) % 4 == 0)
					lsbot_go_to(w, g_PressAt, 98, 4.0, 24.0)
			}
		}
		else if (floatround(now * 2.0) % 4 == 0)
			server_cmd("ls_mode goal %d use %.0f %.0f %.0f %d 98 4 64", w, at[0], at[1], at[2], b)
		// (can't get to it: the control room does it - sooner when no floor the guards walk on
		// reaches it, a button up a ladder the bots' nav doesn't have)
		if (now - g_PressSince > (g_PressOk || hp > 0.0 ? 40.0 : 20.0))
			open_cells(w, OPEN_MENU)
		return
	}
	// hide and seek: eyes shut with the guards, then seeking with them
	if (g_Order == O_HIDE && game_on())
	{
		hide_guard(w, now)
		return
	}
	if (g_Special == SD_WAR)
	{
		if (floatround(now * 2.0) % 10 == 0)
			lsbot_go_to(w, g_WarAt, 85, 8.0, 350.0)
		return
	}
	if (g_Freeday || g_DuelOn)
	{
		// (watches the yard)
		if (floatround(now * 2.0) % 10 == 0 && g_SpotN)
			lsbot_go_to(w, g_Spot[random(g_SpotN)], 60, 10.0, 300.0)
		return
	}
	new alive
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (obeying(id))
			alive++
	// the warden goes along with the order
	if (g_Order == O_FOLLOW && floatround(now * 2.0) % 6 == 0)
		lsbot_go_to(w, g_OrderPos, 95, 6.0, 120.0)
	else if ((g_Order == O_GOTO || g_Order == O_RACE) && floatround(now * 2.0) % 6 == 0)
		lsbot_go_to(w, g_OrderPos, 80, 6.0, 400.0)
	else if (g_Order == O_REDLIGHT && floatround(now * 2.0) % 6 == 0)
	{
		// (at the finish, facing them)
		lsbot_go_to(w, g_OrderPos, 90, 6.0, 120.0)
		new Float:mid[3], Float:sp
		if (obeying_middle(mid, sp))
			lsbot_look_at(w, mid, 3.0)
	}
	else if ((g_Order == O_SIMON || g_Order == O_REACT || g_Order == O_STAY) && floatround(now * 2.0) % 6 == 0)
	{
		// (in front of them, where they can all see him)
		new Float:mid[3], Float:sp, Float:o[3]
		if (obeying_middle(mid, sp))
		{
			pev(w, pev_origin, o)
			new Float:dx = o[0] - mid[0], Float:dy = o[1] - mid[1], Float:len = floatsqroot(dx * dx + dy * dy)
			if (len > 1.0 && (len > sp + 500.0 || len < sp + 120.0))
			{
				new Float:to[3]
				to = mid
				to[0] += dx / len * (sp + 250.0)
				to[1] += dy / len * (sp + 250.0)
				if (!g_Mesh || botnav_area_at(to) >= 0)
					lsbot_go_to(w, to, 85, 5.0, 100.0)
			}
			lsbot_look_at(w, mid, 3.0)
		}
	}
	if (now < g_NextOrderAt || game_on() || !alive)
		return
	new Float:spot[3]
	pick_spot(spot)
	if (get_pcvar_num(g_pGames))
	{
		warden_next(w, now, alive, spot)
		if (!g_NoChat && random_num(0, 3) == 0)
			botchat_say_now(w, "jb_order", 0, false)
		return
	}
	new step = g_PlanStep++ % 6
	switch (step)
	{
		case 0:
		{
			// follow me to the yard
			set_order(O_FOLLOW, w, spot)
			g_NextOrderAt = now + random_float(25.0, 35.0)
		}
		case 1, 3:
		{
			set_order(O_STAY, w, Float:{0.0, 0.0, 0.0})
			server_cmd("ls_mode goal_clear %d", w)
			g_NextOrderAt = now + random_float(12.0, 20.0)
		}
		case 2, 4:
		{
			// a game, when there are enough of them
			new r = random_num(1, 100)
			if (alive >= 3 && r <= 45)
				set_order(O_RACE, w, spot)
			else if (alive >= 3 && r <= 70)
				set_order(O_BOX, w, Float:{0.0, 0.0, 0.0})
			else
				set_order(O_GOTO, w, spot)
			g_NextOrderAt = now + random_float(30.0, 40.0)
		}
		default:
		{
			set_order(O_GOTO, w, spot)
			g_NextOrderAt = now + random_float(25.0, 35.0)
		}
	}
	if (!g_NoChat && random_num(0, 3) == 0)
		botchat_say_now(w, "jb_order", 0, false)
}

// The bot warden's next order with the games on: out to the yard first, then games, with a stay or
// a go-to between them
warden_next(w, Float:now, alive, Float:spot[3])
{
	new step = g_PlanStep++
	if (step == 0)
	{
		set_order(O_FOLLOW, w, spot)
		g_NextOrderAt = now + random_float(25.0, 35.0)
		return
	}
	if (step % 2 == 0 && (urgent() || g_WantGame))
		step = g_PlanStep++
	if (step % 2 == 1)
	{
		new k = g_WantGame && alive >= 2 ? g_WantGame : pick_game(w, alive)
		g_WantGame = 0
		if (k == O_REDLIGHT && !pick_far_spot(spot))
			k = O_REACT
		if (k == O_RACE || k == O_REDLIGHT)
			set_order(k, w, spot)
		else if (k)
			set_order(k, w, Float:{0.0, 0.0, 0.0})
		else
			set_order(O_GOTO, w, spot)
		// (a game ends itself; this is in case it doesn't)
		g_NextOrderAt = now + (k ? 90.0 : random_float(20.0, 30.0))
		return
	}
	if (random_num(1, 100) <= 20)
	{
		set_order(O_GOTO, w, spot)
		g_NextOrderAt = now + random_float(18.0, 26.0)
	}
	else
	{
		set_order(O_STAY, w, Float:{0.0, 0.0, 0.0})
		server_cmd("ls_mode goal_clear %d", w)
		g_NextOrderAt = now + random_float(6.0, 10.0)
	}
}

// Which game, for this map and these prisoners: Simon Says and last to react anywhere, a race and red
// light where there's a walk, boxing with a crowd, hide and seek on a big map with places to hide.
// None more than gm_jb_game_streak rounds in a row, and not the last one again if there's another.
pick_game(w, alive)
{
	new test = get_pcvar_num(g_pTestGame)
	if (test >= O_RACE && test < O_KINDS)
		return test
	new wt[O_KINDS], Float:far[3]
	wt[O_RACE] = alive >= 3 && g_SpotN >= 2 ? 16 : 0
	wt[O_BOX] = alive >= 3 ? (alive >= 6 ? 12 : 8) : 0
	wt[O_SIMON] = alive >= 2 ? 24 : 0
	wt[O_REDLIGHT] = alive >= 2 && pick_far_spot(far) ? 16 : 0
	wt[O_REACT] = alive >= 2 ? 16 : 0
	wt[O_HIDE] = alive >= 3 && g_SpotN >= 8 && g_Mesh ? 6 + min(12, g_SpotN / 3) + 3 * g_SecretN : 0
	if (!g_NoPeople && w)
	{
		new ego = people_get(w, "ego"), temper = people_get(w, "temper")
		if (ego == 2)
			wt[O_SIMON] += 8
		if (temper == 2)
		{
			wt[O_BOX] += wt[O_BOX] ? 8 : 0
			wt[O_HIDE] = max(0, wt[O_HIDE] - 4)
		}
		else if (temper == 0)
			wt[O_SIMON] += 4
	}
	// (few left, or time short: the games that surely put one out)
	if (alive <= 4 || urgent())
	{
		wt[O_REACT] *= 2
		wt[O_RACE] = wt[O_RACE] * 3 / 2
		wt[O_SIMON] /= 2
		wt[O_HIDE] /= 3
	}
	new most = get_pcvar_num(g_pStreak), others, total
	for (new k = O_RACE; k < O_KINDS; k++)
	{
		if (k > O_BOX && k < O_SIMON)
			continue
		if (most > 0 && g_GameStreak[k] >= most)
			wt[k] = 0
		if (wt[k] && k != g_LastGame)
			others++
	}
	if (others && g_LastGame >= O_RACE)
		wt[g_LastGame] = 0
	for (new k = O_RACE; k < O_KINDS; k++)
		total += wt[k]
	if (!total)
		return O_NONE
	new r = random_num(1, total)
	for (new k = O_RACE; k < O_KINDS; k++)
	{
		r -= wt[k]
		if (r <= 0)
			return k
	}
	return O_NONE
}

// A spot for red light, green light: a walk of 600-1600 units from where the prisoners are
bool:pick_far_spot(Float:out[3])
{
	new Float:mid[3], Float:sp
	if (!obeying_middle(mid, sp) || !g_SpotN)
		return false
	new Float:best = -1.0
	for (new s = 0; s < g_SpotN; s++)
	{
		new Float:d = get_distance_f(mid, g_Spot[s])
		if (d < 600.0 || d > 1600.0 || floatabs(g_Spot[s][2] - mid[2]) > 120.0)
			continue
		d += random_float(0.0, 400.0)
		if (d > best)
		{
			best = d
			out = g_Spot[s]
		}
	}
	return best > 0.0
}

pick_spot(Float:out[3])
{
	if (g_SpotN)
	{
		// (somewhere other than the last one)
		for (new tries = 0; tries < 4; tries++)
		{
			out = g_Spot[random(g_SpotN)]
			if (get_distance_f(out, g_OrderPos) > 400.0)
				return
		}
		return
	}
	if (g_Warden)
		pev(g_Warden, pev_origin, out)
}

// guards (and the warden): rebels alive are hunted, the rest left alone
hunt_rebels(g, Float:reach = 0.0)
{
	new want = g_Hunt[g]
	if (!want || !is_user_alive(want) || !g_Rebel[want] || spared(want) || (g_KillWho && g_KillWho != want && is_user_alive(g_KillWho) && g_Rebel[g_KillWho]))
	{
		want = 0
		new Float:o[3], Float:p[3], Float:bd = 999999.0
		pev(g, pev_origin, o)
		for (new id = 1; id <= g_MaxPlayers; id++)
		{
			if (!is_user_alive(id) || !g_Rebel[id] || get_user_team(id) != T_TEAM || spared(id))
				continue
			pev(id, pev_origin, p)
			new Float:d = get_distance_f(o, p)
			if (id == g_KillWho)
				d *= 0.05
			// (a posted guard: a far rebel is someone else's, unless nobody's after it or it's armed)
			if (reach > 0.0 && d > reach && !has_gun(id) && hunted_by_other(id, g))
				continue
			// (an armed one first: as if it were half as far)
			if (has_gun(id))
				d *= 0.5
			if (d < bd)
			{
				bd = d
				want = id
			}
		}
	}
	// who it leaves alone: every prisoner who isn't a rebel
	new bits
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id) && get_user_team(id) == T_TEAM && (!g_Rebel[id] || spared(id)))
			bits |= 1 << (id & 31)
	sync_ignores(g, bits)
	if (want != g_Hunt[g])
	{
		g_Hunt[g] = want
		if (want)
			lsbot_set_enemy(g, want, LSB_FOREVER, LSB_ENEMY_HUNT)
		else
			lsbot_clear_enemy(g)
	}
	return want
}

bool:hunted_by_other(rebel, g)
{
	for (new o = 1; o <= g_MaxPlayers; o++)
		if (o != g && is_user_alive(o) && get_user_team(o) == CT_TEAM && g_Hunt[o] == rebel)
			return true
	return false
}

sync_ignores(bot, bits)
{
	if (g_IgnBits[bot] == bits)
		return
	new old = g_IgnBits[bot]
	if (old == -1)
	{
		lsbot_unignore(bot, 0)
		old = 0
	}
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		new bit = 1 << (id & 31)
		if ((bits & bit) && !(old & bit))
			lsbot_ignore(bot, id, LSB_FOREVER)
		else if (!(bits & bit) && (old & bit))
			lsbot_unignore(bot, id)
	}
	g_IgnBits[bot] = bits
}

guard_bot(id, Float:now)
{
	new bool:posts = get_pcvar_num(g_pPosts) != 0 && g_PostN > 0
	if (hunt_rebels(id, posts ? guard_reach(id) : 0.0))
		return
	if (g_DuelOn)
		return
	// hide and seek: eyes shut, then seeking
	if (g_Order == O_HIDE && game_on())
	{
		hide_guard(id, now)
		return
	}
	// warday: they hold the place they fell back to
	if (g_Special == SD_WAR)
	{
		if (now - g_SentAt[id] > 5.0)
		{
			g_SentAt[id] = now
			lsbot_go_to(id, g_WarAt, 80, 8.0, 350.0)
		}
		return
	}
	// a person's order ("cover the cells", "follow me")
	if (guard_told(id, now))
		return
	// (a few seconds apart: guards don't all move as one; an escort keeps up a little closer)
	if (now - g_SentAt[id] < (g_GuardPost[id] < 0 && get_pcvar_num(g_pEscort) ? random_float(2.0, 3.5) : random_float(3.0, 6.0)))
		return
	g_SentAt[id] = now
	if (posts || get_pcvar_num(g_pEscort))
	{
		guard_post(id, now)
		return
	}
	new Float:to[3]
	if (!g_CellsOpen)
		to = g_DoorAt
	else if (g_Warden && is_user_alive(g_Warden) && !g_Freeday)
		pev(g_Warden, pev_origin, to)
	else if (!prisoners_middle(to))
		return
	// (around it, not on it)
	to[0] += random_float(-250.0, 250.0)
	to[1] += random_float(-250.0, 250.0)
	lsbot_go_to(id, to, 70, 8.0, 260.0)
	// an eye on a prisoner now and then
	if (random_num(0, 2) == 0)
	{
		new p = random_prisoner()
		if (p)
			lsbot_look_at_entity(id, p, 2.0)
	}
}

// How far a posted guard goes after a rebel: one at an armory or a choke point stays unless the rebel
// is close or nobody else is after it (0: any distance)
Float:guard_reach(id)
{
	new k = g_GuardPost[id]
	return k >= 0 && k < g_PostN && g_PostKind[k] != POST_DOORS ? 1400.0 : 0.0
}

// The guards' posts: the first watches the prisoners from a little way off (not at the warden's
// side), the next takes the armory, then a choke point, the cell doors; before the cells open the
// watcher waits by the doors. Each moves to another post now and then, as people on guard do.
guard_post(id, Float:now)
{
	new rank, n
	for (new g = 1; g <= g_MaxPlayers; g++)
		if (is_user_alive(g) && get_user_team(g) == CT_TEAM && g != g_Warden)
		{
			if (g < id)
				rank++
			n++
		}
	if (get_pcvar_num(g_pEscort))
	{
		guard_escort(id, now, rank, n)
		return
	}
	if (now > g_PostUntil[id] || (g_GuardPost[id] >= g_PostN))
	{
		new want = -1
		if (rank > 0)
		{
			// (armories first, then choke points, then the doors: by rank, a random one of the kind)
			static const ORDER[] = { POST_ARMORY, POST_CHOKE, POST_DOORS }
			for (new step = 0; step < 3 && want < 0; step++)
			{
				new kind = ORDER[(rank - 1 + step) % 3], list[16], ln
				for (new i = 0; i < g_PostN; i++)
					if (g_PostKind[i] == kind)
						list[ln++] = i
				if (ln)
					want = list[random(ln)]
			}
		}
		// (now and then the watcher takes a post, and a posted guard comes to watch)
		if (random_num(1, 100) <= 20)
			want = want < 0 && g_PostN ? random(g_PostN) : -1
		if (want != g_GuardPost[id])
			jlog("post %d %s rank %d", id, want < 0 ? "watch" : POST_ID[g_PostKind[want]], rank)
		g_GuardPost[id] = want
		g_PostUntil[id] = now + random_float(70.0, 150.0)
	}
	new Float:to[3], Float:look[3]
	new k = g_GuardPost[id]
	new bool:havePrisoners = prisoners_middle(look)
	if (step_back(id))
		return
	if (k < 0)
	{
		if (!g_CellsOpen && g_PostN && g_PostKind[0] == POST_DOORS)
			to = g_Post[0]
		else if (!watch_spot(id, to))
			return
		lsbot_go_to(id, to, 70, 8.0, 180.0)
	}
	else
	{
		to = g_Post[k]
		lsbot_go_to(id, to, 70, 8.0, 140.0)
	}
	// an eye on the prisoners (or one of them) now and then
	if (random_num(0, 2) == 0)
	{
		new p = random_prisoner()
		if (p && k < 0)
			lsbot_look_at_entity(id, p, 2.0)
		else if (havePrisoners)
			lsbot_look_at(id, look, 2.0)
	}
}

// A prisoner walking up to a guard: an eye on him and a step back, as a guard on his own does (a
// knife in the back is how a lone guard dies)
bool:step_back(id)
{
	new Float:me[3], Float:pp[3], close, Float:cd = 220.0
	pev(id, pev_origin, me)
	for (new p = 1; p <= g_MaxPlayers; p++)
		if (is_user_alive(p) && get_user_team(p) == T_TEAM && !(g_Order == O_BOX && !g_Rebel[p]))
		{
			pev(p, pev_origin, pp)
			new Float:d = get_distance_f(me, pp)
			if (d < cd && floatabs(pp[2] - me[2]) < 80.0)
			{
				cd = d
				close = p
			}
		}
	if (close)
	{
		pev(close, pev_origin, pp)
		lsbot_look_at_entity(id, close, 2.5)
		new Float:away[3], Float:dx = me[0] - pp[0], Float:dy = me[1] - pp[1], Float:len = floatsqroot(dx * dx + dy * dy)
		if (len > 1.0)
		{
			away = me
			away[0] += dx / len * 200.0
			away[1] += dy / len * 200.0
			if (!g_Mesh || botnav_area_at(away) >= 0)
				lsbot_go_to(id, away, 75, 3.0, 60.0)
		}
		return true
	}
	return false
}

// The escort (round 3): one guard in three keeps a watch post - the cell doors, the first narrow way
// to the yard, never the armory - the rest stand with the warden on his side of the prisoners, spread
// in a line, facing them. Who's posted turns over every couple of minutes. Before the cells open they
// wait by the cell doors.
guard_escort(id, Float:now, rank, n)
{
	new list[16], ln
	for (new i = 0; i < g_PostN; i++)
		if (g_PostKind[i] != POST_ARMORY && ln < sizeof list)
			list[ln++] = i
	new np = get_pcvar_num(g_pPosts) && ln ? n / 3 : 0
	new rot = floatround(now / 110.0, floatround_floor) + g_Day
	new slot = n ? (rank + rot) % n : 0
	new want = slot < np ? list[(slot + rot) % ln] : -1
	if (want != g_GuardPost[id] || g_PostUntil[id] == 0.0)
	{
		jlog("post %d %s rank %d", id, want < 0 ? "escort" : POST_ID[g_PostKind[want]], rank)
		g_PostUntil[id] = now
	}
	g_GuardPost[id] = want
	if (step_back(id))
		return
	new Float:to[3], Float:mid[3], Float:sp
	if (!g_CellsOpen)
	{
		if (g_PostN && g_PostKind[0] == POST_DOORS)
			to = g_Post[0]
		else
			to = g_DoorAt
		to[0] += random_float(-150.0, 150.0)
		to[1] += random_float(-150.0, 150.0)
		if (g_Mesh && botnav_area_at(to) < 0)
			to = g_PostN && g_PostKind[0] == POST_DOORS ? g_Post[0] : g_DoorAt
		lsbot_go_to(id, to, 85, 8.0, 160.0)
		lsbot_look_at(id, g_CellAt, 2.5)
		return
	}
	if (want >= 0)
	{
		lsbot_go_to(id, g_Post[want], 85, 8.0, 140.0)
		if (random_num(0, 1) && obeying_middle(mid, sp))
			lsbot_look_at(id, mid, 2.5)
		return
	}
	if (!escort_spot(id, slot - np, n - np, mid, to))
		return
	lsbot_go_to(id, to, 92, 6.0, 110.0)
	lsbot_look_at(id, mid, 3.0)
}

// Where an escort stands: around the prisoners (the order's ring for a go-to or a race), on
// the warden's side, the k-th of `ne` either side of him in turn, 300-600 units off
bool:escort_spot(id, k, ne, Float:mid[3], Float:out[3])
{
	new Float:sp = 200.0
	if ((g_Order == O_GOTO || g_Order == O_RACE) && g_OrderPos[0] != 0.0)
		mid = g_OrderPos
	else if (!obeying_middle(mid, sp))
		return false
	new Float:w[3], Float:dx, Float:dy
	if (g_Warden && is_user_alive(g_Warden) && g_Warden != id)
	{
		pev(g_Warden, pev_origin, w)
		dx = w[0] - mid[0]
		dy = w[1] - mid[1]
	}
	new Float:len = floatsqroot(dx * dx + dy * dy)
	if (len < 60.0)
	{
		new Float:ang = float(id * 97 % 360) * 3.14159 / 180.0
		dx = floatcos(ang)
		dy = floatsin(ang)
	}
	else
	{
		dx /= len
		dy /= len
	}
	new side = k % 2 ? 1 : -1, stepn = k / 2 + 1
	new Float:a = float(side * stepn) * 0.6
	new Float:ux = dx * floatcos(a) - dy * floatsin(a), Float:uy = dx * floatsin(a) + dy * floatcos(a)
	new Float:r = floatclamp(sp + 250.0, 300.0, 600.0)
	static const Float:F[] = { 1.0, 0.75, 1.3 }
	for (new t = 0; t < sizeof F; t++)
	{
		out = mid
		out[0] += ux * r * F[t]
		out[1] += uy * r * F[t]
		if (!g_Mesh || botnav_area_at(out) >= 0)
			return true
	}
	// (no floor there: by the warden)
	if (g_Warden && is_user_alive(g_Warden) && g_Warden != id)
	{
		out = w
		return true
	}
	return false
	#pragma unused ne
}

// The obeying prisoners' middle, and how far they're spread round it on average
bool:obeying_middle(Float:out[3], &Float:spread)
{
	new n, Float:o[3]
	out = Float:{0.0, 0.0, 0.0}
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (obeying(id))
		{
			pev(id, pev_origin, o)
			out[0] += o[0]; out[1] += o[1]; out[2] += o[2]
			n++
		}
	if (!n)
		return false
	for (new k = 0; k < 3; k++)
		out[k] /= float(n)
	spread = 0.0
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (obeying(id))
		{
			pev(id, pev_origin, o)
			spread += get_distance_f(o, out)
		}
	spread /= float(n)
	return true
}

// Where the watcher stands: 250-450 units off the prisoners (the order's ring for a go-to or a race),
// on the side away from the warden
bool:watch_spot(id, Float:out[3])
{
	new Float:mid[3]
	if ((g_Order == O_GOTO || g_Order == O_RACE) && g_OrderPos[0] != 0.0)
		mid = g_OrderPos
	else if (!prisoners_middle(mid))
		return false
	new Float:w[3], Float:dx, Float:dy
	if (g_Warden && is_user_alive(g_Warden))
	{
		pev(g_Warden, pev_origin, w)
		dx = mid[0] - w[0]
		dy = mid[1] - w[1]
	}
	new Float:len = floatsqroot(dx * dx + dy * dy)
	if (len < 50.0)
	{
		// (the warden's right by them: off to one side, the same side for a while)
		new Float:ang = float(id * 97 % 360) * 3.14159 / 180.0
		dx = floatcos(ang)
		dy = floatsin(ang)
	}
	else
	{
		dx /= len
		dy /= len
	}
	new Float:r = random_float(250.0, 450.0)
	out = mid
	out[0] += dx * r
	out[1] += dy * r
	// (a spot on the mesh: the nearest area's middle, else the prisoners themselves)
	if (g_Mesh)
	{
		new a = botnav_area_at(out)
		if (a < 0)
			out = mid
	}
	return true
}

// (every 10 s, for the sims: how the guards stand)
log_guards(Float:now)
{
	if (now - g_GuardLogAt < 10.0 || !get_pcvar_num(g_pLog) || !g_CellsOpen || g_DuelOn)
		return
	g_GuardLogAt = now
	new Float:w[3], Float:o[3], n, near, posted, Float:sum, escort, nearGroup, Float:gm[3], Float:gsp
	new bool:haveW = g_Warden && is_user_alive(g_Warden), bool:haveG = obeying_middle(gm, gsp)
	if (haveW)
		pev(g_Warden, pev_origin, w)
	for (new g = 1; g <= g_MaxPlayers; g++)
	{
		if (!is_user_alive(g) || !is_user_bot(g) || get_user_team(g) != CT_TEAM || g == g_Warden || g_Hunt[g])
			continue
		pev(g, pev_origin, o)
		n++
		if (haveW)
		{
			new Float:d = get_distance_f(o, w)
			sum += d
			if (d < 400.0)
				near++
		}
		if (g_GuardPost[g] < 0)
			escort++
		if (haveG && get_distance_f(o, gm) < 700.0)
			nearGroup++
		// (at its post; the watcher: near the prisoners)
		new k = g_GuardPost[g], Float:mid[3]
		if (k >= 0 && k < g_PostN && get_distance_f(o, g_Post[k]) < 250.0)
			posted++
		else if (k < 0 && prisoners_middle(mid) && get_distance_f(o, mid) < 700.0)
			posted++
	}
	if (n)
		jlog("guards n %d near_warden %d avg_warden %.0f posted %d escort %d near_group %d order %s", n, near, haveW ? sum / float(n) : -1.0,
			posted, escort, nearGroup, ORDER_ID[g_Order])
}

guard_reset(id)
{
	if (is_user_connected(id) && is_user_bot(id))
		server_cmd("ls_mode goal_clear %d", id)
}

bool:prisoners_middle(Float:out[3])
{
	new n, Float:o[3]
	out = Float:{0.0, 0.0, 0.0}
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id) && get_user_team(id) == T_TEAM)
		{
			pev(id, pev_origin, o)
			out[0] += o[0]; out[1] += o[1]; out[2] += o[2]
			n++
		}
	if (!n)
		return false
	for (new k = 0; k < 3; k++)
		out[k] /= float(n)
	return true
}

random_prisoner()
{
	new list[32], n
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id) && get_user_team(id) == T_TEAM)
			list[n++] = id
	return n ? list[random(n)] : 0
}

/* ---- prisoner bots ------------------------------------------------------------------------ */

// How likely this bot is to rebel this round
roll_plan(id)
{
	g_Plan[id] = P_NONE
	g_PlanEnt[id] = 0
	g_PlanSince[id] = 0.0
	g_React[id] = random_float(0.25, 0.9)
	g_TacTried[id] = 0
	if (tac_take(id))
		return
	new Float:p = 0.12 * float(get_pcvar_num(g_pRebels)) / 100.0
	if (!g_NoPeople)
	{
		new temper = people_get(id, "temper"), ego = people_get(id, "ego"), warmth = people_get(id, "warmth")
		if (temper == 2) { p *= 1.8; g_React[id] += 0.3; }
		else if (temper == 0) p *= 0.6
		if (ego == 2) p *= 1.3
		if (warmth == 0) p *= 1.3
		else if (warmth == 2) p *= 0.7
	}
	if (g_pMood)
	{
		new mood = get_pcvar_num(g_pMood)
		p *= mood == 2 ? 1.8 : (mood == 0 ? 0.5 : 1.0)
	}
	if (g_pPersonality)
		p *= floatclamp(float(get_pcvar_num(g_pPersonality)) / 100.0, 0.0, 2.0)
	if (g_Freeday)
		p *= 0.4
	p = floatmin(p, 0.6)
	if (random_float(0.0, 1.0) >= p)
		return
	// what kind: a gun when the map has one to find, a vent, a knife in a guard's back, a secret way
	// or a run - a hothead goes for the knife more, a cool head for a gun or a way out
	new stab = 25, temper = g_NoPeople ? 1 : people_get(id, "temper")
	if (temper == 2)
		stab = 45
	else if (temper == 0)
		stab = 12
	new r = random_num(1, 100)
	// (a vent in its own cell: half the time that's the way)
	if (own_vent(id) && random_num(0, 1))
		g_Plan[id] = P_VENT
	else if ((g_GunsN || g_EquipN || g_GunBtnN) && r <= 50)
		g_Plan[id] = P_GUN
	else if (r <= 60 + stab)
		g_Plan[id] = P_STAB
	else if (g_SecretN && random_num(0, 1))
		g_Plan[id] = P_SECRET
	else
		g_Plan[id] = P_RUN
	new test = get_pcvar_num(g_pTestPlan)
	if (test >= P_GUN && test <= P_SECRET)
		g_Plan[id] = test
	// (when: before the cells open for a vent; after for the rest - then it waits for its moment)
	g_PlanAt[id] = g_Plan[id] == P_VENT ? random_float(8.0, 30.0) : random_float(10.0, 90.0)
}

prisoner_bot(id, Float:now)
{
	// (the brain gives out the plan's parts a moment after the round starts: asked again then)
	if (g_Plan[id] != P_TACTIC && g_TacTried[id] != g_RoundSerialJb && !g_Rebel[id] && now - g_RoundStart > 1.0)
	{
		g_TacTried[id] = g_RoundSerialJb
		tac_take(id)
	}
	if (g_Rebel[id])
	{
		rebel_bot(id, now)
		return
	}
	// prisoners leave guards alone while they obey (and each other, but in a boxing game)
	new bits
	for (new g = 1; g <= g_MaxPlayers; g++)
		if (is_user_alive(g) && get_user_team(g) == CT_TEAM)
			bits |= 1 << (g & 31)
	sync_ignores(id, bits)
	// a plan of its own, when it's time
	new Float:since = now - (g_CellsOpen ? g_OpenAt : g_RoundStart)
	if (g_Plan[id] != P_NONE && (g_Plan[id] == P_VENT || g_CellsOpen) && since >= g_PlanAt[id] && !g_DuelOn
		&& (g_PlanSince[id] > 0.0 || its_moment(id, since - g_PlanAt[id])))
	{
		// (a person's order just now: half think better of it till later, the rest show they won't)
		if (g_Sent[id] != eff_ser(id) && g_PlanSince[id] > 0.0 && !g_OrderByBot && g_Order != O_CELLS && g_Warden)
		{
			g_Sent[id] = eff_ser(id)
			new Float:d[3]
			pev(id, pev_origin, d)
			if (random_num(0, 1) && g_VentStep[id] == 0 && get_distance_f(d, g_PlanPos[id]) > 400.0)
			{
				g_Sent[id] = 0
				g_PlanSince[id] = 0.0
				g_PlanAt[id] = since + random_float(25.0, 60.0)
				lsbot_clear_enemy(id)
				jlog("plan_put_off %d", id)
				return
			}
			if (!g_NoChat && random_num(0, 1) == 0)
				botchat_say_now(id, "jb_defy", g_Warden, false)
		}
		start_plan(id, now)
		return
	}
	// do as told, after a moment
	new ord = eff(id), ser = eff_ser(id), Float:opos[3]
	eff_pos(id, opos)
	if (g_Face[id])
		face_bot(id)
	if (g_Sent[id] == ser && now - g_SentAt[id] < (ord == O_FOLLOW ? 0.9 : 2.0))
		return
	if (g_Sent[id] != ser && g_Sent[id] && now - (g_Own[id] >= 0 ? g_OwnAt[id] : g_OrderAt) < g_React[id])
		return
	new bool:fresh = g_Sent[id] != ser || g_Resend[id]
	g_Resend[id] = false
	// (on its way and not moving: sent again)
	new Float:me[3], bool:stuck
	pev(id, pev_origin, me)
	stuck = !fresh && get_distance_f(me, g_StuckAt[id]) < 24.0
	g_StuckAt[id] = me
	g_Sent[id] = ser
	g_SentAt[id] = now
	// (wedged: a step somewhere near and a hop, then at it again)
	if (!stuck || !far_off(id, ord, me, opos))
		g_StuckSince[id] = 0.0
	else if (g_StuckSince[id] == 0.0)
		g_StuckSince[id] = now
	else if (now - g_StuckSince[id] > 2.5 && step_aside(id, me))
	{
		g_StuckSince[id] = 0.0
		g_Resend[id] = true
		return
	}
	switch (ord)
	{
		case O_CELLS:
		{
			if (fresh)
			{
				new Float:o[3]
				pev(id, pev_origin, o)
				lsbot_go_to(id, o, 95, LSB_FOREVER, 90.0)
			}
		}
		case O_STAY, O_SIMON, O_REACT:
		{
			// (in deep water: out of it first, then still)
			if (pev(id, pev_waterlevel) >= 2)
			{
				lsbot_freeze(id, 0.0)
				g_Sent[id] = 0
				// (the way out isn't moving off)
				pev(id, pev_origin, g_StayAt[id])
				if (g_SpotN)
					lsbot_go_to(id, g_Spot[random(g_SpotN)], 95, 4.0, 150.0)
				return
			}
			// (on a ladder: off it first - frozen there it's in everyone's way, and can't find its own)
			if (fresh && pev(id, pev_movetype) == MOVETYPE_FLY)
			{
				g_Sent[id] = 0
				pev(id, pev_origin, g_StayAt[id])
				return
			}
			if (fresh)
			{
				server_cmd("ls_mode goal_clear %d", id)
				lsbot_freeze(id, LSB_FOREVER)
				g_StayAt[id] = me
			}
		}
		case O_FOLLOW:
		{
			if (fresh)
				lsbot_freeze(id, 0.0)
			// (a bot warden leads the way to where it's going: that's where they head - after it
			// live, they'd climb after it into the control room it pressed the cells from)
			if (g_OrderByBot)
			{
				if (fresh || (stuck && get_distance_f(me, opos) > 320.0))
					lsbot_go_to(id, opos, 95, LSB_FOREVER, 260.0)
			}
			else if (g_Warden && is_user_alive(g_Warden))
			{
				// (close behind a person, where he sees they're with him: each its own distance)
				new Float:w[3]
				pev(g_Warden, pev_origin, w)
				lsbot_go_to(id, w, 95, 5.0, 110.0 + float(id * 37 % 90))
			}
		}
		case O_GOTO, O_RACE:
		{
			if (g_ToCells && ord == O_GOTO && g_SpawnAt[id][0] != 0.0)
				opos = g_SpawnAt[id]
			new Float:rad = ord == O_RACE ? 60.0 : (g_ToCells ? 90.0 : 150.0)
			if (fresh)
				lsbot_freeze(id, 0.0)
			if (fresh || (stuck && get_distance_f(me, opos) > rad + 60.0))
				lsbot_go_to(id, opos, ord == O_RACE ? 100 : 95, LSB_FOREVER, rad)
		}
		case O_LINEUP:
		{
			if (fresh)
			{
				g_LineIn[id] = false
				lsbot_freeze(id, 0.0)
			}
			new Float:off = get_distance_f(me, opos)
			if (!g_LineIn[id] && off < 45.0)
			{
				g_LineIn[id] = true
				lsbot_freeze(id, LSB_FOREVER)
				if (!g_Face[id])
					g_Face[id] = A_LOOK
				face_bot(id)
			}
			else if (!g_LineIn[id] && (fresh || stuck))
				lsbot_go_to(id, opos, 98, LSB_FOREVER, 20.0)
			// (near it, and someone's in the way: near's good)
			if (!g_LineIn[id] && stuck && off < 150.0)
			{
				g_LineIn[id] = true
				lsbot_freeze(id, LSB_FOREVER)
				if (!g_Face[id])
					g_Face[id] = A_LOOK
			}
		}
		case O_BOX:
		{
			if (fresh)
			{
				lsbot_freeze(id, 0.0)
				server_cmd("ls_mode goal_clear %d", id)
			}
			// another prisoner to fight
			new other = lsbot_get_forced_enemy(id)
			if (!other || !is_user_alive(other))
			{
				new list[32], n
				for (new p = 1; p <= g_MaxPlayers; p++)
					if (p != id && playing(p))
						list[n++] = p
				if (n)
				{
					other = list[random(n)]
					g_Boxed[id] = true
					lsbot_set_relation(id, other, LSB_FOE)
					lsbot_set_enemy(id, other, 15.0, LSB_ENEMY_ONLY | LSB_ENEMY_HUNT)
					lsbot_force_knife(id, 15.0)
				}
			}
		}
		case O_REDLIGHT, O_HIDE:
		{
			// (the game moves them)
		}
		default:
		{
			// freeday, no orders: its own time
			if (fresh)
			{
				lsbot_freeze(id, 0.0)
				server_cmd("ls_mode goal_clear %d", id)
			}
			// (the cells just opened, nothing said yet: out of them, and wait)
			if (g_JustOpened && ord == O_NONE && now - g_OpenAt < 20.0)
			{
				new Float:out[3]
				if ((fresh || stuck) && out_spot(out) && get_distance_f(me, out) > 300.0)
					lsbot_go_to(id, out, 85, 12.0, 220.0)
			}
			else if (g_SpotN && random_num(0, 9) == 0)
				lsbot_go_to(id, g_Spot[random(g_SpotN)], 40, 15.0, 200.0)
		}
	}
	if (fresh && ord != O_BOX && g_Boxed[id])
	{
		g_Boxed[id] = false
		lsbot_clear_enemy(id)
		lsbot_force_knife(id, 0.0)
		for (new p = 1; p <= g_MaxPlayers; p++)
			if (p != id && is_user_connected(p))
				lsbot_set_relation(id, p, LSB_NORMAL)
	}
}

// A would-be rebel waits for its moment: no guard looking its way close by (a stab: the guard's back
// to it), or what it's after right there. Past its patience a hothead goes anyway; the rest think
// better of it. (checked each half second)
bool:its_moment(id, Float:waited)
{
	if (g_Plan[id] == P_NONE)
		return false
	new temper = g_NoPeople ? 1 : people_get(id, "temper")
	new Float:patience = temper == 2 ? 20.0 : (temper == 0 ? 70.0 : 45.0)
	new Float:o[3], Float:eye[3], Float:g[3], Float:dg = 99999.0
	pev(id, pev_origin, o)
	eye = o
	eye[2] += 17.0
	new bool:watched
	for (new p = 1; p <= g_MaxPlayers; p++)
	{
		if (!is_user_alive(p) || get_user_team(p) != CT_TEAM)
			continue
		pev(p, pev_origin, g)
		new Float:d = get_distance_f(o, g)
		dg = floatmin(dg, d)
		if (d > 1100.0 || watched)
			continue
		// (looking this way, and nothing between)
		new Float:ang[3], Float:fwd[3], Float:to[3]
		pev(p, pev_v_angle, ang)
		angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
		for (new k = 0; k < 3; k++)
			to[k] = o[k] - g[k]
		new Float:len = vector_length(to)
		if (len < 1.0 || (fwd[0] * to[0] + fwd[1] * to[1] + fwd[2] * to[2]) / len < 0.5)
			continue
		g[2] += 17.0
		new tr = create_tr2()
		engfunc(EngFunc_TraceLine, g, eye, IGNORE_MONSTERS, p, tr)
		new Float:frac
		get_tr2(tr, TR_flFraction, frac)
		free_tr2(tr)
		if (frac >= 1.0)
			watched = true
	}
	if (!watched && (dg > 450.0 || g_Plan[id] == P_STAB))
		return true
	if (waited < patience)
		return false
	if (temper == 2 || random_num(0, 2) == 0)
		return true
	jlog("plan_dropped %d %s waited %.0f traits %s", id, PLAN_ID[g_Plan[id]], waited, g_Persona[id])
	g_Plan[id] = P_NONE
	return false
}

// A vent it can see from where it stands (its cell's), within 400 units
bool:own_vent(id)
{
	new Float:o[3], Float:p[3]
	pev(id, pev_origin, o)
	o[2] += 17.0
	for (new i = 0; i < g_VentN; i++)
	{
		new e = g_Vent[i]
		if (!pev_valid(e) || pev(e, pev_solid) == SOLID_NOT)
			continue
		ent_center(e, p)
		if (get_distance_f(o, p) > 400.0)
			continue
		new tr = create_tr2()
		engfunc(EngFunc_TraceLine, o, p, IGNORE_MONSTERS, id, tr)
		new Float:frac, hit
		get_tr2(tr, TR_flFraction, frac)
		hit = get_tr2(tr, TR_pHit)
		free_tr2(tr)
		if (frac >= 1.0 || hit == e)
			return true
	}
	return false
}

start_plan(id, Float:now)
{
	if (g_PlanSince[id] == 0.0)
	{
		g_PlanSince[id] = now
		lsbot_freeze(id, 0.0)
		jlog("plan %d %s t %.1f traits %s", id, PLAN_ID[g_Plan[id]], now - g_RoundStart, g_Persona[id])
		pick_plan_target(id)
		new Float:o[3]
		pev(id, pev_origin, o)
		jlog("plan_target %d %s ent %d dist %.0f", id, PLAN_ID[g_Plan[id]], g_PlanEnt[id], get_distance_f(o, g_PlanPos[id]))
		// (nothing to go for after all - a vent it can't see from its cell: back to doing as told)
		if (g_Plan[id] == P_NONE)
		{
			g_PlanSince[id] = 0.0
			g_Sent[id] = 0
			return
		}
	}
	rebel_bot(id, now)
}

pick_plan_target(id)
{
	new Float:o[3], Float:p[3]
	pev(id, pev_origin, o)
	g_PlanEnt[id] = 0
	g_VentStep[id] = 0
	switch (g_Plan[id])
	{
		case P_GUN:
		{
			if (!pick_gun(id, o, 3500.0))
				g_Plan[id] = g_SecretN && random_num(0, 1) ? P_SECRET : P_STAB
		}
		case P_VENT:
		{
			// (its own cell's, before they open: one it can see from where it is)
			new Float:bd = 999999.0, Float:eye[3]
			eye = o
			eye[2] += 17.0
			for (new i = 0; i < g_VentN; i++)
			{
				new e = g_Vent[i]
				if (!pev_valid(e) || pev(e, pev_solid) == SOLID_NOT)
					continue
				ent_center(e, p)
				new Float:d = get_distance_f(o, p)
				if (d >= bd || d > (g_CellsOpen ? 900.0 : 400.0))
					continue
				if (!g_CellsOpen)
				{
					new tr = create_tr2(), hit
					engfunc(EngFunc_TraceLine, eye, p, IGNORE_MONSTERS, id, tr)
					new Float:frac
					get_tr2(tr, TR_flFraction, frac)
					hit = get_tr2(tr, TR_pHit)
					free_tr2(tr)
					if (frac < 1.0 && hit != e)
						continue
				}
				bd = d
				g_PlanEnt[id] = e
				g_PlanPos[id] = p
			}
			if (!g_PlanEnt[id])
				g_Plan[id] = g_CellsOpen ? P_RUN : P_NONE
		}
		case P_SECRET:
		{
			// (the nearest secret way's far side, if it's not where the guards are)
			new Float:bd = 999999.0
			for (new i = 0; i < g_SecretN; i++)
			{
				new Float:d = get_distance_f(o, g_Secret[i]) * random_float(0.8, 1.2) + guard_danger(g_Secret[i])
				if (d < bd && reachable(o, g_Secret[i]))
				{
					bd = d
					g_PlanPos[id] = g_Secret[i]
				}
			}
			if (bd == 999999.0)
				g_Plan[id] = P_RUN
		}
	}
	if (g_Plan[id] == P_RUN)
	{
		// (far from the guards)
		new Float:bd
		for (new s = 0; s < g_SpotN; s++)
		{
			new Float:d = 999999.0, Float:gpos[3]
			for (new g = 1; g <= g_MaxPlayers; g++)
				if (is_user_alive(g) && get_user_team(g) == CT_TEAM)
				{
					pev(g, pev_origin, gpos)
					d = floatmin(d, get_distance_f(gpos, g_Spot[s]))
				}
			if (d > bd)
			{
				bd = d
				g_PlanPos[id] = g_Spot[s]
			}
		}
		if (bd == 0.0)
			g_Plan[id] = P_STAB
	}
}

// 1200 more for a place a guard stands within 500 units of (a rebel goes where they aren't)
Float:guard_danger(const Float:at[3])
{
	new Float:g[3]
	for (new p = 1; p <= g_MaxPlayers; p++)
		if (is_user_alive(p) && get_user_team(p) == CT_TEAM)
		{
			pev(p, pev_origin, g)
			if (get_distance_f(g, at) < 500.0)
				return 1200.0
		}
	return 0.0
}

// The gun to go for: one laid out (armoury spots), dropped (a dead guard's), handed out by a trigger
// walked into or a button pressed - the nearest by the walk (ladders too), away from the guards,
// within `most` units' walk. Sets the plan's entity and spot.
bool:pick_gun(id, const Float:o[3], Float:most)
{
	new Float:p[3], Float:bd = 999999.0
	if (g_Mesh)
		botnav_flood(1, o, 1)
	new list[96], ln
	for (new i = 0; i < g_GunsN && ln < sizeof list; i++)
		if (pev_valid(g_Guns[i]) && !(pev(g_Guns[i], pev_effects) & EF_NODRAW))
			list[ln++] = g_Guns[i]
	for (new i = 0; i < g_EquipN && ln < sizeof list; i++)
		list[ln++] = g_Equip[i]
	for (new i = 0; i < g_GunBtnN && ln < sizeof list; i++)
		list[ln++] = g_GunBtn[i]
	new e = -1
	while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", "weaponbox")) > 0 && ln < sizeof list)
		if (!(pev(e, pev_effects) & EF_NODRAW))
			list[ln++] = e
	for (new i = 0; i < ln; i++)
	{
		e = list[i]
		new bool:btn = in_list(e, g_GunBtn, g_GunBtnN), bool:trig = in_list(e, g_Equip, g_EquipN)
		if (btn || trig)
		{
			ent_center(e, p)
			// (a trigger: walked into at its foot)
			if (trig)
			{
				new Float:mn[3]
				pev(e, pev_absmin, mn)
				p[2] = mn[2] + 20.0
			}
		}
		else
			pev(e, pev_origin, p)
		if (btn && !press_point(e, p))
			continue
		new Float:d = get_distance_f(o, p)
		if (g_Mesh)
		{
			new a = botnav_area_at(p)
			if (a >= 0)
			{
				d = botnav_flood_dist(1, a)
				if (d < 0.0)
					continue
			}
		}
		if (d > most)
			continue
		d = d * random_float(0.8, 1.2) + guard_danger(p)
		if (d < bd)
		{
			bd = d
			g_PlanEnt[id] = e
			g_PlanPos[id] = p
		}
	}
	return g_PlanEnt[id] != 0
}

// Where a button is pressed from: the nearest floor (a nav area) with the button in a press's reach
bool:press_point(b, Float:out[3])
{
	if (!g_Mesh)
	{
		ent_center(b, out)
		return true
	}
	new Float:at[3], Float:lo[3], Float:hi[3], Float:q[3], Float:best = 9999.0
	ent_center(b, at)
	new n = botnav_area_count()
	for (new i = 0; i < n; i++)
	{
		botnav_area_box(i, lo, hi)
		if (at[0] < lo[0] - 120.0 || at[0] > hi[0] + 120.0 || at[1] < lo[1] - 120.0 || at[1] > hi[1] + 120.0)
			continue
		q[0] = floatclamp(at[0], lo[0], hi[0])
		q[1] = floatclamp(at[1], lo[1], hi[1])
		q[2] = (lo[2] + hi[2]) * 0.5 + 64.0
		new Float:d = get_distance_f(q, at)
		if (d < best)
		{
			best = d
			out = q
			out[2] -= 64.0
		}
	}
	return best < 110.0
}

// The floor the cell button is reached from: the nearest point of a nav area with the button
// within a press's reach of the eyes (a button up a ladder, behind a counter, over a desk)
press_spot()
{
	g_PressOk = false
	if (!g_CellBtnN)
		return
	new Float:b[3], Float:lo[3], Float:hi[3], Float:p[3], Float:best = 9999.0
	ent_center(g_CellBtn[0], b)
	// (only floors a guard can walk to from where the guards start)
	new ct = engfunc(EngFunc_FindEntityByString, -1, "classname", "info_player_start")
	new Float:from[3]
	if (ct > 0)
	{
		pev(ct, pev_origin, from)
		botnav_flood(0, from, 1)
	}
	new n = botnav_area_count()
	for (new i = 0; i < n; i++)
	{
		if (ct > 0 && botnav_flood_dist(0, i) < 0.0)
			continue
		botnav_area_box(i, lo, hi)
		p[0] = floatclamp(b[0], lo[0], hi[0])
		p[1] = floatclamp(b[1], lo[1], hi[1])
		p[2] = (lo[2] + hi[2]) * 0.5
		// (eyes 64 up from the floor)
		new Float:eye[3]
		eye = p
		eye[2] += 64.0
		new Float:d = get_distance_f(eye, b)
		if (d < best)
		{
			best = d
			g_PressAt = p
		}
	}
	g_PressOk = best < 110.0
	jlog("press_spot dist %.0f at %.0f %.0f %.0f ok %d", best, g_PressAt[0], g_PressAt[1], g_PressAt[2], g_PressOk)
}

bool:reachable(const Float:from[3], const Float:to[3])
{
	if (!g_Mesh)
		return true
	new a = botnav_area_at(to)
	if (a < 0)
		return true	// (off the mesh: let the brain try)
	botnav_flood(1, from, 1)
	return botnav_flood_dist(1, a) >= 0.0
}

rebel_bot(id, Float:now)
{
	// guards are fair game now (for a rebel, a guard is an enemy again) - but one sneaking off to a
	// gun, a vent or a hiding place with only a knife doesn't pick a fight on the way: it leaves the
	// guards alone unless they shoot at it
	new bits
	if (g_Plan[id] == P_ACCEPT || (!has_gun(id) && get_gametime() - g_HurtAt[id] > 3.0
		&& (g_Plan[id] == P_GUN || g_Plan[id] == P_VENT || g_Plan[id] == P_RUN || g_Plan[id] == P_SECRET || g_Plan[id] == P_TACTIC)))
	{
		for (new g = 1; g <= g_MaxPlayers; g++)
			if (is_user_alive(g) && get_user_team(g) == CT_TEAM)
				bits |= 1 << (g & 31)
	}
	sync_ignores(id, bits)
	if (now - g_SentAt[id] < 1.0)
		return
	g_SentAt[id] = now
	new Float:o[3]
	pev(id, pev_origin, o)
	switch (g_Plan[id])
	{
		case P_GUN:
		{
			new e = g_PlanEnt[id]
			if (has_gun(id) || !pev_valid(e) || now - g_PlanSince[id] > 50.0)
			{
				g_Plan[id] = P_NONE
				return
			}
			// (a dropped gun someone else took: another)
			if (!in_list(e, g_GunBtn, g_GunBtnN) && !in_list(e, g_Equip, g_EquipN) && (pev(e, pev_effects) & EF_NODRAW))
			{
				if (!pick_gun(id, o, 2500.0))
					g_Plan[id] = P_NONE
				return
			}
			lsbot_block_pickup(id, 0.0)
			if (in_list(e, g_GunBtn, g_GunBtnN))
			{
				// a button that hands out guns: there, a look at it and a press
				new Float:at[3], Float:eye[3]
				ent_center(e, at)
				eye = o
				eye[2] += 17.0
				if (get_distance_f(eye, at) < 100.0)
				{
					lsbot_look_at(id, at, 1.0)
					dllfunc(DLLFunc_Use, e, id)
					jlog("gun_button %d btn %d", id, e)
					// (once: what it gave, or nothing, then on with a gun or without)
					g_PlanEnt[id] = 0
					g_Plan[id] = P_NONE
					return
				}
				lsbot_go_to(id, g_PlanPos[id], 98, 5.0, 24.0)
			}
			else
				lsbot_go_to(id, g_PlanPos[id], 98, 5.0, 30.0)
		}
		case P_VENT:
		{
			new e = g_PlanEnt[id]
			if (g_VentStep[id])
			{
				// through it, then off: a hiding place or far from the guards
				if (get_distance_f(o, g_Through[id]) < 90.0 || now - g_PlanSince[id] > 60.0)
				{
					jlog("vent_through %d t %.1f made %d", id, now - g_RoundStart, get_distance_f(o, g_Through[id]) < 90.0)
					g_VentStep[id] = 0
					g_Plan[id] = g_SecretN && random_num(0, 1) ? P_SECRET : P_RUN
					pick_plan_target(id)
					return
				}
				lsbot_go_to(id, g_Through[id], 98, 4.0, 40.0)
				return
			}
			if (!pev_valid(e) || pev(e, pev_solid) == SOLID_NOT || now - g_PlanSince[id] > 40.0)
			{
				if (pev_valid(e) && pev(e, pev_solid) == SOLID_NOT && vent_far_side(e, o, g_Through[id]))
				{
					jlog("vent_broken %d t %.1f", id, now - g_RoundStart)
					g_VentStep[id] = 1
					lsbot_go_to(id, g_Through[id], 98, 4.0, 40.0)
					return
				}
				g_Plan[id] = P_RUN
				pick_plan_target(id)
				return
			}
			if (get_distance_f(o, g_PlanPos[id]) < 110.0)
			{
				// (not with a guard right there: a swing would catch him)
				new ng = nearest_guard(id), Float:gp[3]
				if (ng)
				{
					pev(ng, pev_origin, gp)
					if (get_distance_f(o, gp) < 150.0)
						return
				}
				lsbot_force_knife(id, 2.0)
				lsbot_look_at(id, g_PlanPos[id], 1.2)
				lsbot_force_fire(id, 1.0)
			}
			else
				lsbot_go_to(id, g_PlanPos[id], 98, 4.0, 60.0)
		}
		case P_STAB:
		{
			new g = nearest_guard(id)
			if (!g)
				return
			lsbot_force_knife(id, 3.0)
			lsbot_set_enemy(id, g, 10.0, LSB_ENEMY_HUNT)
		}
		case P_RUN:
		{
			lsbot_go_to(id, g_PlanPos[id], 95, 5.0, 150.0)
		}
		case P_TACTIC:
			tac_step(id, o, now)
		case P_ACCEPT:
		{
			// (takes it where it stands)
			lsbot_freeze(id, 2.0)
		}
		case P_SECRET:
		{
			// through the fake wall and lie low there; found, it fights
			if (get_distance_f(o, g_PlanPos[id]) < 120.0)
			{
				if (g_PlanEnt[id] == 0)
				{
					g_PlanEnt[id] = -1
					jlog("secret_reached %d t %.1f", id, now - g_RoundStart)
				}
				lsbot_freeze(id, 3.0)
			}
			else
				lsbot_go_to(id, g_PlanPos[id], 95, 5.0, 80.0)
		}
		default:
		{
			// a rebel with a gun, or caught out: fights the guards
			if (!lsbot_get_forced_enemy(id))
			{
				new g = nearest_guard(id)
				if (g)
					lsbot_set_enemy(id, g, 10.0, has_gun(id) ? LSB_ENEMY_HUNT : 0)
			}
		}
	}
}

// The far side of a broken vent: under a grate in the floor, past one in a wall (the side away from
// the rebel), on the nav
bool:vent_far_side(e, const Float:o[3], Float:out[3])
{
	new Float:mn[3], Float:mx[3], Float:c[3]
	pev(e, pev_absmin, mn)
	pev(e, pev_absmax, mx)
	ent_center(e, c)
	out = c
	if (mx[2] - mn[2] <= 16.0)
		out[2] = mn[2] - 40.0
	else if (mx[0] - mn[0] < mx[1] - mn[1])
	{
		out[0] += o[0] < c[0] ? 64.0 : -64.0
		out[2] = mn[2] + 20.0
	}
	else
	{
		out[1] += o[1] < c[1] ? 64.0 : -64.0
		out[2] = mn[2] + 20.0
	}
	return !g_Mesh || botnav_area_at(out) >= 0
}

// What a bot that's just been made a rebel does when it had no plan of its own: a hothead fights;
// the rest go for a gun close by, a secret way or a run, else fight
rebel_choice(id)
{
	if (!is_user_bot(id) || g_Plan[id] != P_NONE || !g_Live || has_gun(id))
		return
	new temper = g_NoPeople ? 1 : people_get(id, "temper")
	if (temper == 2 || random_num(1, 100) <= 30)
		return
	new Float:o[3]
	pev(id, pev_origin, o)
	if (pick_gun(id, o, 1500.0))
		g_Plan[id] = P_GUN
	else
	{
		g_Plan[id] = g_SecretN && random_num(0, 1) ? P_SECRET : P_RUN
		pick_plan_target(id)
	}
	if (g_Plan[id] == P_NONE || g_Plan[id] == P_STAB)
	{
		g_Plan[id] = P_NONE
		return
	}
	g_PlanSince[id] = get_gametime()
	jlog("plan %d %s t %.1f traits %s caught_out 1", id, PLAN_ID[g_Plan[id]], get_gametime() - g_RoundStart, g_Persona[id])
}

// Every player's presses (when crouch, stand and jump were pressed: the games' calls); a bot's game
// moves (a crouch held, a jump); a rebel bot crawling through a broken vent; no zoom in a no-scope duel
public fw_cmdstart(id, uc, seed)
{
	if (id < 1 || id > g_MaxPlayers || !is_user_alive(id))
		return FMRES_IGNORED
	new b = get_uc(uc, UC_Buttons), nb = b
	if (is_user_bot(id))
	{
		// (in Simon Says and last to react a bot crouches and jumps only when the game has it)
		if ((g_GameOn == O_SIMON || g_GameOn == O_REACT) && playing(id))
			nb &= ~(IN_DUCK | IN_JUMP)
		if (g_HoldDuck[id])
			nb |= IN_DUCK
		if (g_JumpUntil[id] > get_gametime())
			nb |= IN_JUMP
		// (hopping: a press each time it's back on the ground)
		if (g_HopUntil[id] > get_gametime() && (pev(id, pev_flags) & FL_ONGROUND) && !(g_LastBtn[id] & IN_JUMP))
			nb |= IN_JUMP
		if (g_VentStep[id] && pev_valid(g_PlanEnt[id]))
		{
			new Float:o[3], Float:c[3]
			pev(id, pev_origin, o)
			ent_center(g_PlanEnt[id], c)
			if (get_distance_f(o, c) <= 110.0)
				nb |= IN_DUCK
		}
	}
	if (g_DuelOn && g_DuelKind == D_NOSCOPE && (id == g_Duel[0] || id == g_Duel[1]))
		nb &= ~IN_ATTACK2
	if (nb != b)
		set_uc(uc, UC_Buttons, nb)
	new Float:now = get_gametime(), was = g_LastBtn[id]
	if ((nb & IN_DUCK) && !(was & IN_DUCK))
		g_DuckAt[id] = now
	else if (!(nb & IN_DUCK) && (was & IN_DUCK))
		g_StandAt[id] = now
	if ((nb & IN_JUMP) && !(was & IN_JUMP))
		g_JumpAt[id] = now
	g_LastBtn[id] = nb
	return FMRES_IGNORED
}

bool:has_gun(id)
{
	new w[32], n
	get_user_weapons(id, w, n)
	for (new i = 0; i < n; i++)
		if (w[i] != CSW_KNIFE)
			return true
	return false
}

/* ---- people's commands ---------------------------------------------------------------- */

public cmd_say(id)
{
	if (!get_pcvar_num(g_pOn))
		return PLUGIN_CONTINUE
	new said[64]
	read_args(said, charsmax(said))
	remove_quotes(said)
	trim(said)
	if (said[0] != '/' && said[0] != '!')
		return PLUGIN_CONTINUE
	new cmd[16]
	copy(cmd, charsmax(cmd), said[1])
	new sp = contain(cmd, " ")
	if (sp >= 0)
		cmd[sp] = 0
	if (equali(cmd, "jb") || equali(cmd, "rules"))
	{
		rules(id)
		return PLUGIN_HANDLED
	}
	if (equali(cmd, "lr"))
	{
		if (g_LrOffered == id && obeying(id) && !g_DuelOn)
			lr_menu(id)
		else
			client_print(id, print_chat, "[%L] %L", id, "JB_TAG", id, "JB_LR_ONLY_LAST")
		return PLUGIN_HANDLED
	}
	if (equali(cmd, "w") || equali(cmd, "warden") || equali(cmd, "simon"))
	{
		claim_warden(id)
		return PLUGIN_HANDLED
	}
	if (equali(cmd, "uw") || equali(cmd, "unwarden"))
	{
		if (id == g_Warden)
		{
			g_Warden = 0
			say_all("JB_NO_LONGER_WARDEN", id)
			set_task(2.0, "task_pick_warden", TASK_WARDEN)
		}
		return PLUGIN_HANDLED
	}
	if (id != g_Warden)
		return PLUGIN_CONTINUE
	if (equali(cmd, "menu") || equali(cmd, "wm"))
		warden_menu(id)
	else if (equali(cmd, "open"))
		order_cmd(id, 0)
	else if (equali(cmd, "fd") || equali(cmd, "freeday"))
		order_cmd(id, 1)
	else if (equali(cmd, "stay"))
		order_cmd(id, 2)
	else if (equali(cmd, "follow"))
		order_cmd(id, 3)
	else if (equali(cmd, "goto"))
		order_cmd(id, 4)
	else if (equali(cmd, "race"))
		order_cmd(id, 5)
	else if (equali(cmd, "box"))
		order_cmd(id, 6)
	else if (equali(cmd, "ss"))
		order_cmd(id, 9)
	else if (equali(cmd, "rlgl"))
		order_cmd(id, 10)
	else if (equali(cmd, "react"))
		order_cmd(id, 11)
	else if (equali(cmd, "hide"))
		order_cmd(id, 12)
	else if (equali(cmd, "cancel"))
		order_cmd(id, 7)
	else
		return PLUGIN_CONTINUE
	return PLUGIN_HANDLED
}

public cmd_menu(id)
{
	if (id == g_Warden)
		warden_menu(id)
	else
		claim_warden(id)
	return PLUGIN_HANDLED
}

claim_warden(id)
{
	if (!g_Live && !is_user_alive(id))
		return
	if (!is_user_alive(id) || get_user_team(id) != CT_TEAM)
	{
		client_print(id, print_chat, "[%L] %L", id, "JB_TAG", id, "JB_WARDEN_ONLY_GUARD")
		return
	}
	if (g_Warden && is_user_alive(g_Warden) && !g_WardenBot)
	{
		client_print(id, print_chat, "[%L] %L", id, "JB_TAG", id, "JB_WARDEN_ALREADY", g_Warden)
		return
	}
	if (id == g_Warden)
	{
		warden_menu(id)
		return
	}
	remove_task(TASK_WARDEN)
	make_warden(id, g_Warden ? "took over" : "claimed")
}

warden_menu(id)
{
	// (the info is order_cmd's item; "g" and "s" open the games and the special days)
	new title[128]
	formatex(title, charsmax(title), "%L", id, "JB_WARDEN_MENU")
	new m = menu_create(title, "warden_menu_h")
	menu_additem(m, fmt("%L", id, g_CellsOpen ? "JB_WM_CELLS_OPEN" : "JB_WM_CELLS"), "0")
	menu_additem(m, fmt("%L", id, "JB_WM_FREEDAY"), "1")
	menu_additem(m, fmt("%L", id, "JB_WM_STAY"), "2")
	menu_additem(m, fmt("%L", id, "JB_WM_FOLLOW"), "3")
	menu_additem(m, fmt("%L", id, "JB_WM_GO"), "4")
	menu_additem(m, fmt("%L", id, "JB_MENU_GAMES"), "g")
	menu_additem(m, fmt("%L", id, "JB_WM_NONE"), "7")
	menu_additem(m, fmt("%L", id, "JB_WM_MARK"), "8")
	if (get_pcvar_num(g_pSpecial))
		menu_additem(m, fmt("%L", id, "JB_MENU_SPECIAL"), "s")
	// (one page, padded so 0 closes it; pages with 8/9/0 if it doesn't fit)
	ls_menu_ready(m, id, title, "warden_menu_h", 0)
	menu_display(id, m)
}

games_menu(id)
{
	new title[128]
	formatex(title, charsmax(title), "%L", id, "JB_GAMES_MENU")
	new m = menu_create(title, "warden_menu_h")
	menu_additem(m, fmt("%L", id, "JB_WM_RACE"), "5")
	menu_additem(m, fmt("%L", id, "JB_WM_BOXING"), "6")
	menu_additem(m, fmt("%L", id, ORDER_KEY[O_SIMON]), "9")
	menu_additem(m, fmt("%L", id, "JB_WM_REDLIGHT"), "10")
	menu_additem(m, fmt("%L", id, ORDER_KEY[O_REACT]), "11")
	menu_additem(m, fmt("%L", id, ORDER_KEY[O_HIDE]), "12")
	// (one page, padded so 0 closes it; pages with 8/9/0 if it doesn't fit)
	ls_menu_ready(m, id, title, "warden_menu_h", 0)
	menu_display(id, m)
}

special_menu(id)
{
	new title[128]
	formatex(title, charsmax(title), "%L", id, "JB_SPECIAL_MENU")
	new m = menu_create(title, "warden_menu_h")
	menu_additem(m, fmt("%L", id, "JB_MENU_WARDAY"), "13")
	menu_additem(m, fmt("%L", id, "JB_MENU_HNSDAY"), "14")
	// (one page, padded so 0 closes it; pages with 8/9/0 if it doesn't fit)
	ls_menu_ready(m, id, title, "warden_menu_h", 0)
	menu_display(id, m)
}

public warden_menu_h(id, m, item)
{
	if (item < 0 || id != g_Warden || !is_user_alive(id))
	{
		menu_destroy(m)
		return PLUGIN_HANDLED
	}
	new info[4], dummy
	menu_item_getinfo(m, item, dummy, info, charsmax(info), _, _, dummy)
	menu_destroy(m)
	if (info[0] == 'g')
	{
		games_menu(id)
		return PLUGIN_HANDLED
	}
	if (info[0] == 's')
	{
		special_menu(id)
		return PLUGIN_HANDLED
	}
	new cmd = str_to_num(info)
	order_cmd(id, cmd)
	if (cmd != 8 && cmd < 13)
		warden_menu(id)
	return PLUGIN_HANDLED
}

order_cmd(id, item)
{
	new Float:aim[3]
	new ia[3]
	get_user_origin(id, ia, 3)
	IVecFVec(ia, aim)
	aim[2] += 16.0
	if (item == 4 || item == 5 || item == 10)
		aim_floor(id, aim)
	switch (item)
	{
		case 0: open_cells(id, OPEN_MENU)
		case 1:
		{
			if (!g_CellsOpen)
				open_cells(id, OPEN_MENU)
			set_order(O_FREEDAY, id, Float:{0.0, 0.0, 0.0})
		}
		case 2: set_order(O_STAY, id, Float:{0.0, 0.0, 0.0})
		case 3:
		{
			new Float:o[3]
			pev(id, pev_origin, o)
			set_order(O_FOLLOW, id, o)
		}
		case 4: set_order(O_GOTO, id, aim)
		case 5: set_order(O_RACE, id, aim)
		case 6: set_order(O_BOX, id, Float:{0.0, 0.0, 0.0})
		case 7: set_order(O_NONE, id, Float:{0.0, 0.0, 0.0})
		case 9: set_order(O_SIMON, id, Float:{0.0, 0.0, 0.0})
		case 10: set_order(O_REDLIGHT, id, aim)
		case 11: set_order(O_REACT, id, Float:{0.0, 0.0, 0.0})
		case 12: set_order(O_HIDE, id, Float:{0.0, 0.0, 0.0})
		case 13, 14:
		{
			if (g_CellsOpen || g_Special != SD_NONE)
				ls_tell(id, print_team_default, "JB_TAG", "JB_SPECIAL_LATE")
			else if (g_SpecialN >= get_pcvar_num(g_pSpecialMax))
				ls_tell(id, print_team_default, "JB_TAG", "JB_SPECIAL_CAP", get_pcvar_num(g_pSpecialMax))
			else
				start_special(item == 13 ? SD_WAR : SD_HNS)
		}
		case 8:
		{
			new target, body
			get_user_aiming(id, target, body, 3000)
			if (target >= 1 && target <= g_MaxPlayers && is_user_alive(target) && get_user_team(target) == T_TEAM)
				make_rebel(target, "the warden says so")
		}
	}
}

rules(id)
{
	ls_tell(id, print_team_default, "JB_TAG", "JB_RULES_1")
	ls_tell(id, print_team_default, "JB_TAG", "JB_RULES_2")
	ls_tell(id, print_team_default, "JB_TAG", "JB_RULES_SIMON")
	ls_tell(id, print_team_default, "JB_TAG", "JB_RULES_3")
}

/* ---- HUD, helpers -------------------------------------------------------------------------- */

public task_hud()
{
	if (!get_pcvar_num(g_pOn) || !g_Day)
		return
	new rebels[96], n, total
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_alive(id) && g_Rebel[id])
			total++
	for (new id = 1; id <= g_MaxPlayers && n < 4; id++)
		if (is_user_alive(id) && g_Rebel[id])
		{
			new name[20]
			get_user_name(id, name, charsmax(name))
			format(rebels, charsmax(rebels), "%s%s%s", rebels, n ? ", " : "", name)
			n++
		}
	if (total > n)
		format(rebels, charsmax(rebels), "%s +%d", rebels, total - n)
	new warden[32]
	if (g_Warden && is_user_connected(g_Warden))
		get_user_name(g_Warden, warden, charsmax(warden))
	else
		warden[0] = 0
	set_hudmessage(110, 200, 255, 0.02, 0.2, 0, 0.0, 1.1, 0.0, 0.0, -1)
	// each player's own language
	new line[512], w[48], day[48], order[96], dkey[24]
	if (g_Special)
		copy(dkey, charsmax(dkey), g_Special == SD_WAR ? "JB_HUD_DAY_WARDAY" : "JB_HUD_DAY_HNS")
	else
		copy(dkey, charsmax(dkey), g_Freeday ? "JB_HUD_DAY_FREEDAY" : "JB_HUD_DAY")
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		// a menu on screen (warden's, last request, Game Mode Menu...) sits at the same height:
		// the block steps aside until it's closed
		new om, nm
		if (player_menu_info(p, om, nm) && (om > 0 || nm >= 0))
		{
			ClearSyncHud(p, g_Hud)
			continue
		}
		if (warden[0])
			copy(w, charsmax(w), warden)
		else
			formatex(w, charsmax(w), "%L", p, "JB_HUD_NO_WARDEN")
		if (g_DuelOn)
		{
			new dn[64]
			duel_name(p, g_DuelKind, dn, charsmax(dn))
			ShowSyncHudMsg(p, g_Hud, "%L", p, "JB_HUD_DUEL", g_Day, w, g_Duel[0], g_Duel[1], dn)
			continue
		}
		formatex(order, charsmax(order), "%L", p, ORDER_KEY[g_Order])
		if (g_GameOn == O_REDLIGHT)
			format(order, charsmax(order), "%s - %L", order, p, g_GGreen ? "JB_GREEN" : "JB_RED")
		else if (game_on() && g_GOut)
			format(order, charsmax(order), "%s %L", order, p, ls_pkey(p, "JB_HUD_GAME_OUT", g_GOut), g_GOut)
		formatex(day, charsmax(day), "%L", p, dkey, g_Day)
		formatex(line, charsmax(line), "%L", p, g_CellsOpen ? "JB_HUD_OPEN" : "JB_HUD_SHUT", day, w, order)
		if (n)
			format(line, charsmax(line), "%s^n%L", line, p, "JB_HUD_REBELS", rebels)
		ShowSyncHudMsg(p, g_Hud, "%s", line)
	}
}

ring(const Float:at[3])
{
	message_begin(MSG_BROADCAST, SVC_TEMPENTITY)
	write_byte(TE_BEAMCYLINDER)
	engfunc(EngFunc_WriteCoord, at[0])
	engfunc(EngFunc_WriteCoord, at[1])
	engfunc(EngFunc_WriteCoord, at[2] - 10.0)
	engfunc(EngFunc_WriteCoord, at[0])
	engfunc(EngFunc_WriteCoord, at[1])
	engfunc(EngFunc_WriteCoord, at[2] + 150.0)
	write_short(g_Beam)
	write_byte(0)
	write_byte(0)
	write_byte(12)
	write_byte(8)
	write_byte(0)
	new bool:hot = g_Order == O_RACE || g_Order == O_REDLIGHT || g_DuelOn
	write_byte(hot ? 255 : 80)
	write_byte(200)
	write_byte(hot ? 60 : 255)
	write_byte(200)
	write_byte(0)
	message_end()
}

restore_ff()
{
	if (g_FFSet && g_pFF)
		set_pcvar_num(g_pFF, g_FFWas)
	g_FFSet = false
}

// a dictionary line (JB_) to everyone in chat, each in their own language; #KEY# values
// (an order, a duel, a reason) are translated too (ls_expand)
say_all(const key[], any:...)
{
	new tmpl[384], text[384], tag[48]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		if (!ls_lookup(tmpl, charsmax(tmpl), key, p))
			copy(tmpl, charsmax(tmpl), key)
		vformat(text, charsmax(text), tmpl, 2)
		ls_expand(p, text, charsmax(text))
		ls_lookup(tag, charsmax(tag), "JB_TAG", p)
		ls_chat_split(p, tag, text)
	}
}

// the same with a count: base_ONE/_FEW/_MANY/_OTHER by each player's language (ls_pkey); the
// count goes in the arguments too where the text shows it
say_all_n(const base[], n, any:...)
{
	new tmpl[384], text[384], tag[48]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_connected(p) || is_user_bot(p))
			continue
		new key[48]
		copy(key, charsmax(key), ls_pkey(p, base, n))
		if (!ls_lookup(tmpl, charsmax(tmpl), key, p))
			copy(tmpl, charsmax(tmpl), key)
		vformat(text, charsmax(text), tmpl, 3)
		ls_expand(p, text, charsmax(text))
		ls_lookup(tag, charsmax(tag), "JB_TAG", p)
		ls_chat_split(p, tag, text)
	}
}

// the warden calls out a move in a game (a JB_ key): in chat with his name, and big on screen
warden_call(const key[])
{
	new who[32]
	if (g_Warden && is_user_connected(g_Warden))
		get_user_name(g_Warden, who, charsmax(who))
	else
		copy(who, charsmax(who), "#JB_THE_PRISON#")
	say_all("JB_ORDER_BY", who, fmt("#%s#", key))
	big_call(255, 220, 80, key)
}

// the words for a reason or how something happened, as #KEY# for say_all (logs keep English)
why_key(const why[])
{
	static const EN[][] = { "picked", "took over", "claimed", "opened the cells", "hit a guard", "picked up a gun",
		"out of last requests", "left the cells", "moved off", "didn't follow", "didn't go", "lost the race", "the warden says so",
		"went into the armory", "went into the control room", "broke a vent", "did it without Simon says",
		"didn't do what Simon said", "last to jump", "last to stand up", "moved on red light", "last to the ring",
		"last to crouch", "didn't do it", "found" }
	static const KEY[][] = { "JB_HOW_PICKED", "JB_HOW_TOOK_OVER", "JB_HOW_CLAIMED", "JB_WHY_OPENED_CELLS", "JB_WHY_HIT_GUARD", "JB_WHY_GUN",
		"JB_WHY_OUT_OF_LR", "JB_WHY_LEFT_CELLS", "JB_WHY_MOVED", "JB_WHY_DIDNT_FOLLOW", "JB_WHY_DIDNT_GO", "JB_WHY_LOST_RACE", "JB_WHY_WARDEN_SAYS",
		"JB_WHY_ARMORY", "JB_WHY_CONTROL", "JB_WHY_VENT", "JB_WHY_FOOLED",
		"JB_WHY_MISSED", "JB_WHY_LAST_JUMP", "JB_WHY_LAST_STAND", "JB_WHY_RED", "JB_WHY_RL_LAST",
		"JB_WHY_LAST_CROUCH", "JB_WHY_DIDNT_DO", "JB_WHY_FOUND" }
	static out[48]
	for (new i = 0; i < sizeof EN; i++)
		if (equal(why, EN[i]))
		{
			formatex(out, charsmax(out), "#%s#", KEY[i])
			return out
		}
	copy(out, charsmax(out), why)
	return out
}

jlog(const fmt[], any:...)
{
	if (!get_pcvar_num(g_pLog))
		return
	new msg[256]
	vformat(msg, charsmax(msg), fmt, 2)
	log_to_file("jailbreak.log", "JB %.1f %s", get_gametime(), msg)
}

public cmd_info()
{
	new name[64], cls[32]
	server_print("Jailbreak: day %d, warden %d, order %s, cells %s (%s)", g_Day, g_Warden, ORDER_ID[g_Order], g_CellsOpen ? "open" : "shut", OPEN_ID[g_OpenHow])
	server_print("  %d T spawns, %d cell doors, %d spots, mesh %d", g_TSpawnN, g_CellDoorN, g_SpotN, g_Mesh)
	for (new i = 0; i < g_CellBtnN; i++)
	{
		new Float:c[3]
		ent_center(g_CellBtn[i], c)
		pev(g_CellBtn[i], pev_classname, cls, charsmax(cls))
		pev(g_CellBtn[i], pev_target, name, charsmax(name))
		server_print("  cell button %d: %s -> %s at %.0f %.0f %.0f", g_CellBtn[i], cls, name, c[0], c[1], c[2])
	}
	server_print("  guns %d, equip triggers %d, vents %d", g_GunsN, g_EquipN, g_VentN)
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_connected(id))
		{
			new Float:o[3]
			pev(id, pev_origin, o)
			new w[32], wn, wl[64]
			if (is_user_alive(id))
				get_user_weapons(id, w, wn)
			for (new i = 0; i < wn; i++)
				format(wl, charsmax(wl), "%s%d,", wl, w[i])
			server_print("  %2d %-20n team %d %s%s plan %s fk %d at %.0f %.0f %.0f hp %d ap %d w %s", id, id, get_user_team(id), is_user_alive(id) ? "alive" : "dead",
				g_Rebel[id] ? " REBEL" : "", PLAN_ID[g_Plan[id]], g_Freekills[id], o[0], o[1], o[2], get_user_health(id), get_user_armor(id), wl)
		}
	return PLUGIN_HANDLED
}

// jb_order <menu item 0-8> [x y z]: an order from the warden as a person gives it (tests: the bot
// warden stops giving its own; the item numbers are the warden menu's)
public cmd_order()
{
	if (!g_Warden || !is_user_alive(g_Warden))
	{
		server_print("no warden")
		return PLUGIN_HANDLED
	}
	g_WardenBot = false
	new a[16], item
	read_argv(1, a, charsmax(a))
	item = str_to_num(a)
	if (read_argc() >= 5 && (item == 4 || item == 5 || item == 10))
	{
		new Float:at[3]
		for (new k = 0; k < 3; k++)
		{
			read_argv(2 + k, a, charsmax(a))
			at[k] = str_to_float(a)
		}
		set_order(item == 4 ? O_GOTO : (item == 5 ? O_RACE : O_REDLIGHT), g_Warden, at)
	}
	else
		order_cmd(g_Warden, item)
	server_print("order %s", ORDER_ID[g_Order])
	return PLUGIN_HANDLED
}

// jb_lastone: every prisoner but one (an obeying one) slain - a last request straight away (tests)
public cmd_lastone()
{
	new keep
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (obeying(id))
		{
			keep = id
			break
		}
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (id != keep && is_user_alive(id) && get_user_team(id) == T_TEAM)
			user_kill(id, 1)
	server_print("last one %d", keep)
	return PLUGIN_HANDLED
}

// jb_killwarden: the warden slain (tests: the takeover, the auto-freeday)
public cmd_killwarden()
{
	if (g_Warden && is_user_alive(g_Warden))
		user_kill(g_Warden, 1)
	return PLUGIN_HANDLED
}

public cmd_equip()
{
	new a[8]
	read_argv(1, a, charsmax(a))
	new id = str_to_num(a)
	if (!is_user_alive(id))
		return PLUGIN_HANDLED
	task_equip(TASK_EQUIP + id)
	new w[32], wn
	get_user_weapons(id, w, wn)
	server_print("equip %d: %d weapons, first %d, armor %d", id, wn, w[0], get_user_armor(id))
	return PLUGIN_HANDLED
}

// jb_route <player> <x> <y> <z>: the nav route from where that player stands (tests)
public cmd_route()
{
	new a[16], Float:from[3], Float:to[3], Float:pts[96]
	read_argv(1, a, charsmax(a))
	new id = str_to_num(a)
	if (!is_user_alive(id) || g_NoNav)
		return PLUGIN_HANDLED
	pev(id, pev_origin, from)
	for (new k = 0; k < 3; k++)
	{
		read_argv(2 + k, a, charsmax(a))
		to[k] = str_to_float(a)
	}
	new n = botnav_route(from, to, pts, 32)
	server_print("route %d points from %.0f %.0f %.0f", n, from[0], from[1], from[2])
	for (new i = 0; i < n; i++)
		server_print("  %.0f %.0f %.0f", pts[i * 3], pts[i * 3 + 1], pts[i * 3 + 2])
	return PLUGIN_HANDLED
}

public client_disconnected(id)
{
	g_Freekills[id] = 0
	g_FkMove[id] = false
	g_Rebel[id] = false
	if (id == g_Warden)
		warden_gone()
	if (g_DuelOn && (id == g_Duel[0] || id == g_Duel[1]))
		end_duel(id == g_Duel[0] ? g_Duel[1] : g_Duel[0], "left")
	// (one prisoner fewer may leave the last one: once this one's really gone)
	set_task(0.5, "task_check_lr")
}

public task_check_lr()
	check_lr()


/* ---- spoken orders (round 4) ---------------------------------------------------------------
   gm_botchat reads what the warden says or types (jail_line there) and calls jb_spoken; what people
   ask a bot warden comes through jb_ask. Orders for some of the prisoners ("you two", a name) are
   each one's own (g_Own); the rest keep everyone's. */

// what this prisoner's been told, where, and the number it goes by
eff(id)
	return g_Own[id] >= 0 ? g_Own[id] : g_Order

eff_ser(id)
	return g_Own[id] >= 0 ? g_OwnSer[id] : g_OrderSerial

eff_pos(id, Float:out[3])
{
	if (eff(id) == O_LINEUP)
		out = g_LinePos[id]
	else if (g_Own[id] >= 0)
		out = g_OwnPos[id]
	else
		out = g_OrderPos
}

own_order(id, order)
{
	g_Own[id] = order
	g_OwnAt[id] = get_gametime()
	g_OwnSer[id] = ++g_SerN
	g_OutSince[id] = 0.0
	g_WayAt[id] = 0.0
	g_WayWas[id] = 0.0
	pev(id, pev_origin, g_StayAt[id])
	obey_soon(id)
}

// A bot told something new: what it was doing ends, and it's at it after a moment (a quarter second to
// a second, now and then a slow one), not at the next look round
obey_soon(id)
{
	if (!is_user_connected(id) || !is_user_bot(id))
		return
	pose_clear(id)
	g_React[id] = random_float(0.2, 0.75)
	if (!g_NoPeople && people_get(id, "temper") == 2)
		g_React[id] += 0.2
	if (random_num(1, 100) <= 7)
		g_React[id] += random_float(0.4, 1.0)
	remove_task(TASK_OBEY + id)
	set_task(g_React[id] + 0.02, "task_obey", TASK_OBEY + id)
}

public task_obey(task)
{
	new id = task - TASK_OBEY
	if (!g_Live || !is_user_alive(id) || get_user_team(id) != T_TEAM || (g_DuelOn && (id == g_Duel[0] || id == g_Duel[1])))
		return
	if (!g_Rebel[id])
		prisoner_bot(id, get_gametime())
}

// Told to be somewhere, and it isn't
bool:far_off(id, ord, const Float:me[3], const Float:to[3])
{
	switch (ord)
	{
		case O_GOTO, O_RACE: return get_distance_f(me, g_ToCells && ord == O_GOTO && g_SpawnAt[id][0] != 0.0 ? g_SpawnAt[id] : to) > 260.0
		case O_LINEUP: return !g_LineIn[id] && get_distance_f(me, to) > 150.0
		case O_FOLLOW:
		{
			new Float:w[3]
			if (g_OrderByBot)
				return get_distance_f(me, to) > 400.0
			if (!g_Warden || !is_user_alive(g_Warden))
				return false
			pev(g_Warden, pev_origin, w)
			return get_distance_f(me, w) > 300.0
		}
	}
	return false
}

bool:step_aside(id, const Float:me[3])
{
	if (!g_Mesh)
		return false
	new n = botnav_area_count(), Float:c[3], Float:at[3], Float:bd = 9999.0
	for (new i = 0; i < n; i++)
	{
		botnav_area(i, c)
		if (floatabs(c[2] + 20.0 - me[2]) > 90.0)
			continue
		new Float:d = get_distance_f(c, me)
		if (d < 70.0 || d > 420.0)
			continue
		d += random_float(0.0, 250.0)
		if (d < bd)
		{
			bd = d
			at = c
		}
	}
	if (bd > 9998.0)
		return false
	at[2] += 20.0
	lsbot_freeze(id, 0.0)
	lsbot_go_to(id, at, 99, 1.8, 30.0)
	g_HopUntil[id] = get_gametime() + 0.8
	return true
}

// One of them says so, now and then, to a person's order
say_obey(by)
{
	new Float:now = get_gametime()
	if (!by || g_OrderByBot || g_NoChat || now < g_ObeySaid || random_num(0, 3) == 0)
		return
	new list[32], n
	for (new id = 1; id <= g_MaxPlayers; id++)
		if (is_user_bot(id) && obeying(id) && g_PlanSince[id] == 0.0)
			list[n++] = id
	if (!n)
		return
	g_ObeySaid = now + random_float(5.0, 9.0)
	botchat_say_now(list[random(n)], "jb_obey", by, false)
}

pose_clear(id)
{
	if (g_Face[id] && is_user_alive(id) && is_user_bot(id))
		server_cmd("ls_bot %d lookat 0 0 0 0.01", id)
	g_Face[id] = 0
	g_HoldDuck[id] = false
	g_JumpUntil[id] = 0.0
	g_HopUntil[id] = 0.0
	g_Pose[id] = 0
	remove_task(TASK_POSE + id)
	remove_task(TASK_ACT + id)
}

// Where it faces: away from the warden, at him, up, down
face_bot(id)
{
	new Float:o[3], Float:w[3], Float:dx, Float:dy
	pev(id, pev_origin, o)
	if (g_Warden && is_user_alive(g_Warden))
	{
		pev(g_Warden, pev_origin, w)
		dx = w[0] - o[0]
		dy = w[1] - o[1]
	}
	new Float:len = floatsqroot(dx * dx + dy * dy)
	if (len < 1.0)
	{
		dx = 1.0
		len = 1.0
	}
	new Float:s = 100.0 / len * (g_Face[id] == A_AWAY ? -1.0 : 1.0)
	o[0] += dx * s
	o[1] += dy * s
	o[2] += g_Face[id] == A_UP ? 250.0 : (g_Face[id] == A_DOWN ? -120.0 : 17.0)
	lsbot_look_at(id, o, 1.4)
}

pose_start(id, act)
{
	g_Pose[id] = act
	g_PoseUntil[id] = get_gametime() + (act == A_SPIN ? 5.0 : 7.0)
	new Float:a[3]
	pev(id, pev_v_angle, a)
	g_PoseYaw[id] = a[1]
	remove_task(TASK_POSE + id)
	set_task(0.2, "task_pose", TASK_POSE + id, _, _, "b")
}

public task_pose(task)
{
	new id = task - TASK_POSE
	if (!is_user_alive(id) || !obeying(id) || get_gametime() > g_PoseUntil[id])
	{
		remove_task(task)
		g_Pose[id] = 0
		g_HoldDuck[id] = false
		return
	}
	if (g_Pose[id] == A_SPIN || random_num(0, 2) == 0)
	{
		new Float:o[3]
		pev(id, pev_origin, o)
		g_PoseYaw[id] += g_Pose[id] == A_SPIN ? 95.0 : random_float(60.0, 140.0)
		o[0] += floatcos(g_PoseYaw[id], degrees) * 200.0
		o[1] += floatsin(g_PoseYaw[id], degrees) * 200.0
		o[2] += 17.0
		lsbot_look_at(id, o, 0.4)
	}
	if (g_Pose[id] == A_DANCE)
	{
		switch (random_num(0, 4))
		{
			case 0, 1: g_HoldDuck[id] = !g_HoldDuck[id]
			case 2: g_HopUntil[id] = get_gametime() + 0.4
		}
	}
}

// Just outside the cells, or by a person's warden who's waiting there
new Float:g_OutAt[3], Float:g_OutWhen, bool:g_OutOk
bool:out_spot(Float:out[3])
{
	new Float:now = get_gametime()
	if (now - g_OutWhen > 5.0 || now < g_OutWhen)
	{
		g_OutWhen = now
		g_OutOk = false
		if (g_Warden && is_user_alive(g_Warden) && !g_WardenBot)
		{
			pev(g_Warden, pev_origin, g_OutAt)
			new Float:d = get_distance_f(g_OutAt, g_DoorAt)
			if (d < 900.0 && floatabs(g_OutAt[2] - g_DoorAt[2]) < 100.0)
				g_OutOk = true
		}
		if (!g_OutOk && g_Mesh)
			g_OutOk = nearest_area_out(g_DoorAt, g_OutAt)
	}
	out = g_OutAt
	return g_OutOk
}

// The pool and the yard, for a warden who names them: the floor by the water, the biggest floor
// under the sky
find_places()
{
	new n = botnav_area_count(), Float:c[3], Float:lo[3], Float:hi[3], Float:up[3], Float:best, Float:wet[3], Float:wd = 99999.0
	g_HasPool = g_HasYard = false
	for (new i = 0; i < n; i++)
	{
		new Float:d = botnav_flood_dist(0, i)
		if (d < 0.0 || d > 5000.0)
			continue
		botnav_area(i, c)
		botnav_area_box(i, lo, hi)
		c[2] += 20.0
		if (engfunc(EngFunc_PointContents, c) == CONTENTS_WATER)
		{
			if (d < wd && hi[0] - lo[0] >= 48.0 && hi[1] - lo[1] >= 48.0)
			{
				wd = d
				wet = c
			}
			continue
		}
		new Float:size = (hi[0] - lo[0]) * (hi[1] - lo[1])
		if (size <= best || d < 300.0)
			continue
		up = c
		up[2] += 4000.0
		new tr = create_tr2()
		engfunc(EngFunc_TraceLine, c, up, IGNORE_MONSTERS, 0, tr)
		get_tr2(tr, TR_vecEndPos, up)
		free_tr2(tr)
		if (engfunc(EngFunc_PointContents, up) != CONTENTS_SKY)
			continue
		best = size
		g_Yard = c
		g_HasYard = true
	}
	if (wd > 99998.0)
		return
	new Float:bd = 700.0
	for (new i = 0; i < n; i++)
	{
		if (botnav_flood_dist(0, i) < 0.0)
			continue
		botnav_area(i, c)
		c[2] += 20.0
		new Float:d = get_distance_f(c, wet)
		if (d < bd && engfunc(EngFunc_PointContents, c) != CONTENTS_WATER)
		{
			bd = d
			g_Pool = c
			g_HasPool = true
		}
	}
}

// Where a place is: what it's called on this map, else where the warden's looking - the floor there
// the bots can stand on
where_is(id, place, Float:out[3])
{
	switch (place)
	{
		case JP_ME:
		{
			pev(id, pev_origin, out)
			return
		}
		case JP_CELLS:
		{
			out = g_CellAt
			return
		}
		case JP_POOL:
			if (g_HasPool)
			{
				out = g_Pool
				return
			}
		case JP_YARD:
			if (g_HasYard)
			{
				out = g_Yard
				return
			}
		case JP_ARMORY:
			for (new z = 0; z < g_ZoneN; z++)
				if (g_ZoneKind[z] == Z_ARMORY)
				{
					out = g_Zone[z]
					return
				}
	}
	aim_floor(id, out)
}

aim_floor(id, Float:out[3])
{
	new Float:eye[3], Float:at[3], ia[3], Float:p[3]
	pev(id, pev_origin, eye)
	get_user_origin(id, ia, 3)
	IVecFVec(ia, at)
	if (!g_Mesh)
	{
		out = at
		out[2] += 16.0
		return
	}
	// (back from a wall or a ceiling towards him till there's floor)
	for (new k = 0; k <= 8; k++)
	{
		new Float:f = float(k) * 0.06 + (k ? 0.02 : 0.0)
		for (new c = 0; c < 3; c++)
			p[c] = at[c] + (eye[c] - at[c]) * f
		p[2] += 10.0
		new Float:dn[3]
		dn = p
		dn[2] -= 400.0
		new tr = create_tr2()
		engfunc(EngFunc_TraceLine, p, dn, IGNORE_MONSTERS, id, tr)
		get_tr2(tr, TR_vecEndPos, dn)
		free_tr2(tr)
		dn[2] += 18.0
		if (botnav_area_at(dn) >= 0)
		{
			out = dn
			return
		}
	}
	new n = botnav_area_count(), Float:c[3], Float:bd = 700.0
	out = at
	for (new i = 0; i < n; i++)
	{
		if (botnav_flood_dist(0, i) < 0.0)
			continue
		botnav_area(i, c)
		new Float:d = get_distance_f(c, at)
		if (d < bd)
		{
			bd = d
			out = c
			out[2] += 20.0
		}
	}
}

// A row in front of the warden, or along the wall he's looking at: a place for each of them
line_spots(id, place, who)
{
	new Float:o[3], Float:ang[3], Float:fwd[3], Float:right[3], Float:mid[3], Float:back[3], Float:at[3], Float:nrm[3], Float:eye[3]
	pev(id, pev_origin, o)
	pev(id, pev_v_angle, ang)
	ang[0] = 0.0
	angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
	angle_vector(ang, ANGLEVECTOR_RIGHT, right)
	new tr = create_tr2()
	eye = o
	eye[2] += 17.0
	for (new k = 0; k < 3; k++)
		at[k] = eye[k] + fwd[k] * 900.0
	engfunc(EngFunc_TraceLine, eye, at, IGNORE_MONSTERS, id, tr)
	new Float:frac
	get_tr2(tr, TR_flFraction, frac)
	get_tr2(tr, TR_vecEndPos, at)
	get_tr2(tr, TR_vecPlaneNormal, nrm)
	new Float:dist = frac * 900.0
	if (place == JP_WALL && frac < 1.0 && floatabs(nrm[2]) < 0.3)
	{
		// along the wall, a step off it
		for (new k = 0; k < 2; k++)
			mid[k] = at[k] + nrm[k] * 36.0
		mid[2] = o[2]
		right[0] = -nrm[1]
		right[1] = nrm[0]
		back = nrm
	}
	else
	{
		new Float:d = floatclamp(dist - 60.0, 90.0, 220.0)
		for (new k = 0; k < 3; k++)
		{
			mid[k] = o[k] + fwd[k] * d
			back[k] = fwd[k]
		}
	}
	right[2] = 0.0
	new list[32], n
	for (new p = 1; p <= g_MaxPlayers; p++)
		if (obeying(p) && (!who || (who & (1 << (p & 31)))))
			list[n++] = p
	new Float:slot[32][3], sn
	// (in front of him; no room there, to a side or behind)
	for (new turn = 0; turn < 4 && sn < n; turn++)
	{
		if (turn)
		{
			new Float:d[3]
			d = ang
			d[1] = ang[1] + (turn == 1 ? 90.0 : (turn == 2 ? -90.0 : 180.0))
			angle_vector(d, ANGLEVECTOR_FORWARD, fwd)
			angle_vector(d, ANGLEVECTOR_RIGHT, right)
			for (new k = 0; k < 3; k++)
			{
				mid[k] = o[k] + fwd[k] * 110.0
				back[k] = fwd[k]
			}
		}
		for (new row = 0; row < 4 && sn < n; row++)
			for (new i = 0; i < 18 && sn < n; i++)
			{
				new Float:side = float((i + 1) / 2) * (i % 2 ? 52.0 : -52.0), Float:p[3], Float:dn[3]
				for (new k = 0; k < 3; k++)
					p[k] = mid[k] + right[k] * side + back[k] * 56.0 * float(row)
				p[2] += 10.0
				// (nothing between, floor under it, not on another's)
				engfunc(EngFunc_TraceLine, eye, p, IGNORE_MONSTERS, id, tr)
				get_tr2(tr, TR_flFraction, frac)
				if (frac < 1.0)
					continue
				dn = p
				dn[2] -= 140.0
				engfunc(EngFunc_TraceLine, p, dn, IGNORE_MONSTERS, id, tr)
				get_tr2(tr, TR_flFraction, frac)
				get_tr2(tr, TR_vecEndPos, dn)
				if (frac >= 1.0)
					continue
				dn[2] += 20.0
				if (g_Mesh && botnav_area_at(dn) < 0)
					continue
				new bool:near
				for (new k = 0; k < sn && !near; k++)
					near = get_distance_f(slot[k], dn) < 44.0
				if (!near)
					slot[sn++] = dn
			}
	}
	free_tr2(tr)
	// each to the nearest one still free
	new bool:taken[32]
	for (new i = 0; i < n; i++)
	{
		new Float:po[3], best = -1, Float:bd = 99999.0
		pev(list[i], pev_origin, po)
		for (new k = 0; k < sn; k++)
		{
			if (taken[k])
				continue
			new Float:d = get_distance_f(po, slot[k])
			if (d < bd)
			{
				bd = d
				best = k
			}
		}
		if (best >= 0)
		{
			taken[best] = true
			g_LinePos[list[i]] = slot[best]
		}
		else
			g_LinePos[list[i]] = o
		g_LineIn[list[i]] = false
	}
	g_LineLook = mid
}

// The n prisoners nearest where he's looking, else nearest him (bits)
aimed_at(id, n)
{
	new Float:eye[3], Float:ang[3], Float:fwd[3], Float:p[3], bits
	pev(id, pev_origin, eye)
	eye[2] += 17.0
	pev(id, pev_v_angle, ang)
	angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
	for (new k = 0; k < n; k++)
	{
		new best, Float:bd = 0.75
		for (new t = 1; t <= g_MaxPlayers; t++)
		{
			if (!is_user_alive(t) || get_user_team(t) != T_TEAM || (bits & (1 << (t & 31))))
				continue
			pev(t, pev_origin, p)
			new Float:d[3]
			for (new c = 0; c < 3; c++)
				d[c] = p[c] - eye[c]
			new Float:len = vector_length(d)
			if (len > 1500.0 || len < 1.0)
				continue
			new Float:dot = (d[0] * fwd[0] + d[1] * fwd[1] + d[2] * fwd[2]) / len
			if (dot > bd)
			{
				bd = dot
				best = t
			}
		}
		if (!best)
		{
			new Float:nd = 1000.0
			for (new t = 1; t <= g_MaxPlayers; t++)
			{
				if (!obeying(t) || (bits & (1 << (t & 31))))
					continue
				pev(t, pev_origin, p)
				if (get_distance_f(p, eye) < nd)
				{
					nd = get_distance_f(p, eye)
					best = t
				}
			}
		}
		if (best)
			bits |= 1 << (best & 31)
	}
	return bits
}

// jb_spoken (gm_botchat): someone's order in words. 1: taken
public jb_spoken(id, kind, place, flags, who, not, secs)
{
	if (!get_pcvar_num(g_pOn) || !g_Live || !is_user_alive(id) || get_user_team(id) != CT_TEAM)
		return 0
	if (kind >= JG_COVER)
		return guards_told(id, kind, place, flags, who)
	if (id != g_Warden || g_DuelOn || g_Special == SD_WAR)
		return 0
	new Float:now = get_gametime()
	if (kind == JO_GO)
	{
		if (!g_Arm[0] || now > g_ArmUntil)
			return 0
		kind = g_Arm[0]
		place = g_Arm[1]
		flags = g_Arm[2]
		who = g_Arm[3]
		not = g_Arm[4]
		g_Arm[0] = 0
		remove_task(TASK_LATER)
		return spoken_do(id, kind, place, flags, who, not)
	}
	if (flags & (JF_ONE | JF_TWO | JF_THREE))
	{
		new n = flags & JF_ONE ? 1 : (flags & JF_TWO ? 2 : 3)
		new bits = aimed_at(id, n)
		if (!bits)
			return 0
		who |= bits
	}
	if ((flags & JF_ARM) || secs > 0)
	{
		g_Arm[0] = kind
		g_Arm[1] = place
		g_Arm[2] = flags & ~(JF_ARM | JF_ONE | JF_TWO | JF_THREE)
		g_Arm[3] = who
		g_Arm[4] = not
		g_Arm[5] = id
		g_ArmUntil = now + 60.0
		remove_task(TASK_LATER)
		if (secs > 0)
			set_task(float(secs), "task_later", TASK_LATER)
		else
			say_all("JB_READY", id)
		g_LastOrderAt = now
		jlog("spoken_arm kind %d secs %d", kind, secs)
		return 1
	}
	return spoken_do(id, kind, place, flags, who, not)
}

public task_later()
{
	if (g_Arm[0] && g_Arm[5] == g_Warden && is_user_alive(g_Warden))
		jb_spoken(g_Warden, JO_GO, 0, 0, 0, 0, 0)
}

bool:moves_them(kind)
	return kind == JO_COME || kind == JO_GOTO || kind == JO_OUT || kind == JO_CELLS || kind == JO_LINEUP || kind == JO_FOLLOW || kind == JO_STAY || kind == JO_RACE || kind == JO_REACT

spoken_do(id, kind, place, flags, who, not)
{
	new Float:now = get_gametime(), Float:at[3]
	// (the line's second order: once they've done the first)
	if ((flags & JF_WITH) && moves_them(kind) && (g_Order == O_GOTO || g_Order == O_LINEUP) && now - g_OrderAt < 1.0)
	{
		g_Next[0] = kind
		g_Next[1] = place
		g_Next[2] = flags & ~JF_WITH
		g_Next[3] = who
		g_Next[4] = not
		g_Next[5] = id
		g_NextAt = now
		return 1
	}
	g_LastOrderAt = now
	g_OrderByBot = false
	jlog("spoken kind %d place %d flags %d who %d not %d t %.1f", kind, place, flags, who, not, now - g_RoundStart)
	if (kind >= JO_CROUCH && kind <= JO_DROP)
		return pose_told(id, kind, flags, who, not)
	switch (kind)
	{
		case JO_OPEN:
		{
			if (!g_CellsOpen)
				open_cells(id, OPEN_MENU)
			return 1
		}
		case JO_WARDAY, JO_HNSDAY:
		{
			order_cmd(id, kind == JO_WARDAY ? 13 : 14)
			return 1
		}
		case JO_STOP:
		{
			if (game_on())
				end_game(true)
			return spoken_do(id, JO_STAY, 0, 0, who, not)
		}
		case JO_CANCEL:
		{
			if (game_on())
				end_game(true)
			set_order(O_NONE, id, Float:{0.0, 0.0, 0.0})
			return 1
		}
		case JO_RED, JO_GREEN:
		{
			if (g_GameOn != O_REDLIGHT)
				return 0
			if (g_GGreen != (kind == JO_GREEN))
			{
				g_GNext = now
				redlight_tick(now)
			}
			// (he's calling it himself: no switch on its own for a while)
			if (g_GameOn == O_REDLIGHT)
				g_GNext = now + 15.0
			return 1
		}
		case JO_KOS:
		{
			new n
			for (new t = 1; t <= g_MaxPlayers; t++)
				if ((who & (1 << (t & 31))) && is_user_alive(t) && get_user_team(t) == T_TEAM)
				{
					make_rebel(t, "the warden says so")
					n++
				}
			return n ? 1 : 0
		}
		case JO_SIMON:
		{
			set_order(O_SIMON, id, Float:{0.0, 0.0, 0.0})
			return 1
		}
		case JO_HIDE:
		{
			if (!g_CellsOpen)
				open_cells(id, OPEN_MENU)
			set_order(O_HIDE, id, Float:{0.0, 0.0, 0.0})
			return 1
		}
		case JO_BOX:
		{
			set_order(O_BOX, id, Float:{0.0, 0.0, 0.0}, two_or_more(who))
			return 1
		}
		case JO_REDLIGHT, JO_RACE:
		{
			where_is(id, place, at)
			set_order(kind == JO_RACE ? O_RACE : O_REDLIGHT, id, at, kind == JO_RACE ? two_or_more(who) : 0)
			if (kind == JO_RACE && (flags & JF_FIRST))
				g_GFirst = true
			return 1
		}
		case JO_REACT:
		{
			set_order(O_REACT, id, Float:{0.0, 0.0, 0.0}, two_or_more(who))
			// (the move was named: that's the call)
			if (place)
			{
				g_GAct = flags & JF_CROUCH ? A_CROUCH : A_JUMP
				g_GNext = now + 0.1
			}
			g_GFirst = (flags & JF_FIRST) != 0
			return 1
		}
	}
	// the rest: everyone, or the ones named
	new order = O_NONE
	switch (kind)
	{
		case JO_FREEDAY:
		{
			order = O_FREEDAY
			if (!who && !g_CellsOpen)
				open_cells(id, OPEN_MENU)
		}
		case JO_STAY: order = O_STAY
		case JO_FOLLOW:
		{
			order = O_FOLLOW
			pev(id, pev_origin, at)
		}
		case JO_COME:
		{
			order = O_GOTO
			pev(id, pev_origin, at)
		}
		case JO_GOTO:
		{
			order = O_GOTO
			where_is(id, place, at)
		}
		case JO_OUT:
		{
			order = O_GOTO
			if (!g_CellsOpen)
				open_cells(id, OPEN_MENU)
			g_OutWhen = 0.0
			if (!out_spot(at))
				pev(id, pev_origin, at)
		}
		case JO_CELLS:
		{
			order = g_CellsOpen ? O_GOTO : O_CELLS
			at = g_CellAt
		}
		case JO_LINEUP:
		{
			order = O_LINEUP
			line_spots(id, place, who)
			at = g_LineLook
		}
		default: return 0
	}
	if (!who)
	{
		set_order(order, id, at, 0, not)
		jlog("spoken_at %.0f %.0f %.0f", at[0], at[1], at[2])
		if (kind == JO_CELLS)
			g_ToCells = true
		return 1
	}
	new n, names[64]
	for (new t = 1; t <= g_MaxPlayers; t++)
	{
		if (!(who & (1 << (t & 31))) || !obeying(t))
			continue
		g_OwnPos[t] = kind == JO_CELLS && g_SpawnAt[t][0] != 0.0 ? g_SpawnAt[t] : at
		own_order(t, order)
		if (n < 3)
		{
			new name[32]
			get_user_name(t, name, charsmax(name))
			format(names, charsmax(names), "%s%s%s", names, n ? ", " : "", name)
		}
		if (!is_user_bot(t))
			client_print(t, print_center, "%L", t, ORDER_KEY[order])
		n++
	}
	if (!n)
		return 0
	new by[32]
	get_user_name(id, by, charsmax(by))
	say_all("JB_ORDER_FOR", by, names, fmt("#%s#", ORDER_KEY[order]))
	say_obey(id)
	return 1
}

// (a game's who: two at least, else everyone)
two_or_more(who)
{
	new n
	for (new t = 1; t <= g_MaxPlayers; t++)
		if ((who & (1 << (t & 31))) && obeying(t))
			n++
	return n >= 2 ? who : 0
}

first_won(id)
{
	jlog("first_won %d", id)
	say_all("JB_FIRST_WON", id)
}

// "Crouch", "jump", "face the wall": what they do where they are. In Simon Says it's a call
pose_told(id, kind, flags, who, not)
{
	static const ACTS[] = { A_CROUCH, A_STAND, A_JUMP, A_SPIN, A_DANCE, A_AWAY, A_LOOK, A_UP, A_DOWN, A_LOWER }
	static const KEYS[][] = { "JB_PLAIN_CROUCH", "JB_PLAIN_STAND", "JB_PLAIN_JUMP", "JB_ACT_SPIN", "JB_ACT_DANCE", "JB_ACT_AWAY", "JB_ACT_LOOK",
		"JB_ACT_UP", "JB_ACT_DOWN", "JB_ACT_DROP" }
	new act = ACTS[kind - JO_CROUCH], Float:now = get_gametime(), bool:said = (flags & JF_SIMON) != 0
	if (said && g_GameOn != O_SIMON)
		set_order(O_SIMON, id, Float:{0.0, 0.0, 0.0})
	if (g_GameOn == O_SIMON)
	{
		g_SimonMan = true
		g_GNext = now + 45.0
		if (act <= A_JUMP)
		{
			static const SAID[][] = { "JB_SIMON_CROUCH", "JB_SIMON_STAND", "JB_SIMON_JUMP" }
			g_GSaid = said
			g_GAct = act
			g_GStep = 1
			g_GCmdAt = now
			warden_call(said ? SAID[act] : KEYS[act])
			jlog("simon_cmd man act %d said %d", act, said)
			bots_react(act, said, false)
			return 1
		}
		if (!said)
			return 1
	}
	else if (!(flags & JF_WITH) && !game_on())
	{
		// (they stop for it, unless they're standing as told)
		if (who)
		{
			for (new t = 1; t <= g_MaxPlayers; t++)
				if ((who & (1 << (t & 31))) && obeying(t) && eff(t) != O_STAY && eff(t) != O_LINEUP && eff(t) != O_CELLS)
					own_order(t, O_STAY)
		}
		else if (g_Order != O_STAY && g_Order != O_LINEUP && g_Order != O_CELLS)
			set_order(O_STAY, id, Float:{0.0, 0.0, 0.0}, 0, not)
	}
	new bool:any
	for (new t = 1; t <= g_MaxPlayers; t++)
	{
		if (!obeying(t) || (who && !(who & (1 << (t & 31)))) || (not & (1 << (t & 31))))
			continue
		any = true
		if (!is_user_bot(t) || g_PlanSince[t] > 0.0)
			continue
		new a = act == A_JUMP && (flags & JF_LONG) ? A_HOP : act
		// (a moment; after the stop it was just told to make)
		bot_act_in(t, a, bot_reaction(t) * 0.8 + (g_Sent[t] != eff_ser(t) ? g_React[t] * 0.6 : 0.0))
	}
	if (!any)
		return 0
	warden_call(KEYS[kind - JO_CROUCH])
	say_obey(id)
	return 1
}

// (each half second) the line's second order
spoken_tick(Float:now)
{
	if (!g_Next[0])
		return
	new id = g_Next[5]
	if (id != g_Warden || !is_user_alive(id) || (g_Order != O_GOTO && g_Order != O_LINEUP))
	{
		g_Next[0] = 0
		return
	}
	new n, there, Float:o[3], Float:to[3]
	for (new t = 1; t <= g_MaxPlayers; t++)
		if (obeying(t))
		{
			n++
			pev(t, pev_origin, o)
			eff_pos(t, to)
			if (get_distance_f(o, to) < 260.0)
				there++
		}
	if (n && there * 10 < n * 7 && now - g_NextAt < 20.0)
		return
	new kind = g_Next[0], place = g_Next[1], flags = g_Next[2], who = g_Next[3], not = g_Next[4]
	g_Next[0] = 0
	spoken_do(id, kind, place, flags, who, not)
}

/* ---- a person's orders to the guard bots ---- */

// No shooting him now: "hold your fire", and he has no gun and hasn't hit a guard just now
bool:spared(id)
	return g_HoldFire > get_gametime() && !has_gun(id) && get_gametime() - g_HitGuardAt[id] > 10.0

guards_told(id, kind, place, flags, who)
{
	new list[32], n, Float:at[3], Float:now = get_gametime(), named
	for (new g = 1; g <= g_MaxPlayers; g++)
		if ((who & (1 << (g & 31))) && is_user_alive(g) && get_user_team(g) == CT_TEAM)
			named |= 1 << (g & 31)
	// (the warden bot runs its own show: it isn't told where to stand)
	for (new g = 1; g <= g_MaxPlayers; g++)
		if (g != id && is_user_alive(g) && is_user_bot(g) && get_user_team(g) == CT_TEAM && g != g_Warden && (!named || (named & (1 << (g & 31)))))
			list[n++] = g
	if (!n)
		return 0
	jlog("guards_told kind %d place %d by %d n %d", kind, place, id, n)
	new talker = list[random(n)]
	switch (kind)
	{
		case JG_HOLDFIRE:
		{
			g_HoldFire = now + 30.0
			g_KillWho = 0
		}
		case JG_KILL:
		{
			// (only ever one who's kill on sight: a person who isn't stays off limits)
			new want, Float:o[3], Float:p[3], Float:bd = 99999.0, bool:wrong
			new pick = who & ~named
			if (!pick && (flags & JF_ONE))
				pick = aimed_at(id, 1)
			pev(id, pev_origin, o)
			for (new t = 1; t <= g_MaxPlayers; t++)
			{
				if (!is_user_alive(t) || get_user_team(t) != T_TEAM || (pick && !(pick & (1 << (t & 31)))))
					continue
				if (!g_Rebel[t])
				{
					wrong = true
					continue
				}
				pev(t, pev_origin, p)
				new Float:d = get_distance_f(o, p)
				if (d < bd)
				{
					bd = d
					want = t
				}
			}
			if (!want)
			{
				if (!g_NoChat)
					botchat_say_now(talker, pick && wrong ? "jb_notkos" : "jb_norebel", id, true)
				return 1
			}
			g_HoldFire = 0.0
			g_KillWho = want
		}
		default:
		{
			if (kind == JG_COVER)
			{
				if (place == JP_CELLS)
					at = g_PostN && g_PostKind[0] == POST_DOORS ? g_Post[0] : g_DoorAt
				else
					where_is(id, place, at)
			}
			else
				pev(id, pev_origin, at)
			for (new i = 0; i < n; i++)
			{
				new g = list[i]
				g_GOrd[g] = kind == JG_FREE ? 0 : kind
				g_GBy[g] = id
				g_GUntil[g] = now + 120.0
				g_SentAt[g] = 0.0
				g_GPos[g] = at
				if (kind == JG_STAY)
					pev(g, pev_origin, g_GPos[g])
				else if (i)
				{
					// (side by side, not on top of each other)
					new Float:p[3]
					p = at
					p[0] += random_float(-110.0, 110.0)
					p[1] += random_float(-110.0, 110.0)
					if (g_Mesh && botnav_area_at(p) >= 0)
						g_GPos[g] = p
				}
			}
		}
	}
	if (!g_NoChat)
		botchat_say_now(talker, "jb_guard_ok", id, true)
	return 1
}

// A guard bot at what a person told it; false: nothing, its own watch
bool:guard_told(id, Float:now)
{
	if (!g_GOrd[id])
		return false
	new by = g_GBy[id]
	if (now > g_GUntil[id] || !is_user_alive(by) || get_user_team(by) != CT_TEAM)
	{
		g_GOrd[id] = 0
		return false
	}
	if (now - g_SentAt[id] < (g_GOrd[id] == JG_FOLLOW ? 0.9 : 2.5))
		return true
	g_SentAt[id] = now
	new Float:o[3], Float:p[3], Float:sp
	pev(id, pev_origin, o)
	if (g_GOrd[id] == JG_FOLLOW)
	{
		pev(by, pev_origin, p)
		lsbot_go_to(id, p, 93, 5.0, 130.0 + float(id * 29 % 60))
		return true
	}
	lsbot_go_to(id, g_GPos[id], 93, 8.0, 50.0)
	if (get_distance_f(o, g_GPos[id]) < 150.0 && obeying_middle(p, sp))
		lsbot_look_at(id, p, 2.6)
	return true
}

/* ---- a bot warden, asked ---- */

// jb_state (gm_botchat): how things stand
public jb_state(what)
{
	switch (what)
	{
		case JS_WARDEN: return g_Live && g_Warden && is_user_alive(g_Warden) ? g_Warden : 0
		case JS_ORDER: return g_Order
		case JS_OPEN: return g_CellsOpen
		case JS_DUEL: return g_DuelOn
		case JS_LIVE: return g_Live && get_pcvar_num(g_pOn)
		case JS_WARDENBOT: return g_WardenBot
		case JS_REBELS, JS_LEFT:
		{
			new n
			for (new id = 1; id <= g_MaxPlayers; id++)
				if (is_user_alive(id) && get_user_team(id) == T_TEAM && (what == JS_LEFT || g_Rebel[id]))
					n++
			return n
		}
	}
	return 0
}

// jb_none (gm_botchat): someone's talking to a warden there isn't
public jb_none(id)
{
	new Float:now = get_gametime()
	if (now < g_NoneSaid[id])
		return
	g_NoneSaid[id] = now + 20.0
	ls_tell(id, print_team_default, "JB_TAG", "JB_NO_WARDEN")
}

// jb_ask (gm_botchat): someone asks the bot warden for something. It decides by who it is and what the
// rules let it: a prisoner may ask, not command; a fellow guard's word counts for more. JR_
public jb_ask(id, what, arg)
{
	new w = g_Warden
	if (!g_Live || !w || !g_WardenBot || !is_user_alive(w))
		return JR_NO
	new bool:guard = get_user_team(id) == CT_TEAM, bool:again = (g_Asked[id] & (1 << what)) != 0
	new warmth = g_NoPeople ? 1 : people_get(w, "warmth"), temper = g_NoPeople ? 1 : people_get(w, "temper")
	new lean = (warmth == 2 ? 20 : (warmth == 0 ? -15 : 0)) + (temper == 0 ? 10 : (temper == 2 ? -15 : 0)) + (guard ? 35 : 0)
	if (again)
		lean -= 40
	if (g_Rebel[id] && !guard)
		lean -= 100
	new bool:busy = g_DuelOn || g_Special != SD_NONE
	new got = JR_NO
	switch (what)
	{
		case JW_REPEAT, JW_ORDER:
		{
			if (what == JW_REPEAT)
			{
				new who[32]
				get_user_name(w, who, charsmax(who))
				say_all("JB_ORDER_BY", who, fmt("#%s#", ORDER_KEY[g_Order]))
			}
			return JR_YES
		}
		case JW_LR:
		{
			if (g_LrOffered == id && obeying(id) && !g_DuelOn)
			{
				if (!is_user_bot(id))
					lr_menu(id)
				got = JR_YES
			}
			return got
		}
		case JW_FREEDAY:
		{
			if (g_Freeday || g_Order == O_FREEDAY)
				return JR_IS
			if (!busy && !game_on() && random_num(1, 100) <= 12 + lean / 2)
			{
				if (!g_CellsOpen)
					open_cells(w, OPEN_MENU)
				set_order(O_FREEDAY, w, Float:{0.0, 0.0, 0.0})
				got = JR_YES
			}
		}
		case JW_OPEN:
		{
			if (g_CellsOpen)
				return JR_IS
			if (random_num(1, 100) <= 50 + lean)
			{
				set_task(random_float(1.0, 2.5), "task_grant_open", TASK_LATER + 1)
				got = JR_YES
			}
		}
		case JW_GAME:
		{
			if (game_on() && g_GameOn == arg)
				return JR_IS
			if (busy || obeying_count() < 2 || !get_pcvar_num(g_pGames))
				return JR_NO
			if (random_num(1, 100) <= 60 + lean)
			{
				g_WantGame = arg
				got = game_on() || !g_CellsOpen ? JR_LATER : JR_YES
				if (got == JR_YES)
				{
					g_NextOrderAt = get_gametime() + random_float(2.5, 4.5)
					// (out of the cells with them first)
					if (g_PlanStep == 0)
						g_PlanStep = 1
					g_Freeday = false
				}
			}
		}
		case JW_STOP:
		{
			if (game_on() && guard)
			{
				end_game(true)
				set_order(O_STAY, w, Float:{0.0, 0.0, 0.0})
				got = JR_YES
			}
		}
	}
	g_Asked[id] |= 1 << what
	jlog("asked %d what %d arg %d guard %d got %d", id, what, arg, guard, got)
	return got
}

public task_grant_open()
{
	if (g_Live && !g_CellsOpen && g_Warden && is_user_alive(g_Warden))
		open_cells(g_Warden, OPEN_MENU)
}

// jb_person: the bot warden stands in for a person (tests: no orders of its own)
public cmd_person()
{
	g_WardenBot = false
	return PLUGIN_HANDLED
}

/* ---- a breakout from the map's plans ------------------------------------------------------ */


// A part of the prisoners' plan: that's its breakout this round, in place of one of its own (true: taken)
bool:tac_take(id)
{
	if (!tac_fetch(id))
		return false
	// (the whole group goes at one moment: the same for each of it this round)
	g_Plan[id] = P_TACTIC
	g_PlanEnt[id] = 0
	g_PlanSince[id] = 0.0
	g_PlanAt[id] = 12.0 + float((g_TacGroup[id] * 7 + g_RoundSerialJb * 13) % 40)
	return true
}

// Its part of the prisoners' plan this round (0: none - gm_jail's own ways, as before)
tac_fetch(id)
{
	g_TacN[id] = 0
	g_TacAt[id] = 0
	g_TacHere[id] = 0.0
	g_TacLeft[id] = 0.0
	new p = get_cvar_pointer("ls_plan_route")
	if (!p || !is_user_bot(id))
		return 0
	// (asked now through the brain's ls_cmd channel, never server_exec: the map change crash)
	if (!ls_brain_now("ls_plan route %d", id))
		return 0
	new r[1024], w[16]
	get_pcvar_string(p, r, charsmax(r))
	new at = argparse(r, 0, w, charsmax(w))
	at = at >= 0 ? argparse(r, at, w, charsmax(w)) : -1
	if (at < 0 || equal(w, "none"))
		return 0
	g_TacGroup[id] = str_to_num(w)
	at = argparse(r, at, w, charsmax(w))
	at = at >= 0 ? argparse(r, at, w, charsmax(w)) : -1
	new n
	while (at >= 0 && n < TAC_STOPS)
	{
		new Float:v[3], bool:ok = true
		for (new k = 0; k < 3 && ok; k++)
		{
			at = argparse(r, at, w, charsmax(w))
			ok = at >= 0
			v[k] = str_to_float(w)
		}
		if (!ok)
			break
		at = argparse(r, at, w, charsmax(w))
		if (at < 0)
			break
		g_TacDo[id][n] = w[0]
		at = argparse(r, at, w, charsmax(w))
		g_TacSecs[id][n] = str_to_float(w)
		g_Tac[id][n] = v
		n++
		if (at < 0)
			break
	}
	// (the first stop is where the group sets off from: the cells)
	g_TacN[id] = n
	g_TacAt[id] = n > 1 ? 1 : 0
	if (n)
		jlog("tactic %d group %d stops %d", id, g_TacGroup[id], n)
	return n
}

// Others of its group still on the way to the stop it's at
bool:tac_others_coming(id)
{
	new Float:o[3]
	for (new i = 1; i <= g_MaxPlayers; i++)
	{
		if (i == id || !is_user_alive(i) || !is_user_bot(i) || get_user_team(i) != T_TEAM || g_Plan[i] != P_TACTIC || g_TacGroup[i] != g_TacGroup[id])
			continue
		pev(i, pev_origin, o)
		if (g_TacAt[i] < g_TacAt[id] || (g_TacAt[i] == g_TacAt[id] && get_distance_f(o, g_Tac[id][g_TacAt[id]]) > 300.0))
			return true
	}
	return false
}

// On along its part: to the stop, then wait for the group, hold there, or on to the next
tac_step(id, const Float:o[3], Float:now)
{
	if (g_TacAt[id] >= g_TacN[id])
	{
		// (the part's done: a rebel like any other from here - the guards are fair game)
		g_Plan[id] = P_STAB
		return
	}
	new k = g_TacAt[id]
	if (g_TacHere[id] <= 0.0)
	{
		if (g_TacLeft[id] <= 0.0)
			g_TacLeft[id] = now
		if (get_distance_f(o, g_Tac[id][k]) < 130.0)
		{
			g_TacHere[id] = now
			jlog("tactic_at %d stop %d", id, k)
		}
		// (45 s on the way and not there - a stop with no way to it, a door shut: on to the next, else
		// the plan's prisoners stood about a whole day)
		else if (now - g_TacLeft[id] > 45.0)
		{
			jlog("tactic_skip %d stop %d off %.0f", id, k, get_distance_f(o, g_Tac[id][k]))
			g_TacHere[id] = now - 1000.0
			g_TacDo[id][k] = 'g'
		}
		else
		{
			lsbot_go_to(id, g_Tac[id][k], 98, 5.0, 60.0)
			return
		}
	}
	new bool:done, Float:secs = g_TacSecs[id][k]
	switch (g_TacDo[id][k])
	{
		case 'w': done = secs > 0.0 ? now - g_TacHere[id] > secs : (!tac_others_coming(id) || now - g_TacHere[id] > 20.0)
		case 'h': done = secs > 0.0 && now - g_TacHere[id] > secs
		default: done = true
	}
	if (!done)
	{
		lsbot_go_to(id, g_Tac[id][k], 98, 3.0, 150.0)
		return
	}
	g_TacAt[id]++
	g_TacHere[id] = 0.0
	g_TacLeft[id] = now
	if (g_TacAt[id] < g_TacN[id])
		lsbot_go_to(id, g_Tac[id][g_TacAt[id]], 98, 5.0, 60.0)
}

