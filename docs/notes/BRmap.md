# BRmap notes (second map builder: br_valley, a map made for Battle Royale)
The first part of these notes (limits research, first compile) is also in ../TOOLS-NOTES.md ("BR map: br_valley").

## 2026-11-12 — br_valley

### Size: what GoldSrc allows (research)
Everything networked is +/-4096, so that is the box, in z too:
- Engine (our ReHLDS checkout `~/Nextcloud/.../Other/ReHLDS`, `engine/common.cpp`): `MSG_WriteCoord` = `short(f*8)`,
  `MSG_ReadCoord` = `short/8` → +/-4096 at 1/8 unit. Every temp entity (beams, the zone ring, sprites, decals), sound
  origin and AMXX `write_coord` goes through it.
- `cstrike/delta.lst`: `entity_state_t` origin DT_SIGNED 16 bits / 8 → +/-4095.9; `entity_state_player_t` 18 bits / 32
  → +/-4096; `clientdata_t` 21 bits / 128 → +/-8192 (your own prediction only). Other players, crates and items past
  4096 wrap for everyone else.
- SDHLT v1.3.1 (strings in the shipped exes): geometry +/-32768 (`-worldextent`); not the limit.
- Client: far clip (`MaxRange`) defaults to 4096: a big map needs worldspawn `MaxRange` (br_valley: 12000).
- So: playable -3584..3584 = **7168 x 7168 (~182 m a side, ~2.4x de_dust2's width)**, a 256-wide ring of tall cliffs
  behind an invisible clip wall (no box feel), tunnels at z -512, the sky at **z 3584** (open over everything, room for
  a drop-in from ~3000 up). Measured on the nav (shortest walk, 250 u/s): farm → bunker (corner to corner) 10 140 u /
  **41 s**, factory → lumber camp 35 s, west edge → east edge on the main road 37 s, radio hill → gas station 31 s (+50 %
  over the straight line: river, cliffs, mesas). Straight across 29 s. 1-2 minutes of crossing isn't possible inside
  +/-4096; the map gets its size from routing, height (tunnels, rooftops, towers, mesas) and the zone instead.
- Volume: surface 7168² (~51 M u²) + tunnels ~6 900 u of 192-wide corridor + two bunker halls + ~25 roofs/floors
  above ground (town hall 3 floors + roof, 7 roofs with stairs, 3 towers by ladder, the mesas at 320-352).

### What (maps-src/br_valley/)
- `build_map.py` → `br_valley.map` (Valve 220; Tools > Map editor > Import). Tables at the top: pads, mesas, hills,
  roads, tunnels, stair trenches, hatches. Reused ls_outpost's writer (`box`, `stairs`, grid-merge fill, func_detail
  props); added convex `prism` brushes for sloped terrain, a `building()` helper (doors 128, windows, switch-back
  stairs, roof access with a parapet), `ladder()` (func_wall `{CSTRIKE_LE6LAD` + func_ladder, with a backing board),
  stair trenches and ladder hatches into the tunnels, woods (trees whose foliage starts at head height, rocks, bushes)
  from a noise function, a farthest-point spread for spawns and field crates.
- `navgen.py`: **the bot nav without the game's learner** (see "Nav" below).
- `README.md` (the layout), `preview.png` (generator top-down: spawns white, crates yellow, weapons orange, drops blue,
  tunnels purple), `layout.png` (the radar maker's render), `test-tracks.png` (where bots went and died in the sim).
- Ships in `plugins/game/` like ls_outpost: `maps/br_valley.bsp/.nav/.lsv/.res`, `overviews/br_valley.bmp/.txt`
  (~9.6 MB: bsp 4.2, lsv 4.3, overview 0.8, nav 0.3). The compile also installed bsp/nav/res/overview into this Mac's
  game folder (as Playtest does).

Places: town (6 buildings, the 3-floor town hall, sewer below), factory (hall with catwalk and a roof ladder, office,
chimney ladder), farm (barn with loft, farmhouse, silo), radio hill (z 448, tower by ladder, best crate), docks (boathouse,
piers, stairs into the bed), gas station, quarry pit, bunker (roof, two rooms, a bunker complex below), lumber camp
(watchtower ladder), two mesas (fort 352, lookout 320; cliffs, one ramp each), 5 cabins. River 512 wide, 160 deep with
cliff banks: 3 bridges, 2 fords, stairs out by every bridge; plus the tunnel under it. Mode data in the BSP: 28 respawn
points, 32 game spawns, 50 loot crates (tier 1 open/cabins … 5 in the bunker complex, radio tower, fort), 27 floor
weapons, 8 drop spots, `ls_safe_zone` r 5100 at z 1536 + 6-stage shrinker (3400/2200/1300/700/300/0). Day: `cliff`
sky, sun from the south-east at 52°, warm interiors lights, tunnels lit every ~380.

### Compile (Final through Q's pipeline, low priority)
No leak, 1 VIS warning ("Leaf portals saw into leaf", a sliver portal at the backdrop cliff's foot near -3606 1152;
harmless). models 14, planes 30 %, worldfaces 40 %, clipnodes 59 %, worldleaves 62 %, AllocBlock 67 %, lightdata 1.9 MB,
visdata 0.7 MB, 4.2 MB .bsp, 71 textures from cs_dust.wad / cstrike.wad / halflife.wad. Open terrain: VIS can't hide
much (735 of 1336 leaves visible on average); hills, woods, buildings and the river cliffs break sightlines.
One compile hung in sdHLVIS (0 % CPU at 22 %) while the Mac was loaded; Stop then stayed on "Stopping…" (the job waits
on wine); restarting the dev server cleared it (for Q).

### Nav: `navgen.py` (the game's learner takes hours here)
- The brain's learner never finished on br_valley (2 tries, 60 and 15+ min, then stopped): `LearnStep` does ~13
  `GetGroundHeight` calls per sample, each up to 10 point traces of 9999 units, and `CNavNode::GetNode` is a linear list
  search (O(n²) over ~80 000 samples); then the hiding-spot analysis is O(n²) traces too (`bot_nav_analyze` on our nav
  ran 40+ min without finishing).
- `navgen.py` walks the same 25-unit grid with the player's own hull (hull 1 from the .bsp + solid brush entities), in
  four sub-moves per sample with step-up 18 (stairs), drops up to 200 one way, slope normal z >= 0.7, seeded from every
  spawn, respawn point, crate, weapon and drop spot; samples → rectangles (linked both ways, flat within 8) → nav v5
  areas with links. ~80 000 samples, 3.6 M traces, **20 s**, 3 643 areas. No hiding/approach/encounter spots (the brain's
  .lsv is built on first load as usual; `bot_nav_analyze` can add them if wanted). Ladders are built by the game at load.
- Nav fixer reach check: **all 3 643 areas reachable, 0 traps, 6 ladders all linked top and bottom.** It took fixes in
  the map: stacked stair flights (switch-backs now), crates/spawns on rocks and props, a factory roof you could drop on
  but not leave (roof ladder), bunker roof landing, ladder tops 8 above their platforms with backing boards.

### Tested (Sim/BRMAP, 20 bots, Battle Royale solo, `br_dropin 0`, brain r43348308295, gm_components +
gm_battleroyale from HEAD 22:30, gm_simrec; port 27368)
- Final run (the shipped bsp/nav, 25 min): **5 complete games of 3.4, 5.9, 4.8, 3.9 and 4.0 min**, 19-20 kills each.
  Bots covered 519 of the 784 surface cells (66 %) plus the tunnels; fights in the town, at the bridges and in the
  river bed, the lookout and fort mesas, the factory, the docks (`test-tracks.png`: grey = where bots went, red = shot,
  purple = the zone). The brain built its knowledge (.lsv, 4.3 MB) in ~5 min on first load. No bot stuck on geometry:
  every "idle 12 s+" spot was a respawn point with a bot in the Buy state (below). An earlier run on the same layout:
  5 games of 4.1-5.6 min.
- Game length: shorter than the 6-12 min target with 20 bots. Half the deaths were bots that never left their spawn
  (below); the rest of the bots hunt by noise and meet within ~4 min on a map this size. With people (slower, more
  careful) and the Buy fix it should run longer; the mode's knobs (`br_drop`, `br_zone_start`, fewer hunters) are W1's.
- **Not the map:** 26-28 % of all bot samples were in the Buy state, standing on their respawn point with a knife for the
  whole game; those bots died to the zone (49 of 108 deaths in the final run). Request for W1/W2 in docs/notes/W1.md. With the drop-in on,
  16 of 20 died in the first 25 s (hit mid-air → normal gravity → 3000-unit fall): request in W1.md; tests use
  `br_dropin 0`.

### Requests
- **(W1)** in docs/notes/W1.md "Requests from BRmap": drop-in fall deaths; bots stuck in Buy in BR; `random_center` air
  test vs terrain (br_valley puts its zone at z 1536 to work round it).
- **(W2, brain)** the learner on big maps: a hash for `CNavNode::GetNode`, one ground trace per sample instead of ten
  9999-long ones, would make learning such maps minutes instead of hours; or ship `navgen.py`'s approach in the app.
- **(coordinator)** br_valley ships in `plugins/game/` as ls_outpost does (setup copies it); mappresets `br_*` → br
  already. The nav server (`navs/list.json`) could carry br_valley.nav/.lsv too. My test server Sim/BRMAP is removed.
- **Port clash:** other agents' servers (W2LS2 27360, W2LS3 27363, W2OPA 27365, W2OPB 27366) were on my 27360-27369
  range; I used 27368.

## 2026-11-13 — br_valley v2: organic pass, placement checks, upper deck

### What changed (`maps-src/br_valley/build_map.py`; before: `layout-v1.png`, after: `layout.png`)
- **River**: an S down the valley, 2-4 cells wide, corners cut at 45°, boulders against the banks; straight only where
  it's crossed (3 bridges, 2 fords, bed stairs, the docks' piers); the tunnel under it kept. Rows 23+ now start a cell
  further east: the radio hill's pad met the river at row 25 and the north bridge's west end sat in a 448-high slope.
- **Roads**: curves through the places, thin non-solid overlays cut to the terrain's triangles (func_illusionary in
  512 tiles, so VIS still culls them). Solid road pieces had pushed clipnodes over the limit.
- **Height**: West Peak (~550) and a ridge on the east bank. Mesa ramps now follow the hillside across their width
  (three planar pieces, each foot point 4 below its own ground) instead of one flat foot that sank into one side.
- **Cover**: trees in groves of different sizes plus loose ones, boulder formations with tilted tops, bushes; all
  irregular. Canopies keep 40 units of open ground between them and bushes 40 from trees and rocks; bank boulders
  stay clear of the 45° corners (each of these left a slot a player could drop into and not leave). Cabins at
  irregular spots; grass follows the slope.
