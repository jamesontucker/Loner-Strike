/*
	gm_botnav - an autopilot for Condition Zero's bots (ZBots)

	CZ bots only go where their own brain wants. Game modes the brain does not
	understand (Hide and Seek, Deathrun...) use this to send a bot somewhere:

	  - reads the map's bot navigation mesh (maps/<map>.nav, the file CZ makes
	    when bots learn a map): walkable areas, how they connect, hiding spots
	  - finds a route with A* over the areas
	  - drives the bot along it by setting its velocity after each frame of
	    movement (what tested to work: the brain's own move input and view
	    changes lose to it), jumps up ledges and onto jump areas, crouches in
	    crouch areas, turns the view a few degrees per frame toward the way it
	    runs, and gets itself unstuck (jump, sidestep, new route, give up)
	  - hands the bot back to its brain while an enemy is close and in sight,
	    if the caller asked for that (botnav_set_fight)

	Natives (declare them in the plugin that uses them):
	  botnav_has_mesh()                          1 when the map has a mesh
	  botnav_path_to(id, Float:target[3], flags) send a bot there (BN_PERSIST = 1: never give up;
	                                             BN_LADDERS = 2: up and down the map's ladders too;
	                                             BN_HURRY = 4: a run from someone - round crouch-only
	                                             stretches where it can; BN_LADDOWN = 8: ladders down only;
	                                             BN_SAFE = 16: no ladders, but no drop that hurts badly)
	  botnav_stop(id)                            hand the bot back to its brain
	  botnav_hold(id, duck)                      keep the bot still (crouched)
	  botnav_status(id)                          0 idle 1 routing 2 moving 3 arrived 4 failed 5 holding
	  botnav_set_fight(id, Float:radius)         let it fight enemies seen within radius (0 = never)
	  botnav_look(id, Float:pos[3], Float:secs)  look at a place while moving, for a while
	  botnav_set_speed(id, Float:speed)          move no faster than this (0 = full speed; 130 or
	                                             less is a walk: no footsteps anyone hears)
	  botnav_hiding_spot_count()
	  botnav_hiding_spot(index, Float:pos[3])    floor position, returns flags (1 cover, 2/4 sniper)
	  botnav_spot_area(index)
	  botnav_area_count()
	  botnav_area(index, Float:center[3])        returns area flags | (number of exits << 8)
	  botnav_area_at(Float:pos[3])               area under a point (-1 none)
	  botnav_area_box(index, Float:lo[3], Float:hi[3])
	                                             the area's extent (its corners' lowest and highest z)
	  botnav_area_link(index, n)                 the area its nth link goes to (-1 none; the count
	                                             is botnav_area's exits)
	  botnav_flood(slot, Float:origin[3], ladders = 0, Float:farther = 0.0)  (farther: stop at that distance; slots 0-5)
	  botnav_ladder_near(Float:pos[3], Float:radius)  1 when a ladder's top or foot is that near
	  botnav_smoke_between(Float:a[3], Float:b[3])  1 when a smoke cloud is in the way
	  botnav_flood_multi(slot, Float:points[], count, ladders = 0)  one flood from several points (x y z each):
	                                             the walk to the nearest of them
	                                             walking distance from origin to every area (slots 0, 1);
	                                             ladders 1: up and down the map's ladders too (the
	                                             brain climbs them; the .nav has no links for them)
	  Float:botnav_flood_dist(slot, area)        -1.0 when unreachable
	  botnav_wall(area, on)                      routes go round this area while there's another way (walled
	                                             up by players: a Base Builder base); on 2: a base's floor -
	                                             dear to get onto, free from one of its areas to the next; area -1: all of them
	  botnav_farthest(slot, Float:out[3])        area farthest from the flood origin
	  botnav_route(Float:from[3], Float:to[3], Float:out[], maxpts, ladders = 0)
	                                             (ladders: 1 up and down ladders, +2 a run from someone)
	                                             a walking route for anything (NPCs): up to maxpts
	                                             points (x y z each), the last one the goal; 0 when
	                                             there's no mesh or no way. Also callable with
	                                             callfunc as the public botnav_route_cf (same args).
	  Float:botnav_jump_plan(id, Float:goal[3], Float:land[3], Float:takeoff[3])
	                                             what its jump links save a bot on the way there (-1.0 none;
	                                             9999.0 no way without them), and the first jump's landing and takeoff
	  botnav_ladder_at(Float:pos[3])             the ladder (entity) someone there is on or at (0 none)
	  botnav_ladder_info(ent, Float:foot[3], Float:top[3])   a ladder's foot and top floors
	Cvars a mode's config sets: botnav_jump_links 1 (hop links over low walls), botnav_jump_find 1 (jump links found in
	the game for a map without maps/<map>.jmp), botnav_jumps 1 (every bot takes jump links by its skill, unless its mode
	sets them), botnav_care (bits: 1 keys along routes and ladder hangs ended for every bot, 2 no walk or hop over a
	deadly edge, 4 routes keep off drops that hurt badly, 8 the knife fight's last step; careful routes have them all)
	Deadly ground: a trigger_hurt that is always on and kills (dmg 50+, not switched by
	anything, so not a trap) marks the areas it covers as deadly. Routes avoid them (a big
	cost, not a wall: a route that can't go round still can), a bot jumps from the edge when
	its route crosses one, and they're never a farthest area or a reachable one for a flood.

	Ladders (BN_LADDERS): a route goes up and down the map's ladders. On one the bot is moved by its
	command (forward, square to the ladder: facing it going up, facing out going down); off a roof's edge
	onto a ladder flush with it, it steps out from just behind the ladder and keeps to the wall as it drops
	(a ladder is a unit thick: a step past it is a fall). What a mode asks while a bot climbs waits till it's
	off the ladder on its feet, and its brain isn't handed a fight mid-climb. These routes keep off drops
	over 400 (and dear over 260) and the bot doesn't step off an edge with nothing within 250 below.

	Server commands: botnav_info - mesh size and what each bot is doing; botnav_send <player #> <x> <y>
	<z> [flags] - send one bot somewhere (a test). botnav_debug 1 logs routes that climb, ladders taken and
	given up, bots handed to their brain, and every fall that hurts (from where, what was driving the bot);
	2 also every frame by a ladder.
*/

#include <amxmodx>
#include <fakemeta>

#pragma dynamic 32768

native people_get(id, const key[])

#define PLUGIN  "GM Bot Nav"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

#define MAX_AREAS   6144
#define MAX_CONNS   49152
#define MAX_SPOTS   4096
#define MAX_IDMAP   32768
#define MAX_HEAP    32768
#define MAX_PATH    192
#define MAX_EXPAND  9000         // A* node expansions per route
#define FLOOD_SLOTS 8                          // (6: the jump finder's own; 7: Hide and Seek's seekers on foot)
#define JF_SLOT 6
#define ROUTES_PER_TICK 3        // A* searches per tick, so a whole team asking at once doesn't hitch

#define NAV_CROUCH  0x01
#define NAV_JUMP    0x02

#define BN_IDLE    0
#define BN_PENDING 1
#define BN_MOVING  2
#define BN_ARRIVED 3
#define BN_FAILED  4
#define BN_HOLD    5

#define BN_PERSIST 1
#define BN_LADDERS 2
#define BN_HURRY   4                  // a run from someone: crouch-only stretches (a third of the speed) cost 4x
#define BN_LADDOWN 8                  // with BN_LADDERS: down ladders only, never up (a bot that's to get back down)
#define BN_CAREFUL (BN_LADDERS | BN_SAFE)   // (routes of a mode that asks for care - Hide and Seek: the newer steering
                                      // below - keys along the route, a fight that goes nowhere taken back, ladder hangs -
                                      // is for these only; Base Builder, Deathrun and Jailbreak routes are as they were)
#define BN_SAFE    16                 // no ladders, but a climbing route's care: no drop over DEADLY_DROP, the ones over
                                      // SORE_DROP dear, and no stepping off an edge with nothing within 250 below
#define BN_NOPOCKET 32                // (botnav_noway 1) a goal in a pocket with no way back out: to its edge instead, the
                                      // nearest place outside it that leads in - a look from there, not a drop in for good

#define TICK       0.1
#define TASK_TICK  48120
#define STEP_HEIGHT 18.0
#define DEADLY_COST 50000.0
#define BROKEN_COST 20000.0
#define BROKEN_FAILS 2
#define SF_HURT_START_OFF 2

// ---- mesh ----
new bool:g_Loaded
new g_Areas, g_Conns, g_Spots
new g_AId[MAX_AREAS], g_AFlags[MAX_AREAS], g_AFirst[MAX_AREAS + 1]
new Float:g_AX0[MAX_AREAS], Float:g_AY0[MAX_AREAS], Float:g_AZ0[MAX_AREAS]
new Float:g_AX1[MAX_AREAS], Float:g_AY1[MAX_AREAS], Float:g_AZ1[MAX_AREAS]
new Float:g_ANeZ[MAX_AREAS], Float:g_ASwZ[MAX_AREAS]
new Float:g_ACx[MAX_AREAS], Float:g_ACy[MAX_AREAS], Float:g_ACz[MAX_AREAS]
new g_Conn[MAX_CONNS]
// links bots got stuck on, this map: two failures and the planner goes round them
new g_ConnFail[MAX_CONNS]
new bool:g_Deadly[MAX_AREAS], g_DeadlyN
new g_Walled[MAX_AREAS]                       // botnav_wall: 0 open, 1 walled, 2 a base's floor
// a grid over the mesh for area_at: each cell lists the areas whose box (4 units out) touches it.
// A scan of every area was 0.1-0.5 ms a call, and callers ask a lot (the Base Builder base search
// asked thousands of times)
#define GRID_MAX   96
#define GRID_ENT   65536
new bool:g_GridOk, g_GW, g_GH, Float:g_GX, Float:g_GY, Float:g_GCell
new g_GFirst[GRID_MAX * GRID_MAX + 1], g_GList[GRID_ENT]
new g_IdMap[MAX_IDMAP]
new Float:g_SX[MAX_SPOTS], Float:g_SY[MAX_SPOTS], Float:g_SZ[MAX_SPOTS], g_SFlags[MAX_SPOTS], g_SArea[MAX_SPOTS]

// ---- search ----
new g_Search
new g_SeenAt[MAX_AREAS], g_DoneAt[MAX_AREAS], g_Parent[MAX_AREAS]
new Float:g_Cost[MAX_AREAS]
new g_Heap[MAX_HEAP], Float:g_HeapKey[MAX_HEAP], g_HeapN
new g_Tmp[MAX_AREAS]
new Float:g_Flood[FLOOD_SLOTS][MAX_AREAS]
new bool:g_FloodDone[FLOOD_SLOTS]

// ---- bots ----
new g_State[33], g_Flags[33]
new Float:g_Goal[33][3]
new g_Path[33][MAX_PATH], g_PathLen[33], g_W[33]
new bool:g_Partial[33], bool:g_Truncated[33]
new Float:g_Wp[33][3], bool:g_WpJump[33], Float:g_WpJumpV[33], bool:g_WpDuck[33]
new Float:g_Best[33], Float:g_ProgressAt[33], g_Stuck[33]
// (where a moving bot last really went somewhere, whatever its route: a caller that sends a new goal every second - a
// seeker after a hider on the move - got a new route, and a new count of its progress, every second, so a bot up
// against a wall never counted as stuck: hns_snowtown's seekers stood half a minute at the wall by their ladder top)
new Float:g_MovedFrom[33][3], Float:g_MovedAt[33], Float:g_MovedSeen[33]
new bool:g_ForceJump[33], Float:g_StrafeUntil[33], Float:g_StrafeSign[33]
// a run-up for a ledge it couldn't jump: back off until then, run at it, jump near the edge
new Float:g_BackUntil[33], bool:g_RunJump[33], Float:g_TakeOff[33]
new Float:g_JumpUntil[33], Float:g_NextJump[33], Float:g_WaitUntil[33]
new Float:g_NoJumpUntil[33]                    // (botnav_no_jump: none of its steering's jumps till then)
new Float:g_FightRadius[33], bool:g_Released[33], Float:g_ReleaseUntil[33]
// (a fight its brain can't get anywhere with - the one it sees up on a roof, at the top of a ladder, tucked at the end of
// a vent: the brain stood there for the rest of the round, 80-150 s, five seekers at once (hns201 sims). Released, the
// bot's own spot and how near it got are watched; standing still and getting no nearer for RELEASE_STALL s, it's
// taken back and routed on, and isn't handed over again for a while, longer each time in a row. Knife fights only -
// one standing still with a gun is shooting - and not once it's within a stab of him)
#define RELEASE_STALL 3.0
// (and up close - in reach but for a step - its brain stood there too: four Hide and Seek seekers crouched 55 units
// from a hider at the edge of hns_nova's ladder shaft for a minute and a half, its knife never reaching. Then the
// last step and the knife are this plugin's, a second and a half at a time)
#define CLOSE_STALL 2.0
new g_CloseFoe[33], Float:g_CloseUntil[33], g_CloseTries[33], g_CloseHp[33]
// (and when that doesn't land either - twice, him no worse for it - something's between them it can't see past, the
// top of the ladder he's crouched behind on hns_nova: back to the route, and not handed to its brain again for 20 s)
#define CLOSE_TRIES 2
new Float:g_RelBest[33], Float:g_RelBestAt[33], Float:g_RelFrom[33][3], Float:g_NoRelUntil[33], g_RelStalls[33]
new bool:g_HoldDuck[33]
new Float:g_SpeedCap[33]                      // botnav_set_speed (0: full speed)
// (the way the steering wants the bot to go, for its next command: the velocity set after each move only lasted till
// the engine's own friction and acceleration ran on the brain's keys - toward wherever the brain was headed. A bot on
// a route made ~165 units a second where a player runs 250, and was run down by brain-driven seekers in Hide and Seek:
// Chase. Its keys now push along the route too, at the speed asked)
new Float:g_WishX[33], Float:g_WishY[33], Float:g_WishAt[33]
// (botnav_set_bhop: a run from someone done the way HNS players run - hopping down a straight stretch, each hop a little
// faster up to this speed; 0 off. Hide and Seek: Chase's Ts - people outrun knives that way, bots that only ran at 250
// were run down by brain-driven seekers at 250 on most maps)
new Float:g_Bhop[33], bool:g_Hopping[33]
// (one at a time on a ladder: a bot about to get on one with a teammate on it waits at its foot or top, up to
// LADDER_WAIT s - two going opposite ways hung there together, five seekers on hns_2k12's south-east ladder. Not on a run
// from someone: waiting there was being caught there)
#define LADDER_WAIT 5.0
new Float:g_LadWaitAt[33]
// (any bot stuck on a ladder - its brain's climb or a fight on one, a route's or not: 80-150 s each, five seekers at once
// on one hns_floppytown ladder (hns201 sims). Hanging there LADDER_HANG s with under 24 units of height change: taken
// down it and off, facing out; still there, up it and off the top)
#define LADDER_HANG 3.0
// (smoke: a cloud hides who's behind it - bots' own eyes already skip someone in smoke, this plugin's sight checks
// didn't, so a bot was handed to its brain for a runner it couldn't see. Hide and Seek: Chase's Ts smoke their tracks)
#define MAX_SMOKES 16
#define SMOKE_RADIUS 140.0
new Float:g_SmokeAt[MAX_SMOKES][3], Float:g_SmokeUntil[MAX_SMOKES], g_SmokeEnt[MAX_SMOKES], g_Smokes
new Float:g_HangZ[33], Float:g_HangAt[33], Float:g_RescueUntil[33], bool:g_RescueUp[33], g_RescueLad[33], g_Rescues[33]
new Float:g_LookAt[33][3], Float:g_LookUntil[33]   // botnav_look: eyes on a place while it moves
new g_OffTicks[33]
new Float:g_Aim[33][3], g_AimW[33]             // look-ahead: a later waypoint in straight reach

new g_MaxPlayers, g_pGravity, g_pFallDmg

// The map's ladders: the areas at a ladder's foot joined to those at its top (both ways), for floods
// that ask for them - a control room up a ladder (the .nav file keeps no ladder links: the brain
// builds them from func_ladder at load)
// (a drop taller than this hurts a lot (the game's fall damage starts at ~210 units, ~25 at 280, ~50 at 400 and kills
// at ~650): routes and floods that may climb ladders (Hide and Seek, Jailbreak) don't take it - they have the ladder
// down. Between 260 and that they cost 25 units of walk a unit of drop on such a route: seekers on hns_2k12 took a
// 290-320 drop again and again for a short cut, 35-40 each, and died of it; a hider running from one still can)
#define DEADLY_DROP 400.0
#define SORE_DROP 260.0
#define MAX_LADLINKS 512
new g_LadA[MAX_LADLINKS], g_LadB[MAX_LADLINKS], Float:g_LadCost[MAX_LADLINKS], g_LadN
new bool:g_OnLad[MAX_AREAS]
new Float:g_LadX[MAX_LADLINKS], Float:g_LadY[MAX_LADLINKS]   // the ladder's middle, for a route that climbs it
new Float:g_LadNX[MAX_LADLINKS], Float:g_LadNY[MAX_LADLINKS] // the way out from the wall it's on, level
new Float:g_LadTop[MAX_LADLINKS], Float:g_LadBot[MAX_LADLINKS]   // the top and foot of the ladder itself
new g_LadEnt[MAX_LADLINKS]
new Float:g_LadTopZ[MAX_LADLINKS], Float:g_LadFootZ[MAX_LADLINKS]   // the floor beside its top (behind its wall) and at its foot (-9999: none found)
new Float:g_LadNearAt[33], Float:g_LadZ[33], Float:g_LadZAt[33]   // (when the bot got to the ladder of its route, and its climb's progress)
// (what a mode asked of a bot while it was on a ladder of its route: done once it's off it, on its feet -
// a new route or a stop mid-climb let go of the ladder, and the bot fell. 1 route, 2 stop, 3 hold, 4 hold crouched)
new g_NextCmd[33], Float:g_NextGoal[33][3], g_NextFlags[33]
new bool:g_Mounting[33]                           // (stepping off a roof's edge onto the ladder below it)
new Float:g_LadHopUntil[33]                       // (hopping the lip of a ladder whose top stands above the floor)
new Float:g_TopZ[33], Float:g_TopAt[33]           // (a climb that's stopped short of its top: where and since when)
new g_StrayLad[33]                                // (on a ladder its route doesn't take: which)
new g_LadFail[MAX_LADLINKS]                                  // bots that didn't make it up/down it, this map
// (and which way: a ladder you can climb down but not get off the top of - hns_etheral's hatch at 1325 246, every bot
// hung 36 below its top - kept for every link of the same ladder; floods that climb don't count that way, so a mode
// doesn't think the floor up there is in reach)
new g_LadFailUp[MAX_LADLINKS], g_LadFailDown[MAX_LADLINKS]
new bool:g_LadVerbose                             // (botnav_ladders: say what each ladder found)
new Float:g_WpAt[33]                                         // when the bot set off for its waypoint
new g_pDebug
#define TRAP_COST 4000.0
new bool:g_Trap[MAX_AREAS], g_RouteGoal = -1, bool:g_TrapOn, g_pNoWay, bool:g_PocketDrops
// (botnav_jump_plan: what a jump saves is the walk against the jump, neither paying for a pocket - a jump into one
// paid nothing where the walk in paid TRAP_COST, and every jump down Zombie Escape's one-way route looked worth 4000)
new bool:g_NoTraps
#define MAX_RIDGES 4096
new g_RidgeA[MAX_RIDGES], g_RidgeB[MAX_RIDGES], g_Ridges, bool:g_RidgeArea[MAX_AREAS]
new g_RFirst[MAX_AREAS + 1], g_RList[MAX_RIDGES * 2]    // (each area's partners over a low wall)
// (and drops off a ledge the same way: one way, down - hns_snowtown's T spawn is a ledge 256 above the yard with no
// link off it, so its Ts stood there all round, and the seekers under it - a 375 drop to the yard, as the mesh has it)
#define MAX_DROPS 4096
#define LEDGE_DROP 390.0          // (under DEADLY_DROP: a drop that costs a lot, priced as such by edge_cost)
new g_DropA[MAX_DROPS], g_DropB[MAX_DROPS], g_Drops, bool:g_RidgesDone, g_pJumpLinks
new bool:g_WasFly[33]
// (botnav_debug: every fall that hurts, with what was driving the bot - for the fall counts of an A/B)
new Float:g_FallFrom[33][3], bool:g_FallAir[33], bool:g_FallLad[33], g_FallSt[33], bool:g_FallRel[33], g_FallWpLad[33]
new g_CmdBtn[33], Float:g_CmdFwd[33], Float:g_CmdSide[33], Float:g_CmdAng[33][3], bool:g_FlyNow[33]
new g_HandFoe[33], Float:g_HandFirst[33], g_HandTimes[33], g_HandHp[33], g_IgnoreFoe[33], Float:g_IgnoreUntil[33]
new Float:g_LadSince[33], g_LadSinceLad[33], Float:g_LadSincePos[33][3]
new g_FailRun[33], Float:g_ArrFoeAt[33], Float:g_PendSince[33], Float:g_PendLogAt[33], g_Sends[33], Float:g_SendsAt[33]
new g_WpLad[33] = { -1, ... }                     // the waypoint is a ladder: which link (-1 none)
// Jump links (maps/<map>.jmp, found offline by simulating the jumps over the map's hulls - jumps/jumpfind.py): a running
// jump, a duck jump, a long jump or a count jump from a takeoff point in one area to a landing in another the mesh
// has no walk between. Taken by bots a caller lets (botnav_set_jumps): every link, or only ones they've seen someone
// on their side's other team take (a seeker after a hider's jump), up to a kind, with a miss now and then by skill
#define MAX_JUMPS 1024
#define JUMP_V 268.3
new g_Jumps, g_JmpA[MAX_JUMPS], g_JmpB[MAX_JUMPS], g_JmpKind[MAX_JUMPS], Float:g_JmpO[MAX_JUMPS][3], Float:g_JmpYaw[MAX_JUMPS]
new Float:g_JmpSpeed[MAX_JUMPS], bool:g_JmpDuck[MAX_JUMPS], Float:g_JmpRun[MAX_JUMPS], Float:g_JmpMiss[MAX_JUMPS], Float:g_JmpL[MAX_JUMPS][3]
new g_JmpOk[MAX_JUMPS], g_JmpBad[MAX_JUMPS], g_JmpSeen[MAX_JUMPS]        // (seen: a bit per team that saw it taken)
new g_JFirst[MAX_AREAS + 1], g_JList[MAX_JUMPS]
new g_JmpFails[33][MAX_JUMPS]
new g_JumpMode[33], g_JumpMax[33], g_JumpSkill[33]          // (mode 0 none, 1 every link, 2 only ones its team saw)
new g_WpJmp[33] = { -1, ... }, Float:g_JmpAirAt[33], Float:g_JmpDuckAt[33], Float:g_JmpStartAt[33], g_JmpUsed[33]
new g_UseJmp, g_JmpMaxKind, g_JmpSeenBit, g_RouteId, bool:g_JmpAnyMiss, bool:g_IgnoreLadFail
new bool:g_JmpFast, Float:g_JmpRunSp = 250.0, bool:g_JmpCanSwap, Float:g_JmpHurtAt[33]
new g_FloodJmp, g_FloodJmpBit                               // (floods: 0 no jumps, 1 all, 2 only those seen by g_FloodJmpBit)
// The jump finder (botnav_jump_find 1): a map with a mesh and no .jmp gets its jump links found here, in the game, the
// way jumps/jumpfind.py finds the pack's - each candidate's flight run over the engine's own hulls, a little each tick -
// and written to maps/<map>.jmp ("# found in game"). Bots' own success counts then trim it: at the map's end, links
// they missed far more than they made come out. A map's own .jmp (the pack's) is never written over
new g_pJumpFind, g_JfState, g_JfA, g_JfB, bool:g_JfOurs, bool:g_JfRedo
#define JF_TRACES 2500                // (hull traces a tick at most: a few ms)
#define JF_MAX 1024
new g_JfLine[JF_MAX][160], g_JfTraces
// Each link flown again here at load, a few a tick (the bot brain's check, bot_ls_jumps): kept only if it lands from its
// takeoff and 4 either side, its run-up clear and floored - doors, breakables and tight hulls the offline finder never
// saw. Forgiving ones (yaw +-2.5, speed -12/+8 land too) are the only ones weak bots take. Its least speed that lands
// (vmin: a bot that can't run that fast with what it holds doesn't take it) and what it saves against the walk (a hop
// over a lip the walk goes round as fast isn't worth the noise: botnav_jump_save, 200; a run from someone or after
// someone 0.6 of it)
new bool:g_JmpChecked[MAX_JUMPS], bool:g_JmpOff[MAX_JUMPS], bool:g_JmpEasy[MAX_JUMPS], Float:g_JmpVmin[MAX_JUMPS], Float:g_JmpSave[MAX_JUMPS]
// (and by gravity - 800, 600, 400: a 0.75-gravity zombie class flies farther and higher. The least speed that lands
// there (9999 none) and a speed that does)
new Float:g_JmpVminG[MAX_JUMPS][4], Float:g_JmpVhiG[MAX_JUMPS][4], Float:g_FlyG = 800.0, g_JmpGB
// (and a 4th: the server's own sv_gravity when it's under 400 - Scoutz's 210 - so jumps only that light a world makes
// aren't thrown out; else 400 again)
new Float:GRAV_B[4] = { 800.0, 600.0, 400.0, 400.0 }
new g_JcState, g_JcArea, g_JcK, g_JcFly, g_JcEasy, g_JcShort, g_pJumpSave
new Float:g_JmpExpAt[MAX_JUMPS][2], bool:g_JmpExp[MAX_JUMPS][2]   // (a landing a known enemy sees, by team: when judged, and so)
new g_JsMade, g_JsMiss, g_JsOver, g_JsSwap, g_JsAbort, Float:g_JsMaxRatio
new Float:g_SeenFoeAt[33], g_JmpSwapBack[33], bool:g_JmpSwap[33], Float:g_JmpSwapAt[33], Float:g_AirDuckUntil[33], bool:g_PressJump[33], Float:g_DriveX[33], Float:g_DriveY[33], Float:g_DriveAt[33], Float:g_AirTurn[33], Float:g_LadDuckUntil[33], Float:g_PreYaw[33], Float:g_PreAt[33], g_PreSide[33], Float:g_JtUntil[33]
#define BN_CHASE 64                   // a route after someone: its jumps are worth more (with BN_HURRY's run from someone)
new g_JfFound
new bool:g_UseLad                                  // (astar: this search may climb)
new bool:g_SafeDrops                               // (astar: this search keeps off drops that hurt - BN_LADDERS or BN_SAFE,
                                                   // ladders on the map or not: a map with none had no drop rule at all)
new bool:g_Hurry                                   // (astar: this search is a run from someone: BN_HURRY)
new bool:g_DownOnly                                // (astar: ladders down only: BN_LADDOWN)
// The care a mode asks for every bot, not only on careful routes (botnav_care, bits): Hide and Seek's routes are careful
// already; the other modes that load this plugin get what fits them from their own config. CARE_STEER: keys along the
// route, and a bot hanging on a ladder - a route's or its brain's - taken off it; CARE_EDGES: no unstick hop, sidestep or
// walk over an edge with nothing under it, and its brain's walk stopped short of a drop that would kill it (not just after
// a hit: a knockback is the game's); CARE_DROPS: routes keep off drops that hurt badly; CARE_KNIFE: a knife fight its brain
// gets nowhere with taken back, the last step and the stab its own (Zombie Plague's and Base Builder's claws are knives)
#define CARE_STEER 1
#define CARE_EDGES 2
#define CARE_DROPS 4
#define CARE_KNIFE 8
new g_pCare, g_Care
// Jump links for every bot of a mode (botnav_jumps 1), by its skill (gm_people, 0-3): the good ones know every link and
// the harder kinds, the weaker only the ones they've seen the other side take and the easier kinds, and pay more for a
// jump over a walk; a jump with a fall that kills under it only from skill 2 on (2: one bots mostly make), never weaker
// unless there's no other way off where it stands. A mode that sets its own (botnav_set_jumps) keeps its own
new g_pJumps, bool:g_JumpSet[33], bool:g_JumpAuto[33], Float:g_JmpExtra
// (when a bot last lost health: CARE_EDGES leaves a hit bot's flight alone - a knockback off a ledge is the game)
new g_LastHp[33], Float:g_HurtAt[33]
// (anyone's own jump - a person's, a bot its brain moves: from where, when; a jump link's takeoff to its landing is seen
// by whoever on the other side watched it, and counts as one made)
new Float:g_PjFrom[33][3], Float:g_PjAt[33], bool:g_PjAir[33]
// (CARE_KNIFE for a bot its brain moves - a zombie on no route of ours: right by someone in sight, no hit landing for
// CLOSE_STALL s, the last step and the swing are ours as on a route - a zombie pressed against a human up on a crate or
// behind a lip, swinging at nothing. Two goes him no worse for it, and not again for 20 s)
new g_BcFoe[33], Float:g_BcSince[33], g_BcHp[33], g_BcTries[33], bool:g_BcOn[33]
// (a hang that neither way off ends - down, up, down, up - with a floor in reach below: jumped off it, as a player does;
// a jailbreak bot hung 46 up the same ladder through fourteen tries)
new bool:g_RescueJump[33]

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	register_forward(FM_PlayerPostThink, "fw_postthink", 1)
	register_forward(FM_CmdStart, "fw_cmdstart")
	register_forward(FM_CmdStart, "fw_cmdstart_jump")
	register_event("HLTV", "ev_newround", "a", "1=0", "2=0")
	register_srvcmd("botnav_info", "cmd_info")
	g_pDebug = register_cvar("botnav_debug", "0")
	// (1: links over low walls and off ledges the learned mesh lacks, link_ridges - for modes that ask, Hide and Seek)
	g_pJumpLinks = register_cvar("botnav_jump_links", "0")
	g_pJumpFind = register_cvar("botnav_jump_find", "0")
	g_pCare = register_cvar("botnav_care", "0")
	g_pJumps = register_cvar("botnav_jumps", "0")
	// (1: routes keep out of pockets with no way back to the spawns - mark_traps. For modes where every place should
	// lead back, Hide and Seek; ZE, ZP and Deathrun maps are one-way by design, 223 of dustwood's 287 areas are "pockets")
	g_pNoWay = register_cvar("botnav_noway", "0")
	g_pJumpSave = register_cvar("botnav_jump_save", "200")
	register_event("Damage", "ev_jmp_damage", "b", "2!0")
	register_srvcmd("botnav_gridtest", "cmd_gridtest")
	register_srvcmd("botnav_send", "cmd_send")
	register_srvcmd("botnav_islands", "cmd_islands")
	register_srvcmd("botnav_ladders", "cmd_ladders")
	register_srvcmd("botnav_trace", "cmd_trace")
	register_srvcmd("botnav_route", "cmd_route")
	register_srvcmd("botnav_near", "cmd_near")
	register_srvcmd("botnav_jumptest", "cmd_jumptest")
	register_srvcmd("botnav_jumpinfo", "cmd_jumpinfo")
	g_MaxPlayers = get_maxplayers()
	g_pGravity = get_cvar_pointer("sv_gravity")
	g_pFallDmg = get_cvar_pointer("mp_falldamage")
}

public plugin_cfg()
{
	load_mesh()
	load_jumps()
	mark_deadly()
	if (get_pcvar_num(g_pJumpLinks))
	{
		link_ladders()
		link_ridges()
	}
	link_ladders()
	mark_traps()
	set_task(TICK, "task_tick", TASK_TICK, _, _, "b")
}

public ev_jmp_damage(id)
{
	if (1 <= id <= 32)
		g_JmpHurtAt[id] = get_gametime()
}

public plugin_end()
{
	if (g_JsMade + g_JsMiss > 0)
		log_amx("Bot navigation: jumps made %d, missed %d, not taken at the takeoff %d, knife out for %d, takeoffs over the bot's speed %d, fastest takeoff %.3f x its maxspeed", g_JsMade, g_JsMiss, g_JsAbort, g_JsSwap, g_JsOver, g_JsMaxRatio)
	jump_find_trim()
}

public plugin_natives()
{
	register_library("gm_botnav")
	register_native("botnav_has_mesh", "n_has_mesh")
	register_native("botnav_path_to", "n_path_to")
	register_native("botnav_stop", "n_stop")
	register_native("botnav_hold", "n_hold")
	register_native("botnav_status", "n_status")
	register_native("botnav_set_fight", "n_set_fight")
	register_native("botnav_hiding_spot_count", "n_spot_count")
	register_native("botnav_hiding_spot", "n_spot")
	register_native("botnav_spot_area", "n_spot_area")
	register_native("botnav_area_count", "n_area_count")
	register_native("botnav_area", "n_area")
	register_native("botnav_area_at", "n_area_at")
	register_native("botnav_pocket", "n_pocket")
	register_native("botnav_on_mesh", "n_on_mesh")
	register_native("botnav_area_box", "n_area_box")
	register_native("botnav_area_link", "n_area_link")
	register_native("botnav_flood", "n_flood")
	register_native("botnav_flood_dist", "n_flood_dist")
	register_native("botnav_flood_multi", "n_flood_multi")
	register_native("botnav_ladder_near", "n_ladder_near")
	register_native("botnav_smoke_between", "n_smoke_between")
	register_native("botnav_set_bhop", "n_set_bhop")
	register_native("botnav_set_jumps", "n_set_jumps")
	register_native("botnav_no_jump", "n_no_jump")
	register_native("botnav_flood_jumps", "n_flood_jumps")
	register_native("botnav_jump_count", "n_jump_count")
	register_native("botnav_farthest", "n_farthest")
	register_native("botnav_route", "n_route")
	register_native("botnav_set_speed", "n_set_speed")
	register_native("botnav_wall", "n_wall")
	register_native("botnav_look", "n_look")
	register_native("botnav_jump_plan", "n_jump_plan")
	register_native("botnav_ladder_at", "n_ladder_at")
	register_native("botnav_ladder_info", "n_ladder_info")
	// (gm_people, for a bot's skill: not every mode loads it)
	set_native_filter("native_filter")
}

public native_filter(const name[], index, trap)
{
	return trap ? PLUGIN_CONTINUE : PLUGIN_HANDLED
}

// A mesh made by the bots learning the map only exists after they finished
// (the map then reloads), so a map without one is tried again each round.
public ev_newround()
{
	if (!g_Loaded)
	{
		load_mesh()
		load_jumps()
		if (get_pcvar_num(g_pJumpLinks))
		{
			link_ladders()
			link_ridges()
		}
		link_ladders()
		mark_traps()
	}
	// (jump links asked for after the map started - a mode's config runs after plugin_cfg)
	else if (get_pcvar_num(g_pJumpFind) && g_Jumps == 0 && g_JfState == 0)
		load_jumps()
	// (asked for after the map's mesh was in - a mode's config runs after plugin_cfg)
	if (g_Loaded && get_pcvar_num(g_pJumpLinks) && !g_RidgesDone)
	{
		link_ladders()
		link_ridges()
		link_ladders()
		mark_traps()
	}
}

public client_disconnected(id)
{
	reset_bot(id)
}

reset_bot(id)
{
	g_State[id] = BN_IDLE
	g_NextCmd[id] = 0
	g_Released[id] = false
	g_NoRelUntil[id] = 0.0
	g_RelStalls[id] = 0
	g_Bhop[id] = 0.0
	g_Hopping[id] = false
	g_FightRadius[id] = 0.0
	g_HoldDuck[id] = false
	g_SpeedCap[id] = 0.0
	g_BackUntil[id] = 0.0
	g_RunJump[id] = false
	g_JumpSet[id] = false
	g_JumpAuto[id] = false
	g_JumpMode[id] = 0
	g_PjAir[id] = false
}

