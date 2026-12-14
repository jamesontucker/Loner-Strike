# br_port (source)

A harbor town on a hill above its port, on a summer evening, built for Battle Royale (br_* maps start in Battle
Royale through mappresets.ini). Our own layout; textures only from cs_dust.wad, cstrike.wad (CS 1.6) and
halflife.wad, Half-Life's `dusk` sky, stock ambience sounds (waves, the ship's horn, chimes in the bell tower, wind,
birds). Nothing to download for players beyond the map itself.

## Hand edit: the edited file is the source (read this first)

v1 is generated; the user hand-edits it in the Loner-Strike map editor (that is also what GameBanana's AI policy
asks for: disclose that Claude made v1 and what a person changed by hand). **Once the map has been hand-edited, the
edited file is the source of truth: never run `build_map.py` over it** (it writes `br_port.map` from scratch and
would wipe every hand edit). There is no headless `.lsmap` export: open Tools > Map editor, Import `br_port.map`,
then Save (the editor writes `br_port.lsmap`), and keep editing that. After an edit: compile Final in the editor,
then the nav (`navgen.py`, below) and the overview, as br_valley does.

| File | What |
|---|---|
| `build_map.py` | the generator (v1): tables at the top (water, pads, the headland, stepped streets, trenches, hatches, tunnels, places), then the terrain, the sea, the level below, the port, the ship, the towns, cover, mode data, light; the placement validator runs before anything is written |
| `br_port.map` | its output (Valve 220); Tools > Map editor > Import |
| `br_port.layers.json` | written by `build_map.py` for `navgen.py --check` and `sightlines.py`: the connectors (every stair, ladder, ramp, walkway, gangway), the ground the layers are measured from, the dry ground, the places below, the supply drops |
| `preview.png` | the generator's own top-down (heights, water, tunnels in purple, spawns white, crates yellow, floor weapons orange, supply drops blue) |
| `navgen.py` | the bots' nav from the .bsp in ~40 s (br_valley's, with the water: see below); `--check br_port.layers.json` runs the map's checks on the compiled hulls |
| `radar_marks.py` | after the Radar maker: a yellow arrow over every stair trench and hatch (the ways down), nothing outside the play square |
| `sightlines.py` | the share of point pairs 1.5-3k apart that see each other (eye 64, target 48, points every 256 on dry ground) |
| `../../plugins/game/` | what ships: `maps/br_port.bsp/.nav/.res/.lsv` (the nav analyzed, the map knowledge built on the bench), `overviews/br_port.bmp/.txt` |

Rebuild (v1 only, before the hand edit): `python3 build_map.py` (with `LS_WADTEX=<file of "wad name w h" lines>` it
also checks every texture is in the three WADs), compile in the map editor (Normal, then Final), then
`python3 navgen.py <game>/cstrike/maps/br_port.bsp <game>/cstrike/maps/br_port.nav --check br_port.layers.json`, load
the map with one bot in and run `bot_nav_analyze` (it saves the nav), load it again so the bots build their knowledge
(.lsv), redo the overview (Radar maker; it writes the .res too), then
`python3 radar_marks.py <game>/cstrike/overviews/br_port.bmp`.

## Size and height

