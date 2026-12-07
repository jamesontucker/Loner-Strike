# navfix: Nav fixer

Tools, Test & fix, Nav fixer: edits the bots' navigation mesh by hand: draw walkable areas the
bots' own learning missed (beams, ledges), link areas, mark one-way drops, split and move areas,
flag crouch/jump spots, place map hints, and check that bots can reach everything. Used by map
makers and server hosts with custom maps.

## Terms
- **nav (mesh)**: the bots' map of where they can walk (`.nav` file). **area**: one walkable
  rectangle of it. **link**: a connection from one area to another (bots walk along links).
- **both ways / one way / drop**: a link bots can walk back over, or only drop down.
- **reach check**: finds areas bots can't reach from any spawn or can't get back from.
- **island / cut off**: areas nothing leads to.
- **hiding spot**: a spot in an area where bots like to hide.
- **attributes**: crouch, jump, precise (don't cut corners), no jump.
- **bot knowledge** (map knowledge): sightlines, cover, angles, wallbangs bots work out from the nav;
  made for one exact nav, so it must be rebuilt after edits.
- **map hints**: marks on top of the nav (camp spot, sniper spot...), see toolsCommon.md.
- **snap**: corners line up with the grid and neighboring edges (Alt turns it off).
- **place / place name**: callout name of the area (see callouts.md).
- **orbit / fly / top-down**: camera modes.
- Keep untranslated: place names (BombsiteA, Long, Catwalk), `.bak`, keys (F, T, O, S, Esc, Alt, Shift,
  Del, WASD, Q/E), unit numbers.

## Placeholders
- `dragOnTheFloorCorners`, `dragFloorDragPans`: `{{button}}` is `middle` or `right` (which mouse button).
- `hidingSpot_*`: fragment starting with " · ".
- `linkingAlt`: `{{linkFrom}}` an area number, `{{oneWay}}` is `oneWay` (" (one way)") or empty.
- `text` (draw tooltip): `{{round}} × {{round2}}` size in units, `{{snapped}}` is `linedAreaNext` or empty.
- `text2` (link tooltip): `{{linkFrom}}` and `{{area}}` area numbers, `{{arrow}}` is → or ↔,
  `{{direction}}` is `oneWayDropAlt` or `bothWaysAlt`.
- `unitsFloorAt`: size, floor height, then `{{place}}` " · place name" or empty, `{{reach}}` a reach
  note (`botsCantGet`, `botsCantGetBack`, `botsGetFallingNo`) or empty, `{{hiding}}` is `hidingSpot_*`
  or empty. All start with " · ".
- `undoModZ` / `redoShiftModZ`: `{{undo}}`/`{{redo}}` describe the last change (from the code,
  English for now). Mod = Cmd/Ctrl.
- `hiddenServerComputerLoads`, `takes`: `{{about}}` an estimated duration.
- `flyHint.*`: the status-bar hint for each tool while flying (3D view); the same as the normal hint plus the fly controls.
- `fromADropIntoThis`: keep `<span>`.

## Keys
- Tool modes (`select`, `drawArea`, `link`, `ladders`, `hints`): toolbar buttons; keep short.
  `drawAreaAlt` ("Draw an area") is the longer tooltip; `linkAreas` likewise.
- Area actions (`deleteArea`, `split`, `move` "Move it", `unlink`, `snapFloor`, `name` "Name them",
  `look` "Look at"): buttons in the side panel, verbs.
- `crouch`, `jump`, `precise`, `noJump`: area attributes (toggle labels), each with a description.
- `botsMove` ("How bots move here"), `positionSize`, `links`, `problems`, `botKnowledge`,
  `mapHints`, `view`, `colors`, `linkColors`, `linkDirection`, `clicks` ("What clicks do"): headings.
- Short status phrases (`cantGet`, `cantGetBack`, `botsGetBack`, `botsWalkBothWays`, `falling`,
  `noRoomStand`): legend entries of the reach colors.
- `oneWayOut` ("one way out →"): arrow belongs to the text; `fromADropIntoThis` "↓ from N".
- `bothWays`, `bothWaysAlt`, `bothWaysNote`; `oneWay`, `oneWayAlt`, `oneWayNote`, `oneWayDrop`, `oneWayDropAlt`:
  the same idea capitalized, as a fragment (" · ", ", ") or in parentheses; keep each one's punctuation.
- `catwalk`: an example place name in the name field's placeholder; translate or keep as an example.
- `nameAreasBotsSay`: prompt; keep the examples (they are place IDs).
- `n3dCamera`, `orbit`, `fly`, `topDown3dSide`, `straightDownNorthT`, `turnRoundMapO`: camera options
  with their key in parentheses.
- `doneEsc`: keep `<kbd>Esc</kbd>`.
- `rebuildBotKnowledge`, `dateMadeNav`, `madeOldNavRebuild`, `madeNavBeforeChanges`: bot knowledge status.
- `startOver`: throw away unsaved changes and read the file again.