// Whether a bot gets a care: its route asked for it (Hide and Seek's careful routes), or its mode does (botnav_care)
bool:cares(id, bit)
{
	return (g_Flags[id] & BN_CAREFUL) != 0 || (g_Care & bit) != 0
}

// botnav_jumps 1: a bot its mode didn't set jumps for gets them by its skill (gm_people; 2 without it)
jump_policy(id)
{
	if (g_JumpSet[id])
		return
	if (!get_pcvar_num(g_pJumps))
	{
		if (g_JumpAuto[id])
			g_JumpMode[id] = 0
		g_JumpAuto[id] = false
		return
	}
	new skill = 2
	if (LibraryExists("gm_people", LibType_Library))
	{
		skill = people_get(id, "skill")
		skill = skill < 0 ? 2 : clamp(skill, 0, 3)
	}
	g_JumpAuto[id] = true
	g_JumpMode[id] = skill >= 2 ? 1 : 2
	g_JumpMax[id] = skill + 1
	g_JumpSkill[id] = skill
}

// ===========================================================================
// Loading the .nav file (format: ReGameDLL game_shared/bot/nav_file.cpp,
// CNavArea::Load and HidingSpot::Load, versions 1 to 5)
// ===========================================================================

read_u8(f)
{
	new v
	fread(f, v, BLOCK_BYTE)
	return v & 0xFF
}

read_u16(f)
{
	new v
	fread(f, v, BLOCK_SHORT)
	return v & 0xFFFF
}

read_u32(f)
{
	new v
	fread(f, v, BLOCK_INT)
	return v
}

Float:read_float(f)
{
	new v
	fread(f, v, BLOCK_INT)
	return Float:v
}

skip(f, bytes)
{
	if (bytes > 0)
		fseek(f, bytes, SEEK_CUR)
}

load_mesh()
{
	g_Loaded = false
	g_RidgesDone = false
	g_Ridges = g_Drops = 0
	arrayset(g_RidgeArea, false, MAX_AREAS)
	g_GridOk = false
	g_Areas = g_Conns = g_Spots = 0
	arrayset(g_ConnFail, 0, MAX_CONNS)
	for (new f = 0; f < FLOOD_SLOTS; f++)
		g_FloodDone[f] = false

	new map[64], path[96]
	get_mapname(map, charsmax(map))
	formatex(path, charsmax(path), "maps/%s.nav", map)
	new f = fopen(path, "rb", true)
	if (!f)
		return

	new version
	if (read_u32(f) != 0xFEEDFACE || (version = read_u32(f)) < 1 || version > 5)
	{
		fclose(f)
		log_amx("%s: not a navigation file I can read", path)
		return
	}
	if (version >= 4)
		read_u32(f)                                     // size of the bsp it was made for
	if (version >= 5)
		for (new n = read_u16(f); n > 0; n--)           // place names
			skip(f, read_u16(f))

	new count = read_u32(f)
	if (count <= 0 || count > 200000)
	{
		fclose(f)
		return
	}

	arrayset(g_IdMap, -1, MAX_IDMAP)
	new Float:ext[6], bool:bad, dropped
	for (new a = 0; a < count && !bad; a++)
	{
		if (feof(f))
		{
			bad = true
			break
		}
		new id = read_u32(f)
		new flags = read_u8(f)
		fread_blocks(f, ext, 6, BLOCK_INT)
		new Float:neZ = read_float(f)
		new Float:swZ = read_float(f)

		new bool:keep = g_Areas < MAX_AREAS
		new idx = g_Areas
		if (keep)
		{
			g_AId[idx] = id
			g_AFlags[idx] = flags
			g_AX0[idx] = ext[0]; g_AY0[idx] = ext[1]; g_AZ0[idx] = ext[2]
			g_AX1[idx] = ext[3]; g_AY1[idx] = ext[4]; g_AZ1[idx] = ext[5]
			g_ANeZ[idx] = neZ; g_ASwZ[idx] = swZ
			g_ACx[idx] = (ext[0] + ext[3]) * 0.5
			g_ACy[idx] = (ext[1] + ext[4]) * 0.5
			g_ACz[idx] = (ext[2] + ext[5]) * 0.5
			g_AFirst[idx] = g_Conns
		}
		else
			dropped++

		// connections, per direction (north, east, south, west)
		for (new d = 0; d < 4 && !bad; d++)
		{
			new n = read_u32(f)
			if (n < 0 || n > 1024)
			{
				bad = true
				break
			}
			for (new i = 0; i < n; i++)
			{
				new cid = read_u32(f)
				if (keep && g_Conns < MAX_CONNS)
					g_Conn[g_Conns++] = cid
			}
		}
		if (bad)
			break

		// hiding spots
		for (new h = read_u8(f); h > 0; h--)
		{
			new Float:pos[3], sflags = 1
			if (version >= 2)
				read_u32(f)                             // spot id
			fread_blocks(f, pos, 3, BLOCK_INT)
			if (version >= 2)
				sflags = read_u8(f)
			if (keep && g_Spots < MAX_SPOTS)
			{
				g_SX[g_Spots] = pos[0]
				g_SY[g_Spots] = pos[1]
				g_SZ[g_Spots] = pos[2]
				g_SFlags[g_Spots] = sflags
				g_SArea[g_Spots] = idx
				g_Spots++
			}
		}

		skip(f, read_u8(f) * 14)                        // approach areas

		new enc = read_u32(f)                           // encounter paths
		if (enc < 0 || enc > 20000)
		{
			bad = true
			break
		}
		if (version < 3)
		{
			for (new e = 0; e < enc; e++)
			{
				skip(f, 32)
				skip(f, read_u8(f) * 16)
			}
		}
		else
		{
			for (new e = 0; e < enc; e++)
			{
				skip(f, 10)
				skip(f, read_u8(f) * 5)
			}
			if (version >= 5)
				read_u16(f)                             // place
		}

		if (keep)
		{
			if (id >= 0 && id < MAX_IDMAP)
				g_IdMap[id] = idx
			g_Areas++
		}
	}
	fclose(f)

	if (bad && g_Areas < 2)
	{
		g_Areas = g_Conns = g_Spots = 0
		log_amx("%s is damaged, bots won't use it", path)
		return
	}

	g_AFirst[g_Areas] = g_Conns
	for (new c = 0; c < g_Conns; c++)
	{
		new cid = g_Conn[c]
		g_Conn[c] = (cid >= 0 && cid < MAX_IDMAP) ? g_IdMap[cid] : -1
	}
	g_Loaded = g_Areas > 0
	if (g_Loaded)
		grid_build()
	log_amx("Bot navigation: %d areas, %d links, %d hiding spots from %s%s", g_Areas, g_Conns, g_Spots, path,
		dropped ? " (map too big, some areas left out)" : "")
}

// ===========================================================================
// Geometry
// ===========================================================================

// Height of an area's floor at (x, y) (CNavArea::GetZ)
// How far down from a to b where they meet (each floor at the point nearest the other's middle): a roof's
// edge to the street is the roof's height, whatever the middles of two big areas say
// The game's fall damage for a drop, with 30 units to spare: what a drop costs a bot with the health it has. ReGameDLL's
// (player.h, multiplay_gamerules.cpp FlPlayerFallDamage): over 500 units a second, (speed - 500) * 100 / 600 * 1.25 -
// a 300 drop is ~40, a 450 drop ~70, 600 kills; none with mp_falldamage 0
Float:fall_damage(Float:drop)
{
	if (drop <= 120.0 || (g_pFallDmg && get_pcvar_num(g_pFallDmg) == 0))
		return 0.0
	new Float:v = floatsqroot(1600.0 * (drop + 45.0))
	return v <= 500.0 ? 0.0 : (v - 500.0) * 0.2083
}

// The same with nothing to spare - what the drop takes, as measured: 209 down 16, 256 down 27-29, 288 down 33-37
// (hns201 sims). What a route's drops add up to: the spare on each, added up, closed off hnsbr_hoppa's lower
// floors to its seekers - two drops there and a third "would kill"
Float:fall_damage_flat(Float:drop)
{
	if (drop <= 120.0 || (g_pFallDmg && get_pcvar_num(g_pFallDmg) == 0))
		return 0.0
	new Float:v = floatsqroot(1600.0 * drop)
	return v <= 500.0 ? 0.0 : (v - 500.0) * 0.2083
}

// How far down the floor is a step ahead (24 out the way it's going): 2000 when nothing within that
Float:drop_ahead(id, const Float:org[3], Float:vx, Float:vy)
{
	new Float:l = floatsqroot(vx * vx + vy * vy)
	if (l < 1.0)
		return 0.0
	new Float:a[3], Float:b[3], Float:frac
	a[0] = org[0] + vx / l * 24.0
	a[1] = org[1] + vy / l * 24.0
	a[2] = org[2]
	b[0] = a[0]
	b[1] = a[1]
	b[2] = org[2] - 36.0 - 2000.0
	engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, id, 0)
	get_tr2(0, TR_flFraction, frac)
	return frac * (2000.0 + 36.0) - 36.0
}

// (the health of the bot this search is for: careful routes skip a drop that would kill it - a hurt hider took a 290
// drop on the run, a slashed seeker a 340 one, and died; 100 when it's no bot's)
new Float:g_RouteHp = 100.0
// (the health a route's bot has left at each area, its drops so far taken off: two drops of 30 each, one after the
// other, each fine on its own from 100 - hns_floppytown's hiders off their spawn roof - and the third killed)
new Float:g_HpAt[MAX_AREAS]

// How high a step up a player gets onto with a crouch-jump: the game's 268.3 jump at this gravity, 18 more crouched
// (63 at 800). The route's bot's own gravity while routing (g_RouteReach), else the server's
new Float:g_RouteReach = -1.0
Float:honest_reach(Float:g)
{
	if (g < 50.0)
		g = 50.0
	// (+3: the mesh's floor heights at a link's two ends are its areas' planes, a few units off the real step)
	return (JUMP_V * JUMP_V) / (2.0 * g) + 18.0 + 3.0
}

Float:route_reach()
{
	if (g_RouteReach > 0.0)
		return g_RouteReach
	return honest_reach(get_cvar_float("sv_gravity"))
}

Float:drop_between(a, b)
{
	return area_z(a, g_ACx[b], g_ACy[b]) - area_z(b, g_ACx[a], g_ACy[a])
}

Float:area_z(a, Float:x, Float:y)
{
	new Float:dx = g_AX1[a] - g_AX0[a]
	new Float:dy = g_AY1[a] - g_AY0[a]
	if (dx <= 0.0 || dy <= 0.0)
		return g_ANeZ[a]
	new Float:u = floatclamp((x - g_AX0[a]) / dx, 0.0, 1.0)
	new Float:v = floatclamp((y - g_AY0[a]) / dy, 0.0, 1.0)
	new Float:north = g_AZ0[a] + u * (g_ANeZ[a] - g_AZ0[a])
	new Float:south = g_ASwZ[a] + u * (g_AZ1[a] - g_ASwZ[a])
	return north + v * (south - north)
}

// A player (origin about 36 units above the floor) standing in area a
bool:in_area(a, const Float:org[3])
{
	if (org[0] < g_AX0[a] || org[0] > g_AX1[a] || org[1] < g_AY0[a] || org[1] > g_AY1[a])
		return false
	new Float:dz = org[2] - area_z(a, org[0], org[1])
	return dz >= -20.0 && dz <= 90.0
}

// The area under a point (player origin or floor point); nearest area if none
// The area under pos (a floor below it, or just above), or -1 when it's off the mesh
area_under(const Float:pos[3])
{
	new best = -1, Float:bestScore = 999999.0
	for (new a = 0; a < g_Areas; a++)
	{
		if (pos[0] < g_AX0[a] - 4.0 || pos[0] > g_AX1[a] + 4.0 || pos[1] < g_AY0[a] - 4.0 || pos[1] > g_AY1[a] + 4.0)
			continue
		new Float:dz = pos[2] - area_z(a, pos[0], pos[1])
		if (dz < -30.0 || dz > 120.0)
			continue
		new Float:score = dz >= 0.0 ? dz : 500.0 - dz
		if (score < bestScore)
		{
			bestScore = score
			best = a
		}
	}
	return best
}

// Of the closest areas (up to 1500 units, the nearest 12 tried), the first one with a clear
// line from pos to just above its floor; -1 if none
nearest_visible_area(const Float:pos[3])
{
	new tried[12], ntried
	for (new k = 0; k < sizeof tried; k++)
	{
		new best = -1, Float:bestD = 1500.0 * 1500.0
		for (new a = 0; a < g_Areas; a++)
		{
			new bool:skip
			for (new t = 0; t < ntried && !skip; t++)
				skip = tried[t] == a
			if (skip)
				continue
			new Float:dx = pos[0] - g_ACx[a], Float:dy = pos[1] - g_ACy[a], Float:dz = pos[2] - 36.0 - g_ACz[a]
			new Float:d = dx * dx + dy * dy + dz * dz * 4.0
			if (d < bestD)
			{
				bestD = d
				best = a
			}
		}
		if (best < 0)
			return -1
		tried[ntried++] = best
		new Float:to[3], Float:frac
		to[0] = g_ACx[best]; to[1] = g_ACy[best]; to[2] = area_z(best, to[0], to[1]) + 36.0
		engfunc(EngFunc_TraceLine, pos, to, IGNORE_MONSTERS, 0, 0)
		get_tr2(0, TR_flFraction, frac)
		if (frac >= 1.0)
			return best
	}
	return -1
}

// The grid cells an area's box (4 units out) covers
grid_span(a, &x0, &y0, &x1, &y1)
{
	x0 = clamp(floatround((g_AX0[a] - 4.0 - g_GX) / g_GCell, floatround_floor), 0, g_GW - 1)
	x1 = clamp(floatround((g_AX1[a] + 4.0 - g_GX) / g_GCell, floatround_floor), 0, g_GW - 1)
	y0 = clamp(floatround((g_AY0[a] - 4.0 - g_GY) / g_GCell, floatround_floor), 0, g_GH - 1)
	y1 = clamp(floatround((g_AY1[a] + 4.0 - g_GY) / g_GCell, floatround_floor), 0, g_GH - 1)
}

grid_build()
{
	g_GridOk = false
	new Float:lx = 999999.0, Float:ly = 999999.0, Float:hx = -999999.0, Float:hy = -999999.0
	for (new a = 0; a < g_Areas; a++)
	{
		lx = floatmin(lx, g_AX0[a] - 4.0); hx = floatmax(hx, g_AX1[a] + 4.0)
		ly = floatmin(ly, g_AY0[a] - 4.0); hy = floatmax(hy, g_AY1[a] + 4.0)
	}
	g_GX = lx
	g_GY = ly
	g_GCell = floatmax(128.0, floatmax(hx - lx, hy - ly) / float(GRID_MAX - 1))
	g_GW = clamp(floatround((hx - lx) / g_GCell, floatround_floor) + 1, 1, GRID_MAX)
	g_GH = clamp(floatround((hy - ly) / g_GCell, floatround_floor) + 1, 1, GRID_MAX)
	new cells = g_GW * g_GH, x0, y0, x1, y1, n
	arrayset(g_GFirst, 0, cells + 1)
	// (counted, then each cell's list laid out after the last's)
	for (new a = 0; a < g_Areas; a++)
	{
		grid_span(a, x0, y0, x1, y1)
		n += (x1 - x0 + 1) * (y1 - y0 + 1)
		for (new y = y0; y <= y1; y++)
			for (new x = x0; x <= x1; x++)
				g_GFirst[y * g_GW + x + 1]++
	}
	if (n > GRID_ENT)
	{
		log_amx("Bot navigation: the mesh is too big to index (%d), looking areas up the slow way", n)
		return
	}
	for (new c = 0; c < cells; c++)
		g_GFirst[c + 1] += g_GFirst[c]
	static fill[GRID_MAX * GRID_MAX]
	for (new c = 0; c < cells; c++)
		fill[c] = g_GFirst[c]
	for (new a = 0; a < g_Areas; a++)
	{
		grid_span(a, x0, y0, x1, y1)
		for (new y = y0; y <= y1; y++)
			for (new x = x0; x <= x1; x++)
				g_GList[fill[y * g_GW + x]++] = a
	}
	g_GridOk = true
}

// The area under a point (-1: none); its floors below the point first, the closest one wins, else the
// nearest. The same answer as looking through every area in order (ties go to the lower number)
area_at(const Float:pos[3])
{
	if (!g_GridOk)
		return area_at_slow(pos)
	new best = -1, Float:bestScore = 999999.0
	new cx = floatround((pos[0] - g_GX) / g_GCell, floatround_floor), cy = floatround((pos[1] - g_GY) / g_GCell, floatround_floor)
	if (cx >= 0 && cx < g_GW && cy >= 0 && cy < g_GH)
	{
		new c = cy * g_GW + cx
		for (new i = g_GFirst[c]; i < g_GFirst[c + 1]; i++)
		{
			new a = g_GList[i]
			if (pos[0] < g_AX0[a] - 4.0 || pos[0] > g_AX1[a] + 4.0 || pos[1] < g_AY0[a] - 4.0 || pos[1] > g_AY1[a] + 4.0)
				continue
			new Float:dz = pos[2] - area_z(a, pos[0], pos[1])
			if (dz < -30.0 || dz > 120.0)
				continue
			new Float:score = dz >= 0.0 ? dz : 500.0 - dz
			if (score < bestScore || (score == bestScore && a < best))
			{
				bestScore = score
				best = a
			}
		}
	}
	if (best != -1)
		return best
	// the nearest: rings of cells out from the point's, until no cell further out can hold a nearer one
	cx = clamp(cx, 0, g_GW - 1)
	cy = clamp(cy, 0, g_GH - 1)
	bestScore = 999999999.0
	new rmax = max(max(cx, g_GW - 1 - cx), max(cy, g_GH - 1 - cy)), seen
	for (new r = 0; r <= rmax; r++)
	{
		// (far above or below everything, or out where the cells are empty, the rings don't end soon:
		// every area once is less)
		if (seen > g_Areas)
			return area_nearest(pos)
		for (new y = cy - r; y <= cy + r; y++)
		{
			if (y < 0 || y >= g_GH)
				continue
			// (the ring: the whole row at its top and bottom, the two ends between)
			new step = (y == cy - r || y == cy + r) ? 1 : 2 * r
			for (new x = cx - r; x <= cx + r; x += max(step, 1))
			{
				if (x < 0 || x >= g_GW)
					continue
				new c = y * g_GW + x
				seen += 1 + g_GFirst[c + 1] - g_GFirst[c]
				for (new i = g_GFirst[c]; i < g_GFirst[c + 1]; i++)
				{
					new a = g_GList[i]
					new Float:dx = pos[0] - floatclamp(pos[0], g_AX0[a], g_AX1[a])
					new Float:dy = pos[1] - floatclamp(pos[1], g_AY0[a], g_AY1[a])
					new Float:dz = (pos[2] - 36.0 - g_ACz[a]) * 2.0
					new Float:d = dx * dx + dy * dy + dz * dz
					if (d < bestScore || (d == bestScore && a < best))
					{
						bestScore = d
						best = a
					}
				}
			}
		}
		// (every area not seen yet is at least r cells away)
		new Float:edge = float(r) * g_GCell
		if (best != -1 && bestScore < edge * edge)
			break
	}
	return best
}

area_at_slow(const Float:pos[3])
{
	new best = -1, Float:bestScore = 999999.0
	for (new a = 0; a < g_Areas; a++)
	{
		if (pos[0] < g_AX0[a] - 4.0 || pos[0] > g_AX1[a] + 4.0 || pos[1] < g_AY0[a] - 4.0 || pos[1] > g_AY1[a] + 4.0)
			continue
		new Float:dz = pos[2] - area_z(a, pos[0], pos[1])
		if (dz < -30.0 || dz > 120.0)
			continue
		// floors below the point first, the closest one wins
		new Float:score = dz >= 0.0 ? dz : 500.0 - dz
		if (score < bestScore)
		{
			bestScore = score
			best = a
		}
	}
	if (best != -1)
		return best
	return area_nearest(pos)
}

// (the nearest area, looking through them all)
area_nearest(const Float:pos[3])
{
	new best = -1, Float:bestScore = 999999999.0
	for (new a = 0; a < g_Areas; a++)
	{
		new Float:dx = pos[0] - floatclamp(pos[0], g_AX0[a], g_AX1[a])
		new Float:dy = pos[1] - floatclamp(pos[1], g_AY0[a], g_AY1[a])
		new Float:dz = (pos[2] - 36.0 - g_ACz[a]) * 2.0
		new Float:d = dx * dx + dy * dy + dz * dz
		if (d < bestScore)
		{
			bestScore = d
			best = a
		}
	}
	return best
}

// Where to cross from area a into area b: on their shared edge, as close to
// the bot's line as the doorway allows (keeps the route straight)
portal(a, b, const Float:from[3], Float:out[3])
{
	new Float:lo = floatmax(g_AX0[a], g_AX0[b]), Float:hi = floatmin(g_AX1[a], g_AX1[b])
	out[0] = (hi - lo > 64.0) ? floatclamp(from[0], lo + 24.0, hi - 24.0) : (lo + hi) * 0.5
	lo = floatmax(g_AY0[a], g_AY0[b]); hi = floatmin(g_AY1[a], g_AY1[b])
	out[1] = (hi - lo > 64.0) ? floatclamp(from[1], lo + 24.0, hi - 24.0) : (lo + hi) * 0.5
	out[2] = area_z(b, out[0], out[1])
}

// Nothing to stand on within 250 below the spot 24 units ahead of the bot in that direction (a roof's edge)
// (botnav_noway 1) The floor a step ahead is a pocket - no way back out - that the route isn't going into: a step off a
// lip down into it is the round over (Chase runners on hns_green_me's stream walkway slipped into its pools, seekers came)
bool:pocket_ahead(id, const Float:org[3], Float:vx, Float:vy, nb)
{
	if (!get_pcvar_num(g_pNoWay))
		return false
	new Float:l = floatsqroot(vx * vx + vy * vy)
	if (l < 1.0)
		return false
	new here = area_under(org)
	if (here < 0 || g_Trap[here] || g_Trap[nb])
		return false
	new Float:p[3]
	p[0] = org[0] + vx / l * 28.0
	p[1] = org[1] + vy / l * 28.0
	p[2] = org[2]
	new a = area_under(p)
	return a >= 0 && a != here && g_Trap[a] && (org[2] - 36.0) - area_z(a, p[0], p[1]) > 24.0
}

bool:ledge_ahead(id, const Float:org[3], Float:vx, Float:vy)
{
	new Float:l = floatsqroot(vx * vx + vy * vy)
	if (l < 1.0)
		return false
	new Float:a[3], Float:b[3], Float:frac
	a[0] = org[0] + vx / l * 24.0
	a[1] = org[1] + vy / l * 24.0
	a[2] = org[2]
	b[0] = a[0]
	b[1] = a[1]
	b[2] = org[2] - 36.0 - 250.0
	engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, id, 0)
	get_tr2(0, TR_flFraction, frac)
	return frac >= 1.0
}

// Floor (within 250 below) all along where a hop that way would carry the bot: out to 150
bool:lands_safe(id, const Float:org[3], Float:vx, Float:vy)
{
	new Float:l = floatsqroot(vx * vx + vy * vy)
	if (l < 1.0)
		return true
	new Float:a[3], Float:b[3], Float:frac
	for (new Float:d = 24.0; d <= 150.0; d += 18.0)
	{
		a[0] = org[0] + vx / l * d
		a[1] = org[1] + vy / l * d
		a[2] = org[2]
		// (a wall before it: the hop stops there)
		engfunc(EngFunc_TraceLine, org, a, IGNORE_MONSTERS, id, 0)
		get_tr2(0, TR_flFraction, frac)
		if (frac < 1.0)
			return true
		b[0] = a[0]
		b[1] = a[1]
		b[2] = org[2] - 36.0 - 250.0
		engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, id, 0)
		get_tr2(0, TR_flFraction, frac)
		if (frac >= 1.0)
			return false
	}
	return true
}

Float:dist2d(const Float:a[3], const Float:b[3])
{
	new Float:dx = a[0] - b[0], Float:dy = a[1] - b[1]
	return floatsqroot(dx * dx + dy * dy)
}

// ===========================================================================
// A* and flood fill over the areas
// ===========================================================================

heap_push(a, Float:key)
{
	if (g_HeapN >= MAX_HEAP)
		return
	new i = g_HeapN++
	while (i > 0)
	{
		new p = (i - 1) >> 1
		if (g_HeapKey[p] <= key)
			break
		g_Heap[i] = g_Heap[p]
		g_HeapKey[i] = g_HeapKey[p]
		i = p
	}
	g_Heap[i] = a
	g_HeapKey[i] = key
}

heap_pop()
{
	new top = g_Heap[0]
	g_HeapN--
	if (g_HeapN > 0)
	{
		new a = g_Heap[g_HeapN], Float:key = g_HeapKey[g_HeapN]
		new i = 0
		for (;;)
		{
			new c = 2 * i + 1
			if (c >= g_HeapN)
				break
			if (c + 1 < g_HeapN && g_HeapKey[c + 1] < g_HeapKey[c])
				c++
			if (g_HeapKey[c] >= key)
				break
			g_Heap[i] = g_Heap[c]
			g_HeapKey[i] = g_HeapKey[c]
			i = c
		}
		g_Heap[i] = a
		g_HeapKey[i] = key
	}
	return top
}

new_search()
{
	if (++g_Search > 0x3FFFFFFF)
	{
		arrayset(g_SeenAt, 0, MAX_AREAS)
		arrayset(g_DoneAt, 0, MAX_AREAS)
		g_Search = 1
	}
	g_HeapN = 0
}

Float:center_dist(a, b)
{
	new Float:dx = g_ACx[b] - g_ACx[a], Float:dy = g_ACy[b] - g_ACy[a], Float:dz = g_ACz[b] - g_ACz[a]
	return floatsqroot(dx * dx + dy * dy + dz * dz)
}

Float:edge_cost(a, b)
{
	new Float:c = center_dist(a, b)
	if (g_AFlags[b] & NAV_CROUCH)
		c *= g_Hurry ? 4.0 : 1.5
	if (g_AFlags[b] & NAV_JUMP)
		c += 50.0
	if (g_ACz[b] - g_ACz[a] > STEP_HEIGHT)
		c += 30.0
	if (is_ridge(a, b))
		c += 40.0            // (a hop over a low wall)
	// (into a pocket with no way back out - a ledge dropped onto, a pit: only if the route ends there; through one, never)
	// (not for a run from someone - a drop into a pocket is a hider's way out of a chase - nor for floods: with it, Hide
	// and Seek: Chase's hiders lost their escapes and hns_tyo's seekers won 7 in 10 at the weakest level)
	if (g_TrapOn && g_Trap[b] && !g_Trap[a] && b != g_RouteGoal && !g_NoTraps)
		c += TRAP_COST
	// a drop that hurts (fall damage starts at ~210 units and kills at ~650): dearer the higher,
	// one that would most likely kill as dear as deadly ground
	new Float:drop = g_ACz[a] - g_ACz[b]
	if (drop > 210.0)
		c += (drop - 210.0) * 8.0
	if (g_SafeDrops && drop > SORE_DROP)
		c += (drop - SORE_DROP) * (g_Hurry ? 8.0 : 25.0)
	// (and every hit point a drop costs, dearer the less the bot has left: seekers took drop after small drop, 7 here,
	// 14 there, and the fourth one killed them)
	if (g_SafeDrops && drop > 120.0)
		c += fall_damage(drop) * (g_Hurry ? 6.0 : 15.0) * 100.0 / floatmax(g_RouteHp, 20.0)
	if (drop > 500.0)
		c += DEADLY_COST
	if (g_Deadly[b])
		c += DEADLY_COST
	// (a walled area is dear - but a Base Builder base's floor (2) has its walls at its edge: from one of its areas to
	// the next is a walk across it. Every one of them dear on its own sent a route from one spot in a base to another
	// out round its walls and back in)
	if (g_Walled[b] && (g_Walled[b] != 2 || g_Walled[a] != 2))
		c += BROKEN_COST
	return c
}

// Always-on killing trigger_hurt volumes (death grass, lava, spikes): the areas whose middle
// is inside one. Traps are left out: they start off, or a button switches them (targetname).
mark_deadly()
{
	g_DeadlyN = 0
	arrayset(g_Deadly, false, MAX_AREAS)
	if (!g_Loaded)
		return
	new ent = -1, Float:dmg, Float:mins[3], Float:maxs[3], name[32]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "trigger_hurt")) > 0)
	{
		pev(ent, pev_dmg, dmg)
		if (dmg < 50.0 || (pev(ent, pev_spawnflags) & SF_HURT_START_OFF))
			continue
		pev(ent, pev_targetname, name, charsmax(name))
		if (name[0])
			continue
		pev(ent, pev_absmin, mins)
		pev(ent, pev_absmax, maxs)
		for (new a = 0; a < g_Areas; a++)
		{
			if (g_Deadly[a])
				continue
			// the middle of the area, and someone standing on it (feet to knees)
			if (g_ACx[a] < mins[0] || g_ACx[a] > maxs[0] || g_ACy[a] < mins[1] || g_ACy[a] > maxs[1])
				continue
			if (g_ACz[a] + 36.0 < mins[2] || g_ACz[a] - 8.0 > maxs[2])
				continue
			g_Deadly[a] = true
			g_DeadlyN++
		}
	}
	if (g_DeadlyN)
		log_amx("Bot navigation: %d areas on deadly ground (always-on trigger_hurt)", g_DeadlyN)
}

// Returns the goal, or (reached = false) the searched area closest to it
astar(s, g, &bool:reached)
{
	new_search()
	reached = false
	g_SeenAt[s] = g_Search
	g_Cost[s] = 0.0
	g_Parent[s] = -1
	g_HpAt[s] = g_RouteHp
	new Float:bestH = center_dist(s, g), best = s
	heap_push(s, bestH)

	new expanded
	while (g_HeapN > 0 && expanded < MAX_EXPAND)
	{
		new a = heap_pop()
		if (g_DoneAt[a] == g_Search)
			continue
		g_DoneAt[a] = g_Search
		expanded++
		if (a == g)
		{
			reached = true
			return g
		}
		new Float:h = center_dist(a, g)
		if (h < bestH)
		{
			bestH = h
			best = a
		}
		for (new c = g_AFirst[a], end = g_AFirst[a + 1]; c < end; c++)
		{
			new b = g_Conn[c]
			if (b < 0 || g_DoneAt[b] == g_Search)
				continue
			// (a drop that would hurt badly or kill: a roof edge down to the street. On hns_floppytown bots
			// took them - over a seeker a round fell to its death, and hiders as often)
			// (each drop with its spare against what's left after the ones before it, those as they really hurt)
			new Float:dropAB = drop_between(a, b)
			if (g_SafeDrops && (dropAB > DEADLY_DROP || fall_damage(dropAB) >= g_HpAt[a] - 15.0))
				continue
			// (nor a step up higher than this bot's crouch-jump reaches at its gravity: a route can't plan what the jump
			// can't make - bb_aztec's builders were routed up a 63+ ledge to base 5 and stood under it)
			if (-dropAB > route_reach())
				continue
			new Float:hurt = g_SafeDrops ? fall_damage_flat(dropAB) : 0.0
			new Float:cost = g_Cost[a] + edge_cost(a, b)
			if (g_ConnFail[c] >= BROKEN_FAILS)
				cost += BROKEN_COST              // bots couldn't get across here
			if (g_SeenAt[b] == g_Search && cost >= g_Cost[b])
				continue
			g_SeenAt[b] = g_Search
			g_Cost[b] = cost
			g_HpAt[b] = g_HpAt[a] - hurt
			g_Parent[b] = a
			heap_push(b, cost + center_dist(b, g))
		}
		// (jump links from here, for a bot let take them)
		if (g_UseJmp)
			for (new k = g_JFirst[a], end = g_JFirst[a + 1]; k < end; k++)
			{
				new j = g_JList[k], b = g_JmpB[j]
				if (g_DoneAt[b] == g_Search || !jump_usable(j))
					continue
				new Float:dropJ = g_JmpO[j][2] - g_JmpL[j][2]
				if (g_SafeDrops && fall_damage(dropJ) >= g_HpAt[a] - 15.0)
					continue
				new Float:cost = g_Cost[a] + jump_cost(j) + (g_SafeDrops ? fall_damage(dropJ) * 15.0 : 0.0) + g_JmpExtra * float(g_JmpKind[j])
				if (g_SeenAt[b] == g_Search && cost >= g_Cost[b])
					continue
				g_SeenAt[b] = g_Search
				g_Cost[b] = cost
				g_HpAt[b] = g_HpAt[a] - fall_damage_flat(dropJ)
				g_Parent[b] = a
				heap_push(b, cost + center_dist(b, g))
			}
		// (a route that may climb: up or down the ladders beside this area)
		if (!g_UseLad || !g_OnLad[a])
			continue
		for (new l = 0; l < g_LadN; l++)
		{
			new b = g_LadA[l] == a ? g_LadB[l] : (g_LadB[l] == a ? g_LadA[l] : -1)
			if (b < 0 || g_DoneAt[b] == g_Search)
				continue
			if (g_DownOnly && b == g_LadB[l])
				continue                         // (up it: not this route)
			// (not a way bots have failed to get up - or down - it: back on it they hung there all round, five tries a
			// minute, hns_snowtown's ladder at 1022 560)
			if (!g_IgnoreLadFail && ((b == g_LadB[l] && g_LadFailUp[l] >= BROKEN_FAILS) || (b == g_LadA[l] && g_LadFailDown[l] >= BROKEN_FAILS)))
				continue
			new Float:cost = g_Cost[a] + g_LadCost[l]
			if (g_LadFail[l] >= BROKEN_FAILS)
				cost += BROKEN_COST              // bots couldn't get up or down it
			if (g_SeenAt[b] == g_Search && cost >= g_Cost[b])
				continue
			g_SeenAt[b] = g_Search
			g_Cost[b] = cost
			g_HpAt[b] = g_HpAt[a]
			g_Parent[b] = a
			heap_push(b, cost + center_dist(b, g))
		}
	}
	return best
}

// The ladder link between two areas of a route (-1: they're joined on foot)
ladder_between(a, b)
{
	for (new c = g_AFirst[a], end = g_AFirst[a + 1]; c < end; c++)
		if (g_Conn[c] == b)
			return -1
	for (new l = 0; l < g_LadN; l++)
		if ((g_LadA[l] == a && g_LadB[l] == b) || (g_LadA[l] == b && g_LadB[l] == a))
			return l
	return -1
}

// Which way a ladder faces along its thin axis (1 / -1: + / -), from the wall it's on - solid a few units to
// one side of it near its top and halfway up, open to the other. 0: can't tell
Float:ladder_out(const Float:mn[3], const Float:mx[3], bool:thinX)
{
	new Float:lx = (mn[0] + mx[0]) * 0.5, Float:ly = (mn[1] + mx[1]) * 0.5
	new votes
	for (new k = 0; k < 2; k++)
	{
		new Float:z = k ? (mn[2] + mx[2]) * 0.5 : mx[2] - 20.0
		new Float:p[3], Float:q[3]
		p[0] = q[0] = lx
		p[1] = q[1] = ly
		p[2] = q[2] = z
		if (thinX)
		{
			p[0] = mx[0] + 4.0
			q[0] = mn[0] - 4.0
		}
		else
		{
			p[1] = mx[1] + 4.0
			q[1] = mn[1] - 4.0
		}
		new bool:plusSolid = engfunc(EngFunc_PointContents, p) == CONTENTS_SOLID
		new bool:minusSolid = engfunc(EngFunc_PointContents, q) == CONTENTS_SOLID
		if (plusSolid != minusSolid)
			votes += plusSolid ? -1 : 1
	}
	return votes > 0 ? 1.0 : (votes < 0 ? -1.0 : 0.0)
}

