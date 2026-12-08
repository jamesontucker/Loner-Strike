# Loner-Strike bot API (for plugin authors)

Loner-Strike's bots are Condition Zero's bots with a new brain (a ReGameDLL fork). Any AMX Mod X
plugin can drive them: give a bot an enemy, make it leave someone alone, freeze it, send it
somewhere, keep its knife out, mark an entity to attack, make a player a zombie, and ask what a
bot is doing. If you've written for SyPB or E-Bot, the [porting table](#porting-from-sypb-and-e-bot)
maps their natives to ours.

- Include: `plugins/scripting/include/ls_bots.inc` (`#include <ls_bots>`)
- Plugin: `gm_botapi.amxx` (always on in Loner-Strike; library `ls_bots`)
- Example: `plugins/scripting/examples/ls_bots_example.sma`
- Game DLL side: `ls_bot` in `cs_bot_ls.cpp` and `cs_bot_ls_api.cpp`, `ls_mode` in
  `cs_bot_ls_modes.cpp` (the fork's `regamedll/dlls/bot/`)

## Getting started

```pawn
#include <amxmodx>
#include <ls_bots>

public plugin_init()
{
    register_plugin("Boss Fight", "1.0", "you")
    register_clcmd("say /boss", "cmd_boss")
}

public cmd_boss(id)
{
    if (!lsbot_api_version())
        return PLUGIN_CONTINUE      // not Loner-Strike's bots: do it your old way

    for (new bot = 1; bot <= MaxClients; bot++)
    {
        if (!lsbot_is_ours(bot) || get_user_team(bot) == get_user_team(id))
            continue
        // fight the boss first, nobody else, and go looking for them for 30 s
        lsbot_set_enemy(bot, id, 30.0, LSB_ENEMY_ONLY | LSB_ENEMY_HUNT)
    }
    return PLUGIN_CONTINUE
}
```

Your plugin still loads on a server without Loner-Strike: every `lsbot_` native then does nothing
and returns 0, and `lsbot_api_version()` returns 0. `ls_bots.inc` sets that up with its own
`plugin_natives()`. If your plugin has a `plugin_natives()` of its own, put
`#define LSB_OWN_PLUGIN_NATIVES` before `#include <ls_bots>` and call `lsbot_optional()` from yours.
With `loner.inc` as well, include `loner.inc` first; its filters cover both.

**Conventions.** `bot` is a player index. A native given a human, or a bot that isn't ours, does
nothing and returns 0. Times are seconds from now: `LSB_FOREVER` (-1.0) lasts until you clear it,
and 0.0 clears it. Overrides belong to that bot: if it leaves and another bot takes its slot, the
new one starts clean, and a map change clears everything.

## Natives

### Is it ours?

| Native | What it does |
|---|---|
| `lsbot_api_version()` | The API's version in the game DLL (1 and up); 0 when it isn't our brain. |
| `bool:lsbot_is_ours(id)` | True for a bot run by our brain, alive or not. |
| `bool:lsbot_brain_on()` | False in modes where a plugin steers the bots and the brain is switched off (surf, deathrun, Hide and Seek, our own Zombie Plague). |

### Enemies

| Native | What it does |
|---|---|
| `lsbot_set_enemy(bot, target, Float:secs = 10.0, flags = 0)` | Whenever the bot sees `target`, it fights them first (always noticed, no "didn't see them" roll). `LSB_ENEMY_ONLY`: nobody else while it lasts. `LSB_ENEMY_HUNT`: also goes after them when they're out of sight. The target has to be an enemy to the bot: for a teammate, set `LSB_FOE` first. |
| `lsbot_get_enemy(bot)` | The player it's fighting or watching now (0 none). |
| `lsbot_clear_enemy(bot)` | Ends `lsbot_set_enemy` and its hunt. |
| `lsbot_ignore(bot, target, Float:secs = LSB_FOREVER)` | It never shoots at or chases `target`; `target` 0 means everyone. |
| `lsbot_unignore(bot, target = 0)` | Ends an ignore (0: all of them). |
| `lsbot_set_relation(id, other, relation)` | How `id` sees `other`: `LSB_FRIEND`, `LSB_FOE` or `LSB_NORMAL` (the teams decide). One way only: call it twice for both ways. Use it for squads in free for all, traitors, or a zombie on the same team. |

```pawn
// a VIP that every bot leaves alone for the first 10 seconds
for (new bot = 1; bot <= MaxClients; bot++)
    if (lsbot_is_ours(bot))
        lsbot_ignore(bot, vip, 10.0)
```

### Movement and looking

| Native | What it does |
|---|---|
| `lsbot_freeze(bot, Float:secs = LSB_FOREVER)` | No walking, strafing or jumping. It still turns and shoots. 0.0 lets it go. |
| `lsbot_look_at(bot, const Float:origin[3], Float:secs = 2.0)` | Its eyes on a spot. Aiming at an enemy still wins. |
| `lsbot_look_at_entity(bot, ent, Float:secs = 2.0)` | Its eyes follow an entity until the entity is gone. |
| `lsbot_go_to(bot, const Float:origin[3], prio = 90, Float:secs = LSB_FOREVER, Float:radius = 0.0)` | Walks there along the nav mesh and holds near the spot. `prio` is 0-100: from 90 it goes at once; from 30 to 89 its personality may wait a moment or turn it down; below 30 it's a hint that some bots take up. `radius`: how close counts as there (0: the brain's default). |
| `lsbot_go_to_entity(bot, ent, prio = 90, Float:secs = LSB_FOREVER, Float:radius = 0.0)` | The same, following the entity as it moves (resent twice a second) until it's gone. |
| `lsbot_follow(bot, leader, Float:secs = 20.0)` | Follows a teammate for a while (not while it's in a fight). |
| `lsbot_stop(bot)` | Ends everything this API set on the bot: goals, enemy, ignores, freeze, look, blocks. |

The bot keeps fighting while it walks to a goal. To make it walk past enemies, add `lsbot_ignore(bot, 0, secs)`.

### Weapons

| Native | What it does |
|---|---|
| `lsbot_block_pickup(bot, Float:secs = LSB_FOREVER)` | It touches no weapon on the ground (and not the bomb). |
| `lsbot_block_reload(bot, Float:secs = LSB_FOREVER)` | It never presses reload. The game still reloads an empty gun by itself, as it does for anyone. |
| `lsbot_force_knife(bot, Float:secs = LSB_FOREVER)` | The knife stays out, even in a fight. 0.0 gives the gun back at once. |
| `lsbot_force_fire(bot, Float:secs = 1.0, secondary = 0)` | Holds the trigger (`secondary` 1: right click), aimed wherever it looks. Pistols are tapped. |
| `lsbot_set_clip(id, clip)` | Sets the clip of the gun in anyone's hands. |

### Entities and areas (every bot)

| Native | What it does |
|---|---|
| `lsbot_mark_entity(ent, action, Float:value = 1.0, Float:radius = 200.0, Float:secs = LSB_FOREVER)` | `LSB_ATTACK`: bots shoot it when they see it (`value` = threat, 1 normal; not players: use `lsbot_set_enemy`). `LSB_AVOID`: bots keep `radius` away from it as it moves (`value` = path cost 1-10, -1 never walk there). `LSB_GOTO`: bots are drawn to it (`value` = weight 0-1). Up to 16 attack marks and 32 marks in all. |
| `lsbot_unmark_entity(ent)` | Ends every mark on it. |
| `lsbot_enemy_class(const classname[], Float:threat = 1.0)` | Every entity of a class gets shot (0.0: not any more). For monsters and NPCs. |
| `lsbot_add_avoid(const tag[], const Float:origin[3], Float:radius, Float:cost = -1.0, Float:secs = LSB_FOREVER, team = 0)` | A circle bots keep out of. `team`: 0 everyone, 1 only T bots, 2 only CT bots. `tag` is your name for it (up to 23 letters). |
| `lsbot_add_attract(const tag[], const Float:origin[3], Float:radius, Float:weight = 0.5, Float:secs = LSB_FOREVER, team = 0)` | A circle bots are drawn to. |
| `lsbot_remove_area(const tag[])` | Takes an avoid or an attract away. |

```pawn
// a boss NPC everyone shoots, and its fire aura nobody walks into
lsbot_mark_entity(boss, LSB_ATTACK, 3.0)
lsbot_mark_entity(boss, LSB_AVOID, -1.0, 150.0)
```

### Roles, zombies, the mode

| Native | What it does |
|---|---|
| `lsbot_set_role(id, const role[])` / `lsbot_get_role(id, out[], len)` | A role name the brain and other plugins act on (`"zombie"`, `"vip"`, `"medic"`); `""` for none. It's `ls_mode role`, so `@role` works in `ls_mode` commands. |
| `lsbot_set_zombie(id, bool:zombie)` / `bool:lsbot_is_zombie(id)` | A zombie for the bots: the role `"zombie"` (`"human"` when false). For a zombie mod gm_botapi doesn't know; the known ones are followed by themselves (below). |
| `lsbot_detected_mod()` | The mod gm_botapi recognized (`LSB_MOD_*`). |
| `lsbot_set_mode(const id[])` | Tells the brain the mode's id (`ls_mode set`; `""` off). |

### What a bot is doing

| Native | What it does |
|---|---|
| `lsbot_get_state(bot, out[], len, &task = 0)` | Its state's name (Idle, Hunt, Attack, MoveTo, Buy, PlantBomb, DefuseBomb, Hide, EscapeFromBomb, Follow, UseEntity, InvestigateNoise...; "Dead") and its task (`LSB_TASK_*`). |
| `lsbot_get_goal(bot, Float:out[3])` | 1 and where its path ends; 0 when it isn't walking anywhere. |
| `lsbot_get_forced_enemy(bot)` | The enemy a plugin set (0 none). |
| `lsbot_persona(bot, out[], len)` | Who it is: its gm_people archetype ("polite swede") when there is one, else the name it really is (its shown name may be a variant). |

These ask the brain right away (`ls_bot <bot> query`, through the brain's `ls_cmd` channel:
that one command, not the whole command queue), so call them when you need the answer, not
every frame for every bot. They answer nothing (0, "") with a brain from before `ls_cmd` or
while the map is changing.

Never call `server_exec()` in your own plugin: it runs the whole command queue, and a map
change waiting there would happen inside your plugin's call and crash the server when the call
returns. To ask the brain something, use `ls_brain_now()` from `ls_cmd.inc`; to apply a .cfg
now, `ls_apply_cfg()`.

## Forwards

Define the ones you want:

```pawn
public lsbot_on_spotted(bot, enemy) { }          // a bot starts fighting or watching a new enemy
public lsbot_on_died(bot, killer) { }            // a bot died (killer 0: the world)
public lsbot_on_zombie(id, bool:zombie) { }      // a player became a zombie, or human again
```

## Mods recognized by themselves

When one of these runs outside Loner-Strike's Game Mode Menu (loaded by hand, from GameBanana),
gm_botapi sets the bots up for it on each map:

| Mod | Found by | What the bots get |
|---|---|---|
| Zombie Plague 4.3 | cvar `zp_delay` | `ls_mode set zp43`; every player's role `zombie` / `human`, from ZP's forwards and `zp_get_user_zombie` |
| Zombie Plague 5.0 | cvar `zp_gamemode_delay` | `ls_mode set zp50`; the same, from `zp_fw_core_infect_post` / `zp_fw_core_cure_post` and `zp_core_is_zombie` |
| Biohazard | cvar `bh_starttime` | `ls_mode set biohazard`; from `event_infect` and `is_user_zombie` |
| Zombie Escape | cvar `ze_release_time` | `ls_mode set ze`; from `ze_user_infected` / `ze_user_humanized` and `ze_is_user_zombie` |
| Another zombie mod | a `zm_`, `ze_` or `zp_` map | once a player shows a zombie model or claws: `ls_mode set zombie` and the roles. With `lsbot_zombie_team 1` (or 2) the zombies are whoever is on T (or CT) |
| CSDM | `csdm_active 1` | `ls_mode set csdm` and the brain's deathmatch habits (`bot_deathmatch 1`, set back at the map's end) |
| Knife arenas | a `ka_` or `35hp_` map | `ls_mode set knife_arena` and knife fighting for every bot with its knife out (`bot_ls_melee 2`, set back at the map's end) |

It stays out of the menu's own modes for the same thing (its Zombie Plague, Deathmatch, Knife
Arena, Base Builder), which set the bots up themselves, and out of modes where the brain is switched
off. `lsbot_detect 0` turns it off. `lsbot_info` in the server console shows what it found and
what each bot is doing.

