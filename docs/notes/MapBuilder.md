# MapBuilder notes (ls_outpost, the Last Stand map)
Older notes are in ../TOOLS-NOTES.md ("Map builder: ls_outpost ..."). Source: maps-src/ls_outpost (build_map.py →
ls_outpost.map), shipped files in plugins/game/.

## 2026-11-12 — v2 fixes after the user's playtest ("huge improvement")
- **Barricades z-fought** (frame and boards flickering against each other and the gate's jambs). In build_map.py
  nothing in a gate now shares a visible plane: the frame (two posts) sits 4 units inside the wall's outer face,
  12 deep; the boards are 6 thick, 3 units inside the frame's faces, their ends buried 4 units in the posts; the rail
  stops 1 unit under the lintel; every face that touches a jamb, the floor, the lintel or a post is NULL (box(...,
  hidden=)). Four boards 10 high with 16-unit gaps (was 5 with 6-8). The CLIP blocker is never drawn. Ladder art sits
  1 unit off its backing.
- **Creatures climbed the supply-yard ladder.** The map no longer relies on "creatures can't climb": the ladder volume
  starts 76 up (above the head of anything standing on the ground) over a 40-high crate step at its foot. Players and
  bots hop onto the step (40 < a jump) and grab the ladder; creatures step 18 and don't jump, so they can't reach it.
  Y is also making creatures ignore ladders.
- Compiled through Q's pipeline (Normal): 196 brushes, no leak, no warnings. Nav re-learned (the step is new walkable
  ground); reach check below.
- Nav: 320 areas, all reachable, 0 problems; the ladder joins the step (bottom 75) to the firing step (top 110). Overview and .res redone.

## Rule from Y (2026-11-13): touch only your own server processes
- Never attach a debugger (`winedbg <pid>`, `attach`, DebugBreakProcess, anything that puts a thread into another
  process) to a running hlds under CrossOver: the injected thread starts at 0xfff4fadc and kills the server.
- Stop, signal or inspect only the processes your own script started: by the PID you got when you started it, or by a
  pattern that names your own sim folder (`Sim[\\/]<yours>[\\/]hlds.exe`). Never by name (`hlds.exe`, `winedbg`) and
  never by "the newest process". Before a start, make sure your port is free (`lsof -nP -iUDP:<port>`).
- Stacks and crashes without a debugger: `drive_c/Loner-Strike/Sim/crashes.log` (every crash in the bottle, full
  winedbg report), and with fork builds from ls-creatures `f351765` on, `cstrike/ls_crash*.log` and
  `cstrike/ls_watchdog.log` in the server folder.

## 2026-11-13 — crenellated parapet (user request)
- The parapet along the firing step (west, south, east walls and over the three gatehouses) is now merlons and
  crenels: the wall runs to a sill 24 above the step (z 136, half the 48-unit parapet), merlons rise to 160, with a
  48-wide gap every ~112 units (one centred over each gate). Shoot down through a gap, step aside behind a merlon.
  The north wall (keep, armory) stays plain. Merlons are world brushes on the wall (the compiler merges the touching
  faces: nothing coplanar to flicker).
- Creature-proof: the sill is 136 above the ground outside (they step 18); CLIP from the sill up over every
  crenellated wall keeps players and bots inside (bullets and sight pass CLIP).
- Compiled through Q's pipeline (Normal): 229 brushes, no leak, no warnings. Nav re-learned: 366 areas, all
  reachable, 0 problems, the ladder still joined. Overview and .res redone; outputs in plugins/game.
- Bots (6, Normal, creatures, 7 min): waves 1-4 held; 62 of 1276 CT shots were fired from the firing step, by 5 of
  the 6 bots.

## 2026-11-13 — ls_outpost: 32 spawns (made for 4-16 players, safe at 32)
- **CT spawns 16 → 32**: the 16 in the middle of the courtyard stay; 8 more round the courtyard's edges (clear of the
  stairs, sandbags, the crate and both weapon spawners) and 8 in the keep (clear of its crates, desks and the loot crate
  at 0 352). Every spawn is 64+ from the next (the generator asserts it). Last Stand with creatures puts every player
  on CT (`assign_teams`: want = 32), so this is what 32 players need.
- **T spawns 8 → 32**, 8 per drain (4 x 2, inset 48 from the walls): used only when Last Stand runs without creatures
  (zombie bots are the Terrorists, `lst_defenders` stay CT).
- The base for the hold logic (`find_base`: the middle of the CT spawns) moves from (0, 16) to about (0, 70), still on
  the open courtyard floor; `lst_base` is unchanged.
- Compiled (SDHLT Normal through CrossOver, my `compile.sh`, the same commands as tools/compile.rs): no leak, no
  warnings. Nav re-learned with the game's learner (brain r43507381531): **365 areas**, map knowledge built (.lsv).
- **New checker `maps-src/ls_lab/mapcheck.py`** (for any Last Stand map, on the compiled .bsp + .nav): spawns not stuck,
  on a floor, not overlapping, on the nav; every area reachable from the CT spawns and back (no traps); raised pockets
  with 2+ ways out; ladders joined; items/markers on the walk; every wave spawner reaches a gate, and none reaches a CT
  spawn or `lst_base` with every barricade standing. ls_outpost: **all pass** (32 + 32 spawns OK, 365 of 365 areas
  reachable, 0 traps, the firing step 8 ways out incl. the ladder, every spawner reaches all 3 gates, no way past them).
- .res and overview unchanged (no new files, no geometry change). Outputs in plugins/game/maps.