// The floors a climber steps off onto: at its top, just behind its wall (a roof's edge the ladder is flush
// with); at its foot, just out from it. Area middles are no good for it - a roof's area can be 200 off and
// higher or lower than the roof by the ladder (bots stopped climbing short of the top and fell back down)
ladder_floors(l)
{
	new Float:p[3], Float:q[3], Float:frac, Float:end[3]
	p[0] = g_LadX[l] - g_LadNX[l] * 20.0
	p[1] = g_LadY[l] - g_LadNY[l] * 20.0
	p[2] = g_LadTop[l] + 72.0
	q = p
	q[2] = g_LadTop[l] - 120.0
	engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, 0)
	get_tr2(0, TR_flFraction, frac)
	get_tr2(0, TR_vecEndPos, end)
	g_LadTopZ[l] = (frac < 1.0 && frac > 0.0) ? end[2] : -9999.0
	p[0] = g_LadX[l] + g_LadNX[l] * 24.0
	p[1] = g_LadY[l] + g_LadNY[l] * 24.0
	p[2] = g_LadBot[l] + 48.0
	q = p
	q[2] = g_LadBot[l] - 200.0
	engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, 0)
	get_tr2(0, TR_flFraction, frac)
	get_tr2(0, TR_vecEndPos, end)
	g_LadFootZ[l] = (frac < 1.0 && frac > 0.0) ? end[2] : -9999.0
}

// The floor a route's ladder takes the bot to: the one by the ladder at that end, else the area's own
Float:ladder_floor(lad, b)
{
	new Float:z = ladder_up(lad, area_z(b, g_ACx[b], g_ACy[b])) ? g_LadTopZ[lad] : g_LadFootZ[lad]
	return z > -9000.0 ? z : area_z(b, g_ACx[b], g_ACy[b])
}

// Each func_ladder: the areas beside it (within 40 units, a clear line to it) whose floor is at its
// foot, and those whose floor is at its top, at least a jump higher
link_ladders()
{
	g_LadN = 0
	arrayset(g_OnLad, false, MAX_AREAS)
	if (!g_Loaded)
		return
	new ent = -1, Float:mn[3], Float:mx[3], ladders
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_ladder")) > 0)
	{
		pev(ent, pev_absmin, mn)
		pev(ent, pev_absmax, mx)
		new Float:lx = (mn[0] + mx[0]) * 0.5, Float:ly = (mn[1] + mx[1]) * 0.5
		new foot[8], nf, top[8], nt
		new Float:fzv[8]
		// (the floor at a ladder's top often has no area of its own on a map's learned mesh - a roof edge the
		// bots never walked: then the nearest area up there in a straight line from the top, up to 240 off.
		// hns_floppytown: the hiders' spawn roof, 170 from its ladder, was cut off from everyone else)
		for (new pass = 0; pass < 2 && (pass == 0 || nt == 0); pass++)
		for (new a = 0; a < g_Areas; a++)
		{
			new Float:dx = floatmax(0.0, floatmax(g_AX0[a] - mx[0], mn[0] - g_AX1[a]))
			new Float:dy = floatmax(0.0, floatmax(g_AY0[a] - mx[1], mn[1] - g_AY1[a]))
			new Float:reach = pass ? 240.0 : 40.0
			if (dx > reach || dy > reach)
				continue
			new Float:p[3], Float:q[3]
			p[0] = floatclamp(lx, g_AX0[a], g_AX1[a])
			p[1] = floatclamp(ly, g_AY0[a], g_AY1[a])
			p[2] = area_z(a, p[0], p[1])
			new bool:isFoot = !pass && p[2] > mn[2] - 48.0 && p[2] < mn[2] + 40.0
			new bool:isTop = p[2] > mx[2] - 48.0 && p[2] < mx[2] + 40.0
			if (!isFoot && !isTop)
				continue
			// (on the ladder's side of the wall it's on)
			p[2] += 36.0
			q[0] = lx; q[1] = ly; q[2] = floatclamp(p[2], mn[2] + 8.0, mx[2] - 8.0)
			new Float:frac, Float:hit[3]
			engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, 0)
			get_tr2(0, TR_flFraction, frac)
			get_tr2(0, TR_vecEndPos, hit)
			// (the ladder's middle is often in the wall it's on - a line that stops at the wall right at the
			// ladder reached it: on hns_floppytown this rule threw out 25 of its 34 ladders)
			if (frac < 1.0 && (floatmax(0.0, floatmax(mn[0] - hit[0], hit[0] - mx[0])) > 20.0 || floatmax(0.0, floatmax(mn[1] - hit[1], hit[1] - mx[1])) > 20.0))
				continue
			// (a top found off to one side - pass 1 - has floor all the way to the ladder: on hns_gtgcity one 195 off
			// across a gap had bots walk off it 930 down, a fall to death a round)
			if (pass && isTop && !floor_between(p, lx, ly))
				continue
			if (isFoot && nf < sizeof foot)
			{
				fzv[nf] = p[2] - 36.0
				foot[nf++] = a
			}
			else if (isTop && nt < sizeof top)
				top[nt++] = a
		}
		if (g_LadVerbose)
			log_amx("  func_ladder %d: %.0f %.0f %.0f .. %.0f %.0f %.0f: %d foot areas, %d top areas", ent, mn[0], mn[1], mn[2], mx[0], mx[1], mx[2], nf, nt)
		new bool:any
		for (new i = 0; i < nf; i++)
			for (new j = 0; j < nt; j++)
			{
				if (g_ACz[top[j]] - fzv[i] < 60.0 || g_LadN >= MAX_LADLINKS)
					continue
				g_LadA[g_LadN] = foot[i]
				g_LadB[g_LadN] = top[j]
				g_LadCost[g_LadN] = (mx[2] - mn[2]) * 1.5 + 50.0
				g_LadX[g_LadN] = lx
				g_LadY[g_LadN] = ly
				// (its thin side faces out from the wall it's on: away from the solid side, or where that can't be
				// told, to the side its foot's floor is on)
				new bool:thinX = mx[0] - mn[0] < mx[1] - mn[1]
				new Float:out = ladder_out(mn, mx, thinX)
				if (out == 0.0)
					out = (thinX ? g_ACx[foot[i]] >= lx : g_ACy[foot[i]] >= ly) ? 1.0 : -1.0
				g_LadNX[g_LadN] = thinX ? out : 0.0
				g_LadNY[g_LadN] = thinX ? 0.0 : out
				g_LadTop[g_LadN] = mx[2]
				g_LadBot[g_LadN] = mn[2]
				g_LadEnt[g_LadN] = ent
				ladder_floors(g_LadN)
				g_LadFail[g_LadN] = 0
				g_LadFailUp[g_LadN] = 0
				g_LadFailDown[g_LadN] = 0
				g_OnLad[foot[i]] = true
				g_OnLad[top[j]] = true
				g_LadN++
				any = true
			}
		if (any)
			ladders++
	}
	if (g_LadN)
		log_amx("Bot navigation: %d ladders join %d pairs of areas (for floods that climb)", ladders, g_LadN)
}

// Low walls the learning never hopped: a mesh learned from bots walking a map has no link over a kerb a step too high
// (30 units), so the two sides were two maps - hns_green_me's stream has a 30-unit kerb each side along its whole
// length, and 169 of its 400 areas were cut off from both teams (the seekers stood on one bank, the hiders the
// other). Here: two areas side by side (under 80 apart), level, with no link, a standing player's box blocked at
// walking height but clear a jump higher, and floor on the far side - a link each way, taken with a jump
link_ridges()
{
	g_Ridges = 0
	g_Drops = 0
	arrayset(g_RidgeArea, false, MAX_AREAS)
	if (!g_Loaded)
		return
	g_PocketDrops = get_pcvar_num(g_pNoWay) != 0
	if (g_PocketDrops)
		mark_traps()
	g_RidgesDone = true
	static stamp[MAX_AREAS]
	arrayset(stamp, -1, MAX_AREAS)
	for (new a = 0; a < g_Areas && g_Ridges < MAX_RIDGES; a++)
	{
		// (the areas near it: from the index when there is one)
		new x0, y0, x1, y1
		if (g_GridOk)
		{
			x0 = clamp(floatround((g_AX0[a] - 84.0 - g_GX) / g_GCell, floatround_floor), 0, g_GW - 1)
			x1 = clamp(floatround((g_AX1[a] + 84.0 - g_GX) / g_GCell, floatround_floor), 0, g_GW - 1)
			y0 = clamp(floatround((g_AY0[a] - 84.0 - g_GY) / g_GCell, floatround_floor), 0, g_GH - 1)
			y1 = clamp(floatround((g_AY1[a] + 84.0 - g_GY) / g_GCell, floatround_floor), 0, g_GH - 1)
		}
		else
		{
			x0 = y0 = 0
			x1 = y1 = 0
		}
		for (new cy = y0; cy <= y1; cy++)
		for (new cx = x0; cx <= x1; cx++)
		{
			new from = g_GridOk ? g_GFirst[cy * g_GW + cx] : 0, to = g_GridOk ? g_GFirst[cy * g_GW + cx + 1] : g_Areas
			for (new k = from; k < to && g_Ridges < MAX_RIDGES; k++)
			{
				new b = g_GridOk ? g_GList[k] : k
				if (b == a || stamp[b] == a)
					continue
				stamp[b] = a
				if (g_Drops < MAX_DROPS && drop_off(a, b))
				{
					g_DropA[g_Drops] = a
					g_DropB[g_Drops] = b
					g_Drops++
					continue
				}
				if (b < a)
					continue
				if (ridge_between(a, b))
				{
					g_RidgeA[g_Ridges] = a
					g_RidgeB[g_Ridges] = b
					g_RidgeArea[a] = g_RidgeArea[b] = true
					g_Ridges++
				}
			}
		}
	}
	if (!g_Ridges && !g_Drops)
		return
	// (into the areas' link lists, both ways)
	static newConn[MAX_CONNS], newFirst[MAX_AREAS + 1]
	new n = 0, r = 0
	for (new a = 0; a < g_Areas; a++)
	{
		g_RFirst[a] = r
		if (g_RidgeArea[a])
			for (new k = 0; k < g_Ridges; k++)
			{
				if (g_RidgeA[k] == a)
					g_RList[r++] = g_RidgeB[k]
				else if (g_RidgeB[k] == a)
					g_RList[r++] = g_RidgeA[k]
			}
		newFirst[a] = n
		for (new c = g_AFirst[a], end = g_AFirst[a + 1]; c < end && n < MAX_CONNS; c++)
			newConn[n++] = g_Conn[c]
		for (new k = 0; k < g_Drops && n < MAX_CONNS; k++)
			if (g_DropA[k] == a)
				newConn[n++] = g_DropB[k]
		if (!g_RidgeArea[a])
			continue
		for (new k = 0; k < g_Ridges && n < MAX_CONNS; k++)
		{
			if (g_RidgeA[k] == a)
				newConn[n++] = g_RidgeB[k]
			else if (g_RidgeB[k] == a)
				newConn[n++] = g_RidgeA[k]
		}
	}
	newFirst[g_Areas] = n
	g_RFirst[g_Areas] = r
	for (new a = 0; a <= g_Areas; a++)
		g_AFirst[a] = newFirst[a]
	for (new c = 0; c < n; c++)
	{
		g_Conn[c] = newConn[c]
		g_ConnFail[c] = 0
	}
	g_Conns = n
	log_amx("Bot navigation: %d links over low walls (taken with a jump), %d off ledges", g_Ridges, g_Drops)
}

// A drop off a's edge at w with a kerb or low rail along the lip that a walk can't step over (more than a step, under
// a crouch-jump): hop it. Chase runners on hns_snowtown pressed into a 23-high lip over its west pit (2377 to 185)
// for seconds with a seeker coming - the mesh had it as a plain walk-off
bool:lip_at(a, const Float:w[3])
{
	new Float:ux = w[0] - g_ACx[a], Float:uy = w[1] - g_ACy[a], Float:l = floatsqroot(ux * ux + uy * uy)
	if (l < 1.0)
		return false
	ux /= l; uy /= l
	new Float:p[3], Float:q[3], Float:frac
	p[0] = floatclamp(w[0] - ux * 20.0, g_AX0[a], g_AX1[a]); p[1] = floatclamp(w[1] - uy * 20.0, g_AY0[a], g_AY1[a])
	p[2] = area_z(a, p[0], p[1]) + 38.0
	q[0] = w[0] + ux * 24.0; q[1] = w[1] + uy * 24.0; q[2] = p[2]
	engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
	get_tr2(0, TR_flFraction, frac)
	if (get_tr2(0, TR_StartSolid) || frac >= 1.0)
		return false
	// (clear a hop's height up: a kerb, not a wall)
	p[2] += 45.0; q[2] += 45.0
	engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
	get_tr2(0, TR_flFraction, frac)
	return !get_tr2(0, TR_StartSolid) && !get_tr2(0, TR_AllSolid) && frac >= 1.0
}

bool:ridge_between(a, b)
{
	if (floatabs(g_ACz[a] - g_ACz[b]) > 24.0)
		return false
	new Float:dx = floatmax(0.0, floatmax(g_AX0[b] - g_AX1[a], g_AX0[a] - g_AX1[b]))
	new Float:dy = floatmax(0.0, floatmax(g_AY0[b] - g_AY1[a], g_AY0[a] - g_AY1[b]))
	if (dx > 80.0 || dy > 80.0 || dx * dx + dy * dy > 6400.0 || has_link(a, b) || has_link(b, a))
		return false
	// (the nearest points of the two, then 20 back into each)
	new Float:p[3], Float:q[3]
	q[0] = floatclamp(g_ACx[a], g_AX0[b], g_AX1[b]); q[1] = floatclamp(g_ACy[a], g_AY0[b], g_AY1[b])
	p[0] = floatclamp(q[0], g_AX0[a], g_AX1[a]); p[1] = floatclamp(q[1], g_AY0[a], g_AY1[a])
	q[0] = floatclamp(p[0], g_AX0[b], g_AX1[b]); q[1] = floatclamp(p[1], g_AY0[b], g_AY1[b])
	new Float:ux = q[0] - p[0], Float:uy = q[1] - p[1], Float:l = floatsqroot(ux * ux + uy * uy)
	if (l < 1.0)
	{
		ux = g_ACx[b] - g_ACx[a]; uy = g_ACy[b] - g_ACy[a]; l = floatmax(floatsqroot(ux * ux + uy * uy), 1.0)
	}
	ux /= l; uy /= l
	p[0] = floatclamp(p[0] - ux * 20.0, g_AX0[a], g_AX1[a]); p[1] = floatclamp(p[1] - uy * 20.0, g_AY0[a], g_AY1[a])
	q[0] = floatclamp(q[0] + ux * 20.0, g_AX0[b], g_AX1[b]); q[1] = floatclamp(q[1] + uy * 20.0, g_AY0[b], g_AY1[b])
	new Float:zb = area_z(b, q[0], q[1])
	p[2] = area_z(a, p[0], p[1]) + 38.0
	q[2] = zb + 38.0
	new Float:frac
	engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
	get_tr2(0, TR_flFraction, frac)
	if (frac >= 1.0 && !get_tr2(0, TR_StartSolid))
		return false            // (open at walking height: the learner had its reasons - a gap, a drop - left alone)
	p[2] += 45.0; q[2] += 45.0
	engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
	get_tr2(0, TR_flFraction, frac)
	if (frac < 1.0 || get_tr2(0, TR_StartSolid) || get_tr2(0, TR_AllSolid))
		return false
	// (the far side's floor where the area says: not a hop into a hole)
	new Float:d[3]
	q[2] = zb + 20.0
	d[0] = q[0]; d[1] = q[1]; d[2] = zb - 30.0
	engfunc(EngFunc_TraceLine, q, d, IGNORE_MONSTERS, 0, 0)
	get_tr2(0, TR_flFraction, frac)
	if (frac >= 1.0)
		return false
	// (and floor on along where a hop at a run lands - 180 on past the wall: a hop over a kerb onto a narrow walk
	// with a drop past it went on over the drop)
	for (new Float:t = 24.0; t <= 180.0; t += 24.0)
	{
		new Float:at[3], Float:below[3]
		at[0] = q[0] + ux * t; at[1] = q[1] + uy * t; at[2] = zb + 20.0
		engfunc(EngFunc_TraceLine, q, at, IGNORE_MONSTERS, 0, 0)
		get_tr2(0, TR_flFraction, frac)
		if (frac < 1.0)
			break
		below[0] = at[0]; below[1] = at[1]; below[2] = zb - 64.0
		engfunc(EngFunc_TraceLine, at, below, IGNORE_MONSTERS, 0, 0)
		get_tr2(0, TR_flFraction, frac)
		if (frac >= 1.0)
			return false
	}
	return true
}

