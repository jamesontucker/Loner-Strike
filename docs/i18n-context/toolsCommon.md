# toolsCommon: shared parts of the Tools

Pieces every tool uses: the map picker, History & restore (earlier versions of files a tool
changed), the keyboard-shortcut sheet, the sprite maker, the asset (model/sprite/sound) picker,
camera bookmarks and "Go to" spots, map hints (bot hints placed on a map), and sound import.
Readers are map makers, mode makers and players, depending on the tool around it.

## Terms
- **History & restore / version**: the app keeps the previous version each time a tool saves a
  file (last 20, plus the first). **restore** = bring a version back. **Loner-Strike's default** =
  the file as the app ships it.
- **focus mode**: the tool fills the window, hiding the app around it.
- **spot / Go to / link**: a position in a map (x y z in game units, or a link copied from a tool).
  **setpos**: a console command; keep it.
- **bookmark / view**: a saved camera position.
- **sprite** (`.spr`): a flat animated picture the game draws (fire, smoke, icons). **frame**: one
  picture of its animation. Draw modes: **additive/glow** (black disappears), **alpha test**
  (clear parts see-through), **index alpha** (one color faded by brightness).
- **Faces you (parallel) / stays upright / oriented**: sprite orientation types.
- **hint / map hints**: marks placed on a map for the bots: camp spot, sniper spot, hold point,
  button, jump, duck, avoid zone, preferred route. Not the nav itself.
- **waypoints**: the waypoint files of other bot programs (YaPB `.graph`, PODBot/SyPB `.pwf`,
  E-Bot `.ewp`), imported as hints. Keep the program names and extensions.
- **nav**: the bots' navigation mesh. **area**: one walkable patch of it.
- **node, wire, pin, flow, event, variable, table, struct, macro, Call, Get, Set**: Game Mode
  Studio graph words used in the shortcut sheet; translate as in studio.md.
- **brush, vertex, clip, hollow**: map editor words in the shortcut sheet; translate as in editor.md.
- **Mod**: Cmd on Mac, Ctrl elsewhere. Keep `Mod`, `Shift`, `Alt`, `Ctrl`, letter keys and arrows
  as your keyboards label them (many languages keep Shift/Alt/Ctrl).
- Keep untranslated: file extensions and formats (WAV, MP3, Ogg, FLAC, PNG, JPEG, BMP, TGA, WebP,
  .spr), `_downloads`, kHz, tool names already translated in `tools` (use the same words).

## Placeholders
- `assetKind.<model|sprite|sound>.*`: the file picker's button title, dialog name, search box and list name.
- `importAFile`, `addFileComputerDrop`, `isntFile`: `{{ext}}` is a file extension (.mdl, .spr, .wav).
- `crop`: `{{side}}` is `leftAlt`/`topAlt` ("from left"/"from top") or `cropWidth`/`cropHeight`.
- `frame`, `removeFrame`, `spot`: `{{number}}` a number. `gb`/`gbAlt`/`kb`/`mb`: sizes.
- `keptFirstHistoryAtThe_*`: `{{dropped}}` is `changesHaventSavedDropped` (ends with a space) or
  empty; `{{files}}` is `fileNow` ("The file as it is now is") or `filesNow`; then "kept first".
  One sentence built from three keys.
- `thisIsnTAText`: `{{sizeText}}` a size; `{{now}}` is `now` (" and N KB now") or `notNow`
  (", and not there now").
- `versionWaypoints`: `{{format}}` program name, `{{version}}` number, `{{map}}` is `for`
  (" for de_dust2") or empty, `{{author}}` is `byAlt` (", by Someone") or empty, `{{nodes}}` a number.
