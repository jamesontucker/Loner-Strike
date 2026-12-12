# careerux-120: Career UX redesign, ready to merge into c10

Branch careerux-120, off cfcf35ba4 (test-120, c9), in ~/loner-strike-careerux. Local commits only, nothing pushed.
Audit, proposal and review: ~/loner-strike-bench/career-audit/ (UX-AUDIT.md, PROPOSAL.md, REVIEW.md).
The user saw the clickable preview and approved the direction ("overall it's a lot better"; another polish pass later).

## What changed for players
- **One Career menu in the app's sidebar** (HubNav.tsx CareerMenu, careerMenu.ts, nav.ts) instead of the tab strip:
  Home, Locker room, Team, League, Browser, Clan, Career settings, each with its pages as sub-items (only the ones that
  have something). Phone: the "☰ clan" button opens the same menu in the More sheet. Back and Forward work inside Career.
- **Home** (was This week): one "Next up" card with one main button, what needs you, the week.
- **Get ready**, one flow for a night: 1. Lineup (new LineupStep.tsx: tonight's five and bench, two clicks to swap,
  your spot and who calls; same /lineup and /role calls as Team), 2. Scout them, 3. Plan & practice, 4. Play.
  Practice and Scouting live only here now (nothing else linked to them from the menu).
- **Browser**: a self-contained window with its own history: your clan site, the league forums, fragwire.net, HLTV,
  rival sites, claims. App actions open as sheets inside it.
- **First-week guide**: a step bar on every page until your first match, in a clanmate's voice (the bot caller, else the
  most team-minded player), IRC style. Skip asks; Career settings › Help brings it back.
- **New career**: opens on **Quick start** (every choice in plain words, each with Change). "Set it up yourself" is
  4 steps (Your clan, You, How it plays, More options) with the summary beside them; Start works from any step.
  Match simulation and Custom world are in More options. The first page's one-click Quick start button is gone
  (it started a career without showing what you get); its "Start your first career" opens Quick start.
- **Renames** (save compatible, see below): Living world **Focused / Lively / Full**; Match simulation's top level
  **Every match**; **Captain / Coach** everywhere.
- **Focused keeps the Browser**: your clan site and the league forums at every level. fragwire.net, the forum's drama
  threads and HLTV come with Lively and Full.
- **Co-op**: friends in Team › Friends; the rules in Career settings › Co-op. "Invite a friend" turns co-op on (no
  separate step). With co-op on, the app checks whether friends can reach you first and shows "Friends can reach you
  at …"; the network help opens only when they can't. A friend joining gets their Steam name filled in.
- **Living world page**: the match extras table (game feel) sits behind "Customize match extras".
- **Overlay preview** ("How it looks over the game"): a wide sheet from the Match night page, also while a night is
  live, and from Settings › Overlay ("What it looks like"), where its Change link just closes it.
- **Scouting** in Get ready: their five first, then who's looking for a clan (candidates were hidden there).
- **Your careers** has its own history entry, so Back returns to the career and a dialog closing on the list no
  longer drops you back inside (it did after a Hardcore transfer).
- Returning players with no career left still see the Hall of Fame on the first page. Scrim reputation shows on
  League once there's something to say. The rhythm line ("Your match nights") shows for Real time only.
- Every choice explains itself where it's made (presets with what you get, the time it takes, recommended marks).

## Backend (Rust)
- events.rs: FEATURES gains `news`; Focused = `site` only; STANDARD = site, news, hltv, cups, burnout. Drama follows
  `news`. `set_world` takes "lively" and saves "standard". Test `focused_keeps_the_site_and_lively_is_standard`.
- site.rs after_night: the clan site's post at every level, fragwire.net's result/derby news only with `news`.
  transfers.rs, cups.rs: news posts need `news`; the poach rumor thread needs drama.
- mod.rs NewReq: `level` (Match simulation; checked against season::LEVELS).
- coop/mod.rs "invite": turns co-op on when it's off (was an error "Turn co-op on first.").
- MCP routes.rs: /new documents world (focused|standard|full, lively accepted) and level; /more world documents the
  features with site/news; /coop says an invite turns co-op on. No new routes; Policy unchanged (all already listed).

### Save compatibility
Saved ids don't change: Living world stays `focused` / `standard` / `full` (Lively is only the name on screen), Match
simulation stays `quick` / `light` / `balanced` / `full`, role stays `player` / `coach`. Old saves read as before.
One behavior change for old Focused careers: their clan site and forums now fill in (they were off). A saved
switch "site off" (from before `news` existed) keeps news and drama off too (events.rs feature(), tested).

