# Zombie Escape bots (1.1.1): getting the humans out

Brain branch `ls-ze2` (worktree ~/regamedll-ze2, off ls24), app branch `ze-escape` (worktree ~/loner-strike-ze2,
off main). Sims on a Linux test machine, servers A and B only (backed up first to ~/sim/ze2/A-pre.tgz, B-pre.tgz with
file lists; tools and results in ~/sim/ze2).

## What changed

Brain (`cs_bot_ls_ze.cpp`, `cs_bot_learn.cpp`, `cs_bot_ls_deathrun.cpp`, `cs_bot_ls_mapio.cpp`, the attack state):
- Nav learning with `bot_ls_nav_drop` set now follows drops that deep in the learner's walk too (before, only the
  jump-down links went deeper; the walk itself still stopped at 200, so nothing below was ever learned), and a
  landing in water counts as no fall at any depth.
- Each new nav in Zombie Escape gets the deathrun course repairs (ledges a jump climbs, walkable seams, gaps a
  running jump clears), floors either side of a door, a wall the map breaks or a toggled wall joined across it
  (ze_blackmesa_cave's wall that a trigger blows open), and drops a crouch-jump climbs linked back up.
- The escape read right: floor the end spares beats the end trigger's own floor (ze_keep_surviving: the trigger
  is in the kill, the room beside it isn't); no "escape" in a void under the kill box (a deeper-learned nav has a
  floor there) or on scraps of floor.
- Presses kept to: a human on its way to a button or trigger no longer flips between the run and the switch each
  think (ze_glacial_facility's humans turned on the spot by its first trigger); a door a trigger at it opens is
  walked into, not held 140-320 units back from (it shut again before they got there).
- Crates the path steps onto aren't shot (any mode: a stack of crates is the way up).
- Zombie Escape humans never stop dead to shoot, and back away from a zombie inside 750 units while firing,
  wherever there's floor behind (`LsMayBackOff(..., true)`: everyone, not only the bots whose nature backs off).
  On the run for the escape (no hold, press or ride) a human in a fight keeps running its path with the zombie
  behind or beside it, shooting as it goes (`LsZeRunWhileFighting`); one in the way close ahead is fought.
- `ze.cfg`: `bot_ls_mapio 2` (teleports in the paths), and in Zombie Escape the teleports-only map I/O keeps
  players out of deadly floors (ze_atix_apocalyptic_dp's fire by the spawn killed about half the humans in the
  first 10 s of every round).
- `bot_ls_ze_safe` (read only): 1 when the end spares floor on the nav, 0 when it kills everywhere the nav goes.
- Tests (server console): `ls_mode ze reach <x y z>` (how much of the nav a human walks to from its spawn and where
  that walk stops, nearest that point first), `hurtat`, `ground` (traces along a line), `fire <name>`,
  `put <x y z>` (every live human there). Each round's reading prints the reach and the walk's stopping points.

gm_ze:
- A map whose end kills everywhere (`bot_ls_ze_safe 0`) rescues the humans within `gm_ze_rescue` units (900) of
  whoever set the end off (the activator, else the last human press or trigger in the 150 s before): they take
  no damage till the round is over, the zombies die, the humans win. ze_glacial_facility_dp and _1_dp fire a
  "copter" at their end that isn't in the map: their kill covers every point of the map (checked with
  `ls_mode ze hurtat`), so before this nobody could ever escape on them, people included.

## Sim numbers (12 bots, ZE, a Linux test machine)

Before (ls24 brain, shipped navs, 15 min a map): 0 human wins in 42 rounds - atix 0/8, keep 0/3, blackmesa 0/6,
HTC_level1 0/5, HTC_level2 0/6, glacial 0/6, glacial_1 0/8.

After (ls-ze2 brain, relearned navs, gm_ze with the rescue; 10-15 min runs):

| Map | Before | After | Notes |
|---|---|---|---|
| ze_glacial_facility_dp | 0/6 | 2/23 (by build: 1/5, 1/7, then 0/11 on the final one) | end pressed in about a third of the rounds now (was never); the rescue does the rest |
| ze_glacial_facility_1_dp | 0/8 | 2/14 (final build) | its end room really is spared: a win there is the map's own |
| ze_keep_surviving_dp_v2 | 0/3 | 0/2 | the escape room is read right now; the way to it isn't on the nav (below) |
| ze_atix_apocalyptic_dp | 0/8 | 0/5 | nobody burns at the spawn now; the heli can't be boarded (below) |
| ze_blackmesa_cave | 0/6 | 0/5 | half the nav walked to (was 170 areas offline); the pool section cuts it (below) |
| ze_HTC_level1 | 0/5 | 0/6 | 68 of 787 areas walked to from the spawn (below) |
| ze_HTC_level2 | 0/6 | 0/3 | the nav stops at x -900; the end is at x 1468 (below) |
| ze_jurassicpark4 (new) | - | 0/4 | 65 of 1575 areas walked to |
| ze_mario_tower_lg (new) | - | 0/6 | the escape is the cloud ride; not read as a ride |
| ze_nuke_v1 (new) | - | 0/3 | 650 of 1254 areas walked to |
| ze_moon_palace_b3 (new) | - | 0/6 | 247 of 2228 areas walked to |
| ze_safe_base4 (new) | - | 0/4 | 400 of 1036 areas walked to |

Before these changes the humans never pressed glacial's end; now a bot presses it in about half the rounds
(42-191 s in), and how many make it is mostly how many the zombies catch on the way (the human bots used to stop
to fight; now they run on with a zombie behind them, which got them about twice as far by 50 s).

## What each map still runs into (traced with `ls_mode ze reach` and the nav tools)

