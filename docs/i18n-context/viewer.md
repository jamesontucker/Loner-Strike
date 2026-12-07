# viewer: Map viewer (3D) extras

A few labels of the 3D map viewer and the Replay view (Tools, Map extras and Watch). Players and
map makers walk around a map in 3D, see what the bots see and learned, and watch bot replays.
Most of the viewer's labels are in panels.md and tools.md; this file has the leftovers.

## Terms
- **area**: a nav area, one walkable patch of the bots' nav mesh.
- **units**: Half-Life game units (1 unit is about 1 inch). Keep the number, translate "units".
- **hp**: health points, as the game's HUD shows them. Many languages keep "HP".
- Keep untranslated: Loner-Strike, Counter-Strike, map names in `{{map}}`.

## Keys
- `anglesWatched`: heading over a list of the angles a bot watches from a spot (bot map knowledge).
- `areas_*` (value of `sees`, "Sees"): `{{count}}` is how many nav areas are visible from the picked area. `corners`: label of a number.
- `hp`: `{{name}}` is a player or bot name, `{{hp}}` a number. Tooltip-sized.
- `look`: a heading/tab "Look" (how the map is drawn), not the verb "look at".
- `likeGameLightColors`: description of the "Game" look option (draw it as the game does).
- `openAround`: a label in the picked area's facts: how open the space around it is (`unitsAverage` is its value), not a verb.
- `preparedNewerLonerStrike`: the saved view data came from a newer app version.
- `unitsAverage`: `{{round}}` is a number of game units.
