# Weapons (Weapon Studio)

Status: shipped (Tools > Studios > Weapon Studio); graduated for 2.0.0 (§8). Written as the design
note of 1.2.0 and kept up to date since: the "as built" parts (§7.10, §8) say what's there now.

Weapon Studio makes custom weapons for Counter-Strike 1.6 and Condition Zero without client mods.
A custom weapon is a stock weapon (its **base**) that the server dresses up: its own models,
sounds, damage, ammo, timing, recoil, spread, fire mode, projectiles, price and HUD entry. Players
need nothing but the files the server already sends (models, sounds, sprites), the same way maps
send theirs.

It is its own studio, built like Creature Studio (Tools > Studios): a list of weapons, the preview on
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
modes       =                   ; the modes it's made for: a suggestion in the studio (it turns nothing on)
hud         = sprites/gb12/plasma_hud.spr   ; HUD sheet (the studio writes sprites/weapon_lsw_<name>.txt)
```

Numbers are clamped like the plugin clamps them (the studio shows the ranges). Names are
`[a-z0-9_]`, 24 letters at most (the HUD entry `weapon_lsw_<name>` must fit 32). Up to 128
custom weapons on a server: one weapons.ini for every mode, your own and the Community's
together (each mode then offers the ones its `<mode>.weapons.ini` lists). The real ceiling is
the engine's 512 models and 512 sounds: the plugin loads the files of the weapons the mode
offers first, and a weapon whose files don't fit plays with its base's (logged, and the studio
warns near it). The studio checks: the files exist (and are sent with the server), the base
fits the slot and class, the fire mode fits (pump and bolt need a reload-per-shell or bolt
cycle), the price.

### 2.1 Per mode: <mode>.weapons.ini

Which custom weapons a mode offers, at what price and for which side, is a small file beside the
mode's other files, `addons/amxmodx/configs/gamemodes/<mode>.weapons.ini` (the `<mode>.loot.ini`
precedent), one line per weapon:

```ini
; weapon        price   team   give
plasma_rifle    3100    ct     buy        ; buy: in the menu; spawn: given each spawn; off
```

No file, or no line for it: a custom weapon is **off** in that mode (as classes are), so a silly or
downloaded gun never turns up in a serious game by itself. A weapon's own `modes =` turns nothing
on. Nothing else needs the list: Game Mode Studio nodes, map pickups and spawners, classes and
creatures that name a weapon, Try it and the balance test give it in any mode. Game Mode Studio modes keep the list in the graph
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
- **Buys it.** In the buy state, a custom weapon offered to its team is weighed against the stock
  gun of the bot's favorite kind (damage a second, or how fast it kills, at the range that kind
  fights at); another kind counts for less (snipers half), and one dearer than that stock gun
  must be better by the square root of the price ratio. Each bot has its own taste for something
  new (`LsTrait(920)`): the bar is 1.2 - 0.35 x taste, so an even match for its favorite is bought
  by about four bots in ten, one a fifth better by nearly all, a worse one hardly ever. A primary
  kept from the last round isn't swapped. Custom pistols are bought where a pistol is (the pistol
  round, a save round's Deagle), weighed against the Deagle. To buy, the brain sends
  `lsw_botbuy <bot> <index>` (a server command the plugin runs the normal buy rules for). The
  brain needs this code (branch `ls-weapons`, buy rule `ls-grad2-buy`): the 1.1 brain the app
  pins (ls30) has none, and its bots never buy a custom weapon.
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
| Gun Game (our patched copy) | its own level list (gungame.cfg) | a level takes a custom weapon by name (`api_give_strip`, in its base's place) | P1 |
| Zombie Plague / ZP Advanced / ZE (third-party) | ZP extra items | `gm_lswzp`: each offered weapon is a ZP extra item for humans, priced in ammo packs | P1 |
| Jailbreak | LR duels, guard weapons (`gm_jail.sma`) | guards' spawn weapons (`spawn` for ct); a last request duel with each offered gun (players pick it, bots too) | P1 |
| Knife Arena, Grenade War, Pistols/Deagle/AWP Only, Scoutz | fixed weapon rules | off (these modes' point is the stock weapon) | Later (opt-in) |
| Fun, Racing, Deathrun, Surf | map weapons | map pickups work (map editor row) | Later |
| Creature Studio | creature damage, drops | `drops = <item> <percent>` (lsw:<name> too) and `resist = <class> <times>` (§7.10) | P1 |
| Plugin Studio | Pawn templates, include docs | `ls_weapons.inc` + a template | P1 |
| Map editor | `armoury_entity`, `ls_weapon_spawner`, `ls_pickup` | `ls_weapon_spawner item=lsw:<name>` via give_thing; picker lists them; a 2D-view icon says what a spawner hands out | P1 |
| Bots: use, buy, pick up | brain buy/weapon code | `ls_weapon` defs (§4) | P1 |
| Bot orders/chat | gm_botchat weapon aliases, brain `buy`/`weaponlock` | "drop me a <weapon>", "buy me a <weapon>", "buy <weapon>" by its name or shown name (§7.10) | P1 (English) |
| AI Conversation card | smartchat `killer_weapon` | the shown name in the card (`api_kill_weapon`) | P1 |
| Map simulator, balance tester | gm_simrec, balance.rs | sim logs tag custom weapons; the weapon balance test (§7.10) | P1 |
| Replay viewer, demo-to-clip, HLTV, kill feed | DeathMsg weapon, gm_simrec `K` rows | base icon in feed; log + replay show the custom name | Later |
| Play, local and Linux dedicated servers | plugin + files | gm_customweapons ships in every install; send to servers | P1 |
| FastDL | fastdl.rs custom files | models/sounds/sprites of weapons included | P1 |
| Community browser | kinds | new kind `weapon` (+ list service KINDS) | P1 |
| MCP server and app API | default-deny route list | read routes, reviewed saves, deletes and sends that ask (`mcp/weapon_tools.rs`) | P1 |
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

### 5.2 Measured on the bench (a Linux test machine, W1/W2)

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

## 7. The creative layer (agreed 2026-12-06; built on this branch, see §7.10 for status)

The user asked for "any super creative idea" (a UT99 translocator, a bouncing disc), for every
slot to take stock and custom assets, for built-in effects, and for agents to build weapons over
MCP. One design for all of it:

### 7.1 Assets: stock and custom in every slot
- Every model (v_, p_, w_, projectile), sound (fire, reload, draw, empty, hit) and sprite (HUD,
  crosshair, effect sprites) slot uses the existing pickers: Creature Studio's ModelPicker
  (`single` mode, built), the sound search, AssetField/AssetDefaultField for sprites. They list the
  game's own (valve and cstrike) with search, a 3D or audio preview and the source shown
  (Game / Half-Life / Custom), plus Import.
- Import already checks (tools/assetimport.rs, shared with the Content Browser): the real type
  by its first bytes, size (96 MB), a safe name, a model's T and sequence files; sounds are
  converted to PCM 16-bit mono 22050 Hz by soundconv.rs (pure Rust, no external program).
  Weapon Studio adds: a v_ model's sequences mapped to the base's actions (idle, shoot, reload,
  draw) with a clear message for each missing one; a sprite's header; and a precache count
  warning against the engine's 512 models / 512 sounds (the map's, the mode's, ours).
- Custom files travel with the weapon: send to servers (`own:weapons` block, built), FastDL
  (built: models/, sound/, sprites/), community packages (built, relocated under the namespace).

### 7.2 Effects: one system with Game Mode Studio
Game Mode Studio's effects are generated per mode (Effect Burst, Dynamic Light, Decal, Beam
Ring, Trail, Tracer, with the shared per-frame guard `lsg_msg_room`). There's no runtime both can
call, so the plan is one include, `include/ls_fx.inc`: the same effect kinds, names, limits and
budget, used by gm_customweapons now; the Studio generator can emit calls to it later (then it's
one system in code too, not just in vocabulary).
- Events: fire (muzzle), hit (player / world), projectile trail, impact, bounce, kill, headshot.
- Kinds: muzzle light (TE_DLIGHT), smoke (TE_SMOKE), sparks (TE_SPARKS), tracer (TE_TRACER),
  beam (TE_BEAMPOINTS), trail (TE_BEAMFOLLOW), decal (TE_GUNSHOTDECAL / TE_DECAL with the
  Studio's DECALS list), blood (TE_BLOODSPRITE), explosion (TE_EXPLOSION), ring
  (TE_BEAMCYLINDER), streak (TE_STREAK_SPLASH), Studio's Effect Burst kinds (firework,
  implosion, tar, teleport, lava), screen shake and fade (ScreenShake / ScreenFade).
- Each with color, size and life within limits; a stock sprite or the player's own.
- Caps (cvars): effect messages per shot (6, and each projectile going off), per player per second
  (60), per server frame (48). The lines that show where a shot went (a bullet's, pellet's or chain
  link's first beam, trail or tracer) have room of their own, 9 a shot, so hit effects never use it up
  (a chain weapon also keeps half its second for them). Over the cap the effect is skipped and logged once a second, never queued.
- The studio shows each effect as a short animated mock (SVG) or its sprite's first frame.

### 7.3 Projectiles and hitscan: general physics, not presets
weapons.ini keys (projectile): `proj_speed`, `proj_accel`, `proj_gravity`, `proj_drag`,
`proj_bounces`, `proj_elastic`, `proj_friction`, `proj_sticky` (none, world, players),
`proj_pierce`, `proj_life`, `proj_fuse`, `proj_arm`, `proj_homing` (strength), `proj_home_cone`,
`proj_return` (boomerang), `proj_orbit`, `proj_split` (`<child section> <count> <on: impact|timer|
expire> [spread deg]`, children are other weapons marked `part = 1`, 3 levels deep),
`proj_remote` (detonate on alt fire / reload), `proj_size`, `proj_model`, `proj_spin`.
Hitscan: `ricochet` (bounces, max angle), `penetrate` (thin walls, units, damage kept),
`chain` (targets, range, damage kept), `beam` (held: tick rate, damage or heal per tick),
`cone_area` (flamethrower: angle, range, ticks).
Runtime: one projectile entity class with a think loop (no per-projectile tasks); every event
(bounce, stick, pierce, split, return, expire, hit player, hit world) fires the weapon's triggers
with position, normal and target.
Caps: live projectiles per player (24) and per server (128), children per split (8), entity
headroom (no spawn when fewer than 64 free edicts), traces per frame (192, enough for the server's
128), creatures weapons spawn (4 a player, 16 on the server: `lsw_creatures_player`,
`lsw_creatures_server`); over a cap the spawn is refused and logged once a second ("not made (a
safety cap)"). A projectile never flies without a model the engine has (a weapon only another's
`spawn` fires gets the stock rocket).

### 7.4 Behaviors on triggers (no code)
Triggers: primary, secondary (attack2), reload key, use, held, timer, and the events above.
Behaviors (each with its settings): teleport to the projectile (hull check for a safe spot,
telefrag option), knockback and self-boost, grapple / pull, freeze / slow, burn / poison / heal
over time, lifesteal, mine (sticky / proximity), remote detonate, homing, gravity change, shield /
deflect, spawn a creature (Creature Studio type), zoom level, charge-up shot, alt-fire mode
switch, steal ammo, mark / reveal target, play an effect.

**What players see.** One look at a time, the first of: frozen (blue glow), burning (orange), poisoned
(green), marked (its color), invisible, slowed (pale blue, thinner than frozen's). When one ends the next
shows. It's worked out from gm_customweapons and gm_classes together (`lsab_glow` in `ls_abilities.inc`:
each says what it wants, one draws). Something else's look (a mode's glow) comes back afterwards, and being
slowed never covers one. "Slowed" is `slow`, `scream` with a factor, and `speed` with a factor under 1.

weapons.ini: `on_<trigger> = <behavior> key=value ... | <behavior> ...` (up to 4 per trigger; `|` between entries because weapons.ini takes `;` and `#` as comments).