- ze_glacial_facility_dp / _1_dp: playable. Weak spot: the humans still bunch at the doorway triggers (a toggled
  door in a trigger: each walk-in flips it) and at the generator wall (`wall_human_g`, opened by shooting
  `multi_amelmap_ns`'s breakable); most rounds are lost there to the first two zombies, 30-90 s in.
- ze_keep_surviving_dp_v2: the escape is the room past the water curtains (spared floor, read right now). The way
  there is down to the vents level (z -1950: the button at -1183 1286 opens dr1, dr1_1 and the vents) and into
  the pool whose water teleports you to -2780 1377 -1186. Neither is on any nav: from the spawn side the nav stops
  at the ledge at x -1050 (a solid wall from x -1128 to -1370 below the curtains), and the 800-unit drop to the
  vents level isn't learned. Needs: a hand nav edit (vents level, pool floor) or a map hint - user decision.
- ze_atix_apocalyptic_dp: the route is button (624 -371) -> teleport -> teleport to the rooftop (-891 1341 1799)
  -> the heli call trigger (511..2834, -563..1493, z 837..1353). The relearned nav has the teleport destinations
  (1396 of 1510 areas walked to). The heli is a track train that never stops where people are: it passes the roof
  at 45 u/s between path_tracks heli_move_3 and _4 and is boarded on the move, then a ladder (break_ladder_heli)
  breaks 90 s after the call. The ride code only boards at stops. Needs: boarding a moving ride where it passes
  slowest over a floor - brain work not done in this round.
- ze_blackmesa_cave: the spawn side walks to 931 of 1942 areas. The way on crosses a pool (water 928-1088) on a
  grate floor (func_wall *3 at z 1104, alpha texture) between two bridges (z 1152-1187, x 1250-1400 and 1800-1950):
  the learner only put scraps of nav on the grate, each linked down into the water, and the far bridge isn't linked
  from it. Then a lab with doors and buttons to the heli (stop 0 at 2608 2208), ridden to x 1536, the end trigger at
  x 1276. Needs: a hand nav edit on the grate - user decision (or learner work on alpha-tested brush floors).
- ze_HTC_level1: the way out of the spawn is up a stack of crates (func_breakable *7/*6, 48 and 64 units) onto a
  spiral stair; the generation walks through crates (breakables are walk-through for it) and leaves the stair in
  25-unit fragments with no links between them (it climbs 77 units at one point). Learning crate tops as floors
  (tried: a trace started inside a crate no longer ignores it) lost the stair entirely, so it was reverted.
  Needs: a hand nav edit on the stair - user decision.
- ze_HTC_level2: the nav covers x -3850..-900 only (265 areas); the map goes on to x 2560. The elevator buttons
  at (-1075 -1266) and (-913 -1296) have no target (the lift isn't in the map) and the door by them is one nothing
  opens (`impassable_door1`). How people get down past it couldn't be traced from the entities. Needs a look in
  game - user decision.
- ze_jurassicpark4: the spawn sits in a func_wall box (2176..3840, -3968..-2160, z 30..258, rendermode 4); nav
  inside it doesn't join the rest (65 areas). Needs a look in game.
- ze_mario_tower_lg: the escape is the cloud (track train `nube_escape_final`, called by the button that fires
  `mario_escape_final_001`); its stops aren't within 900 of the end, so it isn't read as the escape ride.
- ze_nuke_v1, ze_moon_palace_b3, ze_safe_base4: the walk from the spawn stops early (650/1254, 247/2228,
  400/1036). moon_palace: the spawn hall's way out is a 64-unit step then a 144-unit sill with a func_wall over it
  (y -1940); safe_base4 stops at (-888 -888) beside unlinked floor at the same height. Not traced further.
- Zombie play: unchanged (the run-while-fighting, kiting and holds are human-only; zombies keep out of deadly
  floors now, like the humans).

## Relearned navs (not uploaded)

On a Linux test machine: `~/sim/ze2/nav3/` (the 7 shipped ZE maps) and `~/sim/ze2/nav4/` (the 5 new ones), each
`.nav` + `.lsv`, learned with the ls-ze2 brain, `bot_ls_nav_course 2`, `bot_ls_nav_drop 450`, `bot_ls_mapio 1`
(script `~/sim/ze2/zelearn.sh`). Copies on the Mac: `~/loner-strike-sim/navpack/ze-relearn-20261201/` (24 files). Worth uploading where they walk further than
the shipped ones: ze_atix_apocalyptic_dp (teleport destinations), ze_blackmesa_cave, ze_glacial_facility_dp and _1_dp,
ze_keep_surviving_dp_v2 (a few more areas); HTC_level1/2 learn the same as shipped. The 5 new maps have no shipped navs.

## Round 2 (user decisions: opt-in rescue, general fixes only)

- The rescue is opt-in per map: `gm_ze_rescue_maps` (ze.cfg lists only ze_glacial_facility_dp, whose end is
  confirmed to kill everywhere). glacial_1 isn't on it: its end room really is spared. Every other map plays by its
  own end; the brain's `bot_ls_ze_safe` is only a reading now, gm_ze doesn't use it.
- Learning: the zelearn script set `bot_ls_mapio 1` only in friends.cfg, which ran after the generation started, so
  the Round 1 navs were learned with teleports-only map I/O (no trains or toggled walls walked through). Fixed
  (the cvars go into the learning mode's cfg too); every map relearned.
- (a) spawns not joined: ze_jurassicpark4's spawn is left down a canyon side too steep to stand on, into water. The
  learner now slides down such slopes to where they level out (floor or water) and links it one way (course
  learning), and a drop into water costs no fall damage in the paths. Walked to from the spawn: 65 -> 129 areas
  (the canyon). Beyond the canyon: a func_wall beam (*16, 2720..3296, z -544..-512) across it, 64 above the floor
  and 32 off it - not passable for a player as far as the traces tell; the rest of the map's nav sits beyond.
  Also: "hops" out from the spawn (a sill, kerb, low wall or a step-wide gap a jump clears, floor under the way);
  ze_nuke_v1 +4, ze_safe_base4 400 -> 435. moon_palace: the spawn hall's only ways on are three stair gaps in a
  barrier at y -1940 whose steps are sheer 64 and 80 units (0 -> 64 -> 144); no player gets up those - something
  else must open the hall (not found from the entities). safe_base4/nuke: their other parts are 1300+ units away,
  walled off at every slice traced; how a player gets on wasn't found. These four need a look in game.
- (b) stairs in scraps: the learner's ground search takes the lowest floor unless the next is half a player
  higher, so under a tread that floats (a spiral stair) it took the floor beneath and never walked onto the stair.
  Now (with `bot_ls_nav_drop` set) the floor within a jump of the node's height comes first. ze_HTC_level1:
  walked to from the spawn 68 -> 228 of 840 areas; the walk now stops at (962 -1262 -267), by a ladder (*32, up to
  a vent behind a breakable grate, *31) and impassable_door1.
- `bot_ls_learn_dbg "x1 y1 x2 y2"`: the learner prints why each step out of a node in that box failed (how (b) was
  found).
- Not done yet: (c) the grate floor in blackmesa, (d) keep's teleporting pool and vents, (e) boarding atix's moving
  heli, (f) mario's cloud ride, (g) HTC_level2.

Walked to from the human spawn with the relearned navs (areas, Round 1 -> Round 2): HTC_level1 68 -> 228,
jurassicpark4 65 -> 129, safe_base4 400 -> 435, nuke 650 -> 653, blackmesa 931 -> 943; unchanged: HTC_level2 246,
moon_palace 247, keep 1622, atix 1396, mario 1045, glacial 852 of 855, glacial_1 964 of 991. No new sims for wins
this round (the maps that changed are still cut off before their ends).

Relearned navs, Round 2: `~/loner-strike-sim/navpack/ze-relearn-20261201b/` (all 12; bench `~/sim/ze2/nav6`).

## Round 3: (c)-(g) and the "how do players get through" questions

New tools (brain): `bot_ls_fire_log 1` (every name the map fires, by what, when), `ls_mode ze flood <x y z> [max]`
(where a player's body gets from the spawns: player hull, steps, crouch-jumps to 56, drops to 250 and into water at
any depth, crouching, ladders, teleports, every door/breakable/toggled wall counted open; and which of it has no
nav), `ls_mode ze groundh` (the ground under a player's hull: player clips count).

- (c) and the general fix behind it: the nav learner (ZE learning, `bot_ls_nav_drop` set) now seeds where that body
  flood reaches and its own walk didn't, linked from the spot it was reached from (both ways when the way back is a
  move too). Walked to from the human spawn, Round 2 -> Round 3: blackmesa 943 -> 1902 of 1934 (the grate and the
  pool section are on the nav now), jurassicpark4 129 -> 1292 of 1673, safe_base4 435 -> 942 of 1604, nuke 653 ->
  673. Sims on the new navs (12 bots): blackmesa 0/7 then 0/6 (the humans now press its doors and lab doors and get
  to about (-100 1000 964), most caught ~90 s in), jurassicpark4 0/6 (they get to about (2320 150 -988)).
- (d) keep_surviving: the body flood from the spawn stays on the spawn level (box z -1132..-1076, x >= -1100): the
  vents level (z -1950), the teleporting pool (z -1600) and the escape room (z -1320) are not reachable by walking,
  jumping or a drop a player survives from anywhere on it, every door and breakable counted open. Nothing fires on
  its own in the first 90 s (fire log).
- (g) HTC_level2: the body flood stops where the nav does (x -900, the elevator shaft). The shaft's lift isn't in
  the map; its call buttons (-1075 -1266 -527) and (-913 -1296 -863) have no target; the door at the shaft's top
  floor is `impassable_door1`, which nothing opens. Nothing fires on its own.
- moon_palace: the body flood stays in the spawn hall too (box x -1519..-535, y -3804..-2052): the barrier's three
  stair gaps are sheer 64 and 80-unit steps, beyond a crouch-jump (56); no clip ramp over them (hull trace); nothing
  fires in the first 90 s (no timed opening: the hall's only chain, `seqstart`, is set off by a trigger *past* the
  barrier).
- safe_base4: the body gets further than the old nav (to y 1775, z -268; the relearned nav follows it: 942 areas)
  but not to the end region (y 3138); nuke_v1: the body stops at y 1600 like the nav (the end at y 3488 is past the
  escape train, `train_nuke`, button *39). jurassicpark4's canyon beam: the body gets past it (the whole map is
  reached) - it was the learner, fixed by the body seeds.
- (e) atix's moving heli, (f) mario's cloud ride (and nuke's train as the way to the end): not done yet.
- Merged ls24 (Jailbreak door/ladder/vent changes) into ls-ze2: builds, glacial on it 1 win in 4 rounds (nav6),
  door holds and presses behave as before.

Relearned navs, Round 3: `~/loner-strike-sim/navpack/ze-relearn-20261202/` - 10 maps relearned with the body seeds
(the two glacial files are the 20261201b ones, unchanged).

## Round 4: rides (e, f), boosts, the jump executor

- ZP 5.0's human class (ze.plugins.ini loads only zp50_class_human_classic): gravity 1.0, no jump bonus - ZE humans
  jump like anyone.
- Boosts: `ls_mode ze floodboost` (the body flood allowed onto a crouched teammate, +92, or a standing one, +128).
  moon_palace: with boosts a body reaches the whole map and the escape (36 units off); without, never out of the
  spawn hall - moon_palace is a boost map. safe_base4: boosts take a body on to y 4000 (the end region's edge,
  1727 from its middle; the rest is the "last train"). keep_surviving and HTC_level2: boosts don't help.
  Feasibility of a boost skill: the learner can mark boost links from the boosted flood (cells reached only by a
  boost), and two bots work it through the bot API - one goes to the ledge foot and crouches, the next walks on
  (a jump onto 36 units) and crouch-jumps up; the base follows by the same link with the next one, the last one
  stays or goes round. Moderate work; it unlocks moon_palace (and helps safe_base4). Not built yet.
- (e) moving rides: every stop gets its boarding spots (not only the ones it rests at); a bot waiting for a ride
  gets on as it passes within reach (slow, its floor a jump up or a drop down) and doesn't count it missed while
  it's still in reach. atix's heli: the brain reads only its roof as a floor (+105) and no nav is within a jump of
  it anywhere along its path (its cabin isn't a floor a player stands in by the traces), so it still can't be
  boarded - needs a look at how players get into it.
- (f) ride escapes: when the escape's floor isn't walked to from the spawn, the ride with a stop near the escape,
  the end's switch, or a teleport into the escape is the escape (nuke's train and mario's cloud are read as such
  now; blackmesa's heli was already), got off once it stands still at the far end, and what sets it going (mario's
  cloud button, nuke's train button) is pressed by the nearest human while it stands elsewhere.
- The body flood also jumps gaps on the run (2-8 steps, a little up at most): mario_tower is a platformer - with it
  the body reaches the base and the cloud's button; the relearn seeds there (walked to from the spawn: 1045 ->
  1471 of 1549 areas; the cloud button's spot within 33 units). The deathrun runner's timed gap jumps now run for
  Zombie Escape humans on the repaired nav too (course tables sized, bounds-checked, only on the nav they were
  built for).
- Sims (12 bots, 15 min, latest build): mario 0/5 (one round ran the clock out with humans alive: they survive
  longer, but no human got down to the cloud's button in time), blackmesa 0/8 (humans head for the heli, die on
  the way), nuke 0/4 (they head for the train's stop; "it isn't coming" - the train's button wasn't pressed),
  glacial 0/6 on this build (earlier builds 2/23).
- Weakest link now on every map whose way is learned: the humans die on the way (zombies catch them 30-150 s in).

Relearned navs, Round 4: `~/loner-strike-sim/navpack/ze-relearn-20261202b/` (8 maps, with the gap-jump flood).

## Round 5: survival, balance, nuke, keep/HTC2 opened

- Balance against Zombie:Reloaded norms (mother zombie ratio 1 per 5-7 players, mother 5000 HP plus gain on
  infections, class knockback ~6 with weapon multipliers): ours is 1 per 8 (gm_ze_first_per), 5000 HP (first ones
  x2), ZP's damage x weapon-power knockback x gm_ze_knockback 2.5 (an M4 hit pushes ~400 u/s), zombies at 0.74 of a
  human's speed, 20 s head start, unlimited ammo, a vest. Not short of real ZE. Tested: knockback 6 vs 2.5 on
  blackmesa (5 rounds each): same result, the same deaths. Config isn't the gap.
- How humans die (12 bots, blackmesa and glacial): 80-90% while shooting, at ~80 u/s (nearly standing), half with
  no other human within 400, 2-4 zombies within 400 (the infected rise where they fall, in the middle of the pack).
- Pack cohesion: a human far ahead of the middle of the pack (700 toward the escape), no zombie near, waits a few
  seconds at a time. No measurable change yet (glacial 0/7, blackmesa 0/7; 46-54% still caught alone).
- Body flood drops raised to 450 (a fall a player lives through): ze_keep_surviving's way down to the vents level
  is a 440 drop, ze_HTC_level2's way on past the empty lift shaft too. Relearned: keep 1866 of 1868 areas walked to,
  the escape reached on the nav; HTC_level2 651 of 772, the escape reached. Sims: keep 0/2 (long rounds, the vents
  button pressed in both, at 174 and 193 s), HTC_level2 0/7, mario 0/2, blackmesa 0/6.
- nuke_v1: the train's button and start (2736 3488 -344) are on a side of the map no body gets to from the spawns
  (`ls_mode ze gap`: the two sides only come close across walls); not solved - its way on is still unknown.
- `ls_mode ze gap <x y z>`: floods from the spawns and from a point, where they come closest.
- Boost skill: not built yet.

Relearned navs, Round 5: `~/loner-strike-sim/navpack/ze-relearn-20261202c/` (9 maps; keep and HTC_level2 are the
ones that changed the most).

## Round 6: humans keep moving

- What the deaths showed (a, b): humans were caught standing (moved under 100 units in their last 5 s in about
  half the cases, ~70 u/s), shooting, often alone, and some running off to "reload-hide" (the Hide state) or
  stepping aside ("spacing out"). Not stuck on geometry, not waiting at holds or for rides (under 10% had a hold or
  ride in their last 8 s). The cause: the run goal is refreshed only between fights, so 1.5 s into a fight it
  lapsed and the human stood and traded.
- Now (ls-ze2 `f5bad66`, `34dc92e`): a human keeps the run it was on through a fight; it stands and fights only with
  two or more others within reach (a crowd) when the zombie is in the way, or at a hold with others; otherwise it
  keeps moving and shoots as it goes - on along its way with the zombie behind or beside it, back toward the others
  with one in the way or after someone turned near it. It reloads on the move (no hiding) and doesn't step out of
  the pack.
- Also seen: humans land few hits (about 1.2 a second of fighting per human on glacial), so knockback rarely shows
  (zombies over 300 u/s in under 1% of samples); not worked on yet.
- Sims (12 bots, 15 min, navs 20261202c): glacial_facility_dp 2/3, glacial_facility_1_dp 1/4 (a real escape, no
  rescue), keep_surviving 0/4 (the vents button pressed 3 times, the end set off once, nobody in the escape room
  when it went), blackmesa 0/6.

## Round 7: hits

- ZE humans' shooting traced (bot_ls_trace `zpdbg h`, as the Zombie Plague holdouts'): with a zombie in view within
  500 they were engaged 98% of the time but had the trigger down only 35-48%. Why not: reloading (the biggest
  share, the "no fire" code 6), then the fire-rate gate and aim off the body. Hit rate 14-17% whatever the speed
  (standing 17%, walking 17%, running 15%): moving isn't what costs hits. Fights are at 400-800 units; the aim was
  2-4 degrees off the zombie's middle, bullets high (recoil climbing: ZP humans hold the trigger to 1100 units).
- ZE humans now fire bursts past 350 units (ls-ze2 `bd18c73`): hits 16% -> 26% on glacial, 14% -> 20% on blackmesa.
- Unlimited clip (`zp_human_unlimited_ammo 2`, a config choice) tested: reloads gone, glacial 1/4, blackmesa 0/5 -
  no better than the reloads; not changed.
- Sims (v44, 15 min): glacial_facility_dp 2/4, glacial_facility_1_dp 2/6, keep_surviving 0/4 (the vents opened 2
  times; the end went off twice but no human was in the escape room - once with the last human across the map: a
  zombie walked into the end trigger), blackmesa 0/6.
- Wins so far on glacial_dp across this round's builds: 2/3, 1/3, 2/4; glacial_1: 1/4, 2/6.

## Round 8: keep_surviving, blackmesa's route

- keep_surviving (v44, no new change): 3 human wins in 8 rounds over three runs (2/3, 0/3, 1/2). The humans take
  the map's long loop (south, east, up, round to the north side, down past the water) in about 150 s and get into
  the escape room. Was 0 in every run before.
- blackmesa: the shortest walk from the spawn to the heli's stop is 22,400 units (`ls_mode ze route`): west down,
  south to y -3550, east along the labs, north to the pad. The humans' best this round was about (-130 1000 964),
  a third of the way, with the doors there opened (~35 s); they're caught on the way (0/5). Nothing blocks the
  route on the nav (1910 of 1942 areas walked to) - it's distance and survival.
- Boost skill: not started.

## Round 9: boosts

- Learning with `bot_ls_nav_boost 1` adds the floors a player's body reaches off a teammate's head (crouched +92,
  standing +128). In play a nav link up more than a crouch-jump is a boost link (counted on load): dear in the
  paths, no way for zombies or a lone human. At its foot the first human crouches as the base; the next walks on,
  jumps onto its head and crouch-jumps up; the base stays (ls-ze2 `c8fdaec`).
- moon_palace: 232 boost links; walked to from the spawn 247 -> 1510 of 2179 areas. safe_base4: 164 boost links,
  1891 of 1999, the escape reached. Sims (15 min): boosts done in play (moon 10 climbs up, safe 4), humans across
  moon's barrier (2909 samples past it, as far as y 1728); wins moon 0/2, safe 0/5 - the rest of each route
  (moon's escape train, safe's last train) not worked on yet.
- Navs: `~/loner-strike-sim/navpack/ze-relearn-20261202d/` (moon_palace, safe_base4), copied into raw/ (the old ones
  in raw.before-ze-20261202d), package.py dry run fine (134 maps). These navs carry boost links: with a brain
  without the boost skill, bots path up ledges they can't climb - ship them with the ls-ze2 brain, not before.

## Round 10: long runs (blackmesa), moon and safe

Brain ls-ze2 `db28a4f`, `7a1785c` (sims on v58/v59, 12 bots, 15 min a run):

- Barricades: a breakable across the way (wall-like, not a slab or glass floor, not trigger-only) is shot by every
  human with it in sight, every frame. Before, nobody ever "saw" one (the visibility test stopped on the brush's own
  face), so it waited for the stock stuck handler. blackmesa's 1000-health boards: 10-20 s -> about 4. Trigger-only
  breakables are no longer switches to shoot (blackmesa's humans stood at its blast wall).
- Covering (leapfrog): with a zombie coming up behind in sight and another human by it, a human at the back holds
  3-5 s, then runs on and the next at the back covers (`bot_ls_ze_cover`, default 1). `ls_mode ze pack` shows each
  player's walk left to the goal. A/B on glacial_dp: on 2/7, off 2/6 - no clear gain or loss.
- The walk to a far escape ride (blackmesa's heli) is now a run: kept to in fights, the pack waits and covers on the
  way, and the walk gives up after 300 s, not 90. Humans caught alone on blackmesa: 50-64% -> 28-44%.
- A climb a human gave up on twice (mid-fight too) takes that link and the rest onto the same ledge out of every
  path for two minutes.
- Boosts: one climber at a time, the rest a step back; one base shared along a ledge; a ledge on a raised block in a
  big floor area gets its foot outside the block.
- Results:
  - blackmesa 0 (8 rounds a run, several runs). The pack is now at the balcony in 40-50 s (was 80+), but it stops
    there: the nav has bogus links up the 350-unit wall under the balcony, and once they're out of the paths there's
    no walkable way up from that side. The ladder at (-660 -670) is in a pit reached only from above. Best progress
    is about 6,250 of the 17,500-unit route. The next step is the nav (where the map's real way up is), not survival.
  - keep_surviving 3/3 (was 3/8). glacial_dp 2/7 and 2/6. glacial_1 2/5 (was 1/4, 2/6). No regressions.
  - moon 0 (time runs out, 167 boosts climbed in a run). The humans stop at (1100 1700 0): what's walked to ends
    there (1510 of 2179 areas), a ledge 134 up (past a standing boost). The escape button and train lie beyond, so
    the train isn't the blocker yet.
  - safe 0: the boosts on its route still fail (400 tries, 1 climb), humans caught at (-500 -1100) and (1200 -300).
    Its last "train" is a gate that drops 64 units 20 s after the call button, and the end's hurt comes at 25 s.
- No new navs this round. Servers A and B restored (0 extra files).

## Round 11: the ways on, read from the map

Brain ls-ze2 `b1fdf23` (sims on v64-v66, 15 min a run):

- blackmesa: the BSP has no lift, push or teleport near the balcony. The map's way up is the stairs at x -2000
  (y -300 to -550), then the walkway at y -1150 (z 1120-1152) and a short stair onto the balcony's south end. The nav
  already had all of it. But it also had about two dozen links straight up the 350-unit wall under the balcony
  (290 such links on the map), and the paths took those. The ladder at (-660 -670) only serves the channel below.
  The blast wall `wbw` (trigger-only) goes off from a trigger on the balcony. General fixes: links up more than a
  boost, where a player's hull still has more than 132 to climb, are cut at load. Links through a trigger-only
  breakable or func_wall_toggle count as no way while it stands. Result: the humans take the stairs and the
  balcony, then go south and east. Best progress went from about 6,250 to 14,200 of the 17,500-unit route.
  Next blocker: the 8x8 ladder at (3126 -1066), z 720-1188; a human sat on it, at its foot and halfway up.
- moon_palace: the 134-unit ledge isn't the way. A standing base plus a crouch-jump gives about 130 (72 + 58), so
  +128 is right. The way on is the portal at (-1024 3264), a trigger_teleport 84 units above the floor (you jump
  into it). It lands at (2688 -2688), the far side, and the walk goes north from there to the escape. Map I/O read
  the portal as a trap, because the far side's stair of 30-unit steps wasn't linked. General fixes: hops are now
  looked for from teleport landings too, with a player's hull setting the floor heights, and teleports are worked
  out again after. Result: 2173 of 2179 areas walked to; in a sim the humans teleport, reach the escape and press
  `finalseq` (356 s, 364 s). They still lose: `corruption` is a 99999-damage box over the whole map. It goes off
  37 s after the press, when the escape train is only about 900 units along its 1,472-unit run, still inside the
  box. So, like glacial_dp, the end kills everyone. That makes it a candidate for `gm_ze_rescue_maps` (a decision
  for the user).
- safe_base4: the boosts were failing in the climb itself. The base crouched the whole way to the foot, crawling
  at about 40 u/s, and the blocks are 128 up, which needs the base standing. Fix: the base runs upright and crouches
  at the foot. For a ledge above 94 it stands up under the climber once the climber is on, and the climber waits
  for that before jumping. Climbs went from 1 in 400 tries to 13 in 196. The humans now die further on, around
  (-690 -110). 0 wins.
- No hand edits needed. No new navs (a blackmesa relearn came out the same as the shipped one). Servers restored.

## Round 12: moon's end, blackmesa's ladder and heli, safe

- moon_palace's end can be survived without a rescue. Only `finalseq` (the one button) starts the end; nothing the
  humans do speeds the train or delays the zone. Its timings: `tr_escape` starts at 22.5 s and `corruption` comes
  on at 37 s (a second key, "corruption " with a trailing space, matches no entity). But the `corruption` brush has
  a hole along the train's run from about y 2700 on (`ls_mode ze hurtat`: in its brush at y 2200 and 2600, not at
  2900-3600, z -250/-200). At 37 s the train spans y 2848-3360, inside the hole. A team on the train lives, so
  moon does not need `gm_ze_rescue_maps`. The bots' read of the escape is a 3-area patch on the pit floor
  (z -400, where `*91` kills); their real escape is the ride (read as one), and they have to be on the train before
  22.5 s. In the v66 sim only a lone human was left when it pressed.
- blackmesa's ladder at (3126 -1066) is a free-standing 8x8 post in a pool shaft. The nav's ladder facing was
  decided by the brush's shape, so a square one always got east or west; the bots climbed its east face, and at the
  top their hull caught the lip of the floor to the north. Square ladders are now faced by looking all four ways:
  away from a wall, else the face with a clear climb and floor beyond the top (ls-ze2 `26b2e9f`, game_shared
  nav_area.cpp, all modes). Sim: a human climbed it and reached the heli pad (progress 17,563 of 17,563 at 390 s)
  and stayed there till time ran out. Next: the heli. "ride: it's here, on" then "can't get on" at (2644 2122);
  the heli's button `mhe` (2806 2022) was never pressed. 0 wins.
- safe_base4: humans now stall at (-1000..-750, -250..-150), off the nav, west of a dead-end strip (area 3720), and
  are caught there. The in-game shortest route spawn -> end is 50,000 units (east, north, west), and doesn't pass
  there. Not resolved yet. Boosts: 30 tries, 0 up this run (13 last run).

## Round 13: rides with a call button, safe's pocket, a keep regression to settle

Brain ls-ze2 `981982b`, `883c65c`:

- blackmesa heli: its cabin is 38 units high, so the bots couldn't board it standing ("can't get on"). Boarding a
  ride with no room to stand is now done crouched, and the bot stays crouched on board. The heli's button `mhe`
  calls it 40 s later (read from its multi_manager). The ride's button was never pressed because a switch given up
  on for now read as already pressed; it is now judged by the button's state. New rule for any escape ride with a
  call button: press it once most humans are within reach of the ride in its delay, or one has waited 20 s by it, or
  the clock is short. The human nearest the button presses it, stepping off the ride for a moment if it's on it.
  Not yet seen working in a sim: in the last run no human got to the pad.
- moon: the escape it read was the train's pit (z -400), which another hurt (`*91`) kills. Spared floor now leaves
  out areas inside a hurt that already kills, and a ride the end's own switch sets going is the escape, boarded where
  it stands. So moon's escape is now the train at its first stop. The press can be the end switch itself. In play,
  the `finalseq` button is on the button side of `doorescape`, a door that opens 15 s after the press; the train is
  past it, and the run from the button to the train takes about 3.5 s of the 7.5 s left. In the v72 sim the humans
  that teleported across kept stopping for "waiting for the others" (most were still at the spawn hall's boosts),
  then gave up on the ride after 300 s. No press. Next: the pack wait shouldn't hold for humans left behind a
  teleport, and enough of them have to get through the spawn hall.
- safe_base4: the boost "regression" was fewer tries (30), not fewer climbs. A later run made 13 climbs in 168
  tries. The off-nav pocket was mine: making walls only the map opens impassable (round 11) cut safe's only ways
  on, so the paths went to a dead end. They are now 6000 dearer, not shut. The humans now get to (1150 -300). The
  wall `breakable` (1904 -312) is broken by trigger `*30` (1272 -168), which hangs at z 208-400 over a z 0 floor;
  the floor beside it at z 151-208 is reached by boosts. Next blocker.
- Possible regression on keep_surviving: 2 wins in 12 rounds on v73-v75, against 5 of 7 on v58 in the same weeks.
  A/B in one window: v58 2/4, v61 1/3, v68 0/3, v75 1/3. Too few rounds to pin down. Suspects: v61 (hops from
  teleport landings and map I/O worked out again; keep has a teleport) and v62 (14 links cut on keep, all up out of
  a pit at z -1864 near (-300 2650)). Settle this before the next ride work.
- Servers restored. No new navs.

## Round 14: keep settled, heli boarded, pack wait

- keep_surviving: no regression. In 45-minute runs side by side, v58 won 1/10 and v75 2/10. The earlier 5/7 was
  luck; keep wins about 10-20% of rounds with 12 bots. Regression set per change from now on: glacial_dp,
  glacial_1, keep.
  - v76: glacial_dp 2/7, glacial_1 0/5, keep 0/2.
  - v78: glacial_dp 0/10, glacial_1 2/8, keep 0/4.
  These maps swing a lot between runs (glacial_dp has ranged 0/10 to 2/4 on the same builds), so a run or two
  doesn't tell a change apart.
- blackmesa heli (ls-ze2 `b172690`). With humans put on its pad: `mhe` is pressed by the starter rule (15 s in),
  the bots now board, and they ride in the cabin. Two causes found:
  - The crouch test used the roof as the floor, so the bots never crouched. It now uses the floor got onto from
    where the bot stands (the cabin floor).
  - The cabin has a door lip about 53 units up. A bot held at a ride's side now crouch-jumps over it.
  In full runs no human has reached the pad since (best 10,900 of 17,500); v68 and v69 had one there each.
- moon: the pack wait now uses walk distance to the goal and leaves out humans more than 3000 behind, or with no
  walk there at all (behind the portal). It never waits with under 150 s left. In the v76 sim the humans across the
  portal stalled at (2500 0), the stair of 30-unit steps (hop links, needs jumps), and at (2500 -1500). They gave up
  on the train after 300 s. Next: the jump-up stair, and the spawn hall's boosts (45 tries vs 9 up in this run).
- safe: a walk trigger is now walked into from a spot where a standing body reaches it. Its humans got up to
  (1800 -300, z 250), by the trigger-broken wall at (1904 -312). Not confirmed that the wall went.

## Round 15: moon's stairs, safe's wall, regression set

Brain ls-ze2 `3ef7479`, `1ceb098`:

- moon's jump-step stair: the stock path-following only jumps at NAV_JUMP areas, and the hops linked after the nav
  is read (the far side's 30-unit steps) were never jumped. ZE humans now jump when the path's next spot (its floor
  found by a player's hull) is a jump-high step within 80 units. v79 sim: samples stuck at the stair 908 -> 201,
  boosts 175 up in 834 tries. The next stall is a raised bowl at (2675 -1200, feet ~-90) above areas at -256/-288,
  where the way on drops. Not looked into yet.
- Boosts: the climber got onto the base and the base never stood. In this engine a player on its head blocks its
  standing up. Capping boosts at 100 (a crouched base plus a crouch-jump) made both moon and safe worse, so it's
  back to 132 and the base doesn't try to stand any more.
- safe's trigger-broken wall does break. Fire log (bot_ls_fire_log) in the v80 run: `breakable` fired by trigger
  `*30` 4 times, `def0` (the defense walls) twice. The humans still die past it around (1000..1250 -500..-250).
  Boosts there: 0 up in 420 tries that run.
- blackmesa (v81, 30 min, 8 rounds): most infections in the first 6,000 units (spawn to the balcony), only one
  past 8,000. This run's losses were early, not the last third. Not worked on this round.
- Regression set (about 10+ rounds per map, v80):
  - glacial_dp 7/19
  - glacial_1 5/20
  - keep 1/12
  No regression.
- Servers restored. No new navs.

## Round 16: moon's bowl, safe's boosts, baseline on the other maps

- moon's bowl at (2675 -1200): its floor is at -96, its rim 32 up at -64, then the drop to -224/-288. The drop link
  is in the nav; the rim needs a jump. ZE humans now also jump a jump-high lip just ahead on the way to the path's
  next spot (ls-ze2 `d457df9`). Put in the bowl, the humans walked off west and south (another way round), not over
  the rim. Not confirmed in a full run.
- safe's boosts there (0/420): the climb trace shows the climber gets onto the crouched base (z 68) and then can't
  make the ledge. The link is 98 up. A crouched base gives 36, and a crouch-jump about 63 at best, so 99: 1 unit to
  spare, and in practice it misses. A standing base can't be got onto (72 is more than a jump), and a base can't
  stand up under a climber in this engine. So that ledge is a three-player stack or another way up (not found yet).
- Baseline (v82, 30 min each, 12 bots), wins and first blocker:
  - mario_tower_lg 0/5. Escape is a cloud ride (mover 1). Nobody presses what calls the cloud; the riders give
    up waiting ("ride: it isn't coming"). The humans spend most of their time at (-3200 400 1200). Walked to
    1471/1549; the nearest walk stop is 4578 from the escape (ledges at +80 near (-2900 600)).
  - nuke_v1 0/11. Only 673 of 1273 areas walked to. Humans pile up at (2400..3200 0 0); the escape train is out of
    reach (the question already open for the user).
  - jurassicpark4 0/16. No escape read: the end hurt spares nothing and there's no ride. Humans sit at
    (2800 0 -1000); walked 1295/1661, nearest 982 from the end switch.
  - atix_apocalyptic_dp 0/29, rounds about 60 s long. The escape is 1555 from anything walked to (the heli cabin,
    question open). Humans are caught fast around (-1600 -800).
  - HTC_level1 0/17. Only 224 of 839 areas walked to; humans are caught at (400 -2000) and (-800 -2800). The way
    on past the vent/ladder isn't on the nav.
  - HTC_level2 0/11. The escape is reached on the nav (651/772, 0 away). Humans are caught on the way at
    (-1200 -1600 -600) and (-3200 -800), holding at shut ways and shooting things open; a survival/route problem.
- Servers restored. No new navs.

## Round 17: mario, HTC2, jurassic, nuke/atix/HTC1/safe from the BSP

- mario_tower_lg: the climb is broken up by Mario brick blocks (func_breakable, 250 health). Humans put by them
  shoot them open and go on (up a lift at (-1727 3499)). The way to the bottom is the star room at the tower top
  (z 2416-2608 round (0 -1450)). Its trigger_teleports send you to info_targets at (0 -2944 -2672). Map I/O does
  link those (20 of 22 destinations), but the reach count and the escape choice are worked out before it does. The
  end: the button at (-80 -1664 -2396) calls the cloud (nube_escape_final) from (0 848) to that side and back; the
  flag button at (-544 1440) starts the end 9.5 s later; the hurt spares the flag's area. The brain reads it right
  (cloud = escape ride, starter found). In the 20-min run the humans didn't reach the star room: caught on the way
  at (-800 -2400), (-800 -1600), (800 -3200).
- HTC_level2: no presses. Humans mill at (-1100 -1225 -550), at the top of a 2-wide ladder (x -853, z -896 to
  -584) down to a pool; the route goes down it. Put there, they don't take it. Next: going down that ladder, or the
  drop into the pool beside it (no damage into water).
- jurassicpark4: the escape is the heli `rescate_jp`. The button at (-3176 -2976 -860) calls it; it comes down
  slowly at (-2912 -2304 -712), then flies north through the trigger at (368..768 880 -80..160). That fires the end
  5 s later, and the end hurt is holed along the heli's way (not in its brush at y 1400 and 2000, z 48). New rule:
  a ride that passes through the end's own trigger is the escape (ls-ze2 `f8def4e`). jurassic now reads it, with
  its starter. In the run the humans never got near the button: the walk stops at x 2112-2212 (y -2900..-3750),
  areas at the same height not linked.
- nuke_v1 (BSP): the train `train_nuke` is called by the button at (2958 3232 -340) (multi_manager train_escape_2,
  train at 0.5 s). The walk stops at y 800-1200, z 0: areas at the same height, unlinked, with no entity between,
  so the nav is missing walkable floor or a jump. Not a user question.
- safe_base4: the body flood (no boosts) finds a way up to the trigger level without a boost: from the floor up a
  crouch-jump to something at z 47 near (1000 -250), then on up to 208. The nav has no area at 47 there, and its
  links skip it (0 -> 69 is too high to walk). So the 98-unit boost isn't the intended way, and there's no need for
  a three-player stack.
- A pattern across nuke, jurassic, HTC1 and safe: the body flood (a player's hull, steps, crouch-jumps, drops,
  ladders, teleports) gets places the nav doesn't link. Proposed general fix: links made from the body flood's own
  moves between nav areas that aren't linked, worked out once per nav (cached) since a full flood is too slow to run
  at every map start. To decide with the coordinator.
- atix: not looked at yet.
- Web search for a ze_safe_base4 walkthrough found nothing useful.

## Round 18: flood links (nuke, jurassic, safe)

- New offline step for the nav pack build, `ls_mode ze floodlink` (ls-ze2 `7bf9b7f`). It reads the nav afresh from
  its file (bots kicked first), floods a player's body out from the spawns (steps, crouch-jumps, drops, doors
  counted open), and adds a plain nav link wherever the body steps from one area to another the nav doesn't link.
  - It also links across spots the nav has no area at (a crate a crouch-jump up), from the last on-nav spot a few
    steps back.
  - Left out: moves longer than 64 (160 across off-nav spots), climbs over 58 (132 across off-nav), and anything
    through a wall only the map opens.
  - Then it saves the nav. Bench script `~/sim/ze2/zflood.sh`; navs in `~/sim/ze2/navfl2/` (before/after).
  - ZE zombies now also jump the steps on their paths.
  - Nothing copied into raw/ yet.
- Results:
  - safe_base4: 90 links, including the intended way up to the wall trigger (0 -> 69 over the crate -> 98 -> 151 ->
    208). Sim 0/7: humans still caught at (-800 -1200) and (1200 -400).
  - jurassicpark4: 214 links. Sim 0/12: humans fall into a pit at (2800..3000 -600..0, z -1000) on the way to the
    heli's stop and can't get out ("bad-area"). Next: why the path goes into the pit, and the pit's way out.
  - nuke_v1: 27 links; walked to unchanged (673/1273). The body flood itself never gets below z 36 (box
    -1225..3900, -1400..1600, z 36..412). So it isn't missing links: the way down to the train level isn't something
    a body walks. Candidates from the BSP: the touch-break floor plates `*83`/`*84` at z 332 by the ladder `*58`,
    the trigger-only `door_nuke` (button at (-192 -480 44)), and the `doormedio` door (button at (-1036 -106 -212))
    over a lower level at z -226. To work out next.
- Not yet done: HTC_level1, the stock-map check, regression set. The pass is for ZE maps only for now: on other
  modes no code jumps the step links it adds (ZeClimbJump is ZE-only).

## Round 19: jurassic's pit, safe's deaths, nuke's way down

- jurassicpark4: the "pit" is the floor of a pool, only 8 deep (func_water `*28`, z -1024..-1016), under the
  bridges at -740. The nav's pool-floor areas link up 280-445 units to the bridges. My round 13 rule kept those
  climbs as "out of water a player swims up", so they weren't cut, and the planner took the pool as a way through.
  The rule now keeps a climb out of water only when the water comes up near the top (ls-ze2 commit after
  `7bf9b7f`). That cuts 84 such links on jurassic, leaving the pool a dead end. No drop-cost change needed. v86
  sim: humans now spend their time north at (1200 1600..2000 -600) instead of in the pool; some still fall in.
  Nobody reaches the heli's button (-3176 -2976) yet. 0/4.
- safe_base4: the deaths at (-800 -1200) and (1200 -400) are humans standing still, not running and caught. In the
  last 30 s before infection most moved under 150 units at 0-40 u/s, on "dry with one close: the pistol" (clip
  empty), "climbing off a boost", "someone running at it". These are the two boost spots. Even with the flood links
  giving the crate way up at (1000 -250), the humans still queue at the boosts.
- nuke_v1: the lower level isn't the problem; it is reached (a ramp down from z 0 at (-550 -1325)). What isn't
  reached is a 125-area component round the train tunnel (2736 3300 -384), with no walked area within 80 units of
  it. The body flood stops at y 1600. A thin vertical blocker near (645 945) shows in the hull traces (start-solid)
  on a line where the floor is otherwise flat. The vents into the train tunnel are breakables (`*49`..`*57`,
  200 health, 64 tall, a crouch). Still to find: how a player gets past y 1600 at all.

## Round 20: regression with flood links, safe's boosts, nuke's way down, HTC1

- Regression set on flood-linked navs (`~/sim/ze2/navfl3/`) with v87 (step jumps, boost give-up):
  - glacial_dp 4/20 (was 7/19)
  - glacial_1 3/15 (was 5/20)
  - keep 0/11 (was 1/12, 1/10, 2/10)
  - Together 7/46 (15%) against 13/51 (25%) before. Lower, but inside the spread these maps show between runs.
    Not proven either way; worth a second batch before the flood links ship.
- safe_base4: a boost not happening within a few seconds is now given up (climber not on the base in 8 s, no
  base in 6 s, a base with no climber in 10 s), and that ledge leaves that human's paths for 40 s (ls-ze2
  `ce3ba1b`). Sim on the flood-linked nav: 560 give-ups, 11 climbs up out of 805 tries. The humans still
  stand at the same two boost spots and die there. The crate way up at (1000 -250) is linked but not taken, so
  giving up has no walk to fall back on. Next: why the path doesn't use the crate links (likely the step onto the
  47 crate: a chained link 0 -> 69 that the path-following can't do in one go).
- nuke_v1: the way down is the trigger-only breakable `door_nuke` (button `*68` at (-192 -480 44), 2 s): it opens
  onto a shaft down to a pool (func_water `*2`, z -560..-504) that starts the lower world. The nav has no areas in
  the shaft or the pool, so the walk never gets there. New: a gate with a drop beyond it (to water, or a floor
  within 450) is linked down across. It finds nothing on nuke because there's no nav below to land on. The thin
  thing at (645 945) has no entity (world geometry). So the lower world needs nav: a relearn with door_nuke broken
  (the learner can fire the button), not a link rule.
- HTC_level1: flood-link pass added 30 links; walked to unchanged (224/839). The body flood itself only covers 924
  spots from the spawn: the body can't get out either. All five `impassable_door1` doors have glass func_walls in
  them (decoys). The way on looks like the ladder `*32` (696..744 -1182, z -223..-32), which starts 41 above the
  floor, and the breakables near it. To look at next: ladders that start above the floor (a jump to grab).

## Round 21: flood links A/B, safe's crate, nuke relearn

- Regression A/B, brain v87 on both, run side by side and swapped between servers, ~15-19 rounds a map:
  - old navs: glacial_dp 4/17 (A), glacial_1 6/19 (B), together 10/36 (28%)
  - flood-linked navs: glacial_dp 1/17 (B), glacial_1 1/15 (A), together 2/32 (6%)
  The flood links cost wins. They were 260-290 shortcuts inside places the humans already walked to, sending them
  new ways (fewer presses, "can't get to the switch", time in new places).
  - Fix (ls-ze2 `270682b`): the pass now adds only links to places not walked to. Walked to means reached by
    walkable links (up no more than a crouch-jump; boost ledges don't count), ladders, spawns and teleport landings.
    Glacial: 2 links each now (259/284 shortcuts left out), so those navs are nearly the old ones.
  - The zombie step-jump was on in both arms, so it isn't the cause.
- safe_base4: the "crate" is already in the nav as walkable links (3724 z 22 -> 3725 z 69 is a 47 rise, a
  crouch-jump), so the new pass adds nothing there. The step a plain jump (45) can't make is 47, and the
  path-following only did plain jumps. Now a jump onto a step over 40 tucks in the air (a crouch-jump). v91 sim:
  a few humans reach the trigger level (z 225 by (1200 -100)), most still stand at the boosts (13 climbs in 1098
  tries, 177 give-ups). 0/8.
- Nav learning now opens the gates the map opens first (named doors held open, wall-like breakables broken, wall
  toggles off). Nuke relearned with it (`~/sim/ze2/nav13/`): 14 gates opened, 1276 areas. The train's part (125
  areas) is still more than 200 units from anything walked to. So nuke's train side isn't behind a gate the
  learner can open; the joining piece is still to find.

## Round 22: regression with the fixed pass, safe's boosts

- Regression A/B, side by side, 16-20 rounds a glacial map, 8 on keep:
  - new brain v91 + fixed flood pass (glacial: 2 links each; keep: 0, its nav unchanged): glacial_dp 5/19,
    glacial_1 4/20, keep 1/8, together 10/47 (21%)
  - v87 + old navs: glacial_dp 7/16, glacial_1 3/19, keep 1/8, together 11/43 (26%)
  Within the spread; the fixed pass and the brain changes since v87 (crouch-jumps over 40, boost give-up) neither
  clearly help nor hurt these maps.
- safe_base4: a boost cost only 600 more than the walk, and on safe the walk round the crate came out 4 units
  dearer (800 vs 796, centre to centre across a big floor area), so the planner picked the boost. Boosts now cost
  2500 more, and a given-up boost stays out of that human's paths for 90 s (ls-ze2 `af9f9b4`). v92 sim: boost tries
  1098 -> 26. The humans take the crate way up (time at z 50-200 on the platform). For the first time they spend
  time on the far side, past the trigger-broken wall at (1600 -400 200). Still caught on the way, most at
  (800 -400 0). 0/5.
- nuke: what's cut off is all of the north lower world: the south hall at z -384 (x 1075..3350, y 2375..2825) and
  the train tunnel (y 3125..3600), about 600 areas. The tunnel's only neighbours are the vent grates (`*49`..`*57`)
  into a 64-high crouch duct the nav doesn't have; the hall itself isn't reached either. Still to find: the way
  from the lower world by (-400 0 -384) to the hall.
- HTC_level1: the body flood covers only x -1200..-350, y -3425..-2600 round the spawn. Yet humans in sims get to
  (400 -2000 -400), so the flood is stopped by something they get past. Jump-to-grab ladders are already in the
  flood (a ladder counts once a standing body's top reaches its bottom, i.e. up to 72 above the floor), so that
  isn't it. Still to find.

## Round 23: safe past the wall, nuke and HTC1 floods

- safe_base4 at (800 -400): it's the climb, not zombies spawning there. The zombie spawns are at (-1344..-1599,
  -2945..-3586). Humans take 28-75 s from the floor to the trigger platform's top. One spent a minute at
  (1280 -54..-234), under the platform's 150-unit side, before going round by the crate in about 10 s. The
  platform's areas sit inside the big floor area's own footprint, so the climb-cut test measured at a point under
  the platform and kept the links. Fix: the test now takes its foot outside the higher area's nearest side
  (ls-ze2 commit after `af9f9b4`).
- v93 sim: humans spend time much further on, at (0 400 -400) and (800 800 -400), past the defense walls. Still
  caught most at (800 -400), the queue for the crate climb. 0/3 (long rounds).
- nuke: the cut-off northern hall and tunnel aren't joined to the lower world by anything the nav or the flood
  sees. The tunnel's neighbours are only the vent grates; the hall isn't reached. Not found yet.
- HTC_level1: new test `ls_mode ze floodgaps` lists nav links the walk takes and the body flood doesn't. On HTC1
  they're inside the spawn room (floor -880): neighbouring areas at the same height that the flood never gets to.
  The flood covers only 924 spots in 83 areas, and the hull traces show many solid pieces in the spawn room at
  -800. Not found yet what stops the body; the flood itself may be failing where the room's floor is broken up.

## Round 24: the body flood's gaps, safe's climb queue

- The body flood stopped at doorways narrower than its 25-unit grid lines up with. ze_HTC_level1's 48-wide
  rotating door at (-816 -2568) let no grid spot through: the hull at x -800 or -825 touches a side. Now a step
  that fails is tried slid sideways 8 or 12 units (ls-ze2 `31a1c56`). HTC1: 924 -> 1588 body spots, 83 -> 154 nav
  areas; it now gets to (950 -1262), where the walk stops. Off a ladder's top the floor is now looked for 120 down,
  not 60 (`e101b38`); that didn't add anything on HTC1.
- New tests: `ls_mode ze floodgaps [x y z]` (nav links the walk takes and the body doesn't, near a point) and
  `ls_mode ze floodmove` (one step, and what it hits).
- Body spots with the fixed flood, by map:
  - nuke 7434
  - jurassic 29180
  - mario 77307
  - HTC_level2 11105
  - atix 26525
  - blackmesa 30774
  - moon 2755
  Nuke's flood still stops at y 1600: a wall at (-525 1600), solid beyond, so that isn't the way north. Most listed
  gaps are pairs of areas meeting at the same spot (the cell-to-area lookup at area edges), not real walls.
- safe_base4: the "queue" cell (800..1200 -400..0) is the crate climb and the platform's foot. Humans waiting at a
  climb behind another human now turned round and covered for 2.5-4 s. v97 sim: worse - 21 of the infections there
  (12-16 before), more time stood at it, nobody past the wall. Switched off. Still to try: spreading the humans over
  other ways up (there are boost ledges by it, but boosts barely work).

## Round 25: safe's climb speed, nuke's upper level, HTC1

- safe_base4 climb: the trace of one human shows two things.
  - It fell off the crate several times before getting up (z 46/80/36/68/66, about 10 s).
  - Another sat crouched at the crate's foot for 20 s, jumping. The path-following crouches as it nears a crouch
    area, and the area on the crate was one, so the bot was already ducked when it jumped and fell short.
  - Fix: no crouching on the way to a jump up onto a crouch area; stand up before the jump (the duck comes in the
    air) (ls-ze2 commit after `e101b38`).
  - v100 sim: climbs 6-19 s (were 28-75). Humans spend time past the wall at (1600 -400 200) and further on at
    (0 800 -200). Infections at the climb 12 (16-21 before). 0/5.
- nuke: my offline reach checks didn't follow ladders (the nav's ladders are built at load, not stored), so they
  were wrong. In play, what's unreached is a 581-area upper floor at z ~500, above the lower world. From the BSP the
  likely way up is a chain: ladder `*58` (-798 -448, z 2..336), then by the touch-break floor plates `*83`/`*84`
  (z 332..336), then ladder `*76` (-792 624, z 384..496) onto the upper floor. The walk stops at
  (-812 300..562 336) beside areas at z 320 by (-738 375..612): neighbours 16 lower, not linked. To test that step
  next (floodmove).
- HTC_level1: the flood-link pass with the fixed flood added 1 link; walked to unchanged (224/839). Sim on that
  nav: 0/11, same places as before (spawn room, (400 -2000)).

## Round 26: nuke's ladder step, regression, safe's long batch, atix

- nuke: the "16 lower, not linked" spot by the first ladder's top isn't a step. At (-850..-722 450) the z 336 floor
  is a func_wall walkway, and there's a wall (x -786..-754, up past z 450) between it and the z 320 area. Still
  not found how the walkway leads on to the second ladder (`*76`, z 384..496) and the upper floor.
- Offline reach checks: the nav file has no ladders (they're built at load), so from now on reach is checked in
  game (`ls_mode ze reach`, which follows ladders), not with the offline scripts.
- Flood-link rerun with the fixed flood: glacial_dp 1 link, glacial_1 1 link, keep 0.
- Regression (v100 = crouch handling and climb fix, on those navs, vs v87 on the old navs, ~17-24 rounds a glacial
  map, 8-9 on keep):
  - v100: glacial_dp 2/24, glacial_1 3/19, keep 2/9, together 7/52 (13%)
  - v87: glacial_dp 3/18, glacial_1 5/17, keep 0/8, together 8/43 (19%)
  - Both arms are lower than last batch. Over both batches v91/v100 is 17/99 (17%) against v87 19/86 (22%):
    slightly lower, not significant. Worth watching.
- safe_base4 long batch (v100, 45 min): 0/11. 118 humans caught: 67 moving, 51 standing. Most in the climb cell
  (800..1200 -400..0): 35 of the infections. "holding, the way's shut" (187) is the wait at the trigger-broken
  wall before it goes.
- atix (BSP): the escape is ride-then-teleport.
  - Touching the rooftop trigger `*79` calls the heli `heli_y` (60 s later). It flies to (-2805 -571 1051), inside
    the end teleport `*43`.
  - The trigger_once `*44` beside it enables that teleport 4 s later. It sends riders to (-3073 -499 -804), the
    floor the end's hurt spares (the escape the brain reads).
  - The brain doesn't take the heli as the ride. The heli's only floor is its roof (+105), and no stop has areas
    beside it: the rooftops are about 210 below the roof.
  - Ride floors now count with crouch room (38) instead of standing room (`v101`), for cabins; atix's heli still
    shows only the roof. Not solved.

## Round 27: the brain dip, safe's holds; atix parked

- New test cvar `bot_ls_ze_off` switches the newer moves off by bit:
  - 1 zombies' step jumps
  - 2 the tuck on jumps over 40
  - 4 giving up a boost
  - 8 the dear boost (2500, else 600)
  - 16 no crouch before a jump up
  - 32 the deep-water rule
  - 64 humans' step jumps
- Bisect, v102 on the old navs, side by side, ~15-17 rounds a map:
  - all on: glacial_dp 8/16, glacial_1 5/15, together 13/31 (42%)
  - all off (127): glacial_dp 5/17, glacial_1 4/15, together 9/32 (28%)
  The newer moves don't cost wins on the glacial maps; if anything they help. All kept. The earlier dip looks like
  run-to-run spread (this batch's on-arm is the best glacial result yet).
- safe_base4: a hold at a shut way is now one spot for all the humans at that gate (the first one's, reused for
  30 s within 700 units), and while not fighting they watch the way back (ls-ze2 `f8c8259`). Two 40-min batches
  (v103): 0/10 and 0/12. Infections in the climb cell 2.5 a round (3.2 in the last long batch). Share of human time
  past the wall 20% and 9% (11% before). A small gain at most.
- atix_apocalyptic_dp: parked. Its escape needs a special heli boarding rule. The heli (`heli_y`) is a box whose
  only floor is its roof (+105), about 210 above the rooftops it passes, so the ride system finds nowhere to board.
  The way out: ride it to the end teleport `*43`, enabled by `*44` 4 s after arrival.

## Round 28: nuke's upper floor, jurassic's route, HTC2's first win

- New test `ls_mode ze ladders`: each nav ladder's ends, facing and the areas at each end.
- nuke: in game the upper floor at z ~500 is reached. The walkway at x -812 (z 336, a func_wall) ends at ladder
  `*76`, whose bottom (382) is 46 above it. The nav ladder joins walkway area 3076 to upper-floor area 3, and
  `ls_mode ze route` finds the way to (-88 -1188 496) up it. The offline "unreached" was the missing ladders.
  What's really cut off is the northern hall at z -384 and the train tunnel: no route to either. Still to find
  how they're entered (from the upper floor down, likely).
- jurassicpark4: the walk from the spawn to the heli's button is 26,224 units (`ls_mode ze route`): north to the
  NE corner, back south, down. The map's shortcut is the car ride `rampa_0001`: its button `*45` at (3256 3688)
  calls it, and it runs fast (1000-1200) from (3136 3648) round to (0 -1048), near the end. The ride system makes
  no path links of rides that wait for a button ("0 ride links"), so the planner never takes it. General fix to
  do: a ride with a starter button as a path link, with the press on the way.
- HTC_level2: its nav ladder (`-853 -1184`, -888..-578, 2 wide), the way down to the pool, had no area at its top,
  so nobody could take it down: humans milled at its top. BuildLadders found nothing ahead, to the sides or behind.
  Now a top with nothing ahead or to the sides takes the floor behind, else the nearest floor in sight within 110
  across and 70 up or down, and the ladder is faced from it (ls-ze2 `76b8cb1`, game_shared, all modes).
  - HTC2 sims: 1/8, then 0/14. The first human win on HTC_level2 (end button `mmf` pressed, the escape went off).
  - Regression arm: glacial_dp 2/19 on v105. Its one ladder reads the same in v104 and v105 (`ls_mode ze ladders`
    diff), so the change can't touch it; the low count is that map's spread (2/24 to 8/16 on the same brain).
- mario: not looked at this round.

## Round 29: ladder check on stock maps, button-called rides, boosts climbed alone

- Ladder ends v104 vs v105 (`ls_mode ze ladders`). Same on de_nuke, de_aztec (no ladders), cs_militia, cs_office,
  glacial_1 and keep. Changed: one ladder each on de_train, de_inferno, cs_assault and de_vertigo. Each change gives
  the ladder a top area it lacked (vertigo's is now faced the right way). Classic sanity sims, 10 bots, 5 min a map,
  v104 then v105: nobody stuck at those ladders (no bot still over 8 s within 120 units). Ladder use on v105:
  train 8 s, vertigo 9 s (2 trips down), inferno and assault 0. One train bot stood 5 s at the bottom: it was
  hiding (state Hide), not on the ladder.
- Button-called rides on the ZE maps (`ls_ride`):
  - jurassicpark4: car `rampa_0001` (button at 3256 3688) has a ride link (stop 0 to stop 3, toward the end).
    The heli `rescate_jp` is the escape.
  - nuke `train_nuke` (button `train_escape_2`), blackmesa `heli` (`mhe`), mario cloud `nube_escape_final`,
    moon `tr_escape` (`finalseq`), atix `heli_y` (trigger): all escapes. Their far stop has no floor beside it,
    so it can't be a path link. They're handled as escape rides already.
  - keep `elevator` (trigger_once): boarded at its stop.
  - safe, glacial x2, HTC1/2: no movers.
  So jurassic's car is the only non-escape button-called ride. The "0 ride links" in round 28 was wrong: the link
  is there and the planner uses it. Pressing the button on the way was already in the ride code (P_PRESS).
- Ride time: a link's time now adds up each leg at the speed its path_track/path_corner sets. The car runs at
  1000-1200, not the train's 200: link cost 4317, bot route to the heli's board 35,621 down to 26,689.
- Boosts climbed alone: the bot route to the car went through a 96-unit "boost" at (1275 2180) onto the bridge.
  The body flood goes up it in two 48-unit crouch-jumps (the nav learned one area below, one above). A boost link
  is now kept as a plain link when the body gets from its foot to its landing alone in short walk or crouch-jump
  moves (from the real floor). jurassic: 15 boosts to 11, and the walk to the car exists with no boost. Other maps:
  moon 236 to 185, safe 173 to 157, blackmesa 236 to 225, nuke 14 to 13; the rest unchanged. Off with
  `bot_ls_ze_off` 128.
- jurassic sims: v105 0/4, v106 0/3, v109 0/5 and 0/2. Humans now reach the car area, but most stall at the rock
  steps at (1300 1650-1800), from the -576 floor up to the -448 shelf. They jump and fail there. Next blocker.
- Regression arm (v108 vs v110, boosts change): safe_base4 0/6 vs 0/4, human time past y 600 2.6% vs 9.9%,
  climb-cell infections 4/round vs 4.8/round. moon_palace (two batches each): v108 `finalseq` pressed in 2 of 6
  rounds, 1 escape went off; v110 1 of 6, 1 escape went off. Both stall at the spawn hall's boosts. No sign of
  harm, kept (ls-ze2 `53eb16f`).

## Round 30: stairs of stacked steps, moon's escape, the next blockers (jurassic, mario, nuke)

- jurassic's rock pile up to the bridge (-576 -> -528 -> -480 -> -448 -> -400 -> -352, 48-unit steps). The nav had
  its steps as areas, but also straight links past them (-528 to -448, -448 to -352: 80 and 96 up). With the v109
  boost change those became plain links, the path went straight at the face, and humans jumped at it for minutes.
  The -400 step also had no link on up to the ledge.
  - Fix (ls-ze2 `54daa85`, ZE nav load): beside a link too high for a jump, a neighbour a jump up whose way on up is
    missing gets that link if a body climbs it; then a straight link too high for a jump with a way up in at most
    three jumps nearby is cut. Off with `bot_ls_ze_off` 1024. Only beside too-high links: added everywhere, it put
    ~140 short links on each glacial map (where shortcuts once cost most wins).
  - Counts: jurassic 3 links added / 8 cut; moon 5 / 139; nuke 2 / 12; safe 1 / 9; blackmesa 1 / 16; keep 1 / 3;
    atix 1 / 5; mario 0 / 4; glacial x2, HTC1/2 none.
  - Put tests (humans put at the pile's foot, 40 s): the top ledge reached in 8 of 8 tries (v110: 1 of 8).
- Tried and left off (`bot_ls_ze_steps 1`, default 0): stepping onto a lower step beside a too-high rise first,
  crouching through low gaps, crouched-hull lip probes. Put tests showed no gain (the crouch one 1/4 crossings vs
  3/4 without).
- Batch (v118, 25 min each):
  - moon_palace: `finalseq` pressed and the escape went off in 4 of 4 rounds (v110 1 of 6, v108 2 of 6). No win
    yet.
  - jurassic 0/10, but humans reach the car area now and pressed the car's button once (first time). The new
    stall: the -352 ledge before the bridge rail at (1260 2300). Put there, some cross under the rail and go on
    north (3 of 4 tries), the rest stand pressed at the rail.
  - Regression arm: glacial_dp 4/11, glacial_1 3/12 (their navs have nothing cut or added).
- mario (v118, 20 min): 0/3, no presses. Humans stall in two spots stuck at walls ("off the wall"): (-2900 500 1300)
  by the brick block `*63` and walls `*64`/`*65`, and (-600 2900 500). Next: what blocks them there.
- nuke: the hall north (z -384 at x 2400, y 1264-1392, then a ramp `*70` up to -192 at y 1712) isn't walked to,
  and the body flood from the spawns never goes below z 0 (box y max 1603). A flood started in the hall does get up
  to z 0 at (383 1355), next to spawn-side spots. So the way exists; likely the flood's grid misses a narrow
  opening one way. The west -384 level (138 238) is walked to, but not joined to the hall.
- New tests: `ls_mode ze links x y z`, climb-decision notes at `bot_ls_trace 2`.

## Round 31: moon's first win, jurassic's rail, classic regression, merge readiness

- moon_palace, why the escape went off with nobody saved: nobody was on the train when it left. The end hurt then
  killed everyone (gm_ze logged 0 saved each time). The counting was fine.
  - The escape door (`doorescape`) opens 15 s after `finalseq` and the train goes at 22.5 s, a 7.5 s window.
  - A rider pressed the escape button itself to open the door, with the rest of the pack far off. The ride code's
    "door shut, press its opener" did it, bypassing the pack's timing. Now that press is left to ZeRideGoTime.
  - A lone waiter pressed after 20 s. Now 90 s (20 s once the clock is short).
  - Riders at a door whose button was already pressed ran back to the button. Now they wait at the door.
  - The presser sat out the rest of its 8 s off the ride, then got back as the train left. Now everyone is back on
    rides at once after the press (LsRideBack).
  - The front human waited three minutes for the pack 1,900 units from the train. A round's pack waiting is now
    capped at 45 s.
  - An escape ride gone slowly off and still close is chased. On moon the chasers fall into the trench behind it
    and die on its hurt (`*91`), so this doesn't help there.
  - Batches (25 min): v119 0/4 and 0/3 (3 escapes, 0 saved); v121 0/4 (no press, 2 clock-outs); v122 0/3
    (1 escape); v123 0/4 (2 escapes, presser late twice); v124 **1/3, the first moon win** (one human rode the
    train out). ls-ze2 `4beb2a8`, `0957498`. Off bits: `bot_ls_ze_off` 4096 (wait cap), 8192 (rush back).
  - Still open: two of three rounds ran out the clock with the pack spread over the map (spawn hall ledges).
- jurassic, the rail onto the bridge: at ZE nav load, a short link only a crouched body fits through gets its small
  area marked crouch (`bot_ls_ze_off` 2048 off). Put at the ledge, humans crossed in 6 of 6 tries (3 of 4 before).
  Marks: jurassic 3, moon 22, glacial_dp 2. In play (v123, 25 min) 0/3: humans stalled earlier, at the shelf and the
  -576 floor below the steps, and none reached the bridge's east end. Needs more rounds.
- Regression arm, glacial_dp (crouch marks and wait cap, v122): 2/15. Earlier v118 4/11; the map's spread is 2/24
  to 8/16.
- Classic regression, ls24 (main's brain) vs ls-ze2 (v122), 10 bots, 10 min a map:

  | map | ls24 | ls-ze2 |
  |---|---|---|
  | de_dust2 | 8 rounds, 45 kills, moving 63%, 1 stuck spell | 8 rounds, 47 kills, 62%, 1 |
  | de_inferno | 7, 44, 65%, 2 | 6, 37, 56%, 3 |
  | de_train | 8, 45, 58%, 4 | 9, 53, 63%, 4 |
  | cs_assault | 7, 41, 63%, 1 | 10, 56, 60%, 6 |

  The stuck spells (still over 10 s in MoveTo) are all "stepping out" holds or bomb-site waits, none at the changed
  ladders or a crate. ls24's own inferno run has a 79 s one. No shared-code side effect seen.
- Merge readiness:
  - ZE-only: `cs_bot_ls_ze.cpp` (escape reading, boosts, stair links and cuts, crouch marks, climbs, holds, presses,
    pack), `cs_bot_ls_zombie.cpp`, and the LsZeOn-gated parts of attack, weapon, pathfind, moves, mapio and the ride
    code (escape chase, door wait, ZE hold check).
  - Shared: nav ladders (`nav_area.cpp`: square-ladder facing, top fallback; all modes, checked on stock maps);
    `BotTouch` doesn't shoot a crate its path steps onto (all modes); rides on any mover (leg times at path speeds,
    crouch boarding, sill hop, crouch-room floors); course learning opens the map's gates (DR/ZE learning); nav
    learning changes only with `bot_ls_nav_drop`.
  - Navs to ship (the bench versions tested): glacial_dp and glacial_1 (navfl6), HTC1 (navfl5), jurassic and safe
    (navfl2), all flood-linked; blackmesa (nav12) and nuke (nav13) relearned, nuke still to get the flood-link pass;
    atix, HTC2, keep, mario and moon as in raw/ (moon's is the boost nav under the todo.txt hold, which lifts when
    ls-ze2 ships). Steps: files into raw/, sweep_list, `package.py`, `r2-navs.sh --dry-run`; upload only once the
    brain ships.
  - Test-only, off by default: `bot_ls_ze_off` 0, `bot_ls_ze_steps` 0, `bot_ls_fire_log` 0, `bot_ls_learn_dbg` "",
    `bot_ls_nav_boost` 0; climb notes at `bot_ls_trace 2`; the `ls_mode ze` test commands (route, links, ladders,
    flood, floodgaps, floodmove, gap, put, fire, ground, hop, pack, reach). `floodlink` is the nav-pack build step.

## Round 32: moon's spawn hall and escape door (after the merge: ls-24 8b04faa, main 81f1b9a6)

- Work branches now: brain `ls-ze3` off ls-24, app `ze-escape2` off main.
- Post-merge checks: all 26 plugins in plugins/scripting plus zp50_items/knockback compile from main 81f1b9a6.
  The ZE navs are in navpack/raw/ (backups in raw.before-ze-20261203/), package.py built out/, `r2-navs.sh
  --dry-run` lists 12 files; not uploaded (waits for 1.1.1 with the ZE brain on players' machines). The new nuke nav
  (relearned + 1 flood link) played like the old one (0/4 vs 0/5, 93 vs 99 stuck spells).
- moon, where the time goes (route progress over four batches): 20% of human time at the spawn hall's way up
  ((-1338 -2062) to (-1312 -1988), a 64-unit ledge, one more than a crouch-jump: a boost), 10% at (2688 -1212) and
  9% at (2625 325) near the end.
  - Boosts there worked about 1 time in 12 ("up" 7-17 per batch vs 150-180 tries). The climber walked into the base,
    two hulls touching, and jumped straight up. Now it steps back and makes a running jump onto the base's head,
    upright (ls-ze3 `28f2364`, `bot_ls_ze_off` 16384 for the old jump). Put tests: twice the time up on the ledge.
    In play no change: moon 0/4 both arms, "up" 23 vs 24; safe 0/7 vs 0/4, time past y 600 8.2% vs 5.2%.
  - The escape itself, put test (humans at the escape door, `finalseq` fired): the door opens 15 s after
    (floodmove passes the doorway everywhere from then), yet the boarders stand still at the door's line (y 1792)
    till the train leaves, then "can't get on". Their eye line to the train hits `darklight`, a see-through
    func_door volume (`*75`, zhlt_noclip) they stand inside. Next: why the boarding moves stop there (the gate check
    or the drive), the likely cause of most lost escapes.

## Round 33: moon's escape boarding, mario's brick (ls-ze3)

- moon, the boarders at the escape door. Two causes, both general ride fixes (ls-ze3 `c438ab7`):
  - The door check traced a line to the mover, which a see-through volume stops: `darklight` (`*75`, `*96`) is a
    func_door with no player clipping (zhlt_noclip) used as a light effect, and was taken for a shut door to open.
    It now traces a crouched body's hull, which passes such volumes as a player does.
  - Between the platform's edge and the train is the trench it runs in (a 30-unit gap at y ~1860). Riders walked
    off the edge into it and stood under the train till it left (`bot_ls_trace 2` drive notes showed them at
    z -348, below the train). Now, beside a mover whose floor is level with theirs and with no floor a stride ahead,
    they jump across.
  - Put test (humans at the door, `finalseq` fired): riding when the train left, 2-3 per try (v125 1-2). Boarding at a
    run instead of a walk was worse (0 of 6 tries) and was dropped.
  - Batches (v129, 25 min x2): 0/3 and 0/3, one escape each, both lost to a lone presser late back to the door
    (pressed at 428 s with 52 s left; back 15 s after the press, 2.5 s before the train went). Moon still needs the
    pack at the train in time; the presser and the boarding are now the smaller part.
- mario, the stall at (-2912 462 1280) (30% of human time): a brick (`*63`, func_breakable, 250 health) between two
  walls across the path. The path's line from the humans met the wall beside it first, so the brick was never the
  way's gate and nobody shot it; they pressed into the corner. Now any live breakable a path segment crosses at body
  height is the gate (ls-ze3 `6d821a3`, `bot_ls_ze_off` 32768 off).
  - mario batch (20 min): share of human time at the brick 45% (v129) -> 23% (v131). 0/4 vs 0/2.
  - Regression arm glacial: dp 1/8 then 3/10 (v131) vs 4/8 then 2/10 (v129); glacial_1 5/10 vs 4/11. No harm.

## Round 34: moon's pack timing, merges, nuke's way west

- moon: the escape ride's button is now pressed once the humans that can get there (alive, walk left under 6000 - not
  stuck far back behind a ledge or the portal) are mostly by the ride, or once the clock is short. No more press for
  one human waiting alone (ls-ze3 `57d4024`; `bot_ls_ze_off` 65536 keeps the old rule). Batches (2 x 25 min):
  1/3 (one human rode the train out) and 0/3; 3 escapes in 6 rounds (v129: 0/6, 2).
- Merged at a stable point (glacial arm from round 33: no harm): ls-ze3 into ls24, built, pushed (origin/ls-24
  `ce75541`, on top of the Windows float() fix `2970b37`); ze-escape2 (notes) into main (`bb9efa9c`).
- nuke, the grid fix: not the grid. The hall and its corridor (z 0, y 1100-1308, x 458-2236) are closed off from the
  spawn side by walls; the spawn side's body flood stops at (-1213 ~840), where the nav's way west goes through a low
  passage south to a corridor (x -1240..-1200, y 612-804) and on to (-2000 1025 -48) and the -384 level. Standing
  hulls start solid there (ceiling under ~96); the flood's crouch pass doesn't get through either. Finer side slides
  (every 4 units) and in-between jump heights (32, 44) were tried, changed nothing, and were taken out. Next: what
  the low passage is (a vent, a crouch-jump up into it) and why the crouched move fails.

## Round 35: player clips in the navs (nuke, blackmesa), safe's long batch

- New test `ls_mode ze clear x y z`: floor and ceiling by line traces, and whether a body fits standing or crouched.
- nuke's "low passage" at (-1213 810..840) is a player clip: floor 0 to ceiling 320 by line, no room for a body
  standing or crouched. The nav's learner (line traces) went across it, so the nav's way west - to (-2000 1025) and
  the -384 level - is one no player has. The real way to the hall is still to be found (door_nuke's shaft, the vents).
- blackmesa had the same at (2540 -3550): 35% of human time there, still in MoveTo, till the clock ran out.
  - Fix (ls-ze3 `12f2c91`): a level link into an area a human couldn't get into twice is a bad link for everyone
    (LsZeBadLink, as a failed climb already was), so the pack's paths go round. `bot_ls_ze_off` 131072 off.
  - Put test at the clip: humans past it 314 rows vs 195 (two tries each). Batch (20 min): share at that stall 35% ->
    7%; the pack now gets to the catwalks near the heli pad ((2500 1000), func_wall walkways over a 960 floor, gaps
    jumped at: the next blocker). Regression arm glacial_dp 2/8.
  - Tried and dropped: cutting such links at nav load by checking a body's room where two areas meet - it cut
    hundreds of links per map (moon 1571, jurassic 1219) without catching these two.
- safe, the boost running jump in 40-min batches: with it 0/10, 5.8% of human time past the wall, 2.6 climb-cell
  infections a round; without it 0/9, 9.3%, 3.2. With moon's in-play climbs unchanged too, it's now a test
  (`bot_ls_ze_steps 1`), off by default (ls-ze3 `7ceb212`).
- Merged ls-ze3 into ls24 at this point (origin/ls-24 `2131f71`).

## Round 36: blackmesa's catwalk gap, a body-room learner (tried), mario and nuke

- blackmesa, the catwalks by the heli pad: the way crosses a 100-unit gap (x 2555-2655 at y 1170, the floor 224
  below) from a narrow north-south catwalk. The runner's gap jump wanted a 200-a-second run and backed up for it, off
  the catwalk's far edge. Now (ZE only; deathrun unchanged) the run-up stops where the floor does, and a gap is jumped
  at about need/0.6 a second (120-200) (ls-ze3 `d4377ec`). Put tests at the catwalk: falls 311 -> 160 rows;
  crossings still few (8 -> 15 rows). Regression: glacial_1 4/10 vs 2/9 without it; dp 1/7.
- A general cure for player-clip ways, at learn time: the learner (with bot_ls_nav_drop) also checked room for a
  crouched body on each step. Relearned blackmesa came out with 808 of 1526 areas walked to from the spawn and no
  way to the heli (the current nav: 1832 of 1942, a way); it cut good steps (rails, low ceilings over slopes). Taken
  out. The in-play cure (round 35: links humans get stuck on shared as bad) stays.
- mario (v145, 25 min): the brick at (-2912 462) still 28% of human time, then (-1225 3362) 17% and the top floor's
  walkways round (-1725 3812).
- nuke: no progress on the real way to the hall.
- Merged ls-ze3 into ls24 (origin/ls-24 `cb0c4ec`).

## Round 37: mario's brick, for real

- mario's brick (`*63`, entity 81) gets shot out when someone sees it, but in play the humans held short of it behind
  the wall beside it: gate notes (`bot_ls_trace 2`) showed "sees 0" for most of the tries. The hold point is now
  walked on from, to just short of the barricade, when it's out of sight (ls-ze3 `0f50217`; `bot_ls_ze_off` 262144).
  - Batch (25 min, A/B): share of human time at the brick 32% -> 17%. Next stalls: (-1225 3362 1280) 27% (both
    arms) and (-2575 1125 1280) 10%.
  - Glacial arm: 3/12 vs 4/10.
- Tried and dropped: keeping path points a half-body in from an opening's sides (no change at the brick).
- Merged ls-ze3 into ls24 (origin/ls-24 `73a3df3`).

## Round 38: moon's spawn-hall queue, mario's 2000-health wall

- moon, where the pack is lost (per-round progress along the route): the first humans reach the train area in
  160-240 s, but the median human stays at the spawn hall's 64-unit ledge (route point 11 of 78). It's a boost, and
  the queue gave up: climbers waiting their turn behind another hit the 8 s give-up and skipped that ledge 90 s, one
  by one; the base left after 10 s without a new climber.
  - Fix (ls-ze3 `383fa95`): waiting one's turn doesn't run the give-up clock (45 s cap), and the base waits while
    someone's queued (`bot_ls_ze_off` 524288 off).
  - Two 25-min batches each: climbs up 29 -> 55, give-ups 413 -> 140. Wins 1/6 both builds; escapes 4 -> 2.
- mario, the stall at (-1225 3362): a 2000-health func_breakable (`*184`, target `puertas_inicio`) whose brush
  entity is 1056 x 624 x 320 across - "wider than tall", so taken for a slab and never a gate, and its box middle out
  of sight. Now a body-high breakable is a gate whatever its shape, and breakables are aimed at the nearest point of
  their box in sight (`bot_ls_ze_off` 1048576 off). Put there, the wall breaks every try (57-61 s; before: once in two,
  68 s). In play (25 min x2) it still didn't break: three rounds ran out the clock at it each time; share there
  35-43%. The humans fight zombies there more than they shoot the wall.
- Regression arms: glacial_dp 3/11 (v150), 1/10 then 2/11 (v152) vs 2/12 (v150); glacial_1 4/11 (v151).
- Merged ls-ze3 into ls24 (origin/ls-24 `d394a9f`).

## 2026-12-07: ze_jurassicpark4 played through (brain ls-120pt, branch pt-bots)

Its nav is mended by `scripts/nav/ze_jurassicpark4.py` (the script says what and why). Untouched rounds on the final
build, 16 bots: 3 escapes in 5 (zombies infected everyone in the other 2), at a bench load of 6-9. Car called at
104-182 s, the heli at 267 s in the one timed. glacial_dp on an earlier build of the day: 5 escapes in 10.

What it took, besides the nav: beams walked down the middle (areas marked precise, `bot_ls_ze_beam`), steps climbed one
by one, step links never cut as "a clip", zombies taking turns at a ladder, other rides taken on the way to the escape's,
a heli that only crawls by its pad called from there and boarded by its doors, humans in the escape's ride passing
through each other (the engine stops a train whose riders touch), 9-minute rounds.

Left:
- The lake by the heli pad: bots that fall in get stuck near (-3190 -2690 -930). The only way out is the pier, 32 over
  the water; the nav has ways up at its sides, they don't always take them.
- The car's hill (3250 3650): bots bunch at its ladder and by the car ("can't get on", "hunt" at the top).
- The canyon at (1300..1400 -400..900): a side way from the pool's island through breakables; humans drift into it when
  their goal is out of reach.
- The pool's only way out is the ladder at (3216 -890), back to the side they came from: the map's own.

## 2026-12-07: ze_dustwood_lb (a community map, for testing only: not shipped)

Nav made from the BSP: `scripts/nav/flood.py` (where a player's body gets) then `mknav.py`. All spawns are CT ones: gm_ze
puts the other team at them. Put past the platforms, bots call the heli, ride it and press the NUKE: escaped once. Untouched:
no escape in 5 rounds over three builds (3 on the last). Caught at the first ramp (player clip, one player wide), at the two
platforms over the pit (they cross a few at a time) or short of the heli.

Later the same night (brain 29f55d02): 3 escapes in 6 untouched rounds. What it took: humans walk through each other
(`bot_ls_ze_pass`), a ferry boarded from its edge and left at the end further on, the escape's heli called by where it
stands, steps and invisible walls on a path.

## 2026-12-08: ze_armyescape_b10_v2 (GameBanana 98011, by Virtu-Z-; for testing, not shipped; never install its decals.wad)

Nav from the BSP: `SOLID="*6 *53" OX=12 python3 scripts/nav/flood.py scripts/nav map.bsp` then `mknav.py` (the bridge's
two breakables are floor; the grid shifted 12 so the barracks' crawl hole is on it; ladders and the swim through the
pump room's water followed). Route: spawn, round the yard, up to the deck, down the ladder, the tunnels, the pump room's
water, the barracks, the first hold (its button opens the way in 31 s and shuts the way behind in 15), the walkway, the
bridge, the last bastion: its button shuts the bastion's door in 21 s and opens the nuke room in 65, whose button ends it.

Brain: the end's switch behind a shut door has that door's opener pressed first (at the end's time); a switch that shuts
the way behind the humans - a floor only a trigger breaks (a bridge), a door standing open (the start gate) - is pressed
only once every living human is past it by the walk left and none is on it (`bot_ls_ze_shut`), never as an opener ahead.
With humans strung out it seldom fires: the bridge was blown once with all over it. A door drawn hidden and flagged
"starts open" (the nuke room) starts shut: told apart by where it stands.

## 2026-12-14: out of beta for 2.0.0 (ze-grad2; brain ls-ze-grad, plugins ze-grad2-120)

Bar, set before measuring (16 bots, 14 humans, the c11 plugins, native Windows hlds on the PC): humans escape in at least
30% of 20 rounds; the median escape gets 2+ humans out; no round without an end; clock wins at most 20% of rounds.

| map (nav) | c11 brain: escapes, median out, clock wins | final brain 4cf6b429 | verdict |
|---|---|---|---|
| ze_glacial_facility_dp (live dc03166b) | 10/10, 11, 0 | 10/10, 11, 0 (w5: 19/20) | rotation |
| ze_glacial_facility_1_dp (live b5d705e3) | 10/10, 10.5, 0 | 8/10, 9.5, 0 (w5: 18/20) | rotation |
| ze_jurassicpark4 (install 37421df9) | 12/20, 3, 2 | 14/20, 1, 1 (40 rounds pooled: median 2) | rotation; few aboard is losses on the way |
| ze_dustwood_lb (8c7476c4) | 10/20, 3, 0 | 11/20, 2, 1 | rotation when installed (not bundled) |
| ze_armyescape_b10_v2 (50e2408d) | 11/20, 2, 6 | 11/20, 2, 8 | out: the clock |
| ze_moon_palace_b3, live 400bc47f | 0/10, -, 9 | - | out |
| ze_moon_palace_b3, set-200 b3dd1021 | 3/10, 1, 4 | 6/10, 1, 2 (w5: 5/10, 1) | out: one human out; ship this nav |

- No round without an end on any map. Dustwood's "40% with no end" was a 5-minute harness cap: its rounds run 287-455 s.
- Navs: set-200 is no better on the glacials (8/10, 9/10) and worse on Jurassic (2/10); the live Jurassic nav cf3babcb was
  already measured weaker. The 2.0 set: ~/loner-strike-sim/navpack/ze-grad-20261214 (not uploaded).
- Brain: (1) Z9 gap code lacked 3bc12458's "water under a gone floor is a way" (it went into deathrun's copy only):
  Army Escape's humans stood on the shot-out pump room hatch "waiting for the floor". (2) A drop through a hole in the floor
  (the area below lies under the one above) gets its point over the hole (hull traces), only where the stock push lands on
  floor: the same hatch is 40 units across inside three bigger areas; humans walked round it up to 200 s each. Traced: the
  hole is found once shot out and the humans go in within ~40 s. Neither moves Army Escape's round numbers: it also piles
  five humans at (-680 -870) and spends 2 minutes at its first hold's 25-s door window, so it still runs out of time.
- Tried and reverted: a ride on the way that doesn't come back waiting for the pack (Jurassic's car). 20 rounds each: 12
  escapes either way; the car only went later. The stragglers it waited for were held up further back (1300 1700), not near.
- Where humans are lost (traces, 106 infections): 47% had just run dry with one close (the pistol), 65% had at most one
  other human within 450. Jurassic's car hill takes 20% of its infections. Not fixed here.
- Army Escape license: GameBanana 98011, Virtu-Z-, CC BY-NC-ND 4.0 with the default checklist (download and install: yes;
  redistribute: ask; commercial: no) - the same terms as the bundled ZE maps (moon_palace says "no" to redistributing), so
  the app's way (the player's own download from GameBanana, unchanged, plus our nav; decals.wad is never installed:
  gamebanana.rs keeps Half-Life's own file names out of cstrike) is allowed. It stays out of the catalog until bots pass.

Follow-up (brain d5bf8feb): the nav remade with `RAMPS=0 DROP="-400,2105,320,-80,2160,420"` (no "beam" strips: on this
map they were wall slopes and kerbs that steered the spawn's humans into dead ends; the corner pocket left out); humans
top up their clip whenever no zombie is close, spread out at a ladder's top and hold its foot for the others; the
switch that shuts the way behind is waited at for close stragglers (25 s), train doors (the barracks) count. 6 escapes
in 7 untouched rounds, as the build before them. A crash on a map load (freed nav areas read by the ride index before
its re-read, ze_jurassicpark4 on Windows) fixed: rides, map I/O and deathrun answer only for the nav they read.

## 2026-12-08: holes in the shipped zombie maps' navs (a 1.1 player hid where zombie bots never got)

`scripts/nav/flood.py` (SOLIDALL=1: doors a trigger opens, breakables, movers solid - what's reachable from the start)
then `cov.py` (spots a body stands on that no nav area covers, clustered) and `navmerge.py` (areas added over the holes,
linked to the old areas, the rest of the file kept byte for byte; NOWATER=1 leaves out water surfaces for a brain that
doesn't swim). 16 maps checked; 13 had holes. The sets, hashes and per-map lists:
~/loner-strike-sim/navpack/holefix-20261208/ (live-merged for the live pack, set-200 on the held raw navs, install-jurassic).
Brain: zombie bots let a human they can't get to be for 25 s (another, or a wait off to the side of its way out); bots
swim up in deep water; climbs out of water kept only where a face under the surface allows; ZE humans don't step off into
deep water.

## 2026-12-09: ze_nuke_v1 can't be won as built

The escape (the train `train_nuke` and its button `train_escape_2` at (2958 3232 -340)) is in a tunnel that no player gets
to. Bots can't learn their way there because there isn't one.

- A body flood from the spawns reaches y up to 1600, z 0 to 376. Seeded at the button with no spawns, it reaches the
  tunnel, the crawl vent (covers *49, *50, *54..*57) and the whole north part, y 525 and up, z -448 to 32. The two meet
  only along one diagonal wall from (1000 475) to (300 1375): world brush 0 to 128 high, 8-12 thick.
- Over that wall is a player clip in the world's own hull data, not a brush entity. At (640 990) the standing and crouched
  hulls are solid from z 40 to 800, while a point there is empty. No killtarget is anywhere in the map, and there's no
  door, breakable or wall toggle within 200 units. No teleport, ladder or push links the two sides either.
- The train only runs inside the tunnel, to the nuke's trigger at x -900, and the nuke (`a1hurt`) covers the whole map.
- In the nav, the tunnel's 125 areas have no links at all. The north part (581 areas) has 65 one-way drops into the spawn
  side and no way in.
- So the standing still there (52-79% of each minute) is humans waiting at the farthest point they can reach. The
  pinned catalog entry (funmaps.json, mod 98255) and the live nav pack still list it.

Tried on the way, both left off by default: a boost over thin walls (`bot_ls_ze_wallboost`), which correctly refuses this
wall ("something above the wall"), and the crawl vent merged into the nav (`kit/inst/nukevent.nav` on the bench).

## 2026-12-09: boosts work again

Since humans walked through each other (a9ee4fbc), a climber fell through its base: ze_moon_palace_b3 had 632 boosts given
up and none climbed in three rounds. Two humans one above the other now stay solid (f5bfcc5c): 39 and 68 climbs in three
rounds each, and moon_palace escaped 3 times in 6. The boost queue (a second base, base and climber swapping:
`bot_ls_ze_boostq`) didn't add to that (moon 1 in 3 with it, 2 in 3 without; safe_base4 0 in 3 both ways) and is off by default.

## Round 39: moon's train, mario's wall and the bridge behind it

- moon, why the humans at the train don't escape. In the v149/v150 batches (12 rounds), 7 escape starts: 2 escaped,
  5 lost. Boarding isn't the problem (everyone near the train gets on), and no rider is caught on the ride. They're
  late: the press waits for 70% of the "coming" humans, so the two or three at the train sat there until the clock
  pressed it for them (395-448 s in). By then most of the pack was still stuck at two spots: a ledge in front of the
  darkness door (-2800 1700) and the walk to the train hall. The train left with the rest still walking.
  - Fix (ls-ze3 `6e483ce`): two or more humans waiting at the starter for a minute press it, even with the rest not
    there (`bot_ls_ze_off` 2097152 off). First presses now come at 260-390 s.
  - Wins: 2/6 (v153) and 2/6 (v155), vs 1/6, 1/6 (v150) and 1/6 (v149).
- mario, the wall. Only one human at a time stands at it, for minutes. The real bug: the wall's box takes in the floor
  in front of it, so the shooter's eye was inside the box. "The nearest point of the box" was the eye itself, so the
  bot aimed at nothing. The wall lost 300 health in six minutes.
  - Now from inside the box the bot looks around for the brush itself (`bot_ls_ze_off` 8388608 off). The wall goes from
    2000 to 0 in about 30 s once someone's at it. In play it broke in 1 of 4 rounds (v155), 2 of 3 (v156) and 1 of 3 (v158). Before, it never broke.
  - Big barricades (500+ health) are also kept shot at while the nearest zombie is over 450 units away
    (`bot_ls_ze_off` 4194304 off).
- mario's next block, right behind the wall: the nav's only way on is a bridge (`*67`, x -1024..-640, y 2944..3456,
  z 1280). It's a func_breakable "breakable by touch" with health 1: it breaks when touched at 100+ speed, or when hit by
  any damage at all. Stray shots or someone running break it, and everyone on it falls 700 units into a pit whose
  teleporter sends them back to the start.
  - Added: humans crouch across a floor like that (`bot_ls_ze_off` 16777216 off; the path code no longer stands them
    back up). Also, a breakable the way runs on is never a gate (33554432 off).
  - In play the bridge still breaks before anyone crosses (at 111 s in one round, while the wall still had 2000 health).
    That points to stray shots (or zombies). Next: don't fire near a fragile floor on the way, and cross it before
    the fighting starts.
- Regression arms, glacial_dp: 2/11 (v153), 2/13 (v155), 2/15 (v158), vs 3/11 (v150).
- Not merged yet: origin/ls-24 now has `orders-brain` in it (8ff3649), which also touches cs_bot_ls_ze.cpp. The merge
  with ls-ze3 is clean (tree f223cce) but needs a build check first, and brain builds now go on a Linux test machine,
  which has no compiler yet.
- Merged ls-ze3 into ls24 after a bench build (~/tc on a Linux test machine) and a moon smoke round: origin/ls-24 `3447001`.

## Round 40: mario's fragile bridge

- No shots at a barricade that would land on a fragile floor, meaning a flat breakable with 60 health or less (checked
  along the shot, through the barricade), and `bot_ls_ze_off` 67108864 turns it off. Near such a floor, shots at a
  barricade only go standing still and spaced 0.35 s apart (134217728 off). ls-ze3 `279bec3`.
- With the wall shot properly, it breaks within 20-25 s of the first shot (97 -> ~120 s, 578 -> 599 s).
- Humans now cross the bridge crouched and reach its far end (2 of 3 rounds in one batch, before: 1 of 3). There they
  stop: the nav's way on at x -656..-500 runs through a player-clip wall (a hull trace starts solid, a point trace sees
  floor 1280 and a 310-unit room). So the bridge is a dead end too, and the real way on from the wall is unknown.
  Likely it's inside the broken wall's own space (x -2192..-1136, z 1280..1600), which the nav has no areas for since
  it was learned with the wall standing.
- Next for mario: find the real way after the wall breaks (a flood from the wall's space once it's broken), and let the
  round-35 rule (links humans get stuck on, shared as bad) cut the clip link at the bridge's end sooner.
- Regression arm: glacial_dp 1/7 (v160). Not merged into ls24 yet: no win gained, and it can wait for the next stable point.

## Round 41: mario's way past the wall, blackmesa

- Checked the guess from round 40 first: the learner already walks through breakables (WALK_THRU_BREAKABLES), so the
  nav isn't missing areas behind mario's wall. A hull flood (it respects clips) from the wall finds the real way: the
  far side of the clip wall is reached from the east, through a teleport (triggers at x 832..1344, y 896..1408,
  z 1152, which go to x 2824, y 3088..3295) and then a walk west. The nav runs straight through the clip wall instead,
  and the in-play rule from round 35 never took that link out: LsZeBadLink only takes out climbs, so level links
  were never shared as bad.
- New, general: a human held still for 3 s on its path, with the next point near and level, whose body hull is
  blocked by the world where a line is not (a clip), takes that link out for everyone for two minutes. So do the
  nav's other links across the same wall from round there, and it goes around (`bot_ls_ze_off` 268435456 off).
  ls-ze3 `721ca42`. At mario's bridge end it fires and takes out the parallel links (5 cuts in one round).
- Also: no jumps on a floor that breaks when landed on (a stuck-jump's landing broke the bridge under two crouched
  humans), and the barricade shots by a fragile floor were relaxed to "at a walk or slower, 0.15 s apart". At
  "standing still" the wall only broke in 1 of 3 rounds; relaxed, it broke in 3 of 3.
- mario after the cuts: the humans go back and down to the 384 level, and the nav then sends them to the end over a
  link from (-1475 1275 384) straight to (-20 -1649 -2432), a fall into the map's bottom teleport. They wait there and
  don't take it. Not solved yet; next is to find out what that link is and whether a body can use it.
- blackmesa (v163, 25 min, 7 rounds, 0 wins): the catwalk gap isn't the bottleneck now. Humans hardly reach it
  (1 trace row near it). Most of the time goes to the first three route points: the spawn 31%, (-3188 -462) 20%,
  (-3012 1000) 23%.
- Regression arms: glacial_dp 1/14 (v161, with the clip check), 1/14 (v163), against 2/11-2/15 and 1/7 before.
- Classic, de_dust2, 10 min: v164 8 rounds, 46 kills, 56% moving, 2 stuck spells over 10 s; the pushed ls-24 build 8 rounds,
  45 kills, 60% moving, 4 stuck spells. No difference (the new code only runs with Zombie Escape on).
- Not merged into ls24: no win gained yet, and ls28 is being cut from ls-24 `3447001`.

## Round 42: mario's link to the end, blackmesa's first minute

- mario, the link from the lower level (-1475 1275 384) to the end (-20 -1649 -2432) is a teleport link to the fall
  catcher under the whole map (`lg_tele_oa`, x -1664..1664, y -3840..1792, z -3584, out to y -3712 by the end).
  The nav takes it as "fall off here". But the spot is under a player clip (a hull starts solid there, a point doesn't),
  so no body gets to the edge.
  - Now a human standing still for 6 s with a teleport's link next (the next point over 600 away) takes it out for
    everyone, unless it's holding, on a ride or at a boost (`bot_ls_ze_off` 536870912 off). ls-ze3 `c323bd4`.
  - In the 25-min batch nobody got that far (the wall broke in only 1 of 3 rounds). In play it fired once, elsewhere.
- blackmesa (v165, 9 rounds, 0 wins): with the clip check (8 cuts in the batch) the humans get further, to (2538
  -3175) 17% of the time against 4%.
  - Of 105 infections, most happen in the first minute around the spawn. The worst place is right where the way
    goes down from 1600 to the water at 888 (-3450 680). The nav drops there over a railing (func_walls `*91`/`*82`),
    and humans jiggle at it ("the jump") until a zombie gets them. The map's way down is an invisible ladder a few
    steps east (`*12`, x -3304 y 690, z 888-1605).
  - Next: take out a drop a human jiggles at (the clip check skips it, because the next point is 26 up, a railing,
    more than the 20 it allows), so the ladder becomes the way.
- Regression arm: glacial_dp 1/11 (v165).
- No merge: no wins added this round.

## Round 43: blackmesa's railing, mario's wall and bridge

- Stillness for the clip, teleport and drop checks is now distance-based (within 48 units, so a jiggle on the spot
  counts as still), and the clock restarts when the next link changes. A drop a human stands at for 8 s is taken out
  too (`bot_ls_ze_off` 1073741824 off). ls-ze3 (latest commit on top of `c323bd4`).
- blackmesa (v166, 8 rounds, 0 wins), the railing at (-3450 680):
  - Stall rows there: 424 (v163), 130 (v165), 35 (v166). It's the clip check that now catches it, 6 cuts at the
    railing in the batch.
  - Infections at the railing: 11, 24, 7. Rows on the invisible ladder (x -3304): 43, 103, 92.
  - Infections in the first minute: 79 in 9 rounds (v165), 64 in 8 rounds (v166). About the same per round, so the spawn
    hall's first-minute losses are mostly elsewhere.
- mario, why the wall got less reliable. It breaks when two or more humans shoot it and fails with one: m164b, m165b
  and m166b's failed rounds all had a single shooter.
  - The lone shooter stood still with ammo (20-40 in the clip, 90-100 spare) but faced its aim point in 4 of 480
    checks. From inside the wall's box the brush face it aimed at was 16 units off, a point the bot's aim never
    settled on, so it never fired. Now it aims along the same line, 160+ units out. Rounds broken, by build:
    1/3 (v166), 2/3 (v167), 3/3 and 1/3 (v169, two batches).
- mario's bridge: once the wall breaks, the humans run out at 200+ and break the bridge. Soft floors are now looked for
  up to 260 units ahead. Still in v169 the first human stepped on at 215 uncrouched, and everyone fell into the pit
  (2,700-4,800 pit rows a batch). So nobody has reached the teleport spot yet, and the teleport rule is still untested
  there.
  - Next: find out why the crouch doesn't take on the way out of the broken wall (in a put test at the same spot
    the humans crouch and cross at about 80).
- Regression arm: glacial_dp 2/11 (v166). No merge: no wins added.

## Round 44: what breaks mario's bridge, blackmesa's first minute

- mario, a put test behind the wall with the crouch traced (v170): the crouch does take. Humans cross the bridge
  crouched at about 80, four of them reached its far end, and it still broke under them at 43 s, with no one moving
  over 35. What broke it: a human standing at the west seam (x -1026, its feet dipping to 1262 there, below the
  bridge's 1280 top) stepped down onto the bridge. A "breakable by touch" floor takes the full speed, falling included,
  so 100 is 80 across plus about 60 down: a dip of 2-3 units is enough. In play, the humans bursting out of the broken
  wall at 200+ break it the same way, crouch or not.
  - So the bridge holds only for someone who comes onto it level and slow. Every human crossing is a chance to break
    it, and so is any zombie behind them. It works more like a trap than a way on. The real way past the clip wall is
    still the teleport on the east side (round 41).
  - Next for mario: when a fragile floor is on the path, prefer a way round when there is one (dear, like a gate
    link), so the teleport route wins over the bridge. Only then does c323bd4's teleport rule get its test.
- blackmesa, first-minute infections (v165 + v166, outside the railing itself): the top spot is still the ladder's top
  (x -3250..-3000, y 500..750, z 1600), 24 at 15-45 s, and next is the floor below it, (-2250 750 800), 12 at 45 s.
  Humans queue at the one invisible ladder and the first zombies catch them there. Next: spread the queue (the drop to
  the water beside it is now cut, so the ladder is the only way down here).

## Round 45: fragile-floor cost, ladder queue

- New general path cost: an area over a floor that breaks at a touch or a hit costs 6000 more while it stands, like a
  standing gate (`bot_ls_ze_fragile_cost`, 0 off; the off bits are used up). ls-ze3 `3c94c6a`.
  - On mario it doesn't change the route: the nav has no other way to the far side of the clip wall. Even a route to
    the east end itself, (2775 3200 960), goes over the bridge and through the clip. The flood (it respects clips)
    reaches that side, but not over any link the nav has. The teleport whose landing is out there (triggers at x
    832..1344, y 896..1408, a thin floor at z 1152) isn't on any nav way; map I/O reports 2 teleports "not reached
    from any floor". So c323bd4 still has no test there.
  - Next for mario: how a body reaches that z 1152 teleport floor (from the flood's way, printed in full), and get
    that way into the nav (a flood link, as in the round-28 flood-link pass).
- New, general: a ladder queue. A human with a ladder in its next few path steps, near the ladder's end, waits back
  from it with its gun the way it came while another human is on the ladder or closer to its end, for at most 12 s
  (`bot_ls_ze_ladder_queue`, 0 off).
- blackmesa (v171, two batches, 17 rounds, 0 wins):
  - First-minute infections per round: 5.7 and 6.0, against 8.7 (v165) and 8.0 (v166). The queue held humans 508
    times.
  - Humans get further: furthest route points 13 and 11 (the catwalk gap is 12-13), with 9% of human time at (2338 1050).
- Regression arm: glacial_dp 2/13 (v171), against 2/11.
- No merge: no wins yet.

## Round 46: mario's teleports, blackmesa's catwalk

- mario, the full flood way: the far side of the clip wall is reached through two teleports. First the thin ones at
  the west end of the upper walkways (x -3832, y 3584..3968, z 1536..1792, reached at z 1424-1544 from (-2590 3095
  1280)), which land at (-1080 400 1104). Then a corridor east at z 1280 and a drop onto the floor teleports at z 1152
  (x 832..1344), which land at (2824 3200).
  - `ls_io` shows all of these linked already (the 2 "not reached" teleports are the fall catchers under the map). So
    the nav has the way. It's just dearer than the bridge plus the clip, and the walk into the west teleports ends in a
    256-unit climb from the 1280 floor, which a body can't make; the real way is along the 1536 walkways.
  - Tried: a nav-load pass that makes level links dear where a body's hull is blocked but a line isn't (clips),
    `bot_ls_ze_clip_cost`. On mario it marked 243 links and still didn't change the route. On blackmesa it marked 780,
    most of them good, and humans no longer got past route point 3 (15 rounds, 7 first-minute infections a round).
    It's off by default now.
  - Also added: drop-in links into a floor-wide teleport even when there's a floor under it (`bot_ls_tele_dropin`).
    Mario's teleports were already linked, so it changed nothing there.
  - c323bd4 still untested: humans still take the bridge and fall.
- blackmesa's catwalk: the nav has the right way. The catwalk (`*116`, y 1024..1088) turns north through a gap in its
  railing at x 2642..2742 onto the north catwalk (`*115`), linked (areas 468 -> 3471). But the bot route takes a
  167-unit gap jump from the block beside it (3305 -> 3473), and humans jiggle there.
  - Added: any link a human has been at for 12 s getting nowhere is taken out (not when holding, riding, boosting or
    fighting). v176, 14 rounds: 5 cuts, none at the gap, and no crossings yet (6 rows past it in v171, 0 now).
- No merge: no wins.

## Round 47: merge candidate (not merged), blackmesa's catwalk crossed, mario's teleport way

- Candidate: origin/ls-24 `e5b5bcb` + ls-ze3 `291ba9d` (clip cost off), built on the bench (local ls24 `3ccfc9f`,
  not pushed). glacial_dp, 25-min batches:
  - Base `e5b5bcb`: 3/10, 4/12, 1/11 = 8/33 (24%).
  - Candidate, all on: 2/12 + 0/12, then 1/14 = 3/38 (8%).
  - With switches off: link cuts + ladder queue off 3/8 and 0/10; queue only off 2/12; cuts only off 2/13; barricade
    and fragile-floor changes off 2/14; every new switch off 3/10.
  - Noisy, but the candidate is below the base, and no single switch brings it back. Not merged.
  - Classic de_dust2 (2 x 10 min each): candidate 9 and 8 rounds, 45/46 kills, stuck spells over 10 s 4/4 (longest
    16 s); base 7 and 8 rounds, 41/43 kills, 1/1 (longest 6 s). None of the new code runs outside Zombie Escape (the
    ZE-only checks return early), so I take that as noise, but it's worth a third pair.
- blackmesa, the 167-unit jump: in Zombie Escape a gap jump cost the same as a walk. Deathrun's extra cost for gap
  links (LsDrLinkCost) only applies in deathrun. Now Zombie Escape adds 250 + 4 x the gap to a link across a gap
  (not teleports or rides), `bot_ls_ze_gap_cost` (0 off). ls-ze3 `2636a78`.
  - The route now goes along the catwalk and through the gap in its railing.
  - v177, two batches, 16 rounds: rows past the gap 11 and 14, beyond it 77 and 80 (0 in round 46). Both batches
    reached the last route point (2675 1975).
  - Humans now board the escape at the heli pad ("ride: on board" at (2400 2200 1200)), but the ride never starts.
    `ls_mode ze status` says "the escape not found" on this map. Next for blackmesa: what starts that ride.
- mario's teleport way: the 256-unit "climb" into the west teleports is a real ladder (`*146`, x -3644, z 1280-1536).
  Past the landing, the way up from (-650 17 1024) to the 1280 corridor is a ladder (`*102`) behind a 500-health
  breakable (`*188`, "ladder_mario_001") that has to be shot. With fragile floors at 20000 the route to the east side
  still goes over the bridge (cost 48318), so that ladder-behind-a-breakable part probably isn't in the nav as a way.
  Next: check `*102` against the nav (a ladder behind a breakable, linked when the breakable is a gate).
- Not done: nuke.

## Round 48: the glacial regression found and fixed, merged

- 75-minute glacial_dp arms (about 30 rounds each):
  - Candidate `5199cae` all on: 4/29. Every new switch off: 12/29. Link cuts and ladder queue off: 5/37.
  - What the switch-off arms had in common was the first switch ("multi_moaz_alaa"), pressed in most rounds with the
    link cuts off and in few with them on. The clip check fired at the way out of the spawn, (-331 -184), a low gap a
    standing body can't pass but a crouched one can. A line goes through, so it read as a clip, and the way out was
    taken out for two minutes at a time. Behind it, the 12-second stuck rule fired at the same spot.
  - Fix (ls-ze3 `617ed84`): the clip check leaves walkable slopes alone (a clip ramp over stairs) and low gaps a
    crouched body gets through. At a low gap the human now crouches through it instead.
- Results with the fix: ls-ze3 alone (v180) 11/25. The candidate (ls-24 `e5b5bcb` + ls-ze3, `92e8fa0`) 15/25.
  Base `e5b5bcb`: 10/33 + 8/33 = 18/66 (27%).
- Classic de_dust2, third pair: candidate 6 rounds, 44 kills, 0 stuck spells over 10 s; base 7 rounds, 42 kills, 0.
  The stuck spells in the first two pairs were noise.
- `bot_ls_tele_dropin` is now Zombie Escape only (it changed teleport links in Fun too).
- Merged: origin/ls-24 `92e8fa0`. ls-allmodes (on `3ccfc9f`) conflicts with it in cs_bot_ls_ze.cpp (the clip check
  changed under its refactor), so it needs a rebase before the combined glacial check.
- Also in ls-ze3 since then, not merged: flat nav ladders get their func_ladder's height back at nav load
  (`bot_ls_ze_ladder_mend`, `948fcba`). Mario's hidden ladder behind "ladder_mario_001" was flat in the nav (top at
  its bottom). Mended, but the route to the far side still goes over the bridge (cost 48458).
- blackmesa's heli: the ride is read right (starter: the button 'mhe' at (2806 2022), 40 s to go). In v177 a single
  human reached it late (382 s into a 480 s round), boarded alone, then got off ("there, off") after a minute
  without the start ever being pressed: one human near, nobody else coming, and the clock not yet short.
  Next: a lone human at an escape ride with nobody else able to come presses it, and the "there" for a ride that
  hasn't moved.

## Round 49: blackmesa's heli gets pressed

- The "there, off" in round 48 was a zombie (team T) on the heli, not a human, so the ride's arrival check (it needs the
  mover to have carried the rider 300+ units) is fine as it is.
- New: the escape ride's start is pressed by whoever is at it (one alone too) once nobody else is a short run off
  (walk left under 2500) for 20 s (`bot_ls_ze_ride_alone`, 0 off). ls-ze3 (on top of `948fcba`).
  - blackmesa (v182, 50 min, 16 rounds): the heli's button ('mhe') got pressed in 2 rounds (218 and 262 s in), and
    the heli flew. Both rounds ended "time ran out". The heli's last stop, (1536 2208), has no floor beside it, and
    the round's end trigger ('mf', a trigger_multiple at x 1272..1280, y 2112..2288, z 1184..1336) sits about 50
    units past the heli's west edge. Getting the riders to finish the escape from there is next.
  - moon with the same build: 0/6 (presses at 422-424 s, as before). That's a small sample, but below the 2/6 of
    rounds 39-40, so it's worth a longer moon arm before merging this.
- mario: the ladder mend is in, but the route to the far side still goes over the bridge. Not looked at further this
  round.
- No merge: no wins.

## Round 50: moon and the lone presser, blackmesa's end trigger

- moon, 75-minute arms (about 10 rounds each):
  - Lone presser on (v182): 0/10, and 0/6 before, so 0/16. Off: 2/12. Gated (v184, below): 0/9. The pushed ls-24
    `92e8fa0`: 1/9 + 0/11 = 1/20.
  - With the press only allowed when nobody else can come, moon's presses came late again (398, 428 s), so the rule
    didn't fire there. The 0/9 is the same behavior as off, and the base itself is 1/20, so moon sits at about 5%
    with or without it. The moon wins of rounds 39-40 (2/6) were small samples.
- The lone presser now only presses when none of the rest can come at all (none within a 6000 walk). ls-ze3 `9869508`.
- blackmesa, after the heli arrives:
  - New: riders run off its edge straight at the end's walk-in trigger (within 500), with nothing else moving them
    for 6 s, jumping at the edge (`bot_ls_ze_end_step`).
  - First tries walked east on the nav and fell, then jumped at a walk and fell 16 units short.
  - Now (v186) a rider runs off, jumps, and passes through the trigger (x 1276, z 1268), so 'mf' fires. The round
    still ends "all humans infected": mf fires 'kill', a trigger_hurt over the whole map's box (z 335..2036), which
    takes the humans with it. Where the map means its survivors to be is still to find (possibly somewhere the heli
    would have gone on to; its last path_track at (1536 2208) has spawnflags 8).
- mario: not looked at this round.
- No merge: no wins.

## Round 51: blackmesa's first wins

- How blackmesa's end spares survivors (from the BSP entities): the end trigger 'mf' (x 1272..1280, y 2112..2288,
  z 1184..1336) starts multi_manager 'mf', which turns the trigger_hurt 'kill' (50000 damage, start off) on at 6 s and
  off again at 7 s. There's no filter, no teleport and no env_ that moves anyone, and the heli's last path_track
  (1536 2208, spawnflags 8) fires nothing. Survivors are spared by the hurt's brush shape: its box covers the whole
  map, but the brush has a hole where the heli stops. Checked with `ls_mode ze hurtat`: at heli height (z 1252)
  x 1150..1650 is outside the brush, x 1700 and the heli's start are inside. Below (z 690) only x <= 1250 is outside.
  So the riders have to stay on the heli's west part, and someone has to touch 'mf' 50 units past its west edge.
- New, general (ls-ze3, on top of `9869508`):
  - At an arrived escape ride, one rider (the first; a 10-second claim) runs at the end's walk-in trigger and on, 120
    past its middle, jumping off the edge. Before, turning back over it had dropped the jumper onto the hurt's floor.
  - The other riders who are inside an end hurt's brush move to the nearest spot on the ride a body's width clear of
    it, and stand there.
  - Both are under `bot_ls_ze_end_step`.
- blackmesa, 75 minutes each, same servers: v187 2/28 (humans win, escaped) against base ls-24 `92e8fa0` 0/34.
- Not merged: mario still doesn't win (the round's merge rule needs blackmesa and mario both up). ls-24 has moved to
  `ea19ccb`, so a merge needs ls-ze3 rebased onto it and glacial and moon measured on that combined build, on the
  same servers.

## Round 52: merged

- Combined (ls-24 `ea19ccb` + ls-ze3) against base `ea19ccb`, A/B, 75 min each, then glacial again with the servers
  swapped (B scores higher than A for any build):
  - blackmesa: 1/29 combined, 0/25 base (and 2/28 against 0/34 in round 51).
  - glacial: combined 14/31 + 16/29 = 30/60, base 19/28 + 9/29 = 28/57.
  - moon: 1/10 combined, 2/12 base.
- Rebased onto `d10f9dd` (ls-guns), 30-minute glacial check: 4/10 (A) and 3/10 (B).
- Pushed: origin/ls-24 `c0b9218` (fast-forward). Mario waits for the next Ubuntu window.

## Round 53: mario, the last round (not merged)

- 75 min each, both runs complete: v193 (A) 0/10, ls30 `c0b9218` (B) 0/11. Not merged.
- v193 put mended ladders into the path search, stopped shootable breakables counting as shut gates, and set the
  fragile-floor cost to 60000. The route command then planned the teleport way, but in play no human got to the upper
  west walkways, the teleports' landing or the far side: 55% of human trace rows were in the pit under the bridge.
  Why play differs from the planned route wasn't found.
- ls30: blackmesa 1/33, moon 1/13. ZE tuning stops here.

## ZE speeds (2.0, branch ze-speed-120)

The owner played ZE and the zombies didn't keep up. Shipped: ZP5's Classic zombie class at 0.75 of the gun's speed (a
knife's 250 → 187), humans 221-250 with their guns. Classic CS 1.6 ZE servers (z0h1r-LK/Zombie_Escape's
zombie_escape.cfg: `ze_zombie_speed 320`, `ze_human_speed_factor 20`, `sv_maxspeed 1000`) run zombies faster than
the humans, and the humans get a bonus on top of their gun's speed.

- `gm_ze_zombie_speed` (250 / 280 / 320 / 350, ze.cfg 320): every zombie, the first ones too, whatever ZP's class
  says. gm_ze sets it in ZP's cs_maxspeed_api when a player is infected (after zp50_class_zombie set the class's
  0.75 in the same forward), so the API puts it back on every speed reset; gm_ze's own post hook on
  ResetMaxSpeed (as `Ham_Item_PreFrame`, the id ZP hooks that slot with: see the 2026-12-22 crash note) sets it too, so the order of the two hooks doesn't matter. A speed of 1 (freeze time,
  a frost grenade) is left alone.
- `gm_ze_human_speed_bonus` (0 / 10 / 20 / 30, ze.cfg 20): added to the speed of whatever gun a human holds, on
  every reset (a weapon switch, a zoom, a spawn, a cure).
- `sv_maxspeed`: ze.cfg already sets 9999 (base.cfg puts 320 back for every other mode); gm_ze raises it to the
  fastest of its speeds if something lowered it. A setting changed live (the Rules page) reaches everyone at once.
- Bots: the brain runs at `pev->maxspeed` (CBot::GetMoveSpeed), no cap of its own. Measured from the trace's speed
  column (rows on the move), see below.
- Not changed: the brain's ZE cover rule (LsZeCover) still says "a human outruns a zombie, 240 to 190-225". At 320
  that's no longer true. The back of the pack holds 3-5 s against a zombie 250-1100 away, which now reaches it in
  1-3.5 s, and only knockback stops it.

Bench (a Linux test machine ~/zespeed, brain r11b `710a4dc6`, 16 bots, 15 min per run; before = feat14-120's gm_ze,
after = this branch; zan.py: zombies' walk distance behind the lead human, stuck = >= 8 s within 48 u while jumping):

| map, build | rounds | humans escaped | infections/round | behind lead | stuck s (zombies / humans) | run speed p90 (zombies / humans) |
|---|---|---|---|---|---|---|
| glacial before (x2) | 9 | 9 | 4.0, 5.8 | 7169, 6059 | 590/679, 388/746 | 240-251 / 242-243 |
| glacial 320/+20 (x2) | 14 | 4 (3, 1) | 9.0, 9.8 | 4472, 4315 | 184/948, 512/288 | 322-326 / 265-267 |
| glacial 280/+20 | 6 | 4 | 8.9 | 4353 | 54/281 | 282 / 265 |
| dustwood before (x2) | 4 | 2 | 8.0, 8.5 | 7086, 9024 | 880/611, 2584/448 | 197-221 / 236-240 |
| dustwood 320/+20 (x2) | 8 | 0 | 11.0, 13.2 | 4206, 5230 | 492/188, 714/268 | 322 / 265 |
| dustwood 280/+20 | 4 | 0 | 11.0 | 4707 | 234/217 | 282 / 262 |

Bots run at the set speeds (zombies' p90 sits on 320 or 280, humans' on their gun +20). Stuck time is no worse.
Zombies now catch stragglers: about twice the infections per round, and they stay much closer to the lead human.
On glacial the humans still escape some rounds (4 of 14 at 320, 4 of 6 at 280). On dustwood they never did, even at
280 (0 of 12), against 2 of 4 before. The default stays 320, as classic ZE; whether dustwood's human play needs work
for it is the owner's call.

### Classic ZE options (off by default: ZE plays as before)

- `gm_ze_release` "First zombies held after the pick" (Off / 3 / 5 / 10 s): after the infection countdown ends and
  the first zombies are picked and sent back, they stay frozen at their spawn (FL_FROZEN, and pushes held off each
  frame) with a countdown on the HUD like the pick's ("The first zombies are let loose in N"). It's separate from the
  pick delay (`zp_gamemode_delay` 20, "The infection starts in N").
- `gm_ze_late_zombie` "Late joiners spawn as zombies": someone on a team who hasn't spawned this round, after the
  pick and before the escape went off, comes in as a zombie (ZP's respawn as zombie). Off: the game keeps them out
  until the next round (ReGameDLL's 20 s rule with both sides filled).
- `gm_ze_first_health` "First zombies' health" (twice the zombies' / 15000 / 20000; default 15000 since 2026-12-19, classic ZE): 0 keeps ZP's `zp_zombie_first_hp_multiplier`; never below `gm_ze_zombie_health` (10000 since 2026-12-19)
  times the zombie health.
- `gm_ze_knockback_duck` "Crouching zombies' knockback" (Full / 0.5x / 0.25x, default 0.25x): read by zp50_knockback
  in ZE in place of `zp_knockback_ducking`. ZP5 already took 0.25x off a zombie crouched on the ground, so 0.25x is
  what played before, and Full is the new choice.

Bench probe (zsprobe, glacial, 4 min each): off = 10000 first health, nobody frozen, zombies at 320 within 1.6 s of
the pick, late bot added 15 s after the pick sits out, crouched knockback 0.28 of standing (4.3 vs 15.7 per damage).
On (5 s, late on, 15000, Full) = both first zombies frozen at speed 0 for 5 s then at 320, 15000 health, late bot in
as a zombie with 5000, crouched knockback 0.83 of standing. 0.5x = 0.34 of standing. The knockback ratios are rough
(a shotgun's pellets in one frame count once), but they come out in the right order.

## 2026-12-22: the ZE start crash (gm_ze's ResetMaxSpeed hook)

Every Zombie Escape start on a listen server crashed right after gamemodes' same-map reload (bot personalities),
when the host spawned: CKnife::Deploy (m_pPlayer null), CSmokeGrenade::Deploy, __acrt_fltout or a garbage address.
The brain wasn't the cause (r65b's D45BEF crashed the same way). The cause was two Ham ids on one vtable slot. ZP 5.0's
cs_maxspeed_api and zp50_grenade_frost hook CBasePlayer::ResetMaxSpeed as `Ham_Item_PreFrame` (slot 69). gm_ze, loaded
after them, hooked the same slot as `Ham_CS_Player_ResetMaxSpeed` (ca338c5e0, the ZE speeds), so its hook sat on top
of ZP's. At a map change hamsandwich frees its hooks by id, lowest first: ZP's PreFrame hook went first, then
gm_ze's put ZP's freed trampoline back into the player vtable. The next map's first ClientPutInServer -> Spawn ->
ResetMaxSpeed jumped into that memory, which a new Deploy hook's trampoline usually reused by then. Bots weren't hit
(CCSBot's own vtable gets ham's bot hooks before ZP's), so bot-only dedicated sims never saw it. A person joining a
dedicated ZE server after a map change would have crashed it the same way.
Fix: every plugin we ship hooks that slot as `Ham_Item_PreFrame` (ours, war3ft, superhero, the DICE patches), and
scripts/check-ham-slots.py fails the build on two ids for one slot.

