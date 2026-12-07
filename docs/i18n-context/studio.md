# studio: Game Mode Studio

The Game Mode Studio (Tools > Studios > Game Mode Studio, Beta) makes a game mode from nodes and
wires on a canvas, in the style of Unreal Engine's Blueprints. It generates an AMX Mod X plugin
(Pawn code), compiles it, test-runs it with bots on a hidden server, playtests it with a live
debugger and installs it into the game's modes. Users are mode makers: players and server
hosts, often not programmers. Many will know Blueprints, so keep Blueprint terms recognizable
(Function, Macro, Event Graph, Pure, Promote to Variable) the way your language's Unreal
community says them.

## Terms

- **mode / game mode**: a set of rules for a match (Infection, Battle Royale). The plugin it
  becomes is installed into "the game's modes" (the Play page's mode list, the in-game menu).
- **node**: a box on the canvas that does one thing. **pin**: an input or output on a node.
  **wire**: a link between pins. **flow** (white wires, "flow pins"): the order things run in;
  value pins carry data and are colored by type.
- **event**: something that happens in the game that starts a flow (Round Started, Player
  Killed). **Custom Event**: one the mode defines and calls itself, from a timer or the map.
- **Event Graph**: the main graph where events start flows. A mode can have several event
  graphs (to organize), compiled as one.
- **Function**: a reusable piece on its own graph; **Pure Function**: no flow pins, worked out
  where its outputs are used. **Macro**: a piece copied in where it's used (several flows in
  and out, Delays allowed). **Collapse to Function/Macro**: turn selected nodes into one.
- **variable**: a value the mode keeps; **local variable**: only inside one Function. Scope:
  the whole mode, each team, each player.