// a drops onto b: b lower by more than a step and up to LEDGE_DROP, beside a's edge (under 48 off it), no link
// a to b yet; from 20 inside a, a standing player's box gets out over b at a's height and down onto it
bool:drop_off(a, b)
{
	// (only off an area the mesh has no way out of at all: drops added anywhere else were taken where the bot's line to
	// its next crossing ran past the checked landing - hns_gtgcity's ladder ledge, five falls to death a run - and they
	// opened pits the seekers' search never got down into: Classic seekers on hnsbr_hoppa won no round)
	// (or, botnav_noway 1, out of a pocket with no way back to the spawns to an area with one: a way out, never a way in)
	new bool:pocketOut = g_PocketDrops && g_Trap[a] && !g_Trap[b]
	if (!pocketOut && (g_AFirst[a + 1] > g_AFirst[a] || g_OnLad[a] || has_way_in(a)))
		return false
	new Float:dz = g_ACz[a] - g_ACz[b]
	if (dz <= 24.0 || dz > LEDGE_DROP)
		return false
	new Float:dx = floatmax(0.0, floatmax(g_AX0[b] - g_AX1[a], g_AX0[a] - g_AX1[b]))
	new Float:dy = floatmax(0.0, floatmax(g_AY0[b] - g_AY1[a], g_AY0[a] - g_AY1[b]))
	if (dx > 48.0 || dy > 48.0 || has_link(a, b))
		return false
	// (where on b: its nearest point to a's middle, pushed out past a's edge if it's under a)
	new Float:q[3], Float:p[3]
	q[0] = floatclamp(g_ACx[a], g_AX0[b], g_AX1[b]); q[1] = floatclamp(g_ACy[a], g_AY0[b], g_AY1[b])
	p[0] = floatclamp(q[0], g_AX0[a], g_AX1[a]); p[1] = floatclamp(q[1], g_AY0[a], g_AY1[a])
	new Float:ux = q[0] - p[0], Float:uy = q[1] - p[1], Float:l = floatsqroot(ux * ux + uy * uy)
	if (l < 1.0)
	{
		// (b reaches under a: out over the nearest edge of a that b is past)
		ux = g_ACx[b] - g_ACx[a]; uy = g_ACy[b] - g_ACy[a]
		l = floatmax(floatsqroot(ux * ux + uy * uy), 1.0)
	}
	ux /= l; uy /= l
	// (the edge of a, that way)
	new Float:ex = p[0], Float:ey = p[1]
	for (new i = 0; i < 64 && ex >= g_AX0[a] && ex <= g_AX1[a] && ey >= g_AY0[a] && ey <= g_AY1[a]; i++)
	{
		ex += ux * 8.0; ey += uy * 8.0
	}
	p[0] = floatclamp(ex - ux * 20.0, g_AX0[a], g_AX1[a]); p[1] = floatclamp(ey - uy * 20.0, g_AY0[a], g_AY1[a])
	new Float:za = area_z(a, p[0], p[1])
	p[2] = za + 38.0
	// (then out past it to where a player's box drops - the floor often goes on a little past the area's edge -
	// still over b, up to 64 out)
	new Float:over[3], Float:down[3], Float:end[3], Float:frac, Float:zb
	for (new k = 16; k <= 64; k += 8)
	{
		over[0] = ex + ux * float(k); over[1] = ey + uy * float(k); over[2] = za + 38.0
		if (over[0] < g_AX0[b] - 16.0 || over[0] > g_AX1[b] + 16.0 || over[1] < g_AY0[b] - 16.0 || over[1] > g_AY1[b] + 16.0)
			continue
		zb = area_z(b, floatclamp(over[0], g_AX0[b], g_AX1[b]), floatclamp(over[1], g_AY0[b], g_AY1[b]))
		if (za - zb <= 24.0 || za - zb > LEDGE_DROP)
			return false
		engfunc(EngFunc_TraceHull, p, over, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
		get_tr2(0, TR_flFraction, frac)
		if (frac < 1.0 || get_tr2(0, TR_StartSolid))
			return false              // (a wall or a rail in the way)
		down[0] = over[0]; down[1] = over[1]; down[2] = zb + 36.0
		engfunc(EngFunc_TraceHull, over, down, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
		get_tr2(0, TR_vecEndPos, end)
		if (g_LadVerbose)
			log_amx("    drop %d-%d: %d out at %.0f %.0f, down to %.0f (b %.0f)", a, b, k, over[0], over[1], end[2], zb + 36.0)
		if (get_tr2(0, TR_StartSolid) || end[2] > za + 38.0 - 24.0)
			continue                  // (still over the ledge)
		// (lands on b's floor, or on a step on the way down to it - hns_snowtown's ledge has a step 120 above the
		// yard that the mesh has no area for: the bot walks off that onto b)
		if (end[2] <= zb + 36.0 - 20.0)
			return false
		// (the drop itself - to where it first lands - one that barely hurts (200), as a player takes without a
		// thought: drops of 288 and 320 the routes took killed hiders a knife or two down already, on hns_floppytown and
		// hns_2k12. Up to 300 only off an area with no other way out - hns_snowtown's T-spawn ledge: off it is the game)
		if (za - (end[2] - 36.0) > 300.0)
			return false
		// (and goes on landing where it would at a run: off a ledge at 250 a bot flies on as far as the fall takes -
		// 200 units off a 256 ledge. Floor all the way out there, none of it far below b: a narrow ledge for b with a
		// pit past it was where a run off the top ended, hns_snowtown's seekers dead at the foot of its ladder 24)
		new Float:travel = 250.0 * floatsqroot(2.0 * floatmax(za - (end[2] - 36.0), 1.0) / 800.0) + 24.0
		for (new Float:t = 24.0; t <= travel; t += 24.0)
		{
			new Float:at[3], Float:below[3]
			at[0] = over[0] + ux * t; at[1] = over[1] + uy * t; at[2] = za + 38.0
			engfunc(EngFunc_TraceHull, over, at, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
			get_tr2(0, TR_flFraction, frac)
			if (frac < 1.0)
				break                 // (a wall out there: it stops the flight, and drops it where it's been checked)
			below[0] = at[0]; below[1] = at[1]; below[2] = zb - 64.0
			engfunc(EngFunc_TraceHull, at, below, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
			get_tr2(0, TR_flFraction, frac)
			if (frac >= 1.0)
				return false          // (nothing under it down to well below b: a pit past the landing)
		}
		return true
	}
	return false
}

// Floor (within 40 below) every 16 units from p (a standing origin, 36 up) to 24 short of (x, y)
bool:floor_between(const Float:p[3], Float:x, Float:y)
{
	new Float:dx = x - p[0], Float:dy = y - p[1], Float:l = floatsqroot(dx * dx + dy * dy)
	if (l <= 40.0)
		return true
	new Float:a[3], Float:b[3], Float:frac
	for (new Float:t = 16.0; t < l - 24.0; t += 16.0)
	{
		a[0] = p[0] + dx / l * t; a[1] = p[1] + dy / l * t; a[2] = p[2]
		b[0] = a[0]; b[1] = a[1]; b[2] = p[2] - 36.0 - 40.0
		engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, 0, 0)
		get_tr2(0, TR_flFraction, frac)
		if (frac >= 1.0)
			return false
	}
	return true
}

// Some area links to a, or a ladder reaches it - (an island, no way in or out but the spawn on it: hns_snowtown's T
// ledge. hns_tyo's T roof has a ladder up: Ts given a drop off it took it every round, 34 a time, back up and off again)
bool:has_way_in(a)
{
	for (new c = 0; c < g_AFirst[g_Areas]; c++)
		if (g_Conn[c] == a)
			return true
	return false
}

bool:has_link(a, b)
{
	for (new c = g_AFirst[a], end = g_AFirst[a + 1]; c < end; c++)
		if (g_Conn[c] == b)
			return true
	return false
}

bool:is_ridge(a, b)
{
	if (!g_RidgeArea[a] || !g_RidgeArea[b])
		return false
	for (new k = g_RFirst[a], end = g_RFirst[a + 1]; k < end; k++)
		if (g_RList[k] == b)
			return true
	return false
}

load_jumps()
{
	g_Jumps = 0
	arrayset(g_JFirst, 0, MAX_AREAS + 1)
	for (new i = 1; i <= 32; i++)
		arrayset(g_JmpFails[i], 0, MAX_JUMPS)
	if (!g_Loaded)
		return
	new map[64], path[96]
	get_mapname(map, charsmax(map))
	formatex(path, charsmax(path), "maps/%s.jmp", map)
	new f = fopen(path, "rt", true)
	g_JfOurs = false
	g_JfState = 0
	if (!f)
	{
		// (none for this map: found here, when asked)
		if (get_pcvar_num(g_pJumpFind) && map_name_ok(map))
		{
			g_JfState = 1
			g_JfA = g_JfB = g_JfFound = 0
			log_amx("Bot navigation: no jump links for %s - finding them", map)
		}
		return
	}
	new line[256], t[15][16], lines, firstSeen, otherNotes
	while (!feof(f) && g_Jumps < MAX_JUMPS)
	{
		fgets(f, line, charsmax(line))
		trim(line)
		// (ours - the finder's - only when its first line says so and nothing else is noted in it: a pack's file, a
		// person's own, one the Nav Fixer made, are never written over)
		if (line[0] && !firstSeen)
		{
			firstSeen = 1
			if (equal(line, "# found in game", 15))
				g_JfOurs = true
			else if (line[0] == '#')
				otherNotes++
		}
		else if (line[0] == '#')
			otherNotes++
		if (!line[0] || line[0] == '#')
			continue
		lines++
		if (parse(line, t[0], 15, t[1], 15, t[2], 15, t[3], 15, t[4], 15, t[5], 15, t[6], 15, t[7], 15, t[8], 15, t[9], 15,
			t[10], 15, t[11], 15, t[12], 15, t[13], 15, t[14], 15) < 15)
			continue
		new ia = str_to_num(t[0]), ib = str_to_num(t[1])
		if (ia < 0 || ia >= MAX_IDMAP || ib < 0 || ib >= MAX_IDMAP || g_IdMap[ia] < 0 || g_IdMap[ib] < 0)
			continue
		new j = g_Jumps
		g_JmpA[j] = g_IdMap[ia]
		g_JmpB[j] = g_IdMap[ib]
		g_JmpKind[j] = str_to_num(t[2])
		for (new k = 0; k < 3; k++)
		{
			g_JmpO[j][k] = str_to_float(t[3 + k])
			g_JmpL[j][k] = str_to_float(t[12 + k])
		}
		g_JmpYaw[j] = str_to_float(t[6])
		// (a file from anywhere is read as numbers in a player's reach: a kind 1-4, a run-up's speed and length)
		g_JmpKind[j] = clamp(g_JmpKind[j], 1, 4)
		g_JmpSpeed[j] = floatclamp(str_to_float(t[7]), 100.0, 300.0)
		g_JmpDuck[j] = str_to_num(t[8]) != 0
		g_JmpRun[j] = floatclamp(str_to_float(t[9]), 16.0, 200.0)
		g_JmpMiss[j] = str_to_float(t[11])
		// (and the takeoff in its own area, the landing in the other's)
		if (!in_area(g_JmpA[j], g_JmpO[j]) && box_gap_pt(g_JmpA[j], g_JmpO[j]) > 24.0)
			continue
		if (box_gap_pt(g_JmpB[j], g_JmpL[j]) > 24.0)
			continue
		g_JmpOk[j] = g_JmpBad[j] = g_JmpSeen[j] = 0
		// (what's under its flight, from the takeoff: a miss over a deep drop kills, whatever the finder's noisy tries
		// said - none of them missed on hns_floppytown's roof gap, and bots that did fell 865 to their death)
		g_JmpMiss[j] = floatmax(g_JmpMiss[j], jump_under(j))
		g_JmpChecked[j] = g_JmpOff[j] = g_JmpEasy[j] = false
		g_JmpVmin[j] = g_JmpSpeed[j]
		g_JmpVminG[j][0] = g_JmpVminG[j][1] = g_JmpVminG[j][2] = g_JmpVminG[j][3] = 9999.0
		g_JmpSave[j] = 0.0
		g_JmpExpAt[j][0] = g_JmpExpAt[j][1] = 0.0
		g_Jumps++
	}
	fclose(f)
	if (otherNotes)
		g_JfOurs = false
	// (a file made for another mesh: its area numbers name other places - the PC's zm_deko2.jmp matched 2 of 260. Not
	// used; found again here if it was the finder's own and the mode finds them, never over anyone else's)
	if (lines >= 8 && g_Jumps * 2 < lines)
	{
		log_amx("Bot navigation: %s is for another nav (%d of %d links fit this one) - not used", path, g_Jumps, lines)
		g_Jumps = 0
		arrayset(g_JFirst, 0, MAX_AREAS + 1)
		if (g_JfOurs && get_pcvar_num(g_pJumpFind) && map_name_ok(map))
		{
			g_JfRedo = true
			g_JfState = 1
			g_JfA = g_JfB = g_JfFound = 0
			log_amx("Bot navigation: finding jump links for %s again", map)
		}
		return
	}
	// (each area's links out, in a list)
	new n = 0
	for (new a = 0; a < g_Areas; a++)
	{
		g_JFirst[a] = n
		for (new j = 0; j < g_Jumps; j++)
			if (g_JmpA[j] == a)
				g_JList[n++] = j
	}
	g_JFirst[g_Areas] = n
	log_amx("Bot navigation: %d jump links from %s", g_Jumps, path)
	g_JcState = g_Jumps > 0 ? 1 : 0
	g_JcArea = g_JcK = g_JcFly = g_JcEasy = g_JcShort = 0
}

// One tick's worth of the links' check (g_JcState 1): area by area, its walk flooded once, its links flown
jump_check_step()
{
	g_JfTraces = 0
	while (g_JfTraces < JF_TRACES && g_JcState == 1)
	{
		if (g_JcArea >= g_Areas)
		{
			g_JcState = 2
			log_amx("Bot navigation: %d of %d jump links fly here (%d forgiving), %d of them save %.0f+ of walk", g_JcFly, g_Jumps, g_JcEasy, g_JcShort, get_pcvar_float(g_pJumpSave))
			// (the pockets again without the links that don't fly: hns_floppytown's roof 38 was "left" by one, and its
			// Chase runners went up there and stood till they were stabbed)
			mark_traps()
			return
		}
		new a = g_JcArea, first = g_JFirst[a], end = g_JFirst[a + 1]
		if (first + g_JcK >= end)
		{
			g_JcArea++
			g_JcK = 0
			continue
		}
		if (g_JcK == 0)
		{
			// (its walk without jumps: a route's own costs)
			new keep = g_FloodJmp
			g_FloodJmp = 0
			flood(JF_SLOT, a, false, 4000.0)
			g_FloodJmp = keep
			g_JfTraces += 200
		}
		jump_check(g_JList[first + g_JcK])
		g_JcK++
	}
}

// A link's flight from its takeoff (lat units to its side) at speed sp, yaw off by dyaw: lands on its far area
bool:jc_fly(j, Float:lat, Float:sp, Float:dyaw, bool:strict = false)
{
	new Float:yaw = g_JmpYaw[j] + dyaw, Float:o[3], Float:v[3], Float:land[3]
	o[0] = g_JmpO[j][0] - floatsin(g_JmpYaw[j], degrees) * lat
	o[1] = g_JmpO[j][1] + floatcos(g_JmpYaw[j], degrees) * lat
	o[2] = g_JmpO[j][2]
	v[0] = floatcos(yaw, degrees) * sp; v[1] = floatsin(yaw, degrees) * sp; v[2] = JUMP_V
	if (jf_fly(o, v, g_JmpDuck[j] ? 0.1 : -1.0, g_JmpB[j], land))
		return true
	// (or down on the landing's level beside it, as a bot's landing counts - not for the least speed: a flight that came down
	// 80 short on a level floor "landed", and zm_deko2's count jump 35 had a least of 184 that bots at 240-250 missed 5 in 6)
	return !strict && dist2d(land, g_JmpL[j]) < 80.0 && floatabs(land[2] - g_JmpL[j][2]) < 30.0
}

jump_check(j)
{
	g_JmpChecked[j] = true
	new Float:dx = floatcos(g_JmpYaw[j], degrees), Float:dy = floatsin(g_JmpYaw[j], degrees), Float:sp = g_JmpSpeed[j]
	if (!jf_runup(g_JmpO[j], dx, dy, g_JmpRun[j]))
	{
		g_JmpOff[j] = true
		return
	}
	// (the longest clear run-up behind it, to 208: from a stand the keys need ~65 to a full run - 40 left bots at 226-231
	// for a link whose least was 244 - and a prestrafe the rest)
	for (new Float:len = 208.0; len > g_JmpRun[j]; len -= 16.0)
		if (jf_runup(g_JmpO[j], dx, dy, len))
		{
			g_JmpRun[j] = len
			break
		}
	// (at each gravity: a speed that lands from the takeoff and 4 either side - the finder's, or as much less as the
	// gravity is (the same reach) - and the least that does)
	new bool:any
	new Float:svg = get_cvar_float("sv_gravity")
	GRAV_B[3] = (svg > 50.0 && svg < 390.0) ? svg : 400.0
	for (new gb = 0; gb < 4; gb++)
	{
		g_FlyG = GRAV_B[gb]
		g_JmpVminG[j][gb] = g_JmpVhiG[j][gb] = 9999.0
		new Float:hi = -1.0
		new Float:tries[3]
		tries[0] = sp; tries[1] = sp * GRAV_B[gb] / 800.0; tries[2] = (sp + tries[1]) * 0.5
		for (new t = 0; t < (gb ? 3 : 1) && hi < 0.0; t++)
			if (jc_fly(j, 0.0, tries[t], 0.0) && jc_fly(j, 4.0, tries[t], 0.0) && jc_fly(j, -4.0, tries[t], 0.0))
				hi = tries[t]
		if (hi < 0.0)
			continue
		any = true
		g_JmpVhiG[j][gb] = hi
		new Float:lo = 60.0, Float:top = hi
		for (new i = 0; i < 5; i++)
		{
			new Float:mid = (lo + top) * 0.5
			if (jc_fly(j, 0.0, mid, 0.0, true) && jc_fly(j, 4.0, mid, 0.0, true) && jc_fly(j, -4.0, mid, 0.0, true))
				top = mid
			else
				lo = mid
		}
		g_JmpVminG[j][gb] = top
	}
	g_FlyG = 800.0
	if (!any)
	{
		g_JmpOff[j] = true
		return
	}
	g_JcFly++
	g_JmpVmin[j] = g_JmpVminG[j][0]
	if (g_JmpVminG[j][0] >= 9999.0)
	{
		// (only at a lower gravity: not for weak bots, and no shortcut sum from the full one)
		g_JmpEasy[j] = false
		jump_save(j)
		return
	}
	g_JmpEasy[j] = jc_fly(j, 0.0, sp - 12.0, 2.5) && jc_fly(j, 0.0, sp - 12.0, -2.5) && jc_fly(j, 0.0, floatmin(sp + 8.0, 320.0), 2.5)
		&& jc_fly(j, 0.0, floatmin(sp + 8.0, 320.0), -2.5)
	if (g_JmpEasy[j])
		g_JcEasy++
	jump_save(j)
}

jump_save(j)
{
	// (what it saves: the walk between the areas' middles, less middle to takeoff, the flight, landing to middle)
	new a = g_JmpA[j], b = g_JmpB[j]
	new Float:walk = g_Flood[JF_SLOT][b]
	new Float:c[3]
	c[0] = g_ACx[a]; c[1] = g_ACy[a]; c[2] = g_ACz[a] + 36.0
	new Float:via = dist2d(c, g_JmpO[j]) + dist2d(g_JmpO[j], g_JmpL[j])
	c[0] = g_ACx[b]; c[1] = g_ACy[b]
	via += dist2d(g_JmpL[j], c)
	g_JmpSave[j] = walk < 0.0 ? 99999.0 : walk - via
	if (g_JmpSave[j] >= get_pcvar_float(g_pJumpSave))
		g_JcShort++
}

// The deepest floor under a link's flight line below its takeoff's feet (2000: nothing within 1000)
Float:jump_under(j)
{
	new Float:deep, Float:p[3], Float:q[3], Float:frac
	for (new k = 1; k < 8; k++)
	{
		new Float:f = float(k) / 8.0
		p[0] = g_JmpO[j][0] + (g_JmpL[j][0] - g_JmpO[j][0]) * f
		p[1] = g_JmpO[j][1] + (g_JmpL[j][1] - g_JmpO[j][1]) * f
		p[2] = g_JmpO[j][2]
		q = p
		q[2] -= 1036.0
		engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, 0)
		get_tr2(0, TR_flFraction, frac)
		deep = floatmax(deep, frac >= 1.0 ? 2000.0 : frac * 1036.0 - 36.0)
	}
	return deep
}

// The jump link a route takes from a to b (-1 none: they're joined on foot or by a ladder)
jump_between(a, b)
{
	for (new k = g_JFirst[a], end = g_JFirst[a + 1]; k < end; k++)
		if (g_JmpB[g_JList[k]] == b && g_JmpChecked[g_JList[k]] && !g_JmpOff[g_JList[k]])
			return g_JList[k]
	return -1
}

// A prestrafe's reach (pm_shared's ground move at a bot's 100 frames a second: friction 4, accelerate 5, the wish 27.5
// degrees off the way it's going, the view turning with it): x1.115 of maxspeed at most - x1.064 after 52 units of
// run-up, 1.092 after 106, 1.105 after 161, 1.110 after 216. Only the best bots (skill 3) prestrafe
Float:prestrafe(Float:run)
{
	if (run < 52.0)
		return 1.0 + 0.064 * run / 52.0
	if (run < 106.0)
		return 1.064 + 0.028 * (run - 52.0) / 54.0
	if (run < 161.0)
		return 1.092 + 0.013 * (run - 106.0) / 55.0
	if (run < 216.0)
		return 1.105 + 0.005 * (run - 161.0) / 55.0
	return 1.110
}

// The fastest a bot can take off on link j: its run speed, a prestrafe's more for the best over a run-up that allows one
Float:takeoff_cap(id, j, Float:run)
{
	// (a prestrafe by keys for the best, over a run-up long enough: its first 64 to get to a full run from the start's
	// slow-down, the rest strafing with the view turned 27.5 off the run - what pm_shared's ground move gives for it)
	// (the keys' zigzag gets 0.8 of the ideal curve's gain: 271 at 250 over a 208 run-up, where the curve says 275)
	if (g_JumpSkill[id] >= 3 && g_JmpRun[j] >= 100.0)
		return run * (1.0 + (prestrafe(g_JmpRun[j] - 64.0) - 1.0) * 0.8)
	return run
}

// The gravity a bot jumps with, as the check's bucket it's no lighter than: 0 800, 1 600, 2 400
grav_b(id)
{
	new Float:g = 1.0
	pev(id, pev_gravity, g)
	if (g <= 0.0)
		g = 1.0
	g *= get_cvar_float("sv_gravity")
	if (GRAV_B[3] < 399.0 && g <= GRAV_B[3] + 1.0)
		return 3
	return g <= 401.0 ? 2 : (g <= 601.0 ? 1 : 0)
}

// How fast a bot can run with what it holds (its maxspeed, the server's sv_maxspeed)
Float:run_speed(id)
{
	new Float:m = 250.0
	pev(id, pev_maxspeed, m)
	if (m <= 1.0)
		m = 250.0
	return floatmin(m, get_cvar_float("sv_maxspeed"))
}

// A bot that may put its knife out for a jump's run-up: a person's speed with a knife (250) where what it holds is
// slower, and nothing going on - no enemy seen for 8 s, not hurt for 8 s. Zombies hold knives already
bool:may_swap(id)
{
	new Float:now = get_gametime()
	if (now - g_SeenFoeAt[id] < 8.0 || now - g_JmpHurtAt[id] < 8.0 || get_user_weapon(id) == CSW_KNIFE)
		return false
	return !(pev(id, pev_button) & (IN_ATTACK | IN_ATTACK2 | IN_RELOAD | IN_USE))
}

// Whether route searches now may take jump link j (g_UseJmp, g_JmpMaxKind, g_JmpSeenBit, g_RouteId: compute_path's)
bool:jump_usable(j)
{
	if (g_JmpKind[j] > g_JmpMaxKind || !g_JmpChecked[j] || g_JmpOff[j])
		return false
	// (only real shortcuts: a run from or after someone takes ones that save less)
	if (g_JmpSave[j] < get_pcvar_float(g_pJumpSave) * (g_JmpFast ? 0.6 : 1.0))
		return false
	if (g_RouteId >= 1 && g_RouteId <= 32)
	{
		// (weak bots only the forgiving ones)
		if (g_JumpSkill[g_RouteId] < 2 && !g_JmpEasy[j])
			return false
		// (not one it can't run fast enough for with what it holds - unless its knife would do and it may put it out)
		new Float:vm = g_JmpVminG[j][g_JmpGB]
		if (vm >= 9999.0)
			return false
		if (vm + 8.0 > takeoff_cap(g_RouteId, j, g_JmpRunSp)
			&& !(g_JmpCanSwap && vm + 8.0 <= takeoff_cap(g_RouteId, j, floatmin(250.0, get_cvar_float("sv_maxspeed")))))
			return false
	}
	// (a careful route's jumps: none with a fall that kills under it - in the engine 97 of 100 land, and the other 3
	// over hns_etheral's pit were seekers dead)
	if (g_SafeDrops && g_JmpMiss[j] >= DEADLY_DROP && !g_JmpAnyMiss)
		return false
	// (a bot on jumps by its skill: one over a fall that kills from skill 2 on - and at 2 only one bots mostly make; the
	// weaker take the long way round, as people who can't make it do)
	if (g_RouteId >= 1 && g_RouteId <= 32 && g_JumpAuto[g_RouteId] && g_JmpMiss[j] >= DEADLY_DROP && !g_JmpAnyMiss
		&& (g_JumpSkill[g_RouteId] < 2 || (g_JumpSkill[g_RouteId] == 2 && g_JmpBad[j] > 0 && g_JmpOk[j] < 3 * g_JmpBad[j])))
		return false
	if (g_JmpSeenBit && !(g_JmpSeen[j] & g_JmpSeenBit))
		return false
	if (g_RouteId >= 1 && g_RouteId <= 32 && g_JmpFails[g_RouteId][j] >= 2)
		return false                    // (this bot missed it twice: not for it)
	if (g_JmpBad[j] >= 6 && g_JmpBad[j] > g_JmpOk[j] * 2)
		return false                    // (nobody makes it)
	return true
}

Float:jump_cost(j)
{
	new Float:dx = g_JmpL[j][0] - g_JmpO[j][0], Float:dy = g_JmpL[j][1] - g_JmpO[j][1]
	new Float:c = floatsqroot(dx * dx + dy * dy) + 60.0 + float(g_JmpKind[j]) * 25.0
	new id = g_RouteId
	if (id < 1 || id > 32)
		return c
	new team = get_user_team(id)
	// (a teammate on it now: a queue at one takeoff fed a site one at a time - the brain's de_inferno)
	new Float:p[3]
	for (new i = 1; i <= g_MaxPlayers; i++)
	{
		if (i == id || !is_user_alive(i) || get_user_team(i) != team)
			continue
		if (g_WpJmp[i] == j)
		{
			c += 250.0
			break
		}
		pev(i, pev_origin, p)
		if (dist2d(p, g_JmpO[j]) < 40.0 && floatabs(p[2] - g_JmpO[j][2]) < 40.0)
		{
			c += 250.0
			break
		}
	}
	// (its knife out for it)
	if (g_JmpVminG[j][g_JmpGB] + 8.0 > takeoff_cap(id, j, g_JmpRunSp))
		c += 150.0
	// (a landing an enemy sees - not on a run from someone, any way out is one then, nor after someone: seen is the point)
	if (!g_JmpFast && landing_exposed(j, team))
		c += 500.0
	return c
}

// Whether an enemy of team sees link j's landing now (judged once a second a team)
bool:landing_exposed(j, team)
{
	new t = (team == 2) ? 1 : 0, Float:now = get_gametime()
	if (now - g_JmpExpAt[j][t] < 1.0)
		return g_JmpExp[j][t]
	g_JmpExpAt[j][t] = now
	new Float:l[3], Float:e[3], Float:frac
	l = g_JmpL[j]
	l[2] += 20.0
	new bool:seen
	for (new i = 1; i <= g_MaxPlayers && !seen; i++)
	{
		if (!is_user_alive(i) || get_user_team(i) == team || get_user_team(i) < 1 || get_user_team(i) > 2)
			continue
		pev(i, pev_origin, e)
		if (get_distance_f(e, l) > 2000.0)
			continue
		e[2] += 17.0
		engfunc(EngFunc_TraceLine, e, l, IGNORE_MONSTERS, i, 0)
		get_tr2(0, TR_flFraction, frac)
		seen = frac >= 1.0
	}
	g_JmpExp[j][t] = seen
	return seen
}

// The gap between two areas' boxes, seen from above (0: they touch or overlap)
Float:box_gap(a, b)
{
	new Float:dx = floatmax(0.0, floatmax(g_AX0[b] - g_AX1[a], g_AX0[a] - g_AX1[b]))
	new Float:dy = floatmax(0.0, floatmax(g_AY0[b] - g_AY1[a], g_AY0[a] - g_AY1[b]))
	return floatsqroot(dx * dx + dy * dy)
}

Float:box_gap_pt(a, const Float:p[3])
{
	new Float:dx = floatmax(0.0, floatmax(g_AX0[a] - p[0], p[0] - g_AX1[a]))
	new Float:dy = floatmax(0.0, floatmax(g_AY0[a] - p[1], p[1] - g_AY1[a]))
	return floatsqroot(dx * dx + dy * dy)
}

bool:map_name_ok(const map[])
{
	new n = strlen(map)
	if (n < 1 || n > 63)
		return false
	for (new i = 0; i < n; i++)
	{
		new c = map[i]
		if (!((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9') || c == '_' || c == '-'))
			return false
	}
	return true
}


// One tick's worth of the finder: candidate pairs from area g_JfA on, the near area's walk flooded once
jump_find_step()
{
	g_JfTraces = 0
	while (g_JfTraces < JF_TRACES && g_JfState == 1)
	{
		if (g_JfA >= g_Areas)
		{
			jump_find_write()
			return
		}
		new a = g_JfA
		if (g_JfB == 0)
			flood(JF_SLOT, a, false, 1300.0)
		for (; g_JfB < g_Areas && g_JfTraces < JF_TRACES; g_JfB++)
		{
			new b = g_JfB
			if (b == a || g_JfFound >= JF_MAX)
				continue
			new Float:gp = box_gap(a, b)
			if (gp < 16.0 || gp > 300.0 || g_ACz[b] - g_ACz[a] > 100.0 || g_ACz[a] - g_ACz[b] > 300.0 || has_link(a, b))
				continue
			new Float:w = g_Flood[JF_SLOT][b]
			if (w >= 0.0 && w <= floatmax(400.0, 3.0 * gp))
				continue
			jump_find_pair(a, b)
		}
		if (g_JfB >= g_Areas)
		{
			g_JfA++
			g_JfB = 0
		}
	}
}

// A jump's flight over the engine's hulls (standing, then ducked from duck s if >= 0), 0.02 s steps: 1 when it lands on
// b's floor; land: where it came down
bool:jf_fly(const Float:o0[3], const Float:v0[3], Float:duck, b, Float:land[3])
{
	new Float:o[3], Float:v[3], Float:e[3], Float:n[3], Float:frac, Float:t
	o = o0; v = v0
	new hull = HULL_HUMAN
	while (t < 2.0)
	{
		if (duck >= 0.0 && hull == HULL_HUMAN && t >= duck)
			hull = HULL_HEAD
		v[2] -= g_FlyG * 0.02
		e[0] = o[0] + v[0] * 0.02; e[1] = o[1] + v[1] * 0.02; e[2] = o[2] + v[2] * 0.02
		engfunc(EngFunc_TraceHull, o, e, IGNORE_MONSTERS, hull, 0, 0)
		g_JfTraces++
		get_tr2(0, TR_flFraction, frac)
		if (get_tr2(0, TR_AllSolid))
			return false
		get_tr2(0, TR_vecEndPos, o)
		if (frac < 1.0)
		{
			get_tr2(0, TR_vecPlaneNormal, n)
			if (n[2] >= 0.7 && v[2] <= 0.0)
			{
				land = o
				new Float:feet = o[2] - (hull == HULL_HEAD ? 18.0 : 36.0)
				return o[0] > g_AX0[b] - 8.0 && o[0] < g_AX1[b] + 8.0 && o[1] > g_AY0[b] - 8.0 && o[1] < g_AY1[b] + 8.0
					&& floatabs(feet - area_z(b, o[0], o[1])) < 24.0
			}
			new Float:back = v[0] * n[0] + v[1] * n[1] + v[2] * n[2]
			v[0] -= n[0] * back; v[1] -= n[1] * back; v[2] -= n[2] * back
		}
		t += 0.02
	}
	land = o
	return false
}

jump_find_pair(a, b)
{
	new Float:bx = floatclamp(g_ACx[a], g_AX0[b], g_AX1[b]), Float:by = floatclamp(g_ACy[a], g_AY0[b], g_AY1[b])
	new Float:ax = floatclamp(bx, g_AX0[a], g_AX1[a]), Float:ay = floatclamp(by, g_AY0[a], g_AY1[a])
	new Float:tx = (g_AX1[b] - g_AX0[b] > 16.0) ? floatclamp(bx + (g_ACx[b] - bx) * 0.3, g_AX0[b] + 8.0, g_AX1[b] - 8.0) : g_ACx[b]
	new Float:ty = (g_AY1[b] - g_AY0[b] > 16.0) ? floatclamp(by + (g_ACy[b] - by) * 0.3, g_AY0[b] + 8.0, g_AY1[b] - 8.0) : g_ACy[b]
	new Float:yaw = floatatan2(ty - ay, tx - ax, degrees)
	new Float:dx = floatcos(yaw, degrees), Float:dy = floatsin(yaw, degrees)
	ax -= dx * 4.0; ay -= dy * 4.0
	new Float:o[3], Float:az = area_z(a, ax, ay)
	o[0] = ax; o[1] = ay; o[2] = az + 37.0
	engfunc(EngFunc_TraceHull, o, o, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
	g_JfTraces++
	if (get_tr2(0, TR_StartSolid) || get_tr2(0, TR_AllSolid))
		return
	// (a person's kinds at 250-295, then slower runs that don't carry past a short gap's landing - a 190 zombie class's
	// jumps - then the lighter gravities of the zombie classes: 0.75 and 0.5, the ledges only they reach; kind by duck
	// and run-up, the gravity it needs at most in a 16th column)
	static const Float:speeds[10] = { 250.0, 250.0, 275.0, 295.0, 190.0, 190.0, 155.0, 155.0, 190.0, 250.0 }
	static const Float:runs[10] = { 40.0, 40.0, 120.0, 160.0, 40.0, 40.0, 40.0, 40.0, 40.0, 40.0 }
	static const bool:ducks[10] = { false, true, true, true, false, true, false, true, true, true }
	static const kinds[10] = { 1, 2, 3, 4, 1, 2, 1, 2, 2, 2 }
	new Float:land[3], Float:v[3]
	new bool:high = g_ACz[b] - g_ACz[a] > 60.0
	for (new kk = 0; kk < 14; kk++)
	{
		// (0-7 at full gravity, 8-9 at 600, 10-11 at 400 - the high pairs only the light gravities)
		new k = kk < 8 ? kk : 8 + (kk - 8) % 2
		new Float:grav = kk < 8 ? 800.0 : (kk < 10 ? 600.0 : (kk < 12 ? 400.0 : -1.0))
		if (grav < 0.0 || (high && kk < 8))
			continue
		g_FlyG = grav
		v[0] = dx * speeds[k]; v[1] = dy * speeds[k]; v[2] = JUMP_V
		if (!jf_fly(o, v, ducks[k] ? 0.1 : -1.0, b, land))
			continue
		new Float:lz = land[2]
		new Float:landed[3]
		landed = land
		if (!jf_runup(o, dx, dy, runs[k]))
			continue
		// (6 noisy tries, 5 must land; the worst a miss falls)
		new wins, Float:worst
		for (new r = 0; r < 6; r++)
		{
			new Float:yw = yaw + random_float(-2.5, 2.5), Float:sp = speeds[k] + random_float(-6.0, 6.0), Float:side = random_float(-4.0, 4.0)
			new Float:o2[3]
			o2[0] = o[0] - floatsin(yw, degrees) * side; o2[1] = o[1] + floatcos(yw, degrees) * side; o2[2] = o[2]
			v[0] = floatcos(yw, degrees) * sp; v[1] = floatsin(yw, degrees) * sp; v[2] = JUMP_V
			if (jf_fly(o2, v, ducks[k] ? 0.1 + random_float(-0.05, 0.05) : -1.0, b, land))
				wins++
			else
				worst = floatmax(worst, az - (land[2] - 36.0))
		}
		if (wins < 5)
			continue
		g_FlyG = 800.0
		formatex(g_JfLine[g_JfFound], 159, "%d %d %d %.1f %.1f %.1f %.1f %.1f %d %.1f %d %.1f %.1f %.1f %.1f %.2f", g_AId[a], g_AId[b], kinds[k],
			o[0], o[1], o[2], yaw, speeds[k], ducks[k] ? 1 : 0, runs[k], wins * 10 / 6, worst, landed[0], landed[1], lz, grav / 800.0)
		g_JfFound++
		return
	}
	g_FlyG = 800.0
}

// Clear (standing box) and floored (within 20 below) for len behind o
bool:jf_runup(const Float:o[3], Float:dx, Float:dy, Float:len)
{
	new Float:e[3], Float:frac
	e[0] = o[0] - dx * len; e[1] = o[1] - dy * len; e[2] = o[2]
	engfunc(EngFunc_TraceHull, o, e, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
	g_JfTraces++
	get_tr2(0, TR_flFraction, frac)
	if (frac < 1.0)
		return false
	for (new Float:t = 16.0; t <= len; t += 16.0)
	{
		new Float:p[3], Float:q[3]
		p[0] = o[0] - dx * t; p[1] = o[1] - dy * t; p[2] = o[2]
		q = p
		q[2] -= 20.0
		engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
		g_JfTraces++
		get_tr2(0, TR_flFraction, frac)
		if (frac >= 1.0)
			return false
	}
	return true
}

jump_find_write()
{
	g_JfState = 2
	new map[64], path[96]
	get_mapname(map, charsmax(map))
	if (!map_name_ok(map))
		return
	formatex(path, charsmax(path), "maps/%s.jmp", map)
	// (never over one that's there - the pack's, or one written meanwhile; the finder's own made for another nav it may)
	if (file_exists(path) && !g_JfRedo)
		return
	g_JfRedo = false
	new f = fopen(path, "wt")
	if (!f)
	{
		log_amx("Bot navigation: couldn't write %s", path)
		return
	}
	fputs(f, "# found in game: from to kind x y z yaw speed duck runup wins/10 worstmissfall lx ly lz maxgravity^n")
	for (new i = 0; i < g_JfFound; i++)
	{
		fputs(f, g_JfLine[i])
		fputs(f, "^n")
	}
	fclose(f)
	log_amx("Bot navigation: %d jump links found for %s", g_JfFound, map)
	load_jumps()
}

// At the map's end: a file found here loses the links bots missed far more than they made (their own two-try check)
jump_find_trim()
{
	if (!g_JfOurs || !g_Jumps)
		return
	new drop
	for (new j = 0; j < g_Jumps; j++)
		if (g_JmpBad[j] >= 3 && g_JmpBad[j] > g_JmpOk[j] * 2)
			drop++
	if (!drop)
		return
	new map[64], path[96]
	get_mapname(map, charsmax(map))
	if (!map_name_ok(map))
		return
	formatex(path, charsmax(path), "maps/%s.jmp", map)
	new f = fopen(path, "wt")
	if (!f)
		return
	fputs(f, "# found in game: from to kind x y z yaw speed duck runup wins/10 worstmissfall lx ly lz^n")
	new line[160]
	for (new j = 0; j < g_Jumps; j++)
	{
		if (g_JmpBad[j] >= 3 && g_JmpBad[j] > g_JmpOk[j] * 2)
			continue
		formatex(line, charsmax(line), "%d %d %d %.1f %.1f %.1f %.1f %.1f %d %.1f 10 %.1f %.1f %.1f %.1f^n", g_AId[g_JmpA[j]], g_AId[g_JmpB[j]], g_JmpKind[j],
			g_JmpO[j][0], g_JmpO[j][1], g_JmpO[j][2], g_JmpYaw[j], g_JmpSpeed[j], g_JmpDuck[j] ? 1 : 0, g_JmpRun[j], g_JmpMiss[j], g_JmpL[j][0], g_JmpL[j][1], g_JmpL[j][2])
		fputs(f, line)
	}
	fclose(f)
	log_amx("Bot navigation: %d jump links the bots kept missing left out of %s", drop, path)
}

// Areas with no way back to where the bots spawn, on the mesh's own links, ladders (both ways) and jump links: a pocket
// dropped into. Routes through them cost TRAP_COST (they end in one only when it's the goal): seekers who dropped onto
// hns_nova's east ledge by the way stood there the rest of the round, every route out failing
mark_traps()
{
	arrayset(g_Trap, false, MAX_AREAS)
	if (!g_Loaded)
		return
	// (the areas that link into each area: the links turned round)
	static revFirst[MAX_AREAS + 1], rev[MAX_CONNS], fill[MAX_AREAS], queue[MAX_AREAS]
	static bool:seen[MAX_AREAS]
	arrayset(revFirst, 0, MAX_AREAS + 1)
	for (new c = 0; c < g_Conns; c++)
		if (g_Conn[c] >= 0)
			revFirst[g_Conn[c] + 1]++
	for (new a = 0; a < g_Areas; a++)
		revFirst[a + 1] += revFirst[a]
	for (new a = 0; a < g_Areas; a++)
		fill[a] = revFirst[a]
	for (new a = 0; a < g_Areas; a++)
		for (new c = g_AFirst[a], end = g_AFirst[a + 1]; c < end; c++)
		{
			new b = g_Conn[c]
			if (b >= 0)
				rev[fill[b]++] = a
		}
	// (from the spawns, back along every way in)
	arrayset(seen, false, MAX_AREAS)
	new qh, qt, spawns
	new ent = -1, Float:o[3]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "info_player_start")) > 0)
	{
		pev(ent, pev_origin, o)
		new a = area_at(o)
		if (a >= 0 && !seen[a])
		{
			seen[a] = true
			queue[qt++] = a
			spawns++
		}
	}
	ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "info_player_deathmatch")) > 0)
	{
		pev(ent, pev_origin, o)
		new a = area_at(o)
		if (a >= 0 && !seen[a])
		{
			seen[a] = true
			queue[qt++] = a
			spawns++
		}
	}
	if (!spawns)
		return
	while (qh < qt)
	{
		new x = queue[qh++]
		for (new k = revFirst[x], end = revFirst[x + 1]; k < end; k++)
		{
			new a = rev[k]
			if (!seen[a])
			{
				seen[a] = true
				queue[qt++] = a
			}
		}
		// (ladders: either way)
		if (g_OnLad[x])
			for (new l = 0; l < g_LadN; l++)
			{
				new a = g_LadA[l] == x ? g_LadB[l] : (g_LadB[l] == x ? g_LadA[l] : -1)
				if (a >= 0 && !seen[a])
				{
					seen[a] = true
					queue[qt++] = a
				}
			}
		// (jump links that land here: from their takeoff - not one the load's check found doesn't fly)
		for (new j = 0; j < g_Jumps; j++)
			if (g_JmpB[j] == x && !seen[g_JmpA[j]] && !(g_JmpChecked[j] && g_JmpOff[j]))
			{
				seen[g_JmpA[j]] = true
				queue[qt++] = g_JmpA[j]
			}
	}
	new traps
	for (new a = 0; a < g_Areas; a++)
		if (!seen[a])
		{
			g_Trap[a] = true
			traps++
		}
	log_amx("Bot navigation: %d of %d areas have no way back to the spawns (pockets routes keep out of)", traps, g_Areas)
}

bool:g_pocket_at(const Float:pos[3])
{
	if (!g_Loaded || !get_pcvar_num(g_pNoWay))
		return false
	new a = place_area(pos)
	return a >= 0 && g_Trap[a]
}

// The area a player at pos is on, as area_at - but one up in the air over a pocket's lip (a hider bunny-hopping over a
// pit) is on the floor beside it, not down in the pit: seekers on hnsbr_hoppa routed after hiders in mid-hop over its
// 64-deep trenches, went down in after them and stood there the rest of the round, 45 s a round
place_area(const Float:pos[3])
{
	new a = area_at(pos)
	if (a < 0 || !g_Trap[a] || pos[2] - area_z(a, pos[0], pos[1]) < 72.0)
		return a
	new best = -1, Float:bestD = 64.0 * 64.0
	for (new b = 0; b < g_Areas; b++)
	{
		if (g_Trap[b])
			continue
		new Float:dx = pos[0] - floatclamp(pos[0], g_AX0[b], g_AX1[b])
		new Float:dy = pos[1] - floatclamp(pos[1], g_AY0[b], g_AY1[b])
		new Float:d = dx * dx + dy * dy
		if (d >= bestD)
			continue
		new Float:dz = pos[2] - area_z(b, floatclamp(pos[0], g_AX0[b], g_AX1[b]), floatclamp(pos[1], g_AY0[b], g_AY1[b]))
		if (dz < -30.0 || dz > 90.0)
			continue
		bestD = d
		best = b
	}
	return best >= 0 ? best : a
}

// The place outside g's pocket that leads into it nearest to pos: the pocket's areas from g (links either way, pocket
// areas only), then each area outside with a link into one of them. -1 none
pocket_edge(g, const Float:pos[3])
{
	static bool:in[MAX_AREAS]
	arrayset(in, false, MAX_AREAS)
	in[g] = true
	for (new more = 1, sweep = 0; more && sweep < 64; sweep++)
	{
		more = 0
		for (new a = 0; a < g_Areas; a++)
			for (new c = g_AFirst[a], end = g_AFirst[a + 1]; c < end; c++)
			{
				new b = g_Conn[c]
				if (b < 0 || !g_Trap[a] || !g_Trap[b])
					continue
				if (in[a] && !in[b])
				{
					in[b] = true
					more = 1
				}
				else if (in[b] && !in[a])
				{
					in[a] = true
					more = 1
				}
			}
	}
	new best = -1, Float:fBest = 999999.0
	for (new a = 0; a < g_Areas; a++)
	{
		if (g_Trap[a])
			continue
		for (new c = g_AFirst[a], end = g_AFirst[a + 1]; c < end; c++)
		{
			new b = g_Conn[c]
			if (b < 0 || !in[b])
				continue
			new Float:dx = pos[0] - floatclamp(pos[0], g_AX0[a], g_AX1[a]), Float:dy = pos[1] - floatclamp(pos[1], g_AY0[a], g_AY1[a])
			new Float:d = floatsqroot(dx * dx + dy * dy) + floatabs(g_ACz[a] - pos[2]) * 0.5
			if (d < fBest)
			{
				fBest = d
				best = a
			}
			break
		}
	}
	return best
}

// (farther: stop there - the areas beyond stay -1; 0 none. A flood for what's near is that much less work)
flood(slot, s, bool:ladders = false, Float:farther = 0.0)
{
	new seeds[1]
	seeds[0] = s
	return flood_from(slot, seeds, 1, ladders, farther)
}

// (from several areas at once: each area's walk to the nearest of them - Hide and Seek: Chase's "how near is any seeker")
flood_from(slot, const seeds[], nseeds, bool:ladders = false, Float:farther = 0.0)
{
	for (new a = 0; a < g_Areas; a++)
		g_Flood[slot][a] = -1.0
	new_search()
	for (new k = 0; k < nseeds; k++)
	{
		new s = seeds[k]
		if (s < 0 || g_SeenAt[s] == g_Search)
			continue
		g_SeenAt[s] = g_Search
		g_Cost[s] = 0.0
		heap_push(s, 0.0)
	}
	new reached
	new Float:reach = route_reach()
	while (g_HeapN > 0)
	{
		new a = heap_pop()
		if (g_DoneAt[a] == g_Search)
			continue
		if (farther > 0.0 && g_Cost[a] > farther)
			break
		g_DoneAt[a] = g_Search
		g_Flood[slot][a] = g_Cost[a]
		reached++
		for (new c = g_AFirst[a], end = g_AFirst[a + 1]; c < end; c++)
		{
			new b = g_Conn[c]
			if (b < 0 || g_DoneAt[b] == g_Search)
				continue
			if (ladders && drop_between(a, b) > DEADLY_DROP)
				continue
			// (no step up a crouch-jump can't make - the same as routes)
			if (-drop_between(a, b) > reach)
				continue
			new Float:cost = g_Cost[a] + edge_cost(a, b)
			if (g_SeenAt[b] == g_Search && cost >= g_Cost[b])
				continue
			g_SeenAt[b] = g_Search
			g_Cost[b] = cost
			heap_push(b, cost)
		}
		if (g_FloodJmp)
			for (new k = g_JFirst[a], end = g_JFirst[a + 1]; k < end; k++)
			{
				new j = g_JList[k], b = g_JmpB[j]
				if (g_DoneAt[b] == g_Search || (g_FloodJmp == 2 && !(g_JmpSeen[j] & g_FloodJmpBit)))
					continue
				new Float:cost = g_Cost[a] + jump_cost(j)
				if (g_SeenAt[b] == g_Search && cost >= g_Cost[b])
					continue
				g_SeenAt[b] = g_Search
				g_Cost[b] = cost
				heap_push(b, cost)
			}
		if (!ladders || !g_OnLad[a])
			continue
		for (new l = 0; l < g_LadN; l++)
		{
			new b = g_LadA[l] == a ? g_LadB[l] : (g_LadB[l] == a ? g_LadA[l] : -1)
			if (b < 0 || g_DoneAt[b] == g_Search)
				continue
			if (!g_IgnoreLadFail && ((b == g_LadB[l] && g_LadFailUp[l] >= BROKEN_FAILS) || (b == g_LadA[l] && g_LadFailDown[l] >= BROKEN_FAILS)))
				continue
			new Float:cost = g_Cost[a] + g_LadCost[l]
			if (g_SeenAt[b] == g_Search && cost >= g_Cost[b])
				continue
			g_SeenAt[b] = g_Search
			g_Cost[b] = cost
			heap_push(b, cost)
		}
	}
	g_FloodDone[slot] = true
	return reached
}

// ===========================================================================
// Routing a bot
// ===========================================================================

compute_path(id)
{
	new Float:org[3]
	pev(id, pev_origin, org)
	// standing somewhere the mesh doesn't cover (a spawn room it never learned): start
	// from the nearest area it can see, not one behind a wall it would run into forever
	new s = area_under(org)
	if (s < 0)
		s = nearest_visible_area(org)
	if (s < 0)
		s = area_at(org)
	new g = place_area(g_Goal[id])
	if (s < 0 || g < 0)
	{
		fail(id)
		return
	}

	new bool:reached
	jump_policy(id)
	g_UseLad = (g_Flags[id] & BN_LADDERS) != 0 && g_LadN > 0
	g_SafeDrops = (g_Flags[id] & (BN_LADDERS | BN_SAFE)) != 0 || (g_Care & CARE_DROPS) != 0
	g_RouteHp = float(get_user_health(id))
	g_Hurry = (g_Flags[id] & BN_HURRY) != 0
	g_DownOnly = (g_Flags[id] & BN_LADDOWN) != 0
	g_UseJmp = g_JumpMode[id] > 0 && g_Jumps > 0
	// (the weaker a bot on jumps by its skill, the dearer a jump against a walk: 0 at the top, 90 a kind at the bottom)
	g_JmpExtra = g_JumpAuto[id] ? 30.0 * float(3 - g_JumpSkill[id]) : 0.0
	g_JmpFast = (g_Flags[id] & (BN_HURRY | BN_CHASE)) != 0
	g_JmpRunSp = run_speed(id)
	g_JmpGB = grav_b(id)
	new Float:bg = 1.0
	pev(id, pev_gravity, bg)
	g_RouteReach = honest_reach((bg > 0.0 ? bg : 1.0) * get_cvar_float("sv_gravity"))
	g_JmpCanSwap = g_JmpRunSp < 249.0 && may_swap(id)
	g_JmpMaxKind = g_JumpMax[id]
	g_JmpSeenBit = (g_JumpMode[id] == 2) ? (1 << clamp(get_user_team(id) - 1, 0, 3)) : 0
	g_RouteId = id
	g_TrapOn = !g_Hurry && get_pcvar_num(g_pNoWay) != 0
	// (a bot kept out of pockets stays out on a hurried route too - a chasing seeker - to the edge; only the pocket
	// cost on the way is a calm route's, a run from someone may still drop into one)
	if (get_pcvar_num(g_pNoWay) && (g_Flags[id] & BN_NOPOCKET) && g_Trap[g] && !g_Trap[s])
	{
		new e = pocket_edge(g, g_Goal[id])
		if (e >= 0)
		{
			g_Goal[id][0] = floatclamp(g_Goal[id][0], g_AX0[e] + 16.0, g_AX1[e] - 16.0)
			g_Goal[id][1] = floatclamp(g_Goal[id][1], g_AY0[e] + 16.0, g_AY1[e] - 16.0)
			g_Goal[id][2] = area_z(e, g_Goal[id][0], g_Goal[id][1]) + 36.0
			g = e
		}
	}
	g_RouteGoal = g
	new last = astar(s, g, reached)
	// (no way from here on its own level - up on a ledge or roof it got to some other way, a ladder its brain took after
	// someone: down the ladders, then. Seekers left up on hns_nova's ledges with routes that took no ladders failed every
	// route, were sent somewhere new four times a second and stood there the rest of the round)
	if (!reached && last == s && s != g && !(g_Flags[id] & BN_LADDERS) && g_LadN > 0)
	{
		g_UseLad = true
		g_DownOnly = true
		last = astar(s, g, reached)
		if (reached || last != s)
			g_Flags[id] |= BN_LADDERS | BN_LADDOWN     // (so the route's ladders are climbed down, not walked off)
	}
	// (still none, and it has jump links: the ones with a deadly fall under them too - a walkway over hns_etheral's pit
	// that seekers jumped onto has only jumps off it, and they stood there the rest of the round)
	if (!reached && last == s && s != g && g_UseJmp)
	{
		g_JmpAnyMiss = true
		last = astar(s, g, reached)
		g_JmpAnyMiss = false
	}
	// (still none: the ladders bots have failed on too - one counted out after a fall left every seeker that had come up
	// hns_nova's east ledge with no way down, failing a route four times a second)
	if (!reached && last == s && s != g && g_LadN > 0)
	{
		g_UseLad = true
		g_DownOnly = !(g_Flags[id] & BN_LADDERS) || (g_Flags[id] & BN_LADDOWN) != 0
		g_IgnoreLadFail = true
		last = astar(s, g, reached)
		g_IgnoreLadFail = false
		if (reached || last != s)
			g_Flags[id] |= BN_LADDERS
	}
	g_UseJmp = 0
	g_JmpFast = false
	g_RouteReach = -1.0
	g_RouteId = 0
	g_JmpExtra = 0.0
	g_TrapOn = false
	g_UseLad = false
	g_SafeDrops = false
	g_RouteHp = 100.0
	g_Hurry = false
	g_DownOnly = false
	if (!reached && last == s && s != g)
	{
		fail(id)
		return
	}

	new n
	for (new a = last; a != -1 && n < MAX_AREAS; a = g_Parent[a])
		g_Tmp[n++] = a
	new len = n < MAX_PATH ? n : MAX_PATH
	for (new i = 0; i < len; i++)
		g_Path[id][i] = g_Tmp[n - 1 - i]
	g_PathLen[id] = len
	g_Truncated[id] = n > MAX_PATH
	g_Partial[id] = !reached
	// (botnav_debug 1: each route that may climb - where to, whether it gets there, how many ladders on it)
	if ((g_Flags[id] & BN_LADDERS) && g_pDebug && get_pcvar_num(g_pDebug))
	{
		new lads
		for (new i = 1; i < len; i++)
			if (ladder_between(g_Path[id][i - 1], g_Path[id][i]) >= 0)
				lads++
		log_amx("Bot navigation: %d route from area %d (z %.0f) to %d (z %.0f, goal z %.0f): %s, %d areas, %d ladders, ends at area %d (z %.0f)",
			id, s, g_ACz[s], g, g_ACz[g], g_Goal[id][2], reached ? "reaches it" : "PARTIAL", len, lads, last, g_ACz[last])
	}
	g_State[id] = BN_MOVING
	g_FailRun[id] = 0
	g_PendSince[id] = 0.0
	g_AimW[id] = 0
	g_OffTicks[id] = 0
	set_waypoint(id, 1, org)
}

// Unreachable or hopeless: callers asking to persist get another try shortly - three in a row and the caller hears
// of it (BN_FAILED): a goal nobody can get to (a hider on a ledge over the seekers' heads, gone after when it came in
// sight) kept seekers waiting on a route for minutes, the caller never told to pick something else
fail(id)
{
	if ((g_Flags[id] & BN_PERSIST) && ++g_FailRun[id] < 3)
	{
		g_State[id] = BN_PENDING
		g_WaitUntil[id] = get_gametime() + 2.0
	}
	else
	{
		g_State[id] = BN_FAILED
		g_FailRun[id] = 0
	}
}

// Waypoint w (1..len): the crossing from path area w-1 into w; w == len is the goal itself
set_waypoint(id, w, const Float:org[3])
{
	new n = g_PathLen[id]
	g_W[id] = w
	g_WpJump[id] = false
	g_WpDuck[id] = false
	g_WpJumpV[id] = 270.0
	g_WpLad[id] = -1
	g_WpJmp[id] = -1
	g_JmpAirAt[id] = 0.0
	g_WpAt[id] = get_gametime()
	g_LadNearAt[id] = 0.0
	g_LadZAt[id] = 0.0
	g_Mounting[id] = false
	if (w >= n)
	{
		new last = g_Path[id][n - 1]
		if (g_Partial[id] || g_Truncated[id])
		{
			g_Wp[id][0] = g_ACx[last]
			g_Wp[id][1] = g_ACy[last]
			g_Wp[id][2] = area_z(last, g_ACx[last], g_ACy[last])
		}
		else
			g_Wp[id] = g_Goal[id]
		g_WpDuck[id] = (g_AFlags[last] & NAV_CROUCH) != 0
	}
	else
	{
		new a = g_Path[id][w - 1], b = g_Path[id][w]
		portal(a, b, org, g_Wp[id])
		// (a jump link: to its takeoff, then the run-up and the jump - jump_frame)
		new jl = (g_JumpMode[id] > 0 && !has_link(a, b) && ladder_between(a, b) < 0) ? jump_between(a, b) : -1
		if (jl >= 0)
		{
			g_WpJmp[id] = jl
			// (too slow with what it holds: the knife for the run-up, its gun back on landing)
			if (g_JmpVminG[jl][grav_b(id)] + 8.0 > takeoff_cap(id, jl, run_speed(id)) && !g_JmpSwap[id] && may_swap(id))
			{
				new wname[32], w = get_user_weapon(id)
				if (w > 0 && get_weaponname(w, wname, charsmax(wname)) && user_has_weapon(id, CSW_KNIFE))
				{
					g_JmpSwapBack[id] = w
					g_JmpSwap[id] = true
					g_JmpSwapAt[id] = get_gametime()
					g_JsSwap++
					engclient_cmd(id, "weapon_knife")
				}
			}
			g_Wp[id][0] = g_JmpO[jl][0]
			g_Wp[id][1] = g_JmpO[jl][1]
			g_Wp[id][2] = g_JmpO[jl][2] - 36.0
			g_JmpStartAt[id] = get_gametime()
			g_Aim[id] = g_Wp[id]
			g_AimW[id] = w
			g_Best[id] = 999999.0
			g_ProgressAt[id] = get_gametime()
			return
		}
		new lad = (g_Flags[id] & BN_LADDERS) ? ladder_between(a, b) : -1
		if (lad >= 0)
		{
			// up or down a ladder: to its middle, then the climb (fw_postthink). Going down, to just behind its
			// top on the roof (a ladder in a notch of a roof's edge: the line to its middle crossed the notch, and
			// bots walked into it - 22 of 43 falls to death on hns_floppytown, all at one ladder); onto it from there
			g_WpLad[id] = lad
			g_Wp[id][0] = g_LadX[lad]
			g_Wp[id][1] = g_LadY[lad]
			g_Wp[id][2] = area_z(a, g_ACx[a], g_ACy[a])
			if (!ladder_up(lad, area_z(b, g_ACx[b], g_ACy[b])) && g_LadTopZ[lad] > -9000.0)
			{
				g_Wp[id][0] = g_LadX[lad] - g_LadNX[lad] * 20.0
				g_Wp[id][1] = g_LadY[lad] - g_LadNY[lad] * 20.0
				g_Wp[id][2] = g_LadTopZ[lad]
			}
			else if (ladder_up(lad, area_z(b, g_ACx[b], g_ACy[b])))
			{
				// (going up: square in front of its middle first - from off to one side the bot pressed into the
				// wall beside a ladder in a recess and stood there)
				g_Wp[id][0] = g_LadX[lad] + g_LadNX[lad] * 24.0
				g_Wp[id][1] = g_LadY[lad] + g_LadNY[lad] * 24.0
			}
			if (g_AimW[id] <= w)
			{
				g_AimW[id] = w
				g_Aim[id] = g_Wp[id]
			}
			g_Best[id] = 999999.0
			g_ProgressAt[id] = get_gametime()
			return
		}
		new Float:dz = g_Wp[id][2] - area_z(a, g_Wp[id][0], g_Wp[id][1])
		if (g_Deadly[b] && !g_Deadly[a])
		{
			// deadly ground ahead that the route can't go round: jump it from the edge
			g_WpJump[id] = true
			g_WpJumpV[id] = 300.0
		}
		else if (dz > STEP_HEIGHT || ((g_AFlags[a] | g_AFlags[b]) & NAV_JUMP) || is_ridge(a, b) || (dz < -STEP_HEIGHT && lip_at(a, g_Wp[id])))
		{
			g_WpJump[id] = true
			new Float:grav = g_pGravity ? get_pcvar_float(g_pGravity) : 800.0
			new Float:h = floatmax(dz, is_ridge(a, b) ? 50.0 : 20.0) + 14.0
			// at least a little more than a person's jump (268): the bot's timing is rougher
			g_WpJumpV[id] = floatclamp(floatsqroot(2.0 * grav * h), 285.0, 345.0)
		}
		g_WpDuck[id] = ((g_AFlags[a] | g_AFlags[b]) & NAV_CROUCH) != 0
	}
	if (g_AimW[id] <= w)
	{
		g_AimW[id] = w
		g_Aim[id] = g_Wp[id]
	}
	g_Best[id] = 999999.0
	g_ProgressAt[id] = get_gametime()
}

// CZ meshes are made of many small areas; going from crossing to crossing
// zigzags. Aim further down the route (up to 5 crossings) while the straight
// line there stays on the route's own areas - so no walls, no pits - and
// stop before any crossing that needs a jump or a crouch.
look_ahead(id, const Float:org[3])
{
	new n = g_PathLen[id], w = g_W[id]
	if (w >= n || g_WpJump[id] || g_WpDuck[id] || g_WpLad[id] >= 0)
		return
	new Float:pt[3], Float:bestPt[3], best = w
	new last = w + 5 < n ? w + 5 : n
	for (new k = w + 1; k <= last; k++)
	{
		if (k < n)
		{
			new a = g_Path[id][k - 1], b = g_Path[id][k]
			if ((g_AFlags[a] | g_AFlags[b]) & (NAV_JUMP | NAV_CROUCH))
				break
			portal(a, b, org, pt)
			if (pt[2] - area_z(a, pt[0], pt[1]) > STEP_HEIGHT)
				break
		}
		else
		{
			if (g_Partial[id] || g_Truncated[id] || (g_AFlags[g_Path[id][n - 1]] & NAV_CROUCH))
				break
			pt = g_Goal[id]
		}
		if (!on_route(id, org, pt, w - 1, k < n ? k : n - 1))
			break
		best = k
		bestPt = pt
	}
	if (best > w)
	{
		g_AimW[id] = best
		g_Aim[id] = bestPt
	}
}

// Every 8 units of the line from org to pt (a floor point) is over one of path areas from..to
bool:on_route(id, const Float:org[3], const Float:pt[3], from, to)
{
	new Float:dx = pt[0] - org[0], Float:dy = pt[1] - org[1], Float:dz = pt[2] + 36.0 - org[2]
	new steps = floatround(floatsqroot(dx * dx + dy * dy) / 8.0, floatround_ceil)
	if (steps < 1)
		steps = 1
	if (from < 0)
		from = 0
	new Float:p[3]
	for (new s = 1; s <= steps; s++)
	{
		new Float:t = float(s) / float(steps)
		p[0] = org[0] + dx * t
		p[1] = org[1] + dy * t
		p[2] = org[2] + dz * t
		new bool:found
		for (new j = from; j <= to && !found; j++)
			found = in_area(g_Path[id][j], p)
		if (!found)
			return false
	}
	return true
}

// ===========================================================================
// Driving: every frame, after the bot's own movement
// ===========================================================================

// A route's ladder leads up when the floor it's going to is in its upper half
bool:ladder_up(lad, Float:floorB)
{
	return floorB > (g_LadTop[lad] + g_LadBot[lad]) * 0.5
}

// (botnav_debug 2: a bot by a ladder of its route, every frame - and which face of the ladder the game's
// ladder movement goes by: a point trace from the bot to the ladder's middle, as PM_LadderMove does)
ladder_frame_log(id, lad, const Float:o[3], const Float:vel[3], bool:fly, bool:ground, Float:floorB)
{
	new Float:c[3], Float:n[3], Float:frac, Float:mn[3], Float:mx[3]
	pev(g_LadEnt[lad], pev_absmin, mn)
	pev(g_LadEnt[lad], pev_absmax, mx)
	c[0] = (mn[0] + mx[0]) * 0.5
	c[1] = (mn[1] + mx[1]) * 0.5
	c[2] = (mn[2] + mx[2]) * 0.5
	new tr = create_tr2()
	engfunc(EngFunc_TraceModel, o, c, HULL_POINT, g_LadEnt[lad], tr)
	get_tr2(tr, TR_flFraction, frac)
	get_tr2(tr, TR_vecPlaneNormal, n)
	free_tr2(tr)
	new Float:a[3]
	pev(id, pev_v_angle, a)
	log_amx("Bot navigation: %d frame by ladder %d (top %.0f, out %.0f %.0f): at %.1f %.1f %.1f vel %.0f %.0f %.0f fly %d ground %d to floor %.0f, view %.0f %.0f, trace %.2f normal %.1f %.1f %.1f",
		id, lad, g_LadTop[lad], g_LadNX[lad], g_LadNY[lad], o[0], o[1], o[2], vel[0], vel[1], vel[2], fly, ground, floorB, a[0], a[1], frac, n[0], n[1], n[2])
}

// Getting onto a ladder from above, its top level with the floor it's at (a roof's edge, the ladder on the wall
// under it). A ladder is a unit thick against its wall, and a player is on it only while their box touches it:
// stepping off the edge they're on it for the first unit out and no further - at a walk, or at an angle, a bot
// was past it before it began to drop, and fell (most of the falls to death once routes went down ladders on
// hns_floppytown). So: to a spot just in from the edge square behind its middle, slowly out over the edge, and
// once its feet are off the roof back against the wall while it drops - the ladder catches it there, as it
// does a player who walks off backwards hugging the wall. true: it steered the bot
bool:mount_down(id, lad, const Float:o[3], Float:vel[3])
{
	if (pev(id, pev_movetype) == MOVETYPE_FLY)
		return false
	new Float:nx = g_LadNX[lad], Float:ny = g_LadNY[lad]
	new Float:rx = o[0] - g_LadX[lad], Float:ry = o[1] - g_LadY[lad]
	new Float:along = rx * nx + ry * ny                  // out from the wall (over the drop: > 0)
	new Float:side = ry * nx - rx * ny                   // along the wall, off its middle
	new Float:feet = o[2] - ((pev(id, pev_flags) & FL_DUCKING) ? 18.0 : 36.0)
	if (feet < g_LadTop[lad] - 80.0)
		return false                                     // well below its top: not mounting it from above
	new Float:sv = floatclamp(-side * 8.0, -90.0, 90.0)  // (back to its middle along the wall)
	if (!(pev(id, pev_flags) & FL_ONGROUND))
	{
		if (get_gametime() < g_LadHopUntil[id])
		{
			// (on its hop over the lip: on toward the ladder till it's caught)
			vel[0] = nx * 70.0 - ny * sv
			vel[1] = ny * 70.0 + nx * sv
			drive(id, vel)
			g_ProgressAt[id] = get_gametime()
			return true
		}
		if (along < -40.0 || along > 48.0 || floatabs(side) > 40.0)
			return false
		// off the edge: back to the wall, over the ladder
		vel[0] = -nx * 80.0 - ny * sv
		vel[1] = -ny * 80.0 + nx * sv
		drive(id, vel)
		g_ProgressAt[id] = get_gametime()
		return true
	}
	// (the route's steering, round any notch in the roof's edge, brings it to just behind the ladder's middle -
	// its waypoint; from within 24 of that: lined up square behind it, then slowly out over the edge)
	if (!g_Mounting[id] && (floatabs(side) > 24.0 || along < -44.0 || along > 4.0))
		return false
	g_Mounting[id] = true
	if (floatabs(side) > 24.0 || along < -60.0)
	{
		g_Mounting[id] = false                           // (pushed off the line: back to the waypoint)
		return false
	}
	new Float:ov
	// (a ladder whose top stands up past the floor behind it - more than a step: a lip to hop, not an edge to step off.
	// Walked at, the bot stood behind it for good: hns_2k12's south-east ladder, seekers there 50 s at a time, and their
	// brain's own hop was its ledge guard's to stop. A small hop toward it, square behind its middle: the ladder catches it)
	new Float:now = get_gametime()
	if (g_LadTop[lad] - feet > 20.0 && floatabs(side) <= 10.0 && along >= -40.0 && now >= g_NextJump[id])
	{
		vel[0] = nx * 70.0 - ny * sv
		vel[1] = ny * 70.0 + nx * sv
		g_PressJump[id] = true
		g_NextJump[id] = now + 1.2
		g_LadHopUntil[id] = now + 0.7
		drive(id, vel)
		g_ProgressAt[id] = now
		return true
	}
	if (floatabs(side) <= 4.0 && along >= -26.0)
		ov = 40.0                                        // lined up: slowly out over the edge
	else
		ov = floatclamp((-20.0 - along) * 5.0, -150.0, 150.0)   // to 20 in from the edge, behind its middle
	if (floatabs(side) > 4.0)
		sv = floatclamp(-side * 5.0, -150.0, 150.0)
	vel[0] = nx * ov - ny * sv
	vel[1] = ny * ov + nx * sv
	drive(id, vel)
	g_ProgressAt[id] = get_gametime()
	return true
}

// A ladder of its route the bot isn't getting up or down: at it 5 s and never on it, on it with no height
// gained (or lost, going down) in 2.5 s, or 25 s since it set off for it
bool:ladder_stalled(id, const Float:org[3], Float:now)
{
	new lad = g_WpLad[id]
	if (pev(id, pev_movetype) == MOVETYPE_FLY)
	{
		if (g_LadZAt[id] <= 0.0 || floatabs(org[2] - g_LadZ[id]) > 24.0)
		{
			g_LadZ[id] = org[2]
			g_LadZAt[id] = now
		}
		return now - g_LadZAt[id] > 2.5
	}
	g_LadZAt[id] = 0.0
	if (g_LadNearAt[id] <= 0.0 && dist2d(org, g_Wp[id]) < 64.0)
	{
		// (by this ladder since before its route was sent again: that time counts - a seeker at the top of hns_snowtown's
		// ladder 39, re-sent after the hiders it could see below every second, stood there two minutes, the five
		// seconds starting over each time)
		g_LadNearAt[id] = (g_LadSince[id] > 0.0 && g_LadSinceLad[id] == lad && dist2d(org, g_LadSincePos[id]) < 48.0) ? g_LadSince[id] : now
		g_LadSince[id] = g_LadNearAt[id]
		g_LadSinceLad[id] = lad
		g_LadSincePos[id] = org
	}
	if (g_LadNearAt[id] > 0.0 && now - g_LadNearAt[id] > 5.0)
	{
		g_LadSince[id] = 0.0
		return true
	}
	return now - g_WpAt[id] > 25.0 + (g_LadCost[lad] - 50.0) / 1.5 / 100.0
}

// (botnav_debug: a fall that hurts - from where, to where, what was driving the bot. Landing more than 200
// below where it last stood; a ladder on the way down doesn't count)
// A jump link's frame (fw_postthink): onto the line behind the takeoff, the run-up along it at the link's speed, the jump
// at the takeoff point (and the duck in the air - fw_cmdstart), then where it lands. true: this frame's move is done
bool:jump_frame(id, Float:vel[3])
{
	new j = g_WpJmp[id]
	new Float:o[3], Float:now = get_gametime()
	pev(id, pev_origin, o)
	new bool:ground = (pev(id, pev_flags) & FL_ONGROUND) != 0
	if (g_JmpAirAt[id] > 0.0)
	{
		if (ground && now - g_JmpAirAt[id] > 0.15)
		{
			// (landed: on the far area - or level with it, inside its box - or not)
			new b = g_JmpB[j]
			new Float:feet = o[2] - ((pev(id, pev_flags) & FL_DUCKING) ? 18.0 : 36.0)
			new bool:ok = in_area(b, o) || (o[0] > g_AX0[b] - 16.0 && o[0] < g_AX1[b] + 16.0 && o[1] > g_AY0[b] - 16.0 && o[1] < g_AY1[b] + 16.0
				&& floatabs(feet - area_z(b, o[0], o[1])) < 30.0)
			// (or down on the landing's level by it - in the area next to b the finder's flight came down short of: a made
			// jump counted as a miss took the link from every bot that "missed" it twice, half of zm_ice_attack3's)
			if (!ok && dist2d(o, g_JmpL[j]) < 80.0 && floatabs(feet - (g_JmpL[j][2] - 36.0)) < 30.0)
				ok = true
			jump_result(id, ok, o)
			return false
		}
		if (now - g_JmpAirAt[id] > 2.5)
		{
			jump_result(id, false, o)
			return false
		}
		// (in the air: steered a little toward the landing, as a player strafes his jump in - a few degrees a second
		// at the best skill, less below: the takeoff's misses are a jump's misses, the steer only saves a near one)
		new Float:hx = vel[0], Float:hy = vel[1], Float:hs = floatsqroot(hx * hx + hy * hy)
		new Float:lx = g_JmpL[j][0] - o[0], Float:ly = g_JmpL[j][1] - o[1]
		if (hs > 50.0 && lx * lx + ly * ly > 64.0)
		{
			new Float:want = floatatan2(ly, lx, degrees), Float:have = floatatan2(hy, hx, degrees), Float:d = want - have
			while (d > 180.0) d -= 360.0
			while (d < -180.0) d += 360.0
			// (the strafe key toward it, the view along the flight: the air move turns it, as much a frame as the key's
			// size allows - fw_cmdstart)
			g_AirTurn[id] = floatclamp(d, -0.08 * float(1 + g_JumpSkill[id]), 0.08 * float(1 + g_JumpSkill[id]))
		}
		else
			g_AirTurn[id] = 0.0
		return true
	}
	if (!ground)
		return false
	// (not on the takeoff's level - a roof over it, a floor under it: the route got here wrong; a new one. A bot on a roof
	// right over hns_floppytown's ground-floor jump took it from up there, 560 down)
	if (floatabs(o[2] - g_JmpO[j][2]) > 30.0)
	{
		g_JmpFails[id][j] = 2                // (not for this bot this map: the same route would bring it back here)
		g_WpJmp[id] = -1
		g_State[id] = BN_PENDING
		g_WaitUntil[id] = 0.0
		return false
	}
	new Float:dx = floatcos(g_JmpYaw[j], degrees), Float:dy = floatsin(g_JmpYaw[j], degrees)
	new Float:rx = o[0] - g_JmpO[j][0], Float:ry = o[1] - g_JmpO[j][1]
	new Float:along = rx * dx + ry * dy, Float:lat = -rx * dy + ry * dx
	new Float:run = g_JmpRun[j]
	// (never faster than the bot can run with what it holds - an AWP's 210 took off at 250 in the brain's first run-ups;
	// its knife coming out: a moment's wait for it)
	new Float:walkcap = run_speed(id), Float:cap = takeoff_cap(id, j, walkcap), gb = grav_b(id)
	if (g_JmpSwap[id] && cap < g_JmpVminG[j][gb] + 8.0 && now - g_JmpSwapAt[id] < 1.5)
	{
		vel[0] = vel[1] = 0.0
		drive(id, vel)
		return true
	}
	// (on the line means running along it: one come onto it from the side near the takeoff, its speed still across the
	// line, goes back to the run-up's start - with keys a run turns no faster than the game's accelerate; that one
	// reached the edge 50-170 degrees off the line on hns_snowtown)
	new Float:hv = floatsqroot(vel[0] * vel[0] + vel[1] * vel[1])
	new bool:along_it = hv < 60.0 || (vel[0] * dx + vel[1] * dy) / hv > 0.87 || along < -run + 8.0
	if (floatabs(lat) <= 12.0 && along >= -run - 24.0 && along <= 8.0 && along_it)
	{
		// (on the line: the run-up at its speed, nudged onto the line - over walking speed only as a prestrafe builds it,
		// by how far along the run-up it is, the view turning through it as a player's does)
		new Float:built = floatclamp(run + along, 0.0, run)
		// (the speed that lands at its gravity: the finder's at full gravity, a lighter class's own)
		new Float:want = (gb == 0 || g_JmpVhiG[j][gb] >= 9999.0) ? g_JmpSpeed[j] : floatmax(g_JmpVhiG[j][gb], g_JmpVminG[j][gb] + 8.0)
		#pragma unused built
		new Float:sp = floatmin(want, cap)
		new Float:have[3]
		have = vel
		// (the prestrafe, by keys: forward held, the view 27.5 off the run to one side - the game's ground move then
		// lifts the run past maxspeed - the side flipped as the run swings 3 off where it should head (onto the line),
		// so it zigzags along it; the game's own friction holds it near x1.1. From 64 into the run-up, with a full run under it)
		if (want > walkcap && cap > walkcap && along >= -run + 64.0 && along < -6.0 && hv > 200.0 && hv < walkcap * 1.12)
		{
			new Float:hdg = floatatan2(vel[1], vel[0], degrees) - g_JmpYaw[j]
			while (hdg > 180.0) hdg -= 360.0
			while (hdg < -180.0) hdg += 360.0
			new Float:aim = floatclamp(-lat * 1.5, -8.0, 8.0)
			if (g_PreSide[id] == 0)
				g_PreSide[id] = (id & 1) ? 1 : -1
			if (hdg > aim + 3.0)
				g_PreSide[id] = -1
			else if (hdg < aim - 3.0)
				g_PreSide[id] = 1
			g_PreYaw[id] = g_JmpYaw[j] + hdg + 27.5 * float(g_PreSide[id])
			g_PreAt[id] = now
		}
		vel[0] = dx * sp + dy * lat * 6.0
		vel[1] = dy * sp - dx * lat * 6.0
		// (the nudge onto the line inside it too)
		new Float:vs = floatsqroot(vel[0] * vel[0] + vel[1] * vel[1])
		if (vs > cap)
		{
			vel[0] *= cap / vs
			vel[1] *= cap / vs
		}
		// (someone in the way of the jump - a teammate ahead on the same link, three zombies sent over one gap: it waits
		// at the takeoff for him to go, as people do, instead of jumping into his back and coming down where it was)
		if (along >= -6.0 && body_ahead(id, o, dx, dy))
		{
			vel[0] = vel[1] = 0.0
			drive(id, vel)
			return true
		}
		if (along >= -6.0)
		{
			// (the takeoff at the speed the run-up's keys made: too slow for it, or still turning onto it - no jump,
			// another way, as a player would pull up)
			new Float:hs = floatsqroot(have[0] * have[0] + have[1] * have[1])
			new Float:hdg = floatatan2(have[1], have[0], degrees) - g_JmpYaw[j]
			while (hdg > 180.0) hdg -= 360.0
			while (hdg < -180.0) hdg += 360.0
			if (hs < g_JmpVminG[j][gb] + 4.0 || floatabs(hdg) > 12.0)
			{
				if (g_pDebug && get_pcvar_num(g_pDebug))
					log_amx("Bot navigation: %d JUMP %d not taken - at %.0f (least %.0f), heading %.0f off its line, run-up %.0f, could reach %.0f", id, j, hs, g_JmpVminG[j][gb], hdg, run, cap)
				g_JmpFails[id][j]++
				g_JsAbort++
				g_WpJmp[id] = -1
				g_State[id] = BN_PENDING
				g_WaitUntil[id] = 0.0
				vel[0] = vel[1] = 0.0
				drive(id, vel)
				return true
			}
			// (and the flight clear as things are now - a block built in Base Builder's way since the map's check: a player
			// sees it there and doesn't jump into it. bb_aztec's builders' drop 54 came down 45 out, 0 of 6, into blocks)
			new Float:fo[3], Float:fv[3], Float:fl[3], Float:bg = 1.0, Float:keepG = g_FlyG
			pev(id, pev_origin, fo)
			pev(id, pev_gravity, bg)
			g_FlyG = (bg > 0.0 ? bg : 1.0) * get_cvar_float("sv_gravity")
			fv[0] = have[0]; fv[1] = have[1]; fv[2] = JUMP_V
			new bool:clear = jf_fly(fo, fv, g_JmpDuck[j] ? 0.1 : -1.0, g_JmpB[j], fl) || dist2d(fl, g_JmpL[j]) < 80.0
			g_FlyG = keepG
			if (!clear)
			{
				if (g_pDebug && get_pcvar_num(g_pDebug))
					log_amx("Bot navigation: %d JUMP %d not taken - its flight would come down at %.0f %.0f %.0f, something in the way", id, j, fl[0], fl[1], fl[2])
				g_JmpFails[id][j] = 2
				g_JsAbort++
				g_WpJmp[id] = -1
				g_State[id] = BN_PENDING
				g_WaitUntil[id] = 0.0
				vel[0] = vel[1] = 0.0
				drive(id, vel)
				return true
			}
			vel[0] = have[0]
			vel[1] = have[1]
			// (the jump itself the key's: the game's own jump at the bot's gravity)
			g_PressJump[id] = true
			if (hs > cap + 0.5)
				g_JsOver++
			if (walkcap > 1.0)
				g_JsMaxRatio = floatmax(g_JsMaxRatio, hs / walkcap)
			g_JmpAirAt[id] = now
			g_JmpDuckAt[id] = g_JmpDuck[j] ? now + 0.1 : 0.0
			jump_seen(id, j)
			if (g_pDebug && get_pcvar_num(g_pDebug))
				log_amx("Bot navigation: %d JUMP %d kind %d from %.0f %.0f %.0f at %.0f (can run %.0f, maxspeed %.0f, least %.0f, gravity %.0f)", id, j, g_JmpKind[j], o[0], o[1], o[2], floatsqroot(vel[0] * vel[0] + vel[1] * vel[1]), cap, walkcap, g_JmpVminG[j][gb], GRAV_B[gb])
		}
		drive(id, vel)
		return true
	}
	// (to the start of the run-up, then the run-up: walk there)
	new Float:tx, Float:ty
	if (floatabs(lat) > 12.0 || along < -run - 24.0 || along > 8.0 || !along_it)
	{
		tx = g_JmpO[j][0] - dx * (run + 8.0)
		ty = g_JmpO[j][1] - dy * (run + 8.0)
	}
	else
	{
		tx = g_JmpO[j][0]
		ty = g_JmpO[j][1]
	}
	new Float:ex = tx - o[0], Float:ey = ty - o[1], Float:l = floatsqroot(ex * ex + ey * ey)
	if (l < 4.0)
	{
		// (at the run-up's start: face along it and go)
		vel[0] = dx * floatmin(250.0, walkcap)
		vel[1] = dy * floatmin(250.0, walkcap)
	}
	else
	{
		new Float:sp = floatmin(floatmin(250.0, walkcap), floatmax(80.0, l * 5.0))
		vel[0] = ex / l * sp
		vel[1] = ey / l * sp
		// (not off an edge on the way there)
		if (ledge_ahead(id, o, vel[0], vel[1]))
		{
			vel[0] = vel[1] = 0.0
			if (now - g_JmpStartAt[id] > 4.0)
			{
				jump_result(id, false, o)
				return false
			}
		}
	}
	drive(id, vel)
	return true
}

// Another player in the first stretch of a jump's flight from o (that way)
bool:body_ahead(id, const Float:o[3], Float:dx, Float:dy)
{
	new Float:e[3], Float:p[3]
	e[0] = o[0] + dx * 72.0
	e[1] = o[1] + dy * 72.0
	e[2] = o[2] + 24.0
	p = o
	p[2] += 4.0
	engfunc(EngFunc_TraceHull, p, e, DONT_IGNORE_MONSTERS, HULL_HUMAN, id, 0)
	new hit = get_tr2(0, TR_pHit)
	return hit >= 1 && hit <= g_MaxPlayers && is_user_alive(hit)
}

// A jump link's outcome: counted (for every bot, and against this one if missed), and on along the route - or a new one
jump_result(id, bool:ok, const Float:o[3])
{
	new j = g_WpJmp[id]
	if (j < 0)
		return
	g_JmpAirAt[id] = 0.0
	g_JmpDuckAt[id] = 0.0
	g_JmpUsed[id]++
	if (ok)
		g_JsMade++
	else
		g_JsMiss++
	if (g_JmpSwap[id])
	{
		g_JmpSwap[id] = false
		new wname[32]
		if (is_user_alive(id) && g_JmpSwapBack[id] > 0 && user_has_weapon(id, g_JmpSwapBack[id]) && get_weaponname(g_JmpSwapBack[id], wname, charsmax(wname)))
			engclient_cmd(id, wname)
	}
	if (ok)
		g_JmpOk[j]++
	else
	{
		g_JmpBad[j]++
		g_JmpFails[id][j]++
	}
	if (g_pDebug && get_pcvar_num(g_pDebug))
		log_amx("Bot navigation: %d JUMP %s %d kind %d team %d (%d of %d made it), at %.0f %.0f %.0f", id, ok ? "ok" : "missed", j, g_JmpKind[j],
			get_user_team(id), g_JmpOk[j], g_JmpOk[j] + g_JmpBad[j], o[0], o[1], o[2])
	g_WpJmp[id] = -1
	if (ok)
		set_waypoint(id, g_W[id] + 1, o)
	else
	{
		g_State[id] = BN_PENDING
		g_WaitUntil[id] = 0.0
	}
}

// Someone on the other team that sees a bot take a jump link knows it from then on
jump_seen(id, j)
{
	new Float:me[3], Float:them[3], team = get_user_team(id)
	pev(id, pev_origin, me)
	for (new i = 1; i <= g_MaxPlayers; i++)
	{
		if (i == id || !is_user_alive(i) || get_user_team(i) == team)
			continue
		pev(i, pev_origin, them)
		if (get_distance_f(me, them) > 1500.0)
			continue
		them[2] += 17.0
		engfunc(EngFunc_TraceLine, them, me, IGNORE_MONSTERS, i, 0)
		new Float:frac
		get_tr2(0, TR_flFraction, frac)
		if (frac >= 1.0)
			g_JmpSeen[j] |= 1 << clamp(get_user_team(i) - 1, 0, 3)
	}
}

// A bot of a careful mode its brain moves (no route of ours: failed, arrived, idle): not off an edge it would die from -
// on hns_etheral seekers whose routes had failed walked off its walkway over the pit, one and a half a round
brain_edge(id)
{
	if (!cares(id, CARE_EDGES) || !is_user_alive(id) || !is_user_bot(id) || pev(id, pev_movetype) == MOVETYPE_FLY)
		return
	// (a mode's care, not a careful route's: a bot just hit is flying the way the hit sent it - a knockback off a ledge,
	// a Base Builder zombie shot back off a tower, is the game's, not a misstep)
	if (!(g_Flags[id] & (BN_LADDERS | BN_SAFE)) && get_gametime() - g_HurtAt[id] < 0.8)
		return
	new Float:vel[3], Float:o[3]
	pev(id, pev_velocity, vel)
	// (on the ground or in the air: its brain's hop off hns_etheral's walkway went straight up, and the air keys -
	// Chase's sv_airaccelerate 100 - took it out over the pit on the way down)
	if (vel[0] * vel[0] + vel[1] * vel[1] < 1.0)        // (any creep: zeroed every frame, it came back at 12 a frame, and over in time)
		return
	pev(id, pev_origin, o)
	new Float:drop = drop_ahead(id, o, vel[0], vel[1])
	if (drop < 250.0 || fall_damage(drop) < float(get_user_health(id)) - 15.0)
		return
	// (the other way's keys till it stops, as a player pulls up at an edge - fw_cmdstart)
	vel[0] = vel[1] = 0.0
	drive(id, vel)
}

fall_watch(id)
{
	new Float:o[3]
	pev(id, pev_origin, o)
	if (!is_user_alive(id))
	{
		// (killed by the landing: the damage comes in the same frame. Off a route's ladder: that ladder down is out for
		// every bot this map - hns_floppytown's ladders 33 and the one off its high roof killed three bots each, the same way)
		if (g_FallAir[id] && g_FallFrom[id][2] - o[2] > 200.0 && dist2d(g_FallFrom[id], o) < 600.0 && g_FallWpLad[id] >= 0 && g_FallWpLad[id] < g_LadN)
		{
			new lad = g_FallWpLad[id]
			for (new l = 0; l < g_LadN; l++)
				if (g_LadEnt[l] == g_LadEnt[lad])
					g_LadFailDown[l] += BROKEN_FAILS
		}
		if (g_FallAir[id] && g_FallFrom[id][2] - o[2] > 200.0 && dist2d(g_FallFrom[id], o) < 600.0 && g_pDebug && get_pcvar_num(g_pDebug))
			log_amx("Bot navigation: FALL %d (team %d) %.0f down from %.0f %.0f %.0f to %.0f %.0f %.0f: botnav %d%s, ladder waypoint %d, ladder before %d, DEAD",
				id, get_user_team(id), g_FallFrom[id][2] - o[2], g_FallFrom[id][0], g_FallFrom[id][1], g_FallFrom[id][2],
				o[0], o[1], o[2], g_FallSt[id], g_FallRel[id] ? " released to its brain" : "", g_FallWpLad[id], g_FallLad[id])
		g_FallAir[id] = false
		return
	}
	new mt = pev(id, pev_movetype)
	if (mt == MOVETYPE_FLY)
	{
		g_FallLad[id] = true
		g_FallFrom[id] = o
		g_FallSt[id] = g_State[id]
		g_FallRel[id] = g_Released[id]
		g_FallWpLad[id] = g_WpLad[id]
		g_FlyNow[id] = true
		return
	}
	if (g_FlyNow[id] && !(g_pDebug && get_pcvar_num(g_pDebug)))
		g_FlyNow[id] = false
	if (g_FlyNow[id])
	{
		// (off a ladder: how - what it was doing, the last command)
		g_FlyNow[id] = false
		new Float:v[3]
		pev(id, pev_velocity, v)
		log_amx("Bot navigation: %d left a ladder at %.0f %.0f %.0f vel %.0f %.0f %.0f ground %d: botnav %d%s, ladder waypoint %d (top %.0f foot %.0f), cmd buttons %d fwd %.0f side %.0f view %.0f %.0f",
			id, o[0], o[1], o[2], v[0], v[1], v[2], (pev(id, pev_flags) & FL_ONGROUND) != 0, g_State[id], g_Released[id] ? " released" : "", g_WpLad[id],
			g_WpLad[id] >= 0 ? g_LadTop[g_WpLad[id]] : 0.0, g_WpLad[id] >= 0 ? g_LadBot[g_WpLad[id]] : 0.0, g_CmdBtn[id], g_CmdFwd[id], g_CmdSide[id], g_CmdAng[id][0], g_CmdAng[id][1])
	}
	if (pev(id, pev_flags) & FL_ONGROUND)
	{
		// (a long way sideways too: put back at its spawn by a new round, not a fall)
		if (g_FallAir[id] && g_FallFrom[id][2] - o[2] > 200.0 && dist2d(g_FallFrom[id], o) < 600.0 && g_pDebug && get_pcvar_num(g_pDebug))
		{
			new name[32]
			get_user_name(id, name, charsmax(name))
			log_amx("Bot navigation: FALL %d (%s, team %d%s) %.0f down from %.0f %.0f %.0f to %.0f %.0f %.0f: botnav %d%s, ladder waypoint %d, ladder before %d, hp %d",
				id, name, get_user_team(id), is_user_bot(id) ? "" : ", a person", g_FallFrom[id][2] - o[2], g_FallFrom[id][0], g_FallFrom[id][1], g_FallFrom[id][2],
				o[0], o[1], o[2], g_FallSt[id], g_FallRel[id] ? " released to its brain" : "", g_FallWpLad[id], g_FallLad[id], get_user_health(id))
		}
		g_FallAir[id] = false
		g_FallLad[id] = false
		g_FallFrom[id] = o
		g_FallSt[id] = g_State[id]
		g_FallRel[id] = g_Released[id]
		g_FallWpLad[id] = g_WpLad[id]
		return
	}
	g_FallAir[id] = true
}

// Anyone's own jump, not one of a route's links: a takeoff and a landing, in a jump link's two areas near its takeoff and
// landing - a person's or a brain's. Seen by the other side (botnav_set_jumps mode 2 takes it after that), and counted as made
people_jump(id)
{
	new bool:ground = (pev(id, pev_flags) & FL_ONGROUND) != 0
	if (pev(id, pev_movetype) == MOVETYPE_FLY || (g_WpJmp[id] >= 0 && g_JmpAirAt[id] > 0.0))
	{
		g_PjAir[id] = false
		return
	}
	new Float:o[3], Float:now = get_gametime()
	pev(id, pev_origin, o)
	if (!g_PjAir[id])
	{
		if (ground)
		{
			g_PjFrom[id] = o
			g_PjAt[id] = now
			return
		}
		// (off the ground going up: a jump, from where it last stood)
		new Float:v[3]
		pev(id, pev_velocity, v)
		if (v[2] > 150.0 && now - g_PjAt[id] < 0.2)
		{
			g_PjAir[id] = true
			g_PjAt[id] = now
		}
		return
	}
	if (!ground)
	{
		if (now - g_PjAt[id] > 3.0)
			g_PjAir[id] = false
		return
	}
	g_PjAir[id] = false
	if (now - g_PjAt[id] < 0.2)
		return
	new a = area_under(g_PjFrom[id]), b = area_under(o)
	if (a < 0 || b < 0 || a == b)
		return
	for (new k = g_JFirst[a], end = g_JFirst[a + 1]; k < end; k++)
	{
		new j = g_JList[k]
		if (g_JmpB[j] != b || dist2d(g_PjFrom[id], g_JmpO[j]) > 80.0)
			continue
		g_JmpOk[j]++
		jump_seen(id, j)
		if (g_pDebug && get_pcvar_num(g_pDebug))
			log_amx("Bot navigation: %d (%s) took jump link %d itself, kind %d, from %.0f %.0f %.0f", id, is_user_bot(id) ? "a bot" : "a person",
				j, g_JmpKind[j], g_PjFrom[id][0], g_PjFrom[id][1], g_PjFrom[id][2])
		break
	}
}

public fw_postthink(id)
{
	if (is_user_bot(id) || (g_pDebug && get_pcvar_num(g_pDebug)))
		fall_watch(id)
	if (!is_user_alive(id))
		return FMRES_IGNORED
	new hp = get_user_health(id)
	if (hp < g_LastHp[id])
		g_HurtAt[id] = get_gametime()
	g_LastHp[id] = hp
	// (modes on jumps by skill only: Hide and Seek has its own rule for what its seekers have seen, and its balance
	// is tuned on it - with everyone's own jumps counted too its seekers won 76% on hns_floppytown, 57% without)
	if (g_Jumps > 0 && g_Loaded && get_pcvar_num(g_pJumps))
		people_jump(id)
	// (taken up a ladder it hung on and off its top: stood there a moment, not run on - off the far side of a narrow roof
	// at hns_floppytown's and hns_2k12's ladders, 350-400 down)
	if (get_gametime() < g_RescueUntil[id] && g_RescueUp[id] && pev(id, pev_movetype) != MOVETYPE_FLY && (pev(id, pev_flags) & FL_ONGROUND))
	{
		new Float:rv[3]
		drive(id, rv)
		g_RescueUntil[id] = floatmin(g_RescueUntil[id], get_gametime() + 0.6)
		return FMRES_IGNORED
	}
	new st = g_State[id]
	if (st != BN_MOVING && st != BN_HOLD)
	{
		brain_edge(id)
		return FMRES_IGNORED
	}
	if (!is_user_alive(id))
		return FMRES_IGNORED

	new Float:vel[3]
	pev(id, pev_velocity, vel)

	if (st == BN_HOLD)
	{
		vel[0] = vel[1] = 0.0
		drive(id, vel)
		return FMRES_IGNORED
	}

	if (g_Released[id])
		brain_edge(id)
	if (!g_Released[id] && g_WpJmp[id] >= 0 && g_W[id] < g_PathLen[id] && jump_frame(id, vel))
		return FMRES_IGNORED
	// a route's ladder: up or down it to the floor of the area at its other end, then off onto that area. On it the
	// command moves the bot (fw_cmdstart); here, getting on at its top, and off at its top
	if (!g_Released[id] && g_WpLad[id] >= 0 && g_W[id] < g_PathLen[id])
	{
		new lad = g_WpLad[id], b = g_Path[id][g_W[id]]
		new Float:o[3]
		pev(id, pev_origin, o)
		new bool:fly = pev(id, pev_movetype) == MOVETYPE_FLY, bool:ground = (pev(id, pev_flags) & FL_ONGROUND) != 0
		new Float:floorB = ladder_floor(lad, b), Float:feet = o[2] - ((pev(id, pev_flags) & FL_DUCKING) ? 18.0 : 36.0)
		new bool:up = ladder_up(lad, area_z(b, g_ACx[b], g_ACy[b]))
		if (g_pDebug && get_pcvar_num(g_pDebug) >= 2)
			ladder_frame_log(id, lad, o, vel, fly, ground, floorB)
		if (g_WasFly[id] && !fly && !ground && g_pDebug && get_pcvar_num(g_pDebug))
			log_amx("Bot navigation: %d off ladder %d at feet %.0f, the far floor %.0f, %.0f off its middle", id, lad, feet, floorB,
				floatsqroot((g_LadX[lad] - o[0]) * (g_LadX[lad] - o[0]) + (g_LadY[lad] - o[1]) * (g_LadY[lad] - o[1])))
		g_WasFly[id] = fly
		if (!fly && !(g_Flags[id] & BN_HURRY) && ladder_busy(id, lad))
		{
			new Float:tnow = get_gametime()
			if (g_LadWaitAt[id] <= 0.0)
				g_LadWaitAt[id] = tnow
			if (tnow - g_LadWaitAt[id] < LADDER_WAIT && dist2d(o, g_Wp[id]) < 140.0)
			{
				vel[0] = vel[1] = 0.0
				drive(id, vel)
				g_ProgressAt[id] = tnow
				g_LadNearAt[id] = tnow
				g_WishAt[id] = 0.0
				return FMRES_IGNORED
			}
		}
		else
			g_LadWaitAt[id] = 0.0
		// (standing on the floor at its other end - in that area, or level with it by the ladder (a top whose area
		// is some way off): on along the route. Not while still in the air: a bot off the top of a ladder moved on
		// to its next crossing in mid-air, drifted back off the edge and fell the whole way)
		if (ground && (in_area(b, o) || (floatabs(feet - floorB) < 40.0 && dist2d(o, g_Wp[id]) < 120.0)))
		{
			if (g_pDebug && get_pcvar_num(g_pDebug))
				log_amx("Bot navigation: %d took ladder %d (%.0f %.0f) %s to the floor at %.0f", id, lad, g_LadX[lad], g_LadY[lad], up ? "up" : "down", feet)
			set_waypoint(id, g_W[id] + 1, o)
			return FMRES_IGNORED
		}
		if (fly)
		{
			// (stopped short of the top going up - a hatch's edge or a lip over it, the floor still 40+ above its feet:
			// a push up and in, the way a player bumps over it; once, then again a second later)
			new Float:tnow = get_gametime()
			if (up && feet > floorB - 110.0 && feet < floorB - 20.0)
			{
				if (floatabs(o[2] - g_TopZ[id]) > 4.0)
				{
					g_TopZ[id] = o[2]
					g_TopAt[id] = tnow
				}
				else if (tnow - g_TopAt[id] > 0.6)
				{
					// (a crouch as it climbs, its head under the lip: up past it with the keys - fw_cmdstart)
					g_LadDuckUntil[id] = tnow + 0.5
					g_TopAt[id] = tnow + 0.4
				}
			}
			g_ProgressAt[id] = tnow
			return FMRES_IGNORED                     // on it: the command climbs (fw_cmdstart)
		}
		new Float:nx = g_LadNX[lad], Float:ny = g_LadNY[lad]
		new Float:rx = o[0] - g_LadX[lad], Float:ry = o[1] - g_LadY[lad]
		new Float:along = rx * nx + ry * ny, Float:side = ry * nx - rx * ny
		// just off its top going up, in the air: on over the edge onto the floor up there (the ladder pushed it up
		// past the edge, nothing carries it forward)
		if (up && !ground && feet > floorB - 40.0 && along > -40.0 && along < 60.0 && floatabs(side) < 48.0)
		{
			vel[0] = -nx * 200.0
			vel[1] = -ny * 200.0
			drive(id, vel)
			g_ProgressAt[id] = get_gametime()
			return FMRES_IGNORED
		}
		// at its top going down: onto it from the roof above
		if (!up && mount_down(id, lad, o, vel))
			return FMRES_IGNORED
		// at its foot going up, in front of its middle: straight in, onto it
		if (up && ground && along > -8.0 && along < 40.0 && floatabs(side) < 14.0 && feet < g_LadBot[lad] + 60.0)
		{
			new Float:sv = floatclamp(-side * 8.0, -100.0, 100.0)
			vel[0] = -nx * 150.0 - ny * sv
			vel[1] = -ny * 150.0 + nx * sv
			drive(id, vel)
			g_ProgressAt[id] = get_gametime()
			return FMRES_IGNORED
		}
	}
	if (g_Released[id] || pev(id, pev_movetype) == MOVETYPE_FLY)
		return FMRES_IGNORED                         // fighting, or on a ladder: the brain drives
	new Float:speed
	pev(id, pev_maxspeed, speed)
	if (speed < 50.0)
		return FMRES_IGNORED                         // frozen (freeze time, Hide and Seek seekers)
	if (speed > 900.0)
		speed = 250.0
	if (g_SpeedCap[id] > 0.0 && speed > g_SpeedCap[id])
		speed = g_SpeedCap[id]

	new Float:org[3], Float:now = get_gametime()
	pev(id, pev_origin, org)

	// move on once the bot is in a later area of the route (the farthest one
	// it could have reached: one past the waypoint it aims at)
	new n = g_PathLen[id], w = g_W[id]
	if (w < n)
	{
		new top = (g_AimW[id] > w ? g_AimW[id] : w) + 1
		if (top > n - 1)
			top = n - 1
		for (new j = top; j >= w; j--)
		{
			if (in_area(g_Path[id][j], org))
			{
				set_waypoint(id, j + 1, org)
				g_Stuck[id] = 0
				break
			}
		}
		if (g_W[id] == w && g_WpLad[id] < 0 && dist2d(org, g_Wp[id]) < 16.0)
		{
			set_waypoint(id, w + 1, org)
			g_Stuck[id] = 0
		}
		w = g_W[id]
	}

	// steer at the look-ahead point when there is one, else the next crossing
	new Float:dx, Float:dy
	if (g_AimW[id] > w)
	{
		dx = g_Aim[id][0] - org[0]
		dy = g_Aim[id][1] - org[1]
	}
	else
	{
		dx = g_Wp[id][0] - org[0]
		dy = g_Wp[id][1] - org[1]
	}
	new Float:len = floatsqroot(dx * dx + dy * dy)

	if (w >= n && len < 24.0)
	{
		new Float:dz = org[2] - g_Wp[id][2]
		if (dz > -60.0 && dz < 110.0)
		{
			if (g_Truncated[id])
				g_State[id] = BN_PENDING             // long trip: route the rest from here
			else if (g_Partial[id])
				fail(id)
			else
				g_State[id] = BN_ARRIVED
			return FMRES_IGNORED
		}
	}
	if (len < 1.0)
		return FMRES_IGNORED

	new Float:want = speed
	if (w >= n && len < 64.0)
		want = floatmax(90.0, len * 4.0)
	// (a drop off a ledge the route takes: walked off, not run off - at a run a bot flies on 200 units past the edge
	// of a 256 drop, past a step halfway down and onto the floor below it; hns_snowtown's T-spawn ledge)
	if (cares(id, CARE_EDGES) && g_WpLad[id] < 0 && len < 96.0 && (g_Flags[id] & BN_HURRY) == 0)
	{
		new nb2 = g_Path[id][w < n ? w : n - 1]
		if ((org[2] - 36.0) - g_ACz[nb2] > 120.0)
			want = floatmin(want, 110.0)
	}
	new Float:dirx = dx / len, Float:diry = dy / len
	new Float:wx = dirx * want, Float:wy = diry * want
	if (now < g_StrafeUntil[id])
	{
		// sidestep around whatever blocks the way
		wx = (dirx * 0.5 - diry * g_StrafeSign[id] * 0.85) * want
		wy = (diry * 0.5 + dirx * g_StrafeSign[id] * 0.85) * want
	}

	if (now < g_BackUntil[id])
	{
		// backing off for a run-up
		wx = -dirx * 180.0
		wy = -diry * 180.0
	}

	// (routes that may climb - roofs and ledges, Hide and Seek and Jailbreak: no stepping off an edge with
	// nothing within 250 below - a sidestep or a hop to get unstuck, or a step past a roof's edge, dropped bots
	// to their death; several a round on hns_floppytown once they got up on the roofs. On the way to a ladder
	// down from a roof too - the line to it cut over the roof's edge, and hiders fell 250 a round; the last bit,
	// onto the ladder itself, is mount_down's)
	// (and no jump there either: a hop up onto a sloped lip at a platform's edge took seekers on hns_2k12 straight over
	// it, 550 down - 15 of 23 falls to death in a seekers' plan arm, all at one edge)
	new bool:guarded
	// (but not the drop the route itself takes - one it chose, under DEADLY_DROP, to the area it's headed for: the guard
	// refused every drop over 250 that the route allowed up to 400, and a seeker on a roof whose way down was a 300 drop
	// stood at its edge for the rest of the round, re-routed over the same edge again and again - hns201 sims; on a run
	// from someone the drop where it lands may be 128 deeper than the route's areas say, not 64: Chase runners stood at
	// hns_nova's 320 drops with a seeker coming)
	new nb = g_Path[id][g_W[id] < g_PathLen[id] ? g_W[id] : g_PathLen[id] - 1]
	new Float:planned = (org[2] - 36.0) - g_ACz[nb]
	if (cares(id, CARE_EDGES) && (pev(id, pev_flags) & FL_ONGROUND) && !(g_WpJump[id] && g_Deadly[nb])
		&& !(g_WpLad[id] < 0 && planned > 120.0 && planned < DEADLY_DROP && fall_damage(drop_ahead(id, org, wx, wy)) < float(get_user_health(id)) - 15.0
			&& drop_ahead(id, org, wx, wy) < planned + ((g_Flags[id] & BN_HURRY) ? 128.0 : 64.0))
		&& (ledge_ahead(id, org, wx, wy) || pocket_ahead(id, org, wx, wy, nb)))
	{
		guarded = true
		new Float:wl = floatsqroot(wx * wx + wy * wy)
		// (along the edge toward the aim, if that's floor; else stop)
		wx = 0.0
		wy = 0.0
		g_StrafeUntil[id] = 0.0
		g_BackUntil[id] = 0.0
		g_ForceJump[id] = false
		g_RunJump[id] = false
		if (wl > 1.0 && !ledge_ahead(id, org, dirx * want, 0.0))
			wx = dirx * want * 0.6
		else if (wl > 1.0 && !ledge_ahead(id, org, 0.0, diry * want))
			wy = diry * want * 0.6
	}
	// (an unstick hop or sidestep on such a route: not where it carries the bot over an edge - a hop goes on 150 units,
	// and ledge_ahead looks 24 ahead. Seekers stuck on hns_snowtown's ledge path to the foot of a ladder hopped to get
	// free and fell 554 to their death, five in a run)
	if (!guarded && cares(id, CARE_EDGES) && (pev(id, pev_flags) & FL_ONGROUND)
		&& (g_ForceJump[id] || g_RunJump[id] || now < g_StrafeUntil[id]) && !lands_safe(id, org, wx, wy))
	{
		g_ForceJump[id] = false
		g_RunJump[id] = false
		if (now < g_StrafeUntil[id])
		{
			g_StrafeUntil[id] = 0.0
			wx = dirx * want
			wy = diry * want
			if (ledge_ahead(id, org, wx, wy))
			{
				wx = 0.0
				wy = 0.0
			}
		}
	}
	// (hopping: on a run, a straight stretch ahead - the waypoint 220+ away and the line to it, and to just past it, clear
	// of edges - and not on a jump or crouch of the route's own)
	new Float:hopv = floatsqroot(vel[0] * vel[0] + vel[1] * vel[1])
	new bool:hop = g_Bhop[id] > 250.0 && (g_Flags[id] & BN_HURRY) && !guarded && now >= g_NoJumpUntil[id] && len > 220.0 && !g_WpJump[id] && !g_WpDuck[id] && g_WpLad[id] < 0
		&& now >= g_BackUntil[id] && now >= g_StrafeUntil[id]
	if (pev(id, pev_flags) & FL_ONGROUND)
	{
		vel[0] = wx
		vel[1] = wy
		if (hop && hopv > 200.0 && !ledge_ahead(id, org, wx, wy) && lands_safe(id, org, wx, wy))
		{
			// (keeping the speed it landed with, and off again)
			new Float:keep = floatmin(floatmax(hopv, want), g_Bhop[id])
			vel[0] = dirx * keep
			vel[1] = diry * keep
			g_PressJump[id] = true
			g_Hopping[id] = true
		}
		else
			g_Hopping[id] = false
		new bool:runup = g_RunJump[id] && now >= g_BackUntil[id] && len < 56.0
		if (!guarded && now >= g_NextJump[id] && now >= g_BackUntil[id] && now >= g_NoJumpUntil[id] && (runup || g_ForceJump[id] || (g_WpJump[id] && len < 64.0)))
		{
			// (a player's jump - the jump key, the game's own 268 up at whatever gravity the bot has - crouched in the air:
			// never more. A run-up's 345 went 11 higher than any crouch-jump gets)
			g_PressJump[id] = true
			g_AirDuckUntil[id] = now + 0.6
			g_ForceJump[id] = false
			g_RunJump[id] = false
			g_TakeOff[id] = now
			g_JumpUntil[id] = now + 1.0
			g_NextJump[id] = now + 0.7
		}
	}
	else if (g_Hopping[id] && hop)
	{
		// (in the air on a hop: the keys toward the waypoint - what speed it keeps is the hop's own)
		vel[0] = dirx * want
		vel[1] = diry * want
	}
	else if (now < g_JumpUntil[id])
	{
		vel[0] = wx                                  // carry our own jumps onto the ledge
		vel[1] = wy
	}
	else
	{
		vel[0] = wx
		vel[1] = wy
	}
	drive(id, vel)
	g_WishX[id] = wx
	g_WishY[id] = wy
	g_WishAt[id] = now

	// turn the view toward where we run, a few degrees per frame (or toward the place it was told to
	// look at, a little quicker: checking a corner as it goes)
	new Float:va[3]
	pev(id, pev_v_angle, va)
	new Float:wantYaw = floatatan2(dy, dx, degrees), Float:turn = 6.0
	if (get_gametime() < g_LookUntil[id])
	{
		new Float:eye[3]
		pev(id, pev_origin, eye)
		wantYaw = floatatan2(g_LookAt[id][1] - eye[1], g_LookAt[id][0] - eye[0], degrees)
		turn = 9.0
	}
	new Float:diff = wantYaw - va[1]
	while (diff > 180.0) diff -= 360.0
	while (diff < -180.0) diff += 360.0
	va[1] += floatclamp(diff, -turn, turn)
	set_pev(id, pev_v_angle, va)
	return FMRES_IGNORED
}

// The move the steering wants (fw_postthink, mount_down, jump_frame, brain_edge): never the bot's velocity - the next
// command's keys (apply_drive). Bots play by the players' rules: a player moves by the keys and the view, the game's
// own accelerate, friction and air move turning them into speed
drive(id, const Float:v[3])
{
	g_DriveX[id] = v[0]
	g_DriveY[id] = v[1]
	g_DriveAt[id] = get_gametime()
}

// The keys for the move asked for this frame, in the command's own view: forward and side, as long as the wanted speed
// (the game caps it at the bot's maxspeed). A stop is the other way's keys while it still slides on the ground, as a
// player pulls up, then none. False when no move was asked for (the bot's brain has the keys)
bool:apply_drive(id, uc)
{
	if (get_gametime() - g_DriveAt[id] > 0.05 || !is_user_alive(id) || pev(id, pev_movetype) == MOVETYPE_FLY)
		return false
	new Float:vx = g_DriveX[id], Float:vy = g_DriveY[id]
	if (vx * vx + vy * vy < 1.0)
	{
		new Float:v[3]
		pev(id, pev_velocity, v)
		new Float:hs = floatsqroot(v[0] * v[0] + v[1] * v[1])
		if ((pev(id, pev_flags) & FL_ONGROUND) && hs > 40.0)
		{
			vx = -v[0] / hs * 250.0
			vy = -v[1] / hs * 250.0
		}
	}
	// (a slow move - under a shift-walk's 130: the game's accelerate is the key's size x 5 a second against a friction of
	// at least 3 a frame, so a key held at 40 never moves the bot at all. A player creeps by tapping a full key: held while
	// it's slower than it wants that way, let go when it's there)
	new Float:wl = floatsqroot(vx * vx + vy * vy)
	if (wl >= 1.0 && wl < 150.0)
	{
		new Float:v[3]
		pev(id, pev_velocity, v)
		if ((v[0] * vx + v[1] * vy) / wl < wl)
		{
			vx *= 150.0 / wl
			vy *= 150.0 / wl
		}
		else
			vx = vy = 0.0
	}
	new Float:ang[3]
	get_uc(uc, UC_ViewAngles, ang)
	new Float:cy = floatcos(ang[1], degrees), Float:sy = floatsin(ang[1], degrees)
	new Float:fwd = vx * cy + vy * sy
	new Float:side = vx * sy - vy * cy
	set_uc(uc, UC_ForwardMove, fwd)
	set_uc(uc, UC_SideMove, side)
	new buttons = get_uc(uc, UC_Buttons) & ~(IN_FORWARD | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT)
	if (fwd > 1.0)
		buttons |= IN_FORWARD
	else if (fwd < -1.0)
		buttons |= IN_BACK
	if (side > 1.0)
		buttons |= IN_MOVERIGHT
	else if (side < -1.0)
		buttons |= IN_MOVELEFT
	set_uc(uc, UC_Buttons, buttons)
	return true
}

// After every other key of this command (a jump link's flight clears the jump key): a jump asked for is the jump key,
// pressed now - the game's jump
public fw_cmdstart_jump(id, uc, seed)
{
	if (id < 1 || id > 32 || !g_PressJump[id])
		return FMRES_IGNORED
	g_PressJump[id] = false
	if (is_user_alive(id))
	{
		set_uc(uc, UC_Buttons, (get_uc(uc, UC_Buttons) | IN_JUMP) & ~IN_DUCK)
		// (a key held from the last command doesn't jump again: let go of it just before)
		set_pev(id, pev_oldbuttons, pev(id, pev_oldbuttons) & ~IN_JUMP)
	}
	return FMRES_IGNORED
}

public fw_cmdstart(id, uc, seed)
{
	if (id < 1 || id > 32)
		return FMRES_IGNORED
	if (is_user_bot(id))
	{
		apply_drive(id, uc)
		// (a run-up's prestrafe: forward held, the view where jump_frame turned it)
		if (get_gametime() - g_PreAt[id] < 0.05 && is_user_alive(id) && (pev(id, pev_flags) & FL_ONGROUND))
		{
			new Float:pa[3]
			get_uc(uc, UC_ViewAngles, pa)
			pa[1] = g_PreYaw[id]
			set_uc(uc, UC_ViewAngles, pa)
			set_pev(id, pev_v_angle, pa)
			set_uc(uc, UC_ForwardMove, 250.0)
			set_uc(uc, UC_SideMove, 0.0)
			set_uc(uc, UC_Buttons, (get_uc(uc, UC_Buttons) | IN_FORWARD) & ~(IN_BACK | IN_MOVELEFT | IN_MOVERIGHT))
		}
	}
	// (a steering jump's crouch in the air; a jump asked for is the jump key, pressed this command - the game's jump)
	if (get_gametime() < g_AirDuckUntil[id] && !(pev(id, pev_flags) & FL_ONGROUND) && is_user_alive(id))
		set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) | IN_DUCK)

	// (stood on someone of the other side's head: off it, to his side - nobody can be knifed from on top of him, and a
	// bot there stayed there: hns_snowtown's seekers stood on a hider crouched in a corner a minute at a time, the
	// hider safe under their feet till the round ended)
	new ge = pev(id, pev_groundentity)
	if (ge >= 1 && ge <= 32 && ge != id && is_user_alive(id) && is_user_alive(ge) && is_user_bot(id) && get_user_team(ge) != get_user_team(id))
	{
		new Float:me[3], Float:them[3], Float:va[3]
		pev(id, pev_origin, me)
		pev(ge, pev_origin, them)
		pev(id, pev_v_angle, va)
		new Float:ax = me[0] - them[0], Float:ay = me[1] - them[1], Float:al = floatsqroot(ax * ax + ay * ay)
		if (al < 4.0)
		{
			// (right on top: off backwards)
			ax = -floatcos(va[1], degrees); ay = -floatsin(va[1], degrees); al = 1.0
		}
		ax /= al; ay /= al
		new Float:fx = floatcos(va[1], degrees), Float:fy = floatsin(va[1], degrees)
		set_uc(uc, UC_ForwardMove, (ax * fx + ay * fy) * 250.0)
		set_uc(uc, UC_SideMove, (ax * fy - ay * fx) * 250.0)
		set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK))
		return FMRES_IGNORED
	}
	if (get_gametime() < g_RescueUntil[id] && pev(id, pev_movetype) == MOVETYPE_FLY && is_user_alive(id))
	{
		// (hung on a ladder: off it - down facing out, or up facing it)
		new lad = g_RescueLad[id]
		new Float:ang[3]
		if (g_RescueJump[id])
		{
			// (off it with a jump, facing out: the game throws a player off a ladder he jumps from)
			ang[1] = floatatan2(g_LadNY[lad], g_LadNX[lad], degrees)
			ang[0] = 0.0
			set_uc(uc, UC_ViewAngles, ang)
			set_uc(uc, UC_ForwardMove, 250.0)
			set_uc(uc, UC_SideMove, 0.0)
			set_uc(uc, UC_Buttons, (get_uc(uc, UC_Buttons) | IN_FORWARD | IN_JUMP) & ~(IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_DUCK | IN_ATTACK | IN_ATTACK2))
			set_pev(id, pev_v_angle, ang)
			set_pev(id, pev_angles, ang)
			return FMRES_IGNORED
		}
		if (g_RescueUp[id])
		{
			ang[1] = floatatan2(-g_LadNY[lad], -g_LadNX[lad], degrees)
			ang[0] = -60.0
		}
		else
		{
			ang[1] = floatatan2(g_LadNY[lad], g_LadNX[lad], degrees)
			ang[0] = 30.0
		}
		set_uc(uc, UC_ViewAngles, ang)
		set_uc(uc, UC_ForwardMove, 250.0)
		set_uc(uc, UC_SideMove, 0.0)
		set_uc(uc, UC_Buttons, (get_uc(uc, UC_Buttons) | IN_FORWARD) & ~(IN_JUMP | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_DUCK | IN_ATTACK | IN_ATTACK2))
		set_pev(id, pev_v_angle, ang)
		set_pev(id, pev_angles, ang)
		return FMRES_IGNORED
	}
	if (get_gametime() < g_CloseUntil[id] && is_user_alive(id) && g_CloseFoe[id] && is_user_alive(g_CloseFoe[id]) && (g_Released[id] || g_BcOn[id]))
	{
		// (the last step to someone up close, and the knife: CLOSE_STALL)
		new Float:me[3], Float:them[3], Float:ang[3], Float:eye[3]
		pev(id, pev_origin, me)
		pev(id, pev_view_ofs, eye)
		me[2] += eye[2]
		pev(g_CloseFoe[id], pev_origin, them)
		new Float:dx = them[0] - me[0], Float:dy = them[1] - me[1], Float:dz = them[2] - me[2]
		new Float:flat = floatsqroot(dx * dx + dy * dy)
		ang[1] = floatatan2(dy, dx, degrees)
		ang[0] = -floatatan2(dz, floatmax(flat, 1.0), degrees)
		// (the step only onto floor: a hider below on a ledge's foot is not a step away - seekers stepped off
		// hns_snowtown's walkway after them)
		me[2] -= eye[2]
		new bool:step = flat > 20.0 && (pev(id, pev_flags) & FL_ONGROUND) && !ledge_ahead(id, me, dx, dy) && lands_safe(id, me, dx, dy)
		set_uc(uc, UC_ViewAngles, ang)
		set_uc(uc, UC_ForwardMove, step ? 250.0 : 0.0)
		set_uc(uc, UC_SideMove, 0.0)
		new buttons = get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_FORWARD | IN_ATTACK | IN_ATTACK2)
		if (step)
			buttons |= IN_FORWARD
		buttons |= flat < 40.0 ? IN_ATTACK2 : IN_ATTACK
		// (and up onto what he's crouched on: a crate or a ledge a hop up, as a player would)
		if (step && dz > -10.0 && dz < 80.0 && flat < 90.0)      // (dz from its eyes: a crouched one on the floor is 35 below them)
			buttons |= IN_JUMP | IN_DUCK
		set_uc(uc, UC_Buttons, buttons)
		set_pev(id, pev_v_angle, ang)
		set_pev(id, pev_angles, ang)
		return FMRES_IGNORED
	}
	if (g_WpJmp[id] >= 0 && g_JmpAirAt[id] > 0.0 && is_user_alive(id) && !g_Released[id])
	{
		// (a jump link's flight: no keys but the duck, when it ducks)
		new buttons = get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_FORWARD | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_DUCK | IN_ATTACK | IN_ATTACK2)
		if (g_JmpDuckAt[id] > 0.0 && get_gametime() >= g_JmpDuckAt[id])
			buttons |= IN_DUCK
		// (a little steer onto the landing: the view along the flight, the strafe key toward it - the air move turns the
		// flight by what a key that size gives a frame, no more)
		new Float:side = 0.0, Float:v[3]
		pev(id, pev_velocity, v)
		new Float:hs = floatsqroot(v[0] * v[0] + v[1] * v[1])
		if (g_AirTurn[id] != 0.0 && hs > 50.0)
		{
			new Float:ang[3]
			get_uc(uc, UC_ViewAngles, ang)
			ang[1] = floatatan2(v[1], v[0], degrees)
			set_uc(uc, UC_ViewAngles, ang)
			set_pev(id, pev_v_angle, ang)
			new Float:aa = floatmax(get_cvar_float("sv_airaccelerate"), 1.0), Float:ft = floatmax(float(get_uc(uc, UC_Msec)) / 1000.0, 0.001)
			side = floatmin(hs * floatabs(g_AirTurn[id]) * 0.0174533 / (aa * ft), 250.0)
			if (g_AirTurn[id] > 0.0)
				side = -side                         // (turning left: the left key)
			buttons |= side > 0.0 ? IN_MOVERIGHT : IN_MOVELEFT
		}
		set_uc(uc, UC_Buttons, buttons)
		set_uc(uc, UC_ForwardMove, 0.0)
		set_uc(uc, UC_SideMove, side)
		return FMRES_IGNORED
	}
	if (g_State[id] == BN_HOLD)
	{
		// keep still means still: no hopping, and none of its brain's keys either. The velocity is zeroed after
		// each move (fw_postthink), but the move itself still took the keys: held Hide and Seek hiders crept
		// ~10 units a second wherever their brain's own idle path led (and its wiggle when it read itself stuck)
		new buttons = get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_FORWARD | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT)
		set_uc(uc, UC_Buttons, g_HoldDuck[id] ? (buttons | IN_DUCK) : buttons)
		set_uc(uc, UC_ForwardMove, 0.0)
		set_uc(uc, UC_SideMove, 0.0)
		set_uc(uc, UC_UpMove, 0.0)
		apply_drive(id, uc)
	}
	else if (g_State[id] == BN_MOVING && !g_Released[id] && g_WpLad[id] >= 0 && g_W[id] < g_PathLen[id] && is_user_alive(id))
	{
		// a route's ladder. What moves a player on a ladder is the command - the game redoes the speed from the
		// buttons every frame, so the velocity the steering set did nothing there: climbing routes were re-planned
		// at the foot over and over. Pushing into a ladder climbs it, pushing away from it goes down it, and a
		// jump throws a player off. So: square to the ladder (its wall's normal, not toward some area's middle -
		// a ladder is 32 wide), forward held, up facing the wall, down facing out
		new lad = g_WpLad[id], b = g_Path[id][g_W[id]]
		new Float:o[3]
		pev(id, pev_origin, o)
		new Float:floorB = ladder_floor(lad, b), Float:feet = o[2] - 36.0
		new bool:onLad = pev(id, pev_movetype) == MOVETYPE_FLY, bool:ground = (pev(id, pev_flags) & FL_ONGROUND) != 0
		new Float:tx = g_LadX[lad] - o[0], Float:ty = g_LadY[lad] - o[1]
		new bool:up = ladder_up(lad, area_z(b, g_ACx[b], g_ACy[b]))
		new Float:outYaw = floatatan2(g_LadNY[lad], g_LadNX[lad], degrees), Float:inYaw = floatatan2(-g_LadNY[lad], -g_LadNX[lad], degrees)
		// (just off its top going up, in the air: still forward, over the edge)
		new bool:overTop = up && !onLad && !ground && feet > floorB - 40.0
		if (onLad || overTop || floatsqroot(tx * tx + ty * ty) < 64.0)
		{
			new Float:ang[3], Float:fwd = 250.0
			if (up)
			{
				// into it: the last bit level, onto the floor up there; below that looking up
				ang[1] = inYaw
				ang[0] = (onLad && feet < floorB - 20.0) || (!onLad && !overTop) ? -60.0 : 0.0
			}
			else
			{
				// facing out, looking down: forward is down it. Off it at the foot the same way - pushing away
				// from a ladder with the floor under you steps you off it
				ang[1] = outYaw
				ang[0] = 30.0
				// (not on it yet, at its top: no keys - the steering (mount_down) steps it off the edge onto it,
				// and forward held in the air carried a bot out past it)
				if (!onLad)
					fwd = 0.0
			}
			// (on it: kept to its middle - one that got on 25 off it hung at the top of hns_2k12's south-east ladder, its
			// head under the floor's edge beside the opening, up and down it for half a minute)
			new Float:sidem = 0.0
			if (onLad)
			{
				new Float:px = -g_LadNY[lad], Float:py = g_LadNX[lad]
				new Float:off = (o[0] - g_LadX[lad]) * px + (o[1] - g_LadY[lad]) * py
				new Float:lx = -off * px * 6.0, Float:ly = -off * py * 6.0
				sidem = floatclamp(lx * floatsin(ang[1], degrees) - ly * floatcos(ang[1], degrees), -150.0, 150.0)
				if (floatabs(off) < 4.0)
					sidem = 0.0
			}
			set_uc(uc, UC_ViewAngles, ang)
			set_uc(uc, UC_ForwardMove, fwd)
			set_uc(uc, UC_SideMove, sidem)
			set_uc(uc, UC_Buttons, (get_uc(uc, UC_Buttons) | IN_FORWARD) & ~(IN_JUMP | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_DUCK))
			if (onLad && get_gametime() < g_LadDuckUntil[id])
				set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) | IN_DUCK)
			set_pev(id, pev_v_angle, ang)
			set_pev(id, pev_angles, ang)
			// (off its top or at its foot off it: the steering's own keys in this view - mount_down, the hop over a lip)
			if (!onLad)
				apply_drive(id, uc)
		}
	}
	else if (g_State[id] == BN_MOVING && !g_Released[id] && is_user_alive(id) && pev(id, pev_movetype) == MOVETYPE_FLY && (g_StrayLad[id] = ladder_at_bot(id)) >= 0)
	{
		// on a ladder its route doesn't take (brushed against on its way past): down it and off, facing out -
		// the bot's own keys there strafed it off halfway up, and it fell
		new lad = g_StrayLad[id]
		new Float:ang[3]
		ang[1] = floatatan2(g_LadNY[lad], g_LadNX[lad], degrees)
		ang[0] = 30.0
		set_uc(uc, UC_ViewAngles, ang)
		set_uc(uc, UC_ForwardMove, 250.0)
		set_uc(uc, UC_SideMove, 0.0)
		set_uc(uc, UC_Buttons, (get_uc(uc, UC_Buttons) | IN_FORWARD) & ~(IN_JUMP | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_DUCK))
		set_pev(id, pev_v_angle, ang)
		set_pev(id, pev_angles, ang)
	}
	else if (g_State[id] == BN_MOVING && !g_Released[id])
	{
		// crouch areas, and crouch-jumps: in the air after one of our jumps the bot ducks,
		// like a player does, which pulls its legs up ~18 units onto ledges and through gaps
		new Float:now = get_gametime()
		new bool:airjump = now < g_JumpUntil[id] && (now > g_TakeOff[id] + 0.05 || !(pev(id, pev_flags) & FL_ONGROUND))
		if (g_WpDuck[id] || airjump)
			set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) | IN_DUCK)
		// (the keys along the route, in the bot's own view frame; nothing pressed where the steering stops it - a
		// ledge's edge)
		// (the keys along the route: apply_drive, at the top)
	}
	if (g_pDebug && get_pcvar_num(g_pDebug))
	{
		g_CmdBtn[id] = get_uc(uc, UC_Buttons)
		get_uc(uc, UC_ForwardMove, g_CmdFwd[id])
		get_uc(uc, UC_SideMove, g_CmdSide[id])
		get_uc(uc, UC_ViewAngles, g_CmdAng[id])
	}
	return FMRES_IGNORED
}

