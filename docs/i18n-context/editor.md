# editor: Map editor

The Map editor (Tools > Create > Map editor) builds Counter-Strike 1.6 / Condition Zero maps
from brushes, like Valve's Hammer, J.A.C.K. or TrenchBroom, in one 3D view plus optional flat
views. It compiles with SDHLT, teaches bots the map, playtests with bots and publishes to
Community. Users are map makers: some know Hammer well, many are new to mapping. Write for a
mapper in your language: use the words your mapping community uses (many keep English terms
like "brush" or "entity"; follow your glossary).

## Terms

- **brush**: a convex solid block the map is built from (walls, floors). "World brushes" are
  plain solid geometry; a **brush entity** is brushes tied to an entity (a door, a trigger).
- **entity**: anything with a class and keys: a spawn, a light, a door. **Point entity** sits at
  one spot; **brush entity** is made of brushes. **class** / **classname** = the entity type.
- **key / value**: an entity's raw properties (`targetname`, `target`, `angle`). "Key" in
  entityForm, multiEntityKeys, inspectMenus and p5Dialogs means this, not a keyboard key.
  Keyboard keys appear in commandPalette, shortcuts, cheatSheet, navHelp.
- **targetname / target / set off**: entities trigger each other by name. "Set off" = trigger,
  fire. "Sets off" (what it triggers) vs "Set off by" (what triggers it).
- **face**: one side of a brush. **texture**: the picture on a face; **WAD**: a texture file.
- **texture lock**: textures stay put on the surface when you move or turn a brush.
  **scale lock**: stretching a brush stretches its texture.
- **compile**: turning the editor's map into a playable .bsp (stages: CSG, BSP, VIS, RAD). 
  **leak**: a hole to the void the compiler finds; the **leak line** / **pointfile** (.lin, .pts)
  is a red line from an entity to the hole.
- **cordon**: compile only part of the map, inside boxes, sealed off (sky or black seal).
- **prefab**: a saved group of brushes and entities you reuse in any map.
- **component**: a game-mode piece (barricade, shop, creature spawn) placed on a map;
  **mode kit**: the markers and components a game mode needs on its maps.
- **visgroup**: a named group you hide and show in one click. **group**: things a click picks
  together.
- **pick** = select. "What's picked" = the selection. Keep it plain, not technical.
- **frame** (verb): move the camera to show something. **pane**: one view in the layout.
  **dock / float**: where a panel sits.
- **nav / nav area**: the bots' walkable map; **map hints**: waypoint-like spots for bots.
- **Budget**: how close the map is to the engine's limits (planes, clipnodes, precached models
  and sounds out of 512). **precache**: what the server loads when a map starts.
- **Playtest**: compile, put the map in the game and start it with bots. **Publish**: package
  for Community. **Remix**: your editable copy of someone else's map.
- **Content browser / Content drawer**: browser for models, sprites, sounds, textures, prefabs.
  **Mine**: the user's own imported files.
- **CLIP / NULL** (texture names), **func_detail**, **illusionary**: mapping jargon; CLIP and NULL
  are tool texture names and stay as written.

Keep untranslated: entity class names (`func_wall`, `info_player_start`,
`info_player_deathmatch`, `light_environment`, `trigger_*`, `multi_manager`, `ambient_generic`,
`ls_marker`), entity keys (`targetname`, `target`, `angle`, `rendermode`, `scale`, `kind`),
CLIP, NULL, file extensions (.map .rmf .jmf .bsp .wad .mdl .spr .wav .res .lin .pts .lsh .bak),
paths (`addons/amxmodx/configs/components/`, `maps/<name>.lsh`), cvars and plugins
(`gm_components`, `ls_creature_reserve`), program names (SDHLT, Hammer, J.A.C.K., TrenchBroom,
Unreal, Blender, GameBanana, Explorer, Finder), keys (WASD, Esc, Tab, Shift, Alt, Ctrl, F9,
Page Up/Down), axis letters X Y Z, units (u/s, fps, p50, p95, ms).

## Placeholders

