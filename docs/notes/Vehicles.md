# Vehicles agent notes (1.1.1 item 3: rides, driving, Racing)

Brain branch `ls-veh` (worktree ~/regamedll-veh, off ls24), app branch `vehicles` (worktree ~/loner-strike-veh, off main).
Sims on the test bench, server B only, files in ~/sim/vehsnap (B backed up there first: B-full.tgz + B-manifest.md5).

## What's in the brain
- `cs_bot_ls_ride.cpp` (bot_ls_ride 1, off by default; Fun, Zombie Escape and Racing turn it on):
  - movers read from the map: func_train, func_tracktrain, func_plat/func_platrot (rides) and func_vehicle (driven);
  - stops: a func_train's path_corners with a wait or a wait-for-trigger (a teleport corner: no ride across it), a
    track train's dead ends and the path_tracks that stop it, a lift's top and bottom, and anywhere one is seen
    standing still (learned as the map plays, kept between rounds);
  - floors: traced on the mover itself (TRACE_MODEL), every surface with a player's height of room over it - a
    flatbed's top, a cage lift's floor and roof; boarding uses the floor most nav areas beside the stop fit;
  - boarding areas: nav areas within 56 u of the mover's box at a stop, a step or jump up (44) or a drop down (90);
    a ride between consecutive stops is linked in the nav (ConnectTo, like the map I/O's teleports) and costed as
    its time at a run plus the wait (+1500 when it waits for a trigger nothing known sets off);
  - ghost areas: nav learned on top of a mover where it stood at map start - no way while it's elsewhere;
  - starters: buttons/triggers whose chain (multi_manager, relay, multisource) reaches the mover's name; one that
    waits for a trigger is set going once 7 in 10 of the bots that want it are aboard (or after 25 s): by a rider
    in reach (use, or a shot for a shootable button), else the rider nearest a starter gets off to press it;
  - a door shut across the way on (a cage lift's door) is opened by whatever reaches it (the same chain read);
  - the ride: walk to the stop, wait beside it 24 u back from the rails, step on (a jump up if needed), stand in
    the middle (riders spread along the long side), get off at the stop the path leaves from; a joyride
    (bot_ls_ride_joy 0-1) gets on at a stop, rides at least 300 u and gets off where it got on (or passing it, for
    a ride that never stops); a bot found standing on a mover that moves rides it to its next stop;
  - `ls_ride`, `ls_ride stats`, `ls_ride reset`; tests: `ls_ride go <mover> [stop] [n]`, `ls_ride drive [n]`.
- Driving (same file): get to the vehicle's controls (func_vehiclecontrols, or the whole vehicle), stand on it,
  use; the way planned on the nav for the vehicle (no ladders, no steps over 22 u, ways narrower than the vehicle
  25x the cost - clearance traced once an area), pure pursuit on it (look-ahead 140 + 0.4 x speed), the wheel
  stepped toward a lock that grows with the angle off, gas eased into bends (a better driver brakes later and
  less), backs out when it goes nowhere for 1.5 s, turns on the spot backing up when the way on is behind it.
  bot_ls_drive 0-1: how keen a bot with nothing to do is to take a vehicle for a drive (Fun mode 0.3).
- Zombie Escape (`cs_bot_ls_ze.cpp`): when the escape has no nav of its own (only "round the end's switch"), and a
  ride stops within 900 u of the end, the humans get on that ride where it starts and stay on.
- `cs_bot_ls_race.cpp` (ls_mode race on|off|status, from gm_race): the course read from the map (start where the
  vehicles stand or the spawns; finish the trigger furthest along the nav, else the furthest area; a circuit if the
  far end comes back to the start another way: laps), checkpoints every ~700 u written to maps/<map>.lsr; bots race
  to their next checkpoint (at the wheel if the map has vehicles), no fights (LsModeLetsBe) unless gm_race_pvp.
  ls_mode_ver is 6.

## Sim numbers (server B, brain ls-veh)
- fun_rollercoaster (Fun, bot_ls_ride_joy 1, 8 bots, 5 min): 8 joyrides picked, 6 boardings, 2 departures with
  riders (a bot with nothing on presses 'start' for them), 2 rides done getting off at the station as it passed
  (+1 off at the wrong place), 0 falls, 2 give-ups.
- ze_cardinal_corp_v1: elevator read right (4 ride links) but in 5 min of ZE (infection held off) no human got as
  far as it; the escape train has no nav at its platform. ze_blackmesa_cave: "the escape is a ride" (the heli),
  all humans heading for it at its first stop. ze_atix_apocalyptic_dp: the heli's stops are in the sky (its
  landing is a stop seen only once it stands there - from the second round).
- ka_kart-race (Racing, karts, 8-10 bots, 6 min rounds): course 23354 u, 26 checkpoints; a winner in 2 of 6
  rounds (3:00 and 2:34), the rest ran out of time with the leaders at checkpoint 12-25; he_kart-race: 1st 3:51 and 2nd 4:19, then 1st 1:46
  and 2nd 1:48. Getting in fails often at the start (20 karts packed in a box), wedges and orbits remain.
- Driving on gahhhhh / crazycar: in and out works, the steering conventions checked against the vehicle's own
  velocity (nose = -v_forward of its angles, + wheel turns left, same way reversing); tight spaces still beat it
  (the vehicle's own "turning into a wall" check resets the wheel).

## Findings
- fun_derprace (GameBanana 93463) is a race on foot, not karts: no func_vehicle. Its nav doesn't learn (4 areas):
  left out of Racing for now (see the requests below).
- Kart maps drop their players into the karts from chutes far above: the nav learner now also seeds beside each
  func_vehicle (ka_kart-race 13 areas -> 1401). Learned navs: ~/sim/vehsnap/out on the test bench
  (ka_kart-race, he_kart-race, crazycar, fun_rollercoaster) - not uploaded anywhere.
- GameBanana has few CS 1.6 race maps: ka_kart-race and he_kart-race are the karts; NIPPER's Crazy Vehicle Pack
  (crazycar, supercrazycar, crazycar_v2, crazytank...) are vehicle arenas, better as Fun maps.
- ze_cardinal_corp_v1: the escape train's platform has no nav (the nearest area is 238 u below its floor: the
  learner never got past door_train), so the train can't be boarded with today's nav; the elevator shortcut
  (elev_final, a cage behind door_final) is read right: 2 boarding areas each end, 4 ride links.
- fun_rollercoaster's cars are track trains that loop forever at 600 u/s once 'start' is pressed: a joyride.
- Crazy tank: NIPPER's crazytank maps (GameBanana 97076, "Crazy Vehicle Pack") - a drivable tank (func_vehicle
  'ctank', 400x180, crushes for 100), motorcycles (func_vehicle, 700 u/s) and fixed .30 cal emplacements (func_tank
  + func_tankcontrols). blahhhh's "crazytank" button only fires env_explosions under a prop.

