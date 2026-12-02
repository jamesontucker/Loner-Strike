# panels: Map viewer and Replay side panels

The side panels of the 3D map viewer and Replay: Layers (what's drawn: entities, triggers, the
bots' nav, what bots learned, heat map), the Inspector (what the clicked thing is: an entity,
a nav area, a player), the entity finder, and the Replay player list (kills, falls, why a bot
did something). Used by map makers and curious players.

## Terms
- **entity**: an object in the map (spawn point, door, trigger, light...). The entity **class name**
  (func_door, info_player_start, `{{classname}}`) and targetname values stay untranslated.
- The many group names (`doorsBreakables`, `triggersZones`, `hurtZones`, `pushZones`, `eventTimers`,
  `relays`, `targetChangers`, `scoreGivers`, `mapEnders`...) are plain-language names for groups
  of entity classes: name the thing for a map maker who doesn't know the class names.
- **trigger / zone**: an invisible box that does something when a player enters.
- **targetname / target / Set off by / Leads to**: how entities fire each other ("Named", "Set off by",
  "Leads to" = this entity's target).
- **nav / nav area / island**: the bots' walkable mesh, its patches, and areas nothing leads to.
- **one-way link**: a drop bots can't climb back up.
- **cover / wallbangs / corners / angles**: bot map knowledge layers: how sheltered an area is,
  walls bots can shoot through, corners they peek around, angles they watch.
- **heat map**: colored squares (128 units) showing where players spent time, died or got stuck.
- **hiding spot**: nav spot where bots hide. **orbit**: camera mode circling a player.
- **trace**: the bot's recorded reasons ("thoughts"). T / CT: the two teams.
- Keep untranslated: entity class names, `targetname` values, units numbers, coordinates.

## Placeholders
- `killed`: `{{killer}}` and `{{victim}}` are player names. `diedMap`, `fellUnits`: `{{victim}}` a name.
- `more`: `{{count}}` a number. `go`: `{{classname}}` an entity class (untranslated).
- `noTraceForThisMoment`: `{{mismatch}}` is `traceDoesntMatchRecording` (starts with " (") or empty.
- `placeNames` / `placeNamesNone`: a layer option, the second when the nav has no names.
- `copied.*`: toast after copying a position; `{{xyz}}` is "x y z" numbers.
- `stillLearningStage`: `{{stageName}}` a short status word from the game (English).
- `cutOffRest_*`, `oneWayLinks_*`, `laddersAlt_*` (`{{count}}` a number): fragments starting with ", " appended to a nav summary.
- `range`: "{{from}} to {{to}}" (numbers). `andMore`: list ending. `unitsValue`: a distance.
- `sAgo`, `sAgoAlt`: seconds. `hp`, `dead`, `dropped`, `attacking`: fragments after a player name.

## Keys
- Short labels: everything in the Layers list (`entities`, `botsNav`, `heatMap`, `textures`,
  `lighting`, `cover`, `wallbangs`, `corners`, `anglesWatch`, `see`...) is a checkbox or select
  option in a narrow side panel: keep them short.
- `color` ("Color by"): label before a select. `show`, `group`, `size`, `speed`, `time`: labels.
- `doing`, `looking`, `thinking`, `why`: headings in a bot's "why" panel (what it's doing, looking
  at, thinking). `enemy`: what it targets.
- `look` ("Look at"): button, verb. `follow` / `following`: camera follows the player (button / state).
- `play`, `pause`, `replay`: playback buttons.
- `locksAll` ("Locks (all of)"): entities that must all fire before this one (multisource).
- `oneWay` ("One-way in from"): a nav area reached only from these. `oneWayTheresNo`: explanation.
- `part` ("Part of"): the entity belongs to this group/brush entity.
- `world`: "the world" = the map itself (killer when a player dies to the map).
- `noClass` ("(no class)"), `noTeam`: placeholders when a value is missing.
- `now` ("Just now"): relative time.
- `notSolid`, `surface`, `texture`: inspector fields of a clicked surface.
- `startingGear`: entities giving equipment at spawn (game_player_equip). `endMapCameras`:
  intermission cameras. `echoZones`: env_sound. `lookChangers`: env_render (changes how an entity looks).