// ===========================================================================
// Every 0.1 s: routing, fights, getting unstuck
// ===========================================================================

// The link from the bot's current area to the next one on its route failed once more
note_failed_link(id)
{
	new w = g_W[id], n = g_PathLen[id]
	if (w < 1 || w >= n)
		return
	new a = g_Path[id][w - 1], b = g_Path[id][w]
	for (new c = g_AFirst[a], end = g_AFirst[a + 1]; c < end; c++)
	{
		if (g_Conn[c] == b)
		{
			if (++g_ConnFail[c] == BROKEN_FAILS)
				log_amx("Bot navigation: bots can't get from area %d to %d - going round it", g_AId[a], g_AId[b])
			return
		}
	}
}

public task_tick()
{
	g_Care = get_pcvar_num(g_pCare)
	if (!g_Loaded)
		return
	new budget = ROUTES_PER_TICK
	new Float:now = get_gametime()
	if (g_JfState == 1 && !get_pcvar_num(g_pJumpFind))
		g_JfState = 0
	if (g_JfState == 1)
		jump_find_step()
	else if (g_JcState == 1)
		jump_check_step()
	ladder_hangs(now)
	smokes(now)
	// (the bots in turn from a different one each tick: from bot 1 every time, the first few asking for routes again and
	// again took every tick's searches, and a seeker numbered 8 waited 25 s for one - hns201 sims)
	static rr
	rr = (rr + 1) % g_MaxPlayers
	for (new k = 0; k < g_MaxPlayers; k++)
	{
		new id = (rr + k) % g_MaxPlayers + 1
		new st = g_State[id]
		if (st != BN_PENDING)
			g_PendSince[id] = 0.0
		// (arrived where it was sent, with someone it would go for in sight close by: after him - a Hide and Seek seeker
		// sent to a hiding spot got there, stood beside the hider crouched in it and went on to the next spot; the
		// fight hand-off only watched bots on the move. Classic's survivors were mostly at spots counted as looked at)
		// (at most every 2 s a bot: the foe right beside it, it arrived again at once and asked again - ten route searches a
		// second, the whole team's budget, and the other seekers stood waiting for theirs, half of Classic's stuck time)
		if (st == BN_ARRIVED && g_FightRadius[id] > 0.0 && is_user_alive(id) && now >= g_NoRelUntil[id] && now >= g_ArrFoeAt[id])
		{
			new foe = enemy_in_sight(id, floatmin(g_FightRadius[id], 150.0))      // (as near as darkness hides nobody)
			new Float:me2[3], Float:fo2[3]
			if (foe)
			{
				pev(id, pev_origin, me2)
				pev(foe, pev_origin, fo2)
			}
			// (not one already as near as a route gets - beside it, up on a crate: a route there arrives at once, and
			// hns_nova's seekers asked for it 40 times a round, standing still)
			if (foe && dist2d(me2, fo2) > 100.0)
			{
				g_ArrFoeAt[id] = now + 2.0
				pev(foe, pev_origin, g_Goal[id])
				g_Goal[id][2] -= 36.0
				g_State[id] = st = BN_PENDING
				g_WaitUntil[id] = 0.0
			}
		}
		if (st != BN_PENDING && st != BN_MOVING && st != BN_HOLD)
		{
			if (g_Care & CARE_KNIFE)
				brain_close(id, now)
			continue
		}
		if (!is_user_alive(id))
		{
			g_State[id] = BN_IDLE
			g_NextCmd[id] = 0
			continue
		}
		// (asked while it climbed: now it's off the ladder and on its feet)
		if (g_NextCmd[id] && pev(id, pev_movetype) != MOVETYPE_FLY && (pev(id, pev_flags) & FL_ONGROUND))
		{
			new cmd = g_NextCmd[id]
			g_NextCmd[id] = 0
			g_Released[id] = false
			if (cmd == 1)
			{
				g_Goal[id] = g_NextGoal[id]
				g_Flags[id] = g_NextFlags[id]
				g_State[id] = st = BN_PENDING
				g_WaitUntil[id] = 0.0
				g_Stuck[id] = 0
			}
			else if (cmd == 2)
			{
				g_State[id] = BN_IDLE
				continue
			}
			else
			{
				g_State[id] = st = BN_HOLD
				g_HoldDuck[id] = cmd == 4
			}
		}
		if (st == BN_PENDING)
		{
			// (botnav_debug 1: a bot waiting long for its route, and why)
			if (g_PendSince[id] <= 0.0)
				g_PendSince[id] = now
			else if (now - g_PendSince[id] > 5.0 && g_pDebug && get_pcvar_num(g_pDebug) && now >= g_PendLogAt[id])
			{
				g_PendLogAt[id] = now + 5.0
				log_amx("Bot navigation: %d PENDING %.0f s: wait %.1f, budget %d, flags %d, next %d, released %d, fails %d", id, now - g_PendSince[id],
					g_WaitUntil[id] - now, budget, g_Flags[id], g_NextCmd[id], g_Released[id], g_FailRun[id])
			}
			// (a run from someone doesn't wait its turn: stood still for the routes of a whole team, a hider in
			// Hide and Seek: Chase was a quarter of its time on the run waiting, and caught)
			if (now >= g_WaitUntil[id] && (budget > 0 || (g_Flags[id] & BN_HURRY)))
			{
				if (budget > 0)
					budget--
				compute_path(id)
			}
			continue
		}
		if (st != BN_MOVING)
			continue

		if (g_FightRadius[id] > 0.0)
		{
			// (not on a ladder of its route, nor stepping onto one: its brain took the bot mid-climb and it fell -
			// the climb is finished first)
			new foe = now >= g_NoRelUntil[id] ? enemy_in_sight(id, g_FightRadius[id]) : 0
			// (nor on any ladder: its brain took bots off ladders it didn't mean to be on, at hns_floppytown's west roof, to
			// their death)
			if (foe && pev(id, pev_movetype) != MOVETYPE_FLY && !(g_WpLad[id] >= 0 && g_LadNearAt[id] > 0.0))
			{
				new Float:me[3], Float:them[3]
				pev(id, pev_origin, me)
				pev(foe, pev_origin, them)
				new Float:fd = get_distance_f(me, them)
				if (!g_Released[id])
				{
					// (the same one again and again, no worse for it: three hand-offs in 30 s and he's left alone for 20 s -
					// on hns_snowtown seekers were handed to their brains beside a hider over and over, a minute at a time,
					// and nobody touched him; with the close-in first if he's near)
					if (foe == g_HandFoe[id] && now - g_HandFirst[id] < 30.0 && get_user_health(foe) >= g_HandHp[id])
					{
						if (++g_HandTimes[id] >= 3)
						{
							g_HandTimes[id] = 0
							if (fd <= 120.0 && get_user_weapon(id) == CSW_KNIFE && now >= g_CloseUntil[id])
							{
								g_CloseFoe[id] = foe
								g_CloseUntil[id] = now + 1.5
							}
							else
							{
								g_IgnoreFoe[id] = foe
								g_IgnoreUntil[id] = now + 20.0
								if (g_pDebug && get_pcvar_num(g_pDebug))
									log_amx("Bot navigation: %d leaves %d alone for 20 s: handed to its brain three times, no nearer", id, foe)
								continue
							}
						}
					}
					else
					{
						g_HandFoe[id] = foe
						g_HandFirst[id] = now
						g_HandTimes[id] = 1
						g_HandHp[id] = get_user_health(foe)
					}
					if (g_pDebug && get_pcvar_num(g_pDebug))
						log_amx("Bot navigation: %d handed to its brain: an enemy in sight", id)
					g_Released[id] = true
					g_RelBest[id] = fd
					g_RelBestAt[id] = now
					g_RelFrom[id] = me
				}
				else if (fd < g_RelBest[id] - 24.0 || get_distance_f(me, g_RelFrom[id]) > 64.0)
				{
					g_RelBest[id] = floatmin(fd, g_RelBest[id])
					g_RelBestAt[id] = now
					g_RelFrom[id] = me
				}
				else if (cares(id, CARE_KNIFE) && now - g_RelBestAt[id] > CLOSE_STALL && fd <= 72.0 && get_user_weapon(id) == CSW_KNIFE && now >= g_CloseUntil[id])
				{
					new hp = get_user_health(foe)
					g_CloseTries[id] = (g_CloseFoe[id] == foe && hp >= g_CloseHp[id]) ? g_CloseTries[id] + 1 : 0
					g_CloseHp[id] = hp
					if (g_CloseTries[id] >= CLOSE_TRIES)
					{
						if (g_pDebug && get_pcvar_num(g_pDebug))
							log_amx("Bot navigation: %d can't reach %d with its knife from %.0f away: back to its route", id, foe, fd)
						g_CloseTries[id] = 0
						g_CloseFoe[id] = 0
						g_RelStalls[id] = 4
						g_NoRelUntil[id] = now + 20.0
						g_Released[id] = false
						g_State[id] = BN_PENDING
						g_WaitUntil[id] = 0.0
						continue
					}
					if (g_pDebug && get_pcvar_num(g_pDebug))
						log_amx("Bot navigation: %d closing in on %d itself: %.0f away for %.0f s", id, foe, fd, now - g_RelBestAt[id])
					g_CloseFoe[id] = foe
					g_CloseUntil[id] = now + 1.5
					g_RelBestAt[id] = now
				}
				else if (cares(id, CARE_KNIFE) && now - g_RelBestAt[id] > RELEASE_STALL && fd > 72.0 && get_user_weapon(id) == CSW_KNIFE)
				{
					// (the brain is getting nowhere: back to the route - the caller's goal - and not handed over again
					// for 5 s, 10, 15... while it keeps happening)
					g_RelStalls[id] = min(g_RelStalls[id] + 1, 4)
					g_NoRelUntil[id] = now + 5.0 * float(g_RelStalls[id])
					if (g_pDebug && get_pcvar_num(g_pDebug))
						log_amx("Bot navigation: %d taken back from its brain: no nearer to %d (%.0f away, %.0f above) in %.0f s, not again for %.0f s",
							id, foe, fd, them[2] - me[2], RELEASE_STALL, 5.0 * float(g_RelStalls[id]))
					g_Released[id] = false
					g_State[id] = BN_PENDING
					g_WaitUntil[id] = 0.0
					continue
				}
				g_ReleaseUntil[id] = now + 2.0
			}
			else if (g_Released[id] && now >= g_ReleaseUntil[id])
			{
				g_Released[id] = false
				g_RelStalls[id] = 0
				g_State[id] = BN_PENDING             // the fight moved us: new route from here
				g_WaitUntil[id] = 0.0
				continue
			}
		}

		new Float:speed
		pev(id, pev_maxspeed, speed)
		if (g_Released[id] || speed < 50.0)
		{
			g_ProgressAt[id] = now
			continue
		}

		new Float:org[3]
		pev(id, pev_origin, org)
		// knocked or fell off the route: standing outside both areas of the
		// current crossing for 0.6 s
		new w = g_W[id], n = g_PathLen[id]
		new here = g_Path[id][w - 1], next = g_Path[id][w < n ? w : n - 1]
		// (at a ladder of its route the bot is often in neither area - the ladder's foot is beside the first,
		// its top far above: that's not off the route)
		// (a jump link: jump_frame watches it - its own time limit)
		if (g_WpJmp[id] >= 0)
		{
			g_ProgressAt[id] = now
			g_OffTicks[id] = 0
			if (now - g_JmpStartAt[id] > 8.0 && g_JmpAirAt[id] <= 0.0)
				jump_result(id, false, org)
			continue
		}
		if ((pev(id, pev_flags) & FL_ONGROUND) && !in_area(here, org) && !in_area(next, org)
			&& !(g_WpLad[id] >= 0 && dist2d(org, g_Wp[id]) < 160.0))
		{
			if (++g_OffTicks[id] >= 6)
			{
				g_OffTicks[id] = 0
				g_State[id] = BN_PENDING
				g_WaitUntil[id] = 0.0
				continue
			}
		}
		else
			g_OffTicks[id] = 0

		// (a ladder it's been at for far longer than a climb takes - hanging at the top, or never on it: that
		// ladder counts against it, for every bot, and a new route)
		if (g_WpLad[id] >= 0 && ladder_stalled(id, org, now))
		{
			new lad = g_WpLad[id]
			if (++g_LadFail[lad] == BROKEN_FAILS)
				log_amx("Bot navigation: bots can't get up or down the ladder at %.0f %.0f - going round it", g_LadX[lad], g_LadY[lad])
			new bool:goingUp = g_W[id] < g_PathLen[id] && g_Path[id][g_W[id]] == g_LadB[lad]
			for (new l = 0; l < g_LadN; l++)
			{
				if (g_LadEnt[l] != g_LadEnt[lad])
					continue
				if (goingUp)
					g_LadFailUp[l]++
				else
					g_LadFailDown[l]++
			}
			if (g_pDebug && get_pcvar_num(g_pDebug))
				log_amx("Bot navigation: %d gave up on ladder %d (%.0f %.0f): feet %.0f, %.0f off its middle, on it %d", id, lad, g_LadX[lad], g_LadY[lad],
					org[2] - 36.0, dist2d(org, g_Wp[id]), pev(id, pev_movetype) == MOVETYPE_FLY)
			g_Stuck[id] = 0
			g_State[id] = BN_PENDING
			g_WaitUntil[id] = 0.0
			continue
		}
		// (not moved 48 units in 3 s - not on its way to a ladder (ladder_stalled watches that: a hop at the top of
		// hns_gtgcity's 950-unit ladder down, while it turned to get on, was a fall to death a round), not on one:
		// stuck, however new its route)
		if (now - g_MovedSeen[id] > 0.5 || get_distance_f(org, g_MovedFrom[id]) > 48.0 || pev(id, pev_movetype) == MOVETYPE_FLY
			|| g_WpLad[id] >= 0 || (g_LadWaitAt[id] > 0.0 && now - g_LadWaitAt[id] < LADDER_WAIT + 1.0))
		{
			g_MovedFrom[id] = org
			g_MovedAt[id] = now
		}
		g_MovedSeen[id] = now
		if (now - g_MovedAt[id] > 3.0 && now - g_ProgressAt[id] < 1.5)
		{
			g_ProgressAt[id] = now - 1.5
			g_Best[id] = 0.0
			g_MovedAt[id] = now - 1.5        // (and again 1.5 s on, as the watch below would)
		}
		look_ahead(id, org)
		new Float:d = dist2d(org, g_Wp[id])
		if (d < g_Best[id] - 8.0)
		{
			g_Best[id] = d
			g_ProgressAt[id] = now
			continue
		}
		// (a run from someone: 0.8 s pressed against something is long enough - three was the catch, half of Hide and Seek:
		// Chase's runners caught "moving" on the spot, against a box's corner or a pool's lip)
		new bool:hurry = (g_Flags[id] & BN_HURRY) != 0 && g_WpLad[id] < 0 && g_WpJmp[id] < 0
		if (now - g_ProgressAt[id] < (hurry ? 0.8 : 1.5))
			continue

		g_ProgressAt[id] = now
		g_Best[id] = d
		// (botnav_debug 1: where a route that climbs stalls)
		if (g_WpLad[id] >= 0 && g_pDebug && get_pcvar_num(g_pDebug))
		{
			new lad = g_WpLad[id], b = g_Path[id][w < n ? w : n - 1]
			log_amx("Bot navigation: %d stalled on its way up/down ladder %d (%.0f %.0f): %.0f off its middle, feet %.0f, the far floor %.0f, on it %d, stuck %d",
				id, lad, g_LadX[lad], g_LadY[lad], d, org[2] - 36.0, area_z(b, g_ACx[b], g_ACy[b]), pev(id, pev_movetype) == MOVETYPE_FLY, g_Stuck[id] + 1)
		}
		// (botnav_debug 1: where a run from someone stalls - Chase hiders caught "moving" on the spot)
		if ((g_Flags[id] & BN_HURRY) && g_pDebug && get_pcvar_num(g_pDebug))
		{
			new a0 = g_Path[id][w > 0 ? w - 1 : 0], b0 = g_Path[id][w < n ? w : n - 1]
			log_amx("Bot navigation: %d STALL %d at %.0f %.0f %.0f to %.0f %.0f %.0f (%.0f off), areas %d->%d, jump %d ridge %d link %d duck %d air %d",
				id, g_Stuck[id] + 1, org[0], org[1], org[2], g_Wp[id][0], g_Wp[id][1], g_Wp[id][2], d, g_AId[a0], g_AId[b0], g_WpJump[id], is_ridge(a0, b0),
				g_WpJmp[id], g_WpDuck[id], !(pev(id, pev_flags) & FL_ONGROUND))
		}
		if (hurry && g_Stuck[id] < 3)
		{
			// (right by the waypoint and held off it: the crossing's past it - on to the next; else a crouch-jump at what's
			// in the way, as a player does - a box's edge, a lip a step too high (runners were caught pressed against ones
			// they could have hopped); then that crossing counts against it for everyone and a new way)
			++g_Stuck[id]
			if (g_Stuck[id] == 1 && d < 48.0 && w + 1 < n)
			{
				set_waypoint(id, w + 1, org)
				continue
			}
			if (g_Stuck[id] == 1)
			{
				g_ForceJump[id] = true
				continue
			}
			note_failed_link(id)
			if (budget > 0)
				budget--
			compute_path(id)
			continue
		}
		switch (++g_Stuck[id])
		{
			case 1, 3:
			{
				if (g_WpJump[id])
				{
					// a ledge it didn't make: back off and take a run at it
					g_BackUntil[id] = now + 0.45
					g_RunJump[id] = true
				}
				else
				{
					g_ForceJump[id] = true
					g_StrafeUntil[id] = now + 0.5
					g_StrafeSign[id] = random_num(0, 1) ? 1.0 : -1.0
				}
			}
			case 2, 4:
			{
				// the link it keeps failing to cross counts against it (for every bot): after
				// a couple of failures the new route goes another way
				note_failed_link(id)
				if (budget > 0)
					budget--
				compute_path(id)
			}
			default:
			{
				g_Stuck[id] = 0
				if (g_Flags[id] & BN_PERSIST)
				{
					g_State[id] = BN_PENDING
					g_WaitUntil[id] = now + 1.0
				}
				else
					g_State[id] = BN_FAILED
			}
		}
	}
}

