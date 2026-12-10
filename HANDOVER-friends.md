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

## Needs a person in a real game
Listen server through the app (host wait, first-map file accepted with no rewrite); typing /friend and chatting to
friends; unfriend after repeated teamkills; the round-end team swap (on the bench friends joined on the right side);
"Let's do" with Tactics not on Always (needs the friends-plans brain); AI Conversation isn't told a "real" friend is a
fictional character (written lines are personality only).

## Left
- Cherry-pick 545afea4 into the shipping brain branch, build Windows/Mac/Linux, bench a "Let's do" with friends.
- Translations last (English only now: `app/ui/src/locales/en/botfriends.json`, loner_en.txt PPL_FRIEND_*,
  botchat-friends.ini).
- A. memory step 1 (moments/nicknames) not built; friends don't need it (history = gm_people numbers).
