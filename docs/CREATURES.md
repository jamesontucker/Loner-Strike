# Creatures

The Creature Framework lives in the ReGameDLL fork, `regamedll/dlls/creature/` (branch `ls-creatures`). It gives game modes
creatures to fight or run from, such as zombies, aliens, wildlife and turrets. Bots treat them as enemies, and plugins and the
Studios can create and control them. If no creature is spawned, the game is stock: the precache list stays empty, nothing extra
thinks, and the only added work is one `LsCreaturesExist()` check per bot game event.

Plan background: GAMEMODES-PLAN.md §6 and the addendum "the Creature Framework and Creature Studio".

## 1. The interface

Every creature is registered in one list and reached through `ILsCreature` (`creature.h`). This holds whoever provides it:

| Method | Meaning |
|---|---|
| `Entity()` | the entity, for identity (null once it's gone); for adopted ones only a pointer to compare, never call into it |
| `Vars()` | its entvars: the safe way to read position, health etc. for any provider |
| `Provider()` | `"ls"` (ours) or `"adopted"` (someone else's, such as MonsterMod's) |
| `Type()`, `Category()` | the type from creatures.ini; category: infected, alien, wildlife, mechanical, boss, special |
| `IsAlive()`, `Health()` | |
| `SetTarget(ent)` / `GetTarget()` | whom to attack (null = let it choose) |
| `SetBehaviour(b, spot)` / `GetBehaviour()` | idle, wander, patrol, guard, chase, flee; `spot` = new home |
| `Threat()` | 0..1, so a bot can choose whom to shoot first (damage × rate; ranged and bosses rate higher) |
| `IsHostileTo(player)` | would it attack this player (alive T/CT, filtered by `hates`) |
| `LastNoise(&pos, &when, &range)` | the last sound it made, for bot hearing |
| `Kill()` | dies as if killed by the world |

Providers implement `ILsCreatureProvider` (`Name`, `Available`, `Spawn(type, origin, yaw, keys)`). Registry functions:
`LsCreatureRegister/Unregister`, `LsCreatureCount()` + `LsCreatureAt(i)` (returns null for gone ones, so iterate and skip
nulls), `LsCreatureOf(ent)`, `LsCreaturesExist()`, `LsCreatureSpawn(type, origin, yaw, keys)`.

### The native provider: `ls_creature`
- **`CLsCreature : CBaseMonster`** is the entity, classname `ls_creature`. It has `FL_MONSTER`, is `SOLID_SLIDEBOX`, takes
  damage with hit groups (head ×3, from `CBaseMonster::TraceAttack`) and bleeds per type. `pev->netname` is the type name and
  `m_hEnemy` is its target. Creatures don't hurt each other.
- **`CCreatureImprov : CImprov`** handles locomotion. It is the hostage AI's movement (`CHostageImprov`) written as a sibling
  class, so hostages are untouched. It follows nav mesh paths through `CNavPathFollower` with `HostagePathCost`, and handles
  ladders, ledge jumps (the hostage's three look-aheads), obstacle feelers, wiggling when stuck, and step lifting on touch. It
  pushes doors, smashes `func_breakable`s in the way, and keeps a little room from players and other creatures. It uses the
  type's walk and run speeds. When the goal is close and visible it goes straight there, and with no nav mesh at all it always
  goes straight (a failure after 2.5 s without headway).
- **Senses.**
  - Sight: within `detect_radius` and inside `detect_fov`. When alert (after someone, searching, or hurt in the last 5 s) it
    sees all round at 1.5× the radius. Walls and smoke block sight, glass doesn't.
  - Noticing takes 0.15–1 s depending on distance; it is instant up close or when alert.
  - Hearing: the bots' own table (`IsGameEventAudible`) times the type's `hearing`. A bullet landing within 150 units also
    alerts it.
- **Behaviors.**
  - Home: idle, wander (around home), patrol (a `path_corner` chain with each corner's `wait`; without one it wanders the
    nav areas within `radius`), guard (holds its spot and fights only near it), chase (a hunter that always knows where the
    nearest enemy is: horde mode).
  - Then: chase → melee attack (a wind-up of `attack_delay`, then a hit if the target is still in reach and in sight, with
    view punch) or ranged attack (a trace with `spread`, a tracer, and damage to whatever it hits) or a shockwave (below).
  - Shockwave (`attack = shockwave`, Half-Life's houndeye blast): it closes to `attack_range`, winds up for
    `attack_delay` (the attack sound, its range-attack sequence), then blasts: everyone on the other side it can see from
    where it stands within `blast_radius` takes `damage` × (1 − distance ÷ `blast_radius`), sonic damage with a little
    view punch. Walls stop it (a barricade built with gaps lets it by); it doesn't hurt its own side. Each packmate (a live
    one of the same type within `blast_radius`, up to 3) adds `pack_bonus` × damage. The blast is drawn as Half-Life's two
    expanding rings (`sprites/shockwave.spr` from valve/, precached with the first type that uses it; bluer with a bigger
    pack) and plays the `snd_hit` sound. A blast once begun goes off: stepping out of the ring is the dodge.
  - Spread (key `spread=1` on the entity; the wave table sets it on hunting waves): a hunter plans its route on the nav
    paying more for areas on the routes others of its kind already plan (up to 1.8×), and far from the target heads for a
    spot to one side of it (by its entity number: straight, ±20° or ±40° off the line from where it spawned, 250 units out), so a wave comes in by
    several ways rather than in one file.
  - Search: it goes to where it last saw or heard someone and looks around.
  - Flee: when below `flee_hp`, or when passive (`aggression 0`) and someone comes close or hurts it. It picks the nav area
    that best puts distance between it and the threat, then comes back after a cooldown.
  - Retaliation: a hit always tells it where the shooter is.
- **Animation.** Sequences come from the model's own table: the type's `anim_*` name first, then by activity (weighted
  as the model asks), then player-model names. `ls_creature_debug 4` prints each choice.
  - Idle, walk and run are resolved once per model, with their ground speeds. A model without a run (the HL zombie)
    plays its walk faster instead.
  - Walk and run play back at the real speed ÷ the sequence's ground speed (0.3–4×), so feet match the ground. There
    is a small margin before switching between idle and moving.
  - Attacks: melee uses ACT_MELEE_ATTACK1/2. Ranged types use ACT_RANGE_ATTACK1 first, which is the bullsquid's spit
    `range`, not its tail `whip`.
  - A swing plays once, from frame 0, sped up to fit the attack rate (1–3×). The creature stands still for it: no
    sliding at the target mid-swing. A target stepping well out of reach breaks the swing off.
  - A flinch plays once and holds the creature still, at most once every 2 s.
  - Death plays once and holds its last frame.
- **Crowds.** Creatures pass through each other: `pfnShouldCollide` returns 0 only for a pair of `ls_creature`s, and
  always 1 when no creature exists, so stock behavior is untouched.
  - Before this, one creature stopped in a doorway (a spitter shooting from the B doors) jammed everyone behind it.
    Two spawned close together could end up inside each other with neither able to move.
  - The personal-space push (40 units) still keeps them visually apart.
  - A spawn spot inside a player or a wall moves to the nearest free spot within 128 units that it can walk to.
- **Hulls.** Never wider than a player (32). The engine moves a monster with the player hull that fits its size, and
  anything over 36 wide gets the 64×64×64 "large" hull. That hull doesn't fit through doors the nav mesh (made for
  players) leads through, which is how the bullsquid jammed. Wider hulls in the file are narrowed with a console note.
- **Stuck watch** (once a second, while it is trying to go somewhere and isn't swinging):
  - 2 s without 24 units of headway: hop and shove sideways.
  - 4 s: a fresh path and a shove backwards.
  - 7 s, then every 4 s: back to the newest breadcrumb (a spot it walked through lately, recorded every ~100 units)
    that is free and that nobody can see.
  - Past 15 s with no usable breadcrumb: back to its spawn spot, again only if nobody can see it go or arrive.
- **Death.** The death animation holds its last frame and the body stays `corpse_time` seconds. A creature from a command is
  then removed. One placed in the map (or `persist 1`) hides until its `respawn` or the next round. Map-placed creatures reset
  every round (`FCAP_MUST_RESET`); command-spawned ones are released at round restart (`FCAP_MUST_RELEASE`).
- **Limits.** `ls_creature_max` (48) alive creatures. A spawn is refused when fewer than 100 edicts are free.
- **Cost.** Sight traces go only to the nearest 4 hostile players in range, plus the current target. All creatures share
  a budget of 2 path searches per frame; the rest wait a tick. A goal with no path backs off 1, 2, 4, then 8 s before the
  next search. The "straight at it" visibility check runs 5 times a second.
- **Input checks.** Numbers from the file, keys and commands must be finite and are clamped (speeds ≤ 2000, radii ≤ 8192,
  damage ≤ 10000, health ≤ 100000). Yaw is folded into ±360. Positions outside ±8192 are refused. A bad hull (min ≥ max,
  bottom above 0, top under 30, over 256 wide) falls back to the default hull with a console warning.
- **Round reset.** It relies on `REGAMEDLL_FIXES` (`UTIL_ResetEntities`). The `PLAY_GAMEDLL` test configs lack it, so
  there map creatures don't reset each round and command-spawned ones aren't released.

### Fliers (`movement = fly`: the controller, the stukabat, Studio fliers)
`creature_fly.cpp` (brain branch `ls-flyers`). GoldSrc has no nav in the air, so a flier flies the ground nav at a height.
- **Moved by velocity.** `MOVETYPE_FLY` + `FL_FLY`, no gravity. The mover (`CCreatureFly`, beside `CCreatureImprov`)
  sets `pev->velocity` 30 times a second, eased (no snapping from one heading to another); the engine moves it each frame
  and clips it on the world, and players' games smooth it. It never sets the origin each think (only a spawn spot inside
  something, the once-a-second "inside geometry" fix-up and the stuck escape's start use `UTIL_SetOrigin`).
- **Route.** The ground nav path, each corner flown at the **height band**: the floor there plus the type's
  `cruise_height`, as far as its hull goes up from there (a hull trace, so a ceiling, a beam or a CLIP lid caps it), never
  so low its feet touch the floor. A later corner its hull reaches straight is taken at once (5 times a second), so it
  doesn't fly every corner. Path searches share the creatures' budget (2 a frame); no path backs off 1, 2, 4, 8 s.
  Ladders in the nav are shafts it may fly up (by their length).
- **Direct flight.** Straight in 3D whenever a trace with its own hull says the line to the goal is clear (5 a second).
- **Avoidance.** A hull feeler ahead (0.45 s of its speed, 48-180 units) 10 times a second; shut, it tries four ways round
  (40° up, down, left, right) and steers to the most open, pushed off the wall it saw. Fliers keep 80 units from each other.
  A slight bob (6 units). Pressed against a mode's `ls_barricade` (a gate), it isn't stuck: it waits there like the walkers,
  and Last Stand's gate damage counts it.
- **Stuck watch** (once a second, while it's trying to go somewhere): no headway (16 units closer, or 64 moved) for 3 s,
  then every 3 s: off to a free spot 96-256 units away its hull can fly straight to, then a fresh route. 9 s with no way to
  whom it's after: it leaves them be 10 s (a hunter picks the next). **20 s: removed** (`ls_creature_stuck` log line,
  counted in `ls_creature stats`).
- **Hulls.** The world sees a monster with the player hull that fits its size (`SV_HullForEntity`: up to 36 wide, 72 tall
  the standing hull, 36 the crouched one). The controller is 32 × 72 (`-16 -16 -8` / `16 16 64`), the stukabat 32 × 36
  (`-16 -16 -4` / `16 16 32`): it can't fit a gap smaller than a crouching player. Every hull trace in the mover uses the
  same hull at the box's middle, so what it tests is what the engine moves.
- **Hovering** (a ranged flier, or any with `hover_range`): it keeps its range from the target (`hover_range` min-max,
  else 35-70 % of `attack_range`), at the band over them, drifting round them a little each half second (round the other
  way when a wall's in the way). It fires a volley when it sees them and the line is clear, holding still in the air for it;
  half the time after a volley it moves to a spot within 140-320 units they can't see for 1.2-2.4 s, then comes back out.
- **Swooping** (a biter): it closes in at the band; within 480 units with a clear hull line to them it dives straight at
  their chest (20 % faster), bites on the way through (reach in 3D: 1.5 × `attack_range` from its middle), then pulls up -
  half the time to the ceiling over it (`roost`) for 1-2.5 s, else to a point 180-300 units away - and comes again.
- **Roosting** (`roost = 1`): with nobody to fight it hangs under the ceiling over it or over its home (a hull trace up, as
  the barnacle finds its own; not the sky, not a CLIP lid with open air over it, 96+ over the floor). A map-placed one that
  isn't a hunter starts hanging there. Noticing someone, it lets go and drops into the air.
- **Wings.** Every 1.1-1.9 s while it flies: `snd_fly` (if the type has one and the file exists) and a noise of 900 units
  (600 slow) in `LastNoise`, which the bots hear whether or not the server has the sound file.
- **Death.** It falls (`MOVETYPE_TOSS`, gravity back on) and lies where it lands.
- **Projectiles** (`ls_creature_ball`, any ranged type with `projectile = 1` and its sprite present): a sprite moved by velocity
  (`projectile_speed`), aimed at the target's body when fired (no lead), with the type's `spread`. It hits the first solid
  thing or player it touches (`DMG_ENERGYBEAM`, the creature as the attacker) and passes through its own side
  (`pfnShouldCollide`, and its owner). Lifetime 2200 units' travel (1-6 s). At most 64 in flight, and none while fewer
  than 120 edicts are free. `volley = N` fires N shots a fifth of a second apart (traces or balls).
- **Head damage** (`head_damage`): a type's own multiplier for a head hit. Models whose hitboxes all have group 0
  (Half-Life's controller and stukabat: the engine never reports a head) count a hit within 24 units of their head bone
  (the first bone named "...head..."). 0 (the default) leaves the model's own: Half-Life's hitgroups, head × 3.
- **Animation.** The type's `anim_idle` while it hovers, `anim_run` as it flies; a model with `forward`, `backward`,
  `left`, `right`, `up` and `down` sequences (the controller) plays the one for the way it's moving relative to its
  facing. Hanging: `Land_ceiling` first when the model has it, then `anim_roost` (empty: by its IDLE activity, the
  stukabat's hanging fidgets, a new pick each time one ends). Dropping: its FALL sequence. `ls_creature_debug 4` prints
  every choice with the sequence's name (and `ls_creature_flylog 1` logs each one as `LSFLY ... seq`).
- **Debug and stats.** `ls_creature stats [reset]` prints fliers spawned, engaged (within 20 s), died (to players), escapes,
  removed stuck, hull checks and how many started inside something, and projectiles fired / hit / hit on a target moving
  across the line over 100 u/s / refused / most in flight. `ls_creature_flylog 1` writes `LSFLY` lines to the server log
  (spawn, engage, seq, escape, gives up, removed, solid, died with who did it, each ball's end) for sims.

## 2. The data file: creatures.ini

Path: cvar `ls_creature_file`, default `addons/amxmodx/configs/gamemodes/creatures.ini` (shipped from
`plugins/configs/gamemodes/creatures.ini`; the file is optional). The fork has built-in types, and the file adds new ones or
overrides them by name. `ls_creature reload` re-reads the file, but new models and sounds wait for the next map. A type
keeps its slot for the whole server run, so live creatures keep their type. New names are appended. A name the file
dropped is disabled (no new spawns), not removed. Comments start with `;`, `#` or `//`.

```ini
[runner]                    ; type name
base = zombie               ; start from another type (optional)
name = Runner               ; display name
category = infected         ; infected | alien | wildlife | mechanical | boss | special
hp = 60
speed = 300                 ; running
walk_speed = 110
aggression = 1              ; 0 never starts a fight (fights back, or flees if 0), 1 attacks anyone it notices
detect_radius = 1200
detect_fov = 160            ; degrees, 360 = all round
hearing = 1                 ; times the bots' hearing ranges, 0 = deaf
attack = melee              ; none | melee | ranged | shockwave
damage = 10
attack_range = 64
attack_rate = 1.6           ; attacks a second
attack_delay = 0.25         ; wind-up before it lands
spread = 3                  ; ranged: degrees
blast_radius = 384          ; shockwave: how far the blast reaches (attack_range: how close it gets first)
pack_bonus = 0              ; shockwave: + this x damage for each packmate near it (up to 3)
flee_hp = 0                 ; flee below this part of its health
behaviour = chase           ; idle | wander | patrol | guard | chase | flee
radius = 400                ; guard/wander/patrol range from home
target = nearest            ; nearest | weakest | attacker | random
hates = all                 ; all | t | ct | class:<name> (only that player class, gm_classes) | !class:<name> (all but it)
respawn = 0                 ; seconds after death it comes back at home (0 = never)
corpse_time = 8
moves = 1                   ; 0 = a turret
frags = 1                   ; score for the killer (only with ls_creature_frags 1: off by default, so mp_fraglimit isn't hit by creatures)
money = 0                   ; money for the killer
model = models/zombie.mdl models/hostage.mdl   ; candidates: the first file that exists wins
skin = 0
body = 0
scale = 1
hull_min = -16 -16 0
hull_max = 16 16 72
glow = 0 0 0                ; always tinted (r g b; 0 0 0 = none)
fallback_glow = 160 160 20  ; tinted only when a later model candidate was used (a stand-in)
blood = red                 ; red | yellow | none
anim_idle =                 ; sequence names, empty = by activity
anim_walk =
anim_run =
anim_attack = attack1
anim_flinch =
anim_die =
snd_idle = zombie/zo_idle1.wav zombie/zo_idle2.wav | player/pl_pain2.wav   ; "a b | c": the first group with a file present
snd_alert =
snd_attack =
snd_hit =
snd_miss =
snd_pain =
snd_die =
enrage_below = 0.4          ; enraged below this part of its health (0 = never; brute, babygarg, boss, gonarch: 0.4)
enrage_speed = 1.35         ; enraged: times its speeds
enrage_damage = 1.3         ;          times its damage
enrage_anim = 1.25          ;          times its attack rate and animation speed
tier2_skin = -1             ; tiers (spawn key tier=2|3): skin / body where the model has one (-1 = its own)
tier2_body = -1
tier2_hp = 1                ; health times for the tier (1 = the mode scales health itself)
tier3_skin = -1
tier3_body = -1
tier3_hp = 1
movement = walk             ; walk | fly (creature_fly.cpp)
cruise_height = 128         ; fly: how high over the floor it flies (capped by the ceiling), 32-1024
hover_range = 0 0           ; fly: the distance it keeps from its target, min max (0 0 = it closes in); one number = that +-20 %
roost = 0                   ; fly: hangs from a ceiling until it notices someone
flock = 1                   ; how many a wave brings together ("3 5": 3 to 5), 1-8
projectile = 0              ; ranged: a visible ball with travel time (ls_creature_ball) instead of a hit at once
projectile_speed = 600      ; units a second, 50-3000
projectile_sprite =         ; sprites/<name>.spr ("" = sprites/xspark4.spr; the spitter's is sprites/bigspit.spr)
volley = 1                  ; ranged: shots an attack, a fifth of a second apart (1-8)
head_damage = 0             ; times damage to the head (0 = the model's own: Half-Life's hitgroups, x3)
anim_roost =                ; fly: hanging (empty: by its IDLE activity)
snd_fly =                   ; fly: wings, now and then while it flies
ls = model=models/zombie.mdl anims=walk run attack1 die   ; the plan's backend form also works
mm = monster_zombie         ; ignored by the fork (the kit's MonsterMod mapping)
bot = zombie_classic        ; ignored by the fork (the kit's bot-zombie fallback)
```

Built-in types:

| Type | Category | Notes |
|---|---|---|
| `zombie` | infected | 100 hp, 230/80 speed, melee 20, wanders; `zombie.mdl` (walk only: runs by playing it faster) |
| `runner` | infected | 60 hp, 300 speed, melee 10 fast, chases (horde); `houndeye.mdl` (a real run) |
| `brute` | alien | 450 hp, slow, melee 40; `agrunt.mdl` (alien grunt) |
| `spitter` | alien | ranged 8 @ 900, flees at 30 %; `bullsquid.mdl` |
| `hound` | wildlife | territorial (aggression 0.35, guard 350), flees at 35 %; shockwave 12 (blast 384, from 192, 1.6 s wind-up, 0.6/s, pack +20 % each); `houndeye.mdl` |
| `turret` | mechanical | doesn't move, ranged 6 × 4/s @ 1200, all-round sight; `sentry.mdl` |
| `boss` | boss | 3000 hp, melee 60, chases; `garg.mdl` at scale 0.7 (the hull stays player-sized) |
| `headcrab` | infected | 25 hp, small (36 tall), melee 8 by leaping (`anim_attack jump`); `headcrab.mdl` |
| `controller` | alien | flier: 140 hp, 260/140, hovers 300-700 from its target at 192 over the floor, volleys of 3 energy balls (12 each, 520 u/s, every 2.2 s, from 1100), head × 2 (by its head bone); `controller.mdl` only |
| `stukabat` | alien | flier: 40 hp, fast (420), swoops and bites 10, roosts, flocks of 3-5 in waves, crouch-sized hull; `stukabat.mdl` only (Half-Life cut the monster; its own sequences: see §8). Bird and bite sounds (the model has none) |

The fliers list only their Half-Life model: a server without it doesn't load the type (a floating hostage would be
silly), and a wave's stand-in comes instead (the spitter for the controller, the runner for the stukabat). The spitter
has `projectile_sprite = sprites/bigspit.spr` but `projectile = 0`, so it plays as before; `projectile = 1` in
creatures.ini (or the Studio) gives it the glob.

**Models.** Each type lists Half-Life's own model first (`valve/models/zombie.mdl` and the like, from the shared depot most CS
installs have; the engine finds `valve/` files from `cstrike`). If that file is missing, `models/hostage.mdl` stands in with a
`fallback_glow` tint, so a mode always plays. The choice is made per map at precache (`ls_creature types` shows "stand-in").
Clients that lack the HL model see an error model; we never put Valve's `.mdl`s on FastDL. Own models for 1.0.0 (§6.4) go
in as the first candidate.

**No CS player models.** CS player models (gign, terror…) aren't supported for creatures yet: they'd stand in the floor
(a player model's origin is the person's middle, a creature's is its feet). The brain skips any `models/player/` candidate
(it says so in the console) and uses the next one, or `models/hostage.mdl`; Creature Studio warns on the Model field. Use
an NPC for human characters (gm_components lifts a player-model NPC to stand on the floor), or a Half-Life-style model
(like `hgrunt`).

## 3. Spawning and commands

**Precache rule.** The engine only precaches while a map loads. A type can be spawned mid-map only if one of these is true:
- it is listed in `ls_creature_precache` (`""` none = stock, `all`, or `zombie runner ...`), set before the map loads (the
  mode cfg, or `plugin_precache`), or
- an `ls_creature` of that type is placed in the map.

Otherwise the spawn is refused with a message. The fork counts its own precaches and warns past `ls_creature_budget` (40
models + sounds, out of the engine's 512/512). On ReHLDS, `rescount` shows the whole picture.

**Map entity** `ls_creature` (point). Keys: `type`, `behaviour`, `path` (first `path_corner` of a patrol), `radius`,
`respawn`, `health`, `speed`, `damage`, `aggression`, `detect`, `hates`, `persist`, `tier`, `spread`, `angles`.

**Tiers and enrage: the look.** The same on every type, with no extra models or precache: tier 2 a yellow glow shell
(255 200 0), tier 3 a red-orange shell (255 70 10) and 8 % bigger (the hull stays), enraged a bright red shell that
pulses, a deep roar (its alert sound at pitch 72) and quicker animation. A type's `tierN_skin` / `tierN_body` add a skin
or body where the model has one. A tier is set at spawn (`tier=2`); enrage happens once a life, when hurt below
`enrage_below`. The same keys work after
`spawn` on the command line and through `DispatchKeyValue`.

**Server command** `ls_creature`:

| Command | |
|---|---|
| `spawn <type> <x> <y> <z> [yaw] [key=value ...]` | only while a map is running; prints the entity index and sets cvar `ls_creature_last` |
| `kill <entity\|all\|type>` | dies (death animation, log line); adopted ones are refused |
| `remove <entity\|all\|type>` | gone at once; adopted ones are refused |
| `target <entity\|all\|type> <entity index\|0>` | attack this player (0 = choose itself) |
| `behave <entity\|all\|type> <idle\|wander\|patrol\|guard\|chase\|flee> [x y z]` | new behavior (and home) |
| `adopt <classname> [type]` | register someone else's monsters (see §5) |
| `list` / `types` / `reload` | (" flies" on a flier's line) |
| `info <type>` | for plugins (ls_cmd): cvar `ls_creature_q` = `known=1 fly=1 roost=1 flock=3-5 ready=1 projectile=1` (`ready`: precached this map), or `known=0` |
| `stats [reset]` | fliers and projectiles this map (§1, Fliers) |

Cvars: `ls_creature_ver` (5: fliers, `ls_creature_ball`, `ls_creature info`; 3: the `spread` key and `attack = shockwave`; 2: state in iuser3), `ls_creature_flylog` (1: `LSFLY` lines in the log), `ls_creature_q` (`info`'s answer), `ls_creature_file`, `ls_creature_precache`, `ls_creature_max`,
`ls_creature_budget`, `ls_creature_debug` (1 beams for mode/target, 2 path debug, 3 console lines), `ls_creature_last`,
`ls_creature_alive`, `ls_creature_frags` (0: kills don't add score).

**For plugins (ls_creature_ver 2).** Each `ls_creature` keeps, every think: `pev_iuser3` = its state (1 idle, 2 wander,
3 patrol, 4 guard, 5 chase, 6 flee, 7 attack, 8 search, 9 dead; a creature at home shows its behaviour, a hunter at home
5) and `pev_enemy` = whom it's after (a player or a creature; 0 when none). Commands:
`ls_creature behave <entity|all|type> default` (back to its own spawn behaviour, its spawn spot as home, no forced
target; a hunter picks its next target itself), `ls_creature speed <entity|all|type> <0.2..3>` (times its normal walk
and run, until it dies; enraged comes on top), `ls_creature tier <entity|all|type> <0..3>` (also the spawn key `tier`;
health keeps its share). Not iuser4: the bots read `pev_iuser4 1` on ls_* entities as "bullets go through".

**Fleeing.** A type's `flee_hp` (and the spawn key `flee_hp=0.3`, per creature, which also works on a live one through
DispatchKeyValue) is the share of health below which it runs; `flee_hp=0` on a creature means it never runs, not even
a passive one. `flee_home` (type key, default 1) sends it back toward where it spawned and it comes back into the fight
from there after the cooldown; 0 runs anywhere away (at most 800 units). `ls_creature_flee_last N` (0 = off): with N or
fewer hostile creatures alive, none runs.

**Friendly creatures (bought turrets).** Type key `friendly = 1`, or spawn keys `friendly=1` and `owner=<player
index>`: on the players' side. It attacks creatures only, creatures see and attack it (it can be destroyed), players'
and bots' shots don't hurt it and bots never aim at it, and its kills count as the owner's (money, log line). It has
`pev_team` 1 for plugins, and its own cap: `ls_creature_friendly_max` (8), apart from `ls_creature_max`. While none is
alive, creatures don't look for any (no extra cost).

**Adaptive live cap.** `ls_creature_adaptive 1` (default): every second the server's frame rate is measured. Under `ls_creature_fps_floor` (85 fps; or 80 % of a lower tick rate) for 2 seconds, the live cap drops to a little
under what's alive (by at least 4, never under 12); at `ls_creature_fps_ok` (105; or 95 % of a lower tick rate) or better for 10 seconds it creeps
back up by 4, never past `ls_creature_max`. Spawns past it wait (wave spawners retry), nobody is removed, difficulty
is untouched. `ls_creature_cap_now` shows it; changes are logged. `ls_perf N` writes a line every N seconds: fps (avg,
worst second, worst frame), the cap now, creature and bot think time a frame, edicts, and how many entities each living
player would be sent (the engine sends at most 256 a frame).

Waves are planned for later: `ls_wave_spawner` in gm_components drives `spawn` lines.

## 4. Events for plugins (AMXX)

The brain talks to plugins through server commands and cvars only (`ls_bot`, `ls_mode`, `ls_sites`); there are no custom
forwards. Creatures use the same channels plus what AMXX already has:
- **Hamsandwich** on the class: `RegisterHam(Ham_TakeDamage, "ls_creature", ...)`, `Ham_Killed`, `Ham_TraceAttack`.
  The entity has the standard `CBaseMonster` vtable. Read the type with `pev(ent, pev_netname, ...)`.
- **Log line** on every death, for `register_logevent`:
  `"Name<uid><auth><TEAM>" triggered "ls_creature_killed" (creature "runner") (entity "123")`, or
  `World triggered "ls_creature_killed" (...)`.
- **Cvars** `ls_creature_last` (the index after a `spawn`) and `ls_creature_alive`.
- Creating one from a plugin: `create_entity("ls_creature")`, `DispatchKeyValue(ent, "type", "runner")`, set the origin,
  `DispatchSpawn(ent)`. Check `pev_flags & FL_KILLME` / `is_valid_ent` afterwards (an unknown type or one that isn't
  precached removes itself).
- The kit (gm_components / loner.inc) should wrap these as `ls_on_creature_hurt/killed` forwards and `ls_creature_spawn()`.
  It can also pick the backend in order `ls mm bot` (§6.1).

## 5. Bots

Coordinated with W2 (TOOLS-NOTES.md, "Agent Y: Creatures"):
- `ls_mode enemyclass ls_creature [threat]` works now. The entity is a normal damageable monster.
- Proposed: `ls_mode enemyclass @creatures`, or always on when `LsCreaturesExist()`. The brain would iterate the registry
  and use `IsHostileTo` / `Threat` / `LastNoise`. That covers adopted MonsterMod monsters and passive or team-specific
  creatures.
- Creatures treat bots as players: they see, hear, chase and hit them. Their sounds are recorded per creature
  (`LastNoise`) rather than sent as bot game events, because stock event code assumes a player source.
- **Fliers** (`cs_bot_ls_modes.cpp`, `cs_bot_ls_nades.cpp`):
  - A bot never walks at one: a knife-only bot leaves fliers out of its pick unless one is within 100 units (diving at it),
    steps back from one closer than 160 and swings when it's in reach.
  - Wings heard (a flier's `LastNoise` within its reach, under 1.5 s old) make it a target without the view-cone test: the
    bot turns and looks up for it. With nothing in sight, wings heard within 1500 get a look that way (up).
  - Last Stand's HE grenades leave fliers out of the packs they aim at.
  - A creature's ball (`ls_creature_ball`) coming at it within 0.8 s and 44 units of its line: a sidestep out of the line
    with the trigger let go (35 % of the time, up to 85 % for the best; once a ball), as a person does when they see one.
  - Last Stand's overrun rule leaves fliers out (they come in over the base and can't hold its floor).
  - **Air watch** (Last Stand): `ls_mode airwatch <x> <y> <z> [secs]` (gm_components sends the first air spawner when the
    wave can bring fliers, `airwatch off` otherwise; without it the brain uses where the last flier appeared, for 60 s). One
    CT bot (the first to have nothing in sight; another when it dies) looks there half the time while nothing is in sight.

## 6. MonsterMod Redo through an adapter

MonsterMod is a Metamod plugin with its own monster code, so its entities are not `CLsCreature`s. We don't assume they fit;
we wrap what they expose. `ls_creature adopt monster_zombie zombie` registers every `monster_zombie` (now, and on a 1 s
rescan while game events flow) as an `LsAdoptedCreature`. It finds them through the engine's own search, since other
modules' entities aren't in our classname hash, and it holds the edict plus its serial number:
- Its private data is another module's classes, so it reads only the edict's entvars and never calls a ReGameDLL virtual
  on it.
- alive = `deadflag == DEAD_NO && health > 0 && takedamage`; health comes from the entvars.
- Hostility and category come from the given type.
- `kill` and `remove` are refused with a message (use MonsterMod's own commands). `SetTarget` and `SetBehaviour` are
  no-ops, because its own schedules run it.
- `adopt` refuses players, `worldspawn`, our own classes, hostages, grenades and items, and the `weapon_`, `item_`,
  `ammo_`, `func_`, `info_`, `trigger_`, `env_`, `light`, `path_`, `game_` and `multi` prefixes.
- Not yet tested against MonsterMod: if its entities have no private data at all, they drop out of the list.

So bots, the list, `ls_creature_alive` and the kit treat MonsterMod monsters like ours. Spawning them stays MonsterMod's own
`monster` command, which the kit's `mm` backend issues and then follows with `adopt`. A fuller adapter would be a small
Metamod shim that forwards MonsterMod's spawn/kill to the registry and maps target/behavior to its `m_hEnemy`/schedules.
That only makes sense after the MonsterMod spike (§6.3) confirms it runs under ReGameDLL.

## 7. What's left

Refreshed for 1.2 (2026-12-06). Done since this list was first written:
- **Creature Studio** (Tools > Studios) is finished in 1.2: types over creatures.ini, Waves & spawn groups, Apply to
  game / Spawn one on the running map, Send to servers, and sharing on Community. Unsaved edits are kept for recovery.
- **Attacks and specials**: ranged attackers (spitter, zap, the gun-carrying types), the `shockwave` attack (radius hit
  with its own sprite), enraging below a share of health (`enrage_below`), tiers (skin, body and health per tier), the
  barnacle, and bought turrets on the players' side (`ls_creature_friendly_max`).
- **Tested in game**: crowds, stuck and pathing were measured on sim copies of the playtest server (§7b), and creatures
  run in Last Stand, Zombie Escape and the Studio's playtests.

Still left:
- **Bosses**: phases and summons. The boss type is a big melee creature that enrages; no phase changes yet.
- **Swimming** creatures (no nav in water), and teleporting, support and summoning specials (the `special` category is
  reserved for them). Fliers are done (§1, Fliers); they can't find a way that exists only in the air (over a pit with no
  floor under it): the direct-line rule covers short cases and the stuck watch the rest.
- **Turrets**: real yaw/pitch bone controllers and a deploy animation; the whole model still turns as it sweeps.
- **Breaking barricades on purpose**: attack the blocking `func_breakable`/`ls_barricade` when a path fails. Only what's
  right in front gets smashed now.
- Gibs on death. (Projectiles are done: `projectile = 1`, §1.)
- **Our own creature models** (4 + boss) as first candidates; the types use Half-Life's models (and stand-ins) today.
- **Custom behaviors** through Game Mode Studio nodes beyond spawning, targeting and the creature events.
- **Bots**: `ls_mode enemyclass @creatures` (§5, proposed), so bots read the registry for adopted and passive creatures too.

## 7b. Measured: crowds, stuck and animations (2026-11-12)

Sim copies of the playtest server (`~/loner-strike-sim/creatures/`: `ls_crec.amxx` records every creature 4×/s,
`crec.py` and `reach.py` read the recordings, `pathrun.sh` and `doorway.sh` are the tests).

- **Cause of the playtest jam.** The spitter's 48×48×40 hull put it on the engine's 64-unit hull. It sat jumping in
  place for 25.6 s near T spawn (-424 -232) and couldn't pass dust2's doors. Creatures also collided with each other,
  so one stopped in a choke held the rest, and two spawned close together could end up inside each other.
- **Pathing benchmark** (de_dust2 Last Stand, wave 1 zombies, defenders frozen and not shooting, so only creature
  movement counts; ~7 min each):

| | stuck (no headway 2.5 s+, not at a barricade or a player) | longest | reached the base | T-spawn lane median / p90 | B lane median / p90 |
|---|---|---|---|---|---|
| before (ls-next r43348308295) | 2.5 % of alive time (62 s) | 36.2 s | 53/54 | 16.5 / 19.5 s | 21.5 / 24.0 s |
| after (ls-creatures r43361583332) | 0.1 % (2 s) | 1.1 s | 36/36 | 16.5 / 21.3 s | 22.0 / 26.4 s |

- **Doorway test** (`doorway.sh`: a spitter in the B double doors, two zombies right behind it). Before: one zombie never
  left its spawn spot (20 s+, jammed) and the spitter attacked with its tail-whip sequence. After: both zombies were
  past the spitter within ~2 s and at the barricade; the spitter spits with `range`.
- **Swings.** Before: zombies moved at a median 19–24 u/s mid-swing, and 20–27 % of swing samples were faster than
  60–100 u/s (the "sliding at you in a superman pose"). After: median 13 u/s. The samples still over 60 are almost all
  the swing's first frame, where the 0.25 s sample window still holds the run-up; about 3 % are later in the swing.
- **Walk/run feet vs ground:** about 10–16 % off at the median, before and after. The HL zombie has only a walk (72
  u/s), played at up to 4×.

## 7d. Measured: fliers (2026-12-11)

Bench sims (a Linux test machine, Linux HLDS, `~/flysim` with `flyrun.sh`, `gm_lstsim` and `flyan.py` in the agent's
scratchpad), Last Stand waves 12-16, 8 bots, Normal, 3 runs each on ls_outpost and ls_lab. Neither map has air
spawners yet: the runs used a test components file (ls_outpost: three air spawners at z 330 just inside the west, east
and south walls; ls_lab: two under the broken skylight at z 330). Each run jumps to wave 12 with $16000 start money,
and a stand that falls starts again at the next wave (`lstsim_upto 16`), so every wave 12-16 is played once a run:
8 bots don't hold waves 12-16 at Normal on either map (they lose to the walkers: fliers did 7-19 % of the damage).

| | ls_outpost (3 runs) | ls_lab (3 runs) | all |
|---|---|---|---|
| fliers spawned (controller / stukabat) | 74 (25 / 49) | 64 (21 / 43) | 138 |
| inside geometry (hull trace at the origin, once a second) | 0 of 2271 | 0 of 1986 | 0 of 4257 |
| removed stuck (20 s) | 0 (1 escape) | 0 (1 escape) | 0 |
| engaged within 20 s | 93 % | 97 % | 95 % |
| killed by bots' guns | 70 % | 48 % | 60 % |
| ... of those the base didn't take with it when it fell | 95 % | 69 % | 83 % |
| killed by the bots' airstrike power-ups | 0 | 14 | 14 |
| flier share of all creature damage | 13 % | 10 % | 11 % |
| balls hitting a target moving across the line (> 100 u/s) | 12 % | 8 % | 10 % (54 of 526) |
| balls hitting at all (bots mostly stand to shoot) | 54 % | 48 % | 51 % |

"Swept away" are fliers still alive when the stand fell (the round restart releases them) - the bots' guns resolved 83
of the 100 fliers that ended in a held fight, the bots' airstrike 14 more, turrets 3. **32 players** (ls_outpost, 31
bots, `lst_fliers 2`, waves 13-14): 397 edicts at most of 2265, 6 balls in flight at most, none refused, 20 of 21 fliers
killed by players. **Animations** shown: controller float (hover), forward, backward, left, right, up, down, attack1,
die1; stukabat Hover, Flying_cycler, Attack_claw, Flinch_small, Death_fall_simple, Land_ceiling, fall_cycler (the drop),
Subtle_fidget / Preen_fidget / Swing_fidget (hanging; a passive one in ls_lab's hangar).
**Rerun for the kill bar** (the 8-bot runs lost most waves, and fliers alive when a base falls go with it): 12 bots,
one step easier (`lst_difficulty 0`, Easy), the same air spawners and re-jumps, 3 runs per map. The stand still
doesn't hold 12-16 throughout (held: ls_outpost 12/14, 12/13/14, 12/13/15; ls_lab 12/15, 12/15, 12/14): 13 and 16
fall most often. 8 bots from wave 1 with the whole economy (Easy, ls_outpost) held 1-12 and fell on 13.

| | ls_outpost | ls_lab | all |
|---|---|---|---|
| fliers spawned (controller / stukabat) | 101 (38 / 63) | 131 (21 / 110) | 232 |
| inside geometry / removed stuck | 0 of 3815 / 0 | 0 of 5878 / 0 | 0 / 0 (3 escapes) |
| engaged within 20 s | 100 % | 100 % | 100 % |
| killed by bots (of all spawned) | 79 % | 76 % | 77 % |
| killed by bots (of those not swept away by a falling base) | 91 % | 100 % | 96 % |
| flier share of creature damage | 16 % | 20 % | 18 % |
| balls hitting a target moving across (> 100 u/s) | 10 % | 8 % | 9 % (61 of 683) |

**Normal Last Stand unchanged** (ls_outpost waves 1-10, no air spawners, 8 bots, 2 runs each, the base = dr-120 869b3ebc
brain + test-120 e7df79e26 plugins): base held 8 and 9 waves (fell on 9 and 10), the new build 6 and 10 (fell on 7, held
all 10); wave times 1-6 base 29-92 s, new 35-70 s. The new build's short run lost three bots to wave 6's hound pack and
fell in wave 7 (the babygarg); nothing the fliers changed runs in a wave without fliers (the bots' ball sidestep, wing
looks and air watch wait for a flier or a ball), so with 2 runs a side this is the spread the base shows too.
The sim tools are kept in `~/loner-strike-sim/fliers/` (flyrun.sh starts the server with `-nomaster`).
**ls_outpost ships its air spawners** (2026-12-16, leftovers-120): three `air=1` spawners in its Last Stand components file
(`plugins/configs/gamemodes/components/ls_outpost.laststand.ini`), one over each wall's firing step at z 330 (west -430 120,
east 430 -260, south 120 -360; the west one moved off the radio mast, the south one clear of the wall's CLIP). Checked against
the compiled map's hull and nav: every spawn spot open air, the nav area under each reaches all 12 CT spawn areas, 24 of 32 CT
spawns a straight flight away (all but the keep's). Confirm run on the PC (native Windows hlds, -nomaster, sv_lan 1, 127.0.0.1;
c13 plugins + r2 brain 30606551; 12 bots, Easy, waves 12-16, 25 min, 2 runs side by side): 100 fliers (controller 15 /
stukabat 85) from all three spawners, engaged within 20 s 100 %, inside geometry 0 of 5049, removed stuck 0, killed by bots 95 %
of those not swept away (bar 96 %), flier share of creature damage 20 %, AMXX errors 0.
Not measured by sims: how smooth the flight looks in a player's game (NEEDS-A-PERSON).

## 7c. Half-Life model versions (HL25)

The server picks a sequence by its number in **its own** copy of the model, and each player's game draws that number from
**its** copy. The Half-Life 25th anniversary update changed `zombie.mdl` (44 → 49 sequences; `idle2` inserted at 1),
but HLDS from SteamCMD still had the old file. So the server's walk (10) was the game's `attack2` (gliding with arm
swings), and its `attack1` (8) the game's `falling` (the "superman" lunge). `barney.mdl` and `gman.mdl` changed too,
with the same sequence order.
- The app copies the game's current `valve/models/<creature>.mdl` into each server at start when it differs
  (`app/src-tauri/src/hlmodels.rs`; local and over SSH). Both copies are Valve's, on the player's own machines.
- The fork warns loudly at precache when a known model's size or sequence count isn't Steam's current one
  (`s_knownModels` in creature.cpp: size, CRC32 and sequence count for zombie, bullsquid, houndeye, agrunt, garg,
  headcrab, sentry, barney and gman).
- Checked on a sim server with the current file: zombie walk → 11 `walk`, idle → 0/1 `idle1`/`idle2`, attack → 9
  `attack1`; spitter attack → 10 `range`. These are the same names the game's file has at those numbers. With the old
  layout the warning prints.
- `mp_consistency`/`force_unmodified` aren't used: they would kick players whose copy differs, and the copy at start
  makes it unnecessary.

## 8. Model sequence tables (for `anim_*` keys)

The sequences the built-in types' models have: index, name, activity (weight when it's above 1), fps, frames, whether it
loops, and ground speed (units/s at framerate 1). `ls_creature` picks by activity, so a row without one is only reachable
by name. `sentry.mdl` has no activities, so the turret names its sequences (`spin`, `fire`, `die`). Dumped with
`~/loner-strike-sim/creatures/mdlseq.py` from `valve/models` and `cstrike/models`.

**zombie.mdl** (current Steam, HL25) (49 sequences; only those with an activity, plus walk/run names)

| # | name | activity | fps | frames | loops | ground speed |
|---|---|---|---|---|---|---|
| 0 | idle1 | IDLE (w 4) | 15 | 31 | yes | 0 |
| 1 | idle2 | IDLE | 15 | 45 | yes | 0 |
| 2 | turnleft | TURN_LEFT | 20 | 16 | no | 0 |
| 3 | turnright | TURN_RIGHT | 20 | 16 | no | 0 |
| 4 | flinchsmall | SMALL_FLINCH (w 5) | 22 | 7 | no | 0 |
| 5 | flinch | SMALL_FLINCH | 22 | 21 | no | 0 |
| 6 | bigflinch | BIG_FLINCH | 20 | 31 | no | 0 |
| 8 | falling | FALL | 26 | 21 | yes | 0 |
| 9 | attack1 | MELEE_ATTACK1 (w 5) | 15 | 36 | no | 0 |
| 10 | attack2 | MELEE_ATTACK1 | 15 | 21 | no | 0 |
| 11 | walk | WALK | 22 | 60 | yes | 59 |
| 12 | laflinch | FLINCH_LEFTARM | 15 | 16 | no | 0 |
| 13 | raflinch | FLINCH_RIGHTARM | 15 | 16 | no | 0 |
| 14 | llflinch | FLINCH_LEFTLEG | 15 | 16 | no | 0 |
| 15 | rlflinch | FLINCH_RIGHTLEG | 15 | 16 | no | 0 |
| 16 | dieheadshot | DIE_HEADSHOT | 20 | 27 | no | 0 |
| 17 | dieheadshot2 | DIE_GUTSHOT | 22 | 29 | no | 0 |
| 18 | diesimple | DIESIMPLE | 20 | 21 | no | 0 |
| 19 | diebackward | DIEBACKWARD | 18 | 31 | no | 0 |
| 20 | dieforward | DIEFORWARD | 18 | 31 | no | 0 |

**bullsquid.mdl** (24 sequences; only those with an activity, plus walk/run names)

| # | name | activity | fps | frames | loops | ground speed |
|---|---|---|---|---|---|---|
| 0 | walk | WALK | 30 | 150 | yes | 51 |
| 1 | run | RUN | 30 | 37 | yes | 299 |
| 2 | suprisedhop | HOP | 42 | 41 | no | 0 |
| 3 | flinchs | SMALL_FLINCH | 30 | 8 | no | 0 |
| 4 | flinchb | BIG_FLINCH | 30 | 17 | no | 0 |
| 5 | turnleft | TURN_LEFT | 30 | 21 | no | 0 |
| 6 | turnright | TURN_RIGHT | 30 | 21 | no | 0 |
| 7 | idle | IDLE | 30 | 151 | yes | 0 |
| 8 | whip | MELEE_ATTACK1 | 30 | 55 | no | 0 |
| 9 | bite | MELEE_ATTACK2 | 30 | 29 | no | 0 |
| 10 | range | RANGE_ATTACK1 | 30 | 42 | no | 0 |
| 11 | look | INSPECT_WALL | 20 | 116 | no | 0 |
| 12 | seecrab | EXCITED | 30 | 101 | no | 0 |
| 13 | eat | EAT | 30 | 101 | yes | 0 |
| 14 | inspectdown | INSPECT_FLOOR | 30 | 201 | no | 0 |
| 15 | sniff | SNIFF | 15 | 57 | no | 0 |
| 16 | die | DIEFORWARD | 15 | 11 | no | 0 |
| 17 | die1 | DIESIMPLE | 20 | 76 | no | 0 |

**houndeye.mdl** (31 sequences; only those with an activity, plus walk/run names)

| # | name | activity | fps | frames | loops | ground speed |
|---|---|---|---|---|---|---|
| 0 | idle1 | IDLE | 30 | 46 | no | 0 |
| 1 | idle2 | IDLE (w 20) | 30 | 101 | yes | 0 |
| 2 | idle3 | IDLE | 30 | 61 | no | 0 |
| 3 | run | RUN (w 4) | 30 | 19 | yes | 410 |
| 4 | run | RUN (w 2) | 30 | 19 | yes | 410 |
| 5 | run | RUN | 30 | 19 | yes | 410 |
| 6 | die | DIESIMPLE | 20 | 11 | no | 0 |
| 7 | die1 | DIEFORWARD | 20 | 19 | no | 0 |
| 8 | die2 | DIEBACKWARD (w 2) | 20 | 17 | no | 0 |
| 9 | die3 | DIEBACKWARD | 20 | 17 | no | 0 |
| 10 | attack | RANGE_ATTACK1 | 25 | 60 | no | 0 |
| 11 | flinch_small | SMALL_FLINCH | 30 | 19 | no | 0 |
| 12 | flinch_small2 | SMALL_FLINCH | 30 | 10 | no | 0 |
| 13 | die_crumple | DIESIMPLE | 30 | 31 | no | 0 |
| 15 | walk2 | WALK | 30 | 36 | yes | 33 |
| 16 | leaderlook | GUARD | 30 | 121 | no | 0 |
| 17 | sleep | CROUCHIDLE | 30 | 41 | yes | 0 |
| 18 | gotosleep | CROUCH | 30 | 301 | no | 0 |
| 19 | sleeptostand | STAND | 30 | 24 | no | 0 |
| 20 | madidle | IDLE_ANGRY (w 2) | 30 | 31 | yes | 0 |
| 21 | madidle2 | IDLE_ANGRY (w 3) | 37 | 46 | yes | 0 |
| 22 | madidle3 | IDLE_ANGRY | 30 | 31 | yes | 0 |
| 23 | inspect | INSPECT_WALL | 10 | 61 | no | 0 |
| 24 | eat | EAT | 30 | 248 | no | 0 |
| 25 | 180l | TURN_LEFT | 30 | 21 | yes | 0 |
| 26 | 180r | TURN_RIGHT | 30 | 21 | yes | 0 |
| 27 | jumpback | LEAP | 30 | 29 | no | 0 |
| 28 | wakefast | HOP | 30 | 24 | no | 0 |

**sentry.mdl** (6 sequences; only those with an activity, plus walk/run names)

| # | name | activity | fps | frames | loops | ground speed |
|---|---|---|---|---|---|---|
| 0 | idle_off | 0 | 1 | 1 | no | 0 |
| 1 | fire | 0 | 20 | 17 | yes | 0 |
| 2 | spin | 0 | 20 | 17 | yes | 0 |
| 3 | deploy | 0 | 20 | 8 | no | 0 |
| 4 | retire | 0 | 10 | 8 | no | 0 |
| 5 | die | 0 | 15 | 21 | no | 0 |

**The fliers' models** (checked 2026-12-11 from Steam's current valve/models: controller.mdl 187652 bytes, CRC
ff9d759c; stukabat.mdl 205936 bytes, CRC 19ffad97, also what HLDS has). Half-Life cut the stukabat monster but shipped
its model, and its sequences do cover a flier: a hang from the ceiling (`Land_ceiling`, then the IDLE fidgets
`Subtle_fidget`/`Preen_fidget`/`Swing_fidget`, which are hanging poses), `Flying_cycler`, `Hover`, `Attack_claw` and
`Dive_cycler`, `fall_cycler` (the drop) and `Death_fall_simple`/`Death_fall_violent`. Its events 8/9 (wing beats) are
server-side events Half-Life never handled; we play the wings ourselves (`snd_fly`). The controller's directional
sequences (`forward` ... `down`) have no activity, so the flier code looks them up by name. Both models' hitboxes are all
group 0: no head hits from the engine (see `head_damage`). The stukabat has no sounds in Half-Life; the type uses a bird's
(`boid/`) and a bite.
**controller.mdl** (19 sequences, all of them)

| # | name | activity | fps | frames | loops |
|---|---|---|---|---|---|
| 0 | attack1 | RANGE_ATTACK1 | 15 | 51 | yes |
| 1 | attack2 | RANGE_ATTACK1 | 15 | 51 | yes |
| 2 | throw | MELEE_ATTACK1 | 20 | 46 | no |
| 3 | idle2 | MELEE_ATTACK1 | 15 | 51 | yes |
| 4 | block | MELEE_ATTACK1 | 15 | 26 | no |
| 5 | shoot | RANGE_ATTACK2 | 30 | 71 | no |
| 6 | flinch1 | SMALL_FLINCH | 20 | 9 | no |
| 7 | flinch2 | BIG_FLINCH | 20 | 41 | no |
| 8 | fall | - | 15 | 21 | yes |
| 9 | forward | - | 15 | 19 | yes |
| 10 | backward | - | 15 | 26 | yes |
| 11 | up | - | 15 | 24 | yes |
| 12 | down | - | 15 | 28 | yes |
| 13 | right | - | 15 | 21 | yes |
| 14 | left | - | 15 | 21 | yes |
| 15 | float | IDLE | 15 | 31 | yes |
| 16 | walk | WALK | 15 | 31 | yes |
| 17 | run | RUN | 15 | 31 | yes |
| 18 | die1 | DIESIMPLE | 20 | 51 | no |

**stukabat.mdl** (24 sequences, all of them)

| # | name | activity | fps | frames | loops |
|---|---|---|---|---|---|
| 0 | Land_ceiling | STAND | 12 | 41 | no |
| 1 | Land_ground | LAND | 30 | 56 | no |
| 2 | Attack_bomb | RANGE_ATTACK1 | 20 | 26 | no |
| 3 | Attack_claw | RANGE_ATTACK2 | 12 | 14 | no |
| 4 | Dive_cycler | RANGE_ATTACK2 | 15 | 7 | no |
| 5 | Death_fall_simple | DIESIMPLE | 12 | 41 | no |
| 6 | Death_fall_violent | DIEVIOLENT | 12 | 51 | no |
| 7 | fall_cycler | FALL | 15 | 21 | no |
| 8 | Flinch_big | BIG_FLINCH | 12 | 16 | no |
| 9 | Flinch_small | SMALL_FLINCH | 12 | 9 | no |
| 10 | Flying_cycler | FLY | 35 | 26 | yes |
| 11 | Flying_turn_left | FLY_LEFT | 12 | 11 | no |
| 12 | Flying_turn_right | FLY_RIGHT | 12 | 11 | no |
| 13 | Hover | HOVER | 30 | 8 | yes |
| 14 | Die_on_ground | DIESIMPLE | 24 | 41 | no |
| 15 | Flinch_on_ground | - | 12 | 9 | no |
| 16 | Eat_on_ground | EAT | 12 | 61 | yes |
| 17 | Disply_fidget_on_ground | CROUCHIDLE | 12 | 46 | yes |
| 18 | Subtle_fidget_on_ground | CROUCHIDLE (w 5) | 12 | 21 | no |
| 19 | Ground_walk | WALK | 14 | 17 | yes |
| 20 | Subtle_fidget | IDLE (w 5) | 12 | 21 | yes |
| 21 | Preen_fidget | IDLE | 12 | 31 | no |
| 22 | Swing_fidget | IDLE (w 2) | 12 | 16 | no |
| 23 | Take_off_from_land | LEAP | 12 | 31 | no |

**hostage.mdl** (129 sequences; only those with an activity, plus walk/run names)

| # | name | activity | fps | frames | loops | ground speed |
|---|---|---|---|---|---|---|
| 0 | walk | WALK | 20 | 17 | yes | 59 |
| 1 | walk_scared | 63 | 20 | 17 | yes | 42 |
| 2 | run | RUN | 25 | 19 | yes | 275 |
| 3 | run1 | 64 | 30 | 18 | yes | 316 |
| 4 | run2 | 64 | 30 | 18 | yes | 316 |
| 5 | 180_Left | TURN_LEFT | 30 | 13 | yes | 0 |
| 6 | 180_Right | TURN_RIGHT | 15 | 13 | yes | 0 |
| 7 | flinch | BIG_FLINCH | 30 | 31 | no | 0 |
| 8 | flinch1 | SMALL_FLINCH | 20 | 9 | no | 0 |
| 9 | laflinch | FLINCH_LEFTARM | 15 | 9 | no | 0 |
| 10 | raflinch | FLINCH_RIGHTARM | 15 | 9 | no | 0 |
| 11 | llflinch | FLINCH_LEFTLEG | 15 | 16 | no | 0 |
| 12 | rlflinch | FLINCH_RIGHTLEG | 15 | 16 | no | 0 |
| 13 | idle1 | IDLE (w 50) | 18 | 31 | yes | 0 |
| 14 | idle3 | IDLE | 15 | 21 | no | 0 |
| 15 | idle4 | IDLE (w 2) | 15 | 21 | no | 0 |
| 16 | idle5 | IDLE | 15 | 21 | no | 0 |
| 17 | idle6 | IDLE | 15 | 21 | no | 0 |
| 18 | idle7 | IDLE (w 10) | 10 | 31 | no | 0 |
| 19 | crouchstand | STAND | 18 | 22 | no | 0 |
| 20 | crouch_idle | CROUCHIDLE | 18 | 11 | yes | 0 |
| 21 | crouch_idle2 | CROUCHIDLE | 18 | 16 | yes | 0 |
| 22 | crouch_idle3 | CROUCHIDLE | 18 | 16 | yes | 0 |
| 23 | crouch_idle3 | CROUCHIDLE | 18 | 16 | yes | 0 |
| 24 | panic | EXCITED | 18 | 21 | no | 0 |
| 25 | fear1 | 58 | 18 | 56 | no | 0 |
| 26 | fear2 | 58 | 18 | 41 | no | 0 |
| 27 | eye_wipe | 58 | 18 | 51 | no | 0 |
| 28 | pull_needle | 33 | 15 | 36 | no | 0 |
| 29 | return_needle | 34 | 15 | 21 | no | 0 |
| 30 | give_shot | MELEE_ATTACK1 | 15 | 24 | no | 0 |
| 31 | diesimple | DIESIMPLE | 24 | 20 | no | 0 |
| 32 | dieforward | DIE_HEADSHOT | 20 | 31 | no | 0 |
| 33 | dieforward1 | DIEFORWARD | 16 | 25 | no | 0 |
| 34 | diebackward | DIEBACKWARD | 15 | 16 | no | 0 |
| 35 | headshot | DIE_HEADSHOT (w 20) | 15 | 22 | no | 0 |
| 36 | gutshot | DIE_GUTSHOT | 15 | 21 | no | 0 |
| 43 | barnacled1 | 40 | 18 | 9 | no | 0 |
| 44 | barnacled2 | 41 | 28 | 41 | yes | 0 |
| 45 | barnacled3 | 42 | 18 | 36 | no | 0 |
| 46 | barnacled4 | 43 | 15 | 36 | yes | 0 |
