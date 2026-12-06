# Classes (Class Studio)

Status: design note for 1.2.0, **beta**, branch `class-studio` (app, from `weapon-studio`) and
`ls-classes` (brain, from `ls-weapons`, only if the brain needs it). Not shipped.

Class Studio makes player **classes**: a player model, stats (health, armor, speed, gravity, jump,
knockback taken), starting, allowed and forbidden weapons (stock and Weapon Studio's), and up to
three abilities on the game's own keys with cooldowns, plus passive triggers. Modes hand classes
out by a pick menu, by team, at random or forced. Like Weapon Studio it is server side only:
players need nothing but the files the server sends.

It is its own studio, built like Creature Studio and Weapon Studio (Tools > Make): the list of
classes, the preview on the left (the player model, the stat comparison, the ability timeline),
the traits on the right, Save, Try it, Send to servers, Share. It reuses Weapon Studio's shared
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
  Players who bind their own keys can use `ls_ability 1|2|3`; `say /ability 1` works too.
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
ability1_key  = flashlight       ; flashlight nightvision spray use_hold jump_air passive
ability1_cd   = 6                ; seconds (0.5-300; passive: 0)
ability1_uses = 0                ; per life, 0 = no limit
ability1_snd  = player/pl_jump2.wav
ability1_fx   = trail color=80,200,255 size=6 life=1 | light size=80 life=0.3
ability1_bot  = move             ; how bots use it: fight escape move heal support never
ability2 ...  ability3 ...       ; the same keys
on_spawn    = armor amount=50    ; passive triggers: spawn kill hurt hit low_health death timer
on_low_health = heal hps=10 time=3 who=self
low_health  = 30                 ; the low_health threshold
timer       = 10                 ; on_timer period
fx_spawn    = teleport           ; fx_<trigger> effect lists, as weapons.ini
limit       = 0                  ; at most this many players of a side with it (0 = no limit)
bot         = scout              ; bot taste: assault support sniper scout tank stealth
modes       =                    ; mode ids it's offered in ("" = every mode that takes classes)
snd_pick    =                    ; played to the player when chosen
```

Numbers are clamped like the plugin clamps them. Names are `[a-z0-9_]`, 24 letters at most.
32 classes per game, 3 abilities and 8 passive triggers per class, 4 behaviors per list.
Every free-text value refuses control characters; `name`, `desc` and `ability<n>_name` refuse
`" ; % [ ] = |` (INI and format injection), as weapons.ini's shown name does.

New shared behaviors (added to the end of `ls_abilities.inc`, so weapons and items get them too):

| behavior | keys | does |
|---|---|---|
| `double_jump` | `jumps= up= time=` | extra jumps in the air (`time=0`: as long as the trigger is passive) |
| `wall_climb` | `speed= time=` | moving into a wall while holding jump climbs it |
| `aura` | `hps= radius= time= who=team\|enemy` | heals (or with `hps<0` hurts) everyone near each half second |
| `scream` | `radius= time= factor=` | stuns enemies near: slowed to `factor` (0 = frozen) and their screen shaken, through no walls |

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
they change the game's balance more). Game Mode Studio modes keep the list in the graph
(`Graph.classes`, like `Graph.weapons`) and `register_mode` writes the file; built-in modes get
theirs from Class Studio's Modes tab.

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
- **Speed**: `Ham_CS_Player_ResetMaxSpeed` (post) scales `pev_maxspeed` by `speed` (and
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
  seconds left, only when something changes.
- **Passive triggers**: spawn, kill, hurt, hit, low_health (once each time health crosses it),
  death, timer.
- **Bots** (§4).
- Forwards (callfunc API, no native dependency, like gm_customweapons): `lsc_on_chosen(id, c)`,
  `lsc_on_ability(id, c, slot)`; public functions `api_count`, `api_class(i, name[], disp[])`,
  `api_get(id)`, `api_set(id, name[])`, `api_use(id, slot)`, `api_offered(i)`.
- Commands for tests and bots: `lsc_set <#id|name> <class>`, `lsc_use <#id|name> <slot>`,
  `lsc_list`, `lsc_reload`.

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
  utility ability (move/support) is never spammed: each has its own "last used" floor.
- The brain branch is only needed if bots should plan routes around abilities (wall climbs,
  double-jump gaps); not in this phase.

## 5. Integration

| Area | Classes | Phase |
|---|---|---|
| Game Mode Studio | the mode panel's Classes list (`Graph.classes` -> `<mode>.classes.ini`); events On Class Chosen, On Ability Used; nodes Set Class, Get Class, Class Is, Use Ability, Reset Cooldown | P1 |
| Classic, Match, Deathmatch, Battle Royale | Class Studio's Modes tab writes `<mode>.classes.ini` (opt-in) | P1 |
| Zombie Plague 4.x / ZP Advanced / ZE (5.0) | `gm_lsczp.sma`: `side=zombie` classes as ZP zombie classes, `side=human` ones as human classes (ZP 5.0) or applied at humanize (4.x) | P1 |
| Jailbreak (gm_jail) | `role=guard/prisoner` classes offered to that side in the pick menu | P1 |
| Map editor | `ls_weapon_spawner`, `ls_pickup` key `classes=` (only those may take it); `ls_class_changer` point (use it to open the menu) | P1 |
| Creature Studio | `hates = class:<name>` targets / ignores players of a class | P1 |
| Weapon Studio | a weapon's `classes =` (only those classes may hold it); the class's `weapons`/`allow` name custom weapons | P1 |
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
2. Plugin runtime: one class with an ability working in game (testbench_ubuntu, `~/sim/C1`).
3. Rust: classes.ini parse/check/write, per-mode files, model check, viz, routes; tests.
4. Studio UI with preview, comparison and timeline; Playwright at 1440 and 1024.
5. Game Mode Studio, ZP, Jailbreak, editor, Creature Studio links.
6. Sharing (kind `class`), send to servers, MCP parity, docs/MCP.md.
7. Bots: choosing and using.
8. End-to-end: a class with a custom weapon and an ability used in a mode, shared, installed into
   a clean profile, uninstall refused by used-by, remixed, sent to a server.

## 8. As built

(filled in as phases land)