- **Upper deck** (`walkway()`; `building()` takes `updoors` and `roof_gaps`): town: house A's roof → the hall's 3rd
  floor, the hall's 2nd floor → the store's roof, a catwalk over the main street → the roof across; factory: the
  hall's roof → the office's roof (a 16 step up). All four are in the nav and linked.
- **Placement checks** (the generator stops, writing nothing; `ALLOW_OVERLAP=1` overrides):
  1. overlaps: every brush is tagged with what it belongs to (a building, a bridge, stairs, a rock...); two groups
     may not overlap (exact convex footprints), only touch. Cover is only placed where nothing else stands. It found:
     the row-11 ford through the docks' piers and stairs (ford moved to row 13), the lookout ramp into the quarry
     shed (it now goes east), the bunker trench's railings in the bunker's wall, a car in the town hall's wall,
     riverside boulders on piers, 45° river corners cutting piers.
  2. ground: a structure the ground rises into (above its top somewhere while its top shows elsewhere: stairs
     through a bank, a hillside through a floor). It found the north bridge's west end (above), the gas trench's
     east end past its pad (trench rims are now fixed at the pad's height) and both mesa ramps' feet.

### Compile (Final through the compile routes on my dev server, niced, `-low`, threads all but two)
95-139 s, no leak. planes 44 %, worldfaces 40 %, clipnodes 75 %, worldleaves 66 %, AllocBlock 64 %, lightdata 1.8 MB,
visdata 0.7 MB, 4.4 MB .bsp. Warnings: 3-4 road overlay entities' boxes touch more than 48 leaves (the engine uses
a simpler vis check for them; harmless).

### Nav
`navgen.py`: 78 614 samples, 21 s, 4 792 areas. Reach check: **all reachable, 0 traps, 6 ladders linked** (it had
found the two drop-in slots above: between canopies on a slope, and between a bank boulder and a 45° corner).


## Rule from Y (2026-11-13): touch only your own server processes
- Never attach a debugger (`winedbg <pid>`, `attach`, DebugBreakProcess, anything that puts a thread into another
  process) to a running hlds under CrossOver: the injected thread starts at 0xfff4fadc and kills the server.
- Stop, signal or inspect only the processes your own script started: by the PID you got when you started it, or by a
  pattern that names your own sim folder (`Sim[\\/]<yours>[\\/]hlds.exe`). Never by name (`hlds.exe`, `winedbg`) and
  never by "the newest process". Before a start, make sure your port is free (`lsof -nP -iUDP:<port>`).
- Stacks and crashes without a debugger: `drive_c/Loner-Strike/Sim/crashes.log` (every crash in the bottle, full
  winedbg report), and with fork builds from ls-creatures `f351765` on, `cstrike/ls_crash*.log` and
  `cstrike/ls_watchdog.log` in the server folder.

### Tested (Sim/BRMAP, port 27368, 20 bots, Battle Royale solo, gm_battleroyale + gm_components built from HEAD
1c94661 = W1's drop-in and buy-state fixes, so **`br_dropin 1`**; 25 min; `test-tracks.png`)
- Game 1: **6.6 min, 19 kills** (town, open ground, lumber camp, docks, radio hill; the last 4 to the zone). Game 2:
  down to 3 players in 3.2 min, then the server stopped (below). Bots covered 580 of the ~784 surface cells (74 %,
  v1: 66 %) plus the tunnels.
- **Drop-in: no fall deaths on landing** (v1: 16 of 20 dead in 25 s). But many knife kills in the first 1-12 s after
  the loot-up (8 in game 2): bots land next to each other. W1's.
- No bot stuck on geometry: the "idle 12 s+" spots are campers holding a spot (6-9 campers a game).
- One fall: a camper on the radio tower stood on the 40-high railing and walked off the west side (440 down, 58 hp).
  Once; left as is (a 64 railing would block the lookout's view).
- **Server stalls, not the map:** both runs stopped mid-game with the process alive. The first (00:15, `br_dropin 0`,
  pre-fix plugins) after 2.5 min. The second at 00:51:35, the moment QA's QA5/QA7/QA8 servers started; LSPLAY and the
  DR servers were restarted around 01:01 too, and W1 saw the same at 23:50. Before that the server ran at 0.86-1.0x
  real time on a loaded Mac (load ~17-23).
- gm_components had warned "a component at 2560 -1600 256 is inside a wall": a rock formation stood on that supply-drop
  spot. Cover now keeps 160 clear of every drop spot (skipped at placement, so the rest of the layout didn't move).
  The shipped build has this fix; the 25-min test ran on the build just before it (only cover at drop spots differs).
  The shipped .lsv was built by loading the shipped bsp/nav.

### Ships (plugins/game/)
`maps/br_valley.bsp/.nav/.lsv/.res`, `overviews/br_valley.bmp/.txt` from this build; this Mac's game folder has them too.
`maps-src/br_valley/layout-v1.png` is v1 for comparison. My test server Sim/BRMAP and my dev server (8077) are
stopped and removed.


## 2026-11-13 — br_valley v3: three layers (the user's feedback on v2)

### The plan
The valley can't get wider than +/-4096, so it gets its room from height and depth: a second level under almost
all of it, and high routes over the places, so that the three layers together give much more to explore than a flat
map in the same footprint. Every high or low place has at least two ways out; every way down to the surface is a
stair, a ladder or a drop of at most 176 (a fall of 200 costs 14 hp; nothing designed is over 176).

Top-down, north up, one character per 256 units (the playable 7168 square). Left: the surface and the high routes;
right: the level below.

```
 surface + high                  below (z -512, 192 high)
................~~~.........                                
.ffffff.........~~~.cc......     cccccccc cccccccc cccccccc 
.ffffff.v...RR..~~~....LLLL.     cccccccE cccccccc cccccccc 
.fffvff.....RR..~~~....LLLL.     cccEcccc cccccccc cccccccc 
.fffvff...........~~...LLLL.     cccEcccc cccccccc cccccccc 
.fffvff..........v~~v..LvLL.     cccE============E==E===Ecc 
.fffvff.cc.......~~.........     cccEcccc cccccccc cccccccc 
........cc.......~~.........     cccccccc c=cccccc ccccccc= 
............v.....~~..MM....     cccccccc c=Eccccc ccccccc= 
..cc...TTTTTTTT...~~..MM....               =              = 
..cc...TTTTTTTT..~~.........     ccccssss s=ssssss sssswww= 
.......TTTTTTTT..~~.........     ccccssss s=ssssss sssswww= 
.......vTTTTvTv..~~~.v.QQQQ.     ccccssE====E=Esss ssEswww= 
.......TTTTTTTv..~~~...QQvQ.     ccccssss =sssEsss sssswwE= 
.......TTTTTTTv..~~~...QQvQ.     ccccssss =sssEsss sssswwE= 
.......TTTTTTTv..~~~.v.QQvQ.     ccccssss =sssEsss ssEswwE= 
.MM..............~~~........     ccccssss =sssssss ssssww=w 
.MM..........DDD.~~~..c.....     ccccssss =sssssss ssssww=w 
.MM...cc.....DDD..~~..c.....              =              =  
......cc.....DDD.~~.........     ccccssss =sssssss ssssbb=b 
.FvFFFF..........~~.........     cEccssss =sssssss ssssbb=b 
.FvFFvF..GGG....~~..........     cE==E===================bb 
.FvFFFF..GGG....~~..........     cEccssss=ssssssss ssssb=bb 
.FFFFFF..vvvv..~~......vBBB.     c=ccuuuuEEEEuuuuu uuuuE=bb 
.FFFFFF..GGG...~~....v.vBBB.     c=ccuuuu uuuuuuuu uuEuE==b 
.FFFFFF..GGG...~~......vBBB.     c=ccuuuu uuuuuuuu uuuuE==b 
.FFFFFF........~~~.....vBBB.     ccccuuuu uuuuuuuu uuuuEbbb 
................~~~~........                                
```
Left: `T` town, `F` factory, `f` farm, `R` radio hill, `G` gas station, `B` bunker, `L` lumber camp, `Q` quarry,
`D` docks, `M` mesas (the fort, the lookout), `c` cabins, `~` river, `^` the high crossings (the aqueduct in the
north, the fuel-line bridge in the south), `v` the ways down (stair trenches and ladder hatches). The rooftops, towers
and catwalks are inside the places (see the list below).
Right: rooms by what they are: `c` natural caves and the old mine (the west and the north, under the hills),
`w` the quarry's workings, `b` the army bunker (south-east), `u` utility basements (under the factory and the gas
station), `s` the town's cisterns (the middle); `=` the older tunnels running through them (sewer, storm drains, the
mine gallery, the river tunnels), `E` the ways up. Between rooms: solid ribs with two doorways each way.

**Connections between the layers**
- Surface to below: 6 stair trenches (town, gas station, factory, farm/mine adit, bunker, quarry) and 11 ladder
  hatches; every one has a portal (posts and a lintel, timber for the mine and caves, steel elsewhere) with a lamp
  under it, and a light at its foot, so a way down reads as one from across the field.
- Surface to high: building stairs (every reachable roof), outside ladders (the hall's fire ladder, the farmhouse,
  the barn's hay hoist, the bunker, the factory hall), tower ladders (radio tower and silo two each, chimney two, the
  watchtower one plus stairs), the mesas' ramps and second stairs, the aqueduct's stone stairs, and drops of at most
  176 off every low roof through a gap in its parapet.
- High to high: the town's walkways (house A's roof to the hall's 3rd floor, the hall's 2nd floor to the store's roof,
  over the main street, house D's roof to house A's 2nd floor, house E to house F), the factory hall's roof to the
  office roof, the office roof down the fuel-line bridge to the gas station's roof, the watchtower to the sawmill roof.

**Loot by layer** (riskier is better): the surface (open, many ways to run) tiers 1-2 and pistols/SMGs; high places
(you're seen, the ways off are few and slow) tiers 3-4 and the sniper rifles; below (dark, close, the zone can catch
you far from a way up) tiers 3-5 and rifles, the best in three vaults (under the town hall, the deep chamber under
radio hill, the bunker's core). Every drop-in spot has a gun on the ground within a short run (see the checks).

### Why each thing is there (what it's for, in and out, loot)
- **Town** (the middle west). For: close fights in streets and a rooftop quarter over them. In/out on the ground: six
  buildings, every one with a door at street level. Up: each reachable roof has its stairs inside, the hall a fire
  ladder from the street behind it; the low roofs (house D, F, the store) have gaps in their parapets to drop 160 to
  the street. Across: five walkways (see above) so the roofs are one place with 15 ways down. Down: the sewer stair
  trench in the south-east corner, hatches by house A and in the main street. Loot: street level tier 2; upper floors
  and roofs 3-4, a sniper on the hall's roof; the town vault (tier 5) is in the room under the hall. Cars, crates and
  sandbags in the streets: cover across the main street.
- **Factory** (south-west). For: a big hall to fight through, its roof as a perch over the south. The hall has three
  ground doors; inside, the catwalk's stairs and, at its far end, a ladder up through the roof hatch (the catwalk is a
  way to the roof, not a dead end); outside, a ladder on the north wall. The roof joins the office roof by a plank
  walkway; the office has stairs; from the office roof the fuel-line bridge runs down to the gas station's roof. The
  chimney (ladders up two sides) is the sniper perch. Down: the yard's stair trench and a hatch. Containers: yard cover.