### 7.5 Weapon logic in Game Mode Studio's graph
For anything the blocks don't cover: a weapon may carry a small graph, edited on the Studio's
own canvas (no second graph system) and compiled with the Studio's generator into
`lsw_<name>.amxx`, which listens to gm_customweapons' forwards. New events for everyone in the
Studio: On Weapon Fire, Alt Fire, Hit, Projectile Land / Touch / Bounce, Reload, Equip, Kill
(weapon, player, position, normal, target), and On Custom Weapon Bought (`lsw_ev_bought`, the price
as its number). Every existing node works inside them. Nodes for any mode, through callfunc into
gm_customweapons (`api_held`, `api_has`, `api_take`, `api_offered_count` + `api_menu`): Get Held
Custom Weapon, Is Holding Custom Weapon, Has Custom Weapon, Take Custom Weapon, Open Weapons Menu.

### 7.6 Bots
A weapon gets a role: `gun` (default), `utility` or `movement`. The brain never takes a
utility or movement weapon out to fight (ls_weapon def `role=`); using a translocator well is a
stretch goal.

### 7.7 Shipped examples (also the in-game test cases)
Translocator (behaviors only: disc on primary, teleport + telefrag on secondary), bouncing disc
launcher, cluster grenade, chain-lightning gun, grappling hook, sticky mine, and one weapon with
a logic graph.

