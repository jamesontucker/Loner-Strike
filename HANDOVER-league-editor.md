# Handover: Career league and roster editor (career-league-120)

Branch `career-league-120` off test-120 e7df79e26, worktree `~/loner-strike-league120`. Local commits only.
Approved by the user 2026-12-10 ("yeah sure, let people create their own").

## What players can make
In a **Custom world** career only (so it stays out of the Hall of Fame and ratings, never Hardcore):
- **Leagues**: a name, 1-4 tiers (named freely, bottom tier first in the file, shown top first), 2-40 clans
  per tier (you make one more), season length normal (8 league weeks at most) or short (6).
- **Clans**: name, tag, region, crest (the Clan tab's crest: Surprise me, colors), how it plays (playbook style),
  strength 30-92 ("Set players to it" moves every player's skills to it, keeping their shape), its tier.
- **Players** (0-12 per clan; fewer than five are made up to five at the clan's strength): nickname, real name,
  role, gun, age, country, man/woman (or the slider), gm_people kind (archetype) and personality traits (talk,
  humor, warmth, ego, plays like), six skills (no points cap in a Custom world, 20-95 each).
- **Map pool**: picked from the de_/cs_ maps on this computer (no-nav maps marked), or the era's maps (default).
- **Practice partner**: Sauna Rush by default, or their own clan (scrims, tryouts, practice nights).
- **Start**: build your clan (joins the start tier), bring a .lsroster, or take over any clan of the league.
- **Between seasons** (League tab, "Change the league"): the same editor. Clans and players matched by key keep
  ids, memories and history; a clan taken out of every tier stays in the world (history, people); a player taken
  out leaves the scene; your own clan is edited on the Team/Clan pages (shown locked). Also before the first night.
- **Export** any time (League tab "Export the league", editor "Export"), **Import .lsleague** in the editor.

## File format (.lsleague, JSON)
`{format: "lsleague", version: 1, name, length: "normal"|"short", maps: [...], tiers: [{name, clans: [keys]}],
clans: [{key, name, tag, region, colors[3], logo?, style, strength, players: [.lsplayer fields + real?, key?]}],
sparring?: clan, start: tier index}`. Templates: `/api/career/league-template?kind=dialtone|small` (all invented:
the pre-made Dial Tone world and the ladder's made-up clans, or seven made-up clans).
Checked strictly (`custom::check`): 1.5 MB max; format/version (newer refused with a clear message); every type;
1-4 tiers, 2-40 clans each, 160 clans, 12 players, 16 maps; names through night::safe_name + clan::sanitize rules
(no quotes, separators, markup, control chars, no leading ;/#), 2-24 chars; keys plain [a-z0-9_-]; maps plain
de_/cs_ names, never paths; regions/styles/crests/colors as the app knows them. Clashing player names get a number
(with a note). Refusals say why.

## Code
- `app/src-tauri/src/career/custom.rs` (new): file, check, fill, templates, apply_new, apply_edit, export, options.
- `custom_tests.rs`: tests (see below) + ignored `career_league_fixtures` and `custom_league_night_real`.
- Hooks: ladder.rs (clans_for/league_name_in/next_division tier count; joining roster clans kept in the tier;
  `made_player`/`roll_in` shared; **fix**: generated division handles never repeat or become "anon"), season.rs
  (round-robin capped to the season's weeks, `rr()`, custom pool, playoff maps from the pool, 3-clan final, byes
  played with the neighboring week), length.rs (season_weeks from the season), era.rs (`pool_of`, no era map news
  with a custom pool), maps.rs, past.rs (no generated past), curve.rs (custom clans keep their numbers at start),
  coop (no "start a division up" in a one-tier league), mod.rs (NewReq `league`, routes, view `leagueEdit`, card
  `divisionName`, c.week follows the league week), rosters.rs (`player_from_as`; a Custom world's imported rival
  roster keeps its numbers; PlayerFile `real`/`key`), takeover.rs (`opening` pub(super)), tools/health.rs
  (`test_career_run`, test only).
- Routes: GET /api/career/league-template, POST /api/career/league-check, GET+POST /api/career/:id/league-file.
  MCP: in ROUTES, CHANGES (league-check, league-file), described in the /api/career area.
- UI: `views/career/league/` (LeagueEditor, LeaguePick, CareerLeague, names.ts `divName`, types, css);
  NewCareer (pick under Custom world, editor page, take-over list from the league), LeagueTab (box + editor page),
  tier names via `divName` in header/forum/site/HLTV/make page/practice. English strings `career.json leagueEditor`;
  server.json regenerated (scripts/i18n-rust.py).
- Mockup: `~/loner-strike-bench/season-mockup/league-editor/index.html`.

## Tests (2026-12-10, PC S:\ls-agents\league, build slots, -j 2, below normal)
- `cargo test career::`: **228 passed** (incl. 10 new in career::custom: templates, check/refusals, a
  3-clan league over 3 seasons, a 40-clan league (normal and short), 4 tiers up and down with names and the
  World Finals at the top, taking over a league clan, edits between seasons keeping history + export round
  trip + a pre-made Custom world turned into its own league, every system on odd data (12-player clans,
  ages 13/60, co-op on with a friend's player, Full living world, transfers/cups/events/site/notifications/
  scrapbook/game-feel night files, a roster rival joining a tier, out of the Hall of Fame), options).
- **Import fuzz** (`league_file_fuzz`): 3000 valid files broken at random (types swapped, out-of-range numbers,
  paths, markup, control chars, huge strings, deep values, keys dropped, arrays blown up) plus junk: never a
  panic; every accepted file holds the rules and every 25th becomes a career and plays a week.
- **Full suite**: 1790 passed, 24 failed, 66 ignored. The 24 are all outside the touched code and are this
  Windows box: Python not installed (setup::pyrandom), CRLF checkout breaking text snapshots (studio gen
  snapshots, tools::people, creatures fork files, plugins), Mac CrossOver bottle paths (tools::compile), safety
  hooks. Nothing in career/, mcp/ or the routes failed.
- `mcp_route_coverage` (ignored): passed. `scripts/i18n-rust.py --check` and `us-english-check.py`: clean.
- **Playwright** (Mac, `npx playwright test -c tests/bots.config.ts`, Vite on 5291): new
  `career-league-editor.spec.ts` 6/6 (1440 + 1024; phone shots with no side scroll), all Career specs 364/364.
  Screenshots checked: editor at 1440/1024/phone, League tab editor, New career pick.
- **Real headless night** (`custom_league_night_real`, PC hidden dedicated server on 127.0.0.1, bots only,
  de_dust2, MR6 at 3x, 303 s): a 3-clan user-made league ("Old Days LAN": Lan Rats with typed names and a
  real name, Dial-Up Demons, Old Crew). Your first night was w2 (week 1 is your bye, played with week 2):
  skipped and played on the hidden server, 0-4, the league's names on the board, brought in through
  parse_result + finish_night. Then the league's own Dial-Up Demons v Lan Rats ran as the queue runs real
  matches: 0-4, brought in by real_done. Results: `~/loner-strike-bench/season-mockup/league-editor/real-night/`.
  (Your side had four on the board: the test clan had four signed and no bench to stand in for you.)

## Merge notes
- Three commits on top of e7df79e26 plus this handover/fixture refresh; touches career/{custom,custom_tests,
  ladder,season,length,era,maps,past,curve,rosters,takeover,mod}.rs, career/coop/mod.rs (one PlayerFile literal
  and may_start_up), tools/health.rs (test helper only), mcp/routes.rs, server.json (regenerate with
  scripts/i18n-rust.py on conflict), en/career.json (new `leagueEditor` block only), and Career UI files
  (`divName` replaced `t(ladder.divisions...)` in 8 places).
- `rosters::PlayerFile` gained `real` and `key` (skipped when empty): struct literals elsewhere need
  `..Default::default()` (coop/mod.rs and two tests fixed here).
- Behavior changes outside custom leagues (small): ladder-made clans no longer get duplicate or "anon" handles
  after a few divisions (same names as before when there was no clash); `c.week` after a match is
  `max(week+1, fixture week+1)` (identical for even leagues); season saves now carry `extra.rr`;
  `length::season_weeks` reads it (older saves: the whole round robin, as before).
- A Custom world's rival roster import keeps its numbers now (it was still capped at 340 before, contrary to the
  New career text).
- Not done / for later: the League tab's settings and the World map still assume the ladder's look; a 1-3 tier
  league has no World Finals (fourth tier only). Real people's UX check of the editor is in NEEDS-A-PERSON.