## Requests
- (for whoever learns navs) fun_derprace learns 4 areas: worth a look in the learner; and ze_cardinal_corp_v1
  wants its escape train platform in the nav (learned with door_train open).

## Round 2 (after the first report)
- Driving: other vehicles ahead are moving obstacles, no faster than a point can be turned onto (w d / 2 sin),
  the bend further along eased into, patient unsticking. ka_kart-race, 10 bots, 36 min: a winner in 5 of 6
  rounds (2:17-3:08), was 2 of 6.
- Nav learning seeds beside trains, track trains and lifts too, and `bot_ls_nav_drop <units>` (0: the stock 200)
  joins generated areas with deeper jump-downs. Navs learned this way live in ~/sim/vehsnap/out on the bench.
- Zombie Escape: focused fire at holds and ride waits, named doors nothing opens kept out of the paths (walls),
  unnamed doors no longer holds, escape rides boarded where the ride was seen landing.
- What still keeps ZE humans from escaping, per map (12 bots, 10 min a map):
  - ze_cardinal_corp_v1: the humans' spawn isn't joined to the rest of the nav (no path out: they pace the spawn
    hall); the escape train's platform still has no nav beside the train (the seeds find only the trench).
  - ze_keep_surviving_dp_v2: every human stalls about 1660 u short of the escape at (-1152, 2560, -1120), where
    the way on is a drop into water past func_water curtains - not in the nav (deeper than 200).
  - ze_blackmesa_cave: the humans head for the heli (stop 0) but never reach its pad in time ("it isn't coming").
  - ze_HTC_level1: humans held at its swinging (unnamed) doors - fixed (no holds left), but the zombies still
    catch them within ~990 u of the spawn (0 of 6).
  - ze_atix_apocalyptic_dp: 0 of 10 rounds in 20 min; no human reached the heli's call trigger, so its landing
    was never seen.
  - Human wins: 0 of 11 rounds before these changes (keep 0/1, cardinal 0/3, HTC1 0/2, blackmesa 0/5), 0 of
    about 30 after (keep 0/4, cardinal 0/1, HTC1 0/11, blackmesa 0/5, atix 0/10). keep_surviving with jump-downs
    to 480 learned: no change (the stall at 1661 u isn't that drop).

## Round 3: Zombie Escape escapes
Moved to docs/notes/ZE.md (branch ze-escape, brain ls-ze2): the shipped ZE maps one by one, what was fixed, the
win counts before and after, what each map still runs into and the relearned navs.

## Round 4: vehicle combat and mounted guns (1.1.1)
Brain branch `veh-combat` (worktree ~/regamedll-vc, off ls24), app branch `veh-combat` (worktree ~/loner-strike-vc, off main).
Sims on the dev PC, WSL `ls-train`, in a private copy of the soak server (~/vc/srv, run.sh / rungdb.sh, port 27125).

### What "Crazy Tank" is
NIPPER's Crazy Vehicle Pack maps (crazytank, crazytank_x, supercrazytank, as_crazytank*, de_crazytank, xmas_crazytank,
ow_cc_crazytank; on the user's servers, not in the repo). The drivable tanks are plain func_vehicles with no gun; the
"mounted guns" are the maps' func_tank (.30 cal machine guns, 20 dmg, 8 rounds/s, +-90 deg) and func_tankmortar (the
cannon, 200 dmg, one shot every ~3 s) used through func_tankcontrols. crazytank_x, de_crazytank and xmas_crazytank have
the cannon; crazytank and supercrazytank only machine guns. crazy*/supercrazy*/megacrazy* names now suggest Fun.

