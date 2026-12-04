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