- `makeItInTheCreature`: `{{missing}}` is `gameNoCreatureType` or `gameNoCreatureTypes`.
- `noMapsMatch`, `noMapsMatchFiltered`, `noMapsFilters`: `{{query}}` the search text.
- `keysAlt`: `{{entry}}` is " · tool name" or empty (heading of the shortcut sheet).
- `gameNow` / `gameNowConverted`: `{{file}}` a file name, `{{converted}}` what it was converted from. `noMapsMatch` / `noMapsMatchFiltered`: `{{query}}` the search text.
- `putBackWayWas`, `removeWasntThereBefore`: `{{reason}}` is a short description of the change
  (like `madeFile`, `deletedFile`, from a tool), `{{whenText}}` a date.
- `{{rel}}` a file path relative to the game folder. `{{whenText}}`, `today`/`yesterday` `{{time}}`: times.
- `putFilesBackLoner`: `{{join}}` file list; `{{KEPT_NOTE}}` another sentence about backups.
- `by`: "· by {{who}}" fragment; `byAlt` ", by {{author}}"; `for` " for {{map}}": inline fragments.
- `backMousesBackButton` `{{BACK_KEY}}`, `showAppAroundTool` `{{FOCUS_KEY}}`: key names.

## Keys
- **Shortcut sheet** (`modZ`, `modS`, `altAlt`, `bClick`, `fTap`, `ctrl`, `hShiftHU`, `esc`, `space`, ...):
  key combinations; translate only words (click, tap, or), keep keys. The descriptions next to
  them (`undoRedo`, `copyCutPaste`, `frameSelectionEverything`, `nudgeOneGridStep`, `dropGetOntoPin`...)
  are short table cells.
- `quickAdd*`: "Quick add: <node name>": node names (Branch, Delay, Do N, Do Once, For Each Player,
  For Loop, Gate, Print String, Repeat, Sequence, While Loop) must match the node titles in the Studio.
- `rowBreakNoKey`: node names For Each Row / Break / Get Row / Make; same rule.
- `frameEverything`, `frameSelectionEverything`: "frame" = fit in the view (camera), a verb; not a sprite frame.
  `frame`, `frames`, `addFrames`, `removeFrame`, `cropFrame`: sprite frames (noun).
- `break` ("Break it"): split a struct pin into its parts (Studio), a verb.
- `focus` / `exitFocus` / `leaveFocusMode`: the focus-mode button.
- `drawn`/`howDrawn`, `faces`/`howFaces`/`facing`: sprite options (labels).
- `restoreVersion`, `compareVersionNow`, `compare`/`compareAlt`, `differences`: History panel.
  `original`: the file before Loner-Strike first changed it. `changed`: badge.
- `backLonerStrikesDefault`, `backFileBeforeLoner`, `removedWasntBefore`, `madeFile`, `deletedFile`,
  `fileWasnt`, `noVisibleChange`, `linesMoved`: lowercase fragments in the history list.
- `lines_*` (+N lines) / `lines2_*` (−N lines): diff counts; keep the + and − signs.
- `whatRestoringTheVersionFrom`: keep `<span>` and `<span2>` around the color words.
- `t` ("T only"), `ct` ("CT only"), `both`, `team`: who a hint is for.
- `campSpot`, `sniperSpot`, `holdPoint`, `button`, `jump`, `duck`, `avoidZone`, `preferredRoute`, `baseSpot`:
  hint kinds (short labels), each followed by its description. `baseSpot`: a place bots build a base in the Base Builder mode (`basePlot*`: the size of a box of walls they build there; `baseDoorFaces`: the side its door is on).
- `got` ("Got it"): dismiss button. `okShare`: badge (allowed to share).
- `perSecond`: the preview speed next to its slider, `{{fps}}` frames a second.
- `n11KhzSmall`, `n22Khz`, `n441Khz`, `n8BitSmall`, `n2dKeepStereo`: sound import options.
- `points_*`: how many points a route hint has. `notSavedYet`: shown before the hints file name.
- `enter`: the tooltip of the hint editor's Finish route button, naming its shortcut, the Enter key: write it as your keyboards label it (as `common:keyNames.enter`).
