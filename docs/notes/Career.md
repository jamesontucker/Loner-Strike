# Career: run a CS clan (2.0.0)

You run a clan around 2004; its nights are real CS matches with named bots, played in the game.
Design: ~/loner-strike-bench/season-mockup/CAREER-PLAN.md (the plan) and the v5 mockup. This file is
what's built. Slice 1 ("One scrim and one night vs Night Shift", now Rampage Gaming): a pre-made clan (Basement Heroes, now Ascension),
a 12-round scrim against Sauna Rush, a match night against Night Shift, the real result back, the
Locker room reacting, people remembering. Slice 2: watch a night (you spectate, the bench plays),
skip it (your five play it on a hidden server at 3x), stop and go on from the last round (the crash
rule), and the coach's three notes with Replay moments. Slice 3: a season in the Dial Tone League.
Slice 4: people (form, morale, growth, the event deck), a scrim each week, your own clan and tryouts.
Slice 5: each clan plays its own plans, scouting. Slice 6: the ladder, seasons and years, the clan
fund, the World Finals.

## The app (app/src-tauri/src/career)
- `save.rs`: one folder per career, `<app>/careers/<id>/`: `career.json` (the state, `version`, a
  `sum` checksum over the rest), `career.json.1-3` (the last three good copies; a damaged file falls
  back to the newest good one), `journal.jsonl` (what happened, appended). Unknown fields are kept;
  a newer version is never written over. Text is keys and values (the panel's `career` namespace).
- `world.rs`: the pre-made clans and the two nights. Stats are 0-100: aim, reflexes, nerve,
  teamwork, aggression; utility (grenades) is played by the bot brain too (people_fixed.ini
  `utility=`, below); the player cards don't show it, Scouting has it as its own row ranged like
  the rest (tryouts.rs masked).
- `night.rs`: the files a night is played from (below) and the result read back.
- `story.rs`: the Locker room. After a night: the score in the channel, your night as the clan saw
  it, clutches (and who remembers them), then events picked from the real numbers: `scrimStar`,
  `scrimWorst`, `move` (the asker can sit out: the bench plays), `poach` (jerseys cost $20),
  `afterWin` / `afterLoss` (the one with the most opening deaths gets blamed), `rivalTaunt`. A choice
  changes how the asker feels about you (-5..5), morale, the fund, the lineup, and adds memories
  (merged when repeated, the strongest twelve kept). The next night waits until all are answered.
- `coach.rs`: three notes from the night's kills (with where the two stood and when in the round),
  rounds and buys: keep doing this (opening duels won, a side won, the best player), this cost you
  (the place most of you died, or opening duels lost), try this next time (when and where their first
  kill came on their T rounds, or force buys that lost). Place names from the map's nav with the usual
  callouts of a well-known map; a Replay moment when the night was recorded.
- `mod.rs`: the API (`/api/career`, `/new`, `/:id`, `/:id/answer`, `/:id/play` {night, how:
  play|watch, resume}, `/:id/skip` {night, resume}, `/:id/stop`, `/:id/delete`). Getting a career
  brings in a night's result once it was written (your game's data folder, or the skip's folder under
  the career). Play starts the game the way Play does (`app_api::launch`) in Match mode on the night's
  map, with `BotProfile_Career.db`, `+localinfo ls_career <match id>` and gm_simrec listed for that
  start. The match id is `<career>_<night>_<start number>`, letters, digits and underscores only (the
  game's command line cuts a value at "-"): a result from an earlier try never counts for a new one.
  The real game (hl.exe, not a launcher) is watched: the page says it's starting until it's seen,
  playing while it runs, and that it closed only once it's gone; two minutes up with no word from the
  night (career_live.json) means the night didn't take.
- Let bots play (the UI word; "skip" in the code): `tools/health.rs` `start_career` runs the night on the map simulator's hidden server (one
  run at a time with it, never while the game or one of your servers runs: it stops if either
  starts), at `sys_timescale` 3 (Slice 0: 3.00x on Windows and in CrossOver), until the result is
  written; the result, the night so far and the recording (career-<match id>_... in the recordings
  folder) go to `careers/<id>/sims/<match id>/`.
