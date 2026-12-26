# Tactics: plans bots carry out (1.2.0)

A person makes plans per map; bots carry them out. No plans on a map (or `bot_ls_plans 0`): nothing changes.

## The file: maps/<map>.lsp (game folder, next to the nav and hints)
One line a thing; `name=` takes the rest of the line. Unknown kinds and settings are skipped, bad lines
skipped and logged. Both the app (plans, books) and the game (`/savethrow`: throw lines) write it, each
re-reading it first and keeping the other's lines.

    lsp 1
    throw id=1 kind=flash|smoke|he at=x,y,z view=pitch,yaw vel=x,y,z pv=x,y,z land=x,y,z how=stand|duck|jump|run name=Mid doors
    plan <side> [settings] name=Long split
    group <1-16> [settings] name=Long
    who name=Nap                           a bot by name for the group before it
    stop x y z [settings]                  the first is where the group sets off from
    post x y z [yaw=]                      the group's spots once the bomb's down (Ts hold them; CTs meet there, then go)
    finish name=A split                    0-6: the plan is an early part, the caller then picks one
    else name=B rush                       the plan for past its deadline
    if awp|died=2|kills=1|contact|quiet=50 [at=x,y,z] name=B rush      found out (within 900 units of there): the rest of the round by that plan
    book <side> order|mix                  the playbook: how its gun rounds go
    book <side> pistol|won|lost|gun|slump|last [name=Long split]      (no name: a round of normal play)
    replace both                           the file's plans replace the built-in book on both sides (no line: only on their sides)

Everything in brackets is optional; a plan from the mockup needs only `when`, `often`, `do` and `throw`.

| Line | Setting | Values (default first) |
|---|---|---|
| plan | side | `t`, `ct`; any other word is another mode's side: left alone by the brain, kept by the app |
| | when, often | `any` `pistol` `broke`; `normal` `rarely` `often` `never` (only called, a finish, or in the book) |
| | modes | mode ids, commas (none: any normal mode) |
| | min | fewest on the team, people too, to pick it (2; 1 for a one-man plan) |
| | size | what it's drawn for (the app's; the brain adds up the groups) |
| | extras | more bots than jobs: `big` (T), `even` (CT), `free`, or a group `1`-`4` |
| | buy | none, `save`, `force` |
| | deadline | seconds into the round; not on its way in by then: `else`, or a `finish`, or it's dropped |
| | limit | times a half |
| | hit, hits | a site (`x,y,z`, the nearest is meant) the last three rounds were about; in how many (2): only picked then, and three times as likely |
| group | for | `any` `awp` `entry` `support` `lurk` `bomb` `caller` `anchor` `rotator` (the best there is) |
| | pri, need | 1-9 (5; 1 goes first when short); `need=1`: never left empty, passed on if its bot dies |
| | gun | `any` `awp` `rifle` `smg` `cheap` `save` |
| | move, knife | `walk`; `knife=1` (till they meet someone) |
| | job | `entry` `trade` `flank` `bait` `alive` (sets who leaves first) |
| | rotate | `never` |
| stop | do | `go`, `wait`, `hold` (a word it doesn't know: go) |
| | for, until, group | a wait or hold: seconds; seconds into the round; a wait for one group (1-4). A plain wait: everyone |
| | or | ends a wait early: `contact`, `kill`, `smoke`, commas. A person's "go" always does |
| | throw | up to three: `flash` `smoke` `he` `#<saved throw id>`, commas |
| | on | `contact`: the throw is kept for the first sign of them (at a hold) |
| | yaw | which way to look holding it (worked out when left out) |

Groups set off so they reach their first plain `wait` together: the one with the shorter walk leaves later (up to 20 s). A group holding a stop takes a crossfire: spots within 450 of the stop that see the way in, partners 200-400 apart,
onto it from angles 30+ degrees apart and in each other's sight; the first there picks its spot together with one
for its partner and keeps that for the next of its group; a holder for another group counts as a partner when the
spot sees where he looks (the stop itself for the first when the stop has a `yaw`). Log: `LS_PLAN crossfire`.
A stop a bot gets no nearer to in 15 s is given up by that bot that round (`skip ... (gave up on it)`); only one the
nav has no way to, from where it stands or from its side's spawn, is passed over for the rest of the map.

Timing the preview should match: a throw goes on arrival (1-2 s, standing), except a flash or HE at a plain
`wait`, which goes when everyone's ready; a hold that isn't the last stop is 15 s unless `for` says; a meeting gives
up after the furthest one's walk plus 5 s (6-30 s); no wait on the last stop.

Limits: 64 plans, 4 groups, 12 stops, 8 ifs, 64 throws, 32 book lines a side, names 40 bytes, 256 KB. An unknown
plan name in a book or finish is ignored. Unknown settings and lines are skipped here and kept by the app.

### Modes
The app ships a plan book for some of these modes' maps (app/src-tauri/src/tools/tactics/modebooks/, each A/B tested
as below): hns_floppytown (hiders "Spread roofs", seekers "Two up top"), hns_2k12 (seekers "South sweep"), jail_rehab
(prisoners "Armory break") and br_valley (squads "Spread drops"); bb_aztec's builders book ("West base") went in 2.0.1 - the same base every round, no gain in the A/B test below. hns_floppytown's two
together, as shipped (2026-12-12, PC, c10 brain, 10 bots, timescale 2, 40-minute arms side by side, 2 each): seekers 44% +- 6
(64 rounds) against 57% +- 6 (68) with no book; falls to death 0.05 a round. Setup writes each
beside the map as `maps/<map>.mode.lsp` (core-configs, in the core's hash, so updates bring new versions); gm_tactics
sets `bot_ls_plans_fallback mode` on a map that has one, and the brain plays it on each side `maps/<map>.lsp` has no
plans for: a person's own Tactics for a side always win on that side (making plans for a side in Tactics replaces the
book there; deleting them brings it back), and with `replace both` on both sides. The Tactics page shows the built-in
book read-only (Built in, below).