### 7.8 Agents (MCP): parity with the UI
Tools: weapons list / read / create / update / delete (delete asks like other content); asset
browse and search, import with the same checks; the weapon's graph through the existing
`studio_draft_open` / `studio_edit` tools; the visualizer as data (spread points, timeline,
damage and shots to kill, projectile path); check; test-fire in Play or a local server, the
balance test, send and share, all under mcp/routes.rs's policy (changes ask, nothing bypasses).
docs/MCP.md gets "Make a weapon with an agent" with the translocator as the example.

### 7.9 Limits, said in the help
Inputs are the game's keys (fire, alt fire, reload, use). Alt actions need animations in the
first-person model. No client prediction: projectiles and teleports show a ping late online.
Effects and entities have per-second caps.


### 7.10 As built (2026-12-06)

**Where it lives.** Effects: `include/ls_fx.inc` (Game Mode Studio's Effect Burst draws through it
too: `LSFX_USE_LSG` routes the budget into `lsg_msg_room`). Behaviors: `include/ls_abilities.inc`
(weapon-agnostic; a Class Studio includes it as is: dash and jetpack are there). Runtime:
`gm_customweapons.sma`. App: `weaponlayer.rs` (the one schema the studio, MCP and checks read),
`weaponassets.rs` (file checks), `weaponviz.rs` (visualizer as data), `weaponkind.rs` (sharing,
logic graphs), `mcp/weapon_tools.rs`. UI: `LayerForm.tsx`, `FxPreview.tsx`, `projPath.ts`,
`LogicGraph.tsx`. Brain: `ls-weapons` (roles).

