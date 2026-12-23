# Nav (2026-11-13): map tools feedback pass

The user's notes from a real-app pass: tool names, how much the health check tells you, the nav
fixer's camera and editing, and whether custom callouts work end to end.

## 1. Names (commit 258cea9d)

- **Map doctor** stays: it reads a map's *files* without playing it (missing textures, models,
  sounds, sky, the .res download list, the nav and knowledge files, the overview) and fixes them.
  Its blurb now says "without playing it".
- **Map health check → Map simulator**: what it really does is run a bot match on a hidden copy
  of a server and report on it. The page says "Simulate a match", "Run the simulation", "Earlier
  simulations"; the doctor's link says "Simulate a match".
- Changed: registry, both pages, Replay's empty state, Community/Publish copy and the "Checked
  with bots" help, community.rs tips and warnings, health.rs messages, the MCP tool titles and
  descriptions (tool names stay `health_*` so agents keep working), docs/MCP.md, docs/COMMUNITY.md,
  site/docs.html (section `#map-simulator`, an empty `#health-check` anchor kept for old links),
  site/index.html, docs/notes/Site.md. The id `health`, routes and folders keep the old name.
- Not changed: TOOLS-PLAN.md / TOOLS-NOTES.md (history); mcp/routes.rs has one "health check" in
  a route list but had someone else's uncommitted work in it, so it's left (see Requests).

## 2. Map simulator vs the sim pipeline (commit 258cea9d)

What the report had: falls, deaths to the map, stuck spots (lists), % stuck / standing still,
kills a bot-minute, coverage % of nav areas, spawn sitters, map knowledge, console/plugin errors,
comparison with other maps. No picture of the map; nothing about rounds, sides or fights.

What the sim pipeline (analyze.py, sweepreport.py, the trace scripts) can produce on top:
heatmaps, choke points, unreachable areas, side balance, round times, plus behavior metrics
(reaction time, strafing, packs, view turns, shots per kill).

