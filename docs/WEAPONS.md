# Weapons (Weapon Studio)

Status: design note for 1.2.0, branch `weapon-studio` (app) and `ls-weapons` (brain). Not shipped.

Weapon Studio makes custom weapons for Counter-Strike 1.6 and Condition Zero without client mods.
A custom weapon is a stock weapon (its **base**) that the server dresses up: its own models,
sounds, damage, ammo, timing, recoil, spread, fire mode, projectiles, price and HUD entry. Players
need nothing but the files the server already sends (models, sounds, sprites), the same way maps
send theirs.

It is its own studio, built like Creature Studio (Tools > Make): a list of weapons, the preview on
the left (the model, with test-fire), the traits on the right, Save, Send to servers, Share.

## 1. What a custom weapon can and can't do

Server side only. The client still runs the base weapon's own code for prediction, so:

- **Prediction.** While a custom weapon is in hand the plugin switches the client's own weapon
  prediction off (UpdateClientData's next-attack time), so the client never plays the base's
  shots: animations and sounds come from the server. Online a shot shows a ping later than a stock
  gun's; a Play host sees no wait. (This replaced the planned "brief mismatch" trade-off: no
  wrong animation, a little latency instead.) The studio still picks the base from the traits so
  the player model's own animations and the HUD slot fit.
- **Buy menu.** The game's VGUI buy menu can't get new entries. Custom weapons are bought from our
  own menu (`say /weapons`, the `buyweapons` command, and `ls_shop` rows), with the stock buy
  zone, buy time and money rules.
- **HUD and kill icons need a sprite.** The weapon list on the HUD (slot entry and ammo icon) comes
  from `sprites/<weapon>.txt` and a sprite sheet; the studio makes both from one picture. The kill
  feed can only show icons the client already knows (its `hud.txt` can't be extended from the
  server), so it shows the base weapon's icon, and our chat line names the weapon.
- Slots follow the base: a rifle base sits in slot 1, a pistol base in slot 2. Two custom weapons
  on the same base can't both be carried (the game keeps one entity per weapon id).

## 2. Data format: weapons.ini

`addons/amxmodx/configs/gamemodes/weapons.ini`, read by the plugin at map start and edited by the
studio in place (same rules as creatures.ini: comments and unknown keys kept, a section per
weapon, community items in marked blocks `; >>> from <id>` ... `; <<< end <id>`, read only).

```ini
[plasma_rifle]
name        = Plasma Rifle      ; shown in menus and on the HUD (47 letters)
base        = auto              ; auto, or a stock weapon: ak47 m4a1 awp scout ... deagle usp
class       = rifle             ; pistol smg shotgun rifle sniper mg (bots and menus)
model_v     = models/gb12/v_plasma.mdl
model_p     = models/gb12/p_plasma.mdl
model_w     = models/gb12/w_plasma.mdl
snd_fire    = weapons/plasma1.wav weapons/plasma2.wav
snd_reload  = weapons/plasma_reload.wav
damage      = 34                ; per bullet or pellet, before hit area and distance
headshot    = 4.0               ; head multiplier (the game's own is 4)
range_mod   = 0.97              ; damage kept per 500 units (1 = none lost)
range       = 8192              ; how far a bullet reaches
clip        = 40
reserve     = 120
rate        = 0.09              ; seconds between shots
reload      = 2.4               ; seconds
recoil      = 1.0               ; times the base's kick (0 = none)
spread      = cone              ; laser, cone or pattern
spread_deg  = 2.0               ; cone: the cone's half angle (moving and in the air add the base's)
pellets     = 1                 ; bullets per shot (shotguns: 6-9)
pattern     = 0 0, -2 1, 2 1    ; pattern: yaw/pitch offsets in degrees per pellet, repeated
fire_mode   = auto              ; semi auto burst pump bolt
burst       = 3                 ; burst: shots per trigger pull
projectile  = none              ; none (hitscan), or bolt / rocket / grenade / plasma
proj_speed  = 2000              ; units per second
proj_gravity= 0                 ; 0 straight, 1 the game's gravity
proj_model  = sprites/gb12/plasma.spr
effect      = tracer            ; none tracer explode fire freeze shock
effect_radius = 0               ; explode: the blast's radius
effect_damage = 0               ; explode / fire: extra damage
speed       = 221               ; how fast its holder walks
zoom        = 0                 ; 0 none, 1 one level (40), 2 two levels (sniper)
cost        = 3100              ; buy price
ammo_cost   = 80                ; price of one reserve clip
team        = any               ; any, t, ct
modes       =                   ; mode ids it's offered in ("" = every mode that takes custom weapons)
hud         = sprites/gb12/plasma_hud.spr   ; HUD sheet (the studio writes sprites/weapon_lsw_<name>.txt)
```