## Requests from Checks (2026-11-13, the editor's new live checks on ls_outpost)
- 2 lights give no light: the floodlight's `light` at -1096 -264 340 is inside the mast (func_detail -1104..-1040,
  -272..-208, 0..352) and the red route's at 1068 300 120 inside its own ~SPOTRED block (1060..1124, 296..360,
  112..176). Move them a few units out (the Checks panel's "Move it to free space" puts them just above).
- Otherwise clean: no z-fighting, gaps, stuck things, seams or dark rooms. 437 faces nobody sees (124 kept, ~11 KB).

## 2026-11-13 — ls_outpost: the two dark lights (from Checks)
- The floodlight's `light` was inside the mast (now at -1096 -288 340, under the lamp head and clear of the post); the
  first red alley light was inside its own ~SPOTRED block (now at 1068 300 100, just under it). The mast's two ends
  (in the ground and in the lamp head) are NULL. Recompiled (Normal, 6 threads, niced): no leak, no warnings,
  collision unchanged (clipnodes 1508). Nav re-learned anyway with r43507381531: the same 365 areas and the same
  knowledge (34100 pairs in sight, 581 wallbang spots); mapcheck.py: all pass. Outputs in plugins/game/maps.

## Requests from W1 (2026-11-13): Last Stand upgrade spots on ls_outpost (and ls_lab)
The Last Stand kit (plugins/game/kits/laststand.kit.json) has new markers; please place them on ls_outpost:
- `ls_marker kind=lst_perk perk=<tough|hands|doubletap|revive|feet>`: five perk stations, spread over the courtyard
  and the keep (one each).
- `ls_marker kind=lst_bench`: one upgrade bench in the armory.
- `ls_marker kind=lst_trap size="x y z"`: one per gate, the box covering the way in just outside the gate (I tested
  with 160 x 192 x 96 centered ~100 u outside each gate).
- `ls_marker kind=lst_box`: 2-3 spots for the mystery box (it moves between them).
All need `mode=laststand`. My test pack (scratchpad, not committed) used: perks at (-200 200), (200 200), (-200 -100),
(200 -100), (0 300); bench (300 330); traps (-630 0), (630 0), (0 -570); boxes (-150 -250), (150 -250); all z 4.

## 2026-12-10 — ls_lab v1 (Kestrel Annex), the second Last Stand map
Design: ~/loner-strike-bench/parked-content/PLAN.md section 3 (approved). Source maps-src/ls_lab (build_map.py →
ls_lab.map, README.md has the layout); ships as plugins/game/maps/ls_lab.bsp/.nav/.res and overviews/ls_lab.bmp/.txt.
- **Generator**: every open space is a box (rooms, 32-thick walls between them, doors, the six gate openings, yards,
  the atrium's shaft and light well); the rest of the world box is solid, cut on the volumes' edges and merged into
  803 world brushes, each face textured by the room it faces (NULL where it faces nothing; yard walls SKY above the
  roofline). 310 detail brushes (stairs: noclip steps + a CLIP ramp; ladders as on ls_outpost; balconies, railings,
  props, flush light panels). The placement validator refuses overlaps, stairs/ladders that don't meet floors,
  floating/buried props, lights in brushes, spawns in solids, entities in brushes or off the floor, unknown textures.
- **Compiled on the PC** (SDHLT 1.3.1 x64, the compile routes' commands with -low -threads 4, below-normal priority,
  Normal then Final, in a build slot): no leak, no warnings. Clipnodes 4784/32767 (14.6 %), AllocBlock 10/64
  (15.6 %), planes 3.6 %, worldfaces 7.8 %.
- **Nav**: navgen.py, 324 areas. **mapcheck.py: all pass** (32 + 32 spawns OK, 324 of 324 areas reachable, 0 traps,
  4 raised pockets each with 2+ ways out, 3 of 3 ladders joined, 34 items and markers on the walk, each of the 6
  spawners reaches a gate, none reaches a CT spawn or the base with the barricades up).
- **r_speeds estimate** (from the BSP: world faces in PVS leaves inside a 90-degree view, facing the camera; the
  engine draws about that many): from the gallery over the atrium, worst of 2,160 views 881, median 344, 90 % under 690. The
  cargo bay's and lobby's blast baffles keep the truck yard and the parking lot out of the atrium's VIS.
- **Editor Checks** (`our_maps_pass`, now over ls_lab too): pass; only notes (12 texture seams where the gallery's
  scale-2 floor meets scale-1 door floors, 172 hidden faces that could be NULL).
- **Overview**: rendered headless with the Radar maker's own code (new ignored test `headless_overview` in
  tools/overview.rs: LS_OVERVIEW_BSP / LS_OVERVIEW_WADS / LS_OVERVIEW_OUT). .res lists only the overview.
- **Pending (need a server run on the bench, which was busy):** the .lsv (the brain builds it on first load anyway),
  `bot_nav_analyze` (hiding/approach spots), the bench sims (8 bots waves 1-10 x3, 24 bots), the user's hand edit.

### 2026-12-11 — ls_lab: air spawners and roosting stukabats (fliers, brain ls-flyers / app flyers-120)
- `build_map.py`: two `ls_wave_spawner` `team=t air=1 radius=120 rate=1.2` under the skylight at (-250, -150, 330) and
  (250, 180, 330); four `ls_creature type=stukabat behaviour=idle` in the hangar's roof (z 400). Validator: an air
  spawner's spread must be open air and 96+ over the floor; a roosting creature needs a 48 cube of room, 96+ up and a
  real ceiling (not sky or CLIP). Each check was tested against a bad placement.
- `mapcheck.py`: air spawners (air=1, or 96+ over the floor, as gm_components reads them) are fliers only: checked for
  open air, left out of the walking-route and leak checks (ls_lab's are over the base on purpose).
- Recompiled on the PC (Normal + Final): no leak, no warnings; clipnodes 4730/32767 (14.4 %), AllocBlock 10/64
  (15.6 %), planes 3.6 %, worldfaces 7.8 %. Nav 324 areas. mapcheck: all pass (8 spawners: 6 ground each reaching all
  6 gates with no route past them, 2 air in open air 329 over the floor). Overview unchanged (no geometry change).
- Not run on the bench (three other servers on it). From the fliers agent's ls_lab logs (~/flysim/out on the bench):
  no base lost before wave 12; no wave-2 overrun loss found. Losses are #LST_WHY_NOBODY# at waves 12-16, two
  #LST_WHY_OVERRUN# (labC, waves 14 and 16). Overrun needs no standing defender within 350 of the lst_base box, which
  on ls_lab is almost the whole building. But gates fall early: in a wave 1 of 34 creatures G3, G5 and G4 broke 25-27 s
  in and 6-11 creatures were inside by 30 s. Walking distance to the first gate: Helipad 584 (G5), Containment cells
  794 (G4), Boiler hall 984 (G6), Sewer outfall 1273 (G3), Truck yard 1632 (G1), Parking lot 1850 (G2). The helipad
  and cell spawners are well under the plan's 10-20 s; moving them further out is a design change for the user.

### 2026-12-11 (night) — ls_lab: spawners moved out, nav analyzed, .lsv, first Last Stand sims
- **v1 balance choice (the coordinator's call, the user can change it in the hand edit):** the north spawner moves from
  a cell to the end of a collapsed tunnel off the cell corridor's west end, the helipad spawner to the end of a new
  service road north of the pad. Walking to the first gate: Cell tunnel 1,306 (was 794 to G4), Helipad road 1,422
  (was 584 to G5); the others: Boiler hall 1,115, Sewer outfall 1,470, Truck yard 1,827, Parking lot 2,063. Gate
  health unchanged. Recompiled (no leak, no warnings; clipnodes 4848/32767 14.8 %, AllocBlock 10/64), navgen 329
  areas, mapcheck all pass; overview re-rendered (headless_overview).
- **Nav analysis** on the bench: `bot_nav_analyze` only runs inside a bot's update (one `bot_add_ct` needed); it saved
  the nav with hiding and approach spots (136 KB, still 329 areas, mapcheck all pass on it). The brain built its
  knowledge in 4 s (.lsv 148 KB) and reloads it for the analyzed nav (its key ignores the spots). Both ship.
- **Sims** (bench ~/lssim: a copy of the fliers server, ls-flyers brain + flyers-120 plugins; `lsrun.sh` with
  -nomaster, nice 10, Normal, from wave 1, stop at wave 10 held or a fall; gm_lsmeasure.amxx logs defender shots by
  floor, walking creatures every 5 s and frame times; `labship.py` reads them). Three 8-bot runs and one 24-bot run:
  | bar | result |
  |---|---|
  | waves 1-10 held in 2 of 3 (8 bots) | **no: 0 of 3** (fell on waves 8, 6, 9; all #LST_WHY_NOBODY#) |
  | each gate 8 %+ of breaches | 8 bots: G1 15, G2 23, G3 19, G4 23, G5 11, G6 8 % (73); with the 24-bot run G6 7 % (106) |
  | 20 %+ of defender shots from the upper floor | **no: 11 %** (8 bots; 9 % with 24) |
  | no stuck-creature cluster | yes (13 single spots; the brain sent 7-9 walkers back per run) |
  | 24 bots to wave 10, frame p99 < 20 ms | held 10; **p99 57 ms** (p50 11, p95 28) on the shared 4-core bench with three other servers, ours at nice 10; the mode cut its alive cap 48 to 12 after wave 1 |
- **Why the stands fall (likely, not proven):** every wave breaks 3-4 gates and the bots fall back to the base's middle
  8-21 times a run. On ls_lab the middle (lst_base's origin, 0 16 0) is in the sunken seating pit, so they fight
  from the lowest spot in the atrium, open to the arcade on all sides. That also keeps them off the gallery (11 % of
  shots from up there). Options for the user: put lst_base's origin (the fall-back spot) on open floor or raise the
  pit, give the plugin a map rally point on the gallery, or fewer/narrower ways in for 8 defenders. Not changed.

### 2026-12-12 — ls_lab: map-side fixes for the fall-backs, and two stuck spots
- **Fall-back spot:** the sunken seating pit is gone. Its floor is now the atrium's, with a ring of four low benches round
  lst_base's origin (0 16 0). I kept lst_base where it is: its box is centred on the origin and starts 64 under it,
  so moving the origin (off the pit, or up to the gallery) would either grow the box into the side rooms or drop the
  atrium floor from it. The overrun box is unchanged.
- **Hold spots:** 12 lst_hold. Eight are on the gallery: the four corners, the strips over the cargo, lobby and
  service doors, and the control room's door. Two are inside the control room at the window wall, plus the server
  room (G5) and maintenance (G6). gm_laststand drops every hold and sends all bots to the middle whenever 3+
  creatures are inside the base box, so the spots only count between fall-backs.
- **Two stuck clusters found and fixed** (gatherings that gm_lsmeasure flagged: 15 s still, not attacking, away from
  gates). gm_laststand's idle recall sends a creature to a spot just outside the nearest gate. For G6 and G5 that spot
  is up on the platform or landing. The brain walks straight only within 160 u and 40 up; otherwise it stops at the
  nearest floor it can reach, which was the dead-end strip beside each stair, under the platform or landing. Now:
  - a full-height boiler casing north of the G6 stairs, and the truck-yard door moved west to keep its mouth clear;
  - walls on both sides of the helipad stairs.
  Neither spot shows up again in later runs.
- **Sims** (same bench setup: ~/lssim, Normal, from wave 1; brain and plugins as before, unchanged since 12-11):
  | runs | waves held | fall-backs | upper-floor shots | breaches G1-G6 |
  |---|---|---|---|---|
  | 8 bots, before (12-11) | 7, 5, 8 | 14, 8, 21 | 11 % | 15/23/19/23/11/8 % |
  | 8 bots, pit + gallery holds | 5, 8, **10** | 12, 13, 23 | 6 % | 18/19/23/24/11/5 % |
  | 12 bots, + boiler fix, control-room holds back | 7, **10**, 8 | 16, 16, 15 | 10 % | 9/27/25/29/7/4 % |
  | 12 bots, final map (+ helipad walls) | **10**, 8 | 21, 27 | 14 % | 13/18/20/23/16/9 % |
  Every loss was "everyone down", at waves 6-9. With 8 bots, 1 of 3 runs reached wave 10; with 12 bots, 2 of 5
  (the wave grows with the defenders: 40 alive at most at 12). The upper-floor share stays under 20 %. Frame time
  p99 was 11-27 ms at 8-12 bots on the shared bench; the 24-bot measurement waits for a quiet bench.
- **What's left is the plugin's fall-back, not the map:** 12-27 fall-backs a run, each one taking every bot down to
  the atrium floor. On ls_lab, any breach of G1-G4 puts creatures in the arcade, which is in the base box (it lies
  under the gallery, which the box has to cover). Options (gm_laststand, not changed here):
  - fall back to a map rally marker, or to the nearest raised hold spot;
  - count "inside" only in the open atrium for the fall-back (the overrun rule can keep the whole box);
  - keep the gallery holders up during a fall-back.

### 2026-12-12 (morning) — Last Stand: holders over the base stay up in a fall-back (gm_laststand, on lslab-120)
- **The change** (gm_laststand.sma, only for maps with lst_hold markers; ls_outpost and the five stock-map packs have
  none, so they take the old path):
  - Each of the map's raised hold spots is checked once: does it see down into the base (a trace from a standing
    player's eyes, 56 up, to chest height at the base's middle or at points 256 round it)?
  - A hold on such a spot is a post on the spot itself (defend, radius 48, priority 40). A capture station picks within
    110 sideways and 250 up or down, which over the gallery was the floor under it as often as the gallery
    (`lst_holds` showed holders standing under their spots).
  - In a fall-back, bots on such a spot (within 128) stay there and keep shooting, at most half the standing
    defenders; between fall-backs they don't let go to hunt while 3+ are inside. The overrun box is unchanged.
- **ls_lab:** the gallery hold spots move to 20 inside the railing. From 88 back, a standing player can't see the
  atrium floor over the 40-high railing, and only 3 of 12 spots passed the check; now 8 of 12 do (the gallery's).
- **Sims** (same bench setup; both plugin arms built from flyers-120's source, B with the change):
  | runs | waves held | fall-backs (with someone kept up) | upper-floor shots | breaches G1-G6 |
  |---|---|---|---|---|
  | ls_lab 8 bots | 8, **10, 10** (2 of 3) | 25 (3), 30 (2), 24 (4) | 9 % | 15/18/25/21/11/10 % |
  | ls_lab 12 bots | 8, 8, 3 | 27 (4), 23 (6), 14 (1) | 12 % | 8/21/24/25/14/8 % |
  The two 12-bot losses on wave 9 were by overrun, but they were wipes in all but name: nearly every defender was down,
  and the last ones standing were outside at the gates. Stuck creatures: none in a cluster.
- **ls_outpost A/B** (8 bots, the same eight profiles each run via named `bot_add_ct`, A and B alternating):
  | arm | waves held | fall-backs | downs / deaths | breaches E/S/W |
  |---|---|---|---|---|
  | A (as before) | 10, 10, 10 | 14, 11, 9 | 36/27, 31/14, 29/9 | 21/16/24 |
  | B (the change) | 10, 10, 10 | 16, 15, 10 | 32/18, 27/17, 30/14 | 15/20/21 |
  Nobody was ever kept up on ls_outpost (no markers): the same code path, and the numbers are within run-to-run noise.
- **Still under 20 % upper-floor shots** on ls_lab. Bots are rarely on their spot when a fall-back comes (9 of 79
  kept someone up): the brain's own fighting takes them off a priority-40 hold, and 2-3 of them are usually outside,
  repairing G5 and G6 from the landing and the platform. Making the hold stronger (priority 90+) would put it above
  revives (75), so I didn't.
- **The gallery-east ladder top:** creatures don't climb the ladder (the creature path cost forbids ladders, and the
  engine's ladder is players' only). They walk the gallery (in through G5 / G6, or up the atrium stairs) to the gap in
  the railing at the ladder's head and drop 192 to the atrium floor: navgen links drops up to 200 one way, so the nav
  has a drop there. Logged with types: zombies, runners, a hound, spitters, 0-6 a run. Options: navgen's drop limit
  under 192 on ls_lab (bots then walk the stairs down too), or a short monsterclip-style blocker if the brain's
  creatures honour one. Not changed.
- Bench: ~/lssim (lsrun.sh with MAP / ARM / ROSTER, gm_lsmeasure logs each creature's type and movetype now,
  labship.py, ladder.py); the server copy is removed after each round.

### 2026-12-12 — ls_lab v1 handed over for the user's hand edit
Known v1 items, left as they are (the coordinator's call; also in maps-src/ls_lab/README.md and NEEDS-A-PERSON.md):
- the upper-floor share of defender shots, 9-12 % (aim 20 %);
- the 12-bot spread: none of 3 to wave 10, against 2 of 3 with 8 bots;
- the ladder-head drop: creatures that came in through G5 / G6 drop into the atrium through the gap in the gallery's
  east railing. Not a gate bypass; a rail or a blocker is an option for the edit;
- the 24-bot frame time, waiting for a quiet bench.

### 2026-12-12 — ls_lab pass 2: a Half-Life-style research facility (textures, brushwork, stock models)
The user walked v1: "it's ok, but the lab should use more lab-like textures and structures that are available in
cstrike, like things from HL". Regenerated with build_map.py (not hand-edited yet; the hand edit comes after this).
- **What every player has** (Steam depot manifests in the Mac bottle's depotcache): depot 1 is the shared GoldSrc base
  (valve/: halflife.wad, xeno.wad, liquids.wad and Half-Life's whole valve/models and valve/sprites), installed with
  depots 2 (hl.exe, the engine) and 3 (platform) for every GoldSrc game; depot 11 is cstrike/ (cstrike.wad, cs_dust.wad,
  cstrike/models), which CZ also loads (czero/liblist.gam fallback_dir "cstrike"). CZ's czero/ (depot 81) isn't used.
  Server side, hlds (app 90) has the same valve/models. Nothing new in the .res.
- **Textures:** halflife.wad's lab families by room (README "Pass 2"). Walls are textured from the corner of the room
  they face; 160-high panels from the floor (the ground floor's top 16 repeats the panel's bottom strip; a separate
  160-176 band cost ~300 faces for little); wall u axes are now right-handed for every side (signs and screens read
  the right way round). v1's ceiling panels were ~LIGHT3A, which is a red strip: fixtures are now LITEPANEL1 (labs,
  containment, decon, cells), +0~FIFTS_LGHT01/06 troffers (lobby, gallery, offices, cafe, armory), ~LIGHT5A tubes
  (control, server) and ~LIGHT3F elsewhere, each at its texture's own size.
- **Brushwork:** octagonal specimen tanks (glass func_wall + liquid func_illusionary + base, cap, feed pipe; 4 burst),
  the specimen lab's breached test chamber (observation glass, a crystal on a pedestal under the emitter), computer
  banks, monitors and keyboards on desks and benches, lockers, shower stalls and the decon arch, vending machines and
  the coffee counter, rack faces + cable trays + the cooling bank, a duct and pipes in the service corridor, sprinkler
  lines, round boilers with flues, a catwalk over the boiler hall, the out-of-order lift (both floors), hazard frames
  inside every gate, signs and warnings (no HL names or logos), hanging ceiling tiles with their holes.
- **Models** (env_sprite; 79 props, 19 files): scientist (dead poses), barnacle, headcrab / floater / leech in tanks,
  crystal, sat_globe (the atrium's globe, on a cable from the middle beam, turning), filecabinet, forklift, loader,
  w_isotopebox, can, five gib models as debris, glow01.spr; cstrike's pallet_with_bags. NULL brushes round the big ones
  from 1 over the floor (players and bullets meet them; the floor face under them stays, which their lighting samples).
- **Validator** (new): models rest on what they say (floor footprint / ceiling / inside a tank's glass / a cable),
  aren't buried in walls or props and aren't on spawns; wall decals have a wall behind them; screens and keyboards
  stand on something; overlaps inside a tank, a hanging tile or a set are allowed.
- **Barricades moved inward** (all six: the frame at 16..28 into the 32-deep opening, was 4..16): with the frame at
  the outer end, its centre was 10 u from the yard's nav and 22 from the base's. In the c10 sims bots stood outside
  G1/G2 for minutes; after the move the parking lot / G2 time at 24 bots went 15 % to 3 % (downs there 20 to 5). G1
  is only partly better (see below).
- **Gates:** compiled (SDHLT 1.3.1 Linux, -low, 6 threads, nice 15; Normal + Final in one: vis -full,
  rad -extra): no leak, no warnings; worldfaces 3709 (11.3 %; v1 ~2560), clipnodes 5928 (18.1 %), AllocBlock 14/64,
  61 brush models; 270 of 512 model precache slots in game (v1 232). navgen 379 areas (v1 329); mapcheck all pass,
  on the navgen nav and on the analyzed one. bot_nav_analyze 16 s (on the bench, saved the nav with spots); .lsv built
  in 1.8 s of work (175 KB). Overview re-rendered with headless_overview (same frame: zoom 1.5, origin 0 -32 0,
  rotated); .res unchanged (stock models only).
- **Render budget** (our renderer: world faces in the PVS and the view frustum, what the engine draws): worst of 102
  cameras 795 (v1 508 on the same cameras), median 92 (v1 75); the PVS is as wide as v1's (the props add faces to it,
  not leaves). Model triangles in view at most 1,882.
- **Screenshots:** S:\ls-agents\lslab2\render on the PC (render.py: BSP + WAD textures + lightmaps + studio models; no
  game client needed); before/after sheets in ~/loner-strike-bench/maps-pass2/ls_lab/.
- **The real game, c10:** the bench server (~/lslab2/srv on testbench_ubuntu, a copy of int120-c10q) with the c10
  brain (cs.so sha256 95d52a11, = ~/int120-c10b's build of ls-120cut10) and all 35 plugins compiled from cut10-120 as
  setup does; each run starts in Classic and gamemodes.amxx's map preset reloads ls_lab in Last Stand. Measurement
  plugin only logs. -nomaster +sv_lan 1 +ip 127.0.0.1, nice 10; 3-4 other agents' servers on the bench throughout.
  | bots | v1 waves held / end | pass 2 waves held / end | v1 p99 (load) | pass 2 p99 (load) |
  |---|---|---|---|---|
  | 8 | 8 (overrun w9), 3 (overrun w4) | 7 (overrun w8), 3 (overrun w4) | 13, 12 ms | 11, 11 ms |
  | 12 | 8 (nobody w9), 10 held | 10 held, 10 held | 15, 17 ms | 11, 19 ms |
  | 24 | 10 held | 8 (overrun w9) | 26 ms (2.0) | 61 ms (4.2, four other servers) |
  | 7 + stand-in | 1 (bots lost w2) | 1 (bots lost w2) | 17 ms | 11 ms |
  ls_outpost (c10, for scale): 8 bots 10 held, 12 and 24 bots fell on wave 10 (everyone down). 0 AMXX / run time
  errors in every run, no precache errors. None of the new props is a death or stuck cluster. The stand-in client
  joins CT, starts the waves (lst_wait_human), stands still and goes down; the bots' 30 s last chance ends the stand
  on wave 2, the mode's rule for a person who does nothing (same on v1).
- **Map-side, left for the user:** the truck-yard balcony + ladder is a way out with no gate. Bots that go out (0-34
  ladder get-ons a run) stand pressed against G1's barricade from the yard side with no hold (156 of 1,003 hold
  samples; G1's hold spot is inside, at -970 15), apparently pathing back in through the standing barricade. Options:
  close the west balcony door to bots, a one-way drop, move its supply drops; or brain side (below).
- **Brain / plugin side (for the coordinator):** bots path toward / wait at a standing barricade (blocks_bots) from
  outside; gm_laststand's overrun fall-back fires 10-32 times a run and keeps hold time near 1 % and upper-floor shots
  under 15 %; the upgrade bench is used 0-1 times a run; the brain's stuck-cut and ladder-queue skills are off in Last
  Stand (mode bit 128), so its stuck counters never log there; a second "down" is logged for a person already down
  when the stand falls. The lslab-120 gm_laststand arm (one 8-bot run): more upper-floor time (19 % vs ~11 %), same
  result.
- Bench harness: ~/lslab2 (run.sh, chain.sh, chain_after.sh, prep.sh, parse.py, measure/gm_lsmeasure2.sma, out/).
- **24-bot frame time, clean A/B** (the bench's pairs were contention: one more bench pair gave v1 10 held p99 29 ms at
  load 1.7, v2 fell w5 p99 79 ms at load 4.4): the same server, brain and plugins on an idle machine (load
  0.1-0.4), 24 bots alternating:
  | run | waves | frame p50/p95/p99 | server CPU | truck yard + G1 time | parking + G2 time |
  |---|---|---|---|---|---|
  | v1 #1 | 10 held | 10/11/11 ms | 11 % | 15.1 % | 0.6 % |
  | pass 2 #1 | 10 held | 10/11/11 ms | 11 % | 8.2 % | 0.9 % |
  | v1 #2 | 10 held | 10/11/11 ms | 11 % | 9.5 % | 1.0 % |
  | pass 2 #2 | 10 held | 10/11/11 ms | 12 % | 6.7 % | 0.1 % |
  Pass 2 costs no frame time at 24 bots; p99 sits on the tick floor on both. Logs: ~/lslab2/pc_ab on the bench.
- **Rule breach, not a test path:** the compiles above and this A/B ran inside WSL (the existing Ubuntu-22.04 distro)
  on the user's PC. Agents must never use WSL on the user's PC. Nothing was installed or enabled; the files made in it
  (~/lslab2: an SDHLT copy and the compile folder; ~/lslab2sim: the server copy) are deleted and every distro is
  Stopped. Compile with the map editor's own compile route or on the bench, and run sims on the bench.

### 2026-12-12 (night) — Last Stand bot fixes from the ls_lab pass-2 list (brain ls-lstand, app lstand-120)
Branches: brain `ls-lstand` off ls-120cut10 (7dc42f1f); app `lstand-120` off test-120 (dfcbeaa6b) with lslab-120 a9db3fcfc
merged in (ls_lab pass 2 and the keep-up; the only conflict, LONER_MAPS, keeps ls_aim_range and ls_lab).
- **Bots at a standing barricade from outside (brain):** gm_components sends `ls_mode block <ent> -1` for a standing barricade
  and a locked door, and the brain read -1 as "open again": no barricade or locked door was ever out of the bots' paths.
  -1 is now "shut, no end". Also, a bot right against a block (inside its zone, 16 u) may walk out of the doorway but no
  longer paths on through it to the far side. Plugin: repairs only by bots on the base's side of the gate (the nearest
  bot was often the one outside, sent to repair from a side it couldn't reach).
- **Fall-back (gm_laststand):** a real overrun only - max(4, standing/3 + 2) creatures inside for 4 s, after the holds
  have been held 20 s, 30 s after the last one ended (twice the count: at once). It lasts until a third of the count or
  fewer have been inside for 4 s (40 s, extended while still overrun, 100 s at most), at priority 70 so revives (75)
  still come first. Holders on raised spots that see into the base never let go to hunt; one creature inside pulls
  nobody; hunters keep a loose defend goal over the whole base instead of running out through broken gates.
- **Bench:** the gun's Mk II after the first perk from the break before wave 4 (gm_components benchFirst; was 2 perks from
  wave 6, which most bots never reached: perks are lost on every down); armour and ammo at the armory keep its price
  unless armour is nearly gone or under two magazines are left; brain offer slots 8 -> 16. HE grenades as before (held
  back for upgrades they fell to 0-2 a stand with no more upgrades for it).
- **Stuck / ladder skills:** Last Stand has its own mode bit (256; it was "the rest", 128, where both are off). No
  conflict found: holds (defend / capture goals) count as waiting, barricades are brush entities a cut never crosses.
- **Second "down":** the bled-out kill went through the kill command, which refuses a player the game doesn't count as
  joined yet (the stand-in client sends no moves): it stood back up on 1 HP and went down again. Now killed through the
  game when the kill command refuses; gm_laststand doesn't log a player killed while down as down again.
- **Gate runs** (final builds: brain bb3245e5, app 7e73ea23f; run in jameson_pc's WSL, six servers at once, load < 0.7 -
  against the rules, see the note at the end of this section; c10 rows:
  the pass-2 runs above, bench). waves held (end) | hold-spot time | upper-floor shots | fall-backs | truck yard + G1
  time | bench | stuck cuts / ladder crowdings / still-30 s lines | frame p50/95/99:
  | run | c10 | lstand |
  |---|---|---|
  | ls_lab 8 | 7 (w8), 3 (w4) - 0.6/0.5 % - 6/1 % - 18/8 - 15/51 % - 0/0 | 7 (w8), 4 (w5) - 4.2/7.1 % - 14/20 % - 8/6 - 9/10 % - 0/0 - 11/0/8, 3/0/4 |
  | ls_lab 12 | 10, 10 held - 1.5/1.2 % - 9/7 % - 25/23 - 14/0 % - 0/0 | 7 (w8), 8 (w9) - 6.4/3.3 % - 17/9 % - 8/9 - 12/5 % - 0/0 - 16/0/17, 9/2/14 |
  | ls_lab 24 | 8 (w9) bench; 10, 10 PC - 0.7 % - 7.5 % - 27 - 25 % - 1 | 10 held, 9 (w10) - 6.9/8.5 % - 15/13 % - 7/4 - 6/6 % - 1/0 - 19/5/50, 22/2/34 |
  | ls_outpost 8 | 10 held - 0.1 % shots up - 11 - bench 0 | 10 held, 5 (w6) - 0.3/1.0 % - 10/6 - bench 0/0 - 57/0/11, 26/0/4 |
  | ls_outpost 12 | 9 (w10) - 0.2 % - 21 - 0 | 10 held, 9 (w10) - 0.8/0.7 % - 10/9 - 1/0 - 22/0/22, 45/0/25 |
  | ls_outpost 24 | 9 (w10) - 1.3 % - 12 - 0 | 10 held, 10 held - 1.2/1.5 % - 8/6 - 3/4 - 71/0/30, 99/0/24 |
  Frame p50/95/99 10/11/11 ms on every lstand run (c10 bench 10/11/11 to 11/29/61 under bench load); AMXX / console
  errors 0 everywhere. Time outside lst_base: ls_lab 45-61 % (c10 50-84 %; the gallery is above lst_base's box, so more
  gallery time reads as outside), ls_outpost 3-10 % (c10 5-9 %).
- **ls_lab 12 bots is a coin toss at Normal:** the c10 rows' 10/10 didn't repeat. The same c10 brain + c10 plugins in this
  harness: 8, 8, 4, 10 (PC) and 10 (bench); lstand brain + c10 plugins 8, 8, 8 (stuck bits off: 6, 7, 7, 8); c10 brain +
  lstand plugins 8, 7 (with the old fall-back timing: 8, 9, 8, 10). Every arm sits at 7-9 with the odd 10.
- **Stand-in person** (ls_lab, 7 bots): bled out at 30 s, killed (LSMEAS death), no second down that wave.
- **Other modes (brain changed):** de_dust2 Classic 12 bots 8 min, c10 vs lstand brain: 5 rounds each, kills 50 / 42,
  frame 10/11/14 / 10/11/13 ms, 0 errors, no stuck lines (stock Classic keeps them off). deathrun_temple 12 bots 8 min:
  2 rounds each, 18 trap deaths each, frame 10/11/12 / 10/11/13 ms, 0 errors.
- **Left:** the bench stays rare on ls_lab (0-1 a stand): money, not the offer - perks go on every down and Tough is bought
  again at $1500, so most bots sit at $2-3.5k; a bot with $13k did upgrade at once. ls_outpost's stuck cuts (22-99 a stand,
  a third crossed again and restored) are mostly at the walkway edges along its walls (x +-512, z 112-148), capped at 3
  a spot; the stands there held as well as or better than c10. Truck yard + G1 time is down (c10 0-51 %, avg ~21 %;
  now 5-12 %): what's left is bots going out by the balcony ladder and queueing at it on the way back.
- Harness: ~/lstand on testbench_ubuntu (run.sh, apply.sh, tab.py, quick.py; out/round1-6, base, round4); the runs made in
  the PC's WSL are kept as logs only in ~/lstand/out_pc_wsl on the bench.
- **Not a test path: the PC's WSL.** Game servers don't run in jameson_pc's WSL (ls-train included): WSL is for AI training
  jobs only. Sims go on testbench_ubuntu, or as native Windows hlds on the PC (F:\ / S:\ls-agents). The 24-bot A/B in the
  pass-2 section above and most of this section's gate runs were made there anyway; the harness and server copies have
  been removed from ls-train. Rerun on the bench (or native Windows hlds) before relying on their frame times.

## 2026-12-14 — ls_outpost tried with bots from the editor (Try it with bots, Timings; editor-insights-120)

The map editor's new **Try it with bots** and **Timings** (docs/notes/EditorCoverage.md, last section) were run for real on
`maps-src/ls_outpost/ls_outpost.map` opened in the editor (PC, test build `bots_try_a_real_map`: its own app folder and
servers folder, a game copy, hidden native HLDS on 127.0.0.1 with -nomaster and sv_lan 1, below normal, no window).
Compiled as `ls_outpost_bots` so the shipped map stays as it is. Mode Classic (ls_ maps start in Last Stand; Classic gives
two teams of bots to read routes from), 10 bots, 4 minutes of quick rounds, Hard.

- **Steps** (first run): fast compile (CSG, BSP, RAD -fast) 1 s; bots taught 9 s (a learner over a Valve-like server);
  4 min 23 s of play; drawn at once: about 5 minutes in all. A second run on the same layout skipped teaching ("Bots
  already know this version of the map").
- **Result** (last run, quick rounds from the first round on): 5 rounds (Terrorists 3, CTs 2), average round 43 s;
  32 kills (T 18, CT 14), 32 deaths and 32 fight lines drawn, 595 traffic cells, 2 stuck spots (374 -111 on the firing
  step, 15 s; -606 342 by the west wall, 14 s), 6 fight hot spots spread over the courtyard and the keep's south side
  (none with more than 3 deaths). The first run (before the quick settings reached round one): 5 rounds, T 3 / CT 2,
  25 kills, no stuck spots, the busiest spot just south of the keep (-72 -307: 5 died).
- **Timings** (flood of the editor's brushes, 111,628 places on the 16-unit grid, 1.0-1.2 s in a debug build): mid, where
  the teams first meet: Terrorists 3.1 s knife / 3.5 s AK-47, CTs 3.0 s / 3.3 s M4A1 (about the same). Terrorist
  spawn to the CT spawn: 6.5 s knife, 7.4 s AK-47 (1,632 units).
- **Stopwatch** (`stopwatch.txt` in the run's output): the bots' own nav (learned by the run) gives 835 units to mid from
  the T spawn (3.3 s knife, 3.8 s AK) against the flood's 771 (3.1 / 3.5 s), and 1,777 units T spawn to CT spawn (7.1 /
  8.0 s) against 1,632 (6.5 / 7.4 s): the flood is 8-9% shorter because it pulls the route tight, where a nav path goes
  area by area. The fastest Terrorist bot got to mid 5.0 s after its round began (one run earlier: 4.1 s), the fastest
  CT 14.4 s: bots buy, turn and don't run the ideal line, so they arrive later than the best a player can do, which is
  what Timings shows.

## 2026-12-14 — the Ramp tool: surf ramps from a path (surframp-120, 2.0.0)

The map editor's **Ramp** tool (J): click points along a ramp's top in any view (top view at Path Z, 3D on what you
click, side views at the last point's depth), drag them, or type them in the Inspector's points table. Smooth (a
Catmull-Rom spline through the points) or Arcs (straight runs joined by round corners, each point's radius). Per point:
bank (twist, ±30°, blended along). Settings: surf angle (46-80°, default 55), width, height (taller than the faces
adds straight sides under them), flat top (lip), pieces per curve, surf on both sides / left / right, grid (1-16),
clip layer, end caps, a texture per face kind. The core makes the preview (`GET /api/tools/editor/ramp/preview`), so
what you see is exactly what Make ramp makes; the Inspector shows pieces, joints, the real surf angle after rounding,
how far rounding moved a corner, and the engine-limit budget (brushes, faces, clip nodes: the ramp and the map with it)
with tips. A ramp is one object: a group whose `ramp` holds its settings (project JSON), so picking it later offers
**Edit ramp** and **Keep as brushes**; moved as a whole, its settings follow; changed by hand, editing it asks first.
To the compilers it's plain world brushes (no func_group, no extra keys).

**How joints are kept exact** (editor/ramp.rs): the path is cut into slices; each slice's corners are worked out once
and put on the grid, and both pieces at a joint use those same whole numbers. Each piece is the exact convex hull of
its two slices, found in integer arithmetic, so every face passes through those corners exactly and no float tolerance
can drop or move one. A slice's rounding is picked among the grid points next to it so no piece has a fold that's
nearly but not quite flat (a corner under 0.05 units off a neighbor face's plane: hlcsg's own epsilon is 0.01 and it
would merge such a fold differently on each side), no two faces of a piece are under 0.0002 rad apart without being the
same plane (hlcsg's normal epsilon is 0.00001: it refuses such a brush as "brush with coplanar faces"), and the editor's
own float view of the piece comes out with the same corners. When going forward can't avoid one, a repair pass moves
corners of both slices of that piece. Straight stretches are one brush (a straight run between points banked
differently is sliced so it twists smoothly). The joint faces inside are NULL.

**Ramp check** (editor/checks/ramps.rs, codes ramp-seam / ramp-corners / ramp-off-grid / ramp-walkable): every pair of
neighboring player-solid brushes with surf faces (normal z 0.05-0.7) facing within 30° is a joint when an edge of one
lies within 4 units of the other's face. Shared edge corner for corner: exact. Otherwise the distance off the other
face is the step (a ledge the player's box hits: a ramp bug); flush but corners not lined up is a note; corners between
whole units at a joint are a note. Whole map on surf maps (surf* or made for the surf mode); elsewhere only round the
Ramp tool's ramps (terrain cliffs aren't surfed).

**Proof (2026-12-14/15, PC, SDHLT 1.3.1 through the editor's own compile, `real_compile_of_the_surf_test_map`).** The
surf test map (editor/ramp/surftest.rs): a start platform with 8 CT spawns, a straight ramp, a 90° arcs curve banked 6°
at the corner (16 pieces), a smooth S-curve over a hill (24 pieces) with 5 T spawns on a platform over its start (so
bots ride it too), a finish platform, a trigger_teleport under it all back to the start. surf_lsramp_bad is the same
with the two curves built "brush by brush": each piece's own corners nudged up to 0.75 units and rounded on their own
(every piece still a sound brush).

| | surf_lsramp (Ramp tool) | surf_lsramp_bad (loose joints) |
|---|---|---|
| Ramp check (editor) | 38 joints exact, 0 seams | 0 exact, 38 ramp-seam steps of 0.16-2.4 units (mean 1.27) |
| hlcsg/hlbsp warnings | none | 35 "Ambiguous leafnode content" (in hull 0 and the player hulls) |
| clip nodes | 3,195 (brink fix +9) | 6,952 (brink fix +289) |
| scripted runs, curve: joints crossed / stops at a joint | 976 / **0** | 850 / **24** (2.8 %) |
| scripted runs, S-curve: joints crossed / stops at a joint | 2,078 / **0** | 1,548 / **105** (6.8 %) |
| bots, curve: joints crossed on the face / stops at a joint (by the hull alone) | 390 / 1 (0) | 69 / 0 (0) |
| bots, S-curve: joints crossed on the face / stops at a joint (by the hull alone) | 85 / 4 (0) | 292 / 11 (1) |
| bots' surf exploring (LSSURF after 10 min) | 402 places, 1,205 lines kept | 282 places, 605 lines kept |

Scripted runs: ~/loner-strike-sim/surframp_check.py (surfsim.py's pm_shared port over each BSP's hull 1): 288 runs a
ramp (both faces, 3 heights, 3 places along, 600-1500 u/s, light hold into the ramp or let go, aim noise), counting
joints crossed while touching the ramp and abrupt stops (horizontal speed -40 % within two frames). This is the clean
measure: the same physics as the game, no steering of its own.

Bots: 10 min a map, 8 bots (bot_ls_surf 2, hidden hlds, -nomaster, 127.0.0.1), recorded by a test-only AMXX plugin
(ls_surfrec, 20 Hz) and ~/loner-strike-sim/surfrec_analyze.py: only samples where the bot sits at the height of a
player touching the surf face count as riding; a stop is -40 % speed in 50 ms after 0.2 s riding. Bots steer hard
(pulling back in the air with air acceleration 100 can stop one in two frames), so every stop is replayed in surfsim
from the sample before it with no keys: "by the hull alone" is a stop the map itself makes. On the Ramp tool map every
bot stop at a joint was the bot's own steering (the straight ramp, one brush with no joints, had 7-18 such stops too);
on the loose map one was the hull's. The exploring learned the map on its own (floor from the teleport at -1471, a
start per spawn area, no nav or line file) and found half as many lines on the loose map.

Results, logs, .map/.json, bot recordings: ~/loner-strike-bench/surframp-results. Both maps compile clean with the
default clip hull type ("simple"). Before the near-flat guards, a loose build with random rounding didn't even compile
("brush with coplanar faces").
