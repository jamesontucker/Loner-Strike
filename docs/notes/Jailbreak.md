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
  button, walkable from the guards' spawn) and presses it; one it can't reach (up a ladder the nav
  doesn't have) is pressed "from the control room" after 20 s (40 s when the spot looked reachable).
  Then orders in turn: follow me (to an open place), stay, a game (race / boxing / go to), stay, go to.
- Guards: leave obeying prisoners alone (ignore), hunt rebels; stand around the warden. A bot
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
  x0.4 on a freeday, max 60%. Plans: a gun (armoury spots, equip triggers; reachable by the mesh), a
  vent (small breakable by the cells: knife it, then run), a knife in a guard, or a run far from
  the guards.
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

## Weak / open
- The bot warden doesn't reach jail_healbrake's control room (up a ladder the nav has no link for)
  or one of jb_temple's: the cells open from the "control room" after 20-40 s there.
- Rebel plans rarely pay off: no gun ever picked up, no vent broken in the sims - a gun plan's walk
  is usually cut short by a "didn't follow / moved off" mark and the guards. The armoury spots are
  often in guard rooms or behind doors.
- Guards stand round the warden; they don't take up posts or escort in formation.
- Rounds are long (6 min, guards win on time) with few kills - normal for Jailbreak; the health
  check counts it among the few-kills modes.
- Only the bot API's stand-ins for a press: the warden's press and a guard's door button are
  `dllfunc Use` once the bot stands within reach and looks at it.
- A sim glitch, not this mode: after a server was killed mid-map, the next start on that folder came
  up in classic (gamemodes' crash fallback?) once.
- jb_oasis takes ~38 min to learn (4666 areas); the default 1500 s learn timeout ran out once.
