# Bot friends handover (2026-12-10)

Branch **friends-120** in `~/loner-strike-friends` (from test-120; career-120 merged in at the start; test-120 at
02907f9d8 merged again on 2026-12-10). Local commits only, never pushed, no co-author lines.
Design: `~/loner-strike-bench/season-mockup/BEYOND-CAREER.md` section 1. Contract and code notes: `docs/notes/BotFriends.md`.

## Commits
- cdb535483 spec (BotFriends.md)
- App: e06146691 (botfriends.rs, career/friends.rs, routes + policies), 9d5daa1bb (UI: Play Friends row, last game,
  unfriend note; People > Bot friends tab; Career recruits + ringer; Playwright spec), 0b63a5c87, 1c7960e5e, 202a168ab
  (botfriends.ini, never friends.ini), e4ff0c872, a510a77e2 (no-style base = menu roster), a6df198cd, fbbc63dcf, 5522bcb54
- Plugins (branch friends-120-pl, merged at cc13c25dc): 9715ae3c5, c419e0b56, 6f7794aa9, 379c279fb, 643e4b648
- Merges: 62f7c9c92 (career-120), 34c0cb77a (test-120 02907f9d8: Career page split; recruits now in parts.tsx Tryouts,
  ringer in Team.tsx; PlayerFile keeps both voice and arch), cc13c25dc (plugins)
- After the merge: 4de569e8f (fixture voice, Career area names /friends, one NOT_SHOWN pace line), and the Career-split
  marks/tests commit after it.
- Brain: `~/regamedll-friends` branch **friends-plans** (from career-plans 1cefa0e9): 545afea4 `bot_ls_plan_friends`
  (a friend's own odds on a person's "Let's do" call). Linux build OK on testbench_ubuntu (`~/friends-brain`, rc 0);
  not benched; Windows and Mac builds not done. It must be cherry-picked into whichever brain branch ships.
  Without it, gm_tactics' friend odds are ignored (friends still favor chat requests: follow/cover/hold).

## What's built
Add (last game list in Play, `/friend <name>` in game, People > Bot friends, Make a friend incl. "after a real
player" with the personality-only rule, import .lsplayer); remove (Policy Ask); Friends row in Play (tick, always
bring, with you/against/random; 32 saved / 8 invited; friends count toward the bot count); app writes botfriends.ini +
friends_profiles.db and composes BotProfile_Friends.db (data folder) at Play start; gamemodes brings invited friends
by name (bot_add_t/ct) and places teams; gm_pubserver never renames/churns/kicks them; gm_people: fixed person,
affinity starts 3 and moves at 1/3, last_game.ini, friend_events.txt, rare earned unfriend; gm_botchat: greet by name,
more lines/replies to you, banter, defend you, trade you on 30% of rounds, 77 new lines; gm_humanbots: never the
occasional hacker; export .lsplayer (card only); Career: friends as first recruits (Tryouts) and a one-night ringer
(Team tab). Friends are not stronger: skill only from the card.

## Tests (PC, F:\ls-friends)
- cargo `botfriends career mcp::`: 225 passed, 0 failed (`F:\ls-friends\ct.log`, at the final commit).
- tsc clean; Playwright bots.config: 366 passed + 4 Career friends tests failing from the merge, fixed after;
  botfriends.spec.ts 20/20 at both sizes after the fix. Screenshots checked: `~/loner-strike-bench/season-mockup/friends-shots/`.
- Plugins: all 6 compile clean on the PC at cc13c25dc; check-no-server-exec.sh passes.
- Bench (testbench_ubuntu `~/friends120/fr.py`, results `res/b1..b4` plugins branch, `res/m1` merged): friends write
  BotProfile_Friends.db, join by name (Mira bot_add_t against, Nap bot_add_ct with), greet the stand-in "you"
  (gm_friends_you Bandit) by name, banter, /friend writes an add event. The server copy is deleted after each run.

## 2026-12-10 follow-ups (this round)
Commits on friends-120: b0cc38c98 (plugins), 9e9dbd5f5 (app), 8e58221f1 (bench fixes, AI & voice row).
- **AI Conversation, friends made after a real player** (user decision): the model is told it plays a fictional
  character with that personality only and never claims anything about the real person. Trained model: per-bot system
  line `MODEL_PRE_FICTION` (same for warm-up and asks), `[card]` without the made-up age/city/job. App model:
  `"fictional": true` in POST /api/botchat/reply, `FICTION` / `FICTION_RULE` in smartchat/reply.rs (also the Try it
  trained prompt). Written {age}/{city}/{job} answers are shrugged off for them. Rust test `fictional_friend_is_told_so`.
