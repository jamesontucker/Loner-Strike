/*
	gm_botbuild - bots that play Base Builder (Base Builder mode only)

	Base Builder's builders move the map's blocks into a base while the zombies wait behind
	the barrier; then the zombies are let out and try to get in. CZ bots don't know any of
	that. This plugin does the building and tells Loner-Strike's bot brain what was built;
	the brain plays the rest (holding the base, fighting, the zombies' rush).

	The base (once a map, from the bot navigation mesh, gm_botnav):
	  - grows pockets of the mesh from many starting areas, each time taking in the next area
	    that leaves the fewest ways out (rooms, corridor ends, dead ends), never on the zombies'
	    side of the barrier, never the spawn itself (its way out stays open) and never a huge
	    open area
	  - each way out is an opening: where two areas meet, trimmed to the walls either side.
	    One a block can't close (a drop from above, a ledge, too wide) is an opening to hold.
	  - small and thick, as good players build: room for the builders who share it and no
	    more, little wall to close (about a dozen blocks); scores each pocket (openings, how
	    wide, how far from the builders' spawn and from the zombies) and keeps the three best;
	    each round takes one of them, the best most often
	  - a saved base (gm_botbuild_bases.inc: someone built it and saved it, say /bases) comes before
	    everything here: the bots rebuild that, block by block
	  - Base spots (the map's hints file, maps/<map>.lsh: "base x y z" lines, placed in the app's
	    Nav fixer or Map editor) replace all that: a pocket grown round each marked place, rounds
	    going from one to another. A spot no base can be built at is left out, the log says which
	    and why; none left (or no file, or bot_ls_hints 0): the bots pick, as above
	  - a Base spot with a size ("base x y z w=192 l=192 yaw=90"), or one out in the open where no
	    pocket closes, is a plot: four walls of blocks round a box on the ground, the door in the
	    side it faces (the side nearest the builders' spawn without a yaw). Blocks only lie along
	    x and y, so it faces the nearest quarter turn. The mesh doesn't know about walls standing
	    in the middle of an area: this plugin walks the bots round them and in by the door

	Building (each human bot, while the build time lasts):
	  - one opening keeps a door a player wide in its middle: Base Builder puts every builder
	    back at the spawn when the prep time starts, so the way back in must stay open; the
	    other openings get walled up to a jump's height or the ceiling, each block next to
	    what's there (from the wall's ends and the door's frame), so a wall closes up rather
	    than spreading; blocks left once every wall is up make an inner layer behind the
	    opening the zombies reach first
	  - each base has a sealer, its best builder: it stays at the walls, takes the blocks the
	    others fetch from them at the base and puts them in; the others fetch (a worker the
	    opening that needs most, a helper the one a teammate is working on), the free block
	    that's quickest to fetch and carry there - only one with a place left along that wall
	    (the door, what's up and what teammates are bringing kept out of it; a short gap
	    between wall that's up takes a thin block stood in front of it) - walks to it (gm_botnav), takes it when it
	    sees any face of it from close by, and carries it in front of it into the base
	    (through the door when it's outside) - held the way Base Builder holds a block someone
	    is moving (its own, see-through, not solid). Every block a bot puts in is its own, as
	    Base Builder keeps a moved block its mover's: nobody else moves it (no stealing)
	  - at the opening the block is turned first when that lies it much longer along the wall
	    (Base Builder's rotate key: only blocks the map's set-up gives turned twins), put in
	    the lowest place along the wall, a little off for the sloppy ones, and let go of where
	    it is when nobody stands there - never in the door's gap (one dropped there goes
	    back where it came from)
	  - laid as a wall is laid: course on course, each block on a level bed (not bridged over a dip,
	    which leaves a hole under it; over a shallow one only when nothing else fits, never a deep one),
	    flush with the tops beside it, not far over the wall's top line, past an opening's end only where
	    it's buried in the map's own wall. How fussy is the builder's (gm_people's skill and style: the
	    good and the careful build clean, newbies a little rougher, nobody a heap)
	  - nobody shut in or out (gm_botbuild_safe.inc): a way out of the base that's the only way to
	    somewhere (gates) stays one a player walks through while anyone's out there; a block is let go
	    of only where nobody near it is shut in and the door still lets a player through; a builder
	    that gets nowhere has the block in its way taken up again (its own or its teammate's, or its
	    owner's), is sent round by the door, and in the end back to the spawn; blocks that don't go in
	    a wall are set down out of the way or go back where they came from - none lies about a base
	  - fewer wasted trips: a block that can't be carried in is tried another way, put in from
	    close by, or left where it is still its own to come back for; one for a wall that
	    filled meanwhile goes to the nearest that didn't
	  - the walls are checked (the sealing pass): a crouching player's box pushed through each
	    opening, floor to a jump's height; where it gets through, the wall is short whatever
	    was planned, and near the end the gaps come first. Base Builder locks every block when
	    the prep time starts, so this is the build's end, not the prep
	  - a big team (gm_botbuild_split human bots or more) builds two bases, half each; with a cap on
	    builders a base (gm_botbuild_per_base) as many bases as that takes, each well away from the
	    rest, as many as the map has places for (the bots left over join the nearest)
	  - a base whose hard door never goes (the map's shape at its door) is left for others, remembered
	    for the map with what the balance learned
	  - workers mean to place 5-8 blocks, helpers 3-5, the lazy 0-2 and then hang about in the
	    base - but workers and most helpers keep on while a wall of theirs is short; never
	    more than Base Builder's own limit a player (bb_move_max_block); carrying stops a
	    moment before the build time ends (a block going into the wall goes in)
	  - the log says what came of it at prep and at the release: trips, blocks put in, what
	    was lost and why, each base's walls shut or not and whether its door is open

	Getting in (prep time: Base Builder puts every builder back at the spawn, and nothing moves any more):
	  - each builder walks back into its base through the way in left for it (the door's gap, or over a
	    hard door one at a time); one that came in after the build gets a base the way the build gives one
	    (the fewest builders, or the nearest at the cap) and walks into it
	  - in, it waits there for the fight, as people do: where it stands once it's off the way in (else a spot
	    it walks to straight and gm_botnav's way to stays inside, clear of the others), held still - not a spot
	    the brain only reaches round by the outside, which walked builders back out over a hard door. Routes
	    cross a base's floor freely once on it (botnav_wall 2), so a way from one spot inside to another
	    doesn't go out round the walls
	  - builders are solid to each other, as people are: they take the way in one at a time and stand clear of
	    where it comes down and of each other
	  - one that's out again (led out, knocked out, never sent) walks back in, as often as it takes
	  - a builder still out at the prep's last seconds stays out (nobody is put in; every one in the log with
	    where it was and how its way in went)

	Then (prep time and the fight, the brain's part):
	  - every built block (anyone's) is told to the brain as a wall (ls_mode wall): paths
	    don't go through a walled-up opening, and go through a gap where one is left - the
	    builders stay in, the zombies come at the door and the gaps
	  - the door can't be closed (nothing moves after the build time), so it's a defended
	    entrance: each base's best builders hold it from just inside the gap, pinned (the
	    brain's exact defend: no going out after the zombies; the newbies and lazy hold it
	    looser), walked back to after the prep's move to the spawn and whenever pushed off it;
	    the medic stays in the middle, the rest defend spots behind the other openings
	  - a breach (zombies inside the base): the builders (not the door's) fall back away from
	    them, the nearest with a frost grenade freezes the hole (ls_bot throw, urgent); zombies
	    piling into the door are frozen by a holder who has one; clear again, back to the spots
	  - each builder takes a class for its job (Base Builder's classes, bb_bot_class), uses
	    its power when it makes sense ("moc") and shops when the fight starts and now and then
	    after (bb_bot_buy, its own nuggets, no reserve kept: once it can afford it, as people
	    do): a frost grenade first, kept for a breach; zombies shop for health.
	    (This Base Builder's blocks don't break, so there's nothing for anyone to repair)
	  - each zombie bot goes for an opening: mostly the weakest (a gap, the door, a low wall),
	    some the nearest, and packs up at it; at a wall it can't get through it hacks at it
	    and jumps now and then. Where there's a way in it walks to just inside it, and once
	    through (or in a base any other way) goes after the builders there, the nearest mostly
	    (the brain's hunt). Zombies carry the brain's zombie role (ls_mode role zombie)
	  - crawling in (anyone's base, a person's most of all): the mesh knows nothing of what's built
	    out of blocks, so the ground round the humans is felt out with a crouching player's box
	    (a few steps a tick, from a human outwards): that finds the low tunnel, its turns and its
	    mouth, and the way along it from anywhere near. A zombie bot whose way in is one (or who
	    gets no nearer otherwise) is walked along it, ducked as long as it's low, one behind the
	    other at the mouth; one that gets nowhere backs out and leaves it a while. As on a pub, some
	    keep at it: the aggressive and stubborn (gm_people: tilty, rushers who aren't chill) have
	    another go after backing out (three times stuck in a life and they leave it too) and go back
	    down the same tunnel nearly every life, others now and then, the chill never; two at a time
	    at most, the rest hang about a little way off for their turn
	  - a builder killed comes back a zombie (Base Builder) and plays as one

	Needs: gm_botnav and a navigation mesh for the map (without one nothing happens), Base
	Builder (TURBO), and Loner-Strike's game DLL for the brain's part (ls_mode_ver 5 for walls;
	a pinned door and a frost thrown mid-fight need the DLL that has them - an older one plays
	them looser).

	Cvars: gm_botbuild 1 (on), gm_botbuild_split 6 (this many human bots or more: two bases),
	gm_botbuild_per_base 0 (N: at most N bot builders a base, more and smaller bases; 0: split decides),
	gm_botbuild_crawl 1 (zombie bots crawl in to the people building: 0 never, 2 to bots' bases too),
	gm_botbuild_debug 0 (1: what each bot does, in the server log)
	Server command: gm_botbuild_info - the bases and each bot's job
*/

#include <amxmodx>
#include <fakemeta>
#include <hamsandwich>
#include <ls_lang>
#include <ls_cmd>
#include <ls_plans>

#pragma dynamic 16384

#define PLUGIN  "GM Bot Build"
#define VERSION "1.0"
#define AUTHOR  "Loner-Strike"

// Base Builder's teams
#define USER_ZOMBIE 1
#define USER_HUMAN  2

#define MAX_AREAS  6144
#define MAX_ADJ    65536
#define MAX_BLK    400
#define MAX_CAND   11                                  // (Base spots: up to SBK, 8; then two saved bases; the last, a person's base the bots help with)
#define HELPK      10
#define MAX_AUTO   8                                   // (the bots' own picks: up to SBK. More than the camps use - the supply count comes after the search, and inferno's five best were mostly places with no blocks near: one camp)
#define MAX_SPOT   16
#define SPOT_TRIES 4
#define POCKET_GOOD 12.0
#define PLOT_SIZE  192.0                               // a plot's sides when the spot doesn't say
// (a plot's walls along x run this much past each corner where they meet one of its walls along y. Each wall
// stands outside its own line, so the square where two meet outside the corner was neither's: zombies crouched
// in through it - aztec's plots, 0.65 builders a round knifed there before any breach, then the breaches)
// (the balance's reach toward the zombies: the bots' damage on bot zombies down to this, then the hard doors' tries up to
// this. Inferno's builders, staying in and out of reach since 2.0.1, won 78% of 40 rounds at 0.6 and 45, the old ends)
#define BAL_DMG_LO 0.45
// (bb_bot_damage as the host set it when the map started: over 1, the bot builders' extra damage on bot zombies is on and the
// balance tunes it; 1 - the default - it's off: bots hit as hard as anyone and the balance only has the zombies' tries)
new bool:g_DmgOn
#define BAL_TRY_HI 65
#define PLOT_OFF   30.0                               // (in the fight a builder in a plot holds this far off its walls)
#define PLOT_CORNER 40.0                               // (what blocks are left beside it there are under a player wide)
#define PLOT_TOP   g_WallTop                           // (its walls: higher than anyone jumps)
#define WALL_TOP   g_WallTop                           // (a wall: higher than anyone gets over, a crouched jump is 63; more is
                                                       // blocks that a small-block map doesn't have time for)
#define MAX_REG    28
#define MAX_OPEN   10                                  // a pocket's openings (6 at most) and inner layers
#define POCKET_OPEN 8
#define MAX_LAYERS 2                                   // a base's inner layers (second walls behind the first: the door's, and
                                                       // where the zombies come first - a second layer only where it helps)
#define CELLS      40
#define CELL       16.0
#define DOOR_W     52.0
#define MAX_ACT    6                                   // bases at once (two with gm_botbuild_split; more with gm_botbuild_per_base)
#define SEED_MAX   320
#define SEEDS_PER_TICK 8

#define TICK       0.2
#define TASK_TICK  48720
#define TASK_PLAN  48721
#define TASK_SHOP  48800
#define TASK_CHECK 48722
#define TASK_WATCH 48723
#define TASK_BUILD 48726

// what became of the blocks fetched this round (gm_botbuild_info, the log at prep)
enum { ST_TRIP, ST_TAKEN, ST_PLACED, ST_HANDED, ST_REACH, ST_WAY, ST_FULL, ST_BLOCKED, ST_STOLEN, ST_LATE,
	// (the shape and safety lines: blocks on a level bed, over a dip, stood in front of a gap, buried past a wall's end;
	// ways kept open for someone out past them, blocks not let go of where they'd shut someone in or the door,
	// builders stuck, freed by moving a block, sent round, put back at the spawn; blocks taken home not to lie about)
	ST_LEVEL, ST_BRIDGE, ST_FRONT, ST_BURIED, ST_HELD, ST_TRAP, ST_DOORSHUT, ST_STUCK, ST_FREED, ST_ROUND, ST_RESPAWN, ST_HOME, ST_COUNT }
new g_Stat[ST_COUNT]

// what a builder bot is doing (T_WAIT: the base's sealer at the wall, a teammate's block on its way)
enum { T_NONE, T_FETCH, T_CARRY, T_PLACE, T_LOITER, T_WAIT }
enum { L_ENOUGH, L_END, L_MAX, L_NOWALL, L_NOPLACE, L_FAR, L_OTHER, L_COUNT }
new g_Loiter[L_COUNT]
// what kind of builder (per bot, for the map)
enum { S_WORKER, S_HELPER, S_LAZY }
// a block
enum { B_FREE, B_TAKEN, B_PLACED, B_BAD }

native bb_build()
native bb_prep()
native bb_game()
native bb_get_nugget(id)
// (Loner-Strike's Base Builder: bots pick a class and shop without the menus)
native bb_bot_class(id, class, level = 1)
// (...and the classes the bot has bought, as a player buys them over time: bb_bot_unlock)
native bb_bot_unlock(id, class)
// gm_people (optional): who the bot is - how good, and a regular or a drifter
native people_get(id, const key[])
native bb_bot_buy(id, item)
native bb_bot_team(id, mate)                            // (Loner-Strike's Base Builder: two bots team up; 0 leaves)

native botnav_has_mesh()
native botnav_path_to(id, Float:target[3], flags = 0)
native botnav_stop(id)
native botnav_hold(id, duck)
native botnav_status(id)
native botnav_area_count()
native botnav_area(index, Float:center[3])
native botnav_area_at(Float:pos[3])
native botnav_flood(slot, Float:origin[3], ladders = 0, Float:farther = 0.0)
native botnav_farthest(slot, Float:out[3])
native botnav_no_jump(id, Float:secs)
native Float:botnav_flood_dist(slot, area)
native botnav_area_box(index, Float:lo[3], Float:hi[3])
native botnav_area_link(index, n)
native botnav_wall(area, on)
native botnav_route(Float:from[3], Float:to[3], Float:out[], maxpts, ladders = 0)
native Float:botnav_jump_plan(id, Float:goal[3], Float:land[3], Float:takeoff[3])

#define BN_IDLE    0
#define BN_MOVING  2
#define BN_ARRIVED 3
#define BN_FAILED  4
#define BN_HOLD    5

new g_pOn, g_pDebug, g_pBuildTime, g_pSplit, g_pCrawl, g_pAdapt, g_pCorners, g_pWalls, g_pPerBase, g_pLayered
new bool:g_Brain, bool:g_Walls, bool:g_Shop

// ---- the mesh, as this plugin uses it --------------------------------------------------------
new g_AN
new Float:g_X0[MAX_AREAS], Float:g_Y0[MAX_AREAS], Float:g_X1[MAX_AREAS], Float:g_Y1[MAX_AREAS], Float:g_Z[MAX_AREAS]
new g_AdjFirst[MAX_AREAS + 1], g_Adj[MAX_ADJ], g_Deg[MAX_AREAS]
new Float:g_DH[MAX_AREAS], Float:g_DZ[MAX_AREAS]     // walking distance from the builders' / zombies' spawn
new bool:g_ZSide[MAX_AREAS]
new Float:g_LastBlocks, Float:g_CandBlocks[MAX_CAND]           // the blocks a base needs, about
new g_WallWhy[4], g_WallAt
new Float:g_CsX[512], Float:g_CsY[512], Float:g_CsZ[512], g_CsN   // (room corners tried)
new g_CornerWhy[5]                                     // (the debug log: room corners looked at, and why not)
new bool:g_Trig[MAX_AREAS], bool:g_Lift[MAX_AREAS]                            // in a teleport or a push (a lift, a minigame's way in): no place for a base
new g_Mark[MAX_AREAS], g_Stamp
new g_InBase[MAX_AREAS]                                // bit k: in candidate base k
new Float:g_OpClr[MAX_ACT][MAX_OPEN]                    // op_clear: the room out in front of an opening (-1: not looked yet)
new bool:g_WallMe[MAX_AREAS]                           // walled this round by a builder that ran into a block on it (detour_wall)

// ---- the base candidates (once a map) --------------------------------------------------------
new g_Plan                                             // 0 not yet, 1 working, 2 done, -1 no mesh / nothing found
new g_SeedAt, g_SeedStep
new g_SupAt, g_CandSupply[MAX_CAND], g_TripA[512], g_TripAt, Float:g_TripR[512], Float:g_TripH[512]   // (the blocks within SUPPLY_WALK of each place; each block's area)
#define SUPPLY_WALK 700.0
new Float:g_OutUntil[33]                                  // (step_aside: sent out of a block's place, till then)
new g_AdRounds, g_AdSig, g_AdRecent, g_AdSeen, Float:g_AdRate = 0.5, Float:g_AdGain = 1.0, g_AdSide, Float:g_AdExt = 0.5                                  // (adapt's memory: rounds this map has had, its files' signature)
new g_Mate[33], bool:g_NoTeam                           // (each bot builder's Base Builder teammate)
new Float:g_WallTop = 112.0, g_pTop, g_pInstant          // (gm_botbuild_wall_top; gm_botbuild_test_instant: bench only)
new bool:g_MeshPre, g_MeshStep, g_MeshAt, g_MeshOn, g_WallG, bool:g_WallOn                 // (the search's steps: the mesh's, the map walls' grid point)
new Float:g_TripP[512][3], g_TripN, bool:g_TripOk       // (the blocks' middles, read once a search)
new g_CandN
new Float:g_CandScore[MAX_CAND]
new g_RegN[MAX_CAND], g_Reg[MAX_CAND][MAX_REG]
new Float:g_Center[MAX_CAND][3]
new g_OpN[MAX_CAND]
new g_OpAxis[MAX_CAND][MAX_OPEN]                       // 0: the wall runs along x (the opening is at y = line), 1: along y
new Float:g_OpLine[MAX_CAND][MAX_OPEN], Float:g_OpA0[MAX_CAND][MAX_OPEN], Float:g_OpA1[MAX_CAND][MAX_OPEN]
new Float:g_OpZ[MAX_CAND][MAX_OPEN], Float:g_OpTop[MAX_CAND][MAX_OPEN]
new g_OpIn[MAX_CAND][MAX_OPEN]                         // +1 / -1: the inside is that way across the line
new bool:g_OpWall[MAX_CAND][MAX_OPEN]                  // a block can close it
new g_OpN0[MAX_CAND]                                   // its own openings (an inner layer comes after)
new bool:g_OpInner[MAX_CAND][MAX_OPEN]                 // a second layer right behind an opening's wall
new Float:g_OpOutD[MAX_CAND][MAX_OPEN]                 // the builders' walk from spawn to just outside it

// the map's Base spots (maps/<map>.lsh): the places marked for bases
new g_SpotN, g_SpotAt
new g_SpotNo[MAX_SPOT]                                 // its number (the file's first "base" line is 1)
new Float:g_Spot[MAX_SPOT][3], g_SpotArea[MAX_SPOT]
new bool:g_Replan
new bool:g_Marked                                      // the candidates are Base spots
new g_CandSpot[MAX_CAND], g_LastSpot = -1, g_LastAuto = -1
new bool:g_CandBad[MAX_CAND], bool:g_Reached[MAX_ACT]    // no builder got there in a whole build time
new Float:g_SpotW[MAX_SPOT], Float:g_SpotL[MAX_SPOT], g_SpotDir[MAX_SPOT]   // its size (0.0: none set), the quarter turn it faces (-1 none)
new bool:g_Plot[MAX_CAND], Float:g_PlotLo[MAX_CAND][2], Float:g_PlotHi[MAX_CAND][2]
new Float:g_HSpawn[3]
new Float:g_Goal[33][3], Float:g_Step[33][3]           // a builder on its way (a plot's: the next point of the way round)
new bool:g_WalkIn[33]                                  // prep: being walked into its plot
new Float:g_ZOut[33][3], Float:g_ZIn[33][3], bool:g_ZPlot[33], g_ZSlot[33], Float:g_ZStep[33]
new bool:g_ZWay[33], bool:g_ZChase[33], Float:g_ZLook[33]  // a zombie's opening has a way in; after the builders now; next look

// a pocket being grown (planning)
new g_TmpN, g_Tmp[MAX_REG]

// ---- this round ------------------------------------------------------------------------------
// (one base, or two for a big team: each slot its candidate base and its own builders; g_S is
// the slot being worked on - a bot's own while it builds)
new g_ActN, g_Act[MAX_ACT] = { -1, ... }, g_S
new Float:g_H[MAX_ACT][MAX_OPEN][CELLS]                // built height over the floor (-1: the door)
new g_Cells[MAX_ACT][MAX_OPEN]
new g_DoorOp[MAX_ACT] = { -1, ... }
new g_Workers[MAX_ACT][MAX_OPEN]
new Float:g_OutC[MAX_ACT][MAX_OPEN][CELLS]             // (each cell's)
new Float:g_OutD[MAX_ACT][MAX_OPEN]                    // how far out from its line an opening's wall stands
new g_DoorBots[MAX_ACT]                                // builders told to hold the door this round
new g_Sealer[MAX_ACT]                                  // the builder who stays at the walls and places (the others fetch)
new g_InnerOf[MAX_ACT][MAX_OPEN]                       // an opening's inner layer (-1 none)
new bool:g_Sealed[MAX_ACT][MAX_OPEN]                   // the last check found no way through (the door aside)
new Float:g_BreachAt[MAX_ACT][3], Float:g_BreachUntil[MAX_ACT], Float:g_FrostAt[MAX_ACT]
new bool:g_Breached[MAX_ACT]                          // (the debug log: a zombie got in this round)
new Float:g_BuildEnd, Float:g_BuildAt
new g_Left, Float:g_LeftAt                             // (the log) builders alive, last counted
new g_NearN, g_NearOf, Float:g_NearAt                  // (the log) build and prep: looks at a human bot, how many by the barrier
new Float:g_BarLo[3], Float:g_BarHi[3], bool:g_Bar
new Float:g_Wait[33][3], bool:g_Waiting[33]           // no base to build: where it waits instead
new bool:g_Building

new g_BN
new g_BEnt[MAX_BLK], g_BState[MAX_BLK], g_BBy[MAX_BLK], g_BTried[MAX_BLK]   // (g_BTried: fetches of it that came to nothing this round)
new Float:g_BSize[MAX_BLK][3], Float:g_BOff[MAX_BLK][3], Float:g_BHome[MAX_BLK][3], Float:g_BFetch[MAX_BLK][3]
new Float:g_BAt[MAX_BLK][3], bool:g_BMoved[MAX_BLK]          // (debug log: where a block was put, and whether it's been said it moved)
new Float:g_BFar[MAX_ACT][MAX_BLK]                      // Base spots: the walk from each base to it (-1.0: none)
new g_BTurns[MAX_BLK], Float:g_BTurn[MAX_BLK][4][3]   // its shapes, turned 0-3 times
new Float:g_BHidUntil[MAX_BLK]                         // (seen from nowhere a builder can stand - in a heap - till then: others first)
new g_BSpot[MAX_BLK], g_SpotNext                       // (where to stand to take it: 0 not worked out yet, 1 found, -1 none; the next to work out)
new g_NoWay[33], g_BuildT0                                        // (fetches in a row with no way at all from where it stands)

// ---- the ways in to the humans, crawled too (fields of points 12 units apart) ----------------
#define FIELDS     3
#define PTS        4096                                // points a field
#define STEP       12.0
#define GROW       40                                  // points looked round from a tick (all fields together)
#define HASH       8192
#define CRAWL_TICK 0.05
#define TASK_CRAWL 48724
#define MAX_RISE   52.0
enum { F_NONE, F_GROWING, F_READY }
new g_FState[FIELDS], g_FN[FIELDS], g_FAt[FIELDS], Float:g_FOrg[FIELDS][3], Float:g_FNext[FIELDS], Float:g_FUsed[FIELDS]
new Float:g_FX[FIELDS][PTS], Float:g_FY[FIELDS][PTS], Float:g_FZ[FIELDS][PTS]
new g_FIx[FIELDS][PTS], g_FIy[FIELDS][PTS]
new g_FTo[FIELDS][PTS][4]                              // the points next to it (-1 none)
new g_FCan[FIELDS][PTS]                                // bits 0-3: it can be walked to that one; 4-7: by a jump; 8: crouched only
new g_FDist[FIELDS][PTS]                               // steps to the nearest human (-1: no way)
new g_FHash[FIELDS][HASH], g_FChain[FIELDS][PTS]
new g_FQueue[PTS]
// jumps across a gap in a field: off the edge of a block or a ledge, over a gap or a drop, onto the humans' side - the
// zombie's run at it, its jump and the duck in the air as a player makes it. Each one's flight is checked over the
// blocks as they stand (gap_fly) before it goes in (a gap between towers of crates, a platform off a ledge: nothing the
// map's mesh knows - people build them). From: the takeoff's point, to: the landing's; dir: from the landing outward
#define FJUMPS     64
#define GAP_CELLS  16                                  // (192 units: a zombie's running jump, with a little more)
new g_FJN[FIELDS], g_FJFrom[FIELDS][FJUMPS], g_FJTo[FIELDS][FJUMPS], g_FJLen[FIELDS][FJUMPS], g_FJDir[FIELDS][FJUMPS]
new g_FJNextIn[FIELDS][FJUMPS], g_FJBad[FIELDS][FJUMPS], Float:g_FJSpd[FIELDS][FJUMPS]
new g_FJOf[FIELDS][PTS], g_FJIn[FIELDS][PTS]           // (a point's jump off it, the first jump landing on it: -1 none)
new g_NextJ = -1                                       // (field_next: the step it picked is that jump, -1 a walk)
new g_CGap[33] = { -1, ... }, Float:g_CGapFrom[33][3], Float:g_CGapTo[33][3], Float:g_CGapAt[33], bool:g_CGapBack[33], g_CGapF[33], Float:g_CGapSpd[33]
// each zombie on its way in
new Float:g_CYield[33], Float:g_CYieldTo[33][3], Float:g_CBehindAt[33]
new Float:g_HopAt[33][3], Float:g_HopSince[33], Float:g_HopLo[33], Float:g_HopHi[33], Float:g_NoHop[33]
new g_CF[33] = { -1, ... }, g_CN[33], bool:g_COn[33], bool:g_CDuck[33], bool:g_CJump[33], bool:g_CWait[33], bool:g_CBack[33]
new Float:g_CTo[33][3], g_CBest[33], Float:g_CBestAt[33], Float:g_CUntil[33], Float:g_COff[33], Float:g_CBackUntil[33]
// (wedged on a block's corner on its way: a moment's step aside, as people slide off a corner)
new Float:g_CSlowAt[33], Float:g_CSideUntil[33], Float:g_CSide[33]
// a tunnel a zombie has been down, kept over its lives this round: the stubborn ones go back down it
new bool:g_TunHas[33], Float:g_TunAt[33][3], g_TunGo[33], Float:g_TunNext[33], g_TunBacks[33], g_Grit[33] = { -1, ... }
enum { TG_NONE, TG_GOING, TG_WAIT }

// ---- out of the zombies' side ----------------------------------------------------------------
// (a mesh learned with the barrier shut has no way through it: the brain finds no path to the
// builders and the zombies hang about their own side all round. The places it's only a few steps
// from one mesh to the other, looked for once the barrier's gone)
#define CROSSINGS  4
#define TASK_CROSS 48725
new g_XWalk[33] = { -1, ... }
new g_XState, g_XArea, g_XN                            // 0 not yet, 1 looking, 2 done
new Float:g_XGap[CROSSINGS], Float:g_XA[CROSSINGS][3], Float:g_XB[CROSSINGS][3]

// ---- each bot --------------------------------------------------------------------------------
new g_Style[33], g_Quota[33], g_Task[33], g_TBlk[33], g_TOp[33], g_TLeg[33]
new Float:g_TUntil[33], Float:g_TAt[33], Float:g_NextJob[33], Float:g_Jit[33]
new Float:g_TWork[33][3], Float:g_TDoor[33][3]
new Float:g_PFrom[33][3], Float:g_PTo[33][3]
new Float:g_PBase[33], bool:g_PFront[33], bool:g_PBridge[33]               // (the wall's height it was put on, for the debug log)
new Float:g_PlanS[33], Float:g_PlanA[33]               // where along its opening the block it's bringing goes, and how long it is
new g_Bought[33]                                       // shop items bought this round (bits)
new Float:g_PlanTop[33], bool:g_Here                  // how high the wall will be there; find_slot for a block that's there
new bool:g_SlotFront                                   // find_slot's last place is in front of the wall (a gap shorter than the block)
new bool:g_SlotBridge                                  // ...or over a dip in the wall (no level bed for it anywhere)
new Float:g_Bed[33], Float:g_Neat[33]                  // how level a bed it wants under a block (units), how much it cares for tidy tops (0-1)
new Float:g_GapAt
new g_ZTarget[33], Float:g_ZUntil[33], bool:g_ZBash[33], Float:g_ZAt[33][3]
new Float:g_ZJmpUntil[33]                              // (on gm_botnav's route over a jump link till then: 0 none)
new bool:g_Told[33]
new g_BotBase[33]                                      // its base's slot this round
new bool:g_DoorHold[33]                                // one of its base's door holders
new g_Class[33] = { -1, ... }, bool:g_ClassDoor[33]    // the class it picked, and for which job
new g_Retry[33], g_Placed[33]                          // ways tried with the block it carries; blocks it put in this round
new bool:g_FellBack[33]
new Float:g_Post[33][3]                                // where it holds (prep and the fight)
new Float:g_NextPower[33], Float:g_ReleaseAt, Float:g_PrepAt, g_LastResort, bool:g_PutIn[33]
new bool:g_WasIn[33], Float:g_ReWalk[33], g_OutAgain   // prep: got in once; when it's next sent in; how often one was out again
new Float:g_JoinAt[33]                                 // when it came on the server (the log's last resort line)
new g_ThinkOf                                          // (debug: whose think it is - 0 between them)
new bool:g_ZInLogged[33]                               // (correctness log: a zombie's way into a base said once)
#define TASK_ESCNOTE 7700
new Float:g_StepOutDir[33][2], Float:g_StepOutUntil[33]    // (step_aside: out from under a block going in, by its keys)
#define TASK_RELINK 48799
new Float:g_HdEarlyAt[MAX_ACT]                          // (a door's way worked out early: when next tried)
new Float:g_StraightOff[33]                             // (straight_in given up a moment: pressed to something)
new Float:g_LastVel[33][2]                              // (correctness log: a builder's speed its last command)
new bool:g_Overrun[MAX_ACT], Float:g_EscAt[33], Float:g_EscFrom[33][3]   // (a fort overrun; a builder's escape from it: when, from where)
new Float:g_PushTo[33][3], Float:g_PushUntil[33]        // straight in through a plain door from right in front (straight_in)
new g_RsWhy[4]                                         // (room_spot's tries left out: no room, not straight, not in, its route out)

#include <gm_botbuild_bases>
#include <gm_botbuild_tower>
#include <gm_botbuild_safe>
#include <gm_botescape>

public plugin_init()
{
	register_plugin(PLUGIN, VERSION, AUTHOR)
	g_pOn = register_cvar("gm_botbuild", "1")
	g_pDebug = register_cvar("gm_botbuild_debug", "0")
	register_cvar("gm_botbuild_test_away", "0")
	register_cvar("gm_botbuild_test_giveup", "0")
	register_cvar("gm_botbuild_test_base", "-1")
	// (1: the bots' fight evens itself out over a map's rounds, with bb_bot_damage)
	g_pAdapt = register_cvar("gm_botbuild_adapt", "1")
	// (1: bases in a room's corner too - off: on the maps tried they leaked at the ground and lost more)
	g_pCorners = register_cvar("gm_botbuild_corners", "0")
	// (1: bases with their back to one of the map's walls too)
	g_pWalls = register_cvar("gm_botbuild_walls", "1")
	g_pTop = register_cvar("gm_botbuild_wall_top", "112")
	g_pInstant = register_cvar("gm_botbuild_test_instant", "0")
	// (this many human bots or more build two bases)
	g_pSplit = register_cvar("gm_botbuild_split", "6")
	// (0: as above; N: at most N bot builders a base - more, smaller bases, as many as the map has places
	// for well apart; the bots left over join the nearest)
	g_pPerBase = register_cvar("gm_botbuild_per_base", "0")
	// (how often of 100 a base is built layered: a second wall behind every walled opening, not only the door's and the
	// one the zombies reach first - as people double up a base when there are blocks to spare. Plots keep one layer:
	// their floor is a player's room for each builder and no more. On the Rules page: 35 Sometimes, 0 Never, 100 Always)
	g_pLayered = register_cvar("gm_botbuild_layered", "35")
	// (1: only people's bases - a bots' base is made for the mesh, and they'd hold few of them)
	g_pCrawl = register_cvar("gm_botbuild_crawl", "1")
	register_forward(FM_PlayerPostThink, "fw_postthink", 1)
	register_event("DeathMsg", "ev_death", "a")
	register_forward(FM_CmdStart, "fw_cmdstart")
	register_forward(FM_CmdStart, "fw_cmdstart_last", 1)
	register_forward(FM_SetOrigin, "fw_setorigin_dbg")
	register_event("HLTV", "ev_newround", "a", "1=0", "2=0")
	register_srvcmd("gm_botbuild_info", "cmd_info")
	sb_init()
	for (new id = 1; id <= 32; id++)
		g_Style[id] = -1
}

public plugin_natives()
{
	set_native_filter("native_filter")
}

public native_filter(const name[], index, trap)
{
	if (!trap && equal(name, "bb_bot_team"))
	{
		g_NoTeam = true
		return PLUGIN_HANDLED
	}
	return (!trap && (equal(name, "people_", 7) || sb_native(name))) ? PLUGIN_HANDLED : PLUGIN_CONTINUE
}

public plugin_precache()
{
	precache_sound("items/gunpickup2.wav")
	precache_sound("items/ammopickup2.wav")
}

// Base Builder's own plugin is running (not left out of the map's plugins, not failed to load - a plugin it
// needs missing - and not paused): its natives (bb_game, bb_build ...) only answer then; a call into it
// otherwise is a run time error ("Called dynanative into a paused plugin") at every call
bool:bb_running()
{
	new id = is_plugin_loaded("basebuilder.amxx", true)
	if (id < 0)
		return false
	new status[16]
	get_plugin(id, .status = status, .len5 = charsmax(status))
	return equal(status, "running") || equal(status, "debug")
}

// Base Builder not running: the bot builders stay off this map (said once; this plugin pauses itself)
bool:bb_stop_if_gone()
{
	if (bb_running())
		return false
	log_amx("[botbuild] basebuilder.amxx isn't running on this map: the bot builders are off until the next map")
	pause("a")
	return true
}

public plugin_cfg()
{
	if (bb_stop_if_gone())
		return
	g_pBuildTime = get_cvar_pointer("bb_build_time")
	round_time_hooks()
	g_Brain = cvar_exists("ls_mode_ver") != 0
	g_Walls = g_Brain && get_cvar_num("ls_mode_ver") >= 5
	// (classes and the shop need Loner-Strike's Base Builder, with bb_bot_class / bb_bot_buy)
	g_Shop = cvar_exists("bb_bot_weapon_min") != 0
	if (g_Brain)
		server_cmd("ls_mode set basebuilder")
	sb_cfg()
	// (gm_botnav reads the mesh in its plugin_cfg: work the base out a moment later)
	g_WallTop = floatclamp(get_pcvar_float(g_pTop), 48.0, 200.0)
	set_task(1.5, "task_plan", TASK_PLAN)
	set_task(TICK, "task_tick", TASK_TICK, _, _, "b")
	set_task(CRAWL_TICK, "task_crawl", TASK_CRAWL, _, _, "b")
	set_task(1.0, "task_moved", 0, _, _, "b")
}

// The round lasts the build, prep and fight phases (bb_build_time + bb_prep_time + bb_game_time) and
// 10 s more: Base Builder never ends the round itself (mp_roundtime and mp_roundover 3 do), so a
// round time shorter than the phases cut the fight short. Kept whenever one of them, or the round
// time itself (a cfg, the saved settings), changes: 90 + 30 + 230 + 10 s = basebuilder.cfg's 6:00.
new g_pRtBuild, g_pRtPrep, g_pRtGame, g_pRtRound
round_time_hooks()
{
	g_pRtBuild = get_cvar_pointer("bb_build_time")
	g_pRtPrep = get_cvar_pointer("bb_prep_time")
	g_pRtGame = get_cvar_pointer("bb_game_time")
	g_pRtRound = get_cvar_pointer("mp_roundtime")
	if (!g_pRtBuild || !g_pRtPrep || !g_pRtGame || !g_pRtRound)
		return
	hook_cvar_change(g_pRtBuild, "round_time_fit")
	hook_cvar_change(g_pRtPrep, "round_time_fit")
	hook_cvar_change(g_pRtGame, "round_time_fit")
	hook_cvar_change(g_pRtRound, "round_time_fit")
	round_time_fit(0, "", "")
}

public round_time_fit(pcvar, const old[], const now[])
{
	if (!g_pRtRound)
		return
	new secs = max(get_pcvar_num(g_pRtBuild), 0) + max(get_pcvar_num(g_pRtPrep), 0) + max(get_pcvar_num(g_pRtGame), 0) + 10
	new Float:mins = float(secs) / 60.0
	// (set only when it differs, so this hook's own change stops here)
	if (floatabs(get_pcvar_float(g_pRtRound) - mins) > 0.01)
		set_pcvar_float(g_pRtRound, mins)
}

public plugin_end()
{
	if (g_Brain)
		server_cmd("ls_mode reset all")
}

public client_putinserver(id)
{
	g_JoinAt[id] = get_gametime()
	g_Style[id] = -1
	g_Grit[id] = -1
	g_Class[id] = -1
	reset_bot(id)
}

public client_disconnected(id)
{
	drop_block(id, false)
	reset_bot(id)
	new mate = g_Mate[id]
	if (mate >= 1 && mate <= 32 && g_Mate[mate] == id)
		g_Mate[mate] = 0
	g_Mate[id] = 0
}

reset_bot(id)
{
	g_Task[id] = T_NONE
	g_TBlk[id] = -1
	g_TOp[id] = -1
	g_NextJob[id] = 0.0
	g_ZTarget[id] = -1
	g_ZUntil[id] = 0.0
	g_ZBash[id] = false
	g_ZChase[id] = false
	g_ZLook[id] = 0.0
	g_Told[id] = false
	g_DoorHold[id] = false
	g_WalkIn[id] = false
	g_Waiting[id] = false
	sb_replay_off(id)
	g_ZPlot[id] = false
	crawl_off(id)
	g_COff[id] = 0.0
	g_TunHas[id] = false
	g_TunGo[id] = TG_NONE
	g_TunBacks[id] = 0
	g_XWalk[id] = -1
	g_NextPower[id] = 0.0
	g_Retry[id] = 0
	g_SkTries[id] = 0
	g_SkNext[id] = 0.0
	g_Placed[id] = 0
	g_NoWay[id] = 0
	g_FellBack[id] = false
	g_Bought[id] = 0
	g_PlanS[id] = g_PlanA[id] = 0.0
}

stock dbg(const fmt[], any:...)
{
	if (!get_pcvar_num(g_pDebug))
		return
	new msg[192]
	vformat(msg, charsmax(msg), fmt, 2)
	log_amx("[botbuild] %s", msg)
}

// ===========================================================================
// Small helpers
// ===========================================================================

Float:dist2d(const Float:a[3], const Float:b[3])
{
	return floatsqroot((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1]))
}

Float:area_size(a)
{
	return (g_X1[a] - g_X0[a]) * (g_Y1[a] - g_Y0[a])
}

bool:human_bot(id)
{
	return is_user_alive(id) && is_user_bot(id) && get_user_team(id) == USER_HUMAN
}

vec_copy(const Float:src[3], Float:dst[3])
{
	dst[0] = src[0]; dst[1] = src[1]; dst[2] = src[2]
}

// where a block's middle is now
block_center(b, Float:c[3])
{
	new Float:o[3]
	pev(g_BEnt[b], pev_origin, o)
	c[0] = o[0] + g_BOff[b][0]; c[1] = o[1] + g_BOff[b][1]; c[2] = o[2] + g_BOff[b][2]
}

// a block's middle put there
set_block_center(b, const Float:c[3])
{
	new Float:o[3]
	o[0] = c[0] - g_BOff[b][0]; o[1] = c[1] - g_BOff[b][1]; o[2] = c[2] - g_BOff[b][2]
	engfunc(EngFunc_SetOrigin, g_BEnt[b], o)
}

// a spot across an opening: "along" its line, "across" from it (+ inside), on its floor
op_point(o, Float:along, Float:across, Float:out[3])
{
	new k = g_Act[g_S]
	if (g_OpAxis[k][o] == 0)
	{
		out[0] = along
		out[1] = g_OpLine[k][o] + g_OpIn[k][o] * across
	}
	else
	{
		out[0] = g_OpLine[k][o] + g_OpIn[k][o] * across
		out[1] = along
	}
	out[2] = g_OpZ[k][o] + 8.0
}

Float:op_mid(o)
{
	return (g_OpA0[g_Act[g_S]][o] + g_OpA1[g_Act[g_S]][o]) * 0.5
}

bool:in_base(id)
{
	if (g_Act[g_S] < 0)
		return false
	new Float:p[3]
	pev(id, pev_origin, p)
	return base_has(g_Act[g_S], p)
}

// In its base (slot g_S) as the prep and the release see it: in it, or kept in it and over its floor (up on a wall's
// or the hard door's sill, or a jump off the floor - keep_in had it in)
bool:inside(id)
{
	if (in_base(id))
		return true
	new k = g_Act[g_S], Float:p[3]
	if (k < 0 || !g_Kept[id])
		return false
	pev(id, pev_origin, p)
	return on_floor(k, p, 40.0)
}

// Whether a spot is inside candidate base k
bool:base_has(k, Float:p[3])
{
	if (sb_is(k))
		return sb_inside(k, p)
	if (g_Plot[k])
		return in_plot(k, p, 0.0)
	new a = botnav_area_at(p)
	return a >= 0 && a < g_AN && (g_InBase[a] & (1 << k))
}

// (correctness log) In base k or right at its inside - on its blocks, against its wall: the floor under it, or a step
// either way, in it
bool:base_near(k, const Float:at[3])
{
	new Float:p[3]
	vec_copy(at, p)
	if (base_has(k, p))
		return true
	if (p[2] > g_Center[k][2] + 20.0 && p[2] < g_Center[k][2] + 260.0)
		p[2] = g_Center[k][2]
	for (new d = 0; d < 5; d++)
	{
		new Float:q[3]
		vec_copy(p, q)
		if (d == 1) q[0] += 32.0
		if (d == 2) q[0] -= 32.0
		if (d == 3) q[1] += 32.0
		if (d == 4) q[1] -= 32.0
		if (base_has(k, q))
			return true
	}
	return false
}

bool:base_in(k, const Float:at[3])
{
	new Float:p[3]
	vec_copy(at, p)
	return base_has(k, p)
}

bool:in_plot(k, const Float:p[3], Float:more)
{
	return p[0] > g_PlotLo[k][0] - more && p[0] < g_PlotHi[k][0] + more && p[1] > g_PlotLo[k][1] - more && p[1] < g_PlotHi[k][1] + more
		&& floatabs(p[2] - g_Center[k][2]) < 120.0
}

// Whether the straight way from a to b crosses plot k (that much bigger)
bool:crosses(k, const Float:a[3], const Float:b[3], Float:more)
{
	new Float:t0 = 0.0, Float:t1 = 1.0
	for (new i = 0; i < 2; i++)
	{
		new Float:d = b[i] - a[i], Float:lo = g_PlotLo[k][i] - more, Float:hi = g_PlotHi[k][i] + more
		if (floatabs(d) < 0.1)
		{
			if (a[i] < lo || a[i] > hi)
				return false
			continue
		}
		new Float:u = (lo - a[i]) / d, Float:v = (hi - a[i]) / d
		t0 = floatmax(t0, floatmin(u, v))
		t1 = floatmin(t1, floatmax(u, v))
	}
	return t0 < t1
}

// The next point of the way from one spot outside plot k to another: that one, or a corner to
// go round first
way_round(k, const Float:from[3], const Float:to[3], Float:out[3])
{
	// (right up against its wall already: only the walls themselves are in the way)
	new Float:more = in_plot(k, from, 24.0) ? -2.0 : 20.0
	vec_copy(to, out)
	if (!crosses(k, from, to, floatmin(more, 20.0)))
		return
	new Float:best = 999999.0, Float:c[3]
	c[2] = to[2]
	for (new i = 0; i < 4; i++)
	{
		c[0] = (i & 1) ? g_PlotHi[k][0] + 72.0 : g_PlotLo[k][0] - 72.0
		c[1] = (i & 2) ? g_PlotHi[k][1] + 72.0 : g_PlotLo[k][1] - 72.0
		new Float:d = dist2d(from, c)
		if (d < 40.0)
			continue
		if (crosses(k, from, c, more))
			d += 2000.0
		d += dist2d(c, to) + (crosses(k, c, to, 20.0) ? 300.0 : 0.0)
		if (d < best)
		{
			best = d
			vec_copy(c, out)
		}
	}
}

// The next point of a builder's way to a spot, in and out of its plot (slot g_S) by the door
way_step(const Float:from[3], const Float:to[3], Float:out[3])
{
	new k = g_Act[g_S], o = g_DoorOp[g_S]
	if (sb_is(k))
	{
		sb_way_step(k, from, to, out)
		return
	}
	vec_copy(to, out)
	if (!g_Plot[k])
	{
		// (a pocket: out in front of the door, then straight in)
		if (o < 0 || base_in(k, from))
			return
		if (sb_shown(k))
		{
			sb_way_spot(g_S, out)
			return
		}
		new Float:mid = door_mid()
		new Float:off = floatabs((g_OpAxis[k][o] == 0 ? from[0] : from[1]) - mid)
		new Float:across = ((g_OpAxis[k][o] == 0 ? from[1] : from[0]) - g_OpLine[k][o]) * g_OpIn[k][o]
		op_point(o, mid, off < 24.0 && across > -100.0 && across < 56.0 ? 64.0 : -72.0, out)
		return
	}
	new bool:fromIn = in_plot(k, from, 0.0), bool:toIn = in_plot(k, to, 0.0)
	if (o < 0 || (fromIn && toIn))
		return
	// (a hard door: to where the way over it starts, round the plot - sb_enter does the rest. There, it waits its turn:
	// the mesh's way to a spot inside went off round the map instead - over a wall top on aztec, out to the far side,
	// and it was still out there at the prep's end)
	if (toIn && sb_shown(k))
	{
		new Float:st[3]
		sb_way_spot(g_S, st)
		if (dist2d(from, st) > 40.0)
			way_round(k, from, st, out)
		else
			vec_copy(st, out)
		return
	}
	new Float:mid = door_mid(), Float:doorIn[3], Float:doorOut[3]
	op_point(o, mid, 36.0, doorIn)
	op_point(o, mid, -88.0, doorOut)
	new axis = g_OpAxis[k][o]
	new Float:off = floatabs((axis == 0 ? from[0] : from[1]) - mid)
	new Float:across = ((axis == 0 ? from[1] : from[0]) - g_OpLine[k][o]) * g_OpIn[k][o]
	if (fromIn)
	{
		if (off < 18.0)
			vec_copy(doorOut, out)
		else
			vec_copy(doorIn, out)
		return
	}
	if (toIn)
	{
		// (in front of it: into the gap first, then on in - the mesh doesn't know the plot's walls, and its way to a
		// spot inside from out in front went in over the walls to one side: on aztec builders went back and forth in
		// front of a plain door till the prep was over)
		if (off < 26.0 && across > -130.0)
		{
			if (across < -8.0)
				op_point(o, mid, 0.0, out)
			else
				vec_copy(doorIn, out)
		}
		else
			way_round(k, from, doorOut, out)
		return
	}
	// (just out of the door: clear of the walls first)
	if (off < 32.0 && across > -64.0 && across < 8.0)
		vec_copy(doorOut, out)
	else
		way_round(k, from, to, out)
}

// A builder's walk to a spot: gm_botnav's, round and into a plot by its door
go_to(id, Float:to[3])
{
	vec_copy(to, g_Goal[id])
	vec_copy(to, g_Step[id])
	if (by_door(g_Act[g_S]) || (g_WalkIn[id] && g_Act[g_S] >= 0))
	{
		new Float:me[3]
		pev(id, pev_origin, me)
		g_WayId = id
		way_step(me, to, g_Step[id])
	}
	botnav_path_to(id, g_Step[id])
}

// How it's going (botnav_status), the next point taken on the way
go_status(id)
{
	new st = botnav_status(id)
	if (!by_door(g_Act[g_S]) && (!g_WalkIn[id] || g_Act[g_S] < 0))
		return st
	new Float:me[3], Float:step[3]
	pev(id, pev_origin, me)
	g_WayId = id
	way_step(me, g_Goal[id], step)
	new bool:last = dist2d(step, g_Goal[id]) < 1.0
	if (dist2d(step, g_Step[id]) > 12.0 || (!last && st == BN_ARRIVED))
	{
		vec_copy(step, g_Step[id])
		botnav_path_to(id, step)
		return BN_MOVING
	}
	return st
}

// anyone alive standing in this box
bool:box_taken(const Float:lo[3], const Float:hi[3])
{
	new Float:pl[3], Float:ph[3]
	for (new p = 1; p <= MaxClients; p++)
	{
		if (!is_user_alive(p))
			continue
		pev(p, pev_absmin, pl)
		pev(p, pev_absmax, ph)
		if (pl[0] < hi[0] && ph[0] > lo[0] && pl[1] < hi[1] && ph[1] > lo[1] && pl[2] < hi[2] && ph[2] > lo[2])
			return true
	}
	return false
}

bool:sees(id, const Float:at[3], ent)
{
	new Float:eye[3], Float:ofs[3]
	pev(id, pev_origin, eye)
	pev(id, pev_view_ofs, ofs)
	eye[2] += ofs[2]
	new tr = create_tr2()
	engfunc(EngFunc_TraceLine, eye, at, IGNORE_MONSTERS, id, tr)
	new Float:f
	get_tr2(tr, TR_flFraction, f)
	new hit = get_tr2(tr, TR_pHit)
	free_tr2(tr)
	return f >= 0.98 || hit == ent
}

// ===========================================================================
// The mesh and the base candidates (once a map, spread over a few ticks)
// ===========================================================================

// The map's blocks nobody's moved, out of the way of what's traced next: Base Builder takes them all
// away when the prep starts, so what they shut isn't shut
new g_Blk[512], g_BlkN, bool:g_BlkOff[512]

blocks_off()
{
	if (!g_BlkN)
	{
		new e = -1
		while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", "func_wall")) > 0 && g_BlkN < sizeof g_Blk)
			if (is_block(e))
				g_Blk[g_BlkN++] = e
	}
	for (new i = 0; i < g_BlkN; i++)
	{
		new e = g_Blk[i]
		if (g_BlkOff[i] || !pev_valid(e) || pev(e, pev_iuser1) || pev(e, pev_iuser3) || pev(e, pev_solid) != SOLID_BSP)
			continue
		g_BlkOff[i] = true
		set_pev(e, pev_solid, SOLID_NOT)
	}
}

// (always in the same breath as blocks_off)
blocks_on()
{
	for (new i = 0; i < g_BlkN; i++)
	{
		if (g_BlkOff[i] && pev_valid(g_Blk[i]))
			set_pev(g_Blk[i], pev_solid, SOLID_BSP)
		g_BlkOff[i] = false
	}
}

// Milliseconds of the server's CPU since t0 (a tickcount()): AMXX's tickcount is clock() through a 32-bit
// sum that wraps every 4295 ms of CPU, so a span across the wrap comes out negative
ms_since(t0)
{
	new ms = tickcount() - t0
	return ms < 0 ? ms + 4295 : ms
}

// (how long the base search takes a tick, in the log: no one tick may hitch the server)
new g_PlanMs, g_PlanN, g_PlanWorst[5], Float:g_PlanWall, Float:g_PlanWallSum, g_PlanOver2, g_PlanOver4
new g_PfSeedWorst, g_PfSeedAt, g_PfSeedReg, g_Pf[6], g_PfW[4], g_PfWall, g_PfWallA, g_PfWallG

public task_plan()
{
	new st = g_Plan != 1 ? 0 : (g_SpotAt < g_SpotN ? 1 : (g_SeedAt < g_AN ? 2 : (g_WallAt < g_AN ? 3 : 4)))
	new Float:w0 = Float:engfunc(EngFunc_Time)
	new t0 = tickcount()
	blocks_off()
	plan_tick()
	blocks_on()
	new ms = ms_since(t0)
	// (and by the clock on the wall: the engine's, to a few hundredths of a ms early in a map)
	new Float:wms = (Float:engfunc(EngFunc_Time) - w0) * 1000.0
	g_PlanWall = floatmax(g_PlanWall, wms)
	g_PlanWallSum += wms
	if (wms > 2.0)
		g_PlanOver2++
	if (wms > 4.0)
		g_PlanOver4++
	g_PlanMs += ms
	g_PlanN++
	g_PlanWorst[st] = max(g_PlanWorst[st], ms)
	if (g_Plan != 1 && g_Plan != 0)
	{
		log_amx("[botbuild] base search: %d ms of the server's in %d ticks, the worst tick %d ms (mesh %d, Base spots %d, pockets %d, map walls %d, end %d); by the clock %.0f ms, the worst %.1f, %d ticks over 2 ms, %d over 4",
			g_PlanMs, g_PlanN, max(max(g_PlanWorst[0], g_PlanWorst[1]), max(max(g_PlanWorst[2], g_PlanWorst[3]), g_PlanWorst[4])),
			g_PlanWorst[0], g_PlanWorst[1], g_PlanWorst[2], g_PlanWorst[3], g_PlanWorst[4], g_PlanWallSum, g_PlanWall, g_PlanOver2, g_PlanOver4)
		dbg("base search: the worst pocket %d ms (area %d, %d areas: grow %d, openings %d, sides %d, score %d); all: grow %d, openings %d, sides %d, score %d ms; the worst map-wall point %d ms (area %d point %d)",
			g_PfSeedWorst, g_PfSeedAt, g_PfSeedReg, g_PfW[0], g_PfW[1], g_PfW[2], g_PfW[3], g_Pf[0], g_Pf[1], g_Pf[2], g_Pf[3], g_PfWall, g_PfWallA, g_PfWallG)
		g_PlanWall = g_PlanWallSum = 0.0
		g_PlanOver2 = g_PlanOver4 = 0
		g_PfWall = 0
		g_PfSeedWorst = 0
		arrayset(g_Pf, 0, sizeof g_Pf)
		g_PlanMs = g_PlanN = 0
		arrayset(g_PlanWorst, 0, sizeof g_PlanWorst)
	}
}

// (a new search: nothing of the last one's carried over)
plan_fresh()
{
	g_SupAt = g_TripAt = 0
	g_WallOn = false
	g_WallG = 0
}

// (no tick of the base search takes much more than this, in ms of the server's time: it runs while people play)
#define PLAN_MS 2


plan_tick()
{
	new t0 = tickcount()
	if (g_Plan == 0)
	{
		// the mesh read in steps, one a tick
		// (the bot navigation not read in yet - a busy server, castle once in some fifty map starts: a
		// second later, for up to 20, before calling it a map without one)
		static waits
		if (g_MeshStep == 0 && g_MeshAt == 0 && !botnav_has_mesh() && ++waits <= 20)
		{
			set_task(1.0, "task_plan", TASK_PLAN)
			return
		}
		waits = 0
		new r = (g_MeshStep == 0 && g_MeshAt == 0 && !botnav_has_mesh()) ? 0 : load_mesh(g_MeshStep, t0)
		if (r == 0)
		{
			log_amx("[botbuild] no bot navigation for this map: bots play Base Builder without building (mesh step %d, %d areas, mesh %s)",
				g_MeshStep, g_AN, botnav_has_mesh() ? "there" : "not there")
			g_Plan = -1
			g_MeshStep = g_MeshAt = 0
			g_MeshPre = false
			return
		}
		if (r == 1)
		{
			set_task(0.05, "task_plan", TASK_PLAN)
			return
		}
		g_MeshStep = g_MeshAt = 0
		g_Plan = 1
		g_WallTop = floatclamp(get_pcvar_float(g_pTop), 48.0, 200.0)
		g_WallAt = 0
		g_SeedAt = 0
		g_SeedStep = max(1, g_AN / SEED_MAX)
		g_CandN = 0
		g_SpotAt = 0
		plan_fresh()
		read_spots()
		set_task(0.05, "task_plan", TASK_PLAN)
		return
	}
	if (g_Plan != 1)
		return
	// the Base spots first; the bots' own picks only when there are none to use
	if (g_SpotAt < g_SpotN)
	{
		while (g_SpotAt < g_SpotN && ms_since(t0) < PLAN_MS)
			try_spot(g_SpotAt++)
		if (g_SpotAt >= g_SpotN)
		{
			g_Marked = g_CandN > 0
			if (g_Marked)
				g_SeedAt = g_AN
			else
				log_amx("[botbuild] none of the map's Base spots can be used: bots pick their own places")
		}
		set_task(0.05, "task_plan", TASK_PLAN)
		return
	}
	while (g_SeedAt < g_AN && ms_since(t0) < PLAN_MS)
	{
		new t1 = tickcount(), pf[4]
		for (new j = 0; j < 4; j++)
			pf[j] = g_Pf[j]
		try_seed(g_SeedAt)
		new m1 = ms_since(t1)
		if (m1 > g_PfSeedWorst)
		{
			for (new j = 0; j < 4; j++)
				g_PfW[j] = g_Pf[j] - pf[j]
			g_PfSeedWorst = m1
			g_PfSeedAt = g_SeedAt
			g_PfSeedReg = g_TmpN
		}
		g_SeedAt += g_SeedStep
	}
	if (g_SeedAt < g_AN)
	{
		set_task(0.05, "task_plan", TASK_PLAN)
		return
	}
	// on a map with no good pockets (an open one: the only walls are the map's own), plots with their
	// back to those, a point of an area at a time
	if (!g_WallOn)
	{
		g_WallOn = true
		g_WallG = 0
		arrayset(g_CornerWhy, 0, sizeof g_CornerWhy)
		arrayset(g_WallWhy, 0, sizeof g_WallWhy)
		g_CsN = 0
		new Float:best = 99999.0
		for (new k = 0; k < g_CandN; k++)
			best = floatmin(best, g_CandScore[k])
		// (nor when the map's Base spots are used: the places marked are the bases - plots of the bots'
		// own pushed them out of the list)
		if (best <= 15.0 || g_Marked || (!get_pcvar_num(g_pCorners) && !get_pcvar_num(g_pWalls)))
			g_WallAt = g_AN
		else
			dbg("no good pocket (the best %.1f): looking along the map's walls", best)
	}
	while (g_WallAt < g_AN && ms_since(t0) < PLAN_MS)
	{
		if (g_WallG == 0 && get_pcvar_num(g_pCorners))
			corner_plots(g_WallAt)
		new t2 = tickcount(), bool:more = get_pcvar_num(g_pWalls) && wall_plots(g_WallAt, g_WallG)
		new m2 = ms_since(t2)
		if (m2 > g_PfWall)
		{
			g_PfWall = m2
			g_PfWallA = g_WallAt
			g_PfWallG = g_WallG
		}
		if (more)
			g_WallG++
		else
		{
			g_WallAt++
			g_WallG = 0
		}
	}
	if (g_WallAt < g_AN)
	{
		set_task(0.05, "task_plan", TASK_PLAN)
		return
	}
	// each place's blocks within a walk of it, a place a tick (a flood each): the bots shouldn't build where
	// they can't get the blocks - castle's second base had none within 400 and its walls stayed open
	// (first the area each block lies in, as many a tick as the budget allows: a block off the mesh is a
	// slow look-up)
	if (g_SupAt < g_CandN && !g_TripOk)
	{
		new Float:c0[3]
		trip_cost(c0, 4.0)
	}
	if (g_SupAt < g_CandN && g_TripAt < g_TripN)
	{
		// (where a builder stands to take it, as fetch_spot finds it at the build)
		for (; g_TripAt < g_TripN && ms_since(t0) < PLAN_MS; g_TripAt++)
		{
			new i = g_TripAt, Float:p[3]
			g_TripA[i] = -1
			for (new d = 0; d < 8 && g_TripA[i] < 0; d++)
			{
				new Float:ang = d * 45.0 * 3.14159265 / 180.0
				p[0] = g_TripP[i][0] + floatcos(ang) * g_TripR[i]
				p[1] = g_TripP[i][1] + floatsin(ang) * g_TripR[i]
				p[2] = g_TripP[i][2] - g_TripH[i] + 16.0
				new a = botnav_area_at(p)
				if (a >= 0 && a < g_AN && g_DH[a] >= 0.0 && !g_ZSide[a])
					g_TripA[i] = a
			}
		}
		set_task(0.05, "task_plan", TASK_PLAN)
		return
	}
	if (g_SupAt < g_CandN)
	{
		new k = g_SupAt++, Float:from[3], n
		vec_copy(g_Center[k], from)
		from[2] += 8.0
		// (only as far as it counts: a whole map's flood was 8-13 ms a tick)
		botnav_flood(0, from, 0, SUPPLY_WALK)
		for (new i = 0; i < g_TripN; i++)
		{
			new Float:d = g_TripA[i] >= 0 ? botnav_flood_dist(0, g_TripA[i]) : -1.0
			if (d >= 0.0 && d < SUPPLY_WALK)
				n++
		}
		g_CandSupply[k] = n
		set_task(0.05, "task_plan", TASK_PLAN)
		return
	}
	dbg("map walls not there: %d low, %d high, %d something else, %d walkable beyond", g_WallWhy[0], g_WallWhy[1], g_WallWhy[2], g_WallWhy[3])
	dbg("room corners: %d areas big enough, %d corners with no wall, %d not level, %d at the spawn, %d kept", g_CornerWhy[0], g_CornerWhy[1], g_CornerWhy[2], g_CornerWhy[3], g_CornerWhy[4])
	g_Plan = g_CandN > 0 ? 2 : -1
	adapt_load()
	g_WallOn = false
	for (new k = 0; k < g_CandN; k++)
	{
		for (new r = 0; r < g_RegN[k]; r++)
			g_InBase[g_Reg[k][r]] |= 1 << k
		dbg("base %d: %d blocks within a walk of %.0f, needs about %.0f%s", k, g_CandSupply[k], SUPPLY_WALK, g_CandBlocks[k], supplied(k) ? "" : " - too few to build it")
		if (g_Plot[k] && !g_CandSpot[k])
			log_amx("[botbuild] base %d at %.0f %.0f %.0f: against the map's walls, %.0f by %.0f, score %.1f", k, g_Center[k][0], g_Center[k][1], g_Center[k][2],
				g_PlotHi[k][0] - g_PlotLo[k][0], g_PlotHi[k][1] - g_PlotLo[k][1], g_CandScore[k])
		else if (g_Plot[k])
			log_amx("[botbuild] base %d at %.0f %.0f %.0f, Base spot %d: a plot, %.0f by %.0f", k, g_Center[k][0], g_Center[k][1], g_Center[k][2],
				g_CandSpot[k], g_PlotHi[k][0] - g_PlotLo[k][0], g_PlotHi[k][1] - g_PlotLo[k][1])
		else if (g_Marked)
			log_amx("[botbuild] base %d at %.0f %.0f %.0f, Base spot %d: %d areas, %d openings, score %.1f", k, g_Center[k][0], g_Center[k][1], g_Center[k][2],
				g_CandSpot[k], g_RegN[k], g_OpN[k], g_CandScore[k])
		else
		{
			log_amx("[botbuild] base %d at %.0f %.0f %.0f: %d areas, %d openings, score %.1f", k, g_Center[k][0], g_Center[k][1], g_Center[k][2],
				g_RegN[k], g_OpN[k], g_CandScore[k])
			for (new q = 0; q < g_RegN[k]; q++)
			{
				new a = g_Reg[k][q]
				dbg("  area %.0f %.0f - %.0f %.0f, z %.0f", g_X0[a], g_Y0[a], g_X1[a], g_Y1[a], g_Z[a])
			}
			for (new o = 0; o < g_OpN[k]; o++)
				dbg("  opening along %s at %.0f, %.0f to %.0f, %s", g_OpAxis[k][o] ? "y" : "x", g_OpLine[k][o], g_OpA0[k][o], g_OpA1[k][o], g_OpWall[k][o] ? "wall" : "held")
		}
	}
	if (g_Plan < 0)
		log_amx("[botbuild] no place to build a base found on this map")
}

// The mesh read in for the search, a few hundred areas a tick (0: no mesh to use, 1: more to do,
// 2: done). Steps: 0 the areas and their links counted, 1 the links laid out, 2 what's on blocks and
// in teleports, 3 the walking distances; g_MeshAt the area each is up to
load_mesh(step, t0)
{
	new Float:lo[3], Float:hi[3], Float:c[3]
	switch (step)
	{
		case 0:
		{
			if (g_MeshAt == 0)
			{
				g_AN = min(botnav_area_count(), MAX_AREAS)
				if (g_AN <= 0)
					return 0
				// (counting first: links out plus links in - both ways of every link: a drop into
				// the base is a way in too)
				arrayset(g_Deg, 0, MAX_AREAS)
			}
			for (; g_MeshAt < g_AN && ms_since(t0) < PLAN_MS; g_MeshAt++)
			{
				new a = g_MeshAt
				botnav_area_box(a, lo, hi)
				g_X0[a] = lo[0]; g_Y0[a] = lo[1]; g_X1[a] = hi[0]; g_Y1[a] = hi[1]
				new exits = botnav_area(a, c) >> 8
				g_Z[a] = c[2]
				g_Mark[a] = 0
				g_InBase[a] = 0
				for (new i = 0; i < exits; i++)
				{
					new b = botnav_area_link(a, i)
					if (b < 0 || b >= g_AN || b == a)
						continue
					g_Deg[a]++
					g_Deg[b]++
				}
			}
		}
		case 1:
		{
			if (g_MeshAt == 0)
			{
				new n
				for (new a = 0; a < g_AN; a++)
				{
					g_AdjFirst[a] = n
					n += g_Deg[a]
					if (n > MAX_ADJ)
						return 0
					g_Deg[a] = g_AdjFirst[a]
				}
				g_AdjFirst[g_AN] = n
			}
			// (the first area always, the same tick: g_Deg is the write cursors now, and with the tick's
			// time used up before the loop the part above ran again next tick on them - their sum went
			// over MAX_ADJ: "no bot navigation ... mesh step 1, mesh there" on a busy server)
			for (; g_MeshAt < g_AN && (g_MeshAt == 0 || ms_since(t0) < PLAN_MS); g_MeshAt++)
			{
				new a = g_MeshAt
				new exits = botnav_area(a, c) >> 8
				for (new i = 0; i < exits; i++)
				{
					new b = botnav_area_link(a, i)
					if (b < 0 || b >= g_AN || b == a)
						continue
					g_Adj[g_Deg[a]++] = b
					g_Adj[g_Deg[b]++] = a
				}
			}
		}
		case 2:
		{
			if (!g_MeshPre)
			{
				// (a tick of its own: the triggers, the map's middling block, the blocks' middles for trip_cost)
				g_MeshPre = true
				g_MeshOn = 0
				arrayset(g_Trig, false, MAX_AREAS)
				arrayset(g_Lift, false, MAX_AREAS)
				mark_triggers("trigger_push")
				mark_triggers("trigger_teleport")
				block_face()
				wall_blocks(0.0)
				g_TripOk = false
				new Float:c0[3]
				trip_cost(c0, 4.0)
				return 1
			}
			// (nor on top of the blocks: that ground's carried off)
			blocks_on()
			new Float:up[3], Float:down[3], tr = create_tr2()
			for (; g_MeshAt < g_AN && ms_since(t0) < PLAN_MS; g_MeshAt++)
			{
				new a = g_MeshAt
				up[0] = down[0] = (g_X0[a] + g_X1[a]) * 0.5
				up[1] = down[1] = (g_Y0[a] + g_Y1[a]) * 0.5
				up[2] = g_Z[a] + 24.0
				down[2] = g_Z[a] - 40.0
				engfunc(EngFunc_TraceLine, up, down, IGNORE_MONSTERS, 0, tr)
				if (block_hit(tr) && !g_Trig[a])
				{
					g_Trig[a] = true
					g_MeshOn++
				}
			}
			free_tr2(tr)
			blocks_off()
			if (g_MeshAt >= g_AN)
			{
				g_MeshPre = false
				log_amx("[botbuild] %d of %d areas are on top of blocks", g_MeshOn, g_AN)
			}
		}
		default:
			return mesh_floods()
	}
	if (g_MeshAt < g_AN)
		return 1
	g_MeshAt = 0
	g_MeshStep++
	return 1
}

// (the walking distances from the builders' spawn and from the zombies', and the zombies' side)
mesh_floods()
{
	new Float:hs[3], Float:zs[3]
	if (!spawn_spot("info_player_start", hs) || !spawn_spot("info_player_deathmatch", zs))
		return 0
	vec_copy(hs, g_HSpawn)
	// (one a tick)
	if (g_MeshAt == 0)
	{
		botnav_flood(0, hs)
		g_MeshAt = 1
		return 1
	}
	g_MeshAt = 0
	botnav_flood(1, zs)
	for (new a = 0; a < g_AN; a++)
	{
		g_DH[a] = botnav_flood_dist(0, a)
		g_DZ[a] = botnav_flood_dist(1, a)
	}
	// the zombies' side: no nearer the zombies than the barrier is (the mesh goes through it:
	// it was learned with the barrier open), or nearer them than the builders without one
	new Float:bar = -1.0
	new barrier = engfunc(EngFunc_FindEntityByString, -1, "targetname", "barrier")
	if (barrier > 0)
	{
		new Float:bl[3], Float:bh[3], Float:bc[3]
		pev(barrier, pev_absmin, bl)
		pev(barrier, pev_absmax, bh)
		bc[0] = (bl[0] + bh[0]) * 0.5; bc[1] = (bl[1] + bh[1]) * 0.5; bc[2] = bl[2] + 16.0
		new ba = botnav_area_at(bc)
		if (ba >= 0 && ba < g_AN)
			bar = g_DZ[ba]
	}
	for (new a = 0; a < g_AN; a++)
	{
		if (g_DZ[a] < 0.0)
			g_ZSide[a] = false
		else if (bar >= 0.0)
			g_ZSide[a] = g_DZ[a] <= bar + 48.0
		else
			g_ZSide[a] = g_DH[a] < 0.0 || g_DZ[a] < g_DH[a]
	}
	return 2
}

// The areas in a map's teleports and pushes
mark_triggers(const cls[])
{
	new ent = -1, Float:lo[3], Float:hi[3]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", cls)) > 0)
	{
		pev(ent, pev_absmin, lo)
		pev(ent, pev_absmax, hi)
		for (new a = 0; a < g_AN; a++)
			if (g_X0[a] < hi[0] + 16.0 && g_X1[a] > lo[0] - 16.0 && g_Y0[a] < hi[1] + 16.0 && g_Y1[a] > lo[1] - 16.0
				&& g_Z[a] < hi[2] && g_Z[a] + 72.0 > lo[2])
				g_Trig[a] = g_Lift[a] = true
	}
}

// The brain keeps out of the map's teleports (minigames on the zombies' side: zombies went in while
// they waited and never came out)
avoid_teleports()
{
	new ent = -1, Float:lo[3], Float:hi[3], n
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "trigger_teleport")) > 0 && n < 12)
	{
		pev(ent, pev_absmin, lo)
		pev(ent, pev_absmax, hi)
		server_cmd("ls_mode avoid bbtp%d %.0f %.0f %.0f %.0f 40", n++, (lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, lo[2] + 8.0,
			floatclamp(floatmax(hi[0] - lo[0], hi[1] - lo[1]) * 0.5 + 64.0, 64.0, 240.0))
	}
}

// A bot somewhere neither team can walk to (a teleport's minigame): back to its spawn after a bit, as
// a person says /respawn there
lost_look(id, Float:now)
{
	static Float:since[33], Float:next[33]
	if (now < next[id])
		return
	next[id] = now + 1.0
	new Float:p[3]
	pev(id, pev_origin, p)
	new a = botnav_area_at(p), g = pev(id, pev_groundentity), cls[12]
	if (g > MaxClients && pev_valid(g))
		pev(g, pev_classname, cls, charsmax(cls))
	// (one standing on blocks is on a base, not lost: the builders on a tower's top were sent back to the
	// spawn 10 s into the build - the area under them one nobody walks to)
	if (a < 0 || a >= g_AN || g_DH[a] >= 0.0 || g_DZ[a] >= 0.0 || equal(cls, "func_wall") || (g_TwSlot >= 0 && sb_in(TW_I, p)))
	{
		since[id] = now
		return
	}
	if (now - since[id] < 10.0 || now - since[id] > 60.0)
	{
		if (now - since[id] > 60.0)
			since[id] = now
		return
	}
	since[id] = now
	dbg("%d: nowhere, back to the spawn", id)
	ExecuteHamB(Ham_CS_RoundRespawn, id)
}

bool:spawn_spot(const classname[], Float:out[3])
{
	new ent = engfunc(EngFunc_FindEntityByString, -1, "classname", classname)
	if (ent <= 0)
		return false
	pev(ent, pev_origin, out)
	return true
}

// how much room a base needs: the builders who share it (a big team splits into two camps).
// Good bases are small: a tight box everyone fits in, walled thick, beats a big one with gaps
Float:room_needed()
{
	new n
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p) && get_user_team(p) == USER_HUMAN)
			n++
	if (n >= get_pcvar_num(g_pSplit))
		n = (n + 1) / 2
	return floatclamp(float(max(n, 3)) * 2800.0, 9000.0, 40000.0)
}

// A plot's side: room for every builder on the team, solid as people are, with the door's lane clear. A plot is too dear in
// blocks for a team to split over two (see the split's block check), so it's all of them - sized for half, 8 builders in a
// 118 box queued single file at its door and half of them were still out when the zombies came
Float:plot_side()
{
	// (the search runs as the map starts, the bots still joining: half of who'll be here - the people in and the bot
	// quota - if that's more than the builders in now)
	new n, people
	for (new p = 1; p <= MaxClients; p++)
		if (is_user_connected(p))
		{
			if (get_user_team(p) == USER_HUMAN)
				n++
			if (!is_user_bot(p))
				people++
		}
	n = max(n, (people + get_cvar_num("bot_quota")) / 2)
	return floatclamp(floatsqroot(float(max(n, 3)) * 2200.0), 112.0, 176.0)
}

// (not the spawn itself: a base there walls the spawn's way out, which servers don't allow)
bool:seed_ok(a)
{
	return g_DH[a] >= 160.0 && !g_ZSide[a] && !g_Trig[a]
}

try_seed(s)
{
	if (!seed_ok(s) || g_DH[s] > 3500.0)
		return
	new Float:need = room_needed()
	// (no one area of it bigger than this, however few share it)
	new Float:most = floatmax(need, 20000.0)
	if (area_size(s) > most)
		return
	// grow: each time the next area that leaves the fewest ways out
	g_Stamp++
	g_TmpN = 1
	g_Tmp[0] = s
	g_Mark[s] = g_Stamp
	new Float:size = area_size(s)
	new tg = tickcount()
	while (g_TmpN < MAX_REG && size < need)
	{
		new best = -1, bestVal = 99999, Float:bestSize = 0.0
		for (new r = 0; r < g_TmpN; r++)
		{
			new a = g_Tmp[r]
			for (new i = g_AdjFirst[a]; i < g_AdjFirst[a + 1]; i++)
			{
				new b = g_Adj[i]
				if (g_Mark[b] == g_Stamp || !seed_ok(b) || floatabs(g_Z[b] - g_Z[s]) > 72.0 || area_size(b) > most * 0.8)
					continue
				new into, out
				for (new j = g_AdjFirst[b]; j < g_AdjFirst[b + 1]; j++)
				{
					if (g_Mark[g_Adj[j]] == g_Stamp)
						into++
					else
						out++
				}
				new val = out - into
				if (val < bestVal || (val == bestVal && area_size(b) > bestSize))
				{
					best = b
					bestVal = val
					bestSize = area_size(b)
				}
			}
		}
		if (best < 0)
			break
		g_Mark[best] = g_Stamp
		g_Tmp[g_TmpN++] = best
		size += area_size(best)
	}
	g_Pf[0] += ms_since(tg)
	score_pocket(s, size, need)
}

// The openings of the pocket in g_Tmp, worked out into candidate slot k (or only counted for
// the score when k is -1): where it meets the areas around it
new g_ON, g_OAxis[MAX_OPEN * 2], g_OIn[MAX_OPEN * 2], bool:g_OWall[MAX_OPEN * 2]
new Float:g_OLine[MAX_OPEN * 2], Float:g_OA0[MAX_OPEN * 2], Float:g_OA1[MAX_OPEN * 2], Float:g_OZ[MAX_OPEN * 2], Float:g_OOut[MAX_OPEN * 2]

bool:pocket_openings()
{
	g_ON = 0
	for (new r = 0; r < g_TmpN; r++)
	{
		new a = g_Tmp[r]
		for (new i = g_AdjFirst[a]; i < g_AdjFirst[a + 1]; i++)
		{
			new b = g_Adj[i]
			if (g_Mark[b] == g_Stamp)
				continue
			new axis, inw, Float:line, Float:o0, Float:o1, bool:wall = true
			if (floatabs(g_X1[a] - g_X0[b]) <= 2.0)
			{
				axis = 1; line = g_X1[a]; inw = -1; o0 = floatmax(g_Y0[a], g_Y0[b]); o1 = floatmin(g_Y1[a], g_Y1[b])
			}
			else if (floatabs(g_X0[a] - g_X1[b]) <= 2.0)
			{
				axis = 1; line = g_X0[a]; inw = 1; o0 = floatmax(g_Y0[a], g_Y0[b]); o1 = floatmin(g_Y1[a], g_Y1[b])
			}
			else if (floatabs(g_Y1[a] - g_Y0[b]) <= 2.0)
			{
				axis = 0; line = g_Y1[a]; inw = -1; o0 = floatmax(g_X0[a], g_X0[b]); o1 = floatmin(g_X1[a], g_X1[b])
			}
			else if (floatabs(g_Y0[a] - g_Y1[b]) <= 2.0)
			{
				axis = 0; line = g_Y0[a]; inw = 1; o0 = floatmax(g_X0[a], g_X0[b]); o1 = floatmin(g_X1[a], g_X1[b])
			}
			else
			{
				// (not side by side: a jump or a drop - held, not walled)
				wall = false
				axis = 0; inw = g_Y0[a] > g_Y0[b] ? 1 : -1; line = (g_Y0[a] + g_Y1[a]) * 0.5
				o0 = (g_X0[a] + g_X1[a]) * 0.5 - 32.0; o1 = o0 + 64.0
			}
			if (o1 - o0 < 16.0 || floatabs(g_Z[b] - g_Z[a]) > 48.0)
				wall = false
			if (o1 - o0 < 16.0)
				o1 = o0 + 32.0
			// the same opening again (another area along the same doorway): one opening
			new merged = -1
			for (new o = 0; o < g_ON; o++)
			{
				if (g_OAxis[o] == axis && g_OIn[o] == inw && floatabs(g_OLine[o] - line) <= 4.0 && o0 <= g_OA1[o] + 8.0 && o1 >= g_OA0[o] - 8.0)
				{
					merged = o
					break
				}
			}
			if (merged >= 0)
			{
				g_OA0[merged] = floatmin(g_OA0[merged], o0)
				g_OA1[merged] = floatmax(g_OA1[merged], o1)
				g_OWall[merged] = g_OWall[merged] && wall
				if (g_DH[b] >= 0.0 && g_DH[b] < g_OOut[merged])
					g_OOut[merged] = g_DH[b]
				continue
			}
			if (g_ON >= sizeof g_OAxis)
				return false
			g_OAxis[g_ON] = axis; g_OIn[g_ON] = inw; g_OLine[g_ON] = line
			g_OA0[g_ON] = o0; g_OA1[g_ON] = o1; g_OWall[g_ON] = wall
			g_OZ[g_ON] = g_Z[a]
			g_OOut[g_ON] = g_DH[b] >= 0.0 ? g_DH[b] : 99999.0
			g_ON++
		}
	}
	new ts = tickcount()
	new bool:sides = side_openings()
	g_Pf[2] += ms_since(ts)
	if (!sides)
		return false
	// (stretches of one side that meet by now are one)
	for (new o = 0; o < g_ON; o++)
		for (new q = o + 1; q < g_ON; q++)
		{
			if (g_OAxis[o] != g_OAxis[q] || g_OIn[o] != g_OIn[q] || !g_OWall[o] || !g_OWall[q] || floatabs(g_OLine[o] - g_OLine[q]) > 4.0
				|| g_OA0[q] > g_OA1[o] + 20.0 || g_OA1[q] < g_OA0[o] - 20.0)
				continue
			g_OA0[o] = floatmin(g_OA0[o], g_OA0[q])
			g_OA1[o] = floatmax(g_OA1[o], g_OA1[q])
			g_OOut[o] = floatmin(g_OOut[o], g_OOut[q])
			g_ON--
			g_OAxis[q] = g_OAxis[g_ON]; g_OIn[q] = g_OIn[g_ON]; g_OLine[q] = g_OLine[g_ON]; g_OA0[q] = g_OA0[g_ON]; g_OA1[q] = g_OA1[g_ON]
			g_OZ[q] = g_OZ[g_ON]; g_OWall[q] = g_OWall[g_ON]; g_OOut[q] = g_OOut[g_ON]
			q = o
		}
	// (where two walls meet at an outside corner, one goes on past it: the walls stand outside their
	// lines, and the corner between them was a way in)
	for (new o = 0; o < g_ON; o++)
		for (new q = 0; q < g_ON; q++)
		{
			if (g_OAxis[o] == g_OAxis[q] || !g_OWall[o] || !g_OWall[q] || g_OAxis[o] != 0)
				continue
			// o along x at y = line, q along y at x = line: q's line at an end of o, o's line at an end of q
			new bool:endA = floatabs(g_OA0[o] - g_OLine[q]) < 24.0 && g_OIn[q] > 0, bool:endB = floatabs(g_OA1[o] - g_OLine[q]) < 24.0 && g_OIn[q] < 0
			new bool:at = (floatabs(g_OA0[q] - g_OLine[o]) < 24.0 && g_OIn[o] > 0) || (floatabs(g_OA1[q] - g_OLine[o]) < 24.0 && g_OIn[o] < 0)
			if (!at)
				continue
			if (endA)
				g_OA0[o] = g_OLine[q] - 36.0
			else if (endB)
				g_OA1[o] = g_OLine[q] + 36.0
		}
	for (new o = 0; o < g_ON; o++)
		if (g_OA1[o] - g_OA0[o] > 512.0)
			g_OWall[o] = false
	return g_ON > 0 && g_ON <= POCKET_OPEN
}

// Whether the map's own wall stands right beyond a spot (the way out, d: 0 -x, 1 +x, 2 -y, 3 +y)
bool:map_wall(const Float:at[3], d, Float:far)
{
	new Float:q[3], Float:f, Float:p[3]
	// (low and high: a wall all the way up, not a ledge or a beam)
	for (new h = 0; h < 2; h++)
	{
		vec_copy(at, p)
		p[2] += h ? 40.0 : -20.0
		vec_copy(p, q)
		q[d >> 1] += (d & 1) ? far : -far
		engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, 0)
		get_tr2(0, TR_flFraction, f)
		if (f >= 1.0)
		{
			if (g_WallWhy[h] < 6 && g_CsN > 20)
				dbg("no wall: %.0f %.0f %.0f way %d (from the plan's corner list: %d tried)", p[0], p[1], p[2], d, g_CsN)
			g_WallWhy[h]++
			return false
		}
		// (the world, or a wall of the map's that nobody moves - Base Builder's "ignore" ones)
		new hit = get_tr2(0, TR_pHit)
		if (hit > 0 && (block_hit(0) || !static_wall(hit)))
		{
			g_WallWhy[2]++
			return false
		}
	}
	// (and nowhere to walk beyond it)
	vec_copy(at, q)
	q[d >> 1] += (d & 1) ? far + 24.0 : -(far + 24.0)
	q[2] -= 32.0
	new a = botnav_area_at(q)
	if (a >= 0 && a < g_AN && q[0] > g_X0[a] - 8.0 && q[0] < g_X1[a] + 8.0 && q[1] > g_Y0[a] - 8.0 && q[1] < g_Y1[a] + 8.0 && floatabs(g_Z[a] - q[2]) < 60.0)
	{
		g_WallWhy[3]++
		return false
	}
	return true
}

// A map entity that stands for good: a func_wall nobody can move, a door that doesn't open, the like
bool:static_wall(ent)
{
	new cls[24], tn[32]
	pev(ent, pev_classname, cls, charsmax(cls))
	pev(ent, pev_targetname, tn, charsmax(tn))
	return equal(cls, "func_wall") && !is_block(ent) && !equal(tn, "barrier")
}

// Area a's corners that are a room's corners (the map's walls on both sides): plots in them, two walls
// to build
// A plot against the map's own walls: box lo-hi on area a's floor, the sides in mask (bit d: 0 -x, 1 +x,
// 2 -y, 3 +y) the map's wall, the rest to build (true: kept as a candidate)
bool:edge_plot(a, const Float:lo[2], const Float:hi[2], mask)
{
	new Float:p[3], Float:q[3], Float:f
	// (the map's wall all along those sides)
	for (new d = 0; d < 4; d++)
	{
		if (!(mask & (1 << d)))
			continue
		new ax = d >> 1, al = 1 - ax
		// (every 16 units: a doorway in the map's wall between points further apart was a way in)
		new pts = max(5, floatround((hi[al] - lo[al] - 32.0) / 16.0, floatround_ceil) + 1)
		for (new t = 0; t < pts; t++)
		{
			p[ax] = (d & 1) ? hi[ax] - 16.0 : lo[ax] + 16.0
			p[al] = lo[al] + 16.0 + t * (hi[al] - lo[al] - 32.0) / float(pts - 1)
			p[2] = g_Z[a] + 40.0
			if (!map_wall(p, d, 56.0))
			{
				g_CornerWhy[1]++
				return false
			}
		}
	}
	// (level, nothing of the map's in it, the builders' own ground)
	for (new t = 0; t < 9; t++)
	{
		p[0] = lo[0] + (hi[0] - lo[0]) * (0.2 + 0.3 * (t % 3))
		p[1] = lo[1] + (hi[1] - lo[1]) * (0.2 + 0.3 * (t / 3))
		p[2] = g_Z[a] + 37.0
		vec_copy(p, q)
		q[2] -= 80.0
		engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
		get_tr2(0, TR_flFraction, f)
		q[2] = g_Z[a] + 8.0
		new b = spot_area(q)
		if (get_tr2(0, TR_StartSolid) || floatabs(p[2] - 80.0 * f - g_Z[a] - 36.0) > 20.0 || b < 0 || !seed_ok(b) || floatabs(g_Z[b] - g_Z[a]) > 20.0)
		{
			g_CornerWhy[2]++
			return false
		}
	}
	new Float:c[3]
	c[0] = (lo[0] + hi[0]) * 0.5
	c[1] = (lo[1] + hi[1]) * 0.5
	c[2] = g_Z[a]
	// (not the spawn, nor by the barrier)
	new bar = engfunc(EngFunc_FindEntityByString, -1, "targetname", "barrier"), Float:bl[3], Float:bh[3]
	if (bar > 0)
	{
		pev(bar, pev_absmin, bl)
		pev(bar, pev_absmax, bh)
	}
	new sp = -1, bool:bad = bar > 0 && sb_box_dist(c, bl, bh) < 450.0
	while (!bad && (sp = engfunc(EngFunc_FindEntityByString, sp, "classname", "info_player_start")) > 0)
	{
		pev(sp, pev_origin, q)
		new Float:blo[3], Float:bhi[3]
		blo[0] = lo[0]; blo[1] = lo[1]; bhi[0] = hi[0]; bhi[1] = hi[1]
		bad = sb_box_dist(q, blo, bhi) < 96.0 && floatabs(c[2] - q[2] + 36.0) < 120.0
	}
	if (bad)
	{
		g_CornerWhy[3]++
		return false
	}
	// the sides to build
	g_ON = 0
	new Float:wall
	for (new d = 0; d < 4; d++)
	{
		if (mask & (1 << d))
			continue
		new ax = d >> 1, al = 1 - ax, o = g_ON++
		g_OAxis[o] = ax == 0 ? 1 : 0
		g_OLine[o] = (d & 1) ? hi[ax] : lo[ax]
		g_OIn[o] = (d & 1) ? -1 : 1
		// (into the map's wall at a side's end that meets it: the map's wall isn't quite where the box ends; a wall
		// along x on past the corner where it meets another of its own: plot_corner)
		g_OA0[o] = lo[al] - ((mask & (1 << (al * 2))) ? 40.0 : g_OAxis[o] == 0 ? PLOT_CORNER : 0.0)
		g_OA1[o] = hi[al] + ((mask & (1 << (al * 2 + 1))) ? 40.0 : g_OAxis[o] == 0 ? PLOT_CORNER : 0.0)
		g_OZ[o] = g_Z[a]
		g_OWall[o] = true
		p[ax] = g_OLine[o]
		p[al] = c[al]
		p[2] = g_Z[a]
		g_OOut[o] = dist2d(p, g_HSpawn)
		wall += hi[al] - lo[al]
	}
	new Float:blocks = wall_blocks(wall)
	new Float:score = float(g_ON) + floatmax(0.0, blocks - 12.0) / 1.5 + trip_cost(c, blocks) + g_DH[a] / 1000.0 + floatmax(0.0, g_DH[a] - 1200.0) / 120.0
	if (g_DZ[a] >= 0.0)
		score += floatmax(0.0, 1500.0 - g_DZ[a]) / 500.0
	new slot = cand_slot(c, score)
	if (slot < 0)
		return false
	g_CornerWhy[4]++
	g_TmpN = 1
	g_Tmp[0] = a
	keep_pocket(slot, score)
	g_CandBlocks[slot] = blocks
	g_RegN[slot] = 0
	g_Plot[slot] = true
	vec_copy(c, g_Center[slot])
	for (new j = 0; j < 2; j++)
	{
		g_PlotLo[slot][j] = lo[j]
		g_PlotHi[slot][j] = hi[j]
	}
	for (new o = 0; o < g_ON; o++)
		g_OpTop[slot][o] = PLOT_TOP
	g_CandSpot[slot] = 0
	dbg("against the map's wall at %.0f %.0f: a plot, %d sides to build, score %.1f", c[0], c[1], g_ON, score)
	return true
}

// Plots against one of the map's walls, seen from point gi of a 96-unit grid across area a: a box with
// that wall for its back (false: no such point, the area's done)
bool:wall_plots(a, gi)
{
	if (!seed_ok(a) || g_DH[a] > 3500.0)
		return false
	new nx, ny
	for (new Float:gx = g_X0[a] + 24.0; gx < g_X1[a]; gx += 96.0)
		nx++
	for (new Float:gy = g_Y0[a] + 24.0; gy < g_Y1[a]; gy += 96.0)
		ny++
	if (gi >= nx * ny)
		return false
	new Float:side = plot_side()
	new Float:g[3], Float:gq[3], Float:f, Float:lo[2], Float:hi[2]
	g[0] = g_X0[a] + 24.0 + 96.0 * float(gi % nx)
	g[1] = g_Y0[a] + 24.0 + 96.0 * float(gi / nx)
	g[2] = g_Z[a] + 40.0
	for (new d = 0; d < 4; d++)
	{
		vec_copy(g, gq)
		gq[d >> 1] += (d & 1) ? 120.0 : -120.0
		engfunc(EngFunc_TraceLine, g, gq, IGNORE_MONSTERS, 0, 0)
		get_tr2(0, TR_flFraction, f)
		if (get_tr2(0, TR_StartSolid) || f >= 1.0)
			continue
		// (the box's back against the wall, its middle across from here)
		new ax = d >> 1, al = 1 - ax, Float:w = g[ax] + ((d & 1) ? 120.0 : -120.0) * f
		new Float:back = (d & 1) ? w - 16.0 : w + 16.0
		lo[ax] = (d & 1) ? back - side : back
		hi[ax] = (d & 1) ? back : back + side
		lo[al] = g[al] - side * 0.5
		hi[al] = g[al] + side * 0.5
		if (!corner_seen((lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, g_Z[a] + 100.0))
			edge_plot(a, lo, hi, 1 << d)
		// and in a corner of the map's walls: that wall and one across it, either way along - two sides
		// to build, not three
		for (new e = 0; e < 2; e++)
		{
			new d2 = al * 2 + e, Float:c2[3], Float:cq[3], Float:f2
			// (from a player's width off the first wall)
			vec_copy(g, c2)
			c2[ax] = (d & 1) ? back - 24.0 : back + 24.0
			vec_copy(c2, cq)
			cq[al] += e ? side : -side
			engfunc(EngFunc_TraceLine, c2, cq, IGNORE_MONSTERS, 0, 0)
			get_tr2(0, TR_flFraction, f2)
			if (get_tr2(0, TR_StartSolid) || f2 >= 1.0)
				continue
			new Float:w2 = c2[al] + (e ? side : -side) * f2, Float:back2 = e ? w2 - 16.0 : w2 + 16.0
			new Float:clo[2], Float:chi[2]
			clo[ax] = lo[ax]
			chi[ax] = hi[ax]
			clo[al] = e ? back2 - side : back2
			chi[al] = e ? back2 : back2 + side
			if (corner_seen((clo[0] + chi[0]) * 0.5, (clo[1] + chi[1]) * 0.5, g_Z[a] + 100.0))
				continue
			edge_plot(a, clo, chi, (1 << d) | (1 << d2))
		}
	}
	return true
}

// Whether a corner's been tried already this plan (each tried once)
bool:corner_seen(Float:x, Float:y, Float:z)
{
	for (new i = 0; i < g_CsN; i++)
		if (floatabs(g_CsX[i] - x) < 24.0 && floatabs(g_CsY[i] - y) < 24.0 && floatabs(g_CsZ[i] - z) < 40.0)
			return true
	if (g_CsN < sizeof g_CsX)
	{
		g_CsX[g_CsN] = x
		g_CsY[g_CsN] = y
		g_CsZ[g_CsN++] = z
	}
	return false
}

corner_plots(a)
{
	new Float:side = plot_side()
	if (!seed_ok(a) || g_DH[a] > 3500.0 || g_X1[a] - g_X0[a] < 24.0 || g_Y1[a] - g_Y0[a] < 24.0)
		return
	g_CornerWhy[0]++
	// the corners to try: the area's own, and the map's walls' seen from points across it (a room's
	// walls aren't always where the mesh's areas end)
	new Float:ccx[24], Float:ccy[24], csx[24], csy[24], cn = 0
	for (new k = 0; k < 4; k++)
	{
		csx[cn] = (k & 1) ? 1 : -1
		csy[cn] = (k & 2) ? 1 : -1
		ccx[cn] = csx[cn] > 0 ? g_X1[a] : g_X0[a]
		ccy[cn] = csy[cn] > 0 ? g_Y1[a] : g_Y0[a]
		cn++
	}
	new Float:g[3], Float:gq[3], Float:f, Float:dist[4]
	for (new Float:gx = g_X0[a] + 24.0; gx < g_X1[a] && cn < sizeof ccx - 4; gx += 64.0)
		for (new Float:gy = g_Y0[a] + 24.0; gy < g_Y1[a] && cn < sizeof ccx - 4; gy += 64.0)
		{
			g[0] = gx
			g[1] = gy
			g[2] = g_Z[a] + 40.0
			for (new d = 0; d < 4; d++)
			{
				vec_copy(g, gq)
				gq[d >> 1] += (d & 1) ? 216.0 : -216.0
				engfunc(EngFunc_TraceLine, g, gq, IGNORE_MONSTERS, 0, 0)
				get_tr2(0, TR_flFraction, f)
				// (to a player's half-width off it)
				dist[d] = get_tr2(0, TR_StartSolid) || f >= 1.0 ? -1.0 : 216.0 * f - 16.0
				g_CornerWhy[2] += dist[d] >= 0.0 ? 1 : 0
			}
			for (new k = 0; k < 4 && cn < sizeof ccx; k++)
			{
				new sx = (k & 1) ? 1 : -1, sy = (k & 2) ? 1 : -1
				new Float:dx = dist[sx > 0 ? 1 : 0], Float:dy = dist[sy > 0 ? 3 : 2]
				if (dx < 0.0 || dy < 0.0)
					continue
				// (the box's corner a player's half-width off both walls)
				new Float:x = gx + sx * dx, Float:y = gy + sy * dy, bool:had
				for (new j = 0; j < cn && !had; j++)
					had = csx[j] == sx && csy[j] == sy && floatabs(ccx[j] - x) < 24.0 && floatabs(ccy[j] - y) < 24.0
				if (had || corner_seen(x, y, g_Z[a]))
					continue
				g_CornerWhy[3]++
				csx[cn] = sx
				csy[cn] = sy
				ccx[cn] = x
				ccy[cn] = y
				cn++
			}
		}
	for (new c = 0; c < cn; c++)
	{
		new sx = csx[c], sy = csy[c]
		new Float:cx = ccx[c], Float:cy = ccy[c]
		new Float:p[3], bool:ok = true
		// (the map's wall all along both sides, a step beyond the mesh's edge)
		for (new t = 0; t < 5 && ok; t++)
		{
			new Float:along = 16.0 + t * (side - 32.0) * 0.25
			p[0] = cx - sx * 16.0
			p[1] = cy - sy * along
			p[2] = g_Z[a] + 40.0
			ok = map_wall(p, sx > 0 ? 1 : 0, 56.0)
			p[0] = cx - sx * along
			p[1] = cy - sy * 16.0
			ok = ok && map_wall(p, sy > 0 ? 3 : 2, 56.0)
		}
		if (!ok)
		{
			g_CornerWhy[1]++
			continue
		}
		new Float:lo[2], Float:hi[2]
		lo[0] = sx > 0 ? cx - side : cx
		hi[0] = sx > 0 ? cx : cx + side
		lo[1] = sy > 0 ? cy - side : cy
		hi[1] = sy > 0 ? cy : cy + side
		// (level, and nothing of the map's in it)
		new Float:q[3], Float:f
		for (new t = 0; t < 9 && ok; t++)
		{
			p[0] = lo[0] + (hi[0] - lo[0]) * (0.2 + 0.3 * (t % 3))
			p[1] = lo[1] + (hi[1] - lo[1]) * (0.2 + 0.3 * (t / 3))
			p[2] = g_Z[a] + 37.0
			vec_copy(p, q)
			q[2] -= 80.0
			engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
			get_tr2(0, TR_flFraction, f)
			if (get_tr2(0, TR_StartSolid) || floatabs(p[2] - 80.0 * f - g_Z[a] - 36.0) > 20.0)
				ok = false
			// (the builders' own ground, all of it)
			q[2] = g_Z[a] + 8.0
			new b = spot_area(q)
			if (b < 0 || !seed_ok(b) || floatabs(g_Z[b] - g_Z[a]) > 20.0)
				ok = false
		}
		if (!ok)
		{
			g_CornerWhy[2]++
			continue
		}
		new Float:c[3]
		c[0] = (lo[0] + hi[0]) * 0.5
		c[1] = (lo[1] + hi[1]) * 0.5
		c[2] = g_Z[a]
		// (the spawn's no place for one, nor the barrier: the zombies come out there)
		new bar = engfunc(EngFunc_FindEntityByString, -1, "targetname", "barrier"), Float:bl[3], Float:bh[3], Float:bc[3]
		if (bar > 0)
		{
			pev(bar, pev_absmin, bl)
			pev(bar, pev_absmax, bh)
			for (new j = 0; j < 3; j++)
				bc[j] = (bl[j] + bh[j]) * 0.5
		}
		new sp = -1, bool:atSpawn
		while ((sp = engfunc(EngFunc_FindEntityByString, sp, "classname", "info_player_start")) > 0 && !atSpawn)
		{
			pev(sp, pev_origin, q)
			atSpawn = dist2d(c, q) < side * 0.7 + 96.0 && floatabs(c[2] - q[2] + 36.0) < 120.0
		}
		if (atSpawn || (bar > 0 && sb_box_dist(c, bl, bh) < 450.0))
		{
			g_CornerWhy[3]++
			continue
		}
		// the two walls: across x at the box's inner x side, across y at its inner y side
		g_ON = 2
		g_OAxis[0] = 1
		g_OLine[0] = sx > 0 ? lo[0] : hi[0]
		g_OIn[0] = sx > 0 ? 1 : -1
		g_OA0[0] = lo[1]
		g_OA1[0] = hi[1]
		g_OAxis[1] = 0
		g_OLine[1] = sy > 0 ? lo[1] : hi[1]
		g_OIn[1] = sy > 0 ? 1 : -1
		g_OA0[1] = lo[0] - (sx > 0 ? PLOT_CORNER : 0.0)
		g_OA1[1] = hi[0] + (sx > 0 ? 0.0 : PLOT_CORNER)
		for (new o = 0; o < 2; o++)
		{
			g_OZ[o] = g_Z[a]
			g_OWall[o] = true
			p[0] = o == 0 ? g_OLine[0] : c[0]
			p[1] = o == 1 ? g_OLine[1] : c[1]
			p[2] = g_Z[a]
			g_OOut[o] = dist2d(p, g_HSpawn)
		}
		new Float:score = 2.0 + floatmax(0.0, wall_blocks(side * 2.0) - 12.0) / 1.5 + trip_cost(c, wall_blocks(side * 2.0)) + g_DH[a] / 1000.0 + floatmax(0.0, g_DH[a] - 1200.0) / 120.0
		if (g_DZ[a] >= 0.0)
			score += floatmax(0.0, 1500.0 - g_DZ[a]) / 500.0
		new slot = cand_slot(c, score)
		if (slot < 0)
			continue
		g_CornerWhy[4]++
		g_TmpN = 1
		g_Tmp[0] = a
		keep_pocket(slot, score)
		g_CandBlocks[slot] = wall_blocks(side * 2.0)
		g_RegN[slot] = 0
		g_Plot[slot] = true
		vec_copy(c, g_Center[slot])
		for (new j = 0; j < 2; j++)
		{
			g_PlotLo[slot][j] = lo[j]
			g_PlotHi[slot][j] = hi[j]
		}
		for (new o = 0; o < 2; o++)
			g_OpTop[slot][o] = PLOT_TOP
		g_CandSpot[slot] = 0
		dbg("a corner of the room at %.0f %.0f: a plot, %.0f across, score %.1f", c[0], c[1], side, score)
	}
}

// The pocket in g_Tmp has somewhere to stand together: an area 64 units both ways
bool:pocket_wide()
{
	for (new r = 0; r < g_TmpN; r++)
		if (g_X1[g_Tmp[r]] - g_X0[g_Tmp[r]] >= 64.0 && g_Y1[g_Tmp[r]] - g_Y0[g_Tmp[r]] >= 64.0)
			return true
	return false
}

// The pocket's sides where the mesh ends but the ground doesn't (the mesh was learned round the blocks
// lying there, and they're gone once the prep starts): openings as well. False: too many
bool:side_openings()
{
	new Float:p[3], Float:q[3], n0 = g_ON
	for (new r = 0; r < g_TmpN; r++)
	{
		new a = g_Tmp[r]
		for (new d = 0; d < 4; d++)
		{
			// (d 0/1: out across x, the wall along y)
			new ac = d < 2 ? 0 : 1, al = 1 - ac, Float:out = (d & 1) ? 1.0 : -1.0
			new Float:edge = ac == 0 ? ((d & 1) ? g_X1[a] : g_X0[a]) : ((d & 1) ? g_Y1[a] : g_Y0[a])
			new Float:lo = al == 0 ? g_X0[a] : g_Y0[a], Float:hi = al == 0 ? g_X1[a] : g_Y1[a]
			new Float:deep = ac == 0 ? g_X1[a] - g_X0[a] : g_Y1[a] - g_Y0[a]
			for (new Float:t = lo + floatmin(12.0, (hi - lo) * 0.5); t < hi; t += 24.0)
			{
				q[ac] = edge + out * 10.0
				q[al] = t
				q[2] = g_Z[a] + 36.0
				// (more of the pocket there)
				new bool:known
				for (new o = 0; o < g_TmpN && !known; o++)
					known = q[0] > g_X0[g_Tmp[o]] && q[0] < g_X1[g_Tmp[o]] && q[1] > g_Y0[g_Tmp[o]] && q[1] < g_Y1[g_Tmp[o]]
				new axis = ac == 0 ? 1 : 0, inw = (d & 1) ? -1 : 1
				for (new o = 0; o < n0 && !known; o++)
					known = g_OAxis[o] == axis && floatabs(g_OLine[o] - edge) <= 4.0 && t > g_OA0[o] && t < g_OA1[o]
				if (known)
					continue
				p[ac] = edge - out * floatmin(18.0, deep * 0.5)
				p[al] = t
				p[2] = g_Z[a] + 20.0
				new Float:f
				if (!sf_hull(p, p, f))
					continue
				new bool:way = true
				for (new s = 1; s <= 3 && way; s++)
				{
					q[ac] = p[ac] + out * 18.0
					q[al] = t
					way = sf_step(p, q)
					p = q
				}
				if (!way)
					continue
				// one more stretch of an opening, or a new one
				new at = -1
				for (new o = 0; o < g_ON; o++)
					if (g_OAxis[o] == axis && g_OIn[o] == inw && g_OWall[o] && floatabs(g_OLine[o] - edge) <= 4.0 && t > g_OA0[o] - 26.0 && t < g_OA1[o] + 26.0)
						at = o
				if (at >= 0)
				{
					g_OA0[at] = floatmin(g_OA0[at], t - 16.0)
					g_OA1[at] = floatmax(g_OA1[at], t + 16.0)
					continue
				}
				if (g_ON >= sizeof g_OAxis)
					return false
				g_OAxis[g_ON] = axis
				g_OIn[g_ON] = inw
				g_OLine[g_ON] = edge
				g_OA0[g_ON] = t - 16.0
				g_OA1[g_ON] = t + 16.0
				g_OWall[g_ON] = true
				g_OZ[g_ON] = g_Z[a]
				g_OOut[g_ON] = g_DH[a] + 200.0
				g_ON++
			}
		}
	}
	return true
}

score_pocket(s, Float:size, Float:need)
{
	// (a strip along a ramp isn't a room)
	new tp = tickcount()
	if (size < 6000.0 || !pocket_wide() || !pocket_openings())
	{
		g_Pf[1] += ms_since(tp)
		return
	}
	g_Pf[1] += ms_since(tp)
	tp = tickcount()
	new Float:score = pocket_score(size, need)
	// (further than they run back to in the prep, with the door still to get through, isn't much use)
	score += g_DH[s] / 1000.0 + floatmax(0.0, g_DH[s] - 1200.0) / 120.0
	if (g_DZ[s] >= 0.0)
		score += floatmax(0.0, 1500.0 - g_DZ[s]) / 500.0

	// (right by a lift or a teleport: whoever's at that wall is gone)
	for (new t = 0; t < g_TmpN; t++)
		for (new i = g_AdjFirst[g_Tmp[t]]; i < g_AdjFirst[g_Tmp[t] + 1]; i++)
			if (g_Lift[g_Adj[i]])
			{
				score += 15.0
				t = g_TmpN
				break
			}
	new Float:c[3]
	pocket_center(c)
	score += trip_cost(c, g_LastBlocks)
	g_Pf[3] += ms_since(tp)
	new slot = cand_slot(c, score)
	if (slot < 0)
		return
	g_Plot[slot] = false
	keep_pocket(slot, score)
	g_CandBlocks[slot] = g_LastBlocks
}

// Whether there are blocks enough within a walk of base k to build it: what it needs and two more;
// true when it wasn't counted (Base spots, saved bases)
bool:supplied(k)
{
	if (k < 0 || k >= MAX_CAND || g_SupAt <= k || g_Marked)
		return true
	return float(g_CandSupply[k]) >= g_CandBlocks[k] + 2.0
}

// The candidate slot for a base at c this good (-1: not good enough): the best few, each its own place
cand_slot(const Float:c[3], Float:score)
{
	new slot = -1
	for (new k = 0; k < g_CandN; k++)
	{
		if (dist2d(c, g_Center[k]) < 300.0 && floatabs(c[2] - g_Center[k][2]) < 100.0)
		{
			if (score < g_CandScore[k])
				slot = k
			else
				return -1
			break
		}
	}
	if (slot < 0)
	{
		if (g_CandN < MAX_AUTO)
			slot = g_CandN++
		else
		{
			new worst = 0
			for (new k = 1; k < g_CandN; k++)
				if (g_CandScore[k] > g_CandScore[worst])
					worst = k
			if (score >= g_CandScore[worst])
				return -1
			slot = worst
		}
	}
	return slot
}

// How good the pocket in g_Tmp is to wall up (less is better): its openings, how much wall
// How far the builders go for the blocks a base at c needs (as many of the nearest as it takes): a
// long way for each, few get put in (a point a 300-unit trip, as long as that is the round trip).
// The blocks' middles are read once a search (g_TripOk): reading them for every place tried was most of
// the search's time

Float:trip_cost(const Float:c[3], Float:need)
{
	static Float:d[512]
	if (!g_BlkN)
		return 0.0
	if (!g_TripOk)
	{
		g_TripOk = true
		g_TripN = 0
		new Float:o[3], Float:lo[3], Float:hi[3]
		for (new i = 0; i < g_BlkN; i++)
		{
			new e = g_Blk[i]
			if (!pev_valid(e))
				continue
			pev(e, pev_origin, o)
			pev(e, pev_mins, lo)
			pev(e, pev_maxs, hi)
			for (new j = 0; j < 3; j++)
				g_TripP[g_TripN][j] = o[j] + (lo[j] + hi[j]) * 0.5
			g_TripR[g_TripN] = floatmax(hi[0] - lo[0], hi[1] - lo[1]) * 0.5 + 40.0
			g_TripH[g_TripN] = (hi[2] - lo[2]) * 0.5
			g_TripN++
		}
	}
	new n
	for (new i = 0; i < g_TripN; i++)
		if (floatabs(g_TripP[i][2] - c[2]) <= 300.0)
			d[n++] = dist2d(g_TripP[i], c)
	if (n < 4)
		return 10.0
	new want = clamp(floatround(need), 4, n)
	// (the want-th nearest)
	return kth_smallest(d, n, want - 1) / 300.0
}

// The k-th smallest of d[0..n-1] (from 0; d is shuffled): a quickselect, the search asks often
Float:kth_smallest(Float:d[], n, k)
{
	new l = 0, r = n - 1
	while (l < r)
	{
		new Float:piv = d[(l + r) / 2], i = l, j = r
		while (i <= j)
		{
			while (d[i] < piv)
				i++
			while (d[j] > piv)
				j--
			if (i <= j)
			{
				new Float:t = d[i]
				d[i] = d[j]
				d[j] = t
				i++
				j--
			}
		}
		if (k <= j)
			r = j
		else if (k >= i)
			l = i
		else
			break
	}
	return d[k]
}

// How much wall the map's middling block makes (its longest side across, by its height)
Float:block_face()
{
	static Float:face
	if (face > 0.0)
		return face
	new Float:f[512], n, e = -1, Float:lo[3], Float:hi[3]
	while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", "func_wall")) > 0 && n < sizeof f)
	{
		if (!is_block(e))
			continue
		pev(e, pev_mins, lo)
		pev(e, pev_maxs, hi)
		new Float:along = floatmin(floatmax(hi[0] - lo[0], hi[1] - lo[1]), 200.0), Float:tall = floatmin(hi[2] - lo[2], WALL_TOP)
		if (along < 8.0 || tall < 8.0)
			continue
		f[n++] = along * tall
	}
	if (!n)
		return face = 4000.0
	// (one of the smaller: two thirds of the blocks are bigger - bots don't always get the best)
	face = kth_smallest(f, n, n / 3)
	log_amx("[botbuild] the map's middling block closes %.0f square units of wall", face)
	return face
}

// How many blocks a wall this long takes, up to the walls' height: rows of the map's blocks (on a
// map of 33-unit cubes a wall to 112 is four rows - 132 - not 112/33 of one)
Float:wall_blocks(Float:wall)
{
	static Float:along, Float:tall
	if (tall <= 0.0)
	{
		new Float:a[512], Float:t[512], n, e = -1, Float:lo[3], Float:hi[3]
		while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", "func_wall")) > 0 && n < sizeof a)
		{
			if (!is_block(e))
				continue
			pev(e, pev_mins, lo)
			pev(e, pev_maxs, hi)
			a[n] = floatmin(floatmax(hi[0] - lo[0], hi[1] - lo[1]), 200.0)
			t[n] = hi[2] - lo[2]
			if (a[n] < 8.0 || t[n] < 8.0)
				continue
			n++
		}
		// (the smaller third, as block_face: bots don't always get the best)
		along = n ? kth_smallest(a, n, n / 3) : 64.0
		tall = n ? kth_smallest(t, n, n / 3) : 64.0
	}
	new Float:rows = float(floatround(WALL_TOP / tall, floatround_ceil))
	return wall / along * rows
}

Float:pocket_score(Float:size, Float:need)
{
	new Float:score = float(g_ON)
	new held, Float:wall
	for (new o = 0; o < g_ON; o++)
	{
		if (g_OWall[o])
		{
			score += (g_OA1[o] - g_OA0[o]) / 96.0
			wall += g_OA1[o] - g_OA0[o]
		}
		else
		{
			score += 4.0
			held++
		}
	}
	// (more blocks than the builders put in in a build time, from what this map's blocks are like)
	new Float:blocks = wall_blocks(wall)
	g_LastBlocks = blocks
	if (blocks > 12.0)
		score += (blocks - 12.0) / 1.5
	// (more wall than a box of about a dozen blocks closes: the walls come out thin or short)
	if (wall > 400.0)
		score += (wall - 400.0) / 40.0
	if (held > 1)
		score += 4.0
	if (size < need * 0.6)
		score += 2.0
	// (every way out held, none built: not much of a Base Builder base)
	if (held == g_ON)
		score += 3.0
	// (nor one whose only wall is its doorway: the door takes it all and nothing gets built -
	// bb_aztec's best pockets were a single 24-50 unit doorway, 0 blocks a round)
	else if (wall < DOOR_W + 3.0 * CELL)
		score += 6.0
	return score
}

// The pocket in g_Tmp as candidate base slot
keep_pocket(slot, Float:score)
{
	new Float:c[3]
	pocket_center(c)
	g_CandScore[slot] = score
	vec_copy(c, g_Center[slot])
	g_RegN[slot] = g_TmpN
	for (new r = 0; r < g_TmpN; r++)
		g_Reg[slot][r] = g_Tmp[r]
	g_OpN[slot] = g_ON
	g_OpN0[slot] = g_ON
	for (new o = 0; o < g_ON; o++)
	{
		g_OpInner[slot][o] = false
		g_OpAxis[slot][o] = g_OAxis[o]; g_OpIn[slot][o] = g_OIn[o]; g_OpLine[slot][o] = g_OLine[o]
		g_OpA0[slot][o] = g_OA0[o]; g_OpA1[slot][o] = g_OA1[o]; g_OpZ[slot][o] = g_OZ[o]
		g_OpWall[slot][o] = g_OWall[o]; g_OpOutD[slot][o] = g_OOut[o]
		g_OpTop[slot][o] = 0.0
	}
}

// ---- Base spots ----------------------------------------------------------------------------

// The places marked for bases: the "base x y z" lines of the map's hints file (the bot brain
// reads the other kinds and skips these). Only read here; try_spot makes bases of them
read_spots()
{
	g_SpotN = 0
	new hints = get_cvar_pointer("bot_ls_hints")
	if (hints && get_pcvar_float(hints) <= 0.0)
		return
	new map[64], path[96]
	get_mapname(map, charsmax(map))
	formatex(path, charsmax(path), "maps/%s.lsh", map)
	// (the game's own files first, then wherever else it looks: cstrike_downloads and so on)
	new f = fopen(path, "rt")
	if (!f)
		f = fopen(path, "rt", true)
	if (!f)
		return
	new line[256], kind[16], at[3][24], no, bool:head, bool:rest
	for (new n = 0; n < 4096 && fgets(f, line, charsmax(line)) > 0; n++)
	{
		// (the rest of a line longer than this reads: a route's points)
		new bool:skip = rest
		new len = strlen(line)
		rest = len > 0 && line[len - 1] != '^n'
		if (skip)
			continue
		replace_string(line, charsmax(line), "^t", " ")
		trim(line)
		if (!line[0] || (line[0] == '/' && line[1] == '/'))
			continue
		if (!head)
		{
			if (!equal(line, "lsh ", 4))
				break
			head = true
			continue
		}
		// (a note runs to the line's end: not settings)
		new note = contain(line, " note=")
		if (note >= 0)
			line[note] = 0
		kind[0] = at[0][0] = at[1][0] = at[2][0] = 0
		parse(line, kind, charsmax(kind), at[0], charsmax(at[]), at[1], charsmax(at[]), at[2], charsmax(at[]))
		if (!equal(kind, "base"))
			continue
		no++
		if (g_SpotN >= MAX_SPOT)
		{
			log_amx("[botbuild] more than %d Base spots: the rest are left out", MAX_SPOT)
			break
		}
		new bool:ok = true
		for (new i = 0; i < 3; i++)
		{
			new end
			new Float:v = strtof(at[i], end)
			if (!end || at[i][end] || !(v > -16384.0 && v < 16384.0))
				ok = false
			g_Spot[g_SpotN][i] = v
		}
		if (!ok)
		{
			log_amx("[botbuild] Base spot %d left out: its line can't be read (%s)", no, line)
			continue
		}
		g_SpotW[g_SpotN] = spot_set(line, " w=")
		g_SpotL[g_SpotN] = spot_set(line, " l=")
		if (g_SpotW[g_SpotN] > 0.0 || g_SpotL[g_SpotN] > 0.0)
		{
			g_SpotW[g_SpotN] = floatclamp(g_SpotW[g_SpotN] > 0.0 ? g_SpotW[g_SpotN] : PLOT_SIZE, 128.0, 512.0)
			g_SpotL[g_SpotN] = floatclamp(g_SpotL[g_SpotN] > 0.0 ? g_SpotL[g_SpotN] : PLOT_SIZE, 128.0, 512.0)
		}
		g_SpotDir[g_SpotN] = -1
		if (contain(line, " yaw=") >= 0)
		{
			new Float:yaw = spot_set(line, " yaw=")
			if (yaw > -100000.0 && yaw < 100000.0)
				g_SpotDir[g_SpotN] = floatround(yaw / 90.0) & 3
		}
		g_SpotNo[g_SpotN] = no
		g_SpotArea[g_SpotN] = spot_area(g_Spot[g_SpotN])
		g_SpotN++
	}
	fclose(f)
}

// A setting on a Base spot's line (0.0: not there)
Float:spot_set(const line[], const key[])
{
	new at = contain(line, key)
	return at < 0 ? 0.0 : str_to_float(line[at + strlen(key)])
}

// The mesh area a Base spot is on, -1 none (botnav_area_at gives the nearest, however far)
spot_area(const Float:at[3])
{
	new Float:p[3], Float:lo[3], Float:hi[3]
	vec_copy(at, p)
	p[2] += 8.0
	new a = botnav_area_at(p)
	if (a < 0 || a >= g_AN)
		return -1
	botnav_area_box(a, lo, hi)
	if (at[0] < lo[0] - 48.0 || at[0] > hi[0] + 48.0 || at[1] < lo[1] - 48.0 || at[1] > hi[1] + 48.0 || at[2] < lo[2] - 64.0 || at[2] > hi[2] + 128.0)
		return -1
	return a
}

spot_out(i, const why[])
{
	log_amx("[botbuild] Base spot %d (%d %d %d) left out: %s", g_SpotNo[i], floatround(g_Spot[i][0]), floatround(g_Spot[i][1]), floatround(g_Spot[i][2]), why)
	return 0
}

// Another Base spot's place: never taken into this one's base
bool:other_spot(i, area)
{
	for (new j = 0; j < g_SpotN; j++)
		if (j != i && g_SpotArea[j] == area)
			return true
	return false
}

// A base round Base spot i: a pocket grown from the marked place (so it's always in it), as big
// as makes the best walls. Somebody chose the place, so how far it is from either spawn and how
// open it is don't count against it; only what makes a base impossible does
try_spot(i)
{
	new s = g_SpotArea[i]
	if (s < 0)
		return spot_out(i, "there's no bot navigation there")
	// (a mesh learned with the barrier shut: the zombies' side is what only they can walk to)
	if (g_ZSide[s] || (g_DH[s] < 0.0 && g_DZ[s] >= 0.0))
		return spot_out(i, "it's on the zombies' side")
	if (g_DH[s] < 0.0)
		return spot_out(i, "the builders can't walk there")
	for (new k = 0; k < g_CandN; k++)
	{
		for (new j = 0; j < i; j++)
		{
			if (g_SpotNo[j] != g_CandSpot[k])
				continue
			if (g_SpotArea[j] == s || (dist2d(g_Spot[i], g_Spot[j]) < 200.0 && floatabs(g_Spot[i][2] - g_Spot[j][2]) < 100.0))
				return spot_out(i, fmt("it's the same place as Base spot %d", g_SpotNo[j]))
		}
	}
	if (g_CandN >= SBK)
		return spot_out(i, fmt("%d are used at most", SBK))
	// (one with a size is a plot; one without, or a size with no room for it, a pocket if there
	// is one, else a plot if there's room)
	new why[64]
	new bool:sized = g_SpotW[i] > 0.0
	if (sized && try_plot(i, why, charsmax(why)))
		return 1
	// (a leaky pocket, all ways out and no walls - open ground - only when there's no room for a plot)
	if (seed_ok(s) && try_pocket(i, s, POCKET_GOOD))
		return 1
	if (!sized && try_plot(i, why, charsmax(why)))
		return 1
	if (seed_ok(s) && try_pocket(i, s, 99999.0))
		return 1
	return spot_out(i, why)
}

// A plot round Base spot i: room for a box on level, open ground (false: why not)
bool:try_plot(i, why[], len)
{
	new k = g_CandN, d = g_SpotDir[i]
	new Float:w = g_SpotW[i] > 0.0 ? g_SpotW[i] : PLOT_SIZE, Float:l = g_SpotL[i] > 0.0 ? g_SpotL[i] : PLOT_SIZE
	new Float:at[3], Float:half[2], Float:lo[2], Float:hi[2]
	vec_copy(g_Spot[i], at)
	half[0] = ((d & 1) && d >= 0 ? w : l) * 0.5
	half[1] = ((d & 1) && d >= 0 ? l : w) * 0.5
	for (new j = 0; j < 2; j++)
	{
		lo[j] = at[j] - half[j]
		hi[j] = at[j] + half[j]
	}
	new Float:p[3], Float:q[3]
	// the builders' spawn
	new ent = -1
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "info_player_start")) > 0)
	{
		pev(ent, pev_origin, p)
		if (p[0] > lo[0] - 96.0 && p[0] < hi[0] + 96.0 && p[1] > lo[1] - 96.0 && p[1] < hi[1] + 96.0 && floatabs(p[2] - at[2]) < 120.0)
		{
			copy(why, len, "it's the builders' spawn")
			return false
		}
	}
	for (new j = 0; j < k; j++)
	{
		if (g_Plot[j] && lo[0] - 112.0 < g_PlotHi[j][0] && hi[0] + 112.0 > g_PlotLo[j][0] && lo[1] - 112.0 < g_PlotHi[j][1] && hi[1] + 112.0 > g_PlotLo[j][1]
			&& floatabs(at[2] - g_Center[j][2]) < 120.0)
		{
			formatex(why, len, "it's too close to Base spot %d", g_CandSpot[j])
			return false
		}
	}
	// the ground: nothing but the map's blocks on it (they get moved), level, all on the mesh
	new tr = create_tr2()
	new Float:f, Float:floor = at[2], ok = 1
	p = at
	p[2] += 40.0
	q = p
	q[2] -= 200.0
	engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, tr)
	get_tr2(tr, TR_flFraction, f)
	if (f < 1.0 && get_tr2(tr, TR_pHit) <= 0)
		floor = p[2] - 200.0 * f
	new Float:mid[3]
	mid = at
	mid[2] = floor + 37.0
	for (new x = -2; x <= 2 && ok == 1; x++)
	{
		for (new y = -2; y <= 2 && ok == 1; y++)
		{
			p[0] = at[0] + (half[0] + 24.0) * x * 0.5
			p[1] = at[1] + (half[1] + 24.0) * y * 0.5
			p[2] = mid[2]
			engfunc(EngFunc_TraceLine, mid, p, IGNORE_MONSTERS, 0, tr)
			get_tr2(tr, TR_flFraction, f)
			if (f < 1.0 && !block_hit(tr))
				ok = 0
			q = p
			q[2] = floor - 100.0
			engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, tr)
			get_tr2(tr, TR_flFraction, f)
			if (!block_hit(tr) && floatabs(p[2] - (p[2] - q[2]) * f - floor) > 20.0)
				ok = -1
			q = p
			q[2] = floor
			new a = spot_area(q)
			if (a < 0 || g_DH[a] < 0.0 || g_ZSide[a])
				ok = ok == 1 ? -2 : ok
		}
	}
	free_tr2(tr)
	if (ok != 1)
	{
		if (ok == 0)
			copy(why, len, "something's in the way of its walls")
		else if (ok == -1)
			copy(why, len, "the ground isn't level")
		else
			copy(why, len, "bots can't walk all round it")
		return false
	}
	// the four walls (blocks lie along x and y)
	g_ON = 4
	new front = d == 0 ? 1 : d == 1 ? 3 : d == 2 ? 0 : 2
	for (new o = 0; o < 4; o++)
	{
		new ax = o < 2 ? 0 : 1                             // across x, or across y
		g_OAxis[o] = ax == 0 ? 1 : 0
		g_OIn[o] = (o & 1) ? -1 : 1
		g_OLine[o] = (o & 1) ? hi[ax] : lo[ax]
		g_OA0[o] = lo[1 - ax] - (g_OAxis[o] == 0 ? PLOT_CORNER : 0.0)
		g_OA1[o] = hi[1 - ax] + (g_OAxis[o] == 0 ? PLOT_CORNER : 0.0)
		g_OZ[o] = floor
		g_OWall[o] = true
		p[ax] = g_OLine[o]
		p[1 - ax] = at[1 - ax]
		p[2] = floor
		g_OOut[o] = (d >= 0 && o != front ? 100000.0 : 0.0) + dist2d(p, g_HSpawn)
	}
	g_TmpN = 1
	g_Tmp[0] = g_SpotArea[i]
	keep_pocket(k, 0.0)
	g_RegN[k] = 0
	g_Plot[k] = true
	g_Center[k][0] = at[0]; g_Center[k][1] = at[1]; g_Center[k][2] = floor
	for (new j = 0; j < 2; j++)
	{
		g_PlotLo[k][j] = lo[j]
		g_PlotHi[k][j] = hi[j]
	}
	for (new o = 0; o < 4; o++)
		g_OpTop[k][o] = PLOT_TOP
	g_CandSpot[g_CandN++] = g_SpotNo[i]
	return true
}

// Whether a trace ended on one of the map's blocks
bool:block_hit(tr)
{
	new hit = get_tr2(tr, TR_pHit)
	if (hit <= 0 || !pev_valid(hit))
		return false
	new cls[16]
	pev(hit, pev_classname, cls, charsmax(cls))
	return equal(cls, "func_wall") && is_block(hit)
}

// A pocket grown round Base spot i
bool:try_pocket(i, s, Float:worst)
{

	// the way it grows (as try_seed, a little freer)
	new Float:need = room_needed()
	new grown[MAX_REG], n = 1
	new Float:size = area_size(s)
	g_Stamp++
	g_Mark[s] = g_Stamp
	grown[0] = s
	while (n < MAX_REG && size < need * 1.5)
	{
		new best = -1, bestVal = 99999, Float:bestSize = 0.0
		for (new r = 0; r < n; r++)
		{
			new a = grown[r]
			for (new e = g_AdjFirst[a]; e < g_AdjFirst[a + 1]; e++)
			{
				new b = g_Adj[e]
				if (g_Mark[b] == g_Stamp || !seed_ok(b) || floatabs(g_Z[b] - g_Z[s]) > 128.0 || area_size(b) > need || g_InBase[b] || other_spot(i, b))
					continue
				new into, out
				for (new j = g_AdjFirst[b]; j < g_AdjFirst[b + 1]; j++)
				{
					if (g_Mark[g_Adj[j]] == g_Stamp)
						into++
					else
						out++
				}
				new val = out - into
				if (val < bestVal || (val == bestVal && area_size(b) > bestSize))
				{
					best = b
					bestVal = val
					bestSize = area_size(b)
				}
			}
		}
		if (best < 0)
			break
		g_Mark[best] = g_Stamp
		grown[n++] = best
		size += area_size(best)
	}
	// every size it had on the way is a base it could be: the best of them that blocks can close
	new Float:score[MAX_REG]
	size = 0.0
	for (new r = 0; r < n; r++)
	{
		size += area_size(grown[r])
		pocket_of(grown, r + 1)
		score[r] = -1.0
		if (!pocket_openings())
			continue
		score[r] = pocket_score(size, need)
		// (too small for the builders who share it)
		if (size < need * 0.6)
			score[r] += 6.0 * (1.0 - size / (need * 0.6))
	}
	for (new t = 0; t < SPOT_TRIES; t++)
	{
		new best = -1
		for (new r = 0; r < n; r++)
			if (score[r] >= 0.0 && score[r] <= worst && (best < 0 || score[r] < score[best]))
				best = r
		if (best < 0)
			break
		pocket_of(grown, best + 1)
		pocket_openings()
		keep_pocket(g_CandN, score[best])
		// (its openings as they are in the map, not only in the mesh)
		g_S = 0
		g_Act[0] = g_CandN
		new walls, held
		for (new o = 0; o < g_OpN[g_CandN]; o++)
		{
			fit_opening(o)
			if (g_OpWall[g_CandN][o])
				walls++
			else
				held++
		}
		g_Act[0] = -1
		if (walls && walls >= held)
		{
			for (new r = 0; r <= best; r++)
				g_InBase[grown[r]] |= 1 << g_CandN
			g_CandSpot[g_CandN++] = g_SpotNo[i]
			return true
		}
		score[best] = -1.0
	}
	return false
}

// The first n areas grown as the pocket in g_Tmp
pocket_of(const grown[MAX_REG], n)
{
	g_Stamp++
	g_TmpN = n
	for (new r = 0; r < n; r++)
	{
		g_Tmp[r] = grown[r]
		g_Mark[grown[r]] = g_Stamp
	}
}

pocket_center(Float:c[3])
{
	// (the biggest area's middle: always on the mesh, unlike the average of an L-shaped room)
	new best = g_Tmp[0]
	for (new r = 1; r < g_TmpN; r++)
		if (area_size(g_Tmp[r]) > area_size(best))
			best = g_Tmp[r]
	c[0] = (g_X0[best] + g_X1[best]) * 0.5
	c[1] = (g_Y0[best] + g_Y1[best]) * 0.5
	c[2] = g_Z[best]
}

// The opening as built: trimmed to the walls either side, its height (the ceiling, at most
// what no zombie jumps), the floor under it
fit_opening(o)
{
	new k = g_Act[g_S]
	// (a plot's walls stand where they were marked: the map's blocks lying about aren't walls)
	if (g_Plot[k])
		return
	new tr = create_tr2()
	new Float:mid = op_mid(o), Float:p[3], Float:q[3], Float:f
	// floor
	op_point(o, mid, -2.0, p)
	p[2] = g_OpZ[k][o] + 40.0
	q = p
	q[2] -= 120.0
	engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, tr)
	get_tr2(tr, TR_flFraction, f)
	if (f < 1.0)
		g_OpZ[k][o] = p[2] - 120.0 * f
	// ceiling
	op_point(o, mid, -2.0, p)
	p[2] = g_OpZ[k][o] + 8.0
	q = p
	q[2] += 200.0
	engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, tr)
	get_tr2(tr, TR_flFraction, f)
	g_OpTop[k][o] = floatmin(8.0 + 200.0 * f - 4.0, WALL_TOP)
	// sides: along the line at waist height, from the middle out
	if (g_OpWall[k][o])
	{
		for (new side = -1; side <= 1; side += 2)
		{
			new Float:end = side < 0 ? g_OpA0[k][o] - 8.0 : g_OpA1[k][o] + 8.0
			op_point(o, mid, -4.0, p)
			op_point(o, end, -4.0, q)
			p[2] = q[2] = g_OpZ[k][o] + 36.0
			engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, tr)
			get_tr2(tr, TR_flFraction, f)
			if (f < 1.0)
			{
				new Float:at = mid + (end - mid) * f
				if (side < 0)
					g_OpA0[k][o] = floatmax(g_OpA0[k][o], at)
				else
					g_OpA1[k][o] = floatmin(g_OpA1[k][o], at)
			}
		}
		if (g_OpA1[k][o] - g_OpA0[k][o] < 24.0 || g_OpTop[k][o] < 40.0)
			g_OpWall[k][o] = false
	}
	free_tr2(tr)
}

// ===========================================================================
// Rounds
// ===========================================================================

public ev_newround()
{
	if (bb_stop_if_gone())
		return
	g_WallTop = floatclamp(get_pcvar_float(g_pTop), 48.0, 200.0)
	end_build()
	crawl_reset()
	remove_task(TASK_WATCH)
	g_ActN = 0
	arrayset(g_Act, -1, MAX_ACT)
	arrayset(g_Breached, false, MAX_ACT)
	g_Building = false
	botnav_wall(-1, 0)
	arrayset(g_WallMe, false, MAX_AREAS)
	sb_newround()
	if (g_Replan)
	{
		g_Replan = g_Marked = false
		g_CandN = g_SpotN = g_SpotAt = g_SeedAt = g_WallAt = 0
		plan_fresh()
		g_TripOk = false
		arrayset(g_Plot, false, MAX_CAND)
		arrayset(g_InBase, 0, MAX_AREAS)
		g_Plan = 1
		task_plan()
	}
	for (new id = 1; id <= 32; id++)
		reset_bot(id)
	if (g_Brain)
	{
		server_cmd("ls_mode reset")
		if (g_Walls)
			server_cmd("ls_mode wall_clear")
	}
}

// The human bots now, and how many
human_bots(list[32])
{
	new n
	for (new id = 1; id <= MaxClients; id++)
		if (is_user_connected(id) && is_user_bot(id) && get_user_team(id) == USER_HUMAN)
			list[n++] = id
	return n
}

public bb_start_build()
{
	g_BuildAt = get_gametime()
	g_NearN = g_NearOf = 0
	if (!get_pcvar_num(g_pOn))
		return
	// (the peace whatever comes of the plan: without it the builders go for the zombies and crowd at
	// the barrier)
	if (g_Brain)
	{
		server_cmd("ls_mode nobuy 1")
		server_cmd("ls_mode phase peace")
		avoid_teleports()
		if (g_Walls)
			server_cmd("ls_mode wall_clear")
	}
	new t0 = tickcount()
	g_BuildT0 = t0
	start_build()
	if (g_ActN)
		dbg("build start: %d ms of the server's (%d bases)", ms_since(t0), g_ActN)
}

public task_build()
{
	if (bb_build() && !g_ActN && get_pcvar_num(g_pOn))
	{
		g_BuildT0 = tickcount()
		start_build()
		if (g_ActN)
			dbg("build start: %d ms of the server's (%d bases)", ms_since(g_BuildT0), g_ActN)
	}
}

start_build()
{
	// (the places still being picked, a second or two's work - the map's first round can start before
	// that's done, and bots didn't build that round at all: bb_castle_final)
	remove_task(TASK_BUILD)
	if (g_Plan == 0 || g_Plan == 1)
		set_task(0.3, "task_build", TASK_BUILD)
	if (g_Plan != 2 && !(g_Plan < 0 && sb_any()))
		return
	// (the map's plan for the builders: the bot brain gives it out a moment into the round - the round's
	// start reaches both at once, and the base used to be picked before there was one. Waited for up to
	// 2 s when the map has plans)
	new Float:planAt[3], bool:planned = plan_base(planAt)
	if (!planned && plan_maybe() && get_gametime() - g_BuildAt < 2.0)
	{
		set_task(0.3, "task_build", TASK_BUILD)
		return
	}
	// the base: the best one most rounds, now and then one of the others
	new order[MAX_CAND]
	for (new k = 0; k < g_CandN; k++)
		order[k] = k
	for (new i = 0; i < g_CandN; i++)
		for (new j = i + 1; j < g_CandN; j++)
			if (g_CandScore[order[j]] < g_CandScore[order[i]])
			{
				new t = order[i]; order[i] = order[j]; order[j] = t
			}
	new first = 0
	// (Base spots: any of them, not the last round's again)
	new usable = g_CandN
	if (g_Marked)
	{
		usable = 0
		for (new k = 0; k < g_CandN; k++)
			if (!g_CandBad[k])
				order[usable++] = k
		for (new i = usable - 1; i > 0; i--)
		{
			new j = random(i + 1), t = order[i]
			order[i] = order[j]
			order[j] = t
		}
		// (a spot whose hard door doesn't go after the others)
		new nh
		for (new i = 0; i < usable; i++)
			if (!no_hd(order[i]))
			{
				new t = order[nh]; order[nh] = order[i]; order[i] = t
				nh++
			}
		first = usable > 1 && order[0] == g_LastSpot && nh != 1 ? 1 : 0
		g_LastSpot = order[first]
	}
	else
	{
		// (nor one nobody gets into; the ones with the blocks close by first - one without only when
		// that's all there is)
		// (and a base whose hard door doesn't go only after the supplied ones where it does)
		usable = 0
		new sorted[MAX_CAND]
		for (new pass = 0; pass < 3; pass++)
			for (new i = 0; i < g_CandN; i++)
				if (!g_CandBad[order[i]] && (pass == 2 ? !supplied(order[i]) : (supplied(order[i]) && no_hd(order[i]) == (pass == 1))))
					sorted[usable++] = order[i]
		for (new i = 0; i < usable; i++)
			order[i] = sorted[i]
		new good
		while (good < usable && supplied(order[good]) && !no_hd(order[good]))
			good++
		// (which of the good ones: drawn by score - the best most often, one nearly as good often, a clearly worse one
		// now and then - and last round's at half its weight. It was the best three rounds in five, the next only
		// when within 8 of it: on most maps the same base every round)
		first = 0
		if (good > 1)
		{
			new Float:w[MAX_CAND], Float:sum = 0.0
			for (new i = 0; i < good; i++)
			{
				w[i] = floatpower(2.718, -(g_CandScore[order[i]] - g_CandScore[order[0]]) / 10.0)
				if (order[i] == g_LastAuto)
					w[i] *= 0.5
				sum += w[i]
			}
			new Float:pick = random_float(0.0, sum)
			for (first = 0; first < good - 1; first++)
			{
				pick -= w[first]
				if (pick <= 0.0)
					break
			}
		}
		g_LastAuto = usable ? order[first] : -1
	}
	g_ActN = usable ? 1 : 0
	arrayset(g_Act, -1, MAX_ACT)
	g_Act[0] = usable ? order[first] : -1
	// (test: gm_botbuild_test_base N - that base, if it's one of the usable ones)
	new tb = get_cvar_num("gm_botbuild_test_base")
	for (new i = 0; i < usable && tb >= 0; i++)
		if (order[i] == tb)
			g_Act[0] = tb
	// (the map's plan for the builders, if the bot brain gave one out: the base nearest where it says)
	if (usable && planned)
	{
		new Float:bd = 900.0
		for (new i = 0; i < usable; i++)
		{
			new Float:d = get_distance_f(g_Center[order[i]], planAt)
			if (d < bd)
			{
				bd = d
				g_Act[0] = order[i]
			}
		}
		log_amx("[botbuild] the plan's base: %s", bd < 900.0 ? "taken" : "no base near it")
	}
	// a big team splits up: a second base (the best of the others, well away from the first),
	// each with its own builders, as a full pub ends up with two or three camps. With a cap on
	// builders a base (gm_botbuild_per_base), as many bases as that takes, each well away from the rest
	new bots[32]
	new nb = human_bots(bots)
	new want = bases_wanted(nb), per = get_pcvar_num(g_pPerBase), share = max(1, (nb + want - 1) / want)
	if (want > 1 && usable > 1 && g_ActN)
	{
		// (ones whose hard door goes; one where it doesn't only when there's no such place)
		for (new i = 0; i < usable * 2 && g_ActN < want; i++)
		{
			new k = order[i % usable]
			if (act_has(k) || no_hd(k) != (i >= usable))
				continue
			// (a much worse place than the first: all of them build the one, as people crowd into the good base;
			// nor one without the blocks close by. A cap on builders a base wants the bases whatever their score)
			if (!g_Marked && ((per <= 0 && g_CandScore[k] > floatmax(20.0, g_CandScore[g_Act[0]] + 6.0)) || !supplied(k)))
				continue
			// (nor when either needs more blocks than its share of the team puts in)
			if (!g_Marked && (g_CandBlocks[k] > 4.0 * float(max(share, 2)) || (per <= 0 && g_CandBlocks[g_Act[0]] > 4.0 * nb / 2)))
				continue
			new apart = -1
			if (!g_Marked)
				for (new s = 0; s < g_ActN && apart < 0; s++)
					if (get_distance_f(g_Center[k], g_Center[g_Act[s]]) <= 350.0 || !gets_past(g_Act[s], k) || !gets_past(k, g_Act[s]))
						apart = s
			if (apart < 0)
				g_Act[g_ActN++] = k
			else
				dbg("base %d of %d: not %d (%.0f from %d, gets past %d %d)", g_ActN + 1, want, k, get_distance_f(g_Center[k], g_Center[g_Act[apart]]), g_Act[apart],
					gets_past(g_Act[apart], k), gets_past(k, g_Act[apart]))
		}
	}
	new tPick = tickcount()
	// (a saved base for this map comes before the Base spots and the bots' own places)
	sb_take(nb, order, usable, want)
	// (or a tower: one base, its builders' own, when the draw says so and there's room for one)
	tw_reset()
	// (its first base: a big team's others are built with walls as before - castle's and inferno's 8 builders split in two)
	if (g_ActN >= 1 && !sb_is(g_Act[0]) && get_pcvar_num(g_pHard) && door_draw(true) == DK_TOWER)
	{
		// (the base drawn, else the next of the good ones a tower fits at - the biggest top first wherever it fits)
		new each = max(1, (nb + g_ActN - 1) / g_ActN), ks[MAX_CAND], nk
		ks[nk++] = g_Act[0]
		for (new i = 0; i < usable && nk < MAX_CAND; i++)
			if (!act_has(order[i]))
				ks[nk++] = order[i]
		new k = tw_plan(ks, nk, each)
		new bool:fits = k >= 0
		if (fits)
		{
			g_SbBase[0] = TW_I
			g_Act[0] = SBK
			g_TwSlot = 0
			// (the base's place: the tower's middle on the floor, for the bots' own code that goes by it)
			vec_copy(g_SbIn[TW_I], g_Center[SBK])
		}
	}
	blocks_off()
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		start_slot()
		// (one nobody gets into: another, else one base fewer)
		for (new i = 0; i < usable && !sb_is(g_Act[g_S]) && g_CandBad[g_Act[g_S]]; i++)
		{
			if (g_CandBad[order[i]] || act_has(order[i]))
				continue
			g_Act[g_S] = order[i]
			start_slot()
		}
		if (!sb_is(g_Act[g_S]) && g_CandBad[g_Act[g_S]])
		{
			// (the ones after it move up a slot)
			for (new s = g_S; s < g_ActN - 1; s++)
				g_Act[s] = g_Act[s + 1]
			g_Act[--g_ActN] = -1
			g_S--
			continue
		}
		g_Reached[g_S] = false
		if (g_Marked && !sb_is(g_Act[g_S]))
			log_amx("[botbuild] building base %d, at Base spot %d", g_Act[g_S], g_CandSpot[g_Act[g_S]])
	}

	blocks_on()
	if (!g_ActN)
		return
	new tSlots = tickcount()
	collect_blocks()
	// (a marked base needs every block's walk from it now; else the first few now, the rest over the next ticks)
	spots_step(g_Marked ? g_BN : 48)
	new tBlocks = tickcount()
	sb_blocks()
	hd_reserve()
	gates_start()
	new tHard = tickcount()
	// (a marked base can be anywhere, upstairs from the blocks too: how far they really are)
	if (g_Marked)
		for (new sl = 0; sl < g_ActN; sl++)
		{
			new Float:from[3]
			vec_copy(g_Center[g_Act[sl]], from)
			from[2] += 8.0
			botnav_flood(0, from)
			for (new b = 0; b < g_BN; b++)
				g_BFar[sl][b] = botnav_flood_dist(0, botnav_area_at(g_BFetch[b]))
		}
	new Float:secs = g_pBuildTime ? get_pcvar_float(g_pBuildTime) : 90.0
	g_BuildEnd = g_BuildAt + secs
	g_Building = true
	// (the bots dealt out to the bases in turn, from a random start: about half each - or up to the cap
	// a base, the rest to the base nearest them)
	new deal = random(max(1, g_ActN)), count[MAX_ACT]
	for (new i = nb - 1; i > 0; i--)
	{
		new j = random(i + 1), t = bots[i]
		bots[i] = bots[j]
		bots[j] = t
	}
	for (new id = 1; id <= MaxClients; id++)
	{
		if (g_Waiting[id] && g_Brain)
			server_cmd("ls_mode goal_clear %d", id)
		reset_bot(id)
	}
	for (new i = 0; i < nb; i++)
	{
		new id = bots[i]
		g_BotBase[id] = g_ActN > 1 ? (i + deal) % g_ActN : 0
		if (per > 0 && g_ActN > 1 && i >= per * g_ActN)
			g_BotBase[id] = nearest_slot(id)
		count[g_BotBase[id]]++
	}
	for (new i = 0; i < nb; i++)
	{
		new id = bots[i]
		set_builder(id)
		// (a base that takes about all the blocks the camp can put in: nobody slacks this round)
		new k = g_Act[g_BotBase[id]]
		if (k >= 0 && g_CandBlocks[k] > 5.0 * count[g_BotBase[id]])
			g_Quota[id] = max(g_Quota[id], 9)
	}
	// each base's sealer: its best builder (not a lazy one) stays at the walls - takes what the
	// others fetch and puts it in, fills the gaps and checks the walls at the end; the others fetch
	for (new sl = 0; sl < g_ActN; sl++)
	{
		g_Sealer[sl] = 0
		new Float:best = -1.0
		for (new i = 0; i < nb; i++)
		{
			new id = bots[i]
			if (g_BotBase[id] != sl || g_Style[id] == S_LAZY)
				continue
			new Float:v = float(bot_skill(id)) * 2.0 + (g_Style[id] == S_WORKER ? 2.0 : 0.0) + random_float(0.0, 1.5)
			if (v > best)
			{
				best = v
				g_Sealer[sl] = id
			}
		}
		// (only with someone to fetch for it)
		new mates
		for (new i = 0; i < nb; i++)
			if (g_BotBase[bots[i]] == sl && bots[i] != g_Sealer[sl] && g_Style[bots[i]] != S_LAZY)
				mates++
		if (!mates)
			g_Sealer[sl] = 0
		if (g_Sealer[sl])
		{
			g_Quota[g_Sealer[sl]] = 99
			g_Jit[g_Sealer[sl]] = 0.5
		}
	}
	team_up(bots, nb)
	dbg("build start's parts: picking %d ms, the bases %d, the blocks %d, saved and hard doors %d, the rest %d", ms_since(g_BuildT0) - ms_since(tPick), ms_since(tPick) - ms_since(tSlots),
		ms_since(tSlots) - ms_since(tBlocks), ms_since(tBlocks) - ms_since(tHard), ms_since(tHard))
	arrayset(g_Stat, 0, ST_COUNT)
	arrayset(g_Loiter, 0, L_COUNT)
	remove_task(TASK_CHECK)
	set_task(2.0, "task_check", TASK_CHECK, _, _, "b")
	dbg("build: %d base(s) (%d, %d, %d, %d), %d builders, %d blocks, sealers %d %d %d %d", g_ActN, g_Act[0], g_Act[1], g_Act[2], g_Act[3], nb, g_BN,
		g_Sealer[0], g_Sealer[1], g_Sealer[2], g_Sealer[3])
	if (per > 0)
		log_amx("[botbuild] at most %d builders a base: %d base(s) for %d builders (%d, %d, %d, %d, %d, %d)", per, g_ActN, nb,
			count[0], count[1], count[2], count[3], count[4], count[5])
	if (get_pcvar_num(g_pDebug))
		for (new sl = 0; sl < g_ActN; sl++)
		{
			// (the blocks within a walk of the base, and what it needs)
			new n[5], Float:from[3]
			vec_copy(g_Center[g_Act[sl]], from)
			from[2] += 8.0
			botnav_flood(0, from)
			for (new b = 0; b < g_BN; b++)
			{
				new Float:c[3]
				block_center(b, c)
				new Float:d = botnav_flood_dist(0, botnav_area_at(c))
				n[d < 0.0 ? 4 : d < 400.0 ? 0 : d < 800.0 ? 1 : d < 1200.0 ? 2 : 3]++
			}
			dbg("build: base %d needs about %.0f blocks; blocks a walk of under 400: %d, 800: %d, 1200: %d, further %d, no way %d",
				g_Act[sl], g_CandBlocks[g_Act[sl]], n[0], n[1], n[2], n[3], n[4])
		}
}

// How many bases this many bot builders build: one, two for a big team (gm_botbuild_split), or with a cap a
// base (gm_botbuild_per_base) as many as that takes
bases_wanted(nb)
{
	new per = get_pcvar_num(g_pPerBase)
	if (per > 0)
		return clamp((nb + per - 1) / per, 1, MAX_ACT)
	return nb >= get_pcvar_num(g_pSplit) ? 2 : 1
}

// Whether candidate k is one of this round's bases
bool:act_has(k)
{
	for (new s = 0; s < g_ActN; s++)
		if (g_Act[s] == k)
			return true
	return false
}

// A builder that came in after the build started: the base with the fewest builders - all at the cap a base: the
// nearest. Every base keeps its way in open (the door, a hard door's way over), so it walks into whichever
join_base(id)
{
	new at[MAX_ACT], fewest
	for (new p = 1; p <= MaxClients; p++)
		if (p != id && human_bot(p) && g_BotBase[p] < g_ActN)
			at[g_BotBase[p]]++
	for (new s = 1; s < g_ActN; s++)
		if (at[s] < at[fewest])
			fewest = s
	new per = get_pcvar_num(g_pPerBase)
	g_BotBase[id] = per > 0 && at[fewest] >= per ? nearest_slot(id) : fewest
	set_builder(id)
}

// The base nearest a bot (its slot)
nearest_slot(id)
{
	new Float:me[3], best, Float:near = 999999.0
	pev(id, pev_origin, me)
	for (new s = 0; s < g_ActN; s++)
	{
		new Float:d = get_distance_f(me, g_Center[g_Act[s]])
		if (d < near)
		{
			near = d
			best = s
		}
	}
	return best
}

// Whether the builders get to base k with base w walled up (a base that fills a passage cuts off all
// that's behind it)
bool:gets_past(w, k)
{
	static queue[MAX_AREAS]
	new head, tail, start = botnav_area_at(g_HSpawn), Float:c[3]
	if (start < 0 || start >= g_AN)
		return true
	g_Stamp++
	// (the walls stand out from its floor a bit)
	for (new a = 0; a < g_AN; a++)
	{
		c[0] = (g_X0[a] + g_X1[a]) * 0.5
		c[1] = (g_Y0[a] + g_Y1[a]) * 0.5
		c[2] = g_Z[a] + 36.0
		// (a plot's walls: the areas wholly in it)
		new bool:walled = g_Plot[w] ? (g_X0[a] > g_PlotLo[w][0] - 48.0 && g_X1[a] < g_PlotHi[w][0] + 48.0 && g_Y0[a] > g_PlotLo[w][1] - 48.0
			&& g_Y1[a] < g_PlotHi[w][1] + 48.0 && floatabs(g_Z[a] - g_Center[w][2]) < 100.0) : ((g_InBase[a] & (1 << w)) != 0 || on_floor(w, c, 48.0))
		if (walled || (g_Trig[a] && !g_Lift[a]))
			g_Mark[a] = g_Stamp
	}
	g_Mark[start] = g_Stamp
	queue[tail++] = start
	while (head < tail)
	{
		new a = queue[head++]
		c[0] = (g_X0[a] + g_X1[a]) * 0.5
		c[1] = (g_Y0[a] + g_Y1[a]) * 0.5
		c[2] = g_Z[a] + 36.0
		if ((g_InBase[a] & (1 << k)) || (g_Plot[k] && g_X0[a] < g_PlotHi[k][0] && g_X1[a] > g_PlotLo[k][0] && g_Y0[a] < g_PlotHi[k][1]
			&& g_Y1[a] > g_PlotLo[k][1] && floatabs(g_Z[a] - g_Center[k][2]) < 100.0))
			return true
		for (new i = g_AdjFirst[a]; i < g_AdjFirst[a + 1]; i++)
		{
			new b = g_Adj[i]
			if (g_Mark[b] == g_Stamp)
				continue
			g_Mark[b] = g_Stamp
			queue[tail++] = b
		}
	}
	return false
}

// What kind of builder a bot is this round: what it means to put in (the lazy stop there, the others
// keep on while their base has a gap - pick_job) and how neatly
set_builder(id)
{
	// (who it is: the good build more and cleaner, newbies less and messier - never a heap; the careful are tidier
	// than their skill, the tilty and the rushers less so)
	new skill = bot_skill(id), temper = 1, style = -1
	if (LibraryExists("gm_people", LibType_Library))
	{
		temper = people_get(id, "temper")
		style = people_get(id, "style")
	}
	if (g_Style[id] < 0)
	{
		static const WORK[4] = { 25, 45, 60, 75 }
		static const HELP[4] = { 45, 35, 30, 25 }
		new s = random_num(1, 100)
		g_Style[id] = s <= WORK[skill] ? S_WORKER : s <= WORK[skill] + HELP[skill] ? S_HELPER : S_LAZY
	}
	g_Quota[id] = g_Style[id] == S_WORKER ? random_num(8, 12) : g_Style[id] == S_HELPER ? random_num(5, 8) : random_num(1, 3)
	static const Float:JIT[4] = { 4.0, 2.0, 1.0, 0.5 }
	static const Float:BED[4] = { 16.0, 10.0, 6.0, 4.0 }
	static const Float:NEAT[4] = { 0.25, 0.55, 0.85, 1.0 }
	g_Jit[id] = JIT[skill]
	g_Bed[id] = BED[skill]
	g_Neat[id] = NEAT[skill]
	if (style == 3)
	{
		g_Bed[id] = floatmax(4.0, g_Bed[id] - 3.0)
		g_Neat[id] = floatmin(1.0, g_Neat[id] + 0.2)
		g_Jit[id] *= 0.6
	}
	else if (temper == 2 || style == 0)
	{
		g_Bed[id] = floatmin(20.0, g_Bed[id] + 4.0)
		g_Neat[id] *= 0.7
		g_Jit[id] *= 1.4
	}
	if (g_Style[id] == S_LAZY)
		g_Jit[id] = floatmin(6.0, g_Jit[id] * 1.5)
	// (a moment to look around first, as people do)
	g_NextJob[id] = get_gametime() + random_float(0.5, 3.0)
}

// How good a player the bot is (gm_people: 0 newbie - 3 pro; 1 without it), and who it is
// (0 regular, 1 drifter, 2 admin, 3 clan, 4 mostly afk)
bot_skill(id)
{
	if (LibraryExists("gm_people", LibType_Library))
	{
		new v = people_get(id, "skill")
		if (v >= 0)
			return clamp(v, 0, 3)
	}
	return 1
}

bot_role(id)
{
	if (LibraryExists("gm_people", LibType_Library))
	{
		new v = people_get(id, "role")
		if (v >= 0)
			return v
	}
	return 1
}

// A base for this round, in slot g_S: its openings fitted, its door, its wall plan
// Whether the floor is level across opening o of base k (slot g_S) at its middle, as a hard door needs it
// (each side's floor looked for from that side's own height: the base's floor can be well under the
// opening's)
bool:op_level(k, o)
{
	new Float:mid = (g_OpA0[k][o] + g_OpA1[k][o]) * 0.5, Float:p[3], Float:q[3], Float:f, Float:z[2]
	for (new side = 0; side < 2; side++)
	{
		op_point(o, mid, side ? 48.0 : -76.0, p)
		p[2] = (side ? g_Center[k][2] : g_OpZ[k][o]) + 48.0
		vec_copy(p, q)
		q[2] -= 160.0
		engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HEAD, 0, 0)
		get_tr2(0, TR_flFraction, f)
		if (get_tr2(0, TR_StartSolid) || get_tr2(0, TR_AllSolid) || f >= 1.0)
			return false
		z[side] = p[2] - 160.0 * f
	}
	return floatabs(z[0] - z[1]) <= 24.0
}

start_slot()
{
	new k = g_Act[g_S]
	hd_reset(g_S)
	arrayset(_:g_OutD[g_S], 0, MAX_OPEN)
	for (new o = 0; o < MAX_OPEN; o++)
		arrayset(_:g_OutC[g_S][o], 0, CELLS)
	if (sb_slot())
		return
	g_OpN[k] = g_OpN0[k]
	for (new o = 0; o < g_OpN[k]; o++)
	{
		fit_opening(o)
		g_Workers[g_S][o] = 0
		g_Sealed[g_S][o] = false
	}
	g_BreachUntil[g_S] = 0.0
	g_FrostAt[g_S] = 0.0
	// the door: the walled opening nearest the builders' spawn keeps a gap a player wide - one with the
	// floor level across it first, where a hard door can go (inferno's second camp had its door at a step
	// down into the base, never got a hard door, and held round after round with the balance at its ends)
	g_DoorOp[g_S] = -1
	// (the blocks are off for this already: start_build)
	new bool:lvl[MAX_OPEN], bool:bestLvl
	for (new o = 0; o < g_OpN[k]; o++)
		lvl[o] = g_OpWall[k][o] && op_level(k, o)
	for (new o = 0; o < g_OpN[k]; o++)
		if (g_OpWall[k][o] && (g_DoorOp[g_S] < 0 || (lvl[o] && !bestLvl) || (lvl[o] == bestLvl && g_OpOutD[k][o] < g_OpOutD[k][g_DoorOp[g_S]])))
		{
			g_DoorOp[g_S] = o
			bestLvl = lvl[o]
		}
	if (g_DoorOp[g_S] >= 0)
		dbg("base %d: its door in opening %d (%s)", k, g_DoorOp[g_S], bestLvl ? "level, a hard door can go" : "no level opening: no hard door")
	for (new o = 0; o < g_OpN[k]; o++)
	{
		g_Cells[g_S][o] = g_OpWall[k][o] ? min(CELLS, floatround((g_OpA1[k][o] - g_OpA0[k][o]) / CELL, floatround_ceil)) : 0
		for (new c = 0; c < g_Cells[g_S][o]; c++)
		{
			// (inside the map's own wall - a wall's end runs into it - there's nothing to build: a block
			// put there all went into the wall)
			new Float:p[3]
			op_point(o, g_OpA0[k][o] + (c + 0.5) * CELL, -8.0, p)
			p[2] = g_OpZ[k][o] + 24.0
			engfunc(EngFunc_TraceLine, p, p, IGNORE_MONSTERS, 0, 0)
			g_H[g_S][o][c] = get_tr2(0, TR_StartSolid) && get_tr2(0, TR_pHit) <= 0 ? g_OpTop[k][o] : 0.0
		}
	}
	g_DoorBots[g_S] = 0
	if (g_DoorOp[g_S] >= 0)
	{
		// (in the middle, or a little off it - people don't measure)
		new o = g_DoorOp[g_S]
		new Float:w = g_OpA1[k][o] - g_OpA0[k][o]
		new Float:dc = w * 0.5 + random_float(-0.2, 0.2) * floatmax(0.0, w - DOOR_W - 32.0)
		// (a plot's at the wall's end, one long block closing the rest: the end that runs into the map's
		// wall - at the corner with the next wall the zombies walked round the hard door's sill, the way
		// in on aztec in 4 rounds of 9 lost. With no map's wall at either end, in the middle)
		if (g_Plot[k])
		{
			new cells = g_Cells[g_S][o], a = 0, z = 0
			while (a < cells && g_H[g_S][o][a] >= g_OpTop[k][o])
				a++
			while (z < cells && g_H[g_S][o][cells - 1 - z] >= g_OpTop[k][o])
				z++
			if (z > 0 && z < cells)
				dc = (cells - z) * CELL - DOOR_W * 0.5
			else if (a > 0 && a < cells)
				dc = a * CELL + DOOR_W * 0.5
			else
				dc = w * 0.5
		}
		for (new c = 0; c < g_Cells[g_S][o]; c++)
		{
			new Float:c0 = c * CELL, Float:c1 = c0 + CELL
			if (c1 > dc - DOOR_W * 0.5 && c0 < dc + DOOR_W * 0.5)
				g_H[g_S][o][c] = -1.0
		}
	}
	if (!g_Plot[k] && !fit_door())
	{
		g_CandBad[k] = true
		log_amx("[botbuild] base %d can't be got into: not used", k)
	}
	// the inner layers: once every wall is up, second walls right behind them - the door's first (with
	// its gap: the way in twice as long, one zombie wide), then the ones the zombies reach first
	new n0 = g_OpN[k]
	arrayset(g_InnerOf[g_S], -1, MAX_OPEN)
	for (new o = 0; o < MAX_OPEN; o++)
		g_OpClr[g_S][o] = -1.0
	// (Sometimes goes with the balance: fewer layered bases where the builders win most rounds, more where the zombies do -
	// inferno, its damage at its floor, had the builders win 20 rounds in 24 with half its bases layered. Never and Always
	// are what they say)
	new Float:lay = float(get_pcvar_num(g_pLayered))
	if (lay > 0.0 && lay < 100.0 && get_pcvar_num(g_pAdapt))
		lay *= g_AdRate > 0.55 ? floatmax(0.0, (0.75 - g_AdRate) / 0.2) : g_AdRate < 0.45 ? 1.0 + (0.45 - g_AdRate) / 0.2 : 1.0
	new layers = random_float(0.0, 100.0) < lay ? MAX_OPEN : MAX_LAYERS
	// (a plot: one layer more, the door's, and only on a layered round - its floor is a player's room for each builder)
	if (g_Plot[k])
	{
		if (layers <= MAX_LAYERS)
			return
		layers = 1
	}
	if (layers != MAX_LAYERS)
		log_amx("[botbuild] base %d this round: layered (%s)", k, g_Plot[k] ? "a second wall behind the door's" : "a second wall behind every walled opening")
	for (new l = 0; l < layers && g_OpN[k] < MAX_OPEN; l++)
	{
		new src = -1, Float:nearest = 9999999.0
		for (new o = 0; o < n0; o++)
		{
			// (nor behind a wall that's laid inside its line - op_clear: the room behind it is the wall's)
			if (!g_OpWall[k][o] || g_InnerOf[g_S][o] >= 0 || op_clear(o) < 66.0 + 64.0)
				continue
			new Float:p[3]
			op_point(o, op_mid(o), -64.0, p)
			new a = botnav_area_at(p)
			new Float:dz = o == g_DoorOp[g_S] ? -2.0 : (a >= 0 && a < g_AN && g_DZ[a] >= 0.0) ? g_DZ[a] : 99999.0
			if (dz < nearest)
			{
				nearest = dz
				src = o
			}
		}
		if (src < 0)
			break
		new n = g_OpN[k]++
		g_OpAxis[k][n] = g_OpAxis[k][src]; g_OpIn[k][n] = g_OpIn[k][src]; g_OpLine[k][n] = g_OpLine[k][src]
		g_OpA0[k][n] = g_OpA0[k][src]; g_OpA1[k][n] = g_OpA1[k][src]; g_OpZ[k][n] = g_OpZ[k][src]
		g_OpTop[k][n] = g_OpTop[k][src]; g_OpWall[k][n] = true; g_OpOutD[k][n] = g_OpOutD[k][src]
		g_OpInner[k][n] = true
		g_Cells[g_S][n] = g_Cells[g_S][src]
		for (new c = 0; c < g_Cells[g_S][n]; c++)
			g_H[g_S][n][c] = g_H[g_S][src][c]
		g_Workers[g_S][n] = 0
		g_Sealed[g_S][n] = false
		g_InnerOf[g_S][src] = n
	}
}

// Every outer wall of this base up (nothing left to put in but the inner layer)
bool:outer_done()
{
	new k = g_Act[g_S]
	if ((sb_is(k) && sb_left(g_S)) || hd_due(get_gametime()))
		return false
	for (new o = 0; o < g_OpN[k]; o++)
		if (!g_OpInner[k][o] && op_need(o))
			return false
	return true
}

public bb_start_prep()
{
	end_build()
	if (!g_ActN)
		return
	// (round the bases on the way to their own: through one, they ran into its walls. A base's floor: once on it, across
	// it is free - a builder in walks to a spot in it, not out round its walls and in again)
	for (new s = 0; s < g_ActN; s++)
		for (new i = 0; i < g_RegN[g_Act[s]]; i++)
			botnav_wall(g_Reg[g_Act[s]][i], 2)
	// (nor over the tops of blocks that aren't there any more)
	for (new a = 0; a < g_AN; a++)
		if (g_Trig[a] && !g_Lift[a])
			botnav_wall(a, 1)
	arrayset(g_RpWho, 0, MAX_ACT)
	arrayset(g_RpFails, 0, 33)
	arrayset(g_PutIn, false, 33)
	arrayset(g_WasIn, false, 33)
	arrayset(g_ReWalk, 0.0, 33)
	arrayset(g_PushUntil, 0.0, 33)
	g_OutAgain = 0
	g_PrepAt = get_gametime()
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		hd_finish()
		clear_door()
		lane_dbg()
	}
	tell_walls()
	report_build("prep")
	check_spots()
	// (Base Builder put every builder back at the spawn: in to their spots now - the door's
	// holders picked first, the best of each base's builders)
	pick_door_holders()
	for (new id = 1; id <= MaxClients; id++)
		if (human_bot(id))
			set_task(random_float(0.2, 1.5), "task_defend", id)
}

// A Base spot no builder got to in the whole build time (a climb bots can't do, whatever the mesh
// says): not used again on this map. None left: the bots pick, from the next round
check_spots()
{
	if (!g_Marked || !g_Stat[ST_TRIP])
		return
	new left
	for (new sl = 0; sl < g_ActN; sl++)
	{
		if (sb_is(g_Act[sl]) || g_Reached[sl] || g_CandBad[g_Act[sl]])
			continue
		g_CandBad[g_Act[sl]] = true
		log_amx("[botbuild] Base spot %d left out from now on: none of the builders got there", g_CandSpot[g_Act[sl]])
	}
	for (new k = 0; k < g_CandN; k++)
		if (!g_CandBad[k])
			left++
	if (left)
		return
	log_amx("[botbuild] none of the map's Base spots can be used: bots pick their own places")
	g_Replan = true
}

// Every block a bot has put in linked into the world again where it is: a block the world lost track of - its model
// there, a player's box going through it - let zombies drop through a tower's stair (the blocks under others: a stair
// column's lower blocks were walked through to the one at the bottom). A player's blocks are the game's own business
relink_blocks()
{
	new Float:o[3], n
	for (new b = 0; b < g_BN; b++)
	{
		new e = g_BEnt[b]
		if (!pev_valid(e) || pev(e, pev_solid) != SOLID_BSP || pev(e, pev_iuser3))
			continue
		pev(e, pev_origin, o)
		engfunc(EngFunc_SetOrigin, e, o)
		n++
	}
	return n
}

public task_relink()
{
	if (bb_game() || bb_prep())
		relink_blocks()
}

new bool:g_TestAway, bool:g_TestHold
public test_away()
{
	// (every builder off to the far end of the map from its base, by its keys: the zombies' ways in left to them)
	for (new s = 0; s < g_ActN; s++)
	{
		new Float:from[3], Float:far[3]
		vec_copy(g_Center[g_Act[s]], from)
		botnav_flood(5, from)
		if (botnav_farthest(5, far) < 0)
			continue
		for (new id = 1; id <= MaxClients; id++)
			if (human_bot(id) && g_BotBase[id] == s)
			{
				g_EscAt[id] = get_gametime()
				pev(id, pev_origin, g_EscFrom[id])
				botnav_stop(id)
				server_cmd("ls_mode goal_clear %d", id)
				server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 99 0 120", id, far[0], far[1], far[2])
				esc_start(id, far, 30.0)
			}
	}
}

public bb_start_release()
{
	if (g_Brain)
		server_cmd("ls_mode phase fight")
	g_ReleaseAt = get_gametime()
	new bots[32]
	new nb = human_bots(bots), in
	for (new i = 0; i < nb; i++)
	{
		g_S = g_BotBase[bots[i]] < g_ActN ? g_BotBase[bots[i]] : 0
		if (g_ActN && inside(bots[i]))
			in++
	}
	log_amx("[botbuild] release: %d human bots, %d in their base (%d still out at the prep's end), %d of %d looks by the barrier in build and prep, %d base(s); %d time(s) out again in the prep and walked back in",
		nb, in, g_LastResort, g_NearN, g_NearOf, g_ActN, g_OutAgain)
	g_LastResort = 0
	g_OutAgain = 0
	tw_holes_note()
	// (test only, gm_botbuild_test_away 1: the builders leave their bases at the release - the zombies' ways in uncontested)
	g_TestAway = get_cvar_num("gm_botbuild_test_away") == 1 || get_cvar_num("gm_botbuild_test_away") == 2
	if (g_TestAway)
		set_task(1.0, "test_away")
	g_TestHold = get_cvar_num("gm_botbuild_test_away") == 3
	relink_blocks()
	remove_task(TASK_RELINK)
	set_task(2.0, "task_relink", TASK_RELINK, _, _, "b")
	if (g_XState == 0 && g_AN > 0)
	{
		g_XState = 1
		g_XArea = g_XN = 0
		set_task(0.5, "task_cross", TASK_CROSS)
	}
	if (!g_ActN)
		return
	tell_walls()
	report_build("release")
	set_task(12.0, "task_watch", TASK_WATCH)
	set_task(40.0, "task_watch", TASK_WATCH)
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || !is_user_bot(id))
			continue
		if (get_user_team(id) == USER_ZOMBIE)
			zombie_spawned(id)
		else
		{
			// (waited in its base, held still: the brain has it now - but on a tower it's held on: tw_hold)
			if (botnav_status(id) == BN_HOLD && !(g_TwSlot >= 0 && g_BotBase[id] == g_TwSlot))
				botnav_stop(id)
			// (one on a tower is held where it stands on top: no goal to walk to)
			if (!(g_TwSlot >= 0 && g_BotBase[id] == g_TwSlot && tw_on(id)))
				task_defend(id)
		}
		// (the shop opens with the fight: what each would get, a moment apart)
		remove_task(id + TASK_SHOP)
		set_task(random_float(1.0, 6.0), "task_shop", id + TASK_SHOP)
	}
}

public bb_spawned(id, first)
{
	#pragma unused first
	if (!is_user_bot(id))
		return
	// (killed while building, or put back at the spawn: whatever it was doing is off)
	g_S = g_BotBase[id]
	if (g_Task[id] == T_FETCH || g_Task[id] == T_CARRY)
		dbg("%d: back at the spawn while %s block %d", id, g_Task[id] == T_FETCH ? "fetching" : "carrying", g_TBlk[id] >= 0 ? g_BEnt[g_TBlk[id]] : 0)
	drop_block(id, false)
	if (g_TBlk[id] >= 0 || g_TOp[id] >= 0)
		give_up(id, false)
	g_Task[id] = T_NONE
	g_DoorHold[id] = false
	g_WasIn[id] = false
	// (what it had bought died with it)
	g_Bought[id] = 0
	if (!g_Brain)
		return
	// (its goals from before are off too: Base Builder swaps the teams, and a builder's defend
	// at the base outranked the go_hold it got as a zombie - zombies stood in the builders' spots)
	server_cmd("ls_mode goal_clear %d", id)
	if (get_user_team(id) == USER_ZOMBIE)
	{
		server_cmd("ls_mode role %d zombie", id)
		if (bb_game())
		{
			zombie_spawned(id)
			remove_task(id + TASK_SHOP)
			set_task(random_float(1.0, 4.0), "task_shop", id + TASK_SHOP)
		}
	}
	else
	{
		server_cmd("ls_mode role %d -", id)
		if (g_ActN && (bb_prep() || bb_game()))
			set_task(random_float(0.3, 1.2), "task_defend", id)
	}
}

// How the round went, in the server log (who was left as last counted: Base Builder has swapped the
// teams by the time it says the round's over)
// An even fight between the bots, whatever the map's like: how hard the bot builders hit the bot
// zombies goes by how the round went (from the mode's own setting each map; nobody else's damage)
adapt(bool:won)
{
	static pDmg
	if (!pDmg)
		pDmg = get_cvar_pointer("bb_bot_damage")
	if (!pDmg || !get_pcvar_num(g_pAdapt) || !g_ActN)
		return
	// one balance, two levers in turn. The builders hold too easily: their damage down first, the
	// hard doors' tries up only once it's as low as it goes. The zombies win too easily: the tries down
	// first, the damage up only once they're as low as they go (castle kept tries at 12 while it lost
	// round after round - they only came down with the damage under 1.5)
	// (every round one step, up for a zombie win, down for a builder win, however close it was: steps of
	// different sizes settle where they balance, not at half - aztec held one win in four that way, street
	// one in three)
	// How big the step is: a gain that grows while the map stays on one side of even and halves when it
	// crosses over. What it replaced - small steps once a map had played a lot, full ones while the last
	// twelve rounds were lopsided - overshot: the window kept saying "lopsided" for rounds after the setting
	// had crossed, castle's damage went 0.64 -> 1.42 in nine rounds and its builders won 33% of 48 rounds,
	// then 60% of the next 48. "Which side": a smoothed rate (each round counting an eighth) outside 38-62%
	g_AdRecent = ((g_AdRecent << 1) | (won ? 1 : 0)) & 4095
	if (g_AdSeen < 12)
		g_AdSeen++
	g_AdRate += 0.125 * ((won ? 1.0 : 0.0) - g_AdRate)
	new side = g_AdRate > 0.62 ? 1 : g_AdRate < 0.38 ? -1 : 0
	// (on its way back toward even - the rate 0.06 off its furthest on this side - the gain comes down already,
	// not only once it's crossed: the smoothed rate lags some eight rounds, and castle's damage, its gain at
	// the top the whole way, went on climbing to 1.8-2.0 where 1.2-1.3 was even, then the builders won 64%)
	if (side && side == g_AdSide)
	{
		if ((side < 0 && g_AdRate > g_AdExt + 0.06) || (side > 0 && g_AdRate < g_AdExt - 0.06))
		{
			g_AdGain = floatmax(0.25, g_AdGain * 0.7)
			g_AdExt = g_AdRate
		}
		else
			g_AdGain = floatmin(1.0, g_AdGain * 1.15)
		g_AdExt = side < 0 ? floatmin(g_AdExt, g_AdRate) : floatmax(g_AdExt, g_AdRate)
	}
	else if (side && g_AdSide && side != g_AdSide)
	{
		g_AdGain = floatmax(0.25, g_AdGain * 0.5)
		g_AdExt = g_AdRate
	}
	else if (side)
		g_AdExt = g_AdRate
	else
		g_AdGain = floatmax(0.25, g_AdGain * 0.95)
	if (side)
		g_AdSide = side
	new Float:g = g_AdGain
	dbg("balance: smoothed builder wins %.2f, gain %.2f (side %d)", g_AdRate, g_AdGain, g_AdSide)
	new Float:d = get_pcvar_float(pDmg), Float:to = d
	new tries = get_pcvar_num(g_pZTry), was = tries
	// (the tries step goes by how many there are, as the damage's does: four more at four doubled how often
	// zombies got over, the lever's biggest jump right where it takes over from the damage at its floor)
	new Float:step = 1.15
	new tstep = max(1, floatround(float(tries) * (floatpower(step, g) - 1.0)))
	if (won)
	{
		if (g_DmgOn && d > BAL_DMG_LO)
			to = d / floatpower(step, g)
		else
			tries = min(tries + tstep, BAL_TRY_HI)
	}
	else
	{
		if (tries > 4 || !g_DmgOn)
			tries = max(tries - tstep, 4)
		else
			to = d * floatpower(step, g)
	}
	if (tries != was)
	{
		set_pcvar_num(g_pZTry, tries)
		log_amx("[botbuild] zombie bots get over a hard door %d times in 100 from now on (the least skilled)", tries)
	}
	to = floatclamp(to, BAL_DMG_LO, 6.0)
	if (to != d)
	{
		set_pcvar_float(pDmg, to)
		log_amx("[botbuild] bot builders hit bot zombies %.2f times as hard from now on", to)
	}
	adapt_save(to, tries)
}

// ---- what adapt() learned, kept per map between visits ------------------------------------------------
// Beside the map's saved bases (data/gamemodes/bases/<map>.bots): the bot builders' damage on bot zombies
// (bb_bot_damage, 0.45-6.0: bots on bots only - people's damage never changes) and the hard doors' tries.
// A map comes back where it left off; with the start value the same for every map, five rounds didn't
// settle it (castle and inferno want it lower, aztec and street higher). Kept only while the map's base
// data is the same (its file, mesh, Base spots or saved bases changed: started over)

adapt_sig()
{
	// (the map's own files - the map, its bot navigation, its Base spots - and the saved bases: not the
	// search's places, those change with how many have joined when it runs)
	static const EXT[][] = { "bsp", "nav", "lsh" }
	new path[96], h = 7 + g_SbN * 131
	for (new i = 0; i < sizeof EXT; i++)
	{
		formatex(path, charsmax(path), "maps/%s.%s", g_SbMap, EXT[i])
		h = h * 31 + (file_exists(path) ? file_size(path) : -1)
	}
	for (new i = 0; i < g_SbN; i++)
		h = h * 31 + g_SbBN[i]
	return h & 0x7fffffff
}

// ---- bases whose hard door never goes, kept per map with what adapt() learned ------------------------
// A base where the hard door can't be built or can't be got over (the map's own shape: a step at the door,
// no run-up outside) is a base the zombies can only bash at, and the bots hold it round after round whatever
// the balance does: inferno's second camp at -262 -1374, 21 builds in 24 without one. Each build's outcome
// is noted by the base's place (the search's numbers change between visits); once it has failed three times
// and three times as often as it went, the camps build elsewhere while there's somewhere else (for good: a
// base left out isn't built again to find out, until the map's files or saved bases change)
#define MAX_NOHD 16
new Float:g_NhAt[MAX_NOHD][3], g_NhFail[MAX_NOHD], g_NhBuilt[MAX_NOHD], g_NhN

nohd_find(k)
{
	if (k < 0 || k >= MAX_CAND)
		return -1
	for (new e = 0; e < g_NhN; e++)
		if (dist2d(g_NhAt[e], g_Center[k]) < 64.0 && floatabs(g_NhAt[e][2] - g_Center[k][2]) < 48.0)
			return e
	return -1
}

bool:nohd_avoid(e)
{
	return e >= 0 && g_NhFail[e] >= 3 && g_NhFail[e] >= 3 * g_NhBuilt[e]
}

// Whether candidate k is a base whose hard door doesn't go (the camps build elsewhere)
bool:no_hd(k)
{
	return k >= 0 && k < g_CandN && !sb_is(k) && k != HELPK && nohd_avoid(nohd_find(k))
}

// A build's hard door at candidate k: built, or failed for the map's shape (not for blocks that didn't come)
nohd_note(k, bool:built)
{
	if (k < 0 || k >= g_CandN || sb_is(k) || k == HELPK)
		return
	new e = nohd_find(k)
	if (e < 0)
	{
		if (g_NhN >= MAX_NOHD)
		{
			// (the least telling one makes room)
			e = 0
			for (new i = 1; i < g_NhN; i++)
				if (g_NhFail[i] + g_NhBuilt[i] < g_NhFail[e] + g_NhBuilt[e])
					e = i
		}
		else
			e = g_NhN++
		vec_copy(g_Center[k], g_NhAt[e])
		g_NhFail[e] = g_NhBuilt[e] = 0
	}
	new bool:was = nohd_avoid(e)
	if (built)
		g_NhBuilt[e]++
	else
		g_NhFail[e]++
	// (old news counts for less: a door that started going after a fix shows it within a few builds)
	if (g_NhFail[e] + g_NhBuilt[e] > 24)
	{
		g_NhFail[e] = (g_NhFail[e] + 1) / 2
		g_NhBuilt[e] = (g_NhBuilt[e] + 1) / 2
	}
	if (nohd_avoid(e) != was)
	{
		log_amx("[botbuild] base %d at %.0f %.0f %.0f: %s (hard door built %d, failed %d)", k, g_Center[k][0], g_Center[k][1], g_Center[k][2],
			was ? "a hard door goes there after all" : "its hard door doesn't go, the camps build elsewhere from now on", g_NhBuilt[e], g_NhFail[e])
		// (the camps' places changed: the balance learns anew with full steps - what it learned held a camp
		// where no hard door goes, inferno's damage at its floor and the tries at their cap)
		g_AdRounds = 0
		g_AdRecent = g_AdSeen = 0
		g_AdRate = 0.5
		g_AdGain = 1.0
		g_AdSide = 0
		g_AdExt = 0.5
	}
}

adapt_path(out[], len)
{
	formatex(out, len, "%s/gamemodes/bases/%s.bots", g_SbDir_, g_SbMap)
}

adapt_load()
{
	g_AdRounds = g_AdRecent = g_AdSeen = g_AdSide = 0
	g_AdRate = 0.5
	g_AdGain = 1.0
	g_NhN = 0
	g_AdSig = adapt_sig()
	new pDmg0 = get_cvar_pointer("bb_bot_damage")
	g_DmgOn = pDmg0 && get_pcvar_float(pDmg0) > 1.001
	if (!g_SbMap[0] || !get_pcvar_num(g_pAdapt) || g_Plan != 2)
		return
	new path[192], line[96], key[16], val[32], sig = -1, Float:dmg = -1.0, tries = -1, rounds, recent, seen, Float:rate = 0.5, Float:gain = -1.0, side
	adapt_path(path, charsmax(path))
	new f = fopen(path, "rt")
	if (!f)
		return
	new bool:head
	while (fgets(f, line, charsmax(line)) > 0)
	{
		trim(line)
		if (!head)
		{
			head = equal(line, "lsbots 1") != 0
			if (!head)
				break
			continue
		}
		parse(line, key, charsmax(key), val, charsmax(val))
		if (equal(key, "bases"))
			sig = str_to_num(val)
		else if (equal(key, "damage"))
			dmg = str_to_float(val)
		else if (equal(key, "tries"))
			tries = str_to_num(val)
		else if (equal(key, "rounds"))
			rounds = str_to_num(val)
		else if (equal(key, "nohd") && g_NhN < MAX_NOHD)
		{
			// (nohd x y z built failed: a base's hard door, by its place)
			new a[5][12]
			parse(line, key, charsmax(key), a[0], 11, a[1], 11, a[2], 11, a[3], 11, a[4], 11)
			for (new j = 0; j < 3; j++)
				g_NhAt[g_NhN][j] = str_to_float(a[j])
			g_NhBuilt[g_NhN] = max(0, str_to_num(a[3]))
			g_NhFail[g_NhN] = max(0, str_to_num(a[4]))
			g_NhN++
		}
		else if (equal(key, "smooth"))
		{
			// (smooth rate gain side: the balance's step, as it was)
			new a[12], b[12], c[12]
			parse(line, key, charsmax(key), a, charsmax(a), b, charsmax(b), c, charsmax(c))
			rate = floatclamp(str_to_float(a), 0.0, 1.0)
			gain = floatclamp(str_to_float(b), 0.25, 1.0)
			side = clamp(str_to_num(c), -1, 1)
		}
		else if (equal(key, "recent"))
		{
			new a[12], b[12]
			parse(line, key, charsmax(key), a, charsmax(a), b, charsmax(b))
			recent = str_to_num(a) & 4095
			seen = clamp(str_to_num(b), 0, 12)
		}
	}
	fclose(f)
	if (!head || sig != g_AdSig || dmg < 0.0)
	{
		g_NhN = 0
		log_amx("[botbuild] %s's bases aren't what they were: the bot damage starts over", g_SbMap)
		return
	}
	for (new e = 0; e < g_NhN; e++)
		if (nohd_avoid(e))
			log_amx("[botbuild] the base at %.0f %.0f %.0f is left out: its hard door doesn't go (built %d, failed %d)", g_NhAt[e][0], g_NhAt[e][1], g_NhAt[e][2], g_NhBuilt[e], g_NhFail[e])
	g_AdRounds = rounds
	g_AdRecent = recent
	g_AdSeen = seen
	// (a file from before the smoothed rate: it starts from the last rounds it kept, at half gain)
	if (gain < 0.0)
	{
		new wins
		for (new i = 0; i < seen; i++)
			wins += (recent >> i) & 1
		rate = seen ? float(wins) / float(seen) : 0.5
		gain = 0.5
		side = 0
	}
	g_AdRate = rate
	g_AdGain = gain
	g_AdSide = side
	g_AdExt = rate
	new pDmg = get_cvar_pointer("bb_bot_damage")
	if (pDmg && g_DmgOn)
		set_pcvar_float(pDmg, floatclamp(dmg, BAL_DMG_LO, 6.0))
	if (tries >= 0)
		set_pcvar_num(g_pZTry, clamp(tries, 4, BAL_TRY_HI))
	log_amx("[botbuild] %s as last time: bot builders hit bot zombies %.2f times as hard, hard doors %d in 100 (%d rounds so far)",
		g_SbMap, floatclamp(dmg, BAL_DMG_LO, 6.0), clamp(tries, 4, BAL_TRY_HI), rounds)
}

adapt_save(Float:dmg, tries)
{
	if (!g_SbMap[0] || g_Plan != 2)
		return
	new dir[160], path[192]
	formatex(dir, charsmax(dir), "%s/gamemodes", g_SbDir_)
	if (!dir_exists(dir))
		mkdir(dir)
	add(dir, charsmax(dir), "/bases")
	if (!dir_exists(dir))
		mkdir(dir)
	adapt_path(path, charsmax(path))
	new f = fopen(path, "wt")
	if (!f)
		return
	g_AdRounds++
	fprintf(f, "lsbots 1^n// Loner-Strike: what the Base Builder bots learned on %s (gm_botbuild)^nbases %d^ndamage %.3f^ntries %d^nrounds %d^nrecent %d %d^nsmooth %.3f %.3f %d^n",
		g_SbMap, g_AdSig, dmg, tries, g_AdRounds, g_AdRecent, g_AdSeen, g_AdRate, g_AdGain, g_AdSide)
	for (new e = 0; e < g_NhN; e++)
		fprintf(f, "nohd %.0f %.0f %.0f %d %d^n", g_NhAt[e][0], g_NhAt[e][1], g_NhAt[e][2], g_NhBuilt[e], g_NhFail[e])
	fclose(f)
}

public bb_end_round()
{
	sb_tries()
	if (g_LeftAt <= 0.0)
		return
	new Float:held = g_LeftAt - g_ReleaseAt, pTime = get_cvar_pointer("bb_game_time")
	new bool:won = held > (pTime ? get_pcvar_float(pTime) : 230.0) - 6.0
	log_amx("[botbuild] round over %.0f s after the release: %d builders left, the %s won", held, g_Left, won ? "builders" : "zombies")
	log_amx("[botbuild] fight: %d hit(s) on the zombie nearest getting in, %d on others; zombie rolls at doors %d made, %d not", g_FocusHit[1], g_FocusHit[0], g_ZRolls[1], g_ZRolls[0])
	// (debug 3: the tower's blocks again at the round's end - moved or gone in the fight)
	if (get_pcvar_num(g_pDebug) >= 3 && g_TwSlot >= 0)
	{
		new i = sb_idx(g_TwSlot)
		for (new t = 0; i >= 0 && t < g_SbBN[i]; t++)
			if (!sb_placed(g_TwSlot, t))
			{
				new b = g_SbB[g_TwSlot][t], Float:c[3]
				if (b >= 0)
					block_center(b, c)
				log_amx("[botbuild] tower block %d NOT in place at the round's end: ent %d valid %d, at %.0f %.0f %.0f, state %d, owner %d, mover %d, solid %d",
					t, b >= 0 ? g_BEnt[b] : -1, b >= 0 && pev_valid(g_BEnt[b]), c[0], c[1], c[2], b >= 0 ? g_BState[b] : -1,
					b >= 0 && pev_valid(g_BEnt[b]) ? pev(g_BEnt[b], pev_iuser1) : -1, b >= 0 && pev_valid(g_BEnt[b]) ? pev(g_BEnt[b], pev_iuser3) : -1,
					b >= 0 && pev_valid(g_BEnt[b]) ? pev(g_BEnt[b], pev_solid) : -1)
			}
	}
	g_FocusHit[0] = g_FocusHit[1] = g_ZRolls[0] = g_ZRolls[1] = 0
	watch_note()
	adapt(won)
	g_LeftAt = 0.0
}

// Where the door's holders are, in the server log (for sims: how well they hold)
public task_watch()
{
	if (!bb_game())
		return
	new Float:at[3], name[32]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!human_bot(id) || !g_DoorHold[id])
			continue
		g_S = g_BotBase[id] < g_ActN ? g_BotBase[id] : 0
		pev(id, pev_origin, at)
		get_user_name(id, name, charsmax(name))
		log_amx("[botbuild] door holder %s: %.0f from its spot, %s the base", name, get_distance_f(at, g_Post[id]),
			base_has(g_Act[g_S], at) ? "in" : "out of")
	}
}

// Every block someone built (anyone's: a person's base counts too) is a wall for the brain
tell_walls()
{
	if (!g_Walls)
		return
	new ent = -1, told
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_wall")) > 0 && told < 160)
	{
		if (!is_block(ent) || !pev(ent, pev_iuser1))
			continue
		// (an until past any fight's end - 0 is "gone" to the brain, so it never had a wall: paths went
		// through the blocks beside a door's gap, and zombies stood pressed to them; wall_clear at the build)
		server_cmd("ls_mode wall %d 3600", ent)
		told++
	}
	dbg("%d walls told", told)
}

bool:is_block(ent)
{
	new target[32]
	pev(ent, pev_targetname, target, charsmax(target))
	return containi(target, "ignore") == -1 && !equal(target, "barrier") && !equal(target, "JUMP")
}

// The map's blocks this round (Base Builder put them all back at the round's start)
collect_blocks()
{
	g_BN = 0
	new ent = -1
	new Float:mins[3], Float:maxs[3], Float:o[3]
	while ((ent = engfunc(EngFunc_FindEntityByString, ent, "classname", "func_wall")) > 0 && g_BN < MAX_BLK)
	{
		if (!is_block(ent) || pev(ent, pev_iuser1) || pev(ent, pev_iuser3))
			continue
		pev(ent, pev_mins, mins)
		pev(ent, pev_maxs, maxs)
		new b = g_BN
		new bool:ok = true
		for (new i = 0; i < 3; i++)
		{
			g_BSize[b][i] = maxs[i] - mins[i]
			g_BOff[b][i] = (mins[i] + maxs[i]) * 0.5
			if (g_BSize[b][i] < 8.0 || g_BSize[b][i] > 320.0)
				ok = false
		}
		if (!ok && !sb_wants(ent))
			continue
		// its turned shapes (Base Builder's rotate: each twin points at the next)
		vec_copy(g_BSize[b], g_BTurn[b][0])
		g_BTurns[b] = 1
		new twin = pev(ent, pev_team)
		while (g_BTurns[b] < 4 && twin > MaxClients && twin != ent && pev_valid(twin))
		{
			pev(twin, pev_mins, mins)
			pev(twin, pev_maxs, maxs)
			for (new i = 0; i < 3; i++)
				g_BTurn[b][g_BTurns[b]][i] = maxs[i] - mins[i]
			g_BTurns[b]++
			twin = pev(twin, pev_team)
		}
		pev(ent, pev_origin, o)
		vec_copy(o, g_BHome[b])
		g_BEnt[b] = ent
		g_BState[b] = B_FREE
		g_BBy[b] = 0
		g_BTried[b] = 0
		g_BHidUntil[b] = 0.0
		g_BSl[b] = g_BOp[b] = -1
		// (where to stand to take it: worked out a few dozen a tick from the build's start - all of them at once
		// was 33-37 ms in one tick on inferno's 227 blocks, a hitch at every round's start)
		g_BSpot[b] = 0
		g_BN++
	}
	g_SpotNext = 0
}

// The next n blocks' places to stand worked out (one with none is no block to take)
spots_step(n)
{
	while (n > 0 && g_SpotNext < g_BN)
	{
		ensure_spot(g_SpotNext++)
		n--
	}
}

// Block b's place to stand, worked out now if it isn't yet (false: there's none)
bool:ensure_spot(b)
{
	if (!g_BSpot[b])
	{
		g_BSpot[b] = fetch_spot(b) ? 1 : -1
		if (g_BSpot[b] < 0 && g_BState[b] == B_FREE)
			g_BState[b] = B_BAD
	}
	return g_BSpot[b] > 0
}

// ===========================================================================
// Building
// ===========================================================================

public task_tick()
{
	if (!get_pcvar_num(g_pOn))
		return
	new Float:now = get_gametime()
	if (g_Building)
	{
		spots_step(48)
		gates_tick()
	}
	if (g_Building && now > g_BuildEnd - 1.5)
		end_build()
	if (g_ActN && g_Brain && bb_game())
		breach_tick(now)
	if (bb_game())
	{
		g_Left = 0
		g_LeftAt = now
		for (new id = 1; id <= MaxClients; id++)
			if (is_user_alive(id) && get_user_team(id) == USER_HUMAN)
				g_Left++
	}
	if ((bb_build() || bb_prep()) && now >= g_NearAt)
	{
		g_NearAt = now + 1.0
		barrier_look()
		if (!g_ActN && now - g_BuildAt > 1.0)
			wait_back()
	}
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || !is_user_bot(id))
			continue
		if (g_AN > 0 && g_Plan)
			lost_look(id, now)
		if (g_Building && get_user_team(id) == USER_HUMAN)
		{
			// (one that came in after the build started: a base of its own to help with)
			if (g_Style[id] < 0)
				join_base(id)
			if (g_BotBase[id] >= g_ActN)
				g_BotBase[id] = 0
			g_S = g_BotBase[id]
			build_tick(id, now)
			// (done with its part in the build's last 20 s and its base has a way in that takes a jump or a crouch, one at
			// a time: it goes in now, as players do, not at the prep - aztec's builders were still queued outside a hard
			// door at the prep's end 3, 2 and 6 times in 8)
			// (a hard, jump or crawl door's way is worked out at the build's end: done early once its blocks are in)
			if (g_ActN && human_bot(id) && g_Task[id] == T_LOITER && g_BuildEnd - now < 20.0 && g_S < g_ActN && !sb_shown(g_Act[g_S])
				&& !sb_is(g_Act[g_S]) && g_SbBN[SB_MAX + g_S] > 0 && sb_idx(g_S) == SB_MAX + g_S && sb_placed(g_S, 0)
				&& (g_SbBN[SB_MAX + g_S] < 2 || sb_placed(g_S, 1)) && now >= g_HdEarlyAt[g_S])
			{
				g_HdEarlyAt[g_S] = now + 3.0
				g_HdLid[g_S] = g_SbBN[SB_MAX + g_S] > 1
				if (!hd_way(g_S))
					g_SbPN[SB_MAX + g_S] = 0
			}
			if (g_ActN && human_bot(id) && g_Task[id] == T_LOITER && g_BuildEnd - now < 20.0 && g_S < g_ActN && sb_shown(g_Act[g_S])
				&& !sb_is(g_Act[g_S]) && sb_idx(g_S) != TW_I && !inside(id) && g_RpBase[id] < 0 && now >= g_RpBackUntil[id])
			{
				g_WalkIn[id] = true
				if (!sb_enter(id) && botnav_status(id) == BN_IDLE)
				{
					new Float:st[3]
					g_WayId = id
					sb_way_spot(g_S, st)
					go_to(id, st)
				}
			}
		}
		else if (g_ActN && get_user_team(id) == USER_ZOMBIE && g_Brain && bb_game())
			zombie_tick(id, now)
		else if (g_ActN && get_user_team(id) == USER_HUMAN && bb_game())
			power_tick(id, now)
		if (g_ActN && bb_prep() && human_bot(id))
		{
			// (one that came in after the build: a base as well, and in it walks)
			if (g_Style[id] < 0)
			{
				join_base(id)
				task_defend(id)
			}
			g_S = g_BotBase[id] < g_ActN ? g_BotBase[id] : 0
			new Float:at[3]
			pev(id, pev_origin, at)
			// (one that's in, on top of a wall of it say, is in; one that isn't and isn't on its way in - led out
			// again, knocked out, or never sent - walks in again: the prep is the time to get in, as people do)
			if (!inside(id))
			{
				if (!g_WalkIn[id] && g_RpBase[id] < 0 && now >= g_ReWalk[id])
				{
					g_ReWalk[id] = now + 1.0
					if (g_WasIn[id])
					{
						g_OutAgain++
						dbg("%d: out of base %d again at %.0f %.0f %.0f in the prep: walked back in", id, g_Act[g_S], at[0], at[1], at[2])
					}
					task_defend(id)
				}
				last_resort(id)
			}
			else
				g_WasIn[id] = true
			// (gm_botbuild_debug 2: each builder's way in, twice a second, and any jump between two ticks)
			static Float:trace[33], Float:lastAt[33][3]
			if (get_pcvar_num(g_pDebug) >= 2 && get_distance_f(at, lastAt[id]) > 40.0 && now - g_PrepAt > 0.5)
				log_amx("[botbuild] prep %.1f: %d jumped %.0f from %.0f %.0f %.0f to %.0f %.0f %.0f: in %d kept %d walk %d replay %d nav %d solid %d", now - g_PrepAt, id,
					get_distance_f(at, lastAt[id]), lastAt[id][0], lastAt[id][1], lastAt[id][2], at[0], at[1], at[2], in_base(id), g_Kept[id], g_WalkIn[id], g_RpBase[id] >= 0, botnav_status(id), pev(id, pev_solid))
			vec_copy(at, lastAt[id])
			if (get_pcvar_num(g_pDebug) >= 2 && now >= trace[id])
			{
				trace[id] = now + 0.5
				log_amx("[botbuild] prep %.1f: %d at %.0f %.0f %.0f in %d kept %d walk %d replay %d nav %d task %d post %.0f %.0f %.0f step %.0f %.0f goal %.0f %.0f", now - g_PrepAt, id, at[0], at[1], at[2],
					in_base(id), g_Kept[id], g_WalkIn[id], g_RpBase[id] >= 0, botnav_status(id), g_Task[id], g_Post[id][0], g_Post[id][1], g_Post[id][2],
					g_Step[id][0], g_Step[id][1], g_Goal[id][0], g_Goal[id][1])
			}
		}
		// (correctness log: a builder on its way in that hasn't got 32 further in 10 s)
		{
			static Float:stAt[33][3], Float:stSince[33], bool:stSaid[33]
			new Float:sp[3]
			pev(id, pev_origin, sp)
			if (!g_WalkIn[id] || inside(id) || get_distance_f(sp, stAt[id]) > 32.0 || stSince[id] <= 0.0)
			{
				vec_copy(sp, stAt[id])
				stSince[id] = now
				stSaid[id] = false
			}
			else if (now - stSince[id] > 10.0 && !stSaid[id])
			{
				stSaid[id] = true
				log_amx("[botbuild] stuck: builder %d 10 s in the prep at %.0f %.0f %.0f (nav %d, on a way %d, turn %d)", id, sp[0], sp[1], sp[2],
					botnav_status(id), g_RpBase[id] >= 0, g_RpWho[g_S] == id)
			}
			// (walking in and got nowhere 8 s, not waiting its turn at a way in: Base Builder's own way out, /respawn - a
			// builder may in the build and the prep - and the walk in again from the spawn, the walls it ran into known to
			// the routes by then. Once a round)
			static Float:rsAt[33]
			new bool:waits = sb_shown(g_Act[g_S]) && g_RpWho[g_S] != id && g_RpBase[id] < 0
			if (g_WalkIn[id] && !inside(id) && !waits && g_RpBase[id] < 0 && now - stSince[id] > 8.0 && rsAt[id] < g_PrepAt
				&& bb_prep() && now - g_PrepAt < 22.0)
			{
				rsAt[id] = now
				log_amx("[botbuild] stuck: builder %d walking in got nowhere 8 s at %.0f %.0f %.0f (nav %d): /respawn, and in again from the spawn",
					id, sp[0], sp[1], sp[2], botnav_status(id))
				g_Stat[ST_RESPAWN]++
				botnav_stop(id)
				ExecuteHamB(Ham_CS_RoundRespawn, id)
				g_WalkIn[id] = false
				g_ReWalk[id] = now
				vec_copy(sp, stAt[id])
				stSince[id] = now
			}
		}
		if (g_WalkIn[id])
		{
			g_S = g_BotBase[id] < g_ActN ? g_BotBase[id] : 0
			if (g_ActN && walk_in_time(id) && human_bot(id) && !inside(id))
			{
				// (let go of by its straight walk in, or by a way in it missed and walked back from: routed on again)
				// (near its way's start, in sight and a straight walk, and not on it: the last steps there by its own keys)
				if (sb_shown(g_Act[g_S]) && sb_idx(g_S) != TW_I && g_RpBase[id] < 0 && now >= g_RpBackUntil[id] && !esc_on(id))
				{
					new Float:st[3], Float:mp[3], Float:st2[3]
					g_WayId = id
					sb_way_spot(g_S, st)
					pev(id, pev_origin, mp)
					vec_copy(st, st2)
					st2[2] = mp[2]
					// (not when it's there already, as near as a player stops: its turn and in reach of the way's start, the way
					// takes it from there; waiting, within a step of where it waits - it stands and looks again. Walked on by
					// its keys to the very spot, street's builders pushed at a start another stood on, nav idle, and the turn's
					// holder never set off: all 8 out at the prep's end once in 31 rounds, most of 19 stalls of 10 s)
					new i0 = sb_idx(g_S)
					new bool:there = g_RpWho[g_S] == id ? (dist2d(mp, g_SbP[i0][0]) <= 64.0 && floatabs(mp[2] - g_SbP[i0][0][2]) <= 48.0)
						: dist2d(mp, st) < 56.0
					if (!there && dist2d(mp, st) > 30.0 && dist2d(mp, st) < 220.0 && floatabs(mp[2] - st[2] - 36.0) < 40.0 && walk_straight(mp, st2))
					{
						botnav_stop(id)
						esc_point(id, st, 1.0)
					}
				}
				if (esc_on(id))
				{
				}
				else if (!straight_in(id, now) && !sb_enter(id) && !detour(id, now) && (go_status(id) == BN_FAILED
					|| (botnav_status(id) == BN_IDLE && g_RpBase[id] < 0 && now >= g_RpBackUntil[id] && now >= g_PushUntil[id])))
				{
					// (a base with a way in that takes a jump or a crouch, one at a time: not its turn, it waits by the
					// way's start for it - routed to the inside instead, the mesh's way through the base's walls failed
					// over and over and one wandered beside the door for the prep's last 16 s)
					if (sb_shown(g_Act[g_S]) && g_RpBase[id] < 0 && sb_idx(g_S) != TW_I)
					{
						new Float:st[3], Float:mp[3]
						g_WayId = id
						sb_way_spot(g_S, st)
						pev(id, pev_origin, mp)
						// (the last stretch to its turn's start, in sight and a straight walk: by its own keys, as a
						// player walks the few steps - gm_botnav's route there circled round the start on aztec's base 3
						// and six stood about it at the prep's end)
						new Float:st2[3]
						vec_copy(st, st2)
						st2[2] = mp[2]
						go_to(id, st)
					}
					else
						go_to(id, g_Goal[id])
				}
			}
			else if (g_ActN && human_bot(id) && inside(id) && now < g_Aside[id] && botnav_status(id) != BN_FAILED && botnav_status(id) != BN_ARRIVED)
			{
				// (in, and on its way out of the next one's)
			}
			else
			{
				g_WalkIn[id] = false
				botnav_stop(id)
				if (g_ActN)
					task_defend(id)
			}
		}
	}
}

// How many of the human bots are by the barrier (the log's count)
barrier_look()
{
	if (!g_Bar)
	{
		new e = engfunc(EngFunc_FindEntityByString, -1, "targetname", "barrier")
		if (e <= 0)
			return
		pev(e, pev_absmin, g_BarLo)
		pev(e, pev_absmax, g_BarHi)
		g_Bar = true
	}
	new Float:p[3]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!human_bot(id))
			continue
		g_NearOf++
		pev(id, pev_origin, p)
		new bool:near = true
		for (new i = 0; i < 3; i++)
			if (p[i] < g_BarLo[i] - 200.0 || p[i] > g_BarHi[i] + 200.0)
				near = false
		if (near)
			g_NearN++
	}
}

// A map (or a moment) with no base to build: the builders get ready somewhere on their own side, well
// back from the zombies', instead of walking up to the barrier
wait_back()
{
	if (!g_Brain || g_AN <= 0)
		return
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!human_bot(id) || g_Waiting[id])
			continue
		new best = -1, Float:bestV = -1.0
		for (new t = 0; t < 40; t++)
		{
			new a = random(g_AN)
			if (g_DH[a] < 0.0 || g_DH[a] > 1500.0 || g_ZSide[a])
				continue
			// (a mesh that stops at the barrier has no walk from the zombies: as far from it as it looks)
			new Float:c[3], Float:bar[3], Float:v = g_DZ[a]
			c[0] = (g_X0[a] + g_X1[a]) * 0.5; c[1] = (g_Y0[a] + g_Y1[a]) * 0.5; c[2] = g_Z[a]
			if (v < 0.0 && g_Bar)
			{
				for (new i = 0; i < 3; i++)
					bar[i] = (g_BarLo[i] + g_BarHi[i]) * 0.5
				v = get_distance_f(c, bar)
			}
			v -= g_DH[a] * 0.3
			if (best < 0 || v > bestV)
			{
				best = a
				bestV = v
				vec_copy(c, g_Wait[id])
			}
		}
		if (best < 0)
			continue
		g_Waiting[id] = true
		server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 70 0 120", id, g_Wait[id][0], g_Wait[id][1], g_Wait[id][2])
	}
}

build_tick(id, Float:now)
{
	if (g_Marked && !g_Reached[g_S] && in_base(id))
		g_Reached[g_S] = true
	// (getting nowhere: what's in its way moved, or a way round)
	stuck_tick(id, now)
	switch (g_Task[id])
	{
		case T_NONE:
		{
			if (now >= g_NextJob[id])
				pick_job(id, now)
		}
		case T_FETCH: fetch_tick(id, now)
		case T_CARRY: carry_tick(id, now)
		case T_PLACE: place_tick(id, now)
		case T_LOITER:
		{
			if (by_door(g_Act[g_S]) && !in_base(id))
				go_status(id)
			// (the lazy and the finished hang about in the base: the brain has them; one who
			// called it a day too soon comes back to a wall the check found short)
			if (now >= g_NextJob[id] && g_Style[id] != S_LAZY && g_BuildEnd - now > 15.0 && g_Placed[id] < max_blocks(id) && !outer_done())
			{
				g_Task[id] = T_NONE
				g_Quota[id] = max(g_Quota[id], 1)
			}
		}
		case T_WAIT:
		{
			if (by_door(g_Act[g_S]))
				go_status(id)
			// (nothing came: off to fetch one itself)
			if (now > g_TUntil[id])
			{
				g_Task[id] = T_NONE
				g_NextJob[id] = now
				botnav_stop(id)
			}
		}
	}
}

// How much of an opening's wall a player still gets over
op_low(o)
{
	new n
	for (new c = 0; c < g_Cells[g_S][o]; c++)
		if (g_H[g_S][o][c] >= 0.0 && g_H[g_S][o][c] < floatmin(63.0, g_OpTop[g_Act[g_S]][o]))
			n++
	return n
}

// Whether anything is left to build at an opening (and how much)
op_need(o)
{
	new k = g_Act[g_S], n
	for (new c = 0; c < g_Cells[g_S][o]; c++)
		if (g_H[g_S][o][c] >= 0.0 && g_H[g_S][o][c] < g_OpTop[k][o])
			n++
	return n
}

pick_job(id, Float:now)
{
	if (sb_pick(id, now))
		return
	new k = g_Act[g_S]
	new bool:sealer = g_Sealer[g_S] == id
	// (enough: the lazy at what they meant to do; the others keep on while a wall of theirs is
	// short, a helper now and then calling it a day; Base Builder's own limit of blocks a player
	// moves; and nothing new started that can't be finished)
	new bool:enough = g_Quota[id] <= 0 && (g_Style[id] == S_LAZY || outer_done() || (g_Style[id] == S_HELPER && random_num(1, 100) <= 35))
	if (enough || g_Placed[id] >= max_blocks(id) || now > g_BuildEnd - 8.0)
	{
		loiter(id, enough ? L_ENOUGH : now > g_BuildEnd - 8.0 ? L_END : L_MAX)
		return
	}
	// the opening: a worker the one needing most (for the workers on it already), a helper
	// the one a teammate works at; the inner layer only once every wall is up; near the end,
	// a gap first (the walls are checked for those - task_check)
	new best = -1, Float:bestVal = 0.0
	new bool:late = g_BuildEnd - now < 40.0
	new bool:outer = !outer_done()
	new Float:me[3]
	pev(id, pev_origin, me)
	if (g_Style[id] == S_HELPER && !late)
	{
		new Float:near = 99999.0
		for (new p = 1; p <= MaxClients; p++)
		{
			if (p == id || !is_user_alive(p) || get_user_team(p) != USER_HUMAN || g_BotBase[p] != g_BotBase[id] || g_TOp[p] < 0 || g_Task[p] == T_NONE
				|| !op_need(g_TOp[p]) || (outer && g_OpInner[k][g_TOp[p]]))
				continue
			new Float:pp[3]
			pev(p, pev_origin, pp)
			new Float:d = dist2d(me, pp)
			if (d < near)
			{
				near = d
				best = g_TOp[p]
			}
		}
	}
	// (every wall higher than anyone jumps first, whoever helps whom; then higher still)
	new low[MAX_OPEN], bool:anyLow
	for (new o = 0; o < g_OpN[k]; o++)
	{
		low[o] = g_OpInner[k][o] ? 0 : op_low(o)
		if (low[o])
			anyLow = true
	}
	if (best >= 0 && anyLow && !low[best])
		best = -1
	// (each opening's worth now: a worker the one needing most, near the end a gap first)
	new Float:val[MAX_OPEN]
	for (new o = 0; o < g_OpN[k]; o++)
	{
		val[o] = -1.0
		new need = op_need(o)
		if (!need)
			continue
		// (a second wall only once the first are up - or with no block that fits what's left of those)
		if (outer && g_OpInner[k][o])
		{
			val[o] = 0.01 * float(need)
			continue
		}
		val[o] = float(anyLow ? low[o] * 2 : need) / float(1 + g_Workers[g_S][o]) + random_float(0.0, 2.0)
		if (anyLow && !low[o])
		{
			val[o] = 0.02 * float(need)
			continue
		}
		if (late && op_gap(o, 0) >= 0)
			val[o] += 6.0
		if (g_DoorOp[g_S] >= 0 && o == g_InnerOf[g_S][g_DoorOp[g_S]])
			val[o] += 4.0
	}
	if (best < 0)
	{
		for (new o = 0; o < g_OpN[k]; o++)
			if (val[o] > bestVal)
			{
				bestVal = val[o]
				best = o
			}
	}
	if (best < 0)
	{
		loiter(id, L_NOWALL)
		return
	}
	// the sealer stays at the walls while a block's on its way to it (taken off the one carrying
	// it there - start_place)
	if (sealer && g_BuildEnd - now > 12.0 && block_coming(id))
	{
		wait_at_wall(id, best, now)
		return
	}
	// the block: quickest to fetch and carry there (one of the few quickest); free, or one of its
	// own it left somewhere; the sealer looks near the base first. Only one with a place left
	// along that wall - the door, what's up and what teammates are bringing kept out of it -
	// else the next opening (nobody fetches a block with nowhere to put it)
	new b = -1, Float:slotS, Float:slotBase, Float:bcost
	for (new tries = 0; tries < MAX_OPEN && best >= 0 && b < 0; tries++)
	{
		new Float:target[3]
		op_point(best, op_mid(best), 0.0, target)
		// (only blocks with a place along it - a short one for a short gap: worked out once per
		// length, the blocks come in a few sizes)
		new pick[6] = { -1, -1, -1, -1, -1, -1 }, Float:cost[6] = { 999999.0, 999999.0, 999999.0, 999999.0, 999999.0, 999999.0 }
		new Float:lens[8], Float:talls[8], bool:lensOk[8], nl, Float:trip, Float:trips[6]
		new Float:far = g_Marked ? botnav_flood_dist(g_S, botnav_area_at(me)) : 0.0
		new Float:c[3]
		for (new bb = 0; bb < g_BN; bb++)
		{
			if (g_BState[bb] != B_FREE || g_BSpot[bb] <= 0 || !pev_valid(g_BEnt[bb]) || pev(g_BEnt[bb], pev_iuser3) || now < g_BHidUntil[bb] || !block_fits(bb, best)
				|| gate_fetch_late(bb, now))
				continue
			new owner = pev(g_BEnt[bb], pev_iuser1)
			if (owner && owner != id)
				continue
			new Float:len = turn_along(bb, best), Float:tl = turn_tall(bb, best), li = -1
			for (new q = 0; q < nl && li < 0; q++)
				if (floatabs(lens[q] - len) < 1.0 && floatabs(talls[q] - tl) < 1.0)
					li = q
			if (li < 0)
			{
				new Float:ts, Float:tb
				li = nl < sizeof lens ? nl++ : sizeof lens - 1
				lens[li] = len
				talls[li] = tl
				lensOk[li] = find_slot(id, bb, best, ts, tb)
			}
			if (!lensOk[li])
				continue
			block_center(bb, c)
			new Float:v = dist2d(me, g_BFetch[bb]) + dist2d(c, target) * (sealer ? 2.0 : 1.2)
			if (g_Marked)
			{
				if (g_BFar[g_S][bb] < 0.0)
					continue
				v = floatmax(dist2d(me, g_BFetch[bb]), far >= 0.0 ? floatabs(far - g_BFar[g_S][bb]) : 0.0) + g_BFar[g_S][bb] * (sealer ? 2.0 : 1.2)
			}
			// (out past one of the base's gates - a room only got to through the base: a way out there and
			// back that has to stay open, so dearer)
			{
				new ga = botnav_area_at(g_BFetch[bb])
				if (ga >= 0 && ga < g_AN && g_GateOf[ga] && (g_GateM[g_GateOf[ga] - 1][g_S] & ~GATE_FREE))
					v *= 1.4
			}
			trip = v
			// (the right block, not just the nearest: a panel that closes the wall in one or two
			// beats a heap of little ones, one much longer than the wall or very thick looks it)
			v *= 1.0 + 1.6 * (1.0 - wall_cover(bb, best, late)) + block_waste(bb, best)
			for (new i = 0; i < 6; i++)
			{
				if (v < cost[i])
				{
					for (new j = 5; j > i; j--)
					{
						cost[j] = cost[j - 1]
						pick[j] = pick[j - 1]
						trips[j] = trips[j - 1]
					}
					cost[i] = v
					pick[i] = bb
					trips[i] = trip
					break
				}
			}
		}
		// (late, or the careful sealer, the quickest; else one of the few quickest)
		new nok = pick[2] >= 0 ? 3 : pick[1] >= 0 ? 2 : pick[0] >= 0 ? 1 : 0
		if (nok)
		{
			new i = (late || sealer) ? 0 : random(nok)
			find_slot(id, pick[i], best, slotS, slotBase)
			b = pick[i]
			bcost = trips[i]
			break
		}
		dbg("%d: no block with a place at opening %d (%d needing)", id, best, op_need(best))
		if (get_pcvar_num(g_pDebug))
			slot_dump(id, best, lens, nl)
		// (none: the next opening by worth)
		val[best] = -1.0
		best = -1
		bestVal = 0.0
		for (new o = 0; o < g_OpN[k]; o++)
			if (val[o] > bestVal)
			{
				bestVal = val[o]
				best = o
			}
	}
	if (b < 0)
	{
		loiter(id, L_NOPLACE)
		return
	}
	// (too far to get there and back in time: not worth it)
	if (bcost / 230.0 + 6.0 > g_BuildEnd - now)
	{
		loiter(id, L_FAR)
		return
	}
	// (where it's taken from: beside it, on this bot's side, where it's seen. Seen from nowhere - in a
	// heap - it's left a few seconds and another picked at once: one of those round it may be taken)
	if (!fetch_seen(b, me))
	{
		g_BHidUntil[b] = now + 6.0
		g_NextJob[id] = now + 0.2
		dbg("%d: block %d is seen from nowhere to stand (in a heap): another", id, g_BEnt[b])
		return
	}
	g_PlanS[id] = slotS
	g_PlanA[id] = turn_along(b, best)
	g_PlanTop[id] = slotBase + turn_tall(b, best)
	g_BState[b] = B_TAKEN
	g_BBy[b] = id
	g_TBlk[id] = b
	g_TOp[id] = best
	g_Workers[g_S][best]++
	g_Task[id] = T_FETCH
	g_TAt[id] = now
	g_TUntil[id] = now + (g_Marked ? floatmax(18.0, bcost / 200.0 + 6.0) : 18.0)
	g_Retry[id] = 0
	g_Stat[ST_TRIP]++
	// (in the base and the block's out of it: out by the door, not into the walls already up - the mesh
	// doesn't know them. Inferno's first camp walked into its own panels for nine seconds a fetch)
	g_TLeg[id] = 0
	if (!g_Plot[k] && !sb_is(k) && g_DoorOp[g_S] >= 0 && in_base(id) && (!base_has(k, g_BFetch[b]) || wall_between(id, g_BFetch[b])))
	{
		op_point(g_DoorOp[g_S], door_mid(), 40.0, g_TDoor[id])
		g_TLeg[id] = 1
		g_TUntil[id] += 4.0
		go_to(id, g_TDoor[id])
	}
	else
		go_to(id, g_BFetch[b])
	dbg("%d: fetch block %d for opening %d%s", id, g_BEnt[b], best, g_TLeg[id] ? " (out by the door)" : "")
	// (bench only: the block straight into its place, for walls finished in no time - what zombies get over)
	if (get_pcvar_num(g_pInstant))
	{
		grab(id, b)
		start_place(id, true)
	}
}

// How much of an opening's wall a block fills, turned the way it'd go in (0.0 - 1.0; near the end
// a little one that stops a gap is as good)
Float:wall_cover(b, o, bool:late)
{
	new k = g_Act[g_S], r = best_turn(b, o)
	if (late || r < 0)
		return 1.0
	new Float:width = floatmax(32.0, g_OpA1[k][o] - g_OpA0[k][o] - (o == g_DoorOp[g_S] ? DOOR_W : 0.0))
	new Float:top = floatmax(32.0, g_OpTop[k][o])
	new Float:along = floatmin(g_BTurn[b][r][g_OpAxis[k][o] == 0 ? 0 : 1], width), Float:tall = floatmin(g_BTurn[b][r][2], top)
	return floatmin(1.0, along * tall / (floatmin(width, 208.0) * top))
}

// How badly a block would stick out of an opening's wall (0.0 not at all)
Float:block_waste(b, o)
{
	new k = g_Act[g_S], r = best_turn(b, o), axis = g_OpAxis[k][o]
	if (r < 0)
		return 0.0
	new Float:over = floatmax(0.0, g_BTurn[b][r][axis == 0 ? 0 : 1] - (g_OpA1[k][o] - g_OpA0[k][o]) - 64.0)
	new Float:thick = floatmax(0.0, g_BTurn[b][r][axis == 0 ? 1 : 0] - 64.0)
	return over / 200.0 + thick / 100.0
}

// How many blocks Base Builder lets this player move in a build (bb_move_max_block, more for
// its VIPs: bots are plain players)
max_blocks(id)
{
	#pragma unused id
	static pMax
	if (!pMax)
		pMax = get_cvar_pointer("bb_move_max_block")
	return pMax ? get_pcvar_num(pMax) : 25
}

// A teammate of its base carrying a block in (or on its way to one), with time to get here
bool:block_coming(id)
{
	for (new p = 1; p <= MaxClients; p++)
		if (p != id && human_bot(p) && g_BotBase[p] == g_BotBase[id] && g_Task[p] == T_CARRY)
			return true
	return false
}

// The sealer at the wall it'll fill, a few seconds, for the block coming
wait_at_wall(id, o, Float:now)
{
	new k = g_Act[g_S]
	new Float:along = op_mid(o) + random_float(-0.25, 0.25) * (g_OpA1[k][o] - g_OpA0[k][o])
	op_point(o, along, (g_OpInner[k][o] ? 96.0 : 64.0) + 30.0, g_TWork[id])
	if (!base_has(k, g_TWork[id]))
		vec_copy(g_Center[k], g_TWork[id])
	g_Task[id] = T_WAIT
	g_TLeg[id] = o
	g_TUntil[id] = now + random_float(4.0, 7.0)
	go_to(id, g_TWork[id])
}

// A block that can go into this opening the way it lies (blocks aren't turned)
bool:block_fits(b, o)
{
	return best_turn(b, o) >= 0
}

// The way round a block best goes into an opening: how many of Base Builder's turns (its
// rotate key: only blocks the map's set-up gives turned shapes to turn) - the longest along
// the wall that isn't too thick or too flat; -1 none fits
best_turn(b, o)
{
	new axis = g_OpAxis[g_Act[g_S]][o]
	new best = -1, Float:bestAlong = 0.0
	for (new r = 0; r < g_BTurns[b]; r++)
	{
		new Float:along = g_BTurn[b][r][axis == 0 ? 0 : 1], Float:depth = g_BTurn[b][r][axis == 0 ? 1 : 0]
		// (an inner layer: no thicker than leaves room in the base)
		if (along < 24.0 || depth > (g_OpInner[g_Act[g_S]][o] ? 66.0 : 128.0) || g_BTurn[b][r][2] < 16.0)
			continue
		// (a turn only when it's clearly better: people don't fiddle for a few units)
		if (best < 0 || along > bestAlong + 16.0)
		{
			best = r
			bestAlong = along
		}
	}
	return best
}

// One turn of the block, as Base Builder's rotate key does it (the shape of the turned twin
// the map's set-up points it at), its middle kept where it is
turn_block(b)
{
	new ent = g_BEnt[b]
	new twin = pev(ent, pev_team)
	if (twin <= MaxClients || !pev_valid(twin))
		return
	new Float:c[3], Float:mins[3], Float:maxs[3], Float:v[3]
	block_center(b, c)
	pev(twin, pev_mins, mins)
	pev(twin, pev_maxs, maxs)
	set_pev(ent, pev_mins, mins)
	set_pev(ent, pev_maxs, maxs)
	set_pev(ent, pev_modelindex, pev(twin, pev_modelindex))
	set_pev(ent, pev_team, pev(twin, pev_team))
	pev(twin, pev_vuser1, v)
	set_pev(ent, pev_vuser1, v)
	for (new i = 0; i < 3; i++)
	{
		g_BSize[b][i] = maxs[i] - mins[i]
		g_BOff[b][i] = (mins[i] + maxs[i]) * 0.5
	}
	set_block_center(b, c)
}

loiter(id, why = L_OTHER)
{
	// (how often and why, for the debug log's build line)
	if (g_Building && why >= 0 && why < L_COUNT)
		g_Loiter[why]++
	g_Task[id] = T_LOITER
	// (every place along the walls taken by teammates bringing blocks: a look again in a few seconds -
	// one of them may not get there - not a quarter of the build time later)
	g_NextJob[id] = get_gametime() + (why == L_NOPLACE ? random_float(2.5, 4.5) : random_float(8.0, 14.0))
	botnav_stop(id)
	if (g_Brain && g_Act[g_S] >= 0)
	{
		new Float:c[3]
		vec_copy(g_Center[g_Act[g_S]], c)
		if (sb_is(g_Act[g_S]))
			sb_spot(g_Act[g_S], c)
		// (its base shut but for a way in that takes a jump or a crouch: by that way's start, not routed at its middle
		// through walls the mesh can't see past - one stood 700 off with no route for the build's last half minute)
		if (sb_shown(g_Act[g_S]) && !inside(id) && sb_idx(g_S) != TW_I)
		{
			g_WayId = id
			sb_way_spot(g_S, c)
			go_to(id, c)
			return
		}
		if (by_door(g_Act[g_S]))
		{
			go_to(id, c)
			return
		}
		server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 70 0 160", id, c[0], c[1], c[2])
	}
}

give_up(id, bool:bad)
{
	new b = g_TBlk[id]
	// (one dropped on the way is placed, or back home and free, already. One nobody got to twice -
	// whatever stopped them, a fall, a respawn, a way that isn't there - is left: castle's second camp
	// went for the same far block every 2-3 s the whole build)
	if (b >= 0 && g_BState[b] == B_TAKEN)
	{
		if (g_Task[id] == T_FETCH && !bad && ++g_BTried[b] >= 2)
		{
			bad = true
			dbg("%d: block %d left: fetched twice, never got", id, g_BEnt[b])
		}
		g_BState[b] = bad ? B_BAD : B_FREE
		g_BBy[b] = 0
	}
	if (g_TOp[id] >= 0 && g_Workers[g_S][g_TOp[id]] > 0)
		g_Workers[g_S][g_TOp[id]]--
	g_TBlk[id] = -1
	g_TOp[id] = -1
	g_Task[id] = T_NONE
	g_NextJob[id] = get_gametime() + random_float(0.5, 2.0)
	botnav_stop(id)
}

fetch_tick(id, Float:now)
{
	new b = g_TBlk[id]
	new ent = g_BEnt[b]
	// (someone else took it)
	if (!pev_valid(ent) || (pev(ent, pev_iuser1) && pev(ent, pev_iuser1) != id) || pev(ent, pev_iuser3))
	{
		dbg("%d: block %d taken by %d (moving it: %d)", id, ent, pev_valid(ent) ? pev(ent, pev_iuser1) : 0, pev_valid(ent) ? pev(ent, pev_iuser3) : 0)
		g_Stat[ST_STOLEN]++
		give_up(id, false)
		return
	}
	new Float:me[3], Float:c[3]
	pev(id, pev_origin, me)
	block_center(b, c)
	new Float:d = get_distance_f(me, c)
	new st = go_status(id)
	// (out by the door first: just inside it, then just outside, then on to the block)
	if (g_TLeg[id] == 1 || g_TLeg[id] == 3)
	{
		if (dist2d(me, g_TDoor[id]) < 40.0 || st == BN_ARRIVED || st == BN_FAILED)
		{
			if (g_TLeg[id] == 1)
			{
				op_point(g_DoorOp[g_S], door_mid(), -56.0, g_TDoor[id])
				g_TLeg[id] = 3
				go_to(id, g_TDoor[id])
			}
			else
			{
				g_TLeg[id] = 0
				go_to(id, g_BFetch[b])
			}
			st = BN_MOVING
		}
	}
	// (taken from where it's seen, as a player aims at any face of it: its middle, its top, the
	// side facing it; or right by it)
	// (Base Builder's grab reaches as far as anyone sees: from right across the yard when there's no way there)
	if ((d < ((st == BN_FAILED || now > g_TUntil[id]) ? 2000.0 : 800.0) && sees_block(id, b, c)) || (st == BN_ARRIVED && (d < 240.0 || dist2d(me, c) < 160.0)))
	{
		g_NoWay[id] = 0
		grab(id, b)
		return
	}
	// (no way at all from where it stands, the moment it asked: not the block's fault - it stays free. Twice
	// in a row, the bot's in a hole the mesh has no way out of (inferno: one builder there threw away 15
	// blocks in 30 s, each "out of reach"): back to the spawn, as lost_look does with one off the mesh)
	if (st == BN_FAILED && now - g_TAt[id] < 1.0)
	{
		dbg("%d: no way at all from %.0f %.0f %.0f to block %d (%d in a row)", id, me[0], me[1], me[2], ent, g_NoWay[id] + 1)
		g_Stat[ST_WAY]++
		// (nor counted as a fetch of it that came to nothing)
		g_Task[id] = T_NONE
		give_up(id, false)
		if (++g_NoWay[id] >= 2)
		{
			g_NoWay[id] = 0
			dbg("%d: nowhere, back to the spawn", id)
			ExecuteHamB(Ham_CS_RoundRespawn, id)
		}
		return
	}
	if (st == BN_FAILED || now > g_TUntil[id] || st == BN_ARRIVED)
	{
		g_NoWay[id] = 0
		dbg("%d: block %d out of reach (%s, %.0f away, %.0f up, fetch spot %.0f from it, %.0f s in)", id, ent,
			st == BN_FAILED ? "no way" : st == BN_ARRIVED ? "there, not seen" : now > g_TUntil[id] ? "time up" : "?",
			d, c[2] - me[2], get_distance_f(g_BFetch[b], c), now - g_TAt[id])
		if (get_pcvar_num(g_pDebug) >= 2)
		{
			new Float:eye[3], Float:f, tr = create_tr2()
			pev(id, pev_origin, eye)
			eye[2] += 17.0
			engfunc(EngFunc_TraceLine, eye, c, IGNORE_MONSTERS, id, tr)
			get_tr2(tr, TR_flFraction, f)
			new hit = get_tr2(tr, TR_pHit)
			free_tr2(tr)
			new ma = botnav_area_at(me), fa = botnav_area_at(g_BFetch[b])
			dbg("  reach: me %.0f %.0f %.0f (area %d, dh %.0f) block %.0f %.0f %.0f size %.0f %.0f %.0f fetch %.0f %.0f %.0f (area %d, dh %.0f) sight %.2f hit %d%s, nav %d, in base %d, slot %d k %d",
				me[0], me[1], me[2], ma, ma >= 0 && ma < g_AN ? g_DH[ma] : -9.0, c[0], c[1], c[2], g_BSize[b][0], g_BSize[b][1], g_BSize[b][2],
				g_BFetch[b][0], g_BFetch[b][1], g_BFetch[b][2], fa, fa >= 0 && fa < g_AN ? g_DH[fa] : -9.0, f, hit, hit > 0 && is_block(hit) ? " (a block)" : "", botnav_status(id),
				in_base(id), g_S, g_Act[g_S])
			new Float:to[3]
			vec_copy(g_BFetch[b], to)
			to[2] += 28.0
			engfunc(EngFunc_TraceHull, me, to, IGNORE_MONSTERS, HULL_HUMAN, id, 0)
			get_tr2(0, TR_flFraction, f)
			hit = get_tr2(0, TR_pHit)
			new hb = -1
			for (new q = 0; q < g_BN && hit > 0; q++)
				if (g_BEnt[q] == hit)
					hb = q
			dbg("  reach: walk straight %.2f, hit %d (block %d, state %d, by %d)", f, hit, hb, hb >= 0 ? g_BState[hb] : -1, hb >= 0 ? pev(hit, pev_iuser1) : -1)
		}
		g_Stat[ST_REACH]++
		give_up(id, true)
	}
}

bool:sees_block(id, b, const Float:c[3])
{
	new ent = g_BEnt[b]
	if (sees(id, c, ent))
		return true
	new Float:p[3], Float:me[3]
	vec_copy(c, p)
	p[2] += g_BSize[b][2] * 0.5 - 2.0
	if (sees(id, p, ent))
		return true
	pev(id, pev_origin, me)
	new Float:d = floatmax(1.0, dist2d(me, c))
	vec_copy(c, p)
	p[0] += (me[0] - c[0]) / d * (g_BSize[b][0] * 0.5 - 2.0)
	p[1] += (me[1] - c[1]) / d * (g_BSize[b][1] * 0.5 - 2.0)
	return sees(id, p, ent)
}

// Taken the way Base Builder takes a block someone moves: theirs, see-through, not solid
grab(id, b)
{
	new ent = g_BEnt[b]
	if (g_BOp[b] >= 0)
		lift(b)
	set_pev(ent, pev_iuser1, id)
	set_pev(ent, pev_iuser3, id)
	set_pev(ent, pev_movetype, MOVETYPE_FLY)
	set_pev(ent, pev_solid, SOLID_NOT)
	new Float:color[3]
	color[0] = random_float(0.0, 255.0); color[1] = random_float(0.0, 255.0); color[2] = random_float(0.0, 255.0)
	set_pev(ent, pev_renderfx, kRenderFxPulseFast)
	set_pev(ent, pev_rendermode, kRenderTransColor)
	set_pev(ent, pev_rendercolor, color)
	set_pev(ent, pev_vuser2, color)
	set_pev(ent, pev_renderamt, 200.0)
	emit_sound(id, CHAN_ITEM, "items/gunpickup2.wav", 0.6, ATTN_NORM, 0, PITCH_NORM)
	g_Task[id] = T_CARRY
	g_TAt[id] = get_gametime()
	g_TUntil[id] = get_gametime() + (g_Marked ? floatmax(25.0, g_BFar[g_S][b] / 180.0 + 8.0) : 25.0)
	g_Stat[ST_TAKEN]++
	plan_carry(id, b)
}

// Where it'll stand to put the block in (inside, behind the opening), and the way in
plan_carry(id, b)
{
	if (sb_carry(id))
		return
	new o = g_TOp[id], k = g_Act[g_S]
	// (a door block whose door was given up: no wall place - it's let go of)
	if (o < 0)
	{
		give_up(id, false)
		return
	}
	new axis = g_OpAxis[k][o]
	new Float:depth = g_BSize[b][axis == 0 ? 1 : 0]
	new Float:along = op_mid(o) + random_float(-0.3, 0.3) * (g_OpA1[k][o] - g_OpA0[k][o])
	// (behind where it goes: the inner layer stands a block's depth further in)
	op_point(o, along, (g_OpInner[k][o] ? depth * 1.5 + 32.0 : depth * 0.5) + 60.0, g_TWork[id])
	if (!base_has(k, g_TWork[id]))
		op_point(o, along, 40.0, g_TWork[id])
	g_TLeg[id] = 2
	if (!g_Plot[k] && !in_base(id) && g_DoorOp[g_S] >= 0 && o != g_DoorOp[g_S])
	{
		// (outside: in by the door, not through the wall being built)
		op_point(g_DoorOp[g_S], door_mid(), 48.0, g_TDoor[id])
		g_TLeg[id] = 1
		go_to(id, g_TDoor[id])
	}
	else
		go_to(id, g_TWork[id])
}

Float:door_mid()
{
	new o = g_DoorOp[g_S], c0 = -1, c1 = -1
	for (new c = 0; c < g_Cells[g_S][o]; c++)
		if (g_H[g_S][o][c] < 0.0)
		{
			if (c0 < 0)
				c0 = c
			c1 = c
		}
	if (c0 < 0)
		return op_mid(o)
	return g_OpA0[g_Act[g_S]][o] + (c0 + c1 + 1) * CELL * 0.5
}

carry_tick(id, Float:now)
{
	new Float:me[3]
	pev(id, pev_origin, me)
	new st = go_status(id)
	// (put in from where it sees its place, as a player holds a block out at arm's length and more)
	if (now - g_TAt[id] > 1.2 && sees_place(id, me))
	{
		start_place(id, true)
		return
	}
	new Float:leg[3]
	if (g_TLeg[id] == 1)
		vec_copy(g_TDoor[id], leg)
	else
		vec_copy(g_TWork[id], leg)
	// (a door's or saved base's block: the last stretch to where it's put in from by its own keys, as a player walks the
	// few steps - the route's keys ran carriers into their base's walls by the door)
	if (sb_job(id) && sb_idx(g_BotBase[id]) >= SB_MAX && g_TLeg[id] == 2 && !esc_on(id))
	{
		new Float:d = dist2d(me, leg), Float:l2[3]
		vec_copy(leg, l2)
		l2[2] = me[2]
		if (d > 40.0 && d < 220.0 && floatabs(me[2] - leg[2] - 28.0) < 40.0 && walk_straight(me, l2))
		{
			botnav_stop(id)
			esc_point(id, leg, 1.5)
			return
		}
	}
	if (esc_on(id) && sb_job(id) && sb_idx(g_BotBase[id]) >= SB_MAX)
		return
	if (dist2d(me, leg) < 48.0 || st == BN_ARRIVED || (st == BN_FAILED && g_TLeg[id] == 1))
	{
		if (g_TLeg[id] == 1)
		{
			g_TLeg[id] = 2
			go_to(id, g_TWork[id])
			return
		}
		start_place(id)
		return
	}
	if (st == BN_FAILED || now > g_TUntil[id])
	{
		// (close to where it goes: put in from here; else another way there, twice)
		if (dist2d(me, g_TWork[id]) < 200.0 && in_base(id))
		{
			start_place(id)
			return
		}
		// (a door's or saved base's block: another approach from another side, up to three - not dropped on the way)
		if (sb_job(id) && sb_idx(g_BotBase[id]) >= SB_MAX && g_SbReapp[id] < 3)
		{
			g_SbReapp[id]++
			vec_copy(g_TWork[id], g_SbAvoid[id])
			g_SbAvoidAt[id] = now
			g_TUntil[id] = now + 10.0
			dbg("%d: carrying block %d, no way to where it goes in from: another side (%d)", id, g_BEnt[g_TBlk[id]], g_SbReapp[id])
			sb_carry(id)
			return
		}
		if (++g_Retry[id] <= 2 && now < g_TUntil[id] + 6.0)
		{
			g_TUntil[id] = floatmax(g_TUntil[id], now + 8.0)
			if (g_TLeg[id] == 1)
				go_to(id, g_TDoor[id])
			else
				go_to(id, g_TWork[id])
			return
		}
		// (couldn't get it there: let go of it where it is, as people do - still its own, to
		// come back for)
		dbg("%d: dropped block %d on the way", id, g_BEnt[g_TBlk[id]])
		g_Stat[ST_WAY]++
		drop_stray(id)
		give_up(id, false)
	}
}

// The lowest place along the opening's wall a block this long fits (never over the door), next
// to what's built (a wall closes up from its sides, rather than blocks spread along it); a
// fetcher by the base's sealer hands it the block instead
// Where along an opening a block goes - turned the way it'd be put in - as a careful player
// sees it: on what's there, beside the wall's end or the door's frame, never in the door, and
// not where a teammate is already bringing one (false: nowhere left for it)
bool:find_slot(id, b, o, &Float:bestS, &Float:bestBase)
{
	new k = g_Act[g_S]
	new r = best_turn(b, o)
	if (r < 0)
		return false
	new axis = g_OpAxis[k][o]
	new Float:along = g_BTurn[b][r][axis == 0 ? 0 : 1]
	new Float:width = g_OpA1[k][o] - g_OpA0[k][o]
	new cells = g_Cells[g_S][o]
	// (the wall as it'll be, with the blocks teammates are bringing in it: the next one goes on top. One
	// that's there with its block takes the lowest place, whoever else is still on the way - but not one
	// another's putting in that moment)
	new Float:h[CELLS]
	for (new c = 0; c < cells; c++)
		h[c] = g_H[g_S][o][c]
	for (new p = 1; p <= MaxClients; p++)
	{
		// (one putting its block in right now counts all the same: it's as good as there)
		if (p == id || g_TOp[p] != o || g_BotBase[p] != g_S || (g_Task[p] != T_PLACE && (g_Here || (g_Task[p] != T_FETCH && g_Task[p] != T_CARRY))))
			continue
		// (nor one long on its way and still far off - out of its way, stuck, or the far side of the
		// map: the gap waited for it the whole build and was still open at the end. Near the end only
		// one about there counts)
		if (g_Task[p] != T_PLACE && !coming_soon(p, o))
			continue
		for (new c = 0; c < cells; c++)
		{
			new Float:c0 = c * CELL
			if (h[c] >= 0.0 && c0 + CELL > g_PlanS[p] + 2.0 && c0 < g_PlanS[p] + g_PlanA[p] - 2.0)
				h[c] = floatmax(h[c], g_PlanTop[p])
		}
	}
	// the door, as a stretch along the opening
	new Float:d0 = 99999.0, Float:d1 = -99999.0
	for (new c = 0; c < cells; c++)
		if (h[c] < 0.0)
		{
			d0 = floatmin(d0, c * CELL)
			d1 = floatmax(d1, (c + 1) * CELL)
		}
	// (laid as a wall is laid: course on course, each block on a level bed - not bridged over a dip, which
	// leaves a hole under it that only a block stood in front of stops; flush with the tops beside it; not
	// far over the wall's top line; past an end only buried in the map's own wall, not poking out the far
	// side of it or into the open. How fussy is the builder's: g_Bed, g_Neat)
	new Float:tall = g_BTurn[b][r][2], Float:depth = g_BTurn[b][r][axis == 0 ? 1 : 0], Float:top = g_OpTop[k][o]
	new Float:across = g_OpInner[k][o] ? depth * 0.5 + 1.0 : -depth * 0.5
	new Float:tol = g_Bed[id] > 0.0 ? g_Bed[id] : 8.0, Float:neat = g_Neat[id]
	// (someone out past this opening with no other way back: it stays one a player walks through - gates)
	new bool:guard = gate_guard(id, o)
	new Float:bestScore = 999999.0, Float:bridgeScore = 999999.0, Float:bridgeS, Float:bridgeBase
	for (new i = 0; i <= cells + 3; i++)
	{
		// (each cell's start, the block put flush with the far end, up against either side of the door,
		// in the middle - a long one pushed into the map's own wall, as people do)
		new Float:st = i < cells ? i * CELL : i == cells ? width - along : i == cells + 1 ? d0 - along : i == cells + 2 ? d1 : (width - along) * 0.5
		if (i > cells && i < cells + 3 && d1 <= d0)
			continue
		if (st < -160.0 || st + along > width + 224.0)
			continue
		if (st + along > d0 && st < d1)
			continue
		new Float:base = 0.0, Float:low = 99999.0, covered, needing
		for (new c = 0; c < cells; c++)
		{
			new Float:c0 = c * CELL
			if (c0 + CELL * 0.5 < st || c0 + CELL * 0.5 > st + along)
				continue
			covered++
			base = floatmax(base, h[c])
			low = floatmin(low, h[c])
			if (h[c] < top)
				needing++
		}
		if (!covered || !needing || base >= top)
			continue
		// (past an end of the opening: buried in the map's wall all the way, or not at all)
		if ((st < -8.0 && !in_map_wall(o, 0.0, st, across, base, base + tall))
			|| (st + along > width + 8.0 && !in_map_wall(o, width, st + along, across, base, base + tall)))
			continue
		// (it'd shut the way back for someone out there)
		if (guard && !walk_left(h, cells, st, along, base + tall))
			continue
		new Float:score = base * 2.0 - needing * 4.0 + (covered - needing) * 10.0
		// (beside the wall's end, the door's frame or a block already at this height: the wall
		// grows from there)
		new l = floatround(st / CELL, floatround_floor) - 1, rr = floatround((st + along) / CELL, floatround_ceil)
		new bool:leftOk = st <= 4.0 || (l >= 0 && l < cells && (h[l] < 0.0 || h[l] > base + 8.0))
		new bool:rightOk = st + along >= width - 4.0 || (rr >= 0 && rr < cells && (h[rr] < 0.0 || h[rr] > base + 8.0))
		if (leftOk || rightOk)
			score -= 8.0
		if (leftOk && rightOk)
			score -= 4.0
		// (its top level with the tops beside it: a course, not a step)
		if (l >= 0 && l < cells && h[l] > 0.0 && floatabs(h[l] - (base + tall)) < 5.0)
			score -= 6.0 * neat
		if (rr >= 0 && rr < cells && h[rr] > 0.0 && floatabs(h[rr] - (base + tall)) < 5.0)
			score -= 6.0 * neat
		// (sticking up well over the wall's top line, or out past its end into the map's wall: a fitting one first)
		if (base + tall > top + 12.0)
			score += (base + tall - top - 12.0) * 0.3 * neat
		score += (floatmax(0.0, -st) + floatmax(0.0, st + along - width)) * 0.05
		if (base - low <= tol)
		{
			if (score < bestScore)
			{
				bestScore = score
				bestS = st
				bestBase = base
			}
		}
		else if (base - low <= 40.0 && score + (base - low) * 0.5 < bridgeScore)
		{
			bridgeScore = score + (base - low) * 0.5
			bridgeS = st
			bridgeBase = base
		}
	}
	g_SlotFront = false
	g_SlotBridge = false
	if (bestScore < 999999.0)
		return true
	// a gap shorter than the block, between wall that's up: the block in front of it, on the floor,
	// over the gap and the wall either side (as people stop a hole they can't fit a block into)
	// (a thin one only: the wall check's box runs 48 out from the line, and a block further out
	// than that isn't in the way of it)
	new bool:found
	for (new c = 0; c < cells && g_BTurn[b][r][axis == 0 ? 1 : 0] <= 44.0; )
	{
		if (h[c] < 0.0 || h[c] >= g_OpTop[k][o])
		{
			c++
			continue
		}
		new e = c
		while (e + 1 < cells && h[e + 1] >= 0.0 && h[e + 1] < g_OpTop[k][o])
			e++
		new Float:g0 = c * CELL, Float:g1 = (e + 1) * CELL
		if (g1 - g0 <= along)
		{
			new Float:st = floatclamp((g0 + g1) * 0.5 - along * 0.5, 0.0, floatmax(0.0, width - along))
			if (!(st + along > d0 && st < d1) && st <= g0 + 2.0 && st + along >= g1 - 2.0)
			{
				// (on top of what's in front of it already: a second one put on the floor went into the
				// first - twelve of them in one spot, the gap over them open)
				new Float:on
				for (new q = c; q <= e; q++)
					on = floatmax(on, h[q])
				if (guard && !walk_left(h, cells, st, along, on + tall))
				{
					c = e + 1
					continue
				}
				bestS = st
				bestBase = on
				found = true
				break
			}
		}
		c = e + 1
	}
	g_SlotFront = found
	if (found)
		return true
	// (no level bed for it anywhere along the wall, nor a gap to stand it in front of: over a shallow dip after
	// all - the wall's top closes, the sealing pass finds what's under it. Never over a deep one: that's a hole
	// under a lintel, and a block that fits it is the one to fetch)
	if (bridgeScore < 999999.0)
	{
		bestS = bridgeS
		bestBase = bridgeBase
		g_SlotBridge = true
		return true
	}
	return false
}

// The part of a block past an end of opening o (from a to e along it, from the opening's start) buried in the
// map's own wall: halfway along it and at its far end, low and high in it. A long one shoved into the wall, as
// people do - not one poking out the far side or into the open (a plot's corner, a room's)
bool:in_map_wall(o, Float:a, Float:e, Float:across, Float:z0, Float:z1)
{
	new k = g_Act[g_S], Float:p[3]
	for (new i = 0; i < 2; i++)
	{
		new Float:at = i ? e + (e > a ? -2.0 : 2.0) : (a + e) * 0.5
		op_point(o, g_OpA0[k][o] + at, across, p)
		for (new j = 0; j < 2; j++)
		{
			p[2] = g_OpZ[k][o] + (j ? floatmax(z0 + 8.0, z1 - 8.0) : z0 + 8.0)
			if (engfunc(EngFunc_PointContents, p) != CONTENTS_SOLID)
				return false
		}
	}
	return true
}

// A teammate bringing a block to opening o that'll be there soon: not long on its way, or close by
bool:coming_soon(p, o)
{
	new Float:now = get_gametime(), Float:at[3], Float:me[3]
	op_point(o, op_mid(o), 0.0, at)
	pev(p, pev_origin, me)
	new Float:d = get_distance_f(me, at)
	if (d < 350.0)
		return true
	if (g_BuildEnd - now < 20.0)
		return false
	return now - g_TAt[p] < 10.0
}

// How long a block lies along an opening, turned the way it'd go in
Float:turn_along(b, o)
{
	new r = best_turn(b, o)
	return r < 0 ? 0.0 : g_BTurn[b][r][g_OpAxis[g_Act[g_S]][o] == 0 ? 0 : 1]
}

Float:turn_tall(b, o)
{
	new r = best_turn(b, o)
	return r < 0 ? 0.0 : g_BTurn[b][r][2]
}

// A block lying in or right by the door's gap (dropped there, it shuts the builders out)
bool:blocks_door(b)
{
	new o = g_DoorOp[g_S]
	if (o < 0 || !pev_valid(g_BEnt[b]))
		return false
	new k = g_Act[g_S]
	new Float:c[3]
	block_center(b, c)
	if (floatabs(c[2] - (g_OpZ[k][o] + g_BSize[b][2] * 0.5)) > 96.0)
		return false
	new axis = g_OpAxis[k][o]
	new Float:along = axis == 0 ? c[0] : c[1]
	new Float:across = ((axis == 0 ? c[1] : c[0]) - g_OpLine[k][o]) * g_OpIn[k][o]
	new Float:ha = g_BSize[b][axis == 0 ? 0 : 1] * 0.5, Float:hd = g_BSize[b][axis == 0 ? 1 : 0] * 0.5
	new Float:mid = door_mid()
	return along + ha > mid - DOOR_W * 0.5 - 12.0 && along - ha < mid + DOOR_W * 0.5 + 12.0
		&& across + hd > -120.0 && across - hd < 140.0
}

// A block whose middle's put there would stand in the way in: the door's gap, and a player's way
// either side of it
bool:in_lane(b, const Float:at[3])
{
	new o = g_DoorOp[g_S], k = g_Act[g_S]
	if (o < 0)
		return false
	new al = g_OpAxis[k][o] == 0 ? 0 : 1
	new Float:d = (at[1 - al] - g_OpLine[k][o]) * g_OpIn[k][o], Float:h = g_BSize[b][1 - al] * 0.5
	return floatabs(at[al] - door_mid()) < g_BSize[b][al] * 0.5 + 18.0 && d + h > -100.0 && d - h < 90.0
		&& at[2] - g_BSize[b][2] * 0.5 < g_OpZ[k][o] + 108.0 && at[2] + g_BSize[b][2] * 0.5 > g_OpZ[k][o] + 4.0
}

// A block right in the door's gap, low enough to stop a player
bool:in_doorway(b)
{
	new o = g_DoorOp[g_S], k = g_Act[g_S]
	if (o < 0 || !pev_valid(g_BEnt[b]))
		return false
	new Float:c[3], al = g_OpAxis[k][o] == 0 ? 0 : 1
	block_center(b, c)
	new Float:d = (c[1 - al] - g_OpLine[k][o]) * g_OpIn[k][o]
	return floatabs(c[al] - door_mid()) < g_BSize[b][al] * 0.5 + 15.0 && floatabs(d) < g_BSize[b][1 - al] * 0.5 + 64.0
		&& c[2] - g_BSize[b][2] * 0.5 < g_OpZ[k][o] + 72.0 && c[2] + g_BSize[b][2] * 0.5 > g_OpZ[k][o] + 4.0
}

// The place its block goes, in sight and near enough to put it in from here
bool:sees_place(id, const Float:me[3])
{
	new saved = sb_sees(id, me)
	if (saved >= 0)
		return saved > 0
	new b = g_TBlk[id], o = g_TOp[id], k = g_Act[g_S]
	// (no wall opening for it - a door's sill or lid whose door was given up while it carried: nowhere to put it)
	if (o < 0 || b < 0)
		return false
	new Float:p[3], Float:d
	op_point(o, g_OpA0[k][o] + g_PlanS[id] + g_PlanA[id] * 0.5, 0.0, p)
	p[2] = g_OpZ[k][o] + 40.0
	d = get_distance_f(me, p)
	if (d > 550.0)
		return false
	// (not while it stands in the way itself)
	if (d < 72.0 + g_PlanA[id] * 0.5)
		return in_base(id) && d > 72.0 && sees(id, p, g_BEnt[b])
	return sees(id, p, g_BEnt[b])
}

start_place(id, bool:afar = false, bool:again = false)
{
	if (sb_start_place(id))
		return
	new b = g_TBlk[id], o = g_TOp[id], k = g_Act[g_S]
	if (o < 0)
	{
		give_up(id, false)
		return
	}
	botnav_stop(id)
	if (!afar && hand_over(id))
		return
	new Float:bestS, Float:bestBase
	g_Here = true
	new bool:fits = op_need(o) > 0 && find_slot(id, b, o, bestS, bestBase)
	g_Here = false
	if (!fits)
	{
		// (filled up meanwhile: another opening with a place for it - the nearest - or the inner
		// layer once the walls are up; else it goes back where it came from)
		new other = -1, Float:near = 999999.0, Float:me[3], Float:p[3], Float:ts, Float:tb, Float:otherS
		new bool:outer = !outer_done()
		pev(id, pev_origin, me)
		for (new q = 0; q < g_OpN[k]; q++)
		{
			if (q == o || !op_need(q) || (outer && g_OpInner[k][q]) || !find_slot(id, b, q, ts, tb))
				continue
			op_point(q, op_mid(q), 0.0, p)
			new Float:d = dist2d(me, p)
			if (d < near)
			{
				near = d
				other = q
				otherS = ts
			}
		}
		if (other < 0)
		{
			if (get_pcvar_num(g_pDebug))
			{
				new h[48]
				cells_str(o, h, charsmax(h))
				dbg("%d: nowhere left for block %d at opening %d (%s, %d needing) nor any other", id, g_BEnt[b], o, h, op_need(o))
			}
			g_Stat[ST_FULL]++
			drop_stray(id)
			give_up(id, false)
			return
		}
		g_Workers[g_S][o]--
		g_Workers[g_S][other]++
		g_TOp[id] = other
		g_PlanS[id] = otherS
		g_PlanA[id] = turn_along(b, other)
		g_PlanTop[id] = g_OpTop[k][other]
		plan_carry(id, b)
		return
	}
	// (then turned to lie along the wall, the rotate key pressed once or twice)
	new turns = best_turn(b, o)
	if (turns > 0)
	{
		for (new t = 0; t < turns; t++)
			turn_block(b)
		vec_copy(g_BSize[b], g_BTurn[b][0])
		g_BTurns[b] = 1
	}
	new axis = g_OpAxis[k][o]
	new Float:along = g_BSize[b][axis == 0 ? 0 : 1], Float:depth = g_BSize[b][axis == 0 ? 1 : 0], Float:tall = g_BSize[b][2]
	new cells = g_Cells[g_S][o]
	// the door, as a stretch along the opening
	new Float:d0 = 99999.0, Float:d1 = -99999.0
	for (new c = 0; c < cells; c++)
		if (g_H[g_S][o][c] < 0.0)
		{
			d0 = floatmin(d0, c * CELL)
			d1 = floatmax(d1, (c + 1) * CELL)
		}
	// sloppy hands
	new Float:j = g_Jit[id]
	new Float:s = bestS + random_float(-j, j)
	// (never into the door, though: that's the way back in)
	if (d1 > d0)
	{
		if (bestS + along <= d0)
			s = floatmin(s, d0 - along)
		else
			s = floatmax(s, d1)
	}
	// (the outer wall on the line, outside it; the inner layer right behind it; a block stopping
	// a short gap a block's depth further out - or in, for the inner layer)
	new bool:front = g_SlotFront
	g_PBridge[id] = g_SlotBridge
	// (a block on top of others stands out as far as the thickest of them, never in from it: that's a
	// step zombies climb)
	// (in front of the wall a corridor narrower than the block and a player side by side - aztec's base 1's door wall, 92
	// to the corridor's far side: its blocks inside the line, as a player walls a passage he still has to walk along. Laid
	// out in it, a 66 block left 26, and the builders coming the long way round to the door stood against it the prep
	// through, 3 or fewer in 5 rounds in 26)
	// (and room to spare past it: the bots' way along a corridor goes by its mesh, not round a block's edge - a 34 block
	// laid out in the 80 left 46, and they stood against it)
	new bool:inLine = !g_OpInner[k][o] && op_clear(o) < depth + 64.0
	new Float:across = (g_OpInner[k][o] || inLine ? depth * 0.5 + 1.0 : -depth * 0.5) + random_float(-j, j) * 0.5
	if (inLine)
		front = false
	if (!g_OpInner[k][o] && !inLine)
	{
		// (flush with the outer face of what's under it, not past it: a block out further than the one
		// below is a step up, one further than that a foothold in the air)
		new Float:under
		for (new c = 0; c < cells; c++)
		{
			new Float:c0 = c * CELL
			if (c0 + CELL * 0.5 >= s && c0 + CELL * 0.5 <= s + along)
				under = floatmax(under, g_OutC[g_S][o][c])
		}
		if (bestBase > 8.0)
			across -= floatmax(0.0, floatmin(under, 96.0) - depth)
		for (new c = 0; c < cells; c++)
		{
			new Float:c0 = c * CELL
			if (c0 + CELL * 0.5 >= s && c0 + CELL * 0.5 <= s + along)
				g_OutC[g_S][o][c] = floatmax(g_OutC[g_S][o][c], floatmin(floatmax(depth, under), 96.0))
		}
		g_OutD[g_S][o] = floatmax(g_OutD[g_S][o], floatmin(depth, 96.0))
	}
	if (front)
		across += depth
	new Float:z = g_OpZ[k][o] + bestBase + random_float(0.0, j * 0.5) + tall * 0.5
	new Float:to[3]
	op_point(o, g_OpA0[k][o] + s + along * 0.5, across, to)
	to[2] = z
	// (set down on what's really there, as a player lowers a block onto the wall: the plan's heights are
	// what it expects - the mesh's floor can be a few units off the ground, a block it counted on may not
	// be there - and a block hung over air is a gap under it)
	new Float:rest, inside
	new bool:under = support_under(id, b, to, rest, inside)
	// (something low in its place - a curb, a block the plan didn't know of: on top of that, that stretch
	// is that much higher than the plan had it)
	if (inside >= 5)
	{
		new Float:up[3], Float:rest2, in2
		vec_copy(to, up)
		up[2] += 56.0
		if (support_under(id, b, up, rest2, in2) && in2 < 5 && rest2 > to[2] - tall * 0.5)
		{
			for (new c = 0; c < cells; c++)
			{
				new Float:c0 = c * CELL
				if (c0 + CELL * 0.5 >= s && c0 + CELL * 0.5 <= s + along && g_H[g_S][o][c] >= 0.0)
					g_H[g_S][o][c] = floatmax(g_H[g_S][o][c], rest2 - g_OpZ[k][o])
			}
			dbg("%d: something %.0f high in the place for block %d at opening %d: on top of it", id, rest2 - (to[2] - tall * 0.5), g_BEnt[b], o)
			inside = 0
			under = true
			rest = rest2
		}
	}
	// (its place has something tall in it already - a block the plan didn't know of: that stretch is
	// higher than the plan has it - the wall check lowers it again if it's not. Another place, once; else
	// let go of it)
	if (inside >= 5)
	{
		for (new c = 0; c < cells; c++)
		{
			new Float:c0 = c * CELL
			if (c0 + CELL * 0.5 >= s && c0 + CELL * 0.5 <= s + along && g_H[g_S][o][c] >= 0.0)
				g_H[g_S][o][c] = floatmax(g_H[g_S][o][c], z + tall * 0.5 - g_OpZ[k][o])
		}
		dbg("%d: the place for block %d at opening %d is taken (%d of 9 points in something): %s", id, g_BEnt[b], o, inside, again ? "let go" : "another")
		if (!again)
		{
			start_place(id, afar, true)
			return
		}
		g_Stat[ST_FULL]++
		drop_stray(id)
		give_up(id, false)
		return
	}
	if (under)
	{
		z = rest + tall * 0.5 + random_float(0.0, 1.0)
		to[2] = z
	}
	// (across the door's way in, as one for the wall round the corner comes out: that stretch is left)
	if (o != g_DoorOp[g_S] && in_lane(b, to))
	{
		for (new c = 0; c < cells; c++)
			if (c * CELL >= s - 1.0 && (c + 1) * CELL <= s + along + 1.0 && g_H[g_S][o][c] >= 0.0)
				g_H[g_S][o][c] = floatmax(g_H[g_S][o][c], g_OpTop[k][o])
		g_Stat[ST_FULL]++
		drop_stray(id)
		give_up(id, false)
		return
	}
	// (the door walked through with it there, a step at a time: shut by it, that stretch is left, as the door's
	// lane is. Someone it'd shut in, or shut out past a gate, is waited for as it's put in - place_tick)
	new who
	if (place_unsafe(id, b, o, to, s, along, z + tall * 0.5 - g_OpZ[k][o], who) == 2)
	{
		for (new c = 0; c < cells; c++)
			if (c * CELL >= s - 1.0 && (c + 1) * CELL <= s + along + 1.0 && g_H[g_S][o][c] >= 0.0)
				g_H[g_S][o][c] = floatmax(g_H[g_S][o][c], g_OpTop[k][o])
		dbg("%d: block %d at opening %d would shut the door: that stretch left", id, g_BEnt[b], o)
		g_Stat[ST_DOORSHUT]++
		drop_stray(id)
		give_up(id, false)
		return
	}
	// (where it's going, for the teammates' plans: the wall's cells rise once it's in - raised now, a block
	// that never got there left them standing high over nothing, and the next went on top of air)
	g_PlanS[id] = s
	g_PlanA[id] = along
	g_PlanTop[id] = z + tall * 0.5 - g_OpZ[k][o]
	block_center(b, g_PFrom[id])
	vec_copy(to, g_PTo[id])
	g_PBase[id] = bestBase
	g_PFront[id] = front
	g_Task[id] = T_PLACE
	g_TAt[id] = get_gametime()
}

// A fetcher at the base hands its block to the base's sealer when it's close and free: the
// sealer takes it from there and puts it in (true: handed over)
bool:hand_over(id)
{
	new sl = g_Sealer[g_S], b = g_TBlk[id]
	if (!sl || sl == id || !human_bot(sl) || g_BotBase[sl] != g_BotBase[id] || b < 0)
		return false
	if (g_Task[sl] != T_WAIT && g_Task[sl] != T_LOITER && g_Task[sl] != T_NONE)
		return false
	if (g_Placed[sl] >= max_blocks(sl) || g_BuildEnd - get_gametime() < 5.0)
		return false
	new Float:me[3], Float:at[3]
	pev(id, pev_origin, me)
	pev(sl, pev_origin, at)
	if (get_distance_f(me, at) > 300.0)
		return false
	new o = g_TOp[id]
	if (o < 0)
		return false
	if (!op_need(o) && g_Task[sl] == T_WAIT && op_need(g_TLeg[sl]))
	{
		g_Workers[g_S][o]--
		o = g_TLeg[sl]
		g_Workers[g_S][o]++
	}
	new ent = g_BEnt[b], Float:now = get_gametime()
	set_pev(ent, pev_iuser1, sl)
	set_pev(ent, pev_iuser3, sl)
	g_BBy[b] = sl
	g_TBlk[sl] = b
	g_TOp[sl] = o
	// (the place it was bringing it to is the sealer's now)
	g_PlanS[sl] = o == g_TOp[id] ? g_PlanS[id] : 0.0
	g_PlanA[sl] = o == g_TOp[id] ? g_PlanA[id] : 0.0
	g_PlanTop[sl] = g_PlanTop[id]
	g_Task[sl] = T_CARRY
	g_TAt[sl] = now
	g_TUntil[sl] = now + 10.0
	g_Retry[sl] = 0
	plan_carry(sl, b)
	g_TBlk[id] = -1
	g_TOp[id] = -1
	g_Task[id] = T_NONE
	g_Quota[id]--
	g_NextJob[id] = now + random_float(0.3, 1.2)
	g_Stat[ST_HANDED]++
	emit_sound(sl, CHAN_ITEM, "items/gunpickup2.wav", 0.5, ATTN_NORM, 0, PITCH_NORM)
	dbg("%d: handed block %d to %d", id, ent, sl)
	return true
}

place_tick(id, Float:now)
{
	new b = g_TBlk[id]
	if (now - g_TAt[id] < 0.6)
		return
	new Float:lo[3], Float:hi[3]
	for (new i = 0; i < 3; i++)
	{
		lo[i] = g_PTo[id][i] - g_BSize[b][i] * 0.5 - 2.0
		hi[i] = g_PTo[id][i] + g_BSize[b][i] * 0.5 + 2.0
	}
	// (a person's block there: their wall, not the bots' - that stretch is up)
	if (person_block_in(lo, hi))
	{
		if (g_TOp[id] >= 0)
			for (new c = 0; c < g_Cells[g_S][g_TOp[id]]; c++)
			{
				new Float:c0 = g_OpA0[g_Act[g_S]][g_TOp[id]] + c * CELL
				new Float:along = g_OpAxis[g_Act[g_S]][g_TOp[id]] == 0 ? g_PTo[id][0] : g_PTo[id][1]
				if (c0 + CELL > along - g_PlanA[id] * 0.5 && c0 < along + g_PlanA[id] * 0.5 && g_H[g_S][g_TOp[id]][c] >= 0.0)
					g_H[g_S][g_TOp[id]][c] = g_OpTop[g_Act[g_S]][g_TOp[id]]
			}
		g_Stat[ST_BLOCKED]++
		drop_stray(id)
		give_up(id, false)
		return
	}
	// (and with it there nobody near is shut in, the door still lets a player through, nobody out past a gate
	// is shut out - checked again as it goes in: things moved since it was planned)
	new tw, why = sb_job(id) ? 0 : place_unsafe(id, b, g_TOp[id], g_PTo[id], g_PlanS[id], g_PlanA[id], g_PlanTop[id], tw)
	if (why == 2)
	{
		dbg("%d: block %d would shut the door now: not put in", id, g_BEnt[b])
		g_Stat[ST_DOORSHUT]++
		drop_stray(id)
		give_up(id, false)
		return
	}
	if (why)
	{
		// (shut in or out: they're told to come in, or to move; it waits as for someone in its place)
		if (now - g_TAt[id] < 0.8)
			dbg("%d: block %d held back: it'd shut %d %s", id, g_BEnt[b], tw, why == 3 ? "out past a gate" : "in")
		// (the one putting it in, in the nook it'd shut: it backs off first - the block goes in from where it is)
		if (tw == id && now - g_TAt[id] < 0.8 && g_Act[g_S] >= 0)
		{
			new Float:c[3]
			vec_copy(g_Center[g_Act[g_S]], c)
			go_to(id, c)
		}
		else
			come_in(tw)
		if (now - g_TAt[id] >= 6.0)
		{
			g_Stat[ST_TRAP]++
			log_amx("[botbuild] block %d not put in: it'd shut %s %d %s (6 s)", g_BEnt[b], is_user_bot(tw) ? "bot" : "player", tw, why == 3 ? "out past a gate" : "in")
			drop_stray(id)
			give_up(id, false)
		}
		else if (why == 1)
			step_aside(lo, hi)
		return
	}
	if (box_taken(lo, hi) || sb_traps(id))
	{
		// (someone in the way: wait for them to move, then let go of it where it is. Bots get out of it)
		step_aside(lo, hi)
		if (now - g_TAt[id] < 6.0)
			return
		if (get_pcvar_num(g_pDebug))
		{
			new who[128], n, Float:p[3]
			for (new q = 1; q <= MaxClients; q++)
			{
				if (!is_user_alive(q))
					continue
				pev(q, pev_origin, p)
				if (p[0] > lo[0] - 16.0 && p[0] < hi[0] + 16.0 && p[1] > lo[1] - 16.0 && p[1] < hi[1] + 16.0 && p[2] > lo[2] - 36.0 && p[2] < hi[2] + 36.0)
					n += formatex(who[n], charsmax(who) - n, " %d(%s%s task %d)", q, is_user_bot(q) ? "bot" : "person", g_DoorHold[q] ? ", door holder" : "", g_Task[q])
			}
			dbg("%d: block %d not put in: in the way for 6 s:%s", id, g_BEnt[b], who)
		}
		g_Stat[ST_BLOCKED]++
		drop_stray(id)
		give_up(id, false)
		return
	}
	reseat(id, b)
	set_block_center(b, g_PTo[id])
	settle(b, id)
	place_audit(id, b)
	raise_cells(id, b)
	note_placed(b, g_TOp[id], g_PlanS[id], g_PlanA[id], g_PBridge[id], g_PFront[id])
	g_BState[b] = B_PLACED
	put_at(b)
	g_Quota[id]--
	g_Placed[id]++
	g_Stat[ST_PLACED]++
	if (g_TOp[id] >= 0 && g_Workers[g_S][g_TOp[id]] > 0)
		g_Workers[g_S][g_TOp[id]]--
	g_TBlk[id] = -1
	g_TOp[id] = -1
	g_Task[id] = T_NONE
	g_NextJob[id] = now + random_float(0.3, 1.2)
	dbg("%d: placed block %d", id, g_BEnt[b])
}

// The bots standing where a block's about to go, off it
step_aside(const Float:lo[3], const Float:hi[3])
{
	new Float:p[3], Float:v[3]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!human_bot(id) || g_RpBase[id] >= 0)
			continue
		pev(id, pev_origin, p)
		if (p[0] < lo[0] - 17.0 || p[0] > hi[0] + 17.0 || p[1] < lo[1] - 17.0 || p[1] > hi[1] + 17.0 || p[2] < lo[2] - 40.0 || p[2] > hi[2] + 40.0)
			continue
		// (the shorter way out of it)
		new ac = hi[0] - lo[0] < hi[1] - lo[1] ? 0 : 1
		// (a step out by its keys, the way it faces turned to it, for a moment - its walk keys, nothing else)
		v[ac] = p[ac] > (lo[ac] + hi[ac]) * 0.5 ? 1.0 : -1.0
		v[1 - ac] = 0.0
		g_StepOutDir[id][0] = v[0]
		g_StepOutDir[id][1] = v[1]
		g_StepOutUntil[id] = get_gametime() + 0.45
		// (and somewhere to stand out of it: one carrying a block to a place right there walked straight
		// back in - a block waited 6 s and was let go of. Not one putting its own in)
		if (g_Task[id] == T_PLACE || get_gametime() < g_OutUntil[id])
			continue
		new Float:out[3]
		vec_copy(p, out)
		out[ac] = p[ac] > (lo[ac] + hi[ac]) * 0.5 ? hi[ac] + 40.0 : lo[ac] - 40.0
		g_OutUntil[id] = get_gametime() + 3.0
		if (g_Task[id] == T_CARRY)
		{
			vec_copy(out, g_TWork[id])
			g_TLeg[id] = 2
		}
		// (one waiting about is held there by the brain, not walking a route: held somewhere else)
		if (g_Brain && (g_Task[id] == T_LOITER || g_Task[id] == T_NONE || g_Task[id] == T_WAIT))
			server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 24 0 160", id, out[0], out[1], out[2])
		else
			go_to(id, out)
	}
}

// The block it's putting in, put in now (false: someone's in the way)
bool:finish_place(id)
{
	new b = g_TBlk[id]
	if (b < 0 || !pev_valid(g_BEnt[b]))
		return false
	new Float:lo[3], Float:hi[3]
	for (new i = 0; i < 3; i++)
	{
		lo[i] = g_PTo[id][i] - g_BSize[b][i] * 0.5 - 2.0
		hi[i] = g_PTo[id][i] + g_BSize[b][i] * 0.5 + 2.0
	}
	new who
	if (box_taken(lo, hi) || (!sb_job(id) && place_unsafe(id, b, g_TOp[id], g_PTo[id], g_PlanS[id], g_PlanA[id], g_PlanTop[id], who)))
		return false
	reseat(id, b)
	set_block_center(b, g_PTo[id])
	settle(b, id)
	place_audit(id, b)
	raise_cells(id, b)
	note_placed(b, g_TOp[id], g_PlanS[id], g_PlanA[id], g_PBridge[id], g_PFront[id])
	g_BState[b] = B_PLACED
	put_at(b)
	g_Placed[id]++
	g_Stat[ST_PLACED]++
	return true
}

// What a block's to sit on, looked at again as it goes in: a teammate's block it was to go on may not
// have got there after all (one hung 64 over the ground on aztec)
reseat(id, b)
{
	if (g_TOp[id] < 0)
		return
	new Float:rest, inside
	if (support_under(id, b, g_PTo[id], rest, inside) && inside < 5 && floatabs(g_PTo[id][2] - g_BSize[b][2] * 0.5 - rest) > 4.0)
		g_PTo[id][2] = rest + g_BSize[b][2] * 0.5
}

// The wall as it is now a block's in: the cells it covers rise to its top (if it sits on what's there,
// or stands in front of a gap)
raise_cells(id, b)
{
	new o = g_TOp[id], k = g_Act[g_S]
	if (o < 0 || k < 0)
		return
	new Float:bottom = g_PTo[id][2] - g_BSize[b][2] * 0.5 - g_OpZ[k][o], Float:top = g_PTo[id][2] + g_BSize[b][2] * 0.5 - g_OpZ[k][o]
	new Float:s = g_PlanS[id], Float:along = g_PlanA[id]
	for (new c = 0; c < g_Cells[g_S][o]; c++)
	{
		new Float:c0 = c * CELL
		if (c0 + CELL * 0.5 < s || c0 + CELL * 0.5 > s + along || g_H[g_S][o][c] < 0.0)
			continue
		if (g_PFront[id] || bottom <= g_H[g_S][o][c] + 4.0)
			g_H[g_S][o][c] = floatmax(g_H[g_S][o][c], top)
	}
}

// What a block put at "at" comes to rest on: the highest thing under its footprint, a few points across
// it, from a little over its bottom down (no higher: a ledge of the map's over its middle isn't what it
// stands on), itself out of the way; a block a teammate is setting in place this moment counts as there
// (false: nothing within reach under it). "rest" is that height
bool:support_under(id, b, const Float:at[3], &Float:rest, &inside = 0)
{
	new ent = g_BEnt[b], was = pev(ent, pev_solid), Float:p[3], Float:q[3], Float:f, bool:any
	inside = 0
	// (blocks nobody's moved don't count: Base Builder takes them all away when the prep starts - one lying
	// on the wall's line had a block put on top of it, 96 over the ground once it was gone)
	blocks_off()
	set_pev(ent, pev_solid, SOLID_NOT)
	rest = -99999.0
	new Float:from = at[2] - g_BSize[b][2] * 0.5 + 8.0
	for (new i = 0; i < 9; i++)
	{
		p[0] = at[0] + ((i % 3) - 1) * (g_BSize[b][0] * 0.5 - 3.0)
		p[1] = at[1] + ((i / 3) - 1) * (g_BSize[b][1] * 0.5 - 3.0)
		p[2] = from
		vec_copy(p, q)
		q[2] = from - 168.0
		engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, ent, 0)
		get_tr2(0, TR_flFraction, f)
		if (get_tr2(0, TR_StartSolid))
		{
			// (in another block: its place is taken. In the map's own wall it's meant to be - a wall's
			// end runs into it - and nothing's said)
			new hit = get_tr2(0, TR_pHit), cls[12]
			if (hit > MaxClients && hit != ent && pev_valid(hit))
				pev(hit, pev_classname, cls, charsmax(cls))
			if (equal(cls, "func_wall") && is_block(hit))
				inside++
			continue
		}
		if (f < 1.0)
		{
			any = true
			rest = floatmax(rest, p[2] - 168.0 * f)
		}
		// (a teammate's block on its way into its place right there)
		for (new m = 1; m <= MaxClients; m++)
		{
			new mb = g_TBlk[m]
			if (m == id || g_Task[m] != T_PLACE || mb < 0 || mb == b)
				continue
			new Float:top = g_PTo[m][2] + g_BSize[mb][2] * 0.5
			if (top > from + 1.0 || top < from - 168.0 || floatabs(p[0] - g_PTo[m][0]) > g_BSize[mb][0] * 0.5 - 1.0 || floatabs(p[1] - g_PTo[m][1]) > g_BSize[mb][1] * 0.5 - 1.0)
				continue
			any = true
			rest = floatmax(rest, top)
		}
	}
	blocks_on()
	set_pev(ent, pev_solid, was)
	return any
}

// Let go: solid again where it is, as Base Builder leaves a block someone dropped
settle(b, id)
{
	new ent = g_BEnt[b]
	set_pev(ent, pev_rendermode, kRenderNormal)
	set_pev(ent, pev_renderfx, kRenderFxNone)
	set_pev(ent, pev_iuser3, 0)
	set_pev(ent, pev_iuser2, id)
	set_pev(ent, pev_movetype, MOVETYPE_PUSH)
	set_pev(ent, pev_solid, SOLID_BSP)
	new Float:o[3]
	pev(ent, pev_origin, o)
	engfunc(EngFunc_SetOrigin, ent, o)
	emit_sound(id, CHAN_ITEM, "items/ammopickup2.wav", 0.5, ATTN_NORM, 0, PITCH_NORM)
}

// The block it carries let go of: where it is (here), or back where it came from (unowned
// again) when that's on someone
drop_block(id, bool:here)
{
	if (id < 1 || id > 32)
		return
	new b = g_TBlk[id]
	if (b < 0 || (g_Task[id] != T_CARRY && g_Task[id] != T_PLACE) || !pev_valid(g_BEnt[b]))
		return
	new Float:c[3], Float:lo[3], Float:hi[3]
	block_center(b, c)
	for (new i = 0; i < 3; i++)
	{
		lo[i] = c[i] - g_BSize[b][i] * 0.5 - 2.0
		hi[i] = c[i] + g_BSize[b][i] * 0.5 + 2.0
	}
	if (here && !box_taken(lo, hi) && !blocks_door(b))
	{
		settle(b, id)
		g_BState[b] = B_PLACED
		put_at(b)
	}
	else
	{
		engfunc(EngFunc_SetOrigin, g_BEnt[b], g_BHome[b])
		settle(b, id)
		set_pev(g_BEnt[b], pev_iuser1, 0)
		set_pev(g_BEnt[b], pev_iuser2, 0)
		g_BState[b] = B_FREE
	}
	g_Task[id] = T_NONE
}

// Let go of a block it couldn't get there: where it is, still its own (Base Builder keeps a
// dropped block the mover's), free again for it to fetch from where it lies now
drop_stray(id)
{
	new b = g_TBlk[id]
	if (b < 0 || (g_Task[id] != T_CARRY && g_Task[id] != T_PLACE) || !pev_valid(g_BEnt[b]))
		return
	new Float:c[3], Float:lo[3], Float:hi[3]
	block_center(b, c)
	for (new i = 0; i < 3; i++)
	{
		lo[i] = c[i] - g_BSize[b][i] * 0.5 - 2.0
		hi[i] = c[i] + g_BSize[b][i] * 0.5 + 2.0
	}
	// (not left lying about a base, in the air or across someone's way: back where it came from - set down
	// on the floor where it is otherwise, out of the way)
	if (box_taken(lo, hi) || blocks_door(b) || !stray_ok(id, b) || !fetch_spot(b))
	{
		g_Stat[ST_HOME]++
		drop_block(id, false)
		// (where to stand to take it again: by where it is now)
		fetch_spot(b)
		return
	}
	settle(b, id)
	g_BState[b] = B_FREE
	g_BBy[b] = 0
	g_Task[id] = T_NONE
}

// Whether a built block stands between a bot and a spot on the floor (a straight walk there runs into it)
bool:wall_between(id, const Float:spot[3])
{
	new Float:me[3], Float:to[3]
	pev(id, pev_origin, me)
	vec_copy(spot, to)
	to[2] += 28.0
	engfunc(EngFunc_TraceHull, me, to, IGNORE_MONSTERS, HULL_HUMAN, id, 0)
	new hit = get_tr2(0, TR_pHit)
	return hit > MaxClients && is_block(hit) && pev(hit, pev_iuser1) != 0
}

// Where a bot coming from `from` stands to take block b: of the spots beside it on the builders' side
// with room to stand, the nearest one it's seen from (any face: Base Builder takes a block where it's
// aimed at). False: seen from none - in the middle of a heap, behind the others (inferno's panels stand
// side by side: the one spot fetch_spot found was at the heap's end, 140-195 out, with its neighbors in
// the way: walked to for nine seconds, then "out of reach")
bool:fetch_seen(b, const Float:from[3])
{
	new Float:c[3], Float:p[3], Float:s[3], Float:eye[3], Float:q[3], Float:f, ent = g_BEnt[b]
	block_center(b, c)
	new Float:sx = g_BSize[b][0] * 0.5, Float:sy = g_BSize[b][1] * 0.5, Float:bottom = c[2] - g_BSize[b][2] * 0.5
	new Float:best = 999999.0, Float:at[3], bool:found, bool:alongX = sx >= sy
	for (new i = 0; i < 20; i++)
	{
		if (i < 16)
		{
			// (all round it, just past its side that way - its box's edge, not its longest side's half -
			// and a little further)
			new Float:ang = (i % 8) * 45.0 * 3.14159265 / 180.0, Float:cs = floatcos(ang), Float:sn = floatsin(ang)
			new Float:edge = floatmin(floatabs(cs) > 0.01 ? sx / floatabs(cs) : 9999.0, floatabs(sn) > 0.01 ? sy / floatabs(sn) : 9999.0)
			new Float:r = edge + (i < 8 ? 34.0 : 72.0)
			p[0] = c[0] + cs * r
			p[1] = c[1] + sn * r
		}
		else
		{
			// (along a long side, near either end)
			new j = i - 16, Float:half = alongX ? sx : sy
			if (half < 48.0)
				break
			new Float:al = (j & 1) ? half - 28.0 : 28.0 - half, Float:out = ((j & 2) ? 1.0 : -1.0) * ((alongX ? sy : sx) + 34.0)
			p[0] = c[0] + (alongX ? al : out)
			p[1] = c[1] + (alongX ? out : al)
		}
		p[2] = bottom + 16.0
		new a = botnav_area_at(p)
		if (a < 0 || a >= g_AN || g_DH[a] < 0.0 || g_ZSide[a])
			continue
		s[0] = p[0]; s[1] = p[1]; s[2] = g_Z[a] + 37.0
		new Float:d = dist2d(from, s)
		if (d >= best)
			continue
		// (room to stand there: not in another block or the map)
		engfunc(EngFunc_TraceHull, s, s, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
		if (get_tr2(0, TR_StartSolid) || get_tr2(0, TR_AllSolid))
			continue
		// (seen from there: its middle, its top, or the face toward it)
		eye[0] = s[0]; eye[1] = s[1]; eye[2] = s[2] + 17.0
		new bool:seen
		for (new t = 0; t < 3 && !seen; t++)
		{
			vec_copy(c, q)
			if (t == 1)
				q[2] += g_BSize[b][2] * 0.5 - 2.0
			else if (t == 2)
			{
				new Float:dd = floatmax(1.0, dist2d(eye, c))
				q[0] += (eye[0] - c[0]) / dd * (sx - 2.0)
				q[1] += (eye[1] - c[1]) / dd * (sy - 2.0)
			}
			new tr = create_tr2()
			engfunc(EngFunc_TraceLine, eye, q, IGNORE_MONSTERS, 0, tr)
			get_tr2(tr, TR_flFraction, f)
			seen = f >= 0.98 || get_tr2(tr, TR_pHit) == ent
			free_tr2(tr)
		}
		if (!seen)
			continue
		best = d
		found = true
		vec_copy(s, at)
	}
	if (found)
	{
		vec_copy(at, g_BFetch[b])
		g_BFetch[b][2] -= 29.0
	}
	return found
}

// Where to stand to take a block: a mesh spot beside it, on the builders' side
bool:fetch_spot(b)
{
	new Float:c[3], Float:p[3]
	block_center(b, c)
	new Float:reach = floatmax(g_BSize[b][0], g_BSize[b][1]) * 0.5 + 40.0
	for (new d = 0; d < 8; d++)
	{
		new Float:ang = d * 45.0 * 3.14159265 / 180.0
		p[0] = c[0] + floatcos(ang) * reach
		p[1] = c[1] + floatsin(ang) * reach
		p[2] = c[2] - g_BSize[b][2] * 0.5 + 16.0
		new a = botnav_area_at(p)
		if (a >= 0 && a < g_AN && g_DH[a] >= 0.0 && !g_ZSide[a])
		{
			p[2] = g_Z[a] + 8.0
			vec_copy(p, g_BFetch[b])
			return true
		}
	}
	return false
}

// The build time's over (or nearly): nothing carried any more
end_build()
{
	if (!g_Building)
		return
	g_Building = false
	remove_task(TASK_CHECK)
	for (new id = 1; id <= 32; id++)
	{
		// (its own base: whatever a loop over the bases left here may be past the last one)
		g_S = g_BotBase[id] < g_ActN ? g_BotBase[id] : 0
		// (one going into the wall goes in; one still carried goes back)
		if (g_Task[id] == T_PLACE && is_user_connected(id) && finish_place(id))
		{
		}
		else if (g_Task[id] == T_CARRY || g_Task[id] == T_PLACE)
		{
			// (back where it came from, not left hanging in the air where the bot stood: Base Builder takes it
			// away at the prep as one nobody moved)
			g_Stat[ST_LATE]++
			drop_block(id, false)
		}
		if (g_Task[id] != T_NONE && is_user_connected(id) && is_user_bot(id))
			botnav_stop(id)
		g_Task[id] = T_NONE
		g_TBlk[id] = -1
		g_TOp[id] = -1
	}
	// (and the ones the bots left lying about: none stands about the bases in the fight)
	strays_home()
}

// The block in front of the one carrying it, each frame (followed smoothly, as a held block
// trails the view a little)
public fw_postthink(id)
{
	if (id < 1 || id > 32 || (g_Task[id] != T_CARRY && g_Task[id] != T_PLACE) || !is_user_alive(id))
		return FMRES_IGNORED
	new b = g_TBlk[id]
	if (b < 0 || !pev_valid(g_BEnt[b]))
		return FMRES_IGNORED
	new Float:c[3], Float:want[3]
	block_center(b, c)
	if (g_Task[id] == T_PLACE)
	{
		new Float:t = floatmin(1.0, (get_gametime() - g_TAt[id]) / 0.5)
		for (new i = 0; i < 3; i++)
			want[i] = g_PFrom[id][i] + (g_PTo[id][i] - g_PFrom[id][i]) * t
		set_block_center(b, want)
		return FMRES_IGNORED
	}
	new Float:eye[3], Float:ofs[3], Float:ang[3]
	pev(id, pev_origin, eye)
	pev(id, pev_view_ofs, ofs)
	pev(id, pev_v_angle, ang)
	eye[2] += ofs[2]
	new Float:yaw = ang[1] * 3.14159265 / 180.0
	new Float:reach = floatmax(g_BSize[b][0], g_BSize[b][1]) * 0.5 + 44.0
	want[0] = eye[0] + floatcos(yaw) * reach
	want[1] = eye[1] + floatsin(yaw) * reach
	want[2] = eye[2] - 6.0
	// (pulled in from afar when taken, then kept up with)
	new Float:rate = get_gametime() - g_TAt[id] < 0.8 ? 0.12 : 0.35
	for (new i = 0; i < 3; i++)
		c[i] += (want[i] - c[i]) * rate
	set_block_center(b, c)
	return FMRES_IGNORED
}

// Bots never use Base Builder's own grab (+use at a block): this plugin moves their blocks.
// A zombie at a wall it can't get through hacks at it, and jumps now and then
// The door roll's last word on a zombie's keys, after every plugin's own (gm_botnav's route crouched zombies under aztec's
// lids, and the brain's crouch after a builder it had knifed in the doorway, with no roll made): no jump nor crouch there
public fw_cmdstart_last(id, uc, seed)
{
	// (stepping back onto its base's floor at its edge: its walk keys toward the inside, against where it faces)
	if (id >= 1 && id <= 32 && is_user_alive(id) && get_gametime() < g_KeepBack[id] && get_gametime() >= g_StepOutUntil[id] && !esc_on(id) && g_EscAt[id] <= 0.0)
	{
		new Float:va[3], Float:me[3]
		get_uc(uc, UC_ViewAngles, va)
		pev(id, pev_origin, me)
		new Float:rel = floatatan2(g_KeepTo[id][1] - me[1], g_KeepTo[id][0] - me[0], degrees) - va[1]
		set_uc(uc, UC_ForwardMove, floatcos(rel, degrees) * 200.0)
		set_uc(uc, UC_SideMove, -floatsin(rel, degrees) * 200.0)
	}
	// (stepping out from under a block a teammate's putting in: its walk keys toward the way out, against where it faces)
	if (id >= 1 && id <= 32 && is_user_alive(id) && get_gametime() < g_StepOutUntil[id])
	{
		new Float:va[3]
		get_uc(uc, UC_ViewAngles, va)
		new Float:rel = floatatan2(g_StepOutDir[id][1], g_StepOutDir[id][0], degrees) - va[1]
		set_uc(uc, UC_ForwardMove, floatcos(rel, degrees) * 250.0)
		set_uc(uc, UC_SideMove, -floatsin(rel, degrees) * 250.0)
		set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK))
	}
	// (test 3 of the climbs: the builders hold fire and knife alike, after every plugin's keys)
	if (g_TestHold && id >= 1 && id <= 32 && is_user_alive(id) && get_user_team(id) == USER_HUMAN)
		set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) & ~(IN_ATTACK | IN_ATTACK2))
	if (id >= 1 && id <= 32 && is_user_bot(id) && is_user_alive(id) && get_user_team(id) == USER_ZOMBIE && g_RpBase[id] < 0 && z_door_held(id))
	{
		set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK))
		// (crouched already - under a lid it can't stand up under: it backs out, as one does who thinks better of it)
		if (pev(id, pev_flags) & FL_DUCKING)
		{
			set_uc(uc, UC_ForwardMove, -200.0)
			set_uc(uc, UC_SideMove, 0.0)
			set_uc(uc, UC_Buttons, (get_uc(uc, UC_Buttons) | IN_BACK | IN_DUCK) & ~(IN_FORWARD | IN_MOVELEFT | IN_MOVERIGHT))
		}
	}
	return FMRES_IGNORED
}

public fw_cmdstart(id, uc, seed)
{
	if (id < 1 || id > 32 || !is_user_bot(id) || !is_user_alive(id))
		return FMRES_IGNORED
	// (getting away from its overrun fort: its own keys, its brain's aim and trigger)
	if (get_user_team(id) != USER_HUMAN)
		esc_stop(id)
	else
	{
		new Float:v[3]
		pev(id, pev_velocity, v)
		g_LastVel[id][0] = v[0]
		g_LastVel[id][1] = v[1]
		if (esc_cmd(id, uc))
			return FMRES_IGNORED
		watch_look(id, uc)
		// (test 3 of the zombies' climbs: the builders hold their fire)
		if (g_TestHold && bb_game())
			set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) & ~(IN_ATTACK | IN_ATTACK2))
	}
	// (on a way in: its own keys, sb_cmdstart)
	if (g_RpBase[id] >= 0 || get_gametime() < g_RpBackUntil[id] || straight_in_cmd(id, uc))
		return FMRES_IGNORED
	if ((g_EscAt[id] <= 0.0 && tw_cmd(id, uc)) || tw_helper_cmd(id, uc) || tw_zcmd(id, uc))
		return FMRES_IGNORED
	new buttons = get_uc(uc, UC_Buttons)
	if (g_Building && (buttons & IN_USE) && get_user_team(id) == USER_HUMAN)
	{
		set_uc(uc, UC_Buttons, buttons & ~IN_USE)
		return FMRES_IGNORED
	}
	if (g_COn[id] && get_user_team(id) == USER_ZOMBIE)
	{
		crawl_cmd(id, uc, buttons)
		// (by a bot base's door with its go there not made: no jump or crouch over or under it, crawl or not)
		if (z_door_held(id))
			set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK))
		return FMRES_IGNORED
	}
	if (z_door_held(id) && get_user_team(id) == USER_ZOMBIE)
		set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK))
	if (get_gametime() < g_NoHop[id] && get_user_team(id) == USER_ZOMBIE)
	{
		set_uc(uc, UC_Buttons, buttons & ~IN_JUMP)
		return FMRES_IGNORED
	}
	if (g_ZBash[id] && get_user_team(id) == USER_ZOMBIE)
	{
		new Float:me[3]
		pev(id, pev_origin, me)
		if (dist2d(me, g_ZAt[id]) < 110.0)
		{
			if (random_num(1, 100) <= 18)
				buttons |= IN_ATTACK
			if (random_num(1, 400) == 1)
				buttons |= IN_JUMP
			set_uc(uc, UC_Buttons, buttons)
		}
	}
	return FMRES_IGNORED
}

// ===========================================================================
// The walls checked (the sealing pass): a crouching player's box pushed through each opening
// at the cells along it, from the floor to a jump's height. Where it goes through, the wall is
// short whatever was planned - the plan comes down to what's there, so the builders fill it
// (pick_job puts a gap first near the end). Base Builder locks every block when the prep time
// starts, so this is the build's last half minute, not the prep's
// ===========================================================================

public task_check()
{
	if (!g_Building)
		return
	new Float:left = g_BuildEnd - get_gametime()
	sb_check()
	person_watch()
	// (every few seconds early on, every two at the end)
	static n
	if (left > 45.0 && (++n % 3))
		return
	blocks_off()
	for (g_S = 0; g_S < g_ActN; g_S++)
		check_base()
	blocks_on()
}

// Each opening of base slot g_S checked; how many still have a way through (the door aside)
check_base()
{
	new k = g_Act[g_S], open
	for (new o = 0; o < g_OpN[k]; o++)
	{
		if (!g_OpWall[k][o])
			continue
		if (check_opening(o) > 0)
			open++
	}
	return open
}

// The gaps through one opening, in cells (0: shut but for the door); the plan lowered to them
check_opening(o)
{
	new k = g_Act[g_S], cells = g_Cells[g_S][o]
	if (!cells)
		return 0
	new bool:inner = g_OpInner[k][o]
	new tr = create_tr2()
	new gaps
	// (every 8 units up: a zombie stands on a small block and goes through the gap above it)
	static const Float:LEVELS[] = { 0.0, 8.0, 16.0, 24.0, 32.0, 40.0, 48.0, 56.0, 64.0, 72.0 }
	// (centers and the lines between cells: a box 32 wide, two cells)
	for (new i = 1; i < cells * 2; i++)
	{
		new Float:along = g_OpA0[k][o] + i * CELL * 0.5
		new c0 = floatround((along - 16.0 - g_OpA0[k][o]) / CELL, floatround_floor)
		new c1 = floatround((along + 16.0 - g_OpA0[k][o]) / CELL, floatround_ceil) - 1
		c0 = max(c0, 0)
		c1 = min(c1, cells - 1)
		new bool:door
		for (new c = c0; c <= c1; c++)
			if (g_H[g_S][o][c] < 0.0)
				door = true
		if (door)
			continue
		for (new l = 0; l < sizeof LEVELS; l++)
		{
			if (LEVELS[l] + 36.0 > g_OpTop[k][o] + 8.0)
				break
			if (!through(o, along, LEVELS[l], inner, tr))
				continue
			// (through: the wall there is no higher than this)
			for (new c = c0; c <= c1; c++)
			{
				if (g_H[g_S][o][c] > LEVELS[l])
				{
					g_H[g_S][o][c] = LEVELS[l]
					gaps++
				}
				else if (g_H[g_S][o][c] < g_OpTop[k][o])
					gaps++
			}
			break
		}
	}
	free_tr2(tr)
	g_Sealed[g_S][o] = gaps == 0
	return gaps
}

// Whether a crouching player gets through opening o's wall there, that high: for an outer wall, from
// clear of whatever stands out in front of it to past its line (the inner layer behind it is checked
// as its own - a probe that ended in it called the gap in front of it shut, and the zombies walked in
// there and along between the two)
bool:through(o, Float:along, Float:level, bool:inner, tr)
{
	new k = g_Act[g_S], Float:p[3], Float:q[3], Float:f, Float:e[3]
	if (inner)
	{
		op_point(o, along, 4.0, p)
		op_point(o, along, 72.0, q)
		p[2] = q[2] = g_OpZ[k][o] + level + 19.0
		engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HEAD, 0, tr)
		get_tr2(tr, TR_flFraction, f)
		return !get_tr2(tr, TR_StartSolid) && !get_tr2(tr, TR_AllSolid) && f >= 1.0
	}
	new ac = g_OpAxis[k][o] == 0 ? 1 : 0
	static const Float:FROM[] = { 40.0, 72.0, 110.0 }
	for (new t = 0; t < sizeof FROM; t++)
	{
		op_point(o, along, -(g_OutD[g_S][o] + FROM[t]), p)
		op_point(o, along, 20.0, q)
		p[2] = q[2] = g_OpZ[k][o] + level + 19.0
		engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HEAD, 0, tr)
		if (get_tr2(tr, TR_StartSolid) || get_tr2(tr, TR_AllSolid))
			continue
		get_tr2(tr, TR_vecEndPos, e)
		if ((e[ac] - g_OpLine[k][o]) * g_OpIn[k][o] >= -1.0)
			return true
		break
	}
	// (and from inside out: something lying in front of the wall - a heap of blocks - stops the way
	// in, not the gap)
	op_point(o, along, 20.0, p)
	op_point(o, along, -(g_OutD[g_S][o] + 110.0), q)
	p[2] = q[2] = g_OpZ[k][o] + level + 19.0
	engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HEAD, 0, tr)
	if (get_tr2(tr, TR_StartSolid) || get_tr2(tr, TR_AllSolid))
		return false
	get_tr2(tr, TR_vecEndPos, e)
	return (e[ac] - g_OpLine[k][o]) * g_OpIn[k][o] < -(g_OutD[g_S][o] + 8.0)
}

// Whether a player still gets in by the door (a block knocked into it shuts the builders out):
// walked through, a step or a jump up or down at a time (a straight line of the box was "shut" at a
// doorstep)
bool:door_open()
{
	new o = g_DoorOp[g_S]
	if (o < 0)
		return false
	new Float:p[3], Float:q[3], Float:mid = door_mid(), Float:f
	op_point(o, mid, -48.0, p)
	p[2] += 28.0
	q = p
	q[2] -= 100.0
	if (!sf_hull(p, q, f))
		return false
	p[2] -= 100.0 * f
	for (new Float:across = -32.0; across <= 48.0; across += 16.0)
	{
		op_point(o, mid, across, q)
		q[2] = p[2]
		if (!sf_step(p, q))
			return false
		p = q
	}
	return true
}

// The room out in front of opening o, from its line to the first thing in the way straight out (the map's, the blocks
// nobody moved left out) or the mesh's floor's end, just over a stair step - a rail a walk doesn't get over is the corridor's side (aztec's base 1's
// is low: a look at the waist went over it): the middle of 5 looks along it. Once a round a slot
Float:op_clear(o)
{
	if (o < 0 || o >= MAX_OPEN || g_S < 0 || g_S >= MAX_ACT)
		return 999.0
	if (g_OpClr[g_S][o] >= 0.0)
		return g_OpClr[g_S][o]
	new k = g_Act[g_S], Float:d[5], Float:p[3], Float:q[3], Float:f
	blocks_off()
	for (new i = 0; i < 5; i++)
	{
		new Float:a = g_OpA0[k][o] + (g_OpA1[k][o] - g_OpA0[k][o]) * (0.1 + 0.2 * i)
		op_point(o, a, -2.0, p)
		op_point(o, a, -300.0, q)
		p[2] = q[2] = g_OpZ[k][o] + 22.0
		engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, 0, 0)
		get_tr2(0, TR_flFraction, f)
		// (a look that starts in the map's walls says nothing: as if open)
		if (get_tr2(0, TR_StartSolid))
		{
			d[i] = 999.0
			continue
		}
		d[i] = 2.0 + 298.0 * f
		// (and the mesh's floor there - the bots walk by it: aztec's base 1 has open floor past its corridor, a step up the
		// mesh has no link to, and its corridor is 76 deep for the bots)
		// (from where its floor starts: the mesh's edge is often a little off a wall's line)
		new bool:on
		for (new Float:t = 4.0; t < d[i]; t += 8.0)
		{
			op_point(o, a, -t, q)
			q[2] = g_OpZ[k][o] + 20.0
			// (botnav_area_at gives the nearest area off the mesh too: in one, or not)
			new ar = botnav_area_at(q)
			new bool:has = ar >= 0 && ar < g_AN && q[0] >= g_X0[ar] - 2.0 && q[0] <= g_X1[ar] + 2.0 && q[1] >= g_Y0[ar] - 2.0
				&& q[1] <= g_Y1[ar] + 2.0 && floatabs(q[2] - 20.0 - g_Z[ar]) < 40.0
			if (!on && !has && t > 48.0)
				break
			if (has)
				on = true
			else if (on)
			{
				d[i] = t - 4.0
				break
			}
		}
		// (a lane a player walks along, not a gap between two of the mesh's areas or a wall just off the line: under 48,
		// where it was laid outside before - street's and aztec's other bases - it still is)
		if (d[i] < 48.0)
			d[i] = 999.0
	}
	blocks_on()
	// (the middle one)
	for (new i = 0; i < 5; i++)
		for (new j = i + 1; j < 5; j++)
			if (d[j] < d[i])
			{
				new Float:t = d[i]
				d[i] = d[j]
				d[j] = t
			}
	g_OpClr[g_S][o] = d[2]
	if (d[2] < 130.0)
		dbg("base %d: opening %d has %.0f in front of it (%.0f-%.0f): walled inside its line (a 66 block; a 34 one under 98)", k, o, d[2], d[0], d[4])
	return d[2]
}

// Whether a player out in front of the door can walk off from it: 64 one of 7 ways (straight out, or as far round as
// along the wall either side), then 96 on (that way, or 60 degrees either side of it) - the way to the door from the rest
// of the map, not only its gap. Blocks laid outside a wall's line beside the door shut the corridor in front of it on
// aztec: a door gap open, and nobody could get to it
bool:door_reach()
{
	new o = g_DoorOp[g_S]
	if (o < 0)
		return false
	new Float:p[3], Float:q[3], Float:r[3], Float:in[3], Float:mid = door_mid(), Float:f
	op_point(o, mid, -48.0, p)
	op_point(o, mid, 0.0, in)
	p[2] += 28.0
	q = p
	q[2] -= 100.0
	if (!sf_hull(p, q, f))
		return false
	p[2] -= 100.0 * f
	new Float:out = floatatan2(p[1] - in[1], p[0] - in[0], radian)
	for (new d = 0; d < 7; d++)
	{
		new Float:a = out + (d - 3) * 0.5236
		q[0] = p[0] + floatcos(a) * 64.0
		q[1] = p[1] + floatsin(a) * 64.0
		q[2] = p[2]
		if (!sf_step(p, q))
			continue
		for (new e = -1; e <= 1; e++)
		{
			new Float:a2 = a + e * 1.0472
			r[0] = q[0] + floatcos(a2) * 96.0
			r[1] = q[1] + floatsin(a2) * 96.0
			r[2] = q[2]
			if (sf_step(q, r))
				return door_lane(p)
		}
	}
	return false
}

// door_reach's part: from in front of the door, out past the base's walls to 300 away by a player's steps on a 40 grid,
// not through the base - the corridor in front of a door can be shut further along than a look from the door sees. A base
// on aztec had its corridor to the door shut by a block outside the wall's line past the door, the long way round 2000
// further: 4 of 8 still out (the mesh's route said nothing: pulled straight, it went from the spawn to the door in one)
#define LANE_N 16
bool:door_lane(const Float:from[3])
{
	static Float:q[(2 * LANE_N + 1) * (2 * LANE_N + 1)][3], bool:seen[(2 * LANE_N + 1) * (2 * LANE_N + 1)]
	new k = g_Act[g_S], W = 2 * LANE_N + 1
	if (k < 0)
		return true
	arrayset(seen, false, sizeof seen)
	new head, tail, Float:c[3], Float:b[3]
	vec_copy(from, q[tail++])
	seen[LANE_N * W + LANE_N] = true
	static const DX[] = { 1, -1, 0, 0 }, DY[] = { 0, 0, 1, -1 }
	while (head < tail)
	{
		vec_copy(q[head++], c)
		new cx = floatround((c[0] - from[0]) / 40.0) + LANE_N, cy = floatround((c[1] - from[1]) / 40.0) + LANE_N
		for (new d = 0; d < 4; d++)
		{
			new nx = cx + DX[d], ny = cy + DY[d]
			if (nx < 0 || ny < 0 || nx >= W || ny >= W || seen[ny * W + nx])
				continue
			b[0] = from[0] + (nx - LANE_N) * 40.0
			b[1] = from[1] + (ny - LANE_N) * 40.0
			b[2] = c[2]
			if (base_in(k, b) || !lane_step(c, b))
				continue
			seen[ny * W + nx] = true
			if (dist2d(from, b) >= 300.0)
			{
				if (get_pcvar_num(g_pDebug) >= 3)
					log_amx("[botbuild] door lane: open, from %.0f %.0f %.0f out to %.0f %.0f %.0f (%d spots)", from[0], from[1], from[2], b[0], b[1], b[2], tail)
				return true
			}
			if (tail < sizeof q)
				vec_copy(b, q[tail++])
		}
	}
	dbg("door lane: shut, %d spot(s) in front of the door reached, none 300 out", tail)
	return false
}

// door_lane's step: a walk from a to b (hull centers, crouched) on the level or up a stair's step and down no more than
// one - no jump: the bots walk in by the mesh, which has no hop over a low wall (the flood went over aztec's corridor's
// rail to the far side while the builders stood shut in it)
bool:lane_step(const Float:a[3], Float:b[3])
{
	new Float:x[3], Float:y[3], Float:f
	vec_copy(a, x)
	x[2] += 18.0
	if (!sf_hull(a, x, f))
		return false
	x[2] = a[2] + 18.0 * f
	y[0] = b[0]
	y[1] = b[1]
	y[2] = x[2]
	if (!sf_hull(x, y, f) || f < 1.0)
		return false
	x = y
	y[2] = a[2] - 40.0
	if (!sf_hull(x, y, f) || f >= 1.0)
		return false
	b[2] = x[2] + (y[2] - x[2]) * f
	return true
}

// For a door with a way in over or under its blocks: door_lane from a little out in front of it, past where its blocks go
bool:door_front_lane()
{
	new o = g_DoorOp[g_S]
	if (o < 0)
		return true
	new Float:p[3], Float:q[3], Float:f
	op_point(o, door_mid(), -80.0, p)
	p[2] += 28.0
	q = p
	q[2] -= 100.0
	if (!sf_hull(p, q, f))
		return true
	p[2] -= 100.0 * f
	return door_lane(p)
}

// The door's gap in opening o, its middle dc along it
set_door(o, Float:dc)
{
	new k = g_Act[g_S]
	for (new q = 0; q < g_OpN[k]; q++)
		for (new c = 0; c < g_Cells[g_S][q]; c++)
			if (g_H[g_S][q][c] < 0.0)
				g_H[g_S][q][c] = 0.0
	g_DoorOp[g_S] = o
	for (new c = 0; c < g_Cells[g_S][o]; c++)
	{
		new Float:c0 = c * CELL, Float:c1 = c0 + CELL
		if (c1 > dc - DOOR_W * 0.5 && c0 < dc + DOOR_W * 0.5)
			g_H[g_S][o][c] = -1.0
	}
}

// The door where a player gets through, before anything's built: where it is, else along its opening,
// else in another (false: nowhere - nobody gets into this base)
bool:fit_door()
{
	new k = g_Act[g_S], was = g_DoorOp[g_S]
	if (was < 0 || door_open())
		return true
	for (new t = -1; t < g_OpN[k]; t++)
	{
		new o = t < 0 ? was : t
		if (!g_OpWall[k][o] || (t >= 0 && o == was))
			continue
		new Float:w = g_OpA1[k][o] - g_OpA0[k][o]
		for (new Float:dc = floatmin(w * 0.5, DOOR_W * 0.5); dc <= floatmax(w * 0.5, w - DOOR_W * 0.5); dc += CELL)
		{
			set_door(o, dc)
			if (door_open())
				return true
		}
	}
	return false
}

// The build's over and the door's shut: the blocks bots left in it out of it again
clear_door()
{
	if (g_DoorOp[g_S] < 0 || sb_is(g_Act[g_S]) || sb_shown(g_Act[g_S]) || door_walk())
		return
	// (walked through standing, as the builders walk in - "open" (door_open) has a crouched jump over a sill in it, and a
	// hard door's sill that didn't get to its spot, left in the gap with no way over it shown, kept all 8 of aztec's
	// builders out (2 rounds of 10). The bots' blocks and nobody's: a person's stays where they put it)
	new out
	for (new b = 0; b < g_BN && !door_walk(); b++)
	{
		if (!pev_valid(g_BEnt[b]) || !in_doorway(b))
			continue
		new who = pev(g_BEnt[b], pev_iuser1)
		if (who >= 1 && who <= MaxClients && is_user_connected(who) && !is_user_bot(who))
			continue
		engfunc(EngFunc_SetOrigin, g_BEnt[b], g_BHome[b])
		set_pev(g_BEnt[b], pev_iuser1, 0)
		g_BState[b] = B_BAD
		out++
	}
	log_amx("[botbuild] base %d's door was shut: %d block(s) taken out of it, %s", g_Act[g_S], out, door_walk() ? "open now" : door_open() ? "a crouched jump still" : "still shut")
}

// (gm_botbuild_debug 2: the blocks in the way up to the door from outside, as the prep starts)
lane_dbg()
{
	new o = g_DoorOp[g_S], k = g_Act[g_S]
	if (o < 0 || get_pcvar_num(g_pDebug) < 2)
		return
	new Float:c[3], al = g_OpAxis[k][o] == 0 ? 0 : 1, n
	for (new b = 0; b < g_BN; b++)
	{
		if (!pev_valid(g_BEnt[b]))
			continue
		block_center(b, c)
		new Float:along = c[al] - door_mid(), Float:d = (c[1 - al] - g_OpLine[k][o]) * g_OpIn[k][o]
		if (floatabs(along) < g_BSize[b][al] * 0.5 + 40.0 && d < g_BSize[b][1 - al] * 0.5 && d > -260.0 - g_BSize[b][1 - al] * 0.5
			&& c[2] - g_BSize[b][2] * 0.5 < g_OpZ[k][o] + 80.0 && c[2] + g_BSize[b][2] * 0.5 > g_OpZ[k][o] + 4.0)
		{
			dbg("base %d's way to its door: block %d (state %d, owner %d, solid %d) at %.0f along, %.0f across, %.0f-%.0f high; home %.0f %.0f %.0f, there %d",
				k, b, g_BState[b], pev(g_BEnt[b], pev_iuser1), pev(g_BEnt[b], pev_solid), along, d, c[2] - g_BSize[b][2] * 0.5 - g_OpZ[k][o], c[2] + g_BSize[b][2] * 0.5 - g_OpZ[k][o],
				g_BHome[b][0], g_BHome[b][1], g_BHome[b][2], get_distance_f(c, g_BHome[b]) < 4.0)
			n++
		}
	}
	dbg("base %d's way to its door: %d block(s) in it, walked through standing %d", k, n, door_walk())
}

// Whether the door's gap is walked through standing, a step up at most (door_open: crouched, a jump too)
bool:door_walk()
{
	new o = g_DoorOp[g_S]
	if (o < 0)
		return false
	new Float:p[3], Float:q[3], Float:a[3], Float:b[3], Float:mid = door_mid(), Float:f
	op_point(o, mid, -48.0, p)
	p[2] += 40.0
	vec_copy(p, q)
	q[2] -= 100.0
	if (!sf_hull(p, q, f, HULL_HUMAN))
		return false
	p[2] -= 100.0 * f
	for (new Float:across = -32.0; across <= 48.0; across += 16.0)
	{
		op_point(o, mid, across, q)
		vec_copy(p, a)
		vec_copy(p, b)
		b[2] += 18.0
		if (!sf_hull(a, b, f, HULL_HUMAN))
			return false
		a[2] += 18.0 * f
		b[0] = q[0]
		b[1] = q[1]
		b[2] = a[2]
		if (!sf_hull(a, b, f, HULL_HUMAN) || f < 1.0)
			return false
		vec_copy(b, a)
		b[2] -= 60.0
		if (!sf_hull(a, b, f, HULL_HUMAN) || f >= 1.0)
			return false
		p[0] = q[0]
		p[1] = q[1]
		p[2] = a[2] - 60.0 * f
	}
	return true
}

// What the build came to, in the server log: the blocks fetched and where they went, and each
// base's walls (for sims and server owners: gm_botbuild_info shows it too)
report_build(const when[])
{
	log_amx("[botbuild] %s: %d trips, %d blocks taken, %d put in (%d handed to a sealer); lost: %d out of reach, %d no way there, %d nowhere to go, %d someone in the way, %d taken by others, %d time up",
		when, g_Stat[ST_TRIP], g_Stat[ST_TAKEN], g_Stat[ST_PLACED], g_Stat[ST_HANDED], g_Stat[ST_REACH], g_Stat[ST_WAY], g_Stat[ST_FULL],
		g_Stat[ST_BLOCKED], g_Stat[ST_STOLEN], g_Stat[ST_LATE])
	dbg("%s: idle %d times: %d had done their part, %d near the end, %d at Base Builder's limit, %d no wall needing, %d no block with a place, %d too far for the time left, %d other",
		when, g_Loiter[L_ENOUGH] + g_Loiter[L_END] + g_Loiter[L_MAX] + g_Loiter[L_NOWALL] + g_Loiter[L_NOPLACE] + g_Loiter[L_FAR] + g_Loiter[L_OTHER],
		g_Loiter[L_ENOUGH], g_Loiter[L_END], g_Loiter[L_MAX], g_Loiter[L_NOWALL], g_Loiter[L_NOPLACE], g_Loiter[L_FAR], g_Loiter[L_OTHER])
	sb_report(when)
	blocks_off()
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		new k = g_Act[g_S], walls, shut, held, gaps, layers, up, builders
		for (new id = 1; id <= MaxClients; id++)
			if (human_bot(id) && g_BotBase[id] == g_S)
				builders++
		for (new o = 0; o < g_OpN[k]; o++)
		{
			if (g_OpInner[k][o])
			{
				layers++
				if (!check_opening(o))
					up++
				continue
			}
			if (!g_OpWall[k][o])
			{
				held++
				continue
			}
			walls++
			new gp = check_opening(o)
			if (get_pcvar_num(g_pDebug))
			{
				new h[64], n
				for (new c = 0; c < g_Cells[g_S][o] && n < charsmax(h); c++)
					h[n++] = g_H[g_S][o][c] < 0.0 ? 'D' : g_H[g_S][o][c] >= g_OpTop[k][o] ? '#' : '0' + clamp(floatround(g_H[g_S][o][c] / 16.0, floatround_floor), 0, 9)
				h[n] = 0
				log_amx("[botbuild]   %s: opening %d along %s at %.0f, %.0f to %.0f: %s", when, o, g_OpAxis[k][o] ? "y" : "x", g_OpLine[k][o], g_OpA0[k][o], g_OpA1[k][o], h)
				// (and what stands along it: along, across, bottom-top)
				new bl[400], m, Float:bc[3], al = g_OpAxis[k][o] == 0 ? 0 : 1
				for (new b = 0; b < g_BN && m < charsmax(bl) - 30; b++)
				{
					if (!pev_valid(g_BEnt[b]) || !pev(g_BEnt[b], pev_iuser1) || pev(g_BEnt[b], pev_iuser3))
						continue
					block_center(b, bc)
					new Float:ac = (bc[1 - al] - g_OpLine[k][o]) * g_OpIn[k][o]
					if (ac < -110.0 || ac > 40.0 || bc[al] < g_OpA0[k][o] - 40.0 || bc[al] > g_OpA1[k][o] + 40.0 || floatabs(bc[2] - g_OpZ[k][o]) > 200.0)
						continue
					new Float:t0[3], Float:t1[3], Float:tf
					vec_copy(bc, t0)
					vec_copy(bc, t1)
					t0[1 - al] -= 80.0
					t1[1 - al] += 80.0
					engfunc(EngFunc_TraceLine, t0, t1, IGNORE_MONSTERS, 0, 0)
					get_tr2(0, TR_flFraction, tf)
					m += formatex(bl[m], charsmax(bl) - m, " %.0f/%.0f/%.0f-%.0f%s", bc[al] - g_OpA0[k][o], ac, bc[2] - g_BSize[b][2] * 0.5 - g_OpZ[k][o], bc[2] + g_BSize[b][2] * 0.5 - g_OpZ[k][o],
						get_tr2(0, TR_pHit) == g_BEnt[b] ? "" : pev(g_BEnt[b], pev_solid) == SOLID_BSP ? "(missed)" : "(NOT SOLID)")
				}
				log_amx("[botbuild]     blocks:%s", bl)
			}
			// (the inner layer behind it counts: a way through both is a way in)
			if (gp && g_InnerOf[g_S][o] >= 0 && !check_opening(g_InnerOf[g_S][o]))
				gp = 0
			if (gp)
				gaps += gp
			else
				shut++
		}
		log_amx("[botbuild] %s: base %d: %d of %d walled openings shut (%d cells open besides the door), %d held openings, door %s, inner layers up %d of %d, %d builders%s%s",
			when, k, shut, walls, gaps, held, g_DoorOp[g_S] < 0 ? "none" : sb_shown(k) ? "hard" : door_open() ? "open" : "SHUT",
			up, layers, builders, shut == walls && !held ? ", enclosed" : "",
			g_DoorOp[g_S] >= 0 && !sb_is(k) && (g_DoorKind[g_S] == DK_HARD || g_DoorKind[g_S] == DK_JUMP || g_DoorKind[g_S] == DK_CRAWL) && sb_shown(k) ? (hd_built(g_S) ? ", its door's sill up" : ", its door's sill NOT up") : "")
	}
	blocks_on()
	// (what the walls look like, and how safe the build was: once, at the prep)
	if (equal(when, "prep"))
	{
		report_shape(when)
		report_safety(when)
	}
}

// ===========================================================================
// Prep and the fight (the brain's part: where to be)
// ===========================================================================

// The door's holders, each base: its best builders (kills this map, a little luck), a third of
// them, one to three. The door can't be closed - nothing moves after the build time - so the
// best guns stand behind it
pick_door_holders()
{
	new bots[32]
	new nb = human_bots(bots)
	// (all cleared first: cleared inside the loop, the second base's pass undid the first's picks)
	for (new i = 0; i < nb; i++)
		g_DoorHold[bots[i]] = false
	for (new s = 0; s < g_ActN; s++)
	{
		g_DoorBots[s] = 0
		if (g_DoorOp[s] < 0)
			continue
		new list[32], Float:score[32], n
		for (new i = 0; i < nb; i++)
		{
			new id = bots[i]
			if (g_BotBase[id] != s)
				continue
			list[n] = id
			score[n] = get_user_frags(id) * 3.0 - get_user_deaths(id) + (g_Style[id] == S_LAZY ? -2.0 : 0.0) + random_float(0.0, 4.0)
			n++
		}
		new want = clamp(n / 3, 1, 3)
		for (new w = 0; w < want && w < n; w++)
		{
			new best = -1
			for (new i = 0; i < n; i++)
				if (!g_DoorHold[list[i]] && (best < 0 || score[i] > score[best]))
					best = i
			if (best < 0)
				break
			g_DoorHold[list[best]] = true
			g_DoorBots[s]++
		}
	}
}

// Base Builder's builder classes (humanSystem.inl's order)
enum { C_BUILDER, C_HEALER, C_ELECTRIC, C_SCIENTIST, C_HUNTER, C_SHOOTER, C_BULLDOZER, C_FIRE, C_ICE, C_AIMER,
	C_BOMBER, C_DEADMAN, C_SEEKER, C_MINER }

// A builder's spot: the door's holders right in the doorway's mouth (pinned: they hold it, they
// don't go out after the zombies), the medic in the middle, the rest behind the other openings
// (held ones and gaps first); while zombies are in, the rest fall back away from them. A class
// for the job
// A spot in base k (slot g_S) a step inside its hard door: moved straight back from the door, out of a
// knife's reach through the slot over the sill (96-128 in, or as far as the base goes)
hd_clear(k, Float:spot[3])
{
	new o = g_DoorOp[g_S], ax = g_OpAxis[k][o]
	new Float:along = ax == 0 ? spot[0] : spot[1]
	new Float:across = (ax == 0 ? spot[1] : spot[0]) - g_OpLine[k][o]
	across *= float(g_OpIn[k][o])
	if (across >= 72.0 || floatabs(along - door_mid()) > 64.0)
		return
	new Float:p[3]
	for (new Float:a = random_float(96.0, 128.0); a >= 48.0; a -= 16.0)
	{
		op_point(o, along, a, p)
		if (base_has(k, p))
		{
			spot[0] = p[0]
			spot[1] = p[1]
			return
		}
	}
}

// Where a builder that's in waits for the fight (base k, slot g_S): where it stands when that's on the ground and off
// the way in (a hard door's landing, the doorway's mouth: the next ones come in there), else a spot inside it walks
// to straight (room_spot), else where it stands all the same
wait_spot(id, k, Float:spot[3])
{
	new Float:me[3], Float:land[3], bool:way
	pev(id, pev_origin, me)
	if (sb_shown(k))
	{
		new i = sb_idx(g_S)
		vec_copy(g_SbP[i][g_SbPN[i] - 1], land)
		way = true
	}
	else if (g_DoorOp[g_S] >= 0 && !sb_is(k))
	{
		op_point(g_DoorOp[g_S], door_mid(), 40.0, land)
		way = true
	}
	if (!(pev(id, pev_flags) & FL_ONGROUND) || (way && dist2d(me, land) < 72.0))
	{
		arrayset(g_RsWhy, 0, 4)
		if (room_spot(id, k, spot))
			return
		// (a cramped base - castle's second camp, two areas round a corner: no spot of it walked to straight from the
		// landing, and each one in stood where it came down; the next three stopped on the sill behind it, 39 times in 10
		// rounds. A step aside, as a person makes room: a spot a body or two off, clear, inside, off the way in's lane)
		if (way && step_aside_spot(id, k, me, land, spot))
			return
		dbg("%d: in base %d %.0f from where the way in comes down, no spot to step aside to (%d no room, %d not straight, %d not in, %d its route out; plot %d %.0f x %.0f, %d areas, saved %d)",
			id, k, dist2d(me, land), g_RsWhy[0], g_RsWhy[1], g_RsWhy[2], g_RsWhy[3], g_Plot[k], g_PlotHi[k][0] - g_PlotLo[k][0], g_PlotHi[k][1] - g_PlotLo[k][1], g_RegN[k], sb_is(k))
	}
	vec_copy(me, spot)
	spot[2] = feet_of(id) + 8.0
}

// A spot 40-96 off where it stands, walked to straight, in base k, as far from the landing and the others as it gets
// (false: none 40 clear of the landing)
bool:step_aside_spot(id, k, const Float:me[3], const Float:land[3], Float:spot[3])
{
	// (shoulder to shoulder is room enough: a player's 32 wide, and a cramped base held three where the landing's lane
	// had to stay clear)
	new Float:best = 33.0, bool:got, Float:p[3], Float:q[3], Float:f, Float:o3[3]
	for (new r = 34; r <= 96; r += 31)
		for (new a = 0; a < 16; a++)
		{
			p[0] = me[0] + floatcos(a * 22.5, degrees) * r
			p[1] = me[1] + floatsin(a * 22.5, degrees) * r
			p[2] = me[2]
			if (!walk_straight(me, p) || !base_in(k, p))
				continue
			// (standing room there, on a floor no lower than a step down)
			vec_copy(p, q)
			q[2] -= 54.0
			engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HUMAN, id, 0)
			get_tr2(0, TR_flFraction, f)
			if (f >= 1.0)
				continue
			new Float:v = dist2d(p, land)
			for (new o = 1; o <= MaxClients; o++)
				if (o != id && is_user_alive(o))
				{
					pev(o, pev_origin, o3)
					v = floatmin(v, dist2d(p, o3))
				}
			if (v > best)
			{
				best = v
				vec_copy(p, spot)
				got = true
			}
		}
	if (got)
		spot[2] = feet_of(id) + 8.0
	return got
}

// Right in front of a plain door in the prep, with nothing between it and inside: straight in, gm_botnav let go of it
// and walked in by its keys (straight_in_cmd). The mesh doesn't know the walls built round a plot, and its way
// in from out in front could start back out round them: on aztec all 8 went back and forth in front of an open door
// till the prep was over
bool:straight_in(id, Float:now)
{
	new k = g_Act[g_S], o = g_DoorOp[g_S]
	if (o < 0 || sb_is(k) || sb_shown(k) || !bb_prep() || now < g_StraightOff[id])
		return false
	new Float:me[3], Float:to[3], Float:mid = door_mid()
	pev(id, pev_origin, me)
	new axis = g_OpAxis[k][o]
	new Float:off = floatabs((axis == 0 ? me[0] : me[1]) - mid)
	new Float:across = ((axis == 0 ? me[1] : me[0]) - g_OpLine[k][o]) * g_OpIn[k][o]
	if (off > 24.0 || across < -140.0 || across > 40.0 || (now >= g_PushUntil[id] && !(pev(id, pev_flags) & FL_ONGROUND)))
		return false
	op_point(o, mid, 56.0, to)
	to[2] = me[2]
	if (!walk_straight(me, to))
	{
		static Float:said[33]
		if (now > said[id] + 2.0)
		{
			said[id] = now
			new Float:f, Float:x[3]
			vec_copy(me, x)
			sf_hull(x, to, f, HULL_HUMAN)
			dbg("%d: in front of base %d's door (%.0f out, %.0f to the side) but no straight walk in (%.2f of the way clear, %.0f %.0f %.0f to %.0f %.0f %.0f)", id, k, -across, off, f, me[0], me[1], me[2], to[0], to[1], to[2])
		}
		return false
	}
	// (someone of its own standing in the doorway: asked to step aside, as one asks at a door - aztec's base 5 had a
	// builder walk into the back of the one standing just inside for the last 20 s of the prep)
	{
		new Float:f
		engfunc(EngFunc_TraceHull, me, to, DONT_IGNORE_MONSTERS, (pev(id, pev_flags) & FL_DUCKING) ? HULL_HEAD : HULL_HUMAN, id, 0)
		get_tr2(0, TR_flFraction, f)
		new hit = get_tr2(0, TR_pHit)
		static Float:asked[33]
		if (f < 1.0 && hit >= 1 && hit <= MaxClients && human_bot(hit) && g_BotBase[hit] == g_S && now > asked[hit] + 2.0)
		{
			asked[hit] = now
			dbg("%d: in front of base %d's door, %d stands in the way in: it steps aside", id, k, hit)
			new was = g_S
			clear_landing(hit)
			g_S = was
		}
	}
	// (pressed to something that doesn't give a second and more: the route round, not the push)
	static Float:pressAt[33]
	{
		new Float:v[3]
		pev(id, pev_velocity, v)
		if (now < g_PushUntil[id] && v[0] * v[0] + v[1] * v[1] < 400.0)
		{
			if (pressAt[id] <= 0.0)
				pressAt[id] = now
			else if (now - pressAt[id] > 1.5)
			{
				pressAt[id] = 0.0
				g_PushUntil[id] = 0.0
				g_StraightOff[id] = now + 3.0
				return false
			}
		}
		else
			pressAt[id] = 0.0
	}
	if (now >= g_PushUntil[id] + 1.0)
		dbg("%d: in front of base %d's door (%.0f out, %.0f to the side): straight in", id, k, -across, off)
	vec_copy(to, g_PushTo[id])
	g_PushUntil[id] = now + 0.4
	if (botnav_status(id) != BN_IDLE)
		botnav_stop(id)
	return true
}

// Its keys while it walks straight in at a plain door (straight_in): facing in, forward (true: these are its keys)
bool:straight_in_cmd(id, uc)
{
	if (g_PushUntil[id] <= get_gametime() || !bb_prep())
		return false
	new Float:me[3], Float:va[3]
	pev(id, pev_origin, me)
	new Float:dx = g_PushTo[id][0] - me[0], Float:dy = g_PushTo[id][1] - me[1]
	if (dx * dx + dy * dy < 64.0)
		return false
	get_uc(uc, UC_ViewAngles, va)
	va[0] = 0.0
	va[1] = floatatan2(dy, dx, degrees)
	set_uc(uc, UC_ViewAngles, va)
	set_uc(uc, UC_ForwardMove, 250.0)
	set_uc(uc, UC_SideMove, 0.0)
	new buttons = (get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_USE)) | IN_FORWARD
	// (a doorway with a raised sill - over a step's height, under a crouch-jump's: hopped, crouched at the top, as a player
	// takes it; walked at, base 4's builders stood against aztec's raised threshold the whole prep, 6 and 8 of 8 out)
	static bool:tuck[33]
	if (pev(id, pev_flags) & FL_ONGROUND)
	{
		tuck[id] = false
		new Float:a[3], Float:b[3], Float:f
		a[0] = me[0]; a[1] = me[1]; a[2] = me[2] - 18.0
		b[0] = a[0] + floatcos(va[1], degrees) * 24.0
		b[1] = a[1] + floatsin(va[1], degrees) * 24.0
		b[2] = a[2]
		engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, id, 0)
		get_tr2(0, TR_flFraction, f)
		if (f < 1.0)
		{
			a[2] += 46.0
			b[2] += 46.0
			engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, id, 0)
			get_tr2(0, TR_flFraction, f)
			if (f >= 1.0)
			{
				buttons |= IN_JUMP
				tuck[id] = true
			}
		}
	}
	else if (tuck[id])
		buttons |= IN_DUCK
	set_uc(uc, UC_Buttons, buttons)
	set_pev(id, pev_v_angle, va)
	set_pev(id, pev_angles, va)
	return true
}

// (gm_botbuild_debug 2: a builder bot moved far in one go in the prep, by anything)
public fw_setorigin_dbg(ent, const Float:to[3])
{
	if (ent < 1 || ent > MaxClients || !g_ActN || !bb_prep() || get_pcvar_num(g_pDebug) < 2 || !human_bot(ent))
		return FMRES_IGNORED
	new Float:was[3]
	pev(ent, pev_origin, was)
	if (get_distance_f(was, to) > 60.0)
	{
		new tr = create_tr2(), over, Float:a[3], Float:b[3], Float:lo[3], Float:hi[3]
		engfunc(EngFunc_TraceHull, was, was, 0, (pev(ent, pev_flags) & FL_DUCKING) ? HULL_HEAD : HULL_HUMAN, ent, tr)
		new solid = get_tr2(tr, TR_StartSolid), hit = get_tr2(tr, TR_pHit)
		free_tr2(tr)
		pev(ent, pev_absmin, lo)
		pev(ent, pev_absmax, hi)
		for (new o = 1; o <= MaxClients; o++)
		{
			if (o == ent || !is_user_alive(o))
				continue
			pev(o, pev_absmin, a)
			pev(o, pev_absmax, b)
			if (a[0] < hi[0] && b[0] > lo[0] && a[1] < hi[1] && b[1] > lo[1] && a[2] < hi[2] && b[2] > lo[2])
				over++
		}
		new cls[32]
		if (hit > 0 && pev_valid(hit))
			pev(hit, pev_classname, cls, charsmax(cls))
		log_amx("[botbuild] setorigin: %d from %.0f %.0f %.0f to %.0f %.0f %.0f (think of %d, ducked %d, solid there %d by %d %s, %d overlap, own solid %d, time %.2f)", ent, was[0], was[1], was[2], to[0], to[1], to[2],
			g_ThinkOf, (pev(ent, pev_flags) & FL_DUCKING) != 0, solid, hit, cls, over, pev(ent, pev_solid), get_gametime())
	}
	return FMRES_IGNORED
}

public task_defend(id)
{
	if (!human_bot(id) || !g_ActN || !g_Brain)
		return
	// (up on its tower: held at its spot there (tw_hold), no goal - a defend spot walked builders who'd got up in the prep
	// back off the top, where once the prep's end put them back on it)
	if (g_TwSlot >= 0 && g_BotBase[id] == g_TwSlot && tw_on(id))
		return
	g_S = g_BotBase[id] < g_ActN ? g_BotBase[id] : 0
	new k = g_Act[g_S]
	new o = -1
	new bool:door = g_DoorHold[id] && g_DoorOp[g_S] >= 0
	new cls = (g_Told[id] && bb_game()) ? g_Class[id] : pick_class(id, door)
	new bool:breach = get_gametime() < g_BreachUntil[g_S]
	new Float:spot[3], prio = 85, Float:radius = 64.0, infl = -1
	g_FellBack[id] = false
	if (door)
	{
		o = g_DoorOp[g_S]
		// (just inside the gap, a step either side of its middle: where a zombie coming through
		// has to go past)
		// (behind the door's second wall when that's up)
		new bool:deep = g_InnerOf[g_S][o] >= 0 && g_Sealed[g_S][g_InnerOf[g_S][o]]
		// (back from a hard door, out of a knife's reach through the slot over its sill: on street
		// and aztec the holders were knifed from outside before any zombie got in)
		op_point(o, door_mid() + random_float(-14.0, 14.0), deep ? random_float(90.0, 120.0) : hd_built(g_S) ? random_float(96.0, 128.0) : random_float(48.0, 84.0), spot)
		prio = 95
		radius = 40.0
		// (how exactly it holds: the better and the regulars stand their ground, a newbie or
		// someone half afk drifts a little - a lazy one more: then it isn't pinned)
		infl = (3 - bot_skill(id)) * 7 + (g_Style[id] == S_LAZY ? 20 : 0) + (bot_role(id) == 4 ? 15 : 0)
	}
	else if (breach)
	{
		// (zombies in: away from them, to the far side - behind the inner layer if that's
		// where they came in - and from there they're shot as they come)
		new Float:away[3], Float:d
		for (new i = 0; i < 2; i++)
			away[i] = g_Center[k][i] - g_BreachAt[g_S][i]
		d = floatmax(1.0, floatsqroot(away[0] * away[0] + away[1] * away[1]))
		spot[0] = g_Center[k][0] + away[0] / d * 72.0
		spot[1] = g_Center[k][1] + away[1] / d * 72.0
		spot[2] = g_Center[k][2]
		prio = 92
		radius = 56.0
		g_FellBack[id] = true
	}
	else if (cls == C_HEALER)
	{
		// (the medic in the middle, where everyone gets to it)
		vec_copy(g_Center[k], spot)
		prio = 88
		radius = 56.0
	}
	else
	{
		new open[MAX_OPEN], n, any[MAX_OPEN], na
		for (new q = 0; q < g_OpN[k]; q++)
		{
			if (q == g_DoorOp[g_S] || g_OpInner[k][q])
				continue
			any[na++] = q
			if (!g_OpWall[k][q] || !g_Sealed[g_S][q])
				open[n++] = q
		}
		// (walls all up, or someone at the gaps already: a firing spot with the doorway in its sights)
		if (g_DoorOp[g_S] >= 0 && (!n || random_num(1, 100) <= 50) && firing_spot(id, spot))
			na = -1
		// (no other opening worth it: a second line behind the door)
		if (na >= 0)
		{
		o = n ? open[random(n)] : na && random_num(1, 100) <= 50 ? any[random(na)] : g_DoorOp[g_S] >= 0 ? g_DoorOp[g_S] : random(g_OpN0[k])
		new Float:along = o == g_DoorOp[g_S] ? door_mid() : op_mid(o)
		along += random_float(-0.25, 0.25) * (g_OpA1[k][o] - g_OpA0[k][o])
		op_point(o, along, random_float(130.0, 230.0), spot)
		}
	}
	if (!base_has(k, spot))
	{
		vec_copy(g_Center[k], spot)
		if (sb_is(k))
			sb_spot(k, spot)
		// (a plot has no more room than this: not all on one spot)
		if (g_Plot[k])
			for (new i = 0; i < 2; i++)
				spot[i] += random_float(-0.5, 0.5) * (g_PlotHi[k][i] - g_PlotLo[k][i] - 96.0)
	}
	// (till the fight starts: in, it stays in - where it stands once it's off the way in, else a spot inside it walks to
	// straight, where the rest get in past it. A spot the brain only got to round by the outside walked builders out
	// over a hard door again on aztec and left them at its foot)
	if (bb_prep() && inside(id))
	{
		wait_spot(id, k, spot)
		prio = 95
		radius = 32.0
		infl = 0
	}
	// (nobody within a knife's reach of a hard door's slot, not only its holders: on castle zombies outside
	// knifed builders whose firing spot was a step inside the door)
	if (g_DoorOp[g_S] >= 0 && hd_built(g_S))
		hd_clear(k, spot)
	// (a plot in the fight: off its walls, and held there closely - the brain's 64 either way reached the walls of a
	// 112 plot, and builders at them were knifed through the cracks between aztec's chamfered crates before any zombie
	// got in: 2 a round, and their blocks went with them)
	if (g_Plot[k] && bb_game() && !breach)
	{
		for (new i = 0; i < 2; i++)
		{
			new Float:lo = g_PlotLo[k][i] + PLOT_OFF, Float:hi = g_PlotHi[k][i] - PLOT_OFF
			spot[i] = lo < hi ? floatclamp(spot[i], lo, hi) : (g_PlotLo[k][i] + g_PlotHi[k][i]) * 0.5
		}
		radius = floatmin(radius, 24.0)
	}
	// (the prep: nobody waits in the doorway or just inside it while the rest still have to come in by it - its holders
	// take their place at the release (task_defend again); till then a spot off the way in, a player's room from the others)
	if (bb_prep() && door && inside(id))
	{
		new Float:aside[3]
		if (room_spot(id, k, aside))
		{
			vec_copy(aside, spot)
			radius = 24.0
		}
	}
	vec_copy(spot, g_Post[id])
	// (into a plot by its door: walked there first, the brain takes over inside)
	if (walk_in_time(id) && !inside(id))
	{
		g_WalkIn[id] = true
		go_to(id, spot)
		return
	}
	if (infl >= 0)
		server_cmd("ls_mode goal %d defend %.0f %.0f %.0f 0 %d 0 %.0f %d", id, spot[0], spot[1], spot[2], prio, radius, infl)
	else
		server_cmd("ls_mode goal %d defend %.0f %.0f %.0f 0 %d 0 %.0f", id, spot[0], spot[1], spot[2], prio, radius)
	g_Told[id] = true
	// (in, in the prep: it waits there for the fight, as people do - kept still by gm_botnav, not left to the brain,
	// which wandered builders out through a gap of a wall that wasn't up; a spot a step away walked to first. The
	// release lets go of it)
	if (bb_prep() && inside(id))
	{
		new Float:me[3]
		pev(id, pev_origin, me)
		if (dist2d(me, spot) < 24.0)
			botnav_hold(id, 0)
		else
		{
			botnav_path_to(id, spot)
			g_WalkIn[id] = true
			g_Aside[id] = get_gametime() + 3.0
		}
	}
}

// A builder on its way in that's got nowhere for a moment (run into blocks: the mesh doesn't know of
// them): off to a side that's clear, then on (true: it's doing that)
bool:detour(id, Float:now)
{
	static Float:at[33][3], Float:since[33], Float:until[33], Float:last[33]
	new Float:me[3]
	pev(id, pev_origin, me)
	if (now - last[id] > 1.0)
	{
		vec_copy(me, at[id])
		since[id] = now
		until[id] = 0.0
	}
	last[id] = now
	if (now < until[id])
		return true
	if (until[id] > 0.0)
	{
		until[id] = 0.0
		go_to(id, g_Goal[id])
		vec_copy(me, at[id])
		since[id] = now
		return true
	}
	if (dist2d(me, at[id]) > 40.0 || dist2d(me, g_Step[id]) < 48.0)
	{
		vec_copy(me, at[id])
		since[id] = now
		return false
	}
	if (now - since[id] < 1.0)
		return false
	// (up against a block in a wall - the mesh doesn't know them: the floor the block stands on, or the floor past it, walled
	// for the round's routes, as a player who's run into a wall goes another way, and its way there routed again. Aztec's
	// builders walked the mesh's way to their door into a block of their own south wall the whole prep, side-stepping and
	// back into it, 8 of 8 out)
	if (detour_wall(id, me))
	{
		since[id] = now
		go_to(id, g_Goal[id])
		return true
	}
	// the clear way that's most the way it wants to go (a bit of luck in it: the same one again
	// didn't help the last time)
	new Float:q[3], Float:best[3], Float:bestV = -9.0, Float:f
	new Float:yaw = floatatan2(g_Step[id][1] - me[1], g_Step[id][0] - me[0], radian)
	for (new d = 0; d < 12; d++)
	{
		new Float:a = yaw + d * 0.5236
		q[0] = me[0] + floatcos(a) * 130.0
		q[1] = me[1] + floatsin(a) * 130.0
		q[2] = me[2] + 10.0
		engfunc(EngFunc_TraceHull, me, q, IGNORE_MONSTERS, HULL_HUMAN, id, 0)
		get_tr2(0, TR_flFraction, f)
		if (get_tr2(0, TR_StartSolid) || f < 0.5)
			continue
		new Float:v = floatcos(d * 0.5236) + f * 0.8 + random_float(0.0, 1.2)
		if (v > bestV)
		{
			bestV = v
			best[0] = me[0] + floatcos(a) * 130.0 * f
			best[1] = me[1] + floatsin(a) * 130.0 * f
			best[2] = me[2] - 28.0
		}
	}
	since[id] = now
	if (bestV < -8.0)
		return false
	botnav_path_to(id, best)
	until[id] = now + 0.8
	return true
}

// detour's part: the block it's up against is one in a wall (anyone's): the nav area under it, else the one past it, walled
// (not one of a base's floor, nor the one it stands on or is headed for). True: one was
bool:detour_wall(id, const Float:me[3])
{
	new b = block_in_way(id, me)
	if (b < 0 || g_BState[b] != B_PLACED)
		return false
	new Float:c[3], Float:p[3], Float:dir[2], Float:goal[3]
	block_center(b, c)
	vec_copy(g_Goal[id], goal)
	new Float:d = floatmax(1.0, dist2d(me, g_Step[id]))
	dir[0] = (g_Step[id][0] - me[0]) / d
	dir[1] = (g_Step[id][1] - me[1]) / d
	new Float:at[3]
	vec_copy(me, at)
	new mine = botnav_area_at(at), there = botnav_area_at(goal)
	new Float:reach = floatmax(g_BSize[b][0], g_BSize[b][1]) * 0.5 + 40.0
	for (new t = 0; t < 2; t++)
	{
		p[0] = t ? c[0] + dir[0] * reach : c[0]
		p[1] = t ? c[1] + dir[1] * reach : c[1]
		p[2] = me[2]
		new a = botnav_area_at(p)
		if (a < 0 || a == mine || a == there || a >= MAX_AREAS || g_InBase[a] || g_WallMe[a])
			continue
		g_WallMe[a] = true
		botnav_wall(a, 1)
		dbg("stuck: builder %d at %.0f %.0f %.0f against block %d of a wall on its way in: nav area %d walled, routed again", id, me[0], me[1], me[2], g_BEnt[b], a)
		return true
	}
	return false
}

// Walked in by this plugin (the brain finds no way through its own walls often enough): in the prep,
// and the fight's first seconds while no zombie's about
bool:walk_in_time(id)
{
	if (bb_prep())
		return true
	if (!bb_game())
		return false
	new Float:me[3]
	pev(id, pev_origin, me)
	// (in the fight, out at its own base's door with a way in someone showed - a crawl door, a hard door - by that way,
	// whoever's about: the brain walked it in standing, it stuck in the doorway and was knifed from outside)
	if (g_S >= 0 && g_S < g_ActN && sb_shown(g_Act[g_S]) && get_distance_f(me, g_SbP[sb_idx(g_S)][0]) < 160.0)
		return true
	if (get_gametime() - g_ReleaseAt > 20.0)
		return false
	return !zombie_near(id, me, 350.0, false)
}

// The prep's last seconds, and it isn't in yet: put inside, where there's room to stand
// A builder still out at the prep's last seconds: logged once (where it was, how its way in went), and left to walk in -
// nobody is put in a base, as nobody puts a person in his
last_resort(id)
{
	static pPrep
	if (!pPrep)
		pPrep = get_cvar_pointer("bb_prep_time")
	if (!bb_prep() || get_gametime() - g_PrepAt < (pPrep ? get_pcvar_float(pPrep) : 20.0) - 3.0 || g_PutIn[id])
		return
	new Float:p[3]
	pev(id, pev_origin, p)
	g_PutIn[id] = true
	g_LastResort++
	log_amx("[botbuild] still out: builder %d out of base %d at the prep's end, at %.0f %.0f %.0f (walking in %d, nav %d, its turn at the way in %d, on it %d, got in before %d, joined %.0f s into the prep)",
		id, g_Act[g_S], p[0], p[1], p[2], g_WalkIn[id], botnav_status(id), g_RpWho[g_S] == id, g_RpBase[id] >= 0, g_WasIn[id], g_JoinAt[id] > g_PrepAt ? g_JoinAt[id] - g_PrepAt : -1.0)
	// (no time left for its turn at a slow way in, not on it: off to another of the team's bases with an open way in,
	// the nearest, as a player who sees the queue goes to hold with the others - not left standing in line)
	if (g_RpBase[id] < 0 && g_ActN > 1)
	{
		new best = -1, Float:bd = 1500.0
		for (new s2 = 0; s2 < g_ActN; s2++)
		{
			if (s2 == g_S || sb_shown(g_Act[s2]) || sb_is(g_Act[s2]))
				continue
			new Float:d = get_distance_f(p, g_Center[g_Act[s2]])
			if (d < bd)
			{
				bd = d
				best = s2
			}
		}
		if (best >= 0)
		{
			log_amx("[botbuild] still out: builder %d goes to base %d instead (%.0f away, its way in open)", id, g_Act[best], bd)
			g_BotBase[id] = best
			g_S = best
			g_WalkIn[id] = false
			task_defend(id)
		}
	}
}

// (correctness log) A builder caught by a zombie in the fight, by cause, as Hide and Seek logs its catches: it stood still,
// it ran at the zombie, it was cornered (no way off a step it could take but toward the zombie), or it was moving away
// (a fair catch). Its speed and heading the frame it died
catch_note(victim, attacker)
{
	new Float:v[3], Float:a[3], Float:vel[3]
	pev(victim, pev_origin, v)
	pev(attacker, pev_origin, a)
	vel[0] = g_LastVel[victim][0]
	vel[1] = g_LastVel[victim][1]
	new Float:sp = floatsqroot(vel[0] * vel[0] + vel[1] * vel[1])
	new Float:dx = a[0] - v[0], Float:dy = a[1] - v[1], Float:dl = floatmax(1.0, floatsqroot(dx * dx + dy * dy))
	new Float:toward = sp > 1.0 ? (vel[0] * dx + vel[1] * dy) / (sp * dl) : 0.0
	// (cornered: of 8 steps 40 away, none clear of walls that takes it further from the zombie)
	new free, freeBodies, Float:to[3], Float:f
	for (new k = 0; k < 8; k++)
	{
		new Float:yaw = k * 45.0
		to[0] = v[0] + floatcos(yaw, degrees) * 40.0
		to[1] = v[1] + floatsin(yaw, degrees) * 40.0
		to[2] = v[2]
		if (get_distance_f(to, a) <= get_distance_f(v, a))
			continue
		engfunc(EngFunc_TraceHull, v, to, IGNORE_MONSTERS, (pev(victim, pev_flags) & FL_DUCKING) ? HULL_HEAD : HULL_HUMAN, victim, 0)
		get_tr2(0, TR_flFraction, f)
		if (f >= 0.99)
		{
			free++
			// (and not shut by bodies - zombies or its own side packed round it)
			engfunc(EngFunc_TraceHull, v, to, DONT_IGNORE_MONSTERS, (pev(victim, pev_flags) & FL_DUCKING) ? HULL_HEAD : HULL_HUMAN, victim, 0)
			get_tr2(0, TR_flFraction, f)
			if (f >= 0.99)
				freeBodies++
		}
	}
	new cause[24]
	if (!free)
		copy(cause, charsmax(cause), "cornered")
	else if (!freeBodies)
		copy(cause, charsmax(cause), "boxed in by bodies")
	else if (sp < 20.0)
		copy(cause, charsmax(cause), "stood still")
	else if (toward > 0.5)
		copy(cause, charsmax(cause), "ran at the zombie")
	else
		copy(cause, charsmax(cause), "moving away")
	new sl = g_BotBase[victim] < g_ActN ? g_BotBase[victim] : 0
	log_amx("[botbuild] catch: builder %d by zombie %d - %s (speed %.0f, toward %.2f, %d ways off, %s, %.0f apart; fort %s%s)", victim, attacker, cause, sp, toward, free,
		base_near(g_Act[sl], v) || (g_TwSlot == sl && tw_on(victim)) ? "in its base" : "out", get_distance_f(a, v),
		g_Overrun[sl] ? "overrun" : "holding", g_EscAt[victim] > 0.0 ? ", escaping" : "")
}

// A spot in its base to shoot from: the doorway's inside in clear sight, not right at it, away from
// where the others stand
bool:firing_spot(id, Float:spot[3])
{
	new k = g_Act[g_S]
	if (g_Plot[k] || g_RegN[k] <= 0)
		return false
	new Float:mouth[3], Float:p[3], Float:eye[3], Float:best = -1.0, Float:f
	op_point(g_DoorOp[g_S], door_mid(), 4.0, mouth)
	mouth[2] += 36.0
	new tr = create_tr2()
	for (new t = 0; t < 24; t++)
	{
		new a = g_Reg[k][random(g_RegN[k])]
		for (new i = 0; i < 2; i++)
		{
			new Float:lo = (i ? g_Y0[a] : g_X0[a]), Float:hi = (i ? g_Y1[a] : g_X1[a])
			p[i] = hi - lo > 48.0 ? random_float(lo + 20.0, hi - 20.0) : (lo + hi) * 0.5
		}
		p[2] = g_Z[a] + 8.0
		new Float:d = dist2d(p, mouth)
		if (d < 110.0)
			continue
		eye = p
		eye[2] += 48.0
		engfunc(EngFunc_TraceLine, eye, mouth, IGNORE_MONSTERS, 0, tr)
		get_tr2(tr, TR_flFraction, f)
		if (get_tr2(tr, TR_StartSolid) || f < 0.97)
			continue
		// (room from the others' spots; not too far back)
		new Float:room = 200.0
		for (new o = 1; o <= MaxClients; o++)
			if (o != id && human_bot(o) && g_Told[o] && g_BotBase[o] == g_BotBase[id])
				room = floatmin(room, dist2d(p, g_Post[o]))
		new Float:v = room - floatabs(d - 220.0) * 0.4 + 200.0
		if (v > best)
		{
			best = v
			vec_copy(p, spot)
		}
	}
	free_tr2(tr)
	return best >= 0.0
}

// A class for the job, as players pick them: a gun class or a pusher at the door, one medic
// a base, casters and stations at the walls; the lazy keep the plain builder or the miner.
// Mostly the one it had (people keep their class); never the seeker (its rocket takes the view)
pick_class(id, bool:door)
{
	if (!g_Shop)
		return g_Class[id]
	new want = -1
	new bool:keep = g_Class[id] >= 0 && g_ClassDoor[id] == door && random_num(1, 100) <= 75
	if (keep)
		want = g_Class[id]
	else if (door)
	{
		new r = random_num(1, 100)
		want = r <= 35 ? C_AIMER : r <= 65 ? C_DEADMAN : r <= 85 ? C_BULLDOZER : C_HUNTER
	}
	else if (g_Style[id] == S_LAZY && random_num(1, 100) <= 60)
		want = random_num(0, 1) ? C_BUILDER : C_MINER
	else
	{
		// (one medic a base: whoever's first without a job at the door)
		new bool:medic
		for (new p = 1; p <= MaxClients; p++)
			if (p != id && human_bot(p) && g_BotBase[p] == g_BotBase[id] && g_Class[p] == C_HEALER)
				medic = true
		if (!medic)
			want = C_HEALER
		else
		{
			static const WALL[] = { C_FIRE, C_ICE, C_ELECTRIC, C_SHOOTER, C_BOMBER, C_SCIENTIST, C_HUNTER }
			want = WALL[random(sizeof WALL)]
		}
	}
	// (only a class it has bought: the wanted one, else another of the same kind it has, else
	// the free builder)
	if (!owns_class(id, want))
	{
		static const DOOR[] = { C_AIMER, C_DEADMAN, C_BULLDOZER, C_HUNTER, C_SHOOTER }
		static const OTHER[] = { C_HEALER, C_FIRE, C_ICE, C_ELECTRIC, C_SHOOTER, C_BOMBER, C_SCIENTIST, C_HUNTER, C_MINER }
		new alt = -1, start = random(16)
		if (door)
		{
			for (new i = 0; i < sizeof DOOR && alt < 0; i++)
				if (owns_class(id, DOOR[(start + i) % sizeof DOOR]))
					alt = DOOR[(start + i) % sizeof DOOR]
		}
		for (new i = 0; i < sizeof OTHER && alt < 0; i++)
			if (owns_class(id, OTHER[(start + i) % sizeof OTHER]))
				alt = OTHER[(start + i) % sizeof OTHER]
		want = alt >= 0 ? alt : C_BUILDER
	}
	if (want != C_BUILDER)
		bb_bot_unlock(id, want)
	new bool:got = bb_bot_class(id, want, class_level(id, want)) != 0
	if (got)
	{
		g_Class[id] = want
		g_ClassDoor[id] = door
	}
	if (get_pcvar_num(g_pDebug))
	{
		new owned
		for (new c = C_BUILDER; c <= C_MINER; c++)
			if (owns_class(id, c))
				owned++
		new name[32]
		get_user_name(id, name, charsmax(name))
		dbg("class %s (skill %d, role %d): owns %d, picked %d level %d%s%s", name, people_get_safe(id, "skill"), people_get_safe(id, "role"),
			owned, want, class_level(id, want), door ? " (door)" : "", got ? "" : " REFUSED")
	}
	return g_Class[id]
}

// The classes a bot has bought (Base Builder sells each for thousands of nuggets): how many by
// who it is - a newbie the free builder and maybe one, an average player a few, a good one
// most, a pro nearly all; regulars, clan players and admins two more, someone mostly afk one
// less. The everyday classes come first, the door's gun and pusher classes (Aimer, Deadman,
// Bulldozer) last, so only the experienced have those. The same person owns the same ones
// every time (from its name); never the Seeker (its rocket takes over the view)
bool:owns_class(id, cls)
{
	if (cls == C_BUILDER)
		return true
	if (cls == C_SEEKER || cls < 0)
		return false
	new skill = 1, role = 1
	if (LibraryExists("gm_people", LibType_Library))
	{
		new v = people_get(id, "skill")
		if (v >= 0)
			skill = v
		v = people_get(id, "role")
		if (v >= 0)
			role = v
	}
	static const LO[] = { 0, 2, 5, 9 }, HI[] = { 1, 4, 8, 12 }
	skill = clamp(skill, 0, 3)
	new name[32], h = 104729
	get_user_name(id, name, charsmax(name))
	for (new i = 0; name[i]; i++)
		h = (h * 31 + name[i]) & 0xFFFFFF
	new count = LO[skill] + h % (HI[skill] - LO[skill] + 1)
	if (role == 0 || role == 2 || role == 3)
		count += 2
	else if (role == 4)
		count -= 1
	// (the order it bought them in: the usual order, each class nudged by up to two places)
	static const ORDER[] = { C_HEALER, C_SHOOTER, C_HUNTER, C_FIRE, C_ICE, C_ELECTRIC, C_MINER, C_SCIENTIST,
		C_BOMBER, C_BULLDOZER, C_AIMER, C_DEADMAN }
	new mine = -1
	for (new i = 0; i < sizeof ORDER; i++)
		if (ORDER[i] == cls)
			mine = i
	if (mine < 0)
		return false
	new Float:at = float(mine) + float((h / (mine + 3)) % 25) / 10.0
	new before
	for (new i = 0; i < sizeof ORDER; i++)
		if (i != mine && float(i) + float((h / (i + 3)) % 25) / 10.0 < at)
			before++
	return before < count
}

// How far a bot has got with a class, by who it is (gm_people): a newbie a few levels, an
// average player the low teens, a good one about twenty, a pro near the top; regulars, clan
// players and admins have played more (+4), someone mostly afk less. The same person gets the
// same level every time (from its name), each class a little different
class_level(id, cls)
{
	new skill = 1, role = 1
	if (LibraryExists("gm_people", LibType_Library))
	{
		new v = people_get(id, "skill")
		if (v >= 0)
			skill = v
		v = people_get(id, "role")
		if (v >= 0)
			role = v
	}
	static const LO[] = { 2, 8, 15, 22 }, HI[] = { 5, 14, 22, 30 }
	skill = clamp(skill, 0, 3)
	new name[32], h = cls * 7919
	get_user_name(id, name, charsmax(name))
	for (new i = 0; name[i]; i++)
		h = (h * 31 + name[i]) & 0xFFFFFF
	new level = LO[skill] + h % (HI[skill] - LO[skill] + 1)
	// (role: regular drifter admin clan afk)
	if (role == 0 || role == 2 || role == 3)
		level += 4
	else if (role == 4)
		level -= 2
	return clamp(level, 1, 30)
}

// Zombies inside a base (in through a gap, or past the door's holders): a breach. Its builders
// (not the door's) fall back away from them, and the nearest with a frost grenade freezes the
// hole. When it's been clear a while, back to their spots. Zombies piling into the door are
// frozen there by a holder who has one
new Float:g_Trail[33][10][3], g_TrailAt[33]

// (the debug log: a builder killed in or by its base before any zombie got in - where each stood, what's
// between them, and which wall cell the line crosses)
public ev_death()
{
	new attacker = read_data(1), victim = read_data(2)
	if (g_ActN && bb_game() && attacker >= 1 && attacker <= MaxClients && victim >= 1 && victim <= MaxClients && attacker != victim
		&& get_user_team(attacker) == USER_ZOMBIE && is_user_connected(victim) && is_user_bot(victim))
		catch_note(victim, attacker)
	// (Base Builder's death message comes as the builder dies, before it turns: by its killer's team)
	if (!get_pcvar_num(g_pDebug) || !g_ActN || !bb_game() || attacker < 1 || attacker > MaxClients || victim < 1 || victim > MaxClients
		|| attacker == victim || get_user_team(attacker) != USER_ZOMBIE || !is_user_connected(victim))
		return
	new Float:v[3], Float:a[3], Float:eye[3], Float:f, sl = -1
	pev(victim, pev_origin, v)
	pev(attacker, pev_origin, a)
	for (new q = 0; q < g_ActN && sl < 0; q++)
		if (get_distance_f(v, g_Center[g_Act[q]]) < 200.0 || base_has(g_Act[q], v))
			sl = q
	if (sl < 0 || g_Breached[sl])
		return
	new k = g_Act[sl], was = g_S
	g_S = sl
	vec_copy(a, eye)
	eye[2] += (pev(attacker, pev_flags) & FL_DUCKING) ? 12.0 : 17.0
	engfunc(EngFunc_TraceLine, eye, v, IGNORE_MONSTERS, attacker, 0)
	get_tr2(0, TR_flFraction, f)
	new hit = get_tr2(0, TR_pHit), Float:hlo[3], Float:hhi[3]
	if (hit > 0)
	{
		pev(hit, pev_absmin, hlo)
		pev(hit, pev_absmax, hhi)
	}
	new Float:fh
	engfunc(EngFunc_TraceHull, a, v, IGNORE_MONSTERS, HULL_HEAD, attacker, 0)
	get_tr2(0, TR_flFraction, fh)
	log_amx("[botbuild] builder %d killed before any breach of base %d: at %.0f %.0f %.0f (%s%s), zombie %d at %.0f %.0f %.0f (%s), %.0f apart; eye line %.2f hit %d%s %.0f %.0f %.0f-%.0f %.0f %.0f; crouch hull %.2f",
		victim, k, v[0], v[1], v[2], base_has(k, v) ? "in the base" : "OUT of the base", g_Plot[k] ? (in_plot(k, v, -16.0) ? ", 16+ inside the plot" : ", at the plot's edge") : "",
		attacker, a[0], a[1], a[2], base_has(k, a) ? "in" : "out", get_distance_f(a, v), f, hit, hit > MaxClients && is_block(hit) ? " (a block)" : "",
		hlo[0], hlo[1], hlo[2], hhi[0], hhi[1], hhi[2], fh)
	// (the wall cell the zombie-victim line crosses)
	for (new o = 0; o < g_OpN[k]; o++)
	{
		new ax = g_OpAxis[k][o] == 0 ? 1 : 0, al = 1 - ax
		new Float:d = v[ax] - a[ax]
		if (floatabs(d) < 0.5)
			continue
		new Float:t = (g_OpLine[k][o] - a[ax]) / d
		if (t < -0.1 || t > 1.1)
			continue
		new Float:along = a[al] + (v[al] - a[al]) * t
		if (along < g_OpA0[k][o] - 8.0 || along > g_OpA1[k][o] + 8.0)
			continue
		new c = clamp(floatround((along - g_OpA0[k][o]) / CELL, floatround_floor), 0, max(0, g_Cells[sl][o] - 1))
		log_amx("[botbuild]   crosses opening %d (%s) at %.0f, cell %d of %d: built %.0f high, wall %.0f out; neighbors %.0f %.0f%s",
			o, g_OpInner[k][o] ? "inner" : "wall", along, c, g_Cells[sl][o], g_H[sl][o][c], g_OutC[sl][o][c],
			c > 0 ? g_H[sl][o][c - 1] : -9.0, c + 1 < g_Cells[sl][o] ? g_H[sl][o][c + 1] : -9.0, o == g_DoorOp[sl] ? ", the door's opening" : "")
	}
	g_S = was
}

breach_trail(k, only)
{
	new Float:p[3]
	for (new z = 1; z <= MaxClients; z++)
	{
		if (z != only || !is_user_alive(z) || get_user_team(z) != USER_ZOMBIE)
			continue
		pev(z, pev_origin, p)
		if (!base_has(k, p))
			continue
		new t[200], n
		for (new i = 0; i < 10; i++)
		{
			new w = (g_TrailAt[z] + i) % 10
			n += formatex(t[n], charsmax(t) - n, " %.0f,%.0f,%.0f", g_Trail[z][w][0], g_Trail[z][w][1], g_Trail[z][w][2])
		}
		log_amx("[botbuild] zombie %d into base %d:%s", z, k, t)
		for (new q = 0; q < g_ActN; q++)
			if (g_Act[q] == k)
				g_Breached[q] = true
		// (where it crossed: the last point outside, and the door, and the blocks about it)
		new Float:o[3], Float:d[3], Float:c[3], n2, Float:inn[3], Float:top = -9999.0
		vec_copy(p, inn)
		for (new i = 9; i >= 0; i--)
		{
			new w = (g_TrailAt[z] + i) % 10
			vec_copy(g_Trail[z][w], o)
			top = floatmax(top, o[2])
			if (!base_has(k, o))
				break
			vec_copy(o, inn)
		}
		// (could a crouching player have walked it, at the height it went)
		new Float:f, hit
		engfunc(EngFunc_TraceHull, o, inn, IGNORE_MONSTERS, HULL_HEAD, z, 0)
		get_tr2(0, TR_flFraction, f)
		hit = get_tr2(0, TR_pHit)
		new Float:a0[3], Float:b0[3]
		vec_copy(o, a0)
		vec_copy(inn, b0)
		a0[2] = b0[2] = floatmin(o[2], inn[2]) - ((pev(z, pev_flags) & FL_DUCKING) ? 0.0 : 18.0)
		new Float:f2
		engfunc(EngFunc_TraceHull, a0, b0, IGNORE_MONSTERS, HULL_HEAD, z, 0)
		get_tr2(0, TR_flFraction, f2)
		log_amx("[botbuild]   way: %.0f %.0f %.0f to %.0f %.0f %.0f, highest %.0f; as it went %.2f (hit %d), along the ground %.2f%s", o[0], o[1], o[2], inn[0], inn[1], inn[2], top,
			f, hit, f2, pev(z, pev_groundentity) > MaxClients ? " (on a block)" : (pev(z, pev_groundentity) >= 1 ? " (on a player)" : ""))
		new sl
		for (new q = 0; q < g_ActN; q++)
			if (g_Act[q] == k)
				sl = q
		new was = g_S
		g_S = sl
		if (g_DoorOp[sl] >= 0)
			op_point(g_DoorOp[sl], door_mid(), 0.0, d)
		g_S = was
		new bl[160]
		for (new b = 0; b < g_BN && n2 < 150; b++)
		{
			if (g_BState[b] != B_PLACED)
				continue
			block_center(b, c)
			if (dist2d(c, o) < 90.0)
				n2 += formatex(bl[n2], charsmax(bl) - n2, " [%.0f %.0f %.0f %.0fx%.0fx%.0f]", c[0], c[1], c[2], g_BSize[b][0], g_BSize[b][1], g_BSize[b][2])
		}
		log_amx("[botbuild]   crossed at %.0f %.0f %.0f, %.0f from the door (%.0f %.0f), crouched %d, blocks:%s", o[0], o[1], o[2], dist2d(o, d), d[0], d[1],
			(pev(z, pev_flags) & FL_DUCKING) != 0, bl)
	}
}

// (the debug log: right as a zombie gets into a base, not half a second on)
breach_quick()
{
	static bool:was[33]
	new Float:p[3]
	for (new z = 1; z <= MaxClients; z++)
	{
		new bool:in
		if (is_user_alive(z) && get_user_team(z) == USER_ZOMBIE)
		{
			pev(z, pev_origin, p)
			for (new s = 0; s < g_ActN && !in; s++)
				in = base_has(g_Act[s], p)
			if (in && !was[z])
				for (new s = 0; s < g_ActN; s++)
					if (base_has(g_Act[s], p))
						breach_trail(g_Act[s], z)
		}
		was[z] = in
	}
}

breach_tick(Float:now)
{
	static Float:trail
	if (now >= trail && get_pcvar_num(g_pDebug))
	{
		trail = now + 0.15
		breach_quick()
		for (new z = 1; z <= MaxClients; z++)
			if (is_user_alive(z))
			{
				pev(z, pev_origin, g_Trail[z][g_TrailAt[z]])
				g_TrailAt[z] = (g_TrailAt[z] + 1) % 10
			}
	}
	static Float:next
	if (now < next)
		return
	next = now + 0.5
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		new k = g_Act[g_S]
		new inside, atDoor, Float:zp[3], Float:hole[3], Float:doorOut[3]
		if (g_DoorOp[g_S] >= 0)
			op_point(g_DoorOp[g_S], door_mid(), -40.0, doorOut)
		for (new z = 1; z <= MaxClients; z++)
		{
			if (!is_user_alive(z) || get_user_team(z) != USER_ZOMBIE)
				continue
			pev(z, pev_origin, zp)
			if (base_has(k, zp))
			{
				if (!inside)
					vec_copy(zp, hole)
				inside++
				// (correctness log: each zombie's way in - by the door, with its roll made or not, or elsewhere)
				if (!g_ZInLogged[z])
				{
					g_ZInLogged[z] = true
					new Float:dd = g_DoorOp[g_S] >= 0 ? get_distance_f(zp, doorOut) : 9999.0
					// (by a built sill: over it only if it's still within a body of the sill block - else in by a gap
					// beside it, an open cell of the wall, which no roll is for)
					if (dd < 150.0 && hd_built(g_S))
					{
						new Float:near = 9999.0
						for (new w = 0; w < 10; w++)
							near = floatmin(near, dist2d(g_Trail[z][w], g_SbAt[SB_MAX + g_S][0]))
						if (near > 40.0)
							dd = 9999.0
					}
					log_amx("[botbuild] zombie in: %d in base %d %s%s%s (door kind %d, sill up %d, ducked %d, on %d, on a way %d, crawl %d)", z, k, now < g_BreachUntil[g_S] ? "" : "FIRST ", dd < 150.0 ? "by the door" : "away from the door",
						dd < 150.0 ? (sb_idx(g_S) == TW_I ? ", a tower's climb" : !hd_built(g_S) && !(sb_is(k) && sb_shown(k) && sb_way_hard(sb_idx(g_S))) ? ", no roll there (no sill or lid)" : g_ZDoorOk[z] || (g_ZDoorMadeAt[z] > 0.0 && now - g_ZDoorMadeAt[z] < 9.0) ? ", its roll made" : ", its roll NOT made") : "",
						g_DoorKind[g_S], hd_built(g_S), (pev(z, pev_flags) & FL_DUCKING) ? 1 : 0, pev(z, pev_groundentity), g_RpBase[z] >= 0 ? 1 : 0, g_COn[z] ? 1 : 0)
				}
			}
			else
			{
				if (g_DoorOp[g_S] >= 0 && get_distance_f(zp, doorOut) < 150.0)
					atDoor++
				if (get_distance_f(zp, g_Center[k]) > 400.0)
					g_ZInLogged[z] = false
			}
		}
		new bool:was = now < g_BreachUntil[g_S]
		if (inside)
		{
			vec_copy(hole, g_BreachAt[g_S])
			g_BreachUntil[g_S] = now + 10.0
			if (!was)
			{
				log_amx("[botbuild] breach: base %d, %d zombie(s) in at %.0f %.0f %.0f", k, inside, hole[0], hole[1], hole[2])
				for (new id = 1; id <= MaxClients; id++)
					if (human_bot(id) && g_BotBase[id] == g_S && !g_DoorHold[id])
						set_task(random_float(0.2, 0.9), "task_defend", id)
			}
			frost_at(hole, now, false)
		}
		else if (was && now >= g_BreachUntil[g_S] - 0.5)
		{
			// (clear again: back to the spots)
			g_BreachUntil[g_S] = 0.0
			for (new id = 1; id <= MaxClients; id++)
				if (human_bot(id) && g_BotBase[id] == g_S && g_FellBack[id])
					set_task(random_float(0.5, 2.0), "task_defend", id)
		}
		if (atDoor >= 3)
			frost_at(doorOut, now, true)
		overrun_check(k, inside, hole, now)
		watch_check(k, now)
	}
}

// A fort overrun: as many zombies in it (or on the tower's top) as builders left to hold it - it can't be held any more.
// While it holds the builders stay and shoot (task_defend's fall-back inside); overrun, each gets away as a player does:
// off from the zombies, to the other builders if any are holding somewhere else, else the spot the zombies take longest to
// walk to, its brain shooting as it goes (a defend goal there, not a hold). Logged for the correctness counts: escapes, and
// whether they lived 10 s
overrun_check(k, inside, const Float:hole[3], Float:now)
{
	if (g_TestAway)
		return
	new held, Float:p[3]
	static bool:outSaid[33], Float:outSince[33]
	new bool:fight = g_ReleaseAt > g_PrepAt && now > g_ReleaseAt + 3.0
	for (new id = 1; id <= MaxClients; id++)
		if (human_bot(id) && g_BotBase[id] == g_S)
		{
			pev(id, pev_origin, p)
			if (base_near(k, p) || (g_TwSlot == g_S && tw_on(id)))
			{
				held++
				outSaid[id] = false
				outSince[id] = 0.0
			}
			// (correctness log, the fight only: out of a fort that still holds 3 s on end - it left it, or never got back to it)
			else if (!fight || g_Overrun[g_S] || g_EscAt[id] > 0.0)
				outSince[id] = 0.0
			else if (outSince[id] <= 0.0)
				outSince[id] = now
			else if (now - outSince[id] > 3.0 && !outSaid[id])
			{
				outSaid[id] = true
				log_amx("[botbuild] out of a holding fort: builder %d, base %d, at %.0f %.0f %.0f (%s)", id, k, p[0], p[1], p[2], g_WasIn[id] ? "it had been in" : "never in")
			}
		}
	// (overrun, and one of its builders has no way out it's on: it backs off inside, step by step, from the zombies -
	// shooting as it goes - rather than stand. A shut fort's only way out is where they came in)
	if (g_Overrun[g_S])
		for (new id = 1; id <= MaxClients; id++)
			if (human_bot(id) && g_BotBase[id] == g_S && !esc_on(id))
			{
				new Float:spot[3]
				if (kite_spot(id, k, spot))
					esc_point(id, spot, 0.8)
			}
	// (overrun till it's been clear of zombies 3 s: not on and off as one steps in and out)
	static Float:clearAt[MAX_ACT]
	if (inside)
		clearAt[g_S] = now
	new bool:over = g_Overrun[g_S] ? now - clearAt[g_S] < 3.0 : inside > 0 && inside >= max(1, held)
	if (over == g_Overrun[g_S])
		return
	g_Overrun[g_S] = over
	if (!over)
		return
	log_amx("[botbuild] overrun: base %d, %d zombie(s) in, %d builder(s) holding it; getting away", k, inside, held)
	fort_escape(hole, now)
}

// (correctness log) How long each base's way in went unwatched in the fight while a zombie was within 400 of it: no
// builder of the base alive with a clear line to it and looking within 60 degrees of it (the door's mouth; a tower's
// stair head). Counted at 0.5 s steps, said at the round's end
new Float:g_WatchNear[MAX_ACT], Float:g_WatchBlind[MAX_ACT], Float:g_WatchAt[MAX_ACT]
// (who keeps an eye on each base's way in while nothing's in sight: a door holder not reloading, else the builder inside
// nearest it - as players do, one of them on the door while the others reload or look about; and the spot)
new g_Watcher[MAX_ACT], Float:g_WatchPt[MAX_ACT][3]
watch_check(k, Float:now)
{
	if (!(g_ReleaseAt > g_PrepAt && now > g_ReleaseAt + 3.0))
		return
	new Float:at[3]
	if (g_TwSlot == g_S && g_SbPN[TW_I] > 1)
		vec_copy(g_SbP[TW_I][g_SbPN[TW_I] - 1], at)
	// (a saved base: where its way in comes over its wall, about two thirds along it)
	else if (sb_is(k) && sb_shown(k) && g_SbPN[sb_idx(g_S)] > 1)
	{
		vec_copy(g_SbP[sb_idx(g_S)][g_SbPN[sb_idx(g_S)] * 2 / 3], at)
		at[2] += 20.0
	}
	else if (g_DoorOp[g_S] >= 0)
	{
		// (the doorway's mouth from inside, chest high: the door's line itself is in the sill and lid of a hard door -
		// castle's held doors counted unwatched a quarter of the time with a holder looking straight at them)
		op_point(g_DoorOp[g_S], door_mid(), 24.0, at)
		at[2] = g_Center[k][2] + 40.0
	}
	else
		return
	new Float:dt = g_WatchAt[g_S] > 0.0 ? floatmin(now - g_WatchAt[g_S], 1.0) : 0.5
	g_WatchAt[g_S] = now
	vec_copy(at, g_WatchPt[g_S])
	{
		new best, Float:bd = 9999.0, Float:q[3], bool:holder
		for (new id = 1; id <= MaxClients; id++)
		{
			if (!human_bot(id) || g_BotBase[id] != g_S || esc_on(id) || bot_reloading(id))
				continue
			pev(id, pev_origin, q)
			if (!base_near(k, q) && !(g_TwSlot == g_S && tw_on(id)))
				continue
			new Float:d = get_distance_f(q, at)
			// (a door holder first, the nearest of them)
			if ((g_DoorHold[id] && !holder) || ((g_DoorHold[id] || !holder) && d < bd))
			{
				holder = holder || g_DoorHold[id]
				bd = d
				best = id
			}
		}
		g_Watcher[g_S] = best
	}
	new Float:p[3], bool:near
	for (new z = 1; z <= MaxClients && !near; z++)
		if (is_user_alive(z) && get_user_team(z) == USER_ZOMBIE)
		{
			pev(z, pev_origin, p)
			near = get_distance_f(p, at) < 400.0
		}
	if (!near)
		return
	// (only while the base is held: a builder of it alive and in it, and not overrun - a fallen base has nobody to watch)
	if (g_Overrun[g_S])
		return
	{
		new bool:held, Float:q[3]
		for (new id = 1; id <= MaxClients && !held; id++)
			if (human_bot(id) && g_BotBase[id] == g_S)
			{
				pev(id, pev_origin, q)
				held = base_near(k, q) || (g_TwSlot == g_S && tw_on(id))
			}
		if (!held)
			return
	}
	g_WatchNear[g_S] += dt
	new Float:va[3]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!human_bot(id) || g_BotBase[id] != g_S)
			continue
		pev(id, pev_origin, p)
		pev(id, pev_v_angle, va)
		new Float:off = floatatan2(at[1] - p[1], at[0] - p[0], degrees) - va[1]
		while (off > 180.0) off -= 360.0
		while (off < -180.0) off += 360.0
		if (floatabs(off) < 60.0 && sees(id, at, -1))
			return
	}
	g_WatchBlind[g_S] += dt
	// (debug 2: why, now and then - the watcher, where it is, how far off its look, whether it sees the mouth at all)
	static Float:said[MAX_ACT]
	if (get_pcvar_num(g_pDebug) >= 2 && now > said[g_S] + 4.0)
	{
		said[g_S] = now
		new w = g_Watcher[g_S], Float:wp[3], Float:wa[3], Float:off = 999.0, nb, nin
		if (w && is_user_alive(w))
		{
			pev(w, pev_origin, wp)
			pev(w, pev_v_angle, wa)
			off = floatatan2(at[1] - wp[1], at[0] - wp[0], degrees) - wa[1]
			while (off > 180.0) off -= 360.0
			while (off < -180.0) off += 360.0
		}
		for (new id = 1; id <= MaxClients; id++)
			if (human_bot(id) && g_BotBase[id] == g_S)
			{
				nb++
				pev(id, pev_origin, p)
				if (base_near(k, p))
					nin++
			}
		log_amx("[botbuild] watch: base %d's mouth %.0f %.0f %.0f unwatched: watcher %d%s at %.0f %.0f %.0f, %.0f off its look, sees it %d, holder %d, enemy in sight %d; %d builders, %d in",
			k, at[0], at[1], at[2], w, w && g_DoorHold[w] ? " (door holder)" : "", wp[0], wp[1], wp[2], off, w && sees(w, at, -1) ? 1 : 0, w && g_DoorHold[w] ? 1 : 0,
			w && watch_enemy_seen(w) ? 1 : 0, nb, nin)
	}
}

bool:watch_enemy_seen(id)
{
	new Float:me[3], Float:zp[3]
	pev(id, pev_origin, me)
	for (new z = 1; z <= MaxClients; z++)
		if (is_user_alive(z) && get_user_team(z) == USER_ZOMBIE)
		{
			pev(z, pev_origin, zp)
			if (get_distance_f(me, zp) < 1500.0 && sees(id, zp, z))
				return true
		}
	return false
}

// Reloading just now (its gun's reload under way)
bool:bot_reloading(id)
{
	new wpn = get_pdata_cbase(id, 373, 5)
	return wpn > 0 && pev_valid(wpn) && get_pdata_int(wpn, 54, 4) != 0
}

// The watcher's eyes on its base's way in, by its view keys, when it sees no zombie and isn't firing (a look round now
// and then, a second in seven) - its brain has every say once one's in sight
watch_look(id, uc)
{
	if (!g_ActN || !bb_game() || g_BotBase[id] >= g_ActN || g_Watcher[g_BotBase[id]] != id || g_ReleaseAt <= g_PrepAt)
		return
	if (get_uc(uc, UC_Buttons) & IN_ATTACK)
		return
	new Float:now = get_gametime()
	if (floatfract(now / 7.0) > 0.86)
		return
	new Float:me[3], Float:zp[3]
	pev(id, pev_origin, me)
	for (new z = 1; z <= MaxClients; z++)
		if (is_user_alive(z) && get_user_team(z) == USER_ZOMBIE)
		{
			pev(z, pev_origin, zp)
			if (get_distance_f(me, zp) < 1500.0 && sees(id, zp, z))
				return
		}
	new Float:va[3], Float:eye[3], Float:ofs[3], sl = g_BotBase[id]
	get_uc(uc, UC_ViewAngles, va)
	pev(id, pev_view_ofs, ofs)
	eye[0] = me[0] + ofs[0]; eye[1] = me[1] + ofs[1]; eye[2] = me[2] + ofs[2]
	new Float:wy = floatatan2(g_WatchPt[sl][1] - eye[1], g_WatchPt[sl][0] - eye[0], degrees)
	new Float:wp = -floatatan2(g_WatchPt[sl][2] - eye[2], dist2d(eye, g_WatchPt[sl]), degrees)
	new Float:dy = wy - va[1]
	while (dy > 180.0) dy -= 360.0
	while (dy < -180.0) dy += 360.0
	va[1] += floatclamp(dy, -9.0, 9.0)
	va[0] += floatclamp(wp - va[0], -6.0, 6.0)
	set_uc(uc, UC_ViewAngles, va)
	set_pev(id, pev_v_angle, va)
	va[0] /= -3.0
	set_pev(id, pev_angles, va)
}

watch_note()
{
	for (new s = 0; s < g_ActN; s++)
	{
		if (g_WatchNear[s] > 0.0)
			log_amx("[botbuild] watch: base %d's way in unwatched %.0f s of %.0f s with a zombie near", g_Act[s], g_WatchBlind[s], g_WatchNear[s])
		g_WatchNear[s] = g_WatchBlind[s] = g_WatchAt[s] = 0.0
	}
}

// A step back inside base k from the zombies: of spots 40-96 off it walks to straight, the one furthest from the nearest
// zombie, if that's further than where it stands (false: nowhere better)
bool:kite_spot(id, k, Float:spot[3])
{
	new Float:me[3], Float:p[3], Float:e[3], Float:best, bool:got
	pev(id, pev_origin, me)
	best = zombie_gap(me) - 0.25 * mate_gap(id, me) + 16.0
	for (new r = 40; r <= 96; r += 28)
		for (new a = 0; a < 16; a++)
		{
			p[0] = me[0] + floatcos(a * 22.5, degrees) * r
			p[1] = me[1] + floatsin(a * 22.5, degrees) * r
			p[2] = me[2]
			if (!walk_straight(me, p) || !base_near(k, p))
				continue
			vec_copy(p, e)
			// (away from the zombies, and toward its own rather than into a corner alone)
			new Float:g = zombie_gap(e) - 0.25 * mate_gap(id, e)
			if (g > best)
			{
				best = g
				vec_copy(p, spot)
				got = true
			}
		}
	return got
}

Float:mate_gap(id, const Float:at[3])
{
	new Float:near = 400.0, Float:e[3]
	for (new o = 1; o <= MaxClients; o++)
		if (o != id && human_bot(o))
		{
			pev(o, pev_origin, e)
			near = floatmin(near, get_distance_f(e, at))
		}
	return near
}

Float:zombie_gap(const Float:at[3])
{
	new Float:near = 9999.0, Float:e[3]
	for (new z = 1; z <= MaxClients; z++)
		if (is_user_alive(z) && get_user_team(z) == USER_ZOMBIE)
		{
			pev(z, pev_origin, e)
			near = floatmin(near, get_distance_f(e, at))
		}
	return near
}

// Slot g_S's builders get away from a spot (its overrun fort, or for the climb test the base itself), each as a player
// would: to the other builders if the way there is clear of zombies, else the spot near it furthest from them by a clear
// way, else the far end of the zombies' walk by a clear way, else just the spot furthest from them - never through them
fort_escape(const Float:hole[3], Float:now)
{
	new Float:mates[3], bool:haveMates
	for (new s2 = 0; s2 < g_ActN && !haveMates; s2++)
		if (s2 != g_S && !g_Overrun[s2])
			for (new id = 1; id <= MaxClients && !haveMates; id++)
				if (human_bot(id) && g_BotBase[id] == s2)
				{
					pev(id, pev_origin, mates)
					haveMates = true
				}
	new Float:far[3], bool:haveFar
	{
		new Float:from[3]
		vec_copy(hole, from)
		botnav_flood(5, from)
		haveFar = botnav_farthest(5, far) >= 0
	}
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!human_bot(id) || g_BotBase[id] != g_S || !g_Brain || esc_on(id))
			continue
		new Float:to[3], why[16]
		if (haveMates && esc_way_clear(id, mates))
		{
			vec_copy(mates, to)
			copy(why, charsmax(why), "to the others")
		}
		else if (esc_away_spot(id, to, true))
			copy(why, charsmax(why), "back off")
		else if (haveFar && esc_way_clear(id, far))
		{
			vec_copy(far, to)
			copy(why, charsmax(why), "far off")
		}
		else if (esc_away_spot(id, to, false))
			copy(why, charsmax(why), "cornered")
		else
			continue
		pev(id, pev_origin, g_EscFrom[id])
		g_EscAt[id] = now
		botnav_stop(id)
		// (backing off by its keys, shooting as it goes; there, its brain holds the spot)
		server_cmd("ls_mode goal_clear %d", id)
		server_cmd("ls_mode goal %d defend %.0f %.0f %.0f 0 92 0 120", id, to[0], to[1], to[2])
		new bool:ok = esc_start(id, to, 12.0)
		log_amx("[botbuild] escape: builder %d %s, %.0f away%s", id, why, get_distance_f(g_EscFrom[id], to), ok ? "" : " (no route)")
		remove_task(id + TASK_ESCNOTE)
		set_task(10.0, "escape_note", id + TASK_ESCNOTE)
	}
}

public escape_note(id)
{
	id -= TASK_ESCNOTE
	if (g_EscAt[id] <= 0.0 || !is_user_connected(id))
		return
	g_EscAt[id] = 0.0
	new Float:p[3]
	pev(id, pev_origin, p)
	log_amx("[botbuild] escape: builder %d %s, %.0f from where it was", id, human_bot(id) ? "alive 10 s on" : "caught", get_distance_f(p, g_EscFrom[id]))
}

// A frost grenade into the hole (slot g_S's base): the nearest of its builders who has one and
// sees it, one a few seconds (door: only one holding the door)
frost_at(const Float:at[3], Float:now, bool:door)
{
	if (now < g_FrostAt[g_S] || g_TestHold)
		return
	new best, Float:near = 900.0, Float:me[3]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!human_bot(id) || g_BotBase[id] != g_S || (door && !g_DoorHold[id]) || !user_has_weapon(id, CSW_SMOKEGRENADE))
			continue
		pev(id, pev_origin, me)
		new Float:d = get_distance_f(me, at)
		if (d < 120.0 || d > near || !sees(id, at, id))
			continue
		near = d
		best = id
	}
	if (!best)
		return
	g_FrostAt[g_S] = now + random_float(6.0, 9.0)
	server_cmd("ls_bot %d throw smoke %.0f %.0f %.0f 1", best, at[0], at[1], at[2])
	dbg("%d: frost at %.0f %.0f %.0f%s", best, at[0], at[1], at[2], door ? " (the door)" : "")
}

// The class's power (Base Builder's "moc" bind), when it makes sense: the medic when someone
// near is hurt, a trap or a station at its spot once the zombies come, the rest at a zombie
// it sees close by. The power's own cooldown has the last word
power_tick(id, Float:now)
{
	if (now < g_NextPower[id])
		return
	// (a door holder carried off its spot - pushed, or after a zombie that got past - goes back
	// to it rather than on after them)
	if (g_DoorHold[id] && g_Told[id])
	{
		new Float:at[3]
		pev(id, pev_origin, at)
		if (now > g_TUntil[id] && get_distance_f(at, g_Post[id]) > 200.0 && !zombie_near(id, at, 300.0, true))
		{
			g_TUntil[id] = now + 6.0
			task_defend(id)
		}
	}
	if (g_Class[id] < 0)
	{
		g_NextPower[id] = now + random_float(1.5, 4.0)
		return
	}
	g_NextPower[id] = now + random_float(1.5, 4.0)
	new cls = g_Class[id]
	if (cls == C_BUILDER || cls == C_SEEKER)
		return
	new Float:me[3]
	pev(id, pev_origin, me)
	new bool:use
	switch (cls)
	{
		case C_HEALER:
		{
			for (new p = 1; p <= MaxClients && !use; p++)
			{
				if (!is_user_alive(p) || get_user_team(p) != USER_HUMAN)
					continue
				new Float:pp[3]
				pev(p, pev_origin, pp)
				use = get_distance_f(me, pp) < 300.0 && get_user_health(p) < 70
			}
		}
		// (put down at its spot a few seconds into the fight, or when zombies close in)
		case C_HUNTER, C_SHOOTER, C_ELECTRIC: use = (now - g_ReleaseAt > 4.0 && now - g_ReleaseAt < 12.0) || zombie_near(id, me, 1000.0, false)
		default: use = zombie_near(id, me, 650.0, true)
	}
	// (climb test 3: nothing of the builders' that hurts a zombie - their class powers zapped the climbers)
	if (use && !g_TestHold)
		amxclient_cmd(id, "moc")
	// (low on health: the shop's +50 HP, if it can afford it)
	if (get_user_health(id) < 45 && random_num(1, 100) <= 50)
		buy(id, 0, 100)
}

bool:zombie_near(id, const Float:me[3], Float:range, bool:seen)
{
	new Float:zp[3]
	for (new z = 1; z <= MaxClients; z++)
	{
		if (!is_user_alive(z) || get_user_team(z) != USER_ZOMBIE)
			continue
		pev(z, pev_origin, zp)
		if (get_distance_f(me, zp) > range)
			continue
		if (!seen || sees(id, zp, z))
			return true
	}
	return false
}

// Shopping when the fight starts and now and then after, as players do once they have the
// nuggets: the door's guns more damage and no recoil, the others a frost or fire grenade;
// zombies more health and regeneration (some keep their nuggets for later)
public task_shop(taskid)
{
	new id = taskid - TASK_SHOP
	if (!g_Shop || !is_user_alive(id) || !is_user_bot(id) || !bb_game())
		return
	// (looked at again now and then through the fight, as people do once they've the nuggets)
	set_task(random_float(20.0, 35.0), "task_shop", taskid)
	if (random_num(1, 100) <= 25)
		return
	if (get_user_team(id) == USER_HUMAN)
	{
		// (a frost grenade first, kept for a breach - the most useful thing a builder buys;
		// the door's guns more damage and no recoil after it, the others maybe a fire grenade)
		new bool:frost = buy(id, 5, 340) != 0
		if (g_DoorHold[id])
		{
			buy(id, 2, frost ? 220 : 120)
			if (random_num(1, 100) <= 60)
				buy(id, 3, 150)
		}
		else if (random_num(1, 100) <= 40)
			buy(id, 4, 340)
	}
	else if (get_user_team(id) == USER_ZOMBIE)
	{
		buy(id, 0, 270)
		if (random_num(1, 100) <= 40)
			buy(id, 2, 400)
	}
}

// One item from the bot's team's shop, if it has the nuggets (the shop's own price and checks
// decide); each once a life but the health
buy(id, item, cost)
{
	if (!g_Shop || bb_get_nugget(id) < cost || (item && (g_Bought[id] & (1 << item))))
		return 0
	new had = bb_get_nugget(id), r = bb_bot_buy(id, item)
	if (r)
		g_Bought[id] |= 1 << item
	dbg("%d: shop item %d (%d nuggets before, %d after)%s", id, item, had, bb_get_nugget(id), r ? "" : " refused")
	return r
}

// A gap along an opening's wall a zombie gets through: its first cell (none: -1; an opening
// that can't be shut: 0), its middle along the line in g_GapAt; the door counts with door 1
op_gap(o, door = 1)
{
	new k = g_Act[g_S]
	g_GapAt = op_mid(o)
	if (!g_OpWall[k][o])
		return 0
	new run, best = -1
	for (new c = 0; c <= g_Cells[g_S][o]; c++)
	{
		new bool:open = c < g_Cells[g_S][o] && ((g_H[g_S][o][c] < 0.0 && door) || (g_H[g_S][o][c] >= 0.0 && g_H[g_S][o][c] < 48.0))
		if (open)
		{
			run++
			continue
		}
		if (run >= 3)
		{
			best = c - run
			g_GapAt = g_OpA0[k][o] + (c - run * 0.5) * CELL
			return best
		}
		run = 0
	}
	return best
}

zombie_spawned(id)
{
	if (g_ZJmpUntil[id] > 0.0)
		botnav_stop(id)
	g_ZJmpUntil[id] = 0.0
	g_ZTarget[id] = -1
	g_ZUntil[id] = 0.0
	g_ZBash[id] = false
	g_ZChase[id] = false
	g_ZLook[id] = 0.0
	// (back down the tunnel it was in last life? the stubborn nearly always, the rest now and then, the
	// calm never - they leave it as before. A moment first, as people look about after they respawn)
	g_TunGo[id] = TG_NONE
	g_TunBacks[id] = 0
	if (g_TunHas[id])
	{
		static const CHANCE[] = { 0, 20, 90 }
		if (random_num(1, 100) <= CHANCE[grit(id)])
		{
			g_TunGo[id] = TG_GOING
			g_TunNext[id] = get_gametime() + random_float(0.5, 2.5)
		}
	}
}

// How stubborn a zombie bot is about a way in, by who it is (gm_people): 2 the aggressive and stubborn
// (tilty, or a rusher who isn't chill), 0 the calm (chill, whatever their style), 1 the rest - and everyone
// without gm_people. (About a third come out stubborn on a pub lobby)
grit(id)
{
	if (g_Grit[id] >= 0)
		return g_Grit[id]
	new v = 1
	if (LibraryExists("gm_people", LibType_Library))
	{
		new temper = people_get(id, "temper"), style = people_get(id, "style")
		if (temper == 0)
			v = 0
		else if (temper == 2 || style == 0)
			v = 2
	}
	// (worked out once it's someone - gm_people may not know it the moment it joins)
	if (LibraryExists("gm_people", LibType_Library) && people_get(id, "temper") >= 0)
		g_Grit[id] = v
	return v
}

// Zombies crawling a low way within reach of this one (ducked, the crawl has them)
tunnel_in(id, const Float:me[3])
{
	new n, Float:p[3]
	for (new o = 1; o <= MaxClients; o++)
	{
		if (o == id || !is_user_alive(o) || !g_COn[o] || !g_CDuck[o] || get_user_team(o) != USER_ZOMBIE)
			continue
		pev(o, pev_origin, p)
		if (get_distance_f(me, p) < 260.0)
			n++
	}
	return n
}

// Zombies going back down a tunnel, or in it, near that spot (the one asking aside)
tunnel_crowd(id, const Float:at[3])
{
	new n, Float:p[3]
	for (new o = 1; o <= MaxClients; o++)
	{
		if (o == id || !is_user_alive(o) || get_user_team(o) != USER_ZOMBIE)
			continue
		if (g_TunGo[o] == TG_GOING && g_TunHas[o] && get_distance_f(g_TunAt[o], at) < 160.0)
		{
			n++
			continue
		}
		pev(o, pev_origin, p)
		if (g_COn[o] && get_distance_f(p, at) < 220.0)
			n++
	}
	return n
}

// A stubborn zombie back to the tunnel it was in (true: on its way, or waiting near it for room)
bool:tunnel_return(id, const Float:me[3], Float:now)
{
	if (g_TunGo[id] == TG_NONE || !g_TunHas[id])
		return false
	if (now < g_TunNext[id])
	{
		g_ZUntil[id] = g_TunNext[id]
		return true
	}
	// (still someone in there to go after: a human near it)
	new Float:p[3], bool:there
	for (new h = 1; h <= MaxClients && !there; h++)
	{
		if (!prey(h))
			continue
		pev(h, pev_origin, p)
		there = get_distance_f(p, g_TunAt[id]) < 420.0
	}
	if (!there)
	{
		g_TunGo[id] = TG_NONE
		g_TunHas[id] = false
		return false
	}
	// (in it now: the crawl has it)
	if (g_COn[id] || get_distance_f(me, g_TunAt[id]) < 48.0)
	{
		g_ZUntil[id] = now + 3.0
		return true
	}
	// (two at a time at most: the rest hang about a little way off, not a line of them down it)
	new crowd = tunnel_crowd(id, g_TunAt[id])
	new Float:to[3]
	vec_copy(g_TunAt[id], to)
	if (crowd >= 2)
	{
		if (g_TunGo[id] != TG_WAIT)
			dbg("%d: waits its turn for the tunnel at %.0f %.0f %.0f (%d at it)", id, to[0], to[1], to[2], crowd)
		g_TunGo[id] = TG_WAIT
		new Float:d = floatmax(1.0, dist2d(me, to)), Float:back = random_float(140.0, 220.0)
		to[0] += (me[0] - to[0]) / d * back
		to[1] += (me[1] - to[1]) / d * back
		g_ZUntil[id] = now + random_float(2.0, 3.5)
		server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 80 %.0f 96", id, to[0], to[1], to[2], g_ZUntil[id] - now + 2.0)
		return true
	}
	if (g_TunGo[id] != TG_GOING || now >= g_TunNext[id])
		dbg("%d: back to the tunnel at %.0f %.0f %.0f (grit %d)", id, to[0], to[1], to[2], grit(id))
	g_TunGo[id] = TG_GOING
	g_ZUntil[id] = now + random_float(4.0, 6.0)
	g_ZTarget[id] = -1
	g_ZBash[id] = false
	g_ZPlot[id] = false
	server_cmd("ls_mode goal_clear %d hunt", id)
	server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 24 %.0f 96", id, to[0], to[1], to[2], g_ZUntil[id] - now + 2.0)
	return true
}

// Each zombie its opening, of either base: the weakest mostly (a gap, an opening that can't be
// shut, the door - held by the best, so not the first pick - a low wall), some the nearest;
// through it when there's a way, at it when not
zombie_tick(id, Float:now)
{
	// (over a jump link after a builder: gm_botnav's till it's landed, then its pick again)
	if (g_ZJmpUntil[id] > 0.0)
	{
		new st = botnav_status(id)
		if (now < g_ZJmpUntil[id] && st != BN_ARRIVED && st != BN_FAILED && st != 0)
			return
		botnav_stop(id)
		dbg("%d: over the jump link (%s)", id, st == BN_ARRIVED ? "landed" : "gave up")
		g_ZJmpUntil[id] = 0.0
		g_ZUntil[id] = now
	}
	if (g_ZPlot[id] && now >= g_ZStep[id] && now < g_ZUntil[id])
		zombie_step(id, now)
	// (through the way in it went for: after the builders at once. It used to hold a spot by the opening
	// until its next pick 6-12 s on - the hold's spots, any within 96 of one just inside, were as often
	// outside: a pack stood about a doorway it could walk through, builders out of its sight)
	if (g_ZTarget[id] >= 0 && !g_ZChase[id] && !g_COn[id] && now >= g_ZLook[id] && now < g_ZUntil[id])
	{
		g_ZLook[id] = now + 0.4
		new Float:at[3]
		pev(id, pev_origin, at)
		if (zombie_through(id, at) && chase_in(id, at, now))
			return
	}
	if (now < g_ZUntil[id])
		return
	g_ZUntil[id] = now + random_float(6.0, 12.0)
	g_ZChase[id] = false
	new Float:me[3]
	pev(id, pev_origin, me)
	if (cross_over(id, me, now))
		return
	if (tunnel_return(id, me, now))
		return
	// (in a base already - got through, a breach: after its builders, not back out to an opening)
	if (!g_COn[id] && base_at(me) >= 0 && chase_in(id, me, now))
		return
	// (as many of them as there are humans elsewhere - a person's own base - go for those)
	if (hunt_others(id, me, now))
		return
	new bool:nearest = random_num(1, 100) <= 35
	new best = -1, bestS, Float:bestVal = 999999.0, Float:bestAlong, bool:bestWay
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		new k = g_Act[g_S]
		for (new o = 0; o < g_OpN[k]; o++)
		{
			// (the inner layer is the builders' own business: zombies go for openings as before)
			if (g_OpInner[k][o])
				continue
			new Float:along = op_mid(o), Float:weak, bool:way
			if (!g_OpWall[k][o])
			{
				weak = 0.0
				way = true
			}
			else if (op_gap(o, 0) >= 0)
			{
				along = g_GapAt
				weak = 0.1
				way = true
			}
			else if (o == g_DoorOp[g_S] && op_gap(o, 1) >= 0)
			{
				along = g_GapAt
				weak = 0.4 + 0.1 * g_DoorBots[g_S]
				way = true
			}
			else
			{
				new Float:low = 9999.0
				for (new c = 0; c < g_Cells[g_S][o]; c++)
					if (g_H[g_S][o][c] >= 0.0)
						low = floatmin(low, g_H[g_S][o][c])
				weak = 1.0 + low / floatmax(1.0, g_OpTop[k][o])
			}
			new Float:p[3]
			op_point(o, along, -64.0, p)
			new Float:d = get_distance_f(me, p)
			new Float:val = nearest ? d : weak * 3000.0 + d
			if (val < bestVal)
			{
				bestVal = val
				best = o
				bestS = g_S
				bestAlong = along
				bestWay = way
			}
		}
	}
	if (best < 0)
		return
	g_S = bestS
	new Float:spot[3]
	// (a way in: aimed just inside, the path goes through it; none: packed up outside it)
	op_point(best, bestAlong, bestWay ? 56.0 : -56.0, spot)
	server_cmd("ls_mode goal_clear %d hunt", id)
	g_ZTarget[id] = best
	g_ZBash[id] = !bestWay
	g_ZWay[id] = bestWay
	g_ZSlot[id] = bestS
	op_point(best, bestAlong, -24.0, g_ZAt[id])
	op_point(best, bestAlong, bestWay ? 56.0 : -72.0, g_ZIn[id])
	if (sb_zombie(id, bestS, now))
		return
	g_ZPlot[id] = g_Plot[g_Act[bestS]]
	if (g_ZPlot[id])
	{
		op_point(best, bestAlong, -72.0, g_ZOut[id])
		zombie_step(id, now)
		return
	}
	// (a way in: that spot just inside itself, a post (48) - not a hold's pick of spots round it, which
	// stood them about outside; none: packed up outside it, as before)
	server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 72 %.0f %d", id, spot[0], spot[1], spot[2], g_ZUntil[id] - now + 2.0, bestWay ? 48 : 96)
}

// The bases' slot a spot is in (-1: none)
base_at(const Float:at[3])
{
	for (new s = 0; s < g_ActN; s++)
		if (g_Act[s] >= 0 && base_in(g_Act[s], at))
			return s
	return -1
}

// A zombie through the way in it went for: in that base, or at the spot just inside it
bool:zombie_through(id, const Float:at[3])
{
	new s = g_ZSlot[id]
	if (s < 0 || s >= g_ActN || g_Act[s] < 0)
		return false
	return base_in(g_Act[s], at) || (g_ZWay[id] && get_distance_f(at, g_ZIn[id]) < 64.0)
}

// A zombie in a base (or just through its way in) after the builders there - the nearest mostly - as the
// brain's hunt: its path follows them where they go, the way they are walled in (true: it's going)
bool:chase_in(id, const Float:me[3], Float:now)
{
	new s = base_at(me)
	if (s < 0)
		s = g_ZSlot[id]
	if (s < 0 || s >= g_ActN || g_Act[s] < 0)
		return false
	new k = g_Act[s], list[32], n, near, Float:nearD = 999999.0, Float:p[3]
	for (new h = 1; h <= MaxClients; h++)
	{
		if (!is_user_alive(h) || get_user_team(h) != USER_HUMAN)
			continue
		pev(h, pev_origin, p)
		// (theirs: in it, or about it - up on a wall, the door's sill)
		if (!base_in(k, p) && get_distance_f(p, g_Center[k]) > 500.0)
			continue
		list[n++] = h
		new Float:d = get_distance_f(me, p)
		if (d < nearD)
		{
			nearD = d
			near = h
		}
	}
	if (!n)
		return false
	new h = random_num(1, 100) <= 75 ? near : list[random(n)]
	pev(h, pev_origin, p)
	if (zombie_jump(id, h, now))
		return true
	g_ZChase[id] = true
	g_ZBash[id] = false
	g_ZPlot[id] = false
	g_ZUntil[id] = now + random_float(4.0, 7.0)
	server_cmd("ls_mode goal_clear %d go_hold", id)
	// (influence 0: the hunt as told - right up to them, the quickest way; the knife is the stock brain's)
	server_cmd("ls_mode goal %d hunt %.0f %.0f %.0f %d 85 %.0f 0 0", id, p[0], p[1], p[2], h, g_ZUntil[id] - now + 2.0)
	dbg("%d: in base %d, after builder %d (%.0f off, %d there)", id, k, h, get_distance_f(me, p), n)
	return true
}

// Whether an area is on the zombies' own piece of the mesh, cut off from the builders'
bool:cut_off(a)
{
	return a >= 0 && a < g_AN && g_DZ[a] >= 0.0 && g_DH[a] < 0.0
}

// A few of the zombies' areas a tick: the nearest place across to the builders' mesh
public task_cross()
{
	new done, Float:a[3], Float:b[3], Float:m[3], Float:f
	while (g_XArea < g_AN && done < 4)
	{
		new z = g_XArea++
		if (!cut_off(z))
			continue
		done++
		for (new h = 0; h < g_AN; h++)
		{
			if (g_DH[h] < 0.0 || g_Z[h] > g_Z[z] + 18.0 || g_Z[h] < g_Z[z] - 160.0)
				continue
			new Float:gx = floatmax(0.0, floatmax(g_X0[h] - g_X1[z], g_X0[z] - g_X1[h])), Float:gy = floatmax(0.0, floatmax(g_Y0[h] - g_Y1[z], g_Y0[z] - g_Y1[h]))
			new Float:gap = gx + gy
			if (gap > 320.0 || (g_XN >= CROSSINGS && gap >= g_XGap[CROSSINGS - 1]))
				continue
			span(g_X0[z], g_X1[z], g_X0[h], g_X1[h], a[0], b[0])
			span(g_Y0[z], g_Y1[z], g_Y0[h], g_Y1[h], a[1], b[1])
			a[2] = g_Z[z] + 40.0
			b[2] = floatmax(g_Z[h] + 40.0, g_Z[z] + 40.0)
			engfunc(EngFunc_TraceHull, a, b, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
			get_tr2(0, TR_flFraction, f)
			if (f < 1.0 || get_tr2(0, TR_StartSolid))
				continue
			// (and ground to walk on between)
			for (new i = 0; i < 2; i++)
				m[i] = (a[i] + b[i]) * 0.5
			m[2] = a[2]
			new Float:down[3]
			down = m
			down[2] = g_Z[h] - 60.0
			engfunc(EngFunc_TraceLine, m, down, IGNORE_MONSTERS, 0, 0)
			get_tr2(0, TR_flFraction, f)
			if (f >= 1.0)
				continue
			keep_crossing(gap, a, b)
		}
	}
	if (g_XArea < g_AN)
	{
		set_task(0.05, "task_cross", TASK_CROSS)
		return
	}
	g_XState = 2
	for (new i = 0; i < g_XN; i++)
		log_amx("[botbuild] the zombies' way out: from %d %d %d to %d %d %d", floatround(g_XA[i][0]), floatround(g_XA[i][1]), floatround(g_XA[i][2]),
			floatround(g_XB[i][0]), floatround(g_XB[i][1]), floatround(g_XB[i][2]))
}

// A spot in each of two stretches, as near each other as can be (the middle of what they share),
// a step in from their ends
span(Float:z0, Float:z1, Float:h0, Float:h1, &Float:z, &Float:h)
{
	new Float:lo = floatmax(z0, h0), Float:hi = floatmin(z1, h1)
	if (hi > lo)
	{
		z = h = (lo + hi) * 0.5
		return
	}
	new Float:iz = floatmin(16.0, (z1 - z0) * 0.5), Float:ih = floatmin(16.0, (h1 - h0) * 0.5)
	z = floatclamp(lo, z0 + iz, z1 - iz)
	h = floatclamp(hi, h0 + ih, h1 - ih)
	if (h0 > z1)
	{
		z = z1 - iz
		h = h0 + ih
	}
	else if (z0 > h1)
	{
		z = z0 + iz
		h = h1 - ih
	}
}

// The shortest few, each its own place
keep_crossing(Float:gap, const Float:a[3], const Float:b[3])
{
	new at = g_XN
	for (new i = 0; i < g_XN; i++)
		if (dist2d(a, g_XA[i]) < 64.0)
		{
			if (gap >= g_XGap[i])
				return
			at = i
			break
		}
	if (at >= CROSSINGS)
		at = CROSSINGS - 1
	else if (at == g_XN)
		g_XN++
	g_XGap[at] = gap
	vec_copy(a, g_XA[at])
	vec_copy(b, g_XB[at])
	// (sorted: the longest goes first)
	while (at > 0 && g_XGap[at] < g_XGap[at - 1])
	{
		new Float:t, Float:v[3]
		t = g_XGap[at]; g_XGap[at] = g_XGap[at - 1]; g_XGap[at - 1] = t
		vec_copy(g_XA[at], v); vec_copy(g_XA[at - 1], g_XA[at]); vec_copy(v, g_XA[at - 1])
		vec_copy(g_XB[at], v); vec_copy(g_XB[at - 1], g_XB[at]); vec_copy(v, g_XB[at - 1])
		at--
	}
}

// A zombie on its own side, cut off from the builders': to the nearest place across, and over
bool:cross_over(id, Float:me[3], Float:now)
{
	if (g_XState != 2 || !g_XN || !cut_off(botnav_area_at(me)))
	{
		if (g_XWalk[id] >= 0)
		{
			g_XWalk[id] = -1
			botnav_stop(id)
		}
		return false
	}
	new best, Float:bestD = 999999.0
	for (new i = 0; i < g_XN; i++)
	{
		new Float:d = get_distance_f(me, g_XA[i])
		if (d < bestD)
		{
			bestD = d
			best = i
		}
	}
	g_ZUntil[id] = now + 0.6
	g_ZTarget[id] = -1
	g_ZBash[id] = false
	g_ZPlot[id] = false
	if (dist2d(me, g_XA[best]) < 56.0)
	{
		botnav_stop(id)
		g_XWalk[id] = -1
		crawl_off(id)
		vec_copy(g_XB[best], g_CTo[id])
		g_CDuck[id] = g_CJump[id] = g_CWait[id] = false
		g_COn[id] = true
		g_CUntil[id] = now + dist2d(me, g_XB[best]) / 200.0 + 0.5
		g_ZUntil[id] = g_CUntil[id]
		return true
	}
	// (walked there: the brain has its own ideas of its side - a hold is only roughly there)
	new st = botnav_status(id)
	if (g_XWalk[id] != best || st == BN_FAILED || st == BN_ARRIVED || st == 0)
	{
		g_XWalk[id] = best
		botnav_path_to(id, g_XA[best])
	}
	return true
}

// A builder it's after a lot nearer over a jump link it knows (the map's .jmp; which it knows by its skill, gm_botnav's
// botnav_jumps): gm_botnav takes it over the jump, then it picks again (true: it's going)
bool:zombie_jump(id, h, Float:now)
{
	new Float:p[3], Float:land[3], Float:off[3], Float:me[3]
	pev(h, pev_origin, p)
	p[2] -= 36.0
	new Float:gain = botnav_jump_plan(id, p, land, off)
	if (gain < 250.0)
		return false
	pev(id, pev_origin, me)
	if (get_distance_f(me, off) > 700.0)
		return false
	server_cmd("ls_mode goal_clear %d hunt", id)
	server_cmd("ls_mode goal_clear %d go_hold", id)
	g_ZTarget[id] = -1
	g_ZBash[id] = false
	g_ZPlot[id] = false
	g_ZChase[id] = false
	crawl_off(id)
	botnav_path_to(id, land)
	g_ZJmpUntil[id] = now + 10.0
	g_ZUntil[id] = g_ZJmpUntil[id]
	dbg("%d: after builder %d over a jump link (%.0f saved), takeoff %.0f %.0f %.0f", id, h, gain, off[0], off[1], off[2])
	return true
}

// The humans away from the bots' bases (people build their own): at least half the time,
// the nearest of them mostly (true: it's going)
bool:hunt_others(id, const Float:me[3], Float:now)
{
	new list[32], n, all, Float:p[3], near, Float:nearD = 999999.0
	for (new h = 1; h <= MaxClients; h++)
	{
		if (!is_user_alive(h) || get_user_team(h) != USER_HUMAN)
			continue
		all++
		if (!prey(h))
			continue
		pev(h, pev_origin, p)
		new bool:at
		for (new sl = 0; sl < g_ActN; sl++)
			if (get_distance_f(p, g_Center[g_Act[sl]]) < 500.0)
				at = true
		if (at)
			continue
		list[n++] = h
		new Float:d = get_distance_f(me, p)
		if (d < nearD)
		{
			nearD = d
			near = h
		}
	}
	if (!n || (random(all) >= n && random(2)))
		return false
	new h = random_num(1, 100) <= 70 ? near : list[random(n)]
	pev(h, pev_origin, p)
	if (zombie_jump(id, h, now))
		return true
	g_ZTarget[id] = -1
	g_ZBash[id] = false
	g_ZPlot[id] = false
	// (after that player, not a spot to hold near it)
	server_cmd("ls_mode goal_clear %d go_hold", id)
	server_cmd("ls_mode goal %d hunt %.0f %.0f %.0f %d 85 %.0f", id, p[0], p[1], p[2], h, g_ZUntil[id] - now + 2.0)
	return true
}

// ---- crawling in ---------------------------------------------------------------------------

// A human the zombies look for a way in to
bool:prey(h)
{
	return is_user_alive(h) && get_user_team(h) == USER_HUMAN && get_pcvar_num(g_pCrawl) >= (is_user_bot(h) && !sb_crawl(h) ? 2 : 1)
}

bool:any_prey()
{
	for (new h = 1; h <= MaxClients; h++)
		if (prey(h))
			return true
	return false
}

crawl_reset()
{
	for (new f = 0; f < FIELDS; f++)
		g_FState[f] = F_NONE
	for (new id = 1; id <= 32; id++)
	{
		crawl_off(id)
		g_COff[id] = 0.0
	}
}

crawl_off(id)
{
	g_COn[id] = false
	g_CF[id] = -1
	g_CBest[id] = 99999
	g_CUntil[id] = 0.0
	g_CBackUntil[id] = 0.0
	g_CBack[id] = false
	g_CYield[id] = 0.0
	g_CBehindAt[id] = 0.0
	g_CGap[id] = -1
}

// (how long it takes, in the debug log)
new g_CrawlMs, g_CrawlMax, g_CrawlN

public task_crawl()
{
	new t0 = tickcount()
	crawl_think()
	// (a tower's builders held on top every tick: half a second was a run off the edge at the release)
	if (g_TwSlot >= 0 && g_TwSlot < g_ActN && (bb_game() || bb_prep()))
		tw_hold()
	// (a tower's zombies, twice a second)
	static Float:twNext
	new Float:twNow = get_gametime()
	if (twNow >= twNext)
	{
		twNext = twNow + 0.5
		tw_tick(twNow)
	}
	new ms = ms_since(t0)
	g_CrawlMs += ms
	g_CrawlMax = max(g_CrawlMax, ms)
	if (++g_CrawlN >= 400)
	{
		if (g_CrawlMax)
			dbg("crawl: %d ms in %d ticks, %d at most", g_CrawlMs, g_CrawlN, g_CrawlMax)
		g_CrawlMs = g_CrawlMax = g_CrawlN = 0
	}
}

crawl_think()
{
	// (the blocks are locked once the build time's over: what's felt out holds for the round)
	if (!get_pcvar_num(g_pOn) || !(bb_game() || bb_prep()))
		return
	new Float:now = get_gametime()
	static turn
	turn++
	new grow = GROW
	for (new f = 0; f < FIELDS; f++)
	{
		if (g_FState[f] == F_NONE)
		{
			if (now >= g_FNext[f])
			{
				g_FNext[f] = now + 1.0
				field_start(f, now)
			}
		}
		else if (g_FState[f] == F_GROWING)
		{
			while (grow > 0 && g_FAt[f] < g_FN[f] && g_FN[f] < PTS - 4)
			{
				field_look(f, g_FAt[f]++)
				grow--
			}
			if (g_FAt[f] >= g_FN[f] || g_FN[f] >= PTS - 4)
			{
				g_FState[f] = F_READY
				g_FNext[f] = 0.0
				g_FUsed[f] = now
				dbg("field %d: %d points", f, g_FN[f])
			}
		}
		// (one field's ways worked out anew a tick: the humans move about in it)
		else if (now >= g_FNext[f] && turn % FIELDS == f)
		{
			g_FNext[f] = now + 1.0
			if (!field_ways(f) || now - g_FUsed[f] > 12.0)
				g_FState[f] = F_NONE
		}
	}
	if (!bb_game() || !any_prey())
	{
		// (across from their side, with nobody to crawl to: the brain's again)
		for (new id = 1; id <= MaxClients; id++)
			if (g_COn[id] && now > g_CUntil[id])
				crawl_off(id)
		return
	}
	// each zombie ten times a second
	for (new id = 1 + turn % 2; id <= MaxClients; id += 2)
		if (is_user_alive(id) && is_user_bot(id) && get_user_team(id) == USER_ZOMBIE && g_ZJmpUntil[id] <= 0.0)
			crawl_tick(id, now)
}

Float:feet_of(id)
{
	new Float:p[3]
	pev(id, pev_origin, p)
	return p[2] - ((pev(id, pev_flags) & FL_DUCKING) ? 18.0 : 36.0)
}

// A field from a human no other has: the one with the most zombies about
field_start(f, Float:now)
{
	new best, bestN = -1, Float:p[3], Float:z[3]
	for (new h = 1; h <= MaxClients; h++)
	{
		if (!prey(h) || !(pev(h, pev_flags) & FL_ONGROUND))
			continue
		pev(h, pev_origin, p)
		new bool:had
		for (new o = 0; o < FIELDS; o++)
		{
			if (o == f || g_FState[o] == F_NONE)
				continue
			// (one growing may come to it yet)
			if (field_at(o, p[0], p[1], feet_of(h)) >= 0 || (g_FState[o] == F_GROWING && get_distance_f(p, g_FOrg[o]) < 300.0))
				had = true
		}
		if (had)
			continue
		new n
		for (new i = 1; i <= MaxClients; i++)
		{
			if (!is_user_alive(i) || get_user_team(i) != USER_ZOMBIE)
				continue
			pev(i, pev_origin, z)
			new Float:d = get_distance_f(p, z)
			if (d < 600.0)
				n += 4
			else if (d < 1500.0)
				n++
		}
		if (n > bestN)
		{
			bestN = n
			best = h
		}
	}
	if (!best)
		return
	pev(best, pev_origin, p)
	p[2] = feet_of(best)
	// (the ground under it: it may stand on another's head)
	z = p
	p[2] += 18.5
	z[2] -= 100.0
	engfunc(EngFunc_TraceHull, p, z, IGNORE_MONSTERS, HULL_HEAD, 0, 0)
	new Float:fr
	get_tr2(0, TR_flFraction, fr)
	p[2] += (z[2] - p[2]) * fr - 18.0
	vec_copy(p, g_FOrg[f])
	g_FN[f] = 0
	g_FAt[f] = 0
	g_FJN[f] = 0
	arrayset(g_FHash[f], -1, HASH)
	g_FState[f] = F_GROWING
	g_FUsed[f] = now
	field_add(f, 0, 0, p[0], p[1], p[2])
}

field_key(ix, iy)
{
	return ((ix * 73) ^ (iy * 8191 + iy)) & (HASH - 1)
}

field_add(f, ix, iy, Float:x, Float:y, Float:z)
{
	new n = g_FN[f]++
	g_FIx[f][n] = ix; g_FIy[f][n] = iy
	g_FX[f][n] = x; g_FY[f][n] = y; g_FZ[f][n] = z
	for (new d = 0; d < 4; d++)
		g_FTo[f][n][d] = -1
	g_FDist[f][n] = -1
	g_FJOf[f][n] = -1
	g_FJIn[f][n] = -1
	new Float:p[3]
	p[0] = x; p[1] = y; p[2] = z + 37.0
	engfunc(EngFunc_TraceHull, p, p, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
	g_FCan[f][n] = get_tr2(0, TR_StartSolid) ? 1 << 8 : 0
	new k = field_key(ix, iy)
	g_FChain[f][n] = g_FHash[f][k]
	g_FHash[f][k] = n
	return n
}

// The point in a cell at about that height (-1 none)
field_get(f, ix, iy, Float:z, Float:tol)
{
	for (new n = g_FHash[f][field_key(ix, iy)]; n >= 0; n = g_FChain[f][n])
		if (g_FIx[f][n] == ix && g_FIy[f][n] == iy && floatabs(g_FZ[f][n] - z) < tol)
			return n
	return -1
}

// The point nearest a spot on the ground (-1: not in the field)
field_at(f, Float:x, Float:y, Float:z)
{
	new ix = floatround((x - g_FOrg[f][0]) / STEP), iy = floatround((y - g_FOrg[f][1]) / STEP)
	new n = field_get(f, ix, iy, z, 30.0)
	if (n >= 0)
		return n
	new best = -1, Float:bestD = 9999.0
	for (new dx = -1; dx <= 1; dx++)
		for (new dy = -1; dy <= 1; dy++)
		{
			n = field_get(f, ix + dx, iy + dy, z, 60.0)
			if (n < 0)
				continue
			new Float:d = floatabs(g_FX[f][n] - x) + floatabs(g_FY[f][n] - y) + floatabs(g_FZ[f][n] - z) * 0.5
			if (d < bestD)
			{
				bestD = d
				best = n
			}
		}
	return best
}

// Whether a crouching player gets straight from a to b (their middles)
bool:crawls(const Float:a[3], const Float:b[3])
{
	engfunc(EngFunc_TraceHull, a, b, IGNORE_MONSTERS, HULL_HEAD, 0, 0)
	new Float:f
	get_tr2(0, TR_flFraction, f)
	return f >= 1.0 && !get_tr2(0, TR_StartSolid) && !get_tr2(0, TR_AllSolid)
}

// The four points round one: where a zombie could come to it from
field_look(f, n)
{
	static const DX[] = { 1, 0, -1, 0 }, DY[] = { 0, 1, 0, -1 }
	// (a tunnel hardly wider than a player: a little to either side too)
	static const Float:NUDGE[] = { 0.0, 4.0, -4.0 }
	new Float:a[3], Float:b[3], Float:up[3]
	for (new d = 0; d < 4; d++)
	{
		if (g_FTo[f][n][d] >= 0 || g_FN[f] >= PTS)
			continue
		new ix = g_FIx[f][n] + DX[d], iy = g_FIy[f][n] + DY[d]
		a[0] = g_FX[f][n]; a[1] = g_FY[f][n]; a[2] = g_FZ[f][n] + 18.5
		new back = (d + 2) & 3
		new m = field_get(f, ix, iy, g_FZ[f][n], 20.0)
		if (m >= 0)
		{
			b[0] = g_FX[f][m]; b[1] = g_FY[f][m]; b[2] = g_FZ[f][m] + 18.5
			a[2] = b[2] = floatmax(a[2], b[2])
			if (crawls(a, b))
			{
				g_FTo[f][n][d] = m
				g_FTo[f][m][back] = n
				g_FCan[f][n] |= 1 << d
				g_FCan[f][m] |= 1 << back
			}
			continue
		}
		new bool:ok, Float:level
		for (new t = 0; t < sizeof NUDGE && !ok; t++)
		{
			b[0] = g_FOrg[f][0] + ix * STEP + (DY[d] ? NUDGE[t] : 0.0)
			b[1] = g_FOrg[f][1] + iy * STEP + (DX[d] ? NUDGE[t] : 0.0)
			a[2] = b[2] = level = g_FZ[f][n] + 18.5
			ok = crawls(a, b)
			if (ok || t)
				continue
			// (a step up or a slope - or higher: a sill, a block a zombie jumps up onto and drops in from.
			// Only a step was looked over, so the field stopped at the inside of any way in with a jump
			// at its mouth, and zombies never crawled into one. A drop in can be any height - the way out
			// from on top is what has to be climbable, and MAX_RISE sees to that a step further on: up to
			// a wall's height, a 64 sill reached by steps outside too)
			up[0] = a[0]; up[1] = a[1]
			for (new Float:lift = 18.0; lift <= 126.0 && !ok; lift += 18.0)
			{
				up[2] = level + lift
				if (!crawls(a, up))
					break
				b[2] = up[2]
				ok = crawls(up, b)
			}
		}
		if (!ok)
			continue
		// down to the floor
		a = b
		a[2] -= 18.0 + MAX_RISE + 24.0
		engfunc(EngFunc_TraceHull, b, a, IGNORE_MONSTERS, HULL_HEAD, 0, 0)
		new Float:fr
		get_tr2(0, TR_flFraction, fr)
		if (fr >= 1.0)
		{
			// (no floor: a gap - a jump across it from the far side?)
			gap_look(f, n, d)
			continue
		}
		new Float:z = b[2] + (a[2] - b[2]) * fr - 18.0
		// (what a zombie there has to come up)
		new Float:rise = g_FZ[f][n] - z
		if (rise > MAX_RISE)
		{
			// (too high to come up from there: a jump across from something as high, further out?)
			gap_look(f, n, d)
			continue
		}
		m = field_get(f, ix, iy, z, 20.0)
		if (m < 0)
			m = field_add(f, ix, iy, b[0], b[1], z)
		g_FTo[f][n][d] = m
		g_FTo[f][m][back] = n
		g_FCan[f][m] |= 1 << back
		if (rise > 18.0)
			g_FCan[f][m] |= 16 << back
		if (rise > -18.0)
			g_FCan[f][n] |= 1 << d
	}
}

// From point n (on the humans' side of a gap, its neighbour that way with no floor or too far down): out along d for a
// floor about as high to jump across from - a run-up behind it, and the jump's flight checked to land by n
gap_look(f, n, d)
{
	static const DX[] = { 1, 0, -1, 0 }, DY[] = { 0, 1, 0, -1 }
	if (g_FJN[f] >= FJUMPS || g_FN[f] >= PTS - 2)
		return
	new Float:zn = g_FZ[f][n]
	new Float:a[3], Float:c[3], Float:lo[3], Float:fr
	// (the line across at head height and a little over: the jump's arc clear of a lid)
	a[0] = g_FX[f][n]; a[1] = g_FY[f][n]; a[2] = zn + 18.5 + 30.0
	for (new k = 2; k <= GAP_CELLS; k++)
	{
		new ix = g_FIx[f][n] + DX[d] * k, iy = g_FIy[f][n] + DY[d] * k
		c[0] = g_FOrg[f][0] + ix * STEP
		c[1] = g_FOrg[f][1] + iy * STEP
		c[2] = a[2]
		if (!crawls(a, c))
			return
		// (a floor there from 30 over n's to 48 under it)
		lo = c
		lo[2] = zn - 48.0 + 18.0
		engfunc(EngFunc_TraceHull, c, lo, IGNORE_MONSTERS, HULL_HEAD, 0, 0)
		get_tr2(0, TR_flFraction, fr)
		if (fr >= 1.0 || get_tr2(0, TR_StartSolid))
			continue
		new Float:zc = c[2] + (lo[2] - c[2]) * fr - 18.0
		new Float:to[3]
		to[0] = g_FX[f][n]; to[1] = g_FY[f][n]; to[2] = zn
		// (the run at it as fast as a jump that comes down on the far side and no further: a short gap onto a crate's top
		// is a slower run - at a full run a zombie flew over a 64 column's top)
		static const Float:SPEEDS[] = { 240.0, 200.0, 160.0 }
		new Float:spd = 0.0
		if (gap_runup(c, d, zc))
			for (new i = 0; i < sizeof SPEEDS && spd <= 0.0; i++)
				if (gap_fly(c, zc, to, SPEEDS[i]))
					spd = SPEEDS[i]
		if (spd <= 0.0)
			return
		new m = field_get(f, ix, iy, zc, 20.0)
		if (m < 0)
			m = field_add(f, ix, iy, c[0], c[1], zc)
		if (g_FJOf[f][m] >= 0)
			return
		new e = g_FJN[f]++
		g_FJFrom[f][e] = m
		g_FJTo[f][e] = n
		g_FJLen[f][e] = k
		g_FJDir[f][e] = d
		g_FJBad[f][e] = 0
		g_FJSpd[f][e] = spd
		g_FJOf[f][m] = e
		g_FJNextIn[f][e] = g_FJIn[f][n]
		g_FJIn[f][n] = e
		dbg("field %d: a jump across %.0f, from %.0f %.0f %.0f to %.0f %.0f %.0f", f, float(k) * STEP, c[0], c[1], zc, to[0], to[1], zn)
		return
	}
}

// Room to stand at the takeoff, and floor to run up on behind it (away from the gap: d)
bool:gap_runup(const Float:c[3], d, Float:zc)
{
	static const DX[] = { 1, 0, -1, 0 }, DY[] = { 0, 1, 0, -1 }
	new Float:p[3], Float:q[3], Float:fr
	p[0] = c[0]; p[1] = c[1]; p[2] = zc + 37.0
	engfunc(EngFunc_TraceHull, p, p, IGNORE_MONSTERS, HULL_HUMAN, 0, 0)
	if (get_tr2(0, TR_StartSolid) || get_tr2(0, TR_AllSolid))
		return false
	for (new Float:t = 24.0; t <= 48.0; t += 24.0)
	{
		p[0] = c[0] + DX[d] * t; p[1] = c[1] + DY[d] * t; p[2] = zc + 18.5 + 2.0
		q = p
		q[2] = zc - 20.0 + 18.0
		engfunc(EngFunc_TraceHull, p, q, IGNORE_MONSTERS, HULL_HEAD, 0, 0)
		get_tr2(0, TR_flFraction, fr)
		if (fr >= 1.0 || get_tr2(0, TR_StartSolid))
			return false
	}
	return true
}

// A running jump from c (floor zc) toward to, ducked a tenth of a second in, over the blocks as they stand: true when it
// comes down on to's level, by it or past it on the way (gm_botnav's jump finder's flight)
bool:gap_fly(const Float:c[3], Float:zc, const Float:to[3], Float:speed)
{
	new Float:o[3], Float:v[3], Float:e[3], Float:nrm[3], Float:frac, Float:t
	new Float:dx = to[0] - c[0], Float:dy = to[1] - c[1], Float:l = floatmax(1.0, floatsqroot(dx * dx + dy * dy))
	o[0] = c[0]; o[1] = c[1]; o[2] = zc + 37.0
	v[0] = dx / l * speed; v[1] = dy / l * speed; v[2] = 268.3
	new hull = HULL_HUMAN
	while (t < 1.6)
	{
		if (hull == HULL_HUMAN && t >= 0.1)
			hull = HULL_HEAD
		v[2] -= 800.0 * 0.02
		e[0] = o[0] + v[0] * 0.02; e[1] = o[1] + v[1] * 0.02; e[2] = o[2] + v[2] * 0.02
		engfunc(EngFunc_TraceHull, o, e, IGNORE_MONSTERS, hull, 0, 0)
		if (get_tr2(0, TR_AllSolid))
			return false
		get_tr2(0, TR_flFraction, frac)
		get_tr2(0, TR_vecEndPos, o)
		if (frac < 1.0)
		{
			get_tr2(0, TR_vecPlaneNormal, nrm)
			if (nrm[2] >= 0.7 && v[2] <= 0.0)
			{
				new Float:feet = o[2] - (hull == HULL_HEAD ? 18.0 : 36.0)
				// (on its level, and across: no nearer the takeoff than the landing's point less a step)
				new Float:along = ((o[0] - c[0]) * dx + (o[1] - c[1]) * dy) / l
				return floatabs(feet - to[2]) < 24.0 && along > l - 14.0 && along < l + 40.0
			}
			new Float:back = v[0] * nrm[0] + v[1] * nrm[1] + v[2] * nrm[2]
			v[0] -= nrm[0] * back; v[1] -= nrm[1] * back; v[2] -= nrm[2] * back
		}
		t += 0.02
	}
	return false
}

// Every point's steps to the nearest human in the field (false: nobody's in it any more)
bool:field_ways(f)
{
	new n = g_FN[f], head, tail, Float:p[3], bool:any
	arrayset(g_FDist[f], -1, n)
	for (new h = 1; h <= MaxClients; h++)
	{
		if (!is_user_alive(h) || get_user_team(h) != USER_HUMAN)
			continue
		pev(h, pev_origin, p)
		new at = field_at(f, p[0], p[1], feet_of(h))
		if (at >= 0 && g_FDist[f][at] < 0)
		{
			g_FDist[f][at] = 0
			g_FQueue[tail++] = at
		}
		if (at >= 0 && prey(h))
			any = true
	}
	if (!any)
	{
		arrayset(g_FDist[f], -1, n)
		return false
	}
	while (head < tail)
	{
		new at = g_FQueue[head++]
		for (new d = 0; d < 4; d++)
		{
			new m = g_FTo[f][at][d]
			if (m < 0 || g_FDist[f][m] >= 0 || !(g_FCan[f][m] & (1 << ((d + 2) & 3))))
				continue
			g_FDist[f][m] = g_FDist[f][at] + 1
			g_FQueue[tail++] = m
		}
		// (and the jumps that land here: from their takeoff, as many steps as the gap is long)
		for (new e = g_FJIn[f][at]; e >= 0; e = g_FJNextIn[f][e])
		{
			new m = g_FJFrom[f][e]
			if (g_FDist[f][m] >= 0 || g_FJBad[f][e] >= 3 || tail >= PTS)
				continue
			g_FDist[f][m] = g_FDist[f][at] + g_FJLen[f][e]
			g_FQueue[tail++] = m
		}
	}
	return true
}

// The next point on the way in (or, backing out, on the way out); dir: which side it's on
field_next(f, n, &dir, bool:out = false)
{
	g_NextJ = -1
	new best = -1, bestD = g_FDist[f][n]
	for (new d = 0; d < 4; d++)
	{
		new m = g_FTo[f][n][d]
		if (m < 0 || g_FDist[f][m] < 0 || !(g_FCan[f][n] & (1 << d)))
			continue
		// (straight on rather than a turn, when it's as good)
		if (out ? g_FDist[f][m] > bestD : (g_FDist[f][m] < bestD || (g_FDist[f][m] == bestD && best >= 0 && d == dir)))
		{
			best = m
			bestD = g_FDist[f][m]
			dir = d
			if (out)
				break
		}
	}
	// (a jump across from here, on the way in)
	new e = out ? -1 : g_FJOf[f][n]
	if (e >= 0 && g_FJBad[f][e] < 3)
	{
		new m = g_FJTo[f][e]
		if (g_FDist[f][m] >= 0 && g_FDist[f][m] < bestD)
		{
			best = m
			dir = (g_FJDir[f][e] + 2) & 3
			g_NextJ = e
		}
	}
	return best
}

// A zombie hopping at a wall (the light ones rise hundreds of units and come down where they
// were, over a doorway's head for minutes): no jumping a while, so it walks on
hop_check(id, const Float:me[3], Float:now)
{
	if (dist2d(me, g_HopAt[id]) > 120.0)
	{
		vec_copy(me, g_HopAt[id])
		g_HopSince[id] = now
		g_HopLo[id] = g_HopHi[id] = me[2]
		return
	}
	g_HopLo[id] = floatmin(g_HopLo[id], me[2])
	g_HopHi[id] = floatmax(g_HopHi[id], me[2])
	if (now - g_HopSince[id] > 4.0)
	{
		if (g_HopHi[id] - g_HopLo[id] > 100.0)
			g_NoHop[id] = now + 6.0
		g_HopSince[id] = now
		g_HopLo[id] = g_HopHi[id] = me[2]
	}
}

// A zombie near the humans: whether it's walked in, and where to next
crawl_tick(id, Float:now)
{
	new Float:me[3], Float:p[3]
	pev(id, pev_origin, me)
	hop_check(id, me, now)
	new Float:z = feet_of(id)
	// the field it's in
	new f = -1, n = -1
	for (new o = 0; o < FIELDS; o++)
	{
		if (g_FState[o] != F_READY)
			continue
		new at = field_at(o, me[0], me[1], z)
		if (at >= 0 && g_FDist[o][at] >= 0 && (f < 0 || g_FDist[o][at] < g_FDist[f][n]))
		{
			f = o
			n = at
		}
	}
	if (f < 0)
	{
		// (in the air, or a step off it: on as it was a moment)
		if (g_COn[id] && now > g_CUntil[id])
			crawl_off(id)
		return
	}
	g_FUsed[f] = now
	if (f != g_CF[id])
	{
		crawl_off(id)
		g_CF[id] = f
	}
	g_CN[id] = n
	new dist = g_FDist[f][n]
	if (dist < g_CBest[id])
	{
		g_CBest[id] = dist
		g_CBestAt[id] = now
	}
	else if (dist > g_CBest[id] + 12)
	{
		// (pushed back, or the humans moved)
		g_CBest[id] = dist
		g_CBestAt[id] = now
	}
	if (now < g_COff[id])
	{
		g_COn[id] = false
		return
	}
	// right by a human it can get at: the brain's fight
	for (new h = 1; h <= MaxClients; h++)
	{
		if (!is_user_alive(h) || get_user_team(h) != USER_HUMAN)
			continue
		pev(h, pev_origin, p)
		if (get_distance_f(me, p) < 72.0 && sees(id, p, h))
		{
			g_COn[id] = false
			g_CBestAt[id] = now
			return
		}
	}
	// the way: low anywhere along it?
	// (and the first jump up along it)
	new at = n, dir = -1, bool:low, lowAt = 999, jumpAt = 999, gapAt = 999, steps
	while (steps < 260)
	{
		if (g_FCan[f][at] & (1 << 8))
		{
			low = true
			lowAt = min(lowAt, steps)
		}
		if (!g_FDist[f][at])
			break
		new prev = at
		at = field_next(f, at, dir)
		if (at < 0)
			break
		if (g_NextJ >= 0)
		{
			gapAt = min(gapAt, steps)
			if (jumpAt == 999)
				jumpAt = steps
		}
		else if (jumpAt == 999 && (g_FCan[f][prev] & (16 << dir)))
			jumpAt = steps
		steps++
	}
	// (on its way across a gap: the run-up and the jump, then the landing - kept a few seconds while it backs off for the
	// run and comes at it, though the field's nearest point moves under it)
	if (g_CGap[id] >= 0 && g_CGapF[id] == f)
	{
		new e = g_CGap[id]
		// (down on the far side's level by the landing - or anywhere nearer the humans than the takeoff: over it)
		if (n == g_FJTo[f][e] || ((pev(id, pev_flags) & FL_ONGROUND) && floatabs(z - g_CGapTo[id][2]) < 24.0 && dist2d(me, g_CGapTo[id]) < 96.0)
			|| (g_FDist[f][n] >= 0 && g_FDist[f][n] < g_FDist[f][g_FJFrom[f][e]] - g_FJLen[f][e] / 2))
		{
			dbg("%d: made the jump across at %.0f %.0f %.0f", id, g_CGapTo[id][0], g_CGapTo[id][1], g_CGapTo[id][2])
			g_CGap[id] = -1
		}
		else if (now - g_CGapAt[id] > 4.0 || (dist2d(me, g_CGapFrom[id]) > 140.0 && (pev(id, pev_flags) & FL_ONGROUND)))
		{
			// (missed it, or never got its run: against the jump, for everyone - three and it's not taken)
			g_FJBad[f][e]++
			dbg("%d: missed the jump across at %.0f %.0f %.0f (%d misses)", id, g_CGapFrom[id][0], g_CGapFrom[id][1], g_CGapFrom[id][2], g_FJBad[f][e])
			g_CGap[id] = -1
		}
		else
		{
			g_COn[id] = true
			g_CUntil[id] = now + 1.0
			return
		}
	}
	new bool:was = g_COn[id]
	// (at a tunnel's mouth, going in: remembered, for its next life)
	if (low && lowAt <= 3 && !g_CBack[id] && (!g_TunHas[id] || get_distance_f(g_TunAt[id], me) > 200.0))
	{
		g_TunHas[id] = true
		vec_copy(me, g_TunAt[id])
		g_TunAt[id][2] = z + 36.0
	}
	if (g_CBack[id] && now >= g_CBackUntil[id])
	{
		g_CBack[id] = false
		crawl_off(id)
		// (the stubborn have another go in a moment - but not for ever: three times stuck in one life
		// and they leave it like anyone)
		if (grit(id) == 2 && ++g_TunBacks[id] < 3)
			g_COff[id] = now + random_float(1.0, 2.0)
		else
		{
			g_COff[id] = now + 3.0
			if (grit(id) == 2)
				dbg("%d: leaves the tunnel this life (%d times stuck)", id, g_TunBacks[id])
			g_TunGo[id] = TG_NONE
		}
		return
	}
	// (two down a tunnel at a time: one about to go in with two crawling ahead waits a little way off, as people
	// crowd round the mouth - not a line of every zombie down it. The tunnel test had eight in at once)
	if (low && lowAt > 0 && lowAt <= 6 && !g_CBack[id] && now >= g_CYield[id] && tunnel_in(id, me) >= 2)
	{
		crawl_off(id)
		g_COff[id] = now + random_float(2.0, 3.5)
		new Float:to[3], Float:d2 = 1.0, o1 = n, od = -1
		// (back the way it came)
		for (new i = 0; i < 12; i++)
		{
			new m = field_next(f, o1, od, true)
			if (m < 0)
				break
			o1 = m
		}
		to[0] = g_FX[f][o1]; to[1] = g_FY[f][o1]; to[2] = g_FZ[f][o1]
		d2 = dist2d(me, to)
		if (g_Brain && d2 > 24.0)
			server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 64 %.0f 96", id, to[0], to[1], to[2], g_COff[id] - now + 1.0)
		g_ZUntil[id] = floatmax(g_ZUntil[id], g_COff[id])
		// (waiting isn't getting nowhere: no backing out for it once its turn comes)
		g_CBestAt[id] = now
		if (now > g_TunNext[id])
			dbg("%d: two in the tunnel ahead, waits at %.0f %.0f %.0f", id, to[0], to[1], to[2])
		g_TunNext[id] = floatmax(g_TunNext[id], now + 4.0)
		return
	}
	if (!low && gapAt > 10 && now > g_CUntil[id])
	{
		// (no crawling on the way in, nor a jump across close: the brain's, unless it gets nowhere)
		g_COn[id] = false
		if (now - g_CBestAt[id] < 3.0)
			return
	}
	if (!was)
		g_CBestAt[id] = now
	g_COn[id] = true
	g_CUntil[id] = now + (low || gapAt <= 10 ? 0.6 : 4.0)
	// nowhere for a while (not behind another): back out, and leave it a bit
	// (waiting its turn isn't that - but not for ever)
	new ahead = crawl_behind(id, f, dist, me)
	new bool:behind = ahead > 0
	if (!behind)
		g_CBehindAt[id] = 0.0
	else if (g_CBehindAt[id] == 0.0)
		g_CBehindAt[id] = now
	if (behind && now - g_CBehindAt[id] < 8.0)
		g_CBestAt[id] = floatmax(g_CBestAt[id], now - 2.0)
	if (!g_CBack[id] && now - g_CBestAt[id] > (grit(id) == 2 && g_TunBacks[id] < 3 ? 7.0 : 5.0))
	{
		g_CBack[id] = true
		g_CBackUntil[id] = now + 1.5
		g_CBest[id] = 99999
		g_CBestAt[id] = now
		dbg("%d: no way on at %.0f %.0f %.0f, backs out", id, me[0], me[1], me[2])
	}
	// ducked from a little before it's low to its end - but a jump up before the low part (a sill under a
	// tunnel's mouth) is jumped standing and ducked in the air, as people do: crouched, it never jumped
	g_CDuck[id] = (lowAt <= 3 && jumpAt >= lowAt)
	// one behind the other at the mouth: two side by side there wedge each other, so the one
	// farther from it steps back out of the way, and waits till the other's in
	g_CWait[id] = false
	if (now < g_CYield[id])
	{
		if (now < g_CYield[id] - 1.5)
		{
			vec_copy(g_CYieldTo[id], g_CTo[id])
			g_CDuck[id] = g_CJump[id] = false
		}
		else if (behind)
			g_CWait[id] = true
		else
			g_CYield[id] = 0.0
		return
	}
	// (in the low part too, once it's been pushing into the one ahead a while: two pressed into each other on a sill a
	// player wide for half a minute and more, neither getting in)
	new bool:wedged = g_CSlowAt[id] > 0.0 && now - g_CSlowAt[id] > 1.5
	if (behind && low && lowAt < 10 && !g_CBack[id] && (lowAt > 0 || wedged))
	{
		if (wedged)
			dbg("%d: wedged behind %d at %.0f %.0f %.0f, gives way", id, ahead, me[0], me[1], me[2])
		g_CSlowAt[id] = 0.0
		new Float:p2[3], Float:away[2]
		pev(ahead, pev_origin, p2)
		new Float:d = floatmax(1.0, dist2d(me, p2))
		for (new i = 0; i < 2; i++)
			away[i] = (me[i] - p2[i]) / d
		// (and out, the way it came)
		new o1 = n, od = -1
		for (new i = 0; i < 5; i++)
		{
			new m = field_next(f, o1, od, true)
			if (m < 0)
				break
			o1 = m
		}
		new Float:ox = g_FX[f][o1] - g_FX[f][n], Float:oy = g_FY[f][o1] - g_FY[f][n]
		new Float:ol = floatmax(1.0, floatsqroot(ox * ox + oy * oy))
		g_CYieldTo[id][0] = me[0] + (away[0] + ox / ol) * 80.0
		g_CYieldTo[id][1] = me[1] + (away[1] + oy / ol) * 80.0
		g_CYieldTo[id][2] = me[2]
		// (a moment stepping back, then 1.5 s at most waiting)
		g_CYield[id] = now + random_float(0.4, 0.7) + 1.5
		vec_copy(g_CYieldTo[id], g_CTo[id])
		g_CDuck[id] = g_CJump[id] = false
		return
	}
	// the farthest of the next few points it gets straight to
	new pts[6], np
	at = n
	dir = -1
	g_CJump[id] = false
	while (np < (g_CDuck[id] ? 4 : 6))
	{
		new m = field_next(f, at, dir, g_CBack[id])
		if (m < 0)
			break
		// (a jump across next: at its takeoff now - the run and the jump; else as far as the takeoff)
		if (g_NextJ >= 0)
		{
			if (!np)
			{
				new e = g_NextJ, fr0 = g_FJFrom[f][e], to0 = g_FJTo[f][e]
				g_CGap[id] = e
				g_CGapF[id] = f
				g_CGapAt[id] = now
				g_CGapBack[id] = false
				g_CGapSpd[id] = g_FJSpd[f][e]
				g_CGapFrom[id][0] = g_FX[f][fr0]; g_CGapFrom[id][1] = g_FY[f][fr0]; g_CGapFrom[id][2] = g_FZ[f][fr0]
				g_CGapTo[id][0] = g_FX[f][to0]; g_CGapTo[id][1] = g_FY[f][to0]; g_CGapTo[id][2] = g_FZ[f][to0]
				vec_copy(g_CGapTo[id], g_CTo[id])
				g_CDuck[id] = false
				g_CJump[id] = false
				g_CUntil[id] = now + 1.0
				dbg("%d: jumps across %.0f at %.0f %.0f %.0f", id, float(g_FJLen[f][e]) * STEP, g_CGapFrom[id][0], g_CGapFrom[id][1], g_CGapFrom[id][2])
				return
			}
			break
		}
		if (np < 2 && (g_FCan[f][at] & (16 << dir)))
			g_CJump[id] = true
		pts[np++] = m
		at = m
	}
	if (!np)
	{
		g_COn[id] = false
		return
	}
	new Float:from[3]
	from[0] = me[0]; from[1] = me[1]; from[2] = z + 19.0
	new pick = 0
	for (new i = np - 1; i > 0; i--)
	{
		p[0] = g_FX[f][pts[i]]; p[1] = g_FY[f][pts[i]]; p[2] = floatmax(from[2], g_FZ[f][pts[i]] + 19.0)
		if (crawls(from, p))
		{
			pick = i
			break
		}
	}
	g_CTo[id][0] = g_FX[f][pts[pick]]
	g_CTo[id][1] = g_FY[f][pts[pick]]
	g_CTo[id][2] = g_FZ[f][pts[pick]]
}

// Another zombie right ahead on the same way, or beside it (the lower number first): who (0 none)
crawl_behind(id, f, dist, const Float:me[3])
{
	new Float:p[3]
	for (new o = 1; o <= MaxClients; o++)
	{
		if (o == id || !is_user_alive(o) || get_user_team(o) != USER_ZOMBIE)
			continue
		pev(o, pev_origin, p)
		if (get_distance_f(me, p) < 56.0)
		{
			new n = field_at(f, p[0], p[1], feet_of(o))
			if (n >= 0 && g_FDist[f][n] >= 0 && (g_FDist[f][n] < dist || (g_FDist[f][n] == dist && o < id)))
				return o
		}
	}
	return 0
}

// The zombie's keys while it's walked in
crawl_cmd(id, uc, buttons)
{
	if (g_CGap[id] >= 0)
	{
		gap_cmd(id, uc, buttons)
		return
	}
	new Float:me[3], Float:va[3]
	pev(id, pev_origin, me)
	get_uc(uc, UC_ViewAngles, va)
	new Float:dx = g_CTo[id][0] - me[0], Float:dy = g_CTo[id][1] - me[1]
	new Float:speed = g_CWait[id] ? 0.0 : 400.0
	new Float:yaw = floatatan2(dy, dx, degrees)
	// (it looks where it goes)
	va[1] = yaw
	if (va[0] > 60.0 || va[0] < -60.0)
		va[0] = 0.0
	set_uc(uc, UC_ViewAngles, va)
	set_uc(uc, UC_ForwardMove, speed)
	set_uc(uc, UC_UpMove, 0.0)
	buttons &= ~(IN_JUMP | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_RUN | IN_FORWARD)
	if (speed > 0.0)
		buttons |= IN_FORWARD
	// pressing on and not moving (a block's corner, a chamfer, the edge of a gap): after a moment, a step to
	// the side that's clear for a third of a second - it slid off and went on, where it waited out the
	// "no way on" and backed out before (most of a tunnel's time on aztec's chamfered crates)
	new Float:now = get_gametime(), Float:side = 0.0
	if (speed > 0.0 && floatsqroot(dx * dx + dy * dy) > 8.0 && (pev(id, pev_flags) & FL_ONGROUND))
	{
		new Float:v[3]
		pev(id, pev_velocity, v)
		if (floatsqroot(v[0] * v[0] + v[1] * v[1]) > 40.0)
			g_CSlowAt[id] = 0.0
		else if (g_CSlowAt[id] == 0.0)
			g_CSlowAt[id] = now
		if (now < g_CSideUntil[id])
			side = g_CSide[id]
		else if (g_CSlowAt[id] > 0.0 && now - g_CSlowAt[id] > 0.4)
		{
			g_CSide[id] = crawl_side(id, me, yaw)
			g_CSideUntil[id] = now + 0.35
			g_CSlowAt[id] = now + 0.35
			side = g_CSide[id]
		}
	}
	else
		g_CSlowAt[id] = 0.0
	set_uc(uc, UC_SideMove, side)
	if (side > 0.0)
		buttons |= IN_MOVERIGHT
	else if (side < 0.0)
		buttons |= IN_MOVELEFT
	if (g_CDuck[id])
	{
		// (a step up inside a low way: a jump crouched)
		buttons |= IN_DUCK
		if (g_CJump[id] && (pev(id, pev_flags) & FL_ONGROUND))
			buttons |= IN_JUMP
	}
	else
	{
		buttons &= ~IN_DUCK
		if (g_CJump[id])
			buttons |= (pev(id, pev_flags) & FL_ONGROUND) ? IN_JUMP : IN_DUCK
	}
	set_uc(uc, UC_Buttons, buttons)
}

// A zombie's jump across a gap: back off for a run if it's at the edge too slow, run at it, jump at the edge, duck in the
// air, keys toward the landing all the way (as a player strafes a jump in)
gap_cmd(id, uc, buttons)
{
	new Float:me[3], Float:v[3], Float:va[3]
	pev(id, pev_origin, me)
	pev(id, pev_velocity, v)
	new Float:ux = g_CGapTo[id][0] - g_CGapFrom[id][0], Float:uy = g_CGapTo[id][1] - g_CGapFrom[id][1]
	new Float:l = floatmax(1.0, floatsqroot(ux * ux + uy * uy))
	ux /= l; uy /= l
	new Float:along = (me[0] - g_CGapFrom[id][0]) * ux + (me[1] - g_CGapFrom[id][1]) * uy
	new Float:vs = v[0] * ux + v[1] * uy
	new bool:ground = (pev(id, pev_flags) & FL_ONGROUND) != 0
	new Float:tx = g_CGapTo[id][0] + ux * 24.0, Float:ty = g_CGapTo[id][1] + uy * 24.0
	buttons &= ~(IN_JUMP | IN_BACK | IN_MOVELEFT | IN_MOVERIGHT | IN_RUN | IN_FORWARD | IN_DUCK)
	if (ground)
	{
		if (g_CGapBack[id])
		{
			// (back for a run at it)
			tx = g_CGapFrom[id][0] - ux * 64.0
			ty = g_CGapFrom[id][1] - uy * 64.0
			if (along < -52.0)
				g_CGapBack[id] = false
		}
		else if (along > -26.0)
		{
			if (vs > g_CGapSpd[id] - 50.0)
				buttons |= IN_JUMP
			else
				g_CGapBack[id] = true
		}
	}
	else
		buttons |= IN_DUCK
	// (the run-up at the jump's own speed: a short one onto a crate's top is a slower run)
	new Float:fwd = g_CGapBack[id] ? 400.0 : floatmax(g_CGapSpd[id], 150.0)
	get_uc(uc, UC_ViewAngles, va)
	va[1] = floatatan2(ty - me[1], tx - me[0], degrees)
	if (va[0] > 60.0 || va[0] < -60.0)
		va[0] = 0.0
	set_uc(uc, UC_ViewAngles, va)
	set_uc(uc, UC_ForwardMove, fwd)
	set_uc(uc, UC_SideMove, 0.0)
	set_uc(uc, UC_UpMove, 0.0)
	set_uc(uc, UC_Buttons, buttons | IN_FORWARD)
}

// Which side a wedged zombie steps to (a side move): the one with room, else the other way from last time
Float:crawl_side(id, const Float:me[3], Float:yaw)
{
	new Float:to[3], Float:fl = 0.0, Float:fr = 0.0, hull = (pev(id, pev_flags) & FL_DUCKING) ? HULL_HEAD : HULL_HUMAN
	new Float:r = (yaw - 90.0) * 3.14159265 / 180.0
	for (new s = -1; s <= 1; s += 2)
	{
		to[0] = me[0] + floatcos(r) * 20.0 * s
		to[1] = me[1] + floatsin(r) * 20.0 * s
		to[2] = me[2]
		engfunc(EngFunc_TraceHull, me, to, IGNORE_MONSTERS, hull, id, 0)
		new Float:f
		get_tr2(0, TR_flFraction, f)
		if (s > 0)
			fr = f
		else
			fl = f
	}
	if (floatabs(fr - fl) < 0.1)
		return g_CSide[id] > 0.0 ? -300.0 : 300.0
	return fr > fl ? 300.0 : -300.0
}

// A zombie on its way into a plot: round its walls to the way in, then in
zombie_step(id, Float:now)
{
	g_ZStep[id] = now + 0.6
	new k = g_Act[g_ZSlot[id]]
	if (k < 0)
		return
	new Float:me[3], Float:to[3]
	pev(id, pev_origin, me)
	new Float:r = 24.0
	// (in front of the way in, or through it: straight in)
	new Float:side = floatmax(floatabs(g_ZIn[id][0] - g_ZOut[id][0]), 1.0) > 2.0 ? me[1] - g_ZOut[id][1] : me[0] - g_ZOut[id][0]
	if (in_plot(k, me, 0.0) || (floatabs(side) < 24.0 && get_distance_f(me, g_ZOut[id]) < 100.0) || dist2d(me, g_ZOut[id]) < 40.0)
	{
		vec_copy(g_ZIn[id], to)
		r = 48.0
	}
	else
		way_round(k, me, g_ZOut[id], to)
	server_cmd("ls_mode goal %d go_hold %.0f %.0f %.0f 0 72 %.0f %.0f", id, to[0], to[1], to[2], floatmax(2.0, g_ZUntil[id] - now + 2.0), r)
}

// ===========================================================================

public cmd_info()
{
	static const TASKS[][] = { "-", "fetching", "carrying", "placing", "in the base", "at the wall" }
	static const STYLES[][] = { "worker", "helper", "lazy" }
	if (g_Plan != 2)
	{
		server_print("[botbuild] no base on this map (%s)", g_Plan < 0 ? "no mesh or no place found" : "working it out")
		return PLUGIN_HANDLED
	}
	if (g_Marked)
		server_print("[botbuild] the map's Base spots")
	for (new k = 0; k < g_CandN; k++)
		server_print("[botbuild] base %d%s at %.0f %.0f %.0f: %d areas, %d openings, score %.1f", k,
			act_has(k) ? " (this round)" : "",
			g_Center[k][0], g_Center[k][1], g_Center[k][2], g_RegN[k], g_OpN[k], g_CandScore[k])
	for (g_S = 0; g_S < g_ActN; g_S++)
	{
		new k = g_Act[g_S]
		for (new o = 0; o < g_OpN[k]; o++)
			server_print("  base %d opening %d: %s%s, %.0f wide, %.0f high, %d cells to build, %d at it%s", k, o, g_OpWall[k][o] ? "wall" : "held",
				o == g_DoorOp[g_S] ? " (door)" : g_OpInner[k][o] ? " (inner layer)" : "", g_OpA1[k][o] - g_OpA0[k][o], g_OpTop[k][o], op_need(o),
				g_Workers[g_S][o], g_Sealed[g_S][o] ? ", shut" : "")
	}
	server_print("  blocks this round: %d trips, %d taken, %d put in (%d handed over); lost %d reach, %d way, %d nowhere, %d in the way, %d taken, %d time up",
		g_Stat[ST_TRIP], g_Stat[ST_TAKEN], g_Stat[ST_PLACED], g_Stat[ST_HANDED], g_Stat[ST_REACH], g_Stat[ST_WAY], g_Stat[ST_FULL],
		g_Stat[ST_BLOCKED], g_Stat[ST_STOLEN], g_Stat[ST_LATE])
	new name[32]
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_connected(id) || !is_user_bot(id) || g_Style[id] < 0)
			continue
		get_user_name(id, name, charsmax(name))
		server_print("  %-20s %-7s %-12s base %d%s%s class %d, blocks left %d, put in %d", name, STYLES[g_Style[id]], TASKS[g_Task[id]],
			g_Act[g_BotBase[id]], g_DoorHold[id] ? " (door)" : "", g_Sealer[g_BotBase[id]] == id ? " (sealer)" : "", g_Class[id], g_Quota[id], g_Placed[id])
	}
	return PLUGIN_HANDLED
}

// gm_people's value, -1 without it (for the debug log)
people_get_safe(id, const key[])
{
	return LibraryExists("gm_people", LibType_Library) ? people_get(id, key) : -1
}


// (debug log) an opening's cells as the plan has them - D the door, # up, a digit its height / 16 - and
// what teammates are bringing to it
cells_str(o, out[], len)
{
	new k = g_Act[g_S], n
	for (new c = 0; c < g_Cells[g_S][o] && n < len; c++)
		out[n++] = g_H[g_S][o][c] < 0.0 ? 'D' : g_H[g_S][o][c] >= g_OpTop[k][o] ? '#' : '0' + clamp(floatround(g_H[g_S][o][c] / 16.0, floatround_floor), 0, 9)
	out[n] = 0
}

slot_dump(id, o, const Float:lens[], nl)
{
	new h[48], t[256], m
	cells_str(o, h, charsmax(h))
	for (new q = 0; q < nl; q++)
		m += formatex(t[m], charsmax(t) - m, " %.0f", lens[q])
	m += formatex(t[m], charsmax(t) - m, "; bringing:")
	for (new p = 1; p <= MaxClients; p++)
		if (p != id && g_TOp[p] == o && g_BotBase[p] == g_S && (g_Task[p] == T_FETCH || g_Task[p] == T_CARRY || g_Task[p] == T_PLACE))
			m += formatex(t[m], charsmax(t) - m, " %d(%s %.0f+%.0f to %.0f, %.0f s)", p, g_Task[p] == T_FETCH ? "fetch" : g_Task[p] == T_CARRY ? "carry" : "place",
				g_PlanS[p], g_PlanA[p], g_PlanTop[p], get_gametime() - g_TAt[p])
	dbg("  %s top %.0f, block lengths%s", h, g_OpTop[g_Act[g_S]][o], t)
}

// (debug log) a block just put in: how far over what's under it it stands, or down in it
place_audit(id, b)
{
	if (!get_pcvar_num(g_pDebug))
		return
	new o = g_TOp[id], k = g_Act[g_S]
	if (o < 0 || k < 0)
		return
	new Float:c[3], Float:rest, Float:lo[3], Float:hi[3]
	block_center(b, c)
	pev(g_BEnt[b], pev_absmin, lo)
	pev(g_BEnt[b], pev_absmax, hi)
	new Float:bottom = c[2] - g_BSize[b][2] * 0.5
	// (where it went along the opening and across it, as planned and as the engine has it)
	new al = g_OpAxis[k][o] == 0 ? 0 : 1, Float:a0 = g_OpA0[k][o]
	dbg("%d: puts block %d at opening %d: along %.0f to %.0f (planned %.0f to %.0f), across %.0f, %.0f to %.0f high; the engine's box along %.0f to %.0f, across %.0f to %.0f",
		id, g_BEnt[b], o, c[al] - g_BSize[b][al] * 0.5 - a0, c[al] + g_BSize[b][al] * 0.5 - a0, g_PlanS[id], g_PlanS[id] + g_PlanA[id],
		(c[1 - al] - g_OpLine[k][o]) * g_OpIn[k][o], bottom - g_OpZ[k][o], bottom + g_BSize[b][2] - g_OpZ[k][o], lo[al] - a0, hi[al] - a0,
		(lo[1 - al] - g_OpLine[k][o]) * g_OpIn[k][o], (hi[1 - al] - g_OpLine[k][o]) * g_OpIn[k][o])
	new bool:any = support_under(id, b, c, rest)
	if (!any || bottom - rest > 6.0 || rest - bottom > 6.0 || floatabs(lo[2] - bottom) > 2.0)
	{
		new h[48]
		cells_str(o, h, charsmax(h))
		// (in something: what)
		new what[96]
		if (!any)
		{
			new Float:p[3], Float:q[3], ent = g_BEnt[b]
			vec_copy(c, p)
			p[2] = bottom + 8.0
			vec_copy(p, q)
			q[2] -= 1.0
			set_pev(ent, pev_solid, SOLID_NOT)
			engfunc(EngFunc_TraceLine, p, q, IGNORE_MONSTERS, ent, 0)
			set_pev(ent, pev_solid, SOLID_BSP)
			new hit = get_tr2(0, TR_pHit), Float:hl[3], Float:hh[3], cls[24]
			if (hit > 0)
			{
				pev(hit, pev_classname, cls, charsmax(cls))
				pev(hit, pev_absmin, hl)
				pev(hit, pev_absmax, hh)
				formatex(what, charsmax(what), " - in %s %d (%s, owner %d, its box %.0f %.0f %.0f to %.0f %.0f %.0f)", cls, hit, is_block(hit) ? "a block" : "the map's",
					pev(hit, pev_iuser1), hl[0], hl[1], hl[2] - g_OpZ[k][o], hh[0], hh[1], hh[2] - g_OpZ[k][o])
			}
			else
				formatex(what, charsmax(what), " - in the world (startsolid %d)", get_tr2(0, TR_StartSolid))
		}
		dbg("%d: block %d at opening %d %s: bottom %.0f over the opening's floor, what's under it %.0f; put on %.0f%s; size %.0f %.0f %.0f at %.0f %.0f, the engine's box from %.0f; cells %s%s",
			id, g_BEnt[b], o, !any ? "OVER NOTHING" : bottom - rest > 6.0 ? "FLOATS" : rest - bottom > 6.0 ? "SUNK" : "BOX OFF", bottom - g_OpZ[k][o],
			any ? rest - g_OpZ[k][o] : -999.0, g_PBase[id], g_PFront[id] ? " (in front)" : "", g_BSize[b][0], g_BSize[b][1], g_BSize[b][2], c[0], c[1], lo[2] - g_OpZ[k][o], h, what)
	}
}

// (debug log) where a block was put, to see if anything moves it later
put_at(b)
{
	pev(g_BEnt[b], pev_origin, g_BAt[b])
	g_BMoved[b] = false
}

public task_moved()
{
	if (!get_pcvar_num(g_pDebug))
		return
	new Float:o[3]
	for (new b = 0; b < g_BN; b++)
	{
		if (g_BState[b] != B_PLACED || g_BMoved[b] || !pev_valid(g_BEnt[b]))
			continue
		pev(g_BEnt[b], pev_origin, o)
		if (get_distance_f(o, g_BAt[b]) < 4.0)
			continue
		g_BMoved[b] = true
		dbg("block %d MOVED from %.0f %.0f %.0f to %.0f %.0f %.0f (%s; its owner %d, being moved by %d, last moved by %d, solid %d)", g_BEnt[b], g_BAt[b][0], g_BAt[b][1], g_BAt[b][2],
			o[0], o[1], o[2], bb_game() ? "the fight" : bb_prep() ? "the prep" : g_Building ? "the build" : "between rounds", pev(g_BEnt[b], pev_iuser1), pev(g_BEnt[b], pev_iuser3),
			pev(g_BEnt[b], pev_iuser2), pev(g_BEnt[b], pev_solid))
	}
}

// The builders of each camp teamed up in twos, as people do in Base Builder (its /team): a builder
// who dies hands their blocks to the living teammate - without one, its part of the wall goes with it
// (Base Builder's rule), and a base the camp shared fell apart bot by bot in the fight
team_up(const bots[], nb)
{
	if (g_NoTeam)
		return
	new line[256], n
	for (new sl = 0; sl < g_ActN; sl++)
	{
		new list[32], m
		// (the sealer first: most of the wall is its own - it takes what the others bring)
		if (g_Sealer[sl] && human_bot(g_Sealer[sl]))
			list[m++] = g_Sealer[sl]
		for (new i = 0; i < nb; i++)
			if (g_BotBase[bots[i]] == sl && bots[i] != g_Sealer[sl])
				list[m++] = bots[i]
		// (a teammate in the other camp or gone: not any more)
		for (new i = 0; i < m; i++)
		{
			new id = list[i], mate = g_Mate[id]
			if (mate && (!human_bot(mate) || g_BotBase[mate] != sl))
			{
				bb_bot_team(id, 0)
				g_Mate[id] = 0
				if (mate >= 1 && mate <= 32 && g_Mate[mate] == id)
					g_Mate[mate] = 0
			}
		}
		new last
		for (new i = 0; i < m; i++)
		{
			new id = list[i]
			if (g_Mate[id])
				continue
			if (!last)
			{
				last = id
				continue
			}
			if (bb_bot_team(last, id))
			{
				g_Mate[last] = id
				g_Mate[id] = last
				n += formatex(line[n], charsmax(line) - n, " %d+%d", last, id)
			}
			else
				n += formatex(line[n], charsmax(line) - n, " (%d+%d not: teams %d %d)", last, id, get_user_team(last), get_user_team(id))
			last = 0
		}
	}
	dbg("builders teamed up:%s", n ? line : " none new")
}

// The map has Tactics plans and the bots may use them (maps/<map>.lsp or the app's mode book, bot_ls_plans not 0): a plan for
// the builders could still be on its way
bool:plan_maybe()
{
	new p = get_cvar_pointer("bot_ls_plans")
	if (!p || get_pcvar_num(p) <= 0 || !get_cvar_pointer("ls_plan_route"))
		return false
	// (the person's maps/<map>.lsp, else the app's mode book beside the map: ls_plans.inc)
	new path[128]
	return ls_plans_file(path, charsmax(path))
}

// Where the builders' plan (the map's Tactics, side "builders") puts the base: the last stop of the first
// builder bot's part (false: no plan this round)
bool:plan_base(Float:at[3])
{
	new p = get_cvar_pointer("ls_plan_route")
	if (!p)
		return false
	for (new id = 1; id <= MaxClients; id++)
	{
		if (!is_user_alive(id) || !is_user_bot(id) || get_user_team(id) != 2)
			continue
		// (asked now through the brain's ls_cmd channel: never server_exec, the map change crash)
		if (!ls_brain_now("ls_plan route %d", id))
			continue
		new r[1024], w[16], Float:v[3], at_ = 0, n = 0
		get_pcvar_string(p, r, charsmax(r))
		// "<serial> <group> <in it> <slot>" then "x y z do secs" a stop
		for (new k = 0; k < 4 && at_ >= 0; k++)
			at_ = argparse(r, at_, w, charsmax(w))
		if (at_ < 0 || equal(w, "none") || contain(r, " none") >= 0)
			continue
		while (at_ >= 0)
		{
			new Float:c[3], bool:ok = true
			for (new k = 0; k < 3 && ok; k++)
			{
				at_ = argparse(r, at_, w, charsmax(w))
				ok = at_ >= 0
				c[k] = str_to_float(w)
			}
			if (!ok)
				break
			v = c
			n++
			at_ = argparse(r, at_, w, charsmax(w))
			at_ = at_ >= 0 ? argparse(r, at_, w, charsmax(w)) : -1
		}
		if (n)
		{
			at = v
			return true
		}
	}
	return false
}