- Stopped nights: a night that stops before the end (a crash, the game closed, the skip stopped)
  keeps its rounds so far (career_live.json, the whole result so far after every round). Going on
  writes `resume=<us>,<them>,<rounds>` and the side it was on: gm_scrim starts from that score,
  half and overtime block, everyone at $4,500 for the first round back ($10,000 in overtime), and
  the two parts are merged into one night.

## The season (Slice 3)
- `league.rs`: eight clans, seven round-robin weeks (circle method), week 8 by the table (1st v 2nd,
  3rd v 4th...), semifinals 1 v 4 and 2 v 3, a final. Table: wins, round difference, rounds won,
  head to head.
- `quick.rs`: the quick model: a match in a real night's shape (score, round log, box score) from the
  fives' strength (aim, reflexes, nerve, teamwork weighted), a T-side edge, each five's average utility
  a little on top (UTIL_LOGIT 0.0012 log-odds a point of the gap: 90 against 10 is about 2 points of
  round win rate, well under 10 points of strength; from the ls-120util bench, halved for a night's
  economy), kills and headshots by aim;
  seeded per career and fixture, so the same match every time. Its constants are first guesses
  (`CALIBRATED` says so) until they're set from bench runs.
- `season.rs`: the calendar (your nights are `w1`..`w8`, `semi`, `final`), your score into it, the
  week's other matches by the Match simulation level (Quick and Light: the quick model; Balanced,
  the default: your rival's and next opponent's played by bots on the hidden server, one at a time;
  Every match (saved id "full"): all of them), the next stage when a week is done, the news from the results, how the season
  ended. Real league matches: `human=-1`, match id `<career>_f<fixture>_<try>`; they never run while
  you play or a night of yours is on the hidden server (skipping one stops the league match; it
  starts over later). A match that fails three times waits with a note (never guessed).
- `mod.rs`: `/:id/level` {level}; the view has `table` and `league_sim`; a background ticker (once a
  minute) brings in league results and starts the next.
- The page: a League tab (table with the playoff line, this and last week's matches and how each was
  played, the level, the news); This week shows the last, next and following night.

## People and your own clan (Slice 4)
- `people.rs`: a night's rating (kills and survival per round, opening duels, clutches; 1.0 even),
  form (the last three), morale from nights (win +1, loss -1, a big night +1, a bad match -1, a
  sixth man -1 every second match he sits out unasked), growth (a step per 50 rounds played toward a
  ceiling set once from age and talent; none from 28; reflexes slip from 33). `tonight(p)`: form +-3%
  on aim, morale on nerve and a little aim, together capped at +-8%; the profile, the [people] line
  and the quick model all use it.
- `story.rs` `deck`: after a match, at most two events whose condition is true now (late, bench,
  cheat, dues, kid, music, strat, tired), none again within four weeks, the once-a-season ones once.
  `voice(c, prefer, role)`: the pre-made person if they're yours, else who fits (lead, joker, vet).
- Weekly scrims: `s2`..`s7` before each league week's match, on its map, against a partner who isn't
  that week's opponent (season::scrim_partner: a turn through the pool, leaned one place weaker when
  your reputation is shady, one place stronger when it's respected or famous); `/:id/decline` turns
  one down. On Match simulation Quick a skip is the quick
  model at once (`how: quick`).
- `tryouts.rs`: `/new` with `kind: own` (name, tag, style, region, colors) makes clan `own` in Basement
  Heroes' place, with eight candidates (clan `trial`) and nights blocked until four are signed.
  `/:id/tryout` {player, what: report|night|sign}. The view masks candidates' numbers (ranges +-10,
  +-4 after a report) until a tryout night (`kind: tryout`, 2v2, 10 rounds all played, a scrim to
  gm_scrim). Conditions: starter, awp, fee ($15).

## Tactics in a night (Slice 5)
- `playbook.rs`: the Tactics page's route search (route.ts) and template placement (plans.ts) in Rust,
  stops only on areas walkable from the spawns. Era playbooks by style (rush, awp, slow, fakes,
  plain; a clan's `style` or by id), CT setups at the chokes (3-1-1, 2-2-1; the CT mid player on the
  CT side of mid). Yours: your own Tactics plans for the map, a side with none the plain book.
