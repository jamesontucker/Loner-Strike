# Deathrun agent notes

## Requests from Y
- **Where sim crashes land now (from Y, 2026-11-13):** every crash of any program in the Steam bottle appends the full
  winedbg report (registers, backtrace, modules: what the crash dialog shows) to
  `drive_c/Loner-Strike/Sim/crashes.log`, through the bottle's AeDebug hook (`C:\Loner-Strike\crashlog.bat`). The dialog
  may still pop; the report is in the file anyway. Check it after each run. `~/loner-strike-sim/creatures/crashcheck.sh mark`
  before a run and `crashcheck.sh since <mark>` after it print only the new reports. Builds of the fork from
  ls-creatures `f351765` on also write `cstrike/ls_crash.log` (the faulting address and the stack as module+offset;
  symbolize with `llvm-symbolizer --obj=mp.dll` and the CI's mp.pdb beside it) and `cstrike/ls_watchdog.log` (where the
  game DLL was when frames stopped for 10 s). A dedicated server on those builds ends quietly after a crash (no
  dialog holding its port; `ls_crash_quiet 0` for the old way).
- **The 0xfff4fadc crash** (new thread starting at 0xfff4fadc, only ntdll frames) is a **debugger attach**. Under
  CrossOver's wow64, the break-in thread that `winedbg <pid>` / `attach` (DebugActiveProcess) puts into a 32-bit hlds
  starts at a bad address and kills the server, 100% of the time (reproduced: attach, then detach, then the crash).
  Never attach winedbg to a running server: use the files above for stacks. It isn't in any game code (DR1's mp.dll
  has no watchdog; the stock LSPLAY build does the same).

