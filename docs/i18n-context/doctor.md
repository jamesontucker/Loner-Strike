# doctor: Map doctor

Tools, Map tools, Map doctor: checks a map without playing it: missing textures (WADs),
models, sounds, sky, the download list (.res), the bots' nav, place names, map knowledge and
the overview; fixes what it safely can. Used by server hosts and map makers before putting a
map on a server.

## Terms
- **WAD / texture file**: a texture package (`.wad`). Missing textures show as a magenta/black checkerboard.
- **.res / download list**: the list of extra files players download when joining a server. Keep ".res".
- **nav**: the bots' navigation mesh (`.nav`). **Teach bots this map**: build the nav on a hidden server.
- **bot knowledge / map knowledge**: sightlines and cover bots work out from the nav.
- **places / callouts**: named areas bots say on the radio.
- **overview (radar)**: the top-down map picture for spectators (see `overview`).
- **Radar maker, Nav fixer, Map viewer, Map simulator**: other tools; translate as in tools.md.
- **safe fix**: a fix that changes nothing the map maker made (copying files, making lists).
- **stage** (`{{stage}}`): the step of the bots' learning, a short status from the game.
- Keep untranslated: file names and extensions, folder names in `{{folder}}`/`{{game}}`
  (cstrike, czero), map names, GameBanana.

## Placeholders
- `{{plural}}` (in `botsNav`, `named`, `copy`, `missingShownCheckerboard`, `anotherGamesFolder`,
  `computer`, `onThisComputerGettingThe`): a counted phrase from `count.*` ("3 areas",
  "2 files are", "1 file isn't"). `count.fileIs_*` and `count.fileIsnt_*` include the verb so
  the sentence around them can continue ("… in another game's folder", "… on this computer").
  Word the counted phrase and the sentence so they read as one.
- `onThisComputerGettingThe`: `{{source}}` is `("GameBanana page name")` or `found` ("from where you found it").
- `playersJoiningServerMay`: `{{what}}` is `wontGet` ("won't get those") or `getMapItself`
  ("only get the map itself"): together one sentence.
- `botsMayWalkWalls`: `{{placeNames}}` is `placeNamesWouldNeed` (starts with " (") or empty.
- `textureFilesMissing_*`: badge in the map list.
- `all`: `{{label}}` a check name, `{{count}}` a number. `notGameLooks`: same with two numbers.
- `fixed`, `safeFixes`, `lookedWhereTheGameLooks`: `{{join}}` is a list.
- `gameMayNotLoad`: `{{replace}}` is the reader's error text (English, from the file parser).
- `doesntLookCopyingPuts`: `{{value}}` folder(s) the files are in, `{{game}}` the game folder.
- `resMissing` / `resLists` / `resNamesNotComputer`: `{{name}}` map name; counts are "N files" text.
- `look`: "{{todo}} to look at": `{{todo}}` a number.
- `built` / `builtMap`: `{{embedded}}` number of textures built into the map.

## Keys
- `count.*`: counted phrases (lowercase) used inside other messages, see `{{plural}}` above.
- `tally.*`: lowercase words after numbers in the summary ("3 problems · 2 warnings · 10 passed").
- `didCopied`, `didUpdatedRes`: lowercase pieces of the `fixed` message ("Fixed: copied 3 files, …").
- `inFolder` / `inFolderStock`: where a file was found (fragments).
- `viewTodo` / `viewAll`: the two view switches (short). `passedOf`: "N/M passed".
- `player` (" (every player has it)"), `onlyIn`, `notComputer`, `cantRead`: inline fragments.
- `mapFiles`, `texturesWads`, `downloadListRes`, `botsNavPlacesKnowledge`, `overviewRadar`,
  `callouts`, `nav`, `textures`: check group headings.
- `allGood`, `looksOk`, `worthLook`, `passed`, `problem`: status badges (short).
- `fixAllSafe`: button "Fix all safe" (fix every safe problem). `makeOne`, `makeDownloadList`,
  `updateDownloadList`, `teachBotsMap`, `teachBotsAgain`, `namePlaces`, `editPlaceNames`: action buttons.
- `getMore` / `searchGamebanana`: find missing files online.
- `oneGamesOwnMaps`: badge for stock maps.