- A night writes `maps/<map>.career_a.lsp` (the first clan on T) and `career_b` (on CT), with
  `plans=1` in the match file. gm_scrim sets `bot_ls_plans_file` (the career-plans brain) at the live
  start and every side change; gamemodes clears it off a Career night; the files go after the night.
- `scouting.rs`: gm_scrim logs each round's plans per side; a clan's picks by side from your nights
  against them and its real league matches (`Fixture.log`); This week shows it for the next opponent.

## The world (Slice 6)
- `ladder.rs`: Open, Main, Premier, Invite; champions up, last down; seasons spring to winter, then the
  year; seven made clans a division (seeded, distinct words); prizes doubling each step, entry for
  Premier and Invite; `/:id/next-season`; the history.
- `money.rs`: each match week chip-ins ($2 a content member) and a sponsor from Main in; the server
  ($8) and Vent ($2) out, or going without (morale); spare change and small donations, +$2 to +$5
  a week by itself (`drift`, its own ledger line); `/:id/money` {what, on}; a ledger (Locker room
  answers that move the fund get their own line too, deck.rs).
- `regions.rs` (2.0.0, Career phase B): seven regions (North America's CXL – Cyberstrike Amateur
  League, South America's Liga Latina de Clanes, Western Europe's ClanHub EuroLeague, Eastern
  Europe's Eastern Cyber League, Asia's PC Bang Pro League, Africa and Middle East's NetWeb Gaming
  League, Oceania's CyberFragger League; divisions "CXL Open", "CXL Main", "CXL Premier", "CXL
  Invite", cups "CXL Cup"). 2.0's names are an obvious parody of the 2000s scene: the LAN is the
  World Cyber Gathering, its clans parody the era's pro teams with parody handles of their
  2003-07 players (world.rs PROS, crests in LOGOS). A save from before them (no extra `worldNames`)
  keeps every name it had, also for what it makes later (oldworld.rs). Your
  clan's home country puts you in its region (extra `region`; the pre-made world, a takeover and a
  save from before regions are North America's). Every region plays a four-clan cup in weeks 5-8
  (short seasons 3-5), drawn after the cut: yours between the top division's top four (you in it),
  its three best and the division below's leader (the wild card), or its four best (you watch); the
  others between each region's four best (made once a career, Rival skill moves them). The World
  Finals' eight: your region's top-division champion and cup winner (the champion won both: the
  runner-up), or below the top the cup's two finalists, plus each other region's cup winner. Every
  game between two other clans goes by the Match simulation level, in the league's queue (entries
  CUP_BASE / LAN_BASE + index); "Don't wait" (`POST /:id/regions {do: settle}`) settles what's left.
  `GET /:id/regions` the world. Not going: the LAN is played without you, a group day a league week.
- `worlds.rs`: the eight (regions.rs; a season from before regions: the Invite final's two and six
  clans from other regions) at the World Finals (travel and entry from the fund): two groups of four
  (Bo1), semis and final best of three with a strike each from the five-map pool, your games as
  `lan_*` nights, the rest by the Match simulation level, prize money. `/:id/worlds` {what:
  go|stay|strike, map}; stay sends your region's next one in your place.

## Consequences (plan 9.4)
Picked on the first page (Relaxed / Standard / Hardcore); consequences.rs.
- **Relaxed**: the last night played, when it wasn't won, can be replayed (Last result: Replay this
  night). Each result on Relaxed first writes the career as it was to careers/<id>/before.json;
  POST /:id/replay puts that back (the league match running then is stopped, the replaced night's
  recording deleted). A stopped night can start over.
- **Standard**: results stick; a stopped night only goes on from where it stopped (the API refuses a
  start over; on Match simulation Quick the quick model plays the rest: quick::go_on).
- **Hardcore**: as Standard, plus: no export (the menu offers Move to another computer: POST
  /:id/transfer makes the file with a one-time id and locks the career here; careers/transfers.json
  keeps the ids this computer has made or taken, and import refuses one it has seen or a Hardcore
  file without one); leaving a played night a second time is a forfeit, and a genuine crash never
  counts as leaving (career/crash.rs, below); the clan can die
  at the turn of a season: last in Open two seasons running, 5 match weeks of one season with the bills unpaid
  and still broke when it ends (consequences.rs Hard), or three starters leaving. Warnings show on This week and go to #clan once a season. A dead clan
  shows its memorial (record, best finish, players, moments kept per season in the history) and
  sits in the Graveyard (first page, Careers menu); POST /:id/go-on goes on as Standard.