## From Parity A: QA4 area E self-check failures (2026-11-14)
Brain ls-next3 72cfb7f (run 43580692204), plugins fresh from `tools` c8562711, shipped deathrun.cfg, 8 bots, 15 min a
map, `-insecure`; table in QA4.md (area E self-check), recordings in ~/loner-strike-sim/results/qa4e/ (gm_simrec,
gm_drrec, console, `drruns.py` with DRMAPS set to a sim's maps folder). No crash on any map. For you:
- **deathrun_death**: 313 of 314 runner deaths are one trigger_hurt near (-3540, 170, -219), 4-8 s into the round,
  with no press (0 presses in 45 rounds); 6 finishes (2%). Your DR3 runs at 01:51 and 02:06 show the same.
- **deathrun_jigsaw2**: removed by the user from 1.0 (not supported for bots: puzzle-gated, like dojo). Was: every runner stuck at 81% of the course until the round timer (2 rounds in 15 min), 0 presses.
- **deathrun_starwars**: 7 of 14 runs reach the end but the rounds go to the timer (finishers don't end them); 0 presses
  ("20 traps, 0 the terrorist can walk to").
- **deathrun_temple**: traps fire (10 presses, 23 trap deaths) but only 2 of 77 runs reach the end (3%).
- deathrun_crash_egypt passes (19% finish, traps fire).

## Rule from Y (2026-11-13): touch only your own server processes
- Never attach a debugger (`winedbg <pid>`, `attach`, DebugBreakProcess, anything that puts a thread into another
  process) to a running hlds under CrossOver: the injected thread starts at 0xfff4fadc and kills the server.
- Stop, signal or inspect only the processes your own script started: by the PID you got when you started it, or by a
  pattern that names your own sim folder (`Sim[\\/]<yours>[\\/]hlds.exe`). Never by name (`hlds.exe`, `winedbg`) and
  never by "the newest process". Before a start, make sure your port is free (`lsof -nP -iUDP:<port>`).
- Stacks and crashes without a debugger: `drive_c/Loner-Strike/Sim/crashes.log` (every crash in the bottle, full
  winedbg report), and with fork builds from ls-creatures `f351765` on, `cstrike/ls_crash*.log` and
  `cstrike/ls_watchdog.log` in the server folder.

## Queued after QA round 4 (user, 2026-11-13): fun_allinone with smart bots
The user's favorite fun map, https://gamebanana.com/mods/93446 (fun_allinone by natko, CS 1.6). Get it through Get more /
GameBanana; never ship it. Test case for general fun-map skills, not map-specific code:
- Glass spawn room race; the first out picks the game in a room of 6 "SECURE ACCESS" doors (func_button -> multi_manager ->
  func_door + 56 trigger_changetarget rewiring 18 trigger_teleports).
- Six arenas: HE only, Para (24 trigger_push), Knives, AWPs, Shotguns, Pistols (walk into one of 14 trigger_multiple ->
  game_player_equip spots to pick a pistol; player_weaponstrip on entry).
Brain work, all general: read the map's I/O wiring (button -> manager -> door/teleport/equip) so bots know what a button
does; a chooser behavior for the race winner (random or by preference, maybe what humans played last); teleports whose
destination changes (learn every destination, follow the active one); arena awareness after strip/equip (HE-only fighting
with real grenade arcs, para floating/falling, walking to a chosen equip spot). Check against other fun/jail maps too.
Nav generation must work on it first (user, 2026-11-13): learn a clean nav for fun_allinone with the app's normal
nav learn (not hand-edited), covering the glass room, the chooser room and all six arenas, with every teleport destination
linked, ladders joined, no unreachable or trapped areas in playable space, and the 6,000-area map-knowledge limit
respected. Fix the learner generally (seeding every arena, teleport destinations, trigger_push areas, water) if it
misses parts, and run the nav fixer's reach check on the result.

## Queued after QA round 4 (user, 2026-11-13): vehicles and other interactive func_ entities
General fun-map skills, alongside the fun_allinone work. Bots should understand and use the interactive entities fun maps
are built from, learned from the map's own entities (no per-map code):
- Vehicles: func_vehicle (CS 1.6 drivable cars and boats: get in with USE, steer, exit; drive toward goals, run people
  over, avoid water/edges) and func_tracktrain (drivable trains and carts on path_track).
- Mounted guns: func_tank / func_tankmortar / func_tankrocket / func_tanklaser with func_tankcontrols (man a turret,
  aim it, leave it).
- Lifts and movers: func_plat, func_train lifts, func_door used as an elevator, func_rotating platforms, func_conveyor,
  func_pushable crates (push to climb or block).
- Buttons and valves: func_button, func_rot_button, momentary_rot_button (hold to turn), multisource-gated doors.
- Hazards and movement: trigger_push / trigger_gravity, func_water (swim, breathe), trigger_hurt, func_breakable to
  break through, ladders.
Nav learn has to cover areas reached only by riding or pushing something (link ride start -> ride end). Test on a few
real fun maps with vehicles and turrets from GameBanana (pick popular ones), with the same "general, not overfitted"
check as deathrun.

## deathrun_jigsaw2: what its puzzles need (input for the fun-map / map I/O work, 2026-11-13)
Not a runner-brain benchmark (user: a puzzle map); read from its own entities, nothing per-map in code:
- Start: one func_button `boton1` with health 1 (pressed by shooting it, not USE) -> multi_manager; a
  trigger_changetarget per press rewires `boton1` to the next manager (multi1 -> multi2 -> multi3 -> multi4 -> multi6),
  so each press opens a different start door (puerta1..4) and the same button does something else next time. Bots need:
  "shoot to press", and follow target changes at runtime (read the live target, not the BSP's).
- Timed floor run: each start manager drops 8 floors (`suelo_romper1..8`, func_door with dmg 999, lip -1) at fixed
  delays 9 / 10.5 / 12 / 13.5 / 15 / 16.5 / 17.5 / 18.5 s after the press. Bots need to read the manager's delays and
  cross ahead of the schedule (or know it's too late), not wait for a cycle.
- Simon-says colour game: 4 colour buttons (m_verde / m_azul / m_amar / m_rojo, wait 3) -> managers that toggle
  func_wall_toggle colour walls and use 8 trigger_changetarget (ch_*U / ch_*D) to move each colour's train target up or
  down a step (verde_1..3 ...); `m_allcolors` replays the sequence. Needs: model a manager's effects as state changes
  (which wall/train each press moves) and search for the press order that opens `door_fin_color`.
- Team mini-games: m_azulrojo / m_amarverde (wait 40) with game_text "RED/BLUE TEAM WINS", a trigger_teleport
  `cambiodeteam` -> t_azul, game_player_equip dame_he1/dame_he2 (elites): pick a side, take the equip, fight.
- Traps for the T: 25 buttons with long waits (40-90 s) -> func_door / func_door_rotating / func_train `rodillo`
  (a roller); the button's wait is the trap's cooldown - the "runs the trap" logic should read it.
- Movers and secrets: 11 func_train, 2 elevators on trigger_multiple (wait 23), 17 trigger_teleports (one renamed
  `teledelprinsi` -> ct_go, chained telett0..7), 2 trigger_camera buttons, a secret (`m_secretjop`), timed lava walls
  (juego1_lava1 at 40 s).
Learn result and a brain run on it: see ~/loner-strike-sim/DEATHRUN-NOTES.md.

## Status for the user (frozen 2026-11-14 ~04:50)
Checked on the newest ls-next3 (3b71d06, CI 43594358020) with plugins from tools 567e6f8d, 8 bots, 600 s per map.

| Map | Bots | Runners who reach the end | Notes |
|---|---|---|---|
| deathrun_death | **works** | 27% (47 of 176) | was 1-2%: bots now jump the pit at its edge and land on the spinning stones |
| deathrun_crash_egypt | **works** | 20% (8 of 40); 19-29% in earlier runs | teleports, lasers and traps handled |
| deathrun_temple | partial | 0% here, 3% in QA4 | traps fire (11 presses); runners die on the strip the activator breaks under them |
| deathrun_starwars | removed by the user (was: not working) | none | bots open the start door some rounds, but the start sequence drops the start-room floor, and the activator's side is a teleport network the nav doesn't cover (he reaches no traps) |
| deathrun_dojo, deathrun_jigsaw2 | removed by the user | - | not supported for bots in 1.0 |

User's decision (2026-11-14): starwars dropped from bot support (out of the download, rotation and nav pack; still
playable by hand); temple kept as is. The general fixes made for starwars stay (walkable seams, door links, door buttons).

Recommendation (the user's decision):
- **deathrun_starwars**: drop it from bot support for 1.0, like dojo. Making it work needs the bots to learn its start
  sequence and the activator's teleport rooms, more than fits before QA.
- **deathrun_temple**: keep it. Bots play a believable round (they run, the activator springs traps), they just rarely
  finish. If 0-3% is too low for 1.0, drop it the same way.

## Fun mode round 2 (fun-2 / ls-fun2, 2026-11-30)
Sims on the Linux bench, 10 bots, fun_allinone 600-900 s a run (base = ls24 05ce9f7):
- **Double presses**: a press whose effect overlaps one someone pressed in the last 6 s (or another bot is pressing
  that frame) is left alone, and a toggle is never pressed back (toggle door open, toggled wall out of the way).
  T and CT chooser buttons share the glass doors (`blockdoors`), so the two-at-once toggle can't happen from bots.
- **The laser rounds that remain** are not double presses (0 in every run, base too): the map's `reset` manager fires the
  chooser laser 24 s after the first player walks out of spawn; when the airlock (`blockbutton`, func_train pairs) is
  cycled too slowly nobody picks in time and the spawn side dies. Base 13 and 29 world deaths in 8 and 9 rounds;
  final build 15 in 12 rounds. Tried and dropped (worse in sims): following the presser into the airlock, re-picking
  while on the way to an airlock, fleeing a timed trap (the spawns are inside the laser box).
- **Para**: the arena hunt never ran before (an enemy in the same arena returned first). Steered para: 9 rounds in 600 s,
  87 entries, 0 world deaths, rounds 46-71 s, no draws.
- **Sniper**: bots walk off tower tops while hunting and land in the slow-hurt pit. Drop path costs + edge guard
  (outside fights too unless the path means to drop): deaths after entering 0.25 -> 0.17 a player. Still open.
- **HE**: can't be forced on fun_allinone - its HE buttons stay dead (`hedoorkill`) until the reset trigger, and the
  shotgun room isn't a separate arena (its landing is in the pistols region). Played once naturally.
- **Shoot buttons**: already worked (jail_buyukisyan_csgo: a bot shot the button that opens `hucre_kapisi`). Trap shoot
  buttons (fun_rollercoaster's rock blasts, a deadly hurt switched on) are no longer pressed as a way on.
- Other fun maps (300 s each): fun_minecraft_v2 and fun_atraccions play well as fight maps (atraccions: knife
  fights, its 3 func_vehicle + 1 func_tracktrain ignored); fun_rollercoaster: 8 func_tracktrain coasters, bots
  press `start` and stand on the track (10 run over, 27 trigger_hurt deaths, 0 kills); fun_wall: teleports land off
  the nav, bots fall (36 world deaths); fun_waterpark2: nav splits the park into 8 regions, teams never meet;
  fun_derprace: spawn walled by a breakable, nav learns 4 areas - bots can't run it.

## Odd-map pack in Fun mode (fun-3, 2026-11-30)
GameBanana 97075 / file 298054 (Nipper's maps: blahhhh, duhhh, gahhhhh, whaaa, huhhh). Every one is a bomb map
(func_bomb_target on all five, no buy zones so CS's automatic ones apply, almost no guns laid out) with novelty
rooms: joke buttons (sounds, gravity, a "crazytank"), trap teleports to "hell" rooms and back, a few vehicles.
**Verdict: classic for all five** - no map presets added. Fun mode takes away their bomb and their guns (no buy zones:
buying off), leaving pistol deathmatch across bomb-map layouts; none of their buttons open anything (0 presses).
300 s each, 10 bots, ls24 75f24dd, shipped (classic-learned) navs:

| Map | Fun: rounds / kills / world | Classic: rounds / kills / world, plants |
|---|---|---|
| blahhhh | 2 / 1 / 5 hurt | 3 / 13 / 6 hurt, 1 plant |
| duhhh | 4 / 25 / 3 hurt | 4 / 17 / 1 hurt, 2 plants (1 bombed) |
| gahhhhh | 3 / 14 / 0 | 3 / 15 / 0, 0 plants |
| whaaa | 5 / 32 / 0 | 3 / 20 / 0, 0 plants |
| huhhh | 4 / 29 / 0 | 3 / 16 / 0, 0 plants |

- Teleports: the classic navs link almost none for the map I/O (blahhhh 2 of 11 links, duhhh 0 of 4, gahhhhh 0 of 4).
  Relearning with Fun mode on adds little: these triggers are thin portal sheets (8-16 units deep) in doorways, and
  the map I/O wants 16 units of overlap with an area. Widening thin triggers by a step either side (stash on ls-fun3,
  "portal-thin-teleport experiment") links them (blahhhh 7, duhhh 2, gahhhhh 3, huhhh 4) - but here that mostly sends
  bots into the trap rooms (the map I/O counts any teleport destination as an arena): blahhhh 1 kill in 300 s,
  246 teleports. Not merged; worth it with a "one-way room with no way back = a trap, not an arena" check.
- Classic bots rarely plant on these (0-2 plants in 300 s): the bomb routes go through teleport portals classic bots
  don't use (blahhhh's CT spawn exits are portals, two of them to "hell").
- One Fun run on huhhh (portal build, relearned nav) stalled at 58 s of game time (steamclient "BMainLoop stalled",
  the server ignored SIGTERM); two repeats, the merged brain and the portal build, ran clean - not attributed.