## Gates
- **cargo, on the PC** (S:\ls-agents\careerux, build slot 1, -j 2, hidden process): `cargo test career`
  228 passed, 0 failed, 13 ignored (at 765ee28a4); `cargo test mcp` 70 passed, 0 failed (routes.rs unchanged since).
  `career_more_fixtures` and `career_feel_fixtures` (ignored tests) ran too; their output moved maps around (a
  different environment), so instead the 7 fixtures got only the new `news` feature by hand (and Focused's site on).
- **Playwright** (fake API through page.route, no real app; the fake app on 5310 serves its own answers and proxies
  nothing): all 17 Career specs, 181 tests, pass at 1440 and at 1024 (362 runs). Also botfriends.spec and
  server-sections.spec's overlay test, updated. `npm run test:english` and `tsc -b` clean.
  - Not passing, not this branch: server-sections "old ways in" (expects Welcome page, gets Overview; its helper
    imports /src/store.ts from the dev server, nothing here touches servers or the store), navfix-ux (needs the
    tools dev server with a real game).
  - New: career-ux.spec "the first-week guide" (clanmate voice, step bar, locked steps, Skip asks).
  - Spec helpers in app-fakes.ts: careerTab / careerNav / careerMenuItem (menu items, or a page through the
    page's own Back/Forward history), newCareerStep, guideOff.
- **Career night gate** (careerteams-120 scripts/career-night-tests): **not run.** Nothing here changes how a night
  is started, joined or lined up (night.rs, gm_scrim, app_api untouched). The Rust that runs after a night
  (site.rs after_night, transfers, cups: fragwire.net posts now need the `news` feature) is covered by the career
  tests above, which play seasons with the quick model. If c10 wants it anyway, careerteams' README has the steps.
- **Screenshots looked at** (1280 and 390): Quick start, the 4 steps, Home with the guide, Lineup, Team › Friends
  with "Friends can reach you at …", Living world with Customize folded. Fixed from them: Quick start's wording and
  button width, the season line, Custom world at the end of More options, Lineup spacing.

## Merge points (trial merges with `git merge-tree` against each branch, 2026-12-11)
`git merge-tree` of careerux-120 (469f13000+) with each branch. Conflicts:
- **careerfix-120**: routes.rs (descriptions: take both), settings.json and OverlaySettings.tsx (careerfix adds the
  overlay key settings; this branch renames looksLink to "What it looks like →", rewrites `moved`, and adds the
  InSettings context so the preview's Change link closes the sheet: keep both). Locker room reply (/reply, "is
  typing…") lives in LockerTab: no conflict, check the reply still shows with the guide's step 2 ("Answer the
  Locker room") running. careerfix's overlay key opens the overlay; this branch has no Career Overlay page at all.
- **careerteams-120**: no conflict (mod.rs merges clean).
- **trailfix-120**: routes.rs (both), week.css (both append: keep both blocks). The **TrailTonight** block goes into
  MatchNight.tsx's MatchNight (the night page, "Tonight" box) and merges clean; check it sits above the new "How it
  looks over the game" button row.
- **lockermem-120**: routes.rs, career.json, coop.json, coop.css. The **memory panel** (Locker room person panel,
  Settings' Locker room memory with Clear all) is in LockerTab/SettingsTab; Settings' order here is This career,
  League, Storage with anchors cs-notify/cs-storage/cs-advanced: add a menu sub under Career settings for the
  memory section if it gets its own anchor (nav.ts buildMenu). coop.css: this branch adds .coop-part-* rules.
- **career-league-120**: the biggest. mod.rs (NewReq: both add fields, `level` here and `league` there), routes.rs,
  career.json, Career.tsx, parts.tsx (StartOpts: add both `level` and `league`), NewCareer.tsx: the sections are
  now functions (secClan/secYou/secFate/secPace/secRivals/secWhen) shown by step. Put LeaguePick in secWhen next to
  the Custom world switch (More options, step 4: that's where Custom world is now), keep their take-over list and
  notes in secClan (step 1), their league badge in the summary, and LeaguePage's early return as is. The Quick
  start row "Clan" should name their league's clan when a league is picked.
- **rivalskill-120** (night.rs) and **practice-120** (setup/core.rs): conflicts in files this branch doesn't touch
  (they come from those branches' own bases), nothing to do with careerux. practice-120's practice changes merge
  clean with PracticeTab here (the booked scrim's one line, "How it works").

## Left for later / known limits
- Other locales still have the old names (Standard, Full, Player-captain...) and none of the new strings; the
  translation pass picks them up (keys fall back to English).
- The Browser's 2004 look on m-news/m-hltv/m-claim is styling only; the claim's answers and Claim they cheat are in
  the sheet ("Answer the claim or file one…"), not in the window.
- The preview's portraits are grey without game models (LS_MODEL_API can pass a tools dev server through).
- The user plans another polish pass.
- PC: S:\ls-agents\careerux removed after the runs. The git stash "careerux: PC-regenerated fixtures (not used)" is
  still there (the safety hook blocks dropping it): it is safe to drop.
