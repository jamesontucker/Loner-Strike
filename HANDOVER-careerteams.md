# careerteams-120: Career scrim with both clans on T (the user's c9 test, 2026-12-11)

Branch careerteams-120, off cfcf35ba4 (test-120, c9), in ~/loner-strike-careerteams. Local commits only.

## What happened (from the user's logs: qconsole.log, AMX L20261211.log, the night's files)
- The scrim was c_20798_1_scrim1_1 (scrim, MR12 playall, side0=CT, human=0), started 12:44 in the user's own game.
- The player was "joining the Terrorist force" about 1 s after connecting, before gm_scrim's Career setup ran at 6 s. All 9 night bots then joined T. In career_live.json, round 1 was won by your clan on T, "bomb", with 0 kills.
- Root cause: gm_scrim `lsc_side_of(c)`, dating from 29acfb608 (Dec 8), not a c9 regression.
  - Your clan's side was wherever the person stood (T).
  - The rival clan, with none of its bots in yet, got its start side: the side opposite side0=CT, which is also T.
  - `task_lsc_add` therefore ran `bot_add_t` for both clans. The warmup tick moved the person to "their clan's side", which was the side they already stood on.
  - Hidden-server nights have no person, so they always got the start sides. That's why no test ever saw it.
- The /ready restarts are intended. They are gm_careerfeel's live-on-three (3 sv_restarts, 2.2 s apart), but they were only said as a small chat line. On a listen server, gm_scrim's lines also print twice in qconsole (server_print plus the client's chat copy), which looks like two go-lives. There was only one.
- Also seen: 6 strangers from the user's saved Quick play bot count (global.cfg bot_quota 15, gm_botstyle 9) joined at map start and counted toward "starts when 7 are ready" until lsc_begin kicked them.

## The fix (179af6e86)
- gm_scrim, warmup sides:
  - In warmup the clans' sides are the night's (team0 on side0, team1 on the other) and never follow the person.
  - From the knife round on, a clan's side is where its players are, else the side opposite the other clan's.
  - `lsc_lineup(fix)` puts anyone of tonight's on the wrong side onto their clan's side, every warmup tick and again going live. Each move is logged.
- gm_scrim, lineup record: the first live round logs `lineup at the start (ok|WRONG): CT <clan>: names | T <clan>: names` and writes `lineup {ok, ct, t}` to career_live.json and career_result.json.
- gm_scrim, bot count: bot_quota 0 at plugin_cfg on a Career night.
- gamemodes `career_clean` keeps Quick play / Play's saved settings out of a Career night. It sets bot_quota 0 until gm_scrim starts, then keeps gm_scrim's count. It also sets bot_join_team and humans_join_team to any, mp_limitteams and mp_autoteambalance to 0, quota mode normal, join_after_player 0, auto_vacate 0, gm_botstyle 1 (the plugin default, the same as the hidden server's tester copy) and gm_hack_occasional 0.
  - The user's saved style 9 (LAN party) had been changing Career bots' skill ranges in their own game.
  - It doesn't touch the saved file, so their Quick play choices stay.
- gm_careerfeel: the three restarts show on the HUD as LIVE ON 3 / 2 / 1, plus a chat line, then "--- MATCH IS LIVE --- / LIVE! LIVE! LIVE! / Good luck, have fun". The CF_LO3_* text is English only, as all CF_ text is.

## A real person in the tests (reusable: scripts/career-night-tests/README.md)
- `standin.py`: a minimal GoldSrc client in Python. The server sees a real player (STEAM_ID_LAN) on a `-nomaster +sv_lan 1` 127.0.0.1 server.
- `teamcheck.py`: gm_scrim's lineup line, the game's own kill log over the first half, and the result's lineup. Strangers fail it.
- `bench_night.py`: a bench night with leftovers, plugin overlays and the stand-in.
- Rust `career/localrun.rs` `local_nights_real` (ignored): the real app path. Quick play start, then a scrim and a match through api_play and app_api::launch. The test-only `steam::TEST_LAUNCH` starts a server copy instead of Steam, the stand-in joins, then bring_in and teamcheck.
- Gate for every cut: bench scrim, match and co-op, plus local_nights_real on the PC. Commands are in the README.

## Proof
Bench (testbench_ubuntu, my own server copy ~/ctnight/srv, cut9 cs.so, c9 plugins plus this branch's 3, FAST 3; results in ~/ctnight/res/<label>):

| run | what | teamcheck | result |
|---|---|---|---|
| before_scrim | c9 plugins, user's leftovers (quota 15, style 9), the stand-in on T 1 s in | FAIL (all 9 bots joined TERRORIST at 13:13:02, no lineup, no kills) | the bug, reproduced |
| after_scrim | fixed, harsher leftovers (also bot_join_team T, humans_join_team T, limitteams 2, autobalance 1) | PASS: Tester moved T to CT, lineup ok, first half bH CT / NS T | complete 2-10 |
| after_match | fixed, knife round, vote, live | PASS | complete 5-6 |
| after_coop | fixed, co-op (host=, hostlocal=1, the stand-in is the host) | PASS, people [Tester] | complete 3-9 |
| dbg_short2 | lo3 HUD with ls_feel_log | PASS; LIVE ON 3, LIVE ON 2, LIVE ON 1, then MATCH IS LIVE, in order | complete |

No strangers joined in any fixed run: bot_quota went 15 then 0 within the same frame at each re-apply.

PC, the real app path: `local_nights_real` PASSED (2370 s; S:\ls-agents\careerteams, run over ssh so it stays in session 0 with no window; build slot 2; the copy is F:\ls-dev\c9\coopsrv copied to S:\ls-agents\careerteams\game, with cut9 mp.dll and this branch's 3 plugins and loner_en.txt):
- Quick play first (classic, 15 bots, style 9) through app_api::launch. It saved `bot_quota "15"` and `gm_botstyle "9"`, the same as the user's global.cfg.
- Scrim night scrim1 through api_play (the same night and matchup as the user's, bH vs SR, with the stand-in on T 1 s in):
  - Tester moved T to CT; lineup ok with bH on CT and SR on T; first half from kills bH CT, SR T.
  - Result complete 2-9; bring_in set the night to done.
  - TEAMCHECK PASS.
- Match night w1 (knife round, vote, live): lineup ok, bH CT / NS T, complete 7-3, night done, TEAMCHECK PASS.
- Logs and files are in S:\ls-agents\careerteams\out\{quickplay,scrim,match} and real.log.

Not covered:
- The real CS client itself: the HUD drawing, the team menu and VGUI.
- The stand-in never moves, so the person's clan plays 4 bots + a body at spawn.
- The PC run is MR12 (LS_LOCAL_ROUNDS) instead of the night's own length.

## Tidy-up and leftovers
- Bench: ~/ctnight (439 MB: srv copy, nights, res, out). Kept for rerunning the gate.
- PC: S:\ls-agents\careerteams (src, target, game copy, out). Delete the target (several GB) when the branch is merged. F:\ls-dev was only read (wt-120lf resources, libclang, c9\coopsrv).
- When syncing a tree from the Mac with tar, set COPYFILE_DISABLE=1. The ._ files broke tauri-build ("capabilities\._main.json: not UTF-8").

## Merge notes
- Files: gm_scrim.sma, gamemodes.sma, gm_careerfeel.sma, loner_en.txt (CF_LO3_*, CF_LIVE_1), steam.rs and sys.rs (#[cfg(test)] hooks only), career/mod.rs (`mod localrun`), career/localrun.rs, scripts/career-night-tests/*.
- Possible overlap with careerfix-120 (Locker room, overlay) and coop/coopfeel: gm_scrim's lsc_* area (lsc_side_of; new lsc_other, lsc_clan_of, lsc_move, lsc_lineup, lsc_lineup_note), lsc_write_json (one new "lineup" field after "plan"), ev_newround, go_live. The app ignores the new JSON key (serde Value).
