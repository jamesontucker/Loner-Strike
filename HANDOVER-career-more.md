# Career more: handover (2026-12-09, evening)

Branch **career-more-120** in worktree `~/loner-strike-career-more`, cut from career-120 at `b52600f05`.
Local commits only, never push, no Co-Authored-By, never a bare `git stash`. HEAD: see git log (agent 2's commits on top of e4fe853c1).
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

## Done since the first handover (agent 2, Dec 9 evening)
- WIP compiled clean on the PC (worktree `F:\ls-career\wt-more`, shared target `F:\ls-career\target`; sync with
  `~/loner-strike-sim/careerui/sync.sh ~/loner-strike-career-more more`; build+test with
  `F:\ls-career\bg.ps1 "F:\ls-career\more-ct.cmd career::"` -> `F:\ls-career\more-ct.log` (more-ct.ps1 builds with
  --no-run, then runs the test exe directly so it doesn't queue twice on the shared cargo lock). wt-more needed
  `app/ui/dist/index.html` (placeholder) and the untracked `resources/linux/ls-voice|ls-intent` copied from repo.
- `more.rs`: before_start (our questions take defaults, rest nights pass: own pace), after_night (tiredness, gear,
  potential growth, crowds, rivalry, looks, site, cups; match week: restless bench, gear/rivalry/accuse/looks/cups/
  pickup weekly, one question a week), answered (story::answer hook), act (route), view ("more" in the career view).
- mod.rs hooks: finish_night wraps finish_night_core + more::after_night; cup nights finish like LAN games;
  ready_to_start + decline call more::before_start; rest nights can't be played (error, pass them); route
  `POST /api/career/:id/more {do,...}` (24 MB body limit) and `GET /api/career/:id/site-file/:name`; NewReq
  `custom_world` (refuses Hardcore) + `world` preset; roster start fitted with budget::bring_in.
- season::add_my_nights adds rest nights `r<week>` (burnout feature on); pace::due passes rest nights on the clock;
  scheduled_kind includes "cup"; night::server_title cup name.
- story.rs: our ids + choices, ekey() (texts under more.events.<id>, memories more.memories.<id>), ask pub(crate),
  old "cheat" pick removed (accuse.rs replaces it).
- cups.rs, transfers.rs, pickup.rs written with tests. Roster max 8 (tryouts::MAX 7 besides you, Custom 11, full()/full_msg()).
- looks.rs: personal awards leave with the player (mine/former/rival.personal), jerseys rule flag
  (looksRules.jerseysFree, default free only in Custom world: DECIDED by the user 2026-12-09), skin_plan/set_skin for Skin
  Studio (one skin per stock model for clan patches; adapter to make_skin after skins-120 merges, no cherry-pick).
- site.rs: MIDI replaced by music {file,title,on,autoplay,volume}; save_file/remove_file/file_path (sniffed bytes,
  fixed names); app-wide mute (`<careers root>/site-music-muted`); view.music.autoplay only with file+option+not muted.
  The UI must: never play during a night or while the game runs, start low with a fade-in, stop on leaving the site.
- budget.rs: fit, bring_in (potential, start 80%), grow, valid_voice, view; .lsplayer `voice` field (export/import).
  Hall of Fame skips custom careers (no ratings index exists in the code yet).
- accuse: "not proven" is now +1 rep (a false claim helps you).
- en locale: `more` at the end of career.json; Msg keys added to server.json (`more.*`, new `career.*`).
- MCP: `/api/career/:id/more` policy (Ask: buy, siteDelete, siteFile, siteFileRemove, cupJoin, poach, claimThem;
  Change: rest, restInstead, events, world, site, siteMute, cupSkip, pickupInvite) + test in mcp/tests.rs.
- CAREER-PLAN.md: "More decisions" block (roster 8, personal awards, site music). Mockup v6 sources updated
  (autoplay option, mute switch, Former members shelf, roster 7/8 tag, Custom world line); PNGs 01/03/13/16/18 re-shot.

## Still to do
1. DONE: green at the commit after de9d5e3e9: career:: 122 passed, mcp:: 60 passed (fixed two old mcp SHOWN gaps:
   pace `url` -> NOT_SHOWN, finale `what` -> SHOWN). sync.sh now sets COPYFILE_DISABLE=1 (macOS `._*.rs` files broke an mcp test).
2. Voice: `botvoice::pin(dir, name, id)` before a Career night once voice-120 merges; voice preview list in the UI.
3. Skin Studio adapter after skins-120 merges into test-120 (make_skin per skin_plan entry with no skin; delete gone).
4. Bench nights on Ubuntu: a cup day with the runner; burnout/laptop dips on bots.
5. UI (only after the coordinator says the user approved v6): components in views/career/more/, mount list to the
   Career UI agent. Includes: rest rows + Rest button, cup card (join/skip), MP3 player block (Range-served
   site-file), customizer music options, Career settings "Mute all site music" (do "siteMute"), Living world settings,
   transfers/pickup cards, trophy cabinet with Former members shelf, potential vs now on Make a player, Custom world
   toggle on the new-career form (`custom_world`), the UI CHOICES map for our 6 event ids (more.events.<id> keys).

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

## Share cards (share-120, agent acdd7ba0c99f8c321)
Component and templates are on share-120 (`4f1d11cc5`, `5792c80ea`, worktree `~/loner-strike-share`). The UI agent has the note on which screen gets which card.
When exposing data for cards, keep the field names from `app/ui/src/share/cards.ts` (CardData). Real examples are in `app/src-tauri/src/share/samples.json`:
- rivalry: head_to_head, result
- trophy_cabinet: trophies[{name, year, kind}]
- forum: posts[{author, rank, time, text}]
- news: headlines[{time, tag, title}]
- verdict: cleared | banned | pending (map accuse.rs: cleared -> cleared, guilty -> banned, open/notProven -> pending)
- transfer: kind poached | signed | left
- cup_bracket: rounds[[{a, b, sa, sb}]], champion
- irc: lines[{time, nick, text, kind}]
- also roster, looks, story, season, promotion, lan_trophy, hall_of_fame
Clans go in as {name, tag, colors[3 #rrggbb]}, with an optional images.crest (base64 PNG).
Privacy (share/privacy.rs) drops fields named ip, steamid, email, password, token, webhook, account, port (and similar) at any depth. Don't use those names for game data. Keep the clan site's server block out of cards: text that looks like an IP is hidden anyway.
Nothing posts automatically. Discord posting goes through the user's own webhook and asks first; for MCP it's Policy::Ask.

## Decision 2026-12-09 (user): site music lo-fi effect
Live Web Audio effect (low-pass ~11-16 kHz, light sample-rate crush, optional mono) on the user's MP3; no file conversion. Toggle "Lo-fi (2004 web radio)" in the site customizer, ON by default. Build with the site UI.

## UI build (2026-12-09 night, v6 approved)
- Merged career-120 at 486c051db into career-more-120 (ec2829de6); cargo career:: 140 passed after the merge.
- Scaffolding d69ad602a + 38a69790b: `views/career/more/` (pages.ts `m-*` pages with parent tabs, MorePage, Links strip per
  tab gated by Living world features, api.ts useMoreAct, types*.ts, flags.ts share/voicePreview/skinStudio = false),
  `tests/more-fakes.ts`, `tests/career-more.spec.ts`, fixtures `more-{full,fresh,focused,custom}.json` from the ignored
  test `career_more_fixtures` (more.rs; PC: `F:\ls-career\more-fx.cmd` via bg.ps1, then scp back). site.rs music `lofi` (default on).
- Three page agents in worktrees `~/loner-strike-career-more-{site,league,people}` on branches `career-more-ui-{site,league,people}`
  (PC names more-site/more-league/more-people). Brief: ~/loner-strike-sim/careerui/BRIEF-more.md. Merge each
  into career-more-120 when done, then full tsc + Playwright + cargo career, screenshots vs v6 PNGs.
- UX audit agent (career-120) suggestions for v6, kept to the approved mockup except the rest CTA naming the next real night:
  presets with switches collapsed, Drama folded into the site switch, no "You" bar in tiredness. Listed for the user.

### UI state (2026-12-09, ~20:30)
- Merged into career-more-120: career-more-ui-site, -league, -people; career-120 at a14632fd6 (UX audit 2 + crest security).
- Fixes after merging: Locker room answers our six questions (types.ts CHOICES + eventKey -> more.events.*); our questions never block
  (types.ts oldWaiting used by Week's next step and tonight card); events settings moved from extra "events" (it shadowed
  Career.events!) to "living" (people agent, events.rs, test settings_never_shadow_the_question_list); CUSTOM badge on the
  Careers list + top bar (summary "custom"); free days say "Free day" (rest nights are a real kind now); quiet win post key
  more.site.post.wonQuiet (no "thanks to the 0 who watched").
- Last full Playwright (large, before the career-120 merge): 152 passed, 2 failed (both fixed after). cargo career:: 142 passed.
- Screenshots per group: ~/loner-strike-bench/season-mockup/v6-real/{site,league,people}/.
- Merged career-120 a04a07c70 too (5f89a8f9e). FINAL GREEN: Playwright 157 large + 157 small (all career*.spec.ts), tsc clean,
  cargo career:: 143, mcp:: 60. PC models dev server stopped after the runs.
- Open: World page
  forgets a kind you turned off while its feature is off; autoplay in real webviews unverified (needs the app).
- Coordinator fixes (20:50): FRAGAMP shows only "Now playing on [tag] radio"-style status lines (no explanations, no Lo-fi box on
  the site); Mono is its own switch (site.rs music.mono, default on; customizer, live in the player); won posts thank the real
  crowd (site.rs read viewers from the career's night: rep.rs stores it there; before, every post was "0"/quiet); Clear spam
  kept (it works: siteDelete per vandal shout, tested). Green: Playwright 158 large + 158 small, cargo career:: 143.
  Shots: ~/loner-strike-bench/season-mockup/v6-real/site-fix/. Helper branches kept on request.
