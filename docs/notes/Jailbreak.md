# Jailbreak agent notes

## What it is (branch jailbreak, brain ls-jail, 2026-12-01)
- **Rules: our own plugin, `plugins/scripting/gm_jail.sma` (GPL-3.0 like the rest).** No open-source
  Jailbreak fit: JailBreak Extreme (OciXCrom/JBExtreme, the best known) has no license in the repo
  or the file, custom models and sounds, and one 2000-line .sma; xUnkNx/jailbreak is Garry's Mod;
  the rest are server forks without licenses. The ruleset follows JailBreak Extreme's (warden,
  orders, rebels, freedays, last request); no code taken from it.
- Mode `jailbreak` (modes.ini, `jail_*` and `jb_*` map presets; `fun` keeps `fun_*` only),
  jailbreak.cfg / jailbreak.plugins.ini (gm_jail + gm_botnav), the app's lists (core modes, our
  plugins, the mode vote, Mods, Play's map prefixes, own-map modes, settings family `gm_jb_`, the
  health check's few-kills modes, Setup's basics, an icon, bot rating "ok"), the welcome page,
  gm_botfun/gm_humanbots (no idle or novelty fun), gm_botchat (steered: no stopping to type) and its
  `[jb_warden] [jb_order] [jb_obey] [jb_rebel]` lines, gm_pubserver's vote list, catalog
  `mode-jailbreak`.
- `bot_ls_mapio 2` (teleports only): the Fun mode's map I/O (1) sends bots to press buttons, open
  arenas and fetch guns on their own - here prisoners would open the cells and arm themselves.
  gm_jail reads the wiring itself (cell doors next to T spawns -> buttons, through managers and
  relays; multi_manager keys read at precache), and the guns, equip triggers and vents.
- Brain (ls-jail, one commit on ls24): `CCSBot::Attack` refuses a target the bot API says to leave
  alone. Before, ignore only worked in the enemy search: obeying prisoners avenged a rebel the
  guards shot (and knifed the guards), and bumps, flanks and shots got through too.

## How bots play it
- Warden bot: walks to the floor the cell button is reached from (a nav area within reach of the
  button, walkable from the guards' spawn, ladders included: gm_botnav's floods climb func_ladders
  when asked, `botnav_flood(slot, origin, 1)`) and presses it; one it can't reach is pressed "from
  the control room" after 20 s (40 s when the spot looked reachable). See "Round 2" for what kept
  jail_healbrake's warden off its control room ladder (two brain fixes).
  Then orders in turn: follow me (to an open place), stay, a game (race / boxing / go to), stay, go to.
- Guards: leave obeying prisoners alone (ignore), hunt rebels (an armed one first); take posts
  (gm_jb_posts 1, read each map: just outside the cell doors, the armories - the bunches of guns
  nearest the cells by the walk - and the first narrow way from the cell doors to the yard). The
  first guard watches the prisoners from 250-450 units off, on the side away from the warden; the
  others hold posts (armory first), and each changes post now and then (70-150 s, 1 in 5 swaps
  watcher and post). A posted guard leaves an unarmed rebel more than 1400 units off to whoever
  else is after it. A prisoner who walks up to a guard (within 220) gets watched and the guard steps
  back. gm_jb_posts 0: round the warden as before. A bot
  guard's shot at a non-rebel doesn't land (logged as blocked_hit) and the bot is told again to
  leave them alone.
