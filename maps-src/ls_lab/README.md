# ls_lab (source)

**Kestrel Annex**: a research lab overrun by its own experiments, at night, built for Last Stand (ls_* maps
start in Last Stand through mappresets.ini). Our own layout; textures only from cs_dust.wad, cstrike.wad (CS 1.6)
and halflife.wad, Half-Life's `night` sky, stock ambience sounds. Players download only the map.

| File | What |
|---|---|
| `build_map.py` | the generator: the open spaces (`V(...)` volumes) at the top, then the shell, stairs, ladders, props, barricades, entities, light, sound, and the placement validator |
| `ls_lab.map` | its output (Valve 220); opens in Tools > Map editor (Import) |
| `preview.png` | the generator's own top-down: ground floor left, upper floor right (CT spawns blue, T spawns red, wave spawners magenta, supply drops cyan, stairs and ladders white, gates yellow) |
| `navgen.py` | the bots' nav from the .bsp in seconds (see br_valley's README) |
| `mapcheck.py` | the Last Stand checks on the compiled .bsp and its nav (any Last Stand map) |
| `../../plugins/game/` | what ships (setup copies this tree into the game): `maps/ls_lab.bsp/.nav/.lsv/.res`, `overviews/ls_lab.bmp/.txt` |

Rebuild: `python3 build_map.py` (it writes nothing if the validator objects), compile (Normal, then Final; the
map editor's Compile tab or the same SDHLT commands), then
`python3 navgen.py <bsp> <nav>` and `python3 mapcheck.py <bsp> <nav> --max-areas 6000` (all must pass), load the map
once with one bot in the game (`bot_add_ct`: the analysis runs inside a bot's update) and run `bot_nav_analyze`
(hiding and approach spots; it saves the .nav, same areas), then load it again so the brain builds or reloads its
knowledge (.lsv, 4 s on this map; its key ignores the spots), run `mapcheck.py` on the saved .nav, and redo the
overview (Radar maker; it writes the .res too).

**The placement validator** (`build_map.py`; `ALLOW_OVERLAP=1` writes anyway) refuses:
- overlaps: a detail brush going into the shell, or two details inside each other (a gate's own parts, a flight's
  steps and its ramp excepted);
- stairs whose foot or top has no floor or no room to stand; ladders without a step at the foot, starting under 76
  over the floor, out of reach from the step, or with no floor at the top;
- floating props (less than half the footprint on something; buried ones show up as overlaps);
- a light inside a brush; a spawn in a solid, without a floor within 24, or overlapping another;
- an air spawner whose spread (radius, 32 up and down, a standing hull) runs into a brush, or under 96 over the floor;
  a roosting creature without room round it (48 cube), under 96 up, or with no real ceiling over it (sky, CLIP);
- any other point entity inside a brush or off the floor; a texture that isn't in the three WADs.

**How it's built.** Every open space is a box (`VOLUMES`: rooms, doors, gates, yards, the atrium's shaft and light
well). Everything else in the world box is solid: the generator cuts the world on the volumes' edges and merges the
solid cells into brushes, each face textured by the room it faces and NULL where it faces nothing. Walls between
rooms are 32 thick; doors are small volumes through them. Yard walls above 384 (the helipad's above its 48 parapet)
are SKY, so you see a roofline and open sky, and nothing climbs out. Stair steps don't clip (`zhlt_noclip`); one
CLIP ramp over each flight is what everyone walks on.

## How it plays

Made for 8-24 players, safe at 32 (32 CT spawns, 32 T spawns, none overlapping). The building is 2304 x 2048; with the
yards and approaches the map is about 4900 x 3700.

- **The atrium** (the base, `lst_base`): 1024 x 768 open three floors up to a broken skylight (z 448), with an arcade
  round it under the gallery (1408 x 1120 in all). A seating ring of low benches in the middle (cover round the
  fall-back spot: Last Stand's bots fall back to lst_base's origin, 0 16 0; it was a sunken pit, which put them in the
  lowest spot in the atrium), the reception desk, planters. **Two stairs** (SW, NE) up to the gallery and **one ladder** (east, defenders only: it starts 76 up over a
  40-high step creatures can't climb).
- **Ground floor** round it: the **cargo bay** (W, **G1** roll door to the truck yard) and the **lobby** (E, **G2** glass
  front to the parking lot), each with a blast baffle across its middle (cover at the gate; no straight line from the
  atrium out to the yard, which keeps the yards out of the atrium's VIS), the **service corridor** (S, **G3** to the service yard and the sewer outfall), the
  **containment corridor** (N, **G4** blast door from the breached cells). The **armory** (security office, N:
  counter wall to wall, `lst_shop` behind it, the only buy zone, the upgrade bench), labs A and B (SW), the specimen
  lab (NW), records and decontamination (NE), the cafeteria (SE).
- **Upper floor** (z 192): the **gallery** all round the atrium (shoot down into it), the **control room** (N: the
  last stand, one door and a window wall over the gallery; `lst_hold` spots), offices and the archive (W), the server
  room (NE: racks for cover), the upper lab (E), maintenance (SW). Two **upper gates**: **G5** the roof door (NE, from
  the helipad by an outside stair creatures climb) and **G6** the maintenance catwalk (SW, from the boiler hall's
  platform and stairs).
- **Outside**: the truck yard (W) with the vehicle hangar off it (512 high) and the boiler hall (SW); the parking lot
  (E); the helipad (NE, deck at 64); the containment block (N: hall, cell corridor, four breached cells); the service
  yard (S) and its lane to the sewer outfall. The stairs up to G5's landing and G6's platform have solid walls beside
  them (no floor next to a stair under the landing): creatures sent to guard those gates stood in such dead ends in
  the sims.
- **Six wave spawners**, each out of sight of the base: the collapsed tunnel off the cell corridor (N, G4), the truck
  yard's loading garage (W, G1), the parking garage (E, G2), the sewer outfall (S, G3), the end of the helipad's
  service road (NE, G5), the boiler hall (SW, G6 by the stairs and G1 by the yard door). Creatures walk stairs and
  ramps, never ladders. Walking to the first gate: 1,000-1,900 from each.
  **v1 balance choice (yours to change in the hand edit):** the north and helipad spawners were 800 and 580 from G4
  and G5, and those gates broke first; they now sit at the end of the tunnel and the service road (~1,300 and
  ~1,400), in line with the others and the plan's 10-20 s approach. Gate health is unchanged.
- **Supply drops**: two in the truck yard, two on the helipad. Defenders get out and back by ladder: from the
  offices' balcony down to the truck yard, from the server room's balcony down to the helipad (both start 76 up over
  a 40 step, like the atrium's).
- **Fliers**: two **air spawners** under the broken skylight (`air=1`, radius 120, z 330 in the atrium's void: fliers
  drop in over the base; walkers never come from them, and Last Stand's overrun leaves fliers out). CLIP at roof level
  keeps players in; the air under it is open. Four **stukabats** roost in the hangar's roof (`ls_creature`
  `behaviour=idle`, z 400 under the 512 ceiling) and drop on whoever comes in.
- **Last Stand markers** (`mode=laststand`): five perk stations at lab benches (tough in lab A, hands in lab B,
  revive in the arcade NE, double tap and light feet on the gallery), the upgrade bench in the armory, three mystery
  box spots (arcade SW, gallery N, cafeteria), one trap per gate just outside it (looks only: steam vents at G1, G3
  and G6, laser emitters at G2 and G5, decon sprinkler pipes at G4), twelve `lst_hold` spots (the gallery's four corners, its
  west / east / south strips over the cargo, lobby and service doors, the control room's door - all 20 inside the
  railing, where a standing player sees the atrium floor, so their holders stay up in a fall-back - and two inside the
  control room at the window wall; the server room for G5 and maintenance for G6).
- 32 CT spawns: 14 on the atrium floor, 10 on the gallery, 8 in the control room. 32 T spawns (only when Last Stand
  runs without creatures): 16 in the truck yard, 16 in the cell corridor.

## Known v1 items (left for the hand edit)

From the bench sims (Last Stand, Normal, waves 1-10; docs/notes/MapBuilder.md has the numbers):
- **8 bots** reach wave 10 in 2 of 3 runs. **12 bots**: none of 3 (8, 8, 3); waves grow with the defenders.
- **Upper-floor shots** are 9-12 % of the defenders' (the aim was 20 %). Bots seldom stand at their gallery spots:
  their own fighting takes them off a hold, and 2-3 are usually outside repairing G5 and G6.
- **The ladder-head gap** in the gallery's east railing: creatures that came up through G5 / G6 (or the stairs) drop
  through it, 192 down, into the atrium. Not a way past a gate; a rail or a blocker in the gap stops it if you want.
- **24-bot frame time** isn't measured yet (the shared bench was busy; it needs a quiet one).

## Hand-edited source

The user hand-edits v1 in the Loner-Strike map editor (Import `ls_lab.map`, then save the editor's own `.lsmap`;
also what GameBanana's AI policy needs). **From then on the hand-edited file is the source: do not run
`build_map.py` over it** (it would wipe the edits). After a hand edit: compile, `navgen.py` + `mapcheck.py`, load the
map once for the .lsv and `bot_nav_analyze`, redo the overview and .res.