GoldSrc sends every position as +/-4096 (docs/notes/BRmap.md), so the playable square is 7168 x 7168
(-3584..3584), as br_valley. The sea runs along the south (south of y -1792, but for the west mole and the harbor
fort) and the east (east of x 2304, south of the fuel depot's made ground at y -3072); the town climbs north from the quays (z 0) to the lower town (48), two terraces (128, 192), the church
square (240) and the fort ruins on the north-west hill (304). The water's surface is at -64 and the sea floor at
-320: the harbor is deep water you swim in, and every quay stands 64 over it, so you can't climb out but by a ladder.
The level below is at -320 (-384 in the cistern), under the BR plugin's -250 line ("below"). Behind the play edge:
hills on the west and north, the open sea on the south and east, a clip wall at the edge and fog over it (env_fog).

## Layout (north up)

**The port (z 0, the south).**
- **The main quay and the cargo ship.** The ship (2688 long, beam 512) lies along the quay's edge, its bow west. Two
  gangways (stairs along the quay up to a landing, a plank over the gap) onto the main deck (96). Three hatchways
  (coamings 48 high) look down into the holds (z -288); each hold has a ladder up through a scuttle, and the
  companionway stair goes down into the third hold. The holds, the engine room and the strongroom (tier 5, two
  doors off the engine room) are one space below with doorways in the bulkheads. The deck house aft has three decks
  (stairs inside), the bridge on top (tier 4) and the flying bridge (480, a sniper rifle, a ladder down the back).
  Three gaps in the bulwark on the seaward side, each at the top of a flight up from the water ledge.
- **The west mole and the harbor fort (pass 2, made ground).** The mole runs south out of the container yard and east
  along the harbor's south side to the fort: curtain walls 176 high standing 64 in from the water (a berm round them
  where the ledges' steps come up), the gate from the mole on the west, a water gate on the harbor side, a wall walk
  with old guns behind the crenellated south wall (stairs up from the yard), the keep (three floors and a roof at
  480: tier 4, a sniper rifle, a high drop spot, a flag; a ladder down its side).
- **The container yard (south-west).** Rows of containers 1-3 high (96 each) touching end to end; a ladder up every
  one that stands higher than the one before it; you drop off the 2-high tops (192), the 3-high ones have their
  ladder and a drop onto the next.
- **Two gantry cranes.** Legs on rails along the apron, a machinery deck over the portal at 448 with the cab on it
  (tier 4 in each), the boom out over the ship to its far side; a switchback stair up the east side and a ladder up
  the pylon under the north end (two ways down).
- **Warehouses** along the quay (two floors, a roof with stairs inside and a ladder outside), a skybridge between the
  two either side of the canal at their roofs (320); their cellars below.
- **The old dock canal** (256 wide, deep water) between the west and east quays: a steel swing bridge on its pivot
  pier and a stone footbridge across it, and the walk round its head.
- **The fishing harbor (south-east):** a basin with two jetties (a boat by each), the fish market's open hall, a net
  shed; the **breakwater** arm runs west from the fuel depot's quay, a beacon on its tip.
- **The fuel depot (pass 2, made ground south of the headland, z 0).** Four tanks (416 high) inside a bund (a 48
  spill wall, gaps to walk through), joined in pairs by catwalks at their tops, a ladder up the outer side of each
  (tier 3-4, a sniper rifle, two high drop spots); the depot office (two floors, a roof), the pump house, the tanker
  jetty out to sea with its loading arm, a stair up the headland's cliff; the stair trench down to the pump gallery.
- **The freight spur (pass 2).** Off the rail yard's south siding, down the bank onto the quay road and along the west
  warehouse to a buffer stop, a flat car being loaded there.
- Ways out of the water: a ledge 16 over the surface along the quay walls (the mole, the fort's berm and the depot's
  quays too), the canal, both sides of the breakwater arm and the tanker jetty, and the ship's seaward side (the engine's water jump lifts a swimmer onto it), each stretch ending in three steps up;
  twelve flights of harbor steps from the sea floor; ladders where no ledge fits (jetty ends, between canal crossings).
  `navgen.py --check` walks the sea floor, so a swimmer with no way out is a trap.

**The lower town (z 48).** The market square (stalls under awnings, a fountain), the harbor office (three floors and
a roof), houses round it (the market's south side open to the port), the customs house (two floors; the vault below), an inn and a house on the east side; the
rail yard to the west (z 48): three sidings with box cars (a ladder up each) and flat cars with crates, the signal
box, the line going off west into a boarded tunnel in the hills (its freight spur runs down to the quay). The high
street runs along the foot of the first terrace's retaining wall (pass 2; the market steps up it in the middle, a
ramp at either end).

**The hill town.** The first terrace (128) stands on a stone retaining wall over the high street, a lane and a parapet
along its top: houses of two and three floors with their doors on the lane, roofs you reach by stairs and come down
by fire ladders on their backs or sides (pass 2: not up the street fronts); the second terrace (192): a row of low houses; the church square (240): the church (stone, a pitched roof) and its **bell
tower** (stone) (a switchback stair inside up to the belfry at 448 over the square, tier 4 and a sniper rifle, a ladder down
its north face). Stepped streets between the terraces. **The fort ruins** on the north-west hill (304): broken walls
(176 at most) round a yard, two gates, the keep (two floors and a roof). **The quarry path** on the north-east hill:
cut stone blocks, the hoist's platform (two ladders), a shed. **The cemetery** (pass 2) west of the church square:
walled, rows of tombs to hide behind, cypresses outside, the chapel over the crypt. **The villa** (pass 2) on the
north-east hill: a walled olive garden, the house (two floors, a roof: a high drop spot), palms at its gate. **The
water tower** (pass 2) on the west hillside: a railed platform at 384 round the tank, two ladders, a sniper rifle.

**The headland (east, z 256):** a raised flat with cliffs to the sea, the road up its west side, **the lighthouse**
(a switchback stair inside up to the gallery at 448 over the headland, tier 4 and a sniper rifle, the lantern room,
a ladder down its west face) and the keeper's cottage.