**Added** (all from the same recording, no extra run time; computed in `health.rs::insights`):
- **The map**: the radar maker's top-down picture of the map (clean style, bombsites, rescue
  zones, spawns) with one layer at a time: *Where bots went* (time per 128-unit cell),
  *Where they died* (enemy kills, victim spot), *Where kills came from* (killer spot),
  *Where nobody went* (nav areas no bot walked over). Pins for falls, stuck spots, deaths to
  the map and the busiest fights; a readout of the cell under the pointer; zoom and drag
  (the radar maker's PanZoom). Grids scale past 128 units so a side is at most 80 cells.
- **Rounds and sides**: rounds won by each side (gm_simrec now writes the winner on the round
  end row, `R,t,end,1|2|0`, from the T/CT win sounds; replay.rs reads it into `Round.winner`),
  kills by side, round length (middle, shortest, longest) and a strip of each round colored by
  winner. A finding when one side wins 75%+ of 8+ decided rounds.
- **Where fights happen** (choke points as bots play the map): deaths to enemies grouped by
  place, with the T/CT split; and the named places nobody went to (also a finding on runs of
  4+ minutes).
- Coverage now samples every 0.2 s instead of 0.5 s (fewer small areas missed at a run).
- Old reports still open: the new fields are optional and the page says what's missing.
- Tests: `rounds_sides_fights_and_places_nobody_went`, `one_sided_maps_and_places_nobody_went_are_said`;
  `report_from_recording` (ignored) turns any gm_simrec .csv into a report for the dev harness.
  UI: tests/sim-report.spec.ts (Chromium and WebKit via `LS_BROWSER=webkit`, both sizes).
- Tried for real: a 7-minute de_dust2 run, 12 bots, on a throwaway clone of Sim/B (port 27377,
  deleted after): 4 rounds recorded with winners (T 3, CT 1), 32 enemy kills, fight spots,
  408 nav areas never walked; the recorder compiles with the server's amxxpc.

**Left out, and why:**
- Behavior metrics (reaction time, strafing, packs, view turns, shots per kill): they judge the
  bot brain, not the map; a mapper can't act on them. They stay in analyze.py.
- True "unreachable" areas (no path from any spawn): that's a nav graph question, answered
  better and instantly by the Nav fixer's reach check than by a run. The simulator shows "never
  visited", which also catches areas that are reachable but pointless.
- Side balance over many runs / A-B comparisons: one run has 4-10 rounds, so the finding only
  fires on a big lean and says it's a hint. Comparing builds is the pipeline's job.
- Bomb plants/defuses by site: the recorder logs them (E rows), but bots' site choice is the
  brain's habit more than the map's; worth adding later as a layer if mappers ask.
- Fight spots on a nav without place names group by 256-unit squares, so they read as "the
  spot at x y z" and split up more; naming places in Callouts makes them read well.

## 3. Nav fixer UX (commits 86a9c702, f9260d74)

Friction found on de_dust2 and cs_rats2: scroll barely moved and zoomed to the map's middle;
top-down reset to the whole map (and back reset 3D); two-way links drew as spokes over every big
area; Draw/Link only showed as a pressed button; D or L then an immediate click acted in the old
mode (a real bug: the 3D view's settings arrived a frame late, now read at the moment of the
press); a top-down box started over a void silently did nothing.

- Camera (new navfix/FixCamera.tsx; the map viewer's camera and editor/NavCamera.tsx are
  untouched): scroll zooms to the point under the mouse and stops 12 units short; drag turns;
  right/middle/Shift-drag pans at the grabbed point's speed; double-click goes to a spot; F frames
  the picked areas (else what's under the mouse); glides instead of jumps; near plane scales.
- 3D and top-down share the point looked at and how much map is in view, both ways.
- Split view (3D / Top-down / Split, keys O / T / S, remembered; single 3D stays default): hover
  outlined in both views plus a marker in the other, shared picks, F moves both. Costs a second
  WebGL canvas (textures load twice on big maps).
- Draw and link: a mode chip ("Drawing areas" / "Linking", Both ways / One way, Done (Esc)) and
  a colored border; a cursor hint (box size and snap, "12 ↔ 34 · both ways", "already linked");
  8-unit grid plus snapping to nearby area edges, a snapped edge turns blue, Alt turns it off;
  links of hovered/picked areas drawn through walls: white both ways, orange arrow one way, pink
  drops in, with a Links: Picked / All switch and legend; picked areas outlined through roofs;
  add/delete area toasts with Undo (not on links: clicking along a beam stacked toasts). The `?`
  sheet lists the new keys.
- Left: top-down draws on the first surface seen from above, so under roofs/tunnels/cs_rats2's
  furniture use 3D or Split; a proper fix needs a height-slice control.
- Tests: tests/navfix-ux.spec.ts (mode chip and Esc, F, view switching keeps the spot, split
  hover and picks, undo after drawing): Chromium large+small 10/10 on each map, WebKit 5/5 on
  each (tests/webkit.config.ts); editor-nav.spec.ts and tools.spec.ts navfix checks pass. Nothing
  was saved to real navs.

## 4. Custom callouts (commits 182d0052, f68c8c77)

**They didn't work in game before this pass.** The Callouts tool saved names into the .nav
correctly, but ReGameDLL keeps a nav's place name only if BotChatter.db has a `Place <Name>`
entry (nav_file.cpp `PlaceDirectory::Load` -> `NameToID`); anything else becomes "no place". So
no Location message, no radio and no gm_botchat use, even for the editor's own list (Catwalk,
Long, Pit...): every BotChatter.db had only the 104 stock places.

Path: Callouts UI -> `POST /api/tools/callouts/:map` writes `maps/<map>.nav` (.nav.bak once)
-> the game loads the place table and checks each name against BotChatter.db -> Location
message `#Name` -> radio, scoreboard, and gm_botchat ("catwalk" in chat and "go catwalk").
Servers get the nav via `navs::copy_with`.

Tested on cs_office (scratch game copy + clone Sim/CO7 on 27373, deleted): UI flow in Chromium
and WebKit (box -> Catwalk, bomb sites and spawns suggestion, rename CTSpawn -> ZorkBase, save,
reload); the saved nav reads back with navpack/navarea.py (912 areas, 5 places, corners and
knowledge fit). In game before the fix: 377 samples standing in Catwalk, 0 `#Catwalk`. After:
`#Catwalk` 65 (and 160 on a second run), `#ZorkBase` 20; bots answer "was catwalk" to "where u
at" (`C,794.56,10,1,was catwalk`) and take "go catwalk" as an order.

Fixed: saving adds new names to BotChatter.db (cstrike and czero; the old file goes to History
first, and the save message lists the names it added); a server that gets a nav gets its names in its
BotChatter.db; the radio mark only counts names with a voice line; suggestions no longer
overwrite unsaved names. Tests: 2 Rust, tests/callouts.spec.ts (a `webkit` project in
playwright.config.ts for the specs it lists).

Left: navs that arrive other ways (downloaded packs) don't add names to the local game; a
server sent a custom-named nav before this fix needs the nav sent again. Real fix for the fork
owner: on an unknown place name, add it as a place with no voice line instead of dropping it
(repro: nav with place `ZorkBase` on CS 1.6 with the stock BotChatter.db -> no Location
message; add `Place ZorkBase`/`End` and restart -> it appears). Not checked: what the client
shows for an unknown `#Name` on the scoreboard.

## 5. After the user's test of the map simulator

- **No server on this computer**: the simulator makes a hidden temporary server from the game's
  own files, built the way a new server is with the "Your game" template:
  `servers::start_hidden_server` (Valve's download in `.base`, shared and kept; a copy of it;
  Loner-Strike plus the mods the game has; the engine; the game's mode settings). It runs as the
  setup job, with its steps shown as the run's progress, and it's deleted after the run (the
  `.health-check` folder). The setup page says so in one line. It takes about 4 minutes before
  bots start, because it installs every mod the game has. A faster version could install only
  the chosen mode's component. `LS_SERVERS_DIR` points servers and hidden servers at a test
  folder; `LS_KEEP_SIM_SERVER` keeps the temporary server to look into a failed run.
  `pkill_hidden` now matches only this servers folder's `.health-check`, not every one.
- **Map picture gone after coming back**: the picture's object URL was cached in TanStack
  Query and revoked when the page closed, so the cached URL was dead on return. Now the bytes
  are cached and each visit makes its own URL. Tested by leaving and reopening the report twice
  and via another tool (the blob URL must fetch).
- **Stuck false positives**: stuck was "slower than 20 u/s for 8 s with no enemy in view", which
  matched holding, camping, buying and defusing. Now it means trying to move: movement keys
  held (forward, back, strafe), no enemy in view, alive, in play, and never more than 160 units
  from where it began (pushing into a wall, or pacing between a few spots) for 8 s or more.
  Pauses in pressing of up to 1 s don't break a stretch (replay.rs, so Replay's stuck heat
  follows it too). Checked against the brain trace on the user's 5-minute de_dust2 run:
  all 21 old stuck spans had no movement keys pressed, and the brain was in Hide, Buy or
  DefuseBomb during them. The new rule finds none ("No problems found"). On cs_rats2 v5 it still
  finds real ones (bot 7 in Hunt with a goal, holding strafe at about 20 u/s for 88 s at
  -638 632).
- Findings and spot lists with a place have **Watch in Replay**: it opens the kept recording 3 s
  before the moment, following that bot (`replay:<id>@<time>,<player>`). The spot keeps when and
  who (`Spot.t`, `Spot.bot`) from the recording that's kept, which is now chosen by the number
  of samples in both places.

## Requests

- Owner of app/src-tauri/src/mcp/routes.rs: line ~725's route list says "health check"; it can
  say "map simulator" when you next commit that file.

## 6. Links no player climbs (navfix, 2.0, 2026-12-17)

Found by the zpclimb agent: navs our learner made had links going 70-880 units straight up (zpclimb's relearned zm_ navs
140-1560 each; the shipped 1.x zm_/de_ navs none). The bots took them as the short way and stood under the wall.

**Root cause (brain, cs_bot_ls_deathrun.cpp LsCourseLinkAreas).** The course learner (bot_ls_nav_course, the body seeds
of bot_ls_nav_drop, gap jumps, slides) keeps each move it finds as a link between two points and joins the areas at its
ends once the mesh is made. Those areas were looked up badly: the start was never height-checked (the grid's look-up
takes the highest area up to 120 under the point - the floor under a crate's edge), and an end with no area fell back on
the nearest area at any height. So a body's step along a crate top became a link from the floor up onto the crate, a gap
jump between two ledges one from the pit floor up to the far ledge (and the way back, a fall that kills). Fix
(ls-120navfix): each end's area must have its floor there within a step of the end, else no link; and no course link is
made whose far area no part of is a crouch-jump from the near one's. The learner then checks its own nav before the
analysis and the save (LsNavLinkCheck: it should find none; any it finds are taken out and the line says so), and
`bot_nav_check` lists any in the nav loaded.

What makes a link up more than a crouch-jump real (the same rules in the brain and scripts/navfix/navlinks.py): the far
area's lowest corner over the near one's highest more than 66, and then a ladder by the near area (within 40: where you get on;
jail_rehab's floor under its cage wall, 200 off the cage ladder, was linked up to the cage) that spans the climb (its foot
within 110 of the near floor, its top within 64 of the far one), the near area by a trigger_teleport or a
trigger_push, a lift/door/platform/train/vehicle whose travel takes in both ends, water up to within 40 of the far floor
with a solid face under its edge (PM_CheckWaterJump; not a deck on posts), a player's hull set down at each end standing
within 63 of each other (the nav's heights off), or on ze_ maps (and learning with bot_ls_nav_boost) a boost up to 132.
Anything else is `none`. navlinks.py also reports falls of more than 756 (a fall that kills from full health) by what
catches them; those are reported, not taken out.

Learned afresh on the PC (hidden native hlds, the zpclimb settings `bot_ls_nav_drop 1`, `bot_ls_nav_course 2`):
| map (learn settings) | before the fix: links up nothing climbs / falls that kill | after (ls-120navfix) | learner's own check |
|---|---|---|---|
| zm_ice_attack3 (`bot_ls_nav_drop 1`, `bot_ls_nav_course 2`) | 140 / 0 | 0 / 0 | 0 |
| zm_deko2 (same) | 1558 / 0 | 0 / 0 | 0 |
| ze_mario_tower_lg (`bot_ls_nav_drop 450`, course 2, `bot_ls_mapio 1`) | 714 / 32 | 0 / 0 | 0 |
| fun_allinone (course 2, mapio 1) | 440 / 1 | 0 / 0 | 0 |
| deathrun_temple (deathrun course learning, the default) | 63 / 0 | 0 / 0 | 0 |
| jail_rehab (mapio 1, no course learning) | 0 / 0 | 0 / 0, the nav byte for byte the same | 0 |

Ends with no area at their own height (a body spot on a crate top with no area) still get the grid's area as before, but
only where a body makes the move between those two areas as they stand (a crouch-jump up at most, the learner's own drop
down, no further apart than the move and a step or two), and a course link up more than a crouch-jump is made only where a
ladder, teleport, push or lift takes the body up (the body flood climbs ladders foot to top). Reached from the spawns by
the nav's links, the impossible ones left out and the func_ladders joined as the game's nav ladders do: deko2 507 -> 515,
ice_attack3 203 -> 206. Navs learn a little differently run to run (doors, breakables), so area counts differ by a few.

**Live nav pack** (dl.lonerstrike.com/navs, 141 maps, every file's sha checked against list.json):
| map | links up > 66 | nothing a player does (taken out) | ZE boost (kept) | made by ladder/teleport/water/lift (kept) | falls that kill, nothing catches (taken out) | falls caught (kept) |
|---|---|---|---|---|---|---|
| blahhhh | 1 | 0 | 0 | teleport 1 | 0 | - |
| deathrun_crash_egypt | 0 | 0 | 0 | - | 0 | teleport 1 |
| deathrun_death | 0 | 0 | 0 | - | 0 | teleport 63 |
| deathrun_dojo | 18 | 0 | 0 | teleport 13, water 5 | 0 | - |
| deathrun_jigsaw2 | 11 | 2 | 0 | teleport 9 | 6 | teleport 8 |
| deathrun_starwars | 3 | 0 | 0 | teleport 3 | 0 | teleport 2 |
| deathrun_temple | 1 | 1 | 0 | - | 0 | - |
| duhhh | 1 | 0 | 0 | teleport 1 | 0 | - |
| fun_allinone | 20 | 4 | 0 | teleport 16 | 0 | teleport 12 |
| huhhh | 1 | 0 | 0 | teleport 1 | 0 | - |
| jail_healbrake | 3 | 0 | 0 | teleport 3 | 0 | - |
| jail_rehab | 11 | 11 | 0 | - | 0 | - |
| jb_oasis | 37 | 0 | 0 | ladder 1, teleport 36 | 0 | - |
| jb_snow | 17 | 0 | 0 | teleport 17 | 0 | - |
| ze_atix_apocalyptic_dp | 8 | 0 | 0 | ladder 8 | 56 | ladder 7 |
| ze_blackmesa_cave | 88 | 4 | 71 | ladder 7, water 6 | 0 | - |
| ze_jurassicpark4 | 23 | 10 | 0 | ladder 2, mover 2, water 9 | 0 | water 46 |
| ze_keep_surviving_dp_v2 | 44 | 19 | 7 | water 18 | 0 | - |
| ze_mario_tower_lg | 245 | 162 | 22 | ladder 43, teleport 18 | 17 | teleport 26, water 68 |
| **141 maps** | 532 | **213** | 100 | | **79** | |

The other maps have none. ze_blackmesa_cave's pool: its floor (area 2, 928) lies under a func_wall grate (x 1302..1888,
y -3853..-3020, 1088..1104, drawn alpha-tested). The grate is mostly holes (16% of it solid, the bars and frame), so a player
falls through into the water and climbs out onto a bar or the frame: the 6 links out of the pool are real swim-outs. They
first read as none because the face to climb against was looked for only in the world and only under the surface; a bar is a
brush entity and its face is at the waist of a swimmer (8 over the surface). With both looked at they're `water` and stay -
taken out, the humans lasted 264 s a round against 357. The learner had the same blind spot: its fixed version refused the
swim-outs (a fresh learn's pool had 62 links in and none out); its water check now sees entity faces at the waist, and a
learn makes the way out again (below). The learner also now takes a brush entity's top for ground where a line passes it and a
crouched body doesn't (a grate's bars: the compile tools leave {-textures out of the point hull), so the bars get areas.
In Zombie Escape the brain already cuts most
of these at load (ZeCutClimbs, links up more than 132 a hull can't climb): jurassicpark4 14 cut at load before, 4 after - the
same nav in play; mario 204 -> 49 (2 left by ZE's cut, #84 -> #3991/#3995, 176 up off a platform's edge, now out too);
keep_surviving 14 -> 0 (5 left by ZE's cut now out). Outside ZE nothing cut them.

**Measured** (PC, hidden native hlds 127.0.0.1 -nomaster sv_lan 1, timescale 2, brain ls-120navfix, the live nav against the
cleaned one, same .lsv):
Stuck = seconds a live bot meaning to go somewhere (Hunt, MoveTo, InvestigateNoise, ...) moved under 30 units in 5 s, per
bot-minute, from the brain trace (scripts/navfix/stuck.py); "by the links" = the part within 250 of a taken-out link's foot.

| map (mode, bots, minutes an arm) | live nav | cleaned |
|---|---|---|
| jail_rehab (Jailbreak, 12, 15) | stuck 9.8 / 10.5 s a bot-minute, by the links 1061 / 1114 s; prisoners won 1 of 8, 4 of 9 | 8.3, by the links 599 s; 3 of 8 |
| deathrun_temple (Deathrun, 10, 15) | stuck 17.4 / 19.9; finishes 1 of 9, 1 of 8 | 24.3 / 21.4; 0 of 9, 0 of 8 |
| deathrun_jigsaw2 (Deathrun, 10, 10; not a bot map since 1.0) | stuck 16.8; finishes 0 | 15.0; 0 |
| fun_allinone (Fun, 10, 10) | stuck 6.3, by the links 36 s | 6.5, by the links 0 s |
| ze_mario_tower_lg (ZE, 16, 25) | humans lasted 402 / 458 s a round; stuck 7.0 | 538 / 326; 8.2 |
| ze_keep_surviving_dp_v2 (ZE, 16, 25) | lasted 428 | 460 |
| ze_jurassicpark4 (ZE, 16, 25) | lasted 464 / 408; stuck 17.1 | 369 / 420; 22.3 |
| ze_blackmesa_cave (ZE, 16, 25) | lasted 357 | 264 with its pool links out - they're swim-outs, kept (above) |
| ze_atix_apocalyptic_dp, its 56 falls (ZE, 16, 25) | lasted 192; stuck 11.3 | 177; 9.6 |
| ze_mario_tower_lg, 162 + its 17 falls (ZE, 16, 25) | lasted 463; stuck 10.1 | 538; 8.9 |
| deathrun_jigsaw2, 2 + its 6 falls (Deathrun, 10, 10) | stuck 13.2; finishes 0 | 16.5; 0 (the falls' tops never stood at: 0 s) |

No escapes in any ZE arm, live or cleaned (ZE.md's bar for these maps: mario 0/10, blackmesa about 1 in 30). How much is
noise: jurassicpark4's two navs are the same nav in Zombie Escape (its load-time cut takes the same 10 links out of the live
one), and its pairs still went 464 -> 369 and 408 -> 420 lasted, 17.1 -> 22.3 stuck. Temple's one link climbs out of a pit
no link leads into (areas 454/33/39/453 at -480, only reached by falling in; 1-2 trace rows there per run, nobody stalled by
it), so its spread is the same noise. jail_rehab is the clear one: the prisoners stood under the cage wall (MoveTo, "off the
wall") taking the floor-to-cage links; with them out that time halved. An earlier cut that left 4 of them in (counted then as
the cage ladder's, 200 off) did no better - why the ladder rule asks for the ladder by the near area.

Every cleaned nav loads the map's unchanged .lsv (`map knowledge for <map> loaded`). jigsaw2's two pairs went 16.8 -> 15.0
and 13.2 -> 16.5: noise (no bot ever stood at a taken-out link's foot; the map isn't a bot map since 1.0).

Fresh learns of ze_blackmesa_cave on the final brain (ZE settings, bot_ls_nav_boost 1): the learner's check 0; the grate's bars
get areas (98 spots against the live nav's 71 and the first fix's 44: the rest of it is holes); the pool gets its swim-outs
back (9 links out, 70 in; the first fix had none out); 2289 of 2298 areas walked to from the spawns (the live nav: 1200).

**Falls that kill** (79 in the live pack, all taken out: ze_atix_apocalyptic_dp 56, ze_mario_tower_lg 17, deathrun_jigsaw2 6; a link down
more than 756 - a fall that kills from full health - that no water, teleport, ladder or lift catches). Each one checked with
scripts/navfix/falls.py (scan/<map>.falls.txt): a landing in a trap - a trigger_hurt on from the start, or one a button turns
on there - would be deliberate (a deathrun trap, a ZE suicide pit) and stay; a landing on a floor the map is walked on is the
learner's mistake. All 79 are mistakes: they land on main floors (4-27 links in and out of each landing area); the only hurts
over them are the round-end kills as big as the map (atix 'hurtend', mario 'a1hurt', both off from the start). They came from
the same bad end look-up (an end taken at any height, the drop back from a link that went up). The 2.0 path cost already
refuses a fall a bot wouldn't live through, so they misled the other searches (the ZE route, reach, the climbs) more than the
paths; a zombie's health takes the fall, but ZE navs are learned with drops of 450 at most on purpose. Taken out (clean.py
--falls). The learner doesn't make them: its own drops stop at bot_ls_nav_drop (450 for ZE) or DeathDrop, ends are taken at
their height, and its check takes out and lists any fall that kills with nothing to catch it - fresh learns: 0 (mario's old
learner made 32).

**Uploaded 2026-12-17 ~21:55 (the user's OK via the coordinator)**: the 9 cleaned navs (292 links out: 213 that nothing climbs,
79 falls that kill) with their unchanged .lsv, list.json re-downloaded first and only these 9 entries changed (nav_sha256 and the
old sha added to "replaces"; today's zm_ and tactics entries as they were), scripts/r2-navs.sh: 9 navs + list.json up, 275
unchanged, nothing deleted. Every one of the 284 files then checked over HTTPS by size and sha256: 0 bad. The pre-upload
copies: ~/loner-strike-bench/navfix/live-before/.

## 7. Surf maps and their lines (surf-120, 2.0, 2026-12-18; M-005)

Surf is a core mode but no surf map shipped: picking Surf said "Get maps". Now setup's core install brings the two most popular
surf maps on GameBanana's CS 1.6 Surf category (5501), picked the way the app's store lists them (apiv11 Mod/Index, most
downloaded and most liked; download counts from each ProfilePage, 2026-12-18):

| Map | GameBanana | Downloads | Likes | Views | Why |
|---|---|---|---|---|---|
| surf_water-run | 95643, file 297769 (surf_water-run_2.zip) | 17,108 (1st) | 5 | 39,554 | the most downloaded |
| surf_ski_2 | 95619, file 317220 (surf_ski_4_2.rar, the map only) | 8,802 (9th) | 11 (the most of the 10 most downloaded) | 104,434 (the most of any, 2.6x the next) | the classic, and Play's Surf preset already named it |

(2nd by downloads, surf_ninja: 14,733 and 3 likes. The most liked overall are 2020s maps with few downloads: surf_cyberwave 21
likes / 1,031, surf_utopia 12 / 2,719.)

Both pinned in catalog/funmaps.json with a backup copy on dl.lonerstrike.com/maps/surf/<map>/ (upload-only, as the era maps:
~/loner-strike-bench/surf-mirror/{stage.py,upload.sh}) and full credits (CREDITS.md, the app's credits). Checked whole:
textures in the .bsp or halflife.wad/cstrike.wad, skies office/cliff in the game, water-run's sprite in its download; its four
own sounds were never in its download (silent there, harmless).

**Bots.** The 2.0 brain explores a surf map in-game (Go-Explore, cs_bot_surf.cpp) and only has lines after its first minute.
New in ls-120surf: the explored lines are kept in maps/<map>.lss (read when the map starts if it's for this .bsp and these
physics; written once exploring's done, never over a file that's there; `bot_ls_surf_build 1` makes the file a map ships with:
4x the tries). The nav pack carries <map>.lss for surf maps (list.json `lss_sha256`; navpack.rs puts it in with the pair or on
its own, a missing one doesn't hold the pair up; navs.rs sends it to local servers; r2-navs.sh uploads it).

`bot_ls_surf 3` says what each bot does twice a second (LSSURFB); that found the repeat-pattern falls:
- walking off the start at a slant onto the side of the first ramp (surf_ski_2's west walkway, water-run's CT corner): the
  walk-off now picks a ramp that goes on that way and has room either side;
- lines picked toward dead ends (a place nothing flown on from survives): a target's lines must go on 2 s more;
- the stock bot wandering a platform until it walked off the far edge into the drop (a fifth of water-run's early deaths):
  surf bots stand and look for the way off; the stock bot walks only when there isn't one;
- slow on a ramp (landed on its crest, stalled): pressing into it along the level line kept a bot there until it slipped off;
  now it dives down the face the way the ramp runs longer, unless the edge is close;
- no line: riding with a 20 degree dive took riders off a ridge's outer edge; now the middle of the face (climb near the edge);
- re-picks: well off a line (160 u) a fresh line sooner, and a hop back onto it sooner the faster it goes;
- with no line on a ramp, its own way unless the ramp ends just ahead (ski_2: bounced off the crest toward the ski's top end).

**The exploring's tries, by start** (scripts: the .lss read back per start). On surf_ski_2 one start - a teleport's destination
high on the map (-2986 3663 1808) - took 96% of the archive (14,851 of 15,403 lines) and the spawns' lines stopped at the bottom
of the ski; on surf_water-run one spawn start took 84%. The exploring now picks a start first (by the square root of its places:
each start alike let one stuck start, bouncing in a corner of water-run, fill the archive), then a place of its lines; and a
place's better state has to be 5% better. Each spawn is its own start (160 u apart). Even so the spawns' lines on ski_2 don't
get past the turn at the bottom of the ski (the one from 'outs', above the ski, does): that turn stays ski_2's main fall.

**Measured** (a Linux test machine, hlds_linux 127.0.0.1 -nomaster sv_lan 1, Surf mode, 10 bots, 6 min a run, recorded 10 times a
second by a test-only plugin; ~/loner-strike-bench/surf-results). Before: the 2.0 brain (ls-120r4) with the map's learned nav and
no lines file; after: ls-120surf (a10/a10b 2e6893c5, a11 the tip f4d5b844) with the nav pack's nav, .lsv and .lss. "Stuck" is zz_reg's (as the smoke run); "places" the
128x128x256 cells bots were in; a life runs from a spawn to a fall (the floor's jail teleport on ski_2, a hurt on water-run).

| run | brain, files | stuck (zz_reg) | standing at spawn 8 s+ | places | life: median distance / past 3000 u | falls (per round) | biggest fall cluster |
|---|---|---|---|---|---|---|---|
| base_ski2_a | r4 (before) | 29/2514 | 126 s of 2415 | 371 | 2591 / 0% | 99 (9.0) | 20 |
| base_ski2_b | r4 (before) | 25/2240 | 40 s of 2192 | 318 | 1121 / 3% | 76 (5.8) | 15 |
| a10_ski2 | surf (after) | 15/2599 | 108 s of 2533 | 350 | 2691 / 10% | 106 (7.6) | 22 |
| a10b_ski2 | surf (after) | 543/1660 | 17 s of 1600 | 189 | 2457 / 6% | 14 (7.0) | 4 |
| a11_ski2 | surf (after) | 0/2649 | 94 s of 2544 | 338 | 2728 / 11% | 113 (8.1) | 23 |
| base_wr_a | r4 (before) | 0/2188 | 11 s of 2103 | 831 | 1254 / 18% | 135 (9.0) | 16 |
| base_wr_b | r4 (before) | 49/1887 | 6 s of 1825 | 842 | 937 / 20% | 115 (9.6) | 11 |
| a10_wr | surf (after) | 0/2202 | 5 s of 2120 | 687 | 2624 / 24% | 110 (7.9) | 8 |
| a10b_wr | surf (after) | 12/2365 | 19 s of 2232 | 676 | 2638 / 29% | 114 (8.1) | 8 |
| a11_wr | surf (after) | 0/2325 | 50 s of 2248 | 692 | 2664 / 31% | 111 (7.9) | 7 |

- **At the start:** the smoke run's "Ts stuck at spawn 46%" (PC, older harness) didn't show on the bench with the 2.0 brain
  either way (stuck 25-29 of 2,200-2,500 bot-seconds before, 15 after). Bots stand 2-3 s, then walk off onto the ski. Falls
  right after the walk-off on ski_2: 1.4-1.6 a round before, 1.4 after (in between, some versions made it worse: fixed).
- **From the first second:** with the .lss a map's bots have 6,500 (ski_2) / 6,400 (water-run) places of lines when it starts;
  without, 17 at 10 s and the first minute is exploring.
- **water-run:** a life goes about twice as far (median 2,624-2,664 u vs 937-1,254), 24-31% get past 3,000 u (18-20%), falls
  7.9-8.1 a round (9.0-9.6), and no fall spot repeats more than 8 times a run (11-16).
- **ski_2:** lives get as far or further (2,457-2,728 vs 1,121-2,591) and 6-11% pass the turn at the bottom of the ski (0-3%),
  but that turn is still where most bots fall (4-5 a round before and after): the repeat pattern left. The spawns' lines don't
  get through it (above); a bot that does is on a line from higher up. a10b's 543 "stuck" seconds are bots waiting in the jail
  (where the map sends a fall) through one 5-minute round.