- Easier only, mid-career (Careers menu: Make it Standard / Relaxed); easing Hardcore keeps a
  "Was Hardcore" mark. Hardcore is never turned on later.
- Players who want out (morale -3 or less and feel -2 or less, or feel -4 or less) leave in the
  off-season, every level (people::leave); the bench steps in, and tryouts open again for any clan
  short of players (tryouts::reopen, a fresh batch of candidates per off-season).

## Pace: Real time (plan 9.4b)
Picked on the first page (Your own pace / Real time with one to three nights a week and a time;
default Sunday and Wednesday, 7:30 pm); pace.rs.
- Match nights (and World Finals games) get times in order, each the next of your nights after the
  one before (`at` on the night; local time with summer time: localtime_r / Windows
  SystemTimeToTzSpecificLocalTime). An in-world week goes by every half real week.
- A match night opens 15 minutes before its time and must be started within 15 minutes after, or
  it's a no-show (0-16 forfeit; Hardcore shows no-shows as a warning, never a death). A no-show or
  a forfeit is a small knock and nothing more (story::knock): the starters' morale -1, reputation
  -2, a line in #clan; skill, form, growth, the crowd and the rivalry don't move. "Let the bots
  play it at the time" starts it on the hidden server by itself (or as soon as the app runs again).
- The scrim is played any time before the match night; unplayed when the match night opens, it
  falls through.
- Asking to move a night: 3 days ahead, 3 a season, within a week, between the nights around it;
  the other clan says yes 70% of the time (seeded). Vacation: 2 days ahead, 14 days a season.
- Reminders 30 minutes before and at the time: a desktop notification, and a Discord webhook kept
  in careers/<id>/discord-hook.txt (not in career.json, so exports never carry it).
- The ticker (once a minute) and every page load run the clock (clock_tick) and reminders.
- Switching to your own pace is for good ("Was Real time").
- Agents (MCP): the bots playing a night, a move, a vacation, leaving Real time and the Discord link
  ask; turning the bots off doesn't.

## Kicking and revenge (plan 2.4b)
kick.rs; POST /:id/kick {player, tell}. You tell him (a private message, then #clan hears it) or he
finds out from the topic (that costs more). His two closest mates feel it and remember; if he was
dragging the clan down, the rest are a little relieved. His fate comes from his temper and ego, how
it was done, how long he played for you and how he felt about you, plus a seeded roll:
- **Gone**: a last away message, his name greyed out, never seen again.
- **Back for revenge**: he joins a league clan (your rival if it's in your league) in place of their
  weakest, keeps his memories, talks trash in #find-a-scrim, plays your match fired up (nerve +6,
  aggression +10), and his clan's CT book stacks the site your T rounds hit most while he was with
  you (playbook::with_counter). It fades an eighth a match night, and by more than half when your
  T rounds since went mostly to the other site.
A clan short of players opens tryouts again. State: the player's extra "left" or "grudge".

## Taking over a clan (plan 9.6)
takeover.rs; the first page's "Take over a clan" (POST /api/career/new kind "takeover"). The
league's eight clans by strength, each with its goal (top: win the league; bottom: don't finish
last; the one above it: surprise somebody; the rest: make the playoffs). Its five become yours (you
take a starting spot, its weakest starter goes to the bench), Basement Heroes takes its place in the
league, your rival is the strongest of the rest, and the star is wary of you at first. The goal is
judged when the season turns (morale and a memory up or down) and a new one set.

## Men and women (plan 9.5)
people.rs assign_genders; the first page's Men/Women slider (`women`, 0-100, default 10). Everyone
generated gets a gender by that share, seeded per player, given once; the written people keep
theirs (world::WRITTEN). Texts with a `_f` twin are used for women; the AI Conversation persona and
the player files say it too.

## League matches that stop (plan 4)
season.rs, mod.rs (keep_fixture_rounds, api_league). A real league match on the hidden server that
stops without a result (the game started, the app closed) goes on from its last good round next
time. Three failures: the whole match again, once; after that it waits with a note for the admins
and the page says why (never guessed). POST /:id/league {pause} stops the league's matches until
resumed (a match running stops and goes on later).

