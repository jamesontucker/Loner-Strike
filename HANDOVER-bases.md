# Handover: Base Builder bots + saved bases (branch bases-120)

Worktree: `~/loner-strike-bases`, branch `bases-120` (local, not pushed; no Co-Authored-By). Latest state: the last section.
Integration took `11b06c09f`; everything after that is new. test-120 (incl. mapchg-120) merged in at `9069c354c`.

## Files
- `plugins/scripting/gm_botbuild.sma` — bots' own bases, walls, hard doors, check, breach log, adapt.
- `plugins/scripting/include/gm_botbuild_bases.inc` — saved bases (/bases), shown way in (replay),
  hard doors (`hd_*`), feel-out (`sf_*`), person alongside + /helpbase (`person_*`, `help_*`).
- `plugins/scripting/gm_botnav.sma` — new native `botnav_wall(area, on)` (routes go round areas).
- `mods/basebuilder/.../basebuilder.sma` — `bb_bot_clone`, `bb_bot_damage` cvar, `/bases`, `/savebase`, `/helpbase` hooks, main menu 6.
- `plugins/configs/gamemodes/basebuilder.cfg` — prep 30 s, `bb_bot_damage 2.5`.
- `plugins/game/addons/amxmodx/data/lang/loner_en.txt` — BBS_* keys. **5 new BBS_HELP_* lines need translation later**
  (BBS_HELP_LOOK, BBS_HELP_COMING, BBS_HELP_SHUT, BBS_HELP_LATE, BBS_HELP_NONE).

## Commits since 11b06c09f (oldest first)
- open-map bases with their back to the map's wall (`wall_plots`/`edge_plot`), trip cost (base near the blocks it needs)
- person alongside: `person_block_in`, `person_watch`/`move_camp`, `/helpbase` (`sb_help`, `help_at`, `help_found`, candidate `HELPK`=10, MAX_CAND 11; `sb_is` now `SBK..SBK+1` only)
- side walls of wall plots run 40 into the map wall
- per-cell outer depth `g_OutC` (no footholds), `through()` also probes inside-out
- cell counts as built when a block covers its middle (33-unit cubes vs 16-unit cells)
- nobody slacks when the base needs about all blocks the camp places
- help test from a spot with room to stand

## Cvars (new this branch)
`gm_botbuild_saved 1`, `gm_botbuild_harddoor 1`, `gm_botbuild_zombie_try 5..45 (adapts)`, `gm_botbuild_adapt 1`,
`gm_botbuild_corners 0` (room corners: off, leaked on street), `gm_botbuild_walls 1` (only when best pocket > 15),
`bb_bot_damage` (adapts 1.0–6.0 per map, bot builder → bot zombie only).

## Bench (testbench_ubuntu, ONE server, port 27341, folder ~/bbase)
- Brain: `~/int120/srv/cstrike/dlls/cs.so` copied to `~/bbase/srv/cstrike/dlls/` (md5 2c606b35…).
- Mac compile check: `$S/bases-c.sh gm_botbuild 'bb\basebuilder'` (S = scratchpad of this session; CrossOver folder `drive_c/lsbases1`).
- Push + compile on bench: `$S/push.sh <name>` → `~/bbase/<name>.amxx`. Full rebuild: tar the worktree's `plugins/scripting plugins/configs plugins/game/addons mods/basebuilder` into `~/bbase/src`, then `~/bbase/comp.sh all`.
- Runs: `~/bbase/chain.sh <tag> <amxx> <rounds> "<cfg; separated>" map...` → `~/bbase/res/<tag>_<map>.txt`; stop with `~/bbase/stop.sh` (only kills ~/bbase scripts and port 27341).
- Saved bases: `~/bbase/saved.sh <amxx> <map> <rounds> <quota>` (gm_bases_test saves round 1, `gm_bases_test show` fakes a shown way in).
- Base spots + help: `~/bbase/spots.sh <amxx>` (castle .lsh with 2 spots; `gm_bases_test help` 30 s into inferno builds).
- Summaries (Mac): `python3 $S/sum2.py <log>` → rounds, builders won/left, fight length, put-there (fallback), damage, hard doors, zombies over doors, breaches via door/walls. `bbm.amx` (bench-only plugin) logs `[bbm] +N H/Z ...` snapshots and deaths.

## Reading the breach log (gm_botbuild_debug 1)
- `zombie N into base K: x,y,z ...` — its last 10 positions (0.15 s apart).
- `  way: A to B, highest Z; as it went F (hit E), along the ground F2 (on a block|on a player)` — F/F2 = 1.00 means a crouching player fits through there: a real gap. z≈36 over floor = walked in; z 70–140 = over the top.
- `  crossed at …, D from the door, crouched, blocks: [...]` — D < 45: the door area.
- At prep/release: `  prep: opening N along x|y at L, A0 to A1: ##DDD44#` — per 16-unit cell: D door, # full, digit = height/16 (a gap the check found);
  `    blocks: along/across/bottom-top` for each placed block near that wall ((missed) = the trace hit another block first; (NOT SOLID) would be a bug).

## Results (16 bots, 8 a side; builder win = round ran out with builders left)
- Build integration took (11b06c09f, 6 rounds each): street 4/6, castle 3/6, inferno 3/6, aztec 2/6; fallback 5/48, 1/48, 8/48, 16/48.
- Since then aztec (wall plots): fallback 0, every base enclosed + hard door, but 1/6, 0/3, 1/6 won. Street (c15): 1/2.
- Base spots (castle): both used (pocket + sized plot), enclosed, hard doors.
- /helpbase (simulated on inferno): camp re-targeted to HELPK, 3 gaps walled, the person's door kept open.

