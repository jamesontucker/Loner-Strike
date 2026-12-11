# Locker room memory in matches: handover (2026-12-11)

Branch **lockermem-120** in `~/loner-strike-lockermem` (from test-120 at cfcf35ba4). Local commits only, never
pushed, no co-author lines. The user's ask: "I'd assume any convo had in the locker room would still be relevant to
the bot in the game, like they can recall conversations had there." Notes for the next person: `docs/notes/Career.md`,
"The Locker room in the game".

## Commits
- a806094b0 app: `career/lockermem.rs` and its hooks (story::answer, api_say, co-op #clan, night.rs, finish_night,
  bring_in, health.rs copy and tidy), routes `GET /api/career/:id/talked`, `POST /api/career/:id/talked/forget`,
  co-op `/api/coop/friend/forget`, MCP policy and route text, `smartchat::complete_now`, reply prompt takes 3 memory lines
- 035a46720 plugin: `plugins/scripting/include/gm_botchat_locker.inc` (included at the end of gm_botchat.sma),
  hooks in gm_botchat.sma, `plugins/configs/gamemodes/botchat-locker.ini` (84 lines), botchat-lint knows the include
- e61b17d53 UI: Locker room person panel list + forget, Settings "Locker room memory" + Clear all, "will remember
  that" toast, co-op friend's own list; Playwright `career-lockermem.spec.ts` (3) + one co-op friend test
- f23baa56b plugin fix: the promised gun is {item} (pick_line drops {gun} lines without the bot's own gun); a
  reminder that can't be said is retried twice, then skipped
- 87c40e5ec Locker room prompt wording from the person's side
- the last commit: ask answers in team chat; this handover

## What's remembered
Per bot and per person ("you" = the host; a co-op friend = their player id), in `career.extra.talked`, 6 per pair,
one short line each, never a transcript. Kinds: promise (hold a spot, drop a gun, a start, "we win this one", carry,
entry, jerseys, other), plan for a map ("rush b on inferno"), ask (slow down, push, play with the team, fix your
game), argument, praise, joke, nickname. Bad ones (arguments, broken promises, refused/ignored asks) fade after 3
weeks, good ones after 6.
- **Without AI**: written choices map directly (`from_choice`, called from story::answer, so a typed answer that's
  classified to a choice counts the same): bench.0 promise a start, poach.0 jerseys, afterLoss.0 ask the blamed one to
  slow down, afterLoss.1 ask to trade, scrimWorst.1 fix it, scrimStar.0 praise, rivalTaunt.1 argument with the rival
  (he brings it up when you play them), cheat.0/1, strat.0 plan (his secret spot), music.0 / afterWin.0 / kid.0 jokes,
  tired.0 "we got this" (a win promise), bench.1 argument.
- **With AI Conversation**: typed lines are read by precise rules first (`found_in`: nothing when unsure; unit tests
  list what's caught and what isn't); only a line with a cue the rules can't place goes to the local model
  (`model_prompt` few-shot, greedy, 16 tokens, via `smartchat::complete_now`), and its answer is kept only if it's a
  known kind, short, and what it's about (spot, gun, map) is in the line (`from_model`). His reply decides an ask
  (agreed / refused) and a joke (he laughed).
- Agreed asks change how he plays the next 2 nights (people_fixed.ini: slow down aggression -15, push +12, team
  teamwork +10).

## How it shows up in game
`career_talk.ini` (data/gamemodes) has, per bot in tonight's lineup (both clans) and person tonight, the 3 most
relevant (open promises first, then plans/asks for this map, then the strongest and newest).
- **AI Conversation**: those lines go first into what the bot remembers of the person it's answering, both paths:
  the app's JSON (`memory`, now up to 3) and the trained model's [memory] line (`remembers: Kev promised in irc to
  hold b on inferno (held it 2 of 3 rounds so far); ...`). Nickname from the Locker room wins `calls them:`/{nickname}.
- **Written lines** (botchat-locker.ini, {spot} {item} {plan} {said} {ask} {nick}): one reminder a round in the first
  5 rounds of each half, 3 a night, promises first (a hold promise on a CT round, a "rush b" plan on a T round);
  a hold promise broken twice is called out once ("thought u had b??"), one kept 3 rounds praised once; a dropped
  gun reaching him gets a thanks.
- **The game checks** "hold <spot>" (20 s into each CT round, alive: place_of says b / b side / BombsiteB) and
  "drop <gun>" (a weaponbox the person dropped with that model touching him), and writes `career_talk_result.txt`
  each time it changes.

## After the match
bring_in reads career_talk_result.txt into the night's extra, finish_night → `lockermem::after_night`: hold kept if
held in 60% of judged CT rounds; drop kept if it reached him; start kept if he played; win/plan by the score;
carry/entry by your line; asks listened/ignored by his opening deaths/duels/rating. He says it in #clan
(`lockermem.irc.<state>.<act|kind>`, e.g. "\"ill hold b\" lol. 3 of 9 rounds"), a promise moves his feel by ±1, and
the moment keeps the outcome: the Locker room's prompt quotes it next time (`talk::said_before`) and the page shows it.

## Proof
- cargo on the PC (`S:\ls-agents\lockermem`, build slot, below normal): career 235 passed, mcp:: 70 passed,
  smartchat 35 passed (lockermem 7 + 2 ignored bench tests, talk 2, reply 11).
- tsc clean; Playwright career-lockermem, career-coop, career-rooms, career: 134 passed (LS_API at a closed port,
  own Vite cache). Screenshots checked: `S:\ls-agents\lockermem\shots\lockermem-*.png`, `coop-friend-talked-*.png`.
- **Real headless Career night** on testbench_ubuntu (`~/lockermem`: own copy of the c9 server, c9 plugins + this
  gm_botchat, cut9 brain; `cnl.py`), de_inferno, files written by the app (`lockermem_bench_files`), Ethan (who takes
  your place on a skipped night) standing in for you (`bench=`). Planted: Nap "ill hold b on inferno, promise" and
  "ill drop u an awp", Leek "lets rush b on inferno", Celery "stop rushing" (agreed, aggression 35→20 in
  people_fixed.ini) and nickname, Squishy "ur trash", the rival's taunt answered. Run lm1 (`~/lockermem/res/lm1`):
  - `"[bH]Leek" say_team "rush b like we said"`, `"[bH]Nap" say_team "Ethan007 on b like u said right"`, then after
    two rounds away from B `"[bH]Nap" say_team "Ethan007 u said ud hold b"`
  - judged every CT round: `[locker] moment 1 hold b: at "b" -> held (2 of 5)` ... final 3 of 9
  - gm_locker_show's model lines: `[memory] [bH]Nap about [bH]Ethan007: remembers: Ethan007 promised in irc to hold b
    on inferno (held it 1 of 3 rounds so far); Ethan007 promised in irc to drop you an awp`
  - career_talk_result.txt `1 held=3 of=9 dropped=0 said=2`, score 10-8
  - brought back through the app (`lockermem_bench_result`: finish_night with the night's result, Ethan's line as
    yours): hold b **broken** {held 3, of 9}, AWP **broken** (never dropped: bots don't), plan rush b **worked**
    (10-8), Celery's ask **listened** (od 3 in 18 rounds); #clan got `lockermem.irc.broken.hold {held:3, of:9}`,
    `broken.drop`, `worked.plan`, `listened.ask`; the next Locker room prompt reads "you promised in irc to hold b on
    inferno (broke it)", "you asked him in irc to stop rushing (he said ok)".
  - Run lm3 (after the {item} fix): `"[bH]Nap" say_team "Ethan007 on b like u said right"`, `"Ethan007 awp pls. u
    promised in irc"`, `"[bH]Celery" ... "ok Ethan007, ill slow down :)"`, then `"Ethan007 thought u had b??"`.
  - Run lm3, 35 rounds with overtime: `1 held=10 of=18 ... said=2`, `2 ... said=1`, `4 ... said=1`.