## Rival skill curve (plan 9.4b)
curve.rs; POST /:id/league {rivals: gentle|normal|steep}. Where clans start (Gentle -5, Steep +4 on
aim, reflexes, nerve, teamwork), how new clans are made up the ladder (plus a point a year since
2004 on Normal, half on Gentle, one and a half on Steep), and weekly growth (after each of your match
nights every starter of the other clans in your league may gain a point: 15/30/45%). The World
Finals' six clans are made around 74-86 moved by the setting (Gentle -7, Steep +3, no year term). On
Gentle, the other clans' bot skill in the brain (the profile plus what gm_people's skill trait adds
at tonight's gm_personality) above 82 counts half, the profile lowered to match, so no rival plays at
95+ (the full pro end) personality and all; yours and a trialist are left as they are. Career only
(BotProfile_Career.db): Quick play's styles (gm_botstyle's profiles) keep their full skill. Changing it changes what
comes next, never what's done. Kept in career extra "rivalSkill" (it was "rivals", the key rivalry.rs
uses: older saves are read from there, or from the journal's last League change).

## Your role (plan 9.3)
role.rs, brain (bot_ls_caller, bot_ls_you_kind), gm_scrim and gm_tactics; POST /:id/role {kind, pos,
caller}. Three separate things: running the clan (Captain, or Coach: your five are
bots and you watch or skip), your starting position (entry, AWPer, lurker, support, anchor: the brain
gives you a group of that kind in each plan; a plan without one, most T plays, gets you the part that
suits the position - the entry with the hit, an anchor or lurker off it, a support with two or more -
drawn among the parts that suit about as well, one you just played less likely: brain PartFit. Before
brain ls-120calls it was the biggest group every play, long A on dust2 most T rounds), and who calls
(you, or one of your four). A bot caller picks how plans finish, tells you your spot each round in
team chat ("you take long doors": a T part that waits on its way names that place) and calls
rotations on CT. In chat you suggest ("how about rush b": he may say no, by trust) or overrule ("lets
do rush b"). The record per round (gm_scrim "you", from the brain: yes as soon as you're on your part
- its end, a hold, or on its way past its first stops; no only when you had 20 s from his call, alive,
and weren't; a call a CT rotation took over first, or one you died before, isn't judged), suggestions,
taken, overrules; after the night he reacts (ignored 3+ times: annoyed; followed in most of 5+:
pleased; 2+ overrules: he remembers).

## Practice (plan 2.8)
knows.rs, brain (bot_ls_knows, bot_ls_dryrun), gm_scrim; POST /:id/practice {what: dryrun|spar,
style}. "Knows it" per player and plan, 0-100 (new plans 35, other clans' books 70); rises with
rounds run (dry run 6, scrim 5, match 3) and fades 2 a week for plans not run (not under 20). The
night's maps/career.knows goes to the brain: a plan less known throws further off and waits less at
its meetings. A dry run: no bot sees an enemy (bot_ls_dryrun), the plans walked as in a match. A
practice match is against a sparring clan playing a style (rush, awp, slow, fakes, plain, or as your
rival plays). Scrims leak: a clan you scrimmed or played learns where your T rounds go (knows::leak). gm_scrim's "rec" (meetings made and missed,
throws) is shown per plan after a night.

## The years (plan 9.2)
era.rs; POST /:id/finale {what: continue|new}. MR12 until winter 2004, MR15 after; aztec and dust
leave as nuke and train come in (2005 on); each new year veterans from 30 may retire (a farewell,
tryouts for yours, new talent for others) and the news says what changed. 2007's World Finals are
"the last Dallas"; when 2007 ends the legacy is written into the Hall of Fame (careers/hall.json,
GET /api/career/hall), then continue (endless years) or a new career with carry-overs (the world
code, a veteran, a little money, rivals who remember). World codes: a career's generated world
comes from its seed; a new career can start from another's code (GET /api/career/world).

