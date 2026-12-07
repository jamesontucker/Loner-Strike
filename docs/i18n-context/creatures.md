# creatures: Creature Studio

Tools, Studios, Creature Studio: makes the creatures game modes throw at players (zombies,
aliens, turrets, bosses, wildlife): their model, health, speed, attack, senses, aggression,
sounds, tiers and enrage; and the waves (which types come in which wave). Saves to the game
and can send types to servers or share them in Community. Used by mode makers and hosts.

## Terms
- **creature**: an NPC monster from the Half-Life bestiary (headcrab, garg, gonarch, vortigaunt,
  hound, snark...) run by Loner-Strike's bot brain. Keep the Half-Life creature names as your
  Half-Life community knows them.
- **type** (creature type): a saved creature definition; modes spawn it by its id (small letters,
  digits, _). **built in**: the game's own types. **template**: a type to start from.
- **remix**: make your own editable copy of a read-only type (from Community).
- **wave**: one round of enemies in a wave mode (Last Stand); **mix** / **wave mix**: which types a
  wave brings, picked by **weight**. **lineup**: a mode's own list of waves.
- **boss**: a big enemy every so many waves. **pack round**: a wave of one type (hounds, snarks).
- **tier**: a tougher version (tier 2 yellow glow, tier 3 red-orange glow).
- **enraged / enrage**: below some health it gets faster and harder.
- **aggression**: whom it attacks. **hunt / guard / patrol / wander / stand still / keep away / flee**:
  behaviors (short select options).
- **home / home range**: where it was placed and how far it roams. **flee point**: where it runs to.
- **stand-in**: the model shown when the real one is missing (a tinted hostage).
- **sequence / animation / activity**: model animations; `{{seqName}}` is a model's own name for it.
- **spawner / wave spawner**: map entity that creatures come out of.
- **Last Stand**: a Loner-Strike game mode name; keep it as the mode is named in game.
- Keep untranslated: waves.ini, ls_creature_frags, `path_corner`, entity names in `{{entity}}`,
  type ids, model paths, `player/gign`-style search examples, mode ids (`my_mode`).

## Placeholders
- `addSound.*`: the add button's dialog name for each sound event (the event names are listed above it).
- `damageMelee` / `damageRanged`: `{{damage}}` a number.
- `animation`: `{{a}}` is `walk`/`run`/`attack`... `notInThisModel`: `{{animation}}` an animation name.
- `playing`: `{{seqName}}` an animation name; `{{how}}` is `spedModelNoRun`, `picked` or
  `playerModelName` (each starts with ", " or " (") or empty.
- `nameNewTypeSmall`: `{{from}}` a type name; ends with `{{suggested}}`, a suggested id.
- `fromCommunityReadOnly_*`: `{{base}}` is `starts` (" It starts from X.") or empty. Keep `<strong>`.
- `tier`: "Tier {{tier}}" (1 to 3), shown with `enraged` / `enragedOff` as the fourth option.
- `leadsWave_ordinal_*`: `{{boss}}` a type name, `{{count}}` the wave interval as an ordinal ("every 3rd wave").
  Ordinal forms follow your language's ordinal rules (`_ordinal_one`, `_two`, `_few`, `_other` in English);
  if your language has no ordinal suffixes, write `_ordinal_other` only ("every 3 waves" style works too).
- `putBackGameChanges`, `removeModesMapsSpawn`: `{{type}}` a type's shown name; `{{name}}` its id.
- `{{rowLabel}}`: a wave line's label ("Waves 3 to 5"). `{{modeName}}`/`{{modeName2}}`: a mode name.
- `wave`, `waveAfter`, `wavesAlt`: wave numbers. `overlapsLineWave`: `{{from}}` a wave number.
- `theseModesOnOnlyLoad_*`: `{{name}}` a server, `{{join}}`/`{{join2}}` type lists.
- `gameRunning`: `{{part}}` is `creaturesAbout_*` (starts with " with ...") or empty.
- `savingNowMeansItS`: `{{note}}` another sentence. `copy`/`copyAlt`: "{{shownBase}} (copy N)", a duplicate's name.
- `belowHealthDeepRoar`, `belowHealthComesBack`: `{{round}}` a percentage.
- `gameDoesntStands`, `drawn`, `starts`, `tintedGame`, `tintedStandModelPlays`, `noRunAnimationRuns`:
  sentences that start with a space and follow another; keep the space.

## Keys
- Template one-liners ("Zombie: average, slow, wanders", "Runner: fast, fragile, hunts" ...):
  "<name>: description"; the name is the template type.
- Categories (`infected`, `alien`, `wildlife`, `machine`, `special`): kinds of creature.
- `everyone`, `terrorists`, `friendly`, `playersSide`: whose side it is on.
- Events (`noticesSomeone`, `startsAttack`, `attackLands`, `attackMisses`, `whenHurt`, `whenDies`,
  `nowWhileNothing`, `spotsEnemy`): when a sound plays.
- `walk`, `run`, `attack`, `flinch`, `die`, `idle`: animation names (short options).
- `nearest`, `weakest`, `lastAttacker`, `random`: whom it goes for (option labels; `goes` "Goes for" is the label).
- `sees` ("Sees up to"), `hearing`, `deaf`, `seesAllRound`, `viewCone`, `n1HearsBotHears`: senses.
- `healthAlt` ("Health ×"), `timesDamage`, `timesSpeeds`, `healthScale`, `enemyCountScale`: multipliers.
- `money`, `score`, `whoeverKillsLastStand`: rewards for the killer.
- `bodyStays`, `comesBack`, `neverMapPlacedOnes`: what happens after it dies.
- `applyGame` / `saveApplyGame`: write to the game (button). `sendServers`, `sendMyCreatures`: send to servers.
- `waveAlt` ("From wave"), `waveNote` ("To wave"): labels of the wave range fields.
- `date` ("Up to date"), `changed` ("Changed here"), `not` ("Not there"), `serversOwn`: per-server status badges.
- `npcHint`: `<editor>` and `<studio>` are links that open the map editor and the Game Mode Studio.
- `editingCreaturesServer` / `editingCreaturesHost`: `{{game}}` a game name. `playsAsType`: `{{type}}` a type name.
- `leadsWaveUnset`: the boss line before "every N waves" is set.
- `add` ("+ Add"): keep the plus.
- `default` ("Default:"): label before the default value.