// CARE_KNIFE for a bot its brain moves (see g_BcFoe): the close-in of a route's fight, for it too
brain_close(id, Float:now)
{
	g_BcOn[id] = now < g_CloseUntil[id] && g_BcOn[id]
	if (g_BcOn[id] || now < g_NoRelUntil[id] || !is_user_alive(id) || !is_user_bot(id) || get_user_weapon(id) != CSW_KNIFE
		|| pev(id, pev_movetype) == MOVETYPE_FLY)
		return
	new foe = enemy_in_sight(id, 72.0)
	if (!foe)
	{
		g_BcFoe[id] = 0
		return
	}
	new hp = get_user_health(foe)
	if (foe != g_BcFoe[id] || hp < g_BcHp[id])
	{
		// (someone new, or it's hitting him: its brain's doing fine)
		if (foe != g_BcFoe[id])
			g_BcTries[id] = 0
		g_BcFoe[id] = foe
		g_BcHp[id] = hp
		g_BcSince[id] = now
		return
	}
	if (now - g_BcSince[id] < CLOSE_STALL)
		return
	if (++g_BcTries[id] > CLOSE_TRIES)
	{
		g_BcTries[id] = 0
		g_NoRelUntil[id] = now + 20.0
		return
	}
	if (g_pDebug && get_pcvar_num(g_pDebug))
		log_amx("Bot navigation: %d (its brain's) closing in on %d itself, none of its swings landing for %.0f s", id, foe, now - g_BcSince[id])
	g_CloseFoe[id] = foe
	g_CloseUntil[id] = now + 1.5
	g_BcOn[id] = true
	g_BcSince[id] = now + 1.5
}