### Game side (`dlls/ls_vehicles.cpp`, mp_ls_vehicles 1; 0 plays as stock)
- Rams: each think of a moving func_vehicle, anyone in its sweep ahead (behind when backing up) closing faster than 120 u/s
  takes (closing - 100) x 0.3 x mass (kart 0.5, car 1, tank 1.5; max 200) and is thrown; the driver is the attacker, so
  team damage follows mp_friendlyfire. Into another vehicle: both vehicles hurt, the people in the one hit jolted (max 60).
  Pinned (the stock Blocked, a flat 150 before): speed x 0.25 x mass every 0.3 s, at least 5.
- Vehicles have health by footprint (kart 250, car ~800, tank ~1800); bullets do a quarter to a big armored one, blasts and
  rams 1.5x; at 0 a blast (hurts who's on or beside it), the driver thrown out, smoke, can't be driven till the round restarts.
- Mounted guns: a machine gun has a belt (mp_ls_mounted_belt 60) and a reload (mp_ls_mounted_reload 3.5 s, R reloads early);
  a cannon reloads between shots (at least 2.5 s). The gunner sees "Gun: 47 / 60" / "reloading 2.1" / "Cannon: ready".
- Shooting from vehicles needed nothing: the stock game lets drivers and riders fire (only func_tank control blocks weapons).
  Drivers have standing accuracy (their velocity is zeroed); left as is.
- `ls_veh`: every vehicle's health and the counts (rams, teammates rammed, ram kills, vehicle rams, pins, wrecks, gun shots).

### Brain side (`cs_bot_ls_ride.cpp`, bot_ls_vcombat 1)
- At the wheel (every 0.3 s): drives off when hurt (hp under 30-55 by aggression) or outnumbered (foes >= friends + 2-4);
  a run at someone on foot when the way is open (traced at the vehicle's width), level, within 1100 u, nobody of its own
  near the line (35-95% by aggression), flat out once lined up, called off if a teammate steps in; out to fight when
  someone's close (350-650 u by aggression) and it's slow, or it's stuck/falling apart under fire; back in once the
  fight's over (5 s without seeing anyone, vehicle free, within 1500 u).
- On foot (every 0.5 s): into a free vehicle within 450 u to get away when hurt; within 500 u (and under 40% of the
  distance) to chase someone gone out of sight 1-6 s and over 700 u off; onto a free mounted gun within 900 u whose arc
  covers where the enemy was (the patient more often); off it after 12-22 s with nothing in its arc, someone close outside
  it, or shot from outside it. On the gun: aim led a little (a cannon at the feet), bursts, fires only lined up, nobody
  of its own in the line, not while reloading.
- Driving: its own team on foot ahead are obstacles (round them, else brake); wrecked vehicles are never taken.
- Aim (SetAimOffset): error x (1 + own vehicle speed / 300, +0.5 at the wheel, + target's vehicle speed / 450), max x4.
- Tests: `ls_ride gun [n]` sends n bots to the nearest free guns (`ls_ride drive [n]` as before); `ls_ride stats` has the
  fight and gun counts.
- Modes: Fun turns both on; Racing has bot_ls_vcombat 1 and gm_race sets mp_ls_vehicles from gm_race_pvp (a plain race
  keeps bumps harmless and karts whole); base.cfg sets both 0, so classic and every other mode play as before.

### Sim numbers (the dev PC WSL, Fun rules, 12 bots, 10 min a run; `ls_ride drive 4` and `ls_ride gun 2` sent every
minute so there's driving to measure; logs in ~/loner-strike-sim/vc/runs.tgz)
| | crazytank (t9) | de_crazytank (t10) |
|---|---|---|
| drives / failed get-ins | 16 / 27 | 8 / 7 |
| in a fight at the wheel | 5 s (trigger down 2 s) | 3 s (0 s) |
| out to fight / back in | 3 (all "falling apart") / 0 | 1 (stuck) / 1 |
| drove off hurt or outnumbered | 1 | 3 |
| chases (on foot into a vehicle, or a driver going after someone) | 1 | 6 |
| escapes into a vehicle | 0 | 0 |
| deliberate rams | 0 | 0 |
| rams on people (game side) | 0 | 4, all teammates, 0 hp (friendly fire off) |
| vehicle into vehicle / wrecks | 19 / 3 | 0 / 1 |
| mounted guns manned / gave up getting there / time on them | 2 / 9 / 10 s | 3 / 28 / 25 s |
| gun shots (bot thinks with the trigger down) / gun kills | 1 / 0 | 118 / 1 ("tank") |
| crashes, server hangs | 0 | 0 |
Earlier runs: de_crazytank t6 had 4 kills with the guns in 10 min (one bot on the cannon side); the crazytank runs
before the "tall vehicle" fix had no tank drives at all (FreeVehicle measured from a vehicle's top: a 210 u tank was
never "near").

### What the sims showed, and what's left
- Fixed on the way: the gun phases ran into the ride code's mover lookup with no mover (a crash on -1, found with gdb in
  WSL); bots lost the gun by drifting 30 u (now held on the spot); the use key didn't let go (DetachTank now); guns with
  no nav at their controls are skipped, a gun two bots fail to reach is left 90 s; func_vehicles under 40 u wide (the
  motorbikes) weren't read as vehicles at all; tall vehicles were never "near"; a person running into a slow vehicle
  counted as a ram (now the vehicle's own speed, at least 150 u/s).
- Fights at the wheel are rare: bots drive to random far spots, and on these maps fights mostly happen elsewhere. The
  "going after them" chase helps a little (6 on de_crazytank). Deliberate rams: none in 40 min of sims - RamWorth (open
  ground traced at the vehicle's width, level, 180-1100 u) almost never holds on these cluttered maps. Next: a looser
  check (the nav path's straightness instead of three traces), and rams from chases.
- Teammates still get rammed from behind by a driver catching them up (jeep, 150-180 closing). Harmless with friendly
  fire off, a real mistake with it on: the team-avoidance in LsRideDrive needs a look (likely the reach is too short at
  jeep speed, 550).
- Getting to mounted guns fails most of the time (28 of 31 on de_crazytank): most of the controls stand on towers reached
  by ladders, and the path stops short. Test sends from up to 4000 u inflate this (the real pick is within 900 u).
- Getting in fails often too (27 of 43 on crazytank, mostly the motorbikes: "on its controls 0"), as in round 1.
- crazytank_x (the cannon map) has no nav here; not simmed. Escapes into a vehicle (hurt, a free one within 450 u) never
  came up.
- Not done: bots as passengers (riding a teammate's vehicle to shoot from it); humans already can.

### Round 2 (brain ffb3a0d..HEAD on veh-combat)
- Rams: the straight line traced at the vehicle's width, else along the drive's way when that's under 1.5x straight
  + 250 u (RamWay); 150-1300 u, level within 120 u; the ram follows the way, replanned twice a second.
- Teammates: looked for ahead as far as it takes to stop (speed^2/700 on top), followed at their pace or passed at
  walking pace over theirs, braked hard (30 over the pace, not 120); never backed into one behind; no "unsticking"
  while it's stopped for them; drivers wait (up to 8 s) for a teammate hopping on.
- Drives of its own head where the fighting is (75%): its own last sighting over 700 u off, else the newest spot its
  team saw someone (shared ring of 24, last 45 s); back in after a fight the same way. A goal the drive's way snaps to
  right beside the vehicle picks somewhere far it can reach instead (crazytank_x had 13 "arrivals" in 0.2 s).
- Guns: only when the nav path from the bot reaches the area at the controls (ShortestPathCost, ladders count), the
  stand point checked at the controls' foot; walked to by the path, then the last steps; 30 s + 1 s per 100 u.
- Getting on: right beside a vehicle and not on it after 2.5 s, the bot is put up onto its floor (a hull check for
  room, no wall between) - the motorbikes' narrow seats.
- Ride along: a bot near (700 u) a teammate at the wheel of a car, jeep or tank (not karts or bikes) that's stopped
  hops on behind the wheel (2 riders, 3 on a tank), holds its spot, fights as usual from it, gets off when the driver's
  gone and it stopped, when it's stopped with someone close, or after 12 s stopped.
- crazytank_x: nav learned on the bench in 60 s (676 KB; ~/loner-strike-sim/vc/runs-round2.tgz has it).

| 12 bots, 10 min, drive 4 + gun 2 sent a minute | crazytank before / after | de_crazytank before / after |
|---|---|---|
| teammates rammed | 0 / 1 | 4 / 3 (14 mid-round, before the passenger and reverse fixes) |
| ram attempts (straight / along the way) | 0 / 1 + 0 | 0 / 0 + 1 (2 in the run before) |
| in a fight at the wheel (trigger down) | 5 s (2) / 6 s (1) | 3 s (0) / 8 s (2) |
| drives toward the fighting | - / 11 | - / 6 |
| drives, failed get-ins, hop-ons | 16, 27, - / 13, 23, 10 | 8, 7, - / 11, 7, 8 |
| chases / escapes / drove off | 1 / 0 / 1 -> 3 / 0 / 1 | 6 / 0 / 3 -> 5 / 1 / 1 |
| guns manned / gave up | 2 / 9 -> 3 / 9 | 3 / 28 -> 0 / 24 |
| ride along: tried / on / time on (in a fight) | - | - / 11 / 8 / 36 s (0 s) |
crazytank_x (first sims): 7 drives, 21 failed get-ins; its cannon manned twice (3 s, nothing in its arc), 6 give-ups.

Still open after round 2:
- Deliberate rams are still rare (1-2 a run): fights at the wheel are short, and most foes are on raised ground or
  behind clutter even along the drive's way.
- de_crazytank's guns stand on towers: bots reach "120 from the controls, 124 below" and stop (the nav there has no way
  up the last bit, the test sends also hand guns to bots mid-fight, who drop them at once). Needs a nav look at the towers.
- Failed get-ins stay high on crazytank/crazytank_x (bikes and mini tanks): the hop-on helps (10 a run) but many fail
  standing on it "not on its controls" - the controls spot for some vehicles is off (round 1's ControlsSpot).
- Riders had no fights (0 s in 36 s riding); passengers mostly hop on in quiet moments by design.

### Round 3
- de_crazytank's gun towers (`ls_ride guns` dumps each gun's controls, stand point, nav and ladders round it): there are
  no ladders. The 30 cals in the static tank are reached by a ramp/stair area (#1331, -520 to -408) that the nav has;
  the path is right. Bots failed because a fight drops the MoveTo path and LsModeMove then thinks it's still on its way
  (now re-pathed every 2 s after a fight) and because the test sends hand guns to bots mid-fight. Give-ups now say why:
  20 of 21 on de_crazytank were "out of time" (17) or "someone close" (3). The "gun"/"gun2" pair (z -282) is reached in
  the nav by a link #38 -> #3255 whose area centers are 190 u apart in height - which I first read as a link no one
  could climb (round 4 corrects this).
  No nav was hand-edited.
- Get-ins: the controls box (func_vehiclecontrols, in the vehicle's frame) has no headroom; a bot over a low seat but
  too tall for it now crouches. The "on it, not on its controls" failures are gone: every failure left is "not on it"
  (the vehicle on another level, -60 to -470 u away in height).
- Rams: drivers make planned runs at someone on foot at the vehicle's level (drive at where they were, the ram once in
  sight); chases from further and with the enemy in view when it's over 700 u off.
- Riders may board with a fight near (not within 900 u in view).

| round 2 -> round 3 | de_crazytank | crazytank |
|---|---|---|
| ram attempts / rams started | 1 / 0 -> 3 / 2 | 1 / 1 -> 0 / 0 |
| in a fight at the wheel (trigger down) | 8 s (2) -> 20 s (4) | 6 s (1) -> 5 s (1) |
| chases / drove off | 5 / 1 -> 7 / 4 | 3 / 1 -> 3 / 1 |
| drives / failed get-ins | 11 / 7 -> 10 / 8 | 13 / 23 -> 25 / 16 |
| guns manned / gave up / shots | 0 / 24 / 0 -> 2 / 21 / 103 | 3 / 9 / 0 -> 0 / 16 / 0 |
| ride along: tries / on | 11 / 8 -> 3 / 1 | 0 / 0 -> 0 / 0 |
| teammates rammed | 3 -> 1 | 1 -> 2 |
Logs: ~/loner-strike-sim/vc/runs-round3.tgz.

### Round 4: how a player gets up to gun/gun2 on de_crazytank
- Traced the floor with `ls_ride probe x1 y1 x2 y2 z` (a player-hull trace down every 16 u): the way up is a wide ramp,
  not a climb. From x 772 (z -512) it rises evenly to x 516 (z -331), floor normal 0.82 (35 deg, walkable - the limit is
  0.7), about 240 u wide (y -868 to -628); at the top a flat walkway at z -320 runs to the bunker at the guns' controls
  (x 134, z -322..-230). That's what a human walks.
- The link #38 -> #3255 is the learner's two areas at the foot and the top of that ramp, each reaching onto it: their
  centers are 190 u apart in height over 275 u, but the floor between is continuous. It is not an impossible link, and
  the learner did nothing wrong there, so I didn't change the learner (no off switch needed, nothing relearned).
- Bots do reach and man them: `ls_ride gun 1 3` / `ls_ride gun 1 4` (new: send to one gun) on de_crazytank put a bot on
  "gun" 14 s after being sent from 336 u away, up the ramp; it let go after 15 s with no one in its arc. The earlier
  give-ups were the walk being long (bots sent from the far side, 3000-4000 u, timed out), fights dropping the path
  (fixed in round 3) and the test re-sending guns to other bots ("taken").
- Not run: the comparison relearns of other maps (nothing in the learner changed) and a long Fun sim - the user started
  the tester and the game on the dev PC during this round, so I stopped at the one short low-priority check.
- Logs: ~/loner-strike-sim/vc/runs-round4.tgz.
