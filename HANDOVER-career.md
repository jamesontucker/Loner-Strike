# Career handover (2026-12-09, afternoon)

Branch **career-120** in `~/loner-strike-career`. Local commits only, never pushed, no co-author lines.
HEAD: `098375fab` (coach v2). Work this session: `b87b2ec06..HEAD` (37 commits).
Plan: `~/loner-strike-bench/season-mockup/CAREER-PLAN.md`. Decisions: memory `loner-2-0-ideas.md`.
Notes for the code: `docs/notes/Career.md` (Consequences and Real time written up; items 3-12 not yet).

## The remaining-items list and where each stands
All items are in `app/src-tauri/src/career/` (Rust), `app/ui/src/views/career/` (page),
`app/ui/src/locales/en/career.json` (texts, US English), `app/ui/tests/career.spec.ts` (Playwright).
Fixtures come from the ignored Rust test `career_ui_fixtures` and are committed in `app/ui/tests/fixtures/career/`
(regenerated on the PC, copied back: last copy at `93e4303d6`; newer ones, from finale on, still to copy back).

| # | Item | Module | State |
|---|---|---|---|
| 1 | Consequences (Relaxed/Standard/Hardcore: replay, go-on-only, forfeit on 2nd stop, transfer files, warnings, deaths, memorial, Graveyard, go on as Standard; players leave in the off-season) | consequences.rs, people::leave, tryouts::reopen | done, green |
| 2 | Real time pace (nights at times, opens 15 min early, no-show forfeit, bots at the time, scrim falls through, reschedule, vacation, reminders + Discord webhook kept outside career.json, own pace for good) | pace.rs | done, green |
| 3 | Kicking + revenge (told or by topic, mates react, gone or joins your rival fired up, his clan's CT book stacks your T site, fading; taunts) | kick.rs, playbook::with_counter | done, green |
| 4 | Taking over a clan (league clans by strength + goal, Basement Heroes takes its place, goal judged each season) | takeover.rs, ladder (open + rival fixes) | done, green |
| 5 | Men/Women slider (genders by share for everyone generated, written people keep theirs, _f texts, AI persona, player files) | people.rs (assign_genders), world::WRITTEN | done, green |
| 6 | League runner gaps (stopped league match goes on from its last good round, 3 failures: whole match once, then admins' note; Pause/Resume) | season.rs, mod.rs (keep_fixture_rounds, api_league) | done, green |
| 7 | Rival skill curve (Gentle/Normal/Steep: start shift, ladder levels + years, weekly growth) | curve.rs | done, green |
| 8 | Your role (Player-captain/Manager-coach, starting position, who calls; caller tells your spot, rotations; suggest vs overrule; record + reactions) | role.rs + brain + gm_scrim/gm_tactics | done, green; bench saw `finish ... caller="Celery"` |
| 9 | Practice ("knows it" per player/plan, dry runs, practice matches vs a style, leaks, per-plan record) | knows.rs + brain + gm_scrim | done, green; bench dry run: 0 kills, plans walked, meetings timed out at knows 20 |
| 10 | Era years | era.rs | **done, green** (ee721bf7e: 97 cargo, 92 Playwright); finale hides Start next season (server refuses it) |
| 11 | Overlay + phone calls | overlay.rs, App.tsx OVERLAY, gm_extras, CareerCalls, `/api/career/:id/call` | **done, green** (overlay 9 + mcp::routes 2 via ct2.cmd) |
| 12 | Coach v2 (why did we lose round N) | coach::why, `/api/career/:id/why`, WhyRound | **done, green**; screenshot checked; translations last |

## Tested vs needs a real game (a person in it)
- Unit tests (cargo, `cargo test career` on the PC: 96 at the last green run) and Playwright (90 tests) cover the rules and the page.
- Bench nights on testbench_ubuntu (real hidden servers, real brain): caller finishes (calls1), dry run + knows file + plan names kept (prac1).
- **Needs a person in the game**: the caller telling you your spot and the rotation in team chat; the "went" judgment;
  suggest/overrule in chat and from the phone/overlay call box; the forfeit on a 2nd stop; Relaxed replay; Real time's
  bots-at-the-time and reminders (desktop notification, Discord); the overlay window over the game on each platform
  (Windows borderless, Mac over CrossOver, Linux X11/KDE) and `/overlay` from inside the game.

## Brain (ReGameDLL fork, branch career-plans, `~/regamedll-career`)
| commit | what | Windows (PC `F:\ls-career-brain\mp-<name>.dll`) | Linux (Ubuntu `~/career-brain/rgd/build`) |
|---|---|---|---|
| 07008c42 | bot_ls_plans_file | mp-plans1.dll | built earlier |
| 22859369 | bot_ls_caller, bot_ls_you_kind, ls_you_*, ls_call_*, "you" in LS_PLANROUND | mp-calls1.dll | built |
| b145cad7 | bot_ls_knows + knows effects, ls_plan_rec_* | mp-practice1.dll | built |
| 705b28a3 | bot_ls_dryrun (no bot sees an enemy) | in mp-tac1.dll | built |
| fbc114fc..1cefa0e9 | the Tactics agent's proven CT fixes, cherry-picked (805f766e, 6cd3b8ba, 08490942, 7a1c50fa, 45c43c05; stack commits left out) | mp-tac1.dll (building at handover) | ~/career-brain/rebuild.sh (queued at handover) |
Windows build: `F:\ls-career-brain\rgb.cmd <name>` via `F:\ls-career\bg.ps1` (bundle `rgc.bundle` of career-plans first).
Linux: copy changed .cpp files into `~/career-brain/rgd/regamedll/dlls/bot/`, run `~/career-brain/bld.sh` (writes build/make.rc).
The Tactics agent's CT-hold fixes on ls-120plans are still to cherry-pick into career-plans when they say "proven".

## Plugins changed (compiled on the PC: `F:\ls-career\bp.ps1 name,name` -> `F:\ls-career\out\`)
gm_scrim (caller/youpos/trust/knows keys, spot + rotation chat, "you" and "rec" in the round log, calls counts, dry run
freeze + bot_ls_dryrun, round plan kept when dropped), gm_tactics (suggest/overrule, gm_career_trust/gm_career_calls),
gamemodes (clears bot_ls_caller/you_kind/knows/dryrun off Career nights), gm_extras (`/overlay`, `ls_overlay`).

## Mac test build
Rebuild to `ee721bf7e` started 14:11 Dec 9 with `rebuild2.sh <commit>` (waits for hl.exe/OsxFL/heavy-lock, git archive into src, guard.sh, then installs build/career/plugins/*.amxx + brain/mp-tac1.dll into the Mac game's cstrike, old files kept in build/career/game-before-*); log `rebuild2.log` ends with REBUILT. guard.sh now also stops for OsxFL/hl.exe. Rebuild only when asked, under
`~/loner-strike-sim/macslots/RULES.md` part 3 (heavy-lock, guard.sh, never while hl.exe runs in CrossOver).

## Throwaway CZ server
`F:\ls-career\czsrv` (CZ Career night test, ReHLDS 8 files). Still there: delete when CZ work is done.

## Tools and scripts
- PC (`ssh jameson_pc`, `F:\ls-career`): repo synced by git bundle (`3238c4c6..career-120`) into `F:\ls-career\repo`;
  `all.cmd` (career cargo tests, fixtures, tsc, Playwright -> all.log; screenshots in `F:\ls-career\shots`),
  `ct.cmd <filter>`, `ct2.cmd`, `pw1.cmd` (one Playwright test), `bp.ps1`, `bg.ps1` (below-normal background), `mem.ps1` (commit GB).
- Ubuntu (`ssh testbench_ubuntu`, `~/career`): `cn.py <night dir> <match id> <label>` (SPREAD env), bench nights in
  `bench/`, results in `res/`; `calls1.sh`, `prac1.sh` (swap cs.so + plugins, run, put back).
- Screenshots checked this session: `~/loner-strike-bench/season-mockup/{fate,clock,kick,role,practice,era,overlay}-shots/`.

## Rules followed
PC: check hl.exe before starting, stop if the user plays; below-normal priority; at most two servers; never WSL; never
touch the user's game/app/settings; install nothing; commit charge under ~64-67 GB to start (other agents also build
there). Ubuntu: one server of mine at a time, clean up. Mac: no cargo/npm builds (one accidental `cargo check` this
session failed in a second, nothing built). Never print keys/rcon passwords/config lines; local commits only; never
push; no Co-Authored-By; US English in English files; busy feedback (spinner + label) on slow actions; screenshots
checked before calling UI done; no bare `git stash`/`pop` (WIP commits instead; the "accidental pop" stash is left as asked).

## Next steps (updated by the second agent, Dec 9 ~14:15)
Done: items 10-12 green at ee721bf7e (97 cargo, 92 Playwright, overlay 9, mcp::routes 2); screenshots era/overlay/calls/why
checked and fixed (7607517a9); fixtures copied back (ee721bf7e, incl. finale/hall/calling); docs/notes/Career.md has items
3-12 (4410a268c); Windows brain: mp-dryrun1.dll (705b28a3) and mp-tac1.dll (1cefa0e9, includes dry run + Tactics fixes).
PC scripts added: `pwall.cmd` (tsc + Playwright only), `rd.ps1 <log> [pattern]` (grep a log).
1. Mac test build REBUILT at ee721bf7e (14:22 Dec 9), Career plugins + mp-tac1.dll in the Mac game (before: build/career/game-before-20261209-1422).
2. Translations last (when copy is stable).

## Career UI to the v5 mockups (started Dec 9 evening)
User decision: Career must match `season-mockup/v5/*.png` exactly; keep a list of deliberate differences with reasons.
- Shell committed at `67230f907`: Careers start page (localStorage ls.career.inside), top bar (switcher, 7 tabs Week/Team/
  League/Practice/Scouting/Locker room/Clan, season line, Clan fund chip -> Fund sheet, Overlay, Settings), one file per
  tab (Week.tsx, Team.tsx, LeagueTab.tsx, PracticeTab.tsx, Scouting.tsx, LockerTab.tsx, ClanTab.tsx, SettingsTab.tsx,
  OverlayTab.tsx, Careers.tsx), old sections in parts.tsx, crests in art.tsx/crestArt.ts (ported from the mockup's logo()),
  models.tsx API stub (Portrait, modelOf).
- Six screen agents, each on its own branch + worktree `~/loner-strike-career-<name>` (career-ui-week, -team, -clan,
  -league, -rooms, -overlay), brief `~/loner-strike-sim/careerui/BRIEF.md`; PC worktrees `F:\ls-career\wt-<name>`,
  `pwa.ps1 <name> [grep] [project]` (2 slots, below normal), `sync.sh <worktree> <name>`, shots in `F:\ls-career\shots-<name>`.
  Merge each branch into career-120 when it reports.
- PC tools dev server on 127.0.0.1:8037 (`F:\ls-career\models.cmd`, read-only model routes over the user's HL folder):
  tests route /api/tools/assets/model* there when LS_MODEL_API is set. Stop it when the UI work is done.
- Interfaces agreed: Skin Studio agent (skins-120) gives `tools/playerskins.rs` write_clan_model(); Career stores crest
  PNGs at `<save dir>/crests/<clan id>.png` (512, transparent), night.rs calls it per clan when logoOnPlayers is on,
  gm_scrim precaches + cs_set_user_model. Career-more agent (career-more-120) puts its UI in `views/career/more/` and
  sends mount points; locale keys under "more". Bot spray pool is on community-120 (not merged).