- `{{count}}` is a number; plural keys have `_one`/`_other`: add your language's forms.
- `{{axis}}` is X, Y or Z. `{{grid}}`, `{{units}}` are numbers of map units.
- `{{map}}` is a map name (de_dust2); in editorScene/extrude `{{map}}` is a coordinate
  ("x y z"), not a map.
- `{{what}}` usually holds an already translated count phrase ("3 brushes and 2 entities").
- `{{mod}}` is "⌘" on Mac or "Ctrl"/"Ctrl+" elsewhere; keep it touching the key it modifies.
- `{{keys}}` in tour.* is a key hint like " (B)" with a leading space and parentheses (the
  "or" inside it is English for now); put it right after the tool's name.
- `{{classname}}` is an entity class (`func_door`); `{{name}}` a file, prefab, panel or map name.
- `<b>…</b>` is bold: keep the tags around the matching words.
- There are no `{{v1}}`-style placeholders in this namespace.

## Keys

### assetPicker, assetPreview, modelPreview
- `pickAFromTheGames`, `kind`: `{{kind}}` is an English word for now (model, sprite, sound).

### axisTriad, p5Dialogs (coordinates)
- Z up, X east, Y north: keep the axis letters; "east/north" are compass words.

### budgetPanel: engine limits panel
- `precache`: a tab name (noun, "Precache"), tight.
- "Y" in `modelsWhatMode`, `soundsWhatMode`, `modelsWhat`, `soundsWhat`, `gameShare` is a
  name (who measured it). Keep "Y" as is.
- `compileAgainToUpdate` starts with ". " and is appended to the previous sentence.
- `headroom*`: `<b>` around the numbers with their nouns.

### checksPanel: map checks list
- `fix.*`: button labels (verbs, short). `fix.nullFace`, `fix.nullHidden`: "NULL" is the tool
  texture; "NULL the hidden face" = put the NULL texture on it.
- `level.*`: Problem / Warning / Note severity labels. `group.*`: section headings.
- `stretchedTexturesAScaleUnder` + `orOver`: one sentence split around two number fields
  ("Stretched textures: a scale under [0.25] or over [4]").

### commandPalette: command search and key editor
- `keys`, `keySet`: keyboard keys. `print`: a button that prints the key sheet.
- `always`: a command available without a selection.
- `yourOwnChanges`, `pickingHammerStyleAlsoSwitches` start with ", " / ". " and continue the
  line before them.

### compilePanel: Compile & Playtest panel
- `compile`, `playtest`: buttons, very tight. `quality` options `fast` / `normal` / `final`.
- `step.*`: status of each stage (Waiting, Running, Done...), tight.
- `teachBots`: verb ("teach the bots the map"); bots learn paths on a hidden server.
- `lowPriority`, `made`, `inTheGamesMaps`, `theMap`: fragments appended to other text (note the
  leading space or comma).
- `save`: label "Save as" before a map name field.
- `remix`: verb (make your own copy of a Community map).

### componentPanel, kitPanel, libraryPanel: game-mode components and mode kits
- `kitPanel.mapIsAlsoMade` + mode id + `whichIsntInstalledHere`: one sentence split around the
  mode id (keep the opening and closing quote marks in each half).
- `kitPanel.orMore`, `up`, `anyNumber`: how many of a marker a mode needs.
- `libraryPanel.placing`: R turns it, Shift keeps placing: keep the key letters.

### contentBrowser: models, sprites, sounds, textures, prefabs
- `favorite` (noun/heading), `favorites` (tab with ★), `recent` (tab).
- `in`, `from`, `used`, `where`: detail labels (In folder, From source, Used by).
- `make`: button "Make it" (create the new folder).
- `setUpTheGame`: `{{section}}s` adds an English "s" to a section word; build the sentence so it
  reads well, keep `{{section}}`.
