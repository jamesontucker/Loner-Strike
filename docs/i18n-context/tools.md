# tools: Tools page and Replay

The Tools page: the list of every tool, grouped (Studios, Test & fix, Map
extras, Watch, Customize, Share), each with a one-line blurb; plus the Replay view (watch a recorded bot match
from the Map simulator) and messages shared by the 3D views. Everyone sees this page.

## Terms
- Tool names (`registry.*.label`) are product names inside the app; translate them once and use
  the same words in every other file (toolsCommon, doctor, community...): Map editor, Game
  Mode Studio, Creature Studio, Plugin Studio, Map doctor, Map simulator, Nav fixer, Callouts,
  Radar maker, Crosshair & config, Bot people, Spray maker, Map viewer, Replay, Demos, Textures &
  models, Community. Keep them short: they are card titles and menu items.
- **brush**: a solid block shape in the map editor (as in Valve's Hammer editor). Keep "Hammer".
- **node / wire**: the Studio's visual graph pieces. **playtest**: try the mode with bots.
- **nav / bot nav**: the bots' navigation mesh. **beam, ledge**: thin walkable spots bots miss.
- **overview**: the top-down map picture for spectators (players say "radar").
- **HLTV**: the game's spectator relay. **demo**: a game recording. Keep "HLTV".
- **recording** (Replay): a `.csv` file per simulated match written by the `gm_simrec` plugin.
- **bot thoughts / trace**: why each bot did what it did, recorded with the match.
- Keep untranslated: AMX Mod X, Hammer, GameBanana, `gm_simrec`, `.csv`, WASD, Esc, map names.

## Placeholders
- `text`: "{{count}} · {{mins}}{{thoughts}}" on a recording: `{{count}}` is "N players" text,
  `{{mins}}` a duration, `{{thoughts}}` is `botThoughts` (" · with bot thoughts") or empty.
- `recordingGetMapOpen`: `{{map}}` the map name or `mapGameDoesnt` ("a map your game doesn't have").
- `minS`: `{{floor}}` minutes, `{{sec}}` seconds. `min`: `{{round}}` minutes.
- `facing`: `{{xyz}}` is "x y z", `{{degrees}}` an angle.
- `showMoreLeft`: `{{left}}` a number. `noMapsMatch`: `{{query}}` the search text.
- `fileIsntGame`: `{{wads}}` a WAD file name; `filesArentGame`: `{{join}}` a list.

## Keys
- `groups.*.label`: section headings; `groups.*.blurb`: one line under each.
- `registry.*.blurb`: one line on each tool card; keep it to one line on a narrow card.
- `beta`: badge on tools still in beta.
- `computer` ("On the computer only"): badge; tools that only work on the computer running the app
  (not from the phone panel). `toolsWorkComputerRunning` explains it.
- `show` ("and they show up here") and `put` (", or put them in"): pieces of one sentence around a
  button and a folder link in the empty Replay list (`recordingCsvFilePer` precedes them). Keep
  them working as one sentence.
- `wasdMoveShiftFaster`, `dragTurnRightDrag`, `dragMoveScrollZoom`, `clickViewLookAround`:
  control hints in the 3D view's corner (short, " · " separated).
- `cameraOrbit`, `cameraFly`, `cameraTop`: camera mode buttons (short). `atPoint`: "at x y z" fragment.
- `camera` / `cameraGameUnitsX`: label and tooltip of the camera position readout.
- `texturesMissingList_*`: `{{list}}` texture names, `{{more}}` is "…" when there are more.
- `n3dViewStopped`, `computersGraphicsStoppedDrawing`, `systemCantShow3d`, `lonerStrikeCouldntStart`: 3D errors.