- **struct**: a record of named fields; **enum**: named choices; **array**, **map** (here: a
  key→value collection, not a game map; `typePicker.map` "Map from", `pins.map` "Map of {{key}}
  to {{type}}"). Context tells which "map" is meant; elsewhere "map" is a game map.
- **data table**: rows of values (a gun list, prices, waves), pasted from a spreadsheet/CSV.
- **Timeline**: values that change over time (tracks with keys/keyframes) and events at set
  moments. **key** in timelineEditor = keyframe; **tangent**, **interpolation**, **ease**:
  animation-curve terms.
- **map marker**: a spot or path a map maker places for the mode (`ls_marker` with a `kind`);
  **map kit**: the markers, components and creatures a mode asks maps for. **map advice**: map
  size and player count the mode suits.
- **game setting** / **mode setting**: values hosts can change without editing (on the Play
  page, server page, in-game admin menu). "Setting" in the inspector = such a host setting.
- **snippet**: saved selection of nodes to reuse. **library / My library**: Functions,
  Macros, structs and enums saved for use in any mode. **Starter library**: built in.
- **reroute point**: a dot to bend a wire. **comment**: a box with a note around nodes.
  **bookmark**: a saved canvas view (1-9). **minimap**.
- **Quick check** (runs as you edit) vs **Full check** (the real compiler). **Compile**: make
  the plugin. **Test run**: about two minutes on a hidden server with bots, then a report.
  **Playtest**: start the game in this mode with bots and the debugger. **Install**: compile
  and add to the game's modes. **breakpoint**: pauses the world when a node runs.
- **component** (`gm_components`): game-mode pieces on the server; **creature**: zombies,
  aliens, bosses spawned by modes (needs Loner-Strike's "bot brain").
- **Make it mine**: copy an example mode into Your modes so it can be changed and saved.

Keep untranslated: Pawn, AMX Mod X, plugin and native names, `gm_components`, `ls_event`,
`ls_marker`, `kind`, `info_target`, `trigger_multiple`, CSV, file paths (sound/, sprites/,
models/, .wav .spr .mdl .csv), keys (F1, F7, F9, Space, C, Shift), mode names that are proper
names in examples (Infection, Rifle Reward, Last Stand, Battle Royale: translate only if your
players know them by a local name), GameBanana, Steam, CrossOver.

### Node titles are translated

Node titles, pin labels, node help, settings and choices are translated, in their own catalog
(`locales/<lang>/studio/nodes.json`, see TRANSLATING.md). Wherever text in this file names a
node (`canvas.start.*`, `palette.callEvent`/`setTimer`/`switch`/`customEvent`, `drop.*`, tour and
help sentences), use that node's title as your nodes.json has it.

The titles the canvas builds for a mode's own pieces follow the same node titles: `nodeName.get`
/ `set` ("Get {{name}}" = your Get Variable / Set Variable title with the variable's name),
`nodeName.make` / `break` (Make Struct / Break Struct), `nodeName.macroIn` / `macroOut` (Macro
Entry / Exit), `nodeName.timeline`, `nodeName.callPick` / `macroPick` (a Call or Macro node with
nothing picked yet), `pins.thenN` / `outN` (Sequence's "Then 0" and Multi Gate's "Out 0" pins:
the same words as those pins in nodes.json). Saved graphs keep ids only, so these never change
what a mode does.

`limits.*` are the names of the comfort-limit settings (Limits group) as the Studio shows them.
The setting itself is saved into the mode in English (it goes into the plugin and the game's
mode settings), so only the Studio's view of it is translated.

Some Studio text still shows in English even in a full translation: the node documentation
pages (schema, library, Node help pages), example modes and templates, editor kits, bot notes,
data table import messages, and the generated Pawn code (it goes into the game). Keep palette
categories and type names here consistent with the translated node titles.

## Placeholders

- `{{mod}}` is "⌘" on Mac, "Ctrl+" elsewhere, glued to the key: `{{mod}}Shift+Z`, `{{mod}}1-9`.
  Keep it immediately before the key.
- `{{name}}` is a node, variable, Function, graph, mode or table name the user typed (English
  or not); it is often in quotes “…”: keep your language's quote marks around it.
- `{{type}}` / `{{label}}` / `{{kind}}` hold a translated type or track-kind name
  (typePicker.type.*, timelineEditor.kind.*).
- `{{where}}` (myBlueprint.deleteUsed.*) is a list built from `parts.where.*`.
- `{{hint}}` (myBlueprint, nodeHelp.fromMyMode) is another sentence (e.g. "Right-click to rename
  or delete"). `{{list}}`, `{{missing}}` are comma lists.
- `{{error}}`, `{{message}}` are compiler or system text, often English.
- `{{count}}` is a number with `_one`/`_other`: add your language's plural forms.
- No `{{v1}}`-style placeholders in this namespace.

## Keys

### assetDefaultField, colorField, modelPointPicker
- `aSpriteSpritesSpr` etc.: field hints; keep the folder paths and extensions.
- `colorField.preset.*`: color preset names (Terrorist red, Counter-Terrorist blue).
- `modelPointPicker.bone`, `attachment`: model skeleton terms.

### bookmarksMenu, canvas: the canvas and its right-click menus
- `bookmarksMenu.view2`, `studioPage.more2`: button text ending in ▾ (a menu); keep the arrow.
- `tidyUp`, `nodesLeftToRight`: a menu item and its hint ("lays nodes out left to right").
  `refreshNodes` + `whatAnUpdateChanged` likewise.
- `canvas.macro`, `canvas.make`, `canvas.break`: **not shown anywhere** (left over from a code
  comment). Leave them as they are.
- `canvas.start.*`: names of the three starter events on an empty canvas (button labels): the
  node titles of Round Started, Player Killed, Player Spawned as studio/nodes.json has them.
- `canvas.align*`, `spaceEvenly*`, `straightenWires`: node layout menu items, short.
- `canvas.breakTheWire`, `breakLink(s)`: "break" = disconnect (verb).
- `canvas.promoteToVariable`, `promoteToLocalVariable`: Blueprint menu items.
- `canvas.castFirst`: "casting" = checking an entity's actual type (programming term).

### debugPanel: live debugger during Playtest
- `paused` (status), `paused2` "Paused at" + node name. `left`: time left in the round, after a
  number. `round`, `freezeTime`, `roundOver`, `playing`: round phase labels.
- `change`, `set`, `useAsStartValue`: buttons on a live variable.
- `youSetTeam`: `{{team}}` is a team name.

### deleteDialog
- `k.var.*`, `k.fn.*`, `k.cevent.*`: the same dialog for a variable, a Function, a Custom
  Event. Its Get, Set, Add, Call nodes: node names, keep them recognizable.

### helpMenu, nodeHelp, tour
- `nodeHelp.cost`, `takeCare`: labels before a line ("Cost:" server cost, "Take care:" pitfalls).
- `nodeHelp.allNodes`: begins with ‹ (back).
- `tour.*` headings are short (The canvas, Adding nodes...); bodies are paragraphs.

### inspector: Details panel (right side)
- `detailsMapMarker`, `detailsTimeline`, `detailsComment`, `detailsMode`, `detailsCustomEvent`:
  panel heading "Details · <what>".
- `theWholeMode`, `eachTeam`, `perPlayer`, `perTeam`, `eachPlayerReset`: variable scope.
  `perPlayer`/`perTeam` start with ", " and follow a type.
- `kept`, `forTheMap`, `startsAgainEachRound`: how long a variable keeps its value.
- `setting`, `settingHostsCanChange`: host-changeable setting (noun).
- `inTheMap` + `ls_marker`/`info_target` + `named` + ... + `triggerItATriggerMultiple`,
  `inspector.or`, `eachServerKeepsItsOwn`: one help sentence split around code words; the
  pieces begin or end with punctuation (`; `, `, or an`, `. `). Translate so the joined text
  reads right; keep the code words.
- `choicesValueLabel`, `northNorthSouthSouth`: the format is `value=Label`; translate only the
  labels after `=` (North, South), keep the values (north, south).
- `inspector.makeANewOne.*`: tooltip of the + button next to a picker; names the My mode panel's section (Structs, Enums, Data tables, Functions) as it's labeled there.
- `markerHelp*`: `<code>` tags around `ls_marker` and `kind`: keep.
- `smallest`, `largest`, `step`: number setting limits; `stepHelp`: Less/More are the admin
  menu's buttons.
- `lsEvent`, `infoTarget`: entity names, don't translate.

### myBlueprint: My mode panel (left side)
- Section headings: Graphs, Functions, Variables, Custom events, Events, Macros, Timelines,
  Data tables, Structs, Enums, Map markers, Snippets. Tight, with a + button beside.
- `map` (lowercase "map"): a tag meaning "the map can fire it". `built`: "built in" badge.
  `yours`: badge.
- `rounds`: example graph name. `mySnippet`: default name.
- `sizePlayers`: "size, players" summary under Map advice.
- `renameKind.*`, `deleteUsed.*`, `deleteUnused.*`: same text per kind of part.

### nodes: on-canvas node chrome
- `addPin` "+ Add pin", `removeLastPin`: tiny buttons on a node.
- `reroute`: the reroute dot's name. `pickAVariable`, `pickAMarker`: shown in parentheses on a
  node until something is picked.

### palette: the add-node list
- `contextSensitive`: checkbox (Blueprint term).
- `category.*`: node list categories, short; `category.downed` = knocked-down players waiting
  for revive; `category.npcs` NPCs; `category.hudView` HUD & View.
- `wire` starts with a space: " this wire".

### requirements, results
- `requirements.sprayN`, `pageN`: "spray 123", "page 123" (GameBanana item numbers).
- `results.status`, `statusStale`: `{{what}}` a status (Tested ✓), `{{ago}}` "5 min ago".
- `results.steps`: "The steps (" then a count and ", about N s)" (the rest is English for now).
- `results.nodeRunsASecond`: follows a number ("12 node runs a second").
- `results.framesASecondAndCpu`: server cost line, `{{fps}}`/`{{cpu}}` numbers.

### studioPage: toolbar and mode list
- `compile`, `playtest`, `testRun2`, `install`, `versions`, `undo`, `redo`: toolbar buttons,
  very tight. `testRun` ends with "…" (opens options).
- `compileOnSave` (checkbox), `save` "on save" (short state shown beside it).
- `bots` (label), `bots2` (lowercase, after a number).
- `modes`: "‹ Modes", back to the list.
- `isAnExampleLookAround` follows the example's name (no subject in the key).
- `rifleReward`, `lastStand`, `battleRoyale`: example mode names; `everyKillEarnsTheKiller`,
  `everyoneDefendsAgainstCreatureWaves`, `everyoneForThemselvesAShrinking`: their blurbs.
- `stopAfterThisStep`: tooltip on Cancel while compiling/starting (stops after the current step).

### tabBar, tableEditor, timelineEditor
- `tableEditor.column`, `row2`: "+ Column", "+ Row" buttons. `row`, `row3`, `node`, `key`,
  `and`, `more`, `line`, `importedFix`, `belowAndImportAgain`, `rowsUsed`: pieces of status
  sentences assembled around numbers; keep each piece short and lowercase where English is.
- `tableEditor.keyColumn`: the column rows are looked up by (database key).
- `timelineEditor.tick`: how often values update (seconds). `useLastKeyframe`, `autoTangents`,
  `loop`: Unreal-style Timeline options. `theNext`: "To the next" (interpolation to the next key).
- `timelineEditor.kind.*`: track kinds; `addTrack`: "+ {{kind}} track".

### typePicker, pins, parts, curves, count
- `typePicker.type.*`: value types (Number, Yes/No, Text, Player, Entity...): short, shown on pin
  tooltips and pickers. `volume` = Trigger Volume.
- `typePicker.group.*`: the key `Files (loaded with the map)` contains spaces; keep the key as
  is, translate the value.
- `typePicker.array` "Array of", `map` "Map from" (collection types, not game maps).
- `parts.kind.*`: lowercase except Function and Macro (capitalized as Blueprint names).
- `curves.ease.*`: interpolation curve names (Linear, Ease In...).
- `yourModes.edited*`: relative times with plural forms.