## Open items
1. **Street: floating/sunk blocks and "no block with a place"** — on base 587 412 one wall ends `####0000000` (7 ground cells open) in 2 of 3 rounds; 6× "no block with a place at opening 2 (7 needing)"; blocks at bottom 72 (floating) and −73 (sunk). Suspect `find_slot` counting teammates' *planned* blocks (`g_PlanTop`) as built, then they never arrive, so the next block goes on top of air; sunk ones possibly turned blocks (`turn_block` size/offset). Not confirmed.
2. **Aztec front wall short** — needs ~60 blocks, 8 bots place 33–61 in 90 s; front ends 64–96 high, a persistent low cell (32–47) on the east wall; zombies climb over (often standing on another zombie). Levers: smaller base on small-block maps, or wall height set by what zombies can actually clear (crouch jump 63, but stacking seen; 76 failed earlier, 112 now).
3. **160 ms planning tick on aztec** — `wall_plots`/`edge_plot` still does one big area in one tick (4 areas a tick); spread further (per grid point) — it's a server hitch.
4. **/helpbase with a real person** — only tested via `gm_bases_test help`.
5. **Gap listed twice** — the help feel-out found the same gap twice (two openings on one line); dedupe in `sf_result` (`same` check is 100 units; lines on one axis/line should merge).
6. **Translations** — the 5 BBS_HELP_* keys.
7. `person_watch`/`move_camp` (bots leave a base a person builds on) not yet seen with a person.

