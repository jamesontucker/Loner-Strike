# Classes (Class Studio)

Status: shipped (2.0.0). Started as the 1.2.0 design note (branches `class-studio`, `ls-classes`); the
"As built" notes (§8) and the graduation audit (§9) say what changed on the way.

Class Studio makes player **classes**: a player model, stats (health, armor, speed, gravity, jump,
knockback taken), starting, allowed and forbidden weapons (stock and Weapon Studio's), and up to
16 abilities on the game's own keys (and a quick menu) with cooldowns, plus passive triggers. Modes hand classes
out by a pick menu, by team, at random or forced. Like Weapon Studio it is server side only:
players need nothing but the files the server sends.

It is its own studio (Tools > Studios), made like a character creator (docs/notes/CLASS-STUDIO.md): the
classes as cards, the one being made big in 3D, and five tabs (Look, Stats, Weapons, Abilities, Where
it's used), with Save, Play it, Send to servers and Share. It reuses Weapon Studio's shared
parts and doesn't copy them:

| Shared part | From | Used for |
|---|---|---|
| `include/ls_abilities.inc` | Weapon Studio | every ability and passive trigger (the same `<behavior> key=value \| ...` lists) |
| `include/ls_fx.inc` | Weapon Studio / Game Mode Studio | ability and trigger effects (`fx_*` lists), the same caps |
| asset pickers (Game / Custom check, Import) | Creature / Weapon Studio | player models, sounds, sprites |
| `weaponlayer.rs` behavior schema | Weapon Studio | the ability editor, checks, MCP (one schema) |
| `weaponkind.rs` dependency packing | Weapon Studio | a shared class carries its custom weapons, items, creature types |
| `weapons::safe_rel` / `inside`, `crate::safety::before` | Weapon Studio | every path from shared data, every delete |
| `WeaponPicker`, `SendToServers`, community kinds | Weapon / Creature Studio | weapons lists, send, share |

## 1. What a class can and can't do

- **Keys.** Without client binds the server only sees the game's own keys. An ability is bound to
  one of: `flashlight` (F, `impulse 100`, the flashlight itself is kept off for that player while
  their class binds it), `nightvision` (N, the `nightvision` command), `spray` (T, `impulse 201`,
  no spray while bound), `use_hold` (hold E 0.4 s, never while facing a usable entity, near a
  planted bomb, hostage, ball, mounted gun or vehicle, the same rule as carried items),
  `jump_air` (jump while in the air: double jump and jetpacks), `passive` (always on while alive).
  Players who bind their own keys can use `ls_ability 1` to `16`; `say /ability 1` works too.
- **More abilities than keys.** A key holds one ability. The rest (`menu`, what ability 4 on is by
  default, and a second ability on a key) are on the **ability menu**: hold E, pick a number, and it
  goes off where you aim at that moment. It lists them with their cooldowns and uses left, then the
  ones on keys; 7 a page, 8 and 9 turn it, 0 or the same key closes it, and it closes after 10 s.
  `menu_key` picks its key (`use_hold`, `nightvision`, `spray`, `flashlight`); without it, the first of
  those no ability is on. With all four taken it's hold E, whose ability is then in the menu. `say
  /abilities` and `ls_abilities` (to bind) open it too. Passive abilities need no key.
- **Why 16.** Enough that nobody meets it, at about 1 MB of plugin memory; the menu's two or three
  pages and the 512 bytes the game takes a menu in are what make more of them hard to use.
- **Models.** A class model is a player model `models/player/<m>/<m>.mdl` (team variants
  `model_t` / `model_ct`). The studio checks it has the player hitboxes (head, chest, stomach,
  arms, legs: hit groups 1-7) and the animations the game plays (each weapon's `ref_aim_*` /
  `crouch_aim_*` / `ref_shoot_*`, `walk`, `run`, `jump`, `crouch_idle`, deaths), naming what's
  missing. A model without the right hitboxes is an error (headshots wouldn't work); missing
  weapon animations are a note (the stock fallback T-pose shows).
- **No client prediction for movement.** Speed, gravity and jump are the server's; with ping a
  dash or a double jump shows a moment late, like a translocator.
- **The VGUI team/class menu can't change.** Classes are picked from our own menu (`say /class`,
  the `class` command, at spawn or round start), never the VGUI.
- **Kill feed** is the weapon's; the chat names the class only for ability kills.

## 2. Data format: classes.ini

`addons/amxmodx/configs/gamemodes/classes.ini`, read by the plugin at map start and edited by the
studio in place (the same rules as weapons.ini and creatures.ini: comments and unknown keys kept,
a section per class, community classes in marked blocks `; >>> from <id>` ... `; <<< end <id>`,
read only).

```ini
[scout]
name        = Scout              ; shown in menus and on the HUD (31 letters, no " ; % [ ] = |)
desc        = Fast and light. Dashes. ; one line in the pick menu (63 letters, same characters refused)
model       = gb12_scout         ; player model name (models/player/<m>/<m>.mdl); "" = the team's own
model_t     =                    ; per team (override model)
model_ct    =
team        = any                ; any, t, ct
side        = any                ; any, human, zombie        (Zombie Plague / ZE)
role        = any                ; any, guard, prisoner      (Jailbreak)
health      = 90                 ; 1-10000
armor       = 0                  ; 0-255
helmet      = 0                  ; 0/1
speed       = 1.15               ; times the weapon's own speed (0.3-2)
gravity     = 0.9                ; times the server's (0.1-3)
jump        = 1.2                ; times the stock jump height (0.5-3)
knockback   = 1.0                ; times the push from hits and blasts (0-5)
weapons     = knife usp lsw:plasma_rifle hegrenade   ; given at spawn (8 at most)
strip       = 1                  ; take the mode's default weapons away first
allow       =                    ; only these may be bought/picked up ("" = any): names, lsw:<name>, or classes pistol smg shotgun rifle sniper mg grenade
forbid      = awp g3sg1 sg550    ; never these (same words)
ability1      = dash force=700 up=120
ability1_name = Dash
ability1_key  = flashlight       ; flashlight nightvision spray use_hold jump_air passive menu
ability1_cd   = 6                ; seconds (0.5-300; passive: 0)
ability1_uses = 0                ; per life, 0 = no limit
ability1_snd  = player/pl_jump2.wav
ability1_fx   = trail color=80,200,255 size=6 life=1 | light size=80 life=0.3
ability1_bot  = move             ; how bots use it: fight escape move heal support never
ability2 ...  ability16 ...      ; the same keys (default key: nightvision, spray, then menu)
menu_key    =                    ; opens the ability menu: use_hold nightvision spray flashlight ("" = the first free)
on_spawn    = armor amount=50    ; passive triggers: spawn kill hurt hit low_health death timer
on_low_health = heal hps=10 time=3 who=self
low_health  = 30                 ; the low_health threshold
timer       = 10                 ; on_timer period
fx_spawn    = teleport           ; fx_<trigger> effect lists, as weapons.ini
limit       = 0                  ; at most this many players of a side with it (0 = no limit); a pick for the next spawn holds a place
bot         = scout              ; bot taste: assault support sniper scout tank stealth
modes       =                    ; mode ids it's offered in ("" = every mode that takes classes)
snd_pick    =                    ; played to the player when chosen
```

Numbers are clamped like the plugin clamps them. Names are `[a-z0-9_]`, 24 letters at most.
32 classes per game, 16 abilities and 8 passive triggers per class, 4 behaviors per list.
Every free-text value refuses control characters; `name`, `desc` and `ability<n>_name` refuse
`" ; % [ ] = |` (INI and format injection), as weapons.ini's shown name does.

New shared behaviors (added to the end of `ls_abilities.inc`, so weapons and items get them too):

| behavior | keys | does |
|---|---|---|
| `double_jump` | `jumps= up= time=` | extra jumps in the air (`time=0`: as long as the trigger is passive) |
| `wall_climb` | `speed= time=` | moving into a wall while holding jump climbs it |
| `aura` | `hps= radius= time= who=team\|enemy` | heals (or with `hps<0` hurts) everyone near each half second |
| `scream` | `radius= time= factor=` | stuns enemies near: slowed to `factor` (0 = frozen) and their screen shaken, through no walls |

`slow time= factor=`: `time` seconds at `factor` times the speed. A class's `explode radius=
damage=` goes off where the ability is aimed (a trigger's: at the class itself), drawn as the
game's explosion: full damage in the middle falling to none at the radius, never to its owner, to
teammates only with friendly fire on, kills to its owner. Blasts set off by blasts (`on_death =
explode`, `on_kill = explode`) stop three triggers deep.

**What players see.** One look at a time, the first of: frozen (blue glow), burning (orange), poisoned
(green), marked (its color), invisible, slowed (pale blue, thinner than frozen's). When one ends the next
shows. It's worked out from gm_customweapons and gm_classes together (`lsab_glow` in `ls_abilities.inc`:
each says what it wants, one draws). Something else's look (a mode's glow) comes back afterwards, and being
slowed never covers one. "Slowed" is `slow`, `scream` with a factor, and `speed` with a factor under 1.

### 2.1 Per mode: <mode>.classes.ini

```ini
; how players get a class in this mode
pick   = menu          ; menu, team, random, forced
when   = spawn         ; spawn (each spawn can change it) or round (once a round, at round start)
change = next          ; next: a new pick applies at the next spawn; now: within the first 10 s of the round
; class        team   (for pick = team or forced: who gets it; menu/random: who may)
scout          any
tank           ct
```

No file: a mode that takes classes offers none (classes are opt-in per mode, unlike weapons:
they change the game's balance more).

`also = tank medic` (written by Game Mode Studio for its Set Class nodes; `also = *` when one takes
the class from a wire): classes the mode's own logic hands out without offering them on the menu.

**A class is in a game only when something there hands it out:** the mode's file offers it or names
it on `also`, or the map's class changers and `classes=` keys name it (its own entities and its map
packs). Only those load their files (model, sounds, effect sprites) at map start; `lsc_set`, Set
Class and the menus refuse the rest ("not in this game"), and `lsc_list` names them on one line.
So a class added to one mode costs other modes nothing, and can't be called broken on their maps. Game Mode Studio modes keep the list in the graph
(`Graph.classes`, like `Graph.weapons`) and `register_mode` writes the file; built-in modes get
theirs from a class's "Add to modes…" in Class Studio.

## 3. Plugin runtime: gm_classes.amxx

A new plugin, `gm_classes.sma`, natives and forwards in `include/ls_classes.inc`. Includes
`ls_abilities.inc` and `ls_fx.inc` as they are.

- **Choosing.** At spawn or round start (per `when`) the menu (`menu_create`, our own, paged, with
  each class's stats and abilities in one line, `limit` respected) opens for humans; `say /class`
  and `class` reopen it. `team`: the first class listed for the player's team. `random`: one of
  the offered ones. `forced`: the mode sets it (`lsc_set(id, class)`, Game Mode Studio's Set Class).
- **Applying** at spawn (post, after the mode's own spawn code, a frame later): model
  (`cs_set_user_model`, precached), health and max health, armor/helmet, gravity, weapons (strip,
  then give: stock by `give_item`, custom by `gm_customweapons`' `api_give`).
- **Speed**: the player's ResetMaxSpeed (post, hooked as `Ham_Item_PreFrame`, its vtable slot under the one
  id every shipped plugin uses: scripts/check-ham-slots.py) scales `pev_maxspeed` by `speed` (and
  `lsab_speed` for slows/freezes it causes).
- **Jump**: on a jump from the ground, the vertical speed is set for the height asked
  (`sqrt(jump)` times the stock 268 u/s, gravity accounted).
- **Knockback**: `Ham_TakeDamage` pre keeps the velocity, post scales the change by `knockback`.
- **Allowed/forbidden weapons**: `Ham_AddPlayerItem` and the buy commands refuse, with a center
  message naming the class.
- **Abilities**: key detection in `FM_CmdStart` (impulse 100/201, `IN_USE` hold, `IN_JUMP` in
  air) and `nightvision`/`ls_ability` commands; cooldowns and uses per player; `lsab_*` behaviors
  run with the player as owner, the aim end as position and the aimed player as target; sound and
  `ls_fx` effects; a HUD line (`ShowSyncHudMsg`, its own channel) with each ability's key and
  seconds left, only when something changes. More than three on keys, or a menu: lines of at most 68
  bytes, growing up from the usual place, "ready" left unsaid, and `More [hold E] 5/8` for the menu's
  (ready / all).
- **Passive triggers**: spawn, kill, hurt, hit, low_health (once each time health crosses it),
  death, timer.
- **Bots** (§4).
- Forwards (callfunc API, no native dependency, like gm_customweapons): `lsc_on_chosen(id, c)`,
  `lsc_on_ability(id, c, slot)`; public functions `api_count`, `api_class(i, name[], disp[])`,
  `api_get(id)`, `api_set(id, name[])`, `api_use(id, slot)`, `api_offered(i)`.
- Commands for tests and bots: `lsc_set <#id|name> <class>` (forced, no limit), `lsc_pick <#id|name> <class>`
  (as the menu: team and limit kept), `lsc_use <#id|name> <slot>`, `lsc_list`, `lsc_reload`.

## 4. Bots

- **Choosing**: a bot picks among the offered classes by its personality and skill (gm_botapi /
  ls_bots.inc: aggression, teamwork, skill, its favorite weapon class): the `bot` taste
  (assault for aggressive, support for teamwork, sniper for sniper favorites, stealth and scout for
  high skill, tank for low skill), with a little randomness so a team isn't all one class, and
  `limit` respected.
- **Using**: plugin side, like carried items in gm_customweapons, per `ability<n>_bot`:
  `fight` when an enemy is in view and it isn't a low-health retreat; `escape` when hurt below
  40 % with an enemy near; `move` while running without an enemy in view, at most once per
  2x its cooldown, never in freeze time; `heal` when it or a teammate near is below 60 %;
  `support` when 2+ teammates are near and an enemy is in view; `never`. A random 0.3-1.2 s
  reaction by skill, cooldowns always respected, never more than one ability a second. A
  utility ability (move/support) is never spammed: each has its own "last used" floor. A bot with
  more than three abilities to use takes the one it used longest ago, waits 2-3.5 s between any two
  and 3-6 s between two of a kind (escape, heal 3; support 5; move 6).
- The brain branch is only needed if bots should plan routes around abilities (wall climbs,
  double-jump gaps); not in this phase.

## 5. Integration

| Area | Classes | Phase |
|---|---|---|
| Game Mode Studio | the mode panel's Classes list (`Graph.classes` -> `<mode>.classes.ini`); events On Class Chosen, On Ability Used; nodes Set Class, Get Class, Class Is, Use Ability, Reset Cooldown | P1 |
| Classic, Match, Deathmatch, Battle Royale | a class's "Add to modes…" writes `<mode>.classes.ini` (opt-in) | P1 |
| Zombie Plague 4.x / ZP Advanced / ZE (5.0) | `gm_lsczp.sma`: `side=zombie` classes as ZP zombie classes, `side=human` ones as human classes (ZP 5.0) or applied at humanize (4.x) | P1 |
| Jailbreak (gm_jail) | `role=guard/prisoner` classes offered to that side in the pick menu | P1 |
| Map editor | `ls_weapon_spawner`, `ls_pickup` key `classes=` (only those may take it); `ls_class_changer` point (use it to open the menu) | P1 |
| Creature Studio | `hates = class:<name>` targets / ignores players of a class | P1 |
| Weapon Studio | the class's `weapons`/`allow`/`forbid` name custom weapons (a weapon has no list of classes of its own) | P1 |
| Community | kind `class`: carries custom weapons and items, creature types, files, logic; owner namespace; used-by; Get asks | P1 |
| Send to servers | `own:classes` block in the server's classes.ini, files, the weapons it carries | P1 |
| FastDL | `models/player/<m>/` files already pass | P1 |
| MCP | `class_list/read/create/update/delete/check/viz/try/send`, same policy model, policy tests, docs/MCP.md | P1 |
| i18n | new app namespace `classes` (en); in-game lines in `loner_classes.txt` (en) | P1 (en), Later (all) |
| Replay / sim logs | class in gm_simrec rows | Later |

### 5.1 Sharing (kind `class`)

`classkind.rs`, on `weaponkind`'s rules: a shared class packs your own custom weapons and items
it names (weapons, allow), their creature types, the class's own files (player models, sounds,
sprites; relocated under `lsc/gb<id>/` and `models/player/gb<id>_<m>/`), renamed into your
`gb<id>_` namespace; shared ones are declared (`needsWeapons`, `needsClasses`). Install: the
safe-path check and `inside()` for every path, the capability gate for any logic, Get asks
before fetching dependencies, rollback on failure, `crate::safety::before` before every delete.
Used-by: a class can't be removed while a mode's `<mode>.classes.ini`, a GMS graph, a map's
entities (`classes=`) or another package names it; a weapon can't be removed while a class names it.

## 6. Visualizer

As data (`classviz.rs`, the same numbers the UI and MCP show):

- **Stats vs a stock player and other classes**: run speed with a knife and a rifle (250 x speed,
  221 x speed), effective HP against a typical rifle (the game's armor rule: armor ratio 0.5 and
  bonus 0.5: health takes half of each hit and armor a quarter, so `EHP = hp + min(2A, hp)`; per
  weapon armor ratios in the detail view),
  jump height (`45 x jump / gravity` units, the stock 45), fall time, knockback.
- **Ability timeline**: 60 s of each ability used as soon as it's ready (uses respected), with
  its active time drawn, cooldown bars, and the passive triggers' timer.

## 7. Phases

1. This note. Shared behaviors added to `ls_abilities.inc` (double_jump, wall_climb, aura, scream).
2. Plugin runtime: one class with an ability working in game (a Linux test machine, `~/sim/C1`).
3. Rust: classes.ini parse/check/write, per-mode files, model check, viz, routes; tests.
4. Studio UI with preview, comparison and timeline; Playwright at 1440 and 1024.
5. Game Mode Studio, ZP, Jailbreak, editor, Creature Studio links.
6. Sharing (kind `class`), send to servers, MCP parity, docs/MCP.md.
7. Bots: choosing and using.
8. End-to-end: a class with a custom weapon and an ability used in a mode, shared, installed into
   a clean profile, uninstall refused by used-by, remixed, sent to a server.

## 8. As built

(filled in as phases land)

**Plugin runtime (as built, 2026-12-06).** `gm_classes.sma` + `include/ls_classes.inc` (no
natives: callfunc publics `api_count`, `api_class(i, name[32], disp[32])`, `api_offered`, `api_find`,
`api_get`, `api_set(id, name)` (applies now, `""`/`none` clears), `api_use(id, slot 1-16)`,
`api_reset_cd(id, slot|0)`, `api_ready(id, slot)` (tenths of a second), `api_knockback(id)`;
forwards `lsc_on_chosen(id, c)` and `lsc_on_ability(id, c, slot)`; commands `lsc_set`, `lsc_use`,
`lsc_list`, `lsc_reload` (the mode's file only: classes.ini and its files are read at map start),
`lsc_debug 1`, players `say /class`, `class`, `ls_ability N`, `say /ability N`). classes.ini and
`<mode>.classes.ini` as §2 (weapons.ini's comment rules, the clamps, control characters and
`" ; % [ ] = |` refused and logged; a mode file naming an unknown class is logged). `side = zombie`
classes are left to the ZP bridge (not in the menu); `role` maps guard to CT, prisoner to T. `armor = 0`
keeps whatever armor the mode gave. A class faster than `sv_maxspeed` allows raises it at map start.
The four new behaviors are at the end of `ls_abilities.inc` (`lsab_cmd` from `FM_CmdStart`;
`time=0`: till death), and gm_customweapons runs them for weapons and items too; a class's knockback
also scales gm_customweapons' `knockback` behavior (it asks `api_knockback`). English lines
(`LSC_*`) are in `loner_en.txt` (the per-language files are `loner_<code>.txt`, so no
`loner_classes.txt`). Bots read gm_people's `style` and `skill` (`people_get`, optional; the same
aggression/teamwork table gm_people gives the brain; without it a roll from the bot's name):
ls_bots.inc/gm_botapi have no aggression or skill natives. Bots only fire a ranged ability (scream,
aura) with an enemy inside its reach and an aimed one (freeze, slow, knockback...) with an enemy
in their sights; an ability with nothing to do isn't spent and the bot waits 3 s.

Tested on a Linux test machine `~/sim/C1` (a copy of W1: `~/sim/base` holds only CSVs; port 27081,
aim_map and de_dust2, 4 bots, five runs of 3-4 minutes, each stopped and checked with ps), driven
by rcon and a bench plugin (`lsc_bench`, not shipped): scout (`speed 1.2`, `health 90`, `jump 1.3`,
dash on flashlight cd 5 uses 3, passive `double_jump up=300`, scream on nightvision) and tank
(`health 200`, `armor 100`, `speed 0.85`, `knockback 0.3`, jetpack on jump_air). Seen in the log:
stats at spawn (health 90/max 90, maxspeed 300 with the USP, 265 with an AK, 187 for the tank's
M249), the dash (horizontal 699-700, up 119), "Dash refused: ready in 3.6 s", "no uses left (3 of
3)", the HUD line (`Dash [F] 5s (2)    Scream [N] 8s`, `Dash [F] used up`), a jump from the ground
273 u/s in the first frame (the stock 235), the double jump (300 in the air, jumps left 0), the
scream (the enemy's maxspeed 1.0), the nightvision key and `ls_ability 1`, on_low_health and
on_kill triggers, an armoury AWP left on the floor ("may not pick up awp (sniper)"), buying an AWP
and an SG550 in a buy zone refused (`CS_OnBuyAttempt` and `CS_OnBuy`), a carried item with
`double_jump | aura` (the enemy beside it 90 to 30 health in 4 s), a `knockback force=400` item
moving a scout 400 and the tank 120, bots choosing classes by taste (a team mixed, re-picking now
and then) and using dash, jetpack and scream when it fits (a few uses a minute across 4 bots, no
repeats inside the cooldown). No runtime errors. amxxpc: gm_classes, gm_customweapons compile clean.

Not done here: `gm_classes` isn't in the app's plugin lists yet (`setup/core.rs` `OUR_PLUGINS` and
`ALWAYS_ON`, the Rust side's), and `weaponlayer.rs`'s behavior schema doesn't know the four new
behaviors. Ability kills are named in chat only for damage an ability deals itself.

**Integrations (as built, 2026-12-06).** `gm_lsczp.sma` (listed after gm_lswzp in zombie, zp5 and
ze `.plugins.ini`; gm_classes must load before it): which ZP runs is told by which ZP natives were
there at load (its cvars don't exist yet while precaching, when classes must be registered); the
mode's offered `side = zombie` classes become ZP zombie classes (4.x: hp, speed x 250, gravity,
knockback, model or `zombie_source`, ZP's `v_knife_zombie.mdl`; 5.0: speed as ZP's multiplier,
`zp_class_zombie_register_kb`, ZP's default claws), `side = human`/`any` ones ZP 5.0 human classes.
On infection/cure gm_lsczp calls `api_zp`: ZP keeps model, health, speed, gravity and knockback, the
class adds abilities, triggers, jump and the HUD line (a "lite" class); nemesis, assassin, survivor
and sniper get none; on 4.x a human keeps gm_classes' own pick (given again after an antidote).
gm_classes asks `api_owned` and leaves those players alone (its menu says ZP picks). Jailbreak:
`role` classes go to their side as before; gm_jail calls `lsc_equip` after its own equip (a class's
weapons over the guards' M4/deagle, not a prisoner's "picked up a gun": `lsc_giving`) and
`lsc_suspend` for both duelists of a last request (abilities, triggers, HUD off; stock speed,
gravity, jump, knockback) till it ends. gm_components: `classes=` on `ls_weapon_spawner` and
`ls_pickup` (only those classes take it, others get "Only for: Scout, Tank" now and then; without
gm_classes the key does nothing); `ls_class_changer` (point, `classes=`, `team=`, `model=`, default
`models/w_kevlar.mdl`, a HUD hint within 64 units): USE within 64 units opens the menu with those
classes (the mode's offer, or any named class in a mode with no classes file), the pick applies at
once with no more health than before. New API: `api_in`, `api_menu`, `api_suspend`, `api_equip`,
`api_giving`, `api_zpinfo`, `api_zp`; the mode's offer is read while precaching now. The deagle buy on the bench:
not gm_classes. With gm_classes paused it still failed: bots on aim_map are never in a buy zone
(`cs_get_user_buyzone` 0) and the bench's `mp_buytime` is 0.25; the class hooks only refuse a
class with `allow`/`forbid` lists.

Tested on C1 (aim_map classic, de_dust2 zp5, zm_deko2 zombie (4.3); 4 bots, four short runs, each
stopped and checked with ps): a spawner `item=ak47 classes=tank` left alone by a scout standing on
it, `classes=scout` taken; an `ls_pickup classes=tank` staying under a scout and taken once he
became a tank; a bot holding USE by a changer opening it (another bot elsewhere on the map not), the station pick
applying tank with health kept at 90; suspend (maxspeed 186.9 to the M249's stock 219.9, ability
refused, back to 186.9); ZP 5.0: runner registered as zombie class 6, medic as human class 2, an
infected runner on ZP's 2000 hp, 274.9 maxspeed, 0.8 gravity with the class's jump and scream, a
cure giving medic, raptor/classic humans no class; ZP 4.3: runner class 5, the same stats, an
antidote giving the medic pick back. Bench plugins (not shipped) drove it.

**Creature `hates = class:<name>` (as built, 2026-12-06).** Brain branch `ls-classes` (on `ls-weapons`):
`hates = class:<name>` (only players of that class) or `!class:<name>` (everyone else; no class counts
as "else"), one class per type, names `[a-z0-9_]`; `LsHatesFromString` interns the name (up to 63) into
the hates int above the team bits, `LsIsHostilePlayer` checks it; a new server command `ls_creature class
<player index> [name]` stores each player's class (server-only, cleared at map load), `ls_creature_ver`
4. gm_classes sends it on a change (apply, clear, spawn, disconnect) only when `ls_creature_ver >= 4`.
Without a class filter nothing changes. The app's creatures.rs keeps and checks `class:`/`!class:`
(Creature Studio's Enemies switch still shows all/t/ct; the value is kept when untouched). Tested once
on C1 (aim_map, 4 bots, `bot_zombie 1`, god mode, a bench plugin; stopped, ps checked, C1's cs.so,
gm_classes, creatures.ini and plugins.ini put back): `huntscout` (`class:scout`) spawned 120 units from
a tank and 520 from a scout went for a scout (`-> tariq_hs`, then `-> Luigi W.`), `huntall` and
`!class:scout` took the tank next to them.

**Ubuntu list (in game, as a human, one bench):**
1. The pick menu: looks (two lines a class, the stats and abilities line, `*` on yours, full and
   other-team classes grayed out), paging past 5 classes, a pick applying now in the first 10 s and
   "from your next spawn" after.
2. The keys by hand: F (the flashlight stays off), N, T (no spray), holding E 0.4 s on nothing (and
   not at a door, a hostage, the planted bomb), jump in the air; the refusal lines; the HUD line's
   place over the HUD and next to gm_customweapons' item line.
3. How the dash, double jump (and its feel with ping), jetpack and wall climb play; scream's shake.
4. A class model (`models/player/<m>/<m>.mdl` with team variants) on a real map; `snd_pick`.
5. `pick = team`, `random`, `forced` with Game Mode Studio's Set Class; `when = round`; `limit`.
6. A custom weapon in `weapons` (`lsw:<name>`) given at spawn and `allow = pistol` refusing a rifle
   from the floor and the buy menu (and a custom weapon's buy via `lsw_on_buy`).
7. The chat line for an ability kill (a scream can't kill; try `damage amount=200` on an ability).
8. Buy a deagle in a real buy zone with a class that allows everything, and with `allow = pistol`
   (the deagle goes through), an AWP with `forbid = awp` (refused, center message).
9. A map with `ls_class_changer`: the HUD hint, USE opening the menu with only its classes, the pick
   at once (health not raised); `ls_weapon_spawner`/`ls_pickup` with `classes=`: the "Only for"
   message as another class, taken as the right one.
10. Zombie Plague 4.3 and ZP 5.0 (zp5, ze): ZP's zombie class menu listing the class with its
   description, infected as it (model, speed, gravity, knockback feel), its ability keys and HUD
   line as a zombie; ZP 5.0's human class menu; gm_classes' `/class` saying ZP picks.
11. Jailbreak with `jailbreak.classes.ini` (a guard and a prisoner class): each side's menu, the
   guard class's weapons after the M4/deagle, a prisoner class weapon not making you a rebel, and a
   last request with the class's abilities and speed off until it ends.
12. The slowed glow. Slow an enemy (a class's `slow`, a `scream` with factor 0.3, a weapon's `slow`; a
   bot too): pale blue for as long as they run slowly, gone with it. Then: frozen while slowed (freeze's
   blue, then pale again if the slow outlasts it), burning while slowed by the other plugin (a weapon's
   burn on a class's slow: orange, then pale), killed while slowed (the body and the next spawn are plain),
   a new round, a class change and leaving while slowed, and a slowed player who's invisible (stays
   invisible) or wears a mode's glow (a jail rebel's red, Deathmatch's spawn protection: kept; frozen,
   it's blue, then red again). No glow left on anyone at the end; the log quiet.

**Abilities past three (in game; bench list).** An older plugin reading a newer file skips
`ability4` on and `menu_key`, and an unknown `menu` key word keeps the slot's own key. Set `lsc_debug
1`; `lsc_list <class>` prints each ability and the key it ended up on.
1. A class with 3 abilities (F, N, T) made before: the same keys, HUD line and class menu as before;
   no key opens the menu; `/abilities` lists the three with their keys.
2. 6 abilities (F, N, T, three `menu`): hold E opens the menu on nothing usable, not at a door,
   hostage or planted bomb; 1 fires the fourth at the aim of that moment; hold E again and 0 close it;
   it closes by itself after 10 s; picking a cooling one says so and leaves it open, counting down.
3. 16 abilities: 8 and 9 turn the pages round; `ls_ability 16`, `/ability 16`, `lsc_use 1 16` work,
   17 does nothing.
4. Two abilities on F: the first on F, the second in the menu, a log line naming both at map start.
   All of F, N, T, E with a fifth: hold E opens the menu with E's ability in it. `menu_key =
   nightvision`, `spray`, `flashlight`: that key opens it (no spray, no flashlight).
5. The HUD with 1, 3, 6 and 16, and with 31-letter names: lines whole, above health and ammo.
6. Menu open, then: killed, class changed (`lsc_set`), round ends, a Jailbreak last request starts:
   it closes, nothing fires. After each, and after reconnecting as the same slot, every ability is ready
   with its uses back.
7. 16 passives (double_jump, aura, shield...): on at each spawn, ended at death, no log errors.
8. 31 bots with 16 mixed abilities, `lsc_debug 1`, 10 minutes: uses beyond slot 3 in the log
   (`slot 4`-`slot 16`), no bot twice within 1.8 s, no two moves within 6 s; frame time against the
   same class with 3; entity count flat over rounds; no run time or stack error.
9. A mode with On Ability Used -> Use Ability (2, 3 ... 16): stops 8 deep, no error. Reset Ability
   Cooldown "All of them" readies slot 16.
10. The 1.2.0 test plugin from before this on the 16-ability file: loads, the first three work.

**Arch list (cargo; nothing on this branch's Rust was compiled yet, only `rustfmt --check`):**
- New tests: classes (`parse_reads_like_the_plugin`, `round_trip_keeps_comments_unknown_keys_and_edits_in_place`,
  `templates_check_clean_and_survive_the_file`, `injection_is_refused`, `names_weapons_and_lists_are_checked`,
  `clamps_and_ranges`, `unsafe_model_names_and_paths_are_refused`,
  `player_model_check_needs_hitboxes_and_names_missing_animations`, `sixteen_abilities_round_trip`,
  `three_or_fewer_are_written_as_before`, `abilities_past_the_keys_go_on_the_menu`, `every_ability_is_shared_whole`, `mode_files_round_trip`,
  `one_class_at_a_time_and_community_names_stay_read_only`, `the_live_list_reads_the_plugins_reply`,
  `behavior_lists_feed_the_shared_helpers`); classviz (`the_armor_rule`, `stats_numbers`,
  `the_timeline_uses_each_ability_when_ready`); classkind (`a_class_with_a_custom_weapon_round_trip`: make, mode,
  pack, install into a clean profile, used-by, remix, send; `a_hostile_class_package_writes_nothing`,
  `a_failed_install_leaves_nothing_half_in`, `a_failed_update_puts_the_old_class_back`,
  `the_class_kind_is_known_and_asks_about_creatures`, `a_mode_carries_its_classes`); weaponlayer
  `the_class_behaviors_are_shared`; mcp `class_routes_follow_the_policy`; `studio::gen::cls::tests` (3);
  `editor::components::tests::class_keys_are_in_the_fgd_and_the_library`; `setup::core::tests::classes_load_before_mode_plugins`;
  `creatures::tests::hates_takes_a_class`.
- Re-run (code they cover changed): mcp `every_route_has_an_explicit_policy`, `typed_tools_are_never_stronger_than_app_call`,
  `mcp_route_coverage -- --ignored`; weaponkind, community, communitylib suites; creaturekind `kind_of`;
  `gen::tests::every_node_snapshot` (expected to fail already at weapon-studio's HEAD: weapon event nodes missing from
  the every_node graphs); `graph::tests::registry_is_complete`, `every_category_is_listed_once`; `compat_tests`.
- `weaponlayer::the_ui_fixture_is_the_schema` with `UPDATE_UI_FIXTURES=1` (the four behaviors were hand-added to
  app/ui/tests/weapons-layer.schema.json); review and commit the regenerated file.
- The 105 Game Mode Studio Playwright specs through `tools-dev` (they need the real backend); then `cargo clippy`.

**Known gaps (closed at 2.0.0):** the shipped brain has `ls_creature_ver` 4 and Creature Studio's Enemies picker offers
"Only class…" / "Everyone except class…"; MCP `class_send` asks (f96c193da). What only a person can judge in game
(hold-E menu and wall climb by hand, how a slow or a blast looks, the ability-kill chat line) is on the bench's
NEEDS-A-PERSON list.

## 9. Graduation (2.0.0)

Audited like the map editor and the other studios: unsaved work (Save / Don't save / Cancel on quit, recovery copies)
and Windows-safe saves were already in; check messages are translatable (every class message a `Msg` template, a
list's count its own message); `#` and `//` are refused in names and lists (they start a comment in the game's
files); Save refuses taking out a class a map, a Game Mode Studio mode, a weapon or a creature still names (the
modes' own lists it saves itself) and `gb<id>_` names (the community's); a remix keeps the shared class's files when
the package goes; install and remix keep to the 32 classes; a failed install takes back what it copied; MCP
`class_create` lowers the name like the app. Plugin: the model budget counted the map's own models twice (`ls_fx`),
a model whose textures can't load is left out whole, the pick menu fits the game's 512 bytes (fewer a page),
`sv_maxspeed` stays raised after server.cfg runs, a cleared class ends its passives, a suspend's end starts them
again, switching class within the first 10 s keeps the damage taken and isn't allowed after an ability was used, a
bot keeps a class the mode gave it, a jump in water isn't a jump in the air, floor armor isn't a weapon, every HUD
line breaks at 68 bytes, and on a dedicated server (which has none of the game's sounds) a sound in the game's own
folders is taken as the players'. The Studio says where the engine sets limits: hitboxes and animations of a look,
the game's own keys (`ls_ability <n>` for players' binds), and that speed, jump and movement abilities are the
server's (a moment late with lag).