Numbers are clamped like the plugin clamps them (the studio shows the ranges). Names are
`[a-z0-9_]`, 24 letters at most (the HUD entry `weapon_lsw_<name>` must fit 32). 32 weapons per
game. The studio checks: the files exist (and are sent with the server), the base fits the slot
and class, the fire mode fits (pump and bolt need a reload-per-shell or bolt cycle), the price.

### 2.1 Per mode: <mode>.weapons.ini

Which custom weapons a mode offers, at what price and for which side, is a small file beside the
mode's other files, `addons/amxmodx/configs/gamemodes/<mode>.weapons.ini` (the `<mode>.loot.ini`
precedent), one line per weapon:

```ini
; weapon        price   team   give
plasma_rifle    3100    ct     buy        ; buy: in the menu; spawn: given each spawn; off
```

No file: a mode that takes custom weapons offers every weapon at its own `cost` and `team`
(`ls_weapons_default 1`); modes whose point is a stock weapon (knife, grenadewar, deagle, awp,
scoutz, pistols, gungame*) default to none. Game Mode Studio modes keep the list in the graph
(`Graph.weapons`, a field like `dataTables`) and `register_mode` writes the file; built-in modes
get theirs from Weapon Studio's Modes tab (like Creature Studio's Waves tab).

## 3. Plugin runtime: gm_customweapons.amxx

A new plugin, gm_customweapons (not more lines in gm_components; `gm_weapons` is the older weapon-restriction cvar). Natives and forwards in `include/ls_weapons.inc`.

### 3.1 One weapon in hand

- **Giving.** `give_item(weapon_<base>)`, the entity marked `pev_impulse = LSW_IMP + index` (the
  way heal items mark weapon_c4), clip and reserve set. A dropped weapon keeps its mark
  (`weaponbox`), so picking it up gives the custom weapon back.
- **The HUD entry.** `WeaponList` for the base id is rewritten to `weapon_lsw_<name>` with the
  custom clip and reserve ammo max, so the slot shows our sprite (sent with precache_generic).
  `register_clcmd("weapon_lsw_<name>")` selects the base weapon. When the custom weapon is dropped
  the stock entry is sent back.
- **Look and sound.** `Ham_Item_Deploy` (post): `pev_viewmodel2`/`pev_weaponmodel2`;
  `FM_SetModel` on the weaponbox: the w_ model. Fire sounds play from the server (`emit_sound`),
  the base's predicted sound is muted for its holder where the client allows (`FM_PlaybackEvent`
  blocked for custom weapons, so others hear our sound, not the base's).
- **Firing.** `Ham_Weapon_PrimaryAttack` (pre) is superseded for custom weapons and done by the
  plugin: clip, fire mode (semi: one per press; burst: n shots at `rate`; pump/bolt: a cycle
  after each shot), bullets traced with our spread (laser: none; cone: random in the cone, wider
  moving/in the air like the base; pattern: the fixed offsets), damage through
  `ExecuteHamB(Ham_TraceAttack)` + the hit area and distance rules, decals and tracers, recoil
  as `pev_punchangle`, `m_flNextPrimaryAttack` = `rate`. Projectiles are entities that fly at
  `proj_speed` and do their effect on touch.
- **Reload.** `Ham_Weapon_Reload` / `Ham_Item_PostFrame`: our clip size and reload time
  (`m_flNextAttack`, `m_fInReload`), shells one by one for pump.
- **The mode.** gm_customweapons reads `data/gamemodes/current.txt` (as the other plugins do) and
  its `<mode>.weapons.ini`.
- **Speed.** `Ham_CS_Item_GetMaxSpeed` (post) returns `speed`.
- **Zoom.** Secondary attack sets FOV for zoom 1/2.
- **Kill feed.** `DeathMsg` keeps the base weapon's name (its icon), the log line gets
  `weapon "lsw_<name>"` so stats and replays can tell them apart.

### 3.2 Buying

`say /weapons` and the `buyweapons` command open a menu of the custom weapons this mode offers to
the player's side, with prices, inside the buy zone and buy time (`cs_get_user_buyzone`,
`mp_buytime`), the same rules as the stock menu. Ammo (`buyammo1/2` on a custom weapon) costs
`ammo_cost` per clip up to `reserve`.

### 3.3 The base, picked from the traits

