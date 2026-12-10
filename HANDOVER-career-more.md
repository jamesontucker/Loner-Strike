# Career more: handover (2026-12-09, evening)

Branch **career-more-120** in worktree `~/loner-strike-career-more`, cut from career-120 at `b52600f05`.
Local commits only, never push, no Co-Authored-By, never a bare `git stash`. HEAD: `e4fe853c1` (WIP).
Task brief: CAREER-PLAN.md "Additions approved 2026-12-09" (items 1-12), the user's design rules, the
structure (Core vs Living world), all in `~/loner-strike-bench/season-mockup/CAREER-PLAN.md` (end of file).
Base handover (PC/Ubuntu scripts, rules): `~/loner-strike-career/HANDOVER-career.md`.

## The user's rules (must hold)
- **Own pace: rest nights are never a wait.** Passed with one click, or automatically when a later night starts. Only Real time runs on the clock.
- Flavor over chores. At most **one decision a week**, usually none, with a sensible default. Questions must **never block** a night: unanswered ones of ours take their default when the next night starts (still to wire, see below).
- Bad luck is rare, said ahead where possible, short, never stacked: a **3-week cooldown** after any bad event (events.rs `bad_ok`/`bad`).
- A false cheating claim helps you. Burnout is a gentle nudge. Your star can only be poached after warnings, and only if he's unhappy.
- **Core** (always on) vs the **Living world** preset: Focused / Standard (default: site, hltv, cups, burnout) / Full, plus per-feature switches. Relaxed halves the frequencies. Events frequency is Few / Normal / Lots.
- Looks are cosmetic only, never stats, never bought with real money. Invented names only. US English, English locale only (keys under a top-level `"more"` key at the END of `locales/en/career.json`).
- MCP routes that spend, delete or act: `Policy::Ask` (in `mcp/routes.rs`: add to ROUTES, the args list near line 697, the policy fn near line 1356, and the list near line 1543).
- UI is **on hold until the user OKs the v6 mockups** (the user gave feedback once; it's applied).

## Written (in the WIP commit, NOT compiled; there's no cargo on the Mac. Build and test on the PC)
All in `app/src-tauri/src/career/`, each with unit tests:
| module | item | notes |
|---|---|---|
| events.rs | rules | freq/kinds, `happens`, one question a week (`may_ask`/`asked`), bad-luck cooldown, `abs_week`, Living world `preset`/`feature`/`set_world`; `on(kind)` also needs its feature on |
| rest.rs | 7 | tiredness (player extra "tired"), `dip`, rest nights (kind "rest", `night_for(week)`), `pass_before` (own pace only), `rest_now`, `passes_now` (Real time), `rest_instead` |
| gear.rs | 6 | shop items crt/mouse/headset/spares, `buy`, `softens`, `maybe_break` (spares fix it quietly), `answered`/`default_answer`, laptop dip |
| life.rs | 5 | `maybe` (a week ahead, 1-2 weeks), `away(c,p,kind)`, `answered` (1 = play the matches anyway) |
| rivalry.rs | 12 | heat per clan, `active` (max 3), `label` derby/grudge, `fired_up` (used in night::write_files), `after_night` (h2h, moments, milestones -> looks), `after_week` (cooling, friendly), `banter`, `seed_rival` |
| rep.rs | 4 | reputation, `viewers` (with breakdown), `after_night` (returns true when a local sponsor offer is due), `sponsor_answered`, `local_pay` (hooked into money::week) |
| looks.rs | 1 | unlock list, `earn`/`lose`, `jersey_patch(c)` (the Career UI agent gates the per-night patch with it), `buy` jerseys/serverPack, `sync_sponsor`, engrave/clutch/MVP in `after_night`, `rival` |
| site.rs | 2 | posts/shouts/forum/news (capped lists), `delete`, `set_custom` (validated customizer; **change `midi` to the MP3 player**: a file name in the career folder plus an on flag, never autoplay), `rival_site`, `visits` |
| accuse.rs | 3 | `maybe` after a big win, `answered`/`default_answer` (send the demo if recorded), `after_week` verdict, `claim_them` (backfires), `open_against` |
| budget.rs | 11 | first cut: `cap` (Open 260 -> 340), `custom_world`, `suspicious` |
Edits to existing files: `night::lineup` (players away sit out, the bench fills in, otherwise you play a man short),
`night::write_files` (rivalry fired up), `people::tonight_stats` (tired + laptop dips), `money::ledger` (new helper)
and `money::week` (local sponsor pay), mod.rs (`pub mod` lines only).
Expect compile fixes on the first PC build (borrow details in site::push, rest tests use `crate::career::rest`, etc.).

## Still to do (in order)
1. **Compile and test on the PC** (`F:\ls-career`: bundle career-more-120, `ct.cmd career`). Fix the errors. Existing tests may break once rest nights are added to `season::add_my_nights` (night counts).
2. **more.rs orchestrator + wiring** (keep mod.rs edits small):
   - `finish_night` -> `more::after_night(c, n, o)`: rest/gear/looks/site/rep/rivalry/accuse, the life/gear-break checks the night before a match, and match-week calls (`gear::after_week`, `rivalry::after_week(met)`, `accuse::after_week`, `looks::sync_sponsor`). Respect `events::feature` (Living world) for every extra.
   - `ready_to_start` and `decline` -> `rest::pass_before(c, night)` first, plus default-answering our unanswered events (so they never block).
   - `season::add_my_nights`: push `rest::night_for(w)` before each week's scrim from week 2 (only when the "burnout" feature is on).
   - `pace::due`: a `"rest"` arm -> `if rest::passes_now(..) { rest::pass(..); continue } else return None`.
   - story.rs: add choices and lines for our events (pcBroke, lifeAway, claimDemo, sponsorOffer, poachOffer, pickupFind) and a hook in `story::answer` -> `more::answered(c, &e, choice)`. Make `story::ask` pub(crate). Route asks through `events::may_ask` + `asked`. Remove the old "cheat" pick from `story::deck` (replaced by accuse.rs).
   - `view()` -> `"more": more::view(c)` (events, world, rest, gear, life, rivalry, rep, looks, site, accuse, cups, transfers, pickup, budget).
   - One route `POST /api/career/:id/more {do, ...}`: rest, restInstead, buy (gear/looks), events, world, site (custom), siteDelete, claimThem, cupJoin, poach, ask-quietly, pickupInvite. Policy::Ask for spend/delete/act (buy, siteDelete, cupJoin, poach, claimThem).
3. **cups.rs** (item 8): offered every ~3 weeks; one-day 8-clan bracket; your rounds are nights of kind "cup" (play/watch/skip via the runner; check `night::match_ini` kind handling and `finish_night` (treat like lan: story+people as a match, then `cups::after_my_night`)); other games use the quick model (quick.rs); prize + rep + trophy (`looks::earn`); `cupWins` for budget.rs. Real time: rounds at 2, 5 and 8 pm. Needs a **bench night on Ubuntu** (cup using the runner).
4. **transfers.rs** (item 9): poach offers for your star only after a warning week and only if unhappy (morale/feel low); loyalty = feel + morale + memory weights + tenure vs pull (division gap) and money; choices: stay talk / fund pays (-$20) / let go (+fee, he joins them, `rivalry::add` +15). Your approach to theirs: ask quietly (free) / approach ($10); found out -> they turn down scrims 2 weeks. Roster lock after week 6. News lines.
5. **pickup.rs** (item 10): weekly simulated PUGs for some of your players (tiredness +6, a little form); a found talent becomes a tryout candidate (`tryouts`/`rosters::as_candidates`-style); "noticed" feeds transfers. #pickup channel lines.
6. **budget.rs, rest of item 11**: apply `cap` in rosters::player_from for Make a player/imports (scale down like the over-budget rule); potential vs now (player extra "ceiling" is already used by people::ceiling: set it from the chosen numbers and start the player ~20% lower); Custom world at career start (NewReq flag -> extra customWorld; refuse Hardcore; exclude from `era::add_to_hall` and the ratings index); voice: player extra "voice" (voice agent format: pack name like "m0208", [a-z0-9_], max 23); export in .lsplayer (`PlayerFile.voice`); before a Career night call `botvoice::pin(dir, name, id)` (voice-120: `app/src-tauri/src/botvoice.rs`, not merged; cast from `<cstrike>/addons/amxmodx/data/gm_botvoice/voices.ini`, previews in `preview/<name>.ogg`).
7. **Looks visuals** (item 1): Skin Studio API on skins-120 at `35d9c65b6` (`tools/playerskins.rs`: `make_skin(g, target, name, &[StickerSpec], earned)`, `apply_skin`, `delete_skin`; `weaponskins::send_to_server` covers server_pack; text stickers: `textSticker({text, font: "cs"|"stencil"|"tech"|"block", color: "#rrggbb", outline?})` -> `Promise<{png (data URL), width, height}>` in `app/ui/src/views/tools/skins/stickers.ts`, on skins-120 since UI commit `697bb1fdd` (branch at `cfded4bf3`); decode the base64 after the comma and pass the bytes as `StickerSpec.png`. Skins with `earned` show an "Earned" tag in Skin Studio, with the label on hover). The Career UI agent owns the per-night jersey patch (`write_clan_model`), gated by `looks::jersey_patch`. **Open question to the user** (the coordinator is asking): does "logo on your players" need bought jerseys?
8. **UI after the user's OK**: components in `app/ui/src/views/career/more/<Name>.tsx` + `more.css` + `more/types.ts`; send the Career UI agent (abaf81fdb69823373) a list of {component, tab, props}; they mount them. Rest and cup rows go to their Week strip as night-like rows. Don't edit parts.tsx, career.css or the tab files. Rebase onto career-120 when they report done.
9. Tests: cargo career tests (PC), fixtures (`career_ui_fixtures`), tsc, Playwright, screenshots checked. Bench nights on Ubuntu for burnout/gear dips on bots and cups.
10. Fill the `more.*` locale keys used in the Rust code (grep `"more.`).

## Mockups (v6)
`~/loner-strike-bench/season-mockup/v6/loner-career-additions.html` + PNGs (01-18, 02b, phone variants). Sources in `v6/src`
(`body.html`, `sites.html`, `more.css`, `build.py`, which also renames classes that collide with v5 CSS). Screenshot script:
`/private/tmp/claude-501/-Users-jameson/a1c85d27-df33-445d-9b50-85a20aff9c24/scratchpad/shots.cjs` (uses the Playwright in
`~/loner-strike-community/app/ui/node_modules`; `node shots.cjs [ids]`). User feedback round 1 is applied (corners, MP3 player,
cabinet, Living world presets, functional site pages).

## Agents
- Career UI agent `abaf81fdb69823373` (career-120): owns the tabs and the per-night clan patch; waits for the mount list.
- Skin Studio agent `af6df94916cae4352` (skins-120): API above, textSticker landed.
- Voice agent `a4aeeaea09116bcbd` (voice-120): voice id format and `botvoice.rs` above.

## Needs a person in the game (later)
Rest/tiredness and laptop dips felt in play; derby nights fired up; a cup day end to end; the site and its MP3 player inside the app.
