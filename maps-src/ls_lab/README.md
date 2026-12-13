# ls_lab (source)

**Kestrel Annex**: a research lab overrun by its own experiments, at night, built for Last Stand (ls_* maps
start in Last Stand through mappresets.ini). Our own layout; textures only from cs_dust.wad, cstrike.wad (CS 1.6)
and halflife.wad, Half-Life's `night` sky, stock ambience sounds, stock models. Players download only the map.

**Pass 2 (2026-12-12): a Half-Life-style research facility.** The inside is retextured from halflife.wad (Black Mesa's
own lab walls, tiles, computer and screen faces, lab light panels, hazard stripes, glass, ducts, lift doors, signs)
and dressed with brushwork and stock models. Our own place: no HL layouts, and no signs with HL names or logos (no
Black Mesa, Lambda, sector or people's names; generic ones such as "loading dock", "hazardous materials bay", "test
firing chamber", "caution blast danger"). Hand-editing in the map editor comes after this pass.
- **What every player has, checked in Steam's depot manifests:** depot 1 (Steam's shared GoldSrc base, installed
  with hl.exe's depots 2 and 3 for every GoldSrc game, CS 1.6 and Condition Zero included) holds valve/halflife.wad
  and valve/models (Half-Life's whole model set); depot 11 holds cstrike/ (cstrike.wad, cs_dust.wad, cstrike/models),
  which CZ loads too (czero/liblist.gam: fallback_dir "cstrike"). CZ's own czero/ models are not used (CS 1.6 players
  don't have them). Nothing goes in the .res.
- **Models** (env_sprite props, not solid; 19 files, 75 props): valve/models scientist (dead poses), barnacle,
  headcrab / floater / leech (in specimen tanks), crystal (the test chamber's sample), sat_globe (the atrium's turning
  globe), filecabinet, forklift, loader, w_isotopebox, can, glassgibs / computergibs / ceilinggibs / office_gibs /
  metalplategibs (debris), sprites/glow01.spr (alarm lamps); cstrike/models pallet_with_bags. The big ones (forklift,
  loader, pallet, filing-cabinet rows) have a NULL brush round their body, from 1 over the floor (so the floor under
  them keeps the face their lighting samples), which stops players and bullets.
- **Per room:** the atrium and lobby: marble-checker floor, striped lobby panels, ceiling-tile troffers, the hanging
  globe, the out-of-order lift (doors on both floors), crates as cover, hanging ceiling tiles; the specimen lab: white
  lab panels, tile floor, three specimen tanks (one burst), the breached test chamber behind observation glass, a
  computer bank with microscope screens; the containment corridor and the cells: white tile, tanks where the vats were,
  the blast door's hazard frame and warning, a barnacle, a broken vent, red alarm lamps; labs A and B: lab walls and
  tile, benches with screens and sample cases, computer banks, lockers, a tank each; the server room: rack faces,
  cable trays, the blue cooling bank; the control room: consoles with screens, radar and map screens over them; decon:
  white brick, grate floor, glassed showers, the decon arch, sprinkler lines; records, the offices and the archive:
  carpet, desks with screens and keyboards, filing cabinets, bookshelves; the cafeteria: vending machines, the coffee
  counter; the cargo bay: diamond plate, crates, a pallet, the loading-dock sign and stripes; maintenance: a pump set,
  pipes; the boiler hall: round boilers with flues, a catwalk overhead; the hangar: the cargo loader. Every gate has a
  hazard-striped frame on its inside. Walls are textured from the corner of the room they face, at their own size
  (the ground floor's 176 is a 160-high panel from the floor up; its bottom rows repeat as a strip under the ceiling).
- **The validator** also checks models (floor ones on something, ceiling ones under a ceiling, specimens inside a
  tank's glass, none buried in a wall or prop, none on a spawn), wall decals (a wall behind each) and screens and
  keyboards (a desk under them).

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

## Known items (left for the hand edit)

From the bench sims of pass 2 (the shipped c10 brain and plugins, Last Stand started by the map preset, Normal,
waves 1-10; docs/notes/MapBuilder.md has the numbers):
- **Waves held, v1 then pass 2:** 8 bots 8, 3 then 7, 3; 12 bots 8, 10 then 10, 10; 24 bots 10 then 8 (that run on a
  bench at load 4.2 against 2.0). Every loss is a fall-back / overrun or everyone down, as on v1.
  A 24-bot A/B on an idle machine held all 10 waves on both, 2 runs each, frame p99 11 ms on both (it ran in WSL
  on the user's PC, which agents must not use: a one-off breach, not a test path; see MapBuilder.md).
- **The truck-yard balcony is a way out with no gate:** bots go offices, balcony door, down the ladder, and some then
  wait pressed against G1's barricade from the yard side (they path back in through the closed gate). Pass 2 moved
  every barricade to the inner end of its opening, which mostly cured the same thing at G2 (parking-lot time 15 % to
  3 % at 24 bots) and halved the downs outside G1 in most runs, but bots still go out by that ladder. Options for the
  edit: close the west balcony door to bots, make the balcony a one-way drop, or move its supply drops; or fix it
  plugin/brain side (no path through a standing barricade).
- **Upper-floor shots** are under 15 % of the defenders' (the aim was 20 %), hold-spot time about 1 %: gm_laststand's
  fall-back sends everyone to the middle 10-30 times a run.
- **The ladder-head gap** in the gallery's east railing: creatures that came up through G5 / G6 (or the stairs) drop
  through it, 192 down, into the atrium. Not a way past a gate; a rail or a blocker in the gap stops it if you want.
  The gap is also the biggest idle spot for bots (a few dozen bot-seconds a run).

## Hand-edited source

Not hand-edited yet: pass 2 was regenerated with `build_map.py`. Hand-editing comes after this pass. The user
hand-edits it in the Loner-Strike map editor (Import `ls_lab.map`, then save the editor's own `.lsmap`;
also what GameBanana's AI policy needs). **From then on the hand-edited file is the source: do not run
`build_map.py` over it** (it would wipe the edits). After a hand edit: compile, `navgen.py` + `mapcheck.py`, load the
map once for the .lsv and `bot_nav_analyze`, redo the overview and .res.