- **Gas station** (south middle): the canopy and pumps are cover on the road; the shop's roof is where the fuel-line
  bridge lands (stairs inside, a drop gap on the south). Down: the long stair trench behind it.
- **Farm** (north-west). The barn: hay bales for cover, the loft by its stairs, the roof deck by a ladder up through a
  hatch from the loft or the hay hoist's ladder outside. The farmhouse: stairs to the roof, a ladder down the back.
  The silo: ladders up both sides to a railed top with a sniper rifle. The mine's adit (a stair trench, timber portal)
  in the yard leads to the west caves and the mine gallery.
- **Radio hill** (north middle, z 448): the highest ground; the tower (ladders on two sides, tier 5 crate) and the
  hut. The aqueduct leaves the hill's east cliff for the far bank (two ways off it: the hill and its stone stairs).
- **Docks** (west bank): piers with crates over the river (cover along the water), the boathouse (roof by its stairs,
  drop gaps north and east), steps from the river bed up onto the bank.
- **River**: three bridges, two fords, stone steps out of the bed by the bridges and in two more places, each flight
  climbing straight onto the bank it stands against. Under it run the old river tunnel (south) and the mine gallery
  (north), and the pump-house hatches on both banks.
- **Quarry** (east, a pit at -128): rock piles for cover, the shed (roof by stairs), the stair trench down to the
  quarry's workings. (v2's gantry, a post and a beam that did nothing, is gone.)
- **Bunker** (south-east): two rooms, the roof by the outside stairs or the north wall's ladder; the stair trench to
  the bunker below (its core: tier 5).
- **Lumber camp** (north-east): log piles and the sawmill for cover; the watchtower beside the sawmill (a ladder, and
  stairs down to the sawmill's roof, a 176 drop to the yard all round; no roof on the tower any more, so nobody lands
  on top of it); a hatch into the east caves.
- **Mesas**: the fort (old walls, a crate, a rifle; the ramp on the east, the north gate's steps onto West Peak's
  flank) and the lookout (sandbags, a sniper; the ramp on the east, the cliff stairs on the north).
- **Cabins**: five huts at odd spots between places, each with a crate (tier 1-2): somewhere to land and arm up.
- **Below**: 36 rooms in a 6 x 6 grid with doorways (two each way) and the older tunnels through them; caves (rock,
  mud, warm yellow lamps), the quarry's workings (white lamps), the bunker (concrete, blue lamps), the utility
  basements (orange), the cisterns (concrete, green lamps). Rock pillars or concrete pillars, lumps in the cave walls,
  barriers in the bunker and basements: cover. Every room has a crate (3, 4 in caves and the bunker, 5 in the vaults),
  every other room a gun (rifles in the caves and the bunker, SMGs elsewhere).

### The placement validator, extended (build_map.py before writing; navgen.py --check on the compiled map)
See maps-src/br_valley/README.md for the full list. New in v3: every stair, ladder, ramp and walkway is registered
as a connector with its two ends; both ends must meet a floor with room to stand and the floor must go on past the
end (straight on, left or right); props must not float or be buried; drop-in spots and supply drops must land on
their own ground; every drop-in spot needs a gun within a 10-second run. On the compiled map (the real hulls):
traps (incl. every spot a drop-in can land on, every 64 units), high/underground pockets with fewer than 2 ways
out, ladders joined at both ends, connector ends on the walk, the walk from each drop-in spot to a gun, ground
beside every supply drop. Found and fixed on the way: stairs out of the river bed that rose along the bank and
ended over the channel (now each climbs straight onto its bank; stone steps so they read against the rock); the
fort's south wall, sandbags and crate hanging off the mesa's east edge;
tree trunks and foliage buried in hillsides (trees placed at the corner's lowest ground); the factory catwalk that
led nowhere (now a ladder from its end up through a roof hatch); the watchtower roof only a drop-in could reach
(gone; the tower is open with stairs to the sawmill roof); the barn, farmhouse and silo roofs with no way off; the
silo in a 32-unit gap by a fence; a chimney ladder facing a 32-unit slot; a rock lump blocking the mine gallery's
mouth (the west mine had one way out); bushes on slopes too steep to step off and bushes under tree canopies (both
traps); a cliff on the quarry pit's north rim (the terrain is now bounded by its fixed pads: at most 112 a cell from
any pad, bank or rim); the quarry trench whose top ran onto that slope; a street crate in the west sewer hatch's way
out; an aqueduct pier in the river bed at the foot of a flight of bed steps; bed steps at the north end that led
onto a strip by the map's edge (removed).

### Compile, nav, area (Final; the shipped build)
- SDHLT through CrossOver (the compile routes' commands, `-low`, niced), 2 min. **No leak.** Limits: clipnodes
  30106/32767 (**91.9 %**, the tightest), AllocBlock 56/64 (87.5 %), worldleaves 5398/8192 (65.9 %), planes 44.7 %,
  marksurfaces 37.7 %, visdata 0.7 MB (8.5 %), lightdata 2.5 MB; 5.6 MB .bsp. Warnings: one func_illusionary (lamps)
  touches 79 leaves (the engine's simpler vis check; harmless), an ambiguous-leaf sliver in hulls 1/3 at -1590 -3140
  (the nav walks there). **There is little room left for more brushes (clipnodes); more geometry means fewer trees.**
- Nav (navgen.py, rectangles up to 32 samples now): 138 996 samples, **5431 areas** (the brain builds its map
  knowledge only for navs of up to 6000 areas; the first v3 nav had 6312 and the bots played without it), all
  checks pass: 0 traps, 49 high/underground pockets all with 2+ ways out, 25 of 25 ladders joined, 73 connectors on
  the walk, drop-in spot to a gun median 546 / worst 1625 units of walking (6.5 s), 8 of 8 supply drops openable.
- **Walkable area per layer** (nav samples x 625): **under 35.9 M sq units, surface 44.1 M, high 6.9 M; 86.9 M in
  all = 1.69x the 51.4 M of the flat footprint** (v2: under 5.2 M, high 6.7 M, about 1.1x). The 2-3x target isn't
  reached: the underground is already a full second level under almost the whole map, and the compile limits
  (clipnodes 92 %, AllocBlock 88 %) leave little room for a third deck or more high routes; 2x would need ~16 M more,
  e.g. a second underground level under part of the map in place of some of the surface cover.

### Tested (my sim copy BRV3 of BRPLAY, port 27364, 20 bots, Battle Royale solo, `br_dropin 1`, brain r43395720981,
gm_battleroyale + gm_components built from HEAD 965fb0c, gm_simrec, a probe counting players who own a gun)
- **Run 1** (the first v3 nav, 6312 areas: the brain made no map knowledge, see above), 40 min, 4 complete games:
  7.8 / 10.1 / 8.1 / 3.0 min (17 s loot-up + 451 / 586 / 468 / 166 s of fighting); drop-in deaths 0; deaths to the
  world (the zone) 5 / 6 / 5 / 2 of 19; supply drops opened 1/3, 0/3, 2/3, 0/1; armed when fighting started 6, 3,
  1, 3 of 20; bots that were in each layer per game: below 1-2, surface 20, high 11-14 (time 1-11 % below, 4-8 %
  high).
- **Run 2** (the shipped nav, 5431 areas; the brain built its knowledge in the first minutes: 6.8 MB .lsv),
  35 min, 3 complete games: **8.2 / 5.8 / 9.8 min** (17 s + 475 / 333 / 571 s); **drop-in deaths 0**; **zone deaths
  5 / 3 / 4** of 19; **supply drops opened 1 of 3, 2 of 2, 1 of 3**; **armed when fighting started 2, 4, 3 of 20**;
  **bots in each layer: below 0 / 1 / 0, surface 20, high 12 / 13 / 14** (time 0-1 % below, 2-12 % high).
- What that says: the map holds (no landing deaths, no one stuck, games in the 6-10 min target), bots use the high
  layer (most land on or climb to a roof or tower at some point), but they hardly go below and rarely pick up a gun
  in the loot-up. Both are bot behaviour, not geometry (every room below is on the nav and reachable; every drop-in
  spot has a gun within a 6.5 s walk): requests for W1/W2 in docs/notes/W1.md. With people the layers should fill
  differently; a person can see a portal and go down.
- Screenshots (not in the repo; scratch folder of this session): 150 views, both ends of every connector
  (`shots/conn/*.jpg`), 16 views of the three layers (`shots/tour/*.jpg`), contact sheets (`sheets/conn_*.png`,
  `sheets/tour_*.png`), the radar top-down (`overview.png`; also maps-src/br_valley/layout.png).
- My sim copy BRV3 and my dev servers (8369, Vite 5369) are stopped and removed.

## 2026-11-13 — br_valley v4: the review's fixes (docs/notes/BRmapReview.md), terrain, bot-friendly ways down

### What changed, by the review's items
- **Brush budget first (S7):** stair steps are shown and solid to bullets but not to movement (`zhlt_noclip`), one
  CLIP ramp over each flight is what you walk on; tree foliage likewise, with one CLIP prism round each tree; the
  CLIP helpers sit in the detail entity (in the world they split visleaves: worldleaves went 66 -> 82 %). Trench
  rails in 512 pieces. Clipnodes 92 -> 75 % before anything new was added.
- **M1/M2 textures by what's below:** ceilings, the river bed's and bank chamfers' undersides, hatch collars and shafts
  take the room's look; the factory stands on the boiler house (utility), not a cave; the rock between places is
  faced as the nearest place.
- **M3 silo:** eight-sided, corrugated, a cap ring, a caged ladder on its east face, a switchback stair scaffold on its
  west face and a bridge onto its railed top (S5: a perch you can fight your way onto).
- **M4 the aqueduct is now the old rail viaduct:** piers every ~320 with stepped corbels, a 48-thick deck with the old
  rails, parapets; it goes on east and then south along the lookout's flank down to the lookout mesa (S4: the north's
  high line radio hill -> river -> lookout), with stone stairs down to the east bank half way (three ways off it).
