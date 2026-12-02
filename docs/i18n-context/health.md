# health: Map simulator

Tools, Map tools, Map simulator: bots play a match on a map on a hidden server for a few
minutes; the report shows where they fight, die, fall, get stuck or never go, round wins per
side, and a recording to watch in Replay. Used by map makers and mode makers testing a map.

## Terms
- **simulation / simulate**: the automated bot match. **run**: one simulation.
- **hidden server**: a background game server with no window, made from the player's game or
  copied from one of their servers (to use its plugins and modes).
- **bot-minute**: one bot alive and in play for one minute (a rate unit).
- **freeze time**: the start of a CS round when players can't move (buy time).
- **map knowledge**: what bots learned about a map's cover and angles (a saved file).
- **nav / nav area**: the bots' navigation mesh and its walkable patches.
- **spawn**, **round**, **side** (Terrorists / CTs), **T / CT**: CS terms; keep T and CT as your community writes them.
- **deaths to the map / the map killed**: falls, hurt triggers, crushers, explosions (not enemies).
- **layer**: one of the heat-map layers drawn over the map picture.
- Keep untranslated: map names, mode names (`{{modeName}}` comes from the mode), server names (`{{server}}`).

## Placeholders
- `{{mode}}` in `botsMin`, `botsRecorded`, `comparedWithOtherMapsSimulated`: the game mode name.
- `botsForMinYouCan`: `{{phase}}` the current step (`startingServer`, `botsPlaying`...), `{{server}}`
  is `hiddenTemporaryServerMade` or `hiddenCopy` ("on a hidden copy of …"), so it continues
  "… for N min, on a hidden …".
- `botsRecorded`: `{{plugins}}` is `pluginsModesGame` or `pluginsModes2` (start with " · ") or empty.
- `about`: `{{plusSetup}}` is `plusFewMinutesSet` (", plus a few minutes …") or empty; `{{server}}`
  is `usesHiddenCopyServer` or empty.
- `{{when}}`: a relative or formatted date. `{{duration}}`: an already formatted duration.
- `min`: `{{min}}` a number. `minS`: `{{floor}}` minutes, `{{sec}}` seconds.
- `whoWonEachRoundWasn`: `{{reason}}` is `noRoundFinished` (": no round finished") or empty;
  `{{older}}` is `reportsBeforeVersionModes` or empty.
- `of`, `of2`, `of3`: "X of Y" pairs of numbers. `tCt`, `tCt2`, `ct`: numbers per side.
- `{{placeOr}}`: a place name (callout) or a position. `noBotCame`: `{{round}} {{round2}}` are coordinates.
- `terrorists`: `{{round}}` is a percentage number.
- `ctWin_one` / `ctWin_other`: not a real plural: the code passes count 1 for a T win and 2 for
  a CT win, so `_one` is ", T win" and `_other` ", CT win". If your language's plural rules
  give 2 another form (`_two`, `_few`: Polish, Ukrainian, Arabic...), add it with the CT text
  too. Languages with no `_one` form (Chinese, Japanese, Korean...) can't tell them apart:
  flag this key in your PR.
- `round`: `{{value}}` round number, `{{part}}` is `ctWin_*` or empty.
- `stuckAll_*`, `hurtAreasCrushersExplosions_*`, `falls2_*`: per-spot counts in the spot lists.
- `middle`: describes the median round length.
- `spotHover`: tooltip on the heat map: `{{x}} {{y}}` a square's position, then `{{time}}`
  (`botMinutes`/`botSeconds`), `{{deaths}}` (`deathCount_*`), `{{kills}}` (`killsMadeHere_*`).
- `spotAt`: "the spot at {{at}}" when a spot has no place name (fills `{{placeOr}}`).

## Keys
- `numbers`, `map2`, `problemsFights`, `roundsSides`, `fightsHappen`, `botsWent`, `died`,
  `killsCame`, `nobodyWent`, `botsFell`, `botsGotStuck`, `mapKilledBots`: report section headings.
- `falls`, `fights`, `stuck`: layer names (short). `deathsMap`, `killsSide`, `roundsWon`,
  `roundLength`, `mapKnowledge`, `standingStill`, `neverLeftSpawn`, `killsBotMinute`: stat labels (short).
- `fine` ("It's fine"), `looksFine`, `worthLook`, `didntFit`, `notLoaded`: verdict badges.
- `didntFit`: the saved map knowledge belongs to another version of the map.
- `botTime` ("of bot time"), `timesRound`, `enemiesKilled`, `noEnemySight`: unit fragments after a number.
- `engine` ("Engine:"): label before the server engine name.
- `serverCopy` ("Server to copy"): picker label. `serversConsole`: heading over console errors.
- `stop`/`stopping`: stop the simulation.