- Doors: named doors only a button opens - the cells, hatches - are `ls_mode block`ed while shut
  (jail_rehab: prisoners chased the warden up the cage ladder, under a shut hatch). Doors in the way
  that a button by them opens: a guard bot next to one presses its button (jail_xgames' CT spawn door).
- Cell doors that shut by themselves (jail_rehab: wait 60, prisoners shut back in) are kept open:
  CBaseToggle m_flWait found by the map's own value, set to -1.
- Prisoners: react 0.6-2.5 s (+1 s tilty) and do as told (stay: frozen; follow a bot warden: to
  where it's leading; follow a person: after them; go to / race: the ring; boxing: a random
  prisoner, knives). Rebel chance a round 12% x gm_jb_rebels x temper (tilty 1.8, chill 0.6) x ego
  (show-off 1.3) x warmth (cold 1.3, warm 0.7) x mood (toxic 1.8, friendly 0.5) x gm_personality,
  x0.4 on a freeday, max 60%. Plans: a vent (only for one with a vent in its own cell, half the
  time), a gun (50%), a knife in a guard (25%; tilty 45%, chill 12%), a fake wall to hide behind or
  a run far from the guards. A plan waits for its moment once its time comes: no guard looking its
  way within 1100 (a stab: the guard's back to it) and none within 450, or its patience runs out
  (tilty 20 s, 45 s, chill 70 s; then a tilty one goes, the rest go 1 in 3 or drop it -
  `plan_dropped`). Guns: armoury spots, equip triggers (only ones whose game_player_equip hands
  out a gun), buttons whose wiring reaches such an equip (pressed: the presser gets the guns), a
  dead guard's dropped gun (weaponbox) - nearest by the walk (ladders too), +1200 for a spot a
  guard stands within 500 of, within 3500. Vents: knifed open (not with a guard within 150), then
  through it ducking (the brain links the floors either side once it breaks), then hide or run.
  Fake walls: a func_illusionary that looks solid, standing up and thin, the nav's floor running
  through it; the side further from the cells is a hiding place. Sneaking off with a knife (gun,
  vent, run, hide) a rebel leaves guards alone till they shoot at it. One made a rebel without a
  plan (didn't follow, lost the race) goes for a gun within 1500 or runs/hides, unless it's tilty
  or 3 in 10 (then it fights). `gm_jb_test_plan 1-5` forces a plan kind for tests.
- Last request: bot picks knife 35 / deagle 30 / scout 20 / shotgun 15 against the nearest guard.

## Maps (catalog/funmaps.json; GameBanana, md5 checked, every file whole)
- Pinned: jb_oasis (90239/295402), jail_rehab (89941/319688), jail_healbrake (89652/320276),
  jail_xgames (90102/294775).
- Ready but not pinned, for the user to listen first: jb_snow (90275/313370) and jb_temple
  (90285/300875) ship 5-6 music clips of unknown origin. jb_snow's wad key names 3 wads it doesn't
  ship, but all its textures are inside the map.
- Rejected: jail_assault, jail_darkover, jail_guetta, jail_teknosmanli (missing sounds, some
  commercial songs), jb_flyhigh (sounds in the wrong folder, commercial music), jail_mafia_csbr
  (missing wads, CoD textures, Mafia 2 / Elvis), jail_xmf (a remake of someone else's map),
  jail_pyramid (not a cell-block layout).
- Nav learn (Linux bench, normal learn with map I/O): rehab 105 s, healbrake 115 s, xgames 315 s,
  snow 595 s, temple 796 s, oasis 2287 s (4666 areas; the 1500 s default timed out once).

## Sims (Linux bench, copy of server A, ls-jail brain, 12 bots, 600 s a map, first freeday off)
Final build (c3-c5; jail_rehab once more with day 1 a freeday), 10 min each:

| Map | Cells: warden pressed / control-room fallback | Orders | Still obeying at each order's end | Rebels (caught) | Freekills | Bot shots at non-rebels blocked | World deaths |
|---|---|---|---|---|---|---|---|
| jb_snow | 2 / 0 | 25 | 90/96 | 9 (9) | 0 | 3 | 0 |
| jail_rehab | 2 / 0 | 27 | 115/119 | 6 (6) | 0 | 2 | 0 |
| jail_xgames | 2 / 0 | 26 | 115/123 | 10 (10) | 0 | 0 | 0 |
| jb_oasis | 2 / 0 | 24 | 94/107 | 10 (10) | 0 | 8 | 0 |
| jb_temple | 1 / 1 | 25 | 88/99 | 8 (7) | 0 | 2 | 0 |
| jail_healbrake | 0 / 2 | 26 | 105/118 | 6 (4) | 0 | 1 | 1 |
| jail_rehab (freeday day 1) | 2 / 0 | 10 | 48/52 | 5 (5) | 0 | 1 | 1 |
| total | 11 / 3 | 163 | 655/714 (92%) | 54 (51) | 0 | 17 | 2 |

- Rebels by reason (final set): hit a guard 17, lost the race 16, didn't follow 12, didn't go 3,
  moved off 3. Rebels caught 5-19 s after they're marked (mean by map). Bot plans that round: gun 7,
  stab 5, vent 4, run 2 - no gun picked up, no vent broken (they're caught or marked first).
- Games: 18 races, 12 boxing rounds. Rounds mostly run the full 6 minutes and the guards win on time:
  obeying prisoners aren't killed.
- Last requests: 12 across all runs (earlier builds and the person-warden run): prisoner won 6, guard
  won 5-6 (logged as "the round ended" before the fix in the last commit), 1 cut by the round's end.
- Person as warden (rehab, orders through `jb_order` as the menu gives them, the bot warden's own
  orders off): 19 orders, 90/94 obeyed, 2 races, 2 boxing, 6 rebels all caught, 2 last requests.
- Before the brain fix, obeying prisoners "hit a guard" right after a rebel was shot (avenging);
  before the follow/door fixes, all prisoners on jail_rehab were rebels for not following (stuck
  under the hatch) and jail_xgames' guards were shut in their spawn (door with a button).

## Round 2 (branch jailbreak2, brain ls-jail2, 2026-12-01): the three weak spots
Same bench, its own server (~/sim/JB, port 27240), 12 bots, 600 s a map, first freeday off. Before =
the ls24 brain + main's gm_jail; after = ls-jail2 + jailbreak2. Two runs of each per map (24 runs).
jail_healbrake / jb_temple / jail_rehab's first after-runs were thrown out (a build before the
cell-door and guard fixes below) and run again.

| Map | Warden pressed / all opens | Still obeying at each order's end | Rebels (caught) | Freekills | Guards killed | Guns picked up |
|---|---|---|---|---|---|---|
| jail_healbrake | 0/4 -> 4/4 | 244/264 92% -> 247/269 92% | 10 (8) -> 13 (12) | 0 -> 0 | 3 -> 2 | 1 -> 3 |
| jb_temple | 4/4 -> 3/4 | 176/313 56% -> 279/292 96% | 17 (5) -> 12 (12) | 0 -> 0 | 1 -> 2 | 2 -> 3 |
| jail_rehab | 2/4 -> 4/4 | 225/234 96% -> 312/322 97% | 18 (18) -> 12 (12) | 0 -> 0 | 3 -> 1 | 0 -> 1 |
| jail_xgames | 6/6 -> 4/4 | 205/244 84% -> 181/188 96% | 30 (23) -> 14 (14) | 0 -> 0 | 10 -> 1 | 6 -> 1 |
| jb_snow | 3/4 -> 4/4 | 262/277 95% -> 231/245 94% | 19 (18) -> 21 (21) | 0 -> 0 | 5 -> 1 | 3 -> 6 |
| jb_oasis | 4/5 -> 3/4 | 215/236 91% -> 221/246 90% | 24 (19) -> 19 (17) | 0 -> 0 | 3 -> 3 | 1 -> 3 |
| total | 19/27 -> 22/24 | 1327/1568 85% -> 1471/1562 94% | 118 (91, 77%) -> 91 (88, 97%) | 0 -> 0 | 25 -> 10 | 13 -> 17 |

(Cells opened by the warden's press against all opens; the rest by the 60 s auto-open or the 20-40 s
"control room" fallback. Rounds the prisoners won - every guard dead - 6 of 16 before, 1 of 13
after; the rest the guards won on time.)

- **Control room up a ladder (jail_healbrake), brain:** two things kept the warden off it. The
  ladder sits on a 2-unit func_wall with the room's hollow underside behind that wall, and
  BuildLadders' one-way trace faced it into the wall: its foot and top were found on the wrong side
  (no top area for climbing). It now traces level both ways at 1/4, 1/2 and 3/4 of its height and
  faces it away from the side blocked at once. And `ls_mode block` (the shut cells) made every nav
  area touching a door's box a no-go: healbrake's cell block corridor (one big area along the cells)
  was the only way to the ladder. Now only the doorway's own areas are no-go and the walk between
  two areas is cut where the line between their middles crosses the door's box
  (`LsModeBlockCrossed`). Found with a temporary path probe: the nav path existed, the bot's path
  cost refused `155 -> 9` (the corridor). healbrake: the warden presses after 11-19 s, 4/4.
  gm_botnav's floods climb ladders when asked, so gm_jail's "where it's pressed from" sees the room.
- **jb_temple's 56% obey (before) was shut-in prisoners:** it has two cell floors, each with its own
  button; a warden's press opened only the lower one, the upper prisoners stayed shut in and were
  marked for not following (and couldn't be caught). Every cell door is now opened 3 s after the
  cells open however they opened (the old "doors themselves" pass ran only for the menu/auto open).
- **Guards (posts):** time near the warden (within 400, sampled every 10 s, guards not hunting), on
  jail_rehab, jb_snow and jail_healbrake: gm_jb_posts 0 26% (900 units off on average) -> posts 10%
  (1400 off); 38-50% of samples at their post or watching the prisoners within 700. First try had
  lone guards knifed from behind and their dropped rifles turning rounds (jail_rehab: all guards
  dead in 2 of 3 rounds): a guard now watches a prisoner who walks up and steps back, and an armed
  rebel is everyone's first target. Guards killed 25 -> 10.
- **Rebels:** gun plans paid off 10 times in 12 runs (before: 1 in 12; the other 12 guns before were
  a dead guard's rifle picked up in a fight) - armoury spots on jb_snow/jb_oasis/jb_temple, the
  CT armory on jail_rehab (a gun button pressed once), dropped rifles by "caught out" rebels.
  Catch rate went up (77% -> 97%): a rebel now sneaks (doesn't knife the guards on the way) and
  isn't left uncatchable in a shut cell. Plans dropped for want of a moment: 0 in the measured runs
  (the patience runs out about when the guards look away). Vents and fake walls are rare by design
  (a vent plan needs a prisoner in a cell with one; fake walls the nav walks through: jb_temple 4,
  the others none): in the measured after-runs, 1 rebel
  reached a fake wall's far side (jb_temple), none went through a vent. Forced (gm_jb_test_plan,
  gm_jb_rebels 400, 300 s): jb_temple's cell vent knifed open and crawled through (broken -> through
  in 1.5 s, the brain's new link); on jail_healbrake and jb_snow the plans came after the cells
  opened, with no vent in sight, and turned into runs. jb_temple's fake walls are 3000+ units from the
  cells: 1 of 4 forced secret plans got there, the rest were marked "moved off" on the way.

## Round 3 (branch jailbreak3, 2026-12-01/02): rounds like real Jailbreak servers
No brain change (the ls24 brain, ~/sim/jbdl/cs-j2c.so on the bench). All in gm_jail.sma; every piece
has a cvar to turn it off (jailbreak.cfg lists them).

- **Warden games that put prisoners out** (`gm_jb_games`): Simon Says (a call every 2-5 s, 3 s to do
  it; with "Simon says" everyone must, without it nobody may; crouch / stand up / jump; nobody out
  after 4-6 calls (3-4 when time's short): "the last one to jump is out"), red light green light (walk to the ring on green;
  walking (90 u/s, two checks half a second apart) from 0.9 s after "red" is out; in the ring is safe; over at a third out; the last in, or the
  furthest off at 75 s, is out), last to react ("get ready", 3.5-7 s, then crouch or jump: the slowest
  is out), hide and seek (guards frozen with a black screen 25 s, then seek 35 s: a guard looking
  your way within 800 units with nothing between finds you), plus race and boxing. Losers are KOS;
  the guards shoot them. A game never puts out the last prisoner doing as told (he's the round's
  last request), stops at a third of the players out (Simon, hide), and stops when the last request
  starts or the round ends. Calls are big on the HUD and in chat; the presses are read from every
  player's commands (FM_CmdStart: when crouch, stand and jump were pressed), bots' too.
- **Bots play the games:** a reaction of 0.35-1.0 s (+0.2 cool head, -0.1 hothead, 1 in 12 slow by
  0.6-1.4 s); a Simon call missed 2.5% (hothead 5%); a plain call done anyway 6% (hothead 11%, cool
  head 3%, show-off +2%, toxic lobby +2%); stopping on red 0.25-0.7 s, a slip (0.9-1.5 s) 7% (hothead
  12%, cool head 4%); hiding: a random walkable spot away from the guards and the other hiders, a nook
  or a fake wall's far side scored up, a hothead picks less carefully. In Simon and react a playing
  bot's crouch and jump are the game's only (the brain's own are held back), so its mistakes are the
  ones above. A loser takes it (stands; cool head 60%, hothead 20%), runs (a gun close by 1 in 3) or
  fights.
- **The bot warden** leads them out (follow), then a game, a stay or go-to, a game...; picks by map
  fit (Simon 24, react 16, race 16 with spots, red light 16 with a spot 600-1600 off on the same
  floor, boxing 8-12 with 3+, hide and seek 6 + spots/3 + 3 per fake wall on a mesh with 8+ spots;
  a show-off likes Simon, a hothead boxing), never the last game again if there's another, none
  played the previous `gm_jb_game_streak` (3) rounds. It stands in front of the prisoners for Simon
  and react, at the finish for red light. Games 5-9 s apart (half the time a 6-10 s stay or, 1 in 5,
  a go-to between). The round's last 150 s with 3+ still in: games back to back (3-5 s) and they
  stop at half out instead of a third - rounds end in a last request, as on a server. With 4 or fewer
  left (or time short) it leans to the games that surely put one out (react x2, race x1.5, Simon /2,
  hide and seek /3).
- **Last requests** (`gm_jb_lr_types`): shot for shot (one round handed over each shot, 12 s a turn),
  gun toss (a deagle with a dud round; drop it - a bot faces the most open of 8 ways and aims near
  45 degrees up, a cool head closer to it; the furthest landing from where it was thrown gets a loaded
  deagle, 25 s to use it), no-scope (scout, right click and zoom blocked), dodgeball (HE only, no
  knife, 50 HP, refilled; a bot throws every 2.5-4 s within 1100), Russian roulette (one live chamber of six,
  turns alternate, a pull at the other; a person who doesn't pull in 10 s has it pulled), race (to a
  ring about as far from both, 3 s frozen countdown, first within 130 wins), with knife, deagle,
  scout and shotgun. In a duel only its own weapon hurts. A bot prisoner picks by temper (hothead:
  knife, dodgeball, roulette; cool head: shot for shot, no-scope, toss; show-off +6 for no-scope,
  toss, race). A warden in a duel no longer runs warden errands (before, its ignore list left the
  duel prisoner alone).
- **Guards escort** (`gm_jb_escort`): one guard in three keeps a watch post (cell doors, the first
  narrow way to the yard - never the armory; with 2 guards none), the rest stand on the warden's
  side of the obeying prisoners, the k-th either side of him in turn, 35 degrees apart, 300-600 units
  off (spread + 250), looking at them (prio 92). Before the cells open: by the cell doors. Who's posted
  turns over every 110 s. Round 2's safety stays: step back from a prisoner walking up; an armed
  KOS prisoner first.
- **Wider KOS, with a warning** (`gm_jb_warn`, `gm_jb_restricted`): disobeying (left the cells,
  moved off, didn't follow, didn't go) gets a chat + HUD warning first (once an order; the stay spot
  moves to where they are, a bot is sent again), KOS if it goes on 6 s more. Restricted areas read
  from the map: the armory (guns laid out or handed out in bunches of 500: near a CT spawn or 3+
  together; radius members + 120, 150-400) and the control room (the cell button's press spot when
  the button is 500+ from every T spawn and 350+ from the cell doors; radius 200); never over the
  cells; the orders' spots inside one are dropped, and prisoner bots' paths go round them (an avoid
  area, cost 8, T bots: a gun plan's goal inside still gets reached). In one: a warning and 5 s (a
  bot steps out), a second time 3 s. Breaking any breakable but the cells is KOS at once; a prisoner
  bot doing as told can't break one (the brain knifed vents in its way: 7 of 10 vent KOS in the first
  measured pass were bots with no plan, 11-16 s into the round) - one on a plan of its own can.
- **Auto-freedays** (`gm_jb_auto_fd`): the warden dies after the cells open: a guard has
  `gm_jb_takeover` (10) s to take over (a guard bot steps up 40%, show-off +20, cool head -10), else
  a freeday; no orders `gm_jb_order_deadline` (60) s after the cells open: a freeday.
- **Special days** (`gm_jb_special`, at most `gm_jb_special_max` 2 a map; a bot warden picks one
  `gm_jb_special_chance` 10% of days from day 2, before the cells open; a person from the menu):
  warday (cells open, the guards fall back to the spot furthest from the cells and hold it; 12 s later
  every prisoner gets a pistol and is KOS) and hide and
  seek day (60 s to hide, then the guards hunt till the round ends; found is KOS; the last one gets a
  last request).
- **Text:** every player-facing sentence is a `JB_` key in data/lang/loner_<lang>.txt (on i18n the
  TX table became those keys; ORDER_KEY / DUEL_KEY name orders and duels). Reasons stay English in the
  code and the log; `why_key()` maps them to keys. List: docs/notes/I18N-plugins.md, "Jailbreak round 3".
- Tests: `gm_jb_test_game <order>` (6 race .. 11 hide), `gm_jb_test_lr <duel+1>`,
  `gm_jb_test_special 1|2`, `jb_lastone`, `jb_killwarden` (server commands).

### Round 3 numbers (a Linux test machine, ~/sim/JB port 27240, 12 bots, first freeday off)
Before = main's gm_jail (round 2), 1 run x 1500 s a map (26 days); after = jailbreak3, 2 runs x 1200 s a
map (41 days; the second and third passes - the first pass was the build being tuned; jail_rehab's
third run predates the vent fix). Both on the same brain (cs-j2c.so = ls24's Jailbreak work).
Analyzers: ~/sim/jb3an.py, ~/sim/jb3table.py on the bench (results in ~/sim/jb3res).

| Map | Days | Days ending in a last request | Games a day | Obey | Freekills | KOS kills: disobey / game / vent+area / hit+gun | Guards near the warden | Round (s) | Won guards / prisoners |
|---|---|---|---|---|---|---|---|---|---|
| jb_oasis | 5 -> 6 | 0% -> 67% | 1.4 -> 6.7 | 91% -> 99% | 0 -> 0 | 11/6/0/2 -> 0/44/8/1 | 5% -> 15% | 280 -> 314 | 3/2 -> 6/0 |
| jail_rehab | 4 -> 7 | 0% -> 57% | 2.8 -> 5.7 | 93% -> 99% | 0 -> 0 | 8/8/0/3 -> 0/40/0/7 | 4% -> 20% | 360 -> 273 | 4/0 -> 6/1 |
| jail_healbrake | 5 -> 7 | 20% -> 29% | 2.2 -> 5.9 | 87% -> 99% | 0 -> 0 | 4/5/0/4 -> 2/37/1/4 | 15% -> 25% | 270 -> 250 | 3/2 -> 4/3 |
| jail_xgames | 4 -> 7 | 0% -> 86% | 3.0 -> 5.9 | 95% -> 100% | 0 -> 0 | 4/8/0/1 -> 1/43/1/5 | 6% -> 19% | 360 -> 268 | 4/0 -> 5/2 |
| jb_snow | 4 -> 8 | 25% -> 62% | 3.5 -> 5.2 | 95% -> 100% | 0 -> 0 | 6/10/0/4 -> 0/46/4/7 | 10% -> 21% | 345 -> 221 | 4/0 -> 6/2 |
| jb_temple | 4 -> 6 | 0% -> 100% | 2.8 -> 6.3 | 90% -> 100% | 0 -> 0 | 14/7/0/2 -> 0/39/6/6 | 8% -> 22% | 302 -> 309 | 3/1 -> 3/3 |
| total | 26 -> 41 | 8% -> 66% | 2.5 -> 5.9 | 92% -> 99% | 0 -> 0 | 47/44/0/16 -> 3/249/20/30 | 7% -> 20% | 316 -> 269 | 21/5 -> 30/11 |

(Obey: prisoners still in at each stay/follow/go-to/race's end; after, game losers aren't counted as
disobeying - raw 94%. Before, the race's loser counted. "Near the warden": within 400, every 10 s,
guards not hunting.)

- Games, after: react 53, Simon 45, red light 44, race 40, hide and seek 31, boxing 29; out of them:
  Simon 63, hide and seek 56, react 51, red light 43, race 38 (boxing's are its deaths). Before: race 47,
  boxing 19 (the only two).
- Last requests, after: knife 8, deagle 7, shot for shot 7, dodgeball 6, gun toss 5, shotgun 4,
  scout 4, no-scope 3, roulette 3 (the race duel only in the tuning pass, 2 of 21) - won 23 prisoner /
  23 guard. Before: 4 in 26 days.
- KOS from warnings: 44 disobedience warnings and 43 restricted-area warnings gave 3 disobedience and
  3 area KOS kills. Vents: 17 KOS kills (gun and vent plans, and before the fix bots doing as told).
- Guards: 98% of samples escorting (the rest at a post: 2-3 guards on these maps, so mostly none),
  56% within 700 of the prisoners; near the warden (400) 7% -> 20% - the warden stands at the finish or
  in front of the prisoners, the escort on their side 300-600 off. Bot shots that hit a non-KOS
  prisoner and were stopped: 60 -> 150 (more KOS shot in a crowd); freekills stay 0.
- Auto-freedays: 6 (the warden died and nobody took over); none for want of orders (bot wardens give
  them). Special days: 3 hide and seek, 1 warday in 41 days (at most 2 a map).
- Rounds the prisoners won 5 -> 11 of 26 -> 41 (guards killed 23 -> 38): rebels with only 2-3 guards.
- Function checks (forced): every duel kind (jb_lastone + gm_jb_test_lr); Simon, red light, hide and
  seek, warday, hide and seek day (gm_jb_test_game / _special); the takeover (jb_killwarden: a guard bot
  took over after 6.5 s).

## Weak / open
- Round 3: hide and seek's "found" is the plugin's look (a guard's view cone, 800 units, a clear
  line), not the brain's sight; bots aim grenades poorly in dodgeball (50 HP, a timeout goes to the one
  hurt less); the race duel is rarely picked; Simon with 2-4 bots rarely puts one out (the warden
  leans to react and race then); people-only paths (the order deadline's freeday, the menus' games and
  special days, a person's Simon presses) were checked in code, not played; warday balance seen once
  in the measured runs; area detection is a heuristic (jb_oasis: 4 armories and a control room).
- Vents and secret ways are rare in normal play (see Round 2); most maps have no fake wall the nav
  walks through (jail_xgames, jail_healbrake, jail_rehab, jb_snow: none found), jb_temple's are far
  from the cells (a hide plan there is usually marked "moved off" on the way), and a vent only matters to the prisoner whose cell has one. A vent high in a wall
  (jb_oasis' are 32 units up) gets no nav link when broken (the brain links only floor-level ones
  and floor grates).
- jb_temple: 1 of 4 opens after was the 40 s fallback (the warden didn't get to the lower button
  in time once); jb_oasis the same once.
- Rounds are long (6 min, guards win on time) with few kills - normal for Jailbreak; the health
  check counts it among the few-kills modes.
- Only the bot API's stand-ins for a press: the warden's press and a guard's door button are
  `dllfunc Use` once the bot stands within reach and looks at it.
- A sim glitch, not this mode: after a server was killed mid-map, the next start on that folder came
  up in classic (gamemodes' crash fallback?) once.
- jb_oasis takes ~38 min to learn (4666 areas); the default 1500 s learn timeout ran out once.
