# Terrain tool (2.0.0)

The map editor's Terrain tool (K): rolling ground made of plain GoldSrc brushes, the way Nem's Terrain
Generator (2007) does it, but inside the editor and editable for good. Approved by the user 2026-12-14.
Code: `app/src-tauri/src/editor/terrain.rs` (the core), `tools/editor/terrain.rs` (read/estimate routes and
the edit routes for agents), `tools/editor.rs` (the `terrain_*` commands), `mcp/editor_tools.rs`
(`editor_terrain_*`), UI `app/ui/src/views/tools/editor/TerrainTool.tsx` and `terrainStore.ts`.

## How it's built

- A terrain is a height grid of cols x rows square cells. Each cell is two triangular prisms (triangle on top,
  three upright sides, flat bottom), split along alternating diagonals (a checkerboard, so ridges don't all
  lean one way). A prism with a triangle on top is always convex and never has a bent face, and neighbors read
  their corners from the same grid points, so sculpting can't crack the ground or make an invalid brush.
- Heights are whole units (no off-grid plane points for the compiler). A stroke keeps its own unrounded heights
  while it runs, so many small dabs still add up; the brushes get the rounded ones.
- In the document: a `Group` with `terrain: TerrainMeta` (cell, cols, rows, detail, slope rules, side
  texture, auto paint, cliffs, scale) and its brushes tagged `Brush::terrain` (col, row, tri, painted). The
  grid's place, bottom and heights are read back from the brushes (`terrain::read`), so a moved terrain is
  still one, and undo/redo need nothing new. A piece moved or reshaped on its own is left alone (its cell is a
  hole); a piece whose corner was vertex-edited is put back in line by the next terrain edit.
- `.map`: exports write the group as TrenchBroom's `func_group` with an `_ls_terrain` key
  (`v1|cell=..|cols=..|rows=..|ox=..|oy=..|bottom=..|detail=..|auto=..|cliffs=..|scale=..|side=..|rules=T@deg,...`);
  reading it back tags the pieces again (`terrain::adopt`; hand-painted faces are those whose texture isn't
  their slope's). Compiles write no groups: plain brushes.
- Detail (default): the prisms are one `func_detail` (`zhlt_detaillevel 1`, `zhlt_chopdown 1` so they cut the
  faces of the world floor they cover) over a 16-unit world floor under the grid, which seals the map. With SDHLT
  1.3.1 the BSP's numbers come out the same either way (it still cuts leaves round detail), but VIS skips detail:
  de_ls_hills (Normal) took 0.01 s of VIS as detail and 167.5 s as world brushes (1,086 portal leaves, 4,689
  portals). Detail ground doesn't block visibility; world terrains do (for a hill meant to hide one part of a map).
- Textures: tops are aligned from above (one alignment for every top face: no seams, one texinfo per texture);
  "cliffs" maps very steep faces from the side instead. Slope rules default to AzGrass up to 25°, -0AzDirt
  up to 45.5° (the walk limit), -0ikrocka above, sides -0ikrocka, bottoms NULL. Grass and dirt come from de_aztec.wad,
  the rock from de_airstrip.wad (stock cstrike WADs every CS/CZ player has; the "-0" ones tile at random in game); a
  terrain using them adds those WADs to the map's list. Picked by eye from rendered tiles (2026-12-14, coordinator's
  c13 polish): halflife.wad has no natural grey rock (OUT_RK3 is red canyon rock) and its/cstrike.wad's ground reads
  as mud, dry scrub (OUT_GRND1, OUT_DIRT1) or lawn (CSTRIKE_FT3GRAS).
- Walkable: players and bots can't walk up a floor whose normal z is under 0.7 (45.57°). The tool shows those
  faces red, Checks lists them (`terrain-steep`), and the Walkable brush / "Make it all walkable" eases them.

## Numbers

### Budget calibration (2026-12-14, PC, SDHLT 1.3.1 x64, the app's compile pipeline, Fast preset, -low -threads 4)
`tools/compile_terrain.rs terrain_budget_calibration`: terrains of 16, 32 and 48 cells a side (64-unit cells) in a
sealed room with a spawn and a sun, four shapes, detail and world. SDHLT's final chart:

| map | pieces | sloped | top planes | creases | crease ° | planes | clipnodes | faces | marksurf. | worldleaves |
|---|---|---|---|---|---|---|---|---|---|---|
| d16 flat | 512 | 0 | 1 | 0 | 0 | 26 | 18 | 92 | 92 | 2 |
| d16 hills | 512 | 468 | 436 | 659 | 9,312 | 1,870 | 2,282 | 824 | 1,237 | 360 |
| d16 rough | 512 | 512 | 493 | 717 | 9,357 | 2,489 | 3,505 | 876 | 1,279 | 373 |
| d16 bumpy | 512 | 507 | 414 | 655 | 2,013 | 1,766 | 2,343 | 719 | 1,058 | 296 |
| d32 flat | 2,048 | 0 | 1 | 0 | 0 | 26 | 18 | 229 | 229 | 2 |
| d32 hills | 2,048 | 1,507 | 1,316 | 2,163 | 15,945 | 5,442 | 6,730 | 2,517 | 3,443 | 1,149 |
| d32 rough | 2,048 | 2,047 | 1,979 | 2,944 | 39,184 | 9,990 | 15,948 | 3,426 | 4,749 | 1,582 |
| d32 bumpy | 2,048 | 2,008 | 1,355 | 2,579 | 6,486 | 5,470 | 9,164 | 2,475 | 3,365 | 1,116 |
| d48 flat | 4,608 | 0 | 1 | 0 | 0 | 26 | 18 | 375 | 375 | 2 |
| d48 hills | 4,608 | 2,934 | 2,441 | 4,115 | 19,045 | 9,947 | 12,592 | 4,527 | 6,224 | 2,133 |
| d48 rough | 4,608 | 4,597 | 4,430 | 6,657 | 88,043 | **failed: Exceeded MAX_MAP_CLIPNODES (32,767)** | | | | |
| d48 bumpy | 4,608 | 4,493 | 2,719 | 5,841 | 14,855 | 10,127 | 21,017 | 5,370 | 6,957 | 2,465 |