- `theGamesOwn`, `valveTheGamesOwn`: files shipped with the game (Valve's).
- `dragOntoTheMap` contains `\n` (a line break in a tooltip): keep it.

### cordonPanel
- `seal`: heading for how the cut-off part is closed: `skyOutdoors` / `blackIndoors`.
- `summary.*`: status line; "seal" there is the same noun.
- "round what's picked" = around the selection.

### dialogs: Paste special, Map properties, Entity report, FGD
- `row`, `stairs`, `ring`, `spiral`: shapes the copies are laid out in.
- `moved`, `turned`: labels "Moved by" / "Turned by (°)" before number fields.
- FGD: entity definition file; keep "FGD".
- `sunNoneYetOne`: "Sun" here is the light_environment entity.

### dock, dockPanels, dockState, layout, panes: panel docking and views
- `dockPanels.*` short tab names (Content, Inspect, Outline...), very tight.
- `dock.letGoToCancel`, `floatHere`, `here`: start with "· " and follow a drop hint.
- `dock.resizeThePanels`: `{{side}}` is English left/right/bottom for now.
- `panes.single` / `quad` / `two`: layout button labels, tight.
- `dockState.hammer`, `defaultUnrealLike`: layout preset names.

### entityForm, multiEntityKeys, inspectParts, inspectMenus, inspectClip: the Inspector
- `entityForm.newKey`, `value`: entity property name/value fields.
- `entityForm.help.*`: help for raw keys; keep the numbers and code values.
- `inspectParts.angleRound.*`: Roll/Pitch/Yaw (rotation names). Use your 3D community's words.
- `inspectParts.typeAPositionOrDrag`: `{{id}}` is X/Y/Z, `{{part}}` Location/Size, `{{step}}`
  a number of units.
- `inspectParts.pickedTheFirstFaces`: `{{facing}}` is a direction phrase like "up".
- `inspectClip.theTransform`: fills `{{what}}` in `copied`/`pasted`.

### faceSheet: texture alignment sheet
- `shift`, `scale`, `turn`, `fit`, `align`, `justify`: short column/button labels.
  "Shift" here means move the texture (offset), not the Shift key.
- `across` / `down`: the texture's horizontal and vertical directions on the face.
- `toTheWorld`, `toTheFace`, `toTheView`: alignment modes (projection).
- Sentence split around bold key names: `inThe3dView` + `rightClick` + `aFaceToPaint` +
  texture + `altRightClick` + `paintItAndCarry` + `altClick` + `picksUpAFacesTexture`.
  Translate the pieces so they read in that order; `aFaceToPaint` ends with an opening quote
  “ that the texture name closes.

### frameTime
- `stats`: `\n` line breaks; fps, p50, p95, ms stay.

### hintsDock, historyPanel, iOPanel (I/O: what triggers what)
- `iOPanel.nothingHasThisName` starts with ”: and follows a quoted name.
- `ioGraph.*`: arrow labels between entities (fires, kills, waits on, points at), lowercase.
- `iOPanel.afterSeconds`: delay on a link.

### leakTools
- `goToLeak`: button. `forget`: drop the loaded leak line.
- `gapNextToMore`: `{{brush}}` is a brush number; `{{others}}` more numbers.

### mapEditor: start screen and status
- `unsavedWork` + name + `kept`/`stillOpen` + ": N brushes, N " + `entitiesTheEditorMay`:
  one sentence in pieces (quotes split across keys). The count words between are English.
- `beta`: a badge, keep short.
- `zUp`: small axis label.
- `stats`, `statsAutosaved`: status bar, `{{time}}` is a clock time.

### marquee: box selection
- `box`, `auto`, `fullyInside`: option labels. `inside*`, `touching*`: live hint; `{{what}}`
  is a count phrase.

### menuBar, commands: the menu bar and every command
- `commands.*` are menu items and command-palette entries (short, verbs) paired with a
  longer hint key (sentence). Menu items: keep them short.
- `menuBar.view`, `top`, `front`, `side`: view names (Top = seen from above). Tight.
- `commands.carve`, `hollow`, `merge`, `tieToEntity`, `moveToWorld`, `clip`: standard Hammer
  operations; use your mapping community's words.
- `commands.drop`, `snap`, `flip`, `turn`, `frame`, `replace`, `findOthers`...: these are the
  "Pick something first to …" messages, not the action names.
- `commands.lineUp.*`: "bottoms", "tops", "middles" = align edges.
- `commands.gameViewOnOff`: like Unreal's G (hide editor helpers).
- `commands.solidGrayClipOrangeNull`: color legend; keep CLIP/NULL.

### navigation, shortcuts, cheatSheet, navHelp: camera and key sets
- `navigation.unreal/blender/hammer`: preset names, keep.
- `cheatSheet.fixed.*`: left column = keys (Esc, Alt (hold), 1-9 / Ctrl+1-9), right column =
  what it does. Translate words like "hold", keep key names.
- `navHelp.*`: same pattern; `f`, `z` are key letters, don't translate.

### outlinePanel: the Outline list
- `outlinePanel.m22h12v12h2zm1515v9h9v`, `m81a550`, `m57v5a330`: these are **SVG icon paths**,
  not text. Copy them exactly, don't translate.
- `showMore`, `panels.worldBrushes`, `panels.showMore2`: end with "(" and a number follows.
- `doubleClickToFrameRight` starts with ". " and follows a name.
- `lock`, `unlock`, `hide`, `show`, `fold`, `unfold`: icon button tooltips (verbs).

### p5Dialogs: Find and replace, Transform, Line up, Go to number, Grid, Map information
- `compilerNumbers` vs `editorNumbers`: brush/entity numbering in compiler messages vs here.
- `bottoms`, `lowSides`, `tops`, `highSides`, `middles`: alignment options.
- `points`: unit word after a number. `theRight`, `upTheScreen`, `zIsHeightAPlayer`: start with
  a space and a parenthesis, appended after an axis line.
- `entity0Brush12`: an example value, keep "Entity 0, Brush 12" structure.
- `hasBrushEs`: "brush(es)" in English, but it gets a numeric `{{count}}`, so your language
  can add `hasBrushEs_one`, `_few`, `_other` forms.

### prefabPanel
- `doorWall`, `coverWood`, `marketStall`: placeholder examples in fields; translate.
- `keepBoth` + name + ”): `keepBoth` ends with an opening quote. `youAlready` likewise.
- `madeByMe`, `fromCommunity`, `fromAFile`, `starterPrefabs`: filter options.