**Keys** (all flat, as `weapon_schema` lists them): `kind` (weapon|item), `role` (gun|utility|
movement), `part`, `ammo_use`, `alt_rate`, `timer`; projectile `proj_accel proj_drag proj_bounces
proj_elastic proj_friction proj_sticky proj_pierce proj_life proj_fuse proj_arm proj_homing
proj_home_cone proj_retarget proj_return proj_orbit proj_orbit_speed proj_split proj_split_count
proj_split_on proj_split_spread proj_split_time proj_remote proj_size proj_spin proj_max proj_mine`;
hitscan `ricochet ricochet_angle penetrate penetrate_keep chain chain_range chain_keep beam_heal
cone_area cone_range`; items `item_use (touch|carry) item_time item_stack (restart|add|keep)
model_item snd_use`; `fx_<fire|hit|world|trail|impact|bounce|kill|headshot>`;
`on_<primary|secondary|reload|held|timer|hit|kill|bounce|stick|pierce|split|return|expire|proj_hit|
impact|use|pickup>`. Split children are other weapons marked `part = 1` (never sold or given).

**Items.** A touch item works at once (map pickups through `ls_weapon_spawner`, loot, shops, buy).
A carried item goes in the pocket: a double tap of use (never while facing an entity, or near a
planted bomb, hostage, ball, mounted gun or vehicle, or riding one), `say /use`, `lsw_use`. Timed
power-ups show on a HUD line with their seconds. Bots buy useful carried items with spare money,
use them when they help, and map pickups pull them through gm_components' attract hints.