`base = auto`: the stock weapon whose class matches, whose fire mode matches (auto/semi/pump),
and whose shot interval is closest to `rate`, among those with room for the clip in their HUD
(the client draws up to the base's ammo max: not a limit, we send our own max). E.g. 0.1 s auto
rifle: ak47/m4a1 (by team), 0.25 s semi pistol: usp, 0.9 s pump: m3, 1.45 s bolt: awp or scout.
The studio shows which base it picked and why.

### 3.4 Natives (`ls_weapons.inc`)

`lsw_count()`, `lsw_find(name[])`, `lsw_name(i, out[], len)`, `lsw_give(id, i)`,
`lsw_strip(id, i)`, `lsw_in_hand(id)` (index or -1), `Float:lsw_stat(i, LSW_STAT_*)`,
`lsw_offered(i, mode[])`. Forwards: `lsw_on_fire(id, i)`, `lsw_on_kill(killer, victim, i)`,
`lsw_on_buy(id, i)` (return PLUGIN_HANDLED to refuse).

## 4. Bots (brain branch `ls-weapons`)

The plugin tells the brain every weapon at map start and on reload:

```
ls_weapon clear
ls_weapon def <index> <base> class=<c> dmg=<d> pellets=<n> rate=<s> spread=<deg> range=<u>
          clip=<n> reload=<s> proj=<speed> mode=<semi|auto|burst|pump|bolt> cost=<$> team=<0|1|2>
ls_weapon offer <index> <0|1>          offered in this mode (to its team)
```

The weapon entity carries `pev_impulse = LSW_IMP + index`, so the brain knows a custom weapon in
any hand without asking. With that the brain:

- **Uses it.** Range: the ideal and longest range from damage, spread and range_mod (a laser
  weapon fights far; a cone shotgun closes in). Cadence: semi taps at `rate`, burst lets go after
  the burst, pump/bolt waits for the cycle; auto is sprayed with the brain's usual burst control
  scaled by spread. Projectiles: it leads moving targets by distance / `proj_speed` and aims at
  the feet for an `explode` effect, never when the target is inside the blast radius.
- **Buys it.** In the buy state, a custom weapon offered to its team competes with the stock ones:
  its value is damage per second at the bot's preferred range, times its profile's taste for the
  class, against the price. To buy, the brain sends `lsw_botbuy <bot> <index>` (a server command
  the plugin runs the normal buy rules for).
- **Picks it up** like a stock gun of its class (the value above decides a swap).
- **Talks about it:** gm_botchat and the AI Conversation card get the weapon's shown name.

`lsbot_*` stays the same; `LSW_*` stats are in `ls_weapons.inc` for other plugins.

## 5. Integration with the rest of Loner-Strike

Custom weapons go in through the systems that already hand out weapons, not beside them:

- **`ls_give_item` / `give_thing` (gm_components)** knows custom weapons by name (`lsw:<name>` or
  the bare name). That one hook covers loot tables (`loot.ini`, `<mode>.loot.ini`), weapon
  spawners, supply drops and crates (Battle Royale), `ls_shop`, `ls_pickup`, perk machines and
  mystery boxes, the Game Mode Studio's give nodes, and every mode plugin that calls
  `ls_give_item`.
- **The Studio's weapon list** (`ls_weapon` enum in studio/graph.rs + schema.ts, tables.rs
  `WEAPONS`) adds the custom weapons of this game after the stock ones, so any node or table with a
  weapon picks them up.

Inventory (P1: in this branch; Later: after review). See §5.1 for each.