// Somebody else on this ladder now
bool:ladder_busy(id, lad)
{
	new Float:o[3]
	for (new i = 1; i <= g_MaxPlayers; i++)
	{
		if (i == id || !is_user_alive(i) || pev(i, pev_movetype) != MOVETYPE_FLY || get_user_team(i) != get_user_team(id))
			continue
		pev(i, pev_origin, o)
		// (the same ladder, whichever of its links: one ladder joins several pairs of areas)
		new Float:dx = o[0] - g_LadX[lad], Float:dy = o[1] - g_LadY[lad]
		if (dx * dx + dy * dy < 48.0 * 48.0 && o[2] > g_LadBot[lad] - 40.0 && o[2] < g_LadTop[lad] + 80.0)
			return true
	}
	return false
}

// Smoke clouds: a smoke grenade that's come to rest puffs for ~20 s where it lies
smokes(Float:now)
{
	new ent = -1, Float:v[3], Float:o[3], model[32]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "grenade")) > 0)
	{
		pev(ent, pev_model, model, charsmax(model))
		if (!equal(model, "models/w_smokegrenade.mdl"))
			continue
		pev(ent, pev_velocity, v)
		if (v[0] * v[0] + v[1] * v[1] + v[2] * v[2] > 100.0)
			continue
		new known = -1
		for (new k = 0; k < g_Smokes; k++)
			if (g_SmokeEnt[k] == ent && now < g_SmokeUntil[k])
				known = k
		if (known >= 0)
			continue
		new slot = -1
		for (new k = 0; k < g_Smokes; k++)
			if (now >= g_SmokeUntil[k])
				slot = k
		if (slot < 0)
		{
			if (g_Smokes >= MAX_SMOKES)
				continue
			slot = g_Smokes++
		}
		pev(ent, pev_origin, o)
		o[2] += 40.0
		g_SmokeAt[slot] = o
		g_SmokeEnt[slot] = ent
		g_SmokeUntil[slot] = now + 20.0
	}
}

// A line through a smoke cloud
bool:smoke_between(const Float:a[3], const Float:b[3])
{
	new Float:now = get_gametime()
	for (new k = 0; k < g_Smokes; k++)
	{
		if (now >= g_SmokeUntil[k])
			continue
		new Float:d[3], Float:w[3], Float:dd = 0.0, Float:t = 0.0
		for (new i = 0; i < 3; i++)
		{
			d[i] = b[i] - a[i]
			w[i] = g_SmokeAt[k][i] - a[i]
			dd += d[i] * d[i]
			t += w[i] * d[i]
		}
		t = dd > 0.0 ? floatclamp(t / dd, 0.0, 1.0) : 0.0
		new Float:q = 0.0
		for (new i = 0; i < 3; i++)
		{
			new Float:c = a[i] + d[i] * t - g_SmokeAt[k][i]
			q += c * c
		}
		if (q < SMOKE_RADIUS * SMOKE_RADIUS)
			return true
	}
	return false
}

// botnav_set_bhop(id, Float:maxspeed): hops down straight stretches of a run (BN_HURRY) up to that speed; 0 off
// botnav_set_jumps(id, mode, maxkind, skill): 0 no jump links, 1 every one, 2 only ones its team has seen taken; kinds
// up to maxkind (1 running jump, 2 duck jump, 3 long jump, 4 count jump); skill 0-3 (a miss now and then below 3,
// never on a link whose miss could kill)
// botnav_no_jump(id, Float:secs): no jump or hop of its steering for that long - a mode's own rule that this bot can't
// make a jump just now (Base Builder: a zombie whose go at a sill didn't come off)
public n_no_jump(plugin, params)
{
	new id = get_param(1)
	if (1 <= id <= 32)
		g_NoJumpUntil[id] = get_gametime() + get_param_f(2)
	return 1
}

public n_set_jumps(plugin, params)
{
	new id = get_param(1)
	if (1 <= id <= 32 && get_gametime() >= g_JtUntil[id])        // (not while botnav_jumptest has it)
	{
		g_JumpMode[id] = get_param(2)
		g_JumpMax[id] = get_param(3)
		g_JumpSkill[id] = clamp(get_param(4), 0, 3)
		g_JumpSet[id] = true
		g_JumpAuto[id] = false
	}
	return 1
}

// botnav_jump_plan(id, Float:goal[3], Float:land[3], Float:takeoff[3]): what the bot's jump links (its own, or its mode's by
// skill) save it on the way there - the walk without them less the way with them (-1.0: no jump on the way, or no way there
// at all; a way only with a jump: 9999). land and takeoff: the first jump's. The bot's brain may be moving it: nothing is
// sent anywhere (a mode's own plugin decides: Zombie Plague's zombies routed over a jump only where it pays)
public Float:n_jump_plan(plugin, params)
{
	new id = get_param(1)
	if (!g_Loaded || !g_Jumps || !valid_bot(id) || !is_user_alive(id))
		return -1.0
	new Float:goal[3], Float:org[3]
	get_array_f(2, goal, 3)
	pev(id, pev_origin, org)
	new s = area_under(org)
	if (s < 0)
		s = area_at(org)
	new g = area_at(goal)
	if (s < 0 || g < 0 || s == g)
		return -1.0
	jump_policy(id)
	if (g_JumpMode[id] <= 0)
		return -1.0
	// (no link near enough to matter: none from an area within 900 of it - the search isn't worth it)
	new bool:near
	for (new j = 0; j < g_Jumps && !near; j++)
		near = dist2d(org, g_JmpO[j]) < 900.0 && floatabs(org[2] - g_JmpO[j][2]) < 300.0
	if (!near)
		return -1.0
	new bool:reached
	g_SafeDrops = (g_Care & CARE_DROPS) != 0
	g_RouteHp = float(get_user_health(id))
	g_UseJmp = 1
	g_JmpMaxKind = g_JumpMax[id]
	g_JmpSeenBit = (g_JumpMode[id] == 2) ? (1 << clamp(get_user_team(id) - 1, 0, 3)) : 0
	g_RouteId = id
	g_JmpExtra = g_JumpAuto[id] ? 30.0 * float(3 - g_JumpSkill[id]) : 0.0
	g_NoTraps = true
	// (a mode's plan is a chase - Zombie Plague's zombies after a human: the shortcuts a chase takes, at what this bot
	// can run with what it holds)
	g_JmpFast = true
	g_JmpRunSp = run_speed(id)
	g_JmpCanSwap = false
	astar(s, g, reached)
	g_UseJmp = 0
	g_RouteId = 0
	g_JmpExtra = 0.0
	new Float:with = g_Cost[g]
	if (!reached)
	{
		g_NoTraps = false
		g_SafeDrops = false
		g_JmpFast = false
		g_RouteHp = 100.0
		return -1.0
	}
	// (the first jump on it, from the start)
	new n
	for (new a = g; a != -1 && n < MAX_AREAS; a = g_Parent[a])
		g_Tmp[n++] = a
	new first = -1
	for (new i = n - 1; i > 0 && first < 0; i--)
	{
		new a = g_Tmp[i], b = g_Tmp[i - 1]
		if (!has_link(a, b) && ladder_between(a, b) < 0)
			first = jump_between(a, b)
	}
	if (first < 0)
	{
		g_NoTraps = false
		g_SafeDrops = false
		g_JmpFast = false
		g_RouteHp = 100.0
		return -1.0
	}
	new Float:land[3], Float:off[3]
	land = g_JmpL[first]
	land[2] -= 36.0
	off = g_JmpO[first]
	off[2] -= 36.0
	set_array_f(3, land, 3)
	if (params >= 4)
		set_array_f(4, off, 3)
	astar(s, g, reached)
	g_NoTraps = false
	g_SafeDrops = false
	g_JmpFast = false
	g_RouteHp = 100.0
	return reached ? floatmax(0.0, g_Cost[g] - with) : 9999.0
}

// botnav_ladder_at(Float:pos[3]): the ladder (its entity) someone there is on or at - its middle within 48 sideways, from
// just under its foot to over its top (0: none)
public n_ladder_at(plugin, params)
{
	new Float:o[3]
	get_array_f(1, o, 3)
	new l = ladder_at(o)
	return l >= 0 ? g_LadEnt[l] : 0
}

// botnav_ladder_info(ent, Float:foot[3], Float:top[3]): a ladder's foot and top (its middle, the floor at each: 0 when the
// map's mesh has no link up it)
public n_ladder_info(plugin, params)
{
	new ent = get_param(1)
	for (new l = 0; l < g_LadN; l++)
	{
		if (g_LadEnt[l] != ent)
			continue
		new Float:f[3], Float:t[3]
		f[0] = t[0] = g_LadX[l]
		f[1] = t[1] = g_LadY[l]
		f[2] = g_LadFootZ[l] > -9000.0 ? g_LadFootZ[l] : g_LadBot[l]
		t[2] = g_LadTopZ[l] > -9000.0 ? g_LadTopZ[l] : g_LadTop[l]
		set_array_f(2, f, 3)
		set_array_f(3, t, 3)
		return 1
	}
	return 0
}

// botnav_flood_jumps(mode, team): the floods after this take jump links (0 none, 1 all, 2 those team has seen taken)
public n_flood_jumps(plugin, params)
{
	g_FloodJmp = get_param(1)
	g_FloodJmpBit = params >= 2 ? (1 << clamp(get_param(2) - 1, 0, 3)) : 0
	return 1
}

public n_jump_count(plugin, params)
{
	return g_Jumps
}

public n_set_bhop(plugin, params)
{
	new id = get_param(1)
	if (1 <= id <= 32)
		g_Bhop[id] = get_param_f(2)
	return 1
}

public bool:n_smoke_between(plugin, params)
{
	new Float:a[3], Float:b[3]
	get_array_f(1, a, 3)
	get_array_f(2, b, 3)
	return smoke_between(a, b)
}