## Session 2 (2026-12-08) - what changed since 21983a7ad
Commits: 97de4d3bb (gm_botnav grid), cdd02972a (search spread, blocks set on real support, corners, help dedupe),
77639c011 (map's wall isn't a taken place; Base spots keep map-wall plots out), 8931d91de (stale reservations),
9117ffc29 (bot builders team up: bb_bot_team in basebuilder.sma - a dead builder's blocks otherwise vanish).
- Base Builder's rule found: a builder who dies in the fight loses all their blocks (removeCamp, to -8192) unless
  teamed up. The debug log's `block N MOVED ... (the fight; its owner X)` lines show it. Bots now pair per camp.
- Bench: basebuilder.amxx can't be compiled by the bench's Linux amxxpc (bad_alloc, also for HEAD) - build it on the
  Mac (`bases-c.sh gm_botbuild 'bb\basebuilder'`, output in the CrossOver folder) and scp it to
  ~/bbase/srv/cstrike/addons/amxmodx/plugins/. comp.sh's BB line silently fails.
- Bench scripts added: plan.sh/plan4.sh/plan4p.sh (search timing), help2.sh (gm_bases_test person: a bot says
  /helpbase via amxclient_cmd - engclient_cmd skips plugin chat hooks), pocket.sh (street's old pocket as a Base spot),
  q2.sh/q3.sh queues. ND=" " before bbase.sh = plugins without AMXX debug mode.
- tickcount() is clock() through a 32-bit sum: wraps every 4295 ms of CPU (ms_since() handles it).
- Height test (instant walls, aztec, 3 rounds each): top 112 - no zombie over the top; top 72 - 4 over (2 standing
  on a zombie). Kept 112.
- Final runs (16 bots): f1 = start damage 2.5: castle 4/5, inferno 4/5, aztec 2/5, street 2/5 (12/20). b1 = start 1.5:
  2/4, 2/4, 0/4, 1/4 (5/16). Start kept at 2.5, floor now 0.6. Bases enclosed at prep: aztec 9/9, street 15/15,
  inferno 15/18, castle 9/18 (castle's second camp's base at -449 -362 has no blocks within 400 and keeps failing
  fetches - "fetch block N" repeated every 2-3 s with no give-up line: look there next).
- Next: remember each map's adapted bb_bot_damage between visits (the start value is global; maps differ: castle and
  inferno want it lower, aztec and street higher).
- Translations needed: BBS_HELP_LOOK, BBS_HELP_COMING, BBS_HELP_SHUT, BBS_HELP_LATE, BBS_HELP_NONE, BBS_HELP_INSIDE.

## Session 2, part 2 (2026-12-08/09)
Commits 25c8563df..35efd1d9c: per-map memory of bb_bot_damage/zombie_try in data/gamemodes/bases/<map>.bots (keyed
to the map's .bsp/.nav/.lsh sizes and saved bases), place supply count (blocks within a 700 walk of where builders
stand to take them; a place needs what it needs + 2, else skipped while others exist, never the 2nd camp's),
a block two fetches never got is left for the round, gm_botnav botnav_flood 4th arg (stop at a distance),
blocks re-seated on what's under them as they go in.
Visits run (16 bots, 4 visits x 3 rounds per map, memory carried): builders won castle 2,2,2,2/3; inferno 3,3,1,3/3
(damage at the 0.6 floor, hard-door tries up to 21); aztec 2,0,1,1/3 (damage ~3.8-4.4); street 1,1,1,1/3 (~2.4-3.0).
All 48: 26 builder wins (54%). Not settled per map yet: inferno needs the hard-door tries to keep rising, aztec and
street want more than 4 visits. One block 96 over the ground on inferno in visit 4 (a panel; teammate's in-flight
block counted under it - check).

## Session 2, part 3 (2026-12-09)
Breach-log causes fixed: plot doors at the map-wall end (aztec zombies walked round the hard door's sill at the corner);
unmoved blocks ignored when seating a block (the 96-up block); hard-door blocks no longer stuck behind loiterers/carriers
standing in their place (street: 7 of 12 builds had no hard door, "its blocks didn't get there"; v5-v8: 43 of 48 hard);
tries rise faster at the damage floor. Commits f77a2cbd5, ea171e0f6 and the one before them.
Visits 5-8 (3 rounds each, per-map memory carried; v6-v8 one build t36): castle 2,1,0,0/3; inferno 1,1,1,3/3;
aztec 2,2,1,1/3; street 2,1,2,0/3 (20/48). Castle swung from builder-heavy to zombie-heavy: its hard-door tries
went to 12 at the floor and only come down when zombies win fast with damage <= 1.5 - look at that next.
Worst search tick on the loaded bench (load 5-7): 6-17 ms, a different stage each run.
- (part 4) adapt() is one balance now (commit after ea171e0f6): tries down first when zombies win easily, damage up only
  at tries' floor 4; damage down first when builders hold, tries up only at damage's floor 0.6. Visits 9-12 run on top
  of the learned .bots values (castle tries 12, dmg 2.28 at the start). Summary: ~/bbase/vsum.sh on the bench.
- (part 4 results) Visits 9-12 with the one-balance adapt (t37): castle 2,1,-,2 of 3 (visit 11 had "no bot navigation"
  - one map start in ~50; cause not seen: 2f0f0d7e4 waits for the mesh, the next commit logs the failing step);
  inferno 2,0,1,3; aztec 2,1,1,1; street 1,0,1,2. Over those visits: castle 5/9, inferno 6/12, aztec 5/12, street 4/12.
  .bots now: castle 0.80/4, inferno 0.60/21, aztec 1.07/4, street 1.74/4. Street the one still under 40%: its losses
  open-door rounds? check "door open" (11 of 57 builds in v9-12) per map next.
- (part 5) 815e75efd: adapt's steps shrink with the map's rounds (g = 6/(6+rounds), 0.3-1.0: damage factor^g, tries
  step*g). Visits 13-16 running (~/bbase/q8.sh, t38; done flag res/q8.done). Then: vsum.sh, per-map wins over 13-16,
  and grep "no bot navigation" in res/v1[3-6]_* for the failing step.
- (part 6) Visits 13-16 with damped steps: castle 5/12, inferno 7/12, aztec 4/12, street 6/12 (street's damage now
  1.54-1.78, no swings; no "no bot navigation" in 16 map starts). Aztec's 33% traced to unequal steps (0.65 down per
  win vs 1.15 up per loss settles near 25%): made symmetric (last commit). Visits 17-20 running (q9.sh, t39, flag
  res/q9.done).
- (part 6, mid) v17: castle 0/3, inferno 0/3, aztec 3/3, street 2/3; v18: 1/3, 1/3, 0/3, 1/3. With g at its 0.3
  floor after ~45 rounds the damage moves slowly (castle 1.00 -> 1.25 over 6 rounds, 1 win). If v19-20 stay low,
  consider a higher floor for g (0.5) or resetting rounds when the win rate sits outside 40-60% for 2 visits.
- (part 7) v19: castle 1/3, inferno 1/3, aztec 1/3, street 0/3 - recovery too slow at g=0.3. Commit after 6327d9b92:
  full steps while the last 6 rounds are lopsided (window kept in .bots "recent bits seen"). Visits 21-24 queued
  after q9 (q10.sh, t40, flag res/q10.done).
- v17-20 (symmetric, damped steps, t39): castle 0,1,1,2 /3 (4/12), inferno 0,1,1,3 (5/12), aztec 3,0,1,1 (5/12),
  street 2,1,0,1 (4/12). All 33-42%: a bias toward zombies remains. v21-24 running with the lopsided-window rule.
  Possible bias source to check next: zombie wins after 180 s and builder wins with 1-2 left change nothing - are
  late zombie wins more common than narrow builder wins? (count "round over" held>=180 & zombies won).

## State at hand-off (2026-12-10)
- HEAD 827f1a605 (bases-120, local). Cut: 97de4d3bb..827f1a605 (gm_botbuild, gm_botbuild_bases.inc, gm_botnav,
  basebuilder.sma bb_bot_team, loner_en.txt). Translations: BBS_HELP_LOOK/COMING/SHUT/LATE/NONE/INSIDE.
- Balance story (adapt(), per map in data/gamemodes/bases/<map>.bots):
  one balance (tries first, damage at the floor) a0b6f1c76; steps shrink with rounds 815e75efd; symmetric steps
  6327d9b92; full steps while the last 6 rounds are lopsided 3d34272e6; close rounds count (small step) 827f1a605.
- Results, builder wins per 12 rounds (4 visits x 3):
  v13-16 castle 5 inferno 7 aztec 4 street 6 | v17-20 4/5/5/4 | v21-24 7/8/6/3.
  Street sat near 1 in 3 because late zombie wins weren't counted -> 827f1a605. Visits 25-28 running now
  (~/bbase/q11.sh, t41, flag ~/bbase/res/q11.done; ~/bbase/vsum.sh prints per visit). Check street over 25-28.
- "no bot navigation": not seen again in 64 map starts since the new log line (cause still unconfirmed).
- Bench idle when q11 finishes. Mac/PC not used (no Windows brain of the same build).

## Session 3 (2026-12-10)
- v25-28 (827f1a605, t41): castle 7/12, inferno 7/12, aztec 5/12, street 2/12. No "no bot navigation" (16 starts).
- 8e7f74729: lopsided last-6 window -> at least the medium step (1.15 / tries 4) however close each round was
  (inferno: 6 narrow builder wins in a row moved tries +1 each). Out-of-reach debug says why. t42, visits 29-32 (q12).
- 86fd2f78b: zombie tries log their end too ("... (zombie)"). Found: sum2's "zombies over hard doors 0 of N" is NOT
  a success count (v29 castle 9 in of 125). Door breaches v29: most had no try (street 5 of 10) or followed a miss
  that stopped at sill height -> zombie on the sill crouch-walks under the lid, past the tries lever.
- 641cbfafa: hd_off_sill() pushes a zombie that is on a hard door's sill without a running try back out (dbg
  "zombie N off the sill"). t43, visits 33-36 (q13.sh, flag res/q13.done) queued after q12.
- Also seen: aztec/street ~1 in 5 builds "no hard door (its blocks didn't get there)": sill blocks "out of reach"
  (hd_choose picks by distance only). The new debug line will say no way / not seen / time up.
- v29-32 (t42): castle 6/12, inferno 7/12, aztec 3/12, street 6/12. v33 (t43): 1,3,3,1 of 3.
- Found (v29-33): builders killed inside before any breach - aztec 21, street 18, castle 3 (v29-32). bbm now logs
  "[bbm] killer at x y z" after each death (bench ~/bbase/bbm.sma, backup bbm.sma.bak). Street v33: door holders
  knifed through the hard door's slot over the sill from outside (killer ~25 out, 40 away).
- b09ebb756: hard door's holders stand 96-128 in (hd_built()). t44, visits 35-38 (q14.sh, flag res/q14.done);
  v34 ran t43. Scratch tools (Mac): first.py (first breaches per round), deaths.py (deaths vs breaches) in the
  session scratchpad - simple to rewrite.
- v35-38 (t44): castle 8/12, inferno 6/12 (3,3,0,0 - two regimes), aztec 7/12, street 6/12.
- Inferno's swing: candidate list (MAX_AUTO 5 by score) filled with unsupplied places; when the 2nd camp's base
  (-262,-1374) fell out, one camp (base at 324,-812) only. Commit after b09ebb756: MAX_AUTO 8. t45, visits 39-42
  (q15.sh, flag res/q15.done). Why the candidate set differs between visits is not yet known.
- v39-42 (t45, MAX_AUTO 8): castle 6/12, inferno 6/12 (two camps every visit now), aztec 5/12, street 4/12.
  Last 12 visits (v31-42 minus nothing): castle 20/36, inferno 19/36, aztec 15/36, street 16/36 - all in band.
- "no bot navigation" root cause found (v39 aztec, mesh step 1, mesh there): step 1's set-up re-ran on g_Deg's write
  cursors when a busy tick ran out of time before its loop -> sum > MAX_ADJ. f5070917b fixes it. t46, v43-46 (q16.sh).
- Bench is shared now (another job in ~/pbl, port 27366). pgrep -f in ssh "bash -c" matches itself: use ps|grep "[x]".
- v43-46 (t46): castle 5/12, inferno 5/12 (2-3 camps every visit), aztec 5/12, street 4/12; no nav failures.
- Street 8/24 over t45+t46 = bias: closeness-weighted steps settle where weighted sums cancel (street: clear wins,
  mid/late losses -> ~1/3). 714a5c281: one step every round (damage x/÷1.15^g, tries ±4g; lopsided rule keeps g=1).
  t47, v47-54 (q17.sh: two sets; res/q17a.done after v50, res/q17.done at the end).
- ee98df985: all 51 BBS_* keys translated in 44 languages (i18n-check passes). Generator: session scratchpad bbs-tr/.
- Compiles: Mac (bases-c.sh, same amxxpc.exe as Windows) gm_botbuild + basebuilder "Done", no errors. Linux amxxpc
  1.10 also compiles basebuilder.sma cleanly: the old bench "bad_alloc" was the bench's stale src missing
  ls_cmd.inc - Linux amxxpc crashes on a missing include instead of an error. (ls_cmd.inc now copied to bbase/src.)
- mod-files-check.py: 3 problems in TURBObasebuilder/sqlFile.inl, identical to test-120 (not from this branch).
- t47 set 1 (v47-50): castle 5/12, inferno 8/12 (climbing from tries 4 / dmg 0.62 to tries ~15 - transition),
  aztec 7/12, street 7/12; no nav failures. Set 2 = v51-54 (q17.done), set 3 = v55-58 (q18.sh, res/q18.done).
  Wrap-up rule (user): two in-band sets in a row on the latest build.
- t47 set 2 (v51-54): castle 8/12, inferno 8/12, aztec 4/12, street 4/12 - each one round outside. t47 over 24:
  castle 13, inferno 16 (tries still rising 15->18 at the 0.6 damage floor, ~1 a round at g 0.3), aztec 11, street 11.
- Statistics: a map that truly sits at 50% lands in 5-7 of 12 only 61% of the time; all four maps 14%; two such sets
  in a row 2%. With 48-round sets: 81% / 42% / 18%. The "two in-band 12-round sets" rule can't be met by noise
  alone - waiting on the user's call on how to judge it (pooled sample / confidence interval). Set 3 (v55-58) runs.
- New bar (coordinator, 2026-12-11): pool 48 rounds per map on the final build (t47 sets 1-4 = v47-62), each map
  40-60% with its +-, and no new failure modes. Set 4 = v59-62 (q19.sh, res/q19.done).
- Failure-mode check: scratchpad fm.sh <v1> <v2> (killed inside before a breach / out of reach / no hard door / nav).
  t47 v47-54 per 12 rounds vs t44: inside-before-breach aztec 20.5 (21), street 15.5 (12), inferno 4.5 (8), castle 1.5 (1).
- Known, not new: inferno ~17 "out of reach (no way)" fetches a round, 40% with the bot <160 from the block (path to
  the fetch spot fails, block not seen). Each such block is left for the round (no loop). Candidate follow-up.
- t47 set 3 (v55-58): 5,8,3,6 of 12. Pooled 36: castle 18, inferno 24 (67%), aztec 14 (39%), street 17.
- 0f3572499 (t48): gain from the last 12 rounds' distance from even (|w/n-0.5|*4, 0.3-1.0), max with the lifetime
  gain; .bots "recent" now 12 bits/seen 12 (old files load). All maps -> pool restarts: v63-78 = 48 rounds/map
  (q20.sh; res/q20a.done after v70, res/q20.done at the end). v59 (t47) finishes first; q19 stopped, v60-62 dropped.
- 2026-12-11: bench servers now start with -nomaster (bbase.sh line 26; backup bbase.sh.bak-nomaster): +sv_lan 1
  alone still lists the server on Steam's public list. Keep -nomaster in any new start script.
- t48 first half (v63-70, 24 rounds): castle 10, inferno 14, aztec 16, street 12; no nav. Castle "killed inside
  before a breach" rose 3 -> 9 per 24: knifed through a hard door slot from ~25 outside, victims ~16 inside but not
  holders. 2ccebe96a: hd_clear() moves any post within 72 of a built hard door (door span +-64)
  back to 96-128 in. t49; pool restarts for all maps: v79-94 (q21.sh; res/q21a.done after v86, res/q21.done end).
  q20 stopped after v71.
- t49 (2ccebe96a) v79-82: castle 7/12, inferno 11/12 (damage 0.6 floor + tries 45 cap: saturated), aztec 5/9, street 7/9.
- Inferno cause: 2nd camp base 5 (-262 -1374) had its door at a step (outside 328, inside 272) -> never a hard door.
  732439b33 (t50): door goes in a walled opening with level floor (op_level), nearest spawn among those.
  t50 v95-102: inferno 19/24 (79%) - base 5 now uses level opening 2 but its hard door built 3/24 ("nobody could get
  over it" 12, "blocks didn't get there" 4): hd_way fails on that opening. Street 11/24 (46%).
  v103 (t50) castle/aztec door check: castle doors same openings as t49; aztec's level doors as before. Waiting on the
  user: one more look at hd_way on inferno base 5, or wrap with inferno builder-favored as a known item.

## FINAL STATE (2026-12-12) - ready for integration (c11)
Branch bases-120, local only, no Co-Authored-By. Range for the cut: 97de4d3bb^..d25f53f93 (36 commits).
Integration already has up to 2ccebe96a + ee98df985 (told 2026-12-12). New since then, for c11:
- 732439b33 a base's door goes in a walled opening with level floor when there is one (op_level; dbg "its door in opening")
- fd11d3898 hard door's way over: floor looks with the blocks off; the log says which side
- d25f53f93 hard door's way over: falls back on the floors the plan found when the look at the sill finds none
Files: plugins/scripting/gm_botbuild.sma, plugins/scripting/include/gm_botbuild_bases.inc, plugins/scripting/gm_botnav.sma,
mods/basebuilder/.../basebuilder.sma (bb_bot_team, 9117ffc29), data/lang/loner_*.txt (BBS_* in 44 languages).
Compiles: Mac/Windows amxxpc and Linux amxxpc 1.10 (with ls_cmd.inc present). i18n-check passes.

Final builder win rates (16 bots, 8 a side; +- = one standard error):
- castle  7/12  58% +-14  (t49; t50/t52 don't change castle's doors - checked v103)
- aztec   5/9   56% +-17  (t49; same check)
- street 11/24  46% +-10  (t50)
- inferno 18/24  75% +-9  (t52, v112-119). BUILDER-FAVORED, cause known: its second camp's base (-262 -1374, base "5" in
  the debug list) can't take a hard door - its main door is at a step (outside floor 328, inside 272) and its only
  level opening has no run-up outside (way over stopped by map geometry at -432 -1367 339). Neither balance lever
  reaches that camp (damage at its 0.6 floor, tries at the 45 cap); its builders hold narrowly (1-2 left at the bell).
  Follow-up if wanted: a camp avoids a base whose hard door can't go (remember it per map, like g_CandBad).
- No "no bot navigation" since f5070917b (cause fixed). Builders killed inside before any breach not rising (fm.sh).
Known, not new: inferno ~17 "out of reach (no way)" fetches a round (each block left for the round, no loop).
Translations: done (ee98df985). Bench: cleaned (see below).

## Session 4 (2026-12-13): final pass (inferno, fetches, per-base setting, stubborn zombies, stand-in)
Commits on bases-120 after d25f53f93 (local, no Co-Authored-By): see "FINAL STATE (2026-12-13)" below for the list.

- Inferno fetches. Root causes (gm_botbuild_debug 2 logs the coordinates of each out-of-reach fetch):
  1. builders inside their own base walked straight at a block outside it, into the walls already up (the mesh doesn't
     know them; "walk straight" hull trace hit a placed block): now out by the door (fetch leg 1 inside the door, leg 3
     just outside) when the fetch spot is outside the base or a built block stands in the straight walk (wall_between);
  2. the only place to stand was fetch_spot's first mesh hit round the block at max(size)/2+40: for 193-long panels in
     a heap that was the heap's end, 140-195 from the middle, with the neighbouring panels hiding it. fetch_seen()
     looks at 20 spots (all round at the box's edge +34/+72, and along the long sides) and takes the nearest one to the
     bot with room to stand (hull) from which the block is seen (middle, top or near face). Seen from nowhere: left 6 s
     (g_BHidUntil), another picked at once;
  3. a bot in a hole the mesh has no way out of (inferno -150 -380: 15 instant "no way" fetches in 30 s, each block
     thrown away for the round): an instant route failure is no longer the block's fault (ST_WAY, block stays free);
     twice in a row the bot goes back to the spawn (as lost_look does).
  Fetch spots are now worked out 48 a tick after the build starts (collect_blocks did all ~227 at once: 33-37 ms).
- Inferno balance: a base whose hard door fails 3 times (and 3x as often as it goes) for the map's shape (hd_plan floor
  or ceiling, hd_way can't get over; not "blocks didn't get there") is kept in <map>.bots as "nohd x y z built failed"
  and the camps build elsewhere (picked last, as a second camp only when nothing else is far enough). When a base is
  left out, adapt's rounds/recent reset (full steps again). Inferno's base 5 (-262 -1374) is left out after 3 fails.
- gm_botbuild_per_base (0 default = gm_botbuild_split as before; 2/3/4 in the app): MAX_ACT 6, bases_wanted(),
  act_has(), nearest_slot(); flood slot 0 for g_BFar (FLOOD_SLOTS is 2). Saved bases still at most 2 (SBK, SBK+1).
  Rules row in gamemodes.sma (CAT_MATCH, SC_MODE), family gm_botbuild_ -> basebuilder (gamemodes.sma MODE_FAMILIES and
  Settings.tsx FAMILIES). Strings: GMS_GM_BOTBUILD_PER_BASE, GMS_GM_BOTBUILD_PER_BASE_V (loner_en.txt), rules.json
  gm_botbuild_per_base - English only, need translating.
- Stubborn zombies: grit() from gm_people (2: tilty, or a rusher who isn't chill; 0: chill; 1 the rest). The tunnel's
  mouth is remembered (g_TunAt) when a zombie starts crawling a low way; each life it goes back there with chance
  0/20/90%, after 0.5-2.5 s; at most 2 at a tunnel (tunnel_crowd), the rest go_hold 140-220 back and look again in
  2-3.5 s; grit 2 waits 7 s (not 5) before backing out and retries after 1-2 s, three times a life, then leaves it.
  Debug: "back to the tunnel ... (grit N)", "waits its turn", "leaves the tunnel this life".
- Bench tools: ~/bbase/st.py (stand-in driver), bbp.sma/bbp.amxx (bench-only person helper: bbp_put/free/god/guard/
  claim/who; sets the stand-in on the ground), ststop.sh (stops st.py/standin by their own argv), standin.py copy with
  rate 100000/cl_updaterate 101/100 Hz sends. bbase.sh loads bbp.amxx when it's in plugins/ (backup bbase.sh.bak-bbp).
  gm_bases_test tunnel (plugin): the last camp's door lidded at crouch height (46 up), the inner layer behind the door
  moved off, the first person put in.
- PC test servers (native Windows hlds, mine only): S:\ls-agents\bases\srv1-4 (engine copied from F:\ls-plans\s1 when
  not running, cstrike from the bench, Windows metamod/AMXX/modules, brain F:\ls-dev\brain-cut10b.dll A5CAF1C64A1C),
  pcrun.ps1 (visits like run.sh, -nomaster +sv_lan 1 +ip 127.0.0.1, below normal, waits while hl.exe runs, stop.flag),
  gstat.ps1, res\g{c,a,s,i}v<N>_<map>.txt. Ports 27471-27474.

## FINAL STATE (2026-12-13) - ready for integration (c11)
Branch bases-120, local only, no Co-Authored-By. New for c11 since d25f53f93 (the range integration already has queued):
d25f53f93..fb7389e9c (+ this handover commit):
- 89da154ab fetches get their blocks (door detour, fetch_seen, instant no-way not the block's fault, spots spread over
  ticks); bases whose hard door never goes left out (nohd in .bots); gm_botbuild_per_base; stubborn zombies
- e500eda0f "Bots per base" on Rules > Base Builder (gamemodes.sma row + family), MCP policy, strings
- efcef456a a base left out for its hard door resets adapt's rounds/recent (full steps)
- 32e60ed59 stubborn zombies tuned with the stand-in (two crawling a tunnel at once; grit; gm_bases_test tunnel)
- fb7389e9c review fixes: sb_is/sb_of back to two slots (SB_SLOTS; MAX_ACT 6 ran into HELPK), g_NoWay reset per
  round, a zombie waiting at a tunnel isn't "getting nowhere"
Files: plugins/scripting/gm_botbuild.sma, include/gm_botbuild_bases.inc, plugins/configs/gamemodes/basebuilder.cfg,
plugins/scripting/gamemodes.sma, plugins/game/addons/amxmodx/data/lang/loner_en.txt, app/ui/src/views/Settings.tsx,
app/ui/src/locales/en/{modeSettings,rules}.json, app/src-tauri/src/mcp/{routes,tests}.rs.
New cvar: gm_botbuild_per_base 0 (default; 2/3/4 offered in the app). New strings (English only, need translating):
GMS_GM_BOTBUILD_PER_BASE, GMS_GM_BOTBUILD_PER_BASE_V (loner_*.txt; modeSettings.json regenerated by
i18n-game-to-app.py), rules.json gm_botbuild_per_base.
Checks: Mac amxxpc "Done" (gm_botbuild), Linux amxxpc 1.10 all plugins (comp.sh all), cargo test mcp:: (59 pass) +
mcp_route_coverage + every_question_shows_what_its_route_acts_on (PC, build slot), i18n-check, i18n-game-to-app --check,
us-english-check pass; help-pages-check reports only the old GM_HELP_TITLE length problems (ko/kz/mn, not this branch).

Balance gate (native Windows hlds on the PC, brain cut10b A5CAF1C64A1C, 16 bots 8 a side, per-map .bots carried from
the bench's learned state; +- one standard error). The bench's learned state came from the older Linux brain, so the
first 48 rounds include the balance re-learning for this brain (and inferno re-learning after base 5 left out):
| map     | rounds 1-48 (d6)  | rounds 49-96 (final build, 2 servers) | rounds 97-144 (castle only) |
| castle  | 26/48 54% +-7     | 16/48 33% +-7                          | 29/48 60% +-7               |
| aztec   | 19/48 40% +-7     | 27/48 56% +-7                          |                             |
| street  | 26/48 54% +-7     | 24/48 50% +-7                          |                             |
| inferno | 17/48 35% +-7     | 28/48 58% +-7                          |                             |
Castle's 33% is the balance overshooting, not a new cause: rounds 1-48 brought its damage down to 0.61-0.64 (near the
0.6 floor) and the steps back up are small once a map has 200+ rounds (1.04x a loss until the last 12 rounds are
lopsided); it climbed to 1.3-1.5 by round 96 and the next 48 were 60%. Castle 96 rounds (49-144): 45/96 47% +-5.
Inferno: base 5 (-262 -1374) left out after 3 failed hard doors; the camps now take base 0 + base 2 (337 -1399), hard
doors 180 of 192 builds (was 3 of 24 at base 5); from tries 41 / damage 0.6 the first ~12 rounds went to the zombies.
Failure modes (fm.py: per round, rounds 49-96): out-of-reach castle 2.5, aztec 1.1, street 1.0, inferno 3.9 (prep's
count); no hard door 6-10 per 48 (blocks didn't come; no geometry fails but inferno base 5); no "no bot navigation".
Builders knifed inside their base before any breach: castle 0.65, aztec 0.71, street 0.31, inferno 0.12 a round (all
knife, killer 30-75 from the victim at the wall line - the old "knifed through the hard door's slot/over the sill" mode;
older 12-round samples castle 0.25, aztec 0.50). Not from this pass (it doesn't touch the fight); castle 0.79 in rounds
97-144 while the builders won 60%. Worth a look with the c11 brain.
Inferno fetches (prep stats per round): before (t52, 24 rounds) trips 50.1, taken 29.6, put in 22.2, out of reach 19.7;
after (96 rounds) trips 46.9, taken 41.8, put in 36.4, out of reach 4.0 ("out of reach (no way)" lines 1.8 a round).
Street floating/sunk blocks (old open item 1): fixed by cdd02972a - 675 placed blocks over 96 rounds, 0 floating, 2
below the floor that aren't a hard door's sill; enclosed 95/96 at prep; "no block with a place" now means a teammate's
planned block covers the rest of the gap (it waits 2.5-4.5 s).
Aztec planning tick (old open item 3): worst tick 3-6 ms (by its own clock 5.3 ms at most) in 32 map starts; build start
3-4 ms without the debug log's floods (gm_botbuild_debug 1 adds ~35 ms on two-base maps); task_tick 23 ms at worst on
castle (AMXX debug on).

Stand-in (bench castle, scripts/career-night-tests/standin.py from test-120 with rate 100000 / 100 Hz sends, ~/bbase/st.py):
- shows: /helpbase from a real client reaches sb_help and help_at ("closed already" inside a finished camp base, "no way
  out but the door" from an empty pocket or before the walls rise: castle's camps shut theirs within ~20 s, so the
  retarget wasn't caught); person_watch with three of its blocks in camp base 1: "a person is building at base 1: its
  bots go to base 7", base 7 built (3 of 5 walls, hard door) in the 85 s left; zombies crawl in under a crouch-height lid
  to the person (17 crawled in, 14 shot, in one ~3 min fight), go back to the tunnel, wait their turn, back out and retry;
  saved base with a crouch-jump way in (gm_bases_test on round 1's base, then "show"): rebuilt 16/16 blocks in 24-42 s,
  builders in by the way 14 of 19 tries over 3 rounds.
- can't show: anything about moving or aiming (it never sends usercmds - bbp sets it on the ground, moves it, "shoots"
  for it), whether it looks natural, a person's own half-built base for /helpbase. It's dropped ("Reliable channel
  overflowed") every second or third round in Base Builder, mostly at a new round after a zombie round; st.py rejoins it.
- NEEDS-A-PERSON.md: "Base Builder bots, final pass" section (6 items).
Cleanup: PC srv1-8 and the cargo target deleted (S:\ls-agents\bases keeps srv0, win, cs.tgz, mp.dll, scripts, res: 2 GB);
bench plugins = final gm_botbuild (d11), bbp.amxx out, the bench's brain still the old Dec-7 cs.so.

## Follow-ups (2026-12-13/14) - for c12: castle overshoot, knifing through walls, reliable overflow
Commits b239cd223, 43a1b742f, f2c261ae8, b6cb364cd (+ this handover commit). Files: gm_botbuild.sma,
include/gm_botbuild_bases.inc, mods/basebuilder/.../basebuilder.sma, TURBObasebuilder/zombieSystem.inl. No new cvars or
strings. <map>.bots gains a line "smooth <rate> <gain> <side>" (older files load at half gain).
1. Balance (adapt): the step's gain grows x1.15 while a smoothed builder-win rate (each round an eighth) stays outside
   38-62% on one side, comes down x0.7 when the rate turns back 0.06 from its furthest, halves when it crosses, decays
   x0.95 inside; tries step by how many there are (+1 at 4). Replaces the lifetime-shrinking step + full steps while the
   last 12 are lopsided, whose lag drove castle 0.64 -> 1.42 damage in nine rounds (33% then 60% pools). A model of the
   loop (bench ~/bbase/adsim.py) doesn't reproduce castle's swings - the real game drifts more than the model - so the
   gate below is the evidence.
2. Knifing through walls: the game's knife falls back on a head-hull trace from the eye; pressed against a 10-unit
   block panel it is already through and hits a builder up to ~70 behind. basebuilder.sma ham_KnifeWall (Ham_TraceAttack,
   people and bots alike): a zombie's knife does nothing when no pair of parallel lines 6 apart from its eye reaches
   the builder's eyes, middle or legs (and 10 either side) - one line slipped through the seam between two panels.
   Castle's other cause: builders standing on its second camp's hard-door sill, in the slot, knifed from below;
   hd_off_sill() now pushes a builder standing on a built sill back in (only when the sill is what it stands on).
   Brain doesn't matter (plugin-side). Gm_botbuild_debug logs "[bb] a knife through a wall stopped".
3. "Reliable channel overflowed": the stand-in's fault. ReHLDS splits a server packet over the MTU (header
   0xFFFFFFFE) at busy round starts/ends; standin.py read it as sequence ~2^30, then dropped every later packet as old
   and never acked again, so the server's reliable queue filled. Bench copy ~/bbase/standin.py reassembles split
   packets (diff: ~/bbase/standin-split.diff; apply to scripts/career-night-tests/standin.py in test-120): 0 drops in
   ~2 h at 16 and 32 players, after zombie rounds included (it dropped every 2-3 rounds before). Real 1.6 clients
   reassemble split packets. Measured with a bench meter (~/bbase/bbn.sma: every reliable message, print and userinfo
   update to the person), debug off: 16 players, round start up to 2.7 KB in one frame / 3.3 KB in 100 ms (ScoreInfo,
   TeamInfo, AmmoX, HealthInfo, Account, ScoreAttrib, model userinfo); 32 players, the game's own team-model userinfo
   updates 2.4 KB in one frame at round end and at the next spawn. A client's reliable buffer holds 3990 bytes between
   packets, so a full 32-player Base Builder server has ~1.5 KB of margin there. BB's own model refresh (another
   0.85-1.4 KB at +1 s) is now spread 0.05 s per slot. HUD, prints and gm_botbuild's debug add next to nothing.
Gate (PC Windows hlds, brain cut10b, 16 bots; 2 servers a map; rounds after 12 warm-up + 24 on the earlier follow-up
build; pool = 8 visits a server on the final build, f2c261ae8+b6cb364cd):
| map     | final pool       | earlier follow-up pool (b239cd223) |
| castle  | 26/48 54% +-7    | 29/48 60% +-7 |
| aztec   | 30/48 62% +-7    | 24/48 50% +-7 |
| street  | 28/48 58% +-7    | 28/48 58% +-7 |
| inferno | 25/48 52% +-7    | 24/48 50% +-7 |
Aztec's 62% is 0.4 SE over the bar. Builders knifed inside before any breach (fm.py), final pool: castle 0.10 a round
(was 0.52-0.79), street 0.12 (0.31-0.33), inferno 0.08, aztec 0.65 (0.71-0.79): aztec's plot bases still lose
builders across their south wall line (victim on the line, zombie 30-60 out, both on the floor) with a clear pair of
lines between - a real opening at the plot wall the crouch-box check doesn't count, or victims a step outside the plot;
not settled. Builder sill pushes ~11-13 a round on every map (bots keep stepping onto the sill). No new failure modes;
out-of-reach 0.8-6 a round as before; no "no bot navigation".
Aztec follow-up (3dd8aec5f): its builders knifed inside before any breach were at the plots' corners - each wall stands
outside its own line, so the square outside a corner where two walls meet was neither's; zombies crouched in there
("crouched 1, along the ground 1.00" at the SE/SW corners; the prep cell check said shut). Plot walls along x now run
PLOT_CORNER 40 past each corner (all plot kinds). gm_botbuild_debug logs every "builder N killed before any breach of base
K" with both positions, in/out of the base, eye line, crouch hull and the wall cell crossed. 18 aztec rounds (PC, 2
servers, start damage 4.0): fm.py's count 1 (0.06 a round, was 0.65); builders won 14/18 (the balance takes it down from
there). The new log still shows a few at the east wall's south end (victims at x 296-316, zombies at ~350 inside the
wall's 66-deep footprint, eye line clear though the cells read 126-132 built) - the next thing to look at if it matters.
