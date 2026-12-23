# career

Career, 2.0's big mode: you run a Counter-Strike clan through a made-up 2000s scene (2003 to
2007). Each night is a real CS match in the player's own game: you and four named bots against
another clan's five. Between nights the clan talks on IRC (the Locker room), the league runs a
season (table, playoffs, promotion), regional cups send two clans per region to the World Cyber
Gathering LAN, and a "living world" (forum, news site, clan websites, transfers, gear, rivals)
reacts to what happened. Screens: the Careers list, the New career wizard, Home (the week),
Locker room, Team, League, Web, Clan, Settings, plus the match-night, result and overlay pages.

Parody names (leagues, clans, players, cups, sponsors, sites) stay exactly as written in every
language: see [career-names.md](career-names.md). Terms every language settles once (scrim,
clan fund, Locker room, positions...) are in [terms-2.0.md](../i18n-glossary/terms-2.0.md).

## Terms

- **Play** / **Play it**: start a night (a match, scrim, cup game) in the game. Not "play" in the
  sense of having fun; use the word your Play page's start button uses. **Watch**: spectate it
  (you sit out). **Let bots play**: your bots play it for real on a **hidden server** while you
  don't watch. These three are the ways a night can go; keep them clearly different.
- **night**: one evening's game (match night, scrim, cup match, tryout night, rest night). It's the
  unit of the calendar, not "nighttime". **week**: a league week (Monday to Sunday, one match).
- **clan**: the team you run (era word; not "club", not "guild"). **tag**: the clan's short name in
  brackets ([aSc]). **roster**: who's in the clan. **the five** / **Tonight's five**: who plays
  tonight. **bench**: the sixth player, waiting.
- **scrim**: a practice match against another clan; doesn't count for the table. **match**: a
  league match that counts. **cup**: a one-day knockout. **playoffs**, **semifinal**, **final**:
  the season's end. **the table**: the league standings.
- **Captain** (you play) vs **Coach** (you run it from the side). **caller** / **In-game leader
  (IGL)**: who calls the plan each round. Positions: **Entry, AWPer, Lurker, Support, Anchor**
  (CS role names; use what your players say, many keep the English).
- **clan fund**: the clan's shared money ($), paid in by members ("chip in"), spent on the server,
  Vent, gear, trips. Money is always US dollars with `$` before the number, like the game's money.
- **Locker room**: the clan's IRC channel inside the app, where people ask you things and you
  answer. **memories**: what each person remembers you said or did.
- **morale**, **form** (hot/steady/cold streak), **nerve**, **tired**: player condition words.
- **Consequences** (Relaxed / Standard / Hardcore), **Pace** (Your own pace / Real time), **Rival
  skill** (Gentle / Normal / Steep), **Living world** (Focused / Lively / Full): the career's
  settings, chosen in the wizard; each name is shown as a badge later, so keep each one short.
- **Open, Main, Premier, Invite**: the four divisions, bottom to top. They are names (a parody of
  the era's league ladder) and the app also builds league names from them in English ("CXL
  Open", "EuroLeague Main"), so keep them in English (`ladder.divisions.*`, `glossary.open.*`).
- Era words kept as the scene wrote them: Vent (Ventrilo), IRC, HLTV, lo3, MR12/MR15, LAN, PUG,
  CRT, Steam, WON. Explain nothing extra: `glossary.*` already explains them in the app.

## Voice and tone

- Two voices. **UI text** (buttons, settings, explanations): the app's plain, friendly voice.
  **Flavor text** (IRC lines, forum posts, news headlines, clan-site text, bios, memories): written
  like 2000s gamers. Keep the humor, the jokes and the attitude; rewrite a joke so it lands in your
  language rather than translating it word by word. Don't sanitize trash talk or pub slang.
- **IRC/chat lines are lowercase, few apostrophes, chat abbreviations** ("u", "ur", "lol", "gg",
  "brb", "nt", "idk"). Write them the way people of the era typed in your language: lowercase,
  sloppy, short. CAPS lines are shouting; keep the shouting.
- Era references are deliberate (Steam replacing WON, CS: Source coming out, CRT vs LCD, optical
  mice, MySpace Top 8, Xfire, a shared phone line, LAN cafés). Keep them; they're the setting.
- **Don't add years, dates or "in the 2000s" labels that English doesn't have.** Years in
  English (2004, `{{year}}`) stay as they are; don't invent new ones.
- People are men and women (the world has a setting for it). Keys ending in `_f` are the female
  version of the key without it (`tryouts.sign` "Sign him" / `tryouts.sign_f` "Sign her"); write
  both. Keys ending in `_off` are the off-season version (the match is "next season", not
  "sunday").

## Sections (key prefixes)

Start and setup
- `title`, `subtitle`, `hint`, `continue`, `careers`, `menu`: the sidebar name, the Play page's
  "New in 2.0" banner and "Continue your career" line, the Career menu.
- `first`: the first-run card (start with the pre-made clan Ascension, or your own).
- `rooms.careers`: the Careers list (every career, its league line, next night, badges).
- `rooms.newc`: the New career wizard (world, start year, season length, consequences, pace,
  rival skill with a chart, your role). `choose`: short hints under the wizard's choices.
- `leagueEditor`: the league picker and "A league of your own" editor (tiers, clans, players, map
  pool). `takeover`: take over an existing clan instead (expectations: top team, middle, underdog).
- `people`, `rivals`, `fate`, `clock`, `role`: settings screens for men/women share, rival skill,
  consequences, pace, your role (Captain/Coach, starting position, who calls).
- `header`: the career's title bar (season/week, fund, switch, export/import, delete dialogs).
- `tabs`: the career's tabs (short!). `guide`: the six-step first-week guide (written in the clan's
  lowercase chat voice). `help`: the help sheet. `glossary`: the dotted-underline words that
  explain themselves on tap.