// Bots hanging on a ladder (see LADDER_HANG): spotted here, moved off in fw_cmdstart
ladder_hangs(Float:now)
{
	new Float:o[3]
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_alive(id) || !is_user_bot(id) || pev(id, pev_movetype) != MOVETYPE_FLY || !cares(id, CARE_STEER))
		{
			g_HangAt[id] = 0.0
			g_Rescues[id] = 0
			continue
		}
		pev(id, pev_origin, o)
		// (a route's own climb has its own watch, ladder_stalled - unless it's been hanging there twice as long as that
		// gives it: a route that took it straight back onto the same ladder)
		if (g_State[id] == BN_MOVING && !g_Released[id] && g_WpLad[id] >= 0 && !(g_HangAt[id] > 0.0 && floatabs(o[2] - g_HangZ[id]) <= 24.0 && now - g_HangAt[id] >= 2.0 * LADDER_HANG))
		{
			if (g_HangAt[id] <= 0.0 || floatabs(o[2] - g_HangZ[id]) > 24.0)
			{
				g_HangZ[id] = o[2]
				g_HangAt[id] = now
			}
			continue
		}
		if (g_HangAt[id] <= 0.0 || floatabs(o[2] - g_HangZ[id]) > 24.0)
		{
			g_HangZ[id] = o[2]
			g_HangAt[id] = now
			continue
		}
		if (now - g_HangAt[id] < LADDER_HANG || now < g_RescueUntil[id])
			continue
		new lad = ladder_at_bot(id)
		if (lad < 0)
			continue
		// (down first; a second try in a row goes up)
		g_RescueUp[id] = (g_Rescues[id] % 2) == 1
		g_RescueJump[id] = g_Rescues[id] >= 4 && ladder_jump_safe(id, lad, o)
		g_Rescues[id]++
		g_RescueLad[id] = lad
		g_RescueUntil[id] = now + 3.0
		g_HangAt[id] = now
		g_HangZ[id] = o[2]
		if (g_pDebug && get_pcvar_num(g_pDebug))
			log_amx("Bot navigation: %d hung on ladder %d (%.0f %.0f) at %.0f, botnav %d%s: taken %s it", id, lad, g_LadX[lad], g_LadY[lad], o[2],
				g_State[id], g_Released[id] ? " released" : "", g_RescueUp[id] ? "up" : "down")
	}
}

// A floor out from the ladder no more than a sore drop below the bot (a jump off it lands there unhurt)
bool:ladder_jump_safe(id, lad, const Float:o[3])
{
	new Float:a[3], Float:b[3], Float:frac
	a[0] = o[0] + g_LadNX[lad] * 40.0
	a[1] = o[1] + g_LadNY[lad] * 40.0
	a[2] = o[2]
	engfunc(EngFunc_TraceLine, o, a, IGNORE_MONSTERS, id, 0)
	get_tr2(0, TR_flFraction, frac)
	if (frac < 1.0)
		return false
	b = a
	b[2] -= 36.0 + 200.0
	engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, id, 0)
	get_tr2(0, TR_flFraction, frac)
	return frac < 1.0
}

// the nearest enemy in sight within radius (0 none)
enemy_in_sight(id, Float:radius)
{
	new foe = enemy_in_sight0(id, radius)
	if (foe)
		g_SeenFoeAt[id] = get_gametime()
	return foe
}

enemy_in_sight0(id, Float:radius)
{
	new Float:org[3], Float:eye[3], Float:other[3]
	pev(id, pev_origin, org)
	pev(id, pev_view_ofs, eye)
	eye[0] += org[0]; eye[1] += org[1]; eye[2] += org[2]
	new team = get_user_team(id), best = 0, Float:bestD = radius + 1.0
	for (new i = 1; i <= g_MaxPlayers; i++)
	{
		if (i == id || !is_user_alive(i) || get_user_team(i) == team)
			continue
		if (i == g_IgnoreFoe[id] && get_gametime() < g_IgnoreUntil[id])
			continue
		// someone the bots can't see (Hide and Seek's darkness sets FL_NOTARGET): handing the
		// bot to its brain for them would only leave it standing there
		if (pev(i, pev_flags) & FL_NOTARGET)
			continue
		pev(i, pev_origin, other)
		new Float:dd = get_distance_f(org, other)
		if (dd > radius || dd >= bestD)
			continue
		// (a bot kept out of pockets (BN_NOPOCKET) isn't handed to its brain for someone down in one: its brain ran him
		// down off the edge, and on hns_nova's east ledge three seekers a round followed hiders in and stood there after)
		if ((g_Flags[id] & BN_NOPOCKET) && g_pocket_at(other) && !g_pocket_at(org))
			continue
		other[2] += 17.0
		if (smoke_between(eye, other))
			continue
		engfunc(EngFunc_TraceLine, eye, other, IGNORE_MONSTERS, id, 0)
		new Float:frac
		get_tr2(0, TR_flFraction, frac)
		if (frac >= 1.0)
		{
			best = i
			bestD = dd
		}
	}
	return best
}

// ===========================================================================
// Natives
// ===========================================================================

bool:valid_bot(id)
{
	return 1 <= id <= g_MaxPlayers && is_user_connected(id) && is_user_bot(id)
}

public n_has_mesh(plugin, params)
{
	return g_Loaded
}

public n_path_to(plugin, params)
{
	new id = get_param(1)
	if (!g_Loaded || !valid_bot(id))
		return 0
	if (mid_climb(id))
	{
		get_array_f(2, g_NextGoal[id], 3)
		g_NextFlags[id] = params >= 3 ? get_param(3) : 0
		g_NextCmd[id] = 1
		return 1
	}
	g_NextCmd[id] = 0
	g_FailRun[id] = 0
	// (botnav_debug 1: how often each bot is sent somewhere new - a caller re-sending every think keeps it waiting)
	g_Sends[id]++
	if (g_pDebug && get_pcvar_num(g_pDebug) && get_gametime() >= g_SendsAt[id])
	{
		if (g_SendsAt[id] > 0.0 && g_Sends[id] > 20)
			log_amx("Bot navigation: %d SENT %d goals in 10 s, the last to %.0f %.0f %.0f", id, g_Sends[id], g_Goal[id][0], g_Goal[id][1], g_Goal[id][2])
		g_Sends[id] = 0
		g_SendsAt[id] = get_gametime() + 10.0
	}
	get_array_f(2, g_Goal[id], 3)
	g_Flags[id] = params >= 3 ? get_param(3) : 0
	g_State[id] = BN_PENDING
	g_WaitUntil[id] = 0.0
	g_Released[id] = false
	// (the count of its tries to get unstuck goes on while it stands where it was)
	if (get_gametime() - g_MovedAt[id] < 3.0 || get_gametime() - g_MovedSeen[id] > 0.5)
		g_Stuck[id] = 0
	g_BackUntil[id] = 0.0
	g_RunJump[id] = false
	// (a run from someone: the route now, not next tick - a bot waiting on its route stands still, and a chased one
	// stood a second or more at each new pick: Hide and Seek: Chase's Ts were run down standing)
	if (g_Flags[id] & BN_HURRY)
		compute_path(id)
	return 1
}

// A route between two points, for things that aren't bots (Studio's NPC Move To through
// gm_components): the crossings A* finds, pulled straight where a person-sized box passes,
// the goal last. 0: no mesh, no area or no way there.
public n_route(plugin, params)
{
	new Float:a[3], Float:b[3], Float:out[64 * 3]
	get_array_f(1, a, 3)
	get_array_f(2, b, 3)
	new n = route(a, b, out, clamp(get_param(4), 1, 64), params >= 5 && (get_param(5) & 1) != 0, params >= 5 && (get_param(5) & 2) != 0)
	if (n)
		set_array_f(3, out, n * 3)
	return n
}

public botnav_route_cf(Float:a[3], Float:b[3], Float:out[], maxpts)
	return route(a, b, out, clamp(maxpts, 1, 64))

route(const Float:a[3], const Float:b[3], Float:out[], maxp, bool:ladders = false, bool:hurry = false)
{
	if (!g_Loaded)
		return 0
	new s = area_under(a)
	if (s < 0)
		s = nearest_visible_area(a)
	if (s < 0)
		s = area_at(a)
	new g = area_at(b)
	if (s < 0 || g < 0)
		return 0
	new bool:reached
	g_UseLad = ladders && g_LadN > 0
	g_SafeDrops = ladders
	g_Hurry = hurry
	new last = astar(s, g, reached)
	g_UseLad = false
	g_SafeDrops = false
	g_Hurry = false
	if (!reached)
		return 0
	new n
	for (new x = last; x != -1 && n < MAX_AREAS; x = g_Parent[x])
		g_Tmp[n++] = x
	// every crossing in order (at most 256), then the goal
	static Float:cr[257][3]
	new m = 0, Float:cur[3]
	cur = a
	for (new i = n - 1; i > 0 && m < 256; i--)
	{
		new lad = ladders ? ladder_between(g_Tmp[i], g_Tmp[i - 1]) : -1
		if (lad >= 0 && m < 255)
		{
			// (up or down a ladder: its foot and its top)
			cr[m][0] = cr[m + 1][0] = g_LadX[lad]
			cr[m][1] = cr[m + 1][1] = g_LadY[lad]
			cr[m][2] = area_z(g_Tmp[i], g_LadX[lad], g_LadY[lad])
			cr[m + 1][2] = area_z(g_Tmp[i - 1], g_LadX[lad], g_LadY[lad])
			m += 2
			cur = cr[m - 1]
			continue
		}
		portal(g_Tmp[i], g_Tmp[i - 1], cur, cr[m])
		cur = cr[m]
		m++
	}
	cr[m++] = b
	// pulled straight: from where it is, the farthest crossing a person-sized box reaches
	new k = 0, at = -1, Float:from[3]
	from = a
	while (at < m - 1 && k < maxp)
	{
		new j = m - 1
		for (; j > at + 1; j--)
			if (clear_walk(from, cr[j]))
				break
		at = j
		out[k * 3] = cr[j][0]
		out[k * 3 + 1] = cr[j][1]
		out[k * 3 + 2] = cr[j][2]
		from = cr[j]
		k++
	}
	if (at < m - 1)
	{
		// too many turns for the list: the goal last anyway (the walker goes on from there)
		out[(maxp - 1) * 3] = b[0]
		out[(maxp - 1) * 3 + 1] = b[1]
		out[(maxp - 1) * 3 + 2] = b[2]
	}
	return k
}

bool:clear_walk(const Float:p[3], const Float:q[3])
{
	if (floatabs(q[2] - p[2]) > STEP_HEIGHT * 2.0)
		return false
	new Float:x[3], Float:y[3], Float:frac
	x = p
	y = q
	x[2] += 40.0
	y[2] += 40.0
	engfunc(EngFunc_TraceHull, x, y, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
	get_tr2(0, TR_flFraction, frac)
	return frac >= 1.0 && !get_tr2(0, TR_StartSolid)
}

public n_stop(plugin, params)
{
	new id = get_param(1)
	if (1 <= id <= 32)
	{
		if (mid_climb(id))
		{
			g_NextCmd[id] = 2
			return 1
		}
		g_NextCmd[id] = 0
		g_State[id] = BN_IDLE
		g_Released[id] = false
	}
	return 1
}

// On a ladder of its route, climbing - or just off its top in the air, or stepping off a roof's edge onto it:
// what a mode asks now waits till it's on its feet off the ladder (a bot re-routed just off a ladder's top lost
// the push over the edge and fell back down the outside)
bool:mid_climb(id)
{
	// (or in the air on a jump link: a new route mid-flight steered it out of the jump and into the gap - hiders off
	// hns_floppytown's roof jump, 865 down, as the seekers' approach sent them a new route)
	if (g_State[id] == BN_MOVING && g_WpJmp[id] >= 0 && g_JmpAirAt[id] > 0.0 && is_user_alive(id))
		return true
	if (g_State[id] != BN_MOVING || g_WpLad[id] < 0 || g_W[id] >= g_PathLen[id] || !is_user_alive(id))
		return false
	return pev(id, pev_movetype) == MOVETYPE_FLY || !(pev(id, pev_flags) & FL_ONGROUND) || g_Mounting[id]
}

ladder_at_bot(id)
{
	new Float:o[3]
	pev(id, pev_origin, o)
	return ladder_at(o)
}

// The ladder link whose ladder the bot is on (its middle within 48 sideways): -1 none
ladder_at(const Float:o[3])
{
	new best = -1, Float:bestD = 48.0
	for (new l = 0; l < g_LadN; l++)
	{
		if (o[2] < g_LadBot[l] - 40.0 || o[2] > g_LadTop[l] + 80.0)
			continue
		new Float:dx = o[0] - g_LadX[l], Float:dy = o[1] - g_LadY[l], Float:d = floatsqroot(dx * dx + dy * dy)
		if (d < bestD)
		{
			bestD = d
			best = l
		}
	}
	return best
}

public n_hold(plugin, params)
{
	new id = get_param(1)
	if (!valid_bot(id))
		return 0
	if (mid_climb(id))
	{
		g_NextCmd[id] = (params >= 2 ? get_param(2) != 0 : true) ? 4 : 3
		return 1
	}
	g_NextCmd[id] = 0
	g_State[id] = BN_HOLD
	g_HoldDuck[id] = params >= 2 ? get_param(2) != 0 : true
	return 1
}

public n_status(plugin, params)
{
	new id = get_param(1)
	return (1 <= id <= 32) ? g_State[id] : BN_IDLE
}

// botnav_look(id, Float:pos[3], Float:secs): its eyes on a place for a while as it moves (0 s: on its way again)
public n_look(plugin, params)
{
	new id = get_param(1)
	if (1 <= id <= 32)
	{
		get_array_f(2, g_LookAt[id], 3)
		g_LookUntil[id] = get_gametime() + get_param_f(3)
	}
	return 1
}

public n_set_speed(plugin, params)
{
	new id = get_param(1)
	if (1 <= id <= 32)
		g_SpeedCap[id] = floatmax(get_param_f(2), 0.0)
	return 1
}

public n_set_fight(plugin, params)
{
	new id = get_param(1)
	if (1 <= id <= 32)
	{
		g_FightRadius[id] = get_param_f(2)
		if (g_FightRadius[id] <= 0.0)
			g_Released[id] = false
	}
	return 1
}

public n_spot_count(plugin, params)
{
	return g_Loaded ? g_Spots : 0
}

public n_spot(plugin, params)
{
	new i = get_param(1)
	if (i < 0 || i >= g_Spots)
		return 0
	new Float:pos[3]
	pos[0] = g_SX[i]; pos[1] = g_SY[i]; pos[2] = g_SZ[i]
	set_array_f(2, pos, 3)
	return g_SFlags[i]
}

public n_spot_area(plugin, params)
{
	new i = get_param(1)
	return (i < 0 || i >= g_Spots) ? -1 : g_SArea[i]
}

public n_area_count(plugin, params)
{
	return g_Loaded ? g_Areas : 0
}

public n_area(plugin, params)
{
	new a = get_param(1)
	if (a < 0 || a >= g_Areas)
		return 0
	new Float:c[3]
	c[0] = g_ACx[a]; c[1] = g_ACy[a]; c[2] = area_z(a, c[0], c[1])
	set_array_f(2, c, 3)
	return g_AFlags[a] | ((g_AFirst[a + 1] - g_AFirst[a]) << 8)
}

// botnav_on_mesh(Float:pos[3]): 1 when an area of the mesh is under that standing origin, on its level (within 24) -
// a crate top or a ledge the mesh has no area on is 0 (no route reaches it)
public n_on_mesh(plugin, params)
{
	if (!g_Loaded)
		return 0
	new Float:pos[3]
	get_array_f(1, pos, 3)
	new a = area_under(pos)
	if (a < 0)
		return 0
	return floatabs(pos[2] - 36.0 - area_z(a, pos[0], pos[1])) <= 24.0 ? 1 : 0
}

// botnav_pocket(Float:pos[3]): 1 when the area there has no way back to the spawns (botnav_noway 1 only)
public n_pocket(plugin, params)
{
	if (!g_Loaded || !get_pcvar_num(g_pNoWay))
		return 0
	new Float:pos[3]
	get_array_f(1, pos, 3)
	new a = place_area(pos)
	return (a >= 0 && g_Trap[a]) ? 1 : 0
}

public n_area_at(plugin, params)
{
	if (!g_Loaded)
		return -1
	new Float:pos[3]
	get_array_f(1, pos, 3)
	return area_at(pos)
}

public n_wall(plugin, params)
{
	new a = get_param(1), on = clamp(get_param(2), 0, 2)
	if (a < 0)
		arrayset(g_Walled, on, MAX_AREAS)
	else if (a < g_Areas)
		g_Walled[a] = on
	return 1
}

public n_area_box(plugin, params)
{
	new a = get_param(1)
	if (a < 0 || a >= g_Areas)
		return 0
	new Float:lo[3], Float:hi[3]
	lo[0] = g_AX0[a]; lo[1] = g_AY0[a]; lo[2] = floatmin(floatmin(g_AZ0[a], g_AZ1[a]), floatmin(g_ANeZ[a], g_ASwZ[a]))
	hi[0] = g_AX1[a]; hi[1] = g_AY1[a]; hi[2] = floatmax(floatmax(g_AZ0[a], g_AZ1[a]), floatmax(g_ANeZ[a], g_ASwZ[a]))
	set_array_f(2, lo, 3)
	set_array_f(3, hi, 3)
	return 1
}

public n_area_link(plugin, params)
{
	new a = get_param(1), n = get_param(2)
	if (a < 0 || a >= g_Areas || n < 0 || n >= g_AFirst[a + 1] - g_AFirst[a])
		return -1
	return g_Conn[g_AFirst[a] + n]
}

public n_flood(plugin, params)
{
	new slot = get_param(1)
	if (!g_Loaded || slot < 0 || slot >= FLOOD_SLOTS)
		return 0
	new Float:pos[3]
	get_array_f(2, pos, 3)
	new s = area_at(pos)
	if (s < 0)
		return 0
	new bool:lad = params >= 3 && get_param(3) != 0
	new n = flood(slot, s, lad, params >= 4 ? get_param_f(4) : 0.0)
	// (nowhere at all with the ladders bots have failed on left out: with them - hns_floppytown's roof 38 has one way
	// down, a ladder bots had counted out, and its Chase runners up there had nowhere to run and stood)
	if (n <= 1 && lad && g_LadN > 0)
	{
		g_IgnoreLadFail = true
		n = flood(slot, s, lad, params >= 4 ? get_param_f(4) : 0.0)
		g_IgnoreLadFail = false
	}
	return n
}

// botnav_ladder_near(Float:pos[3], Float:radius): 1 when a ladder's top or foot is within radius of pos (a hiding place
// there blocks the ladder: seekers piled up under one crouched at a ladder's top for the rest of the round)
public n_ladder_near(plugin, params)
{
	new Float:p[3]
	get_array_f(1, p, 3)
	new Float:r = get_param_f(2)
	for (new l = 0; l < g_LadN; l++)
	{
		new Float:dx = p[0] - g_LadX[l], Float:dy = p[1] - g_LadY[l]
		if (dx * dx + dy * dy > r * r)
			continue
		if (floatabs(p[2] - g_LadTop[l]) < r || floatabs(p[2] - g_LadBot[l]) < r || (p[2] > g_LadBot[l] && p[2] < g_LadTop[l]))
			return 1
	}
	return 0
}

// botnav_flood_multi(slot, Float:points[], count, ladders = 0): one flood from several points (x y z each) at once
public n_flood_multi(plugin, params)
{
	new slot = get_param(1), n = get_param(3)
	if (!g_Loaded || slot < 0 || slot >= FLOOD_SLOTS || n < 1)
		return 0
	if (n > 32)
		n = 32
	new Float:pts[96], seeds[32], ns
	get_array_f(2, pts, n * 3)
	for (new k = 0; k < n; k++)
	{
		new Float:p[3]
		p[0] = pts[k * 3]; p[1] = pts[k * 3 + 1]; p[2] = pts[k * 3 + 2]
		new a = area_at(p)
		if (a >= 0)
			seeds[ns++] = a
	}
	return ns ? flood_from(slot, seeds, ns, params >= 4 && get_param(4) != 0) : 0
}

public Float:n_flood_dist(plugin, params)
{
	new slot = get_param(1), a = get_param(2)
	if (slot < 0 || slot >= FLOOD_SLOTS || !g_FloodDone[slot] || a < 0 || a >= g_Areas || g_Deadly[a])
		return -1.0
	return g_Flood[slot][a]
}

public n_farthest(plugin, params)
{
	new slot = get_param(1)
	if (slot < 0 || slot >= FLOOD_SLOTS || !g_FloodDone[slot])
		return -1
	// the farthest place overall, and the farthest reached without crossing deadly ground
	new best = -1, Float:far = -1.0, safe = -1, Float:safeFar = -1.0
	for (new a = 0; a < g_Areas; a++)
	{
		new Float:d = g_Flood[slot][a]
		if (g_Deadly[a] || d < 0.0)
			continue
		if (d > far)
		{
			far = d
			best = a
		}
		if (d < DEADLY_COST && d > safeFar)
		{
			safeFar = d
			safe = a
		}
	}
	// a way on that crosses deadly ground only counts when it really goes much farther
	// (a course past a strip of death grass), not for a dead end behind some lava
	if (safe >= 0 && far - DEADLY_COST < safeFar * 1.15)
		best = safe
	if (best >= 0)
	{
		new Float:c[3]
		c[0] = g_ACx[best]; c[1] = g_ACy[best]; c[2] = area_z(best, c[0], c[1])
		set_array_f(2, c, 3)
	}
	return best
}

// ===========================================================================

public cmd_info()
{
	static const NAMES[][] = { "idle", "routing", "moving", "arrived", "failed", "holding" }
	if (!g_Loaded)
	{
		server_print("[botnav] no navigation mesh for this map (bots make maps/<map>.nav when they learn it)")
		return PLUGIN_HANDLED
	}
	server_print("[botnav] %d areas, %d links, %d hiding spots", g_Areas, g_Conns, g_Spots)
	new name[32]
	for (new id = 1; id <= g_MaxPlayers; id++)
	{
		if (!is_user_connected(id) || !is_user_bot(id))
			continue
		get_user_name(id, name, charsmax(name))
		server_print("  %-20s %-8s waypoint %d/%d stuck %d%s%s", name, NAMES[g_State[id]], g_W[id], g_PathLen[id],
			g_Stuck[id], g_Released[id] ? " (fighting)" : "", g_Partial[id] ? " (partial route)" : "")
	}
	return PLUGIN_HANDLED
}

// botnav_send <player #> <x> <y> <z> [flags, 2 = ladders]: a test - sends one bot somewhere, as a mode would
// (botnav_debug 1 logs its route and each ladder on it, 2 every frame by a ladder too)
// botnav_trace x y z x y z: a standing player's hull from one point to the other (a test)
public cmd_trace()
{
	new arg[16], Float:a[3], Float:b[3]
	for (new i = 0; i < 6; i++)
	{
		read_argv(i + 1, arg, charsmax(arg))
		if (i < 3)
			a[i] = str_to_float(arg)
		else
			b[i - 3] = str_to_float(arg)
	}
	read_argv(7, arg, charsmax(arg))
	engfunc(EngFunc_TraceHull, a, b, IGNORE_MONSTERS, arg[0] ? str_to_num(arg) : HULL_HUMAN, 0, 0)
	new Float:frac, Float:end[3], Float:nrm[3]
	get_tr2(0, TR_flFraction, frac)
	get_tr2(0, TR_vecEndPos, end)
	get_tr2(0, TR_vecPlaneNormal, nrm)
	log_amx("botnav_trace: fraction %.2f startsolid %d allsolid %d end %.0f %.0f %.0f normal %.1f %.1f %.1f, contents at end %d", frac,
		get_tr2(0, TR_StartSolid), get_tr2(0, TR_AllSolid), end[0], end[1], end[2], nrm[0], nrm[1], nrm[2], engfunc(EngFunc_PointContents, end))
}

// botnav_jumpinfo [from] [n]: the links' check results (a test)
public cmd_jumpinfo()
{
	new arg[16], from = 0, n = 40
	if (read_argc() > 1) { read_argv(1, arg, charsmax(arg)); from = str_to_num(arg); }
	if (read_argc() > 2) { read_argv(2, arg, charsmax(arg)); n = str_to_num(arg); }
	log_amx("botnav_jumpinfo: %d links, check state %d", g_Jumps, g_JcState)
	for (new j = max(0, from); j < g_Jumps && j < from + n; j++)
		log_amx("  link %d: %d->%d kind %d speed %.0f least %.0f/%.0f/%.0f save %.0f checked %d off %d easy %d ok %d bad %d", j, g_AId[g_JmpA[j]], g_AId[g_JmpB[j]], g_JmpKind[j],
			g_JmpSpeed[j], g_JmpVminG[j][0], g_JmpVminG[j][1], g_JmpVminG[j][2], g_JmpSave[j], g_JmpChecked[j], g_JmpOff[j], g_JmpEasy[j], g_JmpOk[j], g_JmpBad[j])
}

// botnav_route x y z x y z [ladders]: the route between two points and where it goes (a test)
public cmd_route()
{
	new arg[16], Float:a[3], Float:b[3], Float:out[64 * 3]
	for (new i = 0; i < 6; i++)
	{
		read_argv(i + 1, arg, charsmax(arg))
		if (i < 3)
			a[i] = str_to_float(arg)
		else
			b[i - 3] = str_to_float(arg)
	}
	read_argv(7, arg, charsmax(arg))
	new n = route(a, b, out, 64, str_to_num(arg) != 0)
	log_amx("botnav_route: from area %d to area %d: %d points", area_under(a), area_at(b), n)
	for (new k = 0; k < n; k++)
		log_amx("  %.0f %.0f %.0f", out[k * 3], out[k * 3 + 1], out[k * 3 + 2])
}

// botnav_near x y z: the area there, its box and the areas within 64 of it (a test)
public cmd_near()
{
	new arg[16], Float:o[3]
	for (new i = 0; i < 3; i++)
	{
		read_argv(i + 1, arg, charsmax(arg))
		o[i] = str_to_float(arg)
	}
	new a = area_under(o)
	if (a < 0)
		a = area_at(o)
	if (a < 0)
		return
	g_LadVerbose = true
	log_amx("botnav_near: area %d (id %d) %.0f %.0f .. %.0f %.0f z %.0f, %d links, pocket %d", a, g_AId[a], g_AX0[a], g_AY0[a], g_AX1[a], g_AY1[a], g_ACz[a], g_AFirst[a + 1] - g_AFirst[a], g_Trap[a])
	for (new c = g_AFirst[a], end = g_AFirst[a + 1]; c < end; c++)
		if (g_Conn[c] >= 0)
			log_amx("  link to area %d (id %d) z %.0f, pocket %d", g_Conn[c], g_AId[g_Conn[c]], g_ACz[g_Conn[c]], g_Trap[g_Conn[c]])
	for (new b = 0; b < g_Areas; b++)
	{
		if (b == a)
			continue
		new Float:dx = floatmax(0.0, floatmax(g_AX0[b] - g_AX1[a], g_AX0[a] - g_AX1[b]))
		new Float:dy = floatmax(0.0, floatmax(g_AY0[b] - g_AY1[a], g_AY0[a] - g_AY1[b]))
		if (dx > 64.0 || dy > 64.0)
			continue
		log_amx("  area %d %.0f %.0f .. %.0f %.0f z %.0f, gap %.0f %.0f, linked %d/%d, drop_off %d", b, g_AX0[b], g_AY0[b], g_AX1[b], g_AY1[b], g_ACz[b], dx, dy,
			has_link(a, b), has_link(b, a), drop_off(a, b))
	}
	g_LadVerbose = false
}

// botnav_ladders: each func_ladder and the areas found at its foot and top (a test)
public cmd_ladders()
{
	g_LadVerbose = true
	link_ladders()
	g_LadVerbose = false
}

// botnav_islands <classname>: areas no walk (ladders too) from any <classname> spawn reaches, and for each the
// nearest area that is reached (a test: where a mode's players can end up that bots can't get to)
public cmd_islands()
{
	new cls[32]
	read_argv(1, cls, charsmax(cls))
	if (!cls[0])
		copy(cls, charsmax(cls), "info_player_start")
	new seeds[64], ns, ent = -1, Float:o[3]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", cls)) > 0 && ns < 64)
	{
		pev(ent, pev_origin, o)
		new a = area_at(o)
		if (a >= 0)
			seeds[ns++] = a
	}
	new reached = flood_from(5, seeds, ns, true)
	log_amx("botnav_islands %s: %d spawns on the mesh, %d of %d areas reached", cls, ns, reached, g_Areas)
	new shown
	for (new a = 0; a < g_Areas && shown < 60; a++)
	{
		if (g_Flood[5][a] >= 0.0 || g_Deadly[a])
			continue
		new best = -1, Float:bd = 99999.0
		for (new b = 0; b < g_Areas; b++)
		{
			if (g_Flood[5][b] < 0.0)
				continue
			new Float:dx = g_ACx[a] - g_ACx[b], Float:dy = g_ACy[a] - g_ACy[b]
			new Float:d = floatsqroot(dx * dx + dy * dy)
			if (d < bd)
			{
				bd = d
				best = b
			}
		}
		log_amx("  island area %d (id %d) at %.0f %.0f %.0f: nearest reached %d (id %d) at %.0f %.0f %.0f, %.0f away, %.0f lower",
			a, g_AId[a], g_ACx[a], g_ACy[a], g_ACz[a], best, best >= 0 ? g_AId[best] : -1, best >= 0 ? g_ACx[best] : 0.0, best >= 0 ? g_ACy[best] : 0.0,
			best >= 0 ? g_ACz[best] : 0.0, bd, best >= 0 ? g_ACz[a] - g_ACz[best] : 0.0)
		shown++
	}
}

public cmd_send()
{
	new arg[16], Float:to[3]
	read_argv(1, arg, charsmax(arg))
	new id = str_to_num(arg)
	for (new i = 0; i < 3; i++)
	{
		read_argv(2 + i, arg, charsmax(arg))
		to[i] = str_to_float(arg)
	}
	read_argv(5, arg, charsmax(arg))
	if (!g_Loaded || !valid_bot(id) || !is_user_alive(id))
	{
		log_amx("botnav_send: %d isn't a living bot, or no mesh", id)
		return PLUGIN_HANDLED
	}
	g_Goal[id] = to
	g_Flags[id] = arg[0] ? str_to_num(arg) : BN_LADDERS
	g_State[id] = BN_PENDING
	g_WaitUntil[id] = 0.0
	g_Released[id] = false
	g_Stuck[id] = 0
	log_amx("botnav_send %d to %.0f %.0f %.0f flags %d", id, to[0], to[1], to[2], g_Flags[id])
	return PLUGIN_HANDLED
}

// botnav_jumptest <bot> <link>: the bot put at the start of the link's run-up and sent to its landing, jump links on at
// the best skill (a test: botnav_debug 1 logs the jump and whether it made it)
public cmd_jumptest()
{
	new arg[16]
	read_argv(1, arg, charsmax(arg))
	new id = str_to_num(arg)
	read_argv(2, arg, charsmax(arg))
	new j = str_to_num(arg)
	if (!g_Loaded || !valid_bot(id) || !is_user_alive(id) || j < 0 || j >= g_Jumps)
	{
		log_amx("botnav_jumptest: no bot %d, or no link %d", id, j)
		return PLUGIN_HANDLED
	}
	new Float:dx = floatcos(g_JmpYaw[j], degrees), Float:dy = floatsin(g_JmpYaw[j], degrees), Float:o[3], Float:z[3]
	o[0] = g_JmpO[j][0] - dx * (g_JmpRun[j] + 8.0)
	o[1] = g_JmpO[j][1] - dy * (g_JmpRun[j] + 8.0)
	o[2] = g_JmpO[j][2] + 1.0
	set_pev(id, pev_origin, o)
	set_pev(id, pev_velocity, z)
	g_JumpMode[id] = 1
	g_JumpMax[id] = 4
	g_JumpSkill[id] = 3
	g_JtUntil[id] = get_gametime() + 12.0
	// ([maxspeed] [gravity] [skill]: a class's speed and gravity to try it with)
	if (read_argc() > 3)
	{
		read_argv(3, arg, charsmax(arg))
		set_pev(id, pev_maxspeed, str_to_float(arg))
	}
	if (read_argc() > 4)
	{
		read_argv(4, arg, charsmax(arg))
		set_pev(id, pev_gravity, str_to_float(arg))
	}
	if (read_argc() > 5)
	{
		read_argv(5, arg, charsmax(arg))
		g_JumpSkill[id] = clamp(str_to_num(arg), 0, 3)
	}
	arrayset(g_JmpFails[id], 0, MAX_JUMPS)
	g_Goal[id] = g_JmpL[j]
	g_Goal[id][2] -= 36.0
	g_Flags[id] = BN_CAREFUL | BN_HURRY
	g_WaitUntil[id] = 0.0
	g_Released[id] = false
	g_Stuck[id] = 0
	// (its route: just the link's two areas, so that's the jump it takes)
	g_Path[id][0] = g_JmpA[j]
	g_Path[id][1] = g_JmpB[j]
	g_PathLen[id] = 2
	g_Partial[id] = false
	g_Truncated[id] = false
	g_State[id] = BN_MOVING
	g_AimW[id] = 0
	set_waypoint(id, 1, o)
	new Float:ms, Float:gr
	pev(id, pev_maxspeed, ms)
	pev(id, pev_gravity, gr)
	log_amx("botnav_jumptest %d link %d kind %d (area %d to %d), maxspeed %.0f gravity %.2f skill %d, least here %.0f", id, j, g_JmpKind[j], g_AId[g_JmpA[j]], g_AId[g_JmpB[j]],
		ms, gr, g_JumpSkill[id], g_JmpVminG[j][grav_b(id)])
	return PLUGIN_HANDLED
}

// (a check: the grid's answers against looking through every area, at points all over the mesh and
// off it, and what each costs)
public cmd_gridtest()
{
	if (!g_GridOk)
	{
		log_amx("botnav_gridtest: no grid (%d areas)", g_Areas)
		return PLUGIN_HANDLED
	}
	static Float:pt[4000][3]
	for (new i = 0; i < sizeof pt; i++)
	{
		new a = random(g_Areas)
		pt[i][0] = g_GX - 300.0 + random_float(0.0, float(g_GW) * g_GCell + 600.0)
		pt[i][1] = g_GY - 300.0 + random_float(0.0, float(g_GH) * g_GCell + 600.0)
		pt[i][2] = g_ACz[a] + random_float(-60.0, 160.0)
		// (half of them on an area, its edges and corners too)
		if (i & 1)
		{
			pt[i][0] = random(4) ? random_float(g_AX0[a], g_AX1[a]) : (random(2) ? g_AX0[a] - 4.0 : g_AX1[a] + 4.0)
			pt[i][1] = random(4) ? random_float(g_AY0[a], g_AY1[a]) : (random(2) ? g_AY0[a] - 4.0 : g_AY1[a] + 4.0)
		}
	}
	new bad, t = tickcount()
	for (new i = 0; i < sizeof pt; i++)
		if (area_at(pt[i]) != area_at_slow(pt[i]))
		{
			if (bad++ < 5)
				log_amx("  differs at %.1f %.1f %.1f: %d, every area %d", pt[i][0], pt[i][1], pt[i][2], area_at(pt[i]), area_at_slow(pt[i]))
		}
	t = tickcount()
	for (new i = 0; i < sizeof pt; i++)
		area_at(pt[i])
	new fast = tickcount() - t
	t = tickcount()
	for (new i = 0; i < sizeof pt; i++)
		area_at_slow(pt[i])
	new slow = tickcount() - t
	log_amx("botnav_gridtest: %d areas, grid %dx%d of %.0f, %d points, %d differ; %d ms with the grid, %d ms without (ms may wrap)",
		g_Areas, g_GW, g_GH, g_GCell, sizeof pt, bad, fast, slow)
	return PLUGIN_HANDLED
}