**Weapon logic graphs.** A Game Mode Studio graph with `mode.weapon` set (id `lsw_<name>`): weapon
events only, always filtered to its weapon, so it does nothing unless that weapon is in play. It
compiles to a plugin listed in `configs/plugins-lsw-logic.ini` (`<plugin>.amxx ; weapon <name> uid
<uid>`), never a mode; community modes and mode server sends refuse `mode.weapon`. It travels with
its weapon: packed (renamed, its files relocated), built on install, kept in the library, remixed
with the copy, carried to servers, removed with the weapon.

**Tested in game** (a Linux test machine W1, aim_map, bots driven by a bench plugin): translocator
(bounce, rest, teleport), chain lightning (30, then 21 on the second), flamethrower cone and burn,
ricochet, disc, cluster grenade (fuse, 5 bomblets, each explodes), sticky mine (arms, 100 to 30),
medkit, quad damage (a 4x shot kills), homing, boomerang with pierce, remote charge, mode switch,
freeze, creature spawn, jet pack item (4 behaviors), projectile cap refused and logged, weapon
event forwards with the generator's signature, bots holstering a translocator, bots buying and
using medkits (with `lsw_buy_anywhere 1`: aim_map's buy zones didn't take them).

**Round 3: across the studios (2026-12-06, after the creative layer).**