World terrains (w…) came out within 1 % of the detail ones on every limit (w48 rough failed the same way). Flat ground
costs almost nothing (coplanar tops merge into a few faces); rough ground costs the most collision. The Budget's model
(`tools/editor/terrain.rs MODEL`, least squares on these): planes = 26 + 6.885 U − 1.473 K; clipnodes = 18 + 3.6 S +
0.21 D; faces = 37 + 0.078 P + 1.235 U + 0.273 K; marksurfaces = 82 + 0.07 P + 2.178 U + 0.108 K; worldleaves = 2 +
0.013 P + 0.666 U + 0.107 K (P pieces, S sloped, U distinct top planes, K creases, D crease degrees). Never more than 35 % under any
row above (it errs high: 1.6 x on the 16 x 16 hills' clipnodes, weighted so 48 x 48 rough comes out over the limit as it did) (test `the_estimate_follows_real_compiles`); it puts 48 x 48 rough over the clipnode limit. Before
a terrain exists the Create panel assumes rolling hills (per piece 0.74 S, 0.64 U, 1.06 K, 7.8° D).

### de_ls_hills: the real compile (2026-12-14, PC, the app's pipeline, Normal preset, -low -threads 4)
`tools/compile_terrain.rs real_compile_of_a_terrain_map`: a 2,048 x 2,048 terrain (32 x 32 cells of 64, detail) with
four hills and a valley, flat pads for 5 CT and 5 T spawns, a bomb site with three crates, two buy zones, a sun, walls
and sky; every slope made walkable. 2,060 brushes (2,048 pieces + floor + 11), ground -56 to 230.
- No leak, no warnings, no errors. CSG 0.66 s, BSP 2.61 s, VIS 0.01 s, RAD 9.77 s: 13.5 s in all.
- planes 5,433/32,768 (16.6 %), clipnodes 6,740/32,767 (20.6 %), faces 2,467/65,535 (3.8 %), worldleaves
  1,097/8,192 (13.4 %), marksurfaces 3,396/65,535 (5.2 %), nodes 2,230, AllocBlock 6/64, models 4/512.
- The same map with the terrain as world brushes (`terrain_detail_or_world`): the same limits within 2 %, VIS 167.5 s.

### Bots on de_ls_hills (2026-12-14, PC, native Windows hlds, -nomaster +sv_lan 1 on 127.0.0.1, hidden, below normal)
- Nav: the app's own learner (`navs.rs learns_a_terrain_map`: `start_learning` with LS_SERVERS_DIR, the game's brain
  mp.dll) learned the map in 15 s: 1,219 areas, analyzed, saved. (The test server's liblist had to name dlls\mp.dll: the
  Steam copy points at metamod, which the test server doesn't have.)
- Round r1 (10 bots, 8 min): 5 of 10 bots never left their spawns (`ls_stuck_still` every 10 s). Cause: the test map's
  spawns were set 37 over the ground under their middle, but the pads' edges sloped, so the player box started in the
  ground. Fixed in the generator (spawns over the highest ground under the 32 x 32 box, hard-cored flat pads; the
  editor's Checks asserted clean).
- Round r2 (10 bots, 8 min, brain trace + `bot_ls_stuck_log 3`): every bot moved (25,000 to 49,000 units each), feet
  from -32 to 307 (every hill climbed), 19 rounds, 108 kills, no `ls_stuck_still` (30 s+ still), one `ls_stuck_cut`
  (the brain cut one link it got stuck at once), six 5 s pauses while moving (aiming/turning). Logs on the PC:
  S:\ls-agents\terrain\res\r2-*.

### Default textures, checked lit (2026-12-14, coordinator's polish)
de_ls_hills compiled again with the new defaults (no leak, no missing textures: the map's list got de_aztec.wad and
de_airstrip.wad from the terrain) and rendered with the lightmaps by render.py (the lslab2 agent's in-game-style BSP
renderer, a copy run read-only): grass on the flats and crests, dirt on the slopes, rock only where too steep. Renders:
~/loner-strike-bench/terrain-120-shots/ingame/. Full Rust suite on the PC: 1,992 passed, only the 5 known failures
(pyrandom x2, wad_list_tricks_are_refused, wads_beside_the_project, export_carries_own_includes...).
