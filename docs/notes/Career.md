# Career: run a CS clan (2.0.0)

You run a clan around 2004; its nights are real CS matches with named bots, played in the game.
Design: ~/loner-strike-bench/season-mockup/CAREER-PLAN.md (the plan) and the v5 mockup. This file is
what's built. Slice 1 ("One scrim and one night vs Night Shift"): a pre-made clan (Basement Heroes),
a 12-round scrim against Sauna Rush, a match night against Night Shift, the real result back, the
Locker room reacting, people remembering.

## The app (app/src-tauri/src/career)
- `save.rs`: one folder per career, `<app>/careers/<id>/`: `career.json` (the state, `version`, a
  `sum` checksum over the rest), `career.json.1-3` (the last three good copies; a damaged file falls
  back to the newest good one), `journal.jsonl` (what happened, appended). Unknown fields are kept;
  a newer version is never written over. Text is keys and values (the panel's `career` namespace).
- `world.rs`: the pre-made clans and the two nights. Stats are 0-100: aim, reflexes, nerve,
  teamwork, aggression (utility is kept but has no lever yet, so the page doesn't show it).
- `night.rs`: the files a night is played from (below) and the result read back.
- `story.rs`: the Locker room. After a night: the score in the channel, your night as the clan saw
  it, clutches (and who remembers them), then events picked from the real numbers: `scrimStar`,
  `scrimWorst`, `move` (the asker can sit out: the bench plays), `poach` (jerseys cost $20),
  `afterWin` / `afterLoss` (the one with the most opening deaths gets blamed), `rivalTaunt`. A choice
  changes how the asker feels about you (-5..5), morale, the fund, the lineup, and adds memories
  (merged when repeated, the strongest twelve kept). The next night waits until all are answered.
- `mod.rs`: the API (`/api/career`, `/new`, `/:id`, `/:id/answer`, `/:id/play`, `/:id/delete`).
  Getting a career brings in a night's result once the game wrote it. Play starts the game the way
  Play does (`app_api::launch`) in Match mode on the night's map, with `BotProfile_Career.db` and
  `+localinfo ls_career <match id>` (`<career>-<night>-<start number>`: a result from an earlier
  try never counts for a new one).

## The files a night is played from
In the game folder: `BotProfile_Career.db` (each player tonight as `Career <name>`: Skill = 0.75 aim + 0.25 reflexes,
Aggression, Teamwork, guns, voice). In `addons/amxmodx/data/gamemodes`:
- `career_match.ini` (gm_scrim): `id kind maxrounds playall knife overtime side0 human team0 team1 bots0 bots1`
- `people_fixed.ini` (gm_people `[people]`): archetype, traits, temper from nerve (72+ chill, 55 and
  below tilty), playstyle from the position, and `aim= reflexes= aggression= teamwork=`.

Every plugin reads them only when `localinfo ls_career` is set and matches, so files left behind by a
crash change nothing in a normal game:
- gamemodes: keeps `BotProfile_Career.db` loaded (its first-map check would otherwise load the bot
  style's file and reload the map, and the named players couldn't be added).
- gm_scrim: adds both clans by name to their sides (no quota bots, renames, churn or balance), keeps
  the person on their clan's side, starts once everyone's in (`/ready`, or by itself after 90 s),
  plays the night's rules (a scrim plays all its rounds), writes `career_live.json` every round and
  `career_result.json` at the end (per player k d hs dmg ok od clutch k3 k4 k5 plant defuse tk rounds;
  per round who won, on which side, how, and any clutch).
- gm_people: the `[people]` entries; `people_get(id, "aim"/"reflexes")` for gm_humanbots, and the
  aggression and teamwork the brain is told (`send_persona`).
- gm_humanbots: a Career player sits in the bot style's skill range by aim (not by its name), and its
  reaction times scale with reflexes (50 as the style has them, 100 a third quicker).

## The page (app/ui/src/views/career)
`Career.tsx`: first time (start a career), then This week (the nights, Play, tonight's five with
their numbers, their five), Locker room (an IRC client: channels, private messages, answers, who
someone is and what they remember), Last result (score, player of the match, round by round,
scoreboards, what it changed). Career is first in the sidebar; Play has "Continue your career".

## Testing
- Rust: `cargo test career` (save, night files and result, story, the new career).
- Page: `npx playwright test -c tests/bots.config.ts career.spec.ts`; its fixtures come from real
  bench results: `LS_CAREER_RESULTS=<dir with scrim1.json, match1.json> cargo test career_ui_fixtures -- --ignored`.
- A night on a hidden server: `LS_CAREER_OUT=<dir> cargo test career_bench_files -- --ignored` writes
  the files; start Match mode with `+localinfo ls_career c-bench-<night>-1` and them in place. With
  no person there it's 4 of yours against their 5.
