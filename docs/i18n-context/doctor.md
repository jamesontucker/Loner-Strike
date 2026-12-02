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
- `onThisComputerGettingThe`: `{{source}}` is `("GameBanana page name")` or `found` ("from where you found it").
- `safeFixesUpdate_*` / `safeFixesMake_*`: the action bar's summary when both safe fixes apply (copy files, then update or make the download list); `{{count}}` files to copy.
- `textureFilesMissing_*`: badge in the map list.
- `all`: `{{label}}` a check name, `{{count}}` a number. `notGameLooks`: same with two numbers.
- `lookedWhereTheGameLooks`: `{{join}}` is folders joined with `thenSep` (", then ", in the order the game looks).
- `gameMayNotLoad`: `{{replace}}` is the reader's error text (English, from the file parser).
- `doesntLookCopyingPuts`: `{{value}}` folder(s) the files are in, `{{game}}` the game folder.
- `resMissing` / `resLists` / `resNamesNotComputer`: `{{name}}` map name; counts are "N files" text.
- `look`: "{{todo}} to look at": `{{todo}}` a number.
- `built` / `builtMap`: `{{embedded}}` number of textures built into the map.

## Keys
- `count.*`: counted phrases (lowercase) used inside other messages (`{{missingCount}}`, `{{listed}}`, `{{brokenCount}}`) or on their own.
- `tally.*`: lowercase words after numbers in the summary ("3 problems · 2 warnings · 10 passed").
- `fixedCopied_*`, `fixedRes`, `fixedBoth_*`: what Fix all did (`{{count}}` files copied, `{{name}}` the map).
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