- **AI prompts**: what the model gets is gm_locker_show's `[memory] ... remembers:` text above, from the same function
  (`locker_memory`) both prompt builders call (unit tests cover the app side: talk::request_for's memory, reply.rs
  memory cap 3). A captured socket request wasn't possible on the bench: the bench copy had sockets/regex off (run
  lm1, fixed in my copy's modules.ini), and gm_botchat_ask with a bot as the asker answers with written lines in test
  mode 1 and 2 (lm2, lm4: "ask admin", "at ct spawn"; the AI is never asked for a bot asker). Needs a person: a
  real Career night with AI Conversation on (NEEDS-A-PERSON.md item suggested: say "nap did i hold b?" in game).

## Merge notes
- Touches shared files: career/mod.rs (finish_night, bring_in, routes, api_say), night.rs (people_ini_for,
  write_night), story.rs (one line in answer), talk.rs, coop/mod.rs (friend say, friend view, forget), coop/link.rs
  (FRIEND_PATHS), coop/friend.rs (MAY), smartchat/mod.rs + reply.rs (memory cap 2→3), tools/health.rs (two file
  lists), mcp/routes.rs + tests.rs, gm_botchat.sma (5 small hooks + include at the end). All additive.
- New plugin file and ini ship by glob (no list to update). Other languages fall back to English for
  botchat-locker.ini and the new career.json/coop.json keys (translations are a later pass).
- `fill_memory` now prefers a Locker room nickname, so Career nights' {nickname} lines can use it.
- Bench needs AMXX sockets + regex for AI Conversation (the app enables them with AI on; my bench copy's
  modules.ini had them commented out, which is why run lm1's asks got written lines).

## Leftovers / ideas
- The model extraction runs only on Light/Full trained models via raw /completion; it's validated hard, so a model
  that can't follow the few-shot just adds nothing. Not tried against a real model file (none on the bench).
- A plan agreed in the Locker room is reminded and judged by the score; it doesn't pick the caller's plan yet.
- Cleanup when done: PC `S:\ls-agents\lockermem` (repo, ~10 GB target, shots), bench `~/lockermem` (server copy
  428 MB, results).