The week and nights
- `home`: Home (next night, what needs you, warnings, steps). `week2`: the week view (days, nights,
  results feed, bots playing other matches, scrim reputation, why you lost).
- `night`: match-night card (rules, start, live score, no-result cases). `lineup`, `lineupStep`:
  tonight's five, positions, player numbers (aim, reflexes, nerve, teamwork, aggression, utility),
  moods.
- `calls`: suggest/overrule the caller's plan during a match. `live`: the live map while bots play.
  `stop`: a night that stopped (crash, freeze, left) and whether it counted.
- `result`: the scoreboard and round-by-round result. `why`, `coach`: the coach's explanations
  ("Why we lost round 7", tips from the numbers). `careerShare`: share-card labels. `stats`:
  export to CSV/JSON. `recordings`: how many recordings to keep.

League and world
- `league`, `league2`: the table, fixtures, playoffs, season end. `ladder`: divisions, promotion,
  relegation, season history. `seasons`: Spring/Summer/Fall/Winter.
- `regions`: country names (translate). `worldView`: regional cups and the road to the LAN.
  `worlds`: the World Cyber Gathering invite, groups, map veto. `news`: headline templates.
- `pastSeasons`, `era`: past seasons, the finale (the story's last season), legacy, carry-overs.
- `moreLeague`: the forum, news site, threads, rivals, cheating claims, reputation, HLTV crowds,
  weekend cups, tiredness.
- `scout`, `scout2`: scouting reports (what an opponent ran) and people to scout.

The clan
- `team2`: the Team page (the five, bench, cards, swaps, mic habit, chemistry, kick dialogs).
- `tryouts`, `recruit`, `make`: tryouts (#findclan candidates), transfers, Make a player.
- `kick`: kicking someone (tell him first or just change the topic). `bios`: the story clans'
  player bios (keys are the players' ids; the names are not in the text).
- `clan2`: name, tag, crest editor. `money`, `rooms.fund`: the clan fund. `warnings`: the ways a
  clan can die (relegation, broke, walkout).

Locker room and story
- `locker`, `rooms.locker`, `talk`: the Locker room UI (IRC look: `locker.network` is the network
  name, keep it). `talk.w.*` are lists of short canned replies: translate each, keep the count.
- `irc`: what the clan says after nights and around the season. `events`, `memories`: Locker-room
  questions (`say` = their lines, `choices.N.label` = your answer, `reply` = their answer) and the
  memory each answer leaves. `more.*`: the same for Living world events, forum, news, site,
  money, rivalry. `coop`: lines for co-op nights with friends. `lockermem`: the memory list.
- `more.forum.scene.*`: the league forum's everyday threads (career/scene.rs): `<kind>.<n>.title`
  and `.post` open a thread, `<kind>.re.<n>` are replies anyone may post in it; `result.*` are your
  matches' threads, `roster.*` your clan's roster news, `signups.*` the admins' schedule thread.
  Forum flavor (2000s forum typing, lowercase, slang kept); lines starting "Admin:" are the admin's.
- Lockerroom questions with context and effects live in `lockerroom.json` (same voice rules).

Web, extras and feel
- `browser`: the in-app browser (Web tab) with its address bar. `moreSite`: your clan's generated
  2000s website (shoutbox, poll, hit counter, web radio, "Best viewed in 1024x768"); rival sites.
- `moreLinks`, `morePeople`: the More menu and its pages (Living world settings, gear shop,
  transfers, #pickup, Away, Trophy cabinet, Make a player, Custom world).
- `practice`, `practice2`: practice: dry runs, practice matches, booking a scrim in #find-a-scrim.
- `overlay2`: the overlay page (what it does, where it works per OS). `gameFeel`: in-match extras
  (announcer, highlights, milestones, trophy, Scoreboards screenshots, great rounds).
- `rooms.settings`: Career settings (storage, the league, pause). `rooms.noGame`: "needs the game".
  `quickLocked`, `errors`: one-liners.

## Keys

- `terms.worldLan` ("World Cyber Gathering") and `terms.worldLanOld` ("World Finals", the LAN's
  name in careers saved before 2.0): names, copy them unchanged. They fill `{{worldLan}}`.
  `terms.parody`: one sentence, translate.
- `leagueEditor.premade` ("The CXL"), `rooms.newc.premadeLeague`: names; you may translate "The"
  only if your language needs an article form, never the name.
- `{{league}}`, `{{cup}}`, `{{clan}}`, `{{vs}}`, `{{vsName}}`, `{{w}}`/`{{l}}` (winner/loser clan),
  `{{name}}`, `{{star}}`, `{{asker}}`, `{{blamed}}`, `{{names}}`: names, always English, may be
  plural-looking (clans take a plural verb in English: "{{clan}} are your rival"; use whatever
  your grammar needs for a team name).
- `{{division}}`: Open/Main/Premier/Invite or a custom tier name. `{{season}}`: a season word,
  `{{year}}` a number. `{{us}}-{{them}}`, `{{ws}}-{{ls}}`: scores. `{{k}}`/`{{d}}`: kills/deaths.
  `{{t}}`: seconds into the round (in `why.*`), or a T plan name (in `week2.night.trailOn`).
  `{{pos}}`: a position name. `{{map}}`: de_dust2.
- `practice2.headA` + `practice2.scrim` + `practice2.headB` make one heading: "{{day}} is a" +
  "scrim" (a hover word) + "night." Split your sentence across the three in that order.
- `rooms.newc.and` is " and " with a space on each side: keep both spaces. `week2.and`: "{{list}}
  and {{last}}".
- `<0>…</0>`, `<1>…</1>`, `<2>…</2>`: glossary hover words or highlighted numbers; translate the
  word inside. `<b>…</b>`: bold.
- `header.ord_ordinal_*`: "1st/2nd/3rd/4th" places (see TRANSLATING.md for ordinals).
- `tabs.*`, `menu.*`, `moreLinks.*`, `home.steps.*.name`, `night.play` ("Play"), `week2.play`
  ("Play it"), `week2.skip` ("Let bots play"), `night.scrim`, `night.rest`: short buttons and
  tabs; keep them short.
- `lineup.moods.*`: how a player feels about you, -5 "Done with you" to 4 "Would die for you":
  keep the escalation and the casual tone.
- `irc.start.*`, `guide.*`: chat voice (lowercase). `moreSite.slogan`, `moreSite.b88.*`,
  `moreSite.spons.*`, `moreLeague.claim.shareBoard`: ALL CAPS banner text, keep caps; generic
  words translate (LAN CAFE), named sponsors stay (PIXEL CORNER LAN CAFE).
- `money.sponsors.*`, `morePeople.cab.sponsors.*` generic ones ("a headset brand") translate.
- `news.comebackLocal`: `{{sponsor}}` is a regional local sponsor's name from the clan's country
  (career-names.md), shown as written in any script; word the line so any name fits.
- `glossary.*.word` is the word as shown in running text (lowercase "scrim", "ringer"); `.text`
  starts by repeating it. Keep `lo3`, `MR15`, `AWP`, `Vent`, `Open` as written.
- `first.namePlaceholder` ("Midnight Mice") and `make.bioPlaceholder`: input examples; keep or make
  an equally playful one.
- `stats.info` names spreadsheet apps (Excel, Google Sheets, LibreOffice Calc): keep.
- `{{speed}}x`: a speed multiplier (4x). `${{cost}}`: dollars.