| Area | Touches weapons | Custom weapons | Phase |
|---|---|---|---|
| Classic buy | stock buy menu, `gamemodes.sma` loadouts | own menu `/weapons`, `buyweapons`; per-mode list | P1 |
| Deathmatch / FFA | `gm_deathmatch.sma` `/guns` menus | custom weapons in the primary/secondary menus | P1 |
| Battle Royale | loot tables, drops, crates via `ls_give_item` | through `give_thing` + loot.ini names | P1 |
| Last Stand | shop, bot guns, `ls_give_item` | through `give_thing`; shop rows | P1 |
| Game Mode Studio modes | give nodes, tables, shop snippet | weapon enum + per-mode weapon list | P1 |
| Gun Game (third-party) | its own level list (gungame.cfg) | not possible without its code: listed as unsupported | Later |
| Zombie Plague / ZP Advanced / ZE (third-party) | ZP extra items | a bridge that registers each offered weapon as a ZP extra item | Later |
| Jailbreak | LR duels, guard weapons (`gm_jail.sma`) | guard loadout pick; LR stays stock | Later |
| Knife Arena, Grenade War, Pistols/Deagle/AWP Only, Scoutz | fixed weapon rules | off (these modes' point is the stock weapon) | Later (opt-in) |
| Fun, Racing, Deathrun, Surf | map weapons | map pickups work (map editor row) | Later |
| Creature Studio | creature damage, drops | `drops = lsw:<name>` and resist by class | Later |
| Plugin Studio | Pawn templates, include docs | `ls_weapons.inc` + a template | P1 |
| Map editor | `armoury_entity`, `ls_weapon_spawner`, `ls_pickup` | `ls_weapon_spawner item=lsw:<name>` already works via give_thing; picker lists them | P1 (picker), Later (own entity) |
| Bots: use, buy, pick up | brain buy/weapon code | `ls_weapon` defs (§4) | P1 |
| Bot orders/chat | gm_botchat weapon aliases, brain `buy`/`weaponlock` | custom names as aliases | Later |
| AI Conversation card | smartchat `killer_weapon` | the shown name in the card | Later |
| Map simulator, balance tester | gm_simrec, balance.rs | sim logs tag custom weapons; "balance test a weapon" | Later (test harness P1 for our own numbers) |
| Replay viewer, demo-to-clip, HLTV, kill feed | DeathMsg weapon, gm_simrec `K` rows | base icon in feed; log + replay show the custom name | Later |
| Play, local and Linux dedicated servers | plugin + files | gm_customweapons ships in every install; send to servers | P1 |
| FastDL | fastdl.rs custom files | models/sounds/sprites of weapons included | P1 |
| Community browser | kinds | new kind `weapon` (+ list service KINDS) | P1 |
| MCP server and app API | default-deny route list | list read routes and reviewed saves | Later |
| i18n | app locales, in-game `loner_*.txt` | new app namespace `weapons`; in-game menu lines; weapon names are user text | P1 (en), Later (44 langs) |

### 5.1 Notes per area

- **Give by name.** `ls_give_weapon` (loner.inc) and gm_components' `give_thing` (ls_give_item,
  loot tables, shops, pickups, spawners, supply drops) take a custom weapon by its name or
  `lsw:<name>` (callfunc into gm_customweapons, no native dependency). Tested on the bench.
- **Game Mode Studio.** `Graph.weapons` (the mode's Custom weapons list in the mode panel) is
  written to `<mode>.weapons.ini` on install and removed on uninstall. Weapon choices (Give
  Weapon) and `weapon` table cells take `lsw:<name>`; the shared `WeaponPicker` lists them.
- **Deathmatch.** `/guns` gets "Custom weapons..." when the mode offers any; in `lsw_free_modes`
  (csdm, csdm_ffa) they're free and picked anywhere.
- **Send to servers.** `own:weapons` block in the server's weapons.ini with the files
  (models, sounds, sprites, HUD txt); every path through `weapons::safe_rel` + `inside`.
- **FastDL** already offers custom `models/`, `sound/`, `sprites/` files (`.txt` included).
- **MCP.** Weapon Studio's read routes and the reviewed saves are listed; send stays app-only.
- **Bots** (brain `ls-weapons`, `cs_bot_ls_weapons.cpp`): see §4.

### 5.2 Measured on the bench (testbench_ubuntu, W1/W2)

Held trigger (bots frozen, `ls_bot fire`), 2 runs of 3 s each:
| weapon | set | measured |
|---|---|---|
| auto rifle | 0.200 s | 0.2019-0.2020 s mean |
| burst SMG | 0.060 s, burst 3 | 0.063 s in a burst, 0.25 s between bursts |
| semi projectile | 0.500 s | 0.503 s min gap |
Damage per hit (log, distance falloff taken out): head 4.0x, chest 1.0x, stomach 1.25x, legs
0.75x exactly as set; clip and reserve counted down and refilled to the set sizes; cone spread
median 2.0 deg for a 3 deg cone (expected 2.12), widened to 3x in the air; a 7-point pattern fired
7 pellets per shot at the pattern's angles.


## 6. Phases

1. Data model and storage (weapons.ini parse/check/write, Rust, tests).
2. Plugin runtime: one weapon end to end in game on the bench (damage, rate, ammo, spread).
3. Studio UI with the preview and test-fire.
4. Game Mode Studio link (per-mode list), `give_thing`, send to servers, FastDL.
5. Community sharing (kind `weapon`).
6. Bots (brain `ls-weapons`), sims with numbers.

Bots, A/B on de_dust2 (classic, 10 bots, $16000 start, 7 min each; W1 the `ls-weapons` brain,
W2 the `ls-24` brain, the same plugin and weapons: a strong rifle, burst SMG, pump shotgun and
bolt sniper offered to buy):
| | rounds | kills | kills with a custom weapon | custom weapons bought |
|---|---|---|---|---|
| ls-weapons | 5 | 34 | 22 | 24 (13 burst SMG, 11 rifle) |
| ls-24 | 4 | 29 | 0 | 0 |
Weaker weapons (a 250 rpm rifle with a 3 deg cone, a slow plasma launcher) were left in the shop
by most bots, as intended: 2 bought in 5 rounds. The shotgun and sniper went unbought in this
run (only bots whose favorite is that kind weigh them up; few of the 10 were).