- **M5 hatches in structures:** brick kiosks (town), pump houses (river banks, the pumping station), timber head-frames
  (mine side), tin sheds; the door on the ladder's side.
- **M6 trees:** tiered pines (three tapering tiers, the trunk showing under the lowest), ~70 of them.
- **S1 the level below:** 18 named places instead of 36 equal rooms (see the README): fort caves, west mine, north caves,
  deep chamber and its stope a level down, lumber caves, ridge caves (cut corners, rock pillars, hanging rock, a raised
  shelf), the sewer (a water channel between ledges), the cistern hall (256 high, columns, a water channel), the town
  vault, the boiler house, the tank vault, the boathouse cellar, the pumping works, the quarry workings, the bunker
  (hall, guard room, generator room, the armoury a level down). Each has its own walls, floor, lamp colour and sound.
- **S2 wayfinding:** daylight (a bright spot light) down every hatch shaft and every trench, an EXIT sign at each foot.
- **S3 loot:** below, tier 3 and SMGs; tier 5 and rifles only in the three vaults (town vault, deep stope, armoury), each
  behind one grate-floored way in (you hear it); tier 4 at six contested places on the surface (the hall's ground
  floor, the factory floor, the gas station shop, the quarry shed, the sawmill, the boathouse); radio tower 5 -> 4.
- **S4/S5 high:** the viaduct (above); the town's roofs reach the river (a walkway from the store's roof to the middle
  bridge, stairs at the bank); a water tank and chimney stacks on the roofs to duck behind; the radio tower's west way
  up is a ladder to a caged landing half way and a second ladder.
- **S6:** a roofed housing over each concrete trench's top, a 384-high timber head-frame over the mine adit.
- **S8/S9/S10/S11/S12:** one sloped rail per side on stairs; the store roof's gap as wide as the walkway (992, 96); a
  river pumping station east of the river (two pump houses, a water tower, pipe runs) over the pumping works; the deep
  chamber's vault is under the hill's flank; the quarry's rock piles are rocks.
- **The user's terrain ask:** six ridges between the places and three sunken lanes (the gas station - docks track, the
  west track, the north road), 14 foxholes and berms spread over gentle open ground (dug in), drop-in spots next to
  the high layer's ways up (the hall's fire ladder, the factory's north ladder, the viaduct's stairs, the silo stairs).
- **Bot-friendly ways down (W1):** the six stair trenches are the main ways down; every place below is reachable from
  one on foot. `navgen.py --check` now walks (stairs and ramps, no ladders) from every trench top to every crate and gun
  below: worst 4222 units (16.9 s), none over 25 s.