**Below (z -320).** The warehouse cellars (west and east, joined round the canal's head), the market's **cistern**
(columns, a water channel, steps up), the old town's **sewer** (a channel down its middle), the **customs vault**
(tier 5: one grate-floored way in from the sewer, you hear it; a ladder up its west wall to a crawl and a drop into
the cistern is its way out, nobody comes in by it), the **storm culvert** from the container yard north under the rail
yard to the **old reservoir** under the first terrace, the **smugglers' tunnel** from the east cellars to the **sea
caves** under the lighthouse, the **pump gallery** under the fuel depot's tanks (its stair trench, and a tunnel north
under the cliff to the sea caves), the **crypt** under the cemetery chapel (a hatch, and a passage south to the old
reservoir), and the **ship's holds**. Ways down:
seven stair trenches under roofed housings (the container yard, between the west and between the east warehouses, the
market square, the first terrace, the headland, the fuel depot) plus the ship's companionway, and seven ladder hatches
under kiosks, sheds and the cemetery chapel; daylight down every shaft, an EXIT sign at each foot, a band painted in the place's color along the tunnels.

## Mode data (gm_components)

28 respawn points spread over the dry ground (under the plugin's "high" line); `br_drop` landing spots tagged by
layer: the 28 `surface` ones, one by each stair trench's top and one on the ship's deck by the companionway
`below`, and `high` ones on the ship's flying bridge, both cranes' booms, the harbor office's roof, the first
terrace's tall house, the fort's keep, the lighthouse's gallery and (pass 2) two fuel tanks, the harbor fort's keep,
the villa's roof and the water tower's platform (each 272+ over the ground beside it and over the
plugin's line: the crates' median height + 200), each with a gun beside it; 32 game spawns spread; crates and floor
weapons weighted by risk: tier 3 and SMGs below, tier 5 and rifles only in the customs vault and the ship's strongroom,
tier 4 at the contested high places (the ship's bridge, the bell tower, the crane cabs, the lighthouse) and the
customs house, tier 1-2 and pistols/SMGs on the surface; a gun within a 10-second run of every landing spot; 8
supply drop spots on open, dry ground; the safe zone (radius 5100, at z 1536: the shrinker tests open air over it)
and br_valley's six-stage shrinker. `br_port.mode.lsp` (pass 2): the squads plan book ("Spread drops", 8 groups of 4
across the map, as br_valley's); setup ships it beside the map as `maps/br_port.mode.lsp` once it's listed in the
app's `tools/tactics/modebooks.rs` (that list lives on the integration branch).

**Props (pass 2).** Stock studio models every CS 1.6 and Condition Zero player has (cstrike/ and valve/, on Valve's
own lists; CZ falls back to cstrike/), as `env_sprite` (not solid: a `cycler_sprite` is solid to every trace and took a bench server from 100 frames a second to 4), each inside an invisible solid NULL box (blocks players and
bullets): `models/truck.mdl` (the depot office, the quay road), `models/forklift.mdl` (the container rows, the pump
house), `models/pallet_with_bags.mdl` (the pump house, the east warehouse), `models/palmtree.mdl` (the market square,
the villa's gate). 4 models, 12 placed. Barrels, chairs and cars beyond these are Condition Zero's own (czero/), not
a CS 1.6 player's, so none are used.

## Brush budget

Stair steps are shown and solid to bullets but not to movement (`zhlt_noclip`), with one CLIP ramp over each
flight; props, railings and the ship's fittings are func_detail; faces under the ground are NULL.
v1 (Final, PC): no leak, no warnings, clipnodes 62.9 %, AllocBlock 68.8 % (44/64), worldleaves 54.4 %; nav 4746 areas
(navgen keeps each area's edges linking the same way all along, so bots don't head for a wall beside a ramp),
`navgen.py --check` all pass (0 traps with the water, every pocket and place below 2+ ways out); sightlines 13.4 % of
pairs 1.5-3k apart (4.4 % over 3k); the editor's Checks pass. Pass 2 (Final, PC): no leak, no warnings, clipnodes
74.1 %, AllocBlock 79.7 % (51/64), worldleaves 64.7 %; nav 5701 areas, `navgen.py --check` all pass; sightlines
11.8 % / 3.0 %. `mapsize.py` measures how big the map plays against br_valley (dry ground, water, walkable area by
layer, run times between places, loot spread, what the renderer may draw). Details in docs/notes/BRmap.md.

## Known items

- **Game length** (pass 2 bench sims, 20 bots, the c10h brain, started as a player gets it): solo fighting median
  180-238 s over two runs (v1 200 s), squads 259 s (v1 165 s); br_valley runs longer (solo median 373 s): its bots arm slower (10 of 20 at the
  fight start against br_port's 14-16; br_port has 63 floor guns to br_valley's 41). The zone is br_valley's six
  stages, left as it is.
- Swimmers: in the pass 2 sims about three in four bots that end up in the water are out within 20 s (median 6-8 s; a swimmer beside the fishing basin's west steps waited 75 s in the last run);
  the final build adds harbor steps where the longest swims were (the canal's mouth, the basin's east side, the
  harbor fort's east face).