- **Memory step 1 (moments and nicknames)**: gm_people (vault `m|<bot>|<person>`): up to 3 moments (clutch, trade,
  knife, tk, knifed, rude) + a nickname; good last 14+7xS days, bad 4+3xS; gm_memory (on by default, Bots > AI & voice
  > Bots remember you, and the Bots tab's Talking). gm_botchat slots {nickname} {moment_map} {moment_kind}
  {moment_detail} {moment_when} {days}, botchat-memory.ini (105 lines), friends use it (half their hellos, a third of
  banter), [memory] prompt line + app request `memory`/`nickname`. Files memories.txt / memory_forget.txt; routes
  GET /api/botmemory, POST /api/botmemory/clear {bot?} (MCP Ask). Spec: docs/bot-people.md "Moments and nicknames".
  Not built (A2): the "What bots remember" page, per-moment delete; promises kept/broken as a moment kind.
- **Brain**: `~/regamedll-friends` branch **friends-cut7b** = ls-120cut7b 19dd37f9 + **3f27a031** (bot_ls_plan_friends;
  545afea4 cherry-picked clean, the misplaced throw-fix comment put back). **Commit for the next cut: 3f27a031.**
  Windows (PC): `F:\ls-friends-brain\mp-friends1.dll` (MSBuild rc 0, has the cvar; sha256 3c544296...). Linux
  (testbench_ubuntu, clean build, 0 undefined): `~/friends-brain/cs-friends1.so` (sha256 dbcbfa6c...). Mac not built.

### Tests this round
- cargo `botfriends botmemory smartchat career mcp::` 263 passed 0 failed (PC `F:\ls-friends\all3.log`).
- tsc clean; Playwright bots.config 370 passed (all3.log), then bots-tabs + botfriends 40 passed after the AI & voice
  row (pw4.log). Screenshot checked: bots-in-game-1024 shows "Bots remember you" under How bots respond.
- Plugins: gamemodes, gm_pubserver, gm_people, gm_humanbots, gm_tactics, gm_botchat compile clean (PC amxxpc);
  check-no-server-exec passes; botchat-lint 0 errors (memory conditions/slots added to the lint).
- Bench "Let's do" (testbench_ubuntu `~/friends120/fp.py`, plain cs.so, bots frozen, `ls_plan call t 40 long split`
  every 1.2 s, bot_ls_plan_friends "73 <friend>" = what gm_tactics sets for team odds 40): **friend in 187/244 (77%),
  stranger 88/244 (36%)**; control with the friend not listed ("73 99"): 89/195 (46%) vs 85/195 (44%).
  Results `~/friends120/res/p1`, `res/p0` (summary.txt, plan.log).
- Bench memory (`~/friends120/fm.py`, metamod + this branch's plugins, Bandit stands in for you and a person via
  gm_memory_bench): moments and nicknames made ("1v3 guy", "knife bait", "tk guy"), the same kind again goes to
  strength 3, they survive map changes (vault), memories.txt written, memory_forget.txt `bot|...` removes that bot's
  memories and its line, gm_memory 0 brings nothing up; lines said: "bandit! still talking about dust2 the other day",
  "knife bait *pulls out knife* jk. unless.". Results `~/friends120/res/m3`. Server copy deleted after.

## Needs a person in a real game
Listen server through the app (host wait, first-map file accepted with no rewrite); typing /friend and chatting to
friends; unfriend after repeated teamkills; the round-end team swap (on the bench friends joined on the right side);
"Let's do" with Tactics not on Always through gm_tactics from a real person's chat, with the friends brain installed
(bench measured the brain side only); memory from real play: a real clutch, teamkill, knife and rude line recorded
against your Steam ID, a bot bringing it up the next evening, an "again" line (not seen on the bench: chat caps), the
nickname now and then in place of your name; AI Conversation answering a "real" friend's "where u from" without facts.

## Left
- Ship 3f27a031 in the next brain cut (Windows/Linux built here; Mac when the cut is made).
- A2 "What bots remember" page (per bot, delete a moment, forget me, clear all) on top of /api/botmemory.
- Translations last (English only now: `app/ui/src/locales/en/botfriends.json`, loner_en.txt PPL_FRIEND_* and
  GMS_GM_MEMORY*, botchat-friends.ini, botchat-memory.ini, rules.json gm_memory, server.json botmemory).