- **Validator additions:** cover off steep ground, bushes clear of canopies, rocks 40+ apart (each of those had left a
  slot you couldn't climb out of); a post's footing isn't "buried"; a sample whose hull is stuck in a wall at a ramp's
  edge isn't a place; the reach-below test above.

### Compile, nav, area (shipped build; compiled at 6 threads, nice 19, VIS and RAD without -full/-extra after the
### coordinator stopped a 14-thread -full VIS that overloaded the Mac)
- No leak. **Limits: clipnodes 25275/32767 (77.1 %), AllocBlock 54/64 (84.4 %), worldleaves 6426/8192 (78.4 %),
  planes 42.4 %, marksurfaces 41.4 %, visdata 0.86 MB (10.3 %), lightdata 2.4 MB.** One warning: a lamp entity
  touches 52 leaves (the simpler vis check; harmless).
- Nav: 5010 areas (the brain's cap is 6000). All checks pass: 0 traps, 55 high/underground pockets each with 2+ ways
  out, 28/28 ladders joined, 87 connectors on the walk, drop-in spot to a gun median 433 / worst 1625 units (6.5 s),
  below ground 31 crates/guns all within 16.9 s of a stair trench, 8/8 supply drops openable.
- **Walkable area: below 16.8 M, surface 44.5 M, high 8.4 M = 69.6 M, 1.35x the flat footprint** (v3: 35.9 / 44.1 /
  6.9 = 1.69x). The drop below is the review's trade (fewer, distinct places instead of 36 equal rooms); high grew 22 %.

### Tested (my sim copy BRV4 of BRPLAY, port 27364, brain r43395720981, gm_battleroyale + gm_components from HEAD
### with W1's loot-up (6b9fb3d5), my gun probe; one sim at a time)
- **20 bots, Battle Royale solo, 40 min, 6 complete games** (on the build just before the shipped one: the shipped one
  differs only in the rock's wall textures, the vaults' lights and 2 of 5010 nav areas): **drop-in deaths 0**; **zone
  deaths 0 / 1 / 1 / 1 / 2 / 2** of 19; **armed when fighting started 9 / 7 / 8 / 8 / 10 / 12 of 20** (v3 without W1's
  change: 2-4); **supply drops opened 0 of 1, 1 of 2, 0 of 1, 0 of 2, 2 of 2, 0 of 2**; games **4.1 / 5.3 / 3.9 / 4.9 /
  5.0 / 4.9 min** (29 s loot-up + 203-292 s of fighting: shorter than v3's 6-10 min now that most bots are armed);
  **bots in each layer per game: below 1 / 3 / 4 / 1 / 5 / 1, surface 20, high 20 / 20 / 18 / 19 / 18 / 19** (time:
  below 0-14 %, high 5-18 %). W1's log: 0-1 below at the fight start, 0-4 went below during a game.
- **Live check, 5 bots below** (one team, no fights, each ordered to a crate in a different place below, the shipped
  bsp/nav; the brain's person-style `ls_bot <id> goto x y z 0 0 bc` every 20 s): run 1 (plugin-style goto) the
  cisterns bot got there in 236 s, the others never went below; run 2 (person orders) the boiler-house bot was below
  in 17 s and at its crate in 20 s, the fort-caves bot went down on its own while hunting (the fort caves, then the
  deep chamber), 3 never went below. The brain's trace shows the orders taking (MoveTo to the crate) and then giving
  way to Hunt within ~20-40 s, the bot wandering off (one into the river bed). The map side holds: every crate below is
  on the nav and within a 17 s walk of a stair trench (navgen --check); the order not lasting is the brain's (W1/W2).
- Screenshots (scratch folder, not in the repo): 173 views of both ends of every connector, cameras placed where a
  player can stand with a clear view (`shots4/conn/*.jpg`); 44 views of the layers incl. 12 at ground level looking
  across the map (`shots4/tour/*.jpg`, retakes in `shots4/retake/`); contact sheets `sheets4/*.png`; the radar
  `overview4.png` (also maps-src/br_valley/layout.png).

## 2026-11-13 — br_valley v5: the second review's fixes (docs/notes/BRmapReview2.md)

### Must-fix
- **B1 the river has water:** `!WATERBLUE` 28 over the bed, the whole river (you wade, you don't swim: no slowdown, but
  the splashes give you away); liquids aren't in the clip hulls; running-water sounds at four places along it.
- **B2 the town vault is closed:** the storm drain moved to x -576..-384 (64 of rock between); its only way in is the
  grate-floored passage from the sewer.
- **B3 the deep stope:** out of the deep chamber's footprint (x -896..-384, y 2880..3264, floor -704), one 96-wide
  grate-floored passage in, concrete steps down, lamps every 256 at 240.
- **B4 walls below:** each solid cell is faced as the place it faces and the merge only joins cells with the same look
  (the style is in the merge key). The town vault, the armoury, the guard room and the tunnels show their own walls.
- **B5 trenches:** the factory yard's trench is four cells now, down northwards straight into the fort caves (33.7
  degrees, was 45); the factory tunnel moved east of it (no 48-wide slot: full 192 width from the boiler house to the
  fort caves); the bunker's pad came down to 64, so its trench is 36.9 degrees (was 41.2).

### Should-fix and the "feel bigger" brief
- **S1 sightlines:** slopes may be up to 32 degrees now (were 24), ridges 1.3x taller, two new ones (the east field; the
  farm-town gap), each crest with rock outcrops (at most ~170 tall: anything taller is a perch you can't get off) and a
  line of pines; the lanes 110-130 deep. Measured (eye 64, target 48, points every 256 on dry ground):
  - the reviewer's los.py as it is (terrain and tree canopies; note it reads the ground grid transposed, `G[x][y]` on
    a grid stored by rows): **1.5-3k 47 -> 42 %, over 3k 24 -> 20 %** (targets 35 / 15 not met by that count);
  - corrected (grid by rows) and counting the rocks, buildings and structures that do block sight: **17 % and 6 %**;
  - terrain alone 58 -> 52 % and 37 -> 29 %. Reaching the reviewer's targets on terrain and trees alone would take
    dozens more trees; each costs clipnodes (82 %).
- **S2 the cliff ring:** an irregular crest (more harmonics, a phase per side, raised peaks), a look per side, eight
  rock spires in front of it, notches where the river comes in (a waterfall) and goes out and where the main road
  leaves (a boarded tunnel mouth in the west).
- **S3/S4 lamps below:** the old warm tunnel grid is gone (one lamp scheme per place); every place's lamps are 210+,
  every 256 in rooms under 600 across.
- **S5** the boathouse cellar no longer overlaps the cisterns; **S6** the bunker's north tunnel opens 192 wide into the
  guard room.
- **S7 the east ridge trail:** a plank catwalk along the east ridge from the quarry side to the bunker yard, a lookout
  hut with a 440-high mast and a red lamp (the south-east's landmark), stairs down at both ends, a sniper rifle and a
  crate in the hut.
- **S8** the hatch head-frames are boarded housings (door on the ladder's side, a roof) under the tall frame and wheel;
  the adit's head-frame has a plank housing roof at 176.
- **S9** the concrete trenches are lined with concrete from below ground to the top.
- **S10** wood floors in houses, the farmhouse and the boathouse, stone in the hall, steel in the office and factory;
  roofs in three textures; a table and a crate in each ground floor's free corners (clear of doors and stairs).
- **S11** a hip-high stripe in the place's lamp colour along every tunnel and an EXIT sign at both ends of each.
- **S12** two more stair trenches: the town's north edge down into the storm drain (to the deep chamber; it replaces
  the drain's ladder hatch) and the pumping station down into its works. 8 stair trenches, 12 hatches.
- N2 the cars have cabs and wheels.
- Validator: rocks clear of anything placed before them (a crest rock had closed a foxhole's open side: a pit);
  crest rocks at most ~170 tall (taller steep rocks are perches: a player's box rests on a brush's corner);
  CLIP ramps' feet may meet a cross-slope (the steps are checked); a flat drop spot on steep ground gets its pistol
  right beside it.

### Build (6 threads, nice 19, VIS and RAD without -full/-extra)
- No leak. **clipnodes 26986/32767 (82.4 %), AllocBlock 59/64 (92.2 %), worldleaves 6619/8192 (80.8 %),** planes 44.6 %,
  marksurfaces 46.0 %, visdata 0.91 MB, lightdata 2.6 MB. AllocBlock is the tightest now (the ring, water, spires: the
  spires are lightmapped at scale 4 to keep it down).
- Nav 5255 areas (cap 6000). All checks pass: 0 traps, 56 high/underground pockets each with 2+ ways out, 26/26
  ladders joined, 90 connectors on the walk, drop-in spot to a gun median 233 / worst 1802 units (7.2 s), every crate
  and gun below within 15.4 s of a stair trench on foot (8 trenches), 8/8 supply drops openable.
- **Walkable: below 16.9 M, surface 43.9 M, high 8.7 M = 69.4 M (1.35x).**

### W2's nav seam (bots dropping orders below), fixed in navgen.py
- The cause W2 found: a nav area ends half a step past its last sample, but a player can stand up to ~25 further on
  (until the wall, or overhanging a drop's edge). Where another level's area overlaps that strip (the bridge deck and
  the bank over the river bed at (840, -1537) and (725, -2420); kiosk roofs over the hatch rooms; ramps), a bot standing
  in it is put on the other level's area and plans a path it can't follow.
- Fix: an area's side reaches on half a step more (to the wall, or over the drop's edge) where any of its samples is
  stopped there by a wall or a drop. Area count unchanged (5255).
- New check in `navgen.py --check`: at every end of every way between levels (182: stairs, trenches, hatches, ladders,
  ramps, walkways) and at W2's two spots, standing anywhere within 24 of the end, a player is inside an area of his own
  level whenever another level's area overlaps that spot; and both ends are joined to the respawn network. Before the
  fix: 15 seams; after: **0 seams, 0 unlinked**.
- **Drop-in spots at the trench mouths** (for W1): one `br_drop` spot 160 past each of the 8 stair trenches' tops, so
  W1 can land some bots right by a way down (the spot decides the starting layer). 41 drop-in spots in all, each with a
  gun near (3 pistols added).

### Tested (sim BRV5 of BRPLAY, port 27364, 20 bots, brain r43395720981, plugins from HEAD with W1's loot-up; the
### build before the seam fix and the trench-mouth spots; 25 min)
- 3 complete games: **6.3 / 5.0 / 5.4 min**, **drop-in deaths 0**, zone deaths 1 / 0 / 1, armed at the fight start 9 of 18
  in game 1, supply drops opened 2 of 2, 1 of 2, 2 of 2; went below during a game 1 / 2 / 1 (2 / 19 / 1 % of the time).
  Games 2 and 3 started with only 4 players (the bot count fell after game 1: the server's, not the map's; noted for W1).
- Screenshots (scratch folder): 179 connector views (`shots5/conn/*.jpg`, cameras where a player can stand with a clear
  view), 45 tour views incl. 12 at ground level (`shots5/tour/*.jpg`; u13 bunker hall and u18 town trench foot are now
  shot from open floor), contact sheets `sheets5/*.png`.
- **Shipped build** (seam fix, trench-mouth spots, 5255 areas): the .lsv (5.7 MB) was built by loading the shipped
  bsp/nav in BRV5 (9 min, 20 bots). Game 1: 15 players, 4.5 min, drop-in deaths 0, zone deaths 0, 1 bot unstuck.
  Game 2 again started with 4 players (same bot-count drop, for W1). Radar overview regenerated from this bsp.

## 2026-11-13 — br_valley v6: the third review's fixes (docs/notes/BRmapReview3.md), the vaults' escapes

### Must-fix
- **M1 lights in brushes: 12 -> 0.** `lights_in()` puts each lamp at the nearest spot 32 clear of every brush that stops
  light (boilers, pillars, the trench's mass), its fixture with it; the mast's red lamp is a lamp plate on the mast's
  face with the light 16 off it; the housing lamps hang under their roofs. A last pass moves any light still in a brush
  to the nearest spot 24 clear, and the validator refuses one left inside (`lights: 1 moved, 0 still inside`). The
  reviewer's own point-in-brush count on the .map: v5 12, v6 0.
- **M2 cisterns / boathouse cellar:** the cellar starts at x -64: 64 of rock between them (walls faced as each side).
- **M3 dark places**, baked mean over each place's faces (reviewer's `placelight.py`, v5 -> v6): boiler house 30 -> 86
  (six lamps clear of the boilers), armoury 37 -> 134 and the stope 63 -> 101 (the places a level down hang their lamps
  at mid height on a rod), town vault 55 -> 136 (four lamps). Every place below 80-153.
- **M4 spires:** the eight brick-like spires are gone. Five crags set into the ring (one a side, one by the river's gorge):
  layered rock (`-0SandRock`, the ring's own), broad along the ring and narrow across it, a broad foot and a leaning top,
  100-300 over the crest.

### AllocBlock (the user's ask) and the budget
- Foliage and bushes at texture scale 2, the ring at 4, every wall below at 2, the trench linings at 2, the tunnel
  stripes now an 8-high painted band (flat YELLOW/RED/GLASSGREEN/GLASSBLUE1 at scale 2, not lamp textures), faces of
  rocks/trees/props wholly under the ground NULL (298). **AllocBlock 92.2 % -> 76.6 %** (49 of 64 pages).
- Clipnodes 82.5 -> 85.0 % (the per-face walls below split some merged blocks; the crags, terrace and waterfall rock are
  `zhlt_noclip`, out of reach). Worldleaves 84.0 %, planes 45 %.

### Should-fix
- **S1 walls by the place they face:** each side of a block of rock below takes the look of the open place on that
  side (`box_faced`; the merge key is the four faced looks). The reviewer's `wallcheck.py` no longer finds the quarry,
  ridge-cave, stope, guard-room or storm-drain walls in another place's look.
- **S3 the ring:** the periodic spike term is gone (a hash raises one vertex in about seven by 120-300); east and west
  are 200 lower; a broken grassy terrace 300-600 high in front of the wall on the west, east and north (gaps, tilted
  tops; not at the road's cut or the gorge).
- **S4 waterfall:** three falls down the gorge's rock (func_conveyor, `SCROLLWATER1` scrolling down, additive), rock
  ledges between, a foam strip at the foot, the sound at the foot.
- **S5 bunker sandbags** moved to y -2400..-2368 (140 clear of the trench's foot).
- **S6 slopes:** rock only over slope 0.66, grassy dirt (`OUT_DIRT1`) 0.56-0.66, worn grass 0.46-0.56; the ring is `-0SandRock` (tan and grey
  layers), unlike the ridges' pink rubble.
- **S7 radar:** `radar_marks.py` draws a yellow arrow over the 8 stair trenches and a smaller one over the 12 hatches,
  and clears the notch wedges outside the play square.
- **High layer on foot:** a ladder to each roof that only a drop-in reached (29: sheds, kiosks, pump houses, cabins,
  hut and shed roofs; `ROOF_POINTS`, found from navgen's list of high places no respawn point walks to). High samples
  walkable from the respawn points **7563 of 13844 (55 %) -> 10857 of 13770 (79 %)**, about 6.8 M sq units.
- **S8 re-shoots:** u09 boiler house and u12 quarry workings back in the tour, u04 and u21 moved, the escapes, the
  cisterns' east wall, crags and terrace; the ground views now at eye height (64) and turned to their most open way.
- **S9 notes and README** corrected (lamps, the cellar, the sightline figures, high walkable).
- **S10 stripes:** see AllocBlock (paint, not lamps).
- Not done: N1-N9 (roofs by kind, housing signs, interior lights, ladder collars, pump houses, viaduct stone, cave
  ceilings, zone warning below, long hatch ladders).

### The vaults (the user's choice b): a way out nobody comes in by
- Town vault, deep stope, armoury: each keeps its one noisy grate way in and gets a ladder up its wall to a crawl 96
  over the next place's floor, through the rock, and a drop into that place: the town vault east into the storm drain,
  the stope south into the deep chamber, the armoury north and out sideways into the bunker hall. From outside the
  crawl's mouth is 96 up a sheer wall: nobody climbs in. A red lamp in each crawl.
- **New check** in `navgen.py --check`: every named place below (18) needs 2+ ways out by its own floor's samples
  (ladders count; walking ways count apart by direction and 128+ apart). It found one more single-exit place, the
  boiler house: a new tunnel (`boiler_e`) joins it to the tank vault. Now **18 places, 0 with fewer than 2 ways out**;
  each vault 2.

### From Checks / W2 requests
- **Spawns:** v5's 32 game spawns stood 29 on one spot (only 28 open spots passed the strict test): now spread over a
  looser set (roads and pads allowed), and a last pass checks a standing player fits at every spawn and respawn point
  (ground under all of him, nothing in him) and moves the ones that don't (the 6 the Checks found are fixed).
- **br_drop `layer` keys:** the 8 trench-mouth spots `below`, the 4 by the high routes' ways up `high`, the rest
  `surface`.
- **Z-fighting:** building ground floors are 4 up (the road overlays under them don't show through); no tunnel band in
  the mine (it met the timber frames); lamp plates 1 off the ceiling.
- The editor's Checks over the final .map (`LS_CHECKS_MAPS=1 LS_CHECKS_STRICT_MAPS=1 cargo test our_maps_pass`): passes;
  no lights in solids, no stuck spawns, no z-fighting; Info only (hidden faces 9795 not NULL, 101 off-grid stair sides,
  22 texture seams).

### Build (6 threads, nice 19, VIS and RAD without -full/-extra)
- No leak. AllocBlock 75.0 % (48/64), clipnodes 85.0 %, worldleaves 83.7 %, planes 45 %, lightdata 2.2 MB, visdata 0.95 MB.
  5426 brushes, 755 entities.
- navgen --check: 5347 areas; walkable under 16.9 M / surface 43.8 M / high 8.6 M (6.8 M of it walkable from the
  respawn points); 0 traps; 56/56 ladders; 120 connectors; 242 ends of ways between levels, 0 seams, 0 unlinked; 18
  places below, each 2+ ways out; guns median 375 / worst 1900 (7.6 s); below ground worst 15.4 s; ALL CHECKS PASS.
- Crates and floor weapons: a last pass gives each room and a floor (moves 19 a short way: the guard room's crate off
  the trench's stairs, the armoury's off its steps, a field crate out of a slope, a pistol out of a kiosk wall; the
  game's components check no longer reports any inside a wall).
- The .lsv (5.3 MB) built by loading the shipped bsp/nav in my sim copy BRV6 (port 27364, 9 min). That copy's plugins
  (BRPLAY's) didn't start a Battle Royale game with bots only, so this round has no bot-game numbers.
- Screenshots (scratch folder): `shots6/tour/*.jpg` (57: 12 ground views at eye 64, the crags, terrace and waterfall,
  u09 boiler house, u12 quarry workings, the three escapes and their drops, the cisterns' east wall), sheets
  `sheets6/tour_*.png`, the radar `v6/layout6.png`.

### For W1 (W1.md has other agents' edits in progress, so the request is here)
- **Please refresh BRPLAY's br_valley** from `plugins/game/maps/br_valley.bsp/.nav/.lsv/.res` and
  `plugins/game/overviews/br_valley.bmp/.txt` at the br_valley v6 commit (after its review, if one is planned).
- **br_drop markers now carry `layer`:** the 8 by the stair-trench mouths `below`, the 4 by the high routes' ways up
  `high`, the other 28 `surface`.
- **The 32 game spawns are spread** (v5 stacked 29 on one spot) and every spawn/respawn point is checked to fit a
  standing player.
- **Each vault has a way out** (the user's choice): a ladder up its wall to a crawl and a 96 drop into the next place
  (town vault -> storm drain, stope -> deep chamber, armoury -> bunker hall). Nav-linked one way; bots in a vault can
  leave by it, nobody comes in by it.
- 29 new ladders up roofs that only a drop-in reached (high places walkable from the respawn points 55 % -> 79 %).

### Sightlines (eye 64, target 48, points every 256)
- Reviewer's `raylos.py` (every visible brush): v5 14.6 % / 5.3 % -> **v6 14.4 % / 5.2 %** (1.5-3k / over 3k).
- My corrected script (bounding boxes): 17 % / 6 % (terrain only 52 % / 29 %).

## Next map (after br_valley passes its next review): br_port, a coastal port town (user's pick)
An old harbour town on a hill above the port; docks, warehouses and container yards (cheap cover mazes); a cargo ship
at the quay you can board (decks, hold); a lighthouse on a cliff; water as scenery and crossings, not a place to
fight. Three layers: below (sewers, smugglers' tunnels, warehouse basements, the ship's hold), the surface, high
(cranes, container stacks, rooftops, the lighthouse, the ship's bridge); terrain height (the hill town over the port)
so it feels larger. From the start: a purpose for every element, distinct zones, 2+ ways out everywhere, guns near
drop spots, loot by risk per layer, the validator (build_map + navgen --check), brush-cheap construction (CLIP ramps
over non-clipping steps, CLIP boxes round non-clipping foliage, nav under 6000 areas). Not started (disk).

### From W2 (2026-11-13): why ordered bots don't reach crates below (trace_BRV4_classic_br_valley_143053.csv)
- A bot sent to (-1300, -900) from the eastern tunnels loops between about (272, -2362), (752, -2424) and
  (1210, -1530) at z -124 for 7+ minutes. It is marked "bad area" each time at **(840, -1537)** and
  **(725, -2420)**, and its path fails there.
- At both spots an underground corridor area (z -160: areas 833/852/870/889 ending at y -1537.5; area 727 at
  y -2312..-2412) ends a few units short of where surface areas sit right above it (1273/1299 at z -11, 1234 at z 40;
  709/713 at z -2). The corridor has no link to them. A bot that steps 2-3 u past the corridor's end gets a surface
  area as its "last known area", plans its path from up there, can't follow it, and gives up.
- Fix on the nav side: extend the corridor areas to the wall at those trench ends, or join them properly to the stair
  areas, so a bot standing there is always inside a z -160 area. Worth checking every trench and hatch for the same
  seam (corridor end under a surface area).

### From W2 (2026-11-13): why games 2+ start with ~4 players
- br_valley's spawn entities are stacked: 14 of 16 `info_player_start` and 14 of 16 `info_player_deathmatch` are at
  **-3200 896 363**, and the rest are at 2-3 other spots. Game 1 works because bots join one at a time and are moved
  off. At a new round everyone spawns at once on those few spots and only about 4 live.
- Fixed for Battle Royale on the config side: `br.cfg` now sets `mp_randomspawn 1`, so players spawn on the game's
  nav-spread spawn points (128 on br_valley), and `base.cfg` resets it for other modes. The map should still spread
  its 32 spawn entities (any other mode, and servers without the new br.cfg).

## Requests from Checks (2026-11-13, the editor's new live checks on br_valley)
- 12 lights give no light because they're inside solids: the tunnel lights at z -360 sit inside OUT_RK4 rock
  func_details (e.g. -3104 176 -360, 1824 -1344 -360, -1856 2624 -360), lamp lights inside their CSTRIKE_ME4METL poles
  (2376 -1300 864, -2944 -2176 360, -2432 2688 392). The Checks panel lists them all with "Move it to free space".
- 8 z-fighting spots: light-strip func_illusionary flush with the FJ2DOCK dock top (z 65, around -600 0), with an OUT_WD
  post (-1592 2304 -464), with the pavement (~SPOTBLUE pad at 2442 -2816 -320), and strips crossing (-800 -1825 -464,
  2943 -1824 -464). Lift the strips 1 unit or NULL the covered face.
- Notes only: 48 OUT_RK3 seams (neighbors with different scales), 101 brushes off whole units (stairs in thirds), and
  9594 faces nobody sees (3183 the compiler keeps, ~1.4 MB of lighting; mostly rocks pushed into the terrain).
- **From W2 (2026-11-13): v5's `br_drop` markers have no `layer` key.** All 40 `ls_marker kind=br_drop` in the BSP
  lack `layer`, so gm_battleroyale's `nearest_landing` finds no below-tagged spots and lands below bots at the
  nearest open one. Please add `layer below` to the 8 trench-mouth markers (and `high` to the 4 by the high routes).
- (later the same day) The current br_valley.map has 6 spawns stuck in solid: T at -2560 -2432 36 inside the tank
  prop (func_detail -2688..-2432, -2496..-2400, 0..112), CT at 256 1792 122 with its feet in the terrain (top 128), and
  T 2048 1664 190, T -2560 0 565, CT 3072 2176 164, T 2816 -2432 100. The Checks panel's "Move it to free space" fixes each.

## 2026-12-11 — br_port v1 (the second BR map; branch brport-120)
Design: ~/loner-strike-bench/parked-content/PLAN.md section 5 (approved, no must-haves) and the mockup's sketch.
Source maps-src/br_port (README.md has the layout and the hand-edit rule); ships as plugins/game/maps/br_port.bsp/.nav/.res
and overviews/br_port.bmp/.txt.
- **Generator** (`build_map.py`, ~3400 lines): br_valley's writer, registry, validator, stairs/ladders/buildings, light
  and mode-data code copied (br_valley is hand-edited now: its generator is never run). New: a sea (water -64, floor
  -320, the quays at 0) along the south and east, the canal and the fishing basin; quay walls found from the cells with
  ladders out every ~576; the cargo ship (holds, engine room, strongroom, deck house with the bridge, gangways, pilot
  ladders); two gantry cranes (machinery deck at 448, cab, boom over the ship, stair + ladder); containers that touch
  end to end with a ladder up each step; warehouses with cellars; a stepped-street cell type; the headland (a raised
  flat with a ramp) and the lighthouse; the bell tower. `house()` puts a building's stairs on the east wall when its
  only door is on the west (a west flight stood in front of the door: two of v1's first traps). Roof ladders now use
  the whole roof (all pieces round the stair hole), step off on the roof (not into the hole) and cut the parapet.
- **The BR plugin's layers are by height** (gm_battleroyale: below = a crate under z -250; high = over the median of the
  other crates + 200; br_valley's "272" is its 72 median + 200). The generator checks both: the level below is at -320
  (-384 in the cistern), every `high` br_drop is 272+ over the ground beside it and over the line (median 200: line
  400), and the respawn points stay under the line. The town's terraces were lowered (48/128/192/240) for that and for
  the sightlines.
- **Water in navgen**: the water isn't in the clip hulls, so the walk follows the sea floor and the drop-in landings
  over the harbor land there; each quay ladder is a func_ladder from the sea floor to the quay's top, so the trap check
  covers swimmers (0 traps).
- **Compile on the PC** (S:\ls-agents\brport, SDHLT 1.3.1 x64 with the compile routes' commands, `-low -threads 8`,
  below-normal priority; Normal, then Final with VIS -full and RAD -extra, 2.8 min): no leak, no warnings; clipnodes
  21026/32767 (64.2 %), AllocBlock 43/64 (67.2 %), worldleaves 51.9 %, planes 25.2 %, marksurfaces 35.3 %, lightdata
  2.0 MB, visdata 0.66 MB; 4329 brushes, 681 entities (the quays' ladders stand 1 off the wall: flush, the Checks saw them z-fight). No light in a brush (the validator); textures all in the 3 WADs.
- **Nav** (navgen.py): 98 011 samples, **3231 areas**. `--check`: **ALL CHECKS PASS**: 0 traps (water included), 74
  high/underground pockets each with 2+ ways out, 8 places below each with 2+ ways out (customs vault 2: its grate way
  in and the escape crawl), 68/68 ladders joined, 142 connectors on the walk, 284 ends of ways between levels with 0
  seams and 0 unlinked, drop-in spot to a gun median 506 / worst 1784 units (7.1 s), every crate and gun below within
  13.1 s of a stair trench (7 trenches incl. the ship's companionway), 8/8 supply drops openable.
- **Walkable**: below 19.1 M, surface 32.7 M, high 9.4 M sq units (11 344 of 15 080 high samples walkable from the
  respawn points); 61.3 M in all, 1.19x the flat footprint (a quarter of the square is sea).
- **Sightlines** (`sightlines.py`: exact rays through every visible brush, eye 64, target 48, points every 256 on the
  open dry ground): **13.4 % of pairs 1.5-3k apart, 4.4 % over 3k**. The same script gives br_valley v6 14.2 %
  (the reviewer's raylos: 14.4 %). v1's first layout was 7.5 % (points indoors counted) / 10.3 % (open ground):
  fewer rocks and trees on the hills, every other port clutter stack, two box cars made flat cars, one container row
  and two low houses out, the market's south side open to the port.
- **Loot**: below 13 crates (tier avg 3.3) and 11 guns; surface 36 crates (1.6) and 27 guns; high 21 crates (3.1)
  and 16 guns. Tier 5 only in the customs vault and the ship's strongroom; tier 4 at the ship's bridge, the bell
  tower, both crane cabs, the lighthouse gallery and the customs house. Drop spots: 28 surface, 7 below (the 6 trench
  tops and the ship's deck by the companionway), 7 high (the flying bridge, both booms, the harbor office's roof, the
  first terrace's tall house, the fort's keep, the lighthouse gallery).
- **Editor Checks** (`our_maps_pass`, now over br_port too, run on the PC): pass; br_port has notes only (1 hidden face,
  101 off-grid stair sides, 29 texture seams). Its first run found 18 z-fights (the quays' ladders flush on world
  walls): the ladders now stand 1 off. The overview is the Radar maker's own render (`headless_overview`, ls_lab's
  test, added here too) plus `radar_marks.py`.
- **Pending** (the bench was busy with other agents' servers and 4.4 GB free): the .lsv, `bot_nav_analyze`, the 20-bot
  sim; the user's hand edit and play check. Commands in the report / NEEDS-A-PERSON.md.

## 2026-12-12 — br_port bench round (20-bot sims on testbench_ubuntu, fixes, recompiles)
Setup (my own server, nothing shared): ~/brport on the bench, a server copied from ~/sim/A, port 27396, nice 10,
`-nomaster +sv_lan 1` on 127.0.0.1; plugins compiled there from this branch (gamemodes, gm_components, gm_battleroyale,
gm_simrec with its trace off); the brain is integration's c10 build (`int120-c10b`, copied). Scripts: `run.sh` (a sim),
`wait.sh` (a one-bot load until a console line: bot_nav_analyze, the .lsv), `chain.sh`/`chain2.sh` (the round).
`maps-src/br_port/simcheck.py` reads gm_simrec's csv and the BR log: drop-in deaths, length, armed, bots per layer,
stuck spots (20 s+ in 64 u, not under fire) by place (ship, cranes, water).
- **Note for anyone simming on the bench:** `gamemodes.amxx` leaves the bot brain off (`bot_ls_fight 0`) unless the bot
  style is set the way the app sets it: a `gm_botstyle "1"` line in data/gamemodes/global.cfg wasn't enough here. My
  sim1 ran with the brain off (original bots); from sim2 on `run.sh` sends the `bot_ls_*` cvars every minute. The brain
  only builds the .lsv with `bot_ls_fight 1`.
- **sim1** (v1 build, brain off, 11 games): drop-in deaths 1 in 11 games (falls); fighting 2.2-9.3 min (mean 4.8);
  armed at the fight start 11-18 of 20; every game had bots on all three layers (below 4-10, high 9-14). Stuck: bots
  in the 64 of water between the quay and the ship for up to 2 min, under the swing bridge, by jetty 2 and the boat,
  south of the breakwater's arm; falls: bots jumped 40-high railings off crane B's deck and three roofs.
- **Fixes** (0fba4ff96 and before): the ship against the quay; jetties and both canal crossings solid to the sea
  floor, no boats; ladders all round the breakwater; railings up high and roof parapets 56; a spine between the
  scaffold flights; the bow square on the quay side (an ambiguous hull leaf in the compile); the zone's stages ~80 s
  longer.
- **sim2** (that build, brain on, 12 games): drop-in deaths 1 in 12; fighting 1.5-10.7 min (mean 4.2: most bots armed
  and 7 dead by 30 s, 13 by 60 s: fights start at once); armed 12-16 of 20; all three layers every game (below 4-9,
  high 6-12). Still stuck: bots in the water beside the quay ladders (the canal's west wall, the fishing basin's)
  and at the foot of the deck house's second flight (2-4 min).
- **Fixes:** nine harbor steps (flights in the water from the floor up to the quay: a walk, where a ladder needs a
  swimmer at its foot), the canal shallow (floor -144) so steps fit between its crossings, the deck house's stairs
  steeper (room at their ends).
- **bot_nav_analyze** (one bot, 24 min) and the **.lsv** (the brain's map knowledge, ~10 min of load: 3218 areas,
  669 960 pairs in sight) are built in the game for each shipped build.
- **sim3** (the harbor-steps build, shipped in 2be0b7c5d; brain on, 10 complete games): **drop-in deaths 0** (1 in an
  unfinished 11th); fighting 2.3-11.4 min, mean 4.3 (+29 s loot-up: **~4.8 min, under the 5-9 target**; 6.5 dead by
  30 s and 11.4 by 60 s: fights start at once); **armed at the fight start 10-16 of 20**; **all three layers every game**
  (below 5-10, high 8-13). Stuck 20 s+: water 12 in 10 games (sim2 17 in 12), but two bots spent 9-10 min in the water
  by the breakwater's arm (it has ladders, no steps) and some float over the deep end of the harbor steps; cranes 11
  (bots holding the machinery decks, mostly crouched campers); ship 2 (the deck house fix held: no long stops there).
- **Open (for the next round or the user):** bots in deep water still don't reliably get out (they swim at the
  surface; the ladders and the steps' foot are under them). Options: ledges 16 over the water along the quays (the
  engine's water jump lifts a swimmer onto a ledge that close; bots press forward into it), or a shallower harbor
  (wading, against the brief's "deep water"). Game length: fewer floor guns near the landing spots (14 of 20 armed
  at the first shot) or a slower zone; mostly the bots' pace.

## 2026-12-12 — br_port: water ledges, game length vs br_valley, the brain-off question
- **Brain off in my sims: my harness, not the product.** `gm_botstyle` is registered only by `gm_humanbots.amxx`
  (gm_humanbots.sma:331, default "1"). `gamemodes.sma`'s `apply_ls_cvars()` (run after every config, as it says) reads
  `get_cvar_num("gm_botstyle")`, which is 0 for a cvar nobody registered, so it treats the style as Original and sets
  `bot_ls_fight 0` (and the other bot_ls_* off). My first harness loaded only gamemodes + gm_components +
  gm_battleroyale + gm_simrec. The app loads gm_humanbots always (setup/core.rs ALWAYS_ON). With the app's always-on
  set in the harness the bench shows `gm_botstyle "1"`, `bot_ls_fight "1"` with nothing forced. Only a latent risk:
  if gm_humanbots ever fails to load, the brain goes off silently (gamemodes could treat a missing cvar as "style 1").
- **Game length, same harness for both maps** (the app's always-on plugins, brain on, 20 bots, brain c10):
  br_valley (only run, not changed) 6 games: fighting 157-397 s, **mean 243 s (~4.5 min with the loot-up)**, 10 of 20
  dead by 60 s, first kill 8 s, armed at the fight start 4-15 of 20. br_port, old nav (sim3/sim4): mean 258 s / 5.7
  min; with the uniform-edge nav (sim6-8, 18 games): mean 187 s, median 177 s, spread 66-300 s, armed 12-18 of 20.
  6 floor guns thinned (54 -> 48; br_valley has 41): armed at the fight start 10-14 of 20, but games stayed short
  (sim9: mean 184 s, 12.3 dead by 60 s, first kill 4 s). So br_port runs ~20 % shorter than br_valley on this
  harness, and guns aren't the cause: bots meet sooner (denser town, first kill 4 s vs 8 s). Zone left as it was.
- **Known item for v1: short games.** The 5-9 min target is stale with this brain: br_valley runs about 4 min on the
  same harness, br_port about 3. Noted in maps-src/br_port/README.md (Known items). So br_port is in line with br_valley; the 5-9 min target predates the
  current brain (bots arm and fight at once) and is stale. No floor guns thinned.
- **Water ledges** (1cc306bdf): a ledge 16 over the water along the quays, the canal, both sides of the mole and the
  arm, and the ship's seaward side; each stretch ends in three steps up (the ship's run up to the deck at the pilot
  ladders' bulwark gaps). A flight fills the 48-wide ledge, so each stretch ends in its own flight and nothing is left
  past the last one (navgen's trap check found three such leftovers on the first try). A third pilot ladder gap by
  the stern so the ship's ledge runs the whole seaward side.
- **The real cause of the long swims was the nav, not the walls.** navgen merged a harbor flight's ramp beside the
  quay wall into one area that touched the quay area along its whole side but linked to it only at the top; the brain
  heads for the nearest point of a shared edge, so a swimmer over the deep end pushed into the wall for minutes (one
  bot 8 min at the fishing quay's east flight). navgen now keeps an area's edges linking the same way all along
  (areas 3259 -> 4748, under the 6000 cap; analyze ~43 min, map knowledge ~19 min on the bench).
- **Swimmers, bench sims (20 bots, 6 games each, brain on):** before (ledges only, old nav): 158 times in the water,
  144 out, median 2 s, 131 within 20 s, longest 455 s, 18 "stuck 20 s+" in the water. After the nav fix: 37 times in
  the water, 34 out, median 3 s, 33 within 20 s, longest 26 s, 0 stuck; the one long swim left (304 s along the ship's
  stern, no ledge there) is what the stern flight fixes. With the stern flight and the pocket flights (sim8, sim9):
  47 / 48 times in the water, 41 / 43 out, median 3 s, 38 / 36 within 20 s, longest 48 / 109 s, 0 / 2 stuck 20 s+
  in the water; the rest died in the water (fights).
- **Bench harness note:** `bot_nav_analyze` with BR's one bot can be dropped (rounds restart every few seconds); my
  chain re-sends it until the progress line shows.

## 2026-12-12 — br_port pass 2: "is it the same size as br_valley? does it make sense?"
The user's questions after walking br_port. Before/after shots, the overviews and the contact sheets:
~/loner-strike-bench/maps-pass2/br_port/ (REPORT.md there has the tables).

**Size: measured, not nominal** (`maps-src/br_port/mapsize.py`, the same numbers for both maps from the compiled .bsp
and .nav: a column every 64 over the play square for dry ground and water; nav area by layer; Dijkstra run times
between named places at 250 u/s; loot within 768 of a place; PVS faces at 400 nav spots as a stand-in for r_speeds'
wpoly before frustum culling). Both maps use the same 7168 square, but v1 was a quarter sea:

| | br_port v1 | br_port pass 2 | br_valley |
|---|---|---|---|
| dry ground (M sq u) | 38.5 (79 %) | 43.3 (89 %) | 48.6 |
| water share of the square | 25 % | 15.7 % | 5.4 % |
| walkable on dry ground, all layers (M sq u) | 55.1 (86 %) | 62.6 (98 %) | 63.8 |
| ... below / surface / high | 6.5 / 37.2 / 11.4 | 7.5 / 41.4 / 13.6 | 17.2 / 40.6 / 6.0 |
| named places | 21 | 28 | 18 |
| run to the nearest place, mean / worst (s) | 6.5 / 11.7 (signal box unreached) | 5.9 / 11.3 | 5.5 / 9.5 |
| run between all places, mean / longest (s) | 17.7 / 38.5 | 20.0 / 43.1 | 18.5 / 37.5 |
| crates / floor guns | 70 / 48 | 89 / 63 | 79 / 41 |
| random dry spot to the nearest loot, median / p90 | 303 / 631 | 276 / 545 | 334 / 630 |
| sightlines 1.5-3k / over 3k (sightlines.py) | 13.4 % / 4.4 % | 11.8 % / 3.0 % | 14.2 % / 4.3 % |
| PVS faces at a nav spot, median / max (world faces) | 12 700 / 14 434 (15 833) | 15 102 / 17 280 (18 812) | 15 846 / 18 006 (20 057) |
| nav areas | 4746 | 5705 | 8723 |

So: v1 played about four fifths of br_valley's ground, its below layer under 40 % of br_valley's, and its places
bunched in the south half (the north hillsides were empty grass). Pass 2 takes back sea for made ground (the fuel depot,
the west mole and the harbor fort), adds places on the empty hillsides (cemetery with a crypt, villa, water tower) and
two places below (the pump gallery, the crypt): walkable ground is now within 2 % of br_valley's, the places as far
apart, the water a port's sixth instead of a quarter.

**Logic: what didn't make sense, and what changed** (`build_map.py`, tagged "(pass 2)"):
- The rail line ended at buffer stops in the town with no link to the port it serves: a freight spur now leaves the
  south siding, runs down the bank onto the quay road and along the west warehouse to a buffer stop, a flat car being
  loaded there (rails in the road, as real quays have them).
- The crane rails ran under the container stacks (containers parked on the track the cranes travel): the rails now
  stop where the cranes run, and the first container block stands 128 back from the quay's edge (the way onto the
  mole).
- Roof ladders went up street fronts (the market square's facades all had a ladder beside the door): fire ladders now
  go on the back (opposite the front door) or a side without a door, near a corner.
- The terraces were grass slopes between paved streets, and the first terrace's houses had their front doors 32 from
  an 80 drop: the first terrace now stands on a stone retaining wall over the high street (a lane along its top with a
  parapet, the houses pulled back 64 with their doors on the lane, the market steps up the middle, a ramp at each end);
  the banks up to the second terrace and the church are paved.
- The church and its bell tower were concrete-panel boxes: stone, with a pitched roof over the nave.
- The sea caves' only "mouth" was under water (a way in for swimmers only, nobody else): gone; the pump gallery's
  tunnel joins the caves instead.
- The breakwater's mole ran down the fishing basin's side with nothing at its root; its arm now runs from the depot's
  quay, the beacon on its tip.
- The signal box's ground floor wasn't reached on v1's nav from the other places (mapsize.py: 20 unreached pairs, all
  to it); on the new nav it is.
- Kept as they were (good already): the ship and its interior, the container yard, the water exits, the cranes over
  the ship.

**Props** (the coordinator's ask): stock studio models every CS 1.6 and Condition Zero player has — `models/truck.mdl`,
`models/forklift.mdl` (valve/), `models/pallet_with_bags.mdl`, `models/palmtree.mdl` — 4 models, 12 placed as
`env_sprite`, each in an invisible solid NULL box (players and bullets). First as `cycler_sprite`: that entity takes the model's box as solid and every trace tests its hitboxes; 12 of them took a bench server (one bot) from 100 to 4 frames a second (same build without them: 91; v1: 101). Barrels, chairs and most vehicles are
Condition Zero's own (czero/), not a CS 1.6 player's (doctor.rs `is_stock`), so none are used.

**Squads book:** `maps-src/br_port/br_port.mode.lsp` ("Spread drops", 8 groups as br_valley's book). It ships once
it's in the integration branch's `tools/tactics/modebooks.rs` (BOOKS, and the test's count 5 -> 6); this branch is
older than the books.

**Compile** (PC, SDHLT 1.3.1 x64, the compile routes' Final commands, -low -threads 8, below normal): no leak, no
warnings; clipnodes 74.1 %, AllocBlock 79.7 % (51/64), worldleaves 64.3 %. Two earlier tries: sloped roofs with an edge
at their own base (a face with no normal) and rail pieces overlapping at the spur's bends (ambiguous leaf in a
func_illusionary): each now has a real thickness, the rails are triangles 3 short at both ends.
**navgen --check:** all pass (5705 areas; 0 traps after the fixes it found: tank ladders' feet against the bund, a
loading-arm post a drop-in could land on, the harbor fort keep's floor strip too narrow beside its stairs, a pocket by
the villa's well, a ledge flight on the breakwater arm).
- **Props and the server's frame rate:** the first build placed the props as `cycler_sprite`; a one-bot bench server on
  it ran at **4 frames a second** (v1: 101). That entity takes its model's box as a solid one and every trace (bots,
  plugins) tests its hitboxes. As `env_sprite` (not solid, no think; the NULL box is the collision) it runs at 97 (the
  same build with no props: 91, the bench busy with other agents' servers). Swapped in the compiled .bsp with sdRIPENT
  (entities only; the brushes are the same), and in `build_map.py`.
- **ripent and the nav:** a nav stores its .bsp's file size, and the game calls it "from a different version of this
  map" when the size changes (the bots then ignore it): after an entity-only ripent, patch the nav's header (bytes 8-11)
  or rerun navgen.
- **bot_nav_analyze with the c10h brain** (ls120c10h, `int120-c10b` on the bench): in three tries (Battle Royale and
  Classic, the brain on and off) the analysis never started in 5-10 minutes of re-sent requests, the server otherwise
  fine; the earlier c10 build started it within a minute of BR's next game. The nav's analysis (hiding spots, approach
  areas) is standard nav data, so it ran on c10 and the map knowledge (.lsv) on c10h. For the brain's owner.
- **The last fixes from the sims** (v3, compiled and checked again: no leak, no warnings, clipnodes 74.1 %, AllocBlock
  79.7 %, worldleaves 64.7 %; nav 5701 areas, `navgen.py --check` all pass): the villa house stands against its garden's
  north wall, 96 back from the south wall (a 32 slot there wedged two bots for 25-42 s); harbor steps at the canal's
  mouth (the solo sim's longest swim, 165 s, and three 30-44 s waits at the ship's stern), on the fishing basin's east
  side (74-82 s swims) and along the harbor fort's east face (a 148 s swimmer in its north-east corner). A flight along
  the mole's north face was tried too and left a ledge flight unlinked (navgen's check), so it's out.

**Real Battle Royale on the bench** (testbench_ubuntu, my server on 27396, `-nomaster +sv_lan 1` on 127.0.0.1; the c10
cut's plugins compiled from test-120 dfcbeaa6b with the app's always-on set; the c10h brain (`ls120c10h`); started the
way a player gets it: the server in Classic and the shipped mappresets.ini switching br_* to Battle Royale on load,
squads as the Battle Royale Squads mode; 20 bots, 40 min a run; `maps-src/br_port/brsims.py` and `simcheck.py`):

| | v1 solo | pass 2 solo | br_valley solo | v1 squads | pass 2 squads | br_valley squads |
|---|---|---|---|---|---|---|
| games complete | 7 | 8 | 5 | 8 | 7 | 1 (the 2nd never ended: 3 left after 31 min) |
| fighting, mean / median | 278 / 200 s | 229 / 238 s | 399 / 373 s | 207 / 165 s | 251 / 259 s | 358 s |
| first kill (median) | 4 s | 6 s | 7 s | 8 s | 16 s | 5 s |
| armed at the fight start | 13.9 | 15.6 | 10.2 | 14.6 | 13.4 | 10.0 |
| places with bots at the fight start | 21 of 21 | 28 of 28 | 18 of 18 | 21 of 21 | 27 of 28 | 16 of 18 |
| out by the zone / world (falls, water; squads: bleeding out too) | 4 / 5 | 2 / 11 | 9 / 3 | 0 / 54 | 5 / 43 | 3 / 14 |
| bot time below / on the ship / on the cranes | 7.9 / 8.0 / 2.3 % | 7.3 / 6.5 / 1.7 % | 6.1 % / - | 7.7 / 8.3 / 3.2 % | 4.7 / 1.7 / 1.8 % | 0.5 % / - |
| drop-in deaths | 0 | 1 | - | 1 | 1 | - |
| in the water: times, median, longest | 56, 9 s, 113 s | 139, 7 s, 165 s | - | 119, 3 s, 56 s | 109, 8 s, 82 s | - |
| stuck 20 s+ not under fire (water / ship / cranes / elsewhere) | 1 / 3 / 2 / 27 | 4 / 5 / 1 / 37 | - | 0 / 3 / 2 / 77 | 3 / 0 / 4 / 82 | - |
| server frame rate, median (stats every minute) | 95 | 94 | 92 | 92 | 94 | 92 |
| AMXX run-time errors | 0 | 0 | 0 | 0 | 0 | 0 |

(pass 2 = the v2 build with the squads book in maps/; most "stuck elsewhere" are campers on roofs, tank tops, the
lighthouse gallery and the quarry hoist; the frame-rate dips to single figures in every run, br_valley's too, are
game restarts and the bench's other servers.) What it says: bots spread over every place on the map (28 of 28), the
new places get used (the depot, the mole, the villa and the water tower among the busiest landing spots), squads
games run about a quarter longer than on v1, solo games about the same (v1's mean rides one 11-minute game; the
medians: 200 -> 238 s). br_valley still runs longer: its bots arm slower (10 of 20 at the fight start against 14-16;
br_port has more floor guns, 63 against 41).

**Stand-in person** (`scripts/career-night-tests/standin.py` on the bench, joined as a real LAN player, never moving):
the 16-player game was won by the stand-in, 0 kills, after 657 s. The recording shows him at (3199, -2815, 3061) from
the drop-in's start to the end: an idle person stays in the drop-in high over the map's edge, where nobody can reach
him and the zone never hurts him. That's gm_battleroyale's drop-in, not the map: for its owner.
- **Ships** (plugins/game/): the v3 `br_port.bsp`, its nav analyzed in the game (c10 brain, 50 min on the busy bench:
  hiding spots, approach areas, encounter spots), the map knowledge (`br_port.lsv`, c10h: 5701 areas, 1 352 007 pairs
  in sight, 28 807 wallbang spots), the Radar maker's overview with radar_marks' arrows; the .res is unchanged.
- **The final build's own sim** (v3 with its analyzed nav and knowledge, solo, 20 bots, 40 min): 10 games complete,
  fighting mean 184 s / median 180 s (121-241 s), first kill 5 s, 13.3 armed at the fight start, bots at all 28 places
  at the fight start, out by the zone 7 / world 10, drop-in deaths 2 (falls, games 1 and 10), bot time below 8.9 %;
  in the water 127 times, median 6 s, longest 110 s (the solo v2 run: 7 s / 165 s); stuck 20 s+: water 5 (the longest,
  75 s, beside the fishing basin's west steps), ship 1, cranes 2; frame rate median 94; AMXX errors 0. So solo games run
  as long as v1's within the runs' spread (medians 180-238 s against 200 s); squads ran longer (259 s against 165 s).