### Own plans and the built-in book, a side at a time (2.0)
The brain (cs_bot_ls_plans.cpp ReadFile, branch ls-perside) reads `bot_ls_plans_file`'s file when it's set (Career,
Practice: read only, nothing added), else the map's own `maps/<map>.lsp`, a side at a time:
- The own file has a `plan` or `book` line for a side (`t`, `ct` or a mode's word for one: hiders, seekers...): that side
  plays only the person's plans, book lines and hand-offs.
- A side it has none for plays the fallback book's (`bot_ls_plans_fallback`: era, era-main or mode), appended after the
  person's file: only that side's `plan` lines with everything under them (group, stop, post, who, finish, else, if)
  and its `book` lines. Names are looked up within a side (P::Find), so a book line or a finish/else/if never reaches
  from one source into the other within a side. The book's throw lines come too (the shipped books have none; a throw
  id both have is the person's). The 128-plan cap is a side's.
- `replace both` (the Tactics page's "Your plans replace: Both sides") and plans in the file: the file alone, on both
  sides, as every file before 2.0; a side without plans of the person's plays plain bots. No line, or `replace sides`:
  the per-side rule. The last `replace` line says. Older brains and apps leave the line alone and keep it.
- A file with only `/savethrow` throws (no plan or book line): the whole book on both sides with the person's throws,
  as before.
- Log: `LS_PLAN file map= t=own|book(<fallback>)|file|none ct=...` and the console line `tactics for <map>: T plays ...,
  CT plays ...` whenever the plans are read again; `ls_plan list` prints `Plans from: T ..., CT ...`.
- gm_tactics' call matching (side_plans) follows it: the side's own plans, else the book's unless the file says
  `replace both`.

A plan with no `modes` is for normal rounds (Classic, Match, War3, SuperHero, Pistols, Deagle, AWP, Scoutz, and
Studio modes) with a bomb or hostages to play for. A mode that plays its own way uses only plans that name it, as posts: the mode's own
fights, revives and errands come first.

| `modes=` | side (its own word or `ct`) | stops that mean something | state |
|---|---|---|---|
| `laststand` | `defenders` | go, wait, hold | works: posts reached, as many waves held as without (two runs) |
| `jailbreak` | `guards` | go, wait, hold (the warden's orders come first) | guards reach their posts, a minute or two in; whether it hurts the mode isn't known yet |
| `jailbreak` | `prisoners` (or `t`) | a breakout: go, `wait` (for the group, 20 s at most), `hold` (`for`); the part done, they're rebels like any other. gm_jail moves them | works (2026-12-11, jail_rehab, 14 bots, PC): an "armory break" plan, 2 groups - 87% of the parts reached a stop (268 of 308); prisoners won 9 of 28 rounds (32% +- 9) against 6 of 55 (11% +- 4) without a plan, guards killed 2.25 a round against 1.13. A stop with no way to it is left after 45 s (a plan to the guards' armory: 2.7 guards killed a round with that, 1.7 without) |
| `basebuilder` | `builders` (or `ct`) | the last stop of the first builder's part is where the base goes (the nearest of the bases found, within 900). gm_botbuild waits up to 2 s into the build for the plan | works (2026-12-11, bb_aztec, 10 bots, gm_botbuild_adapt 0, bb_bot_damage 2.5): the plan's base was built in all 35 rounds; builders won 20 of 35 (57% +- 8) against 17 of 35 (49% +- 8) without a plan - both in the 40-60% band. The plan's base was walled shut less often (6 of 35 against 29 of 36: its spot has more openings) |
| `hns` | `seekers`, `hiders` | seekers: `go` sweeps the hiding spots within 700 of the stop, `hold` blocks there (`for`, or `until` = seconds after the seekers are let out), `wait` waits for its group (pairs). Hiders: hide round their part's last stop, and run along their part's stops when found | works (a plan layer: the brain picks and assigns, ls_plan route; hidenseek.sma moves the bots). 2026-12-11 round 3, after gm_botnav's ladders (bots go up and down them) and the hiders' and seekers' fixes, PC, 10 bots, 40-minute arms side by side, 2 each: hns_floppytown no plan seekers 48% +- 6 (66 rounds), hiders' plan ("Spread roofs") 39% +- 6 (61) - helps the hiders; hns_2k12 no plan 34% +- 6 (58), hiders' plan ("Spread out") 23% +- 6 (56). Seekers' plans, with plan seekers drawing the climb like the rest (hns_bot_plan_climb_chase -1): floppytown "Two up top" 55% +- 6 (64) against 42% without, 2k12 "Sweep" 32% +- 6 (59) against 50% (its book sends seekers north, where few hide) - replaced by "South sweep" (app/src-tauri/src/tools/tactics/modebooks/hns_2k12.lsp: ground first in the south room and west strip, then up the two south ladders where the hiders are): 34% +- 6 (58) against 34% +- 6 (56) side by side, floppytown re-checked 52% +- 9 (31) against 45% +- 9 (31); plan seekers' climb 33/40 gave 71/75% on floppytown and 38/50% on 2k12. Falls to death 0.0-0.26 a round in every arm (2.30 before). Plan hiders hide within 700 of their part's last stop 54-68% of the time. 2026-12-12, after gm_botnav's hold fix (held hiders keep still): hns_2k12 seekers with "South sweep" fell to 11% +- 4 - hiders now hold on the lower floor, the hiders' spawn floors and the upper corridor, which only ladders reach. A seekers' plan can set `climb=` (0-100) on its plan line: the share of its seekers that go up ladders this round (hidenseek.sma reads it from the file the brain plays; the cvar hns_bot_plan_climb_chase, when not -1, wins). "South sweep" now sends its climbers over those floors and has `climb=40` (c10 brain, 10 bots, 40-minute arms side by side, 2 each): the new stops alone 29% +- 6 (56 rounds), with climb 40 41% +- 6 (58), 60 38% +- 6 (58); as shipped (climb=40 read from the book) 35% +- 6 (57); falls to death 0.02-0.07 a round. floppytown (no climb=) 48% +- 6 (66) and 51% +- 6 (70) |
| `br_squads`, `br_duo`, `br` | `squads` (or `t`/`ct`, as the Tactics editor makes them) | each group is a drop: the first stop is where its squad lands, the rest its loot route and rotations (`hold` for= seconds, 20 if not said; a `go` stop: 4 s there). gm_battleroyale reads it, not the brain | each squad with bots takes a different group (better players pick first; hunters the drop nearest the middle or `for=entry`, campers the edge or `for=anchor`/`lurk`, looters `for=support`/`any`); a stop outside the zone's next circle is swapped for the nearest of the plan's stops inside. "let's do <group>" (or /drop <group>) picks a person's squad's drop, "let's do <plan>" the next game's plan. bot_ls_plans 0 never, 1 six games in ten, 2 every game. Up to 16 groups (the brain's 4 is for its own sides). 2026-12-11, br_valley, 16 bots in 4 squads, 21 games with a plan against 37 without: 327 of 348 planned bots landed within 400 of their drop, 306 stops reached against 215 given up; armed at the fight's start 51% +- 3 against 47% +- 2, players out in the first 90 s 8.8 a game against 8.9, zone deaths 37% against 39%, games a median 174 s against 204 s; no game stalls (two did before the camper and hold-goal fixes) |
| others | | | no plans: ZE, Deathrun, SoccerJam, Surf, Kreedz, Race, deathmatch, Gun Game, Knife, Grenade War, Fun, Paintball |

Throws, finishes, ifs and deadlines are for normal rounds.

### Hide and Seek bots (hidenseek.sma, hns_bot_stealth, gm_botnav; plan or not)
Seekers: a hider in sight within 780 is the brain's fight (no re-route off him); one running off is chased at a run,
a little ahead of him, never backed away from (knife against knife or a runner: no retreat). A seeker that sees a
runner calls him: the nearest two others not on a hider cut him off ahead of where he runs. Where it lost him it looks
round first (those spots count as unlooked-at again). It picks spots where hiders go (far from the seekers' start,
within a hide time's walk of the hiders'), walks the last 250 and looks at the spot; spots in front of it and in sight
within 300 count as looked at (a dark one only once a seeker looking at it would have made out someone crouched
there: hns_stealth_look, the stealth plugin's own rule), and it glances at the nearest unlooked one it can see
(botnav_look). Without a plan the seekers split the hiding spots between them (k-means, a part each) and look
through their own part first. Two or more after one runner: the nearest stays on him, the others go round to
where he's running. Hiders hear a seeker round a corner (under 200) only when it runs. Stealth: a seeker looking
a hider's way (35 degrees) within hns_bot_stealth_look (600; crouched three quarters) may make him out, likelier
the nearer and straighter. `HNS_SEEK looked at N of M hiding spots` each round.
The chase itself is the brain's even though HNS runs with bot_ls_fight 0 (LsKnifeChase: a seeker after a runner
at a run and a little ahead, never backing off a hider, out of sight to where he was last seen - no wall-hack -
then done there, gm_botnav looks round); it stabs once a stab reaches (46) and crouches to one crouched by it.
Light: the engine gives a bot light level 0 (only a client reports its own), so every still bot hider was "in
the dark" in a lit yard. Roofs (the blocker on hns_floppytown): the hiders spawn on a roof (z 852) and its learned
.nav is a ground mesh plus rooftop islands - the spawn roof is 5 areas joined to nothing; the map has about 35
func_ladders, but only 2-5 have nav areas at both ends. So hider bots hide on the spawn roof (103 of the 120 alive at
round end, tip, 38 rounds), seekers see them from below (261 sightings of a hider above, 44 killed; on the level 87 of
97) and only get up when the brain happens to climb a ladder off-mesh. gm_botnav now routes over ladders (BN_LADDERS,
a ladder top without an area joined to the nearest one up there within 240), and HNS bots use it - 5 ladders, 14
area pairs instead of 2 and 3, but no change in the result (0 of 38 no plan, 4 of 40 with the plan; hiders still 98%
up). What was missing was the roofs' ladders in gm_botnav: its ladder rule traced to the ladder's middle, which is often
inside the wall the ladder is on, and threw out 25 of 34. Fixed (a line that stops at the wall right at the ladder
counts), and a new nav for the map (navpack/hns-20261209: the ZE hole-merge flood with ladders, 22 areas merged into the
holes, 92 walk/jump/drop links the learner missed added by navdrops.py, .lsv relearned): 29 ladders join 51 area pairs.
Seekers then won 6 of 40 (2.15 hiders killed a round) on the bench, 13 of 43 and 9 of 41 (plan) on the PC - 28 of 124
(23%) against 2 of 38 on the old nav. hns_2k12 had the same trouble (no ladder linked,
hiders' spawn joined to 2 areas): its merged nav (99 areas, 137 links) joins 400 of 441 areas with its ladders. There the seekers
win anyway: 69 of 72 on the old nav, 68 of 72 on the new one (hiders die 43 s in, a median 470 from their spawn) - its
hiders are the weak side, the opposite of floppytown. Keeping hiders up high out of
the fight hand-off was tried and reverted (0 of 38, 0.76 killed a round against 2 and 1.4). Crouched hiders: the path step stood the seeker up every frame, so its crouch never lasted
and the stab went over a hider crouched in a corner (30% of those stabs landed; four seekers missed one for 14 s) -
the crouch is set again after the step. The brain now sets each bot's light level from the map's lightmaps after each move
(cs_bot_ls_light.cpp; style 0 at the letter zp_lighting / hns_lights set), and `ls_light x y z` answers for a spot
(the cvar ls_light) - the stealth plugin uses that for hiding spots.
Round 3 (2026-12-11, HANDOVER-modeplans.md section 8): gm_botnav climbs ladders both ways (onto a roof's ladder
from just behind it, kept to the wall as it drops; off the top onto the roof; nothing asked of a bot mid-climb till
it's off), a roof-edge guard on climbing routes, and the brain keeps HNS bots off roof edges in a chase (LsHnsNoFall).
With every seeker climbing, seekers won 90%+ on floppytown; hiders now run over ladders, further, clear of all
seekers, flat out, keeping a run that works, keep to high ground and ignore seekers below them that aren't climbing,
slip off to searched ground before a seeker gets there (hns_bot_sneak), throw a flashbang back when spotted
(hns_bot_flash), hide in inside corners too (hns_bot_corners); in the light a crouched still hider can be missed far
off (hns_bot_stealth_lit 1200); a quarter of the seekers go up ladders each round (hns_bot_climb_chase 25), the rest
keep to their level unless their plan sends them up.

### Zombie Plague humans on dust2 (cs_bot_ls_zombie.cpp, 2.0 work)
2026-12-09, 6e111924's two parts split (PC, 53 rounds each on ice_attack3): without the first-zombie focus fire humans won
74%, with it 57% (the tip's earlier run 65%, before 6e111924 44-49%); dust2 5% (2 of 39) and 6% (2 of 33), zombies killed
0.69 and 1.30 a round. The focus fire isn't what raised ice - the reachable first holdout is - so it stays. Dust2 against
ice (same brain, traces): holdouts fall 4.9 times a round against 1.6-2.0, each held a median 14 s against 22 s, and a
dust2 fall is mostly two zombies on two humans (59 of 201; ice: an empty holdout, 47 of 84). Its best holdouts (CT
spawn, the T spawn corners, A) last a median 23-42 s; plans that camped the humans at fixed spots did no better (1 of 69,
3 of 51). The map has no camp a group of four can hold against two zombies coming from more than one side: the evidence points to the
map more than the holdout pick (not proven by a camp built for it).

Humans win 0-11% there (ice_attack3 / deko2: 44-49%). Found: at the first turn (13 s in, zp_delay 10) half the
humans are still on their way, a median 440-500 from their holdout; the first zombie dies in about 26 of 42 rounds,
but only after it has infected someone; a group's holdout falls about 5 times a round and the moves are where the
"far from the holdout" infections come from. Tried, each 50-90 rounds on the PC: a fallen holdout's next one close by
and not past the zombies (kept: 8 of 72 won), holdouts in reach of each other and the last of a group staying unless
another is within 900 (kept: 2 of 55), only holdouts reachable before the turn (reverted: 1 of 91, less damage).
Plans with spawn camps or CT-side camps did no better (1 of 69, 3 of 51). bot_ls_trace logs each holdout pick
(`LS_ZP base ... why=start|none yet|fell`) and each lone human sent on (`LS_ZP lone`).
Then (6e111924): the round's first holdout reachable on foot before the turn by every member (`LS_ZP reach`), and for
8 s after the turn everyone who sees a first zombie shoots it. At the turn the humans were a median 300 from the holdout
(was 440-500), 36% still moving (45%), 62% of those near the first zombie fired in 6 s (50%), it died in 49 of 79
rounds - and humans still won 2 of 83 on dust2. On ice_attack3 they won 88 of 135 (65%; 44-49% before): above the 40-50%
band now.

### Zombie Plague climbs (cs_bot_ls_zombie.cpp, zpclimb 2.0 work)
A 1.1.0 player: zombie bots never got to him on a crate, a ledge or in a hole - they stood on the floor till he shot
them - and the human bots ran round on the floor. 2.0 (cut13, brain 461e2e94) had the same, made quieter:

- **The nav doesn't have the spots people climb to.** `ls_mode zp climbs` (the body flood from the spawns: walks, steps,
  crouch-jumps to 56, crouching, ladders) against the shipped navs: ice_attack3 169 body spots off the nav in 26 clumps,
  deko2 1133 in 152, zod_labtest 420 in 60, silent_hill 1326 in 234, dust2 815 in 135 - crate tops, beams, ledges,
  crouch holes, and whole upper floors and walkways (deko2's raised yard 146 up, labtest's walkways 240-372 up,
  silent_hill's upper floors 200-250 up). `ls_mode ze floodlink` (ZE's): steps a body takes between two nav areas the nav
  doesn't link - 37 / 117 / 96 / 427 (ice/deko2/labtest/silent_hill), dust2 161.
- **The chase had no way up.** A zombie in sight ran straight in only within 62 up and with a clear body-wide line;
  otherwise it pathed to the nav area nearest the human - the floor beside the crate - and pressed into it, ducking.
  Zombie Escape's climb help (`LsZeClimbJump`, called from the ZP zombie tick) is a no-op outside ZE.
- **2.0's "can't get to" made it a wait.** 10 s within 600 without getting 40 closer while the human was 64+ up or off
  the nav: let be for 25 s, another human gone for, or "waiting where they'd come out" 260 off to the side. It fired on
  human bots too (a bot that jumped onto a 41-unit block on ice_attack3 - "deathrun: jump onto a block" - was "can't get
  to" 124 times in one round).
- **Holdouts never stayed up.** A holdout's region grew over every link within 90 up (jumps too), so a raised floor took
  in the floor round it; the defend station's spots took anything within 250 up or down; under 150x150 was no holdout.

What changed (brain ls-120zpclimb):
- **A body's way up** (`LsZpClimbTo`, `LsZpWayStep`, `LsZpClimbDrive`): a zombie whose human is off the nav, or 24+ up
  with the nav's way there missing or 2.5x the straight line + 500, asks for one way up to him, shared by the pack: an A*
  over a player's body moves (LsBodyFloodMove: walk, step, crouch-jump to 61 - a person gets 63; the flood's own 56 is
  left as it was - crouch, ladders up a func_ladder) from the nav round him (areas within 600 the nav takes the asking
  zombie to by links a body takes - a jump up a crouch-jump at most - below, level with or above him: the way into a hole
  can be a drop; each start costs the nav walk there, so a way starts where the zombies are, not on a ledge the nav reaches
  only the long way round) to beside him (within 56, his level).
  48 body moves a frame, 2000 spots searched and 16000 held at most; a new search a second at most and only with him on
  the ground, kept when he moves a step on the same level (`ls_mode zp status` gives the searches' sizes: in the final
  runs at most a few hundred spots held). Each zombie walks the nav to its foot (in a fight with its own path, so the fight goes
  on; a foot it doesn't get to in 15 s is left 10 s, its own trouble), then the drive runs it step by step: a jump at the
  face of a rise, tucked in the air (the crouch-jump), crouched where the way is, on a ladder pushing toward its top's
  side; the drive lets go 0.35 s after the zombie's think stops keeping it on, and the stuck checks leave a climber be.
  A step not got onto in 3-5 s (one of the pack on it is a wait) counts against the way; three and it's dropped for 20 s.
  Off in Zombie Escape (its own climbing and balance); ZE's fallback holdouts score as before.
- **As people do it** (the bar: a player's moves and knowledge): no jump higher than a person's crouch-jump; a way only
  to a human in sight or within 700 (seen or heard); a zombie stops a moment to look for a way up first (0.3-1 s, up to
  2 s more the newer it is); with two of the pack on one way up, the rest take a second way from elsewhere (its start
  220+ from the first's) when there is one, so a pack comes up two sides of a crate. Survivors: raised holdouts only up
  plain jumps and ladders (a way in they can cover, single file) and with room; a holdout a pack is closing in on (more
  coming in than its 1-2 guns stop) is left before it falls (`LS_ZP base ... why=falling`).
- **Climbs through teleports** (8a4cef7a): a trigger_teleport whose landing is within 1400 of the human is a step of the
  search (cost 32), and the search's guess heads for its box when the way up is through it (labtest's walkways). Close
  climbs (one up 40+ within 500) use the body's way even where the nav has a way up - the path follower misses the
  nav's new crouch-jumps (tehina fell from 98% to 50% reached on its new nav before this). `bot_ls_zp_climb` 1 Zombie
  Plague (default), 2 Zombie Escape too, 0 off.
- **Navs with the climbed spots (2.0 nav pack)**: each zm_ nav learned afresh with the course learner seeding where a
  body gets (`bot_ls_nav_drop 1`, `bot_ls_nav_course 2`: the walk's areas, crate tops it can, teleport landings), then
  `ls_mode zp floodlink` (every one-jump step the nav doesn't link), then `ls_mode zp navadd` (areas where a body gets
  and the nav still has none: the flood's spots in level rectangles of up to 8x8 steps, crouched ones NAV_CROUCH, linked
  by the flood's own steps up to a crouch-jump, down any drop it took; the nav's own areas untouched), then
  `bot_nav_analyze` (hiding spots, approach and encounter data) and a fresh visit for the .lsv. Body spots off the nav,
  shipped -> new: ice_attack3 169 -> 30, deko2 1133 -> 258, zod_labtest 420 -> 24, silent_hill 1326 -> 259, tehina
  (none shipped; a plain learned nav) 3510 -> 348. Areas: 129 -> 247, 465 -> 1027, 584 -> 785, 1510 -> 2042,
  tehina 2070. Reached from the spawns by the nav's links, old -> new: deko2 381 of 465 -> 1018 of 1027, labtest 175 of 584
  (most of it cut off) -> 769 of 785, silent_hill 1313 of 1510 -> 1923 of 2042, ice all -> 246 of 247. Sizes grow with the analysis data: deko2 13.0 MB, silent_hill 9.8 MB (br_valley 6.7 MB). The shipped
  .lsv files were rebuilt and load as valid (`map knowledge ... loaded`).
- **The learner's impossible links taken out**: the course learner links where it was to where it's put or lands, so
  its navs had links up 70-880 units that no body walks (ice 140, deko2 1560, labtest 413, silent_hill 505, tehina 398;
  the shipped 1.x zm_ navs and de_ navs have none). The path follower took them as the short way and stuck under the
  wall - the zombies' "can't get to the foot" on labtest's walkways and deko2's roof. `upclass.py` sorts a nav's links
  up more than a crouch-jump (lowest corner over highest) into a teleport's (the source area by a trigger_teleport -
  kept), a ladder's (by a func_ladder - kept: the learner climbed it) and none (taken out with `unlink.py`, byte for byte
  the same otherwise; the .lsv's key is the areas' ids and centers, so it stays valid). Some shipped ZE/jail/deathrun
  navs have a few too (ze_mario_tower_lg 245, ze_blackmesa_cave 88) - not touched here.
- **Survivors' high ground** (fb9512af, 55580af2): raised (every way in a jump or crouch-jump up, or a ladder top) is
  marked up only with the climb in their sights (seen 350+ down its ways in) and a way off it (a drop), +0.35; one with
  neither -0.2 and not held as raised; a small one not worth holding is no holdout. A holdout a pack is closing in on is
  left before it falls (`why=falling`).
- **"Can't get to" only when nothing gets there**: not while a way is looked for or there; a stalled chase first asks
  for a way (20 s) before letting the human be. Zombie Escape's timing unchanged.
- **Holdouts up on things**: only where the spawns get to by the nav's links a body takes (deko2's best-scored holdout was
  a ledge nothing reached); a holdout's ground goes on only over edges walked both ways (a step of 24 at most); a jump
  up into it is a climbed way in (single file). Every way in a plain jump up (46 at most) or a ladder's top = raised:
  110x110 is
  room enough, +0.3 to its score, its defend station's spots stay within 32 of its height (m_lsModeStationZ), and a
  human holds it only with its feet on that level (from the floor under it, it doesn't). A human within 400 of its raised
  holdout and under it takes a short body's way up (12 steps at most) with no zombie within 300 and not in a fight; one
  it misses it leaves 30 s. (Tried first: raised up crouch-jumps too - deko2's 51-60 ledges had the humans under them
  85-95% of the time and holding 18-34% against 50%: dropped.)
- **Nav**: `ls_mode zp floodlink` (ZE's floodlink with every one-jump step a body takes that the nav doesn't link, the
  shortcuts too - ZE's leaves them out for its balance): ice 31 links, deko2 111, labtest 94, silent_hill 414.
- Diagnostics: `ls_mode zp climbs [n]` (off-nav clumps), `ls_mode zp spots` (holdouts: score, ways, raised); trace notes
  `zp: climbing to X from step i of n: ...`, `zp: stuck climbing`, `zp: no way a body climbs to`.

Numbers (PC, hidden native hlds 127.0.0.1 -nomaster sv_lan 1, timescale 2, ZP 4.3, 10 bots, brain 00961503 (labtest; the
other maps fb9512af, the same climbing with a smaller search), the stand-in person put at 6 climb
spots a map from `ls_mode zp climbs`, every bot turned at the turn and any within 600 of it moved to a spawn 900+ off; "up
to it" = a zombie within 64 at its level (24) with a clear line; scripts/zp-climb):
| map | before (461e2e94, 1.x nav) | first fix (1.x nav) | final (6c8e856f, 2.0 nav pack) |
|---|---|---|---|
| zm_ice_attack3 | 2/17 (12%), 23 s | 66/66 (100%), 8 s | 58/59 (98%), 10 s |
| zm_deko2 | 1/16 (6%), 26 s | 19/32 (59%), 14 s | 23/30 (77%), 23 s |
| zm_zod_labtest | 6/20 (30%), 4 s | 9/21 (43%), 6 s | 9/21 (43%), 5 s |
| zm_silent_hill | 8/21 (38%), 32 s | 25/32 (78%), 17 s | 32/39 (82%), 19 s |
| zm_tehina (no nav shipped before) | 11/21 (52%), 56 s | 58/59 (98%), 8 s | 44/46 (96%), 15 s |
| de_dust2 (nav unchanged) | 20/28 (71%), 35 s | 55/55 (100%), 14 s | 54/54 (100%), 14 s |

Not reached in the final runs: zod_labtest's 400 -50 96 and 750 -300 404 and deko2's roof (-1200 -612 289): the body
search from the floor runs out (4,400-4,800 spots, under the 6000 cap) with no way up a person's jumps and the map's
func_ladders give - a boost or a placement only. deko2's crouch hole (-120 825 -100) is reached now: 5/5, 59 s median (the
long walk round to its mouth). labtest's 1075 100 324 / 492 -617 320 walkways: 2/4 and 1/3. Why silent_hill was the 1.1
map bots did best on: its fights are on the floor - the human bots camp inside its buildings at street level (63-77% of
their time under a roof against 4-28% elsewhere), the zombies walk in through doors the nav has; ice_attack3 and deko2
camps are crates, beams and vents. People-likeness (final runs): zombies stopped to look for a way up 127-689 times a map
run (5 s samples); the pack took 2.0-6.1 different ways up a chase on average; the highest step any way asked for was 61
(a person's crouch-jump 63); search state at most 4,432 spots and 208 open (caps 6000 / 48000).

Humans (12 bots, no stand-in, 14 min a map; hman.py from zpc.log, holdan.py from the trace; "held" = won, or alive when
the round clock ran out - ZP logs that as the map's own end, not CTs_Win):
| map | before: holding / high ground / under a roof / held | final (6c8e856f, 2.0 navs) |
|---|---|---|
| zm_ice_attack3 | 56% / 2% / 23% / 9 of 18 | 59% / 2% / 14% / 9 of 16 |
| zm_deko2 | 50% / 4% / 6% / 12 of 16 | 54% / 6% / 4% / 7 of 13 |
| zm_zod_labtest | 34% / 45% / 25% / 2 of 14 | 12% / 32% / 23% / 6 of 12 |
| zm_silent_hill | 53% / 6% / 77% / 5 of 9 | 35% / 18% / 63% / 5 of 10 |
| zm_tehina | 69% / 3% / 6% / 7 of 11 | 53% / 10% / 7% / 9 of 10 |
| de_dust2 | 80% / 4% / 27% / 3 of 14 | 71% / 4% / 28% / 2 of 11 |

Holdouts left before they fell (`why=falling`), final: ice 2, deko2 5, silent_hill 6, dust2 12 (against 24-59 overrun).
"Holding" on a raised holdout needs the feet on its level (before: within 150 up or down), so the holding share reads
lower; high ground rose where the 2.0 navs have the raised spots (silent_hill 6% -> 18%, tehina 3% -> 10%). The win
counts are too few to call. On the learner's navs before their impossible links were taken out, labtest's humans held
8 of 9 rounds on walkways the zombies' paths then broke on: those links matter for both sides.

## The brain (cs_bot_ls_plans.cpp)
- **Pick** at round start, per side: forced (simulator) > a person's call > playbook > weights. Weight =
  often 1/2/3, x2 when the round is the plan's own kind, x1.4 won last, x0.8 lost, x0.35 lost twice. Never: none;
  Sometimes: six rounds in ten (a match with a playbook: every round); Always: every round one fits. Only
  bomb and hostage maps, with buying, no scripted mode.
- **The site**: a T plan's site becomes LsTSite for the round, so the carrier, the execute, and site memory
  (`bot_ls_site_memory`) all have one idea. Results are kept per plan, not per site: no second site memory.
- **Groups** at the end of freeze time: AWPers to the longest view, lurkers to the one-man group, the carrier to
  a group that ends at a site; fewer bots: the biggest first; more: spread evenly. People aren't sent
  anywhere; they count in the group they walk with.
- **Carrying out**: a tick beside LsOrderTick sends each bot stop to stop with the normal MoveTo. It never
  moves one that's fighting, hurt, trading, blind or under an order; 3 s after, it's back on the plan. The
  k-th `wait` of every group is one meeting; timeout by how far the last one is. A T's last leg into a site is
  handed to the existing execute (entry, trade, hold the site). Throws use LsPlanThrow / LsNadeStart.
- **Trades** (plan bots): a teammate on the plan dies; the ones within 1100 that are free put their crosshair where
  the killer has to come into their sight (along his way to them; on him if they see the spot). The bold peek him from
  a spot a short run away (450; the careful 180) that sees where he is, not along the line he shot along; the ones
  peeking the same man leave together (the nearer waits up to 1 s). The rest hold the corner. A crossfire partner in a
  hold looks at the corner the one its partner is fighting comes round, and a moment later (0.35-1.25 s by skill),
  still out of its sight, peeks him too. Log: `LS_PLAN trade ... peek|hold|sees`, `LS_PLAN swing`.
- **Trades without a plan** (`bot_ls_trade 1`, cs_bot_ls_team.cpp LsTradeReact): a teammate down within earshot
  (900, same level) to someone it can't see - the bold and good swing a short way (260) to see where the shots came
  from after a person's reaction (0.1-0.75 s by skill; two after the same man go together), an average one peeks a
  step (160) or flashes first, careful/camper/AWPer styles hold the angle (as before), a newer one now and then
  freezes or backs off. Never where he is, only where he was heard. Log: `LS_TRADE bot= for= dist= skill= <what>`.
- **Pairs** (`bot_ls_pairs 1`, cs_bot_ls_team.cpp LsPairTick; no plan on that side): trades were rare because at most
  deaths no teammate was within earshot (dust2: 3% of deaths traded; within 300 of a teammate 31-41% were). At the
  start of a round (0.5 s after freeze time) each side's bots that play together pair up: a roll on 60% + 30%
  teamwork + 20% skill, lurkers, ninjas, the bomb, a team's AWPer and anyone on an order or plan left out (not the
  loner rule: a pub roster's teamwork is mostly under 0.35, and nobody paired). The best entry score leads; the partner
  is the best team player near him, never a rusher, knifer or camper (they go first or hold their angle); up to half
  the side. The partner follows (stock follow, 180-500 behind, no "bored" stop); when the entry keeps still 1.5 s it
  takes a crossfire spot by him (200-450 off, same level, seeing him and where he looks, 25 degrees off his line, not
  in front of him) and goes on with him when he moves. An entry with its partner 900+ behind waits 1-2 s (three times
  a round, first 50 s). Over at the plant, the push into the site (the execute's own trader), an order, a plan, the
  bomb. The partner's trade: peek chance +0.35, and a careful one peeks too. Log: `LS_PAIR team= lead= mate=`,
  `LS_PAIR cross`, `LS_PAIR end`, `LS_TRADE ... (pair)`.
  Measured (dust2, `none|none`, each server's roster played with pairs on and off, swapped; diag3.py): partner 180-500
  behind, 117 rounds a side: T deaths traded 4% -> 8%, CT 8% -> 7%, T won 58% -> 63%; partner 130-320 behind, 79
  rounds: T 6% -> 9%, CT 6% -> 9%, T won 52% -> 54% (round balance within noise both times). Short of 20-35%: at a lead's
  death the partner was a median 480 behind (the reason for the closer gap), and a roster heavy in campers and careful
  players pairs less and holds instead of trading (pr3: 47 "hold (style)" in 40 rounds).
  Keeping up (0b71897c: back on its heels past 350, runs past 280, leaves a noise once 350 off): the partner's median
  distance at its entry's death went from 480 to 309 (inferno, 27 deaths), but only 5 of those 27 were traded. Same-roster
  A/B with it: dust2 (78 rounds) T deaths traded 9% -> 4%, CT 3% -> 9%, T won 80% -> 53%; inferno (79) CT 4% -> 7%, T 9% ->
  7%, T won 60% -> 46%; Pistols, Deagle, AWP (20 rounds each) ran clean, trades 2-13% both ways. Within noise; the
  distance is fixed, what's left is what the partner does in the second after (the swing, the peek, holding).
- **Reading a hit** (CT plans): per site over the last 4 s, Ts seen (the carrier 2), heard running near a CT (half
  each, 2 at most), their flash/smoke/HE going off there (0.75). Two seen or 2.5 in all: everyone not told to stay goes
  but one per other site; the hit site's own, two or more down on numbers, fall back out of its sight toward their
  spawn to take it back with the help. Log: `LS_PLAN hit team=CT site= seen= score= ts=`, out `falling back`.
- **Stacking for the retake** (CT plans, 2.0): a site read as hit, the CTs rotating to it and its own (once three Ts,
  or two more than them, are on it) meet just out of its sight on the way in from their spawn (the first area 500+
  from its middle the site can't see) and go in together when all are there, or three, or 12 s on; a flash goes into
  the way in first (two at most). One at a time from wherever they were, each was the next to die. After the plant
  the usual retake. Log: `LS_PLAN stack`, `stack go ... there= of= after=`.
- **Stops the nav can't reach** (2.0): a stop on a box top or a ledge the mesh has no way onto is held from the nearest
  reachable spot (250 off at most, `LS_PLAN moved`); a stop with truly no way bans only its own nav area. Before, dust2's
  T stop on an A box (1207,2514,160) banned every stop within 120 - the CT A holds - and 3-2 B left A empty.
- **Routes** (2.0): a plan bot's way to its next stop, a rotation, a trade peek and a crossfire swing take the route
  they ask for (`LsMoveToRoute`). The stock MoveTo state takes the safest route (round where teammates died) whatever
  it's asked: 12 of 80 CT plan paths on dust2 went round through mid and the tunnels (spawn to B by A: 8215 units
  against 2449); none of 175 after. `bot_ls_trace` logs each way (`LS_PLAN way ... len= shortest= places=`).
- **Jobs passed on** (need=1): not into the spot its one died at under 30 s ago (`LS_PLAN not passed`): the mid
  holder fell early and the B holder sent after him fell too.
- **Measured** (2026-12-09, dust2, both sides on plans, Career's fixed roster of ten named bots - gm_regulars/clans/
  botjoin/churn and autoteambalance off over rcon, the roster checked each block, teams swapped each 15 rounds; random
  rosters swung 6-14 T wins a block and hid everything). Career's choke books, T won: bench (Linux, 60 rounds each)
  88% with the old brain, 70% with the fixes above (stops, routes, jobs passed on, peek routes: branch tac-fixes), 62%
  and 70% with the stack added (two versions); PC 71% (90 rounds) and 60% (90), the stack 80% (60). The fixes are a
  clear gain on both; the stack isn't proven (rotators get caught crossing mid doors on their way; most stacks go with
  none there). T book against no CT plan (bench, 60 each): 82% old brain, 70% with the fixes - their routes and peeks
  change no-plan play too; whether that's the T side weaker or the CTs' trades better isn't split yet. With the old
  brain the CT books were worth nothing (88% with them against 82% without). At a CT death (trace and a BSP line check
  of the killer): no CT within 900 in 39-55%, CTs near but none with sight of him 14-33%, one with sight 12-46% -
  mostly already fighting another T; 2-7% of CT deaths traded: they lose to numbers while spread out. The mid hold at
  xbox (-238,905, in both book sets) is dead by 35 s in about 70% of the rounds it's used.
- **Dropped**: under half alive, bomb planted, bomb lost (T), under 35 s (T), "forget the plan". One bot leaves it
  when ordered, rotating, or following someone.
- **Saved throws**: the brain notes every throw (place, view, speed, where it went off). A bot walks to the
  place, aims, jumps / ducks / runs as recorded; the launch speed is the recorded one with its skill's error.
- **Finish**: at the end of the early part the caller (best mix of skill and teamwork) weighs each finish by
  what the team has seen: enemies seen and deaths by its site count against it.

## Controls
`ls_plan` (server command): `list`, `force <t|ct> <plan|none|book|off> [rounds]`, `call <t|ct> <odds> <words>`, `go <t|ct>`, `forget <t|ct>`,
`sim <rounds> <t> <ct>`, `simstop`, `savethrow <player> [name]`, `throws`, `delthrow <name>`, `reload`.
Answers in the cvar `ls_plan_ev`; log lines start `LS_PLAN`. gm_tactics is chat and voice.

## The plan trail (gm_trail)
When a side's plan is picked, each person on it sees the way to their part drawn on the floor, for them only
(TE_BEAMPOINTS dashes in the team's color sent MSG_ONE_UNRELIABLE, at most 18 a second, a post and a cross at the
spot), and a chat line ("Plan: Split B, you: B apartments"; rotations and waits too). Shown until you get to your
spot (then hidden till the plan or your part changes: a finish, switch, rotation, the bomb down shows it again till
you're at the new spot), or you're dead. `gm_trail_until` (0 by default) caps it at that many seconds into the round.
- Career: the app writes plans for the night when the map has a bot nav the game reads (its maps folders in the
  game's order: Condition Zero plays nuke and train from cstrike/maps with Valve's navs in czero/maps) and two bomb
  sites (the bomb zones, else the nav's BombsiteA/B/C names; spawns from spawn points, the nav's names or the buy
  zones). Without them, the Match night page says "No tactic trail on this map: bots don't know it yet." with why
  (GET /api/career/:id/trail), the journal keeps `noplans`, and gm_trail says the same line once in the game (a
  Career night, two rounds with no plan for a person on the trail and none ever on the map).
- The brain: `ls_plan trail <player> [person]` -> `ls_plan_trail` "<player> <ver> <state> <stop>/<stops> <wait>
  <value>|<plan>|<part>|<place>|<spot xyz>|<points xyz...>" (state go/wait/there/rotate or `none <why>`; wait
  u = till that many seconds into the round, s = seconds left, m = the team meets, g = a group's coming). The way
  is the nav's shortest from their feet through the stops still ahead (40 points at most, nearest first).
  `ls_trail_ver` goes up on a pick, switch, finish, drop, rotation, the bomb down and a new round.
- Whose part: Career's position (`bot_ls_you_kind`, the person's group); otherwise the part a bot short of what it
  wants (their position's kind first), and no bot moved for it. A bot gets its own part; with `person`, what a
  person in its place would get (the bench check: `gm_trail_debug 1` asks for the first bot of each side so).
- On or off: `gm_trail` (the Bots page, Career's Your role and Match night, the overlay's bar) and `/trail` or the
  console's `trail` (a key: bind t trail) per player (nvault
  `gm_trail`). The newer counts: gm_trail's last change is kept with its time, and a /trail from before it gives way.
- Log: `LS_PLAN trail team= player= plan= group= part= place= state= stop= wait= points= len=` when what a person
  is told changes.

## For the app
- `ls_plan route <player>` (for a mode's own plugin): ls_plan_route "<serial> <group> <in it> <slot> x y z do secs ..." (do g/w/h; secs: for=, or -until=), or "<serial> none".
- Ifs: in a plan's `lines` as whole lines (`if died=2 at=1110,2540,96 name=Tunnel rush`); the brain reads up to 8 a plan.
- A plan's record: `addons/amxmodx/data/gamemodes/plans/<map>.txt`, a line a plan, `<t|ct> <runs> <won> <name>`, the latest first.
- GET `/api/tools/tactics/<map>`: `{file, exists, version, plans, books, throws, skipped, limits, templates, replace}`
  (`replace`: `sides` | `both`, format.rs replace_of: the file's `replace both` line, kept in the file's own `lines`).
  plan `{name, side, opts{}, groups[], finish[], otherwise, lines[]}`, group `{name, count, opts{}, who, stops[], post[], lines[]}`,
  stop `{at:[x,y,z], opts{}}`, book `{side, order, lines:[{slot, plan}]}`, throw `{name, opts{id,kind,...}}`. `opts` holds the
  settings above as text; send back ones you don't know, and `lines`, as they came.
- GET `.../builtin[?version=pro|main]` (read-only; MCP `tactics_builtin`): the map's built-in book. `{kind: era|mode|none,
  sides:{t,ct} (shipped: era.rs PROVEN), versions:{pro,main:{plans,books}}, installed, of (a CZ map's 1.6 map), mode:{plans,books},
  style (gm_botstyle the next game starts with), playing: pro (5 Locked in, 7 Gods) | main (2 Matchmaking, 9 LAN party) | none
  (any other style) | mode, plansOff (bot_ls_plans 0), own, ownSides:{t,ct}, replace, offers:{t,ct}, plays:{t,ct}}`. `own`:
  maps/<map>.lsp has a `plan` or `book` line (the brain's HasPlans); `ownSides` the sides it has them for (format.rs
  plan_sides, the brain's PlanSides). `offers`: the side's built-in plans would play with none of the person's (shipped, by
  the bot style, the file beside the map). `plays`: `own` | `builtin` | `none` a side, the rule above (none with plansOff, and
  on a side without own plans when the file says `replace both`). Career is per side too (career/mod.rs plan_files_why: your
  clan plays your plans for a side that has some, else its era book at its division).
  The page's Built in list (Plans tab, per side, by round type) shows them read-only; "Copy to my plans" adds a plan with
  its follow-ups (finish, else, `if` names) and, when the side's playbook is in use or the side has no plans yet, its book
  lines; "Copy all" the side's whole book. Nothing is saved until Save.
- POST `.../save` `{plans, books, delete_throws:["3"], rename_throws:{"1":"New name"}, replace?: "sides"|"both"}`: the throws on
  disk are kept but for those (plans use a throw by its id, so a renamed one stays in them; an id that's gone is passed over).
  `replace` left out keeps the file's; another word saves nothing. A file left with no plans, books, throws or lines of its
  own is removed even if it said `replace both`. MCP: tactics_save's `replace`.
- templates (tactics/templates.json): stops name a place for the editor to fill in: `spawn`, `site`, `othersite`, `near` (a way
  into the site), `near2` (another), `othernear`, `mid`. A finish names another template's id.
- The simulator: `ls_plan sim <rounds> "<T plan|none|book>" "<CT ...>"` on the hidden server restarts the round and runs them.
  On its console and in its log: `LS_PLANSIM_START {..}`, then one line a round, then `LS_PLANSIM_END {"rounds","t","ct"}`:
  `LS_PLANSIM {"round","map","winner":"t|ct","secs","planted":site or -1,"t":{..}|null,"ct":{..}|null}`, a side being
  `{"plan","finish"?,"why","sync":[secs],"throws","missed","deaths","first_death":[x,y,z]?,"first_death_at"?,"drop"?,"drop_at"?,"drop_spot"?}`.
  Outside a sim the same line is `LS_PLANROUND` (log only): what a plan's record can be read from.
- `drop` reasons: half down, planted, bomb dropped, time short, deadline, told to, another was called, turned off,
  after the plant: on to it.