### projectPanel, unsaved, store
- `sectionTip.*`: tooltips on file sections. `compiles` starts with "· ".
- `store.busy.*`: status while working. `store.queued`: `{{now}}` and `{{next}}` are two of
  those status texts.
- `store.theMap`: "the .map" (a file type).

### shapeSettings, panels (tools bar and tool options)
- `panels.select`, `move`, `rotate`, `scale`, `vertex`, `box`, `clip`, `entity`, `texture`,
  `measure`, `hint`: **tool names on the tool bar**, one word, very tight.
- `panels.cylinder`, `wedge`, `spike`, `sphere`, `arch`, `cone`, `torus`: shape names.
- `panels.keepInFront`, `keepBehind`, `keepBoth`: Clip tool, which side stays.
- `panels.snapOff` / `snap`: grid snapping toggle states. `pickGroups` / `pickObjects` /
  `pickBrushes`: what a click selects (Hammer's "Groups / Objects / Solids").
- `shapeSettings.top`: "Top %" (share of the base size).
- `panels.clickPicks`, `clickPaints`: texture tool modes.

### renderModes
- Drawing styles of a view (Textured, Flat, Wireframe...) and the color legend of Collision and
  By entity type. Short.

### tour: first map tour
- `room`, `hollow`, `light`, `spawns`, `play`: step tick labels, one word.

### vertexActions
- `ctrl` + `dragAnEdgeOrFace`: "Ctrl-drag an edge…"; second half starts with "-drag". On Mac
  the key shown is still "Ctrl" here.

### count, classes, flatHandles, extrude, sceneExtras, contentApi
- `classes.*`: friendly names for entity classes in pickers (key = class name, stays).
- `flatHandles.size`: `{{mod}}-drag`.
- `contentApi.*`: license status badges for shared files (OK to share, Ask the author, Not
  allowed). Short.