How the bots play as zombies and against them is the brain's (it reads the role `zombie`).

## Knife fights

With `bot_ls_melee 1` (the default), a bot with nothing but a knife, facing someone with a knife
out, fights the way people do on knife arenas:

- it comes in strafing side to side, not in a straight line that's easy to time;
- it jumps in from just out of reach and slashes on the way down (the jump-knife);
- it slashes while a stab wouldn't finish the other player, and stabs (65 damage, three times that
  in the back) when it would. It steps in for the stab, since a stab reaches less far than a slash;
- it punishes a missed stab (a second of nothing for whoever threw it);
- it backs off out of reach while its own knife is still coming back. When one stab would kill it,
  it stays at slash range, outside the other player's stab.

Skill decides how much of this each bot does: newer players strafe less, jump less and don't
wait for the stab. `bot_ls_melee 2` also covers bots that still carry a gun; 0 is the stock knife
fight.

## The commands underneath

The natives are plain server commands, so a plugin without the include (or a `.cfg`, or rcon) can
send them too. Check `ls_api_ver` first.

| Command | |
|---|---|
| `ls_bot <i> enemy <target \| 0> [secs] [only]` | fight that player first (0: clear) |
| `ls_bot <i> ignore <target \| all \| 0> [secs]` | leave alone (0: clear all) |
| `ls_bot <i> freeze <secs>` | no movement |
| `ls_bot <i> lookat <x> <y> <z> <secs>` / `lookent <ent> <secs>` | eyes on a spot / an entity |
| `ls_bot <i> nopickup <secs>` / `noreload <secs>` / `knifeonly <secs>` | weapon blocks |
| `ls_bot <i> fire <secs> [2]` | hold the trigger (2: secondary) |
| `ls_bot <i> api_clear` | all of the above off |
| `ls_bot <i> query` | the cvar `ls_bot_q` gets `<enemy> <seen> <state> <task> <path> <gx> <gy> <gz> <forced> <name>` |
| `ls_mode enemyent <ent> [threat]` | that entity gets shot |
| `ls_mode goal`, `hunt`, `goal_clear`, `avoid`, `avoid_ent`, `attract`, `forget`, `role`, `friend`, `foe`, `enemyclass`, `set` | see the header of `cs_bot_ls_modes.cpp` |