## The overlay and calls (plan 8b)
overlay.rs (crate root), App.tsx (?overlay=1), gm_extras; POST /api/app/overlay {on?}. Our own
frameless always-on-top window (never anything in the game process) with the compact app (Play,
Bots, Career), at the screen's right edge, on every desktop (over CrossOver on a Mac). Opened from
the top bar, or from in the game: the overlay key (F9 unless changed in Settings › Overlay; the app
binds it in its own block of userconfig.cfg, never over a key the player uses), say /overlay, or any
key bound to `ls_overlay` (gm_extras writes data/gamemodes/lsoverlay/toggle.cmd, polled three times
a second). The key itself is an alias with this install's secret nonce that also echoes a line with
it into the game's console (qconsole.log, -condebug on Play and Join), so it works on servers that
aren't the game's own (co-op nights, a friend's); a server can't fake that line. The same press seen
both ways counts once; a request file older than a few seconds is dropped. Opening takes the focus
(the game lets go of the mouse) and puts the mouse on it; the key again, Esc, Alt+F4, a click in the
game or Back to game gives the game the focus back, then hides it. The host's first games say the
key once in chat (lsoverlay/hint.txt). Dragged by its bar, sized by its
corner, and it opens where it was. Windows true fullscreen hides it (the game minimizes): the overlay
says so once, with "Start the game borderless"; or the phone page. Calls during your night from the phone or the overlay
(CareerCalls): POST /:id/call {how: suggest|call, plan} goes to the game through the host's voice
channel as if said in chat.

## The coach: why a round went that way (plan 4)
coach.rs why; POST /:id/why {night, round}; WhyRound on Last result. Only what happened, by weight:
the opening duel and the trade, a man down early, the buys, the plans each side ran and how yours
went (meetings missed, grenades), a clutch, how it ended, and whether you went where your caller
sent you. Each reason is {key, args} for the page; with AI Conversation up, the coach phrases the
same facts in his own words (nothing added). Works fully without AI Conversation.

## The Locker room in the game (career/lockermem.rs)
What was said in the Locker room is remembered in real matches (the user, 2026-12-11). Small and
structured, in the career save (`talked`), never a transcript: one short line per moment.
- Kinds: promise (hold a spot, drop a gun, a start, "we win this one", carry, entry, jerseys), plan
  for a map ("rush b on inferno"), ask (slow down, push, play with the team, fix your game),
  argument, praise, joke, nickname. Bad ones (arguments, broken promises) fade after 3 weeks, good
  ones after 6; 6 per bot and person.
- From: written choices map to moments (`from_choice`, from story::answer, so a typed answer
  classified to a choice too); with AI Conversation, typed lines are read by precise rules first,
  the local model only for a line with a cue the rules can't place, its answer checked against the
  line (`read_typed`, `from_model`).
- A night: `career_talk.ini` (gm_botchat_locker.inc) has the 3 most relevant per bot and person
  tonight (open promises, plans and asks for this map first). The model gets them first in what the
  bot remembers (JSON `memory`, the trained prompt's `remembers:`); written lines
  (`botchat-locker.ini`) remind in the first rounds (3 a night), call out a hold promise broken twice
  and praise one kept three rounds. An ask he agreed to changes people_fixed.ini (slow down:
  aggression -15).
- The game checks "hold <spot>" (20 s into each CT round) and "drop <gun>" and writes
  `career_talk_result.txt`; after the night (`after_night` from finish_night) each moment for it is
  settled (kept/broken, worked/flopped, listened/ignored), he says so in #clan, a promise moves how
  he feels about you by one, and the Locker room's prompt quotes how it went.
- Privacy: the Locker room's person panel lists them with a forget per moment and per bot, Settings
  has Clear all (`GET /:id/talked`, `POST /:id/talked/forget {id?, who?}`, asks over MCP). Co-op:
  per person (a friend's are keyed by their player id, the game knows them by their game name);
  friends see and forget only their own (`/api/coop/friend/forget`).

## The files a night is played from
In the game folder: `BotProfile_Career.db` (each player tonight as `Career <name>`: Skill = 0.75 aim + 0.25 reflexes,
Aggression, Teamwork, guns, voice). In `addons/amxmodx/data/gamemodes`:
- `career_match.ini` (gm_scrim): `id kind maxrounds playall knife overtime side0 human team0 team1 bots0 bots1`
- `people_fixed.ini` (gm_people `[people]`): archetype, traits, temper from nerve (72+ chill, 55 and
  below tilty), playstyle from the position, and `aim= reflexes= aggression= teamwork= utility=`.
  gm_people sends `utility` to the brain (`ls_bot <i> utility <0-100>`): how often a player uses
  grenades and buys them, forgets a plan's throw, how far off they land, and looking away from his
  own flash go by it instead of skill, also in a match (bot_ls_match). Brain ls-120util and up;
  an older brain ignores it.
- `career_talk.ini` (gm_botchat): what was said in the Locker room (above); gm_botchat writes
  `career_talk_result.txt` back.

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
- gm_simrec: in your game (the app puts `simrec_career.ini` beside it) it records only a Career
  night, without the bots' trace; hidden servers record as always.
- gm_humanbots: a Career player sits in the bot style's skill range by aim (not by its name), and its
  reaction times scale with reflexes (50 as the style has them, 100 a third quicker).

## Crash or quit (career/crash.rs)
Every stop of a night is judged crash / quit / unknown and kept in the night's `stoplog` (and the
journal, `what: stop`, with the evidence); the page says it in plain words ("The game crashed. This
doesn't count as leaving. The night goes on from round 14.") and lists a night's stops on its card
and result. A crash never counts as leaving; leaving (disconnect, quit, closing the window, leaving
the server) does; unknown is let go once a night, a second unknown the same night counts.
- Evidence: gm_scrim's `end` in career_live.json ("left"/"shutdown" on a clean shutdown, "fatal"
  with the text from FM_Sys_Error); the app's watch of hl.exe (Windows: the exit code from a
  handle, the engine's Fatal Error box; Linux: /proc CoreDumping, a zombie's status, Proton's
  winedbg; macOS: CrossOver's winedbg); dumps written during the night (the brain's ls_crash log and
  crash files, WER AppCrash/AppHang, LocalDumps, Steam dumps, *.mdmp, /tmp/dumps, /var/crash,
  coredumpctl, macOS DiagnosticReports for wine); engine error lines in qconsole.log after the
  night's start (not typed `] echo` lines); `night-on.json` in the career folder (written at a
  night's start, gone at its end) with the app's session (an app run that never closed cleanly: the
  app crashed) and the boot time (a restart since; Windows' System log 41/6008/1074, the previous
  boot's journal, macOS's shutdown cause say planned or not); the hidden server's exit status,
  console and crash log (a skipped night never counts, but is told right).
- A hard kill (Task Manager, taskkill /F: exit 1; SIGKILL) with no dump, no fatal word and no log
  line is unknown: it looks like a crash that left nothing behind. An engine error line alone is
  never a crash (`echo` would fake it; a real fatal error is heard by the game DLL).

## The page (app/ui/src/views/career)
`Career.tsx`: first time (start a career), then This week (the nights, Play, tonight's five with
their numbers, their five), Locker room (an IRC client: channels, private messages, answers, who
someone is and what they remember), Last result (score, player of the match, round by round,
scoreboards, what it changed). Career is first in the sidebar; Play has "Continue your career".

## Testing
- Rust: `cargo test career` (save, night files and result, story, the new career, league, quick model,
  a whole season).
- Page: `npx playwright test -c tests/bots.config.ts career.spec.ts`; its fixtures come from real
  bench results: `LS_CAREER_RESULTS=<dir with scrim1.json, match1.json> cargo test career_ui_fixtures -- --ignored`.
- A night on a hidden server: `LS_CAREER_OUT=<dir> cargo test career_bench_files -- --ignored` writes
  the files; start Match mode with `+localinfo ls_career c-bench-<night>-1` and them in place. With
  no person there it's 4 of yours against their 5.

## Living world (careerux names)
events.rs. On screen the presets are **Focused / Lively / Full**; the saved ids stay `focused`,
`standard` and `full` (set_world also takes `lively` and saves `standard`), so old saves read as before.
Features: `site` is your clan site and the league forums, on at every level, Focused too (the Browser
always has them); `news` is fragwire.net and the forum's drama threads (Lively and Full); then hltv,
cups, burnout (Lively and Full) and claims, life, gear, transfers, pickup (Full). A switch per feature
overrides the preset. New career's request takes `world` and, from careerux, `level` (Match
simulation: quick, light, balanced, full, shown as "Every match").
