# coach

The coach and Match reviews. With the coach switched on (on Quick play, off by default), a
Classic game with bots is recorded on the player's computer, and when the map ends the coach
writes a review: why rounds were lost, the rounds that turned the game, a round-by-round table and
personal tips. The Match reviews page lists them. It talks to an ordinary player who wants to get
better, like a friendly coach after a scrim: direct, plain, specific numbers, never a lecture.
(Career's own half-time coach is in `coachnotes`.)

## Terms

- **coach**: the feature that reviews your game (not a real person). **review**: its write-up of
  one game. **Match reviews**: the page name (match `nav`). **Quick play**: the page that starts
  a game (match `nav`). **Replay**: the replay tool (see the feature-names glossary).
- **Classic**: the standard bomb/hostage mode (mode name, translated like on Play).
- **round**, **side** (T / CT), **score**: CS terms. `{{side}}` is "T" or "CT".
- **trade** / **traded**: killing the enemy who just killed your teammate; "not traded" = nobody
  avenged that death in time. Use your community's word ("trade" is common).
- **opening duel** / **first death**: the round's first fight / first player to die.
- **clutch**, **1v3**: one player left against several; keep `1v{{vs}}`.
- **buys**: the economy. `buy.0` full (buy), `buy.1` save (eco), `buy.2` force (buy),
  `buy.pistol` pistol (round): the usual CS economy words in your language, short (table cells).
- **utility** = grenades: HE, flash, smoke (keep the short names players use).
- **plan**: a strategy the bots picked for the round (shown as its name).
- **ADR** is spelled out as "damage a round"; keep it readable, abbreviate only if your players do.

## Keys

- `switch.name`: "Coach" (switch label). `switch.off` / `switch.on`: tiny toggle labels.
  `switch.info`: tooltip. `switch.line`: one line under the switch.
- `page.disk_one` / `_other`: `{{count}}` reviews, `{{mb}}` and `{{cap}}` megabytes.
  `page.keepLine`: `{{keep}}` is a number. `page.keep`, `page.cap`: field labels.
- `page.card`: "{{map}}, {{when}}" (`{{when}}` a date). `page.kd`: "you 12-7" (kills-deaths).
  `page.won` / `lost` / `tied`: short badges.
- `review.title*`: `{{us}} : {{them}}` is the score, us first.
- `review.sub`: `{{map}}`, `{{when}}` date, `{{minutes}}` number, `{{bots}}` number.
- `review.fromLog`: a short reassurance that the review is built from what really happened.
- `review.cols.*`: table column headers, narrow. `review.ask` "Why?" / `review.hide`: small toggle
  per round row.
- `review.death`: "{{by}} killed {{of}} ({{gun}}{{hs}}), {{t}}". `{{gun}}` a weapon name,
  `{{hs}}` is `review.hs` (", headshot") or empty, so keep `{{gun}}{{hs}}` touching.
  `{{t}}` is the time in the round. `review.deathPlace` adds `{{place}}` (a callout like "B site").
  `review.deathOdd.*`: falls, suicides, world deaths, teamkills.
- `review.buyVs`: "{{ours}} vs {{theirs}}" with `buy.*` words. `review.econLine`: `{{buy}}` is a
  `buy.*` word, `${{value}}` / `${{money}}` in-game dollars (keep `$`).
- `review.utilityLine`: counts of grenades thrown. `review.planLine`: plan names; `planNone` "none".
- `review.yourRound*`: one line about the player's own round.
- `review.note*`: short facts under a round. `noteFirst`: `{{traded}}` is `review.traded` /
  `review.notTraded` (or `review.theyTraded`).
- `review.legend`: follows a marker symbol, so it starts with ": ".
- `swing.*`: one sentence on why a round turned the game. `${{ours}}`, `${{theirs}}`: average gear
  value per player. `{{up}}`, `{{down}}`: players ahead/behind. `{{count}}` in `streak*` is a number
  of rounds (no plural keys: write so it reads for any count above 1).
- `tip.*`: personal advice, second person, warm but direct, with a concrete thing to do.
  `{{count}}`/`{{deaths}}`, `{{lost}}`/`{{of}}`, `{{rounds}}`, `{{pct}}`, `{{k}}`, `{{d}}`, `{{adr}}`
  are numbers. `tip.fewNades_*` and `tip.rounds_*` are plurals: add your forms. `tip.rounds_*`
  label which rounds a tip is about; `{{rounds}}` is a list like "3, 7, 12".