`secs` below 0 lasts until cleared. The brain also publishes some state on the bot's entity
every think: `pev_euser4` is the enemy it's fighting in view; `pev_vuser1[1]` holds flags (1
defusing, 2 planting, 4 running from the bomb, 8 a plugin hold, 16 hiding); `pev_vuser2` is skill,
aggression and teamwork (0-1).

## Porting from SyPB and E-Bot

The names below are the functions as SyPB's `sypb.inc` and E-Bot's exports describe them; the
exact prefix depends on the version you ported from.

| SyPB | E-Bot | Loner-Strike |
|---|---|---|
| (is it a SyPB bot) | (is it an E-Bot) | `lsbot_is_ours`, `lsbot_api_version` |
| `set_enemy` (with a time that blocks its own enemy search) | `SetEnemy` | `lsbot_set_enemy(bot, target, secs, LSB_ENEMY_ONLY)` (add `LSB_ENEMY_HUNT` to go after them) |
| (its enemy) | (its enemy) | `lsbot_get_enemy`, `lsbot_get_forced_enemy`, the forward `lsbot_on_spotted` |
| `ignore_enemies` | `SetIgnoreClient` (one player) | `lsbot_ignore(bot, 0)` (everyone) / `lsbot_ignore(bot, target)` |
| `set_move` (off: freeze) | | `lsbot_freeze` |
| `set_lookat` | | `lsbot_look_at` / `lsbot_look_at_entity` |
| `set_goal` (a waypoint) | `SetGoalWaypoint`, `FindPathTo`, `MoveTo` | `lsbot_go_to` (a position: our bots use the nav mesh, not waypoints) / `lsbot_go_to_entity` |
| waypoint getters | waypoint getters | `lsbot_get_goal` (where its path ends); the nav mesh itself: `gm_botnav`'s `botnav_area`, `botnav_hiding_spot`, `botnav_route` |
| range getters | | `get_distance_f` on the two origins; `gm_botnav`'s `botnav_flood_dist` for walking distance |
| `block_weapon_pick` | | `lsbot_block_pickup` |
| `block_weapon_reload` | | `lsbot_block_reload` |
| `set_weapon_clip` | | `lsbot_set_clip` |
| | `SelectKnife` | `lsbot_force_knife` |
| | `ForceFireWeapon` | `lsbot_force_fire` |
| `set_zombie_player` / `is_zombie_player` | `SetZombie` | `lsbot_set_zombie` / `lsbot_is_zombie` (ZP, Biohazard and ZE need nothing: they're followed by themselves) |
| `zombie_game_start` | | not needed: the zombie flow follows each infection; `lsbot_set_mode` names the mode |
| `set_entity_action` (attack, avoid, move to) | `RegisterEnemyEntity` | `lsbot_mark_entity(ent, LSB_ATTACK / LSB_AVOID / LSB_GOTO)` (every bot; for one team, `lsbot_add_avoid` / `lsbot_add_attract` with `team`) |
| | the AI state override | `lsbot_freeze` + `lsbot_look_at` + `lsbot_force_fire` + `lsbot_go_to` + `lsbot_ignore`, or a whole mode on `gm_botnav` |
| | | `lsbot_get_state` (state + task), `lsbot_persona` |

What we have that they don't: friend/foe ties between any two players (`lsbot_set_relation`),
avoid and attract areas with costs, team filters and entity following, roles (`@role` in
`ls_mode` commands), a hunt that keeps after an enemy out of sight, the forwards, mods recognized
by themselves, and knife-arena fighting.

**Differences to watch.** Our bots plan on the nav mesh (`maps/<map>.nav`), not waypoints, so there
are no waypoint indexes: use positions. A forced enemy is fought when seen; add `LSB_ENEMY_HUNT` to
make the bot look for them. Freezing doesn't stop it turning or shooting: also call `lsbot_ignore`
for a bot that does nothing.
