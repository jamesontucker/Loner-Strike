# Game mode components (`gm_components`)

Phase A of [GAMEMODES-PLAN.md](GAMEMODES-PLAN.md): the reusable gameplay pieces modes are built from.
Each component is an `ls_*` entity with typed keys. This one plugin runs all of them, shows them to
players within what the stock 1.6 client can draw, tells Loner-Strike's bots what they mean, and
calls `ls_on_*` forwards in every plugin.

| File | What |
|---|---|
| `plugins/scripting/gm_components.sma` | the plugin (one file, so setup can compile it like our other plugins) |
| `plugins/scripting/include/ls_components.inc` | natives and forwards (loner.inc includes it) |
| `app/src-tauri/src/editor/lonerstrike.fgd` | definitions for the map editor (and Hammer / J.A.C.K. / TrenchBroom) |
| `app/src-tauri/src/editor/components.json` | the editor's drag-in library: group, title, how to draw it |
| `plugins/configs/gamemodes/loot.ini` | loot tables |
| `plugins/configs/gamemodes/components/<map>.<mode>.ini` | map packs that ship (Last Stand's for five stock maps) |

## Getting components into a map

1. **In the BSP.** Place `ls_*` entities in the editor (`lonerstrike.fgd`). While the map loads the
   plugin swaps the classname for `info_target`, keeps every key, and turns it back into the
   component when it spawns. Without gm_components on the server, the game just leaves them out.
   `ls_barricade` is a brush entity; the others are points (areas use `radius` or `size`).
2. **Map packs, no BSP edits.** One component per line, `classname x y z key=value ...`
   (quotes for values with spaces). Loaded at map start, in this order, all of them:
   - `addons/amxmodx/configs/gamemodes/components/<map>.ini` and `<map>.<mode>.ini` (shipped)
   - `addons/amxmodx/configs/components/<map>.ini` and `<map>.<mode>.ini` (the server's own)

   `<mode>` is the Game Mode Menu's mode id (`data/gamemodes/current.txt`). z can be a bit above the
   floor: components find the floor under them (a component inside a wall keeps the height it was
   given, with a line in the log).
   ```
   ls_capture_point 1152 2464 120 name=A radius=200 capture_secs=10
   ls_zone_shrinker 0 0 0 stages="2400:30:30:2 1200:30:25:5" start_delay=20
   ```
3. **In game, for building packs.** Admin console (`ADMIN_CVAR`):
   `ls_comp_spawn <classname> [key=value ...]` makes one where you aim (from the server console: give
   `x y z` after the classname), `ls_comp_list`, `ls_comp_del <ent>`, `ls_comp_save` (writes every
   pack and run-time component to `configs/components/<map>.ini`), `ls_comp_start <ent|0>`,
   `ls_comp_stop <ent|0>`, `ls_comp_reset`.
4. **From a mode.** `ls_comp_create("ls_capture_point", origin, "radius=160 name=^"B^"")`.

Models a key names (`model=`) must be loaded while the map loads (BSP or pack); a component made later
with a model that wasn't loaded shows its default instead. All weapon models and our defaults are
loaded up front.

## Shared keys, rules and the round

| Key | Meaning |
|---|---|
| `targetname` | its name: modes find it with `ls_comp_by_name`, map logic sets it off (a button whose `target` is this name) |
| `name` | a label players see ("B"); defaults to `targetname` |
| `enabled` | 1/0: on at round start |
| `target` | entities to set off when its main thing happens (see each component) |
| `team` | `0`/`any`, `1`/`t`, `2`/`ct` |
| `radius`, `height`, `size` | areas: a cylinder (`radius` around, `height` above the floor) or a box (`size` = "x y z", centered on the point); a brush entity uses its brush |

- Every component goes back to how its keys say at each new round (`ls_comp_round_reset 1`);
  run-time crates are removed. Times "after the round starts" count from Round_Start (freeze time
  over); a map with no rounds gets its timers 20 s after the map starts.
- Being set off by map logic (`Use`): areas switch on/off, an extraction opens/closes, a door
  toggles, a trap fires, anything with a start (shrinker, wave, drop, platform, meeting) starts.
- Cvars: `ls_comp_hud 1` (status line + announcements), `ls_comp_beams 40` (beam segments per
  player per second, 0 = no rings), `ls_comp_bots 1` (bot hints), `ls_comp_bot_fallback 1`
  (`ls_bot goto` when the brain lacks `ls_mode`), `ls_comp_spawns 1` (use respawn points),
  `ls_comp_spawn_far 0` (pick the point furthest from others: battle royale), `ls_comp_radar 0`
  (radar dot trick, unverified), `ls_comp_round_reset 1`, `ls_comp_debug 0` (log events and every
  `ls_mode` line), `ls_comp_wave_announce 1` (the "Wave N" / "cleared" banners; a mode with its own sets 0).

## What players see (stock client only)

- **One status line**, bottom middle, own HUD sync object: "Taking point B: 45%", "OUTSIDE THE ZONE -
  12 m to your left", "Hold USE to open", "Extracting... 3 s", "Checkpoint 2/5 0:34.2". Two lines at
  most, a warning first and in red. Refreshed only when it changes (or once a second). The 4 slots in
  loner.inc stay the mode's.
- **Director HUD** for rare announcements (point taken, zone closing, drop incoming, wave N, meeting).
- **BarTime / BarTime2** for hold actions (open, repair, lock, extract, taking a point), **StatusIcon**
  `rescue` while extracting, **RoundTime** counting down to the zone's next change, red **ScreenFade**
  on zone/damage ticks.
- **Beams**, sent unreliable, at most once a second, only to people nearby, within
  `ls_comp_beams` segments per person: the zone ring (24 segments at the player's height, the next
  ring dimmer) for players within 1500 u of the edge, plus the 3 nearest areas (16 segments, 12 when
  far; boxes as 4-segment outlines). A `TE_BEAMCYLINDER` pulse when the zone starts closing. Supply
  crates get one vertical beacon beam a second.
- **Glow** by loot tier (white, green, blue, purple, gold); spawn protection glows.
- `ls_comp_radar 1`: a radar dot at the zone center (when outside), an open extraction or a crate,
  using a free player slot's `Radar` message. Not yet checked on the stock client.

## How bots learn what it means

Components send `ls_mode` server commands (agreed with W2 in TOOLS-NOTES, brain branch `ls-modes`)
when their state changes and all at once at Round_Start after `ls_mode reset`. Only if the cvar
`ls_mode_ver` exists; otherwise nothing is sent, and with `ls_comp_bot_fallback 1` a third of the
bots walk to capture points, open extractions and meetings with the brain's older `ls_bot <i> goto`.

| Command | Sent for |
|---|---|
| `goal <all\|t\|ct\|bot> <kind> x y z ent prio until radius` | capture (capture / defend by owner), extraction (`extract`), barricade (`defend` for its team), meeting (`meeting`), next checkpoint per bot (`go_hold`) |
| `goal_clear <who> <ent>` | the goal ends (extraction closes, barricade breaks, meeting ends, a player extracted) |
| `attract c<ent> x y z r weight until team` | capture points (for the side that doesn't hold it), weapon spawners and crates while full (weight by tier), landed supply crates (90) |
| `avoid c<ent> x y z r cost until team` | damage zones (cost 1-10 from damage per second, -1 = never from 50/s), armed traps with damage or `danger=1` (6), wave spawners for the defending team (3), a falling supply crate's landing spot (5) |
| `forget c<ent>` | taken / empty / disarmed / switched off |
| `block <door\|barricade ent> -1\|0` | a locked closed timed door, a standing barricade (`blocks_bots=1`); 0 lifts it |
| `zone cx cy cz r ncx ncy ncz nr shrink_at` / `zone_clear` | the safe zone and the next circle |
| `platform c<ent> <train ent> <moving 0\|1> x y z` | a moving platform started or stopped (top center) |
| `profile <bot> <name>` | a class with `bot_profile` given to a bot |

Modes can send their own lines with `ls_comp_bots_hint("goal all defend 1 2 3")`.

## The components

Forwards marked *(handled)* skip the default when they return `PLUGIN_HANDLED`.

### ls_respawn_point
Where a team spawns. If a map has any for a team, that team's players are moved to a free one
(none within 64 u) 0.1 s after spawning, random or furthest from others (`ls_comp_spawn_far`).
- Keys: `team`, `angle`, `protect_secs` (3; can't be hurt, glows), `role` (for the Mode Kit).
- Forward: `ls_on_respawn_point(ent, id)` *(handled: stays where the game put them)*.
- Natives: `ls_respawn_pick(id)`, `ls_respawn_at(id, ent = 0)` (respawns a dead player there).
- Bots: none needed (they spawn there).

### ls_weapon_spawner
An item lying on the floor (its own world model, turning, tier glow); walk over it to take it, back
after `respawn_secs`. Players who already have a gun in that slot walk over it.
- Keys: `item` (`ak47`, `vesthelm`, `hp:50`, `table:rifles`...), `tier`, `respawn_secs` (30, 0 =
  once), `once`.
- Forwards: `ls_on_weapon_taken(ent, id, item[])` *(handled: not given)*, `ls_on_weapon_respawn(ent)`.
- Natives: `ls_spawner_set_item(ent, item[])`, `ls_spawner_respawn(ent)`.
- Bots: `attract` while it's there.

### ls_loot_container
A crate (`models/w_weaponbox.mdl` or `model=`); hold USE for `open_secs` to get `items` rolls from
`table`, only items up to its `tier`. Bots that stand by a full one open it (they can't hold USE yet).
- Keys: `table` (default), `tier`, `items` (2), `open_secs` (2), `once` (1), `respawn_secs`, `glow`,
  `model`, `target` (set off when opened).
- Forwards: `ls_on_loot(ent, id)` *(handled: nothing given)*, `ls_on_loot_item(ent, id, item[])` *(handled: skip it)*.
- Natives: `ls_loot_fill(ent, table[])`, `ls_loot_open(ent, id)`, `ls_loot_roll(table[], out[], len, tier)`,
  `ls_give_item(id, item[])`.
- Bots: `attract`, weight by tier, while full.

### ls_supply_drop
A spot a crate falls on (`models/mil_crate.mdl`): announced, falls for `fall_secs` from under the sky
(or 2000 u up), lands with smoke, opened like a container (gold glow, red beacon until opened).
Crates are removed at the next round.
- Keys: `at` (seconds into the round, -1 = manual), `chance` (%), `fall_secs` (20), `table` (drop),
  `items` (4), `open_secs` (3), `beacon`, `target` (set off on landing).
- Forward: `ls_on_drop(ent, stage, origin[3])` (0 announced, 1 landed, 2 opened; ent = the crate) +
  the loot forwards.
- Natives: `ls_drop_call(origin[3], table[] = "")` (anywhere, returns the crate), `ls_comp_start(marker)`.
- Bots: `avoid` the landing spot while it falls, then strong `attract`.

### ls_safe_zone
The circle (2D) players must be inside; outside takes `damage` every `interval`, red flash, the
status line says how far and which way.
- Keys: `radius` (3000), `damage` (1), `interval` (1).
- Forwards: `ls_on_zone_tick(ent, id, Float:dmg)` *(handled: no damage)*, `ls_on_zone_cross(ent, id, outside)`,
  `ls_on_zone_stage(ent, stage)`.
- Natives: `ls_zone_set(ent, center[3], r)`, `ls_zone_shrink(ent, center[3], r, secs)`,
  `ls_zone_radius`, `ls_zone_center`, `ls_zone_inside(ent|0, id)`, `ls_zone_damage(ent, dmg)`, `ls_zone_next(ent|0, center[3], &radius, &closing)` (seconds to the next change, the next circle, whether it's closing now).
- Bots: `zone` (now and next circle, when it closes).

### ls_zone_shrinker
Shrinks a safe zone in stages "radius:warn:shrink:damage": warn (next circle drawn, announced,
round clock counts down), then closes in over `shrink` seconds with the stage's damage.
- Keys: `zone` (targetname, empty = first), `stages`, `start_delay` (30, -1 manual),
  `random_center` (1: each center lands inside the last circle, on open ground), `final_r`, `roundtime`.
- Forward: `ls_on_zone_stage(zone ent, stage)` when a stage starts closing.
- Natives: `ls_zone_stage(ent)`, `ls_zone_skip(ent)`, `ls_comp_start/stop`.
- Bots: the zone's `zone` line, sent at each warn.

### ls_damage_zone
Hurts players inside (fire, poison, shock, radiation, plain) every `interval`; red ring nearby,
"Danger: fire" on screen.
- Keys: area keys, `dmg` (10), `interval` (1), `kind`, `team` (who it hurts), `hud_warning`, `show`.
- Forward: `ls_on_damage_zone(ent, id, Float:dmg)` *(handled: no damage)*.
- Natives: `ls_comp_enable(ent, on)`; map logic toggles it.
- Bots: `avoid` with cost from damage per second.

### ls_timed_door
Runs `func_door`/`func_door_rotating`s named `door` (or `door=*12`, a brush model, for maps whose doors have no name): opens at `open_at`, closes at `close_at`, closes
again `open_secs` after opening, can't be used by players before `locked_until`; with `lockable` a
player of `team` holds USE by it for `lock_time` to lock it for `lock_secs`. Its doors are given the
game's "toggle" flag so they stay where they're put.
- Forwards: `ls_on_door(ent, open)`, `ls_on_door_locked(ent, id, Float:secs)`; `target` fires on opening.
- Natives: `ls_door_open`, `ls_door_close`, `ls_door_lock(ent, secs)`, `ls_door_is_open`.
- Bots: `block` while locked and closed (they go round), lifted when it opens or unlocks.

### ls_trigger_trap
Sets off its `target` entities (buttons, hurts, doors, env_*) after `delay`, hurting players inside by
`dmg`, then rearms after `rearm_secs`.
- Keys: area keys, `fire_on` (`touch`/`use`), `team_only`, `delay`, `dmg`, `rearm_secs` (5, 0 once),
  `armed`, `danger`, `trap_kind`.
- Forward: `ls_on_trap(ent, activator, victims)`.
- Natives: `ls_trap_fire(ent, activator)`, `ls_trap_arm(ent, armed)`.
- Bots: `avoid` while armed when it does damage or `danger=1`.

### ls_capture_point
Stand on it to take it: `capture_secs` alone, up to 3x faster with more (`multiplier`), frozen while
both sides are on it, decays back when nobody is (`decay`). `ffa=1`: held by one player (King of the
Hill). Ring in the owner's color, BarTime while taking.
- Keys: area keys, `capture_secs` (10), `multiplier`, `decay` (1), `team_lock`, `start_owner`, `ffa`, `target`.
- Forwards: `ls_on_capture(ent, side, id)`, `ls_on_capture_contested(ent)`, `ls_on_capture_lost(ent, side)`,
  `ls_on_capture_tick(ent, side, id)` (each second held: once with id 0, then per holder on it).
- Natives: `ls_cp_owner`, `ls_cp_progress`, `ls_cp_capturer` (-1 contested), `ls_cp_set_owner`, `ls_cp_lock(ent, secs)`.
- Bots: `goal capture` for whoever doesn't hold it, `goal defend` for the holders, `attract`.

### ls_barricade
Call of Duty style by default (`see_through 1`): nobody walks through an intact barricade (players,
bots, creatures: movement uses hull traces, which the barricade's brush (a CLIP brush filling the
opening is ideal) or box stops), but bullets and sight pass the gaps: a point trace that hits the
barricade or one of its `boards=` brushes carries on past it (an FM_TraceLine hook), and the
entity carries `pev_iuser4 = 1` (the bots' shoot-through marker). Boards disappear one by one as
it weakens and come back one by one as it's repaired; broken, the opening is open to everyone;
it re-forms only when nothing stands in it and no creature is within 250 units. `see_through 0`
is a plain solid wall.
A wall (a brush in the map; in a pack, a box of `size`, stretched wall to wall with `fit=x|y`, drawn
as a beam fence that goes from green to red with health, or shown with `model`; or `adopt=` an
existing `func_wall`/`func_breakable` by name or `*model`) with `hp`; shots and grenades break it (its own team
can't, unless `friendly_damage`), it tints as it weakens, breaks with wood gibs. Its team holds USE
on it for `repair_secs` to add a quarter (`repair_cost` money each).
- Forwards: `ls_on_barricade_damaged(ent, attacker, hp)` (each quarter lost), `ls_on_barricade_broken(ent, attacker)`,
  `ls_on_barricade_repaired(ent, id, hp)`; `target` fires when broken.
- Natives: `ls_barricade_hp`, `ls_barricade_set_hp`, `ls_barricade_repair(ent, id = 0)`.
- Bots: `block` while standing, `goal defend` for its team; cleared when broken.

### ls_wave_spawner
Waves shared by every spawner: wave n gets `wave_min`..`wave_max` enemies (linear over `waves`) from
each spawner, one every `rate` s within `radius`. Each enemy: `ls_on_wave_spawn` (a mode spawns its
own creature and calls `ls_wave_track`); otherwise a dead player of the spawner's `team` comes back
there (bots first; people too with `humans=1`). Cleared when all are spawned and dead.
- Keys: `team` (1), `wave_min` (4), `wave_max` (12), `waves` (10), `rate` (1.5), `radius`, `types`,
  `auto` (start by itself after `prepare`, next wave `between` s after a clear), `humans`, `target` (on clear),
  `air` (1: an **air spawner**, where fliers come in; a spawner placed 96+ units over the floor is one too).
- Air spawners (the round table): fliers (`movement = fly` types: the controller, the stukabat) come in only
  there, never through the ground spawners and the gates; a flocking type (`flock`, the stukabat 3-5) comes as a
  flock, out of the asking spawner's share. Air spawners don't take a share of the walkers. Put them where the
  map's air reaches the fight: under a broken skylight, high in a hangar, just inside a wall's CLIP line. A map
  with none gets each flier's stand-in (the log says so once), and the Last Stand kit check says "no airspace
  for fliers".
- Forwards: `ls_on_wave_start(wave)`, `ls_on_wave_spawn(ent, wave, origin[3], types[])` *(handled: you spawned it)*,
  `ls_on_wave_cleared(wave)`.
- Natives: `ls_wave_start(wave = 0)`, `ls_wave_stop`, `ls_wave_current`, `ls_wave_alive`, `ls_wave_track(ent)`.
- Bots: the defending team `avoid`s the spawn area a little.

### ls_extraction_zone
Open from `open_at` to `close_at`; a player of `team` inside for `hold_secs` (BarTime, rescue icon,
50% faster per extra player with `shared`) pays `cost` and extracts: out of the round with no death
counted (`action=spectate`), weapons taken (`strip`) or nothing (`none`).
- Forwards: `ls_on_extract_open(ent, open)`, `ls_on_extracting(ent, id, Float:secs)`,
  `ls_on_extract(ent, id)` *(handled: skip the action)*; `target` fires per extraction.
- Natives: `ls_extract_open(ent, open)`, `ls_extract_is_open`, `ls_extracted(id)`.
- Bots: `goal extract` while open.

### ls_checkpoint
Race gates, `order` 1..N; passing them in order, the last finishes a lap (time shown).
- Keys: area keys, `order`, `team`, `target`.
- Forwards: `ls_on_checkpoint(ent, id, order)`, `ls_on_lap(id, lap, Float:secs)`.
- Natives: `ls_checkpoint_of(id)`, `ls_checkpoint_laps(id)`, `ls_checkpoint_reset(id = 0)`.
- Bots: `goal <bot> go_hold` at their next checkpoint (checkpoint 1 at round start).

### ls_moving_platform
Watches a `func_train`/`func_plat`/`func_tracktrain` named `platform`; sets it off at `auto` seconds.
- Forward: `ls_on_platform(ent, moving)`.
- Natives: `ls_platform_go`, `ls_platform_moving`.
- Bots: `platform` lines (stopped/moving and where), for the brain's ride rule.

### ls_player_class
A class: `hp`, `armor`/`helmet`, `speed`, `gravity`, `weapons`, `model`, `limit`, `team`; picked from
`say /class` (`menu=1`) or given by a mode; `default=1` gives it to the team's classless players.
Applied at spawn (or at once in the first 15 s of a round).
- Forward: `ls_on_class(id, name[])` *(handled: refused)*.
- Natives: `ls_class_set(id, name[])`, `ls_class_get`, `ls_class_menu(id)`, `ls_class_find(name[])`.
- Bots: `profile <bot> <bot_profile>` when the key is set.

### ls_meeting_point
A player inside holds USE for 1 s (`calls` per round, after `cooldown`): everyone alive gathers in a
circle around it, frozen, for `duration` s; a vote menu (`say /vote`) opens after 3 s; the most votes,
if more than "skip" and no tie, is voted out (killed, no frag lost).
- Keys: area keys, `duration` (45), `cooldown` (60), `calls` (1), `callers` (1 = only the mode),
  `freeze`, `gather`, `target` (fires at the end, activator = who went).
- Forwards: `ls_on_meeting_start(ent, caller)`, `ls_on_meeting_vote(ent, voter, target)`, `ls_on_meeting_end(ent, ejected)`.
- Natives: `ls_meeting_call(ent, caller)`, `ls_meeting_end`, `ls_meeting_active`, `ls_meeting_vote(voter, target)` (bots vote through this).
- Bots: `goal all meeting` for the length of the meeting.

## Any component (natives)

`ls_comp_create`, `ls_comp_remove`, `ls_comp_is`, `ls_comp_kind`, `ls_comp_find(classname, start)`
(entity order), `ls_comp_by_name`, `ls_comp_count`, `ls_comp_get/getf/set` (set re-reads the key at
once), `ls_comp_enable/enabled`, `ls_comp_start/stop(ent|0)`, `ls_comp_reset(ent|0)`,
`ls_comp_load_pack(path under configs/)`, `ls_comp_inside(ent, id)`, `ls_comp_brain()`,
`ls_comp_bots_hint(line)`, `ls_give_item(id, item)`, `ls_comp_state(ent)` (crate full/empty, spawner there/taken, extraction open, barricade standing, supply crate falling/landed/opened). Forward `ls_on_component(ent, kind[])` when one is ready.

## Example: King of the Hill in a few lines

```pawn
#include <amxmodx>
#include <loner>          // brings ls_components.inc

new g_score[33];

public plugin_init() { ls_register_mode("koth", "King of the Hill", "1.0", "me"); }

public ls_on_capture(ent, side, id)   { ls_announce(0, 3.0, "New king!"); }
public ls_on_capture_tick(ent, side, id)
{
	if (id && ++g_score[id] >= 120)
		ls_announce(0, 5.0, "We have a winner!");
}
```
with `ls_capture_point x y z ffa=1 radius=160` in the map's pack.

## Tested

On a dedicated server (CrossOver HLDS clone, de_dust2, 10 bots, a test pack plus components made
from a test plugin through the natives): capture with contest and ticks, zone shrink with crossing
and damage ticks, weapon spawner pickups, crates opened by bots, supply drop announce/land/open with
items, barricade broken by damage, extraction (BarTime, action none), a class with weapons/HP/speed,
waves respawning dead T bots and clearing, round resets; on cs_assault: a timed door found by brush
model opening and closing on time, a trap fired with victims, checkpoints and a lap, a meeting called,
voted on and a bot voted out. Not yet: platforms, the beams' and HUD's look on a real client, the radar
trick, and `ls_mode` with W2's brain.

<!-- ==== W3: Battle Royale pieces ==== -->
## Battle Royale pieces

Player systems any mode can switch on (Battle Royale does), each with natives and forwards in
`ls_components.inc` ("W3: Battle Royale pieces") so Game Mode Studio can use them too.

### Healing items
Bandage (+15 up to 75, 3 s), medkit (full health, 7 s), energy drink (4 s, then +40 over 10 s and 8 %
more speed). Loot items `bandage`, `medkit`, `drink` (`bandage:3` gives three).
- `ls_heal_carry 1`: carried, up to `ls_heal_limits` ("6 2 3": bandages, medkits, drinks), and used with
  F (the flashlight key, `ls_heal_key 1`: the one that helps, or a menu when there's a choice), `say /heal`
  (menu) or the console command `ls_heal [bandage|medkit|drink]`. A progress bar runs for `ls_heal_secs`
  ("3 7 4"); no shooting meanwhile, moving stops it. `ls_heal_carry 0` (default): they heal at once when
  picked up (a medkit +50, as before).
- Slot 5 (`ls_heal_slot 1`, the default, with `ls_heal_carry 1`): each kind carried is also its own entry
  in slot 5 (the bomb's slot), picked with 5 (again for the next kind) or the mouse wheel like grenades,
  with its count on the ammo counter; attack uses it, putting it away stops the heal. F and `say /heal`
  work as well, on the same counts. Under the hood one item (the game's `weapon_c4`, marked, no bomb in
  hand) and three HUD entries (`weapon_lsbandage`/`lsmedkit`/`lsdrink`, icons `sprites/lsheal_hud1/2.spr`,
  made by `scripts/heal-icons/`); someone carrying a real bomb gets F and the menu only. Bots heal the
  same way and take the item out while they do.
- Natives: `ls_heal_give(id, kind[], n = 1)`, `ls_heal_count(id, kind[] = "")`, `ls_heal_use(id, kind[] = "")`,
  `ls_heal_cancel(id)`, `ls_heal_using(id)`. Forward `ls_on_heal(id, kind[], stage)` (0 starting *(handled:
  refused)*, 1 used, 2 stopped).
- Bots (`ls_heal_bots 1`): a hurt bot not hit for 4 s with no enemy in sight within 1500 u uses the best one,
  standing still; hit while healing, it stops and fights. The brain hears `ls_mode heal <bot> <kind> <secs>`
  when one starts, `ls_mode heal <bot> -` when it ends, and `ls_mode heals <bot> <bandages> <medkits>
  <drinks>` whenever what it carries changes; it can start one itself (in cover) with the server command
  `ls_comp_heal <bot> [kind]`.

### Armor levels
`ls_armor_levels 1`: vests and helmets come in levels 1-3 (loot `vest1`..`vest3`, `helmet1`..`helmet3`;
`vest` = a level-1 vest, `vesthelm` both at level 1).

| Level | Vest armor points | Body hit gets through (after the game's own vest) | Helmet takes before breaking | Head hit gets through |
|---|---|---|---|---|
| 1 | 100 | 100 % | 100 | 70 % |
| 2 | 120 | 85 % | 150 | 60 % |
| 3 | 150 | 70 % | 200 | 45 % |

A vest that runs out of armor points is gone (level 0); so is a helmet. A higher level is picked up
over a lower one, the same level only when yours is half gone. Levels off: `vestN`/`helmetN` are plain
armor. Natives `ls_armor_set(id, vest, helmet)` (-1 keeps one), `ls_armor_get(id, &vest, &helmet)`
(returns armor points); forward `ls_on_armor(id, vest, helmet)`. Bots see the armor points as usual.

### Scarce ammo
`ls_ammo_scarce 1`: a gun found on a spawner or in a crate comes with its magazine and `ls_ammo_mags` (1)
more; the loot item `ammo` gives two magazines for each gun carried (taken only by someone with a gun that
isn't full). Typed ammo, any time: `ammo:762`, `ammo:556`, `ammo:9mm`, `ammo:45`, `ammo:338`, `ammo:57`,
`ammo:50`, `ammo:357`, `ammo:12g`, `ammo:box` (M249) or `ammo:<weapon>` (two magazines' worth),
`ammo:762:60` for 60 rounds; reserve ammo is kept per type even without the gun, as in the game.
No natives of its own: `ls_give_item(id, "ammo:762")`.

### Rarity glow
White, green, blue, purple, gold for tiers 1-5 (tier 1 was gray before). Crates and spawners glow by
their tier as before; with `ls_rarity_glow 1` a weapon spawner glows by its item's own rarity and guns
players drop (weaponboxes) glow too. An item's rarity is the highest tier the loot tables give it, else
by what it is (AWP/M249/auto-snipers 5, AK/M4/SG552/AUG 4, FAMAS/Galil/P90/XM1014 3, SMGs/M3/Scout/Deagle
2; medkit 3, drink 2, bandage 1; armor by level). Natives `ls_item_tier(item[])`, `ls_glow(ent, tier)`.

### Death crates
`ls_death_crates 1`: a killed player drops one crate (the game's own dropped gun is taken out) with
everything they had: guns with their magazine and spare ammo, grenades, healing items, armor (level and
what's left of it). It glows by the best thing in it. USE (looking at it) opens a menu: pick an item (a gun
in that slot, or your armor, goes into the crate in its place), or "Take everything that fits" (which also
takes the rounds out of guns left behind for a gun of yours that uses them). Empty
crates go; all go at the next round. Bots standing by one take what helps (a gun of a higher rarity than
theirs, a pistol, healing items, better armor, grenades, and rounds for their guns) and are drawn to it
(`attract`, weight by rarity).
- Item text: `ak47@30@60` (gun@magazine@spare), `he`, `bandage:3`, `vest2@85` (armor points), `helmet1@60`.
- Natives: `ls_crate_make(origin[3], items[] = "", name[] = "")`, `ls_crate_add(ent, item[])`,
  `ls_crate_count(ent)`, `ls_crate_item(ent, i, out[], len)`, `ls_crate_open(id, ent)`. Forwards
  `ls_on_death_crate(ent, victim)`, `ls_on_crate_take(ent, id, item[])` *(handled: refused)*.
- `ls_comp_players` (server console) lists each living player's guns, ammo, armor and healing items, and
  the crates on the ground. Each round logs one line: healing items used, armor found by level, death
  crates made / searched / items taken.

### Match HUD
`ls_match_hud 1` (or `ls_match_hud(true)`): for each person, at the top, ALIVE (players left), their
KILLS and the zone's timer ("Zone closes in 1:20", "ZONE CLOSING 0:12"), or the mode's own words in its
place (`ls_match_hud_text("Loot up: fighting in 12 s")`, "" for the zone again); under it, once the next
circle is shown, how far outside it they are ("Next zone: 120 m to your left") with a dot at its middle on
the radar (a spare player slot's dot, unverified on the stock client), their armor levels and healing items. On the right, the kill feed (who, with what, how many are left; 8 s a line) and,
in squads, their squad mates with health. A player who's killed watches their killer from 3.5 s (the
game's `specmode`/`follow`, unverified on a real client). Natives `ls_match_hud(on)`,
`ls_match_hud_text(text[])`, `ls_feed(text[])`, `ls_kills(id)`, `ls_spectate(id, target)`.

### Drop-in
`ls_drop_in(id, spot[3] = {0,0,0}, height = 0.0)`: the player starts as high over the spot as the sky
allows (up to `height`, else `ls_drop_height`, 3000), falls at 0.2 gravity steering as they like (bots
come straight down), takes no damage until they land (the zone's damage excepted: it reaches anyone outside
it, in the sky too), then `ls_on_landed(id)`. Water up to the waist counts as down. A fall that takes far
too long (half again its time from that height, plus 6 s: a game that sends no movement never falls) is put
down on what's under it, else on its landing spot. Spot 0 0 0: a spread-out
landing spot (of a few random `br_drop` markers, or respawn points, the one furthest from others' drops).
Nobody lands within 96 u of another. `ls_drop_spot(near[3], out[3], layer[] = "")`: the open landing spot
nearest a point (markers tagged `layer=below|surface|high` first when a layer is given; spots others drop
on count 1500 u further). `ls_dropping(id)`, `ls_drop_reset()` (a new game), `ls_drop_land(id = 0)` (the drop window is over:
anyone still falling is put down now).

### Squads and the squad lobby
- `ls_squad_max(size)` (1 solo, 2 duos, 4 squads), `ls_squad_set(id, squad)`, `ls_squad_get(id)`,
  `ls_squad_count(squad, alive = false)`, `ls_squads_alive(&last = 0)` (sides left: squads, and players in
  none), `ls_squad_short()` (a squad short of players with someone alive: for a late joiner),
  `ls_squad_code(squad, out[], len)`. Forward `ls_on_squad(id, squad)`.
- Squad mates can't hurt each other (`ls_squad_ff 0`), see a marker over each other's heads and a dot on
  the radar (`ls_squad_markers 1`; the radar dot is unverified on a real client), and the match HUD lists
  them. Bots are told (`ls_mode role <id> sq<N>`, `friend @sqN @sqN 1`).
- **The lobby:** `ls_squad_lobby(secs)`: nobody gets hurt; a top line counts down and shows your squad and
  its code. `say /squad` (or `ls_squad`): start a squad, invite someone (a person gets a Join / No thanks
  menu, a bot just joins), leave; `say /squad ABCD` joins the squad with that party code. When it ends
  (`ls_on_lobby_end(squads)`) the squads are filled (`ls_squad_fill()`): squads people made stay; people
  from one address, or one LAN (same /24 private network), go together; people alone join a squad with
  people that's short; then bots fill every squad up to the size. With `ls_squad_teams 1` odd squads are
  Terrorists and even ones Counter-Terrorists (the scoreboard's colours). **The server can't see Steam
  friend lists**: friends who aren't on one network team up with `/squad` or a code.
<!-- ==== end W3 ==== -->

<!-- ==== W1: Last Stand pieces ==== -->
## Last Stand pieces

Zombie-survival upgrades any mode can use (Last Stand does), with natives and forwards in
`ls_components.inc` ("W1: Last Stand pieces"). Each buyable one is offered to bots through W2's
`ls_mode offer <bot> <perk|bench|box|trap> x y z ent cost [order]` every 8 s (`bots=0` on a component
turns that off); the bot walks there and holds USE, and the component does the buying.

### Player modifiers
`ls_player_mod(id, what[], mult)`: `health_max`, `speed`, `reload` and `deploy` (times: 0.6 = 40 %
faster), `damage`, `revive_time` (times), `fire_rate` (1.25 = 25 % faster). The mode's value times the
perks'; cleared when the player dies. `ls_player_mod_get`, `ls_player_mod_clear`.

### Perks and ls_perk_machine
Tough (+50 % max health), Quick hands (reloads and swaps 40 % faster), Double tap (+25 % damage), Quick
revive (revives in 2 s instead of 4; alone, gets back up once by themselves), Light feet (+10 % speed).
Kept until the player dies or goes down.
- **ls_perk_machine:** sells one perk; hold USE at it. Keys `perk` (tough, hands, doubletap, revive,
  feet), `price` (1500), `price_step` (1000 more per perk owned), `max_perks` (4), `model`, `team`, `bots`.
- Natives: `ls_perk_give`, `ls_perk_has`, `ls_perk_count`, `ls_perk_clear`, `ls_perk_buy(id, perk[], tell)`
  (the default prices, for a menu), `ls_perk_price`, `ls_perk_tags` (for a HUD). Forward
  `ls_on_perk(id, perk[], price)` *(handled: refused)*.

### The downed state
`ls_down_enable(on, bleed_secs = 30, team = 0, lose_perks = true)`: a hit that would kill a player of
`team` puts them down instead (1 HP, red glow, crawling, creatures ignore them, nothing hurts them). A
teammate within 80 u holding USE for 4 s (bots: standing there) gets them up with 50 HP; they bleed out
after `bleed_secs`. The two nearest bots are sent to revive (`goal use`, priority 75).
- **How it looks and plays:** a downed player (people and bots alike) lies on the ground (a CS death sequence held on
  its last frame; the server's hitboxes follow it) and crawls at 50, sees from 14 units up with a red pulse that
  grows as bleeding out nears and a bleed-out bar, and holds only a pistol (theirs, or a glock/usp by team that's
  taken back after). Getting up brings back the view, the animation and the gun they had. `ls_down_list` (server
  console) prints each downed player's pose, view, weapon and time left.
- `ls_down_revive_pay` (or `ls_down_revive_pay(amount)`): money for getting a teammate up, once a downing, not for
  getting yourself up ("+$150 revive"); bots get it too. 0 = off (default); Last Stand pays $150, Battle Royale nothing.
- `ls_down_finish 1` (Battle Royale knock-downs): a downed player has `ls_down_hp` (100) health and players who
  aren't their friends (squad mates, else teammates) can finish them; everything else still can't hurt them.
- Natives: `ls_is_down`, `ls_down(id)`, `ls_revive(id, by)`, `ls_down_left(id)`. Forwards
  `ls_on_down(id, attacker)` *(handled: they die as usual)*, `ls_on_revive(id, by)`, `ls_on_bled_out(id)`.

### Weapon levels and ls_upgrade_bench
A gun's level (1, Mk II, Mk III) stays with the gun entity (`pev_iuser3`), dropped or picked up.
- **ls_upgrade_bench:** hold USE with a gun in hand. Keys `price2` (3000), `price3` (6000),
  `level3_from` (wave 12), `dmg2` (1.4), `dmg3` (1.9), `model`, `team`, `bots`. An upgrade also gives a
  magazine and a half and fills the reserve.
- Natives: `ls_weapon_level(id, weapon = 0)`, `ls_weapon_set_level(weapon, level)`, `ls_bench_use(id, tell)`.
  Forward `ls_on_weapon_upgraded(id, weapon, level, price)`.

### ls_mystery_box
A random gun for `price` (950) from `guns` (`gun:weight ...`); the old gun of that slot is dropped. The
`super` gun (m249) comes as a Mk II with `super_clip` (150) rounds. Of the boxes in one `group`, one is
out at a time; after `moves_after` uses ("4-8") it moves to another. `ls_box_use(ent, id, tell)`;
forward `ls_on_box(ent, id, weapon[])` *(handled: nothing given, nothing paid)*.

### Paid timed trap (ls_trigger_trap)
With `fire_on=use` and a `cost`, a player holding USE at the trap's spot pays and sets it off; with
`active_secs` it then stays on that long, hurting creatures inside by `creature_dps` (80) plus
`creature_dps_pct` (0.16) of their health a second and players by `player_dps` (4, never below 5 HP),
then recharges `rearm_secs`. `bots_auto=1`: a bot within 700 u with $2500 to spare switches it on when 6+
creatures are within 300 u.

### ls_pickup
`ls_pickup_spawn(kind[], origin, life = 25, model[], r, g, b, team)` drops one (spinning, glowing,
blinking its last 5 s); a player of `team` walking within `radius` (56 u) takes it. Forward
`ls_on_pickup(ent, id, kind[])` *(handled: it stays)*. Last Stand's power-ups are these.

### ls_shop
A counter (a point with a `radius`, 128, or a brush): a player inside presses USE for a menu of priced
items. `items` = `Name|price|give|what; ...`, where give is anything `ls_give_item` gives (ammo,
vesthelm, hp:50, hegrenade, weapon names) or `@word`, which the mode hands out in `ls_on_shop_buy`.
Armor and health lines are greyed when full. Keys `price_rise` (dearer by this share each wave), `scale`,
`upgrades=1` (the perks and the gun upgrade, when the map has no perk machine or bench), `buy_menu=1`
(the game's buy menu as the last line), `keeper` (barney, gman, none, or a model loaded with the map;
he stands by the counter, turns to whoever is near, fidgets, nods and says a line after a purchase),
`keeper_name`, `greet` (said to someone walking in, their first 3 visits), `hint` (shown on walking in),
`title`, `open`, `team`. Walking out shuts the menus.
A shop made while the map runs (`ls_comp_create`, a Studio mode) can only show a keeper whose model loaded with the
map: list them in `ls_shop_keepers` ("barney gman models/x.mdl") in the mode's cfg, which runs before the map loads;
otherwise a CS player model stands in, without gestures. Last Stand's keeper (`lst_shopkeeper`) is loaded by itself.
- Natives: `ls_shop_buy(ent, id, item[], tell)` (by name or give; bots buy with it), `ls_shop_price(ent, item[])`,
  `ls_shop_menu`, `ls_shop_open(ent, open)`, `ls_shop_is_open`, `ls_shop_at(ent, id)`, `ls_shop_why(reason[])`.
- Forwards: `ls_on_shop_item(ent, id, item[])` *(handled: greyed, with ls_shop_why's reason)*,
  `ls_on_shop_buy(ent, id, item[], price)` *(handled: refused)*. Last Stand's armory is one of these.

### Turrets
Friendly creatures (the game DLL's `friendly=1 owner=`, brain ls-next3 cfd2c3d or later): they shoot creatures,
creatures go for them, players' shots don't hurt them and their kills are the owner's.
`ls_turret_setup(price, life, per_player, type[], health, bots)` turns them on (price 0 = off);
`ls_turret_config(on, price, life, per_player, type[], health, bots)` is the same with on/off apart, so price 0
is free (Last Stand's armory uses it: its ON column, bots included, and its PRICE). A player
gets a kit from a shop line with `give=turret` (or `ls_turret_give`) and presses USE where it should
stand; it goes 64 u in front of them on the floor, if there's room and no other turret within 80 u. Bots
are offered one at a gate (`offer <bot> turret x y z 0 cost`) and pay and place it where they hold USE
within 450 u of that point. It goes after `life` seconds (150; 0 = until destroyed). Natives
`ls_turret_give`, `ls_turret_kits`, `ls_turret_place(id, pay)`, `ls_turret_spawn(owner, origin, yaw)`,
`ls_turret_count`; forward `ls_on_turret(ent, owner)`. The type must be precached (`ls_creature_precache`).
Plugins should skip friendly creatures (`pev_team` 1) when they count or hurt enemies; the paid trap does.

### The round table (ls_wave_table)
Zombie-survival rounds on the map's `ls_wave_spawner`s. `ls_wave_table(section[], team, creatures)` turns it
on; each `ls_wave_start(n)` then plans the round and the spawners make the creatures (a plugin that handles
`ls_on_wave_spawn` still comes first):
- **How many:** (11 + 1.4 per round + a few more in rounds 1-4) x (0.5 + 0.2 per defender, up to 16) x the
  mode's count scale; 60 % of that in a boss round, 70 % in a pack round. Alive at once: `ls_wave_cap(n)`, or
  16 + 2 per defender (20-96), never over the game DLL's adaptive cap (followed through the round).
- **Which:** types unlock by round (zombie 1, runner 2, babycrab and spitter 4, brute 5, vortigaunt 8,
  assassin 9, soldier 10, controller 12, stukabat 14; the fliers 4 rounds sooner with `ls_wave_fliers(2)`, never
  with `ls_wave_fliers(0)`: their stand-ins instead; Last Stand's `lst_fliers`), picked by role (fodder, flankers, ranged, tanks: the
  others grow each round) and weight; a type the server lacks gets its stand-in. Walkers start running from
  round 3 (+10 % a round, 72 % at most). A baby garg at round 7, a garg or gonarch every 5 rounds from 10,
  a hound pack or snark swarm every 6, heavies from round 11; tiers 2 and 3 from rounds 15 and 20
  (`ls_wave_tiers`).
- **Health:** the type's table health x (1 + 4 % a round to round 9, then x1.1 a round) x (0.8 + 0.1 per
  defender, up to 16; +2 % each past that) x the mode's health scale; bosses and heavies little of the team
  factor; pack rounds 80 %.
- **A waves.ini section** (`configs/gamemodes/waves.ini`, written by the Creature Studio) replaces the mix:
  `boss`, `boss_every`, `count_scale`, `hp_scale`, `type_hp` (1: the types' own health) and
  `wave N | N-M | N+ = type weight ...` rows.
- **How the creatures act:** by default they hunt the defenders from anywhere (`aggression 1`) and never flee
  (`flee_hp 0`). `ls_wave_creature_ai(hunt, flee)` sets the mode's own (flee 1: the type's flee point). A waves.ini
  section's `hunt = 0` / `flee = own`, or `hunt=0 flee=own` in one wave's line, override it for those waves.
- **Fliers:** `ls_wave_fliers(mode)` (0 off, 1 the table, 2 earlier); `ls_wave_airspace(Float:out[3])` (air
  spawners on the map, out = the first). A round that can bring fliers sends the bots `ls_mode airwatch` at the
  first air spawner (one defender keeps an eye on it). Whether a type flies (and its flock) comes from the brain
  (`ls_creature info`, ls_creature_ver 5).
- Natives: `ls_wave_table_off`, `ls_wave_scale(count, hp)`, `ls_wave_cap`, `ls_wave_cap_now`, `ls_wave_planned`,
  `ls_wave_spawned`, `ls_wave_kind(out[], len)` (0 normal, 1 boss, 2 pack), `ls_wave_hp_mult`,
  `ls_wave_type_pay(type[])`, `ls_wave_is_big(type[])`, `ls_wave_types(out[], len, upto)` (for
  `ls_creature_precache`), `ls_wave_creatures_ok` (false once creatures wouldn't spawn and dead players of
  the spawners' team were used instead). Last Stand runs on it.

### Creatures
Forward `ls_on_creature_hurt(ent, attacker, dmg, headshot)` after each hit (the damage modifier and gun
level are applied to players' hits on creatures and on players).

### Last Stand's kit markers
`lst_perk` (`perk=`), `lst_bench`, `lst_box` and `lst_trap` (`size` or `radius`: the area; fire_on=use,
cost 1000, active_secs 30, rearm_secs 45 unless given) ls_markers are these components, for the
Counter-Terrorists unless `team` says otherwise.
<!-- ==== end W1 ==== -->