- *Dependencies.* `weaponkind::bundle`: a map (its entities' `lsw:<name>`: spawners, pickups, shops),
  a mode (its offer list and every `lsw:<name>` in the graph: settings, start values, table cells)
  and a creature (its `drops`) pack *your own* custom weapons under your namespace (renamed in the
  map's entity lump, the graph and creatures.ini; split children and mode switches come along;
  files relocated under `lsw/gb<id>/`; HUD entries; logic graphs for modes and creatures under
  `weapons/logic/`, refused for maps whose install has no compiler: share the weapon on its own),
  and *declare* the shared ones installed here (`needsWeapons` on the entry, the README's Needs).
  Get asks first (`askWeapons`: each with the Community weapon that brings it and its own trust
  question), then fetches them (each its own Community weapon in the library) and checks each
  really arrived, or installs without them; updates don't fetch (the page says what's missing). A
  shared weapon is only fetched from the entry whose verified owner its `gb<id>_` names
  (`weaponkind::provides`); the list service refuses packages whose weapons aren't named for the
  uploader, and accepts `weapons`/`needsWeapons`/`logicCapabilities` on maps, modes and creatures.
  Two packages bringing the same weapon: it's there once (the first block keeps it).
- *Logic is code.* Every weapon logic graph a package carries (weapon, mode or creature) goes
  through the mode capability gate before it's built (`community::logic_gate`, merged into the
  mode's `risk_gate`), its capabilities are listed (`logicCapabilities`) and named in the trust
  question (`contentRisky`). A dependency whose logic asks isn't fetched silently.
- *Used-by* (`weaponkind::used_by_except`): your weapons and other blocks that need one, mode offers,
  loot tables, creature types (yours and installed blocks) that drop one, and every non-stock map
  whose entities name one. Removing a map, mode or creature that brought weapons takes its block
  (its own map, mode and creature block don't count against it).
- *Servers* (`weaponsend::carry_used`): community modes (`mode_to_server`), maps copied to a
  server (`creaturesrv::after_map_copy`, block `map.<name>`, pruned with the map) and "Send my
  creatures" carry the weapons they use, with the files and logic.
- *Creatures.* `drops = <item> <percent> ...` (stock items or `lsw:<name>`, 4 at most; gm_components'
  `api_drop_item` leaves each where it fell until taken or the round ends) and `resist = <class>
  <times> ...` (knife pistol smg shotgun rifle sniper mg explosive fire shock cold; a custom weapon
  counts as its class, fire/shock/cold/explosions by how they hurt; base types pass both on).
  Creature Studio's "Drops and weapons" section. creatures.ini values refuse control characters
  (tab, null...) besides line breaks.
- *Map editor.* A fixed-size icon over each `ls_weapon_spawner`/`ls_pickup` in the 2D views: gun,
  custom gun (a star), item, grenade, loot table (`SpawnerIcons.tsx`).
- *Weapon balance test* (Mode balance, `health/balance.rs` Duel/WeaponReport; MCP `weapon_balance`,
  asks, and `weapon_balance_result`): a custom weapon against 1-4 stock ones, `lsw_balance` hands
  the loadouts out every round (custom: T on odd rounds, CT on even; stock: the ((n-1)/2)th),
  reported per weapon: rounds, kills, deaths, K/D, median time to kill (first hit to kill), win
  share with Wilson's 80 % range, and a lean.
- *Bot orders* (gm_botchat, English): "drop me a <weapon>", "buy me a <weapon>", "buy <weapon>" /
  "everyone buy <weapon>", by the weapon's name ("plasma_rifle", "plasma rifle") or shown name;
  answers like the stock orders (no such gun, too far, broke, buy time over, not in this mode).
  Other languages: their orders/<lang>.ini phrases already map to "drop me"/"buy me"; the weapon's
  name passes through as typed.
- Fixed on the way: the Community page crashed when a creation got installed while it was open
  (InstalledActions' hook order).

**Round 4: the rough edges closed (2026-12-06, overnight).**

- *Updates are transactional for weapons.* keep_previous keeps the weapons block as it is (its
  text, the files its package wrote, its logic graphs: `weaponkind::keep_block`); a failed update
  or Go back puts exactly that back (`restore_kept`): the update's block and files out, the kept
  block in with one atomic weapons.ini write (temporary file renamed over it, the safety net's copy
  first), its files back where missing, its logic back in the library and built again. With no
  block kept, the update's just goes.
- *A weapon that spawns a creature brings it* (`creature type=` behaviors, `weaponlayer::
  creature_types`): a shared weapon packs the types in its creature pack (yours under your
  `gb<id>.` name, someone's shared type as it came; the creature pack's own owner rules on
  install), the weapon renamed to match; Get asks first ("It brings the creature types it
  spawns: ...", trust `contentCreatures`); maps, modes, creatures and prefabs that bundle the
  weapon pack its types too; used-by: a creature block isn't removed while a weapon spawns one of
  its types, and Creature Studio lists the weapon among a type's users; servers get the types
  beside the weapons as block `weapons.<id>` in creatures.ini, removed with them.
- *Prefabs carry the weapons and items they place* (their .map entities and their creatures'
  drops): packed or named like a map's, logic allowed (the installing app builds it, after the
  capability gate), rolled back if the prefab doesn't go in, removed with it.
- *"buy me a <weapon>"*: the bot that buys it walks it over once freeze time ends and drops it
  their way at arm's length (`api_drop_toward`, like gm_botfun's drop for a teammate); getting no
  nearer for 5 s of walking (or 20 s in all), it drops it where it stands and says it's too far.
- *Weapon test modes*: it needs rounds, two teams and buying, so it runs on Classic or Match
  (`balance::DUEL_MODES`); another pick moves to Classic, in the UI (the others grayed out, with a
  note) and on the server's side alike.

**Tested.** Python: services/serverlist test_weapons (8) and the whole list service suite.
Playwright (Vite, routes faked; 1440 and 1024): tests/weapons-cross-studio.spec.ts (6 tests: the
page's weapons and the ask, Get them too / Install without them, a refused uninstall saying what
uses it, the mode publish page, Creature Studio drops and resistance, the editor's 2D icons, the
weapon balance test's setup and report), with weapons-layer, weapons-logic-canvas,
community-needs and community-creature-kind still passing. amxxpc: gm_customweapons,
gm_components, gm_botchat compile clean. In game (a Linux test machine W1, aim_map, 2 short runs): a
creature's drops (`ak47 100 lsw:medkit 100`: both left), its resistance (`rifle 0.25`: the chain
gun's 29.9 became 7.4, 400 hp to 385 after two hits), `lsw_balance "chain ak47"` (round 3: the
Terrorists got chain, the CTs ak47; a missing stock weapon logged once a minute).

**Arch list (cargo, none of this round compiled yet):** `cargo test` for weaponkind
(refs_are_found_and_renamed_as_words, cross_studio_round_trip, only_the_named_member_provides_a_
shared_weapon, weapon_logic_in_any_package_meets_the_mode_capability_gate, and the earlier ones,
whose used-by message changed to "still use(s) its custom weapons"), creatures
(values_refuse_control_characters_but_line_ends_are_their_own_check,
drops_and_resistance_by_weapon_class_read_back_clean), health::balance
(a_weapon_test_counts_kills_deaths_time_to_kill_and_wins, now with DUEL_MODES), round 4's
weaponkind tests (a_failed_update_puts_the_old_weapons_back, a_weapon_that_spawns_a_creature_
brings_it, a_prefab_carries_the_weapons_it_places, the contentCreatures trust check in
weapon_logic_in_any_package_meets_the_mode_capability_gate), mcp (policy and typed-tool tests
with weapon_balance/weapon_balance_result and the two balance routes), community and communitylib
(Item's new fields, start_try split into start_try_with/start_try_kind), and `cargo clippy`. Then
the earlier rounds' items below.

**Ubuntu list (in game, one bench, W1 only):**
1. Weapon Studio: make a weapon with its own v_ model and fire sound; Game Mode Studio: a mode
   offering it and a Give Weapon of `lsw:<it>`; map editor: an `ls_weapon_spawner` of it in a map;
   publish both (packages only, no upload), unzip them into a clean game's profile with the app's
   install path (or Community with a test list entry): the mode offers it, the spawner hands it out,
   its model and sound play, its HUD entry shows.
2. Remove the weapon while the map is installed: refused, naming the map; remove the map: its
   block goes with it.
3. Remix the installed shared weapon: your copy, the credit in Weapon Studio's share page.
4. Send the mode and copy the map to a server: weapons.ini blocks `mod-<id>` and `map.<name>`
   with the files; the weapon works there; delete the map on the server, start it: the block is pruned.
5. A creature type with `drops = lsw:<it> 100` and `resist = rifle 0.5 explosive 0`: kill one
   with an AK (half damage), a grenade (none), see the drop and pick it up (bots too).
6. Mode balance, weapon test: a custom weapon against ak47 and m4a1, 1 run at Normal, 5 min, 10
   bots: the report's kills, K/D, time to kill and win share look plausible against the sim log.
7. As a human on a bot server: "drop me a <weapon>" (a bot holding it near you drops it), "buy me
   a <weapon>" in buy time (one buys it and drops it), "everyone buy <weapon>", and the refusals
   (far, broke, after buy time, a mode that doesn't offer it).
8. A mode package whose weapon logic runs a server command: the install asks with the logic wording.
9. Update a community weapon to a version that fails (a broken logic graph): the old weapon, its
   files and its logic are back and work; Go back after a good update does the same.
10. A weapon whose alt fire spawns your own creature type: share it, install into a clean game
    (asked about the creature first), fire it; send it to a server; try to remove the creature's
    item while the weapon is installed (refused).
11. A prefab with a spawner of your custom weapon: share, install, place it in a new map, compile,
    play: the weapon is there.
12. As a human: "buy me a <weapon>" from across the spawn: a bot buys it, walks over after freeze
    time and drops it at your feet; from somewhere it can't path to: it drops it where it stands
    and says so.
13. A slowed player's pale blue glow: docs/CLASSES.md's in-game list, 12.
14. Mode balance with Deathmatch picked: picking a weapon moves it to Classic, Deathmatch grayed out.

**The 3D test range** (both studios' main preview, `app/ui/src/views/tools/range/`): `sim.ts` is the
plugins' rules step by step (gm_customweapons' fire, bullet, chain, proj_think, run_behavior;
gm_classes' run_ab), with no drawing, seeded so a replay plays the same; `rules.ts` reads written
effects and behaviors into the plugins' own slots; `stage.ts`, `fx.ts` and `kits.ts` draw it
(three.js, in the lazy chunk, no loop while nothing moves). Change a rule in a plugin: change it in
`sim.ts` / `rules.ts` too. What can't be shown honestly is a note (`locales/en/range.json`), never
a made-up animation.

**Rough, for the audit** (known, not hidden):
- No Rust from this round or the last was compiled or tested (no cargo on the Mac, Arch was down):
  every new `#[test]` waits for the Arch run. The Studio's compat fixtures with any `fun.*` node
  change (ls_fx include, lsg_burst) and need a reviewed `UPDATE_COMPAT=1`.
- Grapple, charge-up, lifesteal, shield deflect and telefrag were not seen working with bots (bots
  fight the pull, don't hold the trigger); they need a human check.
- Bots don't use a translocator well (the stretch goal); they never fight with it.
- A map can't carry a weapon with a logic graph (it says so: its install has no compiler).
- A dependency weapon whose logic asks (capabilities) isn't fetched by Get them too: it says to
  install that weapon from its own page.
- Bringing a custom weapon is the plugin walking the bot (`ls_bot goto`), not the brain's own
  give-to errand: a fight on the way can interrupt it (then the 5 s rule drops it where it is).
- Carried items vanish on death (no drop).
- The visualizer's projectile path (TS and Rust) is a side view with a floor and one wall; homing,
  return and orbit are named, not drawn.
- `precache_note` estimates the game's own precache (230 models, 330 sounds); it can't know the map.
- The plugin's per-weapon arrays are sized for 128 weapons x 17 triggers x 4 behaviors; memory is
  fine (about 2.4 MB data, 2.8 MB in all) but parsing a long list past 400 characters is cut.

## 8. Graduation (2.0.0)

What the release audit (security, stability, integration, UX) found and what changed:

- **Saving and quitting.** Weapon Studio is in the app's Save / Don't save / Cancel on quit, close
  and update restart (QuitGuard, `useSaveOnQuit`), keeps a recovery copy while unsaved
  (`tools/drafts.rs`, Recover / Discard), and writes weapons.ini, the modes' lists and HUD entries
  atomically (`write_game_text_atomic`: a temporary file renamed over, retries and read-only files on
  Windows). Logic plugins sent to a server, restored graphs and skin exports are atomic too.
- **Translatable checks.** Every check, file check and reply message is a `Msg` with a key
  (`tools.weapons.check.*`, `tools.weapons.file.*`, `tools.weapons.*` in server.json); problems carry
  `text_key`/`text_args` (file checks `problems_keys`/`problems_args`) and the page shows them in the
  app's language.
- **Prediction.** The client's own weapon prediction is off while a custom weapon is in hand, so the
  base's timing never shows; the old "far from its base's pace" note is gone. What's left, a shot
  shown a ping late online, is said on the Fire rate field. The buy menu's limit is said where weapons
  go into modes (the Modes tab, Add to modes, Game Mode Studio's Custom weapons). The kill icon's is
  on the HUD picture field.
- **Sharing.** A model's `T` and `01` files travel with it (send, share, bundles, installs, remix).
  A remix copies its maker's files into `models|sound|sprites/remix/<name>/`, so removing the
  original never breaks it; used-by also counts your weapons that name a block's files and your Game
  Mode Studio graphs (modes not installed yet, weapons' logic). Installs and sends are all or nothing
  (a failed copy takes back what it wrote). A block never removes a stock file, and one without a
  maker's folder only what it noted the content of. Notes that read like a block's own are kept out
  of what's sent. Your own weapons can't take a shared weapon's `gb<id>_` name; values longer than the
  plugin reads (399 characters) are refused. Removing a weapon from a server says what there still
  names it.
- **Runtime** (`gm_customweapons`, `ls_fx.inc`): the caps in §7.3; the mode's offered weapons
  precache first; brush models aren't counted twice against the 512; a model missing its T or 01 file
  is left out (the stock one is used) instead of ending the map; over-long lines are skipped whole and
  logged; a charge isn't carried to another weapon; fire sounds that don't load are dropped from the
  pick; `nan` values clamp; a player taking a slot starts clean; bots set off their remote charges
  when an enemy is in the blast, and don't fire a gadget's held power; waiting mines look around ten
  times a second.
- **Jailbreak.** The last request menu has a duel with each gun the mode offers.

Still needing a person (in-game, with a real client): a custom weapon online shows no base animation
or sound of its own (prediction off), at Play and on a dedicated server; the Jailbreak custom duel
from a player's menu; the grapple, charge-up, lifesteal and shield with a human (bots don't hold the
trigger the way these need).
